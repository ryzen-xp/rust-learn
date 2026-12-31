// Topic: multithreaed_realworld_use
// Run with:  cargo run --bin multithreaed_realworld_use

// Goal. Split a large vector of integers into chunks, compute the sum of each chunk on a separate thread, and combine the results.

use std::{
    thread,
    time::{Duration, Instant},
};

fn main() {
    println!("Hello World : cargo run --bin multithreaed_realworld_use");

    let v = vec![1; 10_00_000];

    let chunk_size = 100;
    let (sum, time) = parallel_sum_vec(&v, &chunk_size);
    println!("sum = {}  time = {:?}", sum, time);
}

fn parallel_sum_vec(data: &Vec<i32>, threads: &usize) -> (i32, Duration) {
    let start = Instant::now();

    let mut handlers = vec![];
    let mut sum = 0;

    for chunk in data.chunks(*threads) {
        let chunk = chunk.to_vec();

        let handle = thread::spawn(move || {
            let mut chunk_sum = 0;

            for value in &chunk {
                chunk_sum += *value;
            }

            chunk_sum
        });

        handlers.push(handle);
    }

    for handle in handlers {
        sum += handle.join().unwrap();
    }

    (sum, start.elapsed())
}
