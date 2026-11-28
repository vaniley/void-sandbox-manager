use std::{
    ffi::{CStr, CString, c_char},
    process::ExitCode,
};

unsafe extern "C" {
    fn void_window() -> i32;
}

#[unsafe(no_mangle)]
unsafe extern "C" fn void_request(input: *const c_char) -> *mut c_char {
    // The C bridge passes a bounded NUL-terminated string that it owns for this call.
    let bytes = unsafe { CStr::from_ptr(input) }.to_bytes();
    let response = serde_json::from_slice(bytes)
        .map_err(void_core::Error::from)
        .and_then(void_core::dispatch);
    let message = match response {
        Ok(data) => serde_json::json!({ "data": data }),
        Err(error) => serde_json::json!({ "error": error.to_string() }),
    };
    CString::new(message.to_string())
        .expect("escaped JSON contains no raw NUL")
        .into_raw()
}

#[unsafe(no_mangle)]
unsafe extern "C" fn void_free(reply: *mut c_char) {
    drop(unsafe { CString::from_raw(reply) });
}

#[unsafe(no_mangle)]
unsafe extern "C" fn void_asset(asset: i32, length: *mut usize) -> *const u8 {
    let bytes: &[u8] = match asset {
        0 => include_bytes!("../ui/dist/index.html"),
        1 => include_bytes!("../ui/dist/app.js"),
        2 => include_bytes!("../ui/dist/app.css"),
        _ => return std::ptr::null(),
    };
    unsafe { *length = bytes.len() };
    bytes.as_ptr()
}

fn main() -> ExitCode {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [flag, id] if flag == "--void-runtime-worker" => {
            if void_core::run_worker(id.to_owned()).is_ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        [] => ExitCode::from(unsafe { void_window() } as u8),
        _ => {
            eprintln!("Usage: void-desktop");
            ExitCode::from(2)
        }
    }
}
