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

/// The closing line the demo prints once at least one name was given.
///
/// Returns `None` for an empty list, so a caller that greeted the world adds
/// nothing. Only the first name is repeated, however many were supplied.
pub fn follow_up(people: &[String]) -> Option<String> {
    people.first().map(|first| format!("But who is {first}?"))
}

#[cfg(test)]
mod tests {
    use super::{follow_up, greeting, names};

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

    #[test]
    fn follow_up_repeats_only_the_first_name() {
        assert_eq!(
            follow_up(&names("ada, grace")),
            Some(String::from("But who is ada?")),
        );
    }

    #[test]
    fn follow_up_is_silent_without_names() {
        assert_eq!(follow_up(&names("  ,  ")), None);
    }
}
