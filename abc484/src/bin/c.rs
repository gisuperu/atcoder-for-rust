#![allow(unused_imports, dead_code)]
use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};

fn main() {
    input! {
        n: usize,
        a: [i64; n],
        b: [i64; n],
    }

    let mut ai = 0;
    let mut bi = 0;
    let mut diff_num = -1;

    let can1: bool = loop {
        if ai >= n || bi >= n {
            if diff_num == -1 {
                break true;
            } else if diff_num == 0 {
                break true;
            } else if diff_num == b[bi] {
                break true;
            } else {
                break false;
            }
        }

        if a[ai] == b[bi] {
            ai += 1;
            bi += 1;
        } else if diff_num == b[bi] {
            diff_num = 0;
            bi += 1;
        } else {
            if diff_num != -1 {
                break false;
            }
            if diff_num == 0 {
                break false;
            }
            diff_num = a[ai];
            ai += 1;
        }
    };

    let mut ai = 0;
    let mut bi = 0;
    let mut diff_num = -1;

    let can2: bool = loop {
        if ai >= n || bi >= n {
            if diff_num == -1 {
                break true;
            } else if diff_num == 0 {
                break true;
            } else if diff_num == a[ai] {
                break true;
            } else {
                break false;
            }
        }

        if a[ai] == b[bi] {
            ai += 1;
            bi += 1;
        } else if diff_num == a[ai] {
            diff_num = 0;
            ai += 1;
        } else {
            if diff_num != -1 {
                break false;
            }
            if diff_num == 0 {
                break false;
            }
            diff_num = b[bi];
            bi += 1;
        }
    };

    println!("{}", if can1 || can2 { "Yes" } else { "No" })
}
