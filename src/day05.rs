use std::io;

use regex::Regex;

use crate::common;

pub fn main(filename: &str) {
    println!("Day 5 part 1: {}", p1(filename).expect("File read error"));
    // println!("Day 5 part 2: {}", p2(filename).expect("File read error"));
}
pub fn p1(filename: &str) -> io::Result<usize> {
    let sum: usize = common::read_lines(filename)
        .expect("test data missing")
        .take(1)
        .map(|line| line.unwrap().trim().to_string())
        .map(|a| find_possible_numbers(&a))
        .sum();
    Ok(sum)
}
// Represents button actions for the calculator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ButtonDefs {
    Append(usize),
    Replace(usize, usize),
    Multiply(usize),
    Divide(usize),
    Backspace,
    Oct,
}

fn find_possible_numbers(button_definitions: &str) -> usize {
    let buttons: Vec<ButtonDefs> = button_definitions.split(" ").map(|b| parse(b)).collect();

    0
}

fn parse(button_string: &str) -> ButtonDefs {
    // print!("{} ", button_string);

    if "[oct]" == button_string {
        return ButtonDefs::Oct;
    } else if "[bksp]" == button_string {
        return ButtonDefs::Backspace;
    } else {
        let re = Regex::new(r"(\[[^\d]*)(\d*)[^\d]*(\d*)(\])").unwrap();
        if let Some(caps) = re.captures(button_string) {
            // println!("{:?}", caps);
            let x = caps[2].parse::<usize>().unwrap();

            if let Ok(y) = caps[3].parse::<usize>() {
                let ret = ButtonDefs::Replace(x, y);
                // println!("{:?}", ret);
                return ret;
            }
            let ret = match &caps[1] {
                "[" => ButtonDefs::Append(x),
                "[*" => ButtonDefs::Multiply(x),
                "[/" => ButtonDefs::Divide(x),
                _ => todo!("find missing definitions for {}", button_string),
            };
            // println!("{:?}", ret);
            return ret;
        }
        todo!("find missing definitions for {}", button_string)
    }
}

#[cfg(test)]
mod tests_p1 {
    use super::*;

    #[test]
    fn test_parse() {
        const PATTERN: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let buttons: Vec<ButtonDefs> = PATTERN.split(" ").map(|b| parse(b)).collect();

        assert_eq!(
            buttons,
            vec![
                ButtonDefs::Append(9),
                ButtonDefs::Multiply(9),
                ButtonDefs::Divide(2),
                ButtonDefs::Replace(1, 9),
                ButtonDefs::Oct,
                ButtonDefs::Backspace
            ]
        );
    }
    #[test]
    fn process_program_example_one() {
        const PATTERN: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(find_possible_numbers(PATTERN), 4268);
    }
}
