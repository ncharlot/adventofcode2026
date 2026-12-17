use crate::traits::Day;

pub struct Day08a;

impl Day<String> for Day08a {
    fn answer(content: &str) -> String {
        let mut lines = content.lines();

        let (_, seed) = lines.next().unwrap().split_once(": ").unwrap();
        let (_, start) = lines.next().unwrap().split_once(": ").unwrap();
        let (_, length) = lines.next().unwrap().split_once(": ").unwrap();

        let start = start.parse::<usize>().unwrap();
        let length = length.parse::<usize>().unwrap();

        let mut password_string = String::from(seed);

        let end = start + length;
        let mut step = 0;
        while password_string.len() < end {
            let segment = &password_string[step..=step * 2];
            let reversed: String = segment.chars().rev().collect();
            password_string.push_str(&reversed);
            step += 1;
        }

        password_string[start - 1..end - 1].to_string()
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
        assert_eq!(Day08a::answer(example), "dceacbed");
    }
}
