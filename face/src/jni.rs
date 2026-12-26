//! The door the Android app calls (class `ai.babydroid.Face`): four functions on a handle. No `jni` crate: the three entries of the function table this needs are called by index, and `tests/jni_table.rs` checks the indexes
//! against the NDK's own jni.h. A panic never crosses the door (it is caught and answered as an error code).
use crate::{parse_mood, Screen};
use std::ffi::{c_char, c_void, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Mutex;

pub const GET_STRING_UTF_CHARS: usize = 169;
pub const RELEASE_STRING_UTF_CHARS: usize = 170;
pub const SET_BYTE_ARRAY_REGION: usize = 208;

#[repr(C)] pub struct Env { table: *const *const c_void }
type GetStringUtfChars = unsafe extern "system" fn(*mut Env, *mut c_void, *mut u8) -> *const c_char;
type ReleaseStringUtfChars = unsafe extern "system" fn(*mut Env, *mut c_void, *const c_char);
type SetByteArrayRegion = unsafe extern "system" fn(*mut Env, *mut c_void, i32, i32, *const u8);
unsafe fn entry<T: Copy>(env: *mut Env, i: usize) -> T { std::mem::transmute_copy(&*(*env).table.add(i)) }

struct State { screen: Screen }
type Handle = Mutex<State>;
unsafe fn state<'a>(h: i64) -> Option<&'a Handle> { (h as *const Handle).as_ref() }

/// a new screen of `cols` by `rows` cells (status bar, canvas with the face, subtitle: screen.rs): a handle, or 0 when the grid is too small (the reason is not returned: the app shows its own)
#[no_mangle] pub extern "system" fn Java_ai_babydroid_Face_nativeNew(_env: *mut Env, _cls: *mut c_void, cols: i32, rows: i32) -> i64 {
    catch_unwind(|| match Screen::new(cols.max(0) as usize, rows.max(0) as usize) {
        Ok(screen) => Box::into_raw(Box::new(Mutex::new(State { screen }))) as i64,
        Err(_) => 0,
    }).unwrap_or(0)
}

/// the seat's `mood_file` text; null, or a text that is not a mood file, goes back to the demo. 0 when it was read, 1 when not, -1 on a bad handle
#[no_mangle] pub extern "system" fn Java_ai_babydroid_Face_nativeSetMood(env: *mut Env, _cls: *mut c_void, handle: i64, text: *mut c_void) -> i32 {
    catch_unwind(AssertUnwindSafe(|| unsafe {
        let Some(h) = state(handle) else { return -1 };
        let mood = if text.is_null() { None } else {
            let get: GetStringUtfChars = entry(env, GET_STRING_UTF_CHARS); let rel: ReleaseStringUtfChars = entry(env, RELEASE_STRING_UTF_CHARS);
            let p = get(env, text, std::ptr::null_mut()); if p.is_null() { return 1 }
            let m = CStr::from_ptr(p).to_str().ok().and_then(|s| parse_mood(s).ok()); rel(env, text, p); m
        };
        let ok = mood.is_some() || text.is_null(); h.lock().unwrap().screen.set_mood(mood); if ok { 0 } else { 1 }
    })).unwrap_or(-1)
}

/// the screen turned or resized to `cols` by `rows`, the mood kept: 0, or 1 when the size is too small to draw (the old grid stays), -1 on a bad handle
#[no_mangle] pub extern "system" fn Java_ai_babydroid_Face_nativeResize(_env: *mut Env, _cls: *mut c_void, handle: i64, cols: i32, rows: i32) -> i32 {
    catch_unwind(AssertUnwindSafe(|| unsafe { let Some(h) = state(handle) else { return -1 }; if h.lock().unwrap().screen.resize(cols.max(0) as usize, rows.max(0) as usize).is_ok() { 0 } else { 1 } })).unwrap_or(-1)
}

/// draws the frame at `t_ms` milliseconds into `out` (a byte array of the whole screen, cols * rows: see `Rendered`); the result is bit 0 = the seat is paused, or -1 on an error
#[no_mangle] pub extern "system" fn Java_ai_babydroid_Face_nativeRender(env: *mut Env, _cls: *mut c_void, handle: i64, t_ms: i64, out: *mut c_void) -> i32 {
    catch_unwind(AssertUnwindSafe(|| unsafe {
        let Some(h) = state(handle) else { return -1 };
        let st = h.lock().unwrap();
        let r = st.screen.render(t_ms as f64 / 1000.0);
        let set: SetByteArrayRegion = entry(env, SET_BYTE_ARRAY_REGION); set(env, out, 0, r.bytes.len() as i32, r.bytes.as_ptr());
        r.paused as i32
    })).unwrap_or(-1)
}

#[no_mangle] pub extern "system" fn Java_ai_babydroid_Face_nativeFree(_env: *mut Env, _cls: *mut c_void, handle: i64) {
    if handle != 0 { let _ = catch_unwind(|| unsafe { drop(Box::from_raw(handle as *mut Handle)) }); }
}
