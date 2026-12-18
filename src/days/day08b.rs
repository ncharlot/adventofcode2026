use crate::traits::Day;

pub struct Day08b;

impl Day<String> for Day08b {
    fn answer(content: &str) -> String {
        let mut values = content.lines().map(|line| line.split_once(": ").unwrap().1);
        let seed: Vec<char> = values.next().unwrap().chars().collect();
        let start = 100_000_000_000_000 + values.next().unwrap().parse::<usize>().unwrap() - 1;
        let length = values.next().unwrap().parse::<usize>().unwrap();

        let seed_len = seed.len();
        (start..start + length)
            .map(|mut pos| {
                while pos >= seed_len {
                    let offset = pos - seed_len;
                    let step = ((8 * offset + 1).isqrt() - 1) / 2;
                    let offset_in_block = offset - step * (step + 1) / 2;
                    pos = 2 * step - offset_in_block;
                }
                seed[pos]
            })
            .collect()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_example() {
        let example = &"\
Seed: abcde
Password start: 60
Password length: 8
";
        assert_eq!(Day08b::answer(example), "edebcaac");
    }
}
