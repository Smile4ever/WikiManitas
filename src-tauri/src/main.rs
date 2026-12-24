#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() {
    let mut args = std::env::args_os().skip(1);
    if args
        .next()
        .is_some_and(|a| a == wikimanitas_lib::archive::ARGUMENT)
    {
        return wikimanitas_lib::archive::serve(
            args.next().map(std::path::PathBuf::from).as_deref(),
        );
    }
    wikimanitas_lib::run()
}
