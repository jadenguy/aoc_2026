use std::{collections::HashSet, io};

use regex::Regex;

use crate::common;

pub fn main(filename: &str) {
    println!("Day 5 part 1: {}", p1(filename).expect("File read error"));
    println!("Day 5 part 2: {}", p2(filename).expect("File read error"));
}
pub fn p1(filename: &str) -> io::Result<usize> {
    Ok(get_data(filename)
        .map(|a| find_possible_numbers_in_three_presses(&a))
        .sum())
}

pub fn p2(filename: &str) -> io::Result<usize> {
    Ok(get_data(filename)
        .map(|a| find_possible_numbers_under_four_digits(&a))
        .sum())
}
fn get_data(
    filename: &str,
) -> std::iter::Map<
    std::iter::Take<io::Lines<io::BufReader<std::fs::File>>>,
    impl FnMut(Result<String, io::Error>) -> String,
> {
    common::read_lines(filename)
        .expect("test data missing")
        .take(1)
        .map(|line| line.unwrap().trim().to_string())
}

fn find_possible_numbers_under_four_digits(button_definitions: &str) -> usize {
    let buttons: Vec<ButtonDefs> = parse_button_set(button_definitions);
    let mut found_values: HashSet<usize> = HashSet::new();
    let mut values_to_check: Vec<usize> = vec![];
    values_to_check.push(0);
    while let Some(v) = values_to_check.pop() {
        for button in &buttons {
            let result = apply(button, v);
            if !found_values.contains(&result) && result < 10_000 {
                values_to_check.push(result);
                found_values.insert(result);
            }
        }
    }
    found_values.iter().sum()
}
// Represents button actions for the calculator.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
pub enum ButtonDefs {
    Append(usize),
    Replace(usize, usize),
    Multiply(usize),
    Divide(usize),
    Backspace,
    Oct,
}

fn find_possible_numbers_in_three_presses(button_definitions: &str) -> usize {
    let buttons: Vec<ButtonDefs> = parse_button_set(button_definitions);
    let mut found_values: HashSet<usize> = HashSet::new();
    let mut values_to_check: HashSet<usize> = HashSet::new();
    values_to_check.insert(0);
    for _i in 1..=3 {
        let mut values_to_check_next_round: HashSet<usize> = HashSet::new();
        for v in &values_to_check {
            for button in &buttons {
                let result = apply(button, *v);
                if !found_values.contains(&result) {
                    values_to_check_next_round.insert(result);
                }
                found_values.insert(result);
            }
        }
        values_to_check = values_to_check_next_round;
    }
    found_values.iter().sum()
}

fn parse_button_set(button_definitions: &str) -> Vec<ButtonDefs> {
    button_definitions
        .split(" ")
        .map(|b| parse_button(b))
        .collect()
}

fn parse_button(button_string: &str) -> ButtonDefs {
    if "[oct]" == button_string {
        return ButtonDefs::Oct;
    } else if "[bksp]" == button_string {
        return ButtonDefs::Backspace;
    } else {
        let re = Regex::new(r"(\[[^\d]*)(\d*)[^\d]*(\d*)(\])").unwrap();
        if let Some(caps) = re.captures(button_string) {
            let x = caps[2].parse::<usize>().unwrap();

            if let Ok(y) = caps[3].parse::<usize>() {
                let ret = ButtonDefs::Replace(x, y);
                return ret;
            }
            let ret = match &caps[1] {
                "[" => ButtonDefs::Append(x),
                "[*" => ButtonDefs::Multiply(x),
                "[/" => ButtonDefs::Divide(x),
                _ => todo!("find missing definitions for {}", button_string),
            };
            return ret;
        }
        todo!("find missing definitions for {}", button_string)
    }
}
fn apply(button: &ButtonDefs, value: usize) -> usize {
    match button {
        ButtonDefs::Append(n) => value * 10 + n,
        ButtonDefs::Multiply(n) => value * n,
        ButtonDefs::Divide(n) => value / n,
        ButtonDefs::Replace(n, m) => value
            .to_string()
            .replace(&n.to_string(), &m.to_string())
            .parse::<usize>()
            .unwrap(),
        ButtonDefs::Oct => format!("{:o}", value).parse::<usize>().unwrap(),
        ButtonDefs::Backspace => value / 10,
    }
}
#[cfg(test)]
mod tests_p1 {
    use super::*;
    #[test]
    fn test_buttons() {
        // button definitions:
        // [A]: When pressed, appends A to the displayed value. (If the displayed value was 0, it is replaced with A instead.) So, if the screen currently shows 0, pushing [3] once would change the value to 3, and pushing it a second time would change the value to 33.
        // [*A]: When pressed, multiplies the displayed value by A. If the screen currently shows 0, pushing [*11] once would leave the value as 0; if the screen currently shows 123, pushing [*11] would change the value to 1353.
        // [/A]: When pressed, divides the displayed value by A, rounded down. If the screen currently shows 118, pushing [/7] would change the value to 16; pushing [/7] again would change the value to 2.
        // [A->B]: When pressed, replaces all instances of A in the displayed value with B. If the screen currently shows 101, pushing [1->8] would change the value to 808. If the screen currently shows 0, pushing [0->8] would change the value to 8.
        // [oct]: When pressed, replaces the displayed value with the digits of its octal representation. If the screen currently shows 123, pushing [oct] would change the value to 173; pushing [oct] a second time would change the value to 255.
        // [bksp]: When pressed, removes the rightmost digit of the displayed value. (If the displayed value only had one digit, the value becomes 0 instead.) If the screen currently shows 26, pushing [bksp] would change the value to 2; pushing [bksp] a second time would change the value to 0, and pushing [bksp] again would leave the value as 0.

        // let buttons = vec![
        //     ButtonDefs::Append(9),
        //     ButtonDefs::Multiply(9),
        //     ButtonDefs::Divide(2),
        //     ButtonDefs::Replace(1, 9),
        //     ButtonDefs::Oct,
        //     ButtonDefs::Backspace,
        // ];

        assert_eq!(apply(&ButtonDefs::Append(9), 0), 9);
        assert_eq!(apply(&ButtonDefs::Append(9), 9), 99);
        assert_eq!(apply(&ButtonDefs::Append(9), 8), 89);

        assert_eq!(apply(&ButtonDefs::Multiply(9), 0), 0);
        assert_eq!(apply(&ButtonDefs::Multiply(9), 1), 9);
        assert_eq!(apply(&ButtonDefs::Multiply(9), 9), 81);

        assert_eq!(apply(&ButtonDefs::Divide(2), 3), 1);
        assert_eq!(apply(&ButtonDefs::Divide(2), 3), 1);

        assert_eq!(apply(&ButtonDefs::Replace(2, 3), 2), 3);

        assert_eq!(apply(&ButtonDefs::Oct, 0), 0);
        assert_eq!(apply(&ButtonDefs::Oct, 123), 173);
        assert_eq!(apply(&ButtonDefs::Oct, 173), 255);

        assert_eq!(apply(&ButtonDefs::Backspace, 89), 8);
        assert_eq!(apply(&ButtonDefs::Backspace, 8), 0);
        assert_eq!(apply(&ButtonDefs::Backspace, 0), 0);
    }
    #[test]
    fn test_parse() {
        const PATTERN: &str = "[10]";

        assert_eq!(parse_button(PATTERN), ButtonDefs::Append(10));
    }
    #[test]
    fn test_parse_set() {
        const PATTERN: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let buttons: Vec<ButtonDefs> = parse_button_set(PATTERN);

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
        assert_eq!(find_possible_numbers_in_three_presses(PATTERN), 4268);
    }
    #[test]
    fn process_program_example_two() {
        const PATTERN: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(find_possible_numbers_under_four_digits(PATTERN), 35332647);
    }
}
