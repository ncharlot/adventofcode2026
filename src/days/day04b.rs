use crate::traits::Day;

pub struct Day04b;

impl Day for Day04b {
    fn answer(content: &str) -> usize {
        let barcode: Vec<u8> = content.lines().flat_map(str::bytes).collect();

        let is_valid_period = |period: usize| -> bool {
            for offset in 0..period {
                let mut iter = barcode
                    .iter()
                    .skip(offset)
                    .step_by(period)
                    .filter(|&&c| c != b'?');

                let first_color = iter.next();
                if iter.any(|color| Some(color) != first_color) {
                    return false;
                }
            }

            true
        };

        let mut period = 1;
        while !is_valid_period(period) {
            period += 1;
        }

        period
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        let example = &"\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

        assert_eq!(Day04b::answer(example), 16);
    }
}
