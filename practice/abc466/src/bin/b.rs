use proconio::input;

fn main() {
    input! {
        n: i32,
        m: usize,
        c_s_pair: [(usize, i32);n],
    }

    let mut color_volue = vec![-1; m];

    for (c, s) in c_s_pair {
        if s > color_volue[c - 1] {
            color_volue[c - 1] = s;
        }
    }

    println!(
        "{}",
        color_volue
            .iter()
            .fold("".to_string(), |ss, &x| ss + x.to_string().as_str() + " ")
    );
}
