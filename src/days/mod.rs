use crate::shared::day::TDay;

pub mod day01;
pub mod day02;

pub fn days() -> Vec<Box<dyn TDay>> {
    vec![
        day01::Day.boxed(),
        day02::Day.boxed(),
        //
    ]
}
