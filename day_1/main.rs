use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader};
use std::print;

fn reader(path: &str) -> std::io::Result<HashMap<i32, i32>> {
    let file = fs::File::open(path)?;
    let reader = BufReader::new(file);

    let mut output = HashMap::new();
    for line in reader.lines() {
        let num: i32 = line.unwrap().parse().unwrap();
        *output.entry(num).or_insert(0) += 1;
    }

    Ok(output)
}
fn top_three(hash: &HashMap<i32, i32>) -> Vec<i32> {
    let mut heap = BinaryHeap::new();
    for (&element, &freq) in hash {
        heap.push(Reverse((freq, element)));

        if heap.len() > 3 {
            heap.pop();
        }
    }
    let mut result = Vec::new();
    while let Some(Reverse((_, element))) = heap.pop() {
        result.push(element);
    }
    result
}

fn less_three(hash: &HashMap<i32, i32>) -> Vec<i32> {
    let mut heap = BinaryHeap::new();
    for (&element, &freq) in hash {
        heap.push((freq, element));

        if heap.len() > 3 {
            heap.pop();
        }
    }
    let mut result = Vec::new();
    while let Some((_, element)) = heap.pop() {
        result.push(element);
    }
    result
}

fn main() -> Result<(), std::io::Error> {
    let hash1 = reader("day_1/default_input.txt")?;
    let hash2 = reader("day_1/my_input.txt")?;

    // part1
    {
        let vec1 = top_three(&hash1);
        let res1 = vec1[0] * vec1[1] * vec1[2];

        let vec2 = top_three(&hash2);
        let res2 = vec2[0] * vec2[1] * vec2[2];

        println!("top_three:");
        println!("{}", res1);
        println!("{}", res2);
    }

    // part2
    {
        let vec1 = less_three(&hash1);
        let res1 = vec1[0] * vec1[1] * vec1[2];

        let vec2 = less_three(&hash2);
        let res2 = vec2[0] * vec2[1] * vec2[2];

        println!("less_three:");
        println!("{}", res1);
        println!("{}", res2);
    }

    Ok(())
}
