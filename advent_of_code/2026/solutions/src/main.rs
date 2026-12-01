use std::env;

use aoc_core::Day;
use aoc2026::{DAYS, Part, print_part};

fn main() {
    let mut args = env::args();

    args.next();

    let day: Option<Day> = {
        match args.next() {
            Some(day) => match day.parse() {
                Ok(val) => Day::try_new(val).ok(),
                Err(_) => None,
            },
            None => None,
        }
    };

    let part = {
        match args.next() {
            Some(part) => match &part[..] {
                "1" => Part::One,
                "2" => Part::Two,
                _ => Part::Both,
            },
            None => Part::Both,
        }
    };

    match day {
        Some(day) => print_part(&day, &part),
        None => {
            for num in 1..=DAYS {
                let day = Day::try_new(num).unwrap();
                print_part(&day, &part);
                println!("\n");
            }
        }
    }
}
