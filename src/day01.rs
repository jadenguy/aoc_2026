use crate::common;
use std::env;

/// Reads the contents of a file and returns a vector of lines.
/// Panics if the file cannot be read.
pub fn read_file(filename: &str) -> Vec<String> {
    common::read_lines(filename)
        .expect("Failed to read file")
        .map(|res| res.unwrap_or_default())
        .collect()
}

/// Reads a file and prints each line.
pub fn main(filename: &str) {
    let lines = read_file(filename);
    for line in lines {
        println!("{}", line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_test01() {
        let lines = read_file("./data/test01.txt");
        assert!(!lines.is_empty(), "test01.txt should not be empty");
        assert_eq!(lines[0], "57", "first line should be 57");
    }
}
