use std::cmp::Ordering;
use std::collections::HashMap;
use std::str::FromStr;
use itertools::Itertools;
use crate::aoc::Error;

#[derive(Default, Clone, Debug)]
pub struct Day {
    ids: Vec<u32>
}

impl FromStr for Day {
    type Err = crate::aoc::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            ids: s.lines().map(|x| x.parse().unwrap_or(0)).collect()
        })
    }
}

impl crate::aoc::Day for Day {
    type Output = i32;

    fn test_cases_1() -> Vec<(&'static str, Self::Output)> {
        vec![("57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76", 186276)]
    }

    fn test_cases_2() -> Vec<(&'static str, Self::Output)> {
        vec![("57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76", 193050)]
    }

    fn solution1(&mut self) -> Result<Self::Output, Error> {
        solve(|a, b| b.1.cmp(a.1), &self.ids.iter().map(|x| *x as i32).collect::<Vec<_>>())
    }

    fn solution2(&mut self) -> Result<Self::Output, Error> {
        solve(|a, b| a.1.cmp(b.1), &self.ids.iter().map(|x| *x as i32).collect::<Vec<_>>())
    }
}

fn solve<F>(ordering: F, ids: &[i32]) -> Result<i32, Error>
    where  F: FnMut(&(&i32, &u32), &(&i32, &u32)) -> Ordering {
    let mut hashmap: HashMap<i32, u32> = HashMap::new();

    for id in ids {
        if let Some(value) = hashmap.get_mut(id) {
            *value += 1;
        } else {
            hashmap.insert(*id, 1);
        }
    }


    let three_most_common = hashmap.iter()
        .sorted_by(ordering)
        .take(3)
        .map(|(k, _)| k)
        .collect::<Vec<_>>();

    Ok(three_most_common.iter().map(|x| **x as i32).fold(1, |acc, x| acc * x))
}