fn main() {
    println!("cargo:rerun-if-changed=../index.html");
    println!("cargo:rerun-if-changed=bridge.js");
    #[cfg(feature = "gui")]
    {
        let html = std::fs::read_to_string("../index.html").expect("Read Fala interface");
        let bridge = std::fs::read_to_string("bridge.js").expect("Read Rust bridge");
        let html = html.replace("</html>", &format!("<script>{bridge}</script></html>"));
        std::fs::create_dir_all("dist").expect("Create frontend directory");
        std::fs::write("dist/index.html", html).expect("Write frontend");
        tauri_build::build();
    }
}
