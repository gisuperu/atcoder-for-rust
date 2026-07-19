use proconio::input;

fn main() {
    input! {
        a: i32,
        b: i32,
    }

    let aa = a * 3;
    let bb = b * 2;

    let ans = if aa > bb { "Yes" } else { "No" };

    println!("{}", ans);
}
