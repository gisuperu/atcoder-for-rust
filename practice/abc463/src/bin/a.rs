use proconio::input;

fn main() {
    input! {
        x: i32,
        y: i32,
    }

    let ans = if x % 16 == 0 && y % 9 == 0 {
        "Yes"
    } else {
        "No"
    };

    println!("{}", ans);
}
