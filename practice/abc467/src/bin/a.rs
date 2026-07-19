use proconio::input;

fn main() {
    input! {
        h: i64,
        w: i64,
    }

    let ans = if w * 10000 >= 25 * h * h { "Yes" } else { "No" };

    println!("{}", ans);
}
