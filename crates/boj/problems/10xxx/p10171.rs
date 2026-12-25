//! BOJ 10171 고양이 — https://www.acmicpc.net/problem/10171

use std::io::{self};

pub fn main() -> io::Result<()> {
    let a0 = "\\    /\\";
    let a1 = " )  ( ')";
    let a2 = "(  /  )";
    let a3 = " \\(__)|";
    println!("{}\n{}\n{}\n{}", a0, a1, a2, a3);
    Ok(())
}