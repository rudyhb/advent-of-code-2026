use std::{fmt::Debug, str::FromStr};

use crate::shared::day::TDay;

pub struct Day;

impl TDay for Day {
    fn run(&self, context: crate::shared::context::DayContext) -> anyhow::Result<()> {
        let barcodes: Vec<Barcode> = context
            .input()
            .lines()
            .map(|line| line.parse())
            .collect::<Result<_, _>>()?;

        println!("part 1");
        let instructions: Vec<_> = barcodes
            .iter()
            .map(|barcode| barcode.get_shortest_code().0.len())
            .collect();
        log::debug!("instructions: {instructions:?}");
        let sum: usize = instructions.iter().sum();
        println!("total instructions: {sum}");

        println!("part 2");
        let barcode: Barcode =
            Barcode(barcodes.into_iter().flat_map(|barcode| barcode.0).collect());
        let shortest = barcode.get_shortest_code().0.len();
        println!("total instructions: {shortest}");

        Ok(())
    }
}

#[derive(Clone)]
struct Barcode(Vec<Option<Color>>);

impl Barcode {
    pub fn get_shortest_code(&self) -> Self {
        'outer: for code_len in 1..self.0.len() {
            let mut result = self.truncated(code_len);

            for chunk in self.0.chunks(code_len).skip(1) {
                for (&target, guess) in chunk.iter().zip(result.0.iter_mut()) {
                    let Some(target) = target else {
                        continue;
                    };
                    if *guess.get_or_insert(target) != target {
                        continue 'outer;
                    }
                }
            }

            return result;
        }

        self.clone()
    }
    fn truncated(&self, len: usize) -> Self {
        Self(self.0[..len].to_vec())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl FromStr for Barcode {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse_color(value: char) -> anyhow::Result<Option<Color>> {
            use Color::*;
            let c = match value {
                'r' => Some(Red),
                'o' => Some(Orange),
                'y' => Some(Yellow),
                'g' => Some(Green),
                'b' => Some(Blue),
                'v' => Some(Violet),
                '?' => None,
                other => return Err(anyhow::anyhow!("invalid color {other}")),
            };
            Ok(c)
        }
        let colors: Vec<_> = s.chars().map(parse_color).collect::<Result<_, _>>()?;
        Ok(Self(colors))
    }
}

#[test]
fn barcodes() {
    crate::shared::testing::init_logger();

    let input = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    let barcodes: Vec<Barcode> = input
        .lines()
        .map(|line| line.parse())
        .collect::<Result<_, _>>()
        .expect("parsing error");
    let answers = vec![3usize, 2, 5, 4, 1, 1];

    for (barcode, answer) in barcodes.into_iter().zip(answers) {
        let shortest = barcode.get_shortest_code();
        println!("{barcode:?}, shortest: {shortest:?}");
        assert_eq!(answer, shortest.0.len());
    }
}

#[test]
fn single_barcode() {
    crate::shared::testing::init_logger();

    let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";

    let barcode: Barcode = input.parse().unwrap();

    let shortest = barcode.get_shortest_code();
    println!("{barcode:?}, shortest: {shortest:?}");
    assert_eq!(16, shortest.0.len());
}

impl Debug for Barcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for color in self.0.iter() {
            match color {
                Some(c) => write!(f, "{c:?}")?,
                None => write!(f, "?")?,
            }
        }
        Ok(())
    }
}
impl Debug for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Red => write!(f, "r"),
            Self::Orange => write!(f, "o"),
            Self::Yellow => write!(f, "y"),
            Self::Green => write!(f, "g"),
            Self::Blue => write!(f, "b"),
            Self::Violet => write!(f, "v"),
        }
    }
}
