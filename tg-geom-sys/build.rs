fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=tg/tg.h");
    println!("cargo:rerun-if-changed=tg/tg.c");

    let mut cc = cc::Build::new();
    if !cfg!(feature = "atomics") {
        cc.define("TG_NOATOMICS", None);
    }

    cc.file("tg/tg.c").compile("tg");

    let bindings = bindgen::Builder::default()
        .header("tg/tg.h")
        .ctypes_prefix("libc")
        .use_core()
        .generate_comments(false)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Unable to generate bindings");

    let out_path = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}
