use proconio::input;

fn main() {
    let mut stdin = LineSource::new(BufReader::new(io::stdin()));
    macro_rules! input(($($tt:tt)*) => (proconio::input!(from &mut stdin, $($tt)*)));

    input! {
        n: i32,
        x: char,
        s:[String;n],
    }

    let col = match x {
        'A' => 0,
        'B' => 1,
        'C' => 2,
        'D' => 3,
        'E' => 4,
        _ => unreachable!(),
    };

    let mut able = false;
    for line in s {
        if line.chars().nth(col).unwrap() == 'o' {
            able = true
        }
    }

    let ans = if able { "Yes" } else { "No" };

    println!("{}", ans);
}
