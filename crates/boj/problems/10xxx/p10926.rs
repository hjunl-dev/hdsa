//! BOJ 10926 ??! — https://www.acmicpc.net/problem/10926

use std::io::{self, BufWriter, Write};

fn solve<W: Write>(input: &str, output: &mut W) -> io::Result<()> {
    writeln!(output, "{}??!", input.trim())
}

pub fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut output = BufWriter::with_capacity(1 << 16, io::stdout().lock());
    solve(&input, &mut output)?;
    output.flush()
}