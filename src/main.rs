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
}
