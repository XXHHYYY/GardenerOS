use crate::task::{
    current_task_id,
    exit_current_and_run_next,
    suspend_current_and_run_next,
};

use crate::timer::get_time_ms;

pub fn sys_exit(exit_code: i32) -> ! {
    println!(
        "[kernel] task {} exited with code {}",
        current_task_id(),
        exit_code
    );

    exit_current_and_run_next()
}

pub fn sys_yield() -> isize {
    suspend_current_and_run_next();

    0
}

pub fn sys_get_time() -> isize {
    get_time_ms() as isize
}
