use std::collections::HashMap;
use std::fs::read_to_string;

pub fn process_part1(input: &str) -> String {
    let lines = read_lines(input);
    let mut ids: Vec<i32> = Vec::new();
    for line in lines {
        let id = line.parse::<i32>().unwrap();
        ids.push(id);
    }
    frequency_sort(&mut ids);
    let result = ids[0] * ids[1] * ids[2];
    result.to_string()
}

pub fn process_part2(input: &str) -> String {
    let lines = read_lines(input);
    let mut ids: Vec<i32> = Vec::new();
    for line in lines {
        let id = line.parse::<i32>().unwrap();
        ids.push(id);
    }
    frequency_sort(&mut ids);
    let l = ids.len();
    let result = ids[l - 1] * ids[l - 2] * ids[l - 3];
    result.to_string()
}

fn frequency_map(nums: &[i32]) -> HashMap<i32, usize> {
    // create a frequency map
    let mut map = HashMap::new();
    for &n in nums {
        *map.entry(n).or_insert(0) += 1;
    }
    map
}

fn position_map(nums: &[i32]) -> HashMap<i32, usize> {
    // create a position map
    let mut map = HashMap::new();
    for (pos, &n) in nums.iter().enumerate() {
        map.insert(n, pos);
    }
    map
}

fn frequency_sort(nums: &mut Vec<i32>) {
    // sort numbers by frequency
    let freq_map = frequency_map(nums);
    let pos_map = position_map(nums);
    nums.sort_unstable_by(|a, b| pos_map.get(b).unwrap().cmp(pos_map.get(a).unwrap()));
    nums.dedup();
    nums.sort_by(|a, b| freq_map.get(b).unwrap().cmp(freq_map.get(a).unwrap()))
}

pub fn read_lines(name: &str) -> Vec<String> {
    read_to_string(name)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_works() {
        let input = "./sample.txt";
        let result = process_part1(input);
        assert_eq!(result, "186276");
    }

    #[test]
    fn part2_works() {
        let input = "./sample.txt";
        let result = process_part2(input);
        assert_eq!(result, "193050");
    }
}
