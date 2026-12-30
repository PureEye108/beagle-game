//! The Beagle Game on iPhone and iPad: the app (Swift, see App/) owns the window and the screen, and calls the game.
//! This takes the place of miniquad's own iOS start, which has no scenes, no safe area and reports lifted fingers wrongly.
use crate::{
    conf::{AppleGfxApi, Conf},
    event::{EventHandler, TouchPhase},
    native::{apple::{apple_util, frameworks}, NativeDisplayData},
    native_display,
};
use std::{cell::RefCell, sync::mpsc};

struct NoClipboard;
impl crate::native::Clipboard for NoClipboard {
    fn get(&mut self) -> Option<String> {
        None
    }
    fn set(&mut self, _: &str) {}
}

struct Start {
    view: frameworks::ObjcId,
    size: (i32, i32),
    scale: f32,
}

// everything runs on the main thread
thread_local! {
    static START: RefCell<Option<Start>> = const { RefCell::new(None) };
    static GAME: RefCell<Option<Box<dyn EventHandler>>> = const { RefCell::new(None) };
    static REQUESTS: RefCell<Option<mpsc::Receiver<crate::native::Request>>> = const { RefCell::new(None) };
}
fn game(f: impl FnOnce(&mut Box<dyn EventHandler>)) {
    GAME.with(|g| {
        if let Some(g) = g.borrow_mut().as_mut() {
            f(g)
        }
    })
}

/// Before the game's `main`: where it draws. `w`, `h` in pixels.
#[no_mangle]
pub extern "C" fn quad_prepare(view: *mut std::ffi::c_void, w: i32, h: i32, scale: f32) {
    START.with(|s| *s.borrow_mut() = Some(Start { view: view as _, size: (w, h), scale }));
}
/// One picture.
#[no_mangle]
pub extern "C" fn quad_frame(w: i32, h: i32) {
    let changed = {
        let mut d = native_display().lock().unwrap();
        let c = (d.screen_width, d.screen_height) != (w, h);
        (d.screen_width, d.screen_height) = (w, h);
        c
    };
    // what the game asks from the window (mouse pointer, keyboard) means nothing here
    REQUESTS.with(|r| while r.borrow().as_ref().is_some_and(|r| r.try_recv().is_ok()) {});
    game(|g| {
        if changed {
            g.resize_event(w as f32, h as f32);
        }
        g.update();
        g.draw();
    });
}
/// phase: 0 down, 1 moved, 2 up, 3 cancelled; x, y in pixels
#[no_mangle]
pub extern "C" fn quad_touch(phase: i32, id: u64, x: f32, y: f32) {
    let p = [TouchPhase::Started, TouchPhase::Moved, TouchPhase::Ended, TouchPhase::Cancelled][phase.clamp(0, 3) as usize];
    game(|g| {
        g.touch_event(p, id, x, y);
        // a cancelled finger must also let go of the button it holds
        if p == TouchPhase::Cancelled {
            g.touch_event(TouchPhase::Ended, id, x, y);
        }
    });
}
/// The app goes to the background (true) or comes back.
#[no_mangle]
pub extern "C" fn quad_pause(on: bool) {
    game(|g| if on { g.window_minimized_event() } else { g.window_restored_event() });
}

pub fn log(message: &str) {
    unsafe { frameworks::NSLog(apple_util::str_to_nsstring(&message.replace('%', "%%"))) };
}
pub fn load_file<F: Fn(crate::fs::Response) + 'static>(_: &str, on_loaded: F) {
    on_loaded(Err(crate::fs::Error::IOSAssetNoSuchFile)); // everything is inside the program
}

pub unsafe fn run<F>(conf: Conf, f: F)
where
    F: 'static + FnOnce() -> Box<dyn EventHandler>,
{
    std::panic::set_hook(Box::new(|i| log(&format!("GAME ERROR {i}"))));
    let s = START.with(|s| s.borrow_mut().take()).expect("quad_prepare first");
    let (tx, rx) = mpsc::channel();
    REQUESTS.with(|r| *r.borrow_mut() = Some(rx));
    crate::set_display(NativeDisplayData {
        high_dpi: conf.high_dpi,
        dpi_scale: s.scale,
        gfx_api: AppleGfxApi::Metal,
        view: s.view,
        ..NativeDisplayData::new(s.size.0, s.size.1, tx, Box::new(NoClipboard))
    });
    let g = f();
    GAME.with(|x| *x.borrow_mut() = Some(g));
}
