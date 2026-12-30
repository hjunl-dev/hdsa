//! BOJ 2753 윤년 — https://www.acmicpc.net/problem/2753

use std::io::{self, BufWriter, Write};

fn solve<W: Write>(input: &str, output: &mut W) -> io::Result<()> {
    let year = input.trim().parse::<i16>().unwrap();
    if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) {
        writeln!(output, "1")
    } else {
        writeln!(output, "0")
    }
}

pub fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut output = BufWriter::with_capacity(1 << 16, io::stdout().lock());
    solve(&input, &mut output)?;
    output.flush()
}