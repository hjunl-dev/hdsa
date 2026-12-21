//! BOJ 2557 Hello World — https://www.acmicpc.net/problem/2557

use std::io::{self, BufWriter, Write};

fn solve<W: Write>(output: &mut W) -> io::Result<()> {
    writeln!(output, "Hello World!")
}

pub fn main() -> io::Result<()> {
    let mut output = BufWriter::with_capacity(1 << 16, io::stdout().lock());
    solve(&mut output)?;
    output.flush()
}