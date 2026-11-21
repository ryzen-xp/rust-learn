// Topic: Pick_peaks 
// Run with:  cargo run --bin Pick_peaks

fn main() {
    println!("Hello World : cargo run --bin Pick_peaks");
}


// For example, the array arr = [0, 1, 2, 5, 1, 0] has a peak at position 3 with a value of 5 (since arr[3] equals 5).

pub fn pick_peaks(nums: &[i32]) -> (Vec<usize>, Vec<i32>) {
    let mut ind: Vec<usize> = Vec::new();
    let mut val: Vec<i32> = Vec::new();

    if nums.len() < 3 {
        return (ind, val);
    }

    for (i, &v) in nums.iter().enumerate() {
        if i > 0 && i < nums.len() - 1 {
            if v > nums[i - 1] && v > nums[i + 1] {
                ind.push(i);
                val.push(v);
            }
        }
    }

    (ind, val)
}

#[cfg(test)]
mod  test {
    use crate::pick_peaks;


    #[test]
    fn test_pick_peaks(){
        let  a = vec![0,1,2,3,4,2,3,5];

        assert_eq!(pick_peaks(&a) , (vec![4 as usize] , vec![4 as i32]) );
    }

}