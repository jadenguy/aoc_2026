use std::{
    collections::{HashMap, HashSet},
    io,
};

use regex::Regex;

use crate::common;

pub fn main(filename: &str) {
    println!("Day 6 part 1: {}", p1(filename).expect("File read error"));
    println!("Day 6 part 2: {}", p2(filename).expect("File read error"));
}
pub fn p1(filename: &str) -> io::Result<usize> {
    let data: Vec<String> = common::read_lines(filename)?.map(|l| l.unwrap()).collect();
    let node_map = parse(data);
    let result = find_center_of_square_network(node_map);
    Ok(result)
}
pub fn p2(_filename: &str) -> io::Result<usize> {
    todo!("d6p2");
    // println!("{}", filename);
    // Ok(0)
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
    let mut nodes: HashMap<usize, Vec<usize>> = HashMap::new();
    for entry in data {
        let key = entry.0;
        let values = entry.1;
        // println!("{}:{:?}", key, values);
        for value in values {
            nodes.entry(key).or_insert(vec![]).push(value);
            nodes.entry(value).or_insert(vec![]).push(key);
        }
    }
    // because it's a square and i have a full set of connections, i can search
    // every child node from a bredth first search, adding a path count score to
    // find the cell with the most paths for the generation, and check that the
    // generation is the sqrt of the node count.
    let node_count = nodes.iter().count();
    let corners: Vec<usize> = nodes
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

    while generation_size * generation_size < node_count {
        let mut check_next: HashMap<usize, usize> = HashMap::new();
        for node in &check {
            let parent = node.0;
            seen.insert(*parent);
            let children = &nodes[parent];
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
}
