use std::io;

use crate::common;

pub fn main(filename: &str) {
    println!("Day 4 part 1: {}", p1(filename).expect("File read error"));
    println!("Day 4 part 2: {}", p2(filename).expect("File read error"));
}
pub fn p1(filename: &str) -> io::Result<usize> {
    let sum: usize = common::read_lines(filename)
        .expect("test data missing")
        .map(|line| line.unwrap().trim().to_string())
        .map(|a| calculate_minimum_length_repeating_set(&a))
        .sum();
    Ok(sum)
}
pub fn p2(filename: &str) -> io::Result<usize> {
    return Ok(0);
    // let sum: usize = common::read_lines(filename)
    //     .expect("test data missing")
    //     .map(|line| line.unwrap().trim())
    //     .map(|a| calculate_minimum_length_repeating_set(a))
    //     .sum();
    // Ok(sum)
}
fn calculate_minimum_length_repeating_set(barcode: &str) -> usize {
    let barcode_len = barcode.len();
    let chars: Vec<char> = barcode.chars().collect();
    for segment_len in 1..barcode_len - 1 {
        let substring = chars.iter().take(segment_len);
        for char_index in segment_len..barcode_len {
            if substring.value_at(char_index) == '?' {
                substring[char_index] = chars[char_index];
            }
        }
    }
    barcode_len
}
struct ParseResults {
    lines: Vec<String>,
}

#[cfg(test)]
mod tests_p1 {
    use super::*;

    #[test]
    fn process_program_example_one() {
        const PATTERN: &str = "rgbrgbrgbr";
        assert_eq!(calculate_minimum_length_repeating_set(PATTERN), 16);
    }
    #[test]
    fn process_program_examples() {
        const PATTERN: &str = r#"
            rgbrgbrgbr
            ?rv
            o??v???y
            ??bg?v??
            ??b?????
            ???
            "#;
        assert_eq!(process(PATTERN), 16);
    }
    fn process(pattern: &str) -> usize {
        pattern
            .split("\n")
            .skip(1)
            .map(|x| x.trim())
            .map(|a| calculate_minimum_length_repeating_set(a))
            .sum()
    }
}
