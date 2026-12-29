fn main() {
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
