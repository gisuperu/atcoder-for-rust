#![allow(unused_imports, dead_code)]
use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};

fn main() {
    input! {
        n: usize,
        k: usize,
        s: String,
    }

    let mut lightings: Vec<bool> = s.chars().map(|x| x == 'o').collect();
    let mut count = 0;

    let mut i = 0;
    while i < n {
        if lightings[i] {
            // 'o'点灯
            let mut j = i;
            while j < n {
                if !lightings[j] {
                    break;
                }
                lightings[j] = false;
                j += k;
            }
            count += 1;
        } else {
            // '.'消灯
            i += 1;
            continue;
        }
    }

    println!("{}", count);
}
