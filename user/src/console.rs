use core::fmt::{self, Write};
struct Stdout;
impl Write for Stdout {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        if crate::write(1, text.as_bytes()) < 0 { return Err(fmt::Error); }
        Ok(())
    }
}
pub fn print(args: fmt::Arguments<'_>) { Stdout.write_fmt(args).unwrap(); }
#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => { $crate::console::print(format_args!($($arg)*)) };
}
#[macro_export]
macro_rules! println {
    () => { $crate::print!("\n") };
    ($fmt:literal $(, $($arg:tt)+)?) => {
        $crate::console::print(format_args!(concat!($fmt, "\n") $(, $($arg)+)?))
    };
}
