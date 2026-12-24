use std::{
    collections::{HashMap, HashSet},
    io,
    ops::Add,
};

use regex::Regex;

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Coord(i64, i64);

impl Add for Coord {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Coord(self.0 + other.0, self.1 + other.1)
    }
}
use crate::common;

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

fn find_with_fixed(
    node_map: HashMap<usize, Vec<usize>>,
    target_node: usize,
    first_fixed: (usize, Coord),
    second_fixed: (usize, Coord),
    third_fixed: (usize, Coord),
) -> Coord {
    let graph = generate_graph(node_map);

    let (side_length, dist_a, dist_b) = generate_distances(graph);
    find_target_on_grid_with_fixed_points(
        dist_a,
        dist_b,
        side_length,
        target_node,
        first_fixed,
        second_fixed,
        third_fixed,
    )
}

fn generate_distances(
    graph: HashMap<usize, Vec<usize>>,
) -> (i64, HashMap<usize, i64>, HashMap<usize, i64>) {
    // generate a graph
    // because it's a square and i have a full set of connections, i can search
    // every child node from a bredth first search from two corners, building
    // a coordinate system at 45 off the original, which means unique coords per
    // location. check every orientation once we have the grid set up
    let node_count = graph.iter().count();
    let mut corners: Vec<usize> = graph
        .iter()
        .filter(|e| e.1.len() == 2)
        .map(|e| *e.0)
        .collect();
    // println!("corners {:?}", corners);
    let a_corner = corners.pop().unwrap();
    let mut b_corner: usize = 0usize;
    let mut side_length = 1;
    let mut keep_going = true;
    let mut check: HashMap<usize, usize> = HashMap::new();
    let mut dist_a: HashMap<usize, i64> = HashMap::new();
    let mut dist_b: HashMap<usize, i64> = HashMap::new();
    dist_a.insert(a_corner, 0);
    check.insert(a_corner, 0);
    let mut seen: HashSet<usize> = HashSet::new();
    seen.insert(a_corner);
    let mut i: i64 = 0;
    // println!("a: {}", a_corner);
    // println!("    {:?}", dist_a);
    while keep_going {
        i += 1;
        if ((i * i) as usize) == node_count {
            let mut n: Vec<usize> = check
                .iter()
                .filter_map(|c| -> Option<usize> {
                    if *c.1 == 1 {
                        return Some(*c.0);
                    } else {
                        return None;
                    }
                })
                .collect();
            // println!("*****corners found {:?}", n);
            b_corner = n.pop().unwrap();
            side_length = i;
        }

        let mut check_next: HashMap<usize, usize> = HashMap::new();
        for node in &check {
            let parent = node.0;
            // println!(" checking {}", parent);
            seen.insert(*parent);
            let children = &graph[parent];
            'chil: for child in children {
                if seen.contains(child) {
                    continue 'chil;
                }
                // println!("  child {}", child);
                let count_times = check_next.entry(*child).or_insert(0);

                let parent_count = *count_times + 1;
                dist_a.insert(*child, i);
                check_next.insert(*child, parent_count);
            }
        }
        check = check_next;
        keep_going = check.len() > 1;
        // println!("    {:?}", dist_a);
    }
    keep_going = true;
    i = 0;
    check = HashMap::new();
    check.insert(b_corner, 0);
    dist_b.insert(b_corner, 0);
    // println!("b: {}", b_corner);
    // println!("    {:?}", dist_b);
    seen.clear();
    while keep_going {
        i += 1;

        let mut check_next: HashMap<usize, usize> = HashMap::new();
        for node in &check {
            let parent = node.0;
            // println!(" checking {}", parent);
            seen.insert(*parent);
            let children = &graph[parent];
            'chil: for child in children {
                if seen.contains(child) {
                    continue 'chil;
                }
                // println!("  child {}", child);
                let count_times = check_next.entry(*child).or_insert(0);

                let parent_count = *count_times + 1;
                dist_b.insert(*child, i);
                check_next.insert(*child, parent_count);
            }
        }
        check = check_next;
        keep_going = check.len() > 1;
        // println!("    {:?}", dist_b);
    }
    (side_length, dist_a, dist_b)
}

fn find_target_on_grid_with_fixed_points(
    dist_a: HashMap<usize, i64>,
    dist_b: HashMap<usize, i64>,
    side_length: i64,
    target_node: usize,
    first_fixed: (usize, Coord),
    second_fixed: (usize, Coord),
    third_fixed: (usize, Coord),
) -> Coord {
    let s = side_length - 1; //index
    // assume a=(0,0) and b=(0,s) and s is the width of the square minus one
    // point p=(pX,pY)
    // manhattan distances from a and be are as follows:
    // dA=pX+pY where aX=0 and aY=0
    // dB=s-pX+pY where aX=s and aY=0
    // for x we subtract db from da
    // dA-dB=pX+pY-(s-pX+pY)
    // dA-dB=2*pX-s
    // (dA-dB+s)/2=pX
    // for y we add db to da
    // dA+dB=pX+pY+(s-pX+pY)
    // dA+dB=2pY+s
    // (dA+dB-s)/2=pY
    for n in [-1, 1] {
        for m in [-1, 1] {
            if let Some(value) = fun_name(
                target_node,
                first_fixed,
                second_fixed,
                third_fixed,
                n,
                m,
                s,
                &dist_a,
                &dist_b,
            ) {
                return value;
            }
            if let Some(value) = fun_name(
                target_node,
                first_fixed,
                second_fixed,
                third_fixed,
                n,
                m,
                s,
                &dist_b,
                &dist_a,
            ) {
                return value;
            }
        }
    }

    todo!("use on fixed point to get the offset of the grid in each of 8 configs");
    // todo!("need to fix the an corners' location by finding three other points");
}

fn fun_name(
    target_node: usize,
    first_fixed: (usize, Coord),
    second_fixed: (usize, Coord),
    third_fixed: (usize, Coord),
    n: i64,
    m: i64,
    s: i64,
    corner_a: &HashMap<usize, i64>,
    corner_b: &HashMap<usize, i64>,
) -> Option<Coord> {
    let first_offset = coord_from_distances(
        n * corner_a[&first_fixed.0],
        m * corner_b[&first_fixed.0],
        s,
    );
    let second_offset = coord_from_distances(
        n * corner_a[&second_fixed.0],
        m * corner_b[&second_fixed.0],
        s,
    );
    let third_offset = coord_from_distances(
        n * corner_a[&third_fixed.0],
        m * corner_b[&third_fixed.0],
        s,
    );
    let target_node_offset =
        coord_from_distances(n * corner_a[&target_node], m * corner_b[&target_node], s);
    println!(
        "fixed {} at {:?}, {} at {:?}, {} at {:?}",
        first_fixed.0, first_offset, second_fixed.0, second_offset, third_fixed.0, third_offset
    );
    println!(" target delta {:?}", target_node_offset);
    let origin_coord: Coord = first_fixed.1.to_owned() + first_offset.to_owned();
    let target_out = target_node_offset + origin_coord;
    println!("   target real {:?}", target_out);
    let second_coord = origin_coord + second_offset;
    println!(
        "    second coord {:?} compared to {:?}",
        second_coord, second_fixed.1
    );

    if second_coord == second_fixed.1 {
        return Some(target_out);
    }
    None
}
fn coord_from_distances(d_a: i64, d_b: i64, s: i64) -> Coord {
    let x = (d_a - d_b + s) / 2;
    let y = (d_a + d_b - s) / 2;
    Coord(x, y)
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
