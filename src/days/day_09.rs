pub fn part1(input: &str) -> i32 {
	return 0;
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
			("inputs/day_09/part_1/test_01.txt", 290521)
			("inputs/day_09/part_1/test_02.txt", 50104)
			("inputs/day_09/part_1/test_03.txt", 1853455)
		];

		for (path, expected) in cases {
			let input = fs::read_to_string(path).expect("unable to read test input");
			assert_eq!(part1(&input), expected, "{path}");
		}
	}
}
