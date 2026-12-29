//! reserved-ranges' invocation surface, declared once with argenv.
//!   reserved-ranges compare --ours DTB --phone DTB [--exceptions FILE] [--known-gap FILE] [--label WHAT]
//!   reserved-ranges supplies --ours DTB --ours-node PATH --phone DTB --phone-node PATH [--label WHAT]
//!   reserved-ranges cut --phone DTB --keep FILE
//!   reserved-ranges check-cut --cut FILE --keep FILE
//!   reserved-ranges tags --device FILE --procedure NAME

use argenv_resolve::*;

contract! {
    commands Command {
        Compare => COMPARE = "compare", "Judge the ranges our dtb reserves against the phone's: both directions, with the exceptions.";
        Supplies => SUPPLIES = "supplies", "Judge the voltages a node of ours asks for against the phone's node's: every *-supply, both directions.";
        Cut => CUT = "cut", "Print the phone's tree cut to the nodes and properties --keep names, as dts text.";
        CheckCut => CHECK_CUT = "check-cut", "Fail a committed cut that holds more than --keep names, or anything shaped like a MAC, serial or IMEI.";
        Tags => TAGS = "tags", "Print the kernel tags to compare: the layer's, and that of the image the procedure packs.";
    }

    OURS: String, Command = Input {
        key: "ours",
        ty: Type::String,
        subcommands: &[Command::Compare, Command::Supplies],
        arg: Some(Arg { value_name: "DTB", ..Arg::long("ours") }),
        summary: "The device tree blob of our board.",
        ..Input::EMPTY
    };

    PHONE: String, Command = Input {
        key: "phone",
        ty: Type::String,
        subcommands: &[Command::Compare, Command::Supplies, Command::Cut],
        arg: Some(Arg { value_name: "DTB", ..Arg::long("phone") }),
        summary: "The phone's own running device tree blob (compare and supplies: a cut of it is enough).",
        ..Input::EMPTY
    };

    OURS_NODE: String, Command = Input {
        key: "ours_node",
        ty: Type::String,
        subcommands: &[Command::Supplies],
        arg: Some(Arg { value_name: "PATH", ..Arg::long("ours-node") }),
        summary: "The node of our tree whose supplies are judged.",
        ..Input::EMPTY
    };

    PHONE_NODE: String, Command = Input {
        key: "phone_node",
        ty: Type::String,
        subcommands: &[Command::Supplies],
        arg: Some(Arg { value_name: "PATH", ..Arg::long("phone-node") }),
        summary: "The node of the phone's tree that names the same supplies.",
        ..Input::EMPTY
    };

    EXCEPTIONS: String, Command = Input {
        key: "exceptions",
        ty: Type::String,
        subcommands: &[Command::Compare],
        arg: Some(Arg { value_name: "FILE", ..Arg::long("exceptions") }),
        summary: "Ranges of ours the phone does not reserve, each with its name, reason and source ([[range]] rows).",
        ..Input::EMPTY
    };

    KNOWN_GAP: String, Command = Input {
        key: "known_gap",
        ty: Type::String,
        subcommands: &[Command::Compare],
        arg: Some(Arg { value_name: "FILE", ..Arg::long("known-gap") }),
        summary: "The phone's ranges that the builds it lists leave free: for such a --label, exactly those is a known failure (exit 0), anything else fails.",
        ..Input::EMPTY
    };

    LABEL: String, Command = Input {
        key: "label",
        ty: Type::String,
        subcommands: &[Command::Compare, Command::Supplies],
        arg: Some(Arg { value_name: "WHAT", ..Arg::long("label") }),
        summary: "What our dtb was built from, said on every line (compare: looked up in --known-gap).",
        ..Input::EMPTY
    };

    KEEP: String, Command = Input {
        key: "keep",
        ty: Type::String,
        subcommands: &[Command::Cut, Command::CheckCut],
        arg: Some(Arg { value_name: "FILE", ..Arg::long("keep") }),
        summary: "The nodes and properties a cut may hold ([[node]] rows).",
        ..Input::EMPTY
    };

    CUT_FILE: String, Command = Input {
        key: "cut",
        ty: Type::String,
        subcommands: &[Command::CheckCut],
        arg: Some(Arg { value_name: "FILE", ..Arg::long("cut") }),
        summary: "The committed cut, dts text (compiled with dtc to be read).",
        ..Input::EMPTY
    };

    NAME: String, Command = Input {
        key: "name",
        ty: Type::String,
        subcommands: &[Command::Compare, Command::Supplies, Command::CheckCut],
        arg: Some(Arg { value_name: "NAME", ..Arg::long("name") }),
        summary: "The check's name on its lines (default: reserved-ranges).",
        ..Input::EMPTY
    };

    DEVICE: String, Command = Input {
        key: "device",
        ty: Type::String,
        subcommands: &[Command::Tags],
        arg: Some(Arg { value_name: "FILE", ..Arg::long("device") }),
        summary: "The lab's manifest.",
        ..Input::EMPTY
    };

    PROCEDURE: String, Command = Input {
        key: "procedure",
        ty: Type::String,
        subcommands: &[Command::Tags],
        arg: Some(Arg { value_name: "NAME", ..Arg::long("procedure") }),
        summary: "The [procedures.NAME] whose image is packed.",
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
        "Usage: reserved-ranges compare|supplies|cut|check-cut|tags [flags]\n\nAre the RAM ranges our device tree reserves, and the voltages it asks for, the phone's own?\nEach line is `pass|fail|known-fail|skip NAME WHAT: what was read`; exit 0 on pass or known-fail (and supplies' skip of a disabled node), 1 on fail, 2 when not read.\n\nCommands:\n",
    );
    for c in Contract::commands() {
        out.push_str(&format!(
            "  {:<10} {}\n",
            c.name,
            c.summary.clone().unwrap_or_default()
        ));
    }
    out.push_str("\nArguments:\n");
    for r in &Contract::records() {
        let sig = r.usage();
        if !sig.is_empty() {
            out.push_str(&format!(
                "  {sig:<22} {}\n",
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
