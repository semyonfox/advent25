mod day1;
mod day2;
mod day3;

use std::env;
use std::fs;
use std::process::ExitCode;

fn run() -> Result<u128, String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [day, part, path] = args.as_slice() else {
        return Err("usage: advent25 <day> <part> <input-file>".to_string());
    };
    let solver = match (day.as_str(), part.as_str()) {
        ("1", "1") => |input: &str| day1::solve(input, 1),
        ("1", "2") => |input: &str| day1::solve(input, 2),
        ("2", "1") => |input: &str| day2::solve(input, 1),
        ("2", "2") => |input: &str| day2::solve(input, 2),
        ("3", "1") => day3::solve,
        _ => return Err("supported parts: day 1 (1, 2), day 2 (1, 2), day 3 (1)".to_string()),
    };
    let input = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    solver(&input)
}

fn main() -> ExitCode {
    match run() {
        Ok(answer) => {
            println!("{answer}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
