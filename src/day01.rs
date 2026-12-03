use std::cmp::Ordering;

use crate::{puzzle::{Puzzle, ReturnType}, util::{Errors::{self}, VecTools, load_from}};
use itertools::Itertools;

pub struct Day01 {}

impl Puzzle for Day01 {

    fn part1(&self) -> Result<crate::puzzle::ReturnType, crate::util::Errors> {
        let input = parse_file(
         load_from("day01.txt")?.as_str()
        )?;

        Ok(ReturnType::Unsigned64(day1a_int(&input)))
    }

    fn part2(&self) -> Result<crate::puzzle::ReturnType, crate::util::Errors> {
        let input = parse_file(
         load_from("day01.txt")?.as_str()
        )?;

        Ok(ReturnType::Unsigned64(day1b_int(&input)))
    }
    
    fn create() -> Box<dyn Puzzle> {
        Box::new(Day01 {})
    }
}

fn day1a_int(input: &Vec<u64>) -> u64 {
    get_top_three_product_from_vec(input, |first, second| second.cmp(first))
}

fn day1b_int(input: &Vec<u64>) -> u64 {
    get_top_three_product_from_vec(input, |first, second| first.cmp(second))
}

fn parse_file(file: &str) -> Result<Vec<u64>, Errors> {
    Ok(file
        .lines()
        .filter(|x| !x.trim().is_empty())
        .map(|x| x.trim().parse::<u64>().unwrap())
        .collect()
    )
}

fn get_top_three_product_from_vec(input: &Vec<u64>, ordering: impl Fn(&usize, &usize) -> Ordering) -> u64 {
    input
        .group_and_count_by_key()
        .into_iter()
        .sorted_by(|(_, l1), (_, l2)| ordering(l1, l2))
        .map(|(k, _)| k)
        .take(3)
        .product()
}

#[cfg(test)]
mod test {
    use lazy_static::lazy_static;

use crate::day01::{day1a_int, day1b_int, parse_file};


    const TEST_INPUT: &str = "57
                              57
                              55
                              57
                              76
                              78
                              57
                              45
                              43
                              78
                              43
                              76
                              43
                              78
                              57
                              45
                              57
                              76
                              43
                              43
                              76
                              ";

    lazy_static! {
        static ref TEST_PARSED: Vec<u64> = vec! [
            57,
            57,
            55,
            57,
            76,
            78,
            57,
            45,
            43,
            78,
            43,
            76,
            43,
            78,
            57,
            45,
            57,
            76,
            43,
            43,
            76
        ];
    }

    #[test]
    fn test_parse() {
        let parsed = parse_file(TEST_INPUT).unwrap();
        assert_eq!(parsed, *TEST_PARSED);
    }

    #[test]
    fn test_day01_part1() {
        assert_eq!(day1a_int(&TEST_PARSED), 186276)
    }

    #[test]
    fn test_day01_part2() {
        assert_eq!(day1b_int(&TEST_PARSED), 193050)
    }

}