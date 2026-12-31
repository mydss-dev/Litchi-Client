fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        cc::Build::new()
            .file("native/macos/system_proxy.m")
            .flag("-fobjc-arc")
            .compile("litchi_macos_proxy");
        for name in ["SystemConfiguration","Foundation","Security","CoreFoundation"] {
            println!("cargo:rustc-link-lib=framework={name}");
        }
        println!("cargo:rerun-if-changed=native/macos/system_proxy.m");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Reuse the existing audited WFP filters, not a second implementation.
        cc::Build::new()
            .cpp(true)
            .file("../../windows/runner/wfp_kill_switch.cpp")
            .file("native/wfp_bridge.cpp")
            .include("../../windows/runner")
            .flag_if_supported("/std:c++17")
            .compile("litchi_wfp");
        println!("cargo:rustc-link-lib=fwpuclnt");
        println!("cargo:rustc-link-lib=iphlpapi");
        println!("cargo:rerun-if-changed=../../windows/runner/wfp_kill_switch.cpp");
        println!("cargo:rerun-if-changed=../../windows/runner/wfp_kill_switch.h");
        println!("cargo:rerun-if-changed=native/wfp_bridge.cpp");
    }
}
