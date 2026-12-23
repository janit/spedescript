use std::io::{self, BufWriter, Write};
use std::process::exit;

const USAGE: &str = "käyttö: spede [--askelia N] ohjelma.cpp";

fn main() {
    let mut path = None;
    let mut max_steps = None;
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        if argument == "--askelia" {
            max_steps = arguments.next().and_then(|n| n.parse::<u64>().ok());
            if max_steps.is_none() {
                eprintln!("{USAGE}");
                exit(2);
            }
        } else if path.is_none() {
            path = Some(argument);
        } else {
            eprintln!("{USAGE}");
            exit(2);
        }
    }
    let Some(path) = path else {
        eprintln!("{USAGE}");
        exit(2);
    };
    let source = match std::fs::read(&path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(error) => {
            eprintln!("{path}: {error}");
            exit(2);
        }
    };
    let program = match spedescript::parse(&source) {
        Ok(program) => program,
        Err(error) => {
            eprintln!("{path}: {error}");
            exit(2);
        }
    };
    let stdin = io::stdin();
    let mut output = BufWriter::new(io::stdout().lock());
    let result = spedescript::run(&program, &mut stdin.lock(), &mut output, max_steps);
    let _ = output.flush();
    drop(output);
    match result {
        Ok(code) => exit(code),
        Err(spedescript::RunError::Io(error)) if error.kind() == io::ErrorKind::BrokenPipe => {
            exit(0)
        }
        Err(error) => {
            eprintln!("{path}: {error}");
            exit(3);
        }
    }
}
