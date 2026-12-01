use itertools::Itertools;

pub fn parse_input(input: &'_ str) -> impl Iterator<Item = i32> {
    input.lines().map(|line| line.parse::<i32>().unwrap())
}
pub fn part1(input: &'static str) -> Option<i32> {
    Some(
        parse_input(input)
            .counts()
            .iter()
            .sorted_by_key(|x| x.1)
            .rev()
            .take(3)
            .map(|x| x.0)
            .product(),
    )
}

pub fn part2(input: &'static str) -> Option<i32> {
    Some(
        parse_input(input)
            .counts()
            .iter()
            .sorted_by_key(|x| x.1)
            .take(3)
            .map(|x| x.0)
            .product(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_sample() {
        println!(
            "{:?}",
            part1(include_str!("../../../inputs/samples/day1.txt"))
        );
    }

    #[test]
    fn test_part1() {
        println!(
            "{:?}",
            part1(include_str!("../../../inputs/actual/day1.txt"))
        );
    }

    #[test]
    fn test_part2_sample() {
        println!(
            "{:?}",
            part2(include_str!("../../../inputs/samples/day1.txt"))
        );
    }

    #[test]
    fn test_part2() {
        println!(
            "{:?}",
            part2(include_str!("../../../inputs/actual/day1.txt"))
        );
    }
}
