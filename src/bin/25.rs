use core::fmt;

use advent_of_code_2021::shared::{PartSolution, Parts};
use hashbrown::HashSet;

advent_of_code_2021::solution!(329_u32);

#[derive(PartialEq, Eq, Debug)]
enum Cucumber {
    East,
    South,
}

impl fmt::Display for Cucumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Cucumber::East => write!(f, ">"),
            Cucumber::South => write!(f, "v"),
        }
    }
}

#[derive(PartialEq, Eq, Debug)]
struct Board {
    cucumbers: Vec<Vec<Option<Cucumber>>>,
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in &self.cucumbers {
            for maybe_cucumber in row {
                match *maybe_cucumber {
                    Some(ref c) => write!(f, "{}", c),
                    None => write!(f, "."),
                }?;
            }

            writeln!(f)?;
        }
        Ok(())
    }
}

impl Board {
    fn x_dim(&self) -> usize {
        self.cucumbers.len()
    }

    fn y_dim(&self) -> usize {
        self.cucumbers.first().map_or_default(Vec::len)
    }

    fn try_move(
        &mut self,
        x: usize,
        y: usize,
        invalid_targets: &HashSet<(usize, usize)>,
    ) -> Option<(usize, usize)> {
        let x_dim = self.x_dim();
        let y_dim = self.y_dim();

        let cucumber = self.cucumbers.get(x).and_then(|r| match r.get(y) {
            Some(c) => c.as_ref(),
            None => None,
        });

        match cucumber {
            Some(&Cucumber::East) => {
                let new_y = (y + 1) % y_dim;

                if self.cucumbers[x][new_y].is_none() && !invalid_targets.contains(&(x, new_y)) {
                    self.cucumbers[x][y] = None;
                    self.cucumbers[x][new_y] = Some(Cucumber::East);

                    Some((x, new_y))
                } else {
                    None
                }
            },
            Some(&Cucumber::South) => {
                let new_x = (x + 1) % x_dim;

                if self.cucumbers[new_x][y].is_none() && !invalid_targets.contains(&(new_x, y)) {
                    self.cucumbers[x][y] = None;
                    self.cucumbers[new_x][y] = Some(Cucumber::South);

                    Some((new_x, y))
                } else {
                    None
                }
            },
            None => None,
        }
    }
}

fn parse_lines(input: &[&str]) -> Board {
    let mut cucumbers = Vec::new();

    for line in input {
        let mut board_line = Vec::new();

        for c in line.chars() {
            board_line.push(match c {
                'v' => Some(Cucumber::South),
                '>' => Some(Cucumber::East),
                '.' => None,
                _ => unreachable!(),
            });
        }

        cucumbers.push(board_line);
    }

    Board { cucumbers }
}

fn move_cucumbers_in_direction(board: &mut Board, direction: Cucumber) -> bool {
    let mut moved = HashSet::new();
    let mut invalid = HashSet::new();

    let expected = Some(direction);

    for x in 0..board.x_dim() {
        for y in 0..board.y_dim() {
            if !moved.contains(&(x, y))
                && board.cucumbers[x][y] == expected
                && let Some(r) = board.try_move(x, y, &invalid)
            {
                invalid.insert((x, y));
                moved.insert(r);
            }
        }
    }

    !moved.is_empty()
}

fn move_cucumbers(board: &mut Board) -> u32 {
    println!("Initial state: \n{}", board);
    let mut step = 0;
    loop {
        step += 1;
        let moved_east = move_cucumbers_in_direction(board, Cucumber::East);
        let moved_south = move_cucumbers_in_direction(board, Cucumber::South);

        println!("After step {}:\n{}", step, board);
        if !moved_east && !moved_south {
            break;
        }
    }

    step
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let mut board = parse_lines(&lines);

        let steps_taken = move_cucumbers(&mut board);

        PartSolution::U32(steps_taken)
    }

    fn part_2(&self, input: &str) -> PartSolution {
        let _lines: Vec<&str> = input.lines().collect();

        PartSolution::None
    }
}

#[cfg(test)]
mod test {
    use std::sync::LazyLock;

    use advent_of_code_2021::shared::solution::{read_file_examples, read_file_examples_part};

    use crate::DAY;

    fn get_smaller_example() -> Vec<&'static str> {
        static EXAMPLE: LazyLock<String> = LazyLock::new(|| read_file_examples_part(&DAY, 2));

        EXAMPLE.lines().collect()
    }

    fn get_example() -> Vec<&'static str> {
        static EXAMPLE: LazyLock<String> = LazyLock::new(|| read_file_examples(&DAY));

        EXAMPLE.lines().collect()
    }

    mod part_1 {

        use advent_of_code_2021::test_part_1;
        use pretty_assertions::assert_eq;

        use super::get_example;
        use crate::test::get_smaller_example;
        use crate::{Board, Cucumber, move_cucumbers, move_cucumbers_in_direction, parse_lines};

        #[test]
        fn outcome() {
            test_part_1!(329_u32);
        }
        #[test]
        fn parse_test() {
            let input = "...>>>>>...";

            let parsed = parse_lines(&[input]);

            let expected = Board {
                cucumbers: vec![vec![
                    None,
                    None,
                    None,
                    Some(Cucumber::East),
                    Some(Cucumber::East),
                    Some(Cucumber::East),
                    Some(Cucumber::East),
                    Some(Cucumber::East),
                    None,
                    None,
                    None,
                ]],
            };

            assert_eq!(expected, parsed);
        }

        #[test]
        fn smaller_example() {
            let example_lines = get_smaller_example();

            let mut board = parse_lines(&example_lines);

            move_cucumbers_in_direction(&mut board, Cucumber::East);
            move_cucumbers_in_direction(&mut board, Cucumber::South);

            move_cucumbers_in_direction(&mut board, Cucumber::East);
            move_cucumbers_in_direction(&mut board, Cucumber::South);

            move_cucumbers_in_direction(&mut board, Cucumber::East);
            move_cucumbers_in_direction(&mut board, Cucumber::South);

            move_cucumbers_in_direction(&mut board, Cucumber::East);
            move_cucumbers_in_direction(&mut board, Cucumber::South);

            let expected = [
                ">......", "..v....", "..>.v..", ".>.v...", "...>...", ".......", "v......",
            ];

            let parsed_expected = parse_lines(&expected);
            println!("{}", parsed_expected);
            println!("{}", board);
            assert_eq!(parse_lines(&expected), board);
        }

        #[test]
        fn example() {
            let example_lines = get_example();

            let mut board = parse_lines(&example_lines);

            move_cucumbers(&mut board);

            let expected = [
                "..>>v>vv..",
                "..v.>>vv..",
                "..>>v>>vv.",
                "..>>>>>vv.",
                "v......>vv",
                "v>v....>>v",
                "vvv.....>>",
                ">vv......>",
                ".>v.vv.v..",
            ];

            assert_eq!(parse_lines(&expected), board);
        }

        #[test]
        fn example_after_steps() {
            let example_lines = get_example();

            let mut board = parse_lines(&example_lines);

            let steps_taken = move_cucumbers(&mut board);

            assert_eq!(58, steps_taken);
        }
    }
}
