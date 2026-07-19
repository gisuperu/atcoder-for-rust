use proconio::input;

fn main() {
    input! {
        n: usize,
        a_b_s: [(usize, usize, String); n],
    }

    let mut defict_sum = 0;

    for (a, b, s) in a_b_s {
        if s.chars().next().unwrap() == 't' {
            continue;
        }
        defict_sum += b - a;
    }

    println!("{}", defict_sum);
}
