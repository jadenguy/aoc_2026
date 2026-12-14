use std::{collections::HashSet, io};

use crate::common;

pub fn main(filename: &str) {
    println!("Day 3 part 1: {}", p1(filename).expect("File read error"));
    println!("Day 3 part 2: {}", p2(filename).expect("File read error"));
}

pub fn p1(filename: &str) -> io::Result<usize> {
    let data: Vec<String> = common::read_lines(filename)
        .expect("test data missing")
        .map(|line| line.unwrap().trim().to_string())
        .collect();
    let parse = parse(data);
    let result = find_orthogonal_squares(parse);
    Ok(result)
}
pub fn p2(filename: &str) -> io::Result<usize> {
    let data: Vec<String> = common::read_lines(filename)
        .expect("test data missing")
        .map(|line| line.unwrap().trim().to_string())
        .collect();
    let parse = parse(data);
    let result = find_all_squares(parse);
    Ok(result)
}

fn find_all_squares(parse_results: ParseResults) -> usize {
    let mut result = 0;
    let positions = parse_results.positions;
    let mut candidates: HashSet<Position> = HashSet::new();
    for top_left in &positions {
        let top_rights: Vec<Position> = positions
            .iter()
            .filter(|tr| tr.row >= top_left.row && tr.column > top_left.column)
            .map(|&p| p.clone())
            .collect();
        for top_right in top_rights {
            let row_offset = top_right.row - top_left.row;
            let column_offset = top_right.column - top_left.column;
            candidates.clear();
            let top_right = Position {
                row: top_left.row + row_offset,
                column: top_left.column + column_offset,
            };
            candidates.insert(top_right);

            let bottom_left = Position {
                row: top_left.row + column_offset,
                column: top_left.column - row_offset,
            };
            candidates.insert(bottom_left);
            let bottom_right = Position {
                row: top_left.row + column_offset + row_offset,
                column: top_left.column - row_offset + column_offset,
            };
            candidates.insert(bottom_right);
            if positions.is_superset(&candidates) {
                result += 1;
            }
        }
    }
    result
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Position {
    row: i64,
    column: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParseResults {
    positions: HashSet<Position>,
    side_length: i64,
}
fn find_orthogonal_squares(parse_results: ParseResults) -> usize {
    let mut result = 0;
    let positions = parse_results.positions;
    let mut candidates: HashSet<Position> = HashSet::new();
    for top_left in &positions {
        let top_rights: Vec<Position> = positions
            .iter()
            .filter(|tr| tr.row == top_left.row && tr.column > top_left.column)
            .map(|&p| p.clone())
            .collect();
        for top_right in top_rights {
            candidates.clear();
            let offset = top_right.column - top_left.column;
            // top_right
            candidates.insert(top_right);

            // bottom_left
            candidates.insert(Position {
                row: top_left.row + offset,
                column: top_left.column,
            });

            // bottom_right
            candidates.insert(Position {
                row: top_right.row + offset,
                column: top_right.column,
            });

            if positions.is_superset(&candidates) {
                result += 1;
            }
        }
    }
    result
}

fn parse(data: Vec<String>) -> ParseResults {
    let mut positions: HashSet<Position> = HashSet::new();
    let mut side_length: i64 = 0;
    let mut row = 0;
    let mut column = 0;
    for line in data.iter() {
        let line = line.trim();
        if side_length == 0 {
            side_length = line.len() as i64;
        }
        for char in line.chars() {
            let cell = Position { row, column };
            if char == '#' {
                positions.insert(cell);
            }
            column += 1;
        }

        row += 1;
        column = 0;
    }
    ParseResults {
        positions,
        side_length,
    }
}

#[cfg(test)]
mod tests_p1 {
    use super::*;

    #[test]
    fn process_program_example_one() {
        const PATTERN: &str = r#"
            #...#
            .....
            .....
            .....
            #...#
            "#;
        assert_eq!(process(PATTERN), 1);
    }
    #[test]
    fn process_program_example_two() {
        const PATTERN: &str = r#"
            .#..#
            .....
            .....
            .#..#
            .....
            "#;
        assert_eq!(process(PATTERN), 1);
    }
    #[test]
    fn process_program_example_three() {
        const PATTERN: &'static str = r#"
            #####
            #####
            #####
            #####
            #####
            "#;
        assert_eq!(process(PATTERN), 30);
    }
    fn process(pattern: &str) -> usize {
        let data: Vec<String> = pattern
            .split("\n")
            .skip(1)
            .map(|x| x.trim().to_string())
            .collect();
        find_orthogonal_squares(parse(data))
    }
}
#[cfg(test)]
mod tests_p2 {
    use super::*;

    #[test]
    fn process_program_example_one() {
        let var_name = r#"
            #...#
            .....
            .....
            .....
            #...#
            "#;
        assert_eq!(process(var_name), 1);
    }
    #[test]
    fn process_program_example_two() {
        let var_name = r#"
            .#...
            ....#
            .....
            #....
            ...#.
            "#;
        assert_eq!(process(var_name), 1);
    }
    fn process(pattern: &str) -> usize {
        let data: Vec<String> = pattern
            .split("\n")
            .skip(1)
            .map(|x| x.trim().to_string())
            .collect();
        find_all_squares(parse(data))
    }
}
