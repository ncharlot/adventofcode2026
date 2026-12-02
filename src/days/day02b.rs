use crate::traits::Day;

const PATTERN: &str = "roygbv";

pub struct Day02b;

impl Day for Day02b {
    fn answer(contents: &str) -> usize {
        let mut result = 0;

        let mut waypoints: Vec<char> = contents.chars().collect();

        let mut current_waypoint = 'r';
        loop {
            let current_waypoint_pos = PATTERN.chars().position(|c| c == current_waypoint).unwrap();
            for distance in (1..=PATTERN.len()).rev() {
                let mut next_waypoint = current_waypoint;
                if distance < PATTERN.len() {
                    next_waypoint = PATTERN
                        .chars()
                        .nth((current_waypoint_pos + distance) % PATTERN.len())
                        .unwrap();
                }

                if let Some(index) = waypoints.iter().position(|c| c == &next_waypoint) {
                    waypoints.swap_remove(index);
                    current_waypoint = next_waypoint;
                    result += distance;
                    break;
                }
            }

            if waypoints.is_empty() {
                return result;
            }
        }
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
