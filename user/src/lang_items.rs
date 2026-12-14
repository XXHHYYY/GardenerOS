use core::panic::PanicInfo;
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("[user panic] {}", info);
    crate::exit(-1);
    loop { core::hint::spin_loop(); }
}
