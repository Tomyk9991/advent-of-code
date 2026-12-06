use std::str::FromStr;
use crate::aoc::Error;
use crate::utils::grid::{Grid, Vec2};

#[derive(Default, Clone, Debug)]
pub struct Day {
    grid: Grid<usize>,
    target: usize,
    rotations: [Vec2; 3]
}

impl FromStr for Day {
    type Err = crate::aoc::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let highest_number = s.lines()
            .map(|line| line.split(&[',', '-']).collect::<Vec<&str>>())
            .map(|split| split.iter().map(|&number| usize::from_str(number).unwrap_or(0)).collect::<Vec<_>>())
            .flatten()
            .max()
            .unwrap_or(0) + 1;

        let mut graph = vec![[0; 4]; highest_number];
        let mut edges = vec![0; highest_number];

        for line in s.lines() {
            let numbers = line.split(&[',', '-']).collect::<Vec<&str>>()
                .iter()
                .map(|number| usize::from_str(number).unwrap_or(0)).collect::<Vec<_>>();
            let mut number_in_line_iterator = numbers.iter();

            let from = *number_in_line_iterator.next().ok_or_else(|| Error::Parse("Iterator empty".to_string()))?;

            for &to in number_in_line_iterator {
                graph[from][edges[from]] = to;
                edges[from] += 1;

                graph[to][edges[to]] = from;
                edges[to] += 1;
            }
        }

        let size = edges.iter().filter(|&&edge| edge > 0).count().isqrt();
        let mut grid = Grid::new(size, size, vec![0; size * size]);
        let mut seen = vec![false; highest_number];

        let mut light = edges.iter().position(|&count| count == 2).ok_or_else(|| Error::Parse("No light found".to_string()))?;
        grid[(0, 0)] = light;
        seen[light] = true;

        for x in 1..size {
            light = *graph[light].iter().find(|&&id| edges[id] <= 3 && !seen[id]).ok_or_else(|| Error::Parse("No light found here".to_string()))?;
            grid[(x, 0)] = light;
            seen[light] = true;
        }

        for y in 1..size {
            for x in 0..size {
                let point: Vec2 = Vec2::new(x as isize, y as isize);
                let above = grid[(point + Vec2::new(0, -1)).into()];

                light = *graph[above].iter().find(|&&id| !seen[id]).ok_or_else(|| Error::Parse("No light found here!".to_string()))?;
                grid[point.into()] = light;
                seen[light] = true;
            }
        }

        Ok(Self {
            grid,
            target: 7,
            rotations: [Vec2::new(11, 20), Vec2::new(10, 22), Vec2::new(12, 20)],
        })
    }
}


impl crate::aoc::Day for Day {
    type Output = String;

    fn test_cases_1() -> Vec<(&'static str, Self::Output)> {
        vec![("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3", "6".to_string())]
    }

    fn test_cases_2() -> Vec<(&'static str, Self::Output)> {
        vec![("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3", "12,22".to_string())]
    }

    fn solution1(&mut self) -> Result<Self::Output, Error> {
        Ok(self.grid[(self.grid.width / 2, self.grid.height / 2)].to_string())
    }

    fn after_test_2(&mut self) {
        let rotations = [
            Vec2::new(47, 30),
            Vec2::new(29, 59),
            Vec2::new(56, 35),
        ];
        self.rotations = rotations;
        self.target = 2026;
    }

    fn solution2(&mut self) -> Result<Self::Output, Error> {
        let [one, two, three] = self.rotations;

        let rotation = [1, 2, 3, self.target].map(|id| {
            self.grid
                .data
                .iter()
                .position(|&value| value == id)
                .map(|index| (index as i32 % self.grid.width as i32, index as i32 / self.grid.width as i32))
                .ok_or_else(|| Error::Parse("Iterator empty".to_string()))
        }).iter().flatten().cloned().collect::<Vec<_>>();

        let [t, u, v] = [rotation[1], rotation[2], rotation[3]].map(|point| (point.0 - rotation[0].0, point.1 - rotation[0].1));
        let determinant_0 = determinant(t, u) as isize;
        let a = determinant((u.1, u.0), (v.1, v.0));
        let determinant_2 = determinant(t, v);

        let Vec2 { x, y} = (two - one) * a + (three - one) * determinant_2;
        Ok(format!("{},{}", one.x + x / determinant_0, one.y + y / determinant_0))
    }
}

fn determinant(a: (i32, i32), b: (i32, i32)) -> i32 {
    a.0 * b.1 - a.1 * b.0
}