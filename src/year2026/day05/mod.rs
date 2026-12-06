use std::str::FromStr;
use crate::aoc::Error;

#[derive(Debug, Clone, Copy)]
enum Instruction {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Oct,
    Backspace,
}

#[derive(Default, Clone, Debug)]
pub struct Day {
    instruction: Vec<Instruction>
}

impl FromStr for Day {
    type Err = crate::aoc::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            instruction: s.split(' ')
                .map(|s| match *s.chars().collect::<Vec<char>>() {
                    ['[', digit, ']'] => { Instruction::Append(digit.to_digit(10).unwrap_or(0)) },
                    ['[', '*', digit, ']'] => { Instruction::Multiply(digit.to_digit(10).unwrap_or(0)) }
                    ['[', '/', digit, ']'] => { Instruction::Divide(digit.to_digit(10).unwrap_or(0)) }
                    ['[', digit, '-', '>', digit2, ']'] => { Instruction::Replace(digit.to_digit(10).unwrap_or(0), digit2.to_digit(10).unwrap_or(0)) },
                    ['[', 'o', 'c', 't', ']'] => { Instruction::Oct },
                    ['[', 'b', 'k', 's', 'p', ']'] => { Instruction::Backspace },
                    _ => unreachable!()
                })
                .collect()
        })
    }
}

impl crate::aoc::Day for Day {
    type Output = i32;

    fn test_cases_1() -> Vec<(&'static str, Self::Output)> {
        vec![("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268)]
    }

    fn test_cases_2() -> Vec<(&'static str, Self::Output)> {
        vec![("[9] [*9] [/2] [1->9] [oct] [bksp]", 35332647)]
    }

    fn solution1(&mut self) -> Result<Self::Output, Error> {
        instruct(&self.instruction, |_, presses| presses < 3)
    }

    fn solution2(&mut self) -> Result<Self::Output, Error> {
        instruct(&self.instruction, |number, _| number < 10000)
    }
}

fn instruct(instructions: &[Instruction], allowed: fn(i32, u32) -> bool) -> Result<i32, Error> {
    let mut todo = vec![(0, 0); 10001];
    let mut seen = vec![false; 10001];
    let mut head = 0;
    let mut tail = 1;

    seen[0] = true;

    while head < tail {
        let (number, presses) = todo[head];
        head += 1;

        for instruction in instructions {
            let next = operation(number, instruction)?.min(10000);
            let is_allowed = allowed(next, presses) && !seen[next as usize];
            todo[tail] = (next, presses + 1);
            tail += usize::from(is_allowed);
            seen[next as usize] |= is_allowed;
        }
    }

    Ok(todo[..tail].iter().map(|&(number, _)| number).sum())
}

fn operation(value: i32, instruction: &Instruction) -> Result<i32, Error> {
    let result = match instruction {
        Instruction::Append(append) => value.to_string()
            .chars()
            .chain(append.to_string().chars())
            .collect::<String>()
            .parse::<i32>()?,
        Instruction::Multiply(factor) => value * (*factor as i32),
        //Divide, rounded down
        Instruction::Divide(divisor)  => value / (*divisor as i32),
        Instruction::Replace(target, replacement) => {
            let value_str = value.to_string();
            let target_str = target.to_string();
            let replacement_str = replacement.to_string();
            let new_value_str = value_str.replace(&target_str, &replacement_str);
            new_value_str.parse::<i32>()?
        },
        Instruction::Oct => {
            let octal_value = format!("{:o}", value).parse::<i32>()?;
            octal_value
        },
        Instruction::Backspace => {
            let value_str = value.to_string();
            let new_value_str = value_str.chars().rev().skip(1).collect::<String>().chars().rev().collect::<String>();
            if new_value_str.is_empty() {
                0
            } else {
                new_value_str.parse::<i32>()?
            }
        }
    };

    return Ok(result);
}