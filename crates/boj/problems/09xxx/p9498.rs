//! BOJ 9498 시험 성적 — https://www.acmicpc.net/problem/9498

use std::io::{self, BufWriter, Write};

fn solve<W: Write>(input: &str, output: &mut W) -> io::Result<()> {
    let score = input.trim().parse::<i8>().unwrap();

    if 90 <= score && score <= 100 {
        writeln!(output, "A")
    } else if 80 <= score && score <= 89 {
        writeln!(output, "B")
    } else if 70 <= score && score <= 79 {
        writeln!(output, "C")
    } else if 60 <= score && score <= 69 {
        writeln!(output, "D")
    } else {
        writeln!(output, "F")
    }
}

pub fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut output = BufWriter::with_capacity(1 << 16, io::stdout().lock());
    solve(&input, &mut output)?;
    output.flush()
}