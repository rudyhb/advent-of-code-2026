use std::collections::{BTreeMap, HashMap};

use crate::shared::context::DayContext;
use crate::shared::day::TDay;

pub struct Day;

impl TDay for Day {
    fn prepare(&self, context: &mut DayContext) {
        context.set_input_debug(
            ["\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"]
            .into_iter(),
        );
    }

    fn run(&self, context: DayContext) -> anyhow::Result<()> {
        log::debug!("input: {:?}", context.input());

        let ids: Vec<i32> = context
            .input()
            .trim()
            .lines()
            .map(|n| n.parse())
            .collect::<Result<_, _>>()?;

        log::debug!("parsed: {:?}", ids);

        let top_3 = get_top_3(&ids)?;

        let score = top_3.iter().product::<i32>();

        println!("top 3: {top_3:?}, score: {score}");

        // part 2
        let bottom_3 = get_bottom_3(&ids)?;

        let score = bottom_3.iter().product::<i32>();

        println!("bottom 3: {bottom_3:?}, score: {score}");
        Ok(())
    }
}

fn get_top_3(ids: &[i32]) -> anyhow::Result<Vec<i32>> {
    let map: HashMap<i32, u32> = ids.iter().fold(HashMap::new(), |mut acc, &next| {
        *acc.entry(next).or_default() += 1;
        acc
    });

    let mut reverse_map: BTreeMap<u32, Vec<i32>> = BTreeMap::new();
    for (id, count) in map {
        reverse_map.entry(count).or_default().push(id);
    }

    let mut top_3: Vec<i32> = vec![];

    for id in reverse_map.values().rev() {
        top_3.extend(id);
        if top_3.len() > 3 {
            return Err(anyhow::anyhow!("there is a tie for ids {:?}", top_3));
        }
        if top_3.len() == 3 {
            break;
        }
    }

    Ok(top_3)
}

fn get_bottom_3(ids: &[i32]) -> anyhow::Result<Vec<i32>> {
    let map: HashMap<i32, u32> = ids.iter().fold(HashMap::new(), |mut acc, &next| {
        *acc.entry(next).or_default() += 1;
        acc
    });

    let mut reverse_map: BTreeMap<u32, Vec<i32>> = BTreeMap::new();
    for (id, count) in map {
        reverse_map.entry(count).or_default().push(id);
    }

    let mut bottom_3: Vec<i32> = vec![];

    for id in reverse_map.values() {
        bottom_3.extend(id);
        if bottom_3.len() > 3 {
            return Err(anyhow::anyhow!("there is a tie for ids {:?}", bottom_3));
        }
        if bottom_3.len() == 3 {
            break;
        }
    }

    Ok(bottom_3)
}
