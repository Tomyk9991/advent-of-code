use std::collections::HashMap;
use std::ops::{Div, Mul};
use std::str::FromStr;
use crate::aoc::Error;
use crate::utils::grid::Vec2;

type Identifier = String;
type RelativeTo = String;
type Between1 = String;
type Between2 = String;

#[derive(Debug, Clone)]
enum Instruction {
    Absolute(Identifier, Vec2),
    Relative(Identifier, Vec2, RelativeTo),
    Between(Identifier, Between1, Between2)
}

#[derive(Default, Clone, Debug)]
pub struct Day {
    instructions: Vec<Instruction>,
    test_run: bool
}

impl FromStr for Day {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {

        let instructions = s.lines()
            .map(|line| { match &line.split(&[' ', ',']).collect::<Vec<&str>>()[..] {
                [identifier, "is", "at", x_position, y_position] => Instruction::Absolute(identifier.to_string(), Vec2::new(isize::from_str(x_position).unwrap_or(0), isize::from_str(y_position).unwrap_or(0))),
                [identifier, "is", x_position, y_position, "from", relative] => Instruction::Relative(identifier.to_string(), Vec2::new(isize::from_str(x_position).unwrap_or(0), isize::from_str(y_position).unwrap_or(0)), relative.to_string()),
                [identifier, "is", "between", between_1, "and", between2] => Instruction::Between(identifier.to_string(), between_1.to_string(), between2.to_string()),
                _ => {
                    panic!("{}", line.to_string())
                }
            }})
            .collect::<Vec<_>>();

        Ok(Self {
            instructions,
            test_run: true
        })
    }
}

impl crate::aoc::Day for Day {
    type Output = String;

    fn test_cases_1() -> Vec<(&'static str, Self::Output)> {
        vec![("A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B", String::from("10185,13797"))]
    }

    fn test_cases_2() -> Vec<(&'static str, Self::Output)> {
        vec![]
    }

    fn solution1(&mut self) -> Result<Self::Output, Error> {
        let final_instruction = search(&self.instructions, "SHOVEL", false)?;
        Ok(format!("{}", final_instruction).replace(" ", "").replace("(", "").replace(")", ""))
    }

    fn solution2(&mut self) -> Result<Self::Output, Error> {
        let final_instruction = search(&self.instructions, "X", true)?;
        Ok(format!("{}", final_instruction).replace(" ", "").replace("(", "").replace(")", ""))
    }
}


fn search(instructions: &[Instruction], identifier: &str, matches_outside_identifier: bool) -> Result<Vec2, Error> {
    let mut hashmap = HashMap::new();
    for instruction in instructions {
        match instruction {
            Instruction::Absolute(identifier, position) => {
                hashmap.insert(identifier.clone(), position.clone());
            }
            _ => {}
        }
    }

    search_internal(&mut hashmap, instructions, identifier, matches_outside_identifier)
}


fn search_internal(absolute_values: &mut HashMap<Identifier, Vec2>, instructions: &[Instruction], identifier: &str, matches_outside_identifier: bool) -> Result<Vec2, Error> {
    let instruction = if absolute_values.contains_key(identifier) {
        absolute_values.get(identifier).ok_or_else(|| Error::NoSolutionFound).map(|position| Instruction::Absolute(identifier.to_string(), position.clone()))?
    } else {
        instructions.iter().find(|instruction|
            matches!(instruction, Instruction::Absolute(instruction_identifier, _) if instruction_identifier == identifier) ||
                matches!(instruction, Instruction::Relative(instruction_identifier, _, a) if (instruction_identifier == identifier) || (matches_outside_identifier && identifier == a)) ||
                matches!(instruction, Instruction::Between(instruction_identifier, a, b) if (instruction_identifier == identifier) || (matches_outside_identifier && (identifier == a)) || (matches_outside_identifier && (identifier == b)))
        ).ok_or(Error::NoSolutionFound)?.clone()
    };

    match instruction {
        Instruction::Absolute(_, position) => {
            absolute_values.insert(identifier.to_string(), position.clone());
            Ok(position.clone())
        },
        Instruction::Relative(_, position, relative_to) => {
            let position_from_relative = search_internal(absolute_values, instructions, &relative_to, matches_outside_identifier)?;
            absolute_values.insert(identifier.to_string(), position + position_from_relative);
            Ok(position + position_from_relative)
        }
        Instruction::Between(identifier, between_1, between_2) => {

            if !matches_outside_identifier {
                let position_1 = search_internal(absolute_values, instructions, &between_1, false)?;
                let position_2 = search_internal(absolute_values, instructions, &between_2, false)?;

                absolute_values.insert(identifier.to_string(), (position_1 + position_2) / 2);

                Ok((position_1 + position_2) / 2)
            } else {
                // a = (x + c) / 2
                // x = 2a - c
                let a = search_internal(absolute_values, instructions, &identifier, matches_outside_identifier)?;
                let c = search_internal(absolute_values, instructions, &between_2, matches_outside_identifier)?;

                Ok((a * 2) - c)
            }

        }
    }
}