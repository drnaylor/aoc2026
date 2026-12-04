use std::collections::HashSet;

use itertools::Itertools;

use crate::puzzle::{Puzzle, ReturnType};
use crate::util::load_from;

pub struct Day03 {}

impl Puzzle for Day03 {
    fn part1(&self) -> Result<ReturnType, crate::util::Errors> {
        let input = parse_file(
         load_from("day03.txt")?.as_str()
        );

        Ok(ReturnType::Unsigned64(count_squares(&input)))
    }

    fn part2(&self) -> Result<ReturnType, crate::util::Errors> {
        let input = parse_file(
            load_from("day03.txt")?.as_str()
        );

        Ok(ReturnType::Unsigned64(count_all_squares(&input)))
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

fn count_squares(input: &Vec<HashSet<u64>>) -> u64 {
    input
        .iter()
        .enumerate()
        .flat_map(|(first_row_idx, col)| {
            input.iter().enumerate().dropping(first_row_idx + 1)
                // we use the first_row_idx in here and that's the end of it, so
                // we move it in so the borrow checker isn't worried about this function
                // outliving the iterator lifetime
                .map(move |(second_row_idx, other_col)| {
                    // here, we're looking for columns that are populated in both rows,
                    // so this creates a set that only contains the column indexes that
                    // exist in both
                    let intersect = col.intersection(other_col).collect_vec();

                    // this looks at the new set and finds any pair with a difference of
                    // the row distance between them (i.e., if we're comparing rows 1 and 3,
                    // we need values that are two spaces apart.
                    let result_vec = intersect.iter()
                        .flat_map(|i| intersect
                            .iter()
                            .filter(|j| **i < ***j) // avoids double counting if we make sure j is always bigger than i
                            .map(|j| (**i).abs_diff(**j))
                        )
                        .filter(|x| *x == second_row_idx as u64 - first_row_idx as u64)
                        .collect_vec();
                    result_vec.len() as u64
                })
            }).sum()
}

fn create_tuples(input: &Vec<HashSet<u64>>) -> Vec<(u64, u64)> {
    input.iter().enumerate().flat_map(|(first_row_idx, col_vec)| {
        col_vec.iter().map(move |col| (first_row_idx as u64, *col))
    })
        .sorted() // predictable iteration order
        .collect_vec()
}

fn scan_rotated_squares(input: &Vec<(u64, u64)>) -> u64 {
    // use a set for scanning data later.
    let set = input.iter().map(|x| *x).collect::<HashSet<_>>();

    let mut count: u64 = 0;

    for (row, col) in input {
        // we'll assume that this is the top most square, and secondarily not the right most one
        // we'll also not count squares aligned to the axes, we'll scan that using the method we
        // used in part 1
        // this means that when we get a tree in a row, we DO NOT scan that row or column for
        // other matches sidestepping the double counting problem that could still occur.

        // find all trees that are in this area
        for (row2, col2) in input {
            if (*row2 > *row) && (*col2 > *col) {
                let x_dif = *row2 - *row;
                let y_dif = *col2 - *col;
                // We have the TOPMOST (low row index) and RIGHTMOST (high column index)
                // we now need to check LEFT and DOWN from each point, so NEGATIVE col, POSITIVE row change
                // on the row and column respectively
                if *col >= x_dif // guard against negative columns
                    && set.contains(&(*row + y_dif, *col - x_dif))
                    && set.contains(&(*row2 + y_dif, *col2 - x_dif)) {
                    count += 1;
                }
            }
        }
    }

    count
}

fn count_all_squares(input: &Vec<HashSet<u64>>) -> u64 {
    count_squares(input) + scan_rotated_squares(&create_tuples(&input))
}

#[cfg(test)]
mod test {
    use std::collections::HashSet;

    use rstest::rstest;

    use crate::day03::{count_all_squares, count_squares, create_tuples, parse_file};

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
        vec![HashSet::from([0, 4]), HashSet::new(), HashSet::from([2, 4]), HashSet::new(), HashSet::from([0, 2, 4])],
        2
    )]
    #[case(
        vec![HashSet::from([0, 2, 3, 4]), HashSet::from([1, 2, 4]), HashSet::from([0, 1, 3, 4]), HashSet::from([1, 3]), HashSet::from([1, 2, 4])],
        1
    )]
    fn test_count_squares(#[case] input: Vec<HashSet<u64>>, #[case] expected: u64) {
        assert_eq!(count_squares(&input), expected)
    }

    #[rstest]
    #[case(
       vec![HashSet::new(), HashSet::new(), HashSet::from([1, 2]), HashSet::from([1, 2]), HashSet::new()],
       vec![(2, 1), (2, 2), (3, 1), (3, 2)]
    )]
    #[case(
        vec![HashSet::from([0, 4]), HashSet::new(), HashSet::from([2, 4]), HashSet::new(), HashSet::from([0, 2, 4])],
        vec![(0, 0), (0, 4), (2, 2), (2, 4), (4, 0), (4, 2), (4, 4)]
    )]
    #[case(
        vec![HashSet::from([0, 2, 3, 4]), HashSet::from([1, 2, 4]), HashSet::from([0, 1, 3, 4]), HashSet::from([1, 3]), HashSet::from([1, 2, 4])],
        vec![(0, 0), (0, 2), (0, 3), (0, 4), (1, 1), (1, 2), (1, 4), (2, 0), (2, 1), (2, 3), (2, 4), (3, 1), (3, 3), (4, 1), (4, 2), (4, 4)]
    )]
    fn test_create_tuples(#[case] input: Vec<HashSet<u64>>, #[case] expected: Vec<(u64, u64)>) {
        assert_eq!(create_tuples(&input), expected)
    }

    #[rstest]
    #[case(
        vec![HashSet::from([0, 3, 6]), HashSet::new(), HashSet::new(), HashSet::from([0, 3, 6]), HashSet::new(), HashSet::new(), HashSet::from([0, 3, 6])],
        6
    )]
    #[case(
        vec![HashSet::from([0, 2, 3, 4]), HashSet::from([1, 2, 4]), HashSet::from([0, 1, 3, 4]), HashSet::from([1, 3]), HashSet::from([1, 2, 4])],
        5
    )]
    #[case(
        vec![HashSet::from([0, 1, 2, 3, 4, 5, 6]), HashSet::from([0, 1, 2, 3, 4, 5, 6]), HashSet::from([0, 1, 2, 3, 4, 5, 6]), HashSet::from([0, 1, 2, 3, 4, 5, 6]), HashSet::from([0, 1, 2, 3, 4, 5, 6]), HashSet::from([0, 1, 2, 3, 4, 5, 6]), HashSet::from([0, 1, 2, 3, 4, 5, 6])],
        196
    )]
    fn test_count_all_squares(#[case] input: Vec<HashSet<u64>>, #[case] expected: u64) {
        assert_eq!(count_all_squares(&input), expected)
    }

}