use std::{collections::HashSet, io};

use crate::common;

pub fn main(filename: &str) {
    println!("Day 2 part 1: {}", p1(filename).expect("File read error"));
    // println!("Day 2 part 2: {}", p2(filename).expect("File read error"));
}

pub fn p1(filename: &str) -> io::Result<usize> {
    let iter = common::read_lines(filename).expect("test data missing");
    let data: Vec<String> = iter.map(|line| line.unwrap().trim().to_string()).collect();
    let result = process(data);
    Ok(result)
}
struct Position {
    x: usize,
    y: usize,
}
fn process(data: Vec<String>) -> usize {
    let mut positions: HashSet<Position> = HashSet::new();

    let mut side_length = 0;
    let mut row :usize= 0;
    let mut column :usize= 0;

    for line in data.iter() {
        let line = line.trim();
        if side_length == 0 {
            side_length = line.len()
        }
        for char in line.chars() {
            let cell:Position =  { row:row, column:column };
            positions.add(cell);
            column += 1;
        }
        row += 1;
        column = 0;
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_program_example_one() {
        let data: Vec<String> = r#"   #...#
                                    .....
                                    .....
                                    .....
                                    #...#
                                "#
        .split("\n")
        .map(|x| x.trim().to_string())
        .collect();
        assert_eq!(process(data), 1);
    }
    //     #[test]
    //     fn process_program_examples() {
    //         let mut iter = common::read_lines("./data/test02.txt").expect("test data missing");
    //         let results: Vec<_> = iter
    //             .by_ref()
    //             .take(3)
    //             .map(|line| process_program(&line.expect("read error")))
    //             .collect();
    //
    //         assert_eq!(results[0], (11));
    //         assert_eq!(results[1], (30));
    //         assert_eq!(results[2], (35));
    //     }
}
