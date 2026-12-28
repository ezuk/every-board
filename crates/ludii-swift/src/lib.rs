//! iPhone adapter for the shared engine: five C functions that `ios/LudiiEngine` wraps for Swift.
//!
//! Commands and answers are JSON in UTF-8. `include/ludii.h` describes the same functions in C.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::slice;
use std::sync::{Mutex, PoisonError};

use ludii_app::engine::{Engine, Stopper, broken};

/// An engine that can be stopped from another thread while it works.
#[derive(Debug)]
pub struct Handle {
    engine: Mutex<Engine>,
    stopper: Stopper,
}

/// Bytes that belong to the caller until they go to [`ludii_bytes_free`].
#[repr(C)]
#[derive(Debug)]
pub struct Bytes {
    /// The first byte. Null if there are none.
    pub start: *mut u8,
    /// How many there are.
    pub length: usize,
}

impl From<String> for Bytes {
    fn from(text: String) -> Self {
        let bytes = Box::leak(text.into_bytes().into_boxed_slice());
        Self { start: bytes.as_mut_ptr(), length: bytes.len() }
    }
}

/// The bytes that Swift lends for the length of a call.
///
/// # Safety
///
/// `start` is null, or `length` bytes from there on can be read and stay as they are for `'a`.
unsafe fn lent<'a>(start: *const u8, length: usize) -> &'a [u8] {
    if start.is_null() {
        return &[];
    }
    // SAFETY: the caller promises exactly this.
    unsafe { slice::from_raw_parts(start, length) }
}

/// Reads the file with all games. Returns null if it cannot be read, and then `error` says why.
///
/// # Safety
///
/// `pack` points to `length` readable bytes and `error` to a place for a [`Bytes`]. The bytes in
/// `error` have to be freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ludii_engine_new(
    pack: *const u8,
    length: usize,
    error: *mut Bytes,
) -> *mut Handle {
    // SAFETY: promised by the caller.
    let pack = unsafe { lent(pack, length) };
    let made = catch_unwind(|| Engine::new(pack).map_err(|error| error.to_string()));
    let (handle, why) = match made.unwrap_or_else(|_| Err("The engine failed".to_owned())) {
        Ok(engine) => {
            let stopper = engine.stopper();
            let handle = Handle { engine: Mutex::new(engine), stopper };
            (Box::into_raw(Box::new(handle)), String::new())
        }
        Err(why) => (std::ptr::null_mut(), why),
    };
    // SAFETY: promised by the caller. Nothing is read from there.
    unsafe { error.write(why.into()) };
    handle
}

/// Carries out one command and returns the answer. If the engine fails, the answer says so, and the
/// engine can still be used.
///
/// # Safety
///
/// `engine` came from [`ludii_engine_new`] and has not been freed. `request` points to `length`
/// readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ludii_engine_answer(
    engine: *const Handle,
    request: *const u8,
    length: usize,
) -> Bytes {
    // SAFETY: promised by the caller.
    let (handle, request) = unsafe { (&*engine, lent(request, length)) };
    let request = String::from_utf8_lossy(request);
    let mut engine = handle.engine.lock().unwrap_or_else(PoisonError::into_inner);
    let answer = catch_unwind(AssertUnwindSafe(|| engine.answer(&request)));
    answer.unwrap_or_else(|_| broken(&request)).into()
}

/// Stops the command that is being carried out. This may be called from any thread.
///
/// # Safety
///
/// `engine` came from [`ludii_engine_new`] and has not been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ludii_engine_stop(engine: *const Handle) {
    // SAFETY: promised by the caller.
    unsafe { &*engine }.stopper.stop();
}

/// Frees an engine.
///
/// # Safety
///
/// `engine` came from [`ludii_engine_new`], and nothing uses it any more.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ludii_engine_free(engine: *mut Handle) {
    if !engine.is_null() {
        // SAFETY: the pointer came from `Box::into_raw`, and this is the last use of it.
        drop(unsafe { Box::from_raw(engine) });
    }
}

/// Only an engine built for the all-games test has this, so that a build can tell the two apart.
#[cfg(feature = "testing")]
#[unsafe(no_mangle)]
pub extern "C" fn ludii_engine_for_testing() {}

/// Frees bytes that another function returned.
///
/// # Safety
///
/// `bytes` came from this library and has not been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ludii_bytes_free(bytes: Bytes) {
    if !bytes.start.is_null() {
        // SAFETY: `Bytes` is only made from a boxed slice of exactly this length.
        drop(unsafe {
            Box::from_raw(std::ptr::slice_from_raw_parts_mut(bytes.start, bytes.length))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(bytes: Bytes) -> String {
        // SAFETY: the bytes were just returned by the library.
        let text = unsafe { lent(bytes.start, bytes.length) };
        let text = String::from_utf8(text.to_vec()).expect("text");
        // SAFETY: the same, and this is their last use.
        unsafe { ludii_bytes_free(bytes) };
        text
    }

    /// Sends one command to an engine made by `ludii_engine_new`.
    unsafe fn ask(engine: *const Handle, command: &str) -> String {
        // SAFETY: the engine is alive, and the command outlives the call.
        unsafe { text(ludii_engine_answer(engine, command.as_ptr(), command.len())) }
    }

    #[test]
    fn a_panic_is_caught_and_the_engine_goes_on() {
        let pack = br#"{"version":1,"origin":"test","definitions":[],"games":[]}"#;
        let mut error = Bytes { start: std::ptr::null_mut(), length: 0 };
        // SAFETY: every pointer is to something that lives here, and each is freed once.
        unsafe {
            let engine = ludii_engine_new(pack.as_ptr(), pack.len(), &raw mut error);
            assert_eq!(text(error), "");
            let armed = ask(engine, r#"{"v":1,"request":1,"op":"panic","later":true}"#);
            assert!(armed.contains(r#""ok":true"#), "{armed}");
            for (request, command) in [(2, "hello"), (3, "panic")] {
                let command = format!(r#"{{"v":1,"request":{request},"op":"{command}"}}"#);
                let broken = ask(engine, &command);
                let expected =
                    format!(r#""request":{request},"ok":false,"error":{{"kind":"broken""#);
                assert!(broken.contains(&expected), "{broken}");
                let after = ask(engine, r#"{"v":1,"request":4,"op":"hello"}"#);
                assert!(after.contains(r#""ok":true"#), "{after}");
            }
            ludii_engine_free(engine);
        }
    }

    #[test]
    fn answers_and_reports_failures() {
        let pack = br#"{"version":1,"origin":"test","definitions":[],"games":[]}"#;
        let mut error = Bytes { start: std::ptr::null_mut(), length: 0 };
        // SAFETY: every pointer is to something that lives here, and each is freed once.
        unsafe {
            let engine = ludii_engine_new(pack.as_ptr(), pack.len(), &raw mut error);
            assert_eq!(text(error), "");
            ludii_engine_stop(engine);
            let request = br#"{"v":1,"request":7,"op":"hello"}"#;
            let answer = text(ludii_engine_answer(engine, request.as_ptr(), request.len()));
            assert!(answer.contains(r#""ok":true"#), "{answer}");
            let answer = text(ludii_engine_answer(engine, std::ptr::null(), 0));
            assert!(answer.contains(r#""ok":false"#), "{answer}");
            ludii_engine_free(engine);
            let mut error = Bytes { start: std::ptr::null_mut(), length: 0 };
            assert!(ludii_engine_new(std::ptr::null(), 0, &raw mut error).is_null());
            assert!(text(error).contains("cannot be read"));
        }
    }
}
