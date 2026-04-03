use std::collections::VecDeque;

fn main() {
    let nums = vec![1, 3, -1, -3, 5, 3, 6, 7];
    let k = 3;
    let mut deque: VecDeque<usize> = VecDeque::new();
    let mut resultado: Vec<i32> = Vec::new();

    for i in 0..nums.len() {
        // remove índices fora da janela
        while deque.front().map_or(false, |&f| f + k <= i) {
            deque.pop_front();
        }
        // remove traseira com valores menores
        while deque.back().map_or(false, |&b| nums[b] <= nums[i]) {
            deque.pop_back();
        }

        deque.push_back(i);
        if i + 1 >= k {
            resultado.push(nums[*deque.front().unwrap()]);
        }
    }

    println!("Máximos por janela (k={}): {:?}", k, resultado);
    // Saída: [3, 3, 5, 5, 6, 7]
}