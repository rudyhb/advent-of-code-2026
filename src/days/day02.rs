use std::{collections::HashMap, fmt::Debug};

use crate::shared::day::TDay;

pub struct Day;

impl TDay for Day {
    fn prepare(&self, context: &mut crate::shared::context::DayContext) {
        context.set_input_debug(["rybryb", "obbvb"].into_iter());
    }

    fn run(&self, context: crate::shared::context::DayContext) -> anyhow::Result<()> {
        let waypoints: Vec<Waypoint> = context
            .input()
            .trim()
            .chars()
            .map(Waypoint::try_from)
            .collect::<Result<_, _>>()?;

        println!("part 1");
        log::debug!("instructions: {waypoints:?}");
        let distance = get_distance(&waypoints);

        println!("distance traveled: {distance}");

        println!("part 2");
        let waypoints = optimize_arrangement(&waypoints);
        log::debug!("instructions: {waypoints:?}");
        let distance = get_distance(&waypoints);

        println!("distance traveled: {distance}");
        Ok(())
    }
}

fn get_distance(waypoints: &[Waypoint]) -> u64 {
    let mut position = Position(Waypoint::Red);
    let mut distance = 0u64;
    for waypoint in waypoints.iter().copied() {
        distance += position.move_to(waypoint) as u64;
    }
    distance
}

fn optimize_arrangement(waypoints: &[Waypoint]) -> Vec<Waypoint> {
    let mut result = Vec::with_capacity(waypoints.len());

    let mut counts: HashMap<Waypoint, usize> = HashMap::new();
    for &waypoint in waypoints {
        *counts.entry(waypoint).or_default() += 1;
    }

    for color in Waypoint::optimized_iter() {
        let part = vec![color; counts.get(&color).copied().unwrap_or_default()];
        result.extend(part);
    }

    result
}

#[derive(Clone, Copy)]
struct Position(Waypoint);

impl Position {
    fn move_to(&mut self, waypoint: Waypoint) -> u8 {
        let current = self.0 as u8;
        let next = waypoint as u8;
        self.0 = waypoint;

        if current < next {
            next - current
        } else {
            (Waypoint::MOD - current) + next
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Debug for Waypoint {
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

impl Waypoint {
    const MOD: u8 = 6;

    fn optimized_iter() -> impl Iterator<Item = Self> {
        use Waypoint::*;
        [Red, Violet, Blue, Green, Yellow, Orange].into_iter()
    }
}

impl TryFrom<char> for Waypoint {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        let res = match value {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            c => return Err(anyhow::anyhow!("invalid waypoint '{c}'")),
        };
        Ok(res)
    }
}
