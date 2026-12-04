use std::fs::File;
use std::io::{self, Read};
use std::collections::HashMap;

const ORDER: &str = "roygbv";

fn main() -> io::Result<()> {
    let mut file = File::open("input")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let mut res = 0;
    let mut curr = 0;

    for c in contents.chars() {
        if let Some(next) = ORDER.find(c) {
            res += distance(curr, next);
            curr = next;
        }
    }

    println!("part1: {}", res);

    let mut counts: HashMap<char, usize> = HashMap::new();
    let mut total = 0;
    for c in contents.chars() {
        if c == '\n' { continue };
        let count = counts.entry(c).or_insert(0);
        *count += 1;
        total += 1;
    }

    let mut res = 0;
    let mut curr = 0;
    let mut done = 0;

    while done < total {
        for i in (1..=ORDER.len()).rev() {
            let mut fallback = 0;
            let next = (curr+i)%ORDER.len();
            let target = ORDER.chars().nth(next).unwrap();
            let count = counts.get_mut(&target).unwrap_or(&mut fallback);
            if *count > 0 {
                *count -= 1;
                res += distance(curr, next);
                curr = next;
                done += 1;
                break;
            }
        }
    }

    println!("part2: {}", res);

    Ok(())
}

fn distance(curr: usize, next: usize) -> usize {
    if curr < next {
        next - curr
    } else if curr > next {
        ORDER.len() - curr + next
    } else {
        ORDER.len()
    }
}
