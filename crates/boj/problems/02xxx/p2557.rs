//! BOJ 1001 A-B — https://www.acmicpc.net/problem/1001

use std::io::{self, BufWriter, Write};

fn solve<W: Write>(output: &mut W) -> io::Result<()> {
    writeln!(output, "Hello World!")?;
    Ok(())
}

pub fn main() -> io::Result<()> {
    let mut output = BufWriter::with_capacity(1 << 16, io::stdout().lock());
    solve(&mut output)?;
    output.flush()
}
