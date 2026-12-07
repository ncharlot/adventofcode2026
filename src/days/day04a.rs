use crate::traits::Day;
use std::collections::HashSet;

pub struct Day04a;

fn count_fewest_instructions(barcode: &str) -> usize {
    // right trim ?
    let clean_barcode = barcode.trim_end_matches(&"?");
    if clean_barcode.len() <= 1 {
        return 1;
    }

    // count distinct colors
    let colors = clean_barcode
        .bytes()
        .filter(|c| c != &b'?')
        .collect::<HashSet<_>>();

    if colors.len() == 1 {
        return 1;
    }

    let mut candidates: Vec<Vec<u8>> = Vec::new();

    for (pos, color) in clean_barcode.bytes().enumerate() {
        if color == b'?' {
            if pos == 0 {
                for c in colors.iter() {
                    candidates.push(vec![*c]);
                }
            } else {
                let mut new_candidates: Vec<Vec<u8>> = Vec::new();
                for candidate in candidates.iter() {
                    for c in colors.iter() {
                        let mut new_candidate = candidate.clone();
                        new_candidate.push(*c);
                        new_candidates.push(new_candidate);
                    }
                }
                candidates = new_candidates;
            }
        } else {
            if pos == 0 {
                candidates.push(vec![color]);
            } else {
                for candidate in candidates.iter_mut() {
                    candidate.push(color);
                }
            }
        }
    }

    let mut best = clean_barcode.len();

    for candidate in candidates.iter() {
        let mut count = 1;
        'outer: while count < candidate.len() {
            let instructions: Vec<u8> = candidate[0..count].to_vec();

            for (pos, color) in candidate.iter().enumerate() {
                if *color != instructions[pos % instructions.len()] {
                    count += 1;
                    continue 'outer;
                }
            }
            break;
        }

        if count < best {
            best = count;
        }
    }

    best
}

impl Day for Day04a {
    fn answer(content: &str) -> usize {
        content.lines().fold(0, |result, barcode| {
            result + count_fewest_instructions(barcode)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example1() {
        assert_eq!(count_fewest_instructions(&"rgbrgbrgbr"), 3);
    }

    #[test]
    fn test_example2() {
        assert_eq!(count_fewest_instructions(&"?rv"), 2);
    }

    #[test]
    fn test_example3() {
        assert_eq!(count_fewest_instructions(&"o??v???y"), 5);
    }

    #[test]
    fn test_example4() {
        assert_eq!(count_fewest_instructions(&"??bg?v??"), 4);
    }

    #[test]
    fn test_example5() {
        assert_eq!(count_fewest_instructions(&"??b?????"), 1);
    }

    #[test]
    fn test_example6() {
        assert_eq!(count_fewest_instructions(&"???"), 1);
    }

    #[test]
    fn test_other1() {
        assert_eq!(count_fewest_instructions(&"?yvg??y"), 5);
    }

    #[test]
    fn test_other2() {
        assert_eq!(count_fewest_instructions(&"??y?brbb"), 6);
    }

    #[test]
    fn test_other3() {
        assert_eq!(count_fewest_instructions(&"????bgy"), 3);
    }

    #[test]
    fn test_other4() {
        assert_eq!(count_fewest_instructions(&"?yboyg"), 5);
    }

    #[test]
    fn test_other5() {
        assert_eq!(count_fewest_instructions(&"o?rr???"), 4);
    }

    #[test]
    fn test_other6() {
        assert_eq!(count_fewest_instructions(&"????r?o?"), 3);
    }

    #[test]
    fn test_other7() {
        assert_eq!(count_fewest_instructions(&"o???b?g"), 5);
    }

    #[test]
    fn test_other8() {
        assert_eq!(count_fewest_instructions(&"??oyo??v"), 6);
    }

    #[test]
    fn test_other9() {
        assert_eq!(count_fewest_instructions(&"??b?g"), 3);
    }

    #[test]
    fn test_other10() {
        assert_eq!(count_fewest_instructions(&"??v?gg??"), 4);
    }

    #[test]
    fn test_other11() {
        assert_eq!(
            count_fewest_instructions(&"yrrorrrrrrrrrrrrrrrrrrrrrrrrrrrrr?"),
            33
        );
    }

    #[test]
    fn test_other12() {
        assert_eq!(count_fewest_instructions(&"bvb"), 2);
    }

    #[test]
    fn test_other13() {
        assert_eq!(count_fewest_instructions(&"gbbrgg"), 5);
    }

    #[test]
    fn test_other14() {
        assert_eq!(count_fewest_instructions(&"ygory"), 4);
    }

    #[test]
    fn test_example_full() {
        let example = &"\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

        assert_eq!(Day04a::answer(example), 16);
    }
}
