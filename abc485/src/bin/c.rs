#![allow(unused_imports, dead_code)]
use itertools::Itertools;

use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};

fn main() {
    input! {
        n: usize,
        c: [i64; n],
    }

    let mut chained_count: Vec<usize> = Vec::new();

    let mut pre_c = -1;
    for cc in c.clone() {
        if pre_c != cc {
            chained_count.push(1);
        } else {
            if let Some(last) = chained_count.last_mut() {
                *last += 1;
            }
        }
        pre_c = cc;
    }
    // eprintln!("{:?}", chained_count);

    // let mut answer: Vec<i64> = Vec::new();
    // let mut chain_idx: i64 = -1;
    // let mut pre_c = -1;
    // let mut current_dist = -1;
    // for cc in c.clone() {
    //     if pre_c != cc {
    //         if chain_idx == -1 {
    //             chain_idx += 1;
    //             current_dist = chained_count[chain_idx as usize];
    //             answer.push(current_dist);
    //         } else {
    //             // chained count 最後尾も一回目のカウントは同じ処理
    //             chain_idx += 1;
    //             current_dist = 1;
    //             answer.push(current_dist)
    //         }
    //         // eprintln!("dist0: {}", current_dist);
    //     } else {
    //         if chain_idx == 0 {
    //             current_dist -= 1;
    //             answer.push(current_dist);
    //         } else if chain_idx == chained_count.len() as i64 - 1 {
    //             current_dist += 1;
    //             answer.push(current_dist);
    //         } else {
    //             if chained_count[chain_idx as usize] % 2 == 0
    //                 && current_dist == chained_count[chain_idx as usize] / 2
    //             {
    //                 //何もしないが正しい
    //             } else if current_dist <= chained_count[chain_idx as usize] / 2 {
    //                 current_dist += 1;
    //             } else {
    //                 current_dist -= 1;
    //             }
    //             answer.push(current_dist);
    //         }
    //         // eprintln!("dist1: {}", current_dist);
    //     }
    //     pre_c = cc;
    // }

    let mut answer = Vec::new();
    for (ic, chain) in chained_count.iter().enumerate() {
        if ic == 0 {
            for i in (1..=chain.clone()).rev() {
                answer.push(i)
            }
        } else if ic == chained_count.len() - 1 {
            for i in 1..=chain.clone() {
                answer.push(i);
            }
        } else {
            if chain.clone() == 1 {
                answer.push(1);
                continue;
            }
            for i in 1..=(*chain / 2) {
                answer.push(i);
            }
            if *chain % 2 == 1 {
                answer.push(*chain / 2 + 1);
            }
            for i in (1..=(*chain / 2)).rev() {
                answer.push(i);
            }
        }
    }

    println!("{}", answer.iter().join(" "));
}
