use std::{collections::HashSet, str::FromStr};

use crate::shared::day::TDay;

pub struct Day;

impl TDay for Day {
    fn prepare(&self, context: &mut crate::shared::context::DayContext) {
        context.set_input_debug(["[9] [*9] [/2] [1->9] [oct] [bksp]"]);
    }

    fn run(&self, context: crate::shared::context::DayContext) -> anyhow::Result<()> {
        let buttons: Vec<Button> = context
            .input()
            .split_whitespace()
            .map(|b| b.parse())
            .collect::<Result<_, _>>()?;

        println!("part 1");

        let sum = part_1(&buttons);
        println!("sum: {sum}");

        println!("part 2");

        let sum = part_2(&buttons);
        println!("sum: {sum}");

        Ok(())
    }
}

fn part_1(buttons: &[Button]) -> u64 {
    let mut obtained = HashSet::from([0u64]);

    let mut visited = HashSet::new();
    let mut already_visited = |screen: &Screen, step: usize| -> bool {
        obtained.insert(screen.0);
        !visited.insert((step, screen.0))
    };

    let screen = Screen(0);

    for &first in buttons {
        let screen = screen.press(first);
        if already_visited(&screen, 1) {
            continue;
        }
        for &second in buttons {
            let screen = screen.press(second);
            if already_visited(&screen, 2) {
                continue;
            }
            for &third in buttons {
                let screen = screen.press(third);
                already_visited(&screen, 3);
            }
        }
    }

    obtained.into_iter().sum()
}

fn part_2(buttons: &[Button]) -> u64 {
    let mut sum = 0;
    let mut visited = [false; 10_000];
    let mut stack = vec![Screen(0)];

    while let Some(value) = stack.pop() {
        for &btn in buttons {
            let next = value.press(btn);
            if next.0 <= 9999 && !visited[next.0 as usize] {
                visited[next.0 as usize] = true;
                sum += next.0;
                stack.push(next);
            }
        }
    }

    sum
}

#[derive(Eq, PartialEq, Hash, Copy, Clone)]
struct Screen(u64);

impl Screen {
    pub fn press(&self, btn: Button) -> Self {
        let prev = self.0;
        let next = match btn {
            Button::Append(val) => prev * 10 + val as u64,
            Button::Multiply(val) => prev * (val as u64),
            Button::Divide(val) => prev / (val as u64),
            Button::Replace(from, to) => Self::replace_digits(prev, from, to),
            Button::Octal => Self::oct_as_dec(prev),
            Button::Backspace => prev / 10,
        };
        Self(next)
    }
    fn oct_as_dec(mut val: u64) -> u64 {
        let mut result = 0;
        let mut place = 1;

        while val > 0 {
            result += (val % 8) * place;
            place *= 10;
            val /= 8;
        }

        result
    }
    fn replace_digits(mut val: u64, from: u8, to: u8) -> u64 {
        if val == 0 && from == 0 {
            return to as u64;
        }

        let mut result = 0;
        let mut place = 1;

        while val > 0 {
            let digit = val % 10;
            let digit = if digit as u8 == from {
                to as u64
            } else {
                digit
            };

            result += digit * place;
            place *= 10;

            val /= 10;
        }

        result
    }
}

#[derive(Clone, Copy)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim_matches(['[', ']']);

        if let Some(s) = s.strip_prefix('*') {
            return Ok(Self::Multiply(s.parse()?));
        }
        if let Some(s) = s.strip_prefix('/') {
            return Ok(Self::Divide(s.parse()?));
        }
        match s {
            "oct" => return Ok(Self::Octal),
            "bksp" => return Ok(Self::Backspace),
            _ => {}
        }

        if let Some((a, b)) = s.split_once("->") {
            return Ok(Self::Replace(a.parse()?, b.parse()?));
        }

        Ok(Self::Append(s.parse()?))
    }
}
