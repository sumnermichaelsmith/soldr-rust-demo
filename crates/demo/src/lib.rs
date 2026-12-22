//! The shipped surface of the demo workspace.
//!
//! This is the "amalgam" crate: it re-exports behaviour from the private
//! crates so consumers (and the binary) depend on `demo`, not on internals.

pub use demo_core::{greeting, names};

/// Build the full salutation printed by the `demo` binary.
pub fn render(list: &str) -> String {
    let people = names(list);
    if people.is_empty() {
        return greeting("");
    }
    people
        .iter()
        .map(|name| greeting(name))
        .collect::<Vec<_>>()
        .join("\n")
}
