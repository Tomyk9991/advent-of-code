use std::str::FromStr;

use crate::aoc::Error;


#[derive(Default, Clone, Debug)]
pub struct Day {
    seed: String,
    password_start: usize,
    password_length: usize
}

impl FromStr for Day {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lines = s.lines().collect::<Vec<_>>();
        Ok(Self {
            seed: lines[0].split(": ").nth(1).unwrap_or("").to_string(),
            password_start: usize::from_str(lines[1].split(": ").nth(1).unwrap_or("0")).unwrap_or(0),
            password_length: usize::from_str(lines[2].split(": ").nth(1).unwrap_or("0")).unwrap_or(0),
        })
    }
}

impl crate::aoc::Day for Day {
    type Output = String;

    fn test_cases_1() -> Vec<(&'static str, Self::Output)> {
        vec![("Seed: abcde
Password start: 60
Password length: 8", "dceacbed".to_string())]
    }

    fn test_cases_2() -> Vec<(&'static str, Self::Output)> {
        vec![]
    }

    fn solution1(&mut self) -> Result<Self::Output, Error> {
        Ok(password(&self, 0))
    }

    fn solution2(&mut self) -> Result<Self::Output, Error> {
        Ok(password(&self, 100000000000000))
    }
}

fn password(input: &Day, offset: usize) -> String {
    let from = input.password_start + offset - 1;
    let to = from + input.password_length;
    let seed = input.seed.chars().collect::<Vec<_>>();

    (from..to).map(|i| letter(&seed, i)).collect()
}

fn letter(seed: &[char], mut i: usize) -> char {
    let size = seed.len();

    while i >= size {
        i -= size;

        let n = (1 + 8 * i).isqrt().div_ceil(2);
        let sum = n * (n - 1) / 2;

        i = 2 * (n - 1) - (i - sum);
    }

    let final_value = seed[i];
    final_value
}