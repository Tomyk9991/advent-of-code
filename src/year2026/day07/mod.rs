use std::collections::{HashMap, HashSet};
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
        let final_instruction = search(&self.instructions, "SHOVEL")?;
        Ok(format!("{}", final_instruction).replace(" ", "").replace("(", "").replace(")", ""))
    }

    fn solution2(&mut self) -> Result<Self::Output, Error> {
        let final_instruction = solve_linear(&self.instructions, "X")?;
        Ok(format!("{}", final_instruction).replace(" ", "").replace("(", "").replace(")", ""))
    }
}


fn search(instructions: &[Instruction], identifier: &str) -> Result<Vec2, Error> {
    let mut hashmap = HashMap::new();
    for instruction in instructions {
        match instruction {
            Instruction::Absolute(identifier, position) => {
                hashmap.insert(identifier.clone(), position.clone());
            }
            _ => {}
        }
    }

    search_internal(&mut hashmap, instructions, identifier)
}


fn search_internal(absolute_values: &mut HashMap<Identifier, Vec2>, instructions: &[Instruction], identifier: &str) -> Result<Vec2, Error> {
    let instruction = if absolute_values.contains_key(identifier) {
        absolute_values.get(identifier).ok_or_else(|| Error::NoSolutionFound).map(|position| Instruction::Absolute(identifier.to_string(), position.clone()))?
    } else {
        instructions.iter().find(|instruction|
            matches!(instruction, Instruction::Absolute(instruction_identifier, _) if instruction_identifier == identifier) ||
                matches!(instruction, Instruction::Relative(instruction_identifier, _, a) if instruction_identifier == identifier) ||
                matches!(instruction, Instruction::Between(instruction_identifier, _, _) if instruction_identifier == identifier)
        ).ok_or(Error::NoSolutionFound)?.clone()
    };

    match instruction {
        Instruction::Absolute(_, position) => {
            absolute_values.insert(identifier.to_string(), position.clone());
            Ok(position.clone())
        },
        Instruction::Relative(_, position, relative_to) => {
            let position_from_relative = search_internal(absolute_values, instructions, &relative_to)?;
            absolute_values.insert(identifier.to_string(), position + position_from_relative);
            Ok(position + position_from_relative)
        }
        Instruction::Between(identifier, between_1, between_2) => {
            let position_1 = search_internal(absolute_values, instructions, &between_1)?;
            let position_2 = search_internal(absolute_values, instructions, &between_2)?;

            absolute_values.insert(identifier.to_string(), (position_1 + position_2) / 2);

            Ok((position_1 + position_2) / 2)
        }
    }
}

// The solution only needs integers, and all input coordinates are integers.
// Solving modulo a large prime therefore gives the exact answer as long as it
// fits into the signed prime range (2^61 - 1 is far larger than any AoC value).
const MOD: u64 = (1u64 << 61) - 1;

fn sub_mod(a: u64, b: u64) -> u64 {
    if a >= b { a - b } else { a + MOD - b }
}

fn mul_mod(a: u64, b: u64) -> u64 {
    ((a as u128 * b as u128) % MOD as u128) as u64
}

fn pow_mod(mut base: u64, mut exponent: u64) -> u64 {
    let mut result = 1;
    while exponent > 0 {
        if exponent & 1 == 1 {
            result = mul_mod(result, base);
        }
        base = mul_mod(base, base);
        exponent >>= 1;
    }
    result
}

fn to_mod(value: i128) -> u64 {
    value.rem_euclid(MOD as i128) as u64
}

fn from_mod(value: u64) -> i128 {
    if value > MOD / 2 {
        value as i128 - MOD as i128
    } else {
        value as i128
    }
}

fn solve_linear(instructions: &[Instruction], target: &str) -> Result<Vec2, Error> {
    let mut ids: HashMap<String, usize> = HashMap::new();
    for instruction in instructions {
        let names: Vec<&str> = match instruction {
            Instruction::Absolute(a, _) => vec![a],
            Instruction::Relative(a, _, b) => vec![a, b],
            Instruction::Between(a, b, c) => vec![a, b, c],
        };
        for name in names {
            let next_id = ids.len();
            ids.entry(name.to_string()).or_insert(next_id);
        }
    }

    let target_id = *ids.get(target).ok_or(Error::NoSolutionFound)?;

    let mut equations: Vec<(Vec<(usize, i128)>, Vec2)> = Vec::with_capacity(instructions.len());
    for instruction in instructions {
        let equation = match instruction {
            Instruction::Absolute(a, position) => {
                // a = position
                (vec![(ids[a], 1)], *position)
            }
            Instruction::Relative(a, delta, b) => {
                // a - b = delta
                (vec![(ids[a], 1), (ids[b], -1)], *delta)
            }
            Instruction::Between(a, b, c) => {
                // 2a - b - c = 0
                (vec![(ids[a], 2), (ids[b], -1), (ids[c], -1)], Vec2::default())
            }
        };
        equations.push(equation);
    }

    let identifier_count = ids.len();
    let mut adjacency = vec![Vec::new(); identifier_count];
    for (variables, _) in &equations {
        for i in 0..variables.len() {
            for j in i + 1..variables.len() {
                let a = variables[i].0;
                let b = variables[j].0;
                adjacency[a].push(b);
                adjacency[b].push(a);
            }
        }
    }

    let mut component = HashSet::new();
    let mut stack = vec![target_id];
    while let Some(identifier) = stack.pop() {
        if component.insert(identifier) {
            stack.extend(adjacency[identifier].iter().copied());
        }
    }

    let mut local_index = vec![None; identifier_count];
    for (index, identifier) in component.iter().enumerate() {
        local_index[*identifier] = Some(index);
    }
    let columns = component.len();

    let active_equations: Vec<&(Vec<(usize, i128)>, Vec2)> = equations
        .iter()
        .filter(|(variables, _)| local_index[variables[0].0].is_some())
        .collect();

    let rows = active_equations.len();
    let mut matrix = vec![vec![0u64; columns + 2]; rows];
    for (row, (variables, rhs)) in active_equations.iter().enumerate() {
        for (identifier, coefficient) in variables {
            let column = local_index[*identifier].unwrap();
            matrix[row][column] = to_mod(*coefficient);
        }
        matrix[row][columns] = to_mod(rhs.x as i128);
        matrix[row][columns + 1] = to_mod(rhs.y as i128);
    }

    // Gauss-Jordan elimination
    let mut pivot_columns = Vec::new();
    let mut pivot_row = 0;
    for column in 0..columns {
        if pivot_row == rows {
            break;
        }

        let Some(selected_row) = (pivot_row..rows).find(|row| matrix[*row][column] != 0) else {
            continue;
        };
        matrix.swap(pivot_row, selected_row);

        let inverse = pow_mod(matrix[pivot_row][column], MOD - 2);
        for c in column..columns + 2 {
            matrix[pivot_row][c] = mul_mod(matrix[pivot_row][c], inverse);
        }

        for row in 0..rows {
            if row == pivot_row {
                continue;
            }
            let factor = matrix[row][column];
            if factor == 0 {
                continue;
            }
            for c in column..columns + 2 {
                matrix[row][c] = sub_mod(matrix[row][c], mul_mod(factor, matrix[pivot_row][c]));
            }
        }

        pivot_columns.push(column);
        pivot_row += 1;
    }

    for row in pivot_row..rows {
        if matrix[row][columns] != 0 || matrix[row][columns + 1] != 0 {
            return Err(Error::NoSolutionFound);
        }
    }

    let target_column = local_index[target_id].unwrap();
    let target_pivot = pivot_columns.iter().position(|column| *column == target_column)
        .ok_or(Error::NoSolutionFound)?;

    let mut is_pivot = vec![false; columns];
    for column in &pivot_columns {
        is_pivot[*column] = true;
    }
    for column in 0..columns {
        if !is_pivot[column] && matrix[target_pivot][column] != 0 {
            return Err(Error::NoSolutionFound);
        }
    }

    Ok(Vec2::new(
        from_mod(matrix[target_pivot][columns]) as isize,
        from_mod(matrix[target_pivot][columns + 1]) as isize,
    ))
}