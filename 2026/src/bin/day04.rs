fn main() {
    let input = std::fs::read_to_string("inputs/day04.txt").unwrap();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> i64 {
    input
        .lines()
        .map(|line| shortest_pattern_length(line.trim()))
        .sum()
}

fn part2(input: &str) -> i64 {
    let joined: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    shortest_pattern_length(&joined)
}

fn shortest_pattern_length(barcode: &str) -> i64 {
    let chars: Vec<char> = barcode.chars().collect();
    let mut pattern_len: i64 = 0;
    for len in 1..=chars.len() {
        let mut slots: Vec<Option<char>>= vec![None; len];
        let mut ok: bool = true;
        for (i, &c) in chars.iter().enumerate() {
            if c != '?' {
                let slot_index = i % len;
                if let Some(existing) = slots[slot_index] {
                    if existing != c {
                        ok = false;
                        break;
                    }
                } else {
                    slots[slot_index] = Some(c);
                }
            }
        }
        if ok {
            pattern_len += len as i64;
            break;
        }
    }

    pattern_len
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_part1() {
        const TEST: &str = "\
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???";

        assert_eq!(super::part1(TEST), 16);
    }

    #[test]
    fn test_part2() {
        const TEST: &str = "\
        rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r";

        assert_eq!(super::part2(TEST), 16);
    }
}