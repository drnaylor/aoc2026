use std::collections::HashMap;

use crate::{puzzle::Puzzle};
use crate::util::load_from;

pub struct Day02 {}

impl Puzzle for Day02 {

    fn part1(&self) -> Result<crate::puzzle::ReturnType, crate::util::Errors> {
        let input: Vec<Node> = parse_file(
         load_from("day02.txt")?.as_str()
        );

        Ok(crate::puzzle::ReturnType::Unsigned64(walk(&input)))
    }

    fn part2(&self) -> Result<crate::puzzle::ReturnType, crate::util::Errors> {
        let input: Vec<Node> = parse_file(
         load_from("day02.txt")?.as_str()
        );

        Ok(crate::puzzle::ReturnType::Unsigned64(determine_maximum_distance(&count_nodes(&input))))
    }
    
    fn create() -> Box<dyn Puzzle> {
        Box::new(Day02 {})
    }
}

#[derive(Hash, PartialEq, Eq, PartialOrd, Copy, Clone, Debug)]
#[repr(u64)]
enum Node {
    NULL = 0,
    R = 1,
    O = 2,
    Y = 3,
    G = 4,
    B = 5,
    V = 6
}

impl Node {

    fn distance_to(&self, next: &Node) -> u64 {
        if *next == Node::NULL {
            0
        }
        else if *self == *next {
            6
        } else if *self < *next {
            (*next as u64) - (*self as u64)
        } else {
            6u64 - ((*self as u64) - (*next as u64))
        }
    }

}

fn walk(input: &Vec<Node>) -> u64 {
    let mut step: u64 = 0;
    // We start on a Red
    let mut prev_node: &Node = &Node::R;
    for node in input {
        step += prev_node.distance_to(node);
        prev_node = node;
    }

    step
}

fn count_nodes(input: &Vec<Node>) -> HashMap<Node, u64> {
    let mut counter: HashMap<Node, u64> = HashMap::new();
    for node in input {
        counter.entry(*node).and_modify(|cnt| *cnt += 1).or_insert(1);
    }

    counter
}

fn determine_maximum_distance(input: &HashMap<Node, u64>) -> u64 {
    let mut current_node: Node = Node::R;
    let mut distance: u64 = 0;
    let order = vec![Node::R, Node::V, Node::B, Node::G, Node::Y, Node::O];

    for node in order {
        if let Some(count) = input.get(&node) {
            distance += current_node.distance_to(&node) + (6 * (count - 1));
            current_node = node.clone();
        }
    }

    distance
}

fn parse_file(input: &str) -> Vec<Node> {
    let mut values: Vec<Node> = Vec::new();
    for c in input.chars() {
        let s: Option<Node> = match c {
            'r' => Some(Node::R),
            'o' => Some(Node::O),
            'y' => Some(Node::Y),
            'g' => Some(Node::G),
            'b' => Some(Node::B),
            'v' => Some(Node::V),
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

    use crate::day02::count_nodes;
    use crate::day02::determine_maximum_distance;
use crate::day02::parse_file;
    use crate::day02::Node;
    use crate::day02::walk;

    #[rstest]
    #[case("roygbv ", vec![Node::R, Node::O, Node::Y, Node::G, Node::B, Node::V])]
    #[case("rrr bb ", vec![Node::R, Node::R, Node::R, Node::B, Node::B])]
    fn test_parse_file(#[case] s: &str, #[case] expected: Vec<Node>) {
        assert_eq!(parse_file(s), expected)
    }

    #[rstest]
    // R
    #[case(Node::R, Node::O, 1)]
    #[case(Node::R, Node::Y, 2)]
    #[case(Node::R, Node::G, 3)]
    #[case(Node::R, Node::B, 4)]
    #[case(Node::R, Node::V, 5)]
    #[case(Node::R, Node::R, 6)]
    // O
    #[case(Node::O, Node::Y, 1)]
    #[case(Node::O, Node::G, 2)]
    #[case(Node::O, Node::B, 3)]
    #[case(Node::O, Node::V, 4)]
    #[case(Node::O, Node::R, 5)]
    #[case(Node::O, Node::O, 6)]
    // Y
    #[case(Node::Y, Node::G, 1)]
    #[case(Node::Y, Node::B, 2)]
    #[case(Node::Y, Node::V, 3)]
    #[case(Node::Y, Node::R, 4)]
    #[case(Node::Y, Node::O, 5)]
    #[case(Node::Y, Node::Y, 6)]
    // G
    #[case(Node::G, Node::B, 1)]
    #[case(Node::G, Node::V, 2)]
    #[case(Node::G, Node::R, 3)]
    #[case(Node::G, Node::O, 4)]
    #[case(Node::G, Node::Y, 5)]
    #[case(Node::G, Node::G, 6)]
    // B
    #[case(Node::B, Node::V, 1)]
    #[case(Node::B, Node::R, 2)]
    #[case(Node::B, Node::O, 3)]
    #[case(Node::B, Node::Y, 4)]
    #[case(Node::B, Node::G, 5)]
    #[case(Node::B, Node::B, 6)]
    // V
    #[case(Node::V, Node::R, 1)]
    #[case(Node::V, Node::O, 2)]
    #[case(Node::V, Node::Y, 3)]
    #[case(Node::V, Node::G, 4)]
    #[case(Node::V, Node::B, 5)]
    #[case(Node::V, Node::V, 6)]
    // NULL
    #[case(Node::NULL, Node::R, 1)]
    #[case(Node::NULL, Node::O, 2)]
    #[case(Node::NULL, Node::Y, 3)]
    #[case(Node::NULL, Node::G, 4)]
    #[case(Node::NULL, Node::B, 5)]
    #[case(Node::NULL, Node::V, 6)]
    // NULL
    #[case(Node::R, Node::NULL, 0)]
    #[case(Node::O, Node::NULL, 0)]
    #[case(Node::Y, Node::NULL, 0)]
    #[case(Node::G, Node::NULL, 0)]
    #[case(Node::B, Node::NULL, 0)]
    #[case(Node::V, Node::NULL, 0)]
    fn test_node_distance_to(#[case] start: Node, #[case] end: Node, #[case] expected: u64) {
        assert_eq!(start.distance_to(&end), expected);
    }

    #[rstest]
    #[case(vec![Node::O, Node::B, Node::B, Node::V, Node::B], 16)]
    #[case(vec![Node::R, Node::O, Node::Y, Node::G, Node::B, Node::V], 11)]
    #[case(vec![Node::V, Node::B, Node::G, Node::Y, Node::O, Node::R], 30)]
    #[case(vec![Node::V, Node::V, Node::V, Node::V, Node::V, Node::V], 35)]
    fn test_walk(#[case] seq: Vec<Node>, #[case] expected: u64) {
        assert_eq!(walk(&seq), expected)
    }

    #[rstest]
    #[case(vec![Node::O, Node::B, Node::B, Node::V, Node::B], HashMap::from([
        (Node::O, 1), (Node::B, 3), (Node::V, 1)
    ]))]
    #[case(vec![Node::R, Node::O, Node::Y, Node::G, Node::B, Node::V], HashMap::from([
        (Node::R, 1), (Node::O, 1), (Node::Y, 1), (Node::G, 1), (Node::B, 1), (Node::V, 1)
    ]))]
    #[case(vec![Node::V, Node::B, Node::G, Node::Y, Node::O, Node::R], HashMap::from([
        (Node::R, 1), (Node::O, 1), (Node::Y, 1), (Node::G, 1), (Node::B, 1), (Node::V, 1)
    ]))]
    #[case(vec![Node::V, Node::V, Node::V, Node::V, Node::V, Node::V], HashMap::from([
        (Node::V, 6)
    ]))]
    fn test_count(#[case] seq: Vec<Node>, #[case] expected: HashMap<Node, u64>) {
        assert_eq!(count_nodes(&seq), expected)
    }

    #[rstest]
    #[case(HashMap::from([(Node::R, 2), (Node::B, 2), (Node::Y, 2)]), 32)]
    #[case(HashMap::from([(Node::R, 1), (Node::V, 3), (Node::B, 1), (Node::G, 1)]), 33)]
    #[case(HashMap::from([(Node::R, 1), (Node::V, 1), (Node::O, 4), (Node::Y, 3), (Node::G, 1)]), 55)]
    #[case(HashMap::from([(Node::R, 3), (Node::V, 3), (Node::O, 3), (Node::Y, 3), (Node::G, 3), (Node::B, 3)]), 103)]
    fn test_maximum_walk(#[case] seq: HashMap<Node, u64>, #[case] expected: u64) {
        assert_eq!(determine_maximum_distance(&seq), expected)
    }

}