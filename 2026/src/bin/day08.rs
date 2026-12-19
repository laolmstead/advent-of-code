fn main() {
    let input = std::fs::read_to_string("inputs/day08.txt").unwrap();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> String {
    let mut lines = input.lines();
    let seed: String = parse_line(lines.next().expect("Expected seed value!")).to_string();
    let password_start: u64 = parse_line(lines.next()
        .expect("Expected password start value!"))
        .parse()
        .expect("Expected a number!");
    let password_length: u64 = parse_line(lines.next()
        .expect("Expected password length value!"))
        .parse()
        .expect("Expected a number!");

    retrieve_password(&seed, password_start, password_length)
}

fn part2(input: &str) -> String {
    let mut lines = input.lines();
    let seed: String = parse_line(lines.next().expect("Expected seed value!")).to_string();
    let mut password_start: u64 = parse_line(lines.next()
        .expect("Expected password start value!"))
        .parse()
        .expect("Expected a number!");
    password_start += 100000000000000;
    let password_length: u64 = parse_line(lines.next()
        .expect("Expected password length value!"))
        .parse()
        .expect("Expected a number!");

    retrieve_password(&seed, password_start, password_length)
}

fn char_at(seed: &[u8], mut q: u64) -> u8 {
    let l0 = seed.len() as u64;
    while q >= l0 {
        let t = q - l0;                       // offset into the appended part
        // find the step k whose chunk contains t:  k(k-1)/2 <= t < k(k+1)/2
        let mut k = ((2.0 * t as f64).sqrt() as u64).max(1);
        while k * (k + 1) / 2 <= t { k += 1; }
        while k > 1 && (k - 1) * k / 2 > t { k -= 1; }
        let j = t - (k - 1) * k / 2;          // position inside chunk k
        q = 2 * k - 2 - j;                    // where that character was copied from
    }
    seed[q as usize]
}

fn retrieve_password(seed: &str, password_start: u64, password_length: u64) -> String {
    let bytes = seed.as_bytes();
    (password_start - 1..password_start - 1 + password_length)
        .map(|q| char_at(bytes, q) as char)
        .collect()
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
        const TEST: &str = "\
            Seed: abcde
            Password start: 60
            Password length: 8";

        assert_eq!(super::part2(TEST), "edebcaac");
    }
}