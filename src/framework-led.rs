// Runs as setuid root, so keep this minimal:
// validate the color, clear the environment, and exec ectool.

use std::os::unix::process::CommandExt;
use std::process::{exit, Command};

const ECTOOL: &str = "@ectool@";
const COLORS: &[&str] = &["off", "red", "green", "yellow", "white", "amber"];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, color] = args.as_slice() else {
        eprintln!("usage: framework-led <color>");
        exit(1);
    };
    if !COLORS.contains(&color.as_str()) {
        eprintln!("framework-led: invalid color '{color}'");
        exit(1);
    }
    let err = Command::new(ECTOOL)
        .args(["led", "power", color])
        .env_clear()
        .exec();
    eprintln!("framework-led: {err}");
    exit(1);
}
