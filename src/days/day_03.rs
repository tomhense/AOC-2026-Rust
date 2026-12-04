fn input_to_map(input: &str) -> Vec<Vec<bool>> {
    return input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| c == '#')
                .collect()
        })
        .collect();
}

fn count_squares(map: &[Vec<bool>]) -> i32 {
    assert_eq!(map.len(), map[0].len(), "map width != map height");
    let mut squares_count = 0;
    for y in 0..map.len() {
        for x in 0..map.len() {
            if !map[y][x] {
                continue;
            }

            let max_xy = usize::min(map.len()-1 - y, map[0].len()-1 - x);
            for i in 1..max_xy+1 {
                if map[y+i][x+i] && map[y+i][x] && map[y][x+i] {
                    squares_count += 1;
                }
            }
        }
    }
    return squares_count;
}

fn count_rotated_squares(map: &[Vec<bool>]) -> i32 {
    assert_eq!(map.len(), map[0].len(), "map width != map height");
    let points: Vec<(i32, i32)> = map
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|(_, filled)| **filled)
                .map(move |(x, _)| (x as i32, y as i32))
        })
        .collect();

    let is_filled = |x: i32, y: i32| -> bool {
        x >= 0
            && y >= 0
            && (y as usize) < map.len()
            && (x as usize) < map[y as usize].len()
            && map[y as usize][x as usize]
    };

    let mut hits = 0;

    for a in 0..points.len() {
        for b in (a + 1)..points.len() {
            let (x1, y1) = points[a];
            let (x2, y2) = points[b];
            let (dx, dy) = (x2 - x1, y2 - y1);

            // Leave horizontal/vertical sides to the existing axis-aligned check.
            if dx == 0 || dy == 0 {
                continue;
            }

            for (rx, ry) in [(-dy, dx), (dy, -dx)] {
                if is_filled(x1 + rx, y1 + ry)
                    && is_filled(x2 + rx, y2 + ry)
                {
                    hits += 1;
                }
            }
        }
    }
    return hits / 4;
}

pub fn part1(input: &str) -> i32 {
    let map = input_to_map(input);
    return count_squares(&map);
}

pub fn part2(input: &str) -> i32 {
    let map = input_to_map(input);
    return count_squares(&map) + count_rotated_squares(&map);
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    use std::fs;

    #[test]
    fn part1_test_inputs() {
        let cases = [
            ("inputs/day_03/part_1/test_01.txt", 1),
            ("inputs/day_03/part_1/test_02.txt", 1),
            ("inputs/day_03/part_1/test_03.txt", 1),
            ("inputs/day_03/part_1/test_04.txt", 1),
            ("inputs/day_03/part_1/test_05.txt", 2),
            ("inputs/day_03/part_1/test_06.txt", 2),
            ("inputs/day_03/part_1/test_07.txt", 2),
            ("inputs/day_03/part_1/test_08.txt", 2),
            ("inputs/day_03/part_1/test_09.txt", 5),
            ("inputs/day_03/part_1/test_10.txt", 30),
        ];

        for (path, expected) in cases {
            let input = fs::read_to_string(path).expect("unable to read test input");
            assert_eq!(part1(&input), expected, "{path}");
        }
    }

    #[test]
    fn part2_test_inputs() {
        let cases = [
            ("inputs/day_03/part_2/test_01.txt", 1),
            ("inputs/day_03/part_2/test_02.txt", 1),
            ("inputs/day_03/part_2/test_03.txt", 1),
            ("inputs/day_03/part_2/test_04.txt", 1),
            ("inputs/day_03/part_2/test_05.txt", 6),
            ("inputs/day_03/part_2/test_06.txt", 6),
            ("inputs/day_03/part_2/test_07.txt", 5),
            ("inputs/day_03/part_2/test_08.txt", 196),
        ];

        for (path, expected) in cases {
            let input = fs::read_to_string(path).expect("unable to read test input");
            assert_eq!(part2(&input), expected, "{path}");
        }
    }
}
