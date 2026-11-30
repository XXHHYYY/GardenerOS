const FD_STDOUT: usize = 1;

pub fn sys_write(
    fd: usize,
    buf: *const u8,
    len: usize,
) -> isize {
    if fd != FD_STDOUT {
        return -1;
    }

    if len == 0 {
        return 0;
    }

    let task_id = crate::task::current_task_id();

    if !crate::loader::is_user_buffer(
        task_id,
        buf as usize,
        len,
    ) {
        return -1;
    }

    let bytes = unsafe {
        core::slice::from_raw_parts(buf, len)
    };

    for &byte in bytes {
        crate::sbi::console_putchar(byte as usize);
    }

    len as isize
}
