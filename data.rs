fn main(){
  // i8, i16, i32, i64, i128: Signed Integers
  // u8, u16, u32, u64, u128: Unsigned Integers
  let x: i32 = -42;
  let y: u64 = 1000;
  let e: i32 = 2147483647;
  println!("Signed Integer: {}", x);
  println!("Unsigned Integer: {}", y);
  println!("Signed Integer: {}", e);

  // Float types
  // f32, f64
  let pi: f64 = 3.14;
  println!("Float Types: {}", pi);

  // Boolean Values
  // true, false
  let is_snowing: bool = true;
  println!("Is it snowing: {}", is_snowing);

  // char types
  let letter: char = 'a';
  println!("First letter alphabet is: {}", letter) 
}