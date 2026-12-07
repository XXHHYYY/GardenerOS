use riscv::register::sstatus::{self, Sstatus};

#[repr(C)]
pub struct TrapContext {
    pub x: [usize; 32],
    pub sstatus: Sstatus,
    pub sepc: usize,
}

impl TrapContext {
    pub fn set_sp(&mut self, sp: usize) {
        self.x[2] = sp;
    }

    pub fn app_init_context(
        entry: usize,
        sp: usize,
    ) -> Self {
        unsafe {
            // 内核初始化时关闭S态中断
            sstatus::clear_sie();

            // sret后进入用户态，并恢复中断使能
            sstatus::set_spp(sstatus::SPP::User);
            sstatus::set_spie();
        }

        let mut context = Self {
            x: [0; 32],
            sstatus: sstatus::read(),
            sepc: entry,
        };

        context.set_sp(sp);

        context
    }
}
