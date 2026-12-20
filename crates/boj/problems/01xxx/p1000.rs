//! BOJ 1000 A+B — https://www.acmicpc.net/problem/1000

use std::io::{self, BufWriter, Write};

fn solve<W: Write>(input: &str, output: &mut W) -> io::Result<()> {
    let mut tokens = input.split_ascii_whitespace();
    let a = tokens.next().unwrap().parse::<i64>().unwrap();
    let b = tokens.next().unwrap().parse::<i64>().unwrap();
    writeln!(output, "{}\n", a + b)?;
    Ok(())
}

pub fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut output = BufWriter::with_capacity(1 << 16, io::stdout().lock());
    solve(&input, &mut output)?;
    output.flush()
}
