use std::io;

use crate::common;

pub fn main(filename: &str) {
    println!("Day 8 part 1: {}", p1(filename).expect("File read error"));
    println!("Day 8 part 2: {}", p2(filename).expect("File read error"));
}
pub fn p1(filename: &str) -> io::Result<&str> {
    todo!("p1 {filename}")
}
pub fn p2(filename: &str) -> io::Result<&str> {
    // let data: Vec<String> = common::read_lines(filename)?.map(|l| l.unwrap()).collect();
    todo!("p2 {filename}")
}
struct Machine {
    Seed: String,
    Start: usize,
    Length: usize,
}
#[cfg(test)]
mod tests_p1 {
    use super::*;
    #[test]
    fn process_program_example_one() {
        let data: Vec<String> = r#"
            Seed: abcde
            Password start: 60
            Password length: 8
            "#
        .split("\n")
        .skip(1)
        .map(|x| x.trim().to_string())
        .collect();
        // write a method in the main mod called parse that returns a struct called a Machine
        // write a method in the main mod called process that takes the machine and returns an &str
        let expected = "dceacbed";
        // compare output of the expected with the above value.
    }
}
