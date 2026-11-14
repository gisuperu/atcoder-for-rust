#![allow(unused_imports, dead_code)]
use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};

fn main() {
    input! {
        k: usize,
        a: [i64; k],
    }
    let mut min_num = 10;
    let mut exist_nine = false;

    for aa in a {
        if aa == 9 {
            exist_nine = true;
        }
        if aa < min_num {
            min_num = aa;
        }
    }

    if exist_nine {
        println!("{}", min_num);
    } else {
        println!("-1");
    }
}
