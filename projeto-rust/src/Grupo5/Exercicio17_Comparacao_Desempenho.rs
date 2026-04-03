use std::collections::VecDeque;
use std::time::Instant;

const N: usize = 10_000;

fn main() {
    // Vec ingênuo — remove(0) é O(n) → total O(n²)
    let t0 = Instant::now();
    let mut v: Vec<i32> = Vec::new();
    for i in 0..N as i32 { v.push(i); }
    for _ in 0..N { v.remove(0); }
    println!("Vec ingênuo:  {:?}", t0.elapsed());

    // VecDeque — pop_front é O(1) → total O(n)
    let t0 = Instant::now();
    let mut vd: VecDeque<i32> = VecDeque::new();
    for i in 0..N as i32 { vd.push_back(i); }
    for _ in 0..N { vd.pop_front(); }
    println!("VecDeque:     {:?}", t0.elapsed());
}