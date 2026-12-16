use std::time::Instant;

use aoc26::Solution;
use crate::days::*;

enum Input {
    Actual, Example
}

enum Part {
    One, Two
}

fn time<Day: Solution>(part: Part, input: Input) -> u128 {
    let input = match input {
        Input::Actual => Day::input(),
        Input::Example => Day::example_input()
    };

    let part = match part {
        Part::One => Day::part_one,
        Part::Two => Day::part_two
    };
    
    let now = Instant::now();

    part(input);

    now.elapsed().as_micros()
}

fn format_time(micros: u128) -> String {
    let mut float = micros as f64;
    let mut elapsed = micros;

    let units = ["µs", "ms", "s"];
    let mut i = 0;

    while elapsed > 1000 && i < 2 {
        elapsed /= 1000;
        float /= 1000.0;
        i += 1;
    }

    let digits = if i == 0 { 0 } else { 2 };
    
    format!("{:.digits$}{}", float, units[i])
}

pub fn bench(idents: &[String]) {
    bench_header();
    
    for ident in idents {
        match ident.to_ascii_lowercase().as_str() {
            "1" | "01" | "one" | "first" => bench_helper::<First>(),
            "2" | "02" | "two" | "second" => bench_helper::<Second>(),
            "3" | "03" | "three" | "third" => bench_helper::<Third>(),
            "4" | "04" | "four" | "fourth" => bench_helper::<Fourth>(),
            "5" | "05" | "five" | "fifth" => bench_helper::<Fifth>(),
            "6" | "06" | "six" | "sixth" => bench_helper::<Sixth>(),
            "7" | "07" | "seven" | "seventh" => bench_helper::<Seventh>(),
            "8" | "08" | "eight" | "eighth" => bench_helper::<Eighth>(),
            "9" | "09" | "nine" | "ninth" => bench_helper::<Ninth>(),
            "10" | "ten" | "tenth" => bench_helper::<Tenth>(),
            "11" | "eleven" | "eleventh" => bench_helper::<Eleventh>(),
            "12" | "twelve" | "twelfth" => bench_helper::<Twelfth>(),
            _ => eprintln!("Unrecognised identifier `{ident}`")
        }
    }
}

fn benches<Day: Solution>() -> [u128; 4] {
    [
        time::<Day>(Part::One, Input::Example),
        time::<Day>(Part::One, Input::Actual),
        time::<Day>(Part::Two, Input::Example),
        time::<Day>(Part::Two, Input::Actual),
    ]
}

fn bench_helper<Day: Solution>() {
    let benches = benches::<Day>();
    let title = Day::title().split(":").next().unwrap();
    println!("{title:>10}   {:>8}     {:>8}       {:>8}    {:>8}", format_time(benches[0]), format_time(benches[1]), format_time(benches[2]), format_time(benches[3]))
}

fn bench_header() {
    println!("                      Part One                   Part Two      ");
    println!("              Example       Actual        Example      Actual  ");
}

pub fn bench_all() {
    bench_header();
    bench_helper::<First>();
    bench_helper::<Second>();
    bench_helper::<Third>();
    bench_helper::<Fourth>();
    bench_helper::<Fifth>();
    bench_helper::<Sixth>();
    bench_helper::<Seventh>();
    bench_helper::<Eighth>();
    bench_helper::<Ninth>();
    bench_helper::<Tenth>();
    bench_helper::<Eleventh>();
    bench_helper::<Twelfth>();
}

