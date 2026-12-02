use advent_of_code_2021::shared::{PartSolution, Parts};

advent_of_code_2021::solution!(392_139_u32, 4_001_832_844_u64);

#[derive(PartialEq, Copy, Clone, Debug)]
enum Symbol {
    OpenParentheses,
    CloseParentheses,
    OpenBracket,
    CloseBracket,
    OpenBrace,
    CloseBrace,
    OpenChevron,
    CloseChevron,
}

impl Symbol {
    fn is_open(self) -> bool {
        match self {
            Symbol::OpenParentheses
            | Symbol::OpenBracket
            | Symbol::OpenBrace
            | Symbol::OpenChevron => true,
            Symbol::CloseParentheses
            | Symbol::CloseBracket
            | Symbol::CloseBrace
            | Symbol::CloseChevron => false,
        }
    }

    fn get_opposite(self) -> Symbol {
        match self {
            Symbol::OpenParentheses => Symbol::CloseParentheses,
            Symbol::CloseParentheses => Symbol::OpenParentheses,
            Symbol::OpenBracket => Symbol::CloseBracket,
            Symbol::CloseBracket => Symbol::OpenBracket,
            Symbol::OpenBrace => Symbol::CloseBrace,
            Symbol::CloseBrace => Symbol::OpenBrace,
            Symbol::OpenChevron => Symbol::CloseChevron,
            Symbol::CloseChevron => Symbol::OpenChevron,
        }
    }
}

fn calculate_winnings(first_illegal_characters: &[Symbol]) -> u32 {
    first_illegal_characters
        .iter()
        .map(|x| match *x {
            Symbol::CloseParentheses => 3,
            Symbol::CloseBracket => 57,
            Symbol::CloseBrace => 1197,
            Symbol::CloseChevron => 25137,
            Symbol::OpenParentheses
            | Symbol::OpenBracket
            | Symbol::OpenBrace
            | Symbol::OpenChevron => panic!("An open character can never be illegal"),
        })
        .sum()
}

fn find_first_illegal_character(symbols: &[Symbol]) -> Option<Symbol> {
    let mut opens: Vec<&Symbol> = Vec::new();

    for symbol in symbols {
        if symbol.is_open() {
            opens.push(symbol);
        } else {
            // it's a close

            match opens.pop() {
                None => return Some(*symbol),
                Some(s) => {
                    if s.get_opposite() != *symbol {
                        return Some(*symbol);
                    }
                },
            }
        }
    }

    None
}

fn calculate_completion(symbols: &[Symbol]) -> Vec<Symbol> {
    let mut opens: Vec<Symbol> = Vec::new();

    for symbol in symbols {
        if symbol.is_open() {
            opens.push(*symbol);
        } else {
            // it's a close

            opens.pop();
        }
    }

    opens.reverse();

    opens.iter().map(|x| x.get_opposite()).collect()
}

fn get_closing_score(symbol: Symbol) -> u64 {
    match symbol {
        Symbol::CloseParentheses => 1,
        Symbol::CloseBracket => 2,
        Symbol::CloseBrace => 3,
        Symbol::CloseChevron => 4,
        Symbol::OpenParentheses | Symbol::OpenBracket | Symbol::OpenBrace | Symbol::OpenChevron => {
            panic!("OMG WTF WHY DID YOU GIVE ME OPENING STUFF?")
        },
    }
}

fn calculate_score(completion: &[Symbol]) -> u64 {
    let mut score: u64 = 0;

    for s in completion {
        score *= 5;
        score += get_closing_score(*s);
    }

    score
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let into_symbols: Vec<Vec<Symbol>> = parse_lines(&lines);

        let mut first_illegal_characters: Vec<Symbol> = Vec::new();

        for line_into_symbols in into_symbols {
            match find_first_illegal_character(&line_into_symbols) {
                Some(symbol) => first_illegal_characters.push(symbol),
                None => println!("All good"),
            }
        }

        PartSolution::U32(calculate_winnings(&first_illegal_characters))
    }

    fn part_2(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let into_symbols: Vec<Vec<Symbol>> = parse_lines(&lines);

        let mut scores: Vec<u64> = Vec::new();

        for valid_line in into_symbols
            .iter()
            .filter(|line_into_symbols| find_first_illegal_character(line_into_symbols).is_none())
        {
            let completion: Vec<Symbol> = calculate_completion(valid_line);

            scores.push(calculate_score(&completion));
        }

        scores.sort_unstable();

        PartSolution::U64(scores[scores.len() / 2])
    }
}

fn parse_lines(lines: &[&str]) -> Vec<Vec<Symbol>> {
    let mut parsed = Vec::new();
    for line in lines {
        parsed.push(
            line.chars()
                .map(|x| match x {
                    '(' => Symbol::OpenParentheses,
                    ')' => Symbol::CloseParentheses,
                    '[' => Symbol::OpenBracket,
                    ']' => Symbol::CloseBracket,
                    '{' => Symbol::OpenBrace,
                    '}' => Symbol::CloseBrace,
                    '<' => Symbol::OpenChevron,
                    '>' => Symbol::CloseChevron,
                    _ => panic!("OMG WTF BBQ"),
                })
                .collect(),
        );
    }
    parsed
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
        use crate::{Symbol, calculate_winnings, find_first_illegal_character, parse_lines};

        #[test]
        fn outcome() {
            test_part_1!(392_139_u32);
        }

        #[test]
        fn example() {
            let lines = get_example();

            let into_symbols: Vec<Vec<Symbol>> = parse_lines(&lines);

            let mut first_illegal_characters: Vec<Symbol> = Vec::new();

            for line_into_symbols in into_symbols {
                match find_first_illegal_character(&line_into_symbols) {
                    None => println!("All good"),
                    Some(symbol) => first_illegal_characters.push(symbol),
                }
            }

            assert_eq!(26397, calculate_winnings(&first_illegal_characters));
        }
    }

    mod part_2 {

        use advent_of_code_2021::test_part_2;
        use pretty_assertions::assert_eq;

        use super::get_example;
        use crate::{
            Symbol, calculate_completion, calculate_score, find_first_illegal_character,
            parse_lines,
        };

        #[test]
        fn outcome() {
            test_part_2!(4_001_832_844_u64);
        }

        #[test]
        fn example() {
            let lines = get_example();

            let into_symbols: Vec<Vec<Symbol>> = parse_lines(&lines);

            let mut scores: Vec<u64> = Vec::new();

            for valid_line in into_symbols.iter().filter(|line_into_symbols| {
                find_first_illegal_character(line_into_symbols).is_none()
            }) {
                let completion: Vec<Symbol> = calculate_completion(valid_line);

                scores.push(calculate_score(&completion));
            }

            scores.sort_unstable();

            assert_eq!(288_957, scores[scores.len() / 2]);
        }
    }
}
