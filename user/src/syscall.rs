use core::arch::asm;

fn syscall(id: usize, args: [usize; 3]) -> isize {
    let mut result = args[0];
    unsafe {
        asm!("ecall", inlateout("a0") result,
            in("a1") args[1], in("a2") args[2], in("a7") id);
    }
    result as isize
}
pub fn sys_write(fd: usize, data: &[u8]) -> isize {
    syscall(64, [fd, data.as_ptr() as usize, data.len()])
}
pub fn sys_exit(code: i32) -> isize { syscall(93, [code as usize, 0, 0]) }
pub fn sys_yield() -> isize { syscall(124, [0; 3]) }
pub fn sys_get_time() -> isize { syscall(169, [0; 3]) }
