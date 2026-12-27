fn main() {
    #[cfg(windows)]
    {
        // Deep unoptimized GPUI builder calls exceed the default MSVC debug stack.
        if cfg!(target_env = "msvc") {
            println!("cargo:rustc-link-arg=/STACK:8388608");
        }
        println!("cargo:rerun-if-changed=gambit.ico");
        tauri_winres::WindowsResource::new()
            .set_icon("gambit.ico")
            .set("ProductName", "Гамбит")
            .set("FileDescription", "Гамбит — шахматы с тренером")
            .compile()
            .expect("Windows application resources");
    }
}
