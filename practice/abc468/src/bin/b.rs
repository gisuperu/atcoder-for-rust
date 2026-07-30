#![allow(unused_imports, dead_code)]
use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};

// ここに自作マクロやユーティリティを追加していく

fn main() {
    input! {
        m: usize,
        d: usize,
        s: String,
        // a: [i64; n],
    }

    let mut checked = vec![false; m];

    for (i, c) in s.chars().enumerate() {
        if c == 'G' {
            for dd in 0..=d {
                if i + dd >= 0 && i + dd < m {
                    checked[i + dd] = true;
                }
                if 0 <= i - dd && i - dd < m {
                    checked[i - dd] = true;
                }
            }
        }
    }

    let mut counter = 0;
    for check in checked {
        if !check {
            counter += 1;
        }
    }
    println!("{}", counter);
}
