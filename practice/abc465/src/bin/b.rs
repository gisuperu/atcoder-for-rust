use proconio::input;

fn main() {
    input! {
        x: i32,
        y: i32,
        l: i32,
        r: i32,
        a: i32,
        b: i32,
    }

    let mut mph: [i32; 24] = [y; 24]; // 0番目は使わない
    for i in l..r {
        mph[i as usize] = x;
    }

    let mut sum_m = 0;
    for i in a..b {
        sum_m += mph[i as usize];
    }

    println!("{}", sum_m);
}
