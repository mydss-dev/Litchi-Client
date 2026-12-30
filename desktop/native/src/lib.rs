//! The Windows desktop application owns config, trust, and the core lifecycle;
//! keep all passwords, subscription URLs, and node credentials out of WebView.
pub mod benefits;
pub mod commerce;
pub mod core;
pub mod exit_info;
#[cfg(windows)]
pub mod credentials;
pub mod panel;
pub mod profile;
pub mod security;
pub mod settings;
#[cfg(windows)]
pub mod startup;
pub mod support;
#[cfg(windows)]
pub mod system_proxy;
pub mod telegram;
pub mod traffic;
#[cfg(windows)]
pub mod tun;
pub mod update;
#[cfg(windows)]
pub mod wfp;

#[cfg(all(test, windows))]
#[path = "../tests/support/mod.rs"]
mod test_fixture;
