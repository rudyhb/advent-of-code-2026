use std::{
    collections::{BTreeSet, HashSet},
    str::FromStr,
};

use anyhow::Context;

use crate::shared::{
    day::TDay,
    models::{Direction, Point},
};

pub struct Day;

impl TDay for Day {
    fn run(&self, context: crate::shared::context::DayContext) -> anyhow::Result<()> {
        let connections: Connections = context.input().parse()?;

        println!("part 1");
        let middle_id = connections.get_middle_id();
        println!("middle id: {middle_id}");

        println!("part 2");
        connections.explore_grid();

        let solution = connections.find_correct_grid_2026();
        println!("solution: {},{}", solution.x, solution.y);

        Ok(())
    }
    fn prepare(&self, _context: &mut crate::shared::context::DayContext) {
        _context.set_input_debug(["7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"]);
    }
}

struct Connections {
    map: Vec<Vec<usize>>,
    corners: [usize; 4],
}

impl Connections {
    const GRID_SIZE: usize = if cfg!(debug_assertions) { 3 } else { 41 };
    const MAX_LEN: usize = 3000;

    pub fn get_middle_id(&self) -> usize {
        // start from the corners and traverse towards the center

        let mut visited: Vec<bool> = vec![false; Self::MAX_LEN];
        let mut frontier = HashSet::from_iter(self.corners);

        while frontier.len() > 1 {
            let mut candidates = HashSet::new();

            for key in frontier {
                let neighbors = &self.map[key];
                visited[key] = true;
                for &neighbor in neighbors {
                    if !visited[neighbor] {
                        candidates.insert(neighbor);
                    }
                }
            }

            frontier = candidates;
        }

        frontier.into_iter().next().expect("no solution found")
    }
    pub fn find_correct_grid_2026(&self) -> Point<isize> {
        let id_1 = if cfg!(debug_assertions) {
            Point { x: 11isize, y: 20 }
        } else {
            Point { x: 47isize, y: 30 }
        };
        let id_2 = if cfg!(debug_assertions) {
            Point { x: 10isize, y: 22 }
        } else {
            Point { x: 29isize, y: 59 }
        };
        let id_3 = if cfg!(debug_assertions) {
            Point { x: 12isize, y: 20 }
        } else {
            Point { x: 56isize, y: 35 }
        };

        let dx12 = id_1.x - id_2.x;
        let dx13 = id_1.x - id_3.x;
        let dx23 = id_2.x - id_3.x;
        let dy12 = id_1.y - id_2.y;
        let dy13 = id_1.y - id_3.y;
        let dy23 = id_2.y - id_3.y;

        for (corner_number, inverse_direction) in [0, 1, 2, 3]
            .into_iter()
            .flat_map(|c| [false, true].into_iter().map(move |i| (c, i)))
        {
            let grid = self.create_grid(corner_number, inverse_direction);
            let mut map: Vec<Option<Point<usize>>> = vec![None; Self::MAX_LEN];
            for point in
                (0..Self::GRID_SIZE).flat_map(|x| (0..Self::GRID_SIZE).map(move |y| Point { x, y }))
            {
                let value = grid[point.y][point.x];
                map[value] = Some(point);
            }

            let point_1 = map[1].unwrap();
            let point_2 = map[2].unwrap();
            let point_3 = map[3].unwrap();
            let point_target = map[if cfg!(debug_assertions) { 7 } else { 2026 }].unwrap();

            log::debug!(
                "\
corner {corner_number} inv={inverse_direction}:\n
ID 1: {point_1:?}
ID 2: {point_2:?}
ID 3: {point_3:?}
ID target: {point_target:?}
"
            );

            if point_1.x as isize - point_2.x as isize == dx12
                && point_1.x as isize - point_3.x as isize == dx13
                && point_2.x as isize - point_3.x as isize == dx23
                && point_1.y as isize - point_2.y as isize == dy12
                && point_1.y as isize - point_3.y as isize == dy13
                && point_2.y as isize - point_3.y as isize == dy23
            {
                println!("found correct grid");
                println!("unmapped target {point_target:?}");
                let mapped_target = Point {
                    x: id_1.x - point_1.x as isize + point_target.x as isize,
                    y: id_1.y - point_1.y as isize + point_target.y as isize,
                };
                println!("mapped target {mapped_target:?}");
                return mapped_target;
            }
        }

        panic!("could not find the correct grid");
    }
    pub fn create_grid(
        &self,
        corner_number: usize,
        inverse_direction: bool,
    ) -> [[usize; Self::GRID_SIZE]; Self::GRID_SIZE] {
        let mut grid = [[0usize; Self::GRID_SIZE]; Self::GRID_SIZE];

        // we're filling the grid in an inward clockwise swirl

        let mut direction = Direction::Right;
        let mut min_x = 0usize;
        let mut max_x = Self::GRID_SIZE - 1;
        let mut min_y = 1usize;
        let mut max_y = Self::GRID_SIZE - 1;
        let mut point = Point { x: 0, y: 0 };

        let mut insert =
            |value: usize,
             point: &mut Point<usize>,
             grid: &mut [[usize; Self::GRID_SIZE]; Self::GRID_SIZE]| {
                grid[point.y][point.x] = value;
                match direction {
                    Direction::Right => {
                        point.x += 1;
                        if point.x == max_x {
                            max_x -= 1;
                            direction = Direction::Down;
                        }
                    }
                    Direction::Down => {
                        point.y += 1;
                        if point.y == max_y {
                            max_y -= 1;
                            direction = Direction::Left;
                        }
                    }
                    Direction::Left => {
                        point.x -= 1;
                        if point.x == min_x {
                            min_x += 1;
                            direction = Direction::Up;
                        }
                    }
                    Direction::Up => {
                        point.y -= 1;
                        if point.y == min_y {
                            min_y += 1;
                            direction = Direction::Right;
                        }
                    }
                }
            };

        let mut visited: Vec<bool> = vec![false; Self::MAX_LEN];

        let corner = self.corners[corner_number];
        let neighbors = &self.map[corner];
        assert_eq!(2, neighbors.len());

        let start = if !inverse_direction {
            neighbors[0]
        } else {
            neighbors[1]
        };

        visited[corner] = true;
        insert(corner, &mut point, &mut grid);

        let mut current = start;

        for filled in 2..=Self::GRID_SIZE.pow(2) {
            visited[current] = true;
            insert(current, &mut point, &mut grid);

            if filled == Self::GRID_SIZE.pow(2) {
                break;
            }

            let neighbors: Vec<_> = [(1isize, 0isize), (0, 1), (-1, 0), (0, -1)]
                .into_iter()
                .filter_map(|(dx, dy)| {
                    let x = point.x.checked_add_signed(dx)?;
                    let y = point.y.checked_add_signed(dy)?;

                    (x < Self::GRID_SIZE && y < Self::GRID_SIZE).then(|| grid[y][x])
                })
                .collect();

            let candidates: Vec<_> = self.map[current]
                .iter()
                .copied()
                .filter(|&c| !visited[c])
                .filter(|&c| self.map[c].len() == neighbors.len())
                .filter(|&c| {
                    neighbors
                        .iter()
                        .filter(|&&id| id != 0)
                        .all(|id| self.map[c].contains(id))
                })
                .collect();

            assert_eq!(
                candidates.len(),
                1,
                "Expected one candidate at {point:?}, got {candidates:?}"
            );

            current = candidates[0];
        }

        log::debug!("grid:");
        for line in grid.iter() {
            log::debug!("{:?}", line);
        }

        grid
    }
    pub fn explore_grid(&self) {
        for &corner in self.corners.iter() {
            let mut visited: Vec<bool> = vec![false; Self::MAX_LEN];
            let mut frontier = HashSet::from([corner]);
            let mut remaining =
                HashSet::from([1, 2, 3, if cfg!(debug_assertions) { 7 } else { 2026 }]);
            let mut distance = 1;

            println!("\ncorner id {corner}");

            while !frontier.is_empty() && !remaining.is_empty() {
                let mut candidates = HashSet::new();

                for key in frontier {
                    let neighbors = &self.map[key];
                    visited[key] = true;
                    for &neighbor in neighbors {
                        if !visited[neighbor] {
                            if remaining.take(&neighbor).is_some() {
                                println!("corner {corner} -> ID {neighbor}: {distance}");
                            }

                            candidates.insert(neighbor);
                        }
                    }
                }

                distance += 1;
                frontier = candidates;
            }
        }
    }
    fn build(mut map: Vec<Vec<usize>>, occupied: Vec<usize>) -> Self {
        for &key in occupied.iter() {
            for value in map[key].clone() {
                if !map[value].contains(&key) {
                    map[value].push(key);
                }
            }
        }

        let mut corners = vec![];

        for &key in occupied.iter() {
            let count = map[key].len();
            if count < 2 {
                panic!("invalid structure. Should be a rectangle");
            }
            if count == 2 {
                corners.push(key);
            }
        }

        assert_eq!(Self::GRID_SIZE.pow(2), occupied.len(), "invalid grid size");

        Self {
            map,
            corners: corners.try_into().expect("rectangle should have 4 corners"),
        }
    }
}

impl FromStr for Connections {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut map: Vec<Vec<usize>> = vec![vec![]; Self::MAX_LEN];
        let mut occupied = BTreeSet::new();

        for line in s.lines() {
            let (key, right) = line.split_once('-').context("invalid format with '-'")?;
            let key: usize = key.parse()?;
            occupied.insert(key);
            let values: Vec<usize> = right
                .split(',')
                .map(|v| v.parse())
                .collect::<Result<_, _>>()?;
            occupied.extend(values.iter());
            map[key].extend(values);
        }

        Ok(Self::build(map, occupied.into_iter().collect()))
    }
}

#[test]
fn test_airfield() {
    let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    let connections: Connections = input.parse().unwrap();

    assert_eq!(6, connections.get_middle_id());

    let grid = connections.create_grid(0, false);
    assert_eq!(
        0,
        grid.iter()
            .map(|line| line.iter().copied().filter(|&val| val == 0).count())
            .sum::<usize>()
    );
}
