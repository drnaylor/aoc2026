use std::fmt::Display;

use crate::{puzzle::ReturnType::{Signed64, Unsigned64}, util::Errors};

#[derive(Debug)]
#[allow(dead_code)]
pub enum ReturnType {
    Unsigned64(u64),
    Signed64(i64)
}

impl Display for ReturnType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unsigned64(u) => write!(f, "{}", u),
            Signed64(i) => write!(f, "{}", i)
        }
    }
}

pub trait Puzzle {

    fn part1(&self) -> Result<ReturnType, Errors>;

    fn part2(&self) -> Result<ReturnType, Errors>;

    fn create() -> Box<dyn Puzzle> where Self: Sized;

}