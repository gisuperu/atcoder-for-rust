use proconio::input;

fn main() {
    input! {
        n: i32,
    }
    let mut takahashi: Vec<(i32, i32)> = Vec::new();
    for _i in 0..n {
        input! {
            h: i32,
            l: i32,
        }
        takahashi.push((h, l));
    }

    input! {
        q: i32,
        t: [i32; q],
    }

    takahashi.sort_unstable_by(|a, b| (-a.1).cmp(&(-b.1)));
    // println!("takahashi: {:?}", takahashi);

    let mut max_takahashi: Vec<(i32, i32)> = Vec::new();
    let mut current_max = 0;
    for tkhs in takahashi {
        if tkhs.0 > current_max {
            current_max = tkhs.0;
        }
        if let Some(last_val) = max_takahashi.last_mut()
            && last_val.1 == tkhs.1
        {
            *last_val = (current_max, tkhs.1);
        } else {
            max_takahashi.push((current_max, tkhs.1));
        }
    }
    // println!("max_takahashi: {:?}", max_takahashi);

    for qt in t {
        // println!("{} loop", qt);
        let mut left = 0; // 対象内下限のidx
        let mut right = max_takahashi.len() - 1; // 対象内上限のidx
        let mut counter = 0;
        let ans = loop {
            counter += 1;
            // println!("{left}, {right}");
            if (right - left) <= 1 {
                if max_takahashi[left].1 > qt && qt >= max_takahashi[right].1 {
                    break max_takahashi[left].0;
                } else if qt > max_takahashi[left].1 {
                    break max_takahashi[left - 1].0;
                } else if max_takahashi[right].1 > qt {
                    break max_takahashi[right].0;
                }
            }
            let mid = (left + right + 1) / 2;
            // println!("{}", max_takahashi[mid].0);
            if max_takahashi[mid].1 > qt {
                left = mid;
            } else {
                right = mid
            }
            if counter >= max_takahashi.len() * 2 {
                break -2;
            }
        };

        println!("{}", ans);
    }
}
