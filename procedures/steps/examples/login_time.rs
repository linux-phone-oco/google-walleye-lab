//! Boot-to-login of one run, read from its install.log (walleye_tries::login_time): `login_time --log FILE`. Read only; nothing is sent to a device.

use argenv_resolve::*;
use walleye_tries::login_time;

contract! {
    LOG: String = Input {
        key: "log",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("log") }),
        summary: "One run's install.log (image-install's).",
        ..Input::EMPTY
    };
}

fn main() {
    let r = Contract::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    let Some(log) = Contract::LOG.get_from(&r) else {
        eprintln!("usage: login_time --log FILE");
        std::process::exit(64);
    };
    let read = std::fs::read_to_string(&log)
        .map_err(|e| format!("{log}: {e}"))
        .and_then(|text| login_time::of(&text));
    match read {
        Ok(time) => print(&time),
        Err(why) => {
            eprintln!("login_time: {why}");
            std::process::exit(1);
        }
    }
}

fn print(time: &login_time::LoginTime) {
    println!(
        "switch_root to the first ssh answer: {:.1} s (the host's clock; ssh is tried every few seconds)",
        time.first_answer_s
    );
    match time.sshd {
        Some(sshd) => println!(
            "switch_root to the sshd listener: {:.1} s (sshd at {:.1} s of kernel time, switch_root at {:.1} s)",
            sshd.after_switch_root_s(),
            sshd.started_s,
            sshd.switch_root_s
        ),
        None => println!("switch_root to the sshd listener: not read (the log has no `reading login` line)"),
    }
}
