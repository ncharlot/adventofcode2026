use crate::traits::Day;
use std::collections::HashMap;

pub struct Day01a;

impl Day for Day01a {
    fn answer(content: &str) -> usize {
        let mut frequencies = HashMap::new();

        for id in content.lines() {
            *frequencies.entry(id).or_insert(0) += 1;
        }

        let mut ranked_ids: Vec<_> = frequencies.into_iter().collect();
        ranked_ids.sort_unstable_by_key(|a| std::cmp::Reverse(a.1));

        ranked_ids
            .iter()
            .take(3)
            .map(|(id, _)| id.parse::<usize>().unwrap())
            .product()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        let example = "57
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
76";

        assert_eq!(Day01a::answer(example), 186276);
    }
}
