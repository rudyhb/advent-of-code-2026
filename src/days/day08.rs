use std::str::FromStr;

use anyhow::Context;
use num::{BigUint, One, ToPrimitive};

use crate::shared::day::TDay;

pub struct Day;

impl TDay for Day {
    fn run(&self, context: crate::shared::context::DayContext) -> anyhow::Result<()> {
        println!("part 1");

        let mut input: Input = context.input().parse()?;
        let solution = solve(&input.seed, &input.start, input.len);
        let solution = String::from_utf8(solution)?;
        println!("password: {solution}");

        println!("part 2");

        input.start += "100000000000000".parse::<BigUint>()?;

        let solution = solve(&input.seed, &input.start, input.len);
        let solution = String::from_utf8(solution)?;
        println!("password: {solution}");

        Ok(())
    }
}

fn triangle_fun(n: &BigUint) -> BigUint {
    const TWO: BigUint = BigUint::new_const(2);
    n * (n + BigUint::one()) / TWO
}

fn solve(seed: &PassPasswordWord, start: &BigUint, len: usize) -> Vec<u8> {
    (0..len)
        .map(|i| byte_at(&seed.0, start + BigUint::from(i)))
        .collect()
}

fn byte_at(seed: &[u8], mut index: BigUint) -> u8 {
    let seed_len = BigUint::from(seed.len());
    log::debug!("getting byte at {index}");

    while index >= seed_len {
        // find step that contains start
        //
        // triangle_fun = sum from k=1 to n of k -> n * (n + 1) / 2
        // step s:
        // get [l + tri(s - 1) .. l + tri(s)] from inverse of [n - 1 .. 2 * n - 1]

        // n = s - 1
        // l + (n * (n + 1) / 2) = start
        // n = (sqrt(1 + 8 * (start - l)) - 1) / 2

        let step: BigUint =
            ((BigUint::from(8u32) * (&index - &seed_len) + 1u32).sqrt() - 1u32) / 2u32 + 1u32;

        let step_start = &seed_len + triangle_fun(&(&step - 1u32));

        let offset = &index - step_start;

        index = &step * 2u32 - 2u32 - offset;
    }

    log::debug!("got byte - mapped to {index}");
    seed[index.to_usize().unwrap()]
}

struct PassPasswordWord(Vec<u8>);

struct Input {
    seed: PassPasswordWord,
    start: BigUint,
    len: usize,
}

impl FromStr for Input {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut seed: Option<PassPasswordWord> = None;
        let mut start: Option<BigUint> = None;
        let mut len: Option<usize> = None;

        for line in s.lines() {
            if let Some(right) = line.strip_prefix("Seed:") {
                seed = Some(PassPasswordWord(right.trim().as_bytes().to_vec()));
            }
            if let Some(right) = line.strip_prefix("Password start:") {
                let val: BigUint = right.trim().parse()?;
                start = Some(val - BigUint::one());
            }
            if let Some(right) = line.strip_prefix("Password length:") {
                len = Some(right.trim().parse()?);
            }
        }

        Ok(Self {
            seed: seed.context("no seed found")?,
            start: start.context("no start found")?,
            len: len.context("no len found")?,
        })
    }
}

#[test]
fn test_word_pass() {
    let input = "\
Seed: abcde
Password start: 60
Password length: 8
";
    let answer = "dceacbed";

    let mut input: Input = input.parse().unwrap();

    assert_eq!(
        answer,
        std::str::from_utf8(&solve(&input.seed, &input.start, input.len)).unwrap()
    );

    input.start += "100000000000000".parse::<BigUint>().unwrap();
    let answer = "edebcaac";

    assert_eq!(
        answer,
        std::str::from_utf8(&solve(&input.seed, &input.start, input.len)).unwrap()
    );
}
