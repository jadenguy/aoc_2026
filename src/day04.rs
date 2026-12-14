use std::{collections::HashSet, io};

use crate::common;

pub fn main(filename: &str) {
    println!("Day 4 part 1: {}", p1(filename).expect("File read error"));
    println!("Day 4 part 2: {}", p2(filename).expect("File read error"));
}

pub fn p1(filename: &str) -> io::Result<usize> {
    let data: Vec<String> = common::read_lines(filename)
        .expect("test data missing")
        .map(|line| line.unwrap().trim().to_string())
        .collect();
    let parse = parse(data);
    Ok(0)
}
pub fn p2(filename: &str) -> io::Result<usize> {
    // let data: Vec<String> = common::read_lines(filename)
    //     .expect("test data missing")
    //     .map(|line| line.unwrap().trim().to_string())
    //     .collect();
    // let parse = parse(data);
    Ok(0)
}
fn parse(data: Vec<String>) -> ParseResults {
    for line in data.iter() {
        let line = line.trim();
        println!("{}", line);
    }
    ParseResults {}
}
struct ParseResults {}

#[cfg(test)]
mod tests_p1 {
    use super::*;

    #[test]
    fn process_program_example_one() {
        const PATTERN: &str = r#"
            #...#
            .....
            .....
            .....
            #...#
            "#;
        assert_eq!(process(PATTERN), 1);
    }

    fn process(pattern: &str) -> usize {
        let data: Vec<String> = pattern
            .split("\n")
            .skip(1)
            .map(|x| x.trim().to_string())
            .collect();
        do_work(parse(data))
    }
}
