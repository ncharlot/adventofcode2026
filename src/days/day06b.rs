use crate::tools::Point;
use crate::traits::Day;
use std::collections::{HashMap, HashSet};

pub struct Day06b;

impl Day<Point> for Day06b {
    fn answer(content: &str) -> Point {
        Day06b::answer_with_coords(
            content,
            Point { x: 47, y: 30 },
            Point { x: 29, y: 59 },
            Point { x: 56, y: 35 },
            "2026",
        )
    }
}

impl Day06b {
    fn answer_with_coords(
        content: &str,
        light1: Point,
        light2: Point,
        light3: Point,
        target: &str,
    ) -> Point {
        let mut lights: HashMap<&str, HashSet<&str>> = HashMap::new();

        // Connect
        for line in content.lines() {
            let (from, destinations) = line.split_once('-').unwrap();

            for to in destinations.split(',') {
                lights.entry(from).or_default().insert(to);
                lights.entry(to).or_default().insert(from);
            }
        }

        #[derive(Debug)]
        struct Route<'a> {
            lights: Vec<&'a str>,
            previous_neighbors: HashSet<&'a str>,
            complete: bool,
        }

        let mut routes: HashMap<&str, Vec<Route>> = HashMap::new();
        for light in ["1", "2", "3", target] {
            routes.insert(
                light,
                lights[light]
                    .iter()
                    .map(|l| Route {
                        lights: vec![light, *l],
                        previous_neighbors: lights[light]
                            .iter()
                            .copied()
                            .filter(|l2| l2 != l)
                            .collect(),
                        complete: false,
                    })
                    .collect(),
            );
        }

        // Straights routes from 4 points
        loop {
            for route in routes
                .values_mut()
                .flatten()
                .filter(|route| !route.complete)
            {
                // Next point
                // Not previous
                // Not in neighbors of previous
                let previous = route.lights.last().unwrap();

                let next = lights[previous].iter().find(|&&candidate| {
                    !route
                        .previous_neighbors
                        .iter()
                        .any(|neighbor| lights[neighbor].contains(candidate))
                });

                match next {
                    Some(next) => {
                        route.previous_neighbors = lights[previous]
                            .iter()
                            .copied()
                            .filter(|neighbor| neighbor != next)
                            .collect();
                        route.lights.push(next);
                    }

                    None => route.complete = true,
                }
            }

            if routes.values().flatten().all(|r| r.complete) {
                break;
            }
        }

        // Compute distances from intersections of straight routes
        let mut distances: HashMap<&str, f64> = HashMap::new();
        for target_route in &routes[target] {
            for light in ["1", "2", "3"] {
                for light_route in &routes[light] {
                    for (i, &l1) in light_route.lights.iter().enumerate() {
                        for (j, &l2) in target_route.lights.iter().enumerate() {
                            if l1 == l2 {
                                if l1 == target {
                                    distances.insert(light, (i + j) as f64);
                                } else {
                                    distances.insert(
                                        light,
                                        ((i as f64).powi(2) + (j as f64).powi(2)).sqrt(),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }

        // Locate
        let x1 = light1.x as f64;
        let y1 = light1.y as f64;
        let x2 = light2.x as f64;
        let y2 = light2.y as f64;
        let x3 = light3.x as f64;
        let y3 = light3.y as f64;
        let d1 = distances.get("1").unwrap();
        let d2 = distances.get("2").unwrap();
        let d3 = distances.get("3").unwrap();

        let a = 2.0 * (x2 - x1);
        let b = 2.0 * (y2 - y1);
        let c = d1.powi(2) - d2.powi(2) - x1.powi(2) + x2.powi(2) - y1.powi(2) + y2.powi(2);
        let d = 2.0 * (x3 - x2);
        let e = 2.0 * (y3 - y2);
        let f = d2.powi(2) - d3.powi(2) - x2.powi(2) + x3.powi(2) - y2.powi(2) + y3.powi(2);

        Point {
            x: ((c * e - f * b) / (a * e - b * d)) as usize,
            y: ((a * f - c * d) / (a * e - b * d)) as usize,
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_example() {
        let example = &"\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

        assert_eq!(
            Day06b::answer_with_coords(
                example,
                Point { x: 11, y: 20 },
                Point { x: 10, y: 22 },
                Point { x: 12, y: 20 },
                &"7"
            ),
            Point { x: 12, y: 22 }
        );
    }
}
