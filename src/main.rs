mod util;
mod puzzle;
mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;

use std::{collections::HashMap, process::ExitCode};
use clap::Parser;

use itertools::Itertools;
use puzzle::Puzzle;
use day01::Day01;
use day02::Day02;
use day03::Day03;
use day04::Day04;
use day05::Day05;
use crate::day06::Day06;

#[derive(Debug, Parser)]
struct Args {
    days: Vec<u8>,

    #[arg(short, long)]
    all: bool
}

#[allow(unstable_name_collisions)]
fn main() -> ExitCode {
    let available_days: HashMap<u8, Box<dyn Puzzle>> = HashMap::from([
        (1u8, Day01::create()),
        (2u8, Day02::create()),
        (3u8, Day03::create()),
        (4u8, Day04::create()),
        (5u8, Day05::create()),
        (6u8, Day06::create()),
    ]);

    let args = Args::parse();

    let days_to_run: Vec<u8> = if args.all {
        available_days.keys().map(u8::clone).sorted().collect_vec()
    } else {
        args.days
    };

    if days_to_run.is_empty() {
        println!("No days provided.");
        ExitCode::from(1)
    } else if days_to_run.iter().any(|x| !available_days.contains_key(x)) {
        println!("Days available: {}", available_days.iter().map(|(x, _)| format!("{}", *x))
            .intersperse(String::from(" ")).collect::<String>()); // suppressed warning for this, using itertools::Itertools::intersperse
        ExitCode::from(2)
    } else {
        for day in days_to_run {
            println!("Running day: {}", day);
            match available_days.get(&day).unwrap().part1() {
                Ok(answer) => println!("--> Part 1: {}", answer),
                Err(err) => println!("--> Part 1 error: {:?}", err),
            }

            match available_days.get(&day).unwrap().part2() {
                Ok(answer) => println!("--> Part 2: {}", answer),
                Err(err) => println!("--> Part 2 error: {:?}", err),
            }
        }

        ExitCode::SUCCESS
    }
}
