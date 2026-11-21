#![allow(unused_imports, dead_code)]
use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};

fn main() {
    input! {
        a: i32,
        b: i32,
    }

    println!("{}", if a * b > 0 { "Yes" } else { "No" });
}
