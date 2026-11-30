mod context;
mod switch;
mod task;

pub use context::TaskContext;

use core::cell::RefCell;

use lazy_static::lazy_static;

use crate::config::MAX_APP_NUM;
use crate::loader::{get_num_app, init_app_cx};

use switch::__switch;
use task::{TaskControlBlock, TaskStatus};

struct TaskManager {
    num_app: usize,
    inner: RefCell<TaskManagerInner>,
}

struct TaskManagerInner {
    tasks: [TaskControlBlock; MAX_APP_NUM],
    current_task: usize,
}

unsafe impl Sync for TaskManager {}

lazy_static! {
    static ref TASK_MANAGER: TaskManager = {
        let num_app = get_num_app();

        assert!(
            num_app > 0 && num_app <= MAX_APP_NUM
        );

        let mut tasks = [
            TaskControlBlock {
                task_cx_ptr: 0,
                task_status: TaskStatus::UnInit,
            };
            MAX_APP_NUM
        ];

        for app_id in 0..num_app {
            tasks[app_id].task_cx_ptr =
                init_app_cx(app_id);

            tasks[app_id].task_status =
                TaskStatus::Ready;
        }

        TaskManager {
            num_app,
            inner: RefCell::new(TaskManagerInner {
                tasks,
                current_task: 0,
            }),
        }
    };
}

impl TaskManager {
    fn run_first_task(&self) -> ! {
        {
            let mut inner = self.inner.borrow_mut();

            inner.current_task = 0;
            inner.tasks[0].task_status =
                TaskStatus::Running;
        }

        println!("[kernel] run task 0");

        // 无活动借用时取得上下文字段的原始指针
        let next_ptr = unsafe {
            core::ptr::addr_of!(
                (*self.inner.as_ptr())
                    .tasks[0]
                    .task_cx_ptr
            )
        };

        let mut unused = 0usize;

        unsafe {
            __switch(
                &mut unused as *mut usize,
                next_ptr,
            );
        }

        panic!("First task returned unexpectedly");
    }

    fn current_task_id(&self) -> usize {
        self.inner.borrow().current_task
    }

    fn mark_current_suspended(&self) {
        let mut inner = self.inner.borrow_mut();
        let current = inner.current_task;

        inner.tasks[current].task_status =
            TaskStatus::Ready;
    }

    fn mark_current_exited(&self) {
        let mut inner = self.inner.borrow_mut();
        let current = inner.current_task;

        inner.tasks[current].task_status =
            TaskStatus::Exited;
    }

    fn run_next_task(&self) {
        let selected = {
            let mut inner = self.inner.borrow_mut();
            let current = inner.current_task;

            let next = (1..=self.num_app)
                .map(|offset| {
                    (current + offset) % self.num_app
                })
                .find(|&id| {
                    inner.tasks[id].task_status
                        == TaskStatus::Ready
                });

            if let Some(next) = next {
                inner.tasks[next].task_status =
                    TaskStatus::Running;

                inner.current_task = next;

                Some((current, next))
            } else {
                None
            }
        };

        let (current, next) = match selected {
            Some(pair) => pair,

            None => {
                println!(
                    "[kernel] All applications completed!"
                );

                crate::sbi::shutdown();
            }
        };

        // 只有当前任务可运行时，继续执行自身
        if current == next {
            return;
        }

        println!(
            "[kernel] switch {} -> {}",
            current,
            next
        );

        let (current_ptr, next_ptr) = unsafe {
            let inner = self.inner.as_ptr();

            (
                core::ptr::addr_of_mut!(
                    (*inner).tasks[current].task_cx_ptr
                ),
                core::ptr::addr_of!(
                    (*inner).tasks[next].task_cx_ptr
                ),
            )
        };

        unsafe {
            __switch(current_ptr, next_ptr);
        }
    }
}

pub fn run_first_task() -> ! {
    TASK_MANAGER.run_first_task()
}

pub fn current_task_id() -> usize {
    TASK_MANAGER.current_task_id()
}

pub fn suspend_current_and_run_next() {
    TASK_MANAGER.mark_current_suspended();
    TASK_MANAGER.run_next_task();
}

pub fn exit_current_and_run_next() -> ! {
    TASK_MANAGER.mark_current_exited();
    TASK_MANAGER.run_next_task();

    panic!("Exited task resumed unexpectedly");
}
