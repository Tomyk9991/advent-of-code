use std::fmt::{Debug, Display, Formatter};
use std::num::ParseIntError;
use std::str::FromStr;
use crate::aoc;

pub trait Day: Default + FromStr + Clone + Sized {
    type Output: Display + Debug;

    fn test_cases_1() -> Vec<(&'static str, Self::Output)>;
    fn test_cases_2() -> Vec<(&'static str, Self::Output)>;

    fn after_test_1(&mut self) { }
    fn after_test_2(&mut self) { }
    
    fn test_1(&self) -> Result<(), Error> where <Self as FromStr>::Err: std::error::Error, <Self as FromStr>::Err: Send, <Self as FromStr>::Err: Sync, <Self as FromStr>::Err: 'static, aoc::Error: From<<Self as FromStr>::Err> {
        for (test_case, result) in Self::test_cases_1() {
            let mut day = Self::from_str(test_case)?;
            assert_eq!(format!("{}", day.solution1()?), format!("{}", result))
        }

        if !Self::test_cases_1().is_empty() {
            println!("Test 1 passed");
        }

        Ok(())
    }

    fn test_2(&self) -> Result<(), Error> where <Self as FromStr>::Err: std::error::Error, <Self as FromStr>::Err: Send, <Self as FromStr>::Err: Sync, <Self as FromStr>::Err: 'static, aoc::Error: From<<Self as FromStr>::Err> {
        for (test_case, result) in Self::test_cases_2() {
            let mut day = Self::from_str(test_case)?;
            assert_eq!(format!("{}", day.solution2()?), format!("{}", result))
        }

        if !Self::test_cases_2().is_empty() {
            println!("Test 2 passed");
        }

        Ok(())
    }

    fn solution1(&mut self) -> Result<Self::Output, Error>;
    fn solution2(&mut self) -> Result<Self::Output, Error>;
}



#[derive(Debug)]
pub enum Error {
    Parse(String),
    GridError(crate::utils::grid::Error),
    LinearSystemError(crate::utils::linear_system::LinearSystemError),
    NoSolutionFound
}

impl std::error::Error for Error {}

impl From<crate::utils::grid::Error> for Error {
    fn from(value: crate::utils::grid::Error) -> Self {
        Error::GridError(value)
    }
}

impl From<crate::utils::linear_system::LinearSystemError> for Error {
    fn from(value: crate::utils::linear_system::LinearSystemError) -> Self {
        Error::LinearSystemError(value)
    }
}

impl From<ParseIntError> for Error {
    fn from(value: ParseIntError) -> Self {
        Error::Parse(value.to_string())
    }
}

impl From<regex::Error> for Error {
    fn from(value: regex::Error) -> Self {
        Error::Parse(value.to_string())
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", match self {
            Error::Parse(message) => format!("Cannot parse message: \"{message}\""),
            Error::NoSolutionFound => "No solution has been found".to_string(),
            Error::GridError(v) => format!("{}", v),
            Error::LinearSystemError(v) => format!("{}", v)
        })
    }
}