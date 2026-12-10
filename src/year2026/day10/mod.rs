use std::collections::VecDeque;
use std::fmt::Display;
use std::str::FromStr;
use itertools::Itertools;
use crate::aoc::Error;
use crate::utils::a_star::a_star;
use crate::utils::grid::{Coord, Grid, Vec2};


#[derive(Default, Clone, Debug)]
pub struct Day {
    grids: Vec<Grid<char>>
}

impl FromStr for Day {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let split_by_empty_line = s.split("\n\n").collect::<Vec<_>>();

        Ok(Self {
            grids: split_by_empty_line
                .iter()
                .map(|grid_str| Grid::from_raw_input(grid_str))
                .collect()
        })
    }
}

impl crate::aoc::Day for Day {
    type Output = usize;

    fn test_cases_1() -> Vec<(&'static str, Self::Output)> {
        vec![("###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################", 0)
//              ,("###################
// #@#...#@....#@....#
// #.#.#.#.###.#.#####
// #...#.#.#.#.#.#...#
// #.#####.#.#.#.#.#.#
// #....S#...#S#...#S#
// ###################", 48384)
        ]
    }

    fn test_cases_2() -> Vec<(&'static str, Self::Output)> {
        vec![]
    }

    fn solution1(&mut self) -> Result<Self::Output, Error> {
        for grid in &self.grids {
            let start_positions = grid
                .find_all(|&c| c == 'S')
                .iter()
                .map(|&coord| Vec2::new(coord.0 as isize, coord.1 as isize))
                .collect_vec();
            let end_positions = grid
                .find_all(|&c| c == '@')
                .iter()
                .map(|&coord| Vec2::new(coord.0 as isize, coord.1 as isize))
                .collect_vec();


            for (&start, &end) in start_positions.iter().zip(end_positions.iter()) {
                let heuristic = |t1: &Vec2, t2: &Vec2| {
                    let dx = (t1.x - t2.x).abs();
                    let dy = (t1.y - t2.y).abs();
                    (dx + dy) as i32
                };
                let g_cost = |t1: &Vec2, &Vec2| {
                    1
                };
                let f_score = |state, heuristic_score, g_cost| {
                    heuristic_score + g_cost
                };
                let neighbour_function = |state: &Vec2| {
                    let mut neighbours = Vec::new();
                    let directions = vec![
                        Vec2::new(0, -1), // Up
                        Vec2::new(0, 1),  // Down
                        Vec2::new(-1, 0), // Left
                        Vec2::new(1, 0),  // Right
                    ];
                    for dir in directions {
                        let neighbour = *state + dir;
                        if let Some(neighbour) = grid.get_unbound((neighbour.x as isize, neighbour.y as isize)) {
                            if *neighbour == '.' {

                            }
                        }
                        if grid.get_unbound((neighbour.x as isize, neighbour.y as isize)).is_some() {
                            neighbours.push(neighbour);
                        }
                    }
                    neighbours
                };



                if let Some((path, cost)) = a_star(start, end, heuristic, g_cost, f_score, neighbour_function) {

                }
            }

            // let grid_end_tuples =
        }

        Err(Error::NoSolutionFound)
    }

    fn solution2(&mut self) -> Result<Self::Output, Error> {
        Err(Error::NoSolutionFound)
    }
}