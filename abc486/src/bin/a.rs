#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};

fn main() {
    input! {
        _n: usize,
        s: String,
    }

    let mut answer = Vec::new();
    for ss in s.chars() {
        answer.push(match ss {
            'A' => "Alpha",
            'B' => "Bravo",
            'C' => "Charlie",
            _ => unreachable!(),
        })
    }

    println!("{}", answer.iter().join(" "))
}
