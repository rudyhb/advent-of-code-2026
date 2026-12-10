use std::{collections::HashMap, time::Duration};

use crate::shared::{
    day::TDay,
    models::{
        Direction, DirectionFlag, Point,
        grid::{GridB, GridLike},
    },
    utils::{a_star, bfs, canvas},
};

pub struct Day;

impl TDay for Day {
    fn prepare(&self, context: &mut crate::shared::context::DayContext) {
        context.set_input_debug(["\
###################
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
#########################"]);
    }
    fn run(&self, context: crate::shared::context::DayContext) -> anyhow::Result<()> {
        let mazes: Vec<Maze> = parse(context.input());

        println!("part 1");

        let mut total_cost = 1u64;
        for maze in mazes.iter() {
            let cost = if std::env::var("SKIP_ANIM").is_err() {
                let solution = maze.find_shortest_paths();
                let cost: u64 = solution.costs.iter().copied().sum();
                maze.print_animation(&solution.paths);
                cost
            } else {
                maze.find_shortest_paths_fast()
            };
            println!("cost: {cost}\n\n");
            total_cost *= cost;
        }

        println!("total cost: {total_cost}");

        println!("part 2");

        let mut total_cost = 1u64;
        for maze in mazes.iter() {
            let cost = maze.find_shortest_paths_unison();
            println!("cost: {cost}\n\n");
            total_cost *= cost;
        }

        println!("total cost: {total_cost}");

        Ok(())
    }
}

struct Maze<'a> {
    grid: GridB<'a>,
    robots_start: Vec<Point<usize>>,
    shelters: Vec<Point<usize>>,
    min_distances_to_shelter: HashMap<Point<usize>, usize>,
}

struct ShortestPaths {
    paths: Vec<Vec<Point<usize>>>,
    costs: Vec<u64>,
}

impl<'a> Maze<'a> {
    fn build(grid: GridB<'a>) -> Self {
        let mut robots_start = vec![];
        let mut shelters = vec![];

        for (point, &val) in grid.iter() {
            match val {
                b'@' => {
                    robots_start.push(point);
                }
                b'S' => {
                    shelters.push(point);
                }
                _ => {}
            }
        }

        let distances_to_shelters: Vec<HashMap<Point<usize>, usize>> = shelters
            .iter()
            .map(|&shelter| {
                bfs::bfs_distances(shelter, |point| {
                    grid.neighbors(point, DirectionFlag::FOUR_DIRECTIONS)
                        .into_iter()
                        .filter(|p| grid[p] != b'#')
                })
            })
            .collect();

        Self {
            grid,
            robots_start,
            shelters,
            min_distances_to_shelter: distances_to_shelters.into_iter().flatten().fold(
                Default::default(),
                |mut acc, next| {
                    assert!(
                        !acc.contains_key(&next.0),
                        "regions for each shelter are not separated"
                    );
                    acc.insert(next.0, next.1);
                    acc
                },
            ),
        }
    }
    pub fn find_shortest_paths_fast(&self) -> u64 {
        self.robots_start
            .iter()
            .map(|start| self.min_distances_to_shelter[start] as u64)
            .sum()
    }
    pub fn find_shortest_paths(&self) -> ShortestPaths {
        let (paths, costs) =
            self.robots_start
                .iter()
                .map(|&start| {
                    let (shortest_path, cost) = a_star::a_star(
                        start,
                        |&point| {
                            Direction::all().into_iter().filter_map(move |direction| {
                                let mut point = point;
                                let mut distance = 0;
                                while let Some(next) = self.grid.move_in_direction_if(
                                    &point,
                                    direction,
                                    |(_, &dest)| dest != b'#',
                                ) {
                                    distance += 1;

                                    if
                                    // reached goal
                                    self.grid.get(&next) == Some(&b'S')
                                    // reached intersection
                                    || [direction.turn_left(), direction.turn_right()]
                                        .into_iter()
                                        .any(|dir| {
                                            next.move_in(dir)
                                                .and_then(|p| self.grid.get(&p))
                                                .is_some_and(|&tile| tile != b'#')
                                        })
                                    {
                                        return Some((next, distance));
                                    }

                                    point = next;
                                }
                                if distance > 0 {
                                    Some((point, distance))
                                } else {
                                    None
                                }
                            })
                        },
                        |point| {
                            self.shelters
                                .iter()
                                .map(|shelter| shelter.manhattan_distance(point) as u64)
                                .min()
                                .unwrap()
                        },
                        |point| self.shelters.iter().any(|shelter| shelter == point),
                    )
                    .expect("no solution found");

                    log::debug!("found solution cost {cost}: {shortest_path:?}");

                    (shortest_path, cost)
                })
                .unzip();
        ShortestPaths { paths, costs }
    }
    pub fn find_shortest_paths_unison(&self) -> u64 {
        let robots = self.robots_start.clone();
        let (shortest_path, cost) = a_star::a_star(
            robots,
            |robots| {
                let robots = robots.clone();
                Direction::all().into_iter().filter_map(move |direction| {
                    let next: Vec<_> = robots
                        .iter()
                        .map(|r| {
                            self.grid
                                .move_in_direction_if(r, direction, |(_, &dest)| dest != b'#')
                                .unwrap_or(*r)
                        })
                        .collect();
                    if next != robots {
                        Some((next, 1))
                    } else {
                        None
                    }
                })
            },
            |robots| {
                robots
                    .iter()
                    .map(|robot| self.min_distances_to_shelter[robot] as u64)
                    .max()
                    .unwrap()
            },
            |robots| robots.iter().all(|robot| self.shelters.contains(robot)),
        )
        .expect("no unison solution found");

        let directions: Vec<_> = shortest_path
            .windows(2)
            .map(|window| {
                window[0]
                    .iter()
                    .zip(window[1].iter())
                    .filter_map(|(left, right)| Direction::from_vec(left, right))
                    .next()
                    .expect("no changes across all robots")
            })
            .collect();
        log::debug!("found unison solution cost {cost}: {directions:?}");

        cost
    }
    pub fn print_animation(&self, paths: &[impl AsRef<[Point<usize>]>]) {
        const DELAY: Duration = Duration::from_millis(300);
        for (robot, path) in paths.iter().enumerate() {
            println!("robot {robot}:");
            let printer = canvas::Canvas::new(DELAY).unwrap();
            for position in path.as_ref() {
                printer
                    .draw(&format!(
                        "{}\n",
                        self.grid.display_overriding(|point| {
                            if point == position { Some('X') } else { None }
                        })
                    ))
                    .unwrap();
            }
            drop(printer);
        }
    }
}

fn parse(s: &str) -> Vec<Maze<'_>> {
    s.trim()
        .split("\n\n")
        .map(|block| {
            let grid = GridB::new(block);
            Maze::build(grid)
        })
        .collect()
}

#[test]
fn test_ice_maze() {
    let input = "\
###################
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
#########################";

    let mazes = parse(input);
    let mut result = 1u64;
    for (maze, input) in mazes.iter().zip(input.split("\n\n")) {
        assert_eq!(
            input.trim(),
            format!("{}", maze.grid.display_overriding(|_| Option::<char>::None)).trim()
        );

        let solution = maze.find_shortest_paths();
        result *= solution.costs.iter().copied().sum::<u64>();
    }
    assert_eq!(48384, result);

    let answers = vec![21, 16, 34];
    let solutions: Vec<_> = mazes
        .iter()
        .map(|maze| maze.find_shortest_paths_unison())
        .collect();
    assert_eq!(answers, solutions);
}
