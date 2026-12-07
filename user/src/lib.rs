#![no_std]
#![feature(linkage)]

#[macro_use]
pub mod console;

mod lang_items;
mod syscall;

pub fn write(fd: usize, buf: &[u8]) -> isize {
    syscall::sys_write(fd, buf)
}

pub fn exit(exit_code: i32) -> isize {
    syscall::sys_exit(exit_code)
}

pub fn yield_() -> isize {
    syscall::sys_yield()
}

pub fn get_time() -> isize {
    syscall::sys_get_time()
}

fn clear_bss() {
    extern "C" {
        fn start_bss();
        fn end_bss();
    }

    let start = start_bss as *const () as usize;
    let end = end_bss as *const () as usize;

    for address in start..end {
        unsafe {
            (address as *mut u8).write_volatile(0);
        }
    }
}

#[no_mangle]
#[link_section = ".text.entry"]
pub extern "C" fn _start() -> ! {
    clear_bss();

    exit(main());

    panic!("unreachable after sys_exit!");
}

#[linkage = "weak"]
#[no_mangle]
fn main() -> i32 {
    panic!("Cannot find main!");
}
