#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};

// ここに自作マクロやユーティリティを追加していく

fn main() {
    input! {
        n: usize,
        p: [usize; n],
        q: [usize; n],
    }

    // let mut arrays = (1..=10).into_iter().permutations(10);
    // print!("{}", arrays.count());
    // // for array in arrays {
    // //     println!("{:?}", array.len());
    // // }

    let arrays = (1..=n).into_iter().permutations(n).collect_vec();
    let p_idx = arrays
        .clone()
        .into_iter()
        .find_position(|arr| arr == &p)
        .unwrap()
        .0;
    let q_idx = arrays
        .clone()
        .into_iter()
        .find_position(|arr| arr == &q)
        .unwrap()
        .0;
    // println!("{}", p_idx.0);
    // println!("{}", q_idx.0);
    println!("{}", if p_idx < q_idx { q_idx - p_idx - 1 } else { 0 })
}
