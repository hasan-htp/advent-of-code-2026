use std::fs::File;
use std::io::{BufRead, BufReader};
use std::println;

fn reader(path: &str) -> Result<Vec<String>, std::io::Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    reader.lines().collect()
}

fn reader2(path: &str) -> Result<String, std::io::Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut out = String::new();
    for line in reader.lines() {
        out.push_str(&line.unwrap());
    }
    Ok(out)
}

fn all_same_char(s: &str) -> bool {
    s.chars()
        .next()
        .map_or(true, |first| s.chars().all(|c| c == first))
}

fn count_min_instructions(line: &str) -> u32 {
    if all_same_char(&line) {
        return 1;
    }

    let chars: Vec<char> = line.chars().collect();

    // start from 1 instruction until we find a working one.
    for len in 1..=chars.len() {
        let mut pattern = vec!['?'; len];
        let mut ok = true;

        for i in 0..chars.len() {
            let c = chars[i];
            if c == '?' {
                continue;
            }
            let slot = i % len;
            if pattern[slot] == '?' {
                pattern[slot] = c; // first known color 
            } else if pattern[slot] != c {
                ok = false; // break, patter don't match.
                break;
            }
        }

        if ok {
            return len as u32;
        }
    }

    // nothing match, the all chares are the only working instructions
    chars.len() as u32
}

fn solution_1(vec: &Vec<String>) -> u32 {
    let total = vec.iter().map(|line| count_min_instructions(line)).sum();
    total
}

fn main() -> Result<(), std::io::Error> {
    {
        let vec = reader("day_4/default.txt")?;
        let solution1 = solution_1(&vec);
        println!("{}", solution1);
    }

    {
        let vec = reader("day_4/my_input.txt")?;
        let solution1 = solution_1(&vec);
        println!("{}", solution1);
    }

    //part2
    {
        let str = reader2("day_4/default2.txt")?;
        let solution2 = count_min_instructions(&str);
        println!("{}", solution2);
    }

    {
        let str = reader2("day_4/my_input.txt")?;
        let solution2 = count_min_instructions(&str);
        println!("{}", solution2);
    }
    Ok(())
}
