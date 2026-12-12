use std::collections::{HashMap, HashSet, VecDeque};

fn main() {
    let input = std::fs::read_to_string("inputs/day06.txt").unwrap();

    let real_coordinates: HashMap<i64, (i64, i64)> = HashMap::from([
        (1, (47,30)),
        (2, (29,59)),
        (3, (56,35))
    ]);

    println!("Part 1: {}", part1(&input));
    let (x, y) = part2(&input, &real_coordinates, 2026);
    println!("Part 2: {x},{y}");
}

fn part1(input: &str) -> i64 {
    let graph: HashMap<i64, HashSet<i64>> = parse_graph(input);

    // find the border nodes (degree < 4)
    let border_nodes: Vec<i64> = graph
        .iter()
        .filter(|(_node, neighbors)| neighbors.len() < 4)
        .map(|(&node, _neighbors)| node)
        .collect();
    
    bfs(&graph, &border_nodes).expect("graph has no nodes")
}

fn part2(input: &str, real_coordinates: &HashMap<i64, (i64, i64)>, node: i64) -> (i64, i64) {
    let graph: HashMap<i64, HashSet<i64>> = parse_graph(input);

    // find a corner
    let (&corner, neighbors) = graph
        .iter()
        .find(|(_node, neighbors)| neighbors.len() == 2)
        .expect("Graph must have at least one corner");

    let mut iter = neighbors.iter().copied();
    let right_start = iter.next().unwrap();
    let down_start = iter.next().unwrap();

    let mut visited = HashSet::new();
    let top_row: Vec<i64> = walk_edge(&graph, corner, right_start, &mut visited);
    let left_col: Vec<i64> = walk_edge(&graph, corner, down_start, &mut visited);

    let width = top_row.len();
    let height = left_col.len();

    let mut local_coordinates: HashMap<i64, (i64, i64)> = HashMap::new();

    let mut grid = vec![vec![0; width]; height];
    for row in 0..height {
        for col in 00..width {
            if row == 0 {
                grid[row][col] = top_row[col];
            }
            else if col == 0 {
                grid[row][col] = left_col[row];
            }
            else {
                let up = grid[row-1][col];
                let left = grid[row][col-1];
                let diag = grid[row-1][col-1];
                grid[row][col] = *graph[&up]
                .intersection(&graph[&left])
                .find(|&&n| n != diag)
                .unwrap()
            }

            if grid[row][col] == 1 || grid[row][col] == 2 || grid[row][col] == 3 || grid[row][col] == node {
                local_coordinates.insert(grid[row][col], (col as i64, row as i64));
            }
        }
    }

    let (m, t) = solve_transform(&local_coordinates, real_coordinates);
    let local_node = *local_coordinates.get(&node).expect("node not in grid");
    transform(&m, t, local_node)
}

fn parse_graph(input: &str) -> HashMap<i64, HashSet<i64>> {
    let mut graph: HashMap<i64, HashSet<i64>> = HashMap::new();

    for line in input.lines() {
        let (left, right) = line.trim().split_once('-').unwrap();
        let l: i64 = left.parse().unwrap();

        for target in right.split(',') {
            let r: i64 = target.parse().unwrap();
            graph.entry(l).or_default().insert(r);
            graph.entry(r).or_default().insert(l);
        }
    }
    graph
}

fn bfs(graph: &HashMap<i64, HashSet<i64>>, border_nodes: &Vec<i64>) -> Option<i64> {
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();
    let mut last_visited = None;

    for &node in border_nodes {
        queue.push_back(node);
        visited.insert(node);
    }

    while let Some(current) = queue.pop_front() {
        last_visited = Some(current);

        if let Some(neighbors) = graph.get(&current) {
            for &next in neighbors {
                if visited.insert(next) {
                    queue.push_back(next);
                }
            }
        }
    }

    last_visited
}

fn walk_edge(graph: &HashMap<i64, HashSet<i64>>, corner: i64, first_step: i64, visited: &mut HashSet<i64>) -> Vec<i64> {
    let mut edge = vec![corner, first_step];
    visited.insert(corner);
    visited.insert(first_step);

    let mut current = first_step;

    while graph[&current].len() != 2 {
        let next = graph[&current]
        .iter()
        .copied()
        .find(|&n| !visited.contains(&n) && graph[&n].len() < 4)
        .expect("Broken border edge");

        edge.push(next);
        visited.insert(next);
        current = next;
    }

    edge
}

fn solve_transform(
    local_coordinates: &HashMap<i64, (i64, i64)>,
    real_coordinates: &HashMap<i64, (i64, i64)>,
) -> ([[i64; 2]; 2], (i64, i64)) {
    let local = [1, 2, 3].map(|id| local_coordinates[&id]);
    let real = [1, 2, 3].map(|id| real_coordinates[&id]);

    let sub = |p: (i64, i64), q: (i64, i64)| (p.0 - q.0, p.1 - q.1);
    let a1 = sub(local[1], local[0]);
    let a2 = sub(local[2], local[0]);
    let b1 = sub(real[1], real[0]);
    let b2 = sub(real[2], real[0]);

    // A and B have the difference vectors as columns
    let det = a1.0 * a2.1 - a2.0 * a1.1;
    let adj = [[a2.1, -a2.0], [-a1.1, a1.0]]; // adjugate of A
    let b = [[b1.0, b2.0], [b1.1, b2.1]];

    let mut m = [[0i64; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            m[i][j] = (b[i][0] * adj[0][j] + b[i][1] * adj[1][j]) / det;
        }
    }

    let t = (
        real[0].0 - (m[0][0] * local[0].0 + m[0][1] * local[0].1),
        real[0].1 - (m[1][0] * local[0].0 + m[1][1] * local[0].1),
    );
    (m, t)
}

fn transform(m: &[[i64; 2]; 2], t: (i64, i64), p: (i64, i64)) -> (i64, i64) {
    (
        m[0][0] * p.0 + m[0][1] * p.1 + t.0,
        m[1][0] * p.0 + m[1][1] * p.1 + t.1,
    )
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    #[test]
    fn test_part1() {
        const TEST: &str = "\
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3";
        assert_eq!(super::part1(TEST), 6);
    }

    #[test]
    fn test_part2() {
        const TEST: &str = "\
            7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3";

        let coordinates: HashMap<i64, (i64, i64)> = HashMap::from([
            (1, (11,20)),
            (2, (10,22)),
            (3, (12,20))
        ]);

        assert_eq!(super::part2(TEST, &coordinates, 7), (12,22));
    }
}