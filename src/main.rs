mod install;

use akasha_task::{Call, Moment, Result, TaskError, Tasks, directory, parse, render, take_text};
use serde_json::Value;
use std::io::{Read, Write};
use std::path::Path;
use std::process::ExitCode;

const HELP: &str = "\
Keep open work where you and your assistant both find it.

usage: akasha-task <operation> [<argument>...] [--<option> <value>...]
       akasha-task <operation> - < request.json
       akasha-task install skills <dir>

Look:
  list                     open tasks, what needs attention first
                           [--state due|asking|held|later|parked|done|dropped|all] [--limit N]
  due                      what is due now, and when the next task comes up
  show TASK                one task and its history [--log N]

Write down:
  add TITLE                --why TEXT --next TEXT, or --brief
                           [--waits-for TEXT] [--at TIME] [--every RULE] [--zone ZONE]
  edit TASK                [--title TEXT] [--why TEXT] [--next TEXT] [--waits-for TEXT]
                           [--at TIME] [--every RULE|once] [--zone ZONE] [--hold HOLD]

Work:
  hold TASK --until TIME   take it, or with --hold HOLD keep it longer
  release TASK --hold HOLD give it back [--next TEXT] [--waits-for TEXT] [--at TIME]
  ask TASK QUESTION        let it wait for the person [--hold HOLD] [--next TEXT] [--at TIME]
  answer TASK ANSWER       answer its question
  done TASK                finish it, or this occurrence of it [--hold HOLD]
  drop TASK                give it up
  reopen TASK              take back done or drop [--next TEXT] [--at TIME]

TASK is 12 to read and 12@3, as shown, to change.
TIME is 2026-12-21T09:00, 2026-12-21, +30m, +3d, now or never.
RULE is day, 2 weeks, month, year or mon,thu and starts at --at.
Every change also takes --note TEXT, --by NAME and --key KEY.
Answers are JSON. Add --text to read them yourself.";

fn main() -> ExitCode {
    let args: Option<Vec<String>> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().ok())
        .collect();
    let Some(mut args) = args else {
        return fail(
            &TaskError::Malformed("arguments must be UTF-8".into()),
            false,
        );
    };
    match args.first().map(String::as_str) {
        Some("--help" | "-h" | "help") => return print(HELP),
        Some("--version" | "-V") => {
            return print(concat!("akasha-task ", env!("CARGO_PKG_VERSION")));
        }
        _ => {}
    }
    let text = take_text(&mut args);
    match answer(&args) {
        Ok(answer) if text => print(&render(&answer, &Moment::current().zone)),
        Ok(answer) => print(&answer.to_string()),
        Err(error) => fail(&error, text),
    }
}

fn answer(args: &[String]) -> Result<Value> {
    if args.first().is_some_and(|arg| arg == "install") {
        return match args {
            [_, what, dir] if what == "skills" && !dir.is_empty() => {
                install::skills(Path::new(dir))
            }
            _ => Err(TaskError::Malformed("use install skills <dir>".into())),
        };
    }
    let (op, request) = match parse(args)? {
        Call::Run(op, request) => (op, request),
        Call::Stdin(op) => {
            let mut sent = Vec::new();
            std::io::stdin().lock().read_to_end(&mut sent)?;
            match serde_json::from_slice(&sent) {
                Ok(Value::Object(request)) => (op, request),
                _ => {
                    return Err(TaskError::Malformed(
                        "stdin must hold one JSON object".into(),
                    ));
                }
            }
        }
    };
    Tasks::open(&directory()?)?.handle(op, request, Moment::current)
}

/// A change that was made but could not be reported is a failure: the caller
/// repeats it under the same key.
fn print(text: &str) -> ExitCode {
    let mut out = std::io::stdout().lock();
    match writeln!(out, "{text}").and_then(|()| out.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

fn fail(error: &TaskError, text: bool) -> ExitCode {
    if text {
        eprintln!("{error}");
    } else {
        let _ = print(&error.to_response().to_string());
    }
    ExitCode::FAILURE
}
