mod context;

pub use context::TrapContext;

use core::arch::global_asm;
use core::sync::atomic::{AtomicUsize, Ordering};

use riscv::register::{
    scause::{self, Exception, Interrupt, Trap},
    sie,
    stval,
    stvec::{self, TrapMode},
};

use crate::syscall::syscall;
use crate::task::{
    current_task_id,
    exit_current_and_run_next,
    suspend_current_and_run_next,
};
use crate::timer::{get_time_ms, set_next_trigger};

global_asm!(include_str!("trap.S"));

static TIMER_COUNT: AtomicUsize = AtomicUsize::new(0);

pub fn init() {
    extern "C" {
        fn __alltraps();
    }

    unsafe {
        stvec::write(
            __alltraps as *const () as usize,
            TrapMode::Direct,
        );
    }
}

pub fn enable_timer_interrupt() {
    unsafe {
        sie::set_stimer();
    }
}

#[no_mangle]
pub fn trap_handler(
    context: &mut TrapContext,
) -> &mut TrapContext {
    let cause = scause::read();
    let value = stval::read();

    match cause.cause() {
        Trap::Exception(Exception::UserEnvCall) => {
            context.sepc += 4;

            context.x[10] = syscall(
                context.x[17],
                [
                    context.x[10],
                    context.x[11],
                    context.x[12],
                ],
            ) as usize;
        }

        Trap::Interrupt(Interrupt::SupervisorTimer) => {
            set_next_trigger();

            let count =
                TIMER_COUNT.fetch_add(1, Ordering::Relaxed) + 1;

            // 只打印前10次，减少输出干扰
            if count <= 10 {
                println!(
                    "[timer] tick={} task={} time={}ms",
                    count,
                    current_task_id(),
                    get_time_ms()
                );
            }

            suspend_current_and_run_next();
        }

        Trap::Exception(Exception::StoreFault)
        | Trap::Exception(Exception::StorePageFault) => {
            println!(
                "[kernel] task {} StoreFault: sepc={:#x}, stval={:#x}",
                current_task_id(),
                context.sepc,
                value
            );

            exit_current_and_run_next();
        }

        Trap::Exception(Exception::IllegalInstruction) => {
            println!(
                "[kernel] task {} IllegalInstruction: sepc={:#x}",
                current_task_id(),
                context.sepc
            );

            exit_current_and_run_next();
        }

        _ => {
            panic!(
                "Unsupported trap {:?}, stval={:#x}",
                cause.cause(),
                value
            );
        }
    }

    context
}
