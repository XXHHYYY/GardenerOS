use crate::mm::translated_byte_buffer;
use crate::task::current_user_token;

pub fn sys_write(fd: usize, ptr: *const u8, len: usize) -> isize {
    if fd != 1 { return -1; }
    let buffers = match translated_byte_buffer(current_user_token(), ptr, len) {
        Some(buffers) => buffers,
        None => return -1,
    };
    for buffer in buffers {
        for &byte in buffer { crate::sbi::console_putchar(byte as usize); }
    }
    len as isize
}
