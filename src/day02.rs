use std::io;

use crate::common;

pub fn main(filename: &str) {
    println!("Day 2 part 1: {}", p1(filename).expect("File read error"));
    // println!("Day 2 part 2: {}", p2(filename).expect("File read error"));
}

pub fn p2(filename: &str) -> io::Result<usize> {
    let mut iter = common::read_lines(filename)?;

    while let Some(line_res) = iter.next() {
        let new_program = rearrange(line_res?);
        return Ok(process_program(new_program));
    }
    panic!("this shouldn't happen")
}

fn rearrange(line_res: String) -> String {
    todo!()
}
pub fn p1(filename: &str) -> io::Result<usize> {
    let mut iter = common::read_lines(filename)?;
    while let Some(line_res) = iter.next() {
        return Ok(process_program(line_res?));
    }
    panic!("this shouldn't happen")
}

fn get_distance(position: usize, color: char) -> usize {
    let path_pattern: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let len: usize = path_pattern.len();
    let mod_position = position % len;
    // println!(" start at {}", path_pattern[mod_position]);
    for step in 1..7 {
        let candidate = (mod_position + step) % len;
        let var_name = path_pattern[candidate];
        // println!("  check at {}", var_name);
        if var_name == color {
            // println!("   target at {}", step);
            return step;
        }
    }
    0
}

fn process_program(line: String) -> usize {
    let mut position = 0;
    for color in line.chars() {
        // println!("want {}", color);
        position += get_distance(position, color);
        // println!("ended {}", position)
    }
    position
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_program_example_one() {
        assert_eq!(process_program(String::from("obbvb")), 16);
    }
    #[test]
    fn process_program_example_two() {
        assert_eq!(process_program(String::from("roygbv")), 11);
    }
    #[test]
    fn process_program_example_three() {
        assert_eq!(process_program(String::from("vbgyor")), 30);
    }
    #[test]
    fn process_program_example_four() {
        assert_eq!(process_program(String::from("vvvvvv")), 35);
    }
    #[test]
    fn process_program() {
        let mut iter = common::read_lines("./data/test02.txt").expect("test data missing");
        let results: Vec<_> = iter
            .by_ref()
            .take(3)
            .map(|line| process_program(line.expect("read error")))
            .collect();

        assert_eq!(results[0], (11));
        assert_eq!(results[1], (30));
        assert_eq!(results[2], (35));
    }
}
