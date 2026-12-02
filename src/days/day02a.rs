use crate::traits::Day;

pub struct Day02a;

impl Day for Day02a {
    fn answer(contents: &str) -> usize {
        let mut result = 0;

        let mut current_position = 0;
        for color in contents.bytes() {
            let next_position = match color {
                b'r' => 0,
                b'o' => 1,
                b'y' => 2,
                b'g' => 3,
                b'b' => 4,
                b'v' => 5,
                _ => panic!("Unexisting color"),
            };

            result += if current_position < next_position {
                next_position - current_position
            } else {
                6 + next_position - current_position
            };

            current_position = next_position;
        }

        result
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_example1() {
        assert_eq!(Day02a::answer("roygbv"), 11);
    }

    #[test]
    fn test_example2() {
        assert_eq!(Day02a::answer("vbgyor"), 30);
    }

    #[test]
    fn test_example3() {
        assert_eq!(Day02a::answer("vvvvvv"), 35);
    }
}
