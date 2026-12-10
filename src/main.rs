use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process::ExitCode;

use rmerge_core::parse_and_merge;

enum Source {
    Stdin,
    File(PathBuf),
}

fn help() -> &'static str {
    "rmerge 0.1.0\n\nUsage:\n  rmerge --in ranges.txt\n  rmerge < ranges.txt\n\nOptions:\n  --in PATH   Read ranges from PATH instead of stdin\n  -h, --help  Print this help\n"
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Source, String> {
    let mut source = Source::Stdin;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Err(String::new()),
            "--in" => {
                let path = args.next().ok_or("--in requires a path")?;
                source = Source::File(PathBuf::from(path));
            }
            value if value.starts_with("--in=") => {
                let path = value.trim_start_matches("--in=");
                if path.is_empty() {
                    return Err("--in requires a path".to_string());
                }
                source = Source::File(PathBuf::from(path));
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(source)
}

fn read_source(source: Source) -> Result<String, String> {
    match source {
        Source::Stdin => {
            let mut input = String::new();
            io::stdin()
                .read_to_string(&mut input)
                .map_err(|error| format!("read stdin: {error}"))?;
            Ok(input)
        }
        Source::File(path) => fs::read_to_string(&path)
            .map_err(|error| format!("read {}: {error}", path.display())),
    }
}

fn main() -> ExitCode {
    let source = match parse_args(env::args().skip(1)) {
        Ok(source) => source,
        Err(message) if message.is_empty() => {
            print!("{}", help());
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("rmerge: {message}");
            return ExitCode::FAILURE;
        }
    };
    let input = match read_source(source) {
        Ok(input) => input,
        Err(message) => {
            eprintln!("rmerge: {message}");
            return ExitCode::FAILURE;
        }
    };
    match parse_and_merge(&input) {
        Ok(ranges) => {
            for range in ranges {
                println!("{range}");
            }
            ExitCode::SUCCESS
        }
        Err(failure) => {
            eprintln!("rmerge: {failure}");
            ExitCode::FAILURE
        }
    }
}
