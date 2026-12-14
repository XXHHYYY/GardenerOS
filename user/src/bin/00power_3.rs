#![no_std]
#![no_main]
#[macro_use]
extern crate user_lib;

#[no_mangle]
fn main() -> i32 {
    let mut values = [0u64; 100];
    let mut current = 0usize;
    values[0] = 1;
    for i in 1..=200000 {
        let next = (current + 1) % values.len();
        values[next] = values[current] * 3 % 998244353;
        current = next;
        if i % 10000 == 0 { println!("power_3 [{}/200000]", i); }
    }
    println!("3^200000 = {}", values[current]);
    println!("Test power_3 OK!");
    0
}
