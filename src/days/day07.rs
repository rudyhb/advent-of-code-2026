use std::collections::{HashMap, HashSet};

use anyhow::Context;
use num::{BigRational, One, ToPrimitive, Zero};

use crate::shared::{
    day::TDay,
    models::Point,
    utils::string_interner::{StringInterner, Symbol},
};

pub struct Day;

impl TDay for Day {
    fn run(&self, context: crate::shared::context::DayContext) -> anyhow::Result<()> {
        let mut instructions: Instructions = context.input().try_into().unwrap();
        let shovel = find_coordinates(&mut instructions, "SHOVEL");
        println!("part 1");
        println!("shovel is at {},{}", shovel.x, shovel.y);

        let x = solve_equations_for(&instructions, "X");
        println!("part 2");
        println!("X is at {},{}", x.x, x.y);

        Ok(())
    }
}

fn find_coordinates(instructions: &mut Instructions, name: &str) -> Point<i64> {
    let shovel = instructions
        .interner
        .get_symbol(name)
        .expect("name not in dataset");

    log::debug!("find coordinates for {name}");

    let mut positions: Vec<Option<Point<i64>>> = vec![None; instructions.map.len()];
    let mut unknown: HashSet<Symbol> = HashSet::new();

    let mut frontier = vec![shovel];

    while !frontier.is_empty() {
        let mut next = vec![];

        for key in frontier {
            for dependency in instructions.get_dependencies(key) {
                if unknown.insert(dependency) {
                    next.push(dependency);
                }
            }
        }

        frontier = next;
    }

    log::debug!("done frontier");

    while !unknown.is_empty() {
        log::trace!(
            "unknown: {:?}",
            unknown
                .iter()
                .map(|u| instructions.interner.resolve(*u))
                .collect::<Vec<_>>()
        );
        let mut found = vec![];
        for &key in unknown.iter() {
            if instructions
                .get_dependencies(key)
                .into_iter()
                .all(|dependency| positions[dependency.as_usize()].is_some())
            {
                let instruction = instructions.map[key.as_usize()].as_ref().unwrap();
                positions[key.as_usize()] = Some(instruction.resolve(&positions));
                found.push(key);
            }
        }
        if found.is_empty() {
            panic!("cannot resolve dependencies");
        }
        for found in found {
            unknown.remove(&found);
        }
    }

    instructions.map[shovel.as_usize()]
        .as_ref()
        .unwrap()
        .resolve(&positions)
}

type Number = BigRational;
type Equation = Vec<Number>;
type Matrix = Vec<Equation>;

fn number(n: i64) -> Number {
    Number::from_integer(n.into())
}

fn solve_equations_for(instructions: &Instructions, target: &str) -> Point<i64> {
    let target = instructions
        .interner
        .get_symbol(target)
        .expect("cannot find target name");
    let target = target.as_usize();

    let mut matrix = instructions.to_matrix();

    let n = instructions.interner.len();
    gauss_jordan(&mut matrix, n);

    let row = matrix
        .iter()
        .find(|row| {
            row[target].is_one()
                && row[..n]
                    .iter()
                    .enumerate()
                    .all(|(i, v)| i == target || v.is_zero())
        })
        .expect("no solution found");

    Point {
        x: row[n].to_i64().unwrap(),
        y: row[n + 1].to_i64().unwrap(),
    }
}

fn gauss_jordan(matrix: &mut Matrix, n: usize) {
    let mut pivot_row = 0;

    for col in 0..n {
        let Some(row) = (pivot_row..matrix.len()).find(|&r| !matrix[r][col].is_zero()) else {
            continue;
        };

        matrix.swap(pivot_row, row);

        let pivot = matrix[pivot_row][col].clone();
        for value in &mut matrix[pivot_row][col..] {
            *value /= &pivot;
        }

        let normalized = matrix[pivot_row].clone();

        for (r, row) in matrix.iter_mut().enumerate() {
            if r == pivot_row || row[col].is_zero() {
                continue;
            }

            let factor = row[col].clone();

            for j in col..row.len() {
                if !normalized[j].is_zero() {
                    row[j] -= &factor * &normalized[j];
                }
            }
        }

        pivot_row += 1;

        if pivot_row == matrix.len() {
            break;
        }
    }
}

#[derive(Default)]
struct Instructions<'a> {
    map: Vec<Option<Instruction>>,
    extra_instructions: HashMap<usize, Vec<Instruction>>,
    interner: StringInterner<'a>,
}

impl<'a> Instructions<'a> {
    fn iter(&self) -> impl Iterator<Item = (usize, &Instruction)> {
        self.map
            .iter()
            .enumerate()
            .flat_map(|(i, val)| val.as_ref().map(|val| (i, val)))
            .chain(
                self.extra_instructions
                    .iter()
                    .flat_map(|(&i, instructions)| instructions.iter().map(move |val| (i, val))),
            )
    }
    pub fn get_dependencies(&mut self, key: Symbol) -> Vec<Symbol> {
        let instruction = self.map[key.as_usize()].as_ref();

        match instruction {
            Some(instruction) => instruction.get_dependencies(),
            None => {
                // fix dependency

                let mut found = None;

                for (index, instruction) in self.iter() {
                    if let Instruction::Offset { amount, from } = instruction
                        && *from == key
                    {
                        log::debug!(
                            "rebuilding dependency for {} from {}",
                            self.interner.resolve(key),
                            self.interner.resolve(Symbol::from_raw(index))
                        );

                        found = Some(Instruction::Offset {
                            amount: Point {
                                x: -amount.x,
                                y: -amount.y,
                            },
                            from: Symbol::from_raw(index),
                        });
                    }
                }

                if found.is_none() {
                    for (_index, instruction) in self.iter() {
                        if let Instruction::Between(a, b) = instruction
                            && (*a == key || *b == key)
                        {
                            panic!(
                                "dependency for {} can be built from Between {} and {} and {} instruction but not implemented",
                                self.interner.resolve(key),
                                self.interner.resolve(*a),
                                self.interner.resolve(*b),
                                self.interner.resolve(Symbol::from_raw(_index)),
                            );
                        }
                    }
                }

                let found = found.expect("missing dependency");

                self.insert_instruction(key, found.clone());

                found.get_dependencies()
            }
        }
    }

    fn insert_instruction(&mut self, index: Symbol, value: Instruction) {
        let index = index.as_usize();
        if self.map.len() <= index {
            self.map.extend(vec![None; index + 1 - self.map.len()]);
        }
        if self.map[index].is_none() {
            self.map[index] = Some(value);
        } else {
            self.extra_instructions
                .entry(index)
                .or_default()
                .push(value);
        }
    }

    fn to_matrix(&self) -> Matrix {
        let n = self.interner.len();

        self.iter()
            .map(|(key, instruction)| instruction.to_equation(key, n))
            .collect()
    }
}

#[derive(Clone)]
enum Instruction {
    Position(Point<i64>),
    Offset { amount: Point<i64>, from: Symbol },
    Between(Symbol, Symbol),
}

impl Instruction {
    pub fn get_dependencies(&self) -> Vec<Symbol> {
        match self {
            Instruction::Position(_point) => vec![],
            Instruction::Offset { amount: _, from } => vec![*from],
            Instruction::Between(symbol, symbol1) => vec![*symbol, *symbol1],
        }
    }
    pub fn resolve(&self, positions: &[Option<Point<i64>>]) -> Point<i64> {
        self.try_resolve(positions).unwrap()
    }
    pub fn try_resolve(&self, positions: &[Option<Point<i64>>]) -> Option<Point<i64>> {
        match self {
            Instruction::Position(point) => Some(*point),
            Instruction::Offset { amount, from } => {
                let from = positions[from.as_usize()]?;
                Some(Point {
                    x: from.x + amount.x,
                    y: from.y + amount.y,
                })
            }
            Instruction::Between(symbol, symbol1) => {
                let symbol = positions[symbol.as_usize()]?;
                let symbol1 = positions[symbol1.as_usize()]?;
                let x = symbol.x + symbol1.x;
                let y = symbol.y + symbol1.y;
                if x % 2 != 0 || y % 2 != 0 {
                    panic!("between instruction doesn't use round numbers");
                }
                Some(Point { x: x / 2, y: y / 2 })
            }
        }
    }
    fn to_equation(&self, key: usize, n: usize) -> Equation {
        let mut row = vec![number(0); n + 2];

        match self {
            Instruction::Position(point) => {
                // [0 .. 1 .. x y]
                row[key] = number(1);
                row[n] = number(point.x);
                row[n + 1] = number(point.y);
            }
            Instruction::Offset { amount, from } => {
                // [0 .. 1 .. -1 .. x y]
                row[key] += number(1);
                row[from.as_usize()] -= number(1);

                row[n] = number(amount.x);
                row[n + 1] = number(amount.y);
            }
            Instruction::Between(a, b) => {
                // [0 .. 2 .. -1 .. 1 .. 0 0 ]
                row[key] += number(2);
                row[a.as_usize()] -= number(1);
                row[b.as_usize()] -= number(1);
            }
        }

        row
    }
}

impl<'a> TryFrom<&'a str> for Instructions<'a> {
    type Error = anyhow::Error;

    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        let mut result = Self::default();
        for line in value.lines() {
            let (key, val) = line
                .split_once(" is ")
                .with_context(|| format!("invalid line: {line}"))?;
            let key = result.interner.intern(key.trim());

            if let Some(val) = val.strip_prefix("at") {
                let (x, y) = val
                    .trim()
                    .split_once(',')
                    .with_context(|| format!("invalid at instruction: {line}"))?;
                result.insert_instruction(
                    key,
                    Instruction::Position(Point {
                        x: x.parse()?,
                        y: y.parse()?,
                    }),
                );
                continue;
            }

            if let Some(val) = val.strip_prefix("between") {
                let (a, b) = val
                    .trim()
                    .split_once(" and ")
                    .with_context(|| format!("invalid between instruction: {line}"))?;
                let a = result.interner.intern(a.trim());
                let b = result.interner.intern(b.trim());
                result.insert_instruction(key, Instruction::Between(a, b));
                continue;
            }

            let (left, right) = val
                .split_once(" from ")
                .with_context(|| format!("invalid from instruction: {line}"))?;
            let (x, y) = left
                .trim()
                .split_once(',')
                .with_context(|| format!("invalid from instruction: {line}"))?;

            let from = result.interner.intern(right.trim());
            result.insert_instruction(
                key,
                Instruction::Offset {
                    amount: Point {
                        x: x.parse()?,
                        y: y.parse()?,
                    },
                    from,
                },
            );
        }

        Ok(result)
    }
}

#[test]
fn test_find_shovel() {
    let input = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    let mut instructions: Instructions = input.try_into().unwrap();
    assert_eq!(
        Point { x: 10185, y: 13797 },
        find_coordinates(&mut instructions, "SHOVEL")
    );

    assert_eq!(
        Point { x: 10185, y: 13797 },
        solve_equations_for(&instructions, "SHOVEL")
    );
}
