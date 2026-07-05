use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::process::ExitCode;

use rlpenc::rlp;

const USAGE: &str = "\
rlpenc - encode nested hex byte arrays as RLP

usage:
  rlpenc 0x01,0x02,0x03
  rlpenc '[0x636174,[0x01]]'
  rlpenc --file inputs.txt
  rlpenc < inputs.txt

input:
  tokens are hex bytes, commas separate items and brackets nest lists
  lines read from stdin or --file skip blanks and lines starting with #";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let first = match args.next() {
        Some(value) => value,
        None => return run_reader(io::stdin().lock()),
    };
    match first.as_str() {
        "-h" | "--help" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        "--file" => match args.next() {
            Some(path) => match File::open(&path) {
                Ok(file) => run_reader(BufReader::new(file)),
                Err(err) => {
                    eprintln!("cannot open {path}: {err}");
                    ExitCode::from(1)
                }
            },
            None => {
                eprintln!("--file needs a path");
                ExitCode::from(2)
            }
        },
        _ => {
            let mut expr = first;
            for extra in args {
                expr.push(',');
                expr.push_str(&extra);
            }
            run_expr(&expr)
        }
    }
}

fn run_expr(expr: &str) -> ExitCode {
    match rlp::parse(expr) {
        Ok(item) => {
            println!("{}", rlp::to_hex(&item.encode()));
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(2)
        }
    }
}

fn run_reader<R: BufRead>(reader: R) -> ExitCode {
    let mut out = io::stdout().lock();
    let mut failed = false;
    for (index, line) in reader.lines().enumerate() {
        let line = match line {
            Ok(value) => value,
            Err(err) => {
                eprintln!("read error: {err}");
                return ExitCode::from(1);
            }
        };
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        match rlp::parse(trimmed) {
            Ok(item) => {
                if writeln!(out, "{}", rlp::to_hex(&item.encode())).is_err() {
                    return ExitCode::from(1);
                }
            }
            Err(err) => {
                eprintln!("line {}: {err}", index + 1);
                failed = true;
            }
        }
    }
    if failed {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    }
}
