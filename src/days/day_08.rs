use regex::regex;

struct PasswordSettings {
	seed: String,
	passwort_start: i64,
	passwort_length: i64
}

type Range = (usize, usize);


fn parse_input(input: &str) -> PasswordSettings {
	let mut seed: Option<String> = None;
	let mut password_start: Option<i64> = None;
	let mut password_length: Option<i64> = None;
	for line in input.lines() {
		if let Some(groups) = regex!(r"^Seed: ([a-z]+)$").captures(line) {
			seed = Some(groups[1].to_string());
		} else if let Some(groups) = regex!(r"^Password start: (\d+)$").captures(line) {
			password_start = Some(groups[1].parse().unwrap());
		} else if let Some(groups) = regex!(r"^Password length: (\d+)$").captures(line) {
			password_length = Some(groups[1].parse().unwrap());
		}
	}
	
	return PasswordSettings{
		seed: seed.expect("Missing seed"),
		passwort_start: password_start.expect("Missing password start"),
		passwort_length: password_length.expect("Missing password length")
	};
}

fn password_generator(password_settings: PasswordSettings) -> String {
	let mut extended_seed = password_settings.seed;
	let password_start = (password_settings.passwort_start - 1) as usize;
	let password_length = password_settings.passwort_length as usize;
	let mut step = 1;
	while extended_seed.len() < password_start + password_length {
		let range: Range = (step - 1, 2 * step - 1);
		let extension: String = (&extended_seed[range.0 .. range.1]).chars().rev().collect();
		extended_seed += &extension;
		step += 1;
	}

	return extended_seed[password_start .. password_start + password_length].to_string();
}

fn length_after_steps(seed_length: usize, steps: usize) -> u128 {
	seed_length as u128 + (steps as u128) * (steps as u128 + 1) / 2
}

fn password_character(seed: &str, mut index: usize, mut steps: usize) -> u8 {
	while index >= seed.len() {
		let mut low = 1;
		let mut high = steps;
		while low < high {
			let middle = low + (high - low) / 2;
			if length_after_steps(seed.len(), middle) > index as u128 {
				high = middle;
			} else {
				low = middle + 1;
			}
		}

		let previous_length = length_after_steps(seed.len(), low - 1) as usize;
		index = 2 * low - 2 - (index - previous_length);
		steps = low - 1;
	}

	seed.as_bytes()[index]
}

fn password_generator_without_expanding(password_settings: PasswordSettings) -> String {
	let password_start = (password_settings.passwort_start - 1) as usize;
	let password_length = password_settings.passwort_length as usize;
	let password_end = password_start + password_length;

	let mut low = 0;
	let mut high = 1;
	while length_after_steps(password_settings.seed.len(), high) < password_end as u128 {
		high *= 2;
	}
	while low < high {
		let middle = low + (high - low) / 2;
		if length_after_steps(password_settings.seed.len(), middle) >= password_end as u128 {
			high = middle;
		} else {
			low = middle + 1;
		}
	}

	let password: Vec<u8> = (password_start .. password_end)
		.map(|index| password_character(&password_settings.seed, index, low))
		.collect();
	String::from_utf8(password).unwrap()
}

pub fn part1(input: &str) -> String {
	let password_settings = parse_input(input);
	return password_generator(password_settings);
}

pub fn part2(input: &str) -> String {
	let mut password_settings = parse_input(input);
	password_settings.passwort_start += 100000000000000;

	return password_generator_without_expanding(password_settings);
}

#[cfg(test)]
mod tests {
	use super::{part1, part2};
	use std::fs;

	#[test]
	fn part1_test_inputs() {
		let cases = [("inputs/day_08/part_1/test_01.txt", "dceacbed")];

		for (path, expected) in cases {
			let input = fs::read_to_string(path).expect("unable to read test input");
			assert_eq!(part1(&input), expected, "{path}");
		}
	}

	#[test]
	fn part2_test_inputs() {
		let cases = [("inputs/day_08/part_1/test_01.txt", "edebcaac")];

		for (path, expected) in cases {
			let input = fs::read_to_string(path).expect("unable to read test input");
			assert_eq!(part2(&input), expected, "{path}");
		}
	}
}
