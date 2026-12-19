fn main() {
    let input = std::fs::read_to_string("inputs/day08.txt").unwrap();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> String {
    let mut lines = input.lines();
    let mut seed: String = parse_line(lines.next().expect("Expected seed value!")).to_string();
    let password_start: usize = parse_line(lines.next()
        .expect("Expected password start value!"))
        .parse()
        .expect("Expected a number!");
    let password_length: usize = parse_line(lines.next()
        .expect("Expected password length value!"))
        .parse()
        .expect("Expected a number!");

    let mut current: usize = 1;
    while seed.len() < password_start + password_length + 1 {
        let start: usize = current - 1;
        let segment = &seed[start..start+current];
        let chars: Vec<char> = segment.chars().collect();
        for c in chars.iter().rev() {
            seed.push(*c);
        }
        
        current += 1;
    }

    seed[password_start-1..password_start+password_length-1].to_string()
}

fn part2(input: &str) -> String {
    // todo:
    "I am large, I contain multitudes".to_string()
}

fn parse_line(line: &str) -> &str {
    line.split_once(":").expect("Expected a : separator!").1.trim()
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_part1() {
        const TEST: &str = "\
            Seed: abcde
            Password start: 60
            Password length: 8";

        assert_eq!(super::part1(TEST), "dceacbed");
    }

    #[test]
    fn test_part2() {
        // todo
    }
}