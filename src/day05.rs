use crate::puzzle::{Puzzle, ReturnType};
use crate::util::load_from;
use itertools::Itertools;
use regex::{Captures, Regex};
use std::collections::{HashMap, HashSet};

pub struct Day05 {}

const TOKEN_REGEX: &str =
    r"\[((?<append>\d+)|(\*(?<multiplier>\d+))|(/(?<divider>\d+))|(?<replacer>(?<r1>(\d+))->(?<r2>(\d+)))|(?<oct>oct)|(?<bksp>bksp))]";

impl Puzzle for Day05 {
    fn part1(&self) -> Result<ReturnType, crate::util::Errors> {
        let input = create_tokens(
            load_from("day05.txt")?.as_str()
        );

        let results: HashSet<u64> = walk(&input, &HashSet::from([0]), &mut HashMap::new(), Limit::TIMES(3));

        Ok(ReturnType::Unsigned64(results.iter().sum::<u64>()))
    }

    fn part2(&self) -> Result<ReturnType, crate::util::Errors> {
        let input = create_tokens(
            load_from("day05.txt")?.as_str()
        );

        let results: HashSet<u64> = walk(&input, &HashSet::from([0]), &mut HashMap::new(), Limit::DIGITS(4));

        Ok(ReturnType::Unsigned64(results.iter().sum::<u64>()))
    }

    fn create() -> Box<dyn Puzzle> where Self: Sized {
        Box::new(Day05 {})
    }
}

fn create_tokens(input: &str) -> Vec<Tokens> {
    let re = Regex::new(TOKEN_REGEX).unwrap();

    re.captures_iter(input.trim()).filter_map(parse_token).collect_vec()
}

fn parse_token(token: Captures) -> Option<Tokens> {
    if let Some(m) = token.name("append") {
        Some(Tokens::APPEND(m.as_str().parse::<u64>().expect("parse error")))
    } else if let Some(m) = token.name("multiplier") {
        let a = m.as_str().parse::<u64>().expect("parse error");
        if a == 1 {
            None
        } else {
            Some(Tokens::MULTIPLIER(a))
        }
    } else if let Some(m) = token.name("divider") {
        let a = m.as_str().parse::<u64>().expect("parse error");
        if a == 1 {
            None
        } else {
            Some(Tokens::DIVIDER(a))
        }
    } else if let Some(_) = token.name("replacer") {
        Some(Tokens::REPLACER(
            token["r1"].to_string(),
            token["r2"].to_string()
        ))
    } else if let Some(_) = token.name("oct") {
        Some(Tokens::OCTAL)
    } else if let Some(_) = token.name("bksp") {
        Some(Tokens::BACKSPACE)
    } else {
        panic!("unknown token")
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
enum Tokens {
    APPEND(u64),
    MULTIPLIER(u64),
    DIVIDER(u64),
    REPLACER(String, String),
    OCTAL,
    BACKSPACE
}

impl Tokens {

    fn operate(&self, current: u64) -> u64 {
        match self {
            Tokens::APPEND(x) => current * 10 + x,
            Tokens::MULTIPLIER(x) => current * x,
            Tokens::DIVIDER(x) => current / x,
            Tokens::REPLACER(x, y) => current
                .to_string()
                .replace(x.as_str(), y.as_str())
                .parse::<u64>()
                .expect("parse error"),
            Tokens::OCTAL => format!("{current:o}").parse::<u64>().expect("parse error"),
            Tokens::BACKSPACE => current / 10
        }
    }

}

#[derive(Debug, Eq, PartialEq)]
enum Limit {
    TIMES(usize),
    DIGITS(u64)
}

impl Limit {
    fn valid_digit(&self, current: u64) -> bool {
        match self {
            Limit::TIMES(_) => true,
            Limit::DIGITS(x) => current == 0 || (current.ilog10() as u64) < *x
        }
    }

    fn decrement(&self) -> Limit {
        match self {
            Limit::TIMES(x) => Limit::TIMES(x.checked_sub(1).unwrap_or_else(|| 0usize)),
            Limit::DIGITS(x) => Limit::DIGITS(*x)
        }
    }
}

fn walk(tokens: &Vec<Tokens>, current_values: &HashSet<u64>, steps_taken: &mut HashMap<u64, HashSet<Tokens>>, limit: Limit) -> HashSet<u64> {
    if limit == Limit::TIMES(0) || current_values.len() == 0 {
        // nothing for this run
        HashSet::new()
    } else {
        let mut next_values = HashSet::new();
        // for each token, if the source number exists and a token is registered against it, we
        // don't bother continuing foe that token
        for current in current_values {
            for token in tokens {
                let used_tokens: &mut HashSet<Tokens> = steps_taken.entry(*current).or_insert_with(HashSet::new);
                if used_tokens.insert(token.clone()) {
                    let operated = token.operate(*current);
                    if limit.valid_digit(operated) {
                        next_values.insert(token.operate(*current));
                    }
                }
            }
        }

        walk(tokens, &next_values, steps_taken, limit.decrement()).union(&next_values).map(|x| *x).collect()
    }
}

#[cfg(test)]
mod test {
    use crate::day05::{Limit, TOKEN_REGEX, Tokens, create_tokens, parse_token, walk};
    use regex::Regex;
    use rstest::rstest;
    use std::collections::{HashMap, HashSet};

    #[rstest]
    #[case("[2]", Some(Tokens::APPEND(2)))]
    #[case("[*2]", Some(Tokens::MULTIPLIER(2)))]
    #[case("[/2]", Some(Tokens::DIVIDER(2)))]
    #[case("[*1]", None)]
    #[case("[/1]", None)]
    #[case("[1->2]", Some(Tokens::REPLACER(String::from("1"), String::from("2"))))]
    #[case("[oct]", Some(Tokens::OCTAL))]
    #[case("[bksp]", Some(Tokens::BACKSPACE))]
    fn test_token_paring(#[case] input: &str, #[case] expected: Option<Tokens>) {
        let captures = Regex::new(TOKEN_REGEX).unwrap().captures(input).unwrap();
        assert_eq!(parse_token(captures), expected);
    }

    #[rstest]
    #[case("[9] [*9] [/2] [1->9] [oct] [bksp]", vec![
        Tokens::APPEND(9),
        Tokens::MULTIPLIER(9),
        Tokens::DIVIDER(2),
        Tokens::REPLACER(String::from("1"), String::from("9")),
        Tokens::OCTAL,
        Tokens::BACKSPACE
    ])]
    fn test_create_tokens(#[case] input: &str, #[case] expected: Vec<Tokens>) {
        assert_eq!(create_tokens(input), expected);
    }

    #[rstest]
    #[case(0, 1, 1)]
    #[case(1, 11, 1)]
    #[case(2, 21, 1)]
    #[case(0, 0, 0)]
    #[case(9, 96, 6)]
    fn test_append_1(#[case] start: u64, #[case] end: u64, #[case] append: u64) {
        assert_eq!(Tokens::APPEND(append).operate(start), end);
    }

    #[test]
    fn test_walk() {
        // [9] [*9] [/2] [1->9] [oct] [bksp]
        let tokens = vec![
            Tokens::APPEND(9),
            Tokens::MULTIPLIER(9),
            Tokens::DIVIDER(2),
            Tokens::REPLACER(String::from("1"), String::from("9")),
            Tokens::OCTAL,
            Tokens::BACKSPACE
        ];
        let r = walk(&tokens, &HashSet::from([0]), &mut HashMap::new(), Limit::TIMES(3));
        assert_eq!(r.iter().map(|x| *x).sum::<u64>(), 4268);
    }

    #[rstest]
    #[case(1, 4, true)]
    #[case(11, 4, true)]
    #[case(111, 4, true)]
    #[case(1111, 4, true)]
    #[case(9999, 4, true)]
    #[case(10000, 4, false)]
    fn test_limit_digit(#[case] value: u64, #[case] digit_limit: u64, #[case] expected: bool) {
        assert_eq!(Limit::DIGITS(digit_limit).valid_digit(value), expected);
    }

    #[rstest]
    #[case(0, 0)]
    #[case(1, 0)]
    #[case(11, 10)]
    #[case(111, 110)]
    #[case(1111, 1110)]
    #[case(9999, 9998)]
    #[case(10000, 9999)]
    fn test_limit_decrement(#[case] start: usize, #[case] end: usize) {
        assert_eq!(Limit::TIMES(start).decrement(), Limit::TIMES(end));
    }

    #[test]
    fn test_walk_inf() {
        // [9] [*9] [/2] [1->9] [oct] [bksp]
        let tokens = vec![
            Tokens::APPEND(9),
            Tokens::MULTIPLIER(9),
            Tokens::DIVIDER(2),
            Tokens::REPLACER(String::from("1"), String::from("9")),
            Tokens::OCTAL,
            Tokens::BACKSPACE
        ];
        let r = walk(&tokens, &HashSet::from([0]), &mut HashMap::new(), Limit::DIGITS(4));
        assert_eq!(r.iter().map(|x| *x).sum::<u64>(), 35332647);
    }
}