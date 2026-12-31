// Topic: transfer_data_bw_threads 
// Run with:  cargo run --bin transfer_data_bw_threads

use std::{sync::mpsc, thread};

use std::fs::

fn main() {
    println!("Hello World : cargo run --bin transfer_data_bw_threads");

    let  (tx , rx)=  mpsc::channel();


    thread::spawn( move || {
         

         let  val = String::from("HI");

         tx.send(val).unwrap();
    });


    println!(   "{:?}" , rx.recv().unwrap());


}


/*
     let  we have   three threads  A , B , C 
*/