#![allow(unused_imports, dead_code)]
use proconio::input;
use proconio::marker::{Bytes, Chars, Isize1, Usize1};
use std::{cmp::Reverse, collections::BinaryHeap};

//ダイクストラの参考(引用): https://qiita.com/okaponta_/items/018d0cd4f38ead3675c0
const INF: usize = 1 << 31;
struct Dijkstra {
    distance: Vec<usize>,
    parent: Vec<usize>,
}

impl Dijkstra {
    // n:usize 頂点の数
    // edge: Vec<Vec<(usize,usize)>> edge[i] = [(2,3), (3,1), (頂点への道,重み)]
    // init:usize どの頂点を起点に考えるか
    pub fn new(n: usize, edge: Vec<Vec<(usize, usize)>>, init: usize) -> Self {
        let mut distance = vec![INF; n];
        let mut parent = vec![INF; n];
        let mut heap = BinaryHeap::new();
        for i in 0..n {
            if i == init {
                // 始点は0
                // BinaryHeapはpopで最大値を取得するので、Reverse()で最小値を取得できるようにする
                heap.push((Reverse(0), i));
            }
            heap.push((Reverse(INF), i));
        }
        while let Some((Reverse(d), target)) = heap.pop() {
            if distance[target] < d {
                // 既にもっと短い経路が見つかってるので無視
                continue;
            }
            distance[target] = d;
            for &(next, cost) in &edge[target] {
                if distance[next] > d + cost {
                    // 短い経路の候補となるので処理を行う
                    distance[next] = d + cost;
                    heap.push((Reverse(distance[next]), next));
                    // ひとつ前の頂点を保存しておく
                    parent[next] = target;
                }
            }
        }
        // eprintln!("distance: {:?}", distance);
        // eprintln!("parent: {:?}", parent);
        Self { distance, parent }
    }

    pub fn distance(&self, target: usize) -> usize {
        self.distance[target]
    }

    pub fn get_path(&self, target: usize) -> Vec<usize> {
        let mut current = target;
        let mut res = vec![current];
        while self.parent[current] != INF as usize {
            let next = self.parent[current];
            res.push(next);
            current = next;
        }
        res.reverse();
        res
    }
}

fn main() {
    input! {
        n: usize,
        a: [[i64; n]; n],
    }

    let mut edge: Vec<Vec<(usize, usize)>> = vec![vec![]; n * n];
    for i in 0..n {
        for j in 0..n {
            let edge_idx = i * n + j;
            // 4隣接(上、左、右、下)
            let neighbors = [
                (-(n as i32), (-1 as i32, 0)),
                (-1, (0, -1 as i32)),
                (1, (0, 1)),
                (n as i32, (1, 0)),
            ];
            // eprintln!("({}, {}), {}", i, j, edge_idx);
            for (edge_nei, matrix_nei) in neighbors {
                let neighbor_edge = edge_idx as i32 + edge_nei;
                if 0 <= i as i32 + matrix_nei.0
                    && i as i32 + matrix_nei.0 < n as i32
                    && 0 <= j as i32 + matrix_nei.1
                    && j as i32 + matrix_nei.1 < n as i32
                {
                    let neighbor_edge: usize = neighbor_edge.try_into().unwrap();
                    let matrix_neighbor_idx: (usize, usize) = (
                        (i as i32 + matrix_nei.0).try_into().unwrap(),
                        (j as i32 + matrix_nei.1).try_into().unwrap(),
                    );
                    // eprintln!(
                    //     "(edge, (i, j)): ({}, {:?})",
                    //     neighbor_edge, matrix_neighbor_idx
                    // );
                    // eprintln!(
                    //     "(a, nei): ({}, {}), {}, {}",
                    //     a[i][j],
                    //     a[matrix_neighbor_idx.0][matrix_neighbor_idx.1],
                    //     a[matrix_neighbor_idx.0][matrix_neighbor_idx.1] < a[i][j],
                    //     a[matrix_neighbor_idx.0][matrix_neighbor_idx.1] > a[i][j]
                    // );
                    if (i + j) % 2 == 0 && a[matrix_neighbor_idx.0][matrix_neighbor_idx.1] < a[i][j]
                    {
                        edge[edge_idx].push((neighbor_edge, 1usize));
                        // eprintln!("hoge: {}, {}", edge_idx, neighbor_edge);
                    } else if (i + j) % 2 == 1
                        && a[matrix_neighbor_idx.0][matrix_neighbor_idx.1] > a[i][j]
                    {
                        edge[edge_idx].push((neighbor_edge, 1usize));
                        // eprintln!("fuga: {}, {}", edge_idx, neighbor_edge);
                    }
                }
            }
        }
    }

    // eprintln!("edge: {:?}", edge);

    let d = Dijkstra::new(n * n, edge, 0);
    let dist = d.distance(n * n - 1);
    if dist >= INF {
        println!("-1");
    } else {
        println!("{}", dist + 1);
    }
}
