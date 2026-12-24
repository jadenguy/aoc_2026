use std::{
    collections::{HashMap, HashSet, VecDeque},
    io,
    ops::Add,
};

use crate::common;
use regex::Regex;

pub fn main(filename: &str) {
    println!("Day 6 part 1: {}", p1(filename).expect("File read error"));
    println!("Day 6 part 2: {:?}", p2(filename).expect("File read error"));
}
pub fn p1(filename: &str) -> io::Result<usize> {
    let data: Vec<String> = common::read_lines(filename)?.map(|l| l.unwrap()).collect();
    let node_map = parse(data);
    let result = find_center_of_square_network(node_map);
    Ok(result)
}
pub fn p2(filename: &str) -> io::Result<Coord> {
    let data: Vec<String> = common::read_lines(filename)?.map(|l| l.unwrap()).collect();
    let node_map = parse(data);
    let result = find_with_fixed(
        node_map,
        2026,
        (1, Coord(47, 30)),
        (2, Coord(29, 59)),
        (3, Coord(56, 35)),
    );
    Ok(result)
}
fn parse(input: Vec<String>) -> HashMap<usize, Vec<usize>> {
    let regex = Regex::new(r"^(.+)-(.*)$").unwrap();
    let mut ret: HashMap<usize, Vec<usize>> = HashMap::new();
    for line in input {
        if let Some(caps) = regex.captures(&line) {
            let source = caps[1].parse::<usize>().unwrap();
            let targets = caps[2].split(",").map(|l| l.parse::<usize>().unwrap());
            ret.entry(source).or_insert(targets.collect());
        } else {
            panic!("regex failed")
        }
    }
    ret
}
fn find_center_of_square_network(data: HashMap<usize, Vec<usize>>) -> usize {
    // generate a graph
    let graph = generate_graph(data);
    // because it's a square and i have a full set of connections, i can search
    // every child node from a bredth first search, adding a path count score to
    // find the cell with the most paths for the generation, and check that the
    // generation is the sqrt of the node count.
    let node_count = graph.iter().count();
    let corners: Vec<usize> = graph
        .iter()
        .filter(|e| e.1.len() == 2)
        .map(|e| *e.0)
        .collect();
    // println!("corners {:?}", corners);
    let mut check: HashMap<usize, usize> = HashMap::new();
    let a_corner = corners.first().unwrap();
    check.insert(*a_corner, 1);
    let mut seen: HashSet<usize> = HashSet::new();
    let mut generation_size = 1usize;
    let mut best = (a_corner, 1usize);
    // println!(".{},{}", (generation_size * generation_size), node_count);
    while generation_size * generation_size < node_count {
        let mut check_next: HashMap<usize, usize> = HashMap::new();
        for node in &check {
            let parent = node.0;
            seen.insert(*parent);
            let children = &graph[parent];
            'chil: for child in children {
                if seen.contains(child) {
                    continue 'chil;
                }
                // println!("{} from {}", child, parent);
                let weight: usize = check_next.entry(*child).or_insert(0).to_owned();
                let child_weight = weight + node.1;
                if child_weight > best.1 {
                    best = (child, child_weight)
                }
                check_next.insert(*child, child_weight);
            }
        }
        generation_size = check_next.iter().count();
        check = check_next;
        // println!("{} {:?}", generation_size, best)
    }
    *best.0
}

fn generate_graph(data: HashMap<usize, Vec<usize>>) -> HashMap<usize, Vec<usize>> {
    let mut graph: HashMap<usize, Vec<usize>> = HashMap::new();
    for entry in data {
        let key = entry.0;
        let values = entry.1;
        // println!("{}:{:?}", key, values);
        for value in values {
            graph.entry(key).or_insert(vec![]).push(value);
            graph.entry(value).or_insert(vec![]).push(key);
        }
    }
    graph
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub struct Coord(pub i64, pub i64);

impl Add for Coord {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Coord(self.0 + other.0, self.1 + other.1)
    }
}

impl Coord {
    pub fn sub(self, other: Self) -> Self {
        Coord(self.0 - other.0, self.1 - other.1)
    }

    pub fn add(self, other: Self) -> Self {
        Coord(self.0 + other.0, self.1 + other.1)
    }
}

/// Standard unweighted BFS shortest-path distances from `start`.
fn bfs_distances(graph: &HashMap<usize, Vec<usize>>, start: usize) -> HashMap<usize, i64> {
    let mut dist = HashMap::new();
    let mut queue = VecDeque::new();

    dist.insert(start, 0);
    queue.push_back(start);

    while let Some(curr) = queue.pop_front() {
        let d = dist[&curr];
        if let Some(neighbors) = graph.get(&curr) {
            for &next in neighbors {
                if !dist.contains_key(&next) {
                    dist.insert(next, d + 1);
                    queue.push_back(next);
                }
            }
        }
    }

    dist
}

/// Compute grid coordinates from Manhattan distances to two adjacent corners
/// `a = (0, 0)` and `b = (s, 0)` of an `(s + 1) x (s + 1)` square grid.
fn coord_from_distances(d_a: i64, d_b: i64, s: i64) -> Coord {
    let x = (d_a - d_b + s) / 2;
    let y = (d_a + d_b - s) / 2;
    Coord(x, y)
}

/// All 8 rigid symmetries (dihedral group D4) of `[0..=s] x [0..=s]`.
fn transform_d4(p: Coord, s: i64, sym: u8) -> Coord {
    let Coord(x, y) = p;
    let (rx, ry) = match sym % 4 {
        0 => (x, y),         // 0°
        1 => (s - y, x),     // 90° CCW
        2 => (s - x, s - y), // 180°
        3 => (y, s - x),     // 270° CCW
        _ => unreachable!(),
    };
    if sym >= 4 {
        Coord(s - rx, ry) // horizontal reflection
    } else {
        Coord(rx, ry)
    }
}

/// Finds `target_node`'s real `Coord` by matching three fixed anchors across
/// all 8 D4 orientations of the reconstructed grid.
pub fn find_with_fixed(
    node_map: HashMap<usize, Vec<usize>>,
    target_node: usize,
    first_fixed: (usize, Coord),
    second_fixed: (usize, Coord),
    third_fixed: (usize, Coord),
) -> Coord {
    let graph = generate_graph(node_map);
    let node_count = graph.len();
    let side_length = (node_count as f64).sqrt().round() as i64;
    assert_eq!(
        side_length * side_length,
        node_count as i64,
        "Graph is not a square grid"
    );
    let s = side_length - 1;

    // Pick a degree-2 corner `a`, then find an adjacent corner `b` at distance `s`.
    let corner_a = *graph
        .iter()
        .find(|(_, neighbors)| neighbors.len() == 2)
        .map(|(k, _)| k)
        .expect("No corner node with degree 2 found");

    let dist_a = bfs_distances(&graph, corner_a);
    let corner_b = *graph
        .iter()
        .filter(|(k, neighbors)| neighbors.len() == 2 && **k != corner_a)
        .find(|(k, _)| dist_a.get(k).copied() == Some(s))
        .map(|(k, _)| k)
        .expect("No adjacent corner at distance side_length - 1 found");

    let dist_b = bfs_distances(&graph, corner_b);

    // Precompute canonical grid coordinates for all nodes in the graph.
    let mut grid_coords: HashMap<usize, Coord> = HashMap::with_capacity(node_count);
    for &node in graph.keys() {
        let da = dist_a[&node];
        let db = dist_b[&node];
        grid_coords.insert(node, coord_from_distances(da, db, s));
    }

    let (id1, real1) = first_fixed;
    let (id2, real2) = second_fixed;
    let (id3, real3) = third_fixed;

    let g1_base = grid_coords[&id1];
    let g2_base = grid_coords[&id2];
    let g3_base = grid_coords[&id3];
    let g_target_base = grid_coords[&target_node];

    for sym in 0..8u8 {
        let g1 = transform_d4(g1_base, s, sym);
        let g2 = transform_d4(g2_base, s, sym);
        let g3 = transform_d4(g3_base, s, sym);

        // real = origin + grid  =>  origin = real - grid
        let origin = real1.sub(g1);

        if origin.add(g2) == real2 && origin.add(g3) == real3 {
            let g_target = transform_d4(g_target_base, s, sym);
            return origin.add(g_target);
        }
    }

    panic!("No D4 orientation matched all three fixed points");
}
#[cfg(test)]
mod tests_p1 {
    use super::*;
    #[test]
    fn process_program_example_one() {
        let data: Vec<String> = common::read_lines("./data/test06.txt")
            .unwrap()
            .map(|l| l.unwrap())
            .collect();
        let node_map = parse(data);
        let result = find_center_of_square_network(node_map);
        assert_eq!(result, 6);
    }
    #[test]
    fn process_program_example_two() {
        println!(
            r#"
            4--9--2
            |  |  |
            1--6--5
            |  |  |
            3--8--7"#
        );
        println!();
        let data: Vec<String> = common::read_lines("./data/test06.txt")
            .unwrap()
            .map(|l| l.unwrap())
            .collect();
        let node_map = parse(data);
        let result = find_with_fixed(
            node_map,
            7,
            (1, Coord(11, 20)),
            (2, Coord(10, 22)),
            (3, Coord(12, 20)),
        );
        assert_eq!(result, Coord(12, 22));
    }
}
