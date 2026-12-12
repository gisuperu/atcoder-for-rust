// https://github.com/gisuperu/atcoder-for-rust
#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};
use std::cmp::{max, min};

fn main() {
    input! {
        s: String,
        t: String,
        u: String,
    }

    if s.contains(u.chars().nth(0).unwrap()) && t.contains(u.chars().nth(1).unwrap()) {
        println!("Yes");
    } else {
        println!("No")
    }
}
