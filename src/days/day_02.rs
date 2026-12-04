use std::fs;

fn parse_program(program_str: &str) -> Vec<i32> {
    let mut program = Vec::new();
    for i in program_str.chars() {
        match i {
            'r' => program.push(0),
            'o' => program.push(1),
            'y' => program.push(2),
            'g' => program.push(3),
            'b' => program.push(4),
            'v' => program.push(5),
            _ => panic!("Invalid char in program"),
        }
    }
    return program;
}

fn calculate_travel_distance(program: Vec<i32>) -> i32 {
    let mut position = 0;

    for instruction in program {
        let mut delta = instruction - (position % 6);
        if delta <= 0 {
            delta += 6;
        }

        //println!("Robot as pos: {} / {} | Current instruction: {} | Delta: {}", position, position % 6, instruction, delta);
        position += delta;
    }

    return position;
}

fn rearranged_program_distance(program: Vec<i32>) -> i32 {
    let mut program_copy = program.clone();
    let mut position = 0;

    // We actually don't need to construct the rearranged program for the result
    let mut rearranged_program = Vec::new();

    while !program_copy.is_empty() {
        let ideal_instruction = position % 6; // Furthest position theoretically reachable by instruction

        // Now we searching beginning iwth the best possible canidate and trying worse and worse ones until we find a valid one
        for i in 0..5 {
            let mut canidate = ideal_instruction - i;
            if canidate < 0 {
                canidate += 6;
            }

            let best_instruction_index_result = program_copy.iter().position(|x| *x == canidate);
            if let Some(best_instruction_index) = best_instruction_index_result {
                let best_instruction = program_copy[best_instruction_index];

                // Remove the instruction from the program
                program_copy.swap_remove(best_instruction_index);

                // Add the best insturction to our rearranged program
                rearranged_program.push(best_instruction);

                // Now that we have computed the best possible instruction we need to apply it
                let mut delta = best_instruction - (position % 6);
                if delta <= 0 {
                    delta += 6;
                }
                position += delta;

                break;
            }
        }
    }

    //println!("Rearranged program: {}", rearranged_program.iter().map(|n| n.to_string()).collect::<Vec<String>>().join(""));

    return position;
}

pub fn part1() -> i32 {
    let program_str = fs::read_to_string("inputs/day_02/input.txt").expect("Unable to read file!");
    let program = parse_program(&program_str);
    return calculate_travel_distance(program);
}

pub fn part2() -> i32 {
    let program_str = fs::read_to_string("inputs/day_02/input.txt").expect("Unable to read file!");
    let program = parse_program(&program_str);
    return rearranged_program_distance(program);
}

#[cfg(test)]
mod tests {
    use super::{calculate_travel_distance, parse_program, rearranged_program_distance};
    use std::fs;

    #[test]
    fn part1_test_inputs() {
        let cases = [
            ("inputs/day_02/part_1/test_01.txt", 16),
            ("inputs/day_02/part_1/test_02.txt", 11),
            ("inputs/day_02/part_1/test_03.txt", 30),
            ("inputs/day_02/part_1/test_04.txt", 35),
        ];

        for (path, expected) in cases {
            let input = fs::read_to_string(path).expect("unable to read test input");
            let program = parse_program(&input);
            assert_eq!(calculate_travel_distance(program), expected, "{path}");
        }
    }

    #[test]
    fn part2_test_inputs() {
        let cases = [
            ("inputs/day_02/part_2/test_01.txt", 32),
            ("inputs/day_02/part_2/test_02.txt", 33),
            ("inputs/day_02/part_2/test_03.txt", 55),
            ("inputs/day_02/part_2/test_04.txt", 103),
        ];

        for (path, expected) in cases {
            let input = fs::read_to_string(path).expect("unable to read test input");
            let program = parse_program(&input);
            assert_eq!(rearranged_program_distance(program), expected, "{path}");
        }
    }

    #[test]
    fn part1_real_input() {
        assert_eq!(super::part1(), 3_914);
    }

    #[test]
    fn part2_real_input() {
        assert_eq!(super::part2(), 6_451);
    }
}
