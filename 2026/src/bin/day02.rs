use std::collections::HashMap;

fn main() {
    let input = std::fs::read_to_string("inputs/day02.txt").unwrap();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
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

fn part2(input: &str) -> i64 {
    let mut input_map: HashMap<char, i64> = HashMap::from([
        ('r', 0),
        ('o', 0),
        ('y', 0),
        ('g', 0),
        ('b', 0),
        ('v', 0),
    ]);

    for c in input.chars() {
        if let Some(count) = input_map.get_mut(&c) {
            *count += 1;
        }
    }

    let pattern: Vec<char> = "roygbv".chars().collect();
    let len = pattern.len();

    let mut steps: i64 = 0;
    let mut idx = 0;
    for _ in input.chars() {
        let mut back = 0;
        loop {
            let count = input_map.get_mut(&pattern[idx]).unwrap();
            if *count > 0 {
                *count -= 1;
                steps += (len - back) as i64;
                break;
            }
            idx = (idx + len - 1) % len;
            back += 1;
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

    #[test]
    fn test_part2() {
        assert_eq!(super::part2("rybryb"), 32);
        assert_eq!(super::part2("vrvbvg"), 33);
        assert_eq!(super::part2("groovyyoyo"), 55);
        assert_eq!(super::part2("roygbvroygbvroygbv"), 103);
    }
}