// Topic: Concurrent_Word_Frequency_Counter
// Run with:  cargo run --bin Concurrent_Word_Frequency_Counter

/*
• Goal. Given a list of text lines, count the frequency of every word across multiple worker threads simultaneously.
• Concepts. std::sync::{Arc, Mutex}, HashMap.
*/

use std::collections::HashMap;

fn main() {
    println!("Hello World : cargo run --bin Concurrent_Word_Frequency_Counter");

    // Each entry is one word; repeated entries let us check the counts.
    let data = vec![
        "rust".to_string(),
        "threads".to_string(),
        "rust".to_string(),
        "safe".to_string(),
        "threads".to_string(),
        "rust".to_string(),
    ];

    let counts = concurrent_word_freq_counter(&data, 2);
    println!("Word counts: {counts:?}");
}

use std::thread;

fn concurrent_word_freq_counter<'a>(data: &'a Vec<String>, threads: usize) -> HashMap<String, i32> {
    let mut handlers = vec![];
    let mut ans = HashMap::new();

    for i in data.chunks(threads) {
        let i = i.to_vec();

        let handle = thread::spawn(move || {
            let mut h = HashMap::new();

            for a in i {
                let count = h.entry(a.clone()).or_insert(0);
                *count += 1;
            }

            h
        });

        handlers.push(handle);
    }
    for handle in handlers {
        let h = handle.join().unwrap();

        for (word, count) in h {
            *ans.entry(word).or_insert(0) += count;
        }
    }
    ans
}
