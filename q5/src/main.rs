use std::collections::HashSet;
use std::fs::File;
use std::io::Read;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let buttons: Vec<Button> = contents
        .split_whitespace()
        .map(|b| Button::parse(b.trim_matches(['[', ']'])))
        .collect();

    let microwave = Microwave::new(&buttons, Some(3), None);
    let res: usize = microwave.possible_outputs().iter().sum();
    println!("part1: {}", res);

    let microwave = Microwave::new(&buttons, None, Some(9999));
    let res: usize = microwave.possible_outputs().iter().sum();
    println!("part2: {}", res);

    Ok(())
}

struct Microwave<'a> {
    buttons: &'a [Button],
    limit: usize,
    depth: usize,
}

impl Microwave<'_> {
    fn new(buttons: &[Button], depth: Option<usize>, limit: Option<usize>) -> Microwave<'_> {
        Microwave {
            buttons,
            depth: depth.unwrap_or(usize::MAX),
            limit: limit.unwrap_or(usize::MAX)
        }
    }

    fn possible_outputs(&self) -> HashSet<usize> {
        let mut res = HashSet::new();
        let mut seen = HashSet::new();
        self.traverse_helper(0, 0, &mut res, &mut seen);
        if self.depth == usize::MAX {
            seen
        } else {
            res
        }
    }

    fn traverse_helper(&self, curr_output: usize, curr_depth: usize, res: &mut HashSet<usize>, seen: &mut HashSet<usize>) {
        if curr_depth == self.depth {
            res.insert(curr_output);
            return;
        }
        for button in self.buttons {
            let next = button.press(curr_output);
            if next > self.limit {
                continue;
            }
            if self.depth == usize::MAX && !seen.insert(next) {
                continue;
            }
            self.traverse_helper(next, curr_depth+1, res, seen);
        }
    }
}

enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Remove,
}

impl Button {
    fn parse(s: &str) -> Button {
        if let Some(rest) = s.strip_prefix('*') {
            Button::Multiply(rest.parse().unwrap())
        } else if let Some(rest) = s.strip_prefix('/') {
            Button::Divide(rest.parse().unwrap())
        } else if let Some((left, right)) = s.split_once("->") {
            Button::Replace(left.parse().unwrap(), right.parse().unwrap())
        } else if s == "oct" {
            Button::Octal
        } else if s == "bksp" {
            Button::Remove
        } else {
            Button::Append(s.parse().unwrap())
        }
    }

    fn press(&self, curr: usize) -> usize {
        match self {
            Button::Append(num) => curr*10 + num,
            Button::Multiply(num) => curr*num,
            Button::Divide(num) => curr/num,
            Button::Replace(from, to) => {
                let str = curr.to_string();
                str.replace(&from.to_string(), &*to.to_string()).parse::<usize>().unwrap()
            },
            Button::Octal => {
                let oct = format!("{curr:o}");
                oct.parse::<usize>().unwrap()
            },
            Button::Remove => curr / 10,
        }
    }
}