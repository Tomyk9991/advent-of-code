use std::str::FromStr;
use crate::aoc::Error;

#[derive(Default, Clone, Debug)]
pub struct Day {
    waypoints: Vec<char>,
    program: Vec<char>
}

impl FromStr for Day {
    type Err = crate::aoc::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            program: s.chars().collect(),
            waypoints: "roygbv".repeat(s.chars().count()).chars().collect(),
        })
    }
}


impl crate::aoc::Day for Day {
    type Output = i32;

    fn test_cases_1() -> Vec<(&'static str, Self::Output)> {
        vec![
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ]
    }

    fn test_cases_2() -> Vec<(&'static str, Self::Output)> {
        vec![
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ]
    }

    fn solution1(&mut self) -> Result<Self::Output, Error> {
        let mut counter = 0;
        let mut current_index = 0;

        for current_target in &self.program {
            let mut skips = self.waypoints.iter().skip(current_index).position(|&x| x == *current_target).unwrap_or(self.waypoints.len());
            if skips == 0 {
                skips = self.waypoints.iter().skip(current_index + 1).position(|&x| x == *current_target).unwrap_or(self.waypoints.len()) + 1;
            }
            counter += skips;
            current_index += skips;
        }

        Ok(counter as i32)
    }

    fn solution2(&mut self) -> Result<Self::Output, Error> {
        let furthest = self.program.iter().map(|&n| 6 - match n {
            'r' => 6,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        }).max().unwrap_or(0);
        Ok(6 * self.program.len() as i32 - furthest)
    }
}