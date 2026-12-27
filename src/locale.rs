//! The app has one UI and one engine worker. Both read the same language.
use std::sync::atomic::{AtomicBool, Ordering};
static ENGLISH: AtomicBool = AtomicBool::new(false);
pub fn set(english: bool) {
    ENGLISH.store(english, Ordering::Relaxed);
}
pub fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}
macro_rules! tr {
    ($ru:literal, $en:literal $(,)?) => {
        if $crate::locale::english() { $en } else { $ru }
    };
}
// Keep Rust's format string checks in both languages.
macro_rules! tr_format {
    ($ru:literal, $en:literal $($args:tt)*) => {
        if $crate::locale::english() {
            format!($en $($args)*)
        } else {
            format!($ru $($args)*)
        }
    };
}
