use core::arch::asm;
use core::cell::UnsafeCell;

use crate::config::*;
use crate::task::TaskContext;
use crate::trap::TrapContext;

#[repr(align(4096))]
struct KernelStack {
    data: UnsafeCell<[u8; KERNEL_STACK_SIZE]>,
}

#[repr(align(4096))]
struct UserStack {
    data: UnsafeCell<[u8; USER_STACK_SIZE]>,
}

// 单hart环境下，由当前任务独占自己的栈
unsafe impl Sync for KernelStack {}
unsafe impl Sync for UserStack {}

impl KernelStack {
    const fn new() -> Self {
        Self {
            data: UnsafeCell::new([0; KERNEL_STACK_SIZE]),
        }
    }

    fn get_sp(&self) -> usize {
        self.data.get() as usize + KERNEL_STACK_SIZE
    }

    fn push_context(
        &self,
        trap_context: TrapContext,
        task_context: TaskContext,
    ) -> usize {
        let trap_address =
            self.get_sp() - core::mem::size_of::<TrapContext>();

        let task_address =
            trap_address - core::mem::size_of::<TaskContext>();

        unsafe {
            (trap_address as *mut TrapContext)
                .write(trap_context);

            (task_address as *mut TaskContext)
                .write(task_context);
        }

        task_address
    }
}

impl UserStack {
    const fn new() -> Self {
        Self {
            data: UnsafeCell::new([0; USER_STACK_SIZE]),
        }
    }

    fn get_bottom(&self) -> usize {
        self.data.get() as usize
    }

    fn get_sp(&self) -> usize {
        self.get_bottom() + USER_STACK_SIZE
    }
}

static KERNEL_STACK: [KernelStack; MAX_APP_NUM] =
    [const { KernelStack::new() }; MAX_APP_NUM];

static USER_STACK: [UserStack; MAX_APP_NUM] =
    [const { UserStack::new() }; MAX_APP_NUM];

pub fn get_base_i(app_id: usize) -> usize {
    APP_BASE_ADDRESS + app_id * APP_SIZE_LIMIT
}

pub fn get_num_app() -> usize {
    extern "C" {
        fn _num_app();
    }

    unsafe {
        (_num_app as *const () as *const usize)
            .read_volatile()
    }
}

pub fn load_apps() {
    extern "C" {
        fn _num_app();
        fn ekernel();
    }

    let num_app = get_num_app();

    assert!(
        num_app > 0 && num_app <= MAX_APP_NUM,
        "Invalid application count"
    );

    assert!(
        ekernel as *const () as usize <= APP_BASE_ADDRESS,
        "Kernel overlaps application area"
    );

    let num_app_ptr =
        _num_app as *const () as *const usize;

    let app_start = unsafe {
        core::slice::from_raw_parts(
            num_app_ptr.add(1),
            num_app + 1,
        )
    };

    println!("[kernel] num_app = {}", num_app);

    for app_id in 0..num_app {
        let base = get_base_i(app_id);

        let size = app_start[app_id + 1]
            .checked_sub(app_start[app_id])
            .expect("Invalid application boundaries");

        assert!(
            size <= APP_SIZE_LIMIT,
            "Application is too large"
        );

        unsafe {
            // 清空各自的应用区域
            for address in base..base + APP_SIZE_LIMIT {
                (address as *mut u8).write_volatile(0);
            }

            let source = core::slice::from_raw_parts(
                app_start[app_id] as *const u8,
                size,
            );

            let destination =
                core::slice::from_raw_parts_mut(
                    base as *mut u8,
                    size,
                );

            destination.copy_from_slice(source);
        }

        println!(
            "[kernel] app_{} -> {:#x}, size={:#x}",
            app_id,
            base,
            size
        );
    }

    // 所有应用复制完成后刷新指令缓存
    unsafe {
        asm!("fence.i");
    }
}

pub fn init_app_cx(app_id: usize) -> usize {
    assert!(app_id < get_num_app());

    let trap_context = TrapContext::app_init_context(
        get_base_i(app_id),
        USER_STACK[app_id].get_sp(),
    );

    KERNEL_STACK[app_id].push_context(
        trap_context,
        TaskContext::goto_restore(),
    )
}

pub fn is_user_buffer(
    app_id: usize,
    start: usize,
    len: usize,
) -> bool {
    if app_id >= get_num_app() {
        return false;
    }

    let end = match start.checked_add(len) {
        Some(end) => end,
        None => return false,
    };

    let base = get_base_i(app_id);

    let in_app =
        start >= base && end <= base + APP_SIZE_LIMIT;

    let in_stack =
        start >= USER_STACK[app_id].get_bottom()
            && end <= USER_STACK[app_id].get_sp();

    in_app || in_stack
}
