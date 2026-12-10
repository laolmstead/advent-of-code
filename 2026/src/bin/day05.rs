use std::collections::HashSet;
use regex::Regex;

fn main() {
    let input = std::fs::read_to_string("inputs/day05.txt").unwrap();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> i64 {
    let ops = parse_operations(input);
    let mut seen = HashSet::new();
    explore(&ops, 0, 3, &mut seen);
    seen.iter().sum()
}

fn part2(input: &str) -> i64 {
    let ops = parse_operations(input);
    let mut seen = HashSet::new();
    let mut stack = vec![0i64];
    seen.insert(0);

    while let Some(value) = stack.pop() {
        for op in &ops {
            let next = apply_part2(value, op);
            if seen.insert(next) {      // true only if next was not already in the set
                stack.push(next);       // explore from it later
            }
        }
    }

    seen.iter().sum()
}

#[derive(Debug)]
enum Op {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Octal,
    Backspace,
}

fn parse_operations(input: &str) -> Vec<Op> {
    let re = Regex::new(
        r"^\[(?:(?P<append>\d+)|\*(?P<mul>\d+)|/(?P<div>\d+)|(?P<from>\d+)->(?P<to>\d+)|(?P<oct>oct)|(?P<bksp>bksp))\]$",
    )
    .unwrap();

    input
        .split_whitespace()
        .filter_map(|token| {
            let caps = re.captures(token)?;
            let num = |name: &str| -> Option<i64> { caps.name(name)?.as_str().parse().ok() };

            if let Some(n) = num("append") {
                Some(Op::Append(n))
            } else if let Some(n) = num("mul") {
                Some(Op::Multiply(n))
            } else if let Some(n) = num("div") {
                Some(Op::Divide(n))
            } else if let (Some(from), Some(to)) = (num("from"), num("to")) {
                Some(Op::Replace(from, to))
            } else if caps.name("oct").is_some() {
                Some(Op::Octal)
            } else {
                Some(Op::Backspace)
            }
        })
        .collect()
}

fn explore(ops: &[Op], value: i64, left: usize, seen: &mut HashSet<i64>) {
    seen.insert(value);
    if left == 0 {
        return;
    }
    for op in ops {
        explore(ops, apply(value, op), left - 1, seen);
    }
}

fn apply(acc: i64, op: &Op) -> i64 {
    let s = acc.to_string();
    match op {
        Op::Append(n) => append_num(&s, *n),
        Op::Multiply(n) => multiply_num(&s, *n),
        Op::Divide(n) => divide_num(&s, *n),
        Op::Replace(from, to) => replace_num(&s, *from, *to),
        Op::Octal => decimal_to_octal(&s),
        Op::Backspace => backspace(&s),
    }
}

fn apply_part2(acc: i64, op: &Op) -> i64 {
    let next = apply(acc, op);
    if next > 9999 { acc } else { next }
}

fn append_num(input: &str, num: i64) -> i64 {
    if input == "0" {
        return num;
    }

    format!("{}{}", input, num).parse().unwrap()
}

fn multiply_num(input: &str, num: i64) -> i64 {
    let input_num: i64 = input.parse().unwrap();
    input_num * num
}

fn divide_num(input: &str, num: i64) -> i64 {
    let input_num: i64 = input.parse().unwrap();
    input_num / num
}

fn replace_num(input: &str, from: i64, to: i64) -> i64 {
    input
        .replace(&from.to_string(), &to.to_string())
        .parse()
        .unwrap()
}

fn decimal_to_octal(input: &str) -> i64 {
    let decimal_num: i64 = input.parse().unwrap();
    let octal_str = format!("{:o}", decimal_num);
    octal_str.parse().unwrap()
}

fn backspace(input: &str) -> i64 {
    let mut chars = input.chars();
    chars.next_back();
    let result: String = chars.collect();
    result.parse().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_part1() {
        const TEST: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(super::part1(TEST), 4268);
    }

    #[test]
    fn test_part2() {
        const TEST: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(super::part2(TEST), 35332647);   
    }
}