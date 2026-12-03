use crate::shared::{
    day::TDay,
    models::{
        Point,
        grid::{GridB, GridLike},
    },
};

pub struct Day;

impl TDay for Day {
    fn prepare(&self, context: &mut crate::shared::context::DayContext) {
        context.set_input_debug(
            [
                "\
#...#
.....
.....
.....
#...#",
                "\
.#...
....#
.....
#....
...#.",
                "\
..#..
.....
#...#
.....
..#..",
                "\
....#..
.......
#......
.......
......#
.......
..#....",
                "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
                "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
                "\
#.###
.##.#
##.##
.#.#.
.##.#",
                "\
#######
#######
#######
#######
#######
#######
#######",
            ]
            .into_iter(),
        );
    }

    fn run(&self, context: crate::shared::context::DayContext) -> anyhow::Result<()> {
        let field = Field::new(context.input());

        println!("part 1");
        let count = field.count_squares();
        println!("count: {count}");

        println!("part 2");

        #[cfg(debug_assertions)]
        {
            for s in context.debug_inputs() {
                let field = Field::new(s);
                let count = field.count_squares_rotated();
                println!("{s}");
                println!("count: {count}");
            }
        }

        let count = field.count_squares_rotated();
        println!("count: {count}");

        Ok(())
    }
}

struct Field<'a>(GridB<'a>);

impl<'a> Field<'a> {
    pub fn new(s: &'a str) -> Self {
        Self(GridB::new(s))
    }
    pub fn count_squares(&self) -> u32 {
        let mut count = 0u32;

        for top_left in self
            .0
            .iter()
            .filter_map(|(coord, &val)| if val == b'#' { Some(coord) } else { None })
        {
            let x1 = top_left.x;
            let y1 = top_left.y;
            for x2 in top_left.x + 1..self.0.len_x() {
                let y2 = (x2 - x1) + y1;
                if [(x2, y1), (x1, y2), (x2, y2)]
                    .into_iter()
                    .all(|(x, y)| self.0.get(&Point { x, y }) == Some(&b'#'))
                {
                    count += 1;
                }
            }
        }
        count
    }
    pub fn count_squares_rotated(&self) -> u32 {
        let mut count = 0u32;

        for top_left in self
            .0
            .iter()
            .filter_map(|(coord, &val)| if val == b'#' { Some(coord) } else { None })
        {
            for length in 1..self.0.len_x() {
                for rotation in 0..=length.saturating_sub(1) {
                    let top_right = Point {
                        x: top_left.x + length - rotation,
                        y: top_left.y + rotation,
                    };
                    if let Some(x) = top_right.x.checked_sub(rotation) {
                        let bottom_right = Point {
                            x,
                            y: top_right.y + length - rotation,
                        };
                        if let Some(x) = (bottom_right.x + rotation).checked_sub(length) {
                            let bottom_left = Point {
                                x,
                                y: bottom_right.y - rotation,
                            };
                            if [top_right, bottom_right, bottom_left]
                                .iter()
                                .all(|p| self.0.get(p) == Some(&b'#'))
                            {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
        count
    }
}
