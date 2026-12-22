//! Pure greeting logic for the demo workspace.
//!
//! This crate is private to the workspace: it holds the behaviour, and the
//! public `demo` crate re-exports it as the shipped surface. That split keeps
//! internal crates free to change while the amalgam stays stable.

/// Format a greeting for `name`, falling back to `world` for a blank name.
pub fn greeting(name: &str) -> String {
    let who = name.trim();
    if who.is_empty() {
        String::from("Hello, world!")
    } else {
        format!("Hello, {who}!")
    }
}

/// Split a comma-separated name list, dropping blanks and surrounding space.
pub fn names(list: &str) -> Vec<String> {
    list.split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(String::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{greeting, names};

    #[test]
    fn greeting_names_the_caller() {
        assert_eq!(greeting("soldr"), "Hello, soldr!");
    }

    #[test]
    fn greeting_falls_back_to_world() {
        assert_eq!(greeting("   "), "Hello, world!");
    }

    #[test]
    fn names_drops_blank_fields() {
        assert_eq!(
            names("ada, , grace"),
            vec![String::from("ada"), String::from("grace")]
        );
    }
}
