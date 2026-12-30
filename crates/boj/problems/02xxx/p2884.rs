//! BOJ 2884 알람 시계 — https://www.acmicpc.net/problem/2884

use std::io::{self, BufWriter, Write};

fn solve<W: Write>(input: &str, output: &mut W) -> io::Result<()> {
    let mut input = input.split_ascii_whitespace();
    let h = input.next().unwrap().parse::<i16>().unwrap();
    let m = input.next().unwrap().parse::<i16>().unwrap();
    let mut alarm = h * 60 + m - 45;
    if alarm < 0 {
        alarm += 1440;
    }

    let h = alarm / 60;
    let m = alarm % 60;
    writeln!(output, "{} {}\n", h, m)
}

pub fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut output = BufWriter::with_capacity(1 << 16, io::stdout().lock());
    solve(&input, &mut output)?;
    output.flush()
}