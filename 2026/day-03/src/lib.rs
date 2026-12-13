use std::collections::HashMap;
use std::fs::read_to_string;

// pub struct Point {
//     pub x: usize,
//     pub y: usize,
// }
//
// impl Point {
//     fn new(x: &usize, y: &usize) -> Point {
//         Point {
//             x: x.clone(),
//             y: y.clone(),
//         }
//     }
// }

pub fn process_part1(input: &str) -> String {
    let matrix = map2binary(input);
    let result = find_squares(matrix);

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

pub fn find_squares(matrix: Vec<Vec<i8>>) -> u32 {
    let mut submatrixes: u32 = 0;

    let height = matrix.len();
    let width = matrix[0].len();

    let mut m: HashMap<(usize, usize), u32> = HashMap::new();

    for i in 0..height {
        for j in 0..width {
            if matrix[i][j] == 1 {
                for k in (j + 1)..width {
                    if matrix[i][k] == 1 {
                        // let p = Point::new(&j, &k);
                        // m.insert((j, k), 1);
                        m.entry((j, k))
                            .and_modify(|couter| *couter += 1)
                            .or_insert(1);
                        // m[(j, k)] += 1;
                    }
                }
            }
        }
    }
    for (u, _it) in &m {
        submatrixes += (m[u] * (m[u] - 1)) / 2;
    }
    submatrixes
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
    // One
    #[test]
    fn part1_works_01_1() {
        let input = "./sample_01_1.txt";
        let result = process_part1(input);
        assert_eq!(result, "1");
    }

    #[test]
    fn part1_works_01_2() {
        let input = "./sample_01_2.txt";
        let result = process_part1(input);
        assert_eq!(result, "1");
    }

    #[test]
    fn part1_works_01_3() {
        let input = "./sample_01_3.txt";
        let result = process_part1(input);
        assert_eq!(result, "1");
    }

    #[test]
    fn part1_works_01_4() {
        let input = "./sample_01_4.txt";
        let result = process_part1(input);
        assert_eq!(result, "1");
    }

    //Two
    #[test]
    fn part1_works_02_1() {
        let input = "./sample_02_1.txt";
        let result = process_part1(input);
        assert_eq!(result, "2");
    }

    #[test]
    fn part1_works_02_2() {
        let input = "./sample_02_2.txt";
        let result = process_part1(input);
        assert_eq!(result, "2");
    }

    #[test]
    fn part1_works_02_3() {
        let input = "./sample_02_3.txt";
        let result = process_part1(input);
        assert_eq!(result, "2");
    }

    #[test]
    fn part1_works_02_4() {
        let input = "./sample_02_4.txt";
        let result = process_part1(input);
        assert_eq!(result, "2");
    }
    //Five
    #[test]
    fn part1_works_05() {
        let input = "./sample_05.txt";
        let result = process_part1(input);
        assert_eq!(result, "5");
    }

    //Thirty
    #[test]
    fn part1_works_30() {
        let input = "./sample_30.txt";
        let result = process_part1(input);
        assert_eq!(result, "30");
    }

    // #[test]
    // fn part2_works() {
    //     let input = "./sample.txt";
    //     let result = process_part2(input);
    //     assert_eq!(result, "0");
    // }
}
