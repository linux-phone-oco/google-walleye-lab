//! The host's side of the USB gadget proof, one line for the author to run with sudo (item walleye-debian-12-gate-from-ram, step (a)): `walleye_tries::usb_suspend`.
//! It writes under /sys for walleye on the named port and nothing else, puts everything back also on Ctrl-C, the quit key, a hang-up or a term, and prints one line
//! at its end, some minutes at most.
//! Exit 0 the link answered after the sequence, 1 it did not, 2 nothing was measured, 64 a wrong call.

use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

use argenv_resolve::InputResolveExt;
use signal_hook::consts::{SIGHUP, SIGINT, SIGQUIT, SIGTERM};
use walleye_tries::usb_suspend::{run, Sys, Timing, Walleye};

mod cli {
    use argenv_resolve::*;

    contract! {
        DEVICE: String = Input {
            key: "device",
            ty: Type::String,
            arg: Some(Arg { value_name: "FILE", ..Arg::long("device") }),
            summary: "walleye's device.toml: its gadget's usb_id and serial and the root shell's address and port (required).",
            ..Input::EMPTY
        };

        PORT: String = Input {
            key: "port",
            ty: Type::String,
            arg: Some(Arg { value_name: "PORT", ..Arg::long("port") }),
            summary: "the USB port walleye is on, as sysfs names it (3-1). Anything but walleye there is refused (required).",
            ..Input::EMPTY
        };
    }
}
use cli::Contract as C;

fn main() {
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    let (Some(device), Some(port)) = (C::DEVICE.get_from(&r), C::PORT.get_from(&r)) else {
        eprintln!("usage: walleye-usb-suspend --device DEVICE_TOML --port PORT (with sudo)");
        std::process::exit(64);
    };
    let walleye = match std::fs::read_to_string(&device)
        .map_err(|e| format!("{device}: {e}"))
        .and_then(|text| Walleye::declared(&text))
    {
        Ok(walleye) => walleye,
        Err(why) => {
            eprintln!("walleye-usb-suspend: {why}");
            std::process::exit(64);
        }
    };
    // every signal that would end the run only marks it: the port is put back first
    let cut = Arc::new(AtomicBool::new(false));
    for signal in [SIGINT, SIGTERM, SIGHUP, SIGQUIT] {
        signal_hook::flag::register(signal, cut.clone()).expect("the signal handler");
    }
    let door = SocketAddr::V4(walleye.door);
    let sys = Sys {
        root: PathBuf::from("/sys"),
        after_write: &|_, _| {},
    };
    let outcome = run(&sys, &walleye, &port, Timing::default(), &cut, &|| {
        TcpStream::connect_timeout(&door, Duration::from_secs(1)).is_ok()
    });
    println!("{}", outcome.line);
    std::process::exit(outcome.code.into());
}
