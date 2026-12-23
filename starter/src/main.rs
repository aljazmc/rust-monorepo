//! The starter app: greets the name it is given, on whichever target it runs.
//!
//! ```text
//! ./starter Ada          # Hello, Ada! (gnu)
//! ./starter --version    # starter 1.0.0
//! ```

use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--version") {
        println!("starter {}", starter::version());
    } else {
        println!("{} ({})", starter::greet(&args.join(" ")), starter::target());
    }
}
