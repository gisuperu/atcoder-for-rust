#![allow(unused_imports, dead_code)]
use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};

// ここに自作マクロやユーティリティを追加していく

fn main() {
    input! {
        n: usize,
        _m: usize,
        s: [String; n],
    }

    for (i, d) in s[0].chars().enumerate() {
        if d == 'x' {
            if i == 0 && s[0].chars().nth(i + 1).unwrap() == 'x' {
                break;
            }
            println!("Drain {}", i + 1);
            return;
        }
    }

    for (i, f) in s.iter().enumerate() {
        if f.chars().nth(0).unwrap() == 'x' {
            println!("Faucet {}", i + 1);
            return;
        }
    }
}
