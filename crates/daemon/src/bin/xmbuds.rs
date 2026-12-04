//! `xmbuds`: command-line client. `status` and `watch` read the daemon's
//! `status.json`; they never touch the buds. (`set` arrives with m3.)
//!
//! Behaviour after `pods status` / `pods watch` in superultrainc/pods @
//! `661ebdd` (`crates/cli`, MIT); the code is ours.

use std::process::ExitCode;
use std::time::Duration;

use xmbuds_daemon::cli;
use xmbuds_daemon::state_file::default_path;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(path) = default_path() else {
        eprintln!("xmbuds: neither XDG_STATE_HOME nor HOME is usable");
        return ExitCode::FAILURE;
    };
    match args.first().map(String::as_str) {
        Some("status") => match cli::read(&path) {
            Ok(Some(line)) => {
                let out = if args.iter().any(|a| a == "--json") {
                    Ok(line)
                } else {
                    cli::pretty(&line)
                };
                match out {
                    Ok(s) => {
                        println!("{s}");
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("xmbuds: {} is not valid JSON: {e}", path.display());
                        ExitCode::FAILURE
                    }
                }
            }
            Ok(None) => {
                eprintln!(
                    "xmbuds: the daemon is not running ({} is absent)",
                    path.display()
                );
                ExitCode::FAILURE
            }
            Err(e) => {
                eprintln!("xmbuds: cannot read {}: {e}", path.display());
                ExitCode::FAILURE
            }
        },
        Some("watch") => {
            cli::watch(&path, Duration::from_millis(250), |line| {
                println!("{line}");
                true
            });
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("usage: xmbuds status [--json] | xmbuds watch");
            ExitCode::from(2)
        }
    }
}
