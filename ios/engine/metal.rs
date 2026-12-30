
// ---------------------------------------------------------------------------------------------
// The Beagle Game: a smaller Metal backend for iPhone and iPad. It takes the place of the original
// one, which ignores `apply_viewport`, starts a new render pass for every draw call, waits for the
// graphics chip in every frame and keeps 30 copies of every buffer.
// One render pass per frame, 4x smooth edges, triangles only, no render targets (the game has none).
// ---------------------------------------------------------------------------------------------

/// Frames that may be on their way to the screen at the same time.
const FRAMES: usize = 3;
const CHUNK: usize = 1024 * 1024;
const SAMPLES: u64 = 4;

#[repr(C)]
#[derive(Clone, Copy)]
struct Viewport {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    near: f64,
    far: f64,
}

/// Memory for the vertices of one frame. It is used again when the graphics chip has finished that frame.
#[derive(Default)]
struct Arena {
    chunks: Vec<(ObjcId, usize)>,
    chunk: usize,
    off: usize,
    work: Option<ObjcId>,
}

struct Buffer {
    size: usize,
    raw: ObjcId,
    offset: u64,
    /// made once with fixed contents
    own: bool,
}

struct Program {
    vertex: ObjcId,
    fragment: ObjcId,
}

struct Texture {
    texture: ObjcId,
    sampler: ObjcId,
    params: TextureParams,
}

pub struct MetalContext {
    view: ObjcId,
    device: ObjcId,
    queue: ObjcId,
    command: Option<ObjcId>,
    encoder: Option<ObjcId>,
    size: (i32, i32),
    index: Option<(ObjcId, u64)>,
    arenas: [Arena; FRAMES],
    frame: usize,
    buffers: Vec<Buffer>,
    programs: Vec<Program>,
    pipelines: Vec<ObjcId>,
    textures: Vec<Option<Texture>>,
    deleted: Vec<usize>,
}

unsafe fn error_text(e: ObjcId) -> String {
    if e.is_null() {
        return "unknown".into();
    }
    let d: ObjcId = msg_send![e, localizedDescription];
    apple_util::nsstring_to_string(d)
}

impl Default for MetalContext {
    fn default() -> Self {
        Self::new()
    }
}

impl MetalContext {
    pub fn new() -> MetalContext {
        unsafe {
            let view = crate::window::apple_view();
            assert!(!view.is_null());
            let device: ObjcId = msg_send![view, device];
            assert!(!device.is_null());
            let queue: ObjcId = msg_send![device, newCommandQueue];
            MetalContext { view, device, queue, command: None, encoder: None, size: (0, 0), index: None, arenas: Default::default(), frame: 0, buffers: vec![], programs: vec![], pipelines: vec![], textures: vec![], deleted: vec![] }
        }
    }
    fn tex(&self, id: TextureId) -> &Texture {
        match id.0 {
            TextureIdInner::Managed(i) => self.textures[i].as_ref().expect("this picture was deleted in an earlier frame"),
            TextureIdInner::Raw(_) => unimplemented!(),
        }
    }
    /// Copies data for the graphics chip, valid for this frame.
    unsafe fn push(&mut self, p: *const u8, n: usize) -> (ObjcId, u64) {
        let device = self.device;
        let a = &mut self.arenas[self.frame];
        loop {
            if a.chunk == a.chunks.len() {
                let len = CHUNK.max(n);
                // 0 = shared memory
                let b: ObjcId = msg_send![device, newBufferWithLength: len as u64 options: 0u64];
                assert!(!b.is_null(), "no graphics memory");
                a.chunks.push((b, len));
            }
            let (b, len) = a.chunks[a.chunk];
            if a.off + n <= len {
                let dest: *mut std::ffi::c_void = msg_send![b, contents];
                std::ptr::copy_nonoverlapping(p, (dest as *mut u8).add(a.off), n);
                let at = a.off as u64;
                a.off = (a.off + n + 255) & !255;
                return (b, at);
            }
            a.chunk += 1;
            a.off = 0;
        }
    }
    unsafe fn sampler(&self, p: &TextureParams) -> ObjcId {
        let d: ObjcId = msg_send![class!(MTLSamplerDescriptor), new];
        let f = |f: FilterMode| match f {
            FilterMode::Nearest => MTLSamplerMinMagFilter::Nearest,
            FilterMode::Linear => MTLSamplerMinMagFilter::Linear,
        };
        let w = |w: TextureWrap| match w {
            TextureWrap::Repeat => MTLSamplerAddressMode::Repeat,
            TextureWrap::Mirror => MTLSamplerAddressMode::MirrorRepeat,
            TextureWrap::Clamp => MTLSamplerAddressMode::ClampToEdge,
        };
        msg_send_![d, setMinFilter: f(p.min_filter)];
        msg_send_![d, setMagFilter: f(p.mag_filter)];
        msg_send_![d, setSAddressMode: w(p.wrap)];
        msg_send_![d, setTAddressMode: w(p.wrap)];
        let s: ObjcId = msg_send![self.device, newSamplerStateWithDescriptor: d];
        msg_send_![d, release];
        s
    }
    fn resample(&mut self, id: TextureId, change: impl FnOnce(&mut TextureParams)) {
        let TextureIdInner::Managed(i) = id.0 else { return };
        let Some(mut t) = self.textures[i].take() else { return };
        change(&mut t.params);
        unsafe {
            msg_send_![t.sampler, release];
            t.sampler = self.sampler(&t.params);
        }
        self.textures[i] = Some(t);
    }
    fn close(&mut self) {
        if let Some(e) = self.encoder.take() {
            unsafe {
                msg_send_![e, endEncoding];
                msg_send_![e, release];
            }
        }
        self.index = None;
    }
}

impl RenderingBackend for MetalContext {
    fn info(&self) -> ContextInfo {
        ContextInfo { backend: Backend::Metal, gl_version_string: Default::default(), glsl_support: Default::default(), features: Features { instancing: true, resolve_attachments: false } }
    }
    fn buffer_size(&mut self, buffer: BufferId) -> usize {
        self.buffers[buffer.0].size
    }
    fn delete_buffer(&mut self, buffer: BufferId) {
        let b = &mut self.buffers[buffer.0];
        if b.own && !b.raw.is_null() {
            unsafe { msg_send_![b.raw, release] };
        }
        b.raw = nil;
    }
    /// The game may still draw with it in this frame (the letter store grows while it draws), so it goes in commit_frame.
    fn delete_texture(&mut self, texture: TextureId) {
        if let TextureIdInner::Managed(i) = texture.0 {
            self.deleted.push(i);
        }
    }
    fn apply_viewport(&mut self, x: i32, y: i32, w: i32, h: i32) {
        // miniquad counts from the bottom, Metal from the top
        let v = Viewport { x: x as f64, y: (self.size.1 - (y + h)) as f64, w: w as f64, h: h as f64, near: 0., far: 1. };
        unsafe {
            let e = self.encoder.expect("viewport outside of a pass");
            let _: () = objc::__send_message(e, sel!(setViewport:), (v,)).unwrap();
        }
    }
    fn apply_scissor_rect(&mut self, x: i32, y: i32, w: i32, h: i32) {
        // must stay inside the picture
        let (sw, sh) = self.size;
        let top = sh - (y + h);
        let (x0, y0) = (x.clamp(0, sw), top.clamp(0, sh));
        let (x1, y1) = ((x + w).clamp(x0, sw), (top + h).clamp(y0, sh));
        let r = MTLScissorRect { x: x0 as u64, y: y0 as u64, width: (x1 - x0) as u64, height: (y1 - y0) as u64 };
        unsafe {
            let e = self.encoder.expect("scissor outside of a pass");
            let _: () = objc::__send_message(e, sel!(setScissorRect:), (r,)).unwrap();
        }
    }
    fn texture_set_min_filter(&mut self, texture: TextureId, filter: FilterMode, _mipmap: MipmapFilterMode) {
        self.resample(texture, |p| p.min_filter = filter);
    }
    fn texture_set_mag_filter(&mut self, texture: TextureId, filter: FilterMode) {
        self.resample(texture, |p| p.mag_filter = filter);
    }
    fn texture_set_wrap(&mut self, texture: TextureId, wrap_x: TextureWrap, _wrap_y: TextureWrap) {
        self.resample(texture, |p| p.wrap = wrap_x);
    }
    fn texture_resize(&mut self, _: TextureId, _: u32, _: u32, _: Option<&[u8]>) {
        unimplemented!()
    }
    fn texture_read_pixels(&mut self, _: TextureId, _: &mut [u8]) {
        unimplemented!()
    }
    fn texture_generate_mipmaps(&mut self, _: TextureId) {}
    fn texture_params(&self, texture: TextureId) -> TextureParams {
        self.tex(texture).params
    }
    unsafe fn texture_raw_id(&self, texture: TextureId) -> RawId {
        RawId::Metal(self.tex(texture).texture)
    }
    fn clear(&mut self, color: Option<(f32, f32, f32, f32)>, depth: Option<f32>, stencil: Option<i32>) {
        self.begin_default_pass(PassAction::Clear { color, depth, stencil });
        self.end_render_pass();
    }
    fn new_render_pass_mrt(&mut self, _: &[TextureId], _: Option<&[TextureId]>, _: Option<TextureId>) -> RenderPass {
        unimplemented!("the game draws only on the screen")
    }
    fn delete_render_pass(&mut self, _: RenderPass) {}
    fn render_pass_color_attachments(&self, _: RenderPass) -> &[TextureId] {
        &[]
    }
    fn new_buffer(&mut self, _: BufferType, _: BufferUsage, data: BufferSource) -> BufferId {
        self.buffers.push(match data {
            BufferSource::Slice(d) => unsafe {
                let raw: ObjcId = msg_send![self.device, newBufferWithBytes: d.ptr length: d.size as u64 options: 0u64];
                Buffer { size: d.size, raw, offset: 0, own: true }
            },
            // filled in every frame, see buffer_update
            BufferSource::Empty { size, .. } => Buffer { size, raw: nil, offset: 0, own: false },
        });
        BufferId(self.buffers.len() - 1)
    }
    fn buffer_update(&mut self, buffer: BufferId, data: BufferSource) {
        let BufferSource::Slice(d) = data else { panic!("buffer_update expects BufferSource::slice") };
        assert!(d.size <= self.buffers[buffer.0].size);
        let (raw, offset) = unsafe { self.push(d.ptr as *const u8, d.size) };
        let b = &mut self.buffers[buffer.0];
        if b.own {
            unsafe { msg_send_![b.raw, release] };
            b.own = false;
        }
        (b.raw, b.offset) = (raw, offset);
    }
    fn new_shader(&mut self, shader: ShaderSource, _: ShaderMeta) -> Result<ShaderId, ShaderError> {
        let ShaderSource::Msl { program } = shader else { panic!("OpenGl source on Metal context") };
        // colours come as 0..1 (see new_pipeline)
        let program = program.replace("v.color0 / 255.0", "v.color0");
        unsafe {
            let mut e: ObjcId = nil;
            let lib: ObjcId = msg_send![self.device, newLibraryWithSource: apple_util::str_to_nsstring(&program) options: nil error: &mut e];
            if lib.is_null() {
                panic!("Shader: {}", error_text(e));
            }
            let vertex: ObjcId = msg_send![lib, newFunctionWithName: apple_util::str_to_nsstring("vertexShader")];
            let fragment: ObjcId = msg_send![lib, newFunctionWithName: apple_util::str_to_nsstring("fragmentShader")];
            assert!(!vertex.is_null() && !fragment.is_null());
            self.programs.push(Program { vertex, fragment });
        }
        Ok(ShaderId(self.programs.len() - 1))
    }
    fn new_texture(&mut self, _: TextureAccess, bytes: TextureSource, params: TextureParams) -> TextureId {
        assert!(params.format == TextureFormat::RGBA8, "only RGBA8 pictures");
        let t = unsafe {
            let f: MTLPixelFormat = params.format.into();
            let d: ObjcId = msg_send![class!(MTLTextureDescriptor), texture2DDescriptorWithPixelFormat: f width: params.width as u64 height: params.height as u64 mipmapped: NO];
            // 1 = read in shaders, 0 = shared memory
            msg_send_![d, setUsage: 1u64];
            msg_send_![d, setStorageMode: 0u64];
            let texture: ObjcId = msg_send![self.device, newTextureWithDescriptor: d];
            assert!(!texture.is_null(), "no graphics memory");
            Texture { texture, sampler: self.sampler(&params), params }
        };
        self.textures.push(Some(t));
        let id = TextureId(TextureIdInner::Managed(self.textures.len() - 1));
        match bytes {
            TextureSource::Empty => {}
            TextureSource::Bytes(b) => self.texture_update_part(id, 0, 0, params.width as _, params.height as _, b),
            TextureSource::Array(_) => unimplemented!(),
        }
        id
    }
    fn texture_update_part(&mut self, texture: TextureId, x: i32, y: i32, w: i32, h: i32, bytes: &[u8]) {
        assert!(bytes.len() >= (w * h * 4) as usize);
        let r = MTLRegion { origin: MTLOrigin { x: x as u64, y: y as u64, z: 0 }, size: MTLSize { width: w as u64, height: h as u64, depth: 1 } };
        let t = self.tex(texture).texture;
        unsafe {
            msg_send_![t, replaceRegion: r mipmapLevel: 0u64 withBytes: bytes.as_ptr() bytesPerRow: (w * 4) as u64];
        }
    }
    fn new_pipeline(&mut self, layouts: &[BufferLayout], attributes: &[VertexAttribute], shader: ShaderId, params: PipelineParams) -> Pipeline {
        unsafe {
            let vd: ObjcId = msg_send![class!(MTLVertexDescriptor), vertexDescriptor];
            let list: ObjcId = msg_send![vd, attributes];
            let mut offsets = [0u64; 8];
            for (i, a) in attributes.iter().enumerate() {
                let format = match a.format {
                    VertexFormat::Byte4 => MTLVertexFormat::UChar4Normalized,
                    f => f.into(),
                };
                let d: ObjcId = msg_send![list, objectAtIndexedSubscript: i as u64];
                msg_send_![d, setFormat: format];
                msg_send_![d, setOffset: offsets[a.buffer_index]];
                msg_send_![d, setBufferIndex: a.buffer_index as u64 + 1];
                offsets[a.buffer_index] += a.format.size_bytes() as u64;
            }
            let list: ObjcId = msg_send![vd, layouts];
            for (i, l) in layouts.iter().enumerate() {
                let d: ObjcId = msg_send![list, objectAtIndexedSubscript: i as u64 + 1];
                let step: MTLVertexStepFunction = l.step_func.into();
                msg_send_![d, setStride: if l.stride == 0 { offsets[i] } else { l.stride as u64 }];
                msg_send_![d, setStepFunction: step];
                msg_send_![d, setStepRate: l.step_rate as u64];
            }
            let d: ObjcId = msg_send![class!(MTLRenderPipelineDescriptor), new];
            let p = &self.programs[shader.0];
            msg_send_![d, setVertexFunction: p.vertex];
            msg_send_![d, setFragmentFunction: p.fragment];
            msg_send_![d, setVertexDescriptor: vd];
            msg_send_![d, setSampleCount: SAMPLES];
            let list: ObjcId = msg_send![d, colorAttachments];
            let c: ObjcId = msg_send![list, objectAtIndexedSubscript: 0u64];
            let format: u64 = msg_send![self.view, colorPixelFormat];
            msg_send_![c, setPixelFormat: format];
            if let Some(b) = params.color_blend {
                let a = params.alpha_blend.unwrap_or(b);
                msg_send_![c, setBlendingEnabled: YES];
                msg_send_![c, setRgbBlendOperation: MTLBlendOperation::from(b.equation)];
                msg_send_![c, setSourceRGBBlendFactor: MTLBlendFactor::from(b.sfactor)];
                msg_send_![c, setDestinationRGBBlendFactor: MTLBlendFactor::from(b.dfactor)];
                msg_send_![c, setAlphaBlendOperation: MTLBlendOperation::from(a.equation)];
                msg_send_![c, setSourceAlphaBlendFactor: MTLBlendFactor::from(a.sfactor)];
                msg_send_![c, setDestinationAlphaBlendFactor: MTLBlendFactor::from(a.dfactor)];
            }
            let mut e: ObjcId = nil;
            let s: ObjcId = msg_send![self.device, newRenderPipelineStateWithDescriptor: d error: &mut e];
            if s.is_null() {
                panic!("Pipeline: {}", error_text(e));
            }
            msg_send_![d, release];
            self.pipelines.push(s);
        }
        Pipeline(self.pipelines.len() - 1)
    }
    fn apply_pipeline(&mut self, pipeline: &Pipeline) {
        let e = self.encoder.expect("pipeline outside of a pass");
        unsafe { msg_send_![e, setRenderPipelineState: self.pipelines[pipeline.0]] };
    }
    fn apply_bindings_from_slice(&mut self, vertex: &[BufferId], index: BufferId, textures: &[TextureId]) {
        let e = self.encoder.expect("bindings outside of a pass");
        unsafe {
            for (i, b) in vertex.iter().enumerate() {
                let b = &self.buffers[b.0];
                msg_send_![e, setVertexBuffer: b.raw offset: b.offset atIndex: i as u64 + 1];
            }
            for (i, t) in textures.iter().enumerate() {
                let t = self.tex(*t);
                msg_send_![e, setFragmentTexture: t.texture atIndex: i as u64];
                msg_send_![e, setFragmentSamplerState: t.sampler atIndex: i as u64];
            }
        }
        let b = &self.buffers[index.0];
        self.index = Some((b.raw, b.offset));
    }
    fn apply_uniforms_from_bytes(&mut self, p: *const u8, size: usize) {
        assert!(size <= 4096);
        let e = self.encoder.expect("uniforms outside of a pass");
        let p = p as *const std::ffi::c_void;
        unsafe {
            msg_send_![e, setVertexBytes: p length: size as u64 atIndex: 0u64];
            msg_send_![e, setFragmentBytes: p length: size as u64 atIndex: 0u64];
        }
    }
    fn begin_default_pass(&mut self, action: PassAction) {
        self.begin_pass(None, action)
    }
    fn begin_pass(&mut self, pass: Option<RenderPass>, action: PassAction) {
        assert!(pass.is_none(), "the game draws only on the screen");
        // the open pass goes on (see end_render_pass)
        if self.encoder.is_some() && matches!(action, PassAction::Nothing) {
            return;
        }
        self.close();
        unsafe {
            if self.command.is_none() {
                // the memory of this frame is free when its earlier picture is finished
                let a = &mut self.arenas[self.frame];
                if let Some(w) = a.work.take() {
                    msg_send_![w, waitUntilCompleted];
                    msg_send_![w, release];
                }
                (a.chunk, a.off) = (0, 0);
                let c: ObjcId = msg_send![self.queue, commandBuffer];
                msg_send_![c, retain];
                self.command = Some(c);
            }
            let d: ObjcId = msg_send![self.view, currentRenderPassDescriptor];
            assert!(!d.is_null(), "no screen");
            let list: ObjcId = msg_send![d, colorAttachments];
            let c: ObjcId = msg_send![list, objectAtIndexedSubscript: 0u64];
            let color = match action {
                PassAction::Clear { color: Some(c), .. } => c,
                _ => (0., 0., 0., 1.),
            };
            let color = MTLClearColor::new(color.0 as _, color.1 as _, color.2 as _, color.3 as _);
            let _: () = objc::__send_message(c, sel!(setClearColor:), (color,)).unwrap();
            // load: 2 = clear, store: 2 = smooth edges, then keep only the finished picture
            msg_send_![c, setLoadAction: 2u64];
            msg_send_![c, setStoreAction: 2u64];
            let t: ObjcId = msg_send![c, texture];
            let (w, h): (u64, u64) = (msg_send![t, width], msg_send![t, height]);
            self.size = (w as i32, h as i32);
            let e: ObjcId = msg_send![self.command.unwrap(), renderCommandEncoderWithDescriptor: d];
            msg_send_![e, retain];
            self.encoder = Some(e);
        }
    }
    /// The pass stays open, the next draw call goes on in it. commit_frame closes it.
    fn end_render_pass(&mut self) {}
    fn draw(&self, base: i32, count: i32, instances: i32) {
        assert!(base == 0);
        let e = self.encoder.expect("draw outside of a pass");
        let (b, at) = self.index.expect("draw without bindings");
        // 3 = triangles, 0 = 16-bit numbers
        unsafe { msg_send_![e, drawIndexedPrimitives: 3u64 indexCount: count as u64 indexType: 0u64 indexBuffer: b indexBufferOffset: at instanceCount: instances as u64] };
    }
    fn delete_shader(&mut self, _: ShaderId) {}
    fn delete_pipeline(&mut self, _: Pipeline) {}
    fn commit_frame(&mut self) {
        self.close();
        if let Some(c) = self.command.take() {
            unsafe {
                let d: ObjcId = msg_send![self.view, currentDrawable];
                if !d.is_null() {
                    msg_send_![c, presentDrawable: d];
                }
                msg_send_![c, commit];
            }
            self.arenas[self.frame].work = Some(c);
            self.frame = (self.frame + 1) % FRAMES;
        }
        for i in std::mem::take(&mut self.deleted) {
            if let Some(t) = self.textures[i].take() {
                // a frame that is still on its way keeps its own hold of the picture
                unsafe {
                    msg_send_![t.texture, release];
                    msg_send_![t.sampler, release];
                }
            }
        }
    }
}
