use std::collections::HashMap;

use crate::days::day07a::Instruction::ToParse;
use crate::tools::Point;
use crate::traits::Day;

pub struct Day07a;

#[derive(Debug)]
enum Instruction<'a> {
    ToParse(&'a str),
    Result(Point),
}

fn compute(point: &str, instructions: &mut HashMap<&str, Instruction>) -> Point {
    let text = match instructions
        .get(point)
        .unwrap_or_else(|| panic!("Unknown point {}", point))
    {
        Instruction::Result(p) => return p.clone(),
        ToParse(text) => *text,
    };

    let result = if let Some(coords) = text.strip_prefix("is at ") {
        let (x, y) = coords.split_once(',').unwrap();
        Point {
            x: x.parse::<isize>().unwrap(),
            y: y.parse::<isize>().unwrap(),
        }
    } else if let Some(points) = text.strip_prefix("is between ") {
        let (a, b) = points.split_once(" and ").unwrap();
        let p1 = compute(a, instructions);
        let p2 = compute(b, instructions);

        Point {
            x: (p1.x + p2.x) / 2,
            y: (p1.y + p2.y) / 2,
        }
    } else {
        let (delta, a) = text
            .strip_prefix("is ")
            .unwrap()
            .split_once(" from ")
            .unwrap();
        let (dx, dy) = delta.split_once(',').unwrap();
        let p = compute(a, instructions);
        Point {
            x: p.x + dx.parse::<isize>().unwrap(),
            y: p.y + dy.parse::<isize>().unwrap(),
        }
    };

    *instructions.get_mut(point).unwrap() = Instruction::Result(Point {
        x: result.x,
        y: result.y,
    });
    result
}

impl Day<Point> for Day07a {
    fn answer(content: &str) -> Point {
        let mut instructions: HashMap<&str, Instruction> = content
            .lines()
            .filter_map(|line| {
                line.split_once(' ')
                    .map(|(location, text)| (location, Instruction::ToParse(text)))
            })
            .collect();

        compute("SHOVEL", &mut instructions)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_example() {
        let example = &"\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

        assert_eq!(Day07a::answer(example), Point { x: 10185, y: 13797 });
    }
}
