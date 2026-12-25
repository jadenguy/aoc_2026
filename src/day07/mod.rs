use std::io;
pub mod coords;

use crate::common;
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
fn parse(input: Vec<String>) -> Vec<LocationData> {
    use regex::Regex;

    let re_date = Regex::new(r"^\d{4}-\d{2}-\d{2}$").unwrap();
    let re_time = Regex::new(r"^\d{2}:\d{2}$").unwrap();

    for input in ["2026-12-24", "14:30", "hello"] {
        match (re_date.is_match(input), re_time.is_match(input)) {
            (true, _) => println!("{} is a date", input),
            (_, true) => println!("{} is a time", input),
            _ => println!("{} unknown", input),
        }
    }
    todo!()
}

fn process(codes: Vec<LocationData>, key: &str) -> coords::Coord {
    todo!()
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LocationData {
    Between(String, coords::Coord),
    At(String, coords::Coord),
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
