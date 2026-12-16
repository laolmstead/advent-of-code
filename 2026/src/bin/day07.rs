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
    let rules: Vec<(&str, Rule)> = input.lines().map(parse_line).collect();

    let mut index: HashMap<&str, usize> = HashMap::new();

    let (x, y) = resolve_linear_system("X", &rules, &mut index);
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

const EPS: f64 = 1e-9;

fn resolve_linear_system<'a>(
    name: &'a str,
    rules: &Vec<(&'a str, Rule<'a>)>,
    index: &mut HashMap<&'a str, usize>
) -> (i64, i64) {
    for (n, rule) in rules {
        let next = index.len();
        index.entry(n).or_insert(next);

        match rule {
            Rule::At(_, _) => {}
            Rule::Offset { from,.. } => {
                let next = index.len();
                index.entry(from).or_insert(next);
            }
            Rule::Between(a, b) => {
                for operand in [a, b] {
                    let next = index.len();
                    index.entry(operand).or_insert(next);
                }
            }
        }
    }

    let n = index.len();
    let mut matrix = vec![vec![0.0_f64; n + 2]; rules.len()];

    for (row, (name, rule)) in rules.iter().enumerate() {
        match rule {
            Rule::At(x, y ) => {
                matrix[row][index[name]] += 1.0;
                matrix[row][n] = *x as f64;
                matrix[row][n + 1] = *y as f64;
            }
            Rule::Offset {dx, dy, from} => {
                matrix[row][index[name]] += 1.0;
                matrix[row][index[from]] -= 1.0;
                matrix[row][n] = *dx as f64;
                matrix[row][n + 1] = *dy as f64;
            }
            Rule::Between(a, b) => {
                matrix[row][index[name]] += 2.0;
                matrix[row][index[a]] -= 1.0;
                matrix[row][index[b]] -= 1.0;
            }
        }
    }

    reduce(&mut matrix, index.len());

    let col = index[&name];

    let row = matrix
        .iter()
        .find(|row| row[col].abs() > EPS)
        .expect(&format!("{name} has no pivot row"));

    let determined = (0..n).all(|c| c == col || row[c].abs() < EPS);
    assert!(determined, "{name} is not uniquely determined");

    let x = row[n].round() as i64;
    let y = row[n + 1].round() as i64;

    (x, y)
}

fn reduce(matrix: &mut Vec<Vec<f64>>, n: usize) {
    let rows = matrix.len();
    let mut pivot_row = 0;

    for col in 0..n {
        if pivot_row == rows {
            break;
        }

        let best = (pivot_row..rows)
            .max_by(|&a, &b| matrix[a][col].abs().total_cmp(&matrix[b][col].abs()))
            .unwrap();
        if matrix[best][col].abs() < EPS {
            continue;
        }
        matrix.swap(pivot_row, best);

        let p = matrix[pivot_row][col];
        for v in matrix[pivot_row].iter_mut() {
            *v /= p;
        }

        let pivot = matrix[pivot_row].clone();
        for r in 0..rows {
            if r == pivot_row {
                continue;
            }
            let f = matrix[r][col];
            if f.abs() < EPS {
                continue;
            }
            for c in 0..n + 2 {
                matrix[r][c] -= f * pivot[c];
            }
        }

        pivot_row += 1;
    }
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