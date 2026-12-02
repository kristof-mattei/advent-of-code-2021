use advent_of_code_2021::shared::{PartSolution, Parts};

advent_of_code_2021::solution!(2_070_300_u32, 2_078_985_210_u32);

fn determine_direction(directions: &[Direction]) -> (u32, u32) {
    let mut forward = 0;
    let mut depth = 0;

    for direction in directions {
        match *direction {
            Direction::Up(x) => depth -= x,
            Direction::Down(x) => depth += x,
            Direction::Forward(x) => forward += x,
        }
    }
    (forward, depth)
}

fn determine_direction_2(directions: &[Direction]) -> (u32, u32) {
    let mut forward = 0;
    let mut depth = 0;
    let mut aim = 0;

    for direction in directions {
        match *direction {
            Direction::Up(x) => aim -= x,
            Direction::Down(x) => aim += x,
            Direction::Forward(x) => {
                forward += x;
                depth += aim * x;
            },
        }
    }
    (forward, depth)
}

enum Direction {
    Up(u32),
    Down(u32),
    Forward(u32),
}

fn parse_lines(lines: &[&str]) -> Vec<Direction> {
    let mut instructions = Vec::new();
    for line in lines {
        let pieces: Vec<&str> = line.split(' ').collect();

        let instruction = match (pieces[0], pieces[1].parse::<u32>().unwrap()) {
            ("forward", x) => Direction::Forward(x),
            ("down", x) => Direction::Down(x),
            ("up", x) => Direction::Up(x),
            _ => panic!("OMG what did you give me?"),
        };

        instructions.push(instruction);
    }

    instructions
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let instructions = parse_lines(&lines);

        let (horizontal_position, depth) = determine_direction(&instructions);

        PartSolution::U32(horizontal_position * depth)
    }

    fn part_2(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let instructions = parse_lines(&lines);

        let (horizontal_position, depth) = determine_direction_2(&instructions);

        PartSolution::U32(horizontal_position * depth)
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
        use crate::{determine_direction, parse_lines};

        #[test]
        fn outcome() {
            test_part_1!(2_070_300_u32);
        }

        #[test]
        fn example() {
            let lines = get_example();

            let instructions = parse_lines(&lines);

            let (horizontal_position, depth) = determine_direction(&instructions);

            assert_eq!(horizontal_position, 15);
            assert_eq!(depth, 10);
        }
    }
    mod part_2 {

        use advent_of_code_2021::test_part_2;
        use pretty_assertions::assert_eq;

        use crate::test::get_example;
        use crate::{determine_direction_2, parse_lines};

        #[test]
        fn outcome() {
            test_part_2!(2_078_985_210_u32);
        }

        #[test]
        fn example() {
            let lines = get_example();

            let instructions = parse_lines(&lines);

            let (horizontal_position, depth) = determine_direction_2(&instructions);

            assert_eq!(horizontal_position, 15);
            assert_eq!(depth, 60);
        }
    }
}
