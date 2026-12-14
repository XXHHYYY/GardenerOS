pub fn get_num_app() -> usize {
    extern "C" { fn _num_app(); }
    unsafe { (_num_app as *const usize).read_volatile() }
}

pub fn get_app_data(app_id: usize) -> &'static [u8] {
    extern "C" { fn _num_app(); }
    assert!(app_id < get_num_app());
    unsafe {
        let table = _num_app as *const usize;
        let start = table.add(app_id + 1).read_volatile();
        let end = table.add(app_id + 2).read_volatile();
        core::slice::from_raw_parts(start as *const u8, end - start)
    }
}
