//! BOJ 풀이 실행기.
//!
//! 문제 파일(`problems/NNxxx/pNNNN.rs`)은 `build.rs`가 생성한 코드를 통해 이 크레이트의 모듈이 됨.
//!
//! ```text
//! cargo run -p boj -- 1000 < in.txt      # 문제 실행
//! cargo test -p boj p1000::              # 문제 하나의 테스트
//! ```

use std::io;
use std::process::ExitCode;

type MainFn = fn() -> io::Result<()>;

include!(concat!(env!("OUT_DIR"), "/problems.rs"));

fn main() -> ExitCode {
    let Some(arg) = std::env::args().nth(1) else {
        eprintln!("usage: boj <problem-number>   e.g. cargo run -p boj -- 1000 < in.txt");
        return ExitCode::from(2);
    };
    let Ok(number) = arg.parse::<u32>() else {
        eprintln!("not a problem number: {arg}");
        return ExitCode::from(2);
    };
    let Ok(index) = PROBLEMS.binary_search_by_key(&number, |&(n, _)| n) else {
        eprintln!("problem {number} not found under crates/boj/problems/");
        return ExitCode::from(2);
    };

    let (_, run) = PROBLEMS[index];
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("io error: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PROBLEMS;

    #[test]
    fn problem_table_is_sorted_and_unique() {
        // main의 binary_search가 맞게 동작하려면 엄격한 오름차순이어야 한다.
        assert!(PROBLEMS.windows(2).all(|w| w[0].0 < w[1].0));
    }
}
