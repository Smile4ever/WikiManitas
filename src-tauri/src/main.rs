// Without an empty console window, also in the quick build. Only `tauri dev` (cfg `dev`) keeps one.
#![cfg_attr(not(dev), windows_subsystem = "windows")]
fn main() {
    let mut args = std::env::args_os().skip(1);
    let first = args.next().unwrap_or_default();
    #[cfg(desktop)]
    if first == wikimanitas_lib::extensions::engine::ARGUMENT {
        return wikimanitas_lib::extensions::engine::serve();
    }
    if first == wikimanitas_lib::archive::ARGUMENT {
        let mut file = || args.next().map(std::path::PathBuf::from);
        return wikimanitas_lib::aitools::serve(file().as_deref(), file().as_deref());
    }
    wikimanitas_lib::run()
}
