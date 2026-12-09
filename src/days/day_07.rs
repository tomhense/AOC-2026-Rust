use std::{collections::{HashMap, HashSet}, hash::Hash, println};
use regex::regex;
enum Instruction {
    Position { pos: (i32, i32) },
    Offset { offset: (i32, i32), ref_a: String },
    Between { ref_a: String, ref_b: String },
}

fn parse_input(input: &str) -> HashMap<String, Instruction> {
	let mut instructions: HashMap<String, Instruction> = HashMap::new();
	for line in input.lines() {
		if let Some(groups) = regex!(r"^([A-Z]+) is at (\d+),(\d+)$").captures(line) {
			let name = &groups[1];
			let pos_x = *(&groups[2].parse::<i32>().unwrap());
			let pos_y = *(&groups[3].parse::<i32>().unwrap());
			instructions.entry(name.to_string()).or_insert(Instruction::Position {pos: (pos_x, pos_y) });
		} else if let Some(groups) = regex!(r"^([A-Z]+) is ([+\-]\d+),([+\-]\d+) from ([A-Z]+)$").captures(line) {
			let name = &groups[1];
			let offset_x = *(&groups[2].parse::<i32>().unwrap());
			let offset_y = *(&groups[3].parse::<i32>().unwrap());
			let ref_a = &groups[4];
			instructions.entry(name.to_string()).or_insert(Instruction::Offset { offset: (offset_x, offset_y), ref_a: (ref_a.to_string()) });
		} else if let Some(groups) = regex!(r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").captures(line) {
			let name = &groups[1];
			let ref_a = &groups[2];
			let ref_b = &groups[3];
			instructions.entry(name.to_string()).or_insert(Instruction::Between { ref_a: (ref_a.to_string()), ref_b: ref_b.to_string()});
		} else {
			println!("Encountered unparsable instruction: {}", line);
		}
	}
	return instructions;
}

fn location(instructions: &HashMap<String, Instruction>, memoization: &mut HashMap<String, (i32,i32)>, target: String) -> (i32, i32) { 
	assert!(&instructions.contains_key(&target));

	let inst = &instructions[&target];
	if memoization.contains_key(&target) {
		return memoization[&target];
	}
	if let Instruction::Position { pos } = inst {
		memoization.entry(target).or_insert(*pos);
		return *pos;
	} else if let Instruction::Offset { offset, ref_a } = inst {
		let ref_a_location = location(instructions, memoization, ref_a.clone());
		let location = (ref_a_location.0 + offset.0, ref_a_location.1 + offset.1);
		memoization.entry(target).or_insert(location);
		return location;
	} else if let Instruction::Between { ref_a, ref_b } = inst {
		let ref_a_location = location(instructions, memoization, ref_a.clone());
		let ref_b_location = location(instructions, memoization, ref_b.clone());
		let location = (
			ref_a_location.0 + (ref_b_location.0 - ref_a_location.0) / 2,
			ref_a_location.1 + (ref_b_location.1 - ref_a_location.1) / 2,
		);
		memoization.entry(target).or_insert(location);
		return location;
	} else {
		println!("Should be unreachanle");
		return (-1, -1);
	}
}


pub fn part1(input: &str) -> String {
	let instructions = parse_input(input);
	let shovel_location = location(&instructions, &mut HashMap::new(), "SHOVEL".to_string());
	return format!("{},{}", shovel_location.0, shovel_location.1);
}

pub fn part2(input: &str) -> String {
	let instructions = parse_input(input);
	let mut rightside_names: HashSet<String> = HashSet::new();
	for inst in instructions.values() {
		if let Instruction::Offset { offset: _, ref_a } = inst {
			rightside_names.insert(ref_a.clone());
		} else if let Instruction::Between { ref_a, ref_b } = inst {
			rightside_names.insert(ref_a.clone());
			rightside_names.insert(ref_b.clone());
		}
	}
	let leftside_names: HashSet<String> = instructions.keys().cloned().collect();
	let unreachable_names: HashSet<String> = rightside_names.difference(&leftside_names).cloned().collect();
	
	println!("{} unreachable names", unreachable_names.len());
	for name in unreachable_names {
		print!("{},", name);
	}
	println!();
	
	



	// The key to the solution is that X appears on none of the left side of the instructions but on some of the right sides
	//let x_location = location(&instructions, &mut HashMap::new(), "X".to_string());
	//return format!("{},{}", x_location.0, x_location.1);
	
	return "0,0".to_string();
	
}

#[cfg(test)]
mod tests {
	use super::{part1, part2};
	use std::fs;

	#[test]
	fn part1_test_inputs() {
		let cases = [("inputs/day_07/part_1/test_01.txt", "10185,13797")];

		for (path, expected) in cases {
			let input = fs::read_to_string(path).expect("unable to read test input");
			assert_eq!(part1(&input), expected, "{path}");
		}
	}
}
