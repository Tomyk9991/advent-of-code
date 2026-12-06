use crate::utils::grid::Grid;
use std::str::FromStr;
use crate::aoc::Error;

#[derive(Default, Clone, Debug)]
pub struct Day {
    grid: Grid<char>,
}

impl FromStr for Day {
    type Err = crate::aoc::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            grid: Grid::from_raw_input(s),
        })
    }
}

impl crate::aoc::Day for Day {
    type Output = i32;

    fn test_cases_1() -> Vec<(&'static str, Self::Output)> {
        vec![
            (
                "#...#
.....
.....
.....
#...#",
                1,
            ),
            (
                ".#..#
.....
.....
.#..#
.....",
                1,
            ),
            (
                ".....
.....
.##..
.##..
.....",
                1,
            ),
            (
                "#.###
.##.#
##.##
.#.#.
.##.#",
                1,
            ),
            (
                "#..#
.##.
.##.
#..#",
                2,
            ),
            (
                "#...#
.....
..#.#
.....
#.#.#",
                2,
            ),
            (
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
                2,
            ),
            (
                ".##..
.##.#
.....
#.##.
..##.",
                2,
            ),
            (
                "#.#.#
.....
#.#.#
.....
#.#.#",
                5,
            ),
            (
                "#####
#####
#####
#####
#####",
                30,
            ),
        ]
    }

    fn test_cases_2() -> Vec<(&'static str, Self::Output)> {
        vec![
            (
                "#...#
.....
.....
.....
#...#",
                1,
            ),
            (
                ".#...
....#
.....
#....
...#.",
                1,
            ),
            (
                "..#..
.....
#...#
.....
..#..",
                1,
            ),
            (
                "....#..
.......
#......
.......
......#
.......
..#....",
                1,
            ),
            ("#..#..#
.......
.......
#..#..#
.......
.......
#..#..#", 6),
            ("..#....
....#..
.#....#
...#...
#....#.
..#....
....#..", 6),
            ("#.###
.##.#
##.##
.#.#.
.##.#", 5),
            ("#######
#######
#######
#######
#######
#######
#######", 196)
        ]
    }

    fn solution1(&mut self) -> Result<Self::Output, Error> {
        Ok(trees(&self.grid, 0).len() as i32)
    }

    fn solution2(&mut self) -> Result<Self::Output, Error> {
        Ok(trees(&self.grid, self.grid.width.max(self.grid.height) - 1).len() as i32)
    }
}


fn trees(grid: &Grid<char>, max_rotations: usize) -> Vec<[(isize, isize); 4]> {
    let trees = grid.find_all(|&char| char == '#');

    let mut result = vec![];
    let max_dimension = grid.width.max(grid.height);


    for tree in trees {
        for i in 1..max_dimension {
            for rotation in 0..=max_rotations {
                let i = i as isize;
                let rotation = rotation as isize;
                let tree0 = tree.0 as isize;
                let tree1 = tree.1 as isize;

                let square = [
                    (tree0, tree1),
                    (tree0 + i, tree1 + rotation),
                    (tree0 - rotation, tree1 + i),
                    (tree0 + i - rotation, tree1 + i + rotation),
                ];

                if square
                    .iter()
                    .all(|&coord| grid.get_unbound(coord).map_or(false, |&char| char == '#'))
                {
                    result.push(square);
                }
            }
        }

    }

    result
}