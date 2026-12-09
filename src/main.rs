mod days;

fn main() {
	let day_01_input =
		std::fs::read_to_string("inputs/day_01/input.txt").expect("Unable to read day 01 input");
	println!("Day 01 Part 1: {}", days::day_01::part1(&day_01_input));
	println!("Day 01 Part 2: {}", days::day_01::part2(&day_01_input));

	let day_02_input =
		std::fs::read_to_string("inputs/day_02/input.txt").expect("Unable to read day 02 input");
	println!("Day 02 Part 1: {}", days::day_02::part1(&day_02_input));
	println!("Day 02 Part 2: {}", days::day_02::part2(&day_02_input));

	let day_03_input =
		std::fs::read_to_string("inputs/day_03/input.txt").expect("Unable to read day 03 input");
	println!("Day 03 Part 1: {}", days::day_03::part1(&day_03_input));
	println!("Day 03 Part 2: {}", days::day_03::part2(&day_03_input));

	//let day_04_input =
	//	  std::fs::read_to_string("inputs/day_04/input.txt").expect("Unable to read day 04 input");
	//println!("Day 04 Part 1: {}", days::day_04::part1(&day_04_input));
	//println!("Day 04 Part 2: {}", days::day_04::part2(&day_04_input));
	
	let day_05_input =
		std::fs::read_to_string("inputs/day_05/input.txt").expect("Unable to read day 05 input");
	println!("Day 05 Part 1: {}", days::day_05::part1(&day_05_input));
	println!("Day 05 Part 2: {}", days::day_05::part2(&day_05_input));
	
	let day_06_input =
		std::fs::read_to_string("inputs/day_06/input.txt").expect("Unable to read day 06 input");
	println!("Day 06 Part 1: {}", days::day_06::part1(&day_06_input));
	println!("Day 06 Part 2: {}", days::day_06::part2(&day_06_input));

	let day_07_input =
		std::fs::read_to_string("inputs/day_07/input.txt").expect("Unable to read day 07 input");
	println!("Day 07 Part 1: {}", days::day_07::part1(&day_07_input));
	println!("Day 07 Part 2: {}", days::day_07::part2(&day_07_input));
}
