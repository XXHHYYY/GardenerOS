#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

const LEN: usize = 100;
const ITER: usize = 200000;

#[no_mangle]
fn main() -> i32 {
    let p = 7u64;
    let modulus = 998244353u64;

    let mut values = [0u64; LEN];
    let mut current = 0usize;

    values[current] = 1;

    for i in 1..=ITER {
        let next = (current + 1) % LEN;

        values[next] = values[current] * p % modulus;
        current = next;

        if i % 10000 == 0 {
            println!("power_7 [{}/{}]", i, ITER);
        }
    }

    println!("{}^{} = {}", p, ITER, values[current]);
    println!("Test power_7 OK!");

    0
}
