pub use itertools::Itertools;

pub fn parse_input(input: &'_ str) -> impl Iterator<Item = i32> {
    input.trim().chars().map(|c| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        c => panic!("Unknown character: {c:?}"),
    })
}

pub fn part1(input: &'static str) -> Option<i32> {
    Some(parse_input(input).fold(0, |acc, next| acc + (next - acc - 1).rem_euclid(6) + 1))
}

pub fn part2(input: &'static str) -> Option<i32> {
    Some(
        parse_input(input)
            .sorted_by_key(|x| (x - 1).rem_euclid(6) + 1)
            .rev()
            .fold(0, |acc, next| acc + (next - acc - 1).rem_euclid(6) + 1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_samples() {
        println!(
            "{:?}",
            part1(include_str!("../../../inputs/samples/day21.txt"))
        );
        println!(
            "{:?}",
            part1(include_str!("../../../inputs/samples/day22.txt"))
        );
        println!(
            "{:?}",
            part1(include_str!("../../../inputs/samples/day23.txt"))
        );
    }

    #[test]
    fn test_part1() {
        println!(
            "{:?}",
            part1(include_str!("../../../inputs/actual/day2.txt"))
        );
    }

    #[test]
    fn test_part2_sample() {
        println!(
            "{:?}",
            part2(include_str!("../../../inputs/samples/day24.txt"))
        );
        println!(
            "{:?}",
            part2(include_str!("../../../inputs/samples/day25.txt"))
        );
        println!(
            "{:?}",
            part2(include_str!("../../../inputs/samples/day26.txt"))
        );
        println!(
            "{:?}",
            part2(include_str!("../../../inputs/samples/day27.txt"))
        );
    }

    #[test]
    fn test_part2() {
        println!(
            "{:?}",
            part2(include_str!("../../../inputs/actual/day2.txt"))
        );
    }
}
