//! Issue #125: "follow the system" reads the language of the environment. Alone in its binary: the
//! system language is read once per process.

use apple2_config::settings::Language;
use apple2_rust_shell::lang::{self, Lang};

#[test]
fn system_follows_the_language_of_the_environment() {
    std::env::remove_var("LANGUAGE");
    std::env::set_var("LC_ALL", "pt_BR.UTF-8");
    lang::apply(Language::System);
    assert_eq!(lang::current(), Lang::Pt);
    lang::apply(Language::English);
    assert_eq!(lang::current(), Lang::En);
    lang::apply(Language::System);
    assert_eq!(lang::current(), Lang::Pt);
}
