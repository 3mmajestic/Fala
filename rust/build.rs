fn main() {
    println!("cargo:rerun-if-changed=../assets/Fala.ico");
    println!("cargo:rerun-if-changed=../LICENSE");
    println!("cargo:rerun-if-env-changed=FALA_NOTICE_BUNDLE");
    let out=std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let destination=out.join("fala-notices.json");
    if std::env::var_os("CARGO_FEATURE_GUI").is_some() {
        if let Some(source)=std::env::var_os("FALA_NOTICE_BUNDLE") {
            let path=std::path::PathBuf::from(source);
            println!("cargo:rerun-if-changed={}",path.display());
            std::fs::copy(&path,&destination).expect("Copy generated third-party notices");
        } else {
            // A plain cargo run is a development build, not a release package.
            std::fs::write(&destination,"[]").expect("Write development notice marker");
        }
    } else {
        std::fs::write(&destination,"[]").expect("Write CLI notice marker");
    }
    #[cfg(windows)]
    if std::env::var_os("CARGO_FEATURE_GUI").is_some() {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("../assets/Fala.ico");
        resource.set("ProductName", "Fala");
        resource.set("FileDescription", "Fala native Rust desktop");
        resource.compile().expect("Embed Windows icon");
    }
}
