//121. mean
fn mean(arr: &[i32]) -> f64 {
    let sum: i32 = arr.iter().sum();
    sum as f64 / arr.len() as f64
}

fn main() {
  
    let k = [1, 2, 3, 4, 5];
    println!("{}", mean(&k));
}