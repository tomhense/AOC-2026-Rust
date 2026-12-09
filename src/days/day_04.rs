/*
Max blanks 8
6^8=1679616
*/

#[repr(i32)]
enum Color {
    UNKOWN = -1,
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

fn barcode(input: &str) -> i32 {
    return 0;
}

pub fn part1(input: &str) -> i32 {
    let mut sum = 0;
    for line in input.lines() {
        sum += barcode(line);
    }
    return sum;
}

pub fn part2(input: &str) -> i32 {
    return 0;
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    use std::fs;

    #[test]
    fn part1_test_inputs() {
        let cases = [("inputs/day_04/part_1/test_01.txt", 16)];

        for (path, expected) in cases {
            let input = fs::read_to_string(path).expect("unable to read test input");
            assert_eq!(part1(&input), expected, "{path}");
        }
    }
}
