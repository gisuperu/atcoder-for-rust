use proconio::input;
use std::collections::VecDeque;

fn main() {
    input! {
        n: usize,
        s: String,
    }
    let mut o_count = 0;
    for char in s.chars() {
        if char == 'o' {
            o_count += 1;
        }
    }

    let mut is_pushback: bool = if o_count % 2 == 0 { true } else { false };
    let mut ans: VecDeque<usize> = VecDeque::with_capacity(n);

    let mut index = 1;
    for char in s.chars() {
        if char == 'o' {
            if is_pushback {
                ans.push_back(index);
            } else {
                ans.push_front(index);
            }
            is_pushback = !is_pushback;
        } else {
            // xの場合
            if is_pushback {
                ans.push_back(index);
            } else {
                ans.push_front(index);
            }
        }
        index += 1;
    }
    // println!("{:?}", ans);
    println!(
        "{}",
        ans.iter()
            .fold("".to_string(), |ss, &x| ss + x.to_string().as_str() + " ")
    );
}
