use aoc_2026::*;
use seq_macro::seq;

fn main() {
    seq!( DAY in 1..=1 {
        let input = include_str!(concat!("../../inputs/actual/day", DAY, ".txt"));
        seq!( PART in 1..=2 {
            println!("Day {} Part {}: {}", DAY, PART, day~DAY::part~PART(input)
                .map(|x| x.to_string())
                .unwrap_or_else(|| String::from("None")));
        });
    });
}
