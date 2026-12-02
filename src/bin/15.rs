use std::cell::Cell;
use std::collections::BinaryHeap;

use advent_of_code_2021::shared::{PartSolution, Parts};
use hashbrown::HashMap;

advent_of_code_2021::solution!(604_u32, 2907_u32);

type Chiton = (u32, Cell<bool>);
type Coordinates = (usize, usize);

fn parse_lines(lines: &[&str]) -> Vec<Vec<Chiton>> {
    let mut field = Vec::new();

    for line in lines {
        field.push(
            line.chars()
                .map(|x| x.to_digit(10).unwrap())
                .map(|x| (x, Cell::new(false)))
                .collect(),
        );
    }

    field
}

fn get_neighbors<T>(
    chiton_field: &[Vec<T>],
    (row_index, column_index): Coordinates,
) -> Vec<Coordinates> {
    let mut neighbors = Vec::new();

    let rows = chiton_field.len();
    let columns = chiton_field.get(row_index).map_or_default(Vec::len);

    let left = column_index.checked_sub(1);
    let up = row_index.checked_sub(1);

    let right = (column_index + 1 < columns).then_some(column_index + 1);
    let down = (row_index + 1 < rows).then_some(row_index + 1);

    // up
    if let Some(u) = up {
        neighbors.push((u, column_index));
    }

    // right
    if let Some(r) = right {
        neighbors.push((row_index, r));
    }

    // down
    if let Some(d) = down {
        neighbors.push((d, column_index));
    }

    // left
    if let Some(l) = left {
        neighbors.push((row_index, l));
    }

    neighbors
}

fn reconstruct_path(
    came_from: &HashMap<Coordinates, Coordinates>,
    mut current: Coordinates,
) -> Vec<Coordinates> {
    let mut total_path = vec![current];

    while let Some(c) = came_from.get(&current) {
        total_path.push(*c);

        current = *c;
    }

    total_path.reverse();
    total_path
}

fn distance(field: &[Vec<Chiton>], current: Coordinates, neighbor: Coordinates) -> u32 {
    // initially I only had the neighbor's value here, but adding the current value increases
    // variability and speeds up the algorithm
    field[current.0][current.1].0 + field[neighbor.0][neighbor.1].0
}

fn heuristic(field: &[Vec<Chiton>], current: Coordinates) -> u32 {
    // initially I only had the neighbor's value here, but adding the current value increases
    // variability and speeds up the algorithm
    // field[current.0][current.1] + field[neighbor.0][neighbor.1]

    u32::try_from((field.len() - current.0) + (field[0].len() - current.1)).unwrap()
}

#[derive(PartialEq, Eq)]
struct Node(Coordinates, u32);

impl Ord for Node {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.1.cmp(&self.1)
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn a_star(field: &mut [Vec<Chiton>], start: Coordinates, goal: Coordinates) -> Vec<Coordinates> {
    let mut open_set = BinaryHeap::from([Node(start, heuristic(field, start))]);

    let mut came_from = HashMap::<Coordinates, Coordinates>::new();

    let mut g_score: HashMap<_, _> = HashMap::from([(start, 0)]);

    while let Some(node) = open_set.pop() {
        let coordinates = node.0;

        field[coordinates.0][coordinates.1].1.set(true);

        if coordinates == goal {
            return reconstruct_path(&came_from, coordinates);
        }

        let neighbors = get_neighbors(field, coordinates);

        for neighbor in neighbors {
            let tentative_g_score =
                g_score.get(&coordinates).unwrap() + distance(field, coordinates, neighbor);

            if tentative_g_score < *g_score.get(&neighbor).unwrap_or(&u32::MAX) {
                came_from.insert(neighbor, coordinates);

                g_score.insert(neighbor, tentative_g_score);

                let g_score_with_heuristic = tentative_g_score + heuristic(field, neighbor);

                open_set.push(Node(neighbor, g_score_with_heuristic));
            }
        }
    }

    panic!("No solution found")
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let mut parsed = parse_lines(&lines);

        let max_row = parsed.len() - 1;
        let max_col = parsed[0].len() - 1;

        let cheapest = a_star(&mut parsed, (0, 0), (max_row, max_col));

        dump_field(&parsed);

        PartSolution::U32(
            cheapest
                .iter()
                .skip(1)
                .map(|&(r, c)| (parsed[r][c]).0)
                .sum::<u32>(),
        )
    }

    fn part_2(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let mut parsed = parse_lines(&lines);

        duplicate_x_times(&mut parsed, 4);

        let max_row = parsed.len() - 1;
        let max_col = parsed[0].len() - 1;

        let cheapest = a_star(&mut parsed, (0, 0), (max_row, max_col));

        PartSolution::U32(
            cheapest
                .iter()
                .skip(1)
                .map(|&(r, c)| (parsed[r][c]).0)
                .sum::<u32>(),
        )
    }
}

fn roll_over_after_9(val: &mut u32) {
    *val += 1;

    if *val > 9 {
        *val = 1;
    }
}

fn dump_field(field: &[Vec<Chiton>]) {
    for r in field {
        for c in r {
            let color: u32 = if c.1.get() { 31 } else { 0 };
            print!("\x1b[{}m{}\x1b[0m", color, c.0);
        }

        println!();
    }
}

fn duplicate_x_times(original: &mut Vec<Vec<Chiton>>, times: u32) {
    for r in &mut *original {
        let mut to_roll_over_and_re_insert = r.clone();

        for _ in 0..times {
            for f in &mut to_roll_over_and_re_insert {
                roll_over_after_9(&mut f.0);
            }

            let mut clone = to_roll_over_and_re_insert.clone();

            r.append(&mut clone);
        }
    }

    let mut to_roll_over_and_re_insert = original
        .iter()
        .map(|v| Vec::from_iter(v.clone()))
        .collect::<Vec<_>>();

    for _ in 0..times {
        // bump all numbers
        for inner in &mut to_roll_over_and_re_insert {
            for f in inner {
                roll_over_after_9(&mut f.0);
            }
        }

        let mut clone = to_roll_over_and_re_insert.clone();

        original.append(&mut clone);
    }
}

#[cfg(test)]
mod test {
    use std::sync::LazyLock;

    use advent_of_code_2021::shared::solution::{read_file_examples, read_file_examples_part};

    use crate::DAY;

    fn get_example() -> Vec<&'static str> {
        static EXAMPLE: LazyLock<String> = LazyLock::new(|| read_file_examples(&DAY));

        EXAMPLE.lines().collect()
    }

    fn get_example_5x() -> Vec<&'static str> {
        static EXAMPLE: LazyLock<String> = LazyLock::new(|| read_file_examples_part(&DAY, 2));

        EXAMPLE.lines().collect()
    }

    mod part_1 {

        use advent_of_code_2021::test_part_1;
        use pretty_assertions::assert_eq;

        use super::get_example;
        use crate::{a_star, dump_field, parse_lines};

        #[test]
        fn outcome() {
            test_part_1!(604_u32);
        }

        #[test]
        fn example() {
            let lines = get_example();

            let mut parsed = parse_lines(&lines);

            let max_row = parsed.len() - 1;
            let max_col = parsed[0].len() - 1;

            let cheapest = a_star(&mut parsed, (0, 0), (max_row, max_col));

            dump_field(&parsed);

            assert_eq!(
                40,
                cheapest
                    .iter()
                    .skip(1)
                    .map(|&(r, c)| (parsed[r][c]).0)
                    .sum::<u32>()
            );
        }
    }

    mod part_2 {

        use advent_of_code_2021::test_part_2;
        use pretty_assertions::assert_eq;

        use super::{get_example, get_example_5x};
        use crate::{a_star, duplicate_x_times, parse_lines};

        #[test]
        fn outcome() {
            test_part_2!(2907_u32);
        }

        #[test]
        fn example() {
            let lines = get_example_5x();

            let mut parsed = parse_lines(&lines);

            let max_row = parsed.len() - 1;
            let max_col = parsed[0].len() - 1;

            let cheapest = a_star(&mut parsed, (0, 0), (max_row, max_col));

            assert_eq!(
                315,
                cheapest
                    .iter()
                    .skip(1)
                    .map(|&(r, c)| (parsed[r][c]).0)
                    .sum::<u32>()
            );
        }
        #[test]
        fn duplication() {
            let lines = get_example();
            let lines_5x = get_example_5x();

            let mut parsed = parse_lines(&lines);

            let parsed_5x = parse_lines(&lines_5x);

            duplicate_x_times(&mut parsed, 4);

            assert_eq!(parsed, parsed_5x);
        }
    }
}
