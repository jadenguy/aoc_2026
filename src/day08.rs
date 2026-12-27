use std::io;

use crate::common;

pub fn main(filename: &str) {
    println!("Day 8 part 1: {}", p1(filename).expect("File read error"));
    println!("Day 8 part 2: {}", p2(filename).expect("File read error"));
}
pub fn p1(filename: &str) -> io::Result<&str> {
    let data: Vec<String> = common::read_lines(filename)?
        .map(|l| l.unwrap())
        .collect();
    let machine = parse(&data);
    let result = process(&machine).to_owned();
    Ok(Box::leak(result.into_boxed_str()))
}
pub fn p2(filename: &str) -> io::Result<&str> {
    // let data: Vec<String> = common::read_lines(filename)?.map(|l| l.unwrap()).collect();
    todo!("p2 {filename}")
}
struct Machine {
    seed: String,
    start: usize,
    length: usize,
}

// Placeholder: parse the input lines into a Machine struct
fn parse(data: &Vec<String>) -> Machine {
    // TODO: Implement parsing logic
    Machine {
        seed: String::new(),
        start: 0,
        length: 0,
        let tmp_dir = std::env::temp_dir();
        let file_path = tmp_dir.join("day08_test_input.txt");
        std::fs::write(&file_path, "Seed: abcde\nPassword start: 60\nPassword length: 8\n")
            .expect("Failed to write test file");

        let output = p1(file_path.to_str().unwrap()).expect("p1 failed");
        assert_eq!(output, "dceacbed");
    }
}

// Placeholder: process a Machine and return a string slice
fn process(machine: &Machine) -> &str {
    // TODO: Implement processing logic
    ""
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
         let expected = "dceacbed";
   }
}
