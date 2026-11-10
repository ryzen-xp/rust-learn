// Topic: generic_data_types
// Run with:  cargo run --bin generic_data_types

fn main() {
    println!("Hello World : cargo run --bin generic_data_types");

    let list = [1, 2, 4, 5];
    let list2 = ['a', 'b', 'c', 'g'];
    let list3 = ["this", "takes", "few"];

    assert_eq!(*largest(&list), 5);
    assert_eq!(*largest(&list2), 'g');
    assert_eq!(*largest(&list3), "this");
    println!("PASS");

    let interger  =  Point {
        x :  3 , y : 5
    };

    let  float = Point {
        x : 4.2 , y : 2.22
    };

    println!("THis is interger :  {:?} , and this  is float : {:?}" , interger , float);
}

// Note :  this  fn is only works fo r i32  type list   so   follow this same  rule so we have to create  many fn for  diffresnt types.  so this  is a bad  idea in rust, rust gives a feature of to decleare genrice type fn  taht support all  dataypes
// fn  largest_i32(list : &[i32])-> &i32  {

//      let mut l = &list[0];

//      for i  in list {
//         if i > l {
//             l = i;
//         }
//      }

//       l
// }

fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}


//  Generic in Struct Definitions 
#[derive(Debug)]
struct Point<T> {
    x : T , 
    y  : T
}

// Let supposed  if  we have  struct diffrent datatypes of values  then like  x  is float or i32 or  i64  and same as y then 

struct  Point2<T , U>  {
    x : T , 
    y : U 
}


