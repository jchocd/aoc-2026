use std::fs::File;
use std::io::{self, Read};
use itertools::Itertools;

fn main() -> io::Result<()> {
    let mut file = File::open("input")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let mut res = 0;

    for line in contents.lines() {
        res += solve_line(line);
    }

    println!("part1: {}", res);

    println!("part2: {}", solve_line(&contents.lines().join("")));

    Ok(())
}

fn solve_line(line: &str) -> usize {
    for l in 1..line.len() {
        if is_match(line.chars().collect(), line[0..l].chars().collect()) {
            return l;
        }
    }
    line.len()
}

fn is_match(line: Vec<char>, mut instruction: Vec<char>) -> bool {
    let len = instruction.len();
    for i in 0..line.len() {
        if line[i] == instruction[i%len] {
            continue
        } else if line[i] == '?' {
            continue
        } else if instruction[i%len] == '?' {
            instruction[i%len] = line[i];
            continue
        }
        return false
    }
    true
}