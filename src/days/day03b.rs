use crate::tools::Point;
use crate::traits::Day;

pub struct Day03b;

impl Day for Day03b {
    fn answer(content: &str) -> usize {
        let mut result = 0;

        let vertices: Vec<Point> = content
            .lines()
            .enumerate()
            .flat_map(|(y, line)| {
                line.bytes().enumerate().filter_map(move |(x, c)| match c {
                    b'#' => Some(Point {
                        x: x as isize,
                        y: y as isize,
                    }),
                    _ => None,
                })
            })
            .collect();

        let mut vertices_iter = vertices.iter();
        while let Some(vertex1) = vertices_iter.next() {
            for vertex2 in vertices_iter.clone() {
                if vertex2.x > vertex1.x {
                    let delta_y = vertex2.y - vertex1.y;

                    if delta_y > vertex2.x {
                        continue;
                    }

                    let delta_x = vertex2.x - vertex1.x;
                    let vertex3 = Point {
                        x: vertex2.x - delta_y,
                        y: vertex2.y + delta_x,
                    };

                    if !vertices.contains(&vertex3) || delta_y > vertex1.x {
                        continue;
                    }

                    let vertex4 = Point {
                        x: vertex1.x - delta_y,
                        y: vertex1.y + delta_x,
                    };

                    if vertices.contains(&vertex4) {
                        result += 1;
                    }
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example1_1() {
        let example = "\
#...#
.....
.....
.....
#...#";

        assert_eq!(Day03b::answer(example), 1);
    }

    #[test]
    fn test_example1_2() {
        let example = "\
.#...
....#
.....
#....
...#.";

        assert_eq!(Day03b::answer(example), 1);
    }

    #[test]
    fn test_example1_3() {
        let example = "\
..#..
.....
#...#
.....
..#..";

        assert_eq!(Day03b::answer(example), 1);
    }

    #[test]
    fn test_example1_4() {
        let example = "\
....#..
.......
#......
.......
......#
.......
..#....";

        assert_eq!(Day03b::answer(example), 1);
    }

    #[test]
    fn test_example6_1() {
        let example = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

        assert_eq!(Day03b::answer(example), 6);
    }

    #[test]
    fn test_example6_2() {
        let example = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

        assert_eq!(Day03b::answer(example), 6);
    }

    #[test]
    fn test_example5() {
        let example = "\
#.###
.##.#
##.##
.#.#.
.##.#";

        assert_eq!(Day03b::answer(example), 5);
    }

    #[test]
    fn test_example196() {
        let example = "\
#######
#######
#######
#######
#######
#######
#######";

        assert_eq!(Day03b::answer(example), 196);
    }
}
