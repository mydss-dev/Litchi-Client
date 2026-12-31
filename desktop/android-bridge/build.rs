fn main() {
    // No webview commands: raw core configs and saved credentials are Rust-only.
    tauri_plugin::Builder::new(&[])
        .android_path("android")
        .build();
}
