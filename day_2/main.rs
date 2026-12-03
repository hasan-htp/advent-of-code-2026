use lazy_static::lazy_static;
use std::collections::HashMap;

use std::fs::File;
use std::io::{BufRead, BufReader};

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

fn solution_1(input: &str) -> u32 {
    let mut first = 'r';
    let mut out = 0;
    for c in input.chars() {
        out += calcluate_distance(first, c);
        first = c;
    }
    out as u32
}

fn solution_2(input: &str) -> u32 {
    // all will be arrranged to have first r's then v's b's g's y's then o's
    // this is easy actually, we need to have a hashmap and do simple calculation, no need to sort

    let mut map: HashMap<char, i32> = HashMap::new();
    for c in input.chars() {
        *map.entry(c).or_insert(-1) += 1;
    }
    let mut ret = 6 * (map.get(&'r').unwrap_or(&0))
        + 6 * (map.get(&'o').unwrap_or(&0))
        + 6 * (map.get(&'y').unwrap_or(&0))
        + 6 * (map.get(&'g').unwrap_or(&0))
        + 6 * (map.get(&'b').unwrap_or(&0))
        + 6 * (map.get(&'v').unwrap_or(&0));

    // but then we need to add the distances when we do a transition from a letter to another, if that letter exist..

    let rvbgyp: String = ['r', 'v', 'b', 'g', 'y', 'o']
        .into_iter()
        .filter(|c| map.contains_key(c))
        .collect();

    ret += solution_1(&rvbgyp) as i32;
    ret as u32
}

fn main() -> Result<(), std::io::Error> {
    let input1 = reader("day_2/default_input.txt").unwrap();
    let sel1 = solution_1(&input1);
    println!("{}", sel1);
    let input2 = reader("day_2/my_input.txt").unwrap();
    let sel2 = solution_1(&input2);
    println!("{}", sel2);

    // part2
    {
        let sel2_2 = solution_2("rybryb");
        println!("{}", sel2_2);
    }
    {
        let sel2_2 = solution_2("vrvbvg");
        println!("{}", sel2_2);
    }
    {
        let sel2_2 = solution_2("groovyyoyo");
        println!("{}", sel2_2);
    }
    {
        let sel2_2 = solution_2("roygbvroygbvroygbv");
        println!("{}", sel2_2);
    }
    {
        let sel2_2 = solution_2(&input2);
        println!("{}", sel2_2);
    }
    Ok(())
}
