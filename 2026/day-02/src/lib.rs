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

pub fn process_part2(input: &str) -> String {
    let result = 0;
    let program: Vec<char> = read_lines(input)[0].chars().collect();
    for instruction in program {
        let distance = calculate_distance(instruction, 'r');
        println!("The distance between {} and r is {}", instruction, distance);
    }
    result.to_string()
}

fn calculate_distance(one: char, two: char) -> usize {
    let wheel: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut index_1: usize = 0;
    let mut index_2: usize = 0;
    let distance: usize;

    for (i, char) in wheel.iter().enumerate() {
        if &one == char {
            index_1 = i;
        }
    }

    for (i, char) in wheel.iter().enumerate() {
        if &two == char {
            index_2 = i;
        }
    }

    if index_1 < index_2 {
        distance = index_2 - index_1;
    } else if index_1 == index_2 {
        distance = 0;
    } else {
        distance = index_2 + (6 - index_1);
    }

    distance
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
        assert_eq!(result, "32");
    }
}
