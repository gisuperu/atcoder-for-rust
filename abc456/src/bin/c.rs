fn input()->String{
    let mut a = String::new();
    std::io::stdin().read_line(&mut a).unwrap();
    return a.trim().parse().unwrap();
}

fn main(){
    const MOD: usize = 998244353;

    let S: Vec<char> = input().chars().collect();

    let n = S.len();

    let mut chain = 1;
    let mut ans = 0;
    for right in 1..n{
        // println!("{}", chain);
        if S[right-1] != S[right]{
            chain+=1;
            continue;
        } else {
            ans += chain * (chain + 1) / 2 % MOD;

            chain = 1;
        }
    }
    ans += chain * (chain + 1) / 2 % MOD;
    println!("{}", ans);
}