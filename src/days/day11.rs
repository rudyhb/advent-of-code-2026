use std::{collections::VecDeque, fmt::Display, ops::RangeInclusive, str::FromStr};

use anyhow::Context;
use arrayvec::ArrayVec;

use crate::shared::day::TDay;

pub struct Day;

impl TDay for Day {
    fn run(&self, context: crate::shared::context::DayContext) -> anyhow::Result<()> {
        let software = Software::new(
            context
                .input()
                .lines()
                .map(|l| l.parse())
                .collect::<Result<_, _>>()?,
        );

        println!("part 1");
        let id = software.get_end_id(2026);
        println!("location id: {id}");

        println!("part 2");
        let count = software.count_location_ids(2026);
        println!("count: {count}");

        Ok(())
    }
}

struct Software {
    instructions: Vec<Instruction>,
}

impl Software {
    pub fn new(instructions: Vec<Instruction>) -> Self {
        Self { instructions }
    }
    pub fn get_end_id(&self, input: i64) -> i64 {
        let mut acc = input;
        log::debug!("get_end_id {acc}");
        for instruction in &self.instructions {
            acc = instruction.instruct(acc);
        }
        acc
    }
    pub fn count_location_ids(&self, target: i64) -> u64 {
        let mut acc = VecDeque::from_iter([CountedRange::all_space()]);
        for instruction in &self.instructions {
            acc = instruction.instruct_range(acc);
        }
        acc.into_iter()
            .filter(|acc| acc.range.contains(&target))
            .map(|acc| acc.count)
            .sum()
    }
}

struct CountedRange {
    range: RangeInclusive<i64>,
    count: u64,
}

impl CountedRange {
    pub fn all_space() -> Self {
        Self {
            range: i64::MIN..=i64::MAX,
            count: 1,
        }
    }
    pub fn offset(&mut self, amount: i64) {
        self.range =
            self.range.start().saturating_add(amount)..=self.range.end().saturating_add(amount);
    }
    pub fn scale(&mut self, amount: i64) {
        let a = self.range.start().saturating_mul(amount);
        let b = self.range.end().saturating_mul(amount);
        self.range = a.min(b)..=a.max(b);
    }
    pub fn split_off_greater_or_equal(&mut self, value: i64) -> Option<Self> {
        if !self.range.contains(&value) {
            return None;
        }
        assert!(*self.range.start() != value);

        let other = Self {
            range: value..=*self.range.end(),
            count: self.count,
        };
        self.range = *self.range.start()..=value - 1;

        Some(other)
    }
    pub fn can_merge(&self, right: &Self) -> bool {
        self.range.contains(right.range.start()) || right.range.contains(self.range.start())
    }
    pub fn merge(mut self, mut right: Self) -> ArrayVec<Self, 3> {
        if right.range.start() < self.range.start() {
            std::mem::swap(&mut self, &mut right);
        }

        assert!(self.range.contains(right.range.start()));

        let mut result = ArrayVec::new();

        if right.range.start() > self.range.start() {
            result.push(Self {
                range: *self.range.start()..=right.range.start() - 1,
                count: self.count,
            });
        }

        result.push(Self {
            range: *right.range.start()..=*self.range.end().min(right.range.end()),
            count: self.count + right.count,
        });

        match self.range.end().cmp(right.range.end()) {
            std::cmp::Ordering::Less => {
                result.push(Self {
                    range: self.range.end() + 1..=*right.range.end(),
                    count: right.count,
                });
            }
            std::cmp::Ordering::Equal => {}
            std::cmp::Ordering::Greater => {
                result.push(Self {
                    range: right.range.end() + 1..=*self.range.end(),
                    count: self.count,
                });
            }
        }

        result
    }
}

#[derive(Clone, Copy)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl Instruction {
    pub fn instruct(&self, acc: i64) -> i64 {
        if let Some(condition) = self.condition
            && !condition.conditions(acc)
        {
            log::debug!("(skip) {acc} < {self}");
            return acc;
        }

        let val = match self.operation {
            Operation::AccPlusX(x) => acc + x,
            Operation::XMinusAcc(x) => x - acc,
        };
        log::debug!("{val} < {self}");
        val
    }
    pub fn instruct_range(&self, mut acc: VecDeque<CountedRange>) -> VecDeque<CountedRange> {
        if self.condition.is_none() {
            self.operation_work_range(&mut acc);
            return acc;
        }

        let (split_value_right, work_index) = match self.condition.unwrap() {
            Condition::AccLessThan(x) => (x, 0),
            Condition::AccGreaterThan(x) => (x + 1, 1),
        };

        let split_index = acc
            .iter()
            .position(|a| *a.range.start() >= split_value_right)
            .unwrap_or(acc.len());

        let mut right = acc.split_off(split_index);

        if let Some(last) = acc.back_mut()
            && let Some(split_off) = last.split_off_greater_or_equal(split_value_right)
        {
            right.push_front(split_off);
        }

        let mut blocks = [acc, right];

        self.operation_work_range(&mut blocks[work_index]);

        if blocks[0].is_empty() {
            return blocks.into_iter().nth(1).unwrap();
        }
        if blocks[1].is_empty() {
            return blocks.into_iter().next().unwrap();
        }

        let mut result: VecDeque<CountedRange> =
            VecDeque::with_capacity(blocks[0].len() + blocks[1].len());

        while !blocks[0].is_empty() || !blocks[1].is_empty() {
            let next = if let std::cmp::Ordering::Less = blocks
                .first()
                .and_then(|b| b.iter().next())
                .map(|a| *a.range.start())
                .unwrap_or(i64::MAX)
                .cmp(
                    &blocks
                        .get(1)
                        .and_then(|b| b.iter().next())
                        .map(|a| *a.range.start())
                        .unwrap_or(i64::MAX),
                ) {
                blocks[0].pop_front().unwrap()
            } else {
                blocks[1].pop_front().unwrap()
            };

            if result
                .iter()
                .last()
                .filter(|last| last.can_merge(&next))
                .is_some()
            {
                let last = result.pop_back().unwrap();
                result.extend(last.merge(next));
            } else {
                result.push_back(next);
            }
        }

        result
    }
    fn operation_work_range(&self, acc: &mut VecDeque<CountedRange>) {
        match self.operation {
            Operation::AccPlusX(x) => {
                acc.iter_mut().for_each(|acc| {
                    acc.offset(x);
                });
            }
            Operation::XMinusAcc(x) => {
                acc.iter_mut().for_each(|acc| {
                    acc.scale(-1);
                    acc.offset(x);
                });
                acc.make_contiguous().reverse();
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Operation {
    AccPlusX(i64),
    XMinusAcc(i64),
}

#[derive(Clone, Copy)]
enum Condition {
    AccLessThan(i64),
    AccGreaterThan(i64),
}

impl Condition {
    pub fn conditions(&self, acc: i64) -> bool {
        match self {
            Condition::AccLessThan(y) => acc < *y,
            Condition::AccGreaterThan(y) => acc > *y,
        }
    }
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "acc = {} {}",
            self.operation,
            self.condition.map(|c| c.to_string()).unwrap_or_default()
        )
    }
}

impl Display for Operation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Operation::AccPlusX(val) => write!(f, "acc + {val}"),
            Operation::XMinusAcc(val) => write!(f, "{val} - acc"),
        }
    }
}

impl Display for Condition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (sign, val) = match self {
            Condition::AccLessThan(val) => ("<", val),
            Condition::AccGreaterThan(val) => (">", val),
        };
        write!(f, "if acc {sign} {val}")
    }
}

impl FromStr for Instruction {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.strip_prefix("acc = ").context("invalid prefix")?;

        let (operation, s) = if let Some(s) = s.strip_prefix("acc + ") {
            let (val, s) = s.split_once(" ").unwrap_or((s, ""));
            (Operation::AccPlusX(val.parse()?), s.trim())
        } else {
            let (val, s) = s.split_once(" ").context("invalid - acc")?;
            (
                Operation::XMinusAcc(val.parse()?),
                s.strip_prefix("- acc")
                    .context("invalid post - acc")?
                    .trim(),
            )
        };

        let condition = s
            .strip_prefix("if acc ")
            .map(|condition| {
                let mut parts = condition.split_whitespace();
                let c = match parts.next() {
                    Some("<") => Condition::AccLessThan(
                        parts
                            .next()
                            .and_then(|v| v.parse().ok())
                            .context("invalid <")?,
                    ),
                    Some(">") => Condition::AccGreaterThan(
                        parts
                            .next()
                            .and_then(|v| v.parse().ok())
                            .context("invalid >")?,
                    ),
                    other => return Err(anyhow::anyhow!("invalid condition {other:?}")),
                };
                if let Some(s) = parts.next() {
                    Err(anyhow::anyhow!("invalid suffix: {s}"))
                } else {
                    Ok(c)
                }
            })
            .transpose()?;

        if condition.is_none() && !s.is_empty() {
            return Err(anyhow::anyhow!("invalid suffix: {s}"));
        }

        Ok(Self {
            operation,
            condition,
        })
    }
}

#[test]
fn warehouse() {
    let input = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
    let software = Software::new(
        input
            .lines()
            .map(|l| l.parse())
            .collect::<Result<_, _>>()
            .unwrap(),
    );

    let id = software.get_end_id(2026);

    assert_eq!(3545, id);

    let count = software.count_location_ids(2026);

    assert_eq!(40, count);
}
