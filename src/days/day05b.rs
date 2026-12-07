use crate::traits::Day;
use std::collections::HashSet;

pub struct Day05b;

enum Button<'a> {
    Append(usize),
    Backspace,
    Divide(usize),
    Identity,
    Multiply(usize),
    Octal,
    Replace(&'a str, &'a str),
}

impl<'a> Button<'a> {
    fn apply(&self, number: usize) -> usize {
        let result = match self {
            Button::Append(operand) => number * 10 + *operand,
            Button::Backspace => number / 10,
            Button::Divide(operand) => number / *operand,
            Button::Identity => number,
            Button::Multiply(operand) => number * *operand,
            Button::Octal => Self::octal(number),
            Button::Replace(operand1, operand2) => Self::replace(number, operand1, operand2),
        };

        if result > 9_999 {
            return number;
        }

        result
    }

    fn replace(number: usize, operand1: &str, operand2: &str) -> usize {
        number
            .to_string()
            .replace(operand1, operand2)
            .parse::<usize>()
            .expect("must fit in usize")
    }

    fn octal(number: usize) -> usize {
        format!("{number:o}")
            .parse::<usize>()
            .expect("must fit in usize")
    }
}

impl Day for Day05b {
    fn answer(content: &str) -> usize {
        let mut buttons: Vec<Button> = content
            .split('[')
            .skip(1)
            .filter_map(|part| {
                part.split_once(']').map(|(button, _)| match button {
                    "oct" => Button::Octal,
                    "bksp" => Button::Backspace,
                    operand if operand.starts_with('*') => {
                        Button::Multiply(operand[1..].parse::<usize>().unwrap())
                    }
                    operand if operand.starts_with('/') => {
                        Button::Divide(operand[1..].parse::<usize>().unwrap())
                    }
                    operand if operand.contains("->") => {
                        let (operand1, operand2) = operand.split_once("->").unwrap();
                        Button::Replace(operand1, operand2)
                    }
                    operand => Button::Append(operand.parse::<usize>().unwrap()),
                })
            })
            .collect();

        buttons.push(Button::Identity);

        let mut numbers: HashSet<usize> = HashSet::from([0]);
        for _ in 0..100 {
            let mut new_numbers: HashSet<usize> = HashSet::new();
            for number in numbers {
                for button in buttons.iter() {
                    new_numbers.insert(button.apply(number));
                }
            }
            numbers = new_numbers;
        }

        numbers.iter().sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_append() {
        let button = Button::Append(3);
        assert_eq!(button.apply(0), 3);
        assert_eq!(button.apply(3), 33);
    }

    #[test]
    fn test_multiply() {
        let button = Button::Multiply(11);
        assert_eq!(button.apply(0), 0);
        assert_eq!(button.apply(123), 1353);
    }

    #[test]
    fn test_divide() {
        let button = Button::Divide(7);
        assert_eq!(button.apply(118), 16);
        assert_eq!(button.apply(16), 2);
    }

    #[test]
    fn test_replace() {
        assert_eq!(Button::Replace("1", "8").apply(101), 808);
        assert_eq!(Button::Replace("0", "8").apply(0), 8);
    }

    #[test]
    fn test_oct() {
        let button = Button::Octal;
        assert_eq!(button.apply(123), 173);
        assert_eq!(button.apply(173), 255);
    }

    #[test]
    fn test_bksp() {
        let button = Button::Backspace;
        assert_eq!(button.apply(26), 2);
        assert_eq!(button.apply(2), 0);
    }

    #[test]
    fn test_example() {
        let example = &"[9] [*9] [/2] [1->9] [oct] [bksp]";

        assert_eq!(Day05b::answer(example), 35332647);
    }
}
