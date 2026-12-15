use crate::shared::day::TDay;

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;
pub mod day09;
pub mod day10;
pub mod day11;
pub mod day12;

pub fn days() -> Vec<Box<dyn TDay>> {
    vec![
        day01::Day.boxed(),
        day02::Day.boxed(),
        day03::Day.boxed(),
        day04::Day.boxed(),
        day05::Day.boxed(),
        day06::Day.boxed(),
        day07::Day.boxed(),
        day08::Day.boxed(),
        day09::Day.boxed(),
        day10::Day.boxed(),
        day11::Day.boxed(),
        day12::Day.boxed(),
        //
    ]
}
