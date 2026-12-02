use std::hash::Hash;
use std::ops::AddAssign;

use advent_of_code_2021::shared::{PartSolution, Parts};
use hashbrown::HashMap;

advent_of_code_2021::solution!(2851_u64, 10_002_813_279_337_u64);

fn parse_lines(lines: &[&str]) -> (Vec<char>, HashMap<Key, char>) {
    let mut dictionary = HashMap::new();

    for line in lines.iter().skip(2) {
        let split = line.split(" -> ").collect::<Vec<_>>();

        let from = (*split.first().unwrap()).to_owned();

        let cc = from.chars().collect::<Vec<char>>();

        let c0 = cc[0];
        let c1 = cc[1];

        let to = split.get(1).unwrap().parse::<char>().unwrap();

        dictionary.insert(Key { c0, c1 }, to);
    }

    let template = (lines[0]).chars().collect::<Vec<_>>();

    (template, dictionary)
}

#[derive(PartialEq, Eq, Hash)]
struct Key {
    c0: char,
    c1: char,
}

fn parse_lines_part_2(input: &[char]) -> HashMap<Key, u64> {
    let mut map = HashMap::new();

    for cc in input.array_windows::<2>() {
        let key = Key {
            c0: cc[0],
            c1: cc[1],
        };

        map.entry(key).and_modify(|c| *c += 1).or_insert(1);
    }

    map
}

fn parse_polymer(input: &[char], pair_insertion_rules: &HashMap<Key, char>) -> Vec<char> {
    let mut new_string: Vec<char> = vec![input[0]];

    for cc in input.array_windows::<2>() {
        let lookup = Key {
            c0: cc[0],
            c1: cc[1],
        };

        let translated = pair_insertion_rules.get(&lookup).unwrap();

        new_string.push(*translated);
        new_string.push(cc[1]);
    }

    new_string
}

fn parse_polymer_part_2(
    input: &HashMap<Key, u64>,
    pair_insertion_rules: &HashMap<Key, char>,
) -> HashMap<Key, u64> {
    let mut new_counts = HashMap::new();

    for (key, value) in input.iter().filter(|&(_, v)| *v > 0) {
        let c_new = pair_insertion_rules.get(key).unwrap();

        let chars_vec = key;

        let c0 = chars_vec.c0;
        let c1 = chars_vec.c1;

        insert_or_add(&mut new_counts, Key { c0, c1: *c_new }, *value);
        insert_or_add(&mut new_counts, Key { c0: *c_new, c1 }, *value);
    }

    new_counts
}

fn polymer_to_hashmap(input: &[char]) -> HashMap<char, u64> {
    let mut counts: HashMap<char, u64> = HashMap::new();
    for i in input {
        insert_or_add(&mut counts, *i, 1);
    }

    counts
}

fn get_min_and_max_hashmap(hashmap: &HashMap<char, u64>) -> (u64, u64) {
    (
        hashmap.values().copied().min().unwrap(),
        hashmap.values().copied().max().unwrap(),
    )
}

fn insert_or_add<T: Eq + Hash, U: AddAssign + Default>(
    hashmap: &mut HashMap<T, U>,
    key: T,
    value: U,
) {
    let entry = hashmap.entry(key).or_default();

    *entry += value;
}

fn polymer_to_hashmap_part2(
    polymer: &[char],
    polymer_groups_set: &HashMap<Key, u64>,
) -> HashMap<char, u64> {
    let first_char = polymer[0];
    let last_char = polymer[polymer.len() - 1];

    let mut counts = HashMap::new();

    for (key, value) in polymer_groups_set {
        insert_or_add(&mut counts, key.c0, *value);
        insert_or_add(&mut counts, key.c1, *value);
    }

    insert_or_add(&mut counts, first_char, 1);
    insert_or_add(&mut counts, last_char, 1);

    for amount in counts.values_mut() {
        *amount /= 2;
    }

    counts
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let (mut polymer, pair_insertion_rules) = parse_lines(&lines);

        for i in 1..=10 {
            polymer = parse_polymer(&polymer, &pair_insertion_rules);

            println!("After step {}: {}", i, polymer.iter().collect::<String>());
        }

        let chars_with_count = polymer_to_hashmap(&polymer);

        let (min, max) = get_min_and_max_hashmap(&chars_with_count);

        PartSolution::U64(max - min)
    }

    fn part_2(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let (polymer, pair_insertion_rules) = parse_lines(&lines);

        let mut polymer_groups_set = parse_lines_part_2(&polymer);

        for i in 1..=40 {
            println!("Step {}", i);
            polymer_groups_set = parse_polymer_part_2(&polymer_groups_set, &pair_insertion_rules);
        }

        let chars_with_count = polymer_to_hashmap_part2(&polymer, &polymer_groups_set);

        let (min, max) = get_min_and_max_hashmap(&chars_with_count);

        PartSolution::U64(max - min)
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

        use super::get_example;
        use crate::{get_min_and_max_hashmap, parse_lines, parse_polymer, polymer_to_hashmap};

        #[test]
        fn outcome() {
            test_part_1!(2851_u64);
        }

        #[test]
        fn example() {
            let lines = get_example();

            let (mut polymer, pair_insertion_rules) = parse_lines(&lines);

            for i in 1..=10 {
                polymer = parse_polymer(&polymer, &pair_insertion_rules);

                println!("After step {}: {}", i, polymer.iter().collect::<String>());
            }

            let chars_with_count = polymer_to_hashmap(&polymer);

            let (min, max) = get_min_and_max_hashmap(&chars_with_count);

            assert_eq!(min, 161);
            assert_eq!(max, 1749);
        }
    }

    mod part_2 {

        use advent_of_code_2021::test_part_2;
        use pretty_assertions::assert_eq;

        use crate::test::get_example;
        use crate::{
            get_min_and_max_hashmap, parse_lines, parse_lines_part_2, parse_polymer_part_2,
            polymer_to_hashmap_part2,
        };

        #[test]
        fn outcome() {
            test_part_2!(10_002_813_279_337_u64);
        }

        #[test]
        fn example() {
            let lines = get_example();

            let (polymer, pair_insertion_rules) = parse_lines(&lines);

            let mut polymer_groups_set = parse_lines_part_2(&polymer);

            for _ in 1..=10 {
                polymer_groups_set =
                    parse_polymer_part_2(&polymer_groups_set, &pair_insertion_rules);
            }

            let chars_with_count = polymer_to_hashmap_part2(&polymer, &polymer_groups_set);

            let (min, max) = get_min_and_max_hashmap(&chars_with_count);

            assert_eq!(min, 161);
            assert_eq!(max, 1749);
        }
    }
}
