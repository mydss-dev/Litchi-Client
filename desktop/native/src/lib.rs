//! The Windows desktop application owns config, trust, and the core lifecycle;
//! keep all passwords, subscription URLs, and node credentials out of WebView.
pub mod core;
pub mod panel;
pub mod profile;
#[cfg(windows)]
pub mod system_proxy;
