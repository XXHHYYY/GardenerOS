mod context;
mod switch;
mod task;

pub use context::TaskContext;
use alloc::vec::Vec;
use lazy_static::lazy_static;
use crate::config::MAX_APP_NUM;
use crate::loader::{get_app_data, get_num_app};
use crate::sync::UPSafeCell;
use crate::trap::TrapContext;
use switch::__switch;
use task::{TaskControlBlock, TaskStatus};

struct TaskManagerInner {
    tasks: Vec<TaskControlBlock>,
    current: usize,
}
struct TaskManager { inner: UPSafeCell<TaskManagerInner> }

lazy_static! {
    static ref TASK_MANAGER: TaskManager = {
        let count = get_num_app();
        assert!(count > 0 && count <= MAX_APP_NUM);
        println!("[kernel] num_app = {}", count);
        let mut tasks = Vec::with_capacity(count);
        for id in 0..count {
            tasks.push(TaskControlBlock::new(get_app_data(id), id));
        }
        // 用户应用的同一入口虚拟页应映射不同物理页
        let tokens: Vec<usize> = tasks.iter().map(|task| task.token()).collect();
        for i in 0..count {
            for j in 0..i { assert_ne!(tokens[i], tokens[j]); }
        }
        unsafe { core::arch::asm!("sfence.vma", "fence.i"); }
        TaskManager { inner: unsafe { UPSafeCell::new(TaskManagerInner { tasks, current: 0 }) } }
    };
}

pub fn current_task_id() -> usize {
    TASK_MANAGER.inner.exclusive_access().current
}
pub fn current_user_token() -> usize {
    let inner = TASK_MANAGER.inner.exclusive_access();
    inner.tasks[inner.current].token()
}
pub fn current_trap_cx() -> &'static mut TrapContext {
    let inner = TASK_MANAGER.inner.exclusive_access();
    inner.tasks[inner.current].get_trap_cx()
}
pub fn run_first_task() -> ! {
    let next = {
        let mut inner = TASK_MANAGER.inner.exclusive_access();
        inner.tasks[0].status = TaskStatus::Running;
        &inner.tasks[0].context as *const TaskContext
    };
    let mut unused = TaskContext::zero_init();
    unsafe { __switch(&mut unused, next); }
    panic!("First task returned");
}
fn schedule(status: TaskStatus) {
    let selected = {
        let mut inner = TASK_MANAGER.inner.exclusive_access();
        let current = inner.current;
        inner.tasks[current].status = status;
        let count = inner.tasks.len();
        let next = (1..=count).map(|n| (current + n) % count)
            .find(|&id| inner.tasks[id].status == TaskStatus::Ready);
        next.map(|next| {
            inner.tasks[next].status = TaskStatus::Running;
            inner.current = next;
            let old_ptr = &mut inner.tasks[current].context as *mut TaskContext;
            let next_ptr = &inner.tasks[next].context as *const TaskContext;
            (current, next, old_ptr, next_ptr)
        })
    };
    if let Some((current, next, old_ptr, next_ptr)) = selected {
        if current != next {
            unsafe { __switch(old_ptr, next_ptr); }
        }
    } else {
        println!("[kernel] All applications completed!");
        crate::sbi::shutdown();
    }
}
pub fn suspend_current_and_run_next() { schedule(TaskStatus::Ready); }
pub fn exit_current_and_run_next() -> ! {
    schedule(TaskStatus::Exited);
    panic!("Exited task resumed");
}
