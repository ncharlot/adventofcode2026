mod days;
mod tools;
mod traits;

use std::env;
use std::fs::read_to_string;
use std::process::ExitCode;

use traits::Day;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("2 params required: day, file_path");
        return ExitCode::FAILURE;
    }

    let answer = match args[1].as_str() {
        "1a" => days::day01a::Day01a::answer,
        "1b" => days::day01b::Day01b::answer,
        "2a" => days::day02a::Day02a::answer,
        "2b" => days::day02b::Day02b::answer,
        "3a" => days::day03a::Day03a::answer,
        "3b" => days::day03b::Day03b::answer,
        "4a" => days::day04a::Day04a::answer,
        "4b" => days::day04b::Day04b::answer,
        "5a" => days::day05a::Day05a::answer,
        "5b" => days::day05b::Day05b::answer,
        _ => {
            eprintln!("Day '{}' not implemented", args[1]);
            return ExitCode::FAILURE;
        }
    };

    let contents = match read_to_string(&args[2]) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("Unable to read '{}': {error}", args[2]);
            return ExitCode::FAILURE;
        }
    };

    println!("The answer is: {}", answer(&contents));

    ExitCode::SUCCESS
}
