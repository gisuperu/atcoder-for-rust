#![allow(unused_imports, dead_code)]
use std::cmp::max;
use std::cmp::min;

use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};

fn main() {
    input! {
        n: usize,
        l_p: [(usize, usize); n],
    }
    //解説のをrustで起こした場合
    const INF: usize = 1000000000000000000;
    let mut dp = vec![vec![INF; n + 1]; n + 1];
    dp[0][1] = 0;
    for i in 0..(n - 1) {
        // l_p[i]で0インデックス
        // dp[i+1][*]で1インデックス
        // n-1(最後尾)はprint時にやるから対象外
        for j in 1..=(i + 1) {
            // jはdp[*][j]でしか使わないから初めから1インデックス
            // jのループ数は毎回レベルアップしたときの最大値
            if j >= l_p[i].0 {
                //l_p[*].0 つまり lは1インデックスの数だから比較で数値調整はしていない
                // レベルアップするときの処理
                dp[i + 1][j + 1] = min(dp[i + 1][j + 1], dp[i][j] + l_p[i].1);
            }
            //直前の結果で更新する場合
            dp[i + 1][j] = min(dp[i + 1][j], dp[i][j]);
        }
    }

    eprintln!("{:?}", dp);
    if l_p[n - 1].0 <= n && dp[n - 1][l_p[n - 1].0] < INF {
        println!("{}", dp[n - 1][l_p[n - 1].0] + l_p[n - 1].1);
    } else {
        println!("-1");
    }

    //     if n == 1 && l_p[0].0 == 1 {
    //         println!("{}", l_p[0].1);
    //         return;
    //     }
    //
    //     let mut dp = vec![vec![usize::MAX; n + 1]; n];
    //     let mut cur_max_lv = 1;
    //
    //     for (i, (l, p)) in l_p.iter().enumerate() {
    //         // eprintln!("curmax lv : {}", cur_max_lv);
    //         // eprintln!("{:?}", dp);
    //         if *l == 1 && cur_max_lv == 1 {
    //             dp[i][*l] = *p;
    //             cur_max_lv += 1;
    //             continue;
    //         }
    //
    //         if *l <= cur_max_lv {
    //             dp[i][1] = dp[i - 1][1];
    //             for j in 2..=cur_max_lv - 1 {
    //                 // eprintln!("j;{}", j);
    //                 let lvup_case = dp[i - 1][j - 1] + *p;
    //                 let keep_case = dp[i - 1][j];
    //                 // eprintln!("{}, {}", lvup_case, keep_case);
    //                 dp[i][j] = min(lvup_case, keep_case);
    //             }
    //             dp[i][cur_max_lv] = dp[i - 1][cur_max_lv - 1] + *p;
    //             cur_max_lv += 1;
    //         } else if i != 0 {
    //             for j in 1..=cur_max_lv {
    //                 dp[i][j] = dp[i - 1][j];
    //             }
    //         }
    //
    //         if *l == 1 && dp[i][0] != usize::MAX && *p < dp[i][0] {
    //             dp[i][0] = *p;
    //         }
    //     }
    //
    //     // eprintln!("{:?}", dp);
    //     if dp[n - 1][l_p[n - 1].0 - 1] == usize::MAX {
    //         println!("-1");
    //     } else {
    //         println!("{}", dp[n - 2][l_p[n - 1].0 - 1] + l_p[n - 1].1);
    //     }

    //     let (last_l, last_p) = l_p[n - 1];
    //     let mut hp: Vec<u64> = Vec::new();
    //     hp.push(0);
    //
    //     for (l, p) in l_p {
    //         if l == hp.len() as u64 {
    //             hp.push(hp.last().unwrap() + p);
    //         } else if l <= hp.len() as u64 - 1 {
    //             // 最新レベルを上げる場合
    //             let hplen = hp.len();
    //             if &hp[hplen - 2] + p < hp[hplen - 1] {
    //                 hp[hplen - 1] = &hp[hplen - 2] + p
    //             }
    //             //そのレベルを上げるときの場合
    //             hp[l as usize] = if hp[l as usize - 1] + p < hp[l as usize] {
    //                 hp[l as usize - 1] + p
    //             } else {
    //                 hp[l as usize]
    //             };
    //         }
    //     }
    //
    //     if hp.len() as u64 - 1 < last_l {
    //         println!("-1");
    //     } else {
    //         println!("{}", hp[last_l as usize - 1] + last_p);
    //     }

    //     let (last_l, last_p) = l_p[n - 1];
    //
    //     let mut dp = vec![u64::MAX; last_l as usize + 1];
    //     dp[last_l as usize] = last_p;
    //
    //     l_p.reverse();
    //     for (l, p) in l_p {
    //         // eprintln!("{}, {}", l, p);
    //         if l == last_l {
    //             continue;
    //         }
    //         if l as usize + 1 < dp.len() && dp[l as usize + 1] != u64::MAX {
    //             if dp[l as usize + 1] + p < dp[l as usize] {
    //                 dp[l as usize] = dp[l as usize + 1] + p;
    //             }
    //         }
    //     }
    //
    //     if dp[1] != u64::MAX {
    //         println!("{}", dp[1]);
    //     } else {
    //         println!("{}", "-1");
    //     };
}
