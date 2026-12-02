use lazy_static::lazy_static;
use std::collections::HashMap;

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::println;

fn reader(path: &str) -> Result<String, std::io::Error> {
    let file = File::open(path)?;
    let mut buf_reader = BufReader::new(file);

    let mut output = String::new();
    buf_reader.read_line(&mut output)?;

    Ok(output)
}

// roygbv
lazy_static! {
    static ref MAP: HashMap<char, i32> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
}
fn calcluate_distance(first: char, second: char) -> i32 {
    if first == second {
        return 6;
    }
    let mut ret = MAP[&second] - MAP[&first];
    if ret < 0 {
        ret = 6 + ret;
    }
    ret
}

fn solution(input: &str) -> u32 {
    let mut first = 'r';
    let mut out = 0;
    for c in input.chars() {
        out += calcluate_distance(first, c);
        first = c;
    }
    out as u32
}
fn main() -> Result<(), std::io::Error> {
    let input1 = reader("day_2/default_input.txt").unwrap();
    let sel1 = solution(&input1);
    println!("{}", sel1);
    let input2 = reader("day_2/my_input.txt").unwrap();
    let sel2 = solution(&input2);
    println!("{}", sel2);

    Ok(())
}
