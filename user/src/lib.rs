#![no_std]
#![feature(linkage)]

#[macro_use]
pub mod console;
mod syscall;
mod lang_items;

pub fn write(fd: usize, data: &[u8]) -> isize { syscall::sys_write(fd, data) }
pub fn exit(code: i32) -> isize { syscall::sys_exit(code) }
pub fn yield_() -> isize { syscall::sys_yield() }
pub fn get_time() -> isize { syscall::sys_get_time() }

#[no_mangle]
#[link_section = ".text.entry"]
pub extern "C" fn _start() -> ! {
    // ELF加载时已将BSS对应物理页清零
    exit(main());
    panic!("sys_exit returned");
}
#[linkage = "weak"]
#[no_mangle]
fn main() -> i32 { panic!("Cannot find main!"); }
