use crate::traits::Day;

pub struct Day08b;

impl Day<String> for Day08b {
    fn answer(content: &str) -> String {
        let mut lines = content.lines();

        let (_, seed) = lines.next().unwrap().split_once(": ").unwrap();
        let (_, start) = lines.next().unwrap().split_once(": ").unwrap();
        let (_, length) = lines.next().unwrap().split_once(": ").unwrap();

        let start = 100_000_000_000_000 + start.parse::<usize>().unwrap();
        let length = length.parse::<usize>().unwrap();

        fn get_char(seed: &str, pos: usize) -> &str {
            let seed_len = seed.chars().count();
            if pos < seed_len {
                let (byte_pos, ch) = seed.char_indices().nth(pos).unwrap();
                return &seed[byte_pos..byte_pos + ch.len_utf8()];
            }

            // From example
            // step pos
            // 1    5
            // 2    6
            // 3    8
            // 4    11
            // 5    15
            // 6    20
            // So:
            // pos = seed_len + step(step - 1)/2
            // step = (1 + sqrt(1 + 8 * (pos - seed_len))) / 2
            let res = (1.0 + (1.0 + 8.0 * (pos - seed_len) as f64).sqrt()) / 2.0;
            let step = res as usize;
            let remainder = res - step as f64;
            let char_pos = step + step - (remainder * step as f64) as usize - 2;

            get_char(seed, char_pos)
        }

        let mut password_string = String::new();
        for pos in start - 1..(start + length - 1) {
            password_string += get_char(seed, pos);
        }

        password_string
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
