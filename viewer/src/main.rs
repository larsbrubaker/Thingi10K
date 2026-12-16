#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), agg_gui_shell::ShellError> {
    thingi10k_native::run()
}
#[cfg(target_arch = "wasm32")]
fn main() {}
