use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use rlpenc::rlp;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        return run_reader(io::stdin().lock());
    }
    let expr = args.join(",");
    match rlp::parse(&expr) {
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
