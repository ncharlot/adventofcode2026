use crate::traits::Day;

pub struct Day02b;

impl Day for Day02b {
    fn answer(contents: &str) -> usize {
        let mut result = 0;

        let mut counts = [0usize; 6];
        for color in contents.bytes() {
            let index = match color {
                b'r' => 0,
                b'o' => 1,
                b'y' => 2,
                b'g' => 3,
                b'b' => 4,
                b'v' => 5,
                _ => panic!("Unexisting color"),
            };
            counts[index] += 1;
        }

        let mut current_position = 0;
        for _ in 0..counts.len() {
            for distance in (1..=counts.len()).rev() {
                let next_position = (current_position + distance) % counts.len();
                if counts[next_position] > 0 {
                    current_position = next_position;
                    result += distance + counts.len() * (counts[next_position] - 1);
                    counts[next_position] = 0;
                    break;
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_example1() {
        assert_eq!(Day02b::answer("vrvbvg"), 33);
    }

    #[test]
    fn test_example2() {
        assert_eq!(Day02b::answer("groovyyoyo"), 55);
    }

    #[test]
    fn test_example3() {
        assert_eq!(Day02b::answer("roygbvroygbvroygbv"), 103);
    }
}
