fn main() {
    #[cfg(target_os = "android")]
    litchi_android_lib::run();
}
