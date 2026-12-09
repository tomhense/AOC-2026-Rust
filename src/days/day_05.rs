use std::{collections::HashSet, hash::Hash};
use regex::regex;

#[cfg(debug_assertions)]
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

#[cfg(debug_assertions)]
#[allow(dead_code)]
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

fn press_button(button: &Button, eval_value: i32) -> i32 {
    let temp_value = if button.button_type == ButtonType::Multiply {
        eval_value * button.value_a
    } else if button.button_type == ButtonType::Divide {
        eval_value / button.value_a
    } else if button.button_type == ButtonType::Replace {
        eval_value.to_string()
            .replace(&button.value_a.to_string(), &button.value_b.to_string())
            .parse::<i32>().unwrap()
    } else if button.button_type == ButtonType::Octal {
        format!("{:o}", eval_value).parse().unwrap()
    } else if button.button_type == ButtonType::Backspace {
        eval_value / 10
    } else {
        eval_value * 10 + button.value_a
    };

    // Part 2: Ignore presses that would cause the value to exceed four digits.
    if temp_value <= 9999 { temp_value } else { eval_value }
}

fn button_permutations(buttons: &HashSet<Button>, k: usize) -> i32 {
    assert!(k > 0, "Given button sequence to evaluate was empty");
    let mut reached_values: HashSet<i32> = buttons.iter()
        .filter(|button| button.button_type == ButtonType::Simple || button.button_type == ButtonType::Replace)
        .map(|button| press_button(button, 0))
        .collect();

    // The next state depends only on the current value, so duplicate paths can be merged.
    for _ in 1..k {
        reached_values = reached_values.iter()
            .flat_map(|&value| buttons.iter().map(move |button| press_button(button, value)))
            .collect();
    }

    reached_values.iter().sum()
}

pub fn part1(input: &str) -> i32 {
    let buttons = parse_input(input);
    let permutation_sum = button_permutations(&buttons, 3);
	return permutation_sum;
}

pub fn part2(input: &str) -> i32 {
    let buttons = parse_input(input);
    let permutation_sum = button_permutations(&buttons, 16);
	return permutation_sum;
}

#[cfg(test)]
mod tests {
    use super::{button_permutations, parse_input, part1, part2, press_button, ButtonType};
    use itertools::{repeat_n, Itertools};
    use std::collections::HashSet;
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

    #[test]
    fn deduplicated_search_matches_sequence_enumeration() {
        for input in ["[9] [*9] [/2] [1->9] [oct] [bksp]", "[0->9] [7] [*6]", "[oct] [*2]"] {
            let buttons = parse_input(input);
            for k in 1..=4 {
                let expected: HashSet<_> = repeat_n(buttons.iter(), k)
                    .multi_cartesian_product()
                    .filter(|sequence| sequence[0].button_type == ButtonType::Simple
                        || sequence[0].button_type == ButtonType::Replace)
                    .map(|sequence| sequence.into_iter().fold(0, |value, button| press_button(button, value)))
                    .collect();
                assert_eq!(button_permutations(&buttons, k), expected.iter().sum(), "{input}, {k} presses");
            }
        }
    }

    #[test]
    fn part2_test_inputs() {
        let cases = [
            ("inputs/day_05/part_1/test_01.txt", 35332647),
        ];

        for (path, expected) in cases {
            let input = fs::read_to_string(path).expect("unable to read test input");
            assert_eq!(part2(&input), expected, "{path}");
        }
    }
}
