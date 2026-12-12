use std::{collections::HashMap, io};

use crate::common;

pub fn main(filename: &str) {
    println!("Day 2 part 1: {}", p1(filename).expect("File read error"));
    println!("Day 2 part 2: {}", p2(filename).expect("File read error"));
}

pub fn p2(filename: &str) -> io::Result<usize> {
    let mut iter = common::read_lines(filename)?;

    while let Some(line_res) = iter.next() {
        let new_program = rearrange(&line_res?);
        return Ok(process_program(&new_program));
    }
    panic!("this shouldn't happen")
}

fn rearrange(line_res: &str) -> String {
    let mut color_frequency: HashMap<char, usize> = HashMap::new();
    for color in line_res.chars() {
        *color_frequency.entry(color).or_insert(0) += 1;
    }
    let mut result: Vec<char> = vec![];
    // Reversed pattern, then bring 'r' to front.
    let mut chars: Vec<char> = PATH_PATTERN_STR.chars().rev().collect();
    if let Some(pos) = chars.iter().position(|c| *c == 'r') {
        let r = chars.remove(pos);
        chars.insert(0, r);
    }

    for color in chars {
        let count = *color_frequency.entry(color).or_insert(0);
        for _ in 0..count {
            result.push(color);
        }
    }
    result.iter().collect()
}
pub fn p1(filename: &str) -> io::Result<usize> {
    let mut iter = common::read_lines(filename)?;
    while let Some(line_res) = iter.next() {
        return Ok(process_program(&line_res?));
    }
    panic!("this shouldn't happen")
}

const PATH_PATTERN_STR: &str = "roygbv";
fn get_distance(position: usize, color: char) -> usize {
    let path_pattern: Vec<char> = PATH_PATTERN_STR.chars().collect();
    let len: usize = path_pattern.len();
    let mod_position = position % len;
    for step in 1..7 {
        let candidate = (mod_position + step) % len;
        let var_name = path_pattern[candidate];
        if var_name == color {
            return step;
        }
    }
    0
}

fn process_program(line: &str) -> usize {
    let mut position = 0;
    for color in line.chars() {
        position += get_distance(position, color);
    }
    position
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reprogram_example_one() {
        assert_eq!(rearrange("rybryb"), "rrbbyy");
    }
    #[test]
    fn check_reprogram_example_one() {
        assert_eq!(process_program(&rearrange("rybryb")), 32);
    }
    #[test]
    fn check_reprogram_example_two() {
        assert_eq!(process_program(&rearrange("vrvbvg")), 33);
    }
    #[test]
    fn check_reprogram_example_three() {
        assert_eq!(process_program(&rearrange("groovyyoyo")), 55);
    }
    #[test]
    fn check_reprogram_example_four() {
        assert_eq!(process_program(&rearrange("roygbvroygbvroygbv")), 103);
    }
    #[test]
    fn process_program_example_one() {
        assert_eq!(process_program("obbvb"), 16);
    }
    #[test]
    fn process_program_example_two() {
        assert_eq!(process_program("roygbv"), 11);
    }
    #[test]
    fn process_program_example_three() {
        assert_eq!(process_program("vbgyor"), 30);
    }
    #[test]
    fn process_program_example_four() {
        assert_eq!(process_program("vvvvvv"), 35);
    }
    #[test]
    fn process_program_examples() {
        let mut iter = common::read_lines("./data/test02.txt").expect("test data missing");
        let results: Vec<_> = iter
            .by_ref()
            .take(3)
            .map(|line| process_program(&line.expect("read error")))
            .collect();

        assert_eq!(results[0], (11));
        assert_eq!(results[1], (30));
        assert_eq!(results[2], (35));
    }
}
