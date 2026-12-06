use petgraph::graph::{NodeIndex, UnGraph};
use std::collections::{HashMap, HashSet, VecDeque};
use std::{format};

type Point = (i32, i32);

fn bfs_distances(
    graph: &UnGraph<u32, ()>,
    start: NodeIndex,
) -> HashMap<NodeIndex, usize> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();

    distances.insert(start, 0);
    queue.push_back(start);

    while let Some(node) = queue.pop_front() {
        let next_distance = distances[&node] + 1;

        for neighbor in graph.neighbors(node) {
            if !distances.contains_key(&neighbor) {
                distances.insert(neighbor, next_distance);
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

fn grid_coordinates(
    graph: &UnGraph<u32, ()>,
) -> Result<HashMap<NodeIndex, (usize, usize)>, String> {
    let count = graph.node_count();
    if count == 0 {
        return Err("The graph is empty".into());
    }

    // Find n such that count == n*n, using checked multiplication.
    let mut n = 1usize;
    loop {
        match n.checked_mul(n) {
            Some(square) if square == count => break,
            Some(square) if square < count => n += 1,
            _ => return Err("Node count is not a perfect square".into()),
        }
    }

    if n == 1 {
        let node = graph.node_indices().next().unwrap();
        return Ok(HashMap::from([(node, (0, 0))]));
    }

    // In a full square grid, corners are exactly the degree-2 nodes.
    let corners: Vec<_> = graph
        .node_indices()
        .filter(|&node| graph.neighbors(node).count() == 2)
        .collect();

    let a = *corners.first().ok_or("Could not find a grid corner")?;
    let distances_a = bfs_distances(graph, a);

    if distances_a.len() != count {
        return Err("The graph is disconnected".into());
    }

    // The two corners adjacent to A are n-1 edges away.
    let b = corners
        .iter()
        .copied()
        .find(|&corner| corner != a && distances_a.get(&corner) == Some(&(n - 1)))
        .ok_or("Could not find a corner adjacent to the chosen corner")?;

    let distances_b = bfs_distances(graph, b);
    let mut coordinates = HashMap::new();
    let mut occupied = HashSet::new();

    for node in graph.node_indices() {
        let da = *distances_a.get(&node).ok_or("Graph is disconnected")? as isize;
        let db = *distances_b.get(&node).ok_or("Graph is disconnected")? as isize;

        let x_numerator = da - db + (n - 1) as isize;
        if x_numerator % 2 != 0 {
            return Err("Distances do not match a square grid".into());
        }

        let x = x_numerator / 2;
        let y = da - x;

        if x < 0 || y < 0 || x >= n as isize || y >= n as isize {
            return Err("Computed coordinates are outside the grid".into());
        }

        let coord = (x as usize, y as usize);
        if !occupied.insert(coord) {
            return Err("Two nodes map to the same coordinate".into());
        }
        coordinates.insert(node, coord);
    }

    // Verify every edge connects grid-adjacent coordinates.
    use petgraph::visit::EdgeRef;
    for edge in graph.edge_references() {
        let (x1, y1) = coordinates[&edge.source()];
        let (x2, y2) = coordinates[&edge.target()];
        if x1.abs_diff(x2) + y1.abs_diff(y2) != 1 {
            return Err("An edge does not connect grid-adjacent nodes".into());
        }
    }

    // A full n×n grid has exactly this many edges.
    if graph.edge_count() != 2 * n * (n - 1) {
        return Err("The graph does not have the edge count of a full square grid".into());
    }

    Ok(coordinates)
}

fn grid_matrix(graph: &UnGraph<u32, ()>) -> Result<Vec<Vec<u32>>, String> {
    let coordinates = grid_coordinates(graph)?; // Function from above

    let n = (graph.node_count() as f64).sqrt() as usize;
    let mut matrix = vec![vec![0u32; n]; n];

    for (node, (x, y)) in coordinates {
        matrix[y][x] = *graph.node_weight(node).expect("Node should exist");
    }

    Ok(matrix)
}

fn parse_graph(input: &str) -> UnGraph<u32, ()> {
    let mut graph = UnGraph::<u32, ()>::new_undirected();
    let mut nodes = HashMap::<u32, _>::new();
    let mut edges = HashSet::<(u32, u32)>::new();

    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let (node_a, other_nodes) = line.split_once('-').expect("Error parsing line");
        let a_id = node_a.trim().parse::<u32>().expect("Invalid node ID");

        let a = *nodes
            .entry(a_id)
                .or_insert_with(|| graph.add_node(a_id));

        for node_b in other_nodes.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let b_id = node_b.parse::<u32>().expect("Invalid node ID");

            let b = *nodes
                .entry(b_id)
                .or_insert_with(|| graph.add_node(b_id));

            // Undirected: treat A-B and B-A as the same edge.
            let edge = if a_id < b_id {
                (a_id, b_id)
            } else {
                (b_id, a_id)
            };

            if edges.insert(edge) {
                graph.add_edge(a, b, ());
            }
        }
    }

    return graph;
}

pub fn part1(input: &str) -> i32 {
    let graph = parse_graph(input);
    let grid = grid_matrix(&graph).unwrap();
    let grid_size = grid.len();
    assert!(grid_size % 2 == 1);
    
    let middle_index = grid[grid_size/2][grid_size/2];
    return middle_index.cast_signed();
}

pub fn rotate_clockwise_in_place(matrix: &mut [Vec<u32>]) {
    let n = matrix.len();
    if n <= 1 {
        return;
    }

    // 1. Transpose
    for i in 0..n {
        for j in (i + 1)..n {
            let (top, bottom) = matrix.split_at_mut(j);
            std::mem::swap(&mut top[i][j], &mut bottom[0][i]);
        }
    }

    // 2. Reverse each row
    for row in matrix.iter_mut() {
        row.reverse();
    }
}

pub fn flip_horizontal(matrix: &mut [Vec<u32>]) {
    for row in matrix.iter_mut() {
        row.reverse();
    }
}

pub fn find_coords_of_id_in_grid(grid: &[Vec<u32>], id: u32) -> Point {
    grid.iter()
        .enumerate()
        .find_map(|(y, row)| {
            row.iter()
                .position(|&cell| cell == id)
                .map(|x| (x as i32, y as i32))
        })
        .expect("ID not found in grid")
}

pub fn matches_shape(
    p1: Point,
    p2: Point,
    p3: Point,
    target_1: Point,
    target_2: Point,
    target_3: Point,
) -> Option<Point> {
    let dx1 = target_1.0 - target_2.0;
    let dy1 = target_2.1 - target_1.1;
    let dx3 = target_3.0 - target_2.0;
    let dy3 = target_2.1 - target_3.1;

    let is_match = |c1: Point, c2: Point, c3: Point| {
        c1.0 - c2.0 == dx1
            && c2.1 - c1.1 == dy1
            && c3.0 - c2.0 == dx3
            && c2.1 - c3.1 == dy3
    };

    let permutations = [
        (p1, p2, p3),
        (p1, p3, p2),
        (p2, p1, p3),
        (p2, p3, p1),
        (p3, p1, p2),
        (p3, p2, p1),
    ];

    permutations.iter().find_map(|&(a, b, c)| {
        if is_match(a, b, c) {
            // `b` corresponds to `target_2`.
            Some((target_2.0 - b.0, target_2.1 - b.1))
        } else {
            None
        }
    })
}

pub fn find_correct_orientation(
    graph: UnGraph<u32, ()>,
    target_id: u32,
    target_1: Point,
    target_2: Point,
    target_3: Point,
) -> Point {
    let mut grid = grid_matrix(&graph).unwrap();
    let grid_size = grid.len();
    assert!(grid_size % 2 == 1);

    for _flip in 0..2 {
        for _rot in 0..4 {
            let coords_1 = find_coords_of_id_in_grid(&grid, 1);
            let coords_2 = find_coords_of_id_in_grid(&grid, 2);
            let coords_3 = find_coords_of_id_in_grid(&grid, 3);

            if let Some((offset_x, offset_y)) = matches_shape(
                coords_1,
                coords_2,
                coords_3,
                target_1,
                target_2,
                target_3,
            ) {
                let coords = find_coords_of_id_in_grid(&grid, target_id);
                return (coords.0 + offset_x, coords.1 + offset_y);
            }

            rotate_clockwise_in_place(&mut grid);
        }
        flip_horizontal(&mut grid);
    }

    panic!("No correct orientation found!");
}

pub fn part2(input: &str) -> String {
    let graph = parse_graph(input);
    let p = find_correct_orientation(graph, 2026, (47,30), (29,59), (56,35));
    return format!("{},{}", p.0, p.1);
}

#[cfg(test)]
mod tests {
    use super::{part1, find_correct_orientation, parse_graph};
    use std::{assert_eq, fs};

    #[test]
    fn part1_test_inputs() {
        let cases = [
            ("inputs/day_06/part_1/test_01.txt", 6),
        ];

        for (path, expected) in cases {
            let input = fs::read_to_string(path).expect("unable to read test input");
            assert_eq!(part1(&input), expected, "{path}");
        }
    }

    #[test]
    fn part2_test_inputs() {
        let input = fs::read_to_string("inputs/day_06/part_1/test_01.txt").expect("unable to read test input");
        let graph = parse_graph(&input);
        let p = find_correct_orientation(graph, 7,(11,20), (10,22), (12,20));
        assert_eq!(p, (12,22));
    }
}
