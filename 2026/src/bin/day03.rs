use std::collections::{HashSet};

fn main() {
    let input = std::fs::read_to_string("inputs/day03.txt").unwrap();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> i64 {
    let coordinates: HashSet<(i32, i32)> = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.trim().chars().enumerate().filter_map(move |(x, c)| {
                if c == '#' {
                    Some((x as i32, y as i32))
                } else {
                    None
                }
            })
        })
        .collect();

    let count = coordinates
        .iter()
        .flat_map(|&(x, y)| {
            coordinates
                .iter()
                .filter(move |&&(x2, y2)| y2 == y && x2 > x)
                .map(move |&(x2, _)| (x, y, x2 - x))
        })
        .filter(|&(x, y, s)| {
            coordinates.contains(&(x, y + s)) && coordinates.contains(&(x + s, y + s))
        })
        .count();

    count as i64
}

fn part2(input: &str) -> i64 {
        let coordinates: HashSet<(i32, i32)> = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.trim().chars().enumerate().filter_map(move |(x, c)| {
                if c == '#' {
                    Some((x as i32, y as i32))
                } else {
                    None
                }
            })
        })
        .collect();

    let count = coordinates
        .iter()
        .flat_map(|&(x1, y1)| {
            coordinates
                .iter()
                .filter(move |&&p| p != (x1, y1))
                .map(move |&(x2, y2)| (x1, y1, x2 - x1, y2 - y1))
        })
        .filter(|&(x1, y1, dx, dy)| {
            coordinates.contains(&(x1 - dy, y1 + dx)) && coordinates.contains(&(x1 + dx - dy, y1 + dy + dx))
        })
        .count();

    (count / 4) as i64
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_part1() {
        const TEST1: &str = "\
        #...#
        .....
        .....
        .....
        #...#";

        const TEST2: &str = "\
        .#..#
        .....
        .....
        .#..#
        .....";

        const TEST3: &str = "\
        .....
        .....
        .##..
        .##..
        .....";

        const TEST4: &str = "\
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#";

        const TEST5: &str = "\
        #..#
        .##.
        .##.
        #..#";

        const TEST6: &str = "\
        #...#
        .....
        ..#.#
        .....
        #.#.#";

        const TEST7: &str = "\
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#";

        const TEST8: &str = "\
        .##..
        .##.#
        .....
        #.##.
        ..##.";
    
        const TEST9: &str = "\
        #.#.#
        .....
        #.#.#
        .....
        #.#.#";

        const TEST10: &str = "\
        #####
        #####
        #####
        #####
        #####";

        assert_eq!(super::part1(TEST1), 1);
        assert_eq!(super::part1(TEST2), 1);
        assert_eq!(super::part1(TEST3), 1);
        assert_eq!(super::part1(TEST4), 1);
        assert_eq!(super::part1(TEST5), 2);
        assert_eq!(super::part1(TEST6), 2);
        assert_eq!(super::part1(TEST7), 2);
        assert_eq!(super::part1(TEST8), 2);
        assert_eq!(super::part1(TEST9), 5);
        assert_eq!(super::part1(TEST10), 30);
    }

    #[test]
    fn test_part2() {
        const TEST1: &str = "\
        #...#
        .....
        .....
        .....
        #...#";

        const TEST2: &str = "\
        .#...
        ....#
        .....
        #....
        ...#.";

        const TEST3: &str = "\
        ..#..
        .....
        #...#
        .....
        ..#..";

        const TEST4: &str = "\
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....";

        const TEST5: &str = "\
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#";

        const TEST6: &str = "\
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..";

        const TEST7: &str = "\
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#";

        const TEST8: &str = "\
        #######
        #######
        #######
        #######
        #######
        #######
        #######";

        assert_eq!(super::part2(TEST1), 1);
        assert_eq!(super::part2(TEST2), 1);
        assert_eq!(super::part2(TEST3), 1);
        assert_eq!(super::part2(TEST4), 1);
        assert_eq!(super::part2(TEST5), 6);
        assert_eq!(super::part2(TEST6), 6);
        assert_eq!(super::part2(TEST7), 5);
        assert_eq!(super::part2(TEST8), 196);

    }
}