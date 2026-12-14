use riscv::register::time;
use crate::config::CLOCK_FREQ;

pub fn get_time_ms() -> usize { time::read() / (CLOCK_FREQ / 1000) }
pub fn set_next_trigger() { crate::sbi::set_timer(time::read() + CLOCK_FREQ / 100); }
