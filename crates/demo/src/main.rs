//! `demo` — greet everyone you name, or the world.
//!
//! Usage:
//!     demo                 # Hello, world!
//!     demo ada grace       # Hello, ada!
//!                          # Hello, grace!
//!                          # But who is ada?
//!     demo "ada, grace"    # same, comma separated

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let list = if args.is_empty() {
        String::new()
    } else {
        args.join(",")
    };

    println!("{}", demo::render(&list));
    ExitCode::SUCCESS
}
