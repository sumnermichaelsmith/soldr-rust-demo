//! The shipped surface of the demo workspace.
//!
//! This is the "amalgam" crate: it re-exports behaviour from the private
//! crates so consumers (and the binary) depend on `demo`, not on internals.

pub use demo_core::{follow_up, greeting, names};

/// Build the full salutation printed by the `demo` binary.
///
/// One `Hello, <name>!` line per name, then the `But who is <first>?` follow-up
/// when at least one name was given. A blank list falls back to `Hello, world!`
/// with no follow-up.
pub fn render(list: &str) -> String {
    let people = names(list);
    if people.is_empty() {
        return greeting("");
    }
    let mut lines: Vec<String> = people.iter().map(|name| greeting(name)).collect();
    if let Some(extra) = follow_up(&people) {
        lines.push(extra);
    }
    lines.join("\n")
}
