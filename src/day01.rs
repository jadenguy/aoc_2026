use std::{collections::HashMap, io};

use crate::common;

pub fn build_counts(filename: &str) -> io::Result<HashMap<i64, usize>> {
    let mut counts = HashMap::new();
    for line_res in common::read_lines(filename)? {
        let line = line_res?;
        if let Ok(num) = line.trim().parse::<i64>() {
            *counts.entry(num).or_insert(0) += 1;
        }
    }
    Ok(counts)
}

pub fn top_product(filename: &str) -> io::Result<i64> {
    let counts = build_counts(filename)?;
    let mut vec: Vec<(i64, usize)> = counts.into_iter().collect();
    vec.sort_by_key(|&(_, v)| std::cmp::Reverse(v));
    let product: i64 = vec.iter().take(3).map(|&(k, _)| k).product();
    Ok(product)
}

pub fn rare_product(filename: &str) -> io::Result<i64> {
    let counts = build_counts(filename)?;
    let mut vec: Vec<(i64, usize)> = counts.into_iter().collect();
    vec.sort_by_key(|&(_, v)| v);
    let product: i64 = vec.iter().take(3).map(|&(k, _)| k).product();
    Ok(product)
}

pub fn main(filename: &str) {
    println!(
        "Day 1 part 1: {}",
        top_product(filename).expect("File read error")
    );
    println!(
        "Day 1 part 2: {}",
        rare_product(filename).expect("File read error")
    );
}

#[cfg(test)]
mod tests {
    use crate::day01::*;

    #[test]
    fn common_keys_test() {
        let result = top_product("./data/test01.txt").expect("process failed");
        assert_eq!(result, 186276);
    }

    #[test]
    fn rare_keys_test() {
        let result = rare_product("./data/test01.txt").expect("process failed");
        assert_eq!(result, 193050);
    }
}
