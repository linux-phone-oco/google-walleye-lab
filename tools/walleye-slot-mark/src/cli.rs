//! walleye-slot-mark's invocation surface, declared once with argenv.

use argenv_resolve::*;

use crate::reads::Judge;

contract! {
    commands Command {
        Mark => MARK = "mark", "On the phone, as its own unit: check, mark slot a successful once, judge (plan S8).";
        Restart => RESTART = "restart", "On the phone, after the restart from slot a: judge the tables against the mark's after-dumps (plan S9).";
        Dump => DUMP = "dump", "Read the six disks' GPT dumps into a file.";
        Check => CHECK = "check", "Judge one dump file: the six tables whole, copies equal, the 16 pairs on sda; names the slot bits the copies differ in (plan S2 b).";
        Judge_ => JUDGE = "judge", "Judge two dump files: flash (plan S4), mark (S8) or restart (S9).";
    }

    DISKS: String, Command = Input {
        key: "disks",
        ty: Type::String,
        subcommands: &[Command::Mark, Command::Restart, Command::Dump],
        arg: Some(Arg { value_name: "DIR", ..Arg::long("disks") }),
        summary: "Where sda to sdf are (default /dev; Android has them in /dev/block).",
        ..Input::EMPTY
    };

    DIR: String, Command = Input {
        key: "dir",
        ty: Type::String,
        subcommands: &[Command::Mark],
        arg: Some(Arg { value_name: "DIR", ..Arg::long("dir") }),
        summary: "The run's folder, made new: before.txt, after.txt, report.txt (default /run/walleye-slot-mark.run).",
        ..Input::EMPTY
    };

    QBOOTCTL: String, Command = Input {
        key: "qbootctl",
        ty: Type::String,
        subcommands: &[Command::Mark],
        arg: Some(Arg { value_name: "FILE", ..Arg::long("qbootctl") }),
        summary: "The qbootctl to run (default /run/qbootctl, its sum checked by the keeper).",
        ..Input::EMPTY
    };

    AGAINST: String, Command = Input {
        key: "against",
        ty: Type::String,
        subcommands: &[Command::Restart],
        arg: Some(Arg { value_name: "FILE", ..Arg::long("against") }),
        summary: "The mark's after.txt.",
        ..Input::EMPTY
    };

    OUT: String, Command = Input {
        key: "out",
        ty: Type::String,
        subcommands: &[Command::Restart, Command::Dump],
        arg: Some(Arg { value_name: "FILE", ..Arg::long("out") }),
        summary: "Where the tables read now are kept, a new file (restart's default /run/walleye-slot-mark.restart).",
        ..Input::EMPTY
    };

    DUMPS: String, Command = Input {
        key: "dumps",
        ty: Type::String,
        subcommands: &[Command::Check],
        arg: Some(Arg { value_name: "FILE", ..Arg::long("dumps") }),
        summary: "A dump file: one `sdX HEX` line per disk.",
        ..Input::EMPTY
    };

    KIND: String, Command = Input {
        key: "kind",
        ty: Type::Enum,
        allowed: Judge::WORDS,
        subcommands: &[Command::Judge_],
        arg: Some(Arg { value_name: "KIND", ..Arg::positional(0) }),
        summary: "Which judge.",
        ..Input::EMPTY
    };

    BEFORE: String, Command = Input {
        key: "before",
        ty: Type::String,
        subcommands: &[Command::Judge_],
        arg: Some(Arg { value_name: "FILE", ..Arg::long("before") }),
        summary: "The dump file read first.",
        ..Input::EMPTY
    };

    AFTER: String, Command = Input {
        key: "after",
        ty: Type::String,
        subcommands: &[Command::Judge_],
        arg: Some(Arg { value_name: "FILE", ..Arg::long("after") }),
        summary: "The dump file read later.",
        ..Input::EMPTY
    };

    HELP: bool = Input {
        key: "help",
        ty: Type::Bool,
        arg: Some(Arg { short: Some('h'), ..Arg::long("help") }),
        summary: "Print this usage and stop.",
        ..Input::EMPTY
    };
}

/// The usage `--help` prints, read from the declaration above.
pub fn usage() -> String {
    let mut out = String::from(
        "Usage: walleye-slot-mark mark|restart|dump|check|judge [flags]\n\nMark walleye's slot a successful once, or judge its GPT dumps.\n\nCommands:\n",
    );
    for c in Contract::commands() {
        out.push_str(&format!(
            "  {:<8} {}\n",
            c.name,
            c.summary.clone().unwrap_or_default()
        ));
    }
    out.push_str("\nArguments:\n");
    for r in &Contract::records() {
        let sig = r.usage();
        if !sig.is_empty() {
            out.push_str(&format!(
                "  {sig:<20} {}\n",
                r.summary.clone().unwrap_or_default()
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_declaration_is_whole() {
        assert!(
            super::Contract::problems().is_empty(),
            "{:?}",
            super::Contract::problems()
        );
    }
}
