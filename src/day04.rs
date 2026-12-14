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
    let map: Vec<String> = common::read_lines(filename)
        .expect("test data missing")
        .map(|line| line.unwrap().trim().to_string())
        .collect();
    let new_map = map.join("");
    Ok(calculate_minimum_length_repeating_set(&new_map))
}
fn calculate_minimum_length_repeating_set(barcode: &str) -> usize {
    // println!("{}", barcode);
    let barcode_len = barcode.len();
    let chars: Vec<char> = barcode.chars().collect();
    for segment_len in 1..barcode_len {
        let mut success = true;
        let mut substring: Vec<char> = chars.iter().map(|c| c.clone()).take(segment_len).collect();
        // println!(" {:?}", substring);
        'char_check: for char_index in segment_len..barcode_len {
            if substring[char_index % segment_len] == '?' {
                substring[char_index % segment_len] = chars[char_index];
            } else if chars[char_index] == '?' {
            } else if substring[char_index % segment_len] != chars[char_index] {
                // println!(
                //     "  {} doesn't match {} at position {}",
                //     substring[char_index % segment_len],
                //     chars[char_index],
                //     char_index
                // );
                success = false;
                break 'char_check;
            }
        }
        if success {
            // println!("  {} found substring! {:?}", segment_len, substring);
            return segment_len;
        }
    }
    // println!("  {} full string only :(", barcode_len);
    barcode_len
}

#[cfg(test)]
mod tests_p1 {
    use super::*;

    #[test]
    fn process_program_example_one() {
        const PATTERN: &str = "rgbrgbrgbr";
        assert_eq!(calculate_minimum_length_repeating_set(PATTERN), 3);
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
    #[test]
    fn process_program_example_p2() {
        const PATTERN: &str = r#"
            rro??
            ?g
            ?g???
            ??r?????
            ??g?
            ??
            yy?v?o
            ???v
            b?g??
            ?y??v?or
            ????r?o
            ??
            ?????
            ?r??v?r
            "#;
        assert_eq!(process_2(PATTERN), 16);
    }
    fn process(pattern: &str) -> usize {
        pattern
            .split("\n")
            .skip(1)
            .map(|x| x.trim())
            .map(|a| calculate_minimum_length_repeating_set(a))
            .sum()
    }
    fn process_2(pattern: &str) -> usize {
        let collect: Vec<String> = pattern
            .split("\n")
            .skip(1)
            .map(|x| x.trim().to_string())
            .collect();
        let join = collect.join("");

        calculate_minimum_length_repeating_set(&join)
    }
}
