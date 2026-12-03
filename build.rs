use std::env;
use std::path::PathBuf;

fn main() {
    // system library is libdlt
    println!("cargo:rustc-link-lib=dlt");

    let bindings = bindgen::Builder::default()
        .header("src/libdlt_wrapper.h")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        // list of methods we use
        .allowlist_item("dlt_register_app")
        .allowlist_item("dlt_register_context")
        .allowlist_item("dlt_unregister_app")
        .allowlist_item("dlt_unregister_context")
        .allowlist_item("dlt_user_log_write_start")
        .allowlist_item("dlt_user_log_write_utf8_string")
        .allowlist_item("dlt_user_log_write_finish")
        .allowlist_item("dlt_user_log_resend_buffer")
        // returned by the DLT library, which may be of another version than the header, so any value
        // must be valid; a Rust enum would be undefined behaviour for unknown values
        .newtype_enum("DltReturnValue")
        // only passed to the DLT library, so a Rust enum is fine
        .rustified_enum("DltLogLevelType")
        // field of DltContextData, which is written by the DLT library
        .newtype_enum("DltTimestampType")
        // the return value shall always be checked
        .must_use_type("DltReturnValue")
        // default for initialization of DltContext and DltContextData
        .derive_default(true)
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("libdlt_bindings.rs"))
        .expect("Couldn't write bindings!");
}
