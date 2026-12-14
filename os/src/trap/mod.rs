mod context;
pub use context::TrapContext;

use core::arch::{asm, global_asm};
use core::sync::atomic::{AtomicUsize, Ordering};
use riscv::register::{scause::{self, Exception, Interrupt, Trap}, sie,
    stval, stvec::{self, TrapMode}};
use crate::config::{TRAMPOLINE, TRAP_CONTEXT};
use crate::task::{current_task_id, current_trap_cx, current_user_token,
    exit_current_and_run_next, suspend_current_and_run_next};
use crate::timer::set_next_trigger;

global_asm!(include_str!("trap.S"));
static TICKS: AtomicUsize = AtomicUsize::new(0);

pub fn init() { set_kernel_trap_entry(); }
fn set_kernel_trap_entry() {
    unsafe { stvec::write(trap_from_kernel as usize, TrapMode::Direct); }
}
pub fn enable_timer_interrupt() { unsafe { sie::set_stimer(); } }

#[no_mangle]
pub fn trap_handler() -> ! {
    set_kernel_trap_entry();
    let cause = scause::read().cause();
    let value = stval::read();
    match cause {
        Trap::Exception(Exception::UserEnvCall) => {
            let (id, args) = {
                let context = current_trap_cx();
                context.sepc += 4;
                (context.x[17], [context.x[10], context.x[11], context.x[12]])
            };
            let result = crate::syscall::syscall(id, args);
            current_trap_cx().x[10] = result as usize;
        }
        Trap::Interrupt(Interrupt::SupervisorTimer) => {
            set_next_trigger();
            let n = TICKS.fetch_add(1, Ordering::Relaxed) + 1;
            if n <= 5 { println!("[timer] tick={} task={}", n, current_task_id()); }
            suspend_current_and_run_next();
        }
        Trap::Exception(Exception::StoreFault)
        | Trap::Exception(Exception::StorePageFault)
        | Trap::Exception(Exception::LoadFault)
        | Trap::Exception(Exception::LoadPageFault)
        | Trap::Exception(Exception::InstructionFault)
        | Trap::Exception(Exception::InstructionPageFault)
        | Trap::Exception(Exception::IllegalInstruction) => {
            println!("[kernel] task {} {:?}, sepc={:#x}, stval={:#x}",
                current_task_id(), cause, current_trap_cx().sepc, value);
            exit_current_and_run_next();
        }
        _ => panic!("Unsupported trap {:?}, stval={:#x}", cause, value),
    }
    trap_return()
}

#[no_mangle]
pub fn trap_return() -> ! {
    unsafe { stvec::write(TRAMPOLINE, TrapMode::Direct); }
    let token = current_user_token();
    extern "C" { fn __alltraps(); fn __restore(); }
    let restore = TRAMPOLINE + (__restore as usize - __alltraps as usize);
    unsafe {
        asm!("fence.i", "jr {restore}", restore = in(reg) restore,
            in("a0") TRAP_CONTEXT, in("a1") token, options(noreturn));
    }
}

#[no_mangle]
pub fn trap_from_kernel() -> ! {
    panic!("Kernel trap: {:?}, stval={:#x}, sepc={:#x}",
        scause::read().cause(), stval::read(), riscv::register::sepc::read());
}
