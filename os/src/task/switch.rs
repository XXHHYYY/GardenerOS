use core::arch::global_asm;
use super::TaskContext;
global_asm!(include_str!("switch.S"));
extern "C" {
    pub fn __switch(current: *mut TaskContext, next: *const TaskContext);
}
