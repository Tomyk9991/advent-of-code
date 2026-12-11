use std::ops::Range;
use std::str::FromStr;

use crate::aoc::Error;

#[derive(Debug, Clone)]
struct Instruction {
    x: i64,
    negate: bool,
    range: Range<i64>
}


#[derive(Default, Clone, Debug)]
pub struct Day {
    instructions: Vec<Instruction>
}

impl FromStr for Day {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            instructions: s.lines()
                .map(|line| {
                    let tokens = line.split_ascii_whitespace().collect::<Vec<_>>();

                    let (x, negate) = match tokens[2..5] {
                        [_, "+", x] => (parse_first_i64(x).unwrap_or(0), false),
                        [x, "-", _] => (parse_first_i64(x).unwrap_or(0), true),
                        _ => unreachable!(),
                    };
                    let range = match tokens[5..] {
                        [] => i64::MIN..i64::MAX,
                        [.., "<", y] => i64::MIN..parse_first_i64(y).unwrap_or(0),
                        [.., ">", y] => parse_first_i64(y).unwrap_or(0) + 1..i64::MAX,
                        _ => unreachable!(),
                    };

                    Instruction { x, negate, range }
                }).collect()
        })
    }
}

impl crate::aoc::Day for Day {
    type Output = i64;

    fn test_cases_1() -> Vec<(&'static str, Self::Output)> {
        vec![("acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359", 3545)]
    }

    fn test_cases_2() -> Vec<(&'static str, Self::Output)> {
        vec![("acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359", 40)]
    }

    fn solution1(&mut self) -> Result<Self::Output, Error> {
        Ok(self.instructions.iter().fold(2026i64, |acc, rule| {
            if !rule.range.contains(&acc) {
                acc
            } else if rule.negate {
                rule.x - acc
            } else {
                acc + rule.x
            }
        }))
    }

    fn solution2(&mut self) -> Result<Self::Output, Error> {
        let target = 2026..2027;
        let mut current = vec![target];
        let mut next = Vec::new();

        for rule in self.instructions.iter().rev() {
            let mut push = |range: Range<i64>| {
                if !range.is_empty() {
                    next.push(range);
                }
            };

            for Range { start, end } in current.drain(..) {
                push(start..end.min(rule.range.start));
                push(start.max(rule.range.end)..end);


                let (from, to) = if rule.negate {
                    (rule.x - end + 1, rule.x - start + 1)
                } else {
                    (start - rule.x, end - rule.x)
                };
                push(from.max(rule.range.start)..to.min(rule.range.end));
            }

            // Merge overlapping or *adjacent* ranges.
            next.sort_unstable_by_key(|range| range.start);
            next.dedup_by(|next, range| {
                if next.start <= range.end {
                    range.end = range.end.max(next.end);
                    true
                } else {
                    false
                }
            });

            (current, next) = (next, current);
        }

        Ok(current.iter().map(|range| range.end - range.start).sum())
    }
}

fn parse_first_i64(input: &str) -> Option<i64> {
    let mut bytes = input.bytes();

    let (mut n, negative) = loop {
        let b = bytes.next()?;
        if b == b'-' {
            break (0_i64, true);
        }
        if b.is_ascii_digit() {
            break (i64::from(b - b'0'), false);
        }
    };

    for b in bytes {
        if !b.is_ascii_digit() {
            break;
        }
        n = n.saturating_mul(10).saturating_add(i64::from(b - b'0'));
    }

    Some(if negative { -n } else { n })
}