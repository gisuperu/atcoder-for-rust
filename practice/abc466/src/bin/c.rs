use std::io::{BufReader, Write, stdin, stdout};

use proconio::{input, source::line::LineSource};

fn main() {
    let stdin = stdin();
    let mut source = LineSource::new(BufReader::new(stdin.lock()));

    input! {
        from &mut source,
        n: usize,
    }
    let mut head = 2;
    let mut tail = 1;

    let mut count = 0;

    while head <= n && tail <= n {
        println!("? {} {}", tail, head);
        stdout().flush().unwrap();
        input! {
            from &mut source,
            ans: String,
        }
        if ans.len() == 3 {
            // ans == Yes
            if head == n {
                let k = head - tail;
                count += k * (k + 1) / 2;
                // eprintln!("count: {}", count);
            }
            head += 1;
        } else {
            // ans == No
            count += head - tail - 1; //伸ばす前のペア数を数えたいため-1
            // eprintln!("count: {}", count);
            tail += 1;
        }

        if head - tail < 1 {
            tail = head;
            head += 1;
        }
    }

    println!("! {}", count);
}
