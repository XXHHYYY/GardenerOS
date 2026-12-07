#![no_std]
#![no_main]

#[macro_use]
mod console;

mod config;
mod lang_items;
mod loader;
mod sbi;
mod syscall;
mod task;
mod timer;
mod trap;

use core::arch::global_asm;

global_asm!(include_str!("entry.asm"));
global_asm!(include_str!("link_app.S"));

fn clear_bss() {
    extern "C" {
        fn sbss();
        fn ebss();
    }

    let start = sbss as *const () as usize;
    let end = ebss as *const () as usize;

    for address in start..end {
        unsafe {
            (address as *mut u8).write_volatile(0);
        }
    }
}

#[no_mangle]
pub fn rust_main() -> ! {
    clear_bss();

    println!("[kernel] Preemptive multitasking");

    trap::init();

    loader::load_apps();

    trap::enable_timer_interrupt();
    timer::set_next_trigger();

    task::run_first_task()
}
