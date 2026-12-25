use std::{collections::HashMap, io};

use crate::day07::{
    LocationData::{Between, Delta, Located},
    coords::Coord,
};
pub mod coords;

// use crate::common;
pub fn main(filename: &str) {
    println!("Day 7 part 1: {}", p1(filename).expect("File read error"));
    println!("Day 7 part 2: {:?}", p2(filename).expect("File read error"));
}
pub fn p1(filename: &str) -> io::Result<usize> {
    todo!("day 7 p 1, {}", filename)
}
pub fn p2(filename: &str) -> io::Result<usize> {
    todo!("day 7 p 2, {}", filename)
}
fn parse(input: Vec<String>) -> HashMap<String, LocationData> {
    use regex::Regex;
    let re = Regex::new(r"^(.+) is (.*)(from|between|at) (\w+)( and )*(.*)$").unwrap();
    let mut ret: HashMap<String, LocationData> = HashMap::new();
    for line in input {
        println!("{line}");
        if let Some(cap) = re.captures(&line) {
            let l = match &cap[3] {
                "at" => {
                    let x = cap[4].parse::<i64>().unwrap();
                    let y = cap[6].replace(",", "").parse::<i64>().unwrap();
                    let coord = Coord(x, y);
                    Located(coord)
                }
                "from" => {
                    let z = cap[4].to_string();
                    let coord_string: Vec<i64> = cap[2]
                        .split(",")
                        .map(|c| c.trim().replace("+", "").parse::<i64>().unwrap())
                        .collect();
                    let coord = Coord(coord_string[0], coord_string[1]);
                    Delta(z, coord)
                }
                "between" => {
                    let a = cap[4].to_string();
                    let b = cap[6].to_string();
                    Between(a, b)
                }
                _ => todo!("  missing location rule for {:?}", &cap[3]),
            };
            println!("{:?}", l);
            ret.insert(cap[1].to_string(), l);
        }
    }
    todo!()
}

fn process(codes: HashMap<String, LocationData>, key: &str) -> Coord {
    todo!("find the entry for shovel");
    todo!("either ");
    todo!();
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LocationData {
    Located(Coord),
    Between(String, String),
    Delta(String, coords::Coord),
}

#[cfg(test)]
mod tests_p1 {
    use super::*;
    #[test]
    fn process_program_example_one() {
        let input = r#"
                A is at 10606,13707
                B is +17,-161 from A
                C is -91,+60 from D
                E is at 10379,13888
                G is +0,-0 from H
                SHOVEL is between F and C
                F is at 9960,13817
                D is between E and B
                "#
        .split("\n")
        .map(|x| x.trim().to_string())
        .collect();
        let codes = parse(input);
        let results = process(codes, "SHOVEL");
        assert_eq!(results, coords::Coord(10185, 13797))
    }
}
