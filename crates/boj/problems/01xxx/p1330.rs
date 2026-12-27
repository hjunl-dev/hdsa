//! BOJ 1330 두 수 비교하기 — https://www.acmicpc.net/problem/1330

use std::io::{self, BufWriter, Write};

fn solve<W: Write>(input: &str, output: &mut W) -> io::Result<()> {
    let mut tokens = input.split_ascii_whitespace();
    let mut arr = [0i32; 2];
    for (_, x) in arr.iter_mut().enumerate() {
        *x = tokens.next().unwrap().parse::<i32>().unwrap();
    }
    if arr[0] < arr[1] {
        writeln!(output, "<")
    } else if arr[0] == arr[1] {
        writeln!(output, "==")
    } else {
        writeln!(output, ">")
    }
}

pub fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut output = BufWriter::with_capacity(1 << 16, io::stdout().lock());
    solve(&input, &mut output)?;
    output.flush()
}