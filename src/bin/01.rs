use advent_of_code_2021::shared::{PartSolution, Parts};

advent_of_code_2021::solution!(1722_u32, 1748_u32);

fn parse_lines(lines: &[&str]) -> Vec<u32> {
    lines.iter().map(|s| s.parse::<u32>().unwrap()).collect()
}

fn count_increments(list: &[u32]) -> u32 {
    let mut count = 0;
    for i in list.array_windows::<2>() {
        if i[1] > i[0] {
            count += 1;
        }
    }

    count
}

fn count_window_of_3_increments(list: &[u32]) -> u32 {
    let mut count = 0;
    let mut previous_window: u32 = 0;

    for i in list.array_windows::<3>() {
        let current_window: u32 = i.iter().sum();

        if current_window > previous_window {
            count += 1;
        }

        previous_window = current_window;
    }

    count - 1
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let numbers = parse_lines(&lines);

        PartSolution::U32(count_increments(&numbers))
    }

    fn part_2(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let numbers = parse_lines(&lines);

        PartSolution::U32(count_window_of_3_increments(&numbers))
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
        use crate::{count_increments, parse_lines};

        #[test]
        fn outcome() {
            test_part_1!(1722_u32);
        }

        #[test]
        fn example() {
            let lines = get_example();

            let depth_measurements = parse_lines(&lines);

            assert_eq!(count_increments(&depth_measurements), 7);
        }
    }
    mod part_2 {

        use advent_of_code_2021::test_part_2;
        use pretty_assertions::assert_eq;

        use crate::test::get_example;
        use crate::{count_window_of_3_increments, parse_lines};

        #[test]
        fn outcome() {
            test_part_2!(1748_u32);
        }

        #[test]
        fn example() {
            let lines = get_example();

            let depth_measurements = parse_lines(&lines);

            assert_eq!(count_window_of_3_increments(&depth_measurements), 5);
        }
    }
}
