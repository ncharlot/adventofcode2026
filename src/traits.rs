use crate::tools::Point;

pub trait Answer {}

impl Answer for usize {}
impl Answer for Point {}
impl Answer for String {}

pub trait Day<A: Answer + std::fmt::Debug = usize> {
    fn answer(content: &str) -> A;

    fn formatted_answer(content: &str) -> String {
        format!("{:?}", Self::answer(content))
    }
}
