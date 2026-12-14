use std::fs::read_to_string;

pub fn process_part1(input: &str) -> String {
    find_squares(&map2binary(input)).to_string()
}

pub fn process_part2(input: &str) -> String {
    let mut result = 0;
    let mut matrix = map2binary(input);
    for line in &matrix {
        println!("{:?}", line);
    }

    for i in 0..(matrix.len()) {
        matrix = rotate_matrix(matrix.clone());

        println!("\n");

        for line in &matrix {
            println!("{:?}", line);
        }

        let sqares_found = find_squares(&matrix);
        println!("Adding{}", sqares_found);
        result += sqares_found;
    }
    result.to_string()
}

pub fn rotate_matrix(mut matrix: Vec<Vec<i8>>) -> Vec<Vec<i8>> {
    let mut m = matrix.len();
    let mut n = matrix[0].len();
    let mut row = 0;
    let mut col = 0;

    while row < m && col < n {
        let mut curr;

        if row + 1 == m || col + 1 == n {
            break;
        }

        let mut prev = matrix[row + 1][col];

        // Top row
        for i in col..n {
            curr = matrix[row][i];
            matrix[row][i] = prev;
            prev = curr;
        }
        row += 1;

        // Right
        for i in row..m {
            curr = matrix[i][n - 1];
            matrix[i][n - 1] = prev;
            prev = curr;
        }
        n -= 1;

        // Bottom
        if row < m {
            for i in ((col)..=(n - 1)).rev() {
                curr = matrix[m - 1][i];
                matrix[m - 1][i] = prev;
                prev = curr;
            }
        }
        m -= 1;

        // Left
        if col < n {
            for i in ((row)..=(m - 1)).rev() {
                println!("Counting down: {}", i);
                curr = matrix[i][col];
                matrix[i][col] = prev;
                prev = curr;
            }
        }
        col += 1;
    }
    matrix
}

pub fn find_squares(matrix: &Vec<Vec<i8>>) -> u32 {
    let matrix = matrix.clone();
    let mut res: u32 = 0;

    let l = matrix.len();

    for i in 0..l {
        for j in 0..l {
            if matrix[i][j] == 1 {
                for k in (j + 1)..l {
                    let side = k - j;
                    if matrix[i][k] == 1
                        && i + side < l
                        && matrix[i + side][j] == 1
                        && matrix[i + side][k] == 1
                    {
                        res += 1;
                    }
                }
            }
        }
    }
    res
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
        let input = "./samples/sample_01_1.txt";
        let result = process_part1(input);
        assert_eq!(result, "1");
    }

    #[test]
    fn part1_works_01_2() {
        let input = "./samples/sample_01_2.txt";
        let result = process_part1(input);
        assert_eq!(result, "1");
    }

    #[test]
    fn part1_works_01_3() {
        let input = "./samples/sample_01_3.txt";
        let result = process_part1(input);
        assert_eq!(result, "1");
    }

    #[test]
    fn part1_works_01_4() {
        let input = "./samples/sample_01_4.txt";
        let result = process_part1(input);
        assert_eq!(result, "1");
    }

    //Two
    #[test]
    fn part1_works_02_1() {
        let input = "./samples/sample_02_1.txt";
        let result = process_part1(input);
        assert_eq!(result, "2");
    }

    #[test]
    fn part1_works_02_2() {
        let input = "./samples/sample_02_2.txt";
        let result = process_part1(input);
        assert_eq!(result, "2");
    }

    #[test]
    fn part1_works_02_3() {
        let input = "./samples/sample_02_3.txt";
        let result = process_part1(input);
        assert_eq!(result, "2");
    }

    #[test]
    fn part1_works_02_4() {
        let input = "./samples/sample_02_4.txt";
        let result = process_part1(input);
        assert_eq!(result, "2");
    }
    //Five
    #[test]
    fn part1_works_05() {
        let input = "./samples/sample_05.txt";
        let result = process_part1(input);
        assert_eq!(result, "5");
    }

    //Thirty
    #[test]
    fn part1_works_30() {
        let input = "./samples/sample_30.txt";
        let result = process_part1(input);
        assert_eq!(result, "30");
    }

    // Part 2

    #[test]
    fn part2_works_01_1() {
        let input = "./samples/sample_p2_01_1.txt";
        let result = process_part2(input);
        assert_eq!(result, "1");
    }

    #[test]
    fn part2_works_01_2() {
        let input = "./samples/sample_p2_01_2.txt";
        let result = process_part2(input);
        assert_eq!(result, "1");
    }

    #[test]
    fn part2_works_01_3() {
        let input = "./samples/sample_p2_01_3.txt";
        let result = process_part2(input);
        assert_eq!(result, "1");
    }

    #[test]
    fn part2_works_01_4() {
        let input = "./samples/sample_p2_01_4.txt";
        let result = process_part2(input);
        assert_eq!(result, "1");
    }

    #[test]
    fn part2_works_05_1() {
        let input = "./samples/sample_p2_05_1.txt";
        let result = process_part2(input);
        assert_eq!(result, "5");
    }

    #[test]
    fn part2_works_06_1() {
        let input = "./samples/sample_p2_06_1.txt";
        let result = process_part2(input);
        assert_eq!(result, "6");
    }

    #[test]
    fn part2_works_06_2() {
        let input = "./samples/sample_p2_06_2.txt";
        let result = process_part2(input);
        assert_eq!(result, "6");
    }

    #[test]
    fn part2_works_196_1() {
        let input = "./samples/sample_p2_196_1.txt";
        let result = process_part2(input);
        assert_eq!(result, "196");
    }
}
