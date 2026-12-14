use buddy_system_allocator::LockedHeap;
use crate::config::KERNEL_HEAP_SIZE;

#[global_allocator]
static HEAP_ALLOCATOR: LockedHeap = LockedHeap::empty();

#[repr(align(4096))]
struct HeapSpace([u8; KERNEL_HEAP_SIZE]);
static mut HEAP_SPACE: HeapSpace = HeapSpace([0; KERNEL_HEAP_SIZE]);

pub fn init_heap() {
    unsafe {
        HEAP_ALLOCATOR.lock().init(
            core::ptr::addr_of_mut!(HEAP_SPACE) as usize,
            KERNEL_HEAP_SIZE,
        );
    }
}

#[alloc_error_handler]
fn handle_alloc_error(layout: core::alloc::Layout) -> ! {
    panic!("Heap allocation error: {:?}", layout);
}

pub fn heap_test() {
    use alloc::{boxed::Box, vec::Vec};
    extern "C" { fn sbss(); fn ebss(); }
    let range = sbss as usize..ebss as usize;
    let value = Box::new(5usize);
    assert_eq!(*value, 5);
    assert!(range.contains(&(value.as_ref() as *const usize as usize)));
    drop(value);
    let values: Vec<usize> = (0..500).collect();
    for i in 0..500 { assert_eq!(values[i], i); }
    assert!(range.contains(&(values.as_ptr() as usize)));
    drop(values);
    println!("heap_test passed!");
}
