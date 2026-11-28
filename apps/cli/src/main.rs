use std::process::ExitCode;

use void_core::{Error, ProfileId, ProfileInput, Request};

const HELP: &str = "VOID · Local browser profiles
  void profile list
  void profile create <name> <chromium|firefox> [description]
  void profile update <id> <name> <chromium|firefox> [description]
  void profile <inspect|clone|start|stop|archive|restore> <id>
  void engine list
  void doctor
  void version
  Add --json to emit compact JSON.";

fn parse(words: &[String]) -> Result<Request, Error> {
    let words = words.iter().map(String::as_str).collect::<Vec<_>>();
    let parse_id = |id: &str| ProfileId::try_from(id.to_owned());
    let input = |name: &str, engine: &str, extra: &[&str]| -> Result<ProfileInput, Error> {
        Ok(ProfileInput {
            name: name.to_owned(),
            engine: engine.parse()?,
            description: extra.first().copied().unwrap_or_default().to_owned(),
        })
    };
    match words.as_slice() {
        ["profile", "list"] => Ok(Request::List {}),
        ["profile", "create", name, engine, extra @ ..] if extra.len() <= 1 => {
            Ok(Request::Create {
                input: input(name, engine, extra)?,
            })
        }
        ["profile", "update", id, name, engine, extra @ ..] if extra.len() <= 1 => {
            Ok(Request::Update {
                id: parse_id(id)?,
                input: input(name, engine, extra)?,
            })
        }
        ["profile", action, id] => {
            let id = parse_id(id)?;
            match *action {
                "inspect" => Ok(Request::Inspect { id }),
                "clone" => Ok(Request::Clone { id }),
                "start" => Ok(Request::Start { id }),
                "stop" => Ok(Request::Stop { id }),
                "archive" | "restore" => Ok(Request::Archive {
                    id,
                    archived: *action == "archive",
                }),
                _ => Err(Error::Invalid("Unknown profile command. See void --help")),
            }
        }
        ["engine", "list"] => Ok(Request::Engines {}),
        ["doctor"] => Ok(Request::Doctor {}),
        _ => Err(Error::Invalid(
            "Invalid command or parameters. See void --help",
        )),
    }
}

fn main() -> ExitCode {
    let mut words = std::env::args().skip(1).collect::<Vec<_>>();
    if let [flag, id] = words.as_slice()
        && flag == "--void-runtime-worker"
    {
        return if void_core::run_worker(id.to_owned()).is_ok() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    let compact = words.first().is_some_and(|arg| arg == "--json")
        || words.last().is_some_and(|arg| arg == "--json");
    if compact {
        if words.first().is_some_and(|arg| arg == "--json") {
            words.remove(0);
        } else {
            words.pop();
        }
    }
    if words.is_empty() || matches!(words.as_slice(), [arg] if arg == "--help" || arg == "-h") {
        println!("{HELP}");
        return ExitCode::SUCCESS;
    }
    if matches!(words.as_slice(), [arg] if arg == "version" || arg == "--version") {
        if compact {
            println!(
                "{}",
                serde_json::json!({ "version": env!("CARGO_PKG_VERSION") })
            );
        } else {
            println!("void {}", env!("CARGO_PKG_VERSION"));
        }
        return ExitCode::SUCCESS;
    }
    let request = match parse(&words) {
        Ok(request) => request,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    };
    match void_core::dispatch(request) {
        Ok(value) => {
            if compact {
                println!("{value}");
            } else {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&value).expect("JSON value serializes")
                );
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
