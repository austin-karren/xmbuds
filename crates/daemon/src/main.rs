//! `xmbudsd`: the one daemon every desktop frontend reads from.
//!
//! `xmbudsd [--fake <connected|lc3|busy|away>] [--device <MAC>]`. Without
//! `--fake` (a build with `--features fake`) it opens the real buds over RFCOMM. Reads only.

use std::process::ExitCode;

#[cfg(feature = "fake")]
use xmbuds_daemon::fake_transport::{FakeTransport, Scenario};
use xmbuds_daemon::rfcomm::RfcommTransport;
use xmbuds_daemon::session::{Options, run};
use xmbuds_daemon::state_file::{StateFile, default_path};

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    #[cfg(feature = "fake")]
    let mut fake = None;
    let mut device = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            #[cfg(feature = "fake")]
            "--fake" => {
                let v = args.next().unwrap_or_default();
                let Some(s) = Scenario::parse(&v) else {
                    eprintln!("xmbudsd: --fake takes connected, lc3, busy or away");
                    return ExitCode::from(2);
                };
                fake = Some(s);
            }
            "--device" => device = args.next(),
            "-h" | "--help" => {
                println!("usage: xmbudsd [--fake connected|lc3|busy|away] [--device <MAC>]");
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("xmbudsd: unknown argument {other}");
                return ExitCode::from(2);
            }
        }
    }
    let Some(path) = default_path() else {
        eprintln!("xmbudsd: neither XDG_STATE_HOME nor HOME is usable");
        return ExitCode::FAILURE;
    };
    let mut file = StateFile::new(path);
    let shutdown = async {
        use tokio::signal::unix::{SignalKind, signal};
        let (Ok(mut term), Ok(mut int)) = (
            signal(SignalKind::terminate()),
            signal(SignalKind::interrupt()),
        ) else {
            return std::future::pending().await;
        };
        tokio::select! { _ = term.recv() => {}, _ = int.recv() => {} }
    };
    #[cfg(feature = "fake")]
    if let Some(s) = fake {
        run(
            FakeTransport::new(s),
            &mut file,
            Options::default(),
            shutdown,
        )
        .await;
        return ExitCode::SUCCESS;
    }
    {
        let target = match device.map(|d| d.parse()).transpose() {
            Ok(t) => t,
            Err(e) => {
                eprintln!("xmbudsd: bad --device: {e}");
                return ExitCode::from(2);
            }
        };
        run(
            RfcommTransport::new(target),
            &mut file,
            Options::default(),
            shutdown,
        )
        .await;
    }
    ExitCode::SUCCESS
}
