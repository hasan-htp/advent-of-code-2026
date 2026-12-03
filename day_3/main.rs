use std::collections::HashSet;
use std::fs::File;
use std::hash::Hash;
use std::io::{BufRead, BufReader};
use std::println;

#[derive(PartialEq, Eq, Hash)]
struct Point {
    x: u32,
    y: u32,
}

fn reader(path: &str) -> Result<(Vec<Point>, HashSet<Point>), std::io::Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut vec = Vec::new();
    let mut set = HashSet::new();

    let mut i: u32 = 0;
    let mut j: u32 = 0;

    for line in reader.lines() {
        for c in line.unwrap().chars() {
            if c == '#' {
                vec.push(Point { x: i, y: j });
                set.insert(Point { x: i, y: j });
            }
            j += 1;
        }
        j = 0;
        i += 1;
    }

    Ok((vec, set))
}

fn solution_1(vec: Vec<Point>, set: HashSet<Point>) -> u32 {
    let mut ret: u32 = 0;
    let mut left: usize = 0;
    let mut right: usize = 1;

    while left < vec.len() {
        // no new # in same line
        if right >= vec.len() || vec[left].x != vec[right].x {
            left += 1; // better to jump to first point with y+1. but this is easier
            right = left + 1;
            continue;
        }
        // here they are equal, let's look fot the bottom left and bottom right points.
        let d = vec[right].y - vec[left].y; // side length
        let bottom_left = Point {
            x: vec[left].x + d,
            y: vec[left].y,
        };
        let bottom_right = Point {
            x: vec[left].x + d,
            y: vec[right].y,
        };
        if set.contains(&bottom_left) && set.contains(&bottom_right) {
            ret += 1;
        }
        right += 1;
    }

    ret
}
fn main() -> Result<(), std::io::Error> {
    for i in 1..=8 {
        let filename = format!("day_3/default{}.txt", i);

        let (vec, set) = reader(&filename).unwrap();
        let sol1 = solution_1(vec, set);

        println!("{}", sol1);
    }
    {
        let (vec, set) = reader("day_3/my_input.txt").unwrap();
        let sol1 = solution_1(vec, set);
        println!("{}", sol1);
    }
    Ok(())
}
