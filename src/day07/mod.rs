use std::{
    collections::{HashMap, HashSet},
    io,
};

use crate::{
    common,
    day07::{
        LocationData::{Between, Delta, Located},
        coords::Coord,
    },
};
pub mod coords;

// use crate::common;
pub fn main(filename: &str) {
    let p1 = p1(filename).expect("File read error");
    println!("Day 7 part 1: {},{}", p1.0, p1.1);
    let p2 = p2(filename).expect("File read error");
    println!("Day 7 part 2: {},{}", p2.0, p2.1);
}
pub fn p1(filename: &str) -> io::Result<Coord> {
    let input = common::read_lines(filename)
        .expect("File read error")
        .map(|l| l.unwrap().to_string())
        .collect();
    let codes = parse(input);
    let results = resolve_map(codes);
    if let Some(Located(shovel)) = results.get("SHOVEL") {
        return Ok(*shovel);
    }
    panic!("solution failed to resolve")
}
pub fn p2(filename: &str) -> io::Result<Coord> {
    let input = common::read_lines(filename)
        .expect("File read error")
        .map(|l| l.unwrap().to_string())
        .collect();
    let codes = parse(input);
    let results = resolve_map(codes);
    fun_name(results).unwrap()
}

fn fun_name(results: HashMap<String, LocationData>) -> Option<Result<Coord, io::Error>> {
    println!("{results:?}");

    println!("mapped {}", results.iter().len());
    let locations: HashSet<Coord> = results
        .values()
        .filter_map(|f| match f {
            Located(l) => Some(*l),
            _ => None,
        })
        .collect();
    println!("located {}", locations.iter().len());
    let offsets = [
        Coord(0, 0),
        Coord(1, 1),
        Coord(1, -1),
        Coord(-1, 1),
        Coord(-1, -1),
    ];

    for coord in locations.iter() {
        if offsets.iter().all(|d| locations.contains(&coord.add(*d))) {
            return Some(Ok(*coord));
        }
    }
    None
}
fn parse(input: Vec<String>) -> HashMap<String, LocationData> {
    use regex::Regex;
    let re = Regex::new(r"^(.+) is (.*)(from|between|at) (\w+)( and )*(.*)$").unwrap();
    let mut ret: HashMap<String, LocationData> = HashMap::new();
    for line in input {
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

            ret.insert(cap[1].to_string(), l);
        }
    }
    ret
}

fn resolve_map(mut instructions: HashMap<String, LocationData>) -> HashMap<String, LocationData> {
    let keys: Vec<String> = instructions.keys().map(|x| x.to_owned()).collect();
    let mut keep_going = true;
    while keep_going {
        keep_going = false;
        for key in &keys {
            if let Some(v) = &instructions.get(key) {
                match v {
                    Located(_) => (),
                    Delta(source_key, diff) => {
                        if let Some(value) = instructions.get(source_key)
                            && let LocationData::Located(source) = value
                        {
                            keep_going = true;
                            let new_location = source.add(diff.to_owned());

                            instructions.insert(key.to_string(), Located(new_location));
                        }
                    }
                    Between(relative_a, relative_b) => {
                        if let Some(a_value) = instructions.get(relative_a)
                            && let Some(b_value) = instructions.get(relative_b)
                            && let LocationData::Located(a) = a_value
                            && let LocationData::Located(b) = b_value
                        {
                            keep_going = true;
                            let new_location = a.add(b.to_owned()).divide(2);
                            instructions.insert(key.to_string(), Located(new_location));
                        }
                    }
                }
            }
        }
    }
    instructions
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
        let results = resolve_map(codes);
        let location_data = Some(&LocationData::Located(coords::Coord(10185, 13797)));
        assert_eq!(results.get("SHOVEL"), location_data);
    }
}
