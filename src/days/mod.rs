use crate::shared::day::TDay;

pub mod day01;

pub fn days() -> Vec<Box<dyn TDay>> {
    vec![day01::Day.boxed()]
}
