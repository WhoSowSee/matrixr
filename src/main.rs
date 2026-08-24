use std::env;
use std::process;

use matrixr::app::run;
use matrixr::config::{StartupAction, parse_args, usage_text, version_text};

fn main() {
    match parse_args(env::args()) {
        Ok(StartupAction::PrintUsage) => {
            print!("{}", usage_text("matrixr"));
        }
        Ok(StartupAction::PrintVersion) => {
            print!("{}", version_text());
        }
        Ok(StartupAction::Run(config)) => {
            if let Err(err) = run(config) {
                eprintln!("matrixr: {err}");
                process::exit(1);
            }
        }
        Err(err) => {
            eprintln!("matrixr: {err}");
            eprintln!("{}", usage_text("matrixr"));
            process::exit(2);
        }
    }
}
