use proconio::input;

fn main() {
    input! {
        n: usize,
        m: usize,
        a: [usize; n],
        b: [usize; n-1],
    }

    let mut judgeline = b.clone();
    for i in 0..(n - 1) {
        judgeline[i] = (m + a[i] + a[i + 1] - b[i]) % m;
    }

    // println!("{:?}", judgeline);

    fn op_counter(org_jl: &Vec<usize>, op_init_count: usize, n: usize, m: usize) -> usize {
        let mut jl = org_jl.clone();
        let mut op_count = op_init_count;
        for i in (0..(n - 1)).rev() {
            if jl[i] % m == 0 {
                continue;
            } else {
                op_count += 1;
                jl[i] = jl[i] + 1 % m;
                if i != 0 {
                    jl[i - 1] = jl[i - 1] + 1 % m;
                }
            }
        }
        return op_count;
    }
    let mut op_count = op_counter(&judgeline, 0, n, m);

    let mut alt = judgeline.clone();
    alt[0] = alt[0] + 1 % m;
    let alt_count = op_counter(&alt, 1, n, m);
    if alt_count < op_count {
        op_count = alt_count;
    }

    let mut alt = judgeline.clone();
    alt[n - 2] = alt[n - 2] + 1 % m;
    let alt_count = op_counter(&alt, 1, n, m);
    if alt_count < op_count {
        op_count = alt_count;
    }

    let mut alt = judgeline.clone();
    alt[0] = alt[0] + 1 % m;
    alt[n - 2] = alt[n - 2] + 1 % m;
    let alt_count = op_counter(&alt, 2, n, m);
    if alt_count < op_count {
        op_count = alt_count;
    }

    // let mut op_count = 0;

    // for i in (0..(n - 1)).rev() {
    //     if judgeline[i] % m == 0 {
    //         continue;
    //     } else {
    //         op_count += 1;
    //         judgeline[i] = judgeline[i] + 1 % m;
    //         if i != 0 {
    //             judgeline[i - 1] = judgeline[i - 1] + 1 % m;
    //         }
    //     }
    // }

    println!("{}", op_count);
}
