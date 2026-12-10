use std::collections::{HashMap, VecDeque, hash_map::Entry};
use std::hash::Hash;

/// Returns the shortest distance to every reachable node.
pub fn bfs_distances<N, I>(start: N, mut successors: impl FnMut(&N) -> I) -> HashMap<N, usize>
where
    N: Eq + Hash + Clone,
    I: IntoIterator<Item = N>,
{
    let mut frontier = VecDeque::new();
    let mut distances = HashMap::new();

    distances.insert(start.clone(), 0);
    frontier.push_back(start);

    while let Some(node) = frontier.pop_front() {
        let distance = distances[&node];

        for next in successors(&node) {
            if let Entry::Vacant(entry) = distances.entry(next.clone()) {
                entry.insert(distance + 1);
                frontier.push_back(next);
            }
        }
    }

    distances
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distances_on_linear_graph() {
        let result = bfs_distances(0, |&n| if n < 4 { vec![n + 1] } else { vec![] });

        assert_eq!(
            result,
            HashMap::from([(0, 0), (1, 1), (2, 2), (3, 3), (4, 4)])
        );
    }

    #[test]
    fn distances_on_branching_graph() {
        let result = bfs_distances('A', |&n| match n {
            'A' => vec!['B', 'C'],
            'B' => vec!['D', 'E'],
            'C' => vec!['F'],
            _ => vec![],
        });

        assert_eq!(
            result,
            HashMap::from([('A', 0), ('B', 1), ('C', 1), ('D', 2), ('E', 2), ('F', 2),])
        );
    }

    #[test]
    fn distances_chooses_shortest_route() {
        let result = bfs_distances('A', |&n| match n {
            'A' => vec!['B', 'C'],
            'B' => vec!['D'],
            'C' => vec!['E'],
            'D' => vec!['E'],
            _ => vec![],
        });

        assert_eq!(
            result,
            HashMap::from([('A', 0), ('B', 1), ('C', 1), ('D', 2), ('E', 2),])
        );
    }

    #[test]
    fn distances_handles_cycles() {
        let result = bfs_distances(0, |&n| [(n + 1) % 4]);

        assert_eq!(result, HashMap::from([(0, 0), (1, 1), (2, 2), (3, 3)]));
    }

    #[test]
    fn distances_handles_self_loops() {
        let result = bfs_distances(0, |&n| [n]);

        assert_eq!(result, HashMap::from([(0, 0)]));
    }

    #[test]
    fn distances_handles_isolated_start() {
        let result = bfs_distances(0, |_| Vec::<i32>::new());

        assert_eq!(result, HashMap::from([(0, 0)]));
    }

    #[test]
    fn distances_excludes_unreachable_nodes() {
        let result = bfs_distances('A', |&n| match n {
            'A' => vec!['B'],
            'B' => vec!['A'],
            'C' => vec!['D'],
            'D' => vec!['C'],
            _ => vec![],
        });

        assert_eq!(result, HashMap::from([('A', 0), ('B', 1)]));
    }

    #[test]
    fn distances_expands_each_node_only_once() {
        let mut expansions = HashMap::new();

        let result = bfs_distances('A', |&n| {
            *expansions.entry(n).or_insert(0) += 1;

            match n {
                'A' => vec!['B', 'C', 'B'],
                'B' => vec!['D'],
                'C' => vec!['D'],
                'D' => vec!['A'],
                _ => vec![],
            }
        });

        assert_eq!(
            result,
            HashMap::from([('A', 0), ('B', 1), ('C', 1), ('D', 2)])
        );

        assert_eq!(
            expansions,
            HashMap::from([('A', 1), ('B', 1), ('C', 1), ('D', 1)])
        );
    }
}
