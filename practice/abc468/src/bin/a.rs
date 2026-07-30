#![allow(unused_imports, dead_code)]
use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};

// ここに自作マクロやユーティリティを追加していく

fn main() {
    input! {
        n: usize,
        a: [i64; n],
    }

    let mut counter = 0;

    for i in 1..(n - 1) {
        if a[i] > a[i - 1] && a[i] > a[i + 1] {
            counter += 1;
        }
    }
    println!("{}", counter);
}
