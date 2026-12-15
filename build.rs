fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=Cargo.toml");
    winresource::WindowsResource::new()
        .set_icon("assets/icon.ico")
        .set("ProductName", "ECH0_FRAME")
        .set("FileDescription", "ECH0_FRAME — Temporal Compositor")
        .set("OriginalFilename", "ech0_frame.exe")
        .set("FileVersion", env!("CARGO_PKG_VERSION"))
        .set("ProductVersion", env!("CARGO_PKG_VERSION"))
        .compile()
        .expect("Windows SDK required to embed the application icon");
}
