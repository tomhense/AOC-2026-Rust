use std::{collections::HashSet, hash::Hash, println};
use regex::regex;
use itertools::{repeat_n, Itertools};
use std::fmt::Write;


#[derive(Eq, Hash, PartialEq)]
enum ButtonType {
    Simple,
    Multiply,
    Divide,
    Replace,
    Octal,
    Backspace
}

#[derive(Eq, Hash, PartialEq)]
struct Button {
    button_type: ButtonType,
    value_a: i32,
    value_b: i32
}

fn parse_input(input: &str) -> HashSet<Button> {
    let mut buttons: HashSet<Button> = HashSet::new();
    for token in input.split(" ") {
        if regex!(r"\[(\d|\*\d|/\d|\d->\d|oct|bksp)\]").is_match(token) {
            let token_inner = token.strip_prefix("[").unwrap().strip_suffix("]").unwrap();
            if token_inner == "oct" {
                buttons.insert(Button{button_type: ButtonType::Octal, value_a: -1, value_b: -1});
            } else if token_inner == "bksp" {
                buttons.insert(Button{button_type: ButtonType::Backspace, value_a: -1, value_b: -1});
            } else if token_inner.contains("->") {
                let token_vals: Vec<i32> = token_inner.split("->").filter_map(|x| x.parse::<i32>().ok()).collect();
                buttons.insert(Button{button_type: ButtonType::Replace, value_a: token_vals[0], value_b: token_vals[1]});
            } else if token_inner.starts_with("*") {
                let val = token_inner.strip_prefix("*").unwrap().parse::<i32>().unwrap();
                buttons.insert(Button{button_type: ButtonType::Multiply, value_a: val, value_b: -1});
            } else if token_inner.starts_with("/") {
                let val = token_inner.strip_prefix("/").unwrap().parse::<i32>().unwrap();
                buttons.insert(Button{button_type: ButtonType::Divide, value_a: val, value_b: -1});
            } else {
                let val = token_inner.parse::<i32>().unwrap();
                buttons.insert(Button{button_type: ButtonType::Simple, value_a: val, value_b: -1});
            }
        }
    }
    assert!(buttons.len() > 0, "No buttons were able to be parsed");
    return buttons;
}

fn button_sequence_to_str(sequence: &Vec<&Button>) -> String {
    let mut output = String::new();
    for button in sequence {
        if button.button_type == ButtonType::Multiply {
            let _ = write!(output, "[*{}]", button.value_a);
        } else if button.button_type == ButtonType::Divide {
            let _ = write!(output, "[/{}]", button.value_a);
        } else if button.button_type == ButtonType::Replace {
            let _ = write!(output, "[{}->{}]", button.value_a, button.value_b);
        } else if button.button_type == ButtonType::Octal {
            let _ = write!(output, "[oct]");
        } else if button.button_type == ButtonType::Backspace {
            let _ = write!(output, "[bksp]");
        } else if button.button_type == ButtonType::Simple {
            let _ = write!(output, "[{}]", button.value_a);
        }
    }
    return output;
}

fn eval_button_sequence(sequence: Vec<&Button>) -> Option<i32> {
    assert!(sequence.len() > 0, "Given button sequence to evaulte was empty");
    if sequence[0].button_type != ButtonType::Simple {
        return None;
    }
    
    let mut eval_value = sequence[0].value_a;
    for i in 1..sequence.len() {
        if sequence[i].button_type == ButtonType::Multiply {
            eval_value *= sequence[i].value_a;
        } else if sequence[i].button_type == ButtonType::Divide {
            eval_value /= sequence[i].value_a;
        } else if sequence[i].button_type == ButtonType::Replace {
            eval_value = (eval_value.to_string().replace(&sequence[i].value_a.to_string(), &sequence[i].value_b.to_string())).parse::<i32>().unwrap();
        } else if sequence[i].button_type == ButtonType::Octal {
            eval_value = format!("{:o}", eval_value).parse().unwrap();
        } else if sequence[i].button_type == ButtonType::Backspace {
            eval_value = (eval_value / 10).max(0);
        } else {
            eval_value = eval_value * 10 + sequence[i].value_a;
        }
    }
    
    println!("Evaluated button sequence {} to {}", button_sequence_to_str(&sequence), eval_value);
    assert!(eval_value >= 0, "Evaluated button sequence resulted in a negative value");
    return Some(eval_value);
}

fn button_permutations(buttons: &HashSet<Button>, k: usize) -> i32 {
    let mut reached_values: HashSet<i32> = HashSet::new();
    for perm in repeat_n(buttons.iter(), k).multi_cartesian_product() {
        if let Some(evaluated_value) = eval_button_sequence(perm) {
           reached_values.insert(evaluated_value);
        }
    }
    
    return reached_values.iter().sum();
}

pub fn part1(input: &str) -> i32 {
    let buttons = parse_input(input);
    let num_permutations = button_permutations(&buttons, 3);
	return num_permutations;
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
            ("inputs/day_05/part_1/test_01.txt", 4268),
        ];

        for (path, expected) in cases {
            let input = fs::read_to_string(path).expect("unable to read test input");
            assert_eq!(part1(&input), expected, "{path}");
        }
    }
}
