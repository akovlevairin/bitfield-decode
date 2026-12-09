mod decode;
mod fields;

use std::process::ExitCode;

use decode::{decode, parse_value, render_json, render_plain};
use fields::{parse_spec, Field};

const USAGE: &str = "usage: bitfield <value> --fields <spec> [--format plain|json]";

struct Options {
    value: u64,
    fields: Vec<Field>,
    json: bool,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => ExitCode::from(code),
    }
}

fn run(args: &[String]) -> Result<(), u8> {
    if args.is_empty() {
        println!("{USAGE}");
        return Ok(());
    }
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("{USAGE}");
        return Ok(());
    }
    let options = match parse_args(args) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("error: {message}");
            eprintln!("{USAGE}");
            return Err(2);
        }
    };
    match decode(options.value, &options.fields) {
        Ok(decoded) => {
            let text = if options.json {
                render_json(&decoded)
            } else {
                render_plain(&decoded)
            };
            println!("{text}");
            Ok(())
        }
        Err(message) => {
            eprintln!("error: {message}");
            Err(1)
        }
    }
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut value_text: Option<String> = None;
    let mut spec: Option<String> = None;
    let mut json = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "--fields" => {
                index += 1;
                spec = Some(args.get(index).ok_or("--fields needs a value")?.clone());
            }
            "--format" => {
                index += 1;
                let mode = args.get(index).ok_or("--format needs a value")?;
                json = match mode.as_str() {
                    "json" => true,
                    "plain" => false,
                    other => return Err(format!("unknown format `{other}`")),
                };
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown flag `{other}`"));
            }
            other => {
                if value_text.replace(other.to_string()).is_some() {
                    return Err("value given more than once".to_string());
                }
            }
        }
        index += 1;
    }
    let value = parse_value(&value_text.ok_or("missing value")?)?;
    let fields = parse_spec(&spec.ok_or("missing --fields")?)?;
    Ok(Options {
        value,
        fields,
        json,
    })
}
