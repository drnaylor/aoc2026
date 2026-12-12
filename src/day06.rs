use crate::puzzle::{Puzzle, ReturnType};
use crate::util::Errors::NoImplementationError;
use crate::util::load_from;
use std::collections::{HashMap, HashSet};

pub struct Day06 {}

impl Puzzle for Day06 {
    fn part1(&self) -> Result<ReturnType, crate::util::Errors> {
        let mut input = parse_nodes(
            load_from("day06.txt")?.as_str()
        );

        let node = reduce_to_middle(&mut input);

        Ok(ReturnType::Unsigned64(node as u64))
    }

    fn part2(&self) -> Result<ReturnType, crate::util::Errors> {
        let input = parse_nodes(
            load_from("day06.txt")?.as_str()
        );

        Err(NoImplementationError)
    }

    fn create() -> Box<dyn Puzzle> where Self: Sized {
        Box::new(Day06 {})
    }
}

fn parse_nodes(input: &str) -> HashMap<usize, HashSet<usize>> {
    let mut nodes = HashMap::new();
    for line in input.lines() {
        if let Some((id, links)) = line.split_once("-") {
            let id_u = id.parse::<usize>().unwrap();
            let links_u: HashSet<usize> = links.split(",").map(|x| x.parse::<usize>().unwrap()).collect();

            // forward links
            nodes.entry(id_u).and_modify(|s: &mut HashSet<usize>| {
                for link in &links_u {
                    s.insert(*link);
                }
            }).or_insert_with(|| links_u.clone());

            // backwards links
            for link in links_u {
                nodes.entry(link).and_modify(|s: &mut HashSet<usize>| {
                    s.insert(id_u);
                }).or_insert_with(|| HashSet::from([id_u]));
            }
        }
    }

    nodes
}

fn reduce_to_middle(input: &mut HashMap<usize, HashSet<usize>>) -> usize {
    while input.len() > 1 {
        // first, find all nodes with less than 4 links and bin them
        input.retain(|_, links| links.len() == 4);
        let remaining_keys: HashSet<usize> = input.keys().map(|x| *x).collect();

        // otherwise for each remaining entry, only keep nodes that are left
        for (_, nodes) in input.iter_mut() {
            nodes.retain(|x| remaining_keys.contains(x));
        }
    }

    // if we have one element left, that's it!
    input.keys().next().unwrap().clone()
}

#[cfg(test)]
mod test {
    use crate::day06::{parse_nodes, reduce_to_middle};
    use lazy_static::lazy_static;
    use std::collections::{HashMap, HashSet};

    const TEST_INPUT: &str = "7-8\n\
                              6-9,8\n\
                              1-4,6\n\
                              5-7,6,2\n\
                              9-2,4\n\
                              3-1\n\
                              8-3\n\
                              ";

    lazy_static! {
        static ref TEST_MAP: HashMap<usize, HashSet<usize>> = HashMap::from([
            (7, HashSet::from([8, 5])),
            (6, HashSet::from([9, 8, 1, 5])),
            (1, HashSet::from([4, 6, 3])),
            (5, HashSet::from([7, 6, 2])),
            (9, HashSet::from([2, 4, 6])),
            (3, HashSet::from([1, 8])),
            (8, HashSet::from([3, 6, 7])),
            (2, HashSet::from([5, 9])),
            (4, HashSet::from([1, 9])),
        ]);
    }

    #[test]
    fn test_parse_nodes() {
        assert_eq!(parse_nodes(TEST_INPUT), *TEST_MAP)
    }

    #[test]
    fn test_reduce_to_middle() {
        let mut test_map = TEST_MAP.clone();
        println!("{:?}", test_map);
        assert_eq!(reduce_to_middle(&mut test_map), 6)
    }

}