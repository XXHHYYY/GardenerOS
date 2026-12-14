mod fs;
mod process;

pub fn syscall(id: usize, args: [usize; 3]) -> isize {
    match id {
        64 => fs::sys_write(args[0], args[1] as *const u8, args[2]),
        93 => process::sys_exit(args[0] as i32),
        124 => process::sys_yield(),
        169 => process::sys_get_time(),
        _ => -1,
    }
}
