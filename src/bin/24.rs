use std::cell::{Cell, RefCell};
use std::error::Error;

use advent_of_code_2021::shared::{PartSolution, Parts};

advent_of_code_2021::solution!(99_394_899_891_971_u64, 92_171_126_131_911_u64);

#[derive(Hash, Eq, PartialEq)]
enum Register {
    W,
    X,
    Y,
    Z,
}

impl std::fmt::Display for Register {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Register::W => write!(f, "w"),
            Register::X => write!(f, "x"),
            Register::Y => write!(f, "y"),
            Register::Z => write!(f, "z"),
        }
    }
}
enum RegisterOrValue {
    Register(Register),
    Value(i64),
}

impl std::fmt::Display for RegisterOrValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            RegisterOrValue::Register(ref r) => write!(f, "{}", r),
            RegisterOrValue::Value(v) => write!(f, "{}", v),
        }
    }
}

enum Instruction {
    Input(Register),
    Add(Register, RegisterOrValue),
    Mul(Register, RegisterOrValue),
    Div(Register, RegisterOrValue),
    Mod(Register, RegisterOrValue),
    Eql(Register, RegisterOrValue),
}

impl std::fmt::Debug for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Instruction::Input(ref r) => write!(f, "inp {}", r),
            Instruction::Add(ref r, ref v) => write!(f, "add {} {}", r, v),
            Instruction::Mul(ref r, ref v) => write!(f, "mul {} {}", r, v),
            Instruction::Div(ref r, ref v) => write!(f, "div {} {}", r, v),
            Instruction::Mod(ref r, ref v) => write!(f, "mod {} {}", r, v),
            Instruction::Eql(ref r, ref v) => write!(f, "eql {} {}", r, v),
        }
    }
}

struct Alu<'i> {
    w: Cell<i64>,
    x: Cell<i64>,
    y: Cell<i64>,
    z: Cell<i64>,
    instructions: &'i [Instruction],
    input: RefCell<Vec<u32>>,
}

impl<'i> Alu<'i> {
    fn new(instructions: &'i [Instruction], input: Vec<u32>) -> Self {
        Self {
            w: 0.into(),
            x: 0.into(),
            y: 0.into(),
            z: 0.into(),
            instructions,
            input: input.into(),
        }
    }

    fn get_register(&self, register: &Register) -> i64 {
        match *register {
            Register::W => self.w.get(),
            Register::X => self.x.get(),
            Register::Y => self.y.get(),
            Register::Z => self.z.get(),
        }
    }

    fn set_register(&self, register: &Register, value: i64) {
        match *register {
            Register::W => self.w.set(value),
            Register::X => self.x.set(value),
            Register::Y => self.y.set(value),
            Register::Z => self.z.set(value),
        }
    }

    fn get_from_register_or_self(&self, register_or_value: &RegisterOrValue) -> i64 {
        match *register_or_value {
            RegisterOrValue::Register(ref r) => self.get_register(r),
            RegisterOrValue::Value(v) => v,
        }
    }

    fn process(&self) -> Result<i64, Box<dyn Error>> {
        for ins in self.instructions {
            // println!(
            //     "w: {}, x: {}, y: {}, z: {}",
            //     self.w.get(),
            //     self.x.get(),
            //     self.y.get(),
            //     self.z.get()
            // );
            // println!("Processing {:?}", ins);
            match *ins {
                Instruction::Input(ref r) => {
                    let pop = self.input.borrow_mut().pop().unwrap();
                    self.set_register(r, From::from(pop));
                },
                Instruction::Add(ref a, ref b) => {
                    let a_val = self.get_register(a);
                    let b_val = self.get_from_register_or_self(b);
                    self.set_register(a, a_val + b_val);
                },
                Instruction::Mul(ref a, ref b) => {
                    let a_val = self.get_register(a);
                    let b_val = self.get_from_register_or_self(b);
                    self.set_register(a, a_val * b_val);
                },
                Instruction::Div(ref a, ref b) => {
                    let a_val = self.get_register(a);
                    let b_val = self.get_from_register_or_self(b);

                    let result = a_val
                        .checked_div_euclid(b_val)
                        .ok_or_else(|| "Division by 0".to_owned())?;

                    self.set_register(a, result);
                },
                Instruction::Mod(ref a, ref b) => {
                    let a_val = self.get_register(a);
                    let b_val = self.get_from_register_or_self(b);

                    let result = a_val
                        .checked_rem_euclid(b_val)
                        .ok_or_else(|| "Division by 0".to_owned())?;

                    self.set_register(a, result);
                },
                Instruction::Eql(ref a, ref b) => {
                    let a_val = self.get_register(a);
                    let b_val = self.get_from_register_or_self(b);
                    self.set_register(a, i64::from(a_val == b_val));
                },
            }
        }

        Ok(self.z.get())
    }
}

fn parse_lines(input: &[&str]) -> Vec<Instruction> {
    let mut instructions = Vec::new();
    for line in input {
        let split = line.split(' ').collect::<Vec<_>>();

        let part2 = split.get(1).unwrap();

        let param1 = match *part2 {
            "w" => Register::W,
            "x" => Register::X,
            "y" => Register::Y,
            "z" => Register::Z,
            _ => unreachable!(),
        };

        let param2 = if let Some(part3) = split.get(2) {
            let p2 = match *part3 {
                "w" => RegisterOrValue::Register(Register::W),
                "x" => RegisterOrValue::Register(Register::X),
                "y" => RegisterOrValue::Register(Register::Y),
                "z" => RegisterOrValue::Register(Register::Z),
                x => RegisterOrValue::Value(x.parse::<i64>().unwrap()),
            };
            Some(p2)
        } else {
            None
        };

        let part1 = split.first().unwrap();

        instructions.push(match *part1 {
            "inp" => Instruction::Input(param1),
            "add" => Instruction::Add(param1, param2.unwrap()),
            "mul" => Instruction::Mul(param1, param2.unwrap()),
            "div" => Instruction::Div(param1, param2.unwrap()),
            "mod" => Instruction::Mod(param1, param2.unwrap()),
            "eql" => Instruction::Eql(param1, param2.unwrap()),
            _ => unreachable!(),
        });
    }

    instructions
}

fn number_to_vec(mut input: u64) -> Vec<u32> {
    let mut vec = Vec::new();

    while input != 0 {
        let v = u32::try_from(input % 10).unwrap();

        vec.push(v);

        input /= 10;
    }

    vec
}

const BLOCK_LENGTH: usize = 18;

/// One `inp`-led block of MONAD, which treats `z` as a stack of base-26 values.
enum Block {
    /// `div z 1`: pushes the digit plus `push_offset`.
    Push { push_offset: i64 },
    /// `div z 26`: pops a value, and `z` only shrinks when the digit equals that value plus `check_offset`.
    Pop { check_offset: i64 },
}

#[derive(Clone, Copy)]
enum Search {
    Largest,
    Smallest,
}

fn parse_blocks(instructions: &[Instruction]) -> Vec<Block> {
    let (blocks, remainder) = instructions.as_chunks::<BLOCK_LENGTH>();

    assert!(
        remainder.is_empty(),
        "MONAD consists of {}-instruction blocks",
        BLOCK_LENGTH
    );

    blocks
        .iter()
        .map(|block| {
            let Instruction::Div(Register::Z, RegisterOrValue::Value(divisor)) = block[4] else {
                panic!("Expected `div z <value>` at offset 4");
            };

            let Instruction::Add(Register::X, RegisterOrValue::Value(check_offset)) = block[5]
            else {
                panic!("Expected `add x <value>` at offset 5");
            };

            let Instruction::Add(Register::Y, RegisterOrValue::Value(push_offset)) = block[15]
            else {
                panic!("Expected `add y <value>` at offset 15");
            };

            match divisor {
                1 => Block::Push { push_offset },
                26 => Block::Pop { check_offset },
                _ => panic!("Unexpected `div z {}`", divisor),
            }
        })
        .collect()
}

fn find_model_number(instructions: &[Instruction], search: Search) -> u64 {
    let blocks = parse_blocks(instructions);

    let mut digits = vec![0_i64; blocks.len()];
    let mut pushed = Vec::new();

    for (index, block) in blocks.iter().enumerate() {
        match *block {
            Block::Push { push_offset } => pushed.push((index, push_offset)),
            Block::Pop { check_offset } => {
                let (push_index, push_offset) = pushed.pop().expect("Every pop has a push");

                // digits[index] == digits[push_index] + difference
                let difference = push_offset + check_offset;

                let push_digit = match search {
                    Search::Largest => 9.min(9 - difference),
                    Search::Smallest => 1.max(1 - difference),
                };

                digits[push_index] = push_digit;
                digits[index] = push_digit + difference;
            },
        }
    }

    assert!(pushed.is_empty(), "Every push has a pop");

    let model_number = digits.into_iter().fold(0, |number, digit| {
        number * 10 + u64::try_from(digit).unwrap()
    });

    let alu = Alu::new(instructions, number_to_vec(model_number));

    assert_eq!(
        Some(0),
        alu.process().ok(),
        "MONAD rejects {}",
        model_number
    );

    model_number
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let instructions = parse_lines(&lines);

        PartSolution::U64(find_model_number(&instructions, Search::Largest))
    }

    fn part_2(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let instructions = parse_lines(&lines);

        PartSolution::U64(find_model_number(&instructions, Search::Smallest))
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
        use crate::{Alu, number_to_vec, parse_lines};

        #[test]
        fn outcome() {
            test_part_1!(99_394_899_891_971_u64);
        }

        #[test]
        fn number_to_vec_works() {
            assert_eq!(vec![4, 3, 2, 1], number_to_vec(1234));
        }

        #[test]
        fn example() {
            let example_lines = get_example();

            let instructions = parse_lines(&example_lines);

            let alu = Alu::new(&instructions, vec![12, 4]);

            let result = alu.process();

            assert_eq!(1, result.unwrap());
        }
    }

    mod part_2 {
        use advent_of_code_2021::test_part_2;

        #[test]
        fn outcome() {
            test_part_2!(92_171_126_131_911_u64);
        }
    }
}
