use std::{collections::HashMap, io};

use regex::Regex;

use crate::common;

pub fn main(filename: &str) {
    println!("Day 6 part 1: {}", p1(filename).expect("File read error"));
    println!("Day 6 part 2: {}", p2(filename).expect("File read error"));
}
pub fn p1(filename: &str) -> io::Result<usize> {
    let data: Vec<String> = common::read_lines(filename)?.map(|l| l.unwrap()).collect();
    let node_map = parse(data);
    let result = find_center(node_map);
    Ok(result)
}

pub fn p2(filename: &str) -> io::Result<usize> {
    Ok(0)
}
struct Node(usize);
fn parse(input: Vec<String>) -> HashMap<Node, Vec<Node>> {
    let ret: HashMap<Node, Vec<Node>> = HashMap::new();
    let re = Regex::new(r"^(\d*)->((\d*),(,*))+$").unwrap();
    for line in input {
        if let Some(caps) = re.captures(&line) {
            let targets: Vec<usize> = caps
                .iter()
                .skip(2)
                .map_while(|Some(n)| n.parse::<usize>().unwrap())
                .collect();
        }
    }

    ret
}
fn find_center(data: HashMap<Node, Vec<Node>>) -> usize {
    todo!()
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
        let result = find_center(node_map);
        assert_eq!(result, 6);
    }
}
