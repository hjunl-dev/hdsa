//! BOJ 15552 빠른 A+B — https://www.acmicpc.net/problem/15552

use std::io::{self, BufWriter, Write};

fn solve<W: Write>(input: &str, output: &mut W) -> io::Result<()> {
    let mut tokens = input.split_ascii_whitespace();
    let t: usize = tokens.next().unwrap().parse().unwrap();

    for _ in 0..t {
        let a = tokens.next().unwrap().parse::<i64>().unwrap();
        let b = tokens.next().unwrap().parse::<i64>().unwrap();
        writeln!(output, "{}", a + b).unwrap();
    }

    Ok(())
}

pub fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut output = BufWriter::with_capacity(1 << 16, io::stdout().lock());
    solve(&input, &mut output)?;
    output.flush()
}