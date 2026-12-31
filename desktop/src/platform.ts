export type ClientPlatform = "windows" | "macos" | "android";
// Status from Rust is authoritative. Before IPC responds, pick the native
// shell for this WebView without flashing Windows controls on other targets.
export const initialPlatform:ClientPlatform=/Android/i.test(navigator.userAgent)?"android":/Macintosh|Mac OS X/i.test(navigator.userAgent)?"macos":"windows";
document.documentElement.dataset.platform=initialPlatform;
