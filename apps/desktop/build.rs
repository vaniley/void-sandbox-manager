fn main() {
    let webkit = pkg_config::Config::new()
        .atleast_version("2.40")
        .probe("webkit2gtk-4.1")
        .expect("Install GTK 3 and WebKitGTK 4.1 development files");
    let mut compiler = cc::Build::new();
    compiler.file("src/window.c").flag("-std=c11");
    for path in webkit.include_paths {
        compiler.include(path);
    }
    compiler.compile("void_window");
    println!("cargo:rerun-if-changed=src/window.c");
    println!("cargo:rerun-if-changed=ui/dist");
}
