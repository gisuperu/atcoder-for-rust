use proconio::input;

fn main() {
    input! {
        n: i32,
        x: [i32;n],
    }

    let mut all_minus = true;
    for xx in x {
        if xx >= 0 {
            all_minus = false;
            break;
        }
    }

    let ans = if all_minus { "Yes" } else { "No" };

    println!("{}", ans);
}
