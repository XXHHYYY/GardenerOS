use crate::config::{kernel_stack_position, TRAP_CONTEXT};
use crate::mm::{MapPermission, MemorySet, PhysPageNum, VirtAddr, KERNEL_SPACE};
use crate::trap::TrapContext;
use super::TaskContext;

#[derive(Copy, Clone, PartialEq)]
pub enum TaskStatus { Ready, Running, Exited }

pub struct TaskControlBlock {
    pub status: TaskStatus,
    pub context: TaskContext,
    memory: MemorySet,
    trap_ppn: PhysPageNum,
}
impl TaskControlBlock {
    pub fn new(elf: &[u8], id: usize) -> Self {
        let (memory, user_sp, entry) = MemorySet::from_elf(elf);
        let trap_ppn = memory.translate(VirtAddr(TRAP_CONTEXT).into()).unwrap().ppn();
        let (bottom, top) = kernel_stack_position(id);
        let kernel_token = {
            let mut kernel = KERNEL_SPACE.exclusive_access();
            kernel.insert_framed_area(bottom.into(), top.into(), MapPermission::R | MapPermission::W);
            kernel.token()
        };
        let result = Self {
            status: TaskStatus::Ready,
            context: TaskContext::goto_trap_return(top),
            memory,
            trap_ppn,
        };
        *result.get_trap_cx() = TrapContext::app_init_context(
            entry, user_sp, kernel_token, top, crate::trap::trap_handler as usize,
        );
        let entry_ppn = result.memory.translate(VirtAddr(entry).floor()).unwrap().ppn();
        println!("task {} entry={:#x} entry_ppn={:#x} satp={:#x}", id, entry, entry_ppn.0, result.token());
        result
    }
    pub fn token(&self) -> usize { self.memory.token() }
    pub fn get_trap_cx(&self) -> &'static mut TrapContext { self.trap_ppn.get_mut() }
}
