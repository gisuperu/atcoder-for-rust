#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use std::collections::BTreeSet;

use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};

fn main() {
    input! {
        n: usize,
        m: usize,
        a: [i64; n],
        x_y: [(i64, i64); m],
    }

    //     let mut pub_player = a.clone();
    //
    //     for (x, y) in x_y {
    //         let x_idx = pub_player.iter().position(|&k| k == x).unwrap();
    //         pub_player[x_idx] = y;
    //     }

    let mut pub_player: BTreeSet<i64> = a.into_iter().collect();

    for (x, y) in x_y {
        pub_player.remove(&x);
        pub_player.insert(y);
    }

    println!("{}", pub_player.iter().join(" "))
}
