use std::collections::HashMap;
use std::fs::read_to_string;

pub struct Point {
    pub x: u32,
    pub y: u32,
}

pub fn process_part1(input: &str) -> String {
    let result = 0;
    let matrix = map2binary(input);
    // for line in matrix {
    //     for num in line {
    //         println!("{:?}", num.to_string());
    //     }
    // }

    // for (l, line) in matrix.iter().enumerate() {
    //     for (n, num) in line.iter().enumerate() {
    //         println!("{:}", num);
    //     }
    // }

    result.to_string()
}

pub fn find_squares(matrix: Vec<Vec<i8>>, coordinates: Point) -> u32 {
    let mut submatrixes: u32 = 0;

    let height = matrix.len();
    let width = matrix[0].len();

    let mut m: HashMap<Point, usize> = HashMap::new();

    for i in 0..height {
        for j in 0..width {
            if matrix[i][j] == 1 {
                for k in (j + 1)..width {
                    if matrix[i][k] == 1 {
                        m(j, k) += 1;
                    }
                }
            }
        }
    }
    let result: u32 = 3;
    result
}

pub fn map2binary(input: &str) -> Vec<Vec<i8>> {
    let lines = read_lines(input);
    let mut matrix: Vec<Vec<i8>> = vec![];
    for line in lines {
        let line_vec: Vec<char> = line.chars().collect();
        let mut l: Vec<i8> = vec![];
        for c in line_vec {
            if c == '#' {
                l.push(1);
            } else {
                l.push(0);
            }
        }
        matrix.push(l);
    }
    matrix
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
        assert_eq!(result, "0");
    }

    #[test]
    fn part2_works() {
        let input = "./sample.txt";
        let result = process_part2(input);
        assert_eq!(result, "0");
    }
}
