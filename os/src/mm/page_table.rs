use alloc::{vec, vec::Vec};
use bitflags::bitflags;
use crate::config::PAGE_SIZE;
use super::{frame_alloc, FrameTracker, PhysPageNum, VirtPageNum};

bitflags! {
    pub struct PTEFlags: u8 {
        const V = 1 << 0;
        const R = 1 << 1;
        const W = 1 << 2;
        const X = 1 << 3;
        const U = 1 << 4;
        const G = 1 << 5;
        const A = 1 << 6;
        const D = 1 << 7;
    }
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct PageTableEntry { pub bits: usize }
impl PageTableEntry {
    pub fn new(ppn: PhysPageNum, flags: PTEFlags) -> Self {
        Self { bits: (ppn.0 << 10) | flags.bits as usize }
    }
    pub fn ppn(self) -> PhysPageNum {
        PhysPageNum((self.bits >> 10) & ((1usize << 44) - 1))
    }
    pub fn flags(self) -> PTEFlags {
        PTEFlags::from_bits_truncate(self.bits as u8)
    }
    pub fn is_valid(self) -> bool { self.flags().contains(PTEFlags::V) }
    pub fn writable(self) -> bool { self.flags().contains(PTEFlags::W) }
    pub fn executable(self) -> bool { self.flags().contains(PTEFlags::X) }
}

pub struct PageTable {
    root_ppn: PhysPageNum,
    frames: Vec<FrameTracker>,
}
impl PageTable {
    pub fn new() -> Self {
        let root = frame_alloc().expect("No page-table frame");
        Self { root_ppn: root.ppn, frames: vec![root] }
    }
    pub fn from_token(token: usize) -> Self {
        Self {
            root_ppn: PhysPageNum(token & ((1usize << 44) - 1)),
            frames: Vec::new(),
        }
    }
    fn find_pte(&self, vpn: VirtPageNum) -> Option<&'static mut PageTableEntry> {
        let mut ppn = self.root_ppn;
        for (level, index) in vpn.indexes().into_iter().enumerate() {
            let pte = &mut ppn.get_pte_array()[index];
            if level == 2 { return Some(pte); }
            if !pte.is_valid() { return None; }
            assert!(!pte.flags().intersects(PTEFlags::R | PTEFlags::X));
            ppn = pte.ppn();
        }
        None
    }
    pub fn map(&mut self, vpn: VirtPageNum, ppn: PhysPageNum, flags: PTEFlags) {
        let mut current = self.root_ppn;
        for (level, index) in vpn.indexes().into_iter().enumerate() {
            let pte = &mut current.get_pte_array()[index];
            if level == 2 {
                assert!(!pte.is_valid(), "Duplicate mapping");
                *pte = PageTableEntry::new(ppn,
                    flags | PTEFlags::V | PTEFlags::A | PTEFlags::D);
                return;
            }
            if !pte.is_valid() {
                let frame = frame_alloc().expect("No intermediate page-table frame");
                *pte = PageTableEntry::new(frame.ppn, PTEFlags::V);
                self.frames.push(frame);
            }
            current = pte.ppn();
        }
    }
    pub fn unmap(&mut self, vpn: VirtPageNum) {
        let pte = self.find_pte(vpn).expect("Missing page table");
        assert!(pte.is_valid());
        *pte = PageTableEntry { bits: 0 };
    }
    pub fn translate(&self, vpn: VirtPageNum) -> Option<PageTableEntry> {
        self.find_pte(vpn).filter(|pte| pte.is_valid()).map(|pte| *pte)
    }
    pub fn token(&self) -> usize { (8usize << 60) | self.root_ppn.0 }
}

// 将用户缓冲区逐页转换为内核可访问的物理内存片段
pub fn translated_byte_buffer(
    token: usize, ptr: *const u8, len: usize,
) -> Option<Vec<&'static [u8]>> {
    let table = PageTable::from_token(token);
    let mut start = ptr as usize;
    let end = start.checked_add(len)?;
    if end > (1usize << 38) { return None; }
    let mut buffers = Vec::new();
    while start < end {
        let pte = table.translate(VirtPageNum(start / PAGE_SIZE))?;
        if !pte.flags().contains(PTEFlags::U | PTEFlags::R) { return None; }
        let offset = start % PAGE_SIZE;
        let size = (PAGE_SIZE - offset).min(end - start);
        buffers.push(&pte.ppn().get_bytes_array()[offset..offset + size]);
        start += size;
    }
    Some(buffers)
}

pub fn page_table_test() {
    let mut table = PageTable::new();
    let frame = frame_alloc().unwrap();
    let vpn = VirtPageNum(0x12345);
    table.map(vpn, frame.ppn, PTEFlags::R | PTEFlags::W);
    assert_eq!(table.translate(vpn).unwrap().ppn(), frame.ppn);
    table.unmap(vpn);
    assert!(table.translate(vpn).is_none());
    println!("page_table_test passed!");
}
