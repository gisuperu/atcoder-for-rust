use proconio::input;

fn main() {
    input! {
        n: usize,
        m: usize,
        r_c_pair: [(usize, usize);m],
    }
    let blank = n + 6;

    let mut row_rook: Vec<usize> = vec![blank; n + 1];
    let mut col_rook: Vec<usize> = vec![blank; n + 1];

    for (r, c) in r_c_pair {
        if row_rook[r] != blank {
            col_rook[row_rook[r]] = blank;
        }
        if col_rook[c] != blank {
            row_rook[col_rook[c]] = blank;
        }

        row_rook[r] = c;
        col_rook[c] = r;
    }

    let count = row_rook.iter().filter(|&&x| x != blank).count();

    println!("{}", count);
}
