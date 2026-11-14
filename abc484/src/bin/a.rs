#![allow(unused_imports, dead_code)]
use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};

fn main() {
    input! {
        b: usize,
        r: usize,
    }

    println!("{}", (30 - b) * (30 - r));
}
