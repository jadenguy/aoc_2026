use std::{
    collections::{HashMap, HashSet},
    io,
};

use regex::Regex;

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
pub fn p2(filename: &str) -> io::Result<(usize, usize)> {
    let data: Vec<String> = common::read_lines(filename)?.map(|l| l.unwrap()).collect();
    let node_map = parse(data);
    let result = find_with_fixed(node_map, 2026, (1, 47, 30), (2, 29, 59), (3, 56, 35));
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
    println!(".{},{}", (generation_size * generation_size), node_count);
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
    first_fixed: (usize, usize, usize),
    second_fixed: (usize, usize, usize),
    third_fixed: (usize, usize, usize),
) -> (usize, usize) {
    let graph = generate_graph(node_map);

    // generate a graph
    // because it's a square and i have a full set of connections, i can search
    // every child node from a bredth first search from two corners, building
    // a coordinate system at 45 off the original, which means unique coords per
    // location. check every orientation once we have the grid set up
    let node_count = graph.iter().count();
    let side_length_f = (node_count as f64).sqrt();
    let mut corners: Vec<usize> = graph
        .iter()
        .filter(|e| e.1.len() == 2)
        .map(|e| *e.0)
        .collect();
    println!("{:?}", corners);
    let a_corner = corners.pop().unwrap();
    let mut b_corner: usize = 0usize;
    let mut side_length = 1usize;
    let mut keep_going = true;
    let mut check: HashMap<usize, usize> = HashMap::new();
    let mut dist: HashMap<usize, usize> = HashMap::new();
    let mut dist_b: HashMap<usize, usize> = HashMap::new();
    dist.insert(a_corner, 0);
    check.insert(a_corner, 0);
    let mut seen: HashSet<usize> = HashSet::new();
    seen.insert(a_corner);
    let mut i = 0;
    println!("a: {}", a_corner);
    while keep_going {
        i += 1;
        if i * i == node_count {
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
            println!("*****corners found {:?}", n);
            b_corner = n.pop().unwrap();
            side_length = i;
        }

        let mut check_next: HashMap<usize, usize> = HashMap::new();
        for node in &check {
            let parent = node.0;
            println!(" checking {}", parent);
            seen.insert(*parent);
            let children = &graph[parent];
            'chil: for child in children {
                if seen.contains(child) {
                    continue 'chil;
                }
                println!("  child {}", child);
                let count_times = check_next.entry(*child).or_insert(0);

                let parent_count = *count_times + 1;
                dist.insert(*child, i);
                check_next.insert(*child, parent_count);
            }
        }
        check = check_next;
        keep_going = check.len() > 1;
        println!("    {:?},{}", dist, side_length);
    }
    println!("starting again from {}", b_corner);
    keep_going = true;
    i = 0;
    check = HashMap::new();
    check.insert(b_corner, 0);
    seen.clear();
    while keep_going {
        i += 1;

        let mut check_next: HashMap<usize, usize> = HashMap::new();
        for node in &check {
            let parent = node.0;
            println!(" checking {}", parent);
            seen.insert(*parent);
            let children = &graph[parent];
            'chil: for child in children {
                if seen.contains(child) {
                    continue 'chil;
                }
                println!("  child {}", child);
                let count_times = check_next.entry(*child).or_insert(0);

                let parent_count = *count_times + 1;
                dist_b.insert(*child, i);
                check_next.insert(*child, parent_count);
            }
        }
        check = check_next;
        keep_going = check.len() > 1;
        println!("    {:?},{}", dist_b, side_length);
    }
    todo!("dropping bellman ford in favor of two corner bfs")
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
        let data: Vec<String> = common::read_lines("./data/test06.txt")
            .unwrap()
            .map(|l| l.unwrap())
            .collect();
        let node_map = parse(data);
        let result = find_with_fixed(node_map, 7, (1, 11, 20), (2, 10, 22), (3, 12, 20));
        assert_eq!(result, (12, 22));
    }
}
