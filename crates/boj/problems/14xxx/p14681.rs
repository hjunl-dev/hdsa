//! BOJ 14681 사분면 고르기 — https://www.acmicpc.net/problem/14681

use std::{
    cmp::Ordering::{Greater, Less},
    io::{self, BufWriter, Write},
};

fn solve<W: Write>(input: &str, output: &mut W) -> io::Result<()> {
    let mut lines = input.lines();
    let x = lines.next().unwrap().parse::<i16>().unwrap();
    let y = lines.next().unwrap().parse::<i16>().unwrap();

    let quadrant = match (x.cmp(&0), y.cmp(&0)) {
        (Greater, Greater) => Some(1),
        (Less, Greater) => Some(2),
        (Less, Less) => Some(3),
        (Greater, Less) => Some(4),
        _ => None,
    };
    writeln!(output, "{}\n", quadrant.unwrap())
}

pub fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut output = BufWriter::with_capacity(1 << 16, io::stdout().lock());
    solve(&input, &mut output)?;
    output.flush()
}