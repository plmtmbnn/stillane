fn main() {
    slint_build::compile("ui/main.slint").expect("compile Stillane UI");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=ui/stillane.ico");
        winresource::WindowsResource::new()
            .set_icon("ui/stillane.ico")
            .compile()
            .expect("embed Stillane Windows icon");
    }
}
