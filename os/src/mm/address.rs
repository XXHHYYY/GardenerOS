use crate::config::{PAGE_SIZE, PAGE_SIZE_BITS};
use super::PageTableEntry;

#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Debug)]
pub struct PhysAddr(pub usize);
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Debug)]
pub struct VirtAddr(pub usize);
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Debug)]
pub struct PhysPageNum(pub usize);
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Debug)]
pub struct VirtPageNum(pub usize);

macro_rules! usize_conversion {
    ($($name:ident),*) => { $(
        impl From<usize> for $name {
            fn from(value: usize) -> Self { Self(value) }
        }
        impl From<$name> for usize {
            fn from(value: $name) -> Self { value.0 }
        }
    )* };
}
usize_conversion!(PhysAddr, VirtAddr, PhysPageNum, VirtPageNum);

macro_rules! address_conversion {
    ($addr:ident, $page:ident) => {
        impl $addr {
            pub fn floor(self) -> $page { $page(self.0 / PAGE_SIZE) }
            pub fn ceil(self) -> $page {
                $page(self.0 / PAGE_SIZE + usize::from(self.0 % PAGE_SIZE != 0))
            }
            pub fn page_offset(self) -> usize { self.0 & (PAGE_SIZE - 1) }
        }
        impl From<$addr> for $page {
            fn from(addr: $addr) -> Self {
                assert_eq!(addr.page_offset(), 0);
                addr.floor()
            }
        }
        impl From<$page> for $addr {
            fn from(page: $page) -> Self { Self(page.0 << PAGE_SIZE_BITS) }
        }
    };
}
address_conversion!(PhysAddr, PhysPageNum);
address_conversion!(VirtAddr, VirtPageNum);

impl VirtPageNum {
    pub fn indexes(self) -> [usize; 3] {
        [(self.0 >> 18) & 511, (self.0 >> 9) & 511, self.0 & 511]
    }
}

impl PhysPageNum {
    // 内核恒等映射使物理页可直接访问
    pub fn get_pte_array(self) -> &'static mut [PageTableEntry; 512] {
        unsafe { &mut *((self.0 << PAGE_SIZE_BITS) as *mut [PageTableEntry; 512]) }
    }
    pub fn get_bytes_array(self) -> &'static mut [u8; PAGE_SIZE] {
        unsafe { &mut *((self.0 << PAGE_SIZE_BITS) as *mut [u8; PAGE_SIZE]) }
    }
    pub fn get_mut<T>(self) -> &'static mut T {
        unsafe { &mut *((self.0 << PAGE_SIZE_BITS) as *mut T) }
    }
}
