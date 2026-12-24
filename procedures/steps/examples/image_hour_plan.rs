//! The hour's plan of an image, on standard output (walleye_tries::hour_plan): `image_hour_plan --plan install.toml --check hour-check.toml.txt --wait SECONDS`
//! reads the pack's plan and the hour's own text. It writes nothing else and sends nothing to a device.

use argenv_resolve::*;
use walleye_tries::hour_plan;

contract! {
    PLAN: String = Input {
        key: "plan",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("plan") }),
        summary: "The pack's plan (install.toml).",
        ..Input::EMPTY
    };

    CHECK: String = Input {
        key: "check",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("check") }),
        summary: "The hour's own text: one line `check = \"...\"`.",
        ..Input::EMPTY
    };

    WAIT: String = Input {
        key: "wait",
        ty: Type::String,
        arg: Some(Arg { value_name: "SECONDS", ..Arg::long("wait") }),
        summary: "The hour plan's check_wait.",
        ..Input::EMPTY
    };
}

fn main() {
    let r = Contract::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    let (Some(plan), Some(check), Some(wait)) = (
        Contract::PLAN.get_from(&r),
        Contract::CHECK.get_from(&r),
        Contract::WAIT.get_from(&r),
    ) else {
        eprintln!("usage: image_hour_plan --plan FILE --check FILE --wait SECONDS");
        std::process::exit(64);
    };
    match text(&plan, &check, &wait) {
        Ok(hour) => print!("{hour}"),
        Err(why) => {
            eprintln!("image_hour_plan: {why}");
            std::process::exit(1);
        }
    }
}

fn text(plan: &str, check: &str, wait: &str) -> Result<String, String> {
    let read = |p: &str| std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
    let wait: u32 = wait
        .parse()
        .map_err(|e| format!("--wait {wait} is not a count of seconds: {e}"))?;
    hour_plan::of(&read(plan)?, &read(check)?, wait)
}
