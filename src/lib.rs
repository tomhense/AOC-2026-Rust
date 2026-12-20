pub mod days;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn default_input(day: u8) -> String {
	match day {
		1 => include_str!("../inputs/day_01/input.txt").to_owned(),
		2 => include_str!("../inputs/day_02/input.txt").to_owned(),
		3 => include_str!("../inputs/day_03/input.txt").to_owned(),
		5 => include_str!("../inputs/day_05/input.txt").to_owned(),
		6 => include_str!("../inputs/day_06/input.txt").to_owned(),
		7 => include_str!("../inputs/day_07/input.txt").to_owned(),
		8 => include_str!("../inputs/day_08/input.txt").to_owned(),
		10 => include_str!("../inputs/day_10/input.txt").to_owned(),
		11 => include_str!("../inputs/day_11/input.txt").to_owned(),
		_ => String::new(),
	}
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn run_day(day: u8, input: &str) -> String {
	match day {
		1 => format!("Part 1: {}\nPart 2: {}", days::day_01::part1(input), days::day_01::part2(input)),
		2 => format!("Part 1: {}\nPart 2: {}", days::day_02::part1(input), days::day_02::part2(input)),
		3 => format!("Part 1: {}\nPart 2: {}", days::day_03::part1(input), days::day_03::part2(input)),
		5 => format!("Part 1: {}\nPart 2: {}", days::day_05::part1(input), days::day_05::part2(input)),
		6 => format!("Part 1: {}\nPart 2: {}", days::day_06::part1(input), days::day_06::part2(input)),
		7 => format!("Part 1: {}", days::day_07::part1(input)),
		8 => format!("Part 1: {}\nPart 2: {}", days::day_08::part1(input), days::day_08::part2(input)),
		10 => format!("Part 1: {}", days::day_10::part1(input)),
		11 => format!("Part 1: {}\nPart 2: {}", days::day_11::part1(input), days::day_11::part2(input)),
		_ => format!("Day {day} is not enabled in the browser runner."),
	}
}
