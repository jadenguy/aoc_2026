use std::io;

use crate::common;

pub fn main(filename: &str) {
    println!(
        "Process Result {}",
        process(filename).expect("File read error")
    );
}
pub fn process(filename: &str) -> io::Result<i64> {
    let mut x: std::collections::HashMap<i64, usize> = std::collections::HashMap::new();
    for line_res in common::read_lines(filename)? {
        let line = line_res?;
        if let Ok(num) = line.trim().parse::<i64>() {
            *x.entry(num).or_insert(0) += 1;
        }
    }

    Ok(0)
}

#[cfg(test)]
mod tests {
    use crate::day01::*;

    #[test]
    fn test_process() {
        let result = process("./data/test01.txt").expect("process failed");
        assert_eq!(result, 186276);
    }
}
