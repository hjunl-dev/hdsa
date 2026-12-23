//! BOJ 18108 1998년생인 내가 태국에서는 2541년생?! — https://www.acmicpc.net/problem/18108

use std::io::{self, BufWriter, Write};

fn solve<W: Write>(input: &str, output: &mut W) -> io::Result<()> {
    let y = input.trim().parse::<i16>().unwrap();
    writeln!(output, "{}\n", y - 543)
}

pub fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut output = BufWriter::with_capacity(1 << 16, io::stdout().lock());
    solve(&input, &mut output)?;
    output.flush()
}