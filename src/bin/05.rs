use std::cmp;

use advent_of_code_2021::shared::{PartSolution, Parts};
use regex::Regex;

advent_of_code_2021::solution!(4993_u32, 21101_u32);

#[derive(Debug)]
struct VentLine {
    x1: u32,
    y1: u32,
    x2: u32,
    y2: u32,
}

impl VentLine {
    fn new(x1: u32, y1: u32, x2: u32, y2: u32) -> VentLine {
        VentLine { x1, y1, x2, y2 }
    }
    fn is_horizontal_or_vertical(&self) -> bool {
        self.x1 == self.x2 || self.y1 == self.y2
    }
}

fn parse_lines(lines: &[&str], include_diagonal: bool) -> Vec<VentLine> {
    let regex = Regex::new(r"(\d+),(\d+) -> (\d+),(\d+)").unwrap();

    let mut vent_lines = Vec::new();

    for line in lines {
        let captures = regex.captures(line.trim()).unwrap();

        let x1 = captures[1].parse::<u32>().unwrap();
        let y1 = captures[2].parse::<u32>().unwrap();
        let x2 = captures[3].parse::<u32>().unwrap();
        let y2 = captures[4].parse::<u32>().unwrap();

        let vent_line = VentLine::new(x1, y1, x2, y2);

        if vent_line.is_horizontal_or_vertical() || include_diagonal {
            vent_lines.push(vent_line);
        }
    }

    vent_lines
}

fn calculate_overlap_of_2(vent_lines: &[VentLine]) -> u32 {
    let x_max = vent_lines
        .iter()
        .map(|vl| cmp::max(vl.x1, vl.x2))
        .max()
        .unwrap();
    let y_max = vent_lines
        .iter()
        .map(|vl| cmp::max(vl.y1, vl.y2))
        .max()
        .unwrap();

    // println!("x max: {}, y max: {}", x_max, y_max);

    let mut field: Vec<Vec<u32>> = Vec::new();

    for _ in 0..=y_max {
        field.push(std::iter::repeat_n(0, usize::try_from(x_max).unwrap() + 1).collect::<Vec<_>>());
    }

    for vent_line in vent_lines {
        for &(x, y) in &generate_coordinates_in_between(vent_line) {
            let x = usize::try_from(x).unwrap();
            let y = usize::try_from(y).unwrap();

            field[y][x] += 1;
        }
    }

    // for row in &field {
    //     for c in row {
    //         match c {
    //             0 => print!("."),
    //             x => print!("{}", x),
    //         }
    //     }

    //     println!();
    // }

    let count_of_over_2: usize = field
        .iter()
        .map(|r| r.iter().filter(|c| **c >= 2).count())
        .sum();

    u32::try_from(count_of_over_2).unwrap()
}

fn generate_coordinates_in_between(vent_line: &VentLine) -> Vec<(u32, u32)> {
    let mut in_between: Vec<(u32, u32)> = Vec::new();

    // let x_diff = cmp::max(vent_line.x1, vent_line.x2) - cmp::min(vent_line.x1, vent_line.x2);
    // let y_diff = cmp::max(vent_line.y1, vent_line.y2) - cmp::min(vent_line.y1, vent_line.y2);

    // println!("Vec: {:?}", vent_line);

    let x_range: Vec<u32> = if vent_line.x1 <= vent_line.x2 {
        (vent_line.x1..=vent_line.x2).collect()
    } else {
        (vent_line.x2..=vent_line.x1).rev().collect()
    };

    // println!("x_range: {:?}", x_range);

    let y_range: Vec<u32> = if vent_line.y1 <= vent_line.y2 {
        (vent_line.y1..=vent_line.y2).collect()
    } else {
        (vent_line.y2..=vent_line.y1).rev().collect()
    };

    // println!("y_range: {:?}", y_range);

    // diagonal
    if x_range.len() == y_range.len() {
        for i in 0..x_range.len() {
            in_between.push((x_range[i], y_range[i]));
        }
    } else {
        for x in &x_range {
            for y in &y_range {
                in_between.push((*x, *y));
            }
        }
    }

    in_between
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let vent_lines: Vec<VentLine> = parse_lines(&lines, false);

        let overlap_of_2 = calculate_overlap_of_2(&vent_lines);

        PartSolution::U32(overlap_of_2)
    }

    fn part_2(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let vent_lines: Vec<VentLine> = parse_lines(&lines, true);

        let overlap_of_2 = calculate_overlap_of_2(&vent_lines);

        PartSolution::U32(overlap_of_2)
    }
}

#[cfg(test)]
mod test {
    use std::sync::LazyLock;

    use advent_of_code_2021::shared::solution::read_file_examples;

    use crate::DAY;

    fn get_example() -> Vec<&'static str> {
        static EXAMPLE: LazyLock<String> = LazyLock::new(|| read_file_examples(&DAY));

        EXAMPLE.lines().collect()
    }

    mod part_1 {

        use advent_of_code_2021::test_part_1;
        use pretty_assertions::assert_eq;

        use crate::test::get_example;
        use crate::{VentLine, calculate_overlap_of_2, parse_lines};

        #[test]
        fn outcome() {
            test_part_1!(4993_u32);
        }

        #[test]
        fn example() {
            let lines = get_example();

            let vent_lines: Vec<VentLine> = parse_lines(&lines, false);

            let overlap_of_2 = calculate_overlap_of_2(&vent_lines);

            assert_eq!(overlap_of_2, 5);
        }
    }

    mod part_2 {

        use advent_of_code_2021::test_part_2;
        use pretty_assertions::assert_eq;

        use crate::test::get_example;
        use crate::{VentLine, calculate_overlap_of_2, parse_lines};

        #[test]
        fn outcome() {
            test_part_2!(21101_u32);
        }

        #[test]
        fn example() {
            let lines = get_example();

            let vent_lines: Vec<VentLine> = parse_lines(&lines, true);

            let overlap_of_2 = calculate_overlap_of_2(&vent_lines);

            assert_eq!(overlap_of_2, 12);
        }
    }
}
