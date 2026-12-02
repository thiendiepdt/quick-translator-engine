fn main() {
    // Manifest Common Controls v6 (y hệt manifest mặc định của tauri-build) nhúng bằng link-arg cho MỌI target — cả
    // file test `cargo test`, không chỉ exe. Icon khay (feature tray-icon) gọi LoadIconMetric, hàm chỉ có ở comctl32 v6:
    // thiếu manifest thì file test chết ngay lúc nạp (STATUS_ENTRYPOINT_NOT_FOUND).
    let windows = tauri_build::WindowsAttributes::new_without_app_manifest();
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows)).expect("tauri-build");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let manifest = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("windows-app-manifest.xml");
        println!("cargo:rerun-if-changed=windows-app-manifest.xml");
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
    }
}
