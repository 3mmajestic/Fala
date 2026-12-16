fn main() {
    println!("cargo:rerun-if-changed=../assets/Fala.ico");
    #[cfg(windows)]
    if std::env::var_os("CARGO_FEATURE_GUI").is_some() {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("../assets/Fala.ico");
        resource.set("ProductName", "Fala");
        resource.set("FileDescription", "Fala native Rust desktop");
        resource.compile().expect("Embed Windows icon");
    }
}
