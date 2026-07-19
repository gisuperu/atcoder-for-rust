use std::io;

fn main() {
    let X : i32= {
        let mut s = String::new();
        std::io::stdin().read_line(&mut s).expect("F");
        s.trim().parse().expect("F")
    };

    let ans = if X >= 3 && X <= 18 {
        "Yes"
    } else {
       "No"
    };

    println!("{}", ans);
}