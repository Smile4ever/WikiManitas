#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() {
    let mut args = std::env::args_os().skip(1);
    let first = args.next().unwrap_or_default();
    #[cfg(desktop)]
    if first == wikimanitas_lib::extensions::engine::ARGUMENT {
        return wikimanitas_lib::extensions::engine::serve();
    }
    if first == wikimanitas_lib::archive::ARGUMENT {
        return wikimanitas_lib::archive::serve(
            args.next().map(std::path::PathBuf::from).as_deref(),
        );
    }
    wikimanitas_lib::run()
}
