use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

fn main() {
    let input = std::fs::read_to_string("inputs/day01.txt").unwrap();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> i64 {
    let mut counts = HashMap::new();

    for line in input.lines() {
        let number: i64 = line.trim().parse().unwrap();
        *counts.entry(number).or_insert(0) += 1;
    }

    let mut heap = BinaryHeap::with_capacity(4);
    for (num, count) in counts {
        heap.push(Reverse((count, num)));
        if heap.len() > 3 {
            heap.pop();
        }
    }

    let mut result: i64 = 1;

    for Reverse((_, num)) in &heap {
        result *= num;
    }

    result
}

fn part2(input: &str) -> i64 {
    let mut counts = HashMap::new();

    for line in input.lines() {
        let number: i64 = line.trim().parse().unwrap();
        *counts.entry(number).or_insert(0) += 1;
    }

    let mut heap = BinaryHeap::with_capacity(4);
    for (num, count) in counts {
        heap.push((count, num));
        if heap.len() > 3 {
            heap.pop();
        }
    }

    let mut result: i64 = 1;

    for (_, num) in &heap {
        result *= num;
    }

    result
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_part1() {
        const EXAMPLE: &str = "\
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76";
        assert_eq!(super::part1(EXAMPLE), 186276);
    }
     #[test]
    fn test_part2() {
        const EXAMPLE: &str = "\
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76";
        assert_eq!(super::part2(EXAMPLE), 193050);
    }
}