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
}

impl FromStr for Day {
    type Err = crate::aoc::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        
        let instructions = s.lines()
            .map(|line| { match &line.split(&[' ', ',']).collect::<Vec<&str>>()[..] {
                [identifier, "is", "at", x_position, y_position] => Instruction::Absolute(identifier.to_string(), Vec2::new(isize::from_str(x_position).unwrap_or(0), isize::from_str(y_position).unwrap_or(0)))
            }})
            .collect::<Result<Vec<_>, _>>()?;
    }
}


impl crate::aoc::Day for Day {
    type Output = String;

    fn test_cases_1() -> Vec<(&'static str, Self::Output)> {
        vec![]
    }

    fn test_cases_2() -> Vec<(&'static str, Self::Output)> {
        vec![]
    }

    fn solution1(&mut self) -> Result<Self::Output, Error> {
        Err(Error::NoSolutionFound)
    }

    fn solution2(&mut self) -> Result<Self::Output, Error> {
        Err(Error::NoSolutionFound)
    }
}