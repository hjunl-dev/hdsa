//! BOJ 2588 곱셈 — https://www.acmicpc.net/problem/2588

use std::io::{self, BufWriter, Write};

fn solve<W: Write>(input: &str, output: &mut W) -> io::Result<()> {
    let mut lines = input.lines();
    let first: i32 = lines.next().unwrap().parse::<i32>().unwrap();
    let second = lines.next().unwrap().as_bytes();
    let (x, y, z) = (second[0] - b'0', second[1] - b'0', second[2] - b'0');

    let a0 = first * z as i32;
    let a1 = first * y as i32;
    let a2 = first * x as i32;
    let a3 = a2 * 100 + a1 * 10 + a0;

    writeln!(output, "{}\n{}\n{}\n{}\n", a0, a1, a2, a3)
}

pub fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut output = BufWriter::with_capacity(1 << 16, io::stdout().lock());
    solve(&input, &mut output)?;
    output.flush()
}