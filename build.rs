use std::env;
use std::path::PathBuf;

fn main() {
    // system library is libdlt
    println!("cargo:rustc-link-lib=dlt");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    let wrapper_path = out_path.join("libdlt_static_wrapper.c");

    let bindings = bindgen::Builder::default()
        .header("src/libdlt_wrapper.h")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        // list of methods we use
        .allowlist_item("dlt_register_app")
        .allowlist_item("dlt_register_context")
        .allowlist_item("dlt_unregister_app")
        .allowlist_item("dlt_unregister_context")
        .allowlist_item("dlt_log_string")
        .allowlist_item("dlt_user_is_logLevel_enabled")
        // dlt_user_is_logLevel_enabled is a static inline function before DLT v2.18.11, so it needs
        // a wrapper to be callable
        .wrap_static_fns(true)
        .wrap_static_fns_path(&wrapper_path)
        // returned by the DLT library, which may be of another version than the header, so any value
        // must be valid; a Rust enum would be undefined behaviour for unknown values
        .newtype_enum("DltReturnValue")
        // only passed to the DLT library, so a Rust enum is fine
        .rustified_enum("DltLogLevelType")
        // the return value shall always be checked
        .must_use_type("DltReturnValue")
        // default for initialization of DltContext
        .derive_default(true)
        .generate()
        .expect("Unable to generate bindings");

    bindings
        .write_to_file(out_path.join("libdlt_bindings.rs"))
        .expect("Couldn't write bindings!");

    // only generated if the DLT header defines the function as static
    if wrapper_path.exists() {
        cc::Build::new()
            .file(&wrapper_path)
            // the wrapper includes the header by its path relative to the package
            .include(env::var("CARGO_MANIFEST_DIR").unwrap())
            .compile("dlt_log_static_wrapper");
    }
}
