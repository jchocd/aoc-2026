use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read};

fn main() -> io::Result<()> {
    let mut file = File::open("input")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let mut nums = vec![];
    for line in contents.lines() {
        let num = line.parse::<u32>().unwrap();
        nums.push(num);
    }

    let mut counts: HashMap<u32, u32> = HashMap::new();
    for num in nums {
        let count = counts.entry(num).or_insert(0);
        *count += 1;
    }

    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by_key(|&(_, v)| v);

    let mut res = 1;
    for (k, _) in sorted.iter().rev().take(3) {
        res *= *k;
    }

    println!("part1: {}", res);

    let mut res = 1;
    for (k, _) in sorted.iter().take(3) {
        res *= *k;
    }

    println!("part2: {}", res);

    Ok(())
}
