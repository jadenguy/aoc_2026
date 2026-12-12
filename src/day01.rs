use crate::common;

pub fn main() {
    // Read each line from data/test01.txt and print it
    let lines = common::read_lines_vec("./data/test01.txt").expect("Failed to read test file");
    for line in lines {
        println!("{}", line);
    }
}
