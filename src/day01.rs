use std::io;

use crate::common;

// Returns a vector of keys sorted by their count. If ascending is true, lowest counts first.
pub fn get_sorted_keys(filename: &str, ascending: bool) -> io::Result<Vec<i64>> {
    let mut counts: std::collections::HashMap<i64, usize> = std::collections::HashMap::new();
    for line_res in common::read_lines(filename)? {
        let line = line_res?;
        if let Ok(num) = line.trim().parse::<i64>() {
            *counts.entry(num).or_insert(0) += 1;
        }
    }
    let mut vec: Vec<(i64, usize)> = counts.into_iter().collect();
    if ascending {
        vec.sort_by_key(|&(_, v)| v);
    } else {
        vec.sort_by_key(|&(_, v)| std::cmp::Reverse(v));
    }
    Ok(vec.iter().map(|&(k, _)| k).collect())
}

pub fn top_product(filename: &str) -> io::Result<i64> {
    let keys = get_sorted_keys(filename, false)?;
    Ok(keys.iter().take(3).cloned().product())
}

pub fn rare_product(filename: &str) -> io::Result<i64> {
    let keys = get_sorted_keys(filename, true)?;
    Ok(keys.iter().take(3).cloned().product())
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
