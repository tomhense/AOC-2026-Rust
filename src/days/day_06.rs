use petgraph::algo::floyd_warshall;
use petgraph::graph::{NodeIndex, UnGraph};
use std::collections::HashMap;

pub fn center_id(input: &str) -> u32 {
    let mut graph = UnGraph::<u32, ()>::new_undirected();
    let mut nodes = HashMap::<u32, NodeIndex>::new();

    for line in input.lines() {
        let (node_a, other_nodes) = line.split_once('-').expect("Error parsing line");
        let a_id = node_a.parse::<u32>().unwrap();
        let a = *nodes
            .entry(a_id)
            .or_insert_with(|| graph.add_node(a_id));

        for node_b in other_nodes.split(',') {
            let b_id = node_b.parse::<u32>().unwrap();
            let b = *nodes
                .entry(b_id)
                .or_insert_with(|| graph.add_node(b_id));

            graph.add_edge(a, b, ());
        }
    }

    let distances = floyd_warshall(&graph, |_| 1)
        .expect("Unexpected negative cycle");

    let mut best: Option<(u32, i32)> = None; // (light ID, eccentricity)

    for node in graph.node_indices() {
        let eccentricity = graph
            .node_indices()
            .map(|other| distances[&(node, other)])
            .max()
            .unwrap();

        let id = graph[node];
        if best.map_or(true, |(_, best_eccentricity)| eccentricity < best_eccentricity) {
            best = Some((id, eccentricity));
        }
    }

    return best.unwrap().0;
}

pub fn part1(input: &str) -> i32 {
    /*
    let mut edges = Vec::new();
    for line in input.lines() {
        let (node_a, other_nodes) = line.split_once("-").expect("Error parsing line");
        for node_b in other_nodes.split(",") {
            edges.push((node_a.parse::<u32>().unwrap(), node_b.parse::<u32>().unwrap()));
        }
    }
    let graph = UnGraph::<u32, ()>::from_edges(&edges);
    
    let distances = floyd_warshall(&graph, |_| 1)
        .expect("Unexpected negative cycle");

    let mut best: Option<(u32, i32)> = None; // (light ID, eccentricity)

    for node in graph.node_indices() {
        let eccentricity = graph
            .node_indices()
            .map(|other| distances[&(node, other)])
            .max()
            .unwrap();

        let id = graph[node];
        if best.map_or(true, |(_, best_eccentricity)| eccentricity < best_eccentricity) {
            best = Some((id, eccentricity));
        }
    }
    return best.unwrap().0.cast_signed();
    */
    return center_id(input).cast_signed();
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
            ("inputs/day_06/part_1/test_01.txt", 6),
        ];

        for (path, expected) in cases {
            let input = fs::read_to_string(path).expect("unable to read test input");
            assert_eq!(part1(&input), expected, "{path}");
        }
    }
}
