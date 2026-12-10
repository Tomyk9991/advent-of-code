use std::collections::VecDeque;
use std::str::FromStr;

use crate::aoc::Error;
use crate::utils::a_star::a_star;
use crate::utils::grid::Grid;

const MAX_ROBOTS: usize = 12;
const DIRS: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

type Robots = [u16; MAX_ROBOTS];

#[derive(Default, Clone, Debug)]
pub struct Day {
    grids: Vec<Grid<char>>
}

impl FromStr for Day {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.replace("\r", "");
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
        vec![
            ("###################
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
#########################", 48384),("###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################", 28)
        ]
    }

    fn test_cases_2() -> Vec<(&'static str, Self::Output)> {
        vec![
            ("###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################", 21),
            ("#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################", 16),
            ("#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################", 34),
        ]
    }

    fn solution1(&mut self) -> Result<Self::Output, Error> {
        let mut product: usize = 1;

        for grid in &self.grids {
            let input = parse_grid(grid);

            let minimum = input
                .starts
                .iter()
                .map(|&(x, y)| input.cost[(x, y)])
                .try_fold(0usize, |sum, distance| {
                    (distance != usize::MAX).then_some(sum + distance)
                }).unwrap_or(1);
            product *= minimum;
        }

        Ok(product)
    }

    fn solution2(&mut self) -> Result<Self::Output, Error> {
        let mut product: usize = 1;

        for grid in &self.grids {
            let input = parse_grid(grid);
            let minimum = astar(&input).unwrap_or(1);
            product *= minimum;
        }

        Ok(product)
    }
}

struct Input {
    starts: Vec<(usize, usize)>,
    ends: Vec<(usize, usize)>,
    cost: Grid<usize>,
}

fn parse_grid(grid: &Grid<char>) -> Input {
    let starts = grid.find_all(|&cell| cell == '@');
    let ends = grid.find_all(|&cell| cell == 'S');

    let mut cost = Grid {
        width: grid.width,
        height: grid.height,
        data: vec![usize::MAX; grid.width * grid.height],
    };

    let mut todo = VecDeque::new();
    for &(x, y) in &ends {
        cost[(x, y)] = 0;
        todo.push_back((x, y));
    }

    while let Some((x, y)) = todo.pop_front() {
        let next_cost = cost[(x, y)] + 1;

        for (dx, dy) in DIRS {
            let nx = x as isize + dx;
            let ny = y as isize + dy;

            if nx < 0 || ny < 0 || nx as usize >= grid.width || ny as usize >= grid.height {
                continue;
            }

            let nx = nx as usize;
            let ny = ny as usize;

            if grid[(nx, ny)] != '#' && cost[(nx, ny)] == usize::MAX {
                cost[(nx, ny)] = next_cost;
                todo.push_back((nx, ny));
            }
        }
    }

    Input { starts, ends, cost }
}

fn astar(input: &Input) -> Option<usize> {
    let Input {
        starts,
        ends,
        cost,
    } = input;

    let to_index = |point: (usize, usize)| (cost.width * point.1 + point.0) as u16;

    let size = cost.data.len();
    let mut up = vec![0u16; size];
    let mut down = vec![0u16; size];
    let mut left = vec![0u16; size];
    let mut right = vec![0u16; size];

    for y in 0..cost.height {
        for x in 0..cost.width {
            if cost[(x, y)] == usize::MAX {
                continue;
            }

            let from = to_index((x, y));
            for (dir, (dx, dy)) in DIRS.iter().enumerate() {
                let nx = x as isize + dx;
                let ny = y as isize + dy;

                let target = if nx >= 0
                    && ny >= 0
                    && (nx as usize) < cost.width
                    && (ny as usize) < cost.height
                    && cost[(nx as usize, ny as usize)] != usize::MAX
                {
                    to_index((nx as usize, ny as usize))
                } else {
                    from
                };

                match dir {
                    0 => up[from as usize] = target,
                    1 => down[from as usize] = target,
                    2 => left[from as usize] = target,
                    _ => right[from as usize] = target,
                }
            }
        }
    }

    let robot_count = starts.len();
    if robot_count == 0 {
        return Some(0);
    }
    if robot_count > MAX_ROBOTS {
        return None;
    }

    let mut start: Robots = [0u16; MAX_ROBOTS];
    let mut goal: Robots = [0u16; MAX_ROBOTS];

    for i in 0..robot_count {
        start[i] = to_index(starts[i]);
        goal[i] = to_index(ends[i]);
    }

    let heuristic = |state: &Robots, _goal: &Robots| {
        state[..robot_count]
            .iter()
            .map(|&point| cost.data[point as usize])
            .max()
            .unwrap() as i32
    };

    let g_cost = |_: &Robots, _: &Robots| 1;
    let f_score = |_: &Robots, heuristic: i32, g_cost: i32| heuristic + g_cost;

    let neighbour = |state: &Robots| {
        let mut neighbours = Vec::with_capacity(4);

        for array in [&up, &down, &left, &right] {
            let mut next = *state;
            for i in 0..robot_count {
                next[i] = array[state[i] as usize];
            }
            neighbours.push(next);
        }

        neighbours
    };

    let (_, distance) = a_star(start, goal, heuristic, g_cost, f_score, neighbour)?;

    Some(distance as usize)
}
