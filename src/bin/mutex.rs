// Topic: mutex
// Run with:  cargo run --bin mutex

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    println!("Hello World : cargo run --bin mutex");

    let m = Arc::new(Mutex::new(100));
    let mut handles = vec![];

    for _ in 0..100 {
        let m = Arc::clone(&m);
        let handle = thread::spawn(move || {
            let mut num = m.lock().unwrap();

            *num += 1;
        }); 

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("m = {}", *m.lock().unwrap());
}

// use std::{sync::Arc, thread};
// fn main() {

//     let s = String::from("Hello world");

//     let a = Arc::new(String::from("Hello world"));
//     let a2 = Arc::clone(&a);
//     let t = thread::spawn(move || a2.len());
//     let len = t.join().unwrap();
//     println!("{} {}", a, len);
// }
