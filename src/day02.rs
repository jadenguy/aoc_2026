use std::{arch::naked_asm, io};

use crate::common;

pub fn main(filename: &str) {
    println!("Day 2 part 1: {}", p1(filename).expect("File read error"));
    // println!(
    //     "Day 2 part 2: {}",
    //     p2(filename).expect("File read error")
    // );
}

pub fn p1(filename: &str) -> io::Result<usize> {
    let mut iter = common::read_lines(filename)?;
    let mut result = 0;
    while let Some(line_res) = iter.next() {
        result = process(line_res?);
    }
    Ok(result)
}

fn get_distance(position: usize, color: char) -> usize {
    let x = String::from("roygbv").chars();
    let len: usize = x.len();
    let mut distance = position / len;
    let mod_position = position % len;
    println!(" start at {}", x[mod_position]);
    for step in 1..6 {
        distance += 1;
        let candidate = (mod_position + step) % len;
        let var_name = x[candidate];
        println!(" check at {}", var_name);
        if var_name == color {
            println!("  found! at {} steps", steps);
            break;
        }
    }
    distance
}

fn process(line: String) -> usize {
    let mut position = 0;
    for color in line.chars() {
        println!("want {}", color);
        position += get_distance(position, color);
    }
    position
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_program_example() {
        assert_eq!(process(String::from("obbvb")), 16);
    }
    #[test]
    fn process_program() {
        let mut iter = common::read_lines("./data/test02.txt").expect("test data missing");
        let results: Vec<_> = iter
            .by_ref()
            .take(3)
            .map(|line| process(line.expect("read error")))
            .collect();

        assert_eq!(results[0], (11));
        assert_eq!(results[1], (22));
        assert_eq!(results[2], (33));
    }
}
