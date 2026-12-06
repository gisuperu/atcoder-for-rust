#![allow(unused_imports, dead_code)]
use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};

fn main() {
    input! {
        a: f64,
        b: f64,
    }

    let inch = 2.54f64;

    if a * inch > b {
        println!("A");
    } else {
        println!("B");
    }
}
