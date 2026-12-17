use crate::tools::Point;
use crate::traits::Day;

pub struct Day03a;

impl Day for Day03a {
    fn answer(content: &str) -> usize {
        let mut result = 0;
        let mut candidates: Vec<Vec<Point>> = Vec::new();

        for (y, line) in content.lines().enumerate() {
            let y = y as isize;

            for (x, _) in line.bytes().enumerate().filter(|(_, c)| c == &b'#') {
                let x = x as isize;

                let mut new_candidates: Vec<Vec<Point>> = Vec::new();
                for candidate in candidates.iter_mut() {
                    match candidate.len() {
                        1 if candidate[0].y == y => {
                            new_candidates.push(Vec::from([candidate[0].clone(), Point { x, y }]));
                        }
                        2 if candidate[0].x == x
                            && candidate[1].x - candidate[0].x == y - candidate[0].y =>
                        {
                            candidate.push(Point { x, y });
                        }
                        3 if candidate[1].x == x && candidate[2].y == y => {
                            candidate.push(Point { x, y });
                            result += 1;
                        }
                        _ => (),
                    }
                }

                candidates.extend(new_candidates);

                candidates.push(Vec::from([Point { x, y }]));
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example0_1() {
        let example = "\
#...#
.....
.....
.....
.#..#";

        assert_eq!(Day03a::answer(example), 0);
    }

    #[test]
    fn test_example1_1() {
        let example = "\
#...#
.....
.....
.....
#...#";

        assert_eq!(Day03a::answer(example), 1);
    }

    #[test]
    fn test_example1_2() {
        let example = "\
.#..#
.....
.....
.#..#
.....";

        assert_eq!(Day03a::answer(example), 1);
    }

    #[test]
    fn test_example1_3() {
        let example = "\
.....
.....
.##..
.##..
.....";

        assert_eq!(Day03a::answer(example), 1);
    }

    #[test]
    fn test_example1_4() {
        let example = "\
#.###
.##.#
##.##
.#.#.
.##.#";

        assert_eq!(Day03a::answer(example), 1);
    }

    #[test]
    fn test_example2_1() {
        let example = "\
#..#
.##.
.##.
#..#";

        assert_eq!(Day03a::answer(example), 2);
    }

    #[test]
    fn test_example2_2() {
        let example = "\
#...#
.....
..#.#
.....
#.#.#";

        assert_eq!(Day03a::answer(example), 2);
    }

    #[test]
    fn test_example2_3() {
        let example = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

        assert_eq!(Day03a::answer(example), 2);
    }

    #[test]
    fn test_example2_4() {
        let example = "\
.##..
.##.#
.....
#.##.
..##.";

        assert_eq!(Day03a::answer(example), 2);
    }

    #[test]
    fn test_example5() {
        let example = "\
#.#.#
.....
#.#.#
.....
#.#.#";

        assert_eq!(Day03a::answer(example), 5);
    }

    #[test]
    fn test_example30() {
        let example = "\
#####
#####
#####
#####
#####";

        assert_eq!(Day03a::answer(example), 30);
    }
}
