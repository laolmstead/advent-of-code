use std::collections::{HashSet};

fn main() {
    let input = std::fs::read_to_string("inputs/day04.txt").unwrap();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> i64 {
    let barcodes = input
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>();

    let mut total_pattern_len: i64 = 0;
    for barcode in barcodes {
        total_pattern_len += shortest_pattern_length(barcode);
    }

    total_pattern_len
}

fn part2(input: &str) -> i64 {
    // todo
    0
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
        // todo
    }
}