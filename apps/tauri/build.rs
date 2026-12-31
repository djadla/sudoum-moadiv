fn main() {
    // 여기에 적은 명령만 권한이 만들어지고, capabilities에서 허용해야 화면이 부를 수 있다.
    let manifest = tauri_build::AppManifest::new().commands(&["get_app_info"]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("Tauri 빌드 설정을 읽지 못했다");
}
