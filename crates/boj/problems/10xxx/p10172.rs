//! BOJ 10172 개 — https://www.acmicpc.net/problem/10172

use std::io::{self};

pub fn main() -> io::Result<()> {
    let a0 = "|\\_/|";
    let a1 = "|q p|   /}";
    let a2 = "( 0 )\"\"\"\\";
    let a3 = "|\"^\"`    |";
    let a4 = "||_/=\\\\__|";
    println!("{}\n{}\n{}\n{}\n{}", a0, a1, a2, a3, a4);
    Ok(())
}