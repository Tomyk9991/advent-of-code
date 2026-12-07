use std::str::FromStr;

use crate::aoc::Error;
use crate::utils::grid::Vec2;
use crate::utils::linear_system::LinearSystem;

type Identifier = String;
type RelativeTo = String;
type Between1 = String;
type Between2 = String;

#[derive(Debug, Clone)]
enum Instruction {
    Absolute(Identifier, Vec2),
    Relative(Identifier, Vec2, RelativeTo),
    Between(Identifier, Between1, Between2),
}

#[derive(Debug, Clone, Copy)]
enum Axis {
    X,
    Y,
}

impl Axis {
    fn value(self, position: Vec2) -> isize {
        match self {
            Axis::X => position.x,
            Axis::Y => position.y,
        }
    }
}

#[derive(Default, Clone, Debug)]
pub struct Day {
    instructions: Vec<Instruction>,
}

impl FromStr for Day {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let instructions = s
            .lines()
            .map(
                |line| match &line.split(&[' ', ',']).collect::<Vec<&str>>()[..] {
                    [identifier, "is", "at", x_position, y_position] => Instruction::Absolute(
                        identifier.to_string(),
                        Vec2::new(
                            isize::from_str(x_position).unwrap_or(0),
                            isize::from_str(y_position).unwrap_or(0),
                        ),
                    ),
                    [identifier, "is", x_position, y_position, "from", relative] => {
                        Instruction::Relative(
                            identifier.to_string(),
                            Vec2::new(
                                isize::from_str(x_position).unwrap_or(0),
                                isize::from_str(y_position).unwrap_or(0),
                            ),
                            relative.to_string(),
                        )
                    }
                    [identifier, "is", "between", between_1, "and", between_2] => {
                        Instruction::Between(
                            identifier.to_string(),
                            between_1.to_string(),
                            between_2.to_string(),
                        )
                    }
                    _ => panic!("{}", line.to_string()),
                },
            )
            .collect::<Vec<_>>();

        Ok(Self {
            instructions,
        })
    }
}

impl crate::aoc::Day for Day {
    type Output = String;

    fn test_cases_1() -> Vec<(&'static str, Self::Output)> {
        vec![(
            "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B",
            String::from("10185,13797"),
        )]
    }

    fn test_cases_2() -> Vec<(&'static str, Self::Output)> {
        vec![]
    }

    fn solution1(&mut self) -> Result<Self::Output, Error> {
        let position = locate(&self.instructions, "SHOVEL")?;
        Ok(format_position(position))
    }

    fn solution2(&mut self) -> Result<Self::Output, Error> {
        let position = locate(&self.instructions, "X")?;
        Ok(format_position(position))
    }
}

fn format_position(position: Vec2) -> String {
    format!("{}", position)
        .replace(" ", "")
        .replace("(", "")
        .replace(")", "")
}

fn locate(instructions: &[Instruction], identifier: &str) -> Result<Vec2, Error> {
    Ok(Vec2::new(
        solve_coordinate(instructions, identifier, Axis::X)?,
        solve_coordinate(instructions, identifier, Axis::Y)?,
    ))
}

fn solve_coordinate(instructions: &[Instruction], identifier: &str, axis: Axis) -> Result<isize, Error> {
    let mut system = LinearSystem::<i32>::new();

    for instruction in instructions {
        match instruction {
            Instruction::Absolute(name, position) => {
                system
                    .equation()
                    .with(variable_name(name, axis), 1)
                    .equals(axis.value(*position) as i32)?;
            }
            Instruction::Relative(name, delta, relative_to) => {
                system
                    .equation()
                    .with(variable_name(name, axis), 1)
                    .with(variable_name(relative_to, axis), -1)
                    .equals(axis.value(*delta) as i32)?;
            }
            Instruction::Between(name, between_1, between_2) => {
                system
                    .equation()
                    .with(variable_name(name, axis), 2)
                    .with(variable_name(between_1, axis), -1)
                    .with(variable_name(between_2, axis), -1)
                    .equals(0)?;
            }
        }
    }

    let variable = variable_name(identifier, axis);
    let solution = system.solve_for(&variable)?;
    let value = solution
        .get_integer(&variable)
        .ok_or(Error::NoSolutionFound)?;

    isize::try_from(value).map_err(|_| Error::NoSolutionFound)
}

fn variable_name(identifier: &str, axis: Axis) -> String {
    match axis {
        Axis::X => format!("{identifier}_x"),
        Axis::Y => format!("{identifier}_y"),
    }
}
