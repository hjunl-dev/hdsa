//! BOJ 1000 A+B — https://www.acmicpc.net/problem/1000

use std::io::{self, Write};

fn solve(input: &str) -> String {
    let mut tokens = input.split_ascii_whitespace();

    let a: i64 = tokens.next().unwrap().parse().unwrap();
    let b: i64 = tokens.next().unwrap().parse().unwrap();

    format!("{}\n", a + b)
}

fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let output = solve(&input);
    io::stdout().write_all(output.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn sample1() {
        assert_eq!(solve("1 2\n"), "3\n");
    }

    #[test]
    fn ignores_whitespace_layout() {
        assert_eq!(solve("  1\n\n 2  "), "3\n");
    }

    #[test]
    fn accepts_crlf() {
        assert_eq!(solve("1 2\r\n"), "3\n");
    }
}
