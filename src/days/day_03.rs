fn count_squares(input: &str) -> i32 {
    return 0;
}

pub fn part1(input: &str) -> i32 {
    return count_squares(input);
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
        let cases = [
            ("inputs/day_03/part_1/test_01.txt", 1),
            ("inputs/day_03/part_1/test_02.txt", 1),
            ("inputs/day_03/part_1/test_03.txt", 1),
            ("inputs/day_03/part_1/test_04.txt", 1),
            ("inputs/day_03/part_1/test_05.txt", 2),
            ("inputs/day_03/part_1/test_06.txt", 2),
            ("inputs/day_03/part_1/test_07.txt", 2),
            ("inputs/day_03/part_1/test_08.txt", 2),
            ("inputs/day_03/part_1/test_09.txt", 5),
            ("inputs/day_03/part_1/test_10.txt", 30),
        ];

        for (path, expected) in cases {
            let input = fs::read_to_string(path).expect("unable to read test input");
            assert_eq!(part1(&input), expected, "{path}");
        }
    }
}
