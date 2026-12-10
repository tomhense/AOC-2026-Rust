use pathfinding::prelude::astar;

#[derive(PartialEq)]
enum Tile {
	Crystal,
	Shelter,
	Robot,
	Path
}

type Grid = Vec<Vec<Tile>>;

type Point = (usize, usize);
struct Region {
	grid: Grid,
	robots: Vec<Point>,
	shelters: Vec<Point>
}

fn parse_region_input(input: &str) -> Region {
	let mut grid: Grid = Grid::new();
	for line in input.lines() {
		grid.push(line.chars().map(|c| match c {
			'#' => Tile::Crystal,
			'@' => Tile::Robot,
			'S' => Tile::Shelter,
			'.' => Tile::Path,
			other => panic!("Unexpected char encountered: {}", other)
		}).collect());
	}

	let mut robots: Vec<Point> = Vec::new();
	let mut shelters: Vec<Point> = Vec::new();
	for y in 0..grid.len() {
		for x in 0..grid[0].len() {
			if grid[y][x] == Tile::Robot {
				robots.push((x, y));
			} else if grid[y][x] == Tile::Shelter {
				shelters.push((x, y));
			}
		}
	}

	return Region { grid, robots, shelters};
}

fn shortest_path_finder(grid: &Grid, start: Point, end: Point) -> i32 {
	let rows = grid.len();
	if rows == 0 {
		return -1;
	}
	let cols = grid[0].len();

	astar(
		&start,
		// 1. Generate valid neighbors and their step cost

		|&(x, y)| {
			let mut neighbors = Vec::with_capacity(4);
			let dirs: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

			for (dx, dy) in dirs {
				let nx = x as isize + dx;
				let ny = y as isize + dy;

				if nx >= 0 && nx < cols as isize && ny >= 0 && ny < rows as isize {
					let (nx, ny) = (nx as usize, ny as usize);

					// Define which tiles can be walked on
					let walkable = match grid[ny][nx] {
						Tile::Path | Tile::Shelter | Tile::Robot => true,
						Tile::Crystal => false, // Assuming Crystal acts as an obstacle
					};

					if walkable {
						neighbors.push(((nx, ny), 1_i32));
					}
				}
			}
			neighbors
		},
		// Manhattan distance heuristic (as i32 to match the step cost type)

		|&(x, y)| (x.abs_diff(end.0) + y.abs_diff(end.1)) as i32,
		// Goal check
		|&p| p == end,
	)
	// Extract just the cost, or return -1 if no path is found
	.map_or(-1, |(_path, cost)| cost)
}


fn parse_input(input: &str) -> Vec<Region> {
	let mut regions: Vec<Region> = Vec::new();
	for region_input in input.split("\n\n") {
		regions.push(parse_region_input(region_input));
	}
	return regions;
}

pub fn part1(input: &str) -> i64 {
	let mut region_product: i64 = 1;
	let regions = parse_input(input);
	for region in regions {
		let mut region_sum = 0;
		let mut shelters = region.shelters.clone();
		for robot in region.robots {
			for i in 0..shelters.len() {
				let distance = shortest_path_finder(&region.grid, robot, shelters[i]);
				if distance != -1 {
					shelters.swap_remove(i);
					region_sum += distance;
					break;
				}
			}
		}
		region_product *= region_sum as i64;
	}

	return region_product;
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
		let cases = [("inputs/day_10/part_1/test_01.txt", 48384)];

		for (path, expected) in cases {
			let input = fs::read_to_string(path).expect("unable to read test input");
			assert_eq!(part1(&input), expected, "{path}");
		}
	}
}
