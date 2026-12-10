use crate::util::Errors::FileLoadFailed;
use std::collections::HashMap;
use std::fs;
use std::hash::Hash;
use std::path::Path;
use itertools::Itertools;

pub fn load_from(filename: &str) -> Result<String, Errors> {
    let path = format!("data{}{}", std::path::MAIN_SEPARATOR, filename);
    let data_file = Path::new(path.as_str());
    fs::read_to_string(data_file).map_err(|x| FileLoadFailed(x))
}

pub trait VecTools<T: Eq + Hash + Copy> {
    fn group_and_count_by_key(&self) -> HashMap<T, usize>;
}

impl<T: Eq + Hash + Copy> VecTools<T> for Vec<T> {
    fn group_and_count_by_key(&self) -> HashMap<T, usize> {
        let mut map: HashMap<T, usize> = HashMap::new();

        for value in self {
            map.entry(*value).and_modify(|x| *x += 1usize).or_insert(1);
        }
        map
    }
}

#[derive(Debug)]
#[allow(dead_code)]
pub enum Errors {
    FileLoadFailed(std::io::Error),
    NoImplementationError,
    BadResult(String)
}

#[derive(Hash, PartialEq, Eq, PartialOrd, Copy, Clone, Debug)]
#[repr(u64)]
pub enum Node {
    NULL = 0,
    R = 1,
    O = 2,
    Y = 3,
    G = 4,
    B = 5,
    V = 6
}

pub fn parse_nodes(input: &str, unknown_chars: Vec<char>) -> Vec<Node> {
    let mut values: Vec<Node> = Vec::new();
    for c in input.chars() {
        let s: Option<Node> = match c {
            'r' => Some(Node::R),
            'o' => Some(Node::O),
            'y' => Some(Node::Y),
            'g' => Some(Node::G),
            'b' => Some(Node::B),
            'v' => Some(Node::V),
            c if unknown_chars.iter().contains(&c) => Some(Node::NULL),
            _ => None
        };

        if let Some(v) = s {
            values.push(v);
        }
    };
    values
}

#[cfg(test)]
mod test {

    use std::collections::HashMap;

use rstest::rstest;

use crate::util::{Node, VecTools};

    #[rstest]
    #[case(
        vec![1u64, 2u64, 3u64], 
        HashMap::<u64, usize>::from([(1u64, 1usize), (2u64, 1usize), (3u64, 1usize)])
    )]
    fn test_grouping(#[case] input: Vec<u64>, #[case] output: HashMap<u64, usize>) {
        assert_eq!(input.group_and_count_by_key(), output)
    }

    #[rstest]
    #[case("roygbv ", vec![Node::R, Node::O, Node::Y, Node::G, Node::B, Node::V])]
    #[case("rrr bb ", vec![Node::R, Node::R, Node::R, Node::B, Node::B])]
    fn test_parse_node_with_no_unknown(#[case] s: &str, #[case] expected: Vec<Node>) {
        assert_eq!(crate::util::parse_nodes(s, Vec::new()), expected)
    }


    #[rstest]
    #[case("roygbv? ", vec![Node::R, Node::O, Node::Y, Node::G, Node::B, Node::V, Node::NULL,])]
    #[case("rrr?bb ", vec![Node::R, Node::R, Node::R, Node::NULL, Node::B, Node::B])]
    fn test_parse_node_with_question_unknown(#[case] s: &str, #[case] expected: Vec<Node>) {
        assert_eq!(crate::util::parse_nodes(s, vec!['?']), expected)
    }

}