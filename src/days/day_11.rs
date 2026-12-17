use std::println;
use regex::{regex};

#[derive(Debug, Eq, PartialEq, Clone)]
enum Op {
	Add,
	Sub,
}

#[derive(Debug, Eq, PartialEq, Clone)]
enum CondType {
	None,
	Less,
	Greater,
}

#[derive(Eq, PartialEq, Clone)]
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
	instructions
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
	acc
}

pub fn part1(input: &str) -> i64 {
	let instructions = parse_input(input);
	run_program(&instructions, 2026)
}


type Range = (i64, i64);

fn inverse_range(instruction: &Instruction, (lo, hi): Range) -> Range {
	match &instruction.op {
		Op::Add => (lo - instruction.value, hi - instruction.value),
		Op::Sub => (instruction.value - hi, instruction.value - lo),
	}
}

fn intersect_range(range: Range, bounds: Range) -> Option<Range> {
	let lo = range.0.max(bounds.0);
	let hi = range.1.min(bounds.1);
	(lo <= hi).then_some((lo, hi))
}

fn merge_ranges(mut ranges: Vec<Range>) -> Vec<Range> {
	ranges.sort_unstable_by_key(|range| range.0);
	let mut merged: Vec<Range> = Vec::new();
	for (lo, hi) in ranges {
		if let Some(last) = merged.last_mut()
			&& lo <= last.1.saturating_add(1)
		{
			last.1 = last.1.max(hi);
			continue;
		}
		merged.push((lo, hi));
	}
	merged
}

fn reverse_instruction(instruction: &Instruction, ranges: &[Range]) -> Vec<Range> {
	let mut previous = Vec::new();
	for &range in ranges {
		match &instruction.cond_type {
			CondType::None => previous.push(inverse_range(instruction, range)),
			CondType::Less => {
				if instruction.cond_value > i64::MIN
					&& let Some(preimage) = intersect_range(
						inverse_range(instruction, range),
						(i64::MIN, instruction.cond_value - 1),
					)
				{
					previous.push(preimage);
				}
				if let Some(preimage) = intersect_range(range, (instruction.cond_value, i64::MAX)) {
					previous.push(preimage);
				}
			}
			CondType::Greater => {
				if instruction.cond_value < i64::MAX
					&& let Some(preimage) = intersect_range(
						inverse_range(instruction, range),
						(instruction.cond_value + 1, i64::MAX),
					)
				{
					previous.push(preimage);
				}
				if let Some(preimage) = intersect_range(range, (i64::MIN, instruction.cond_value)) {
					previous.push(preimage);
				}
			}
		}
	}
	merge_ranges(previous)
}

pub fn part2(input: &str) -> i64 {
	let instructions = parse_input(input);
	let mut ranges: Vec<Range> = vec![(2026, 2026)];
	for instruction in instructions.iter().rev() {
		ranges = reverse_instruction(instruction, &ranges);
	}
	ranges.iter()
		.map(|(lo, hi)| *hi as i128 - *lo as i128 + 1)
		.sum::<i128>() as i64
}

/*
fn backtrack_program(instructions: &[Instruction]) -> i128 {
	if instructions.is_empty() {
		return 1;
	}

	if instructions.first().unwrap().cond_type == CondType::None {	
		return backtrack_program(&instructions[1..]);
	} else {
		// The condition could succeed or fail so the path branches in two
		return backtrack_program(&instructions[1..]) * 2;
	}
}

pub fn part2(input: &str) -> i128 {
	let mut instructions = parse_input(input);
	instructions.reverse();
	return backtrack_program(&instructions);
}
*/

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
