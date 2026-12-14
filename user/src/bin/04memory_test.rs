#![no_std]
#![no_main]
#[macro_use]
extern crate user_lib;
use core::ptr::{addr_of, addr_of_mut};

#[repr(align(4096))]
struct PageAligned([u8; 8192]);
static mut ZERO_DATA: PageAligned = PageAligned([0; 8192]);
static mut INITIALIZED: usize = 12345;

#[no_mangle]
fn main() -> i32 {
    unsafe {
        let bytes = addr_of_mut!(ZERO_DATA) as *mut u8;
        assert_eq!(addr_of!(INITIALIZED).read_volatile(), 12345);
        for i in 0..8192 { assert_eq!(bytes.add(i).read_volatile(), 0); }
        for i in 0..8192 { bytes.add(i).write_volatile((i % 251) as u8); }
        // 调度切换后再次检查数据
        user_lib::yield_();
        for i in 0..8192 {
            assert_eq!(bytes.add(i).read_volatile(), (i % 251) as u8);
        }
        let message = b"cross-page write OK!\n";
        let start = 4090;
        for (i, &byte) in message.iter().enumerate() {
            bytes.add(start + i).write_volatile(byte);
        }
        let buffer = core::slice::from_raw_parts(bytes.add(start), message.len());
        assert_eq!(user_lib::write(1, buffer), message.len() as isize);
        assert_eq!(user_lib::write(1, b""), 0);
    }
    println!("BSS zero / initialized data / yield preservation OK!");
    println!("Test memory OK!");
    0
}
