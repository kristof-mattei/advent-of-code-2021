use std::cmp;

use advent_of_code_2021::shared::{PartSolution, Parts};
use hashbrown::HashMap;

advent_of_code_2021::solution!(339_321_u32, 95_476_244_u32);

fn parse_lines(lines: &[&str]) -> Vec<u32> {
    lines[0]
        .split(',')
        .map(|f| f.parse::<u32>().unwrap())
        .collect()
}

fn find_minimum(crabs: &[u32]) -> u32 {
    let minimum_depth = *crabs.iter().min().unwrap();
    let max_depth = *crabs.iter().max().unwrap();

    let mut min = u32::MAX;

    for depth in minimum_depth..=max_depth {
        let mut fuel_needed_for_depth: u32 = 0;

        for crab in crabs {
            let fuel_needed = cmp::max(*crab, depth) - cmp::min(*crab, depth);

            fuel_needed_for_depth += fuel_needed;

            // no need to continue if we are already over the last minimum
            if fuel_needed_for_depth > min {
                break;
            }
        }

        if fuel_needed_for_depth < min {
            min = fuel_needed_for_depth;
        }
    }

    min
}

fn calculate_fuel_needed_2(distance: u32, cache: &mut HashMap<u32, u32>) -> u32 {
    *cache.entry(distance).or_insert_with(|| {
        let mut fuel_needed: u32 = 0;
        for i in 1..=distance {
            fuel_needed += i;
        }
        fuel_needed
    })
}

fn find_minimum_2(crabs: &[u32]) -> u32 {
    let minimum_depth = *crabs.iter().min().unwrap();
    let max_depth = *crabs.iter().max().unwrap();

    let mut min = u32::MAX;

    let mut fuel_needed_cache = HashMap::<u32, u32>::new();

    for depth in minimum_depth..=max_depth {
        let mut fuel_needed_for_depth: u32 = 0;

        for crab in crabs {
            let crab_distance_from_depth = cmp::max(*crab, depth) - cmp::min(*crab, depth);

            fuel_needed_for_depth +=
                calculate_fuel_needed_2(crab_distance_from_depth, &mut fuel_needed_cache);

            // no need to continue if we are already over the last minimum
            if fuel_needed_for_depth > min {
                break;
            }
        }

        if fuel_needed_for_depth < min {
            min = fuel_needed_for_depth;
        }
    }

    min
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let crabs = parse_lines(&lines);

        PartSolution::U32(find_minimum(&crabs))
    }

    fn part_2(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let crabs = parse_lines(&lines);

        PartSolution::U32(find_minimum_2(&crabs))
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
        use crate::{find_minimum, parse_lines};

        #[test]
        fn outcome() {
            test_part_1!(339_321_u32);
        }

        #[test]
        fn example() {
            let lines = get_example();

            let crabs: Vec<u32> = parse_lines(&lines);

            assert_eq!(37, find_minimum(&crabs));
        }
    }

    mod part_2 {

        use advent_of_code_2021::test_part_2;
        use hashbrown::HashMap;
        use pretty_assertions::assert_eq;

        use crate::test::get_example;
        use crate::{calculate_fuel_needed_2, find_minimum_2, parse_lines};

        #[test]
        fn outcome() {
            test_part_2!(95_476_244_u32);
        }

        #[test]
        fn example() {
            let lines = get_example();

            let crabs: Vec<u32> = parse_lines(&lines);

            assert_eq!(168, find_minimum_2(&crabs));
        }

        #[test]
        fn fuel_needed() {
            assert_eq!(1, calculate_fuel_needed_2(1, &mut HashMap::new()));
            assert_eq!(3, calculate_fuel_needed_2(2, &mut HashMap::new()));
            assert_eq!(15, calculate_fuel_needed_2(5, &mut HashMap::new()));
        }
    }
}
