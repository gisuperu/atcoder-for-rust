#![allow(unused_imports, dead_code)]
use std::collections::HashMap;

use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};

fn main() {
    input! {
        n: usize,
        a: [i64; n],
    }

    let mut read_numbers: HashMap<i64, i64> = HashMap::new();
    // let mut exist_continuous = false;
    let mut counted_sections = 0;

    let mut count = 0;

    let mut ai = 0;
    let mut pre_a = -1;
    while ai < n {
        let current_a = a[ai];
        if current_a == pre_a {
            while ai < n && a[ai] == pre_a {
                read_numbers.entry(current_a).and_modify(|v| *v += 1);
                counted_sections += 1;
                ai += 1;
            }
            continue;
        }

        count += counted_sections - read_numbers.get(&current_a).copied().unwrap_or(0);

        read_numbers.entry(current_a).and_modify(|v| *v += 1);
        read_numbers.entry(current_a).or_insert(1);
        counted_sections += 1;

        ai += 1;
        pre_a = current_a;
        // eprintln!("{:?}", read_numbers);
    }

    // if exist_continuous {
    //     count += 1;
    // }
    println!("{}", count + 1);
}
