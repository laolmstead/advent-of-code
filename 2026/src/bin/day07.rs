use std::collections::HashMap;

enum Rule<'a> {
    At(i64, i64),
    Offset { dx: i64, dy: i64, from: &'a str },
    Between(&'a str, &'a str),
}

fn main() {
    let input = std::fs::read_to_string("inputs/day07.txt").unwrap();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> String {
    let rules: HashMap<&str, Rule> = input.lines().map(parse_line).collect();

    let mut cache: HashMap<&str, (i64, i64)> = HashMap::new();

    let (x, y) = resolve_recursive("SHOVEL", &rules, &mut cache);
    format!("{x},{y}")
}

fn part2(input: &str) -> String {
    let rules: HashMap<&str, Rule> = input.lines().map(parse_line).collect();

    let mut cache: HashMap<&str, (i64, i64)> = HashMap::new();

    let (x, y) = resolve_linear_system();
    format!("{x},{y}")
}

fn parse_line<'a>(line: &'a str) -> (&'a str, Rule<'a>) {
    let words: Vec<&str> = line.split_whitespace().collect();
    match words.as_slice() {
        [name, "is", "at", coords] => {
            let (x, y) = parse_pair(coords);
            (name, Rule::At(x, y))
        }
        [name, "is", offset, "from", from] => {
            let (dx, dy) = parse_pair(offset);
            (name, Rule::Offset { dx, dy, from })
        }
        [name, "is", "between", a, "and", b] => (name, Rule::Between(a, b)),
        _ => panic!("unrecognized line: {line}"),
    }
}

fn parse_pair(s: &str) -> (i64, i64) {
    let (a, b) = s.split_once(',').unwrap();
    (a.parse().unwrap(), b.parse().unwrap())
}

fn resolve_recursive<'a>(
    name: &'a str,
    rules: &HashMap<&'a str, Rule<'a>>,
    cache: &mut HashMap<&'a str, (i64, i64)>,
) -> (i64, i64) {
    if let Some(&p) = cache.get(name) {
        return p;
    }
    let p = match &rules[name] {
        Rule::At(x, y) => (*x, *y),
        Rule::Offset { dx, dy, from } => {
            let (x, y) = resolve_recursive(from, rules, cache);
            (x + dx, y + dy)
        }
        Rule::Between(a, b) => {
            let (ax, ay) = resolve_recursive(a, rules, cache);
            let (bx, by) = resolve_recursive(b, rules, cache);
            ((ax + bx) / 2, (ay + by) / 2)
        }
    };

    cache.insert(name, p);
    p
}

fn resolve_linear_system<'a>() -> (i64, i64) {

    (0, 0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_part1() {
        const TEST: &str = "\
            A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B";

        assert_eq!(super::part1(TEST), "10185,13797");
    }

    #[test]
    fn test_part2() {
        const TEST: &str = "\
            M is at 100,100
            M is between U and V
            V is +10,+20 from U
            X is +5,+5 from U
            G is +0,-0 from H
            K is -3,+4 from X";

        assert_eq!(super::part2(TEST), "100,95");
    }
}