use crate::traits::Day;
use std::collections::{HashMap, HashSet};

pub struct Day06a;

impl Day for Day06a {
    fn answer(content: &str) -> usize {
        let mut lights: HashMap<&str, HashSet<&str>> = HashMap::new();

        // Connect
        for line in content.lines() {
            let (from, destinations) = line.split_once('-').unwrap();

            for to in destinations.split(',') {
                lights.entry(from).or_default().insert(to);
                lights.entry(to).or_default().insert(from);
            }
        }

        // Take 1 corner (2 lights connected)
        let (&corner, neighbors) = lights.iter().find(|(_, v)| v.len() == 2).unwrap();

        // Answer is the middle of the diagonal
        let steps_to_center = (lights.len().isqrt() - 1) / 2;

        // Find half diagonal lights from this corner
        let mut current = corner;
        let mut forward_neighbors = neighbors.clone();
        for _ in 0..steps_to_center {
            let mut neighbors_iter = forward_neighbors.iter().copied();
            let neighbor1 = neighbors_iter.next().unwrap();
            let neighbor2 = neighbors_iter.next().unwrap();

            let next = lights[neighbor1]
                .intersection(&lights[neighbor2])
                .find(|&&l| l != current)
                .unwrap();

            current = next;
            forward_neighbors = lights[next]
                .iter()
                .copied()
                .filter(|&l| l != neighbor1 && l != neighbor2)
                .collect::<HashSet<&str>>();
        }

        current.parse::<usize>().unwrap()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_example() {
        let example = &"\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

        assert_eq!(Day06a::answer(example), 6);
    }
}
