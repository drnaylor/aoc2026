use crate::puzzle::{Puzzle, ReturnType};
use crate::util::{Node, load_from, parse_nodes};
use itertools::Itertools;

pub struct Day04 {}

impl Puzzle for Day04 {
    fn part1(&self) -> Result<ReturnType, crate::util::Errors> {
        let input = parse_file(
            load_from("day04.txt")?.as_str()
        );

        Ok(ReturnType::Unsigned64(sum_barcode_repetitions(&input)))
    }

    fn part2(&self) -> Result<ReturnType, crate::util::Errors> {
        let input = parse_file(
            load_from("day04.txt")?.as_str()
        );

        let flat_input: Vec<Node> = input.iter().flat_map(|h| h.iter().map(|x| x.clone())).collect_vec();

        Ok(ReturnType::Unsigned64(get_count_repetitions(&flat_input)))
    }

    fn create() -> Box<dyn Puzzle> where Self: Sized {
        Box::new(Day04 {})
    }
}

fn parse_file(p0: &str) -> Vec<Vec<Node>> {
    p0.lines().map(|line| parse_nodes(line, vec!['?'])).collect_vec()
}

fn get_count_repetitions(input: &Vec<Node>) -> u64 {
    (1..=input.len()).find_or_last(|x| walk(input, *x)).expect("That didn't work") as u64
}

fn sum_barcode_repetitions(input: &Vec<Vec<Node>>) -> u64 {
    input.iter().map(get_count_repetitions).sum()
}

impl Node {
    fn equal_or_null(&self, other: &Node) -> bool {
        *self == Node::NULL || *other == Node::NULL || *self == *other
    }
}

fn create_fill_blanks(chunk: Vec<&Node>, template: &Vec<Node>) -> Option<Vec<Node>> {
    let mut result: Vec<Node> = Vec::new();
    for (idx, left) in chunk.iter().enumerate() {
        // if the right is shorter, then treat it as matching.
        if let Some(right) = (*template).get(idx) {
            if left.equal_or_null(right) {
                result.push(if **left == Node::NULL { *right } else { **left });
            } else {
                // if we don't have two equal nodes, no good.
                return None
            }
        }
    }
    Some(result)
}

fn walk(nodes: &Vec<Node>, with_split: usize) -> bool {
    let mut template = Vec::new();
    for _ in 0..with_split {
        template.push(Node::NULL);
    }
    for chunk in &nodes.iter().chunks(with_split) {
        if let Some(result) = create_fill_blanks(chunk.collect_vec(), &template) {
            template = result;
        } else {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod test {
    use crate::day04::get_count_repetitions;
    use crate::util::Node;
    use rstest::rstest;

    #[rstest]
    #[case(vec![Node::R], 1)]
    #[case(vec![Node::R, Node::R], 1)]
    #[case(vec![Node::NULL, Node::R], 1)]
    #[case(vec![Node::NULL, Node::R, Node::NULL], 1)]
    #[case(vec![Node::Y, Node::R, Node::NULL], 2)]
    #[case(vec![Node::Y, Node::NULL, Node::NULL], 1)]
    #[case(vec![Node::O, Node::NULL, Node::NULL, Node::V, Node::NULL, Node::NULL, Node::NULL, Node::Y], 5)]
    #[case(vec![Node::NULL, Node::NULL, Node::B, Node::G, Node::NULL, Node::V, Node::NULL, Node::NULL], 4)]
    #[case(vec![Node::NULL, Node::NULL, Node::B, Node::NULL, Node::NULL, Node::NULL, Node::NULL, Node::NULL], 1)]
    #[case(vec![Node::NULL, Node::NULL, Node::B, Node::NULL, Node::NULL, Node::B, Node::NULL, Node::NULL], 1)]
    #[case(vec![
        Node::R,
        Node::R,
        Node::O,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::G,
        Node::NULL,
        Node::G,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::R,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::G,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::Y,
        Node::Y,
        Node::NULL,
        Node::V,
        Node::NULL,
        Node::O,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::V,
        Node::B,
        Node::NULL,
        Node::G,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::Y,
        Node::NULL,
        Node::NULL,
        Node::V,
        Node::NULL,
        Node::O,
        Node::R,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::R,
        Node::NULL,
        Node::O,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::NULL,
        Node::R,
        Node::NULL,
        Node::NULL,
        Node::V,
        Node::NULL,
        Node::R,
    ], 16)]
    fn test_get_count_repetitions(#[case] input: Vec<Node>, #[case] expected: u64) {
        assert_eq!(expected, get_count_repetitions(&input));
    }

}