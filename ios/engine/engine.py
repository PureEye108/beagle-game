"""Puts the game's own iPhone parts into copies of miniquad and quad-snd (the libraries under macroquad).
python3 ios/engine/engine.py STORE_SOURCE   (after ios/prepare.py)"""
import json, pathlib, re, shutil, subprocess, sys
O = pathlib.Path(sys.argv[1]); H = pathlib.Path(__file__).parent
meta = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked"], cwd=O, check=True, capture_output=True, text=True).stdout)
want = {"miniquad": "0.4.11", "quad-snd": "0.2.8"}
for p in meta["packages"]:
    if p["name"] in want:
        assert p["version"] == want[p["name"]], p["version"]
        shutil.copytree(pathlib.Path(p["manifest_path"]).parent, O / "engine" / p["name"], dirs_exist_ok=True)
M, S = O / "engine/miniquad", O / "engine/quad-snd"
shutil.copy(H / "ios.rs", M / "src/native/ios.rs")
f = M / "src/graphics/metal.rs"; t = f.read_text()
f.write_text(t[:t.index("// impl From<CullFace> for MTLCullMode")].replace("const MAX_UNIFORM_BUFFER_SIZE: u64 = 4 * 1024 * 1024;\nconst NUM_INFLIGHT_FRAMES: usize = 3;\n", "") + (H / "metal.rs").read_text())
# sound: shorter waiting time (3 x 23 ms, before 2 x 93), and it can rest while the app is in the background
f = S / "src/coreaudio_snd.rs"; t = f.read_text()
def sub(a, b):
    global t
    assert t.count(a) == 1, a; t = t.replace(a, b)
sub("BUFFER_FRAMES: u32 = 4096", "BUFFER_FRAMES: u32 = 1024")
sub("// create 2 audio buffers\n            for _ in 0..2 {", "// create 3 audio buffers\n            for _ in 0..3 {")
sub("            let res = AudioQueueStart(ca_audio_queue, std::ptr::null_mut());\n            assert!(res == 0);", "            QUEUE.store(ca_audio_queue as usize, std::sync::atomic::Ordering::SeqCst);\n            // may fail while a call is on; snd_pause(false) tries again\n            let _ = AudioQueueStart(ca_audio_queue, std::ptr::null_mut());")
t += '''
static QUEUE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
extern "C" {
    fn AudioQueuePause(q: _saudio_AudioQueueRef) -> i32;
}
/// Called by the app when it goes to the background, comes back, or after a phone call.
#[no_mangle]
pub extern "C" fn snd_pause(on: bool) {
    let q = QUEUE.load(std::sync::atomic::Ordering::SeqCst);
    if q != 0 {
        unsafe {
            if on {
                AudioQueuePause(q as _);
            } else {
                AudioQueueStart(q as _, std::ptr::null_mut());
            }
        }
    }
}
'''
f.write_text(t)
c = O / "Cargo.toml"; t = c.read_text()
t += '''
[patch.crates-io]
miniquad = { path = "engine/miniquad" }
quad-snd = { path = "engine/quad-snd" }

[[example]]
name = "beagle_app"
path = "src/app/BeagleApp.rs"
crate-type = ["staticlib"]
'''
c.write_text(t)
b = (O / "src/bin/BeagleGame.rs").read_text("utf-8")
(O / "src/app").mkdir(exist_ok=True)
(O / "src/app/BeagleApp.rs").write_text(b + '\n/// Called once by the app (after quad_prepare).\n#[no_mangle]\npub extern "C" fn beagle_main() {\n    main()\n}\n', "utf-8")
