//! Small macros for the whole crate. `lib.rs` loads this file first, so that every module can use them.

/// A regular expression that is compiled once, at its first use: `lazy!(NAME, r"pattern");`.
macro_rules! lazy {
    ($name:ident, $pattern:expr) => {
        static $name: std::sync::LazyLock<regex::Regex> =
            std::sync::LazyLock::new(|| regex::Regex::new($pattern).unwrap());
    };
}
