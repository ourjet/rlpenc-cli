use std::process::ExitCode;

use rlpenc::{encode, parse, to_hex};

const USAGE: &str = "\
rlpenc - encode nested byte arrays with RLP

Usage:
    rlpenc <expression>
    rlpenc --help
    rlpenc --version

Expression:
    items are comma separated; each item is a 0x hex string or a ( ... ) list

Examples:
    rlpenc 0x01,0x02,0x03
    rlpenc (0x636174,0x646f67),0x00

Flags:
    -u, --upper    print uppercase hex digits
    -h, --help     show this message
    -V, --version  show the version
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => ExitCode::from(code),
    }
}

fn run(args: &[String]) -> Result<(), u8> {
    let mut upper = false;
    let mut expression: Option<&str> = None;
    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(());
            }
            "-V" | "--version" => {
                println!("rlpenc {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "-u" | "--upper" => upper = true,
            other if other.starts_with('-') && other.len() > 1 => {
                eprintln!("unknown flag: {other}");
                return Err(2);
            }
            other => {
                if expression.is_some() {
                    eprintln!("only one expression is accepted");
                    return Err(2);
                }
                expression = Some(other);
            }
        }
    }
    let Some(expression) = expression else {
        eprintln!("missing expression, try --help");
        return Err(2);
    };
    match parse(expression) {
        Ok(item) => {
            let hex = to_hex(&encode(&item));
            if upper {
                println!("0x{}", hex[2..].to_uppercase());
            } else {
                println!("{hex}");
            }
            Ok(())
        }
        Err(error) => {
            eprintln!("error: {error}");
            Err(1)
        }
    }
}
