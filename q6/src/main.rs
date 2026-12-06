use std::collections::{HashMap, VecDeque};

fn main() {
    let contents = include_str!("input");
    let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut degrees: HashMap<&str, i32> = HashMap::new();
    for line in contents.lines() {
        let paths: Vec<_> = line.split("-").collect();
        let src = paths[0];
        let dests: Vec<_> = paths[1].split(",").collect();
        for dest in dests.iter() {
            graph.entry(dest).or_insert(Vec::new()).push(src);
            graph.entry(src).or_insert(Vec::new()).push(dest);
            *degrees.entry(src).or_insert(0) += 1;
            *degrees.entry(dest).or_insert(0) += 1;
        }
    }

    let mut queue = VecDeque::new();
    for (&k, &v) in &degrees {
        if v == 2 {
            queue.push_back(k);
        }
    }

    let mut last = "";
    while let Some(src) = queue.pop_front() {
        last = src;
        for dest in graph[src].iter() {
            *degrees.entry(dest).or_insert(0) -= 1;
            if *degrees.get(dest).unwrap() == 2 {
                queue.push_back(dest);
            }
        }
    }

    println!("part1: {}", last);
}
