// https://github.com/gisuperu/atcoder-for-rust
#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};
use std::cmp::{max, min};

fn main() {
    input! {
        n: usize,
        s: String,
    }
    let ss = s.chars().collect::<Vec<char>>();

    let one_counts = ss.iter().filter(|&&x| x == '1').collect::<Vec<_>>().len();

    let mut max_ones = 0;
    let mut now_ones = 0;
    let mut left_idx = 0;
    let mut righ_idx = 0;
    while righ_idx < one_counts {
        if ss[righ_idx] == '1' {
            now_ones += 1;
        }
        righ_idx += 1;
    }
    if now_ones > max_ones {
        max_ones = now_ones;
    }
    while righ_idx < n {
        if ss[righ_idx] == '1' {
            now_ones += 1;
        }
        if ss[left_idx] == '1' {
            now_ones -= 1;
        }
        if now_ones > max_ones {
            max_ones = now_ones;
        }

        righ_idx += 1;
        left_idx += 1;
    }

    println!("{}", one_counts - max_ones);
}
