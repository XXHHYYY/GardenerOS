#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{get_time, yield_};

#[no_mangle]
fn main() -> i32 {
    let start = get_time();
    let deadline = start + 3000;

    println!("Sleep start: {} ms", start);

    while get_time() < deadline {
        yield_();
    }

    let end = get_time();

    println!("Sleep end: {} ms", end);
    println!("Elapsed: {} ms", end - start);
    println!("Test sleep OK!");

    0
}
