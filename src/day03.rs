use std::collections::{HashMap, HashSet};
use std::range;

use itertools::Itertools;

use crate::puzzle::ReturnType;
use crate::util::Errors::NoImplementationError;
use crate::{puzzle::Puzzle};
use crate::util::load_from;

pub struct Day03 {}

impl Puzzle for Day03 {
    fn part1(&self) -> Result<crate::puzzle::ReturnType, crate::util::Errors> {
        let input = parse_file(
         load_from("day03.txt")?.as_str()
        );

        Err(NoImplementationError)

        // Ok(ReturnType::Unsigned64(count_squares(&input)))
    }

    fn part2(&self) -> Result<crate::puzzle::ReturnType, crate::util::Errors> {
        Err(NoImplementationError)
    }

    fn create() -> Box<dyn Puzzle> where Self: Sized {
        Box::new(Day03 {})
    }
}

fn parse_file(input: &str) -> Vec<HashSet<u64>> {
    input.lines().map(|line| {
            line.char_indices().filter_map(|(loc, c)| {
                if c == '#' {
                    Some(loc as u64)
                } else {
                    None
                }
            }).collect()
        }).collect_vec()
}

fn count_squares(input: Vec<HashSet<u64>>) -> u64 {
    input
        .iter()
        .enumerate()
        .flat_map(|(first_row_idx, col)| {
            input.iter().enumerate().dropping(first_row_idx + 1).map(|(second_row_idx, other_col)| {
                let intersect = col.intersection(other_col).collect_vec();
                intersect.iter().flat_map(|i| intersect.iter().map(|j| (**i).abs_diff(**j))).filter(|x| )
                (1u64..intersect).sum::<u64>()
            })
        }).sum()
}

#[cfg(test)]
mod test {
    use std::collections::HashSet;

use rstest::rstest;

    use crate::day03::{count_squares, parse_file};

    #[rstest]
    #[case(
        "#...#\n\
         .....\n\
         .....\n\
         .....\n\
         #...#"
    , vec![HashSet::from([0, 4]), HashSet::new(), HashSet::new(), HashSet::new(), HashSet::from([0, 4])])]
    #[case(
        ".#..#\n\
         .....\n\
         .....\n\
         .#..#\n\
         ....."
    , vec![HashSet::from([1, 4]), HashSet::new(), HashSet::new(), HashSet::from([1, 4]), HashSet::new()])]
    #[case(
        ".....\n\
         .....\n\
         .##..\n\
         .##..\n\
         ....."
    , vec![HashSet::new(), HashSet::new(), HashSet::from([1, 2]), HashSet::from([1, 2]), HashSet::new()])]
    fn test_parse(#[case] input: &str, #[case] expected: Vec<HashSet<u64>>) {
        assert_eq!(parse_file(input), expected)
    }

    #[rstest]
    #[case(
        vec![HashSet::new(), HashSet::new(), HashSet::from([1, 2]), HashSet::from([1, 2]), HashSet::new()],
        1
    )]
    #[case(
        vec![HashSet::from([0, 4]), HashSet::from([2, 4]), HashSet::from([0, 2, 4])],
        2
    )]
    #[case(
        vec![HashSet::from([0, 2, 3, 4]), HashSet::from([1, 2, 4]), HashSet::from([0, 1, 3, 4]), HashSet::from([1, 3]), HashSet::from([1, 2, 4])],
        1
    )]
    fn test_count_squares(#[case] input: Vec<HashSet<u64>>, #[case] expected: u64) {
        assert_eq!(count_squares(input), expected)
    }

}