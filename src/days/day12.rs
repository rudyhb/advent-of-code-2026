use std::{
    collections::{BTreeMap, HashMap},
    num::NonZeroU64,
    str::FromStr,
};

use anyhow::Context;

use crate::shared::{
    day::TDay,
    models::{
        Direction, Point,
        grid::{Grid, GridLike},
    },
    utils::a_star,
};

pub struct Day;

impl TDay for Day {
    fn run(&self, context: crate::shared::context::DayContext) -> anyhow::Result<()> {
        println!(
            "\
note: I'm discarding enter/exit indices for each tile,
so my answer is the lower bound of the true answer.
It seems to work for this exercise but it might not in general."
        );
        let workshop: Workshop = context.input().parse()?;
        let count = workshop.fewest_steps('T', 8);
        println!("fewest steps: {count}");

        Ok(())
    }
}

struct Workshop {
    #[allow(dead_code)]
    room_names: Vec<char>,
    room_ids: HashMap<char, usize>,
    rooms: Vec<Room>,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct RoomTraverseId {
    room_id: usize,
    direction_in: Direction,
    direction_out: Direction,
    recursive_depth: u8,
}

impl Workshop {
    pub fn fewest_steps(&self, room: char, recursive_expansions: u8) -> NonZeroU64 {
        let mut cache: HashMap<RoomTraverseId, Option<NonZeroU64>> = HashMap::new();

        let room_id = self.room_ids[&room];

        self.fewest_steps_work(
            &mut cache,
            RoomTraverseId {
                room_id,
                direction_in: Direction::Left,
                direction_out: Direction::Right,
                recursive_depth: recursive_expansions + 1,
            },
        )
        .expect("no solution found")
    }
    fn fewest_steps_work(
        &self,
        cache: &mut HashMap<RoomTraverseId, Option<NonZeroU64>>,
        traverse_id: RoomTraverseId,
    ) -> Option<NonZeroU64> {
        if let Some(cached) = cache.get(&traverse_id) {
            return *cached;
        }

        assert_ne!(traverse_id.direction_in, traverse_id.direction_out);

        let room = &self.rooms[traverse_id.room_id];

        let result = if traverse_id.recursive_depth == 0 {
            let enter = room.get_entrance_mundane(traverse_id.direction_in);
            let exit = room.get_entrance_mundane(traverse_id.direction_out);

            let res = a_star::a_star(
                enter,
                |&point| {
                    Direction::all()
                        .into_iter()
                        .filter_map(move |direction| {
                            room.mundane
                                .move_in_direction_if(&point, direction, |(_, val)| !val)
                        })
                        .map(move |next| (next, 1))
                },
                |point| point.manhattan_distance(&exit) as u64,
                |point| point == &exit,
            );

            if let Some(res) = res.as_ref() {
                log::debug!(
                    "a_star result for room {} {traverse_id:?}: {}\n{:?}",
                    self.room_names[traverse_id.room_id],
                    res.1,
                    res.0
                );
            } else {
                log::debug!(
                    "a_star result for room {} {traverse_id:?}: not found",
                    self.room_names[traverse_id.room_id]
                );
            }

            res.map(|(_, res)| res.try_into().expect("u64 should not be 0"))
        } else {
            // let's do it backwards. Probably more efficient

            #[derive(PartialEq, Eq, Hash, Clone)]
            struct Node {
                point: Point<usize>,
                direction_in: Direction,
                is_done: bool,
            }

            let n = match traverse_id.direction_in {
                Direction::Up | Direction::Down => room.recursive.len_x(),
                Direction::Left | Direction::Right => room.recursive.len_y(),
            };
            let heuristic = |node: &Node| -> u64 {
                match traverse_id.direction_in {
                    Direction::Up => node.point.y as u64 + 1,
                    Direction::Down => (room.recursive.len_y() - 1 - node.point.y) as u64 + 1,
                    Direction::Left => node.point.x as u64 + 1,
                    Direction::Right => (room.recursive.len_x() - 1 - node.point.x) as u64 + 1,
                }
            };

            let is_goal = |node: &Node| node.is_done;

            let make_exit = |k: usize| {
                let point = match traverse_id.direction_out {
                    Direction::Up => Point { x: k, y: 0 },
                    Direction::Down => Point {
                        x: k,
                        y: room.recursive.len_y() - 1,
                    },
                    Direction::Left => Point { x: 0, y: k },
                    Direction::Right => Point {
                        x: room.recursive.len_x() - 1,
                        y: k,
                    },
                };
                Node {
                    point,
                    direction_in: traverse_id.direction_out,
                    is_done: false,
                }
            };

            (0..n)
                .filter_map(|k| {
                    let exit = make_exit(k);
                    let res = a_star::a_star(
                        exit,
                        |node| {
                            let node_room_id = room.recursive[&node.point];
                            let last_step: Option<(Node, u64)> = if heuristic(node) == 1 {
                                self.fewest_steps_work(
                                    cache,
                                    RoomTraverseId {
                                        room_id: node_room_id,
                                        direction_in: node.direction_in,
                                        direction_out: traverse_id.direction_in,
                                        recursive_depth: traverse_id.recursive_depth - 1,
                                    },
                                )
                                .map(|cost| {
                                    (
                                        Node {
                                            point: node.point,
                                            direction_in: node.direction_in,
                                            is_done: true,
                                        },
                                        cost.into(),
                                    )
                                })
                            } else {
                                None
                            };

                            let res: Vec<(Node, u64)> = Direction::all()
                                .into_iter()
                                .filter(|&dir| dir != node.direction_in)
                                .filter_map(|direction| {
                                    let point = node.point.move_in(direction)?;
                                    let _id = room.recursive.get(&point)?;
                                    Some((point, direction))
                                })
                                .filter_map(|(point, direction)| {
                                    self.fewest_steps_work(
                                        cache,
                                        RoomTraverseId {
                                            room_id: node_room_id,
                                            direction_in: node.direction_in,
                                            direction_out: direction,
                                            recursive_depth: traverse_id.recursive_depth - 1,
                                        },
                                    )
                                    .map(|cost| {
                                        (
                                            Node {
                                                point,
                                                direction_in: direction.invert(),
                                                is_done: false,
                                            },
                                            u64::from(cost) + 1, // one step to get into nex tile
                                        )
                                    })
                                })
                                .chain(last_step)
                                .collect::<Vec<_>>();
                            res
                        },
                        heuristic,
                        is_goal,
                    );

                    res.map(|(_, res)| res.try_into().expect("u64 should not be 0"))
                })
                .min()
        };

        cache.insert(traverse_id, result);

        result
    }
}

struct Room {
    recursive: Grid<usize>,
    mundane: Grid<bool>,
}

impl Room {
    pub fn get_entrance_mundane(&self, direction: Direction) -> Point<usize> {
        match direction {
            Direction::Up => Point {
                x: self.mundane.len_x() / 2,
                y: 0,
            },
            Direction::Down => Point {
                x: self.mundane.len_x() / 2,
                y: self.mundane.len_y() - 1,
            },
            Direction::Left => Point {
                x: 0,
                y: self.mundane.len_y() / 2,
            },
            Direction::Right => Point {
                x: self.mundane.len_x() - 1,
                y: self.mundane.len_y() / 2,
            },
        }
    }
}

impl FromStr for Workshop {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut room_names = Vec::new();
        let mut room_ids = HashMap::new();
        let mut get_room_id = |c: char| {
            let val = room_ids.entry(c).or_insert_with(|| {
                let i = room_names.len();
                room_names.push(c);
                i
            });
            *val
        };
        let mut rooms = BTreeMap::new();
        for s in s.split("\n\n\n") {
            let mut blocks = s.split("\n\n");
            let room = blocks
                .next()
                .context("no name")?
                .chars()
                .rev()
                .nth(2)
                .context("no name char")?;
            let room = get_room_id(room);

            let recursive = Grid::from_iter(
                blocks
                    .next()
                    .context("no recursive")?
                    .lines()
                    .map(|line| line.chars().map(&mut get_room_id).collect::<Vec<_>>()),
            );

            let mundane =
                Grid::try_from_iter(blocks.next().context("no mundane")?.lines().map(|line| {
                    line.chars().map(|c| match c {
                        '.' => Ok(false),
                        '#' => Ok(true),
                        other => Err(anyhow::anyhow!("invalid char {other}")),
                    })
                }))?;

            log::trace!(
                "mundane:\n{}",
                mundane.display_with_rule(|(_, &val)| { if val { '#' } else { '.' } })
            );

            // assumptions
            assert!(mundane.len_x() % 2 == 1);
            assert!(mundane.len_y() % 2 == 1);
            let mid = mundane.len_x() / 2;
            assert!(!mundane[&Point { x: mid, y: 0 }]);
            assert!(
                !mundane[&Point {
                    x: mid,
                    y: mundane.len_y() - 1
                }]
            );
            let mid = mundane.len_y() / 2;
            assert!(!mundane[&Point { x: 0, y: mid }]);
            assert!(
                !mundane[&Point {
                    x: mundane.len_x() - 1,
                    y: mid
                }]
            );

            rooms.insert(room, Room { recursive, mundane });
        }

        Ok(Self {
            room_names,
            room_ids,
            rooms: rooms.into_values().collect(),
        })
    }
}

#[test]
fn workshop_test() {
    let input = r##"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"##;
    let workshop: Workshop = input.parse().unwrap();
    let count = workshop.fewest_steps('T', 8);
    assert_eq!(NonZeroU64::try_from(19472200).unwrap(), count);
}
