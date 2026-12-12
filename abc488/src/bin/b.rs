// https://github.com/gisuperu/atcoder-for-rust
#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};
use std::cmp::{max, min};
use std::collections::HashSet;

fn main() {
    input! {
        s: String,
    }

    let char_set: HashSet<char> = s.chars().collect();
    let to_string: String = char_set.into_iter().collect();
    println!("{}", to_string);
}
