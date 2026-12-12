// https://github.com/gisuperu/atcoder-for-rust
#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};
use std::cmp::{max, min};
use std::collections::{HashMap, HashSet, VecDeque};

// 途中だが一旦放置
fn main() {
    input! {
        n: usize,
        p: [usize; n],
    }

    let mut come_arrow: HashMap<usize, HashSet<usize>> = HashMap::new();
    let mut ope_queue: VecDeque<usize> = VecDeque::new();

    for (i, p) in p.iter().enumerate() {
        come_arrow.entry(*p).or_default().insert(i + 1);
        if come_arrow[p].len() == 2 {
            ope_queue.push_back(*p);
        }
    }
    let mut node_counter = n;
    while let Some(p) = ope_queue.pop_front() {
        let arrows = come_arrow.get_mut(&p).unwrap();
        let mut new_node: HashSet<usize> = HashSet::new();
        for ap in arrows.clone() {
            new_node.extend(come_arrow.get(&ap).unwrap().iter().cloned());
        }
        come_arrow.entry(node_counter + 1).or_insert(new_node);
        node_counter += 1;
        // if come_arrow[node_counter].len() > 2 {} // ope_queueに追加
    }
    // 残ったnode(come_arrowの要素)の束ねた数を2組を作る組み合わせを計算してそれらを総和したのが答え
    // 実装する場合の注意
    // - 組み合わせの計算はメモ化したほうがよさそう
    // - while let のループ内で統合して新nodeを作成しているところで統合前のnodeがope_queueに入ってるとバグる
    // - while let のループ内で統合するとき、自己参照してるnode(1->１みたいなやつ)があるとバグりそう
    // - while let のループで統合した数を取る必要があるが取れてない
}
