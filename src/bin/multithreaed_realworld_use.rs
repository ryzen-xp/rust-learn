// Topic: multithreaed_realworld_use
// Run with:  cargo run --bin multithreaed_realworld_use


// Goal. Split a large vector of integers into chunks, compute the sum of each chunk on a separate thread, and combine the results.

use std::thread;

fn main() {
    println!("Hello World : cargo run --bin multithreaed_realworld_use");

    let v = vec![1,2,3,4,34543,5,234,3,3,7658,3,3,34543,3,3,3,346543,3,3,3,3,34534,3,3,3,5,5,6,546,34543,654,7,86,56,2456,456,98760,6,6,4536,45,6345,6,456,543,63456,456,4356,4,6,456,543,6,46,4536,543,6,5436,546,54,6,546,5436,45,6,4536,4,645,6,546,456,45,6,3546,46,54];


}




fn parallel_sum_vec<'a>( data : &'a Vec<i32> , threads : &'a usize)->i32 {

    let mut handlers = vec![];
    let mut sum  = 0 ;
    
    for  i in data.chunks(*threads){
         
        let handle = thread::spawn(move || {
               let mut chunk_sum  = 0; 

               for a in i {
                 chunk_sum += *a;
               }

               chunk_sum

         });


               handlers.push(handle);   



    }

    for  handle in handlers {

       sum += handle.join().unwrap();
    }
    
    
    sum
}

