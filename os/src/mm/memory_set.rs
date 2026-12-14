use alloc::{collections::BTreeMap, vec::Vec};
use bitflags::bitflags;
use core::arch::asm;
use lazy_static::lazy_static;
use riscv::register::satp;

use crate::config::*;
use crate::sync::UPSafeCell;
use super::{frame_alloc, FrameTracker, PageTable, PageTableEntry,
    PhysAddr, PTEFlags, VirtAddr, VirtPageNum};

extern "C" {
    fn stext(); fn etext(); fn srodata(); fn erodata();
    fn sdata(); fn edata(); fn sbss_with_stack(); fn ebss();
    fn ekernel(); fn strampoline();
}

bitflags! {
    pub struct MapPermission: u8 {
        const R = 1 << 1;
        const W = 1 << 2;
        const X = 1 << 3;
        const U = 1 << 4;
    }
}
#[derive(Copy, Clone)]
pub enum MapType { Identical, Framed }

pub struct MapArea {
    start: VirtPageNum,
    end: VirtPageNum,
    frames: BTreeMap<VirtPageNum, FrameTracker>,
    map_type: MapType,
    permission: MapPermission,
}
impl MapArea {
    fn new(start: VirtAddr, end: VirtAddr, map_type: MapType, permission: MapPermission) -> Self {
        assert!(start <= end);
        Self { start: start.floor(), end: end.ceil(), frames: BTreeMap::new(), map_type, permission }
    }
    fn map(&mut self, table: &mut PageTable) {
        for value in self.start.0..self.end.0 {
            let vpn = VirtPageNum(value);
            let ppn = match self.map_type {
                MapType::Identical => super::PhysPageNum(value),
                MapType::Framed => {
                    let frame = frame_alloc().expect("No data frame");
                    let ppn = frame.ppn;
                    self.frames.insert(vpn, frame);
                    ppn
                }
            };
            table.map(vpn, ppn, PTEFlags::from_bits(self.permission.bits).unwrap());
        }
    }
}

pub struct MemorySet {
    page_table: PageTable,
    areas: Vec<MapArea>,
}
impl MemorySet {
    fn new_bare() -> Self { Self { page_table: PageTable::new(), areas: Vec::new() } }
    pub fn token(&self) -> usize { self.page_table.token() }
    pub fn translate(&self, vpn: VirtPageNum) -> Option<PageTableEntry> { self.page_table.translate(vpn) }
    fn push(&mut self, mut area: MapArea) {
        area.map(&mut self.page_table);
        self.areas.push(area);
    }
    pub fn insert_framed_area(&mut self, start: VirtAddr, end: VirtAddr, permission: MapPermission) {
        self.push(MapArea::new(start, end, MapType::Framed, permission));
    }
    fn map_trampoline(&mut self) {
        self.page_table.map(VirtAddr(TRAMPOLINE).into(),
            PhysAddr(strampoline as usize).into(), PTEFlags::R | PTEFlags::X);
    }
    pub fn activate(&self) {
        unsafe { satp::write(self.token()); asm!("sfence.vma"); }
    }
    pub fn new_kernel() -> Self {
        let mut memory = Self::new_bare();
        memory.map_trampoline();
        let regions = [
            (stext as usize, etext as usize, MapPermission::R | MapPermission::X),
            (srodata as usize, erodata as usize, MapPermission::R),
            (sdata as usize, edata as usize, MapPermission::R | MapPermission::W),
            (sbss_with_stack as usize, ebss as usize, MapPermission::R | MapPermission::W),
            (ekernel as usize, MEMORY_END, MapPermission::R | MapPermission::W),
        ];
        for (start, end, permission) in regions {
            println!("kernel map [{:#x}, {:#x}) {:?}", start, end, permission);
            memory.push(MapArea::new(start.into(), end.into(), MapType::Identical, permission));
        }
        memory
    }
    fn copy_data(&self, mut address: usize, mut data: &[u8]) {
        while !data.is_empty() {
            let offset = address % PAGE_SIZE;
            let count = (PAGE_SIZE - offset).min(data.len());
            let page = self.translate(VirtPageNum(address / PAGE_SIZE)).unwrap().ppn();
            page.get_bytes_array()[offset..offset + count].copy_from_slice(&data[..count]);
            address += count;
            data = &data[count..];
        }
    }
    pub fn from_elf(data: &[u8]) -> (Self, usize, usize) {
        let elf = xmas_elf::ElfFile::new(data).expect("Invalid ELF");
        let mut memory = Self::new_bare();
        memory.map_trampoline();
        let mut max_end = 0usize;
        for index in 0..elf.header.pt2.ph_count() {
            let ph = elf.program_header(index).unwrap();
            if ph.get_type().unwrap() != xmas_elf::program::Type::Load || ph.mem_size() == 0 { continue; }
            let start = ph.virtual_addr() as usize;
            let end = start.checked_add(ph.mem_size() as usize).unwrap();
            assert!(end < (1usize << 38));
            assert!(ph.file_size() <= ph.mem_size());
            let mut permission = MapPermission::U;
            if ph.flags().is_read() { permission |= MapPermission::R; }
            if ph.flags().is_write() { permission |= MapPermission::W; }
            if ph.flags().is_execute() { permission |= MapPermission::X; }
            memory.insert_framed_area(start.into(), end.into(), permission);
            let offset = ph.offset() as usize;
            memory.copy_data(start, &data[offset..offset + ph.file_size() as usize]);
            max_end = max_end.max(VirtAddr(end).ceil().0 * PAGE_SIZE);
        }
        // 用户栈下留一页不映射的保护页
        let stack_bottom = max_end + PAGE_SIZE;
        let stack_top = stack_bottom + USER_STACK_SIZE;
        memory.insert_framed_area(stack_bottom.into(), stack_top.into(),
            MapPermission::R | MapPermission::W | MapPermission::U);
        memory.insert_framed_area(TRAP_CONTEXT.into(), TRAMPOLINE.into(),
            MapPermission::R | MapPermission::W);
        (memory, stack_top, elf.header.pt2.entry_point() as usize)
    }
}

lazy_static! {
    pub static ref KERNEL_SPACE: UPSafeCell<MemorySet> = unsafe {
        UPSafeCell::new(MemorySet::new_kernel())
    };
}

pub fn remap_test() {
    let kernel = KERNEL_SPACE.exclusive_access();
    let text = VirtAddr(stext as usize).floor();
    let rodata = VirtAddr(srodata as usize).floor();
    let data = VirtAddr(sdata as usize).floor();
    assert!(!kernel.translate(text).unwrap().writable());
    assert!(!kernel.translate(rodata).unwrap().writable());
    assert!(!kernel.translate(data).unwrap().executable());
    println!("remap_test passed!");
}
