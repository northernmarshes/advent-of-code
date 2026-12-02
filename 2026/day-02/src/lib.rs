use std::fs::read_to_string;

pub fn process_part1(input: &str) -> String {
    let mut result = 0;
    let program: Vec<char> = read_lines(input)[0].chars().collect();
    let mut previous: &char = &'r';
    let mut previous_index: usize = 0;
    let mut distance: usize;

    let wheel: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    for instruction in &program {
        for (i, c) in wheel.iter().enumerate() {
            if instruction == c {
                if previous_index == i {
                    distance = 6;
                } else if previous_index > i {
                    distance = i + (6 - previous_index);
                } else {
                    distance = i - previous_index;
                }

                println!("A distance from {} to {} is {}", previous, c, distance);
                previous = c;
                previous_index = i;
                result += distance;
            }
        }
    }

    result.to_string()
}

pub fn process_part2(_input: &str) -> String {
    let result = 0;
    result.to_string()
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
        assert_eq!(result, "16");
    }

    #[test]
    fn part2_works() {
        let input = "./sample.txt";
        let result = process_part2(input);
        assert_eq!(result, "0");
    }
}
