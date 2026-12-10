use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::hash::Hash;

struct QueueEntry<N> {
    node: N,
    cost: u64,
    priority: u64,
}

impl<N> Ord for QueueEntry<N> {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .priority
            .cmp(&self.priority)
            .then_with(|| self.cost.cmp(&other.cost))
    }
}

impl<N> PartialOrd for QueueEntry<N> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<N> PartialEq for QueueEntry<N> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<N> Eq for QueueEntry<N> {}

struct Visit<N> {
    cost: u64,
    parent: Option<N>,
}

/// Returns a shortest path (including both endpoints) and its cost.
/// The heuristic must not overestimate the remaining cost to a goal.
/// Panics if a path cost or queue priority overflows `u64`.
pub fn a_star<N, I>(
    start: N,
    mut successors: impl FnMut(&N) -> I,
    mut heuristic: impl FnMut(&N) -> u64,
    mut is_goal: impl FnMut(&N) -> bool,
) -> Option<(Vec<N>, u64)>
where
    N: Eq + Hash + Clone,
    I: IntoIterator<Item = (N, u64)>,
{
    let mut frontier = BinaryHeap::new();
    let mut best: HashMap<N, Visit<N>> = HashMap::new();

    best.insert(
        start.clone(),
        Visit {
            cost: 0,
            parent: None,
        },
    );
    frontier.push(QueueEntry {
        priority: heuristic(&start),
        node: start,
        cost: 0,
    });

    while let Some(QueueEntry { node, cost, .. }) = frontier.pop() {
        if best[&node].cost != cost {
            continue;
        }

        if is_goal(&node) {
            let mut path = vec![node];
            while let Some(parent) = &best[path.last().unwrap()].parent {
                path.push(parent.clone());
            }
            path.reverse();
            return Some((path, cost));
        }

        for (next, edge_cost) in successors(&node) {
            let next_cost = cost.checked_add(edge_cost).expect("path cost overflow");
            if best.get(&next).is_some_and(|visit| visit.cost <= next_cost) {
                continue;
            }

            let priority = next_cost
                .checked_add(heuristic(&next))
                .expect("queue priority overflow");

            best.insert(
                next.clone(),
                Visit {
                    cost: next_cost,
                    parent: Some(node.clone()),
                },
            );
            frontier.push(QueueEntry {
                node: next,
                cost: next_cost,
                priority,
            });
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use std::hash::{Hash, Hasher};

    use super::*;

    #[test]
    fn finds_shortest_path() {
        let result = a_star(
            1_i32,
            |&n| [(n - 1, 1), (n + 1, 1)],
            |&n| u64::from(n.abs_diff(7)),
            |&n| n == 7,
        );

        assert_eq!(result, Some((vec![1, 2, 3, 4, 5, 6, 7], 6)));
    }

    #[test]
    fn does_not_return_first_generated_goal() {
        let result = a_star(
            'A',
            |&n| match n {
                'A' => vec![('G', 10), ('B', 1)],
                'B' => vec![('G', 1)],
                _ => vec![],
            },
            |_| 0,
            |&n| n == 'G',
        );

        assert_eq!(result, Some((vec!['A', 'B', 'G'], 2)));
    }

    #[test]
    fn reopens_nodes_with_a_better_cost() {
        let result = a_star(
            'S',
            |&n| match n {
                'S' => vec![('A', 3), ('B', 1)],
                'B' => vec![('A', 1)],
                'A' => vec![('G', 10)],
                _ => vec![],
            },
            |&n| if n == 'B' { 3 } else { 0 },
            |&n| n == 'G',
        );

        assert_eq!(result, Some((vec!['S', 'B', 'A', 'G'], 12)));
    }

    #[test]
    fn skips_stale_queue_entries() {
        let mut expansions = 0;
        let result = a_star(
            'S',
            |&n| match n {
                'S' => vec![('A', 10), ('B', 1)],
                'B' => vec![('A', 1)],
                'A' => {
                    expansions += 1;
                    vec![]
                }
                _ => vec![],
            },
            |_| 0,
            |_| false,
        );

        assert_eq!(result, None);
        assert_eq!(expansions, 1);
    }

    #[test]
    fn start_can_be_the_goal() {
        let result = a_star(0, |_| [(1, 1)], |_| 0, |&n| n == 0);
        assert_eq!(result, Some((vec![0], 0)));
    }

    #[test]
    fn handles_unreachable_goal_and_zero_cost_cycle() {
        let result = a_star(0, |&n| [(n, 0)], |_| 0, |&n| n == 1);
        assert_eq!(result, None);
    }

    #[test]
    fn hash_collisions_do_not_merge_nodes() {
        #[derive(Clone, Debug, Eq, PartialEq)]
        struct Node(u8);

        impl Hash for Node {
            fn hash<H: Hasher>(&self, state: &mut H) {
                0_u8.hash(state);
            }
        }

        let result = a_star(Node(0), |n| [(Node(n.0 + 1), 1)], |_| 0, |n| n.0 == 2);

        assert_eq!(result, Some((vec![Node(0), Node(1), Node(2)], 2)));
    }

    #[test]
    fn accepts_multiple_possible_goals() {
        let result = a_star(
            0_i32,
            |&n| [(n - 1, 1), (n + 1, 1)],
            |&n| 5_u64.saturating_sub(u64::from(n.unsigned_abs())),
            |&n| n.unsigned_abs() == 5,
        );

        let (path, cost) = result.unwrap();
        assert_eq!(cost, 5);
        assert_eq!(path.first(), Some(&0));
        assert_eq!(path.last().unwrap().unsigned_abs(), 5);
    }
}
