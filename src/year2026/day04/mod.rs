use std::str::FromStr;
use crate::aoc::Error;

#[derive(Default, Clone, Debug)]
pub struct Day {
    barcodes: Vec<String>
}

impl FromStr for Day {
    type Err = crate::aoc::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            barcodes: s.lines().map(|line| line.to_string()).collect()
        })
    }
}

impl crate::aoc::Day for Day {
    type Output = i32;

    fn test_cases_1() -> Vec<(&'static str, Self::Output)> {
        vec![
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
            ("rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???", 16),
        ]
    }

    fn test_cases_2() -> Vec<(&'static str, Self::Output)> {
        vec![("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r", 16)]
    }

    fn solution1(&mut self) -> Result<Self::Output, Error> {
        Ok(self.barcodes.iter().fold(0, |acc, barcode| {
            acc + is_repeating_with_size(barcode)
        }))
    }

    fn solution2(&mut self) -> Result<Self::Output, Error> {
        let barcode = self.barcodes.iter().map(|a| a.as_str()).collect::<String>();
        Ok(is_repeating_with_size(&barcode))
    }
}

fn is_repeating_with_size(barcode: &str) -> i32 {
    let is_repeating_with_size = |size: usize| {
        (0..size).all(|i| {
            let mut colors = barcode[i..].chars().into_iter().step_by(size).filter(|&c| c != '?');
            colors.next().is_none_or(|first| colors.all(|color| color == first))
        })
    };

    (1..barcode.chars().count()).find(|&size| is_repeating_with_size(size)).unwrap_or(barcode.chars().count()) as i32
}