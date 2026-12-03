use crate::util::Errors::FileLoadFailed;
use std::collections::HashMap;
use std::fs;
use std::hash::Hash;
use std::path::Path;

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


#[cfg(test)]
mod test {

    use std::collections::HashMap;

use rstest::rstest;

use crate::util::VecTools;

    #[rstest]
    #[case(
        vec![1u64, 2u64, 3u64], 
        HashMap::<u64, usize>::from([(1u64, 1usize), (2u64, 1usize), (3u64, 1usize)])
    )]
    fn test_grouping(#[case] input: Vec<u64>, #[case] output: HashMap<u64, usize>) {
        assert_eq!(input.group_and_count_by_key(), output)
    }



}