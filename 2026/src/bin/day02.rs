fn main() {
    let input = std::fs::read_to_string("inputs/day02.txt").unwrap();
    println!("Part 1: {}", part1(&input));
}

fn part1(input: &str) -> i64 {
    let pattern: &str = "roygbv";

    let mut steps: i64 = 0;
    let mut pattern_iter = pattern.chars().enumerate().cycle();
    pattern_iter.by_ref().next();
    for color1 in input.chars() {
        while let Some((_, color2)) = pattern_iter.by_ref().next() {
            if color1 == color2 {
                steps += 1;
                break;
            }
            steps += 1;
        }
    }

    steps
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_part1() {
        assert_eq!(super::part1("roygbv"), 11);
        assert_eq!(super::part1("vbgyor"), 30);
        assert_eq!(super::part1("vvvvvv"), 35);
    }
}