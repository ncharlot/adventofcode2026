use std::collections::HashMap;

use faer::Mat;
use faer::linalg::solvers::Svd;

use crate::tools::Point;
use crate::traits::Day;

pub struct Day07b;

impl Day<Point> for Day07b {
    fn answer(content: &str) -> Point {
        Day07b::answer_for_location(content, "X")
    }
}

impl Day07b {
    fn answer_for_location(content: &str, target: &str) -> Point {
        let mut unknowns: Vec<&str> = Vec::new();

        let mut equations: Vec<HashMap<&str, f64>> = Vec::new();
        let mut x_constants: Vec<f64> = Vec::new();
        let mut y_constants: Vec<f64> = Vec::new();

        for line in content.lines() {
            if let Some((location, text)) = line.split_once(' ') {
                if !unknowns.contains(&location) {
                    unknowns.push(location);
                }

                match text {
                    _ if let Some(coords) = text.strip_prefix("is at ") => {
                        let (x, y) = coords.split_once(',').unwrap();
                        let (x, y) = (x.parse::<f64>().unwrap(), y.parse::<f64>().unwrap());
                        equations.push(HashMap::from([(location, 1.0)]));
                        x_constants.push(x);
                        y_constants.push(y);
                    }

                    _ if let Some(points) = text.strip_prefix("is between ") => {
                        let (a, b) = points.split_once(" and ").unwrap();
                        equations.push(HashMap::from([(location, 2.0), (a, -1.0), (b, -1.0)]));
                        x_constants.push(0.0);
                        y_constants.push(0.0);
                        if !unknowns.contains(&a) {
                            unknowns.push(a);
                        }
                        if !unknowns.contains(&b) {
                            unknowns.push(b);
                        }
                    }

                    _ => {
                        let (delta, a) = text
                            .strip_prefix("is ")
                            .unwrap()
                            .split_once(" from ")
                            .unwrap();
                        let (dx, dy) = delta.split_once(',').unwrap();
                        let (dx, dy) = (dx.parse::<f64>().unwrap(), dy.parse::<f64>().unwrap());
                        equations.push(HashMap::from([(location, 1.0), (a, -1.0)]));
                        x_constants.push(dx);
                        y_constants.push(dy);
                        if !unknowns.contains(&a) {
                            unknowns.push(a);
                        }
                    }
                }
            }
        }

        let target_pos = unknowns
            .iter()
            .position(|&location| location == target)
            .expect("location not found in unknowns");

        // Both axes have the same coefficients; only the right-hand sides differ.
        let coefficients = Mat::from_fn(equations.len(), unknowns.len(), |i, j| {
            equations[i].get(unknowns[j]).copied().unwrap_or(0.0)
        });
        let pseudoinverse = Svd::new_thin(coefficients.as_ref())
            .expect("SVD failed")
            .pseudoinverse();

        let solve_axis = |constants: &[f64]| {
            let rhs = Mat::from_fn(constants.len(), 1, |i, _| constants[i]);
            let solution = &pseudoinverse * &rhs;
            solution[(target_pos, 0)].round() as isize
        };

        Point {
            x: solve_axis(&x_constants),
            y: solve_axis(&y_constants),
        }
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

        assert_eq!(
            Day07b::answer_for_location(example, "SHOVEL"),
            Point { x: 10185, y: 13797 }
        );
    }
}
