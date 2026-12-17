use std::{println};
use regex::{regex};
use rayon::prelude::*;

#[derive(Debug, Eq, Hash, PartialEq)]
enum Op {
	Add,
	Sub,
}

#[derive(Debug, Eq, Hash, PartialEq)]
enum CondType {
	None,
	Less,
	Greater,
}

#[derive(Eq, Hash, PartialEq)]
struct Instruction {
	op: Op,
	value: i64,
	cond_type: CondType,
	cond_value: i64,
}

fn parse_input(input: &str) -> Vec<Instruction> {
	let mut instructions: Vec<Instruction> = Vec::new();
	let re = regex!(r"^acc = (?:acc \+ (?<add>-?\d+)|(?<sub>-?\d+) - acc)(?: if acc (?<cmp>[<>]) (?<cond>-?\d+))?$");

	for line in input.lines() {
		if let Some(groups) = re.captures(line) {
			let (op, value) = if let Some(add) = groups.name("add") {
				(Op::Add, add.as_str().parse::<i64>().unwrap())
			} else {
				(Op::Sub, groups.name("sub").unwrap().as_str().parse::<i64>().unwrap())
			};

			let (cond_type, cond_value) = match (groups.name("cmp"), groups.name("cond")) {
				(Some(cmp), Some(c_val)) => {
					let cond_type = if cmp.as_str() == "<" {
						CondType::Less
					} else {
						CondType::Greater
					};
					let cond_value = c_val.as_str().parse::<i64>().unwrap();
					(cond_type, cond_value)
				}
				_ => (CondType::None, 0),
			};

			
			if cond_type == CondType::None && line.contains("if") {
				println!("Skipped condition on line: {:?}", line);
			}

			instructions.push(Instruction {
				op,
				value,
				cond_type,
				cond_value,
			});
		} else {
			println!("Error line was no match: {}", line);
		}
	}
	return instructions;
}

fn run_program(instructions: &Vec<Instruction>, initial_acc: i64) -> i64 {
	let mut acc = initial_acc;
	for instruction in instructions {
		//println!("Instruction: value={} cond_type={:?} cond_value={}", instruction.value, instruction.cond_type, instruction.cond_value);

		if instruction.cond_type == CondType::None || (instruction.cond_type == CondType::Less && acc < instruction.cond_value) || (instruction.cond_type == CondType::Greater && acc > instruction.cond_value) {	
			if instruction.op == Op::Add {
				acc += instruction.value;
			} else {
				acc = -(acc - instruction.value);
			}
		}
		
		//println!("ACC={}", acc);
	}
	return acc;
}

pub fn part1(input: &str) -> i64 {
	let instructions = parse_input(input);
	return run_program(&instructions, 2026);
}

pub fn part2(input: &str) -> i64 {
	let instructions = parse_input(input);

	let count: i64 = (0..50_000_000)
		.into_par_iter()
		.filter(|&i| run_program(&instructions, i) == 2026)
		.count() as i64;

	return count;
}

#[cfg(test)]
mod tests {
	use super::{part1, part2};
	use std::fs;

	#[test]
	fn part1_test_inputs() {
		let cases = [("inputs/day_11/part_1/test_01.txt", 3545)];

		for (path, expected) in cases {
			let input = fs::read_to_string(path).expect("unable to read test input");
			assert_eq!(part1(&input), expected, "{path}");
		}
	}

	#[test]
	fn part2_test_inputs() {
		let cases = [("inputs/day_11/part_1/test_01.txt", 40)];

		for (path, expected) in cases {
			let input = fs::read_to_string(path).expect("unable to read test input");
			assert_eq!(part2(&input), expected, "{path}");
		}
	}
}
