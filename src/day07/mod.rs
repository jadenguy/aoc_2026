use crate::{
    common,
    day07::{Location::*, coords::Coord},
};
use std::{
    collections::{HashMap, VecDeque},
    io, panic,
};
pub mod coords;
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
    let instructions = parse(input);
    let results = resolve_map(instructions);
    if let Some(shovel) = results.get("SHOVEL") {
        return Ok(*shovel);
    }
    panic!("solution failed to resolve")
}
pub fn p2(filename: &str) -> io::Result<Coord> {
    let input = common::read_lines(filename)
        .expect("File read error")
        .map(|l| l.unwrap().to_string())
        .collect();
    let mut instructions: Vec<LocationEntry> = parse(input);
    instructions.sort_by(|a, b| a.target.cmp(&b.target));
    println!("{instructions:?}");
    let results = resolve_map(instructions);
    if let Some(x) = results.get("X") {
        return Ok(*x);
    }
    panic!("solution failed to resolve")
}
fn parse(input: Vec<String>) -> Vec<LocationEntry> {
    use regex::Regex;
    let re = Regex::new(r"^(.+) is (.*)(from|between|at) (\w+)( and )*(.*)$").unwrap();
    let mut ret = vec![];
    for line in input {
        if let Some(cap) = re.captures(&line) {
            let target = cap[1].to_string();
            match &cap[3] {
                "at" => {
                    let x = cap[4].parse::<i64>().unwrap();
                    let y = cap[6].replace(",", "").parse::<i64>().unwrap();
                    let location = Coord(x, y);
                    ret.push(LocationEntry {
                        target,
                        entry: Located { location },
                    });
                }
                "from" => {
                    let source = cap[4].to_string();
                    let coord_string: Vec<i64> = cap[2]
                        .split(",")
                        .map(|c| c.trim().replace("+", "").parse::<i64>().unwrap())
                        .collect();
                    let coord = Coord(coord_string[0], coord_string[1]);
                    ret.push(LocationEntry {
                        target: target.to_string(),
                        entry: Delta {
                            source: source.to_string(),
                            difference: coord,
                        },
                    });
                    ret.push(LocationEntry {
                        target: source,
                        entry: Delta {
                            source: target,
                            difference: coord.multiply(-1),
                        },
                    });
                }
                "between" => {
                    let a = cap[4].to_string();
                    let b = cap[6].to_string();
                    ret.push(LocationEntry {
                        entry: Between {
                            a: a.to_string(),
                            b: b.to_string(),
                        },
                        target: target.to_string(),
                    });
                    ret.push(LocationEntry {
                        target: a.to_string(),
                        entry: ReflectAround {
                            source: b.to_string(),
                            pivot: target.to_string(),
                        },
                    });
                    ret.push(LocationEntry {
                        target: b.to_string(),
                        entry: ReflectAround {
                            source: a.to_string(),
                            pivot: target.to_string(),
                        },
                    });
                }
                _ => todo!("  missing location rule for {:?}", &cap[3]),
            };
        }
    }
    ret
}
fn resolve_map(instructions: Vec<LocationEntry>) -> HashMap<String, Coord> {
    let mut ret: HashMap<String, Coord> = HashMap::new();
    let instruction_groups = group_instructions(instructions);
    let mut keys: VecDeque<String> = instruction_groups.keys().map(|k| k.to_string()).collect();
    let mut count_since_update = 0;
    while count_since_update < keys.len()
        && let Some(key) = keys.pop_front()
    {
        println!("{key}");
        count_since_update += 1;
        let found_count = ret.len();
        for entry in instruction_groups[&key].iter() {
            match entry {
                Located { location } => {
                    ret.insert(key.to_string(), *location);
                }
                Delta { source, difference } => {
                    if let Some(coord) = ret.get(source) {
                        let target_coord = coord.add(*difference);
                        ret.insert(key.to_string(), target_coord);
                    }
                }
                Between { a, b } => {
                    if let Some(coord_a) = ret.get(a)
                        && let Some(coord_b) = ret.get(b)
                    {
                        let target_coord = coord_a.add(*coord_b).divide(2);
                        ret.insert(key.to_string(), target_coord);
                    }
                }
                ReflectAround { source, pivot } => {
                    if let Some(coord_source) = ret.get(source)
                        && let Some(coord_pivot) = ret.get(pivot)
                    {
                        let target_coord = coord_pivot.multiply(2).subtract(*coord_source);
                        ret.insert(key.to_string(), target_coord);
                    }
                }
            }
        }
        if found_count < ret.len() {
            println!("{ret:?}");
            count_since_update = 0
        } else {
            keys.push_back(key)
        }
    }
    ret
}

fn group_instructions(instructions: Vec<LocationEntry>) -> HashMap<String, Vec<Location>> {
    let mut instruction_groups: HashMap<String, Vec<Location>> = HashMap::new();
    for instruction in instructions {
        let LocationEntry { target, entry } = instruction;
        instruction_groups
            .entry(target)
            .or_insert(vec![])
            .push(entry);
    }
    instruction_groups
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LocationEntry {
    target: String,
    entry: Location,
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Location {
    Located { location: Coord },
    Between { a: String, b: String },
    Delta { source: String, difference: Coord },
    ReflectAround { source: String, pivot: String },
}

#[cfg(test)]
mod tests {
    use super::resolve_map;

    use super::{Location::*, LocationEntry, coords::Coord, parse};

    #[test]
    fn process_program_example_one() {
        static RULES: &str = r#"
            A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B
            "#;
        let input = RULES.split("\n").map(|x| x.trim().to_string()).collect();
        let codes = parse(input);
        let results = resolve_map(codes);
        assert_eq!(results.get("SHOVEL"), Some(&Coord(10185, 13797)));
    }
    static RULES: &str = r#"
            Z is at 2,2
            Y is between Z and X
            Y is at 1,1
            "#;
    #[test]
    fn process_program_example_two_parse() {
        let input = RULES.split("\n").map(|x| x.trim().to_string()).collect();
        let parsed_data = parse(input);
        // located should exist
        assert!(parsed_data.contains(&LocationEntry {
            target: "Z".to_string(),
            entry: Located {
                location: Coord(2, 2)
            },
        }));
        assert!(parsed_data.contains(&LocationEntry {
            target: "Y".to_string(),
            entry: Located {
                location: Coord(1, 1),
            },
        }));
        // either is fine
        assert!(
            parsed_data.contains(&LocationEntry {
                target: "Y".to_string(),
                entry: Between {
                    a: "Z".to_string(),
                    b: "X".to_string(),
                }
            }) || parsed_data.contains(&LocationEntry {
                target: "Y".to_string(),
                entry: Between {
                    a: "X".to_string(),
                    b: "Z".to_string(),
                }
            })
        );
        // revert
        assert!(parsed_data.contains(&LocationEntry {
            target: "X".to_string(),
            entry: ReflectAround {
                source: "Z".to_string(),
                pivot: "Y".to_string(),
            }
        }));
        assert!(parsed_data.contains(&LocationEntry {
            target: "Z".to_string(),
            entry: ReflectAround {
                source: "X".to_string(),
                pivot: "Y".to_string()
            }
        }));
    }

    #[test]
    fn process_program_example_two() {
        let input = RULES.split("\n").map(|x| x.trim().to_string()).collect();
        let _codes = parse(input);

        let results = resolve_map(_codes);
        assert_eq!(results.get("X"), Some(&Coord(0, 0)));
    }
}
