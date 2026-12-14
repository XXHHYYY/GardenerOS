use core::arch::asm;

fn sbi_call(which: usize, arg0: usize) -> usize {
    let mut result = arg0;
    unsafe {
        asm!("ecall", inlateout("a0") result,
            in("a1") 0usize, in("a2") 0usize, in("a7") which);
    }
    result
}

pub fn set_timer(time: usize) { sbi_call(0, time); }
pub fn console_putchar(byte: usize) { sbi_call(1, byte); }
pub fn shutdown() -> ! {
    sbi_call(8, 0);
    loop { core::hint::spin_loop(); }
}
