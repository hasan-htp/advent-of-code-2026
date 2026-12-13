use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn oct(input: u32) -> u32 {
    if input < 8 {
        return input;
    }
    let mut ret = 0;
    let mut inp: u32 = input;
    let mut digit = 1;
    while inp > 0 {
        ret += (inp % 8) * digit;
        inp = inp / 8;
        digit = digit * 10;
    }
    ret
}
fn bksp(input: u32) -> u32 {
    input / 10
}

fn append(input: u32, a: char) -> u32 {
    (input * 10) + (a as u32 - '0' as u32)
}

fn mult(input: u32, a: char) -> u32 {
    input * (a as u32 - '0' as u32)
}
fn div(input: u32, a: char) -> u32 {
    input / (a as u32 - '0' as u32)
}
fn replace(input: u32, a: char, b: char) -> u32 {
    let mut str = input.to_string();
    str = str.replace(a, &b.to_string());
    str.parse().unwrap()
}

fn reader(path: &str) -> Result<Vec<String>, std::io::Error> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    Ok(line.split_whitespace().map(String::from).collect())
}

fn press(value: u32, button: &str) -> u32 {
    let button = button.trim().trim_start_matches('[').trim_end_matches(']');

    match button {
        "oct" => oct(value),
        "bksp" => bksp(value),
        _ if button.starts_with('*') => mult(value, button.chars().nth(1).unwrap()),
        _ if button.starts_with('/') => div(value, button.chars().nth(1).unwrap()),
        _ if button.contains("->") => {
            let (from, to) = button.split_once("->").unwrap();
            replace(
                value,
                from.chars().next().unwrap(),
                to.chars().next().unwrap(),
            )
        }
        _ => button.chars().fold(value, |v, c| append(v, c)),
    }
}

fn solution_1(vec: &Vec<String>) -> u32 {
    let mut scaned: HashSet<u32> = HashSet::new();
    scaned.insert(0);

    let mut current: HashSet<u32> = HashSet::new();
    current.insert(0);

    for _ in 0..3 {
        let mut next: HashSet<u32> = HashSet::new();
        for &val in &current {
            for btn in vec {
                next.insert(press(val, btn));
            }
        }
        scaned.extend(&next);
        current = next;
    }

    scaned.iter().map(|&v| v).sum()
}

fn solution_2(vec: &Vec<String>) -> u64 {
    let mut scaned: HashSet<u32> = HashSet::new();
    scaned.insert(0);

    let mut to_visit: Vec<u32> = vec![0];

    while let Some(val) = to_visit.pop() {
        for btn in vec {
            let new_val = press(val, btn);

            if new_val > 9999 {
                continue;
            }

            if scaned.insert(new_val) {
                to_visit.push(new_val);
            }
        }
    }

    scaned.iter().map(|&v| v as u64).sum()
}

fn main() -> Result<(), std::io::Error> {
    // println!("{}", oct(8));
    // println!("{}", oct(7));
    // println!("{}", oct(15));
    // println!("{}", oct(123));
    // println!("{}", oct(25));
    // //
    // println!("{}", bksp(8));
    // println!("{}", bksp(253));
    // println!("{}", bksp(212125));
    // //
    // println!("{}", append(8, '1'));
    // println!("{}", append(253, '4'));
    // println!("{}", append(0, '5'));
    // //
    // println!("{}", replace(8798, '8', '0'));
    // println!("{}", replace(8798, '8', '7'));
    // println!("{}", replace(0, '8', '0'));

    {
        let vec = reader("day_5/default.txt")?;
        let solution1 = solution_1(&vec);
        println!("{}", solution1);
        let solution2 = solution_2(&vec);
        println!("{}", solution2);
    }

    {
        let vec = reader("day_5/my.txt")?;
        let solution1 = solution_1(&vec);
        println!("{}", solution1);
        let solution2 = solution_2(&vec);
        println!("{}", solution2);
    }

    Ok(())
}
