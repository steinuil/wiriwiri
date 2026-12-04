use std::{env, path::PathBuf};

fn main() {
    let out_path = PathBuf::from(env::var_os("OUT_DIR").unwrap());

    let lib = pkg_config::Config::new()
        .atleast_version("0.38")
        .probe("mpv")
        .expect("Unable to find mpv with pkg-config");

    bindgen::builder()
        .header("wrapper.h")
        .clang_args(
            lib.include_paths
                .iter()
                .map(|p| format!("-I{}", p.display())),
        )
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .allowlist_function("mpv_.*")
        .allowlist_type("mpv_.*")
        .allowlist_var("MPV_.*")
        .opaque_type("mpv_handle")
        .opaque_type("mpv_render_context")
        .prepend_enum_name(false)
        .derive_default(true)
        .impl_debug(true)
        .formatter(bindgen::Formatter::Prettyplease)
        .use_core()
        .generate()
        .expect("Unable to generate bindings")
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Unable to write bindings");
}
