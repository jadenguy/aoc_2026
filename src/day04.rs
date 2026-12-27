use std::io;

use crate::common;

pub fn main(filename: &str) {
    println!("Day 4 part 1: {}", p1(filename).expect("File read error"));
    println!("Day 4 part 2: {}", p2(filename).expect("File read error"));
}
pub fn p1(filename: &str) -> io::Result<usize> {
    let sum: usize = common::read_lines(filename)
        .expect("test data missing")
        .map(|l| l.unwrap().trim().to_string())
        .map(|s| calculate_minimum_length_repeating_set(&s))
        .sum();
    Ok(sum)
}
pub fn p2(filename: &str) -> io::Result<usize> {
    let new_map = common::read_lines(filename)
        .expect("test data missing")
        .map(|l| l.unwrap().trim().to_string())
        .collect::<Vec<_>>()
        .join("");
    Ok(calculate_minimum_length_repeating_set(&new_map))
}
fn calculate_minimum_length_repeating_set(barcode: &str) -> usize {
    let chars: Vec<char> = barcode.chars().collect();
    let barcode_len = chars.len();

    for segment_len in 1..barcode_len {
        let mut substring: Vec<char> = chars[..segment_len].to_vec();
        let mut success = true;

        for (i, &c) in chars.iter().enumerate().skip(segment_len) {
            let idx = i % segment_len;
            match (substring[idx], c) {
                ('?', _) => substring[idx] = c,
                (_, '?') => {}
                (sc, cc) if sc == cc => {}
                _ => {
                    success = false;
                    break;
                }
            }
        }

        if success {
            return segment_len;
        }
    }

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
            .map(calculate_minimum_length_repeating_set)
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
