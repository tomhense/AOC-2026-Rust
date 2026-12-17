pub fn part1(input: &str) -> String {
	return "".to_string();
}

pub fn part2(input: &str) -> String {
	return "".to_string();
}

#[cfg(test)]
mod tests {
	use super::{part1, part2};
	use std::fs;

	#[test]
	fn part1_test_inputs() {
		let cases = [("inputs/day_07/part_1/test_01.txt", "dceacbed")];

		for (path, expected) in cases {
			let input = fs::read_to_string(path).expect("unable to read test input");
			assert_eq!(part1(&input), expected, "{path}");
		}
	}
}
