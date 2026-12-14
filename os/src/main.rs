#![no_std]
#![no_main]
#![feature(alloc_error_handler)]

extern crate alloc;
#[macro_use]
mod console;
mod config;
mod lang_items;
mod loader;
mod mm;
mod sbi;
mod sync;
mod syscall;
mod task;
mod timer;
mod trap;

use core::arch::global_asm;
global_asm!(include_str!("entry.asm"));
global_asm!(include_str!("link_app.S"));

fn clear_bss() {
    extern "C" { fn sbss(); fn ebss(); }
    for address in sbss as usize..ebss as usize {
        unsafe { (address as *mut u8).write_volatile(0); }
    }
}
#[no_mangle]
pub fn rust_main() -> ! {
    clear_bss();
    println!("[kernel] Memory management / Sv39");
    trap::init();
    mm::init();
    mm::remap_test();
    trap::enable_timer_interrupt();
    timer::set_next_trigger();
    task::run_first_task()
}
