use alloc::vec::Vec;
use lazy_static::lazy_static;
use crate::config::MEMORY_END;
use crate::sync::UPSafeCell;
use super::{PhysAddr, PhysPageNum};

pub struct FrameTracker {
    pub ppn: PhysPageNum,
}
impl FrameTracker {
    fn new(ppn: PhysPageNum) -> Self {
        ppn.get_bytes_array().fill(0);
        Self { ppn }
    }
}
impl Drop for FrameTracker {
    fn drop(&mut self) {
        FRAME_ALLOCATOR.exclusive_access().dealloc(self.ppn);
    }
}

struct StackFrameAllocator {
    start: usize,
    current: usize,
    end: usize,
    recycled: Vec<usize>,
}
impl StackFrameAllocator {
    fn alloc(&mut self) -> Option<PhysPageNum> {
        if let Some(ppn) = self.recycled.pop() {
            Some(PhysPageNum(ppn))
        } else if self.current < self.end {
            let result = self.current;
            self.current += 1;
            Some(PhysPageNum(result))
        } else {
            None
        }
    }
    fn dealloc(&mut self, ppn: PhysPageNum) {
        assert!(ppn.0 >= self.start && ppn.0 < self.current);
        assert!(!self.recycled.contains(&ppn.0), "Double free");
        self.recycled.push(ppn.0);
    }
}

lazy_static! {
    static ref FRAME_ALLOCATOR: UPSafeCell<StackFrameAllocator> = unsafe {
        UPSafeCell::new(StackFrameAllocator {
            start: 0, current: 0, end: 0, recycled: Vec::new(),
        })
    };
}

pub fn init_frame_allocator() {
    extern "C" { fn ekernel(); }
    let start = PhysAddr(ekernel as usize).ceil().0;
    let end = PhysAddr(MEMORY_END).floor().0;
    assert!(start < end, "No free physical memory");
    let mut allocator = FRAME_ALLOCATOR.exclusive_access();
    allocator.start = start;
    allocator.current = start;
    allocator.end = end;
    println!("Physical frames: [{:#x}, {:#x}), count={}", start, end, end - start);
}

pub fn frame_alloc() -> Option<FrameTracker> {
    let ppn = FRAME_ALLOCATOR.exclusive_access().alloc();
    ppn.map(FrameTracker::new)
}

pub fn frame_allocator_test() {
    let mut frames = Vec::new();
    for _ in 0..5 {
        let frame = frame_alloc().unwrap();
        println!("alloc PPN={:#x}", frame.ppn.0);
        frames.push(frame);
    }
    let old: Vec<usize> = frames.iter().map(|f| f.ppn.0).collect();
    frames.clear();
    for _ in 0..5 {
        let frame = frame_alloc().unwrap();
        assert!(old.contains(&frame.ppn.0));
        assert!(frame.ppn.get_bytes_array().iter().all(|&b| b == 0));
        println!("reuse PPN={:#x}", frame.ppn.0);
        frames.push(frame);
    }
    drop(frames);
    println!("frame_allocator_test passed!");
}
