use crate::traits::Day;

const PATTERN: &str = "roygbv";

pub struct Day02a;

fn get_distance(waypoint1: &char, waypoint2: &char) -> usize {
    if waypoint1 == waypoint2 {
        PATTERN.len()
    } else {
        let pos1 = PATTERN.chars().position(|c| c == *waypoint1).unwrap();
        let pos2 = PATTERN.chars().position(|c| c == *waypoint2).unwrap();

        (pos2 + PATTERN.len() - pos1) % PATTERN.len()
    }
}

impl Day for Day02a {
    fn answer(contents: &str) -> usize {
        let mut result = 0;

        let mut current_waypoint = 'r';
        for waypoint in contents.chars() {
            result += get_distance(&current_waypoint, &waypoint);
            current_waypoint = waypoint;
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
