#![forbid(unsafe_code)]

mod output;

use std::{
    env,
    ffi::{OsStr, OsString},
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

use tectui_core::{edit::DocumentSession, load};

use output::{Failure, ReadCommand, Report, clean_line};

const USAGE: &str = "+Usage:
  tectui new FILE
  tectui inspect FILE [--json]
  tectui validate FILE [--json]
  tectui --help
  tectui --version";

const HELP: &str = "+Create, inspect, and validate TectUI source documents.

new       Create a minimal V1 document at an unused path.
inspect   Print validated authored source without changing the file.
validate  Check UTF-8, document shape, and source semantics.

Use -- before a filename that begins with a dash. Place --json before
that separator when both flags are needed.";

enum Invocation<'a> {
    Help,
    Version,
    New(&'a Path),
    Read {
        command: ReadCommand,
        file: &'a Path,
        json: bool,
    },
}

fn invocation(args: &[OsString]) -> Option<Invocation<'_>> {
    let (command, args) = args.split_first()?;
    if args.is_empty() {
        return match command.to_str()? {
            "--help" | "-h" => Some(Invocation::Help),
            "--version" | "-V" => Some(Invocation::Version),
            _ => None,
        };
    }

    let (file, json) = match args {
        [file] if positional(file) => (file, false),
        [separator, file] if separator == "--" => (file, false),
        [flag, file] if flag == "--json" && positional(file) => (file, true),
        [file, flag] if positional(file) && flag == "--json" => (file, true),
        [flag, separator, file] if flag == "--json" && separator == "--" => (file, true),
        _ => return None,
    };
    let file = Path::new(file);
    let command = match command.to_str()? {
        "new" if !json => return Some(Invocation::New(file)),
        "inspect" => ReadCommand::Inspect,
        "validate" => ReadCommand::Validate,
        _ => return None,
    };
    Some(Invocation::Read {
        command,
        file,
        json,
    })
}

fn positional(arg: &OsStr) -> bool {
    !arg.as_encoded_bytes().starts_with(b"-")
}

fn run(args: &[OsString], stdout: &mut impl Write, stderr: &mut impl Write) -> io::Result<u8> {
    match invocation(args) {
        Some(Invocation::Help) => writeln!(stdout, "{USAGE}\n\n{HELP}")?,
        Some(Invocation::Version) => writeln!(stdout, "tectui {}", env!("CARGO_PKG_VERSION"))?,
        Some(Invocation::New(file)) => {
            let blank = load(include_bytes!("blank.tectui"))
                .map_err(|error| io::Error::other(format!("invalid bundled template: {error}")))?;
            if let Err(error) = DocumentSession::new(blank).save_as(file) {
                let failure = Failure::from(&error);
                failure.write_human(stderr)?;
                return Ok(failure.exit_status());
            }
            writeln!(stdout, "Created {}", clean_line(&file.to_string_lossy()))?;
        }
        Some(Invocation::Read {
            command,
            file,
            json,
        }) => match DocumentSession::open(file) {
            Ok(session) => {
                let document = session.document();
                if json {
                    Report::success(command, file, document.source()).write(stdout)?;
                } else {
                    match command {
                        ReadCommand::Inspect => {
                            writeln!(stdout, "Validated TectUI source")?;
                            stdout.write_all(document.canonical_bytes())?;
                        }
                        ReadCommand::Validate => writeln!(
                            stdout,
                            "Valid TectUI source (format version {})",
                            document.source().version,
                        )?,
                    }
                }
            }
            Err(error) => {
                let failure = Failure::from(&error);
                let status = failure.exit_status();
                if json {
                    failure.into_report(command, file).write(stdout)?;
                } else {
                    failure.write_human(stderr)?;
                }
                return Ok(status);
            }
        },
        None => {
            writeln!(stderr, "Invalid invocation.\n\n{USAGE}")?;
            return Ok(2);
        }
    }
    Ok(0)
}

fn main() -> ExitCode {
    // The longest supported invocation takes four arguments after the program.
    let args: Vec<_> = env::args_os().skip(1).take(5).collect();
    let mut stdout = io::stdout().lock();
    let mut stderr = io::stderr().lock();
    let result = run(&args, &mut stdout, &mut stderr).and_then(|code| {
        stdout.flush()?;
        stderr.flush()?;
        Ok(code)
    });
    match result {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            // If the diagnostic stream has also failed, exit status is the remaining channel.
            let _ = writeln!(stderr, "FILE_IO: {}", clean_line(&error.to_string()));
            ExitCode::from(3)
        }
    }
}
