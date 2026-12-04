use std::collections::HashMap;
use std::fs;

fn common_ids(input: &str, n: usize, asc: bool) -> i32 {
    let mut id_occurance_map: HashMap<i32, i32> = HashMap::new();

    // Fill hashmap
    for line in input.lines() {
        let line_id = line.parse::<i32>().unwrap();

        let count = id_occurance_map.entry(line_id).or_insert(0);
        *count += 1;
    }

    // Determine most common ids
    let mut id_occurance_vec = Vec::new();
    for (k, v) in &id_occurance_map {
        id_occurance_vec.push((k, v));
    }

    if asc {
        id_occurance_vec.sort_by(|a, b| a.1.cmp(&b.1));
    } else {
        id_occurance_vec.sort_by(|a, b| b.1.cmp(&a.1));
    }

    assert!(id_occurance_vec.len() >= n);

    let mut product = 1;
    for i in 0..n {
        //println!("{} most common id is {} with {} occurances", i, id_occurance_vec[i].0, id_occurance_vec[i].1);
        product *= id_occurance_vec[i].0;
    }
    return product;
}

pub fn part1(input: &str) -> i32 {
    return common_ids(input, 3, false);
}

pub fn part2(input: &str) -> i32 {
    return common_ids(input, 3, true);
}

#[cfg(test)]
mod tests {
    use super::fs;

    #[test]
    fn part1_test_inputs() {
        let cases = [("inputs/day_01/part_1/test_01.txt", 186_276)];

        for (path, expected) in cases {
            let input = fs::read_to_string(path).expect("unable to read test input");
            assert_eq!(super::part1(&input), expected, "{path}");
        }
    }

    #[test]
    fn part2_test_inputs() {
        let cases = [("inputs/day_01/part_1/test_01.txt", 193_050)];

        for (path, expected) in cases {
            let input = fs::read_to_string(path).expect("unable to read test input");
            assert_eq!(super::part2(&input), expected, "{path}");
        }
    }

    #[test]
    fn real_input_both_parts() {
        let input = fs::read_to_string("inputs/day_01/input.txt").expect("unable to read input");
        assert_eq!(super::part1(&input), 11_420_235);
        assert_eq!(super::part2(&input), 54_025_476);
    }
}
