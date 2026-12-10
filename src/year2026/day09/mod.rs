use std::collections::VecDeque;
use std::fmt::Display;
use std::str::FromStr;
use itertools::Itertools;
use crate::aoc::Error;
use crate::utils::grid::{Coord, Grid};

#[derive(Debug, Default, Clone, PartialEq)]
enum Corner {
    #[default]
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Default, Clone, PartialEq)]
enum Tile {
    #[default]
    Obstruction,
    DamagedTrace,
    VerticalTrace,
    HorizontalTrace,
    Corner(Corner),
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tile::Obstruction => write!(f, "#"),
            Tile::DamagedTrace => write!(f, "."),
            Tile::VerticalTrace => write!(f, "|"),
            Tile::HorizontalTrace => write!(f, "-"),
            Tile::Corner(corner) => match corner {
                Corner::TopLeft => write!(f, "┌"),
                Corner::TopRight => write!(f, "┐"),
                Corner::BottomLeft => write!(f, "└"),
                Corner::BottomRight => write!(f, "┘"),
            },
        }
    }
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '#' => Tile::Obstruction,
            '.' => Tile::DamagedTrace,
            '|' => Tile::VerticalTrace,
            '-' => Tile::HorizontalTrace,
            'F' => Tile::Corner(Corner::TopLeft),
            '7' => Tile::Corner(Corner::TopRight),
            'L' => Tile::Corner(Corner::BottomLeft),
            'J' => Tile::Corner(Corner::BottomRight),
            _ => unreachable!(),
        }
    }
}

#[derive(Default, Clone, Debug)]
pub struct Day {
    grid: Grid<Tile>,
}

impl FromStr for Day {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            grid: Grid::from_raw_input(s),
        })
    }
}

impl crate::aoc::Day for Day {
    type Output = usize;

    fn test_cases_1() -> Vec<(&'static str, Self::Output)> {
        vec![
            (
                "F-7
|#|
L-J",
                50104,
            ),
            (
                "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
                1853455,
            ),
        ]
    }

    fn test_cases_2() -> Vec<(&'static str, Self::Output)> {
        vec![("F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ", 662985), ("..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........", 2663193)]
    }

    fn solution1(&mut self) -> Result<Self::Output, Error> {
        let mut current_grid = self.grid.clone();

        loop {
            let deductions = deduce_traces(&current_grid);
            if deductions.is_empty() {
                break;
            }

            for (position, tile) in deductions {
                current_grid[position] = tile;
            }
        }

        let microseconds = calculate_milliseconds(current_grid);

        Ok(microseconds as usize)
    }

    fn solution2(&mut self) -> Result<Self::Output, Error> {
        let solver = LoopSolver::new(self.grid.clone());
        let solved = solver.solve().ok_or(Error::NoSolutionFound)?;
        let solved_grid = solver.to_grid(&solved);
        
        println!("{}", solved_grid);

        Ok(calculate_milliseconds(solved_grid))
    }
}

fn calculate_milliseconds(current_grid: Grid<Tile>) -> usize {
    let microseconds = current_grid.find_all(|tile| matches!(tile, Tile::Corner(_) | Tile::HorizontalTrace | Tile::VerticalTrace))
        .iter().fold(0, |acc, coord| {
        let base_print_time = current_grid.get(*coord).map(|tile| match tile {
            Tile::Obstruction => 0,
            Tile::DamagedTrace => 0,
            Tile::VerticalTrace => 2,
            Tile::HorizontalTrace => 3,
            Tile::Corner(c) => match c {
                Corner::TopLeft => 5,
                Corner::TopRight => 7,
                Corner::BottomLeft => 11,
                Corner::BottomRight => 13
            }
        }).unwrap_or(0);
        let base_factor = 1;
        let position_factor = base_factor + coord.1 + (coord.0 * 1000);
        acc + (base_print_time * position_factor)
    });
    microseconds
}

#[test]
fn calculate_milliseconds_test() {
    let mut grid = Grid::new(3, 26, vec![Tile::DamagedTrace; 3 * 26]);
    grid[(2, 25)] = Tile::Corner(Corner::BottomRight);
    assert_eq!(calculate_milliseconds(grid), 26338)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    fn delta(self) -> (isize, isize) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }

    fn opposite(self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

fn connections(tile: &Tile) -> Vec<Direction> {
    match tile {
        Tile::Obstruction | Tile::DamagedTrace => vec![],
        Tile::VerticalTrace => vec![Direction::Up, Direction::Down],
        Tile::HorizontalTrace => vec![Direction::Left, Direction::Right],
        Tile::Corner(Corner::TopLeft) => vec![Direction::Down, Direction::Right],
        Tile::Corner(Corner::TopRight) => vec![Direction::Down, Direction::Left],
        Tile::Corner(Corner::BottomLeft) => vec![Direction::Up, Direction::Right],
        Tile::Corner(Corner::BottomRight) => vec![Direction::Up, Direction::Left],
    }
}

fn tile_from_connections(a: Direction, b: Direction) -> Option<Tile> {
    let pair = |x, y| (a == x && b == y) || (a == y && b == x);

    if pair(Direction::Up, Direction::Down) {
        Some(Tile::VerticalTrace)
    } else if pair(Direction::Left, Direction::Right) {
        Some(Tile::HorizontalTrace)
    } else if pair(Direction::Down, Direction::Right) {
        Some(Tile::Corner(Corner::TopLeft))
    } else if pair(Direction::Down, Direction::Left) {
        Some(Tile::Corner(Corner::TopRight))
    } else if pair(Direction::Up, Direction::Right) {
        Some(Tile::Corner(Corner::BottomLeft))
    } else if pair(Direction::Up, Direction::Left) {
        Some(Tile::Corner(Corner::BottomRight))
    } else {
        None
    }
}

#[derive(Clone)]
struct SearchState {
    edge_state: Vec<i8>, // 0 = unknown, 1 = selected, -1 = absent
    degree: Vec<u8>,
    parent: Vec<usize>,
    rank: Vec<u8>,
    selected_edges: usize,
}

impl SearchState {
    fn find(&mut self, mut node: usize) -> usize {
        while self.parent[node] != node {
            self.parent[node] = self.parent[self.parent[node]];
            node = self.parent[node];
        }
        node
    }

    fn union_roots(&mut self, mut a: usize, mut b: usize) {
        if self.rank[a] < self.rank[b] {
            std::mem::swap(&mut a, &mut b);
        }

        self.parent[b] = a;

        if self.rank[a] == self.rank[b] {
            self.rank[a] += 1;
        }
    }
}

struct LoopSolver {
    grid: Grid<Tile>,
    cells: Vec<Coord>,
    edges: Vec<(usize, usize)>,
    inc: Vec<Vec<usize>>,
    edge_of: Vec<[Option<usize>; 4]>,
    n: usize,
}

impl LoopSolver {
    const OPPOSITE: [usize; 4] = [1, 0, 3, 2];

    fn new(grid: Grid<Tile>) -> Self {
        let width = grid.width;
        let height = grid.height;

        let mut cell_index = vec![None; width * height];
        let mut cells = Vec::new();

        for y in 0..height {
            for x in 0..width {
                if *grid.get((x, y)).unwrap() != Tile::Obstruction {
                    cell_index[y * width + x] = Some(cells.len());
                    cells.push((x, y));
                }
            }
        }

        let n = cells.len();
        let mut edge_of = vec![[None; 4]; n];
        let mut edges = Vec::new();

        for i in 0..n {
            let (x, y) = cells[i];

            // Create each edge only once, going down and right.
            for direction_index in [1usize, 3usize] {
                let (dx, dy) = Direction::ALL[direction_index].delta();
                let nx = x as isize + dx;
                let ny = y as isize + dy;

                if !grid.in_bounds(nx, ny) {
                    continue;
                }

                let Some(j) = cell_index[ny as usize * width + nx as usize] else {
                    continue;
                };

                let edge = edges.len();
                edge_of[i][direction_index] = Some(edge);
                edge_of[j][Self::OPPOSITE[direction_index]] = Some(edge);
                edges.push((i, j));
            }
        }

        let mut inc = vec![Vec::new(); n];
        for (edge, &(a, b)) in edges.iter().enumerate() {
            inc[a].push(edge);
            inc[b].push(edge);
        }

        Self {
            grid,
            cells,
            edges,
            inc,
            edge_of,
            n,
        }
    }

    fn initial_state(&self) -> Option<SearchState> {
        let mut edge_state = vec![0i8; self.edges.len()];

        for i in 0..self.n {
            let (x, y) = self.cells[i];
            let tile = self.grid.get((x, y)).unwrap();

            if *tile == Tile::DamagedTrace {
                continue;
            }

            let connected = connections(tile);

            for direction_index in 0..4 {
                let Some(edge) = self.edge_of[i][direction_index] else {
                    continue;
                };

                if connected.contains(&Direction::ALL[direction_index]) {
                    if edge_state[edge] == -1 {
                        return None;
                    }
                    edge_state[edge] = 1;
                } else {
                    if edge_state[edge] == 1 {
                        return None;
                    }
                    edge_state[edge] = -1;
                }
            }
        }

        let mut state = SearchState {
            edge_state,
            degree: vec![0; self.n],
            parent: (0..self.n).collect(),
            rank: vec![0; self.n],
            selected_edges: 0,
        };

        // Register the already-known traces in the DSU so cycles are detected.
        for edge in 0..self.edges.len() {
            if state.edge_state[edge] != 1 {
                continue;
            }

            let (a, b) = self.edges[edge];
            state.degree[a] += 1;
            state.degree[b] += 1;
            state.selected_edges += 1;

            let root_a = state.find(a);
            let root_b = state.find(b);

            if root_a == root_b {
                return None;
            }

            state.union_roots(root_a, root_b);
        }

        Some(state)
    }

    fn propagate(&self, state: &mut SearchState, seeds: &[usize]) -> bool {
        let mut queue: VecDeque<usize> = seeds.iter().copied().collect();

        while let Some(edge) = queue.pop_front() {
            let (a, b) = self.edges[edge];

            for cell in [a, b] {
                let mut selected = 0usize;
                let mut possible = 0usize;
                let mut unknown = Vec::new();

                for &incident in &self.inc[cell] {
                    match state.edge_state[incident] {
                        1 => {
                            selected += 1;
                            possible += 1;
                        }
                        0 => {
                            possible += 1;
                            unknown.push(incident);
                        }
                        _ => {}
                    }
                }

                if selected > 2 || possible < 2 {
                    return false;
                }

                if selected == 2 {
                    for incident in unknown {
                        state.edge_state[incident] = -1;
                        queue.push_back(incident);
                    }
                } else if possible == 2 {
                    for incident in unknown {
                        if state.edge_state[incident] != 0 {
                            continue;
                        }

                        let (x, y) = self.edges[incident];
                        let root_x = state.find(x);
                        let root_y = state.find(y);

                        // Closing a cycle is only allowed for the final loop.
                        if root_x == root_y && state.selected_edges + 1 != self.n {
                            return false;
                        }

                        state.edge_state[incident] = 1;
                        state.degree[x] += 1;
                        state.degree[y] += 1;
                        state.selected_edges += 1;

                        if root_x != root_y {
                            state.union_roots(root_x, root_y);
                        }

                        queue.push_back(incident);
                    }
                }
            }
        }

        true
    }

    fn choose_unknown_edge(&self, state: &SearchState) -> Option<usize> {
        let mut best = None;
        let mut best_count = usize::MAX;

        for cell in 0..self.n {
            let mut count = 0;
            let mut first = None;

            for &edge in &self.inc[cell] {
                if state.edge_state[edge] == 0 {
                    count += 1;
                    if first.is_none() {
                        first = Some(edge);
                    }
                }
            }

            if count > 0 && count < best_count {
                best_count = count;
                best = first;

                if count == 2 {
                    break;
                }
            }
        }

        best
    }

    fn search(&self, state: SearchState) -> Option<SearchState> {
        let Some(edge) = self.choose_unknown_edge(&state) else {
            let all_full = state.degree.iter().all(|&degree| degree == 2);
            return (all_full && state.selected_edges == self.n).then_some(state);
        };

        for value in [1i8, -1i8] {
            let mut next = state.clone();

            if value == 1 {
                let (a, b) = self.edges[edge];
                let root_a = next.find(a);
                let root_b = next.find(b);

                if root_a == root_b && next.selected_edges + 1 != self.n {
                    continue;
                }

                next.edge_state[edge] = 1;
                next.degree[a] += 1;
                next.degree[b] += 1;
                next.selected_edges += 1;

                if root_a != root_b {
                    next.union_roots(root_a, root_b);
                }
            } else {
                next.edge_state[edge] = -1;
            }

            if !self.propagate(&mut next, &[edge]) {
                continue;
            }

            if let Some(solution) = self.search(next) {
                return Some(solution);
            }
        }

        None
    }

    fn solve(&self) -> Option<SearchState> {
        let mut state = self.initial_state()?;
        let seeds = (0..self.edges.len())
            .filter(|&edge| state.edge_state[edge] != 0)
            .collect::<Vec<_>>();

        if !self.propagate(&mut state, &seeds) {
            return None;
        }

        self.search(state)
    }

    fn to_grid(&self, state: &SearchState) -> Grid<Tile> {
        let mut grid = self.grid.clone();

        for cell in 0..self.n {
            let (x, y) = self.cells[cell];
            let mut connected = Vec::new();

            for direction_index in 0..4 {
                let Some(edge) = self.edge_of[cell][direction_index] else {
                    continue;
                };

                if state.edge_state[edge] == 1 {
                    connected.push(Direction::ALL[direction_index]);
                }
            }

            let tile = if connected.len() == 2 {
                tile_from_connections(connected[0], connected[1])
                    .unwrap_or(Tile::DamagedTrace)
            } else {
                Tile::DamagedTrace
            };

            grid[(x, y)] = tile;
        }

        grid
    }
}

fn deduce_traces(grid: &Grid<Tile>) -> Vec<(Coord, Tile)> {
    let damaged = grid.find_all(|tile| *tile == Tile::DamagedTrace);

    damaged
        .iter()
        .filter_map(|position| {
            let mut possible = Vec::new();
            let mut forced = Vec::new();

            for direction in Direction::ALL {
                let (dx, dy) = direction.delta();
                let neighbour_position = (
                    position.0 as isize + dx,
                    position.1 as isize + dy,
                );

                let Some(neighbour) = grid.get_unbound(neighbour_position) else {
                    continue;
                };

                match neighbour {
                    Tile::Obstruction => {
                    }
                    Tile::DamagedTrace => {
                        possible.push(direction);
                    }
                    known => {
                        if connections(known).contains(&direction.opposite()) {
                            possible.push(direction);
                            forced.push(direction);
                        }
                    }
                }
            }

            let decided = if forced.len() == 2 {
                Some((forced[0], forced[1]))
            } else if forced.len() < 2 && possible.len() == 2 {
                Some((possible[0], possible[1]))
            } else {
                None
            };

            decided
                .and_then(|(a, b)| tile_from_connections(a, b))
                .map(|tile| (*position, tile))
        })
        .collect_vec()
}
