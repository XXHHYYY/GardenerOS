use riscv::register::sstatus::{self, Sstatus};

#[repr(C)]
pub struct TrapContext {
    pub x: [usize; 32],
    pub sstatus: Sstatus,
    pub sepc: usize,
    pub kernel_satp: usize,
    pub kernel_sp: usize,
    pub trap_handler: usize,
}
impl TrapContext {
    pub fn app_init_context(entry: usize, sp: usize, kernel_satp: usize,
        kernel_sp: usize, trap_handler: usize) -> Self {
        unsafe {
            sstatus::clear_sie();
            sstatus::set_spp(sstatus::SPP::User);
            sstatus::set_spie();
        }
        let mut context = Self {
            x: [0; 32], sstatus: sstatus::read(), sepc: entry,
            kernel_satp, kernel_sp, trap_handler,
        };
        context.x[2] = sp;
        context
    }
}
