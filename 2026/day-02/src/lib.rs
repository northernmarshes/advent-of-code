use std::fs::read_to_string;

pub struct Color {
    pub code: String,
    pub position: u8,
}

pub fn process_part1(input: &str) -> String {
    let result = 0;

    // Initialize colors
    let red: Color = Color {
        code: "r".to_string(),
        position: 0,
    };
    let orange: Color = Color {
        code: "o".to_string(),
        position: 1,
    };
    let yellow: Color = Color {
        code: "y".to_string(),
        position: 2,
    };
    let green: Color = Color {
        code: "g".to_string(),
        position: 3,
    };
    let blue: Color = Color {
        code: "b".to_string(),
        position: 4,
    };
    let violet: Color = Color {
        code: "r".to_string(),
        position: 5,
    };

    let wheel: Vec<Color> = vec![red, orange, yellow, green, blue, violet];
    result.to_string()
}

pub fn process_part2(input: &str) -> String {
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
