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
        "1a" => days::day01a::Day01a::formatted_answer,
        "1b" => days::day01b::Day01b::formatted_answer,
        "2a" => days::day02a::Day02a::formatted_answer,
        "2b" => days::day02b::Day02b::formatted_answer,
        "3a" => days::day03a::Day03a::formatted_answer,
        "3b" => days::day03b::Day03b::formatted_answer,
        "4a" => days::day04a::Day04a::formatted_answer,
        "4b" => days::day04b::Day04b::formatted_answer,
        "5a" => days::day05a::Day05a::formatted_answer,
        "5b" => days::day05b::Day05b::formatted_answer,
        "6a" => days::day06a::Day06a::formatted_answer,
        "6b" => days::day06b::Day06b::formatted_answer,
        "7a" => days::day07a::Day07a::formatted_answer,
        "7b" => days::day07b::Day07b::formatted_answer,
        "8a" => days::day08a::Day08a::formatted_answer,
        "8b" => days::day08b::Day08b::formatted_answer,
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
