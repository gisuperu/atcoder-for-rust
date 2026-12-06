#![allow(unused_imports, dead_code)]
use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};

fn main() {
    input! {
        a: f64,
        b: f64,
    }

    if b >= 2f64 * a {
        println!("-1");
        return;
    }

    let mut cur_sat = a;
    let mut total_sat = 0f64;
    let mut eat_count = 0;
    while total_sat < b {
        total_sat += cur_sat;
        cur_sat /= 2f64;
        eat_count += 1;
    }

    println!("{}", eat_count)
}
