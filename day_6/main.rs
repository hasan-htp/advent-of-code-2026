use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

type Graph = HashMap<u32, Vec<u32>>;

fn push_edge(graph: &mut Graph, a: u32, b: u32) {
    let list = graph.entry(a).or_insert_with(Vec::new);
    if !list.contains(&b) {
        list.push(b);
    }
}

fn reader(path: &str) -> Result<Graph, std::io::Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut graph: Graph = HashMap::new();

    for line in reader.lines() {
        let line = line.unwrap();
        let (id, rest) = line.split_once('-').unwrap();
        let id: u32 = id.trim().parse().unwrap();

        for other in rest.split(',') {
            let other: u32 = other.trim().parse().unwrap();
            push_edge(&mut graph, id, other);
            push_edge(&mut graph, other, id);
        }
    }

    Ok(graph)
}

fn solution_1(graph: &mut Graph) -> u32 {
    while graph.len() > 1 {
        let mut remove: Vec<u32> = Vec::new();

        for (key, val) in graph.iter() {
            if val.len() < 4 {
                remove.push(*key);
            }
        }

        for l in &remove {
            graph.remove(l);
        }

        for val in graph.values_mut() {
            val.retain(|n| !remove.contains(n));
        }
    }
    *graph.keys().next().unwrap()
}

fn main() -> Result<(), std::io::Error> {
    {
        let mut graph = reader("day_6/default.txt")?;
        println!("{}", solution_1(&mut graph));
    }

    {
        let mut graph = reader("day_6/my.txt")?;
        println!("{}", solution_1(&mut graph));
    }

    Ok(())
}
