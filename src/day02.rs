use std::io;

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

fn process(line: String) -> usize {
    // println!("{}", line);
    0
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_keys_test() {
        let mut iter = common::read_lines("./data/test02.txt").expect("test data missing");
        let results: Vec<_> = iter
            .by_ref()
            .take(3)
            .map(|line| process(line.expect("read error")))
            .collect();

        assert_eq!(results[0], 11);
        assert_eq!(results[1], 22);
        assert_eq!(results[2], 33);
    }
}
