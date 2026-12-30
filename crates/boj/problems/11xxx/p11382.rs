//! BOJ 11382 꼬마 정민 — https://www.acmicpc.net/problem/11382

use std::io::{self, BufWriter, Write};

fn solve<W: Write>(input: &str, output: &mut W) -> io::Result<()> {
    let mut tokens = input.split_ascii_whitespace();
    let mut arr = [0i64; 3];
    for (_, x) in arr.iter_mut().enumerate() {
        *x = tokens.next().unwrap().parse::<i64>().unwrap();
    }

    

    writeln!(output, "{}\n", arr[0] + arr[1] + arr[2])
}

pub fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut output = BufWriter::with_capacity(1 << 16, io::stdout().lock());
    solve(&input, &mut output)?;
    output.flush()
}