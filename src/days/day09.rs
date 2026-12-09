use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
    rc::Rc,
    str::FromStr,
};

use itertools::Itertools;

use crate::shared::{
    day::TDay,
    models::{
        Direction, DirectionFlag, Point,
        grid::{Grid, GridLike},
    },
};

pub struct Day;

impl TDay for Day {
    fn prepare(&self, context: &mut crate::shared::context::DayContext) {
        context.set_input_debug(["\
...#..
......
F...F.
L..7..
......
...#..
"]);
    }
    fn run(&self, context: crate::shared::context::DayContext) -> anyhow::Result<()> {
        println!("part 1");

        let mut board: Board = context.input().parse()?;
        log::debug!("input:{}", board.grid);
        board.fill_fixed()?;
        board.commit_changes();
        log::debug!("filled fixed:{}", board.grid);
        let print_time = board.calculate_print_time();
        println!("print time: {print_time}");

        println!("part 2");

        board.fill_closed_loop()?;
        log::debug!("filled closed loop:{}", board.grid);
        let print_time = board.calculate_print_time();
        println!("print time: {print_time}");

        Ok(())
    }
}

#[derive(Clone)]
struct Board {
    grid: Rc<Grid<Tile>>,
    changes: HashMap<Point<usize>, Tile>,
}

impl Board {
    fn get(&self, point: &Point<usize>) -> Tile {
        self.changes
            .get(point)
            .copied()
            .unwrap_or_else(|| self.grid[point])
    }
    fn set(&mut self, point: Point<usize>, val: Tile) {
        self.changes.insert(point, val);
    }
    fn iter(&self) -> impl Iterator<Item = (Point<usize>, &Tile)> {
        self.changes.iter().map(|(point, val)| (*point, val)).chain(
            self.grid
                .iter()
                .filter(|(point, _)| !self.changes.contains_key(point)),
        )
    }
    fn commit_changes(&mut self) {
        let grid = Rc::make_mut(&mut self.grid);
        for (point, val) in std::mem::take(&mut self.changes) {
            grid[&point] = val;
        }
    }
    pub fn fill_fixed(&mut self) -> anyhow::Result<()> {
        const MAX_ITER: usize = 10_000;
        for _ in 0..MAX_ITER {
            let mut changed = 0usize;
            log::debug!("{}", self.grid);

            for point in self.grid.iter_points() {
                if !matches!(self.get(&point), Tile::Damaged) {
                    continue;
                }

                let mut directions_possible = self.get_possible_directions_from(&point);

                match directions_possible.iter().filter(|n| n.forced).count() {
                    0..=1 => {}
                    3.. => return Err(anyhow::anyhow!("too many forced possible directions")),
                    2 => {
                        directions_possible.retain(|d| d.forced);
                    }
                }

                match directions_possible.len() {
                    0..=1 => return Err(anyhow::anyhow!("not enough possible directions")),
                    2 => {
                        let directions: Vec<_> = directions_possible
                            .into_iter()
                            .map(|d| d.direction)
                            .collect();
                        let tile = Tile::Connection(Trace::from_connections(directions));

                        self.set(point, tile);
                        changed += 1;
                    }
                    _ => {}
                }
            }

            log::debug!("{changed} changes");
            if changed == 0 {
                return Ok(());
            }
        }
        panic!("max iter exceeded");
    }
    fn get_damaged_neighbors(&self, point: &Point<usize>) -> impl Iterator<Item = Point<usize>> {
        self.grid
            .neighbors(point, DirectionFlag::FOUR_DIRECTIONS)
            .into_iter()
            .filter(|n| matches!(self.get(n), Tile::Damaged))
    }
    fn fill_fixed_options_growing_from(&mut self, seed: Point<usize>) -> anyhow::Result<()> {
        let mut affected: HashSet<_> = self.get_damaged_neighbors(&seed).collect();

        const MAX_ITER: usize = 10_000;
        for _ in 0..MAX_ITER {
            let mut changed = 0usize;
            log::debug!("{}", self.grid);

            for point in std::mem::take(&mut affected) {
                let mut directions_possible = self.get_possible_directions_from(&point);

                match directions_possible.iter().filter(|n| n.forced).count() {
                    0..=1 => {}
                    3.. => return Err(anyhow::anyhow!("too many forced possible directions")),
                    2 => {
                        directions_possible.retain(|d| d.forced);
                    }
                }

                match directions_possible.len() {
                    0..=1 => return Err(anyhow::anyhow!("not enough possible directions")),
                    2 => {
                        let directions: Vec<_> = directions_possible
                            .into_iter()
                            .map(|d| d.direction)
                            .collect();
                        let tile = Tile::Connection(Trace::from_connections(directions));

                        self.set(point, tile);
                        changed += 1;
                        affected.extend(self.get_damaged_neighbors(&point));
                    }
                    _ => {}
                }
            }

            log::debug!("{changed} changes");
            if changed == 0 || affected.is_empty() {
                return Ok(());
            }
        }
        panic!("max iter exceeded");
    }
    fn get_possible_directions_from(&self, point: &Point<usize>) -> Vec<PossibleDirection> {
        self.grid
            .neighbors(point, DirectionFlag::FOUR_DIRECTIONS)
            .into_iter()
            .filter_map(|neighbor| {
                let direction = Direction::from_vec(point, &neighbor).expect("calculate direction");
                match self.get(&neighbor) {
                    Tile::Obstruction => None,
                    Tile::Damaged => Some(PossibleDirection {
                        direction,
                        forced: false,
                    }),
                    Tile::Connection(trace) => {
                        if trace.connected_on_sides().contains(&direction.invert()) {
                            Some(PossibleDirection {
                                direction,
                                forced: true,
                            })
                        } else {
                            None
                        }
                    }
                }
            })
            .collect()
    }
    pub fn fill_closed_loop(&mut self) -> anyhow::Result<()> {
        log::debug!("{}", self.grid);

        // get guess with lowest degrees of freedom
        let Some((point, guesses)) = self
            .grid
            .iter_points()
            .filter(|p| matches!(self.get(p), Tile::Damaged))
            .map(|point| {
                let directions_possible = self.get_possible_directions_from(&point);

                let forced_directions: Vec<_> = directions_possible
                    .iter()
                    .filter_map(|n| if n.forced { Some(n.direction) } else { None })
                    .collect();
                assert!(
                    forced_directions.len() < 2,
                    "we shouldn't have this many forced directions here"
                );

                let guesses: Vec<_> = if let Some(forced) = forced_directions.into_iter().next() {
                    directions_possible
                        .iter()
                        .filter_map(|d| {
                            if d.direction != forced {
                                Some(Tile::Connection(Trace::from_connections([
                                    forced,
                                    d.direction,
                                ])))
                            } else {
                                None
                            }
                        })
                        .collect()
                } else {
                    directions_possible
                        .iter()
                        .map(|d| d.direction)
                        .array_combinations()
                        .map(|dir: [Direction; 2]| Tile::Connection(Trace::from_connections(dir)))
                        .collect()
                };

                (point, guesses)
            })
            .min_by_key(|(_, guesses)| guesses.len())
        else {
            // done!
            self.commit_changes();
            return Ok(());
        };

        for guess in guesses {
            let mut this = self.clone();
            this.set(point, guess);

            if this.fill_fixed_options_growing_from(point).is_ok()
                && this.all_points_still_reachable()
                && this.fill_closed_loop().is_ok()
            {
                *self = this;
                return Ok(());
            }
        }

        Err(anyhow::anyhow!("no solution found for tile"))
    }
    fn all_points_still_reachable(&self) -> bool {
        let mut points = self
            .iter()
            .filter(|(_, tile)| !matches!(tile, Tile::Obstruction));

        let Some((start, _)) = points.next() else {
            return false;
        };

        let total = 1 + points.count();

        let mut visited = HashSet::from([start]);
        let mut frontier = vec![start];

        while let Some(point) = frontier.pop() {
            let directions = match self.get(&point) {
                Tile::Obstruction => unreachable!(),

                Tile::Damaged => self
                    .get_possible_directions_from(&point)
                    .into_iter()
                    .map(|d| d.direction)
                    .collect::<Vec<_>>(),

                Tile::Connection(trace) => trace.connected_on_sides().to_vec(),
            };

            for direction in directions {
                let neighbor = point.move_in(direction).unwrap();

                if visited.insert(neighbor) {
                    frontier.push(neighbor);
                }
            }
        }

        visited.len() == total
    }
    pub fn calculate_print_time(&self) -> u64 {
        self.iter()
            .filter_map(|(point, tile)| match tile {
                Tile::Connection(trace) => Some((point, trace.print_time())),
                _ => None,
            })
            .map(|(point, base)| {
                let factor = 1 + point.y as u64 + 1000 * point.x as u64;
                factor * base
            })
            .sum()
    }
}

struct PossibleDirection {
    direction: Direction,
    forced: bool,
}

#[derive(Clone, Copy)]
enum Tile {
    Obstruction,
    Damaged,
    Connection(Trace),
}

#[derive(Clone, Copy)]
enum Trace {
    Horizontal,
    Vertical,
    F,
    T7,
    L,
    J,
}

impl Trace {
    pub fn connected_on_sides(&self) -> [Direction; 2] {
        use Direction::*;
        match self {
            Trace::Horizontal => [Left, Right],
            Trace::Vertical => [Up, Down],
            Trace::F => [Right, Down],
            Trace::T7 => [Left, Down],
            Trace::L => [Up, Right],
            Trace::J => [Up, Left],
        }
    }
    pub fn from_connections(directions: impl AsRef<[Direction]>) -> Self {
        use Trace::*;
        let directions = directions.as_ref();

        [Horizontal, Vertical, F, T7, L, J]
            .into_iter()
            .find(|trace| {
                let [a, b] = trace.connected_on_sides();
                directions == [a, b] || directions == [b, a]
            })
            .unwrap_or_else(|| panic!("invalid directions {directions:?}"))
    }
    pub fn print_time(&self) -> u64 {
        match self {
            Trace::Horizontal => 3,
            Trace::Vertical => 2,
            Trace::F => 5,
            Trace::T7 => 7,
            Trace::L => 11,
            Trace::J => 13,
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Tile::Obstruction => "#",
                Tile::Damaged => ".",
                Tile::Connection(trace) => match trace {
                    Trace::Horizontal => "-",
                    Trace::Vertical => "|",
                    Trace::F => "F",
                    Trace::T7 => "7",
                    Trace::L => "L",
                    Trace::J => "J",
                },
            }
        )
    }
}

impl FromStr for Board {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use Tile::*;
        use Trace::*;
        let grid = Grid::try_from_iter(s.lines().map(|line| {
            line.chars().map(|c| {
                let tile = match c {
                    '#' => Obstruction,
                    '.' => Damaged,
                    '|' => Connection(Vertical),
                    '-' => Connection(Horizontal),
                    'F' => Connection(F),
                    '7' => Connection(T7),
                    'L' => Connection(L),
                    'J' => Connection(J),
                    other => return Err(anyhow::anyhow!("invalid character '{other}'")),
                };
                Ok(tile)
            })
        }))?;
        Ok(Self {
            grid: Rc::new(grid),
            changes: Default::default(),
        })
    }
}

#[test]
fn ice_cream_board() {
    use itertools::izip;

    let inputs = [
        "\
...#..
......
F...F.
L..7..
......
...#..",
        "\
F-7
|#|
L-J",
        "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
    ];

    let outputs_values = [290521, 50104, 1853455];

    let outputs_display = [
        "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ",
        "\
F-7
|#|
L-J",
        "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J",
    ];

    let outputs_values_2 = [662985, 50104, 2663193];

    let outputs_display_2 = [
        "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ",
        "\
F-7
|#|
L-J",
        "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J",
    ];

    for (input, output_value, output_display, output_value_2, output_display_2) in izip!(
        inputs,
        outputs_values,
        outputs_display,
        outputs_values_2,
        outputs_display_2
    ) {
        let mut board: Board = input.parse().unwrap();
        println!("checking input formatted the same");
        assert_eq!(input, format!("{}", board.grid).trim());

        board.fill_fixed().unwrap();
        board.commit_changes();
        println!("checking output formatted the same");
        println!("{}", output_display);
        println!("{}", board.grid);
        assert_eq!(output_display, format!("{}", board.grid).trim());
        assert_eq!(output_value, board.calculate_print_time());

        board.fill_closed_loop().unwrap();
        println!("checking output 2 formatted the same");
        println!("{}", output_display_2);
        println!("{}", board.grid);
        assert_eq!(output_display_2, format!("{}", board.grid).trim());
        assert_eq!(output_value_2, board.calculate_print_time());
    }
}
