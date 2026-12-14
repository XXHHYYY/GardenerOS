#![no_std]
#![no_main]
#[macro_use]
extern crate user_lib;
use user_lib::{get_time, yield_};

#[no_mangle]
fn main() -> i32 {
    let start = get_time();
    while get_time() - start < 3000 { yield_(); }
    println!("Elapsed: {} ms", get_time() - start);
    println!("Test sleep OK!");
    0
}
