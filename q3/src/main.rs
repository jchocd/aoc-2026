use std::io::{self};

fn main() -> io::Result<()> {
    let contents = include_str!("input");
    let grid: Vec<Vec<char>> = contents.lines().map(|line| line.chars().collect()).collect();
    let rows = grid.len();
    let cols = grid.first().map_or(0, Vec::len);
    let n = rows.min(cols);

    let mut res = 0;
    for size in 1..n {
        for row in 0..n {
            for col in 0..n {
                let mut targets = [(row, col), (row+size, col), (row, col+size), (row+size, col+size)];
                targets.sort();
                if targets.iter().any(|(row, col)| *row >= n || *col >= n) {
                    continue;
                }
                if targets.iter().all(|(row, col)| grid[*row][*col] == '#') {
                    res += 1;
                }
            }
        }
    }
    println!("part1: {}", res);

    let mut res = 0;
    for size in 1..n {
        for row in 0..n {
            for col in 0..n {
                for rot in 0..size {
                    let mut targets = [
                        (row, col+rot),
                        (row+size-rot, col),
                        (row+rot, col+size),
                        (row+size, col+size-rot)
                    ];
                    targets.sort();
                    if targets.iter().any(|(row, col)| *row >= n || *col >= n) {
                        continue;
                    }
                    if targets.iter().all(|(row, col)| grid[*row][*col] == '#') {
                        res += 1;
                    }
                }
            }
        }
    }
    println!("part2: {}", res);

    Ok(())
}
