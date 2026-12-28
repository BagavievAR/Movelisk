//! Development entry point. Desktop integration starts with the prototype.

use std::env;
use std::process::ExitCode;

const HELP: &str = "Movelisk host (development build)
Usage: movelisk-host [--help | --version]

Wallpaper playback is not available in this build.";

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    match (args.next(), args.next()) {
        (None, _) => println!("{HELP}"),
        (Some(arg), None) if arg == "--help" || arg == "-h" => println!("{HELP}"),
        (Some(arg), None) if arg == "--version" || arg == "-V" => {
            println!("Movelisk {}", movelisk_core::VERSION);
        }
        _ => {
            eprintln!("Invalid arguments. Run movelisk-host --help for usage.");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
