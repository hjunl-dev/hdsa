//! BOJ 10430 나머지 — https://www.acmicpc.net/problem/10430

use std::io::{self, BufWriter, Write};

fn solve<W: Write>(input: &str, output: &mut W) -> io::Result<()> {
    let mut tokens = input.split_ascii_whitespace();
    let mut arr = [0i32; 3];
    for (_, x) in arr.iter_mut().enumerate() {
        *x = tokens.next().unwrap().parse::<i32>().unwrap();
    }

    let a1 = (arr[0] + arr[1]) % arr[2];
    let a2 = ((arr[0] % arr[2]) + (arr[1] % arr[2])) % arr[2];
    let a3 = (arr[0] * arr[1]) % arr[2];
    let a4 = ((arr[0] % arr[2]) * (arr[1] % arr[2])) % arr[2];
    writeln!(output, "{}\n{}\n{}\n{}\n", a1, a2, a3, a4)
}

pub fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut output = BufWriter::with_capacity(1 << 16, io::stdout().lock());
    solve(&input, &mut output)?;
    output.flush()
}