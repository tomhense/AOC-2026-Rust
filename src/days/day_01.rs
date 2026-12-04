use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

fn common_ids(lines: io::Lines<io::BufReader<File>>, n: usize, asc: bool) -> i32 {
    let mut id_occurance_map: HashMap<i32, i32> = HashMap::new();

    // Fill hashmap
    for line_result in lines {
        let line = line_result.expect("Failed to read line from file");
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

pub fn part1() -> i32 {
    let lines = read_lines("inputs/day_01/input.txt").expect("Unable to read file!");
    return common_ids(lines, 3, false);
}

pub fn part2() -> i32 {
    let lines = read_lines("inputs/day_01/input.txt").expect("Unable to read file!");
    return common_ids(lines, 3, true);
}

#[cfg(test)]
mod tests {
    use super::{common_ids, read_lines};

    #[test]
    fn part1_test_inputs() {
        let cases = [("inputs/day_01/part_1/test_01.txt", 186_276)];

        for (path, expected) in cases {
            let lines = read_lines(path).expect("unable to read test input");
            assert_eq!(common_ids(lines, 3, false), expected, "{path}");
        }
    }

    #[test]
    fn part2_test_inputs() {
        let cases = [("inputs/day_01/part_1/test_01.txt", 193_050)];

        for (path, expected) in cases {
            let lines = read_lines(path).expect("unable to read test input");
            assert_eq!(common_ids(lines, 3, true), expected, "{path}");
        }
    }

    #[test]
    fn part1_real_input() {
        assert_eq!(super::part1(), 11_420_235);
    }

    #[test]
    fn part2_real_input() {
        assert_eq!(super::part2(), 54_025_476);
    }
}
