fn input_vec()->Vec<usize>{
    let mut a = String::new();
    std::io::stdin().read_line(&mut a).unwrap();
    return a.trim().split_whitespace().map(|e| e.parse().ok().unwrap()).collect();
}

fn main() {
    let dice1 = input_vec();
    let dice2 = input_vec();
    let dice3 = input_vec();

    let mut dice1_count = vec![0, 0, 0];
    let mut dice2_count = vec![0, 0, 0];
    let mut dice3_count = vec![0, 0, 0];

    for d1 in dice1 {
        match d1 {
            4 => dice1_count[0]+=1,
            5 => dice1_count[1]+=1,
            6 => dice1_count[2]+=1,
            _ => {}
        }
    }
    for d2 in dice2 {
        match d2 {
            4 => dice2_count[0]+=1,
            5 => dice2_count[1]+=1,
            6 => dice2_count[2]+=1,
            _ => {}
        }
    }
    for d3 in dice3 {
        match d3 {
            4 => dice3_count[0]+=1,
            5 => dice3_count[1]+=1,
            6 => dice3_count[2]+=1,
            _ => {}
        }
    }

    // println!("{:?}", dice1_count);
    // println!("{:?}", dice2_count);
    // println!("{:?}", dice3_count);

    let mut pre_ans: i32 = 0;

    for i in 0..3{
        for j in 0..3{
            if j == i {continue;}
            for k in 0..3{
                if k == i || k == j{continue;}
                pre_ans += dice1_count[i] * dice2_count[j] * dice3_count[k];
            }
        }
    }
    // println!("{pre_ans}");

    let ans = pre_ans as f64 / 216.0;

    println!("{}", ans);

}