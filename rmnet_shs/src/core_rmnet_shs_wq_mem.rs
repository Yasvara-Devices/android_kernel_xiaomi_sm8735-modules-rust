// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_shs_wq_mem
// Source: qcom/opensource/datarmnet-ext/shs/rmnet_shs_wq_mem.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut DATARMNETe4c5563cdb: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    #[unsafe(no_mangle)]
    pub static mut DATARMNET63c47f3c37: [DATARMNET33582f7450; 8] = [unsafe { core::mem::zeroed() }; 8];
    #[unsafe(no_mangle)]
    pub static mut DATARMNET22b4032799: [DATARMNETf44cda1bf2; 100] = [unsafe { core::mem::zeroed() }; 100];
    #[unsafe(no_mangle)]
    pub static mut DATARMNETb0d78d576f: [DATARMNET3a84fbfeae; 100] = [unsafe { core::mem::zeroed() }; 100];
    #[unsafe(no_mangle)]
    pub static mut DATARMNET3d25ff4ef4: [DATARMNETc13d990bf1; 30] = [unsafe { core::mem::zeroed() }; 30];
    #[unsafe(no_mangle)]
    pub static mut DATARMNET2fdef9da24: [DATARMNET26737fb11e; 30] = [unsafe { core::mem::zeroed() }; 30];
    #[unsafe(no_mangle)]
    pub static mut DATARMNETf46265286b: [DATARMNET57ccbe14f3; 40] = [unsafe { core::mem::zeroed() }; 40];
    #[unsafe(no_mangle)]
    pub static mut DATARMNET6c23f11e81: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (DATARMNET6c23f11e81))) as *mut list_head);
__init.prev = (((&raw mut (DATARMNET6c23f11e81))) as *mut list_head);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETf91b305f4e: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (DATARMNETf91b305f4e))) as *mut list_head);
__init.prev = (((&raw mut (DATARMNETf91b305f4e))) as *mut list_head);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNETe46ae760db: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (DATARMNETe46ae760db))) as *mut list_head);
__init.prev = (((&raw mut (DATARMNETe46ae760db))) as *mut list_head);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET3208cd0982: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (DATARMNET3208cd0982))) as *mut list_head);
__init.prev = (((&raw mut (DATARMNET3208cd0982))) as *mut list_head);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET922b4752e2: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (DATARMNET922b4752e2))) as *mut list_head);
__init.prev = (((&raw mut (DATARMNET922b4752e2))) as *mut list_head);
__init } };
    #[unsafe(no_mangle)]
    pub static mut DATARMNET410036d5ac: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    #[unsafe(no_mangle)]
    pub static mut DATARMNET19c47a9f3a: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    #[unsafe(no_mangle)]
    pub static mut DATARMNET22e796eff3: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    #[unsafe(no_mangle)]
    pub static mut DATARMNET9b8000d2a7: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    #[unsafe(no_mangle)]
    pub static mut DATARMNET835a28686c: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    #[unsafe(no_mangle)]
    pub static mut DATARMNET67d31dc40a: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    pub static DATARMNETfa4e968e7d: vm_operations_struct = unsafe { { let mut __init: vm_operations_struct = core::mem::zeroed();
__init.close = Some(DATARMNET0f6b7f3f93);
__init.open = Some(DATARMNET6069bf201a);
__init.fault = Some(DATARMNET9efe8a3d18);
__init } };
    pub static DATARMNETe9c0626068: vm_operations_struct = unsafe { { let mut __init: vm_operations_struct = core::mem::zeroed();
__init.close = Some(DATARMNET0f6b7f3f93);
__init.open = Some(DATARMNET6069bf201a);
__init.fault = Some(DATARMNETd005aa7157);
__init } };
    pub static DATARMNET9a89317a86: vm_operations_struct = unsafe { { let mut __init: vm_operations_struct = core::mem::zeroed();
__init.close = Some(DATARMNET0f6b7f3f93);
__init.open = Some(DATARMNET6069bf201a);
__init.fault = Some(DATARMNETb3a7180954);
__init } };
    pub static DATARMNET5462c2ce60: vm_operations_struct = unsafe { { let mut __init: vm_operations_struct = core::mem::zeroed();
__init.close = Some(DATARMNET0f6b7f3f93);
__init.open = Some(DATARMNET6069bf201a);
__init.fault = Some(DATARMNETe35719979c);
__init } };
    pub static DATARMNET523167fa26: vm_operations_struct = unsafe { { let mut __init: vm_operations_struct = core::mem::zeroed();
__init.close = Some(DATARMNET0f6b7f3f93);
__init.open = Some(DATARMNET6069bf201a);
__init.fault = Some(DATARMNET1ab1f570f2);
__init } };
    pub static DATARMNET41944cc550: vm_operations_struct = unsafe { { let mut __init: vm_operations_struct = core::mem::zeroed();
__init.close = Some(DATARMNET0f6b7f3f93);
__init.open = Some(DATARMNET6069bf201a);
__init.fault = Some(DATARMNETe421c4e1db);
__init } };
    pub static DATARMNET668485bd14: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_mmap = Some(DATARMNET54418f934d);
__init.proc_open = Some(DATARMNET33a80d3bf7);
__init.proc_release = Some(DATARMNETcfbc4f0c39);
__init.proc_read = Some(DATARMNETaf2aa1d70f);
__init.proc_write = Some(DATARMNET4761dcd3fd);
__init } };
    pub static DATARMNETe84fbaa6af: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_mmap = Some(DATARMNETc55748448d);
__init.proc_open = Some(DATARMNET0935e3beb9);
__init.proc_release = Some(DATARMNET2a9f67714f);
__init.proc_read = Some(DATARMNETaf2aa1d70f);
__init.proc_write = Some(DATARMNET4761dcd3fd);
__init } };
    pub static DATARMNET8fe5f892a8: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_mmap = Some(DATARMNET43c6d751a2);
__init.proc_open = Some(DATARMNETfbd34e70a2);
__init.proc_release = Some(DATARMNET968bc5b80d);
__init.proc_read = Some(DATARMNETaf2aa1d70f);
__init.proc_write = Some(DATARMNET4761dcd3fd);
__init } };
    pub static DATARMNET0104d40d4b: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_mmap = Some(DATARMNET7cc042bdf3);
__init.proc_open = Some(DATARMNET57bcb932f3);
__init.proc_release = Some(DATARMNET59b415aded);
__init.proc_read = Some(DATARMNETaf2aa1d70f);
__init.proc_write = Some(DATARMNET4761dcd3fd);
__init } };
    pub static DATARMNETddcdf7bd4e: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_mmap = Some(DATARMNET150e284e90);
__init.proc_open = Some(DATARMNET601894f27b);
__init.proc_release = Some(DATARMNET794d7587bd);
__init.proc_read = Some(DATARMNETaf2aa1d70f);
__init.proc_write = Some(DATARMNET4761dcd3fd);
__init } };
    pub static DATARMNET6eb63d9ad0: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_mmap = Some(DATARMNET444e2eb654);
__init.proc_open = Some(DATARMNETb9d10d8cc0);
__init.proc_release = Some(DATARMNET18464ea5e3);
__init.proc_read = Some(DATARMNETaf2aa1d70f);
__init.proc_write = Some(DATARMNET4761dcd3fd);
__init } };
}
pub use __globals::DATARMNETe4c5563cdb;
pub use __globals::DATARMNET63c47f3c37;
pub use __globals::DATARMNET22b4032799;
pub use __globals::DATARMNETb0d78d576f;
pub use __globals::DATARMNET3d25ff4ef4;
pub use __globals::DATARMNET2fdef9da24;
pub use __globals::DATARMNETf46265286b;
pub use __globals::DATARMNET6c23f11e81;
pub use __globals::DATARMNETf91b305f4e;
pub use __globals::DATARMNETe46ae760db;
pub use __globals::DATARMNET3208cd0982;
pub use __globals::DATARMNET922b4752e2;
pub use __globals::DATARMNET410036d5ac;
pub use __globals::DATARMNET19c47a9f3a;
pub use __globals::DATARMNET22e796eff3;
pub use __globals::DATARMNET9b8000d2a7;
pub use __globals::DATARMNET835a28686c;
pub use __globals::DATARMNET67d31dc40a;
use __globals::DATARMNETfa4e968e7d;
use __globals::DATARMNETe9c0626068;
use __globals::DATARMNET9a89317a86;
use __globals::DATARMNET5462c2ce60;
use __globals::DATARMNET523167fa26;
use __globals::DATARMNET41944cc550;
use __globals::DATARMNET668485bd14;
use __globals::DATARMNETe84fbaa6af;
use __globals::DATARMNET8fe5f892a8;
use __globals::DATARMNET0104d40d4b;
use __globals::DATARMNETddcdf7bd4e;
use __globals::DATARMNET6eb63d9ad0;

// source line 36
unsafe extern "C" fn DATARMNET6069bf201a(mut vma: *mut vm_area_struct) {
    return;
}

// source line 37
unsafe extern "C" fn DATARMNET0f6b7f3f93(mut vma: *mut vm_area_struct) {
    return;
}

// source line 38
unsafe extern "C" fn DATARMNET9efe8a3d18(mut DATARMNETca901b4e1f: *mut vm_fault) -> u32 {
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNET6bf538fa23();
    if !(DATARMNET410036d5ac).is_null() {
        DATARMNET54338da2ff = (((*((*(DATARMNETca901b4e1f)).vma)).vm_private_data) as *mut DATARMNETa41d4c4a12);
        if !((*(DATARMNET54338da2ff)).data).is_null() {
            page = { let mut __idx: u64 = { let __a: u64 = (((((*(DATARMNET54338da2ff)).data) as u64)).wrapping_sub(((549755813888 as u64)).wrapping_neg())); let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut __addr: u64 = (((18446744068340842496 as u64)).wrapping_add(((__idx).wrapping_mul((64u64)))));
((__addr) as *mut page) };
            get_page(page);
            (*(DATARMNETca901b4e1f)).page = page;
        } else {
            DATARMNETaea4c85748();
            return (((64 as i32)) as u32);
        }
    } else {
        DATARMNETaea4c85748();
        return (((64 as i32)) as u32);
    }
    DATARMNETaea4c85748();
    return (0 as u32);
}

// source line 46
unsafe extern "C" fn DATARMNETd005aa7157(mut DATARMNETca901b4e1f: *mut vm_fault) -> u32 {
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNET6bf538fa23();
    if !(DATARMNET19c47a9f3a).is_null() {
        DATARMNET54338da2ff = (((*((*(DATARMNETca901b4e1f)).vma)).vm_private_data) as *mut DATARMNETa41d4c4a12);
        if !((*(DATARMNET54338da2ff)).data).is_null() {
            page = { let mut __idx: u64 = { let __a: u64 = (((((*(DATARMNET54338da2ff)).data) as u64)).wrapping_sub(((549755813888 as u64)).wrapping_neg())); let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut __addr: u64 = (((18446744068340842496 as u64)).wrapping_add(((__idx).wrapping_mul((64u64)))));
((__addr) as *mut page) };
            get_page(page);
            (*(DATARMNETca901b4e1f)).page = page;
        } else {
            DATARMNETaea4c85748();
            return (((64 as i32)) as u32);
        }
    } else {
        DATARMNETaea4c85748();
        return (((64 as i32)) as u32);
    }
    DATARMNETaea4c85748();
    return (0 as u32);
}

// source line 53
unsafe extern "C" fn DATARMNETb3a7180954(mut DATARMNETca901b4e1f: *mut vm_fault) -> u32 {
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNET6bf538fa23();
    if !(DATARMNET22e796eff3).is_null() {
        DATARMNET54338da2ff = (((*((*(DATARMNETca901b4e1f)).vma)).vm_private_data) as *mut DATARMNETa41d4c4a12);
        if !((*(DATARMNET54338da2ff)).data).is_null() {
            page = { let mut __idx: u64 = { let __a: u64 = (((((*(DATARMNET54338da2ff)).data) as u64)).wrapping_sub(((549755813888 as u64)).wrapping_neg())); let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut __addr: u64 = (((18446744068340842496 as u64)).wrapping_add(((__idx).wrapping_mul((64u64)))));
((__addr) as *mut page) };
            get_page(page);
            (*(DATARMNETca901b4e1f)).page = page;
        } else {
            DATARMNETaea4c85748();
            return (((64 as i32)) as u32);
        }
    } else {
        DATARMNETaea4c85748();
        return (((64 as i32)) as u32);
    }
    DATARMNETaea4c85748();
    return (0 as u32);
}

// source line 61
unsafe extern "C" fn DATARMNETe35719979c(mut DATARMNETca901b4e1f: *mut vm_fault) -> u32 {
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNET6bf538fa23();
    if !(DATARMNET9b8000d2a7).is_null() {
        DATARMNET54338da2ff = (((*((*(DATARMNETca901b4e1f)).vma)).vm_private_data) as *mut DATARMNETa41d4c4a12);
        if !((*(DATARMNET54338da2ff)).data).is_null() {
            page = { let mut __idx: u64 = { let __a: u64 = (((((*(DATARMNET54338da2ff)).data) as u64)).wrapping_sub(((549755813888 as u64)).wrapping_neg())); let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut __addr: u64 = (((18446744068340842496 as u64)).wrapping_add(((__idx).wrapping_mul((64u64)))));
((__addr) as *mut page) };
            get_page(page);
            (*(DATARMNETca901b4e1f)).page = page;
        } else {
            DATARMNETaea4c85748();
            return (((64 as i32)) as u32);
        }
    } else {
        DATARMNETaea4c85748();
        return (((64 as i32)) as u32);
    }
    DATARMNETaea4c85748();
    return (0 as u32);
}

// source line 68
unsafe extern "C" fn DATARMNET1ab1f570f2(mut DATARMNETca901b4e1f: *mut vm_fault) -> u32 {
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNET6bf538fa23();
    if !(DATARMNET835a28686c).is_null() {
        DATARMNET54338da2ff = (((*((*(DATARMNETca901b4e1f)).vma)).vm_private_data) as *mut DATARMNETa41d4c4a12);
        if !((*(DATARMNET54338da2ff)).data).is_null() {
            page = { let mut __idx: u64 = { let __a: u64 = (((((*(DATARMNET54338da2ff)).data) as u64)).wrapping_sub(((549755813888 as u64)).wrapping_neg())); let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut __addr: u64 = (((18446744068340842496 as u64)).wrapping_add(((__idx).wrapping_mul((64u64)))));
((__addr) as *mut page) };
            get_page(page);
            (*(DATARMNETca901b4e1f)).page = page;
        } else {
            DATARMNETaea4c85748();
            return (((64 as i32)) as u32);
        }
    } else {
        DATARMNETaea4c85748();
        return (((64 as i32)) as u32);
    }
    DATARMNETaea4c85748();
    return (0 as u32);
}

// source line 76
unsafe extern "C" fn DATARMNETe421c4e1db(mut DATARMNETca901b4e1f: *mut vm_fault) -> u32 {
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNET6bf538fa23();
    if !(DATARMNET67d31dc40a).is_null() {
        DATARMNET54338da2ff = (((*((*(DATARMNETca901b4e1f)).vma)).vm_private_data) as *mut DATARMNETa41d4c4a12);
        if !((*(DATARMNET54338da2ff)).data).is_null() {
            page = { let mut __idx: u64 = { let __a: u64 = (((((*(DATARMNET54338da2ff)).data) as u64)).wrapping_sub(((549755813888 as u64)).wrapping_neg())); let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut __addr: u64 = (((18446744068340842496 as u64)).wrapping_add(((__idx).wrapping_mul((64u64)))));
((__addr) as *mut page) };
            get_page(page);
            (*(DATARMNETca901b4e1f)).page = page;
        } else {
            DATARMNETaea4c85748();
            return (((64 as i32)) as u32);
        }
    } else {
        DATARMNETaea4c85748();
        return (((64 as i32)) as u32);
    }
    DATARMNETaea4c85748();
    return (0 as u32);
}

// source line 95
unsafe extern "C" fn DATARMNET54418f934d(mut DATARMNET3cc114dce0: *mut file, mut vma: *mut vm_area_struct) -> i32 {
    (*(vma)).vm_ops = (((&raw const (DATARMNETfa4e968e7d))) as *const vm_operations_struct);
    vm_flags_set(vma, (67371008 as u64));
    (*(vma)).vm_private_data = (*(DATARMNET3cc114dce0)).private_data;
    return (0 as i32);
}

// source line 98
unsafe extern "C" fn DATARMNETc55748448d(mut DATARMNET3cc114dce0: *mut file, mut vma: *mut vm_area_struct) -> i32 {
    (*(vma)).vm_ops = (((&raw const (DATARMNETe9c0626068))) as *const vm_operations_struct);
    vm_flags_set(vma, (67371008 as u64));
    (*(vma)).vm_private_data = (*(DATARMNET3cc114dce0)).private_data;
    return (0 as i32);
}

// source line 102
unsafe extern "C" fn DATARMNET43c6d751a2(mut DATARMNET3cc114dce0: *mut file, mut vma: *mut vm_area_struct) -> i32 {
    (*(vma)).vm_ops = (((&raw const (DATARMNET9a89317a86))) as *const vm_operations_struct);
    vm_flags_set(vma, (67371008 as u64));
    (*(vma)).vm_private_data = (*(DATARMNET3cc114dce0)).private_data;
    return (0 as i32);
}

// source line 105
unsafe extern "C" fn DATARMNET7cc042bdf3(mut DATARMNET3cc114dce0: *mut file, mut vma: *mut vm_area_struct) -> i32 {
    (*(vma)).vm_ops = (((&raw const (DATARMNET5462c2ce60))) as *const vm_operations_struct);
    vm_flags_set(vma, (67371008 as u64));
    (*(vma)).vm_private_data = (*(DATARMNET3cc114dce0)).private_data;
    return (0 as i32);
}

// source line 108
unsafe extern "C" fn DATARMNET150e284e90(mut DATARMNET3cc114dce0: *mut file, mut vma: *mut vm_area_struct) -> i32 {
    (*(vma)).vm_ops = (((&raw const (DATARMNET523167fa26))) as *const vm_operations_struct);
    vm_flags_set(vma, (67371008 as u64));
    (*(vma)).vm_private_data = (*(DATARMNET3cc114dce0)).private_data;
    return (0 as i32);
}

// source line 112
unsafe extern "C" fn DATARMNET444e2eb654(mut DATARMNET3cc114dce0: *mut file, mut vma: *mut vm_area_struct) -> i32 {
    (*(vma)).vm_ops = (((&raw const (DATARMNET41944cc550))) as *const vm_operations_struct);
    vm_flags_set(vma, (67371008 as u64));
    (*(vma)).vm_private_data = (*(DATARMNET3cc114dce0)).private_data;
    return (0 as i32);
}

// source line 115
unsafe extern "C" fn DATARMNET33a80d3bf7(mut inode: *mut inode, mut DATARMNET3cc114dce0: *mut file) -> i32 {
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: u64 = 0 as u64;
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_DATARMNET1d7e728ddf: {
        {
        }
        DATARMNET6bf538fa23();
        if (!(!(DATARMNET410036d5ac).is_null())) {
            DATARMNET54338da2ff = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETa41d4c4a12);
            if (!(!(DATARMNET54338da2ff).is_null())) {
                break '__lbl_DATARMNET1d7e728ddf;
            }
            (*(DATARMNET54338da2ff)).data = (({ { let mut _res__1: u64 = 0 as u64;
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = get_zeroed_page_noprof((2080 as u32));
    {
    }
} else {
    _res__1 = get_zeroed_page_noprof((2080 as u32));
}
_res__1 } }) as *mut u8);
            if (!(!((*(DATARMNET54338da2ff)).data).is_null())) {
                kfree(((DATARMNET54338da2ff) as *const core::ffi::c_void));
                break '__lbl_DATARMNET1d7e728ddf;
            }
            DATARMNET410036d5ac = DATARMNET54338da2ff;
            refcount_set((((&raw mut (*(DATARMNET410036d5ac)).refcnt)) as *mut refcount_struct), (1 as i32));
            {
            }
        } else {
            refcount_inc((((&raw mut (*(DATARMNET410036d5ac)).refcnt)) as *mut refcount_struct));
        }
        (*(DATARMNET3cc114dce0)).private_data = ((DATARMNET410036d5ac) as *mut core::ffi::c_void);
        DATARMNETaea4c85748();
        {
        }
        return (0 as i32);
    } // label: DATARMNET1d7e728ddf
    DATARMNETaea4c85748();
    {
    }
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 134
unsafe extern "C" fn DATARMNET0935e3beb9(mut inode: *mut inode, mut DATARMNET3cc114dce0: *mut file) -> i32 {
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: u64 = 0 as u64;
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_DATARMNET1d7e728ddf: {
        {
        }
        DATARMNET6bf538fa23();
        if (!(!(DATARMNET19c47a9f3a).is_null())) {
            DATARMNET54338da2ff = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETa41d4c4a12);
            if (!(!(DATARMNET54338da2ff).is_null())) {
                break '__lbl_DATARMNET1d7e728ddf;
            }
            (*(DATARMNET54338da2ff)).data = (({ { let mut _res__1: u64 = 0 as u64;
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = get_zeroed_page_noprof((2080 as u32));
    {
    }
} else {
    _res__1 = get_zeroed_page_noprof((2080 as u32));
}
_res__1 } }) as *mut u8);
            if (!(!((*(DATARMNET54338da2ff)).data).is_null())) {
                kfree(((DATARMNET54338da2ff) as *const core::ffi::c_void));
                break '__lbl_DATARMNET1d7e728ddf;
            }
            DATARMNET19c47a9f3a = DATARMNET54338da2ff;
            refcount_set((((&raw mut (*(DATARMNET19c47a9f3a)).refcnt)) as *mut refcount_struct), (1 as i32));
            {
            }
        } else {
            refcount_inc((((&raw mut (*(DATARMNET19c47a9f3a)).refcnt)) as *mut refcount_struct));
        }
        (*(DATARMNET3cc114dce0)).private_data = ((DATARMNET19c47a9f3a) as *mut core::ffi::c_void);
        DATARMNETaea4c85748();
        return (0 as i32);
    } // label: DATARMNET1d7e728ddf
    DATARMNETaea4c85748();
    {
    }
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 151
unsafe extern "C" fn DATARMNETfbd34e70a2(mut inode: *mut inode, mut DATARMNET3cc114dce0: *mut file) -> i32 {
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: u64 = 0 as u64;
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_DATARMNET1d7e728ddf: {
        {
        }
        DATARMNET6bf538fa23();
        if (!(!(DATARMNET22e796eff3).is_null())) {
            DATARMNET54338da2ff = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETa41d4c4a12);
            if (!(!(DATARMNET54338da2ff).is_null())) {
                break '__lbl_DATARMNET1d7e728ddf;
            }
            (*(DATARMNET54338da2ff)).data = (({ { let mut _res__1: u64 = 0 as u64;
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = get_zeroed_page_noprof((2080 as u32));
    {
    }
} else {
    _res__1 = get_zeroed_page_noprof((2080 as u32));
}
_res__1 } }) as *mut u8);
            if (!(!((*(DATARMNET54338da2ff)).data).is_null())) {
                kfree(((DATARMNET54338da2ff) as *const core::ffi::c_void));
                break '__lbl_DATARMNET1d7e728ddf;
            }
            DATARMNET22e796eff3 = DATARMNET54338da2ff;
            refcount_set((((&raw mut (*(DATARMNET22e796eff3)).refcnt)) as *mut refcount_struct), (1 as i32));
            {
            }
        } else {
            refcount_inc((((&raw mut (*(DATARMNET22e796eff3)).refcnt)) as *mut refcount_struct));
        }
        (*(DATARMNET3cc114dce0)).private_data = ((DATARMNET22e796eff3) as *mut core::ffi::c_void);
        DATARMNETaea4c85748();
        return (0 as i32);
    } // label: DATARMNET1d7e728ddf
    DATARMNETaea4c85748();
    {
    }
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 168
unsafe extern "C" fn DATARMNET57bcb932f3(mut inode: *mut inode, mut DATARMNET3cc114dce0: *mut file) -> i32 {
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: u64 = 0 as u64;
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_DATARMNET1d7e728ddf: {
        {
        }
        DATARMNET6bf538fa23();
        if (!(!(DATARMNET9b8000d2a7).is_null())) {
            DATARMNET54338da2ff = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETa41d4c4a12);
            if (!(!(DATARMNET54338da2ff).is_null())) {
                break '__lbl_DATARMNET1d7e728ddf;
            }
            (*(DATARMNET54338da2ff)).data = (({ { let mut _res__1: u64 = 0 as u64;
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = get_zeroed_page_noprof((2080 as u32));
    {
    }
} else {
    _res__1 = get_zeroed_page_noprof((2080 as u32));
}
_res__1 } }) as *mut u8);
            if (!(!((*(DATARMNET54338da2ff)).data).is_null())) {
                kfree(((DATARMNET54338da2ff) as *const core::ffi::c_void));
                break '__lbl_DATARMNET1d7e728ddf;
            }
            DATARMNET9b8000d2a7 = DATARMNET54338da2ff;
            refcount_set((((&raw mut (*(DATARMNET9b8000d2a7)).refcnt)) as *mut refcount_struct), (1 as i32));
            {
            }
        } else {
            refcount_inc((((&raw mut (*(DATARMNET9b8000d2a7)).refcnt)) as *mut refcount_struct));
        }
        (*(DATARMNET3cc114dce0)).private_data = ((DATARMNET9b8000d2a7) as *mut core::ffi::c_void);
        DATARMNETaea4c85748();
        return (0 as i32);
    } // label: DATARMNET1d7e728ddf
    DATARMNETaea4c85748();
    {
    }
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 185
unsafe extern "C" fn DATARMNET601894f27b(mut inode: *mut inode, mut DATARMNET3cc114dce0: *mut file) -> i32 {
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: u64 = 0 as u64;
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_DATARMNET1d7e728ddf: {
        {
        }
        DATARMNET6bf538fa23();
        if (!(!(DATARMNET835a28686c).is_null())) {
            DATARMNET54338da2ff = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETa41d4c4a12);
            if (!(!(DATARMNET54338da2ff).is_null())) {
                break '__lbl_DATARMNET1d7e728ddf;
            }
            (*(DATARMNET54338da2ff)).data = (({ { let mut _res__1: u64 = 0 as u64;
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = get_zeroed_page_noprof((2080 as u32));
    {
    }
} else {
    _res__1 = get_zeroed_page_noprof((2080 as u32));
}
_res__1 } }) as *mut u8);
            if (!(!((*(DATARMNET54338da2ff)).data).is_null())) {
                kfree(((DATARMNET54338da2ff) as *const core::ffi::c_void));
                break '__lbl_DATARMNET1d7e728ddf;
            }
            DATARMNET835a28686c = DATARMNET54338da2ff;
            refcount_set((((&raw mut (*(DATARMNET835a28686c)).refcnt)) as *mut refcount_struct), (1 as i32));
            {
            }
        } else {
            refcount_inc((((&raw mut (*(DATARMNET835a28686c)).refcnt)) as *mut refcount_struct));
        }
        (*(DATARMNET3cc114dce0)).private_data = ((DATARMNET835a28686c) as *mut core::ffi::c_void);
        DATARMNETaea4c85748();
        return (0 as i32);
    } // label: DATARMNET1d7e728ddf
    DATARMNETaea4c85748();
    {
    }
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 202
unsafe extern "C" fn DATARMNETb9d10d8cc0(mut inode: *mut inode, mut DATARMNET3cc114dce0: *mut file) -> i32 {
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: u64 = 0 as u64;
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_DATARMNET1d7e728ddf: {
        {
        }
        DATARMNET6bf538fa23();
        if (!(!(DATARMNET67d31dc40a).is_null())) {
            DATARMNET54338da2ff = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETa41d4c4a12);
            if (!(!(DATARMNET54338da2ff).is_null())) {
                break '__lbl_DATARMNET1d7e728ddf;
            }
            (*(DATARMNET54338da2ff)).data = (({ { let mut _res__1: u64 = 0 as u64;
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = get_zeroed_page_noprof((2080 as u32));
    {
    }
} else {
    _res__1 = get_zeroed_page_noprof((2080 as u32));
}
_res__1 } }) as *mut u8);
            if (!(!((*(DATARMNET54338da2ff)).data).is_null())) {
                kfree(((DATARMNET54338da2ff) as *const core::ffi::c_void));
                break '__lbl_DATARMNET1d7e728ddf;
            }
            DATARMNET67d31dc40a = DATARMNET54338da2ff;
            refcount_set((((&raw mut (*(DATARMNET67d31dc40a)).refcnt)) as *mut refcount_struct), (1 as i32));
            {
            }
        } else {
            refcount_inc((((&raw mut (*(DATARMNET67d31dc40a)).refcnt)) as *mut refcount_struct));
        }
        (*(DATARMNET3cc114dce0)).private_data = ((DATARMNET67d31dc40a) as *mut core::ffi::c_void);
        DATARMNETaea4c85748();
        return (0 as i32);
    } // label: DATARMNET1d7e728ddf
    DATARMNETaea4c85748();
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 218
unsafe extern "C" fn DATARMNETaf2aa1d70f(mut DATARMNET3cc114dce0: *mut file, mut buf: *mut u8, mut len: u64, mut DATARMNET6396f657b3: *mut i64) -> i64 {
    return (0 as i64);
}

// source line 220
unsafe extern "C" fn DATARMNET4761dcd3fd(mut DATARMNET3cc114dce0: *mut file, mut buf: *const u8, mut len: u64, mut DATARMNET6396f657b3: *mut i64) -> i64 {
    return ((len) as i64);
}

// source line 221
unsafe extern "C" fn DATARMNETcfbc4f0c39(mut inode: *mut inode, mut DATARMNET3cc114dce0: *mut file) -> i32 {
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    {
    }
    DATARMNET6bf538fa23();
    if !(DATARMNET410036d5ac).is_null() {
        DATARMNET54338da2ff = (((*(DATARMNET3cc114dce0)).private_data) as *mut DATARMNETa41d4c4a12);
        if ((refcount_read((((((&raw mut (*(DATARMNET54338da2ff)).refcnt)) as *mut refcount_struct)) as *const refcount_struct))) <= ((((1 as i32)) as u32))) {
            free_pages((((*(DATARMNET54338da2ff)).data) as u64), (0 as u32));
            kfree(((DATARMNET54338da2ff) as *const core::ffi::c_void));
            DATARMNET410036d5ac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
            (*(DATARMNET3cc114dce0)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        } else {
            refcount_dec((((&raw mut (*(DATARMNET54338da2ff)).refcnt)) as *mut refcount_struct));
        }
    }
    DATARMNETaea4c85748();
    return (0 as i32);
}

// source line 230
unsafe extern "C" fn DATARMNET2a9f67714f(mut inode: *mut inode, mut DATARMNET3cc114dce0: *mut file) -> i32 {
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    {
    }
    DATARMNET6bf538fa23();
    if !(DATARMNET19c47a9f3a).is_null() {
        DATARMNET54338da2ff = (((*(DATARMNET3cc114dce0)).private_data) as *mut DATARMNETa41d4c4a12);
        if ((refcount_read((((((&raw mut (*(DATARMNET54338da2ff)).refcnt)) as *mut refcount_struct)) as *const refcount_struct))) <= ((((1 as i32)) as u32))) {
            free_pages((((*(DATARMNET54338da2ff)).data) as u64), (0 as u32));
            kfree(((DATARMNET54338da2ff) as *const core::ffi::c_void));
            DATARMNET19c47a9f3a = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
            (*(DATARMNET3cc114dce0)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        } else {
            refcount_dec((((&raw mut (*(DATARMNET54338da2ff)).refcnt)) as *mut refcount_struct));
        }
    }
    DATARMNETaea4c85748();
    return (0 as i32);
}

// source line 239
unsafe extern "C" fn DATARMNET968bc5b80d(mut inode: *mut inode, mut DATARMNET3cc114dce0: *mut file) -> i32 {
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    {
    }
    DATARMNET6bf538fa23();
    if !(DATARMNET22e796eff3).is_null() {
        DATARMNET54338da2ff = (((*(DATARMNET3cc114dce0)).private_data) as *mut DATARMNETa41d4c4a12);
        if ((refcount_read((((((&raw mut (*(DATARMNET54338da2ff)).refcnt)) as *mut refcount_struct)) as *const refcount_struct))) <= ((((1 as i32)) as u32))) {
            free_pages((((*(DATARMNET54338da2ff)).data) as u64), (0 as u32));
            kfree(((DATARMNET54338da2ff) as *const core::ffi::c_void));
            DATARMNET22e796eff3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
            (*(DATARMNET3cc114dce0)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        } else {
            refcount_dec((((&raw mut (*(DATARMNET54338da2ff)).refcnt)) as *mut refcount_struct));
        }
    }
    DATARMNETaea4c85748();
    return (0 as i32);
}

// source line 248
unsafe extern "C" fn DATARMNET59b415aded(mut inode: *mut inode, mut DATARMNET3cc114dce0: *mut file) -> i32 {
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    {
    }
    DATARMNET6bf538fa23();
    if !(DATARMNET9b8000d2a7).is_null() {
        DATARMNET54338da2ff = (((*(DATARMNET3cc114dce0)).private_data) as *mut DATARMNETa41d4c4a12);
        if ((refcount_read((((((&raw mut (*(DATARMNET54338da2ff)).refcnt)) as *mut refcount_struct)) as *const refcount_struct))) <= ((((1 as i32)) as u32))) {
            free_pages((((*(DATARMNET54338da2ff)).data) as u64), (0 as u32));
            kfree(((DATARMNET54338da2ff) as *const core::ffi::c_void));
            DATARMNET9b8000d2a7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
            (*(DATARMNET3cc114dce0)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        } else {
            refcount_dec((((&raw mut (*(DATARMNET54338da2ff)).refcnt)) as *mut refcount_struct));
        }
    }
    DATARMNETaea4c85748();
    return (0 as i32);
}

// source line 257
unsafe extern "C" fn DATARMNET794d7587bd(mut inode: *mut inode, mut DATARMNET3cc114dce0: *mut file) -> i32 {
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    {
    }
    DATARMNET6bf538fa23();
    if !(DATARMNET835a28686c).is_null() {
        DATARMNET54338da2ff = (((*(DATARMNET3cc114dce0)).private_data) as *mut DATARMNETa41d4c4a12);
        if ((refcount_read((((((&raw mut (*(DATARMNET54338da2ff)).refcnt)) as *mut refcount_struct)) as *const refcount_struct))) <= ((((1 as i32)) as u32))) {
            free_pages((((*(DATARMNET54338da2ff)).data) as u64), (0 as u32));
            kfree(((DATARMNET54338da2ff) as *const core::ffi::c_void));
            DATARMNET835a28686c = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
            (*(DATARMNET3cc114dce0)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        } else {
            refcount_dec((((&raw mut (*(DATARMNET54338da2ff)).refcnt)) as *mut refcount_struct));
        }
    }
    DATARMNETaea4c85748();
    return (0 as i32);
}

// source line 266
unsafe extern "C" fn DATARMNET18464ea5e3(mut inode: *mut inode, mut DATARMNET3cc114dce0: *mut file) -> i32 {
    let mut DATARMNET54338da2ff: *mut DATARMNETa41d4c4a12 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    {
    }
    DATARMNET6bf538fa23();
    if !(DATARMNET67d31dc40a).is_null() {
        DATARMNET54338da2ff = (((*(DATARMNET3cc114dce0)).private_data) as *mut DATARMNETa41d4c4a12);
        if ((refcount_read((((((&raw mut (*(DATARMNET54338da2ff)).refcnt)) as *mut refcount_struct)) as *const refcount_struct))) <= ((((1 as i32)) as u32))) {
            free_pages((((*(DATARMNET54338da2ff)).data) as u64), (0 as u32));
            kfree(((DATARMNET54338da2ff) as *const core::ffi::c_void));
            DATARMNET67d31dc40a = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
            (*(DATARMNET3cc114dce0)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        } else {
            refcount_dec((((&raw mut (*(DATARMNET54338da2ff)).refcnt)) as *mut refcount_struct));
        }
    }
    DATARMNETaea4c85748();
    return (0 as i32);
}

// source line 293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET28a80d526e(mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24, mut DATARMNETf0fb155a9c: *mut list_head) {
    let mut DATARMNET0f551e8a47: *mut DATARMNETa52c09a590 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa52c09a590);
    if (((!(!(DATARMNETd2a694d52a).is_null()))) || ((!(!(DATARMNETf0fb155a9c).is_null())))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    DATARMNET0f551e8a47 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((56u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((56u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETa52c09a590);
    if ((DATARMNET0f551e8a47) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa52c09a590))) {
        (*(DATARMNET0f551e8a47)).DATARMNET253a9fc708 = (*(DATARMNETd2a694d52a)).DATARMNET253a9fc708;
        (*(DATARMNET0f551e8a47)).DATARMNET42a992465f = (*(DATARMNETd2a694d52a)).DATARMNET7c894c2f8f;
        (*(DATARMNET0f551e8a47)).hash = (*(DATARMNETd2a694d52a)).hash;
        (*(DATARMNET0f551e8a47)).bif = (*(DATARMNETd2a694d52a)).bif;
        (*(DATARMNET0f551e8a47)).ack_thresh = (*(DATARMNETd2a694d52a)).ack_thresh;
        (*(DATARMNET0f551e8a47)).DATARMNET324c1a8f98 = (*(DATARMNETd2a694d52a)).DATARMNET324c1a8f98;
        (*(DATARMNET0f551e8a47)).DATARMNETbb80fccd97 = (*(DATARMNETd2a694d52a)).DATARMNETbb80fccd97;
        list_add((((&raw mut (*(DATARMNET0f551e8a47)).DATARMNET6f898987df)) as *mut list_head), DATARMNETf0fb155a9c);
    } else {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((19 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET3af54cd726(mut DATARMNETf0fb155a9c: *mut list_head) {
    let mut DATARMNET0f551e8a47: *mut DATARMNETa52c09a590 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa52c09a590);
    let mut DATARMNET7b34b7b5be: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(DATARMNETf0fb155a9c).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    {
        { { let __v: *mut list_head = (*(DATARMNETf0fb155a9c)).next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } }; }
            if !((!((list_is_head(((DATARMNET7b34b7b5be) as *const list_head), ((DATARMNETf0fb155a9c) as *const list_head))) != 0))) { break '__kf_loop_1; }
            DATARMNET0f551e8a47 = { {
}
(((((((DATARMNET7b34b7b5be) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETa52c09a590) };
            list_del_init((((&raw mut (*(DATARMNET0f551e8a47)).DATARMNET6f898987df)) as *mut list_head));
            kfree(((DATARMNET0f551e8a47) as *const core::ffi::c_void));
        }
    }
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET24e4475345(mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24, mut DATARMNETb436c3f30b: *mut list_head) {
    let mut DATARMNET4238158b2a: *mut DATARMNET09a412b1c6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET09a412b1c6);
    if (((!(!(DATARMNETd2a694d52a).is_null()))) || ((!(!(DATARMNETb436c3f30b).is_null())))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    DATARMNET4238158b2a = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNET09a412b1c6);
    if ((DATARMNET4238158b2a) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET09a412b1c6))) {
        (*(DATARMNET4238158b2a)).DATARMNET253a9fc708 = (*(DATARMNETd2a694d52a)).DATARMNET253a9fc708;
        (*(DATARMNET4238158b2a)).DATARMNET42a992465f = (*(DATARMNETd2a694d52a)).DATARMNET7c894c2f8f;
        (*(DATARMNET4238158b2a)).hash = (*(DATARMNETd2a694d52a)).hash;
        (*(DATARMNET4238158b2a)).DATARMNET324c1a8f98 = (*(DATARMNETd2a694d52a)).DATARMNET324c1a8f98;
        list_add((((&raw mut (*(DATARMNET4238158b2a)).DATARMNETd502c0412a)) as *mut list_head), DATARMNETb436c3f30b);
    } else {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((19 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}

// source line 324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETa1b141715b(mut DATARMNETb436c3f30b: *mut list_head) {
    let mut DATARMNET4238158b2a: *mut DATARMNET09a412b1c6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET09a412b1c6);
    let mut DATARMNET7b34b7b5be: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(DATARMNETb436c3f30b).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    {
        { { let __v: *mut list_head = (*(DATARMNETb436c3f30b)).next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } }; }
            if !((!((list_is_head(((DATARMNET7b34b7b5be) as *const list_head), ((DATARMNETb436c3f30b) as *const list_head))) != 0))) { break '__kf_loop_1; }
            DATARMNET4238158b2a = { {
}
(((((((DATARMNET7b34b7b5be) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET09a412b1c6) };
            list_del_init((((&raw mut (*(DATARMNET4238158b2a)).DATARMNETd502c0412a)) as *mut list_head));
            kfree(((DATARMNET4238158b2a) as *const core::ffi::c_void));
        }
    }
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETc6439e3d71(mut DATARMNET7bea4a06a6: *mut DATARMNETc8fdbf9c85, mut DATARMNETf632b170b1: *mut DATARMNET228056d4b7, mut __loc_DATARMNETe46ae760db: *mut list_head) {
    let mut DATARMNET264b01f4d5: u64 = 0 as u64;
    let mut DATARMNET53ce143c7e: u64 = (0 as u64);
    let mut DATARMNETace28a2c7f: *mut DATARMNET47a6995138 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET47a6995138);
    let mut flows: i32 = (0 as i32);
    if (((!(!(DATARMNETf632b170b1).is_null()))) || ((!(!(__loc_DATARMNETe46ae760db).is_null())))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    flows = ((*((((&raw mut (*(DATARMNET7bea4a06a6)).DATARMNET73464778dc)) as *mut DATARMNET228056d4b7)).wrapping_offset(((*(DATARMNETf632b170b1)).DATARMNET42a992465f) as isize))).flows;
    DATARMNET264b01f4d5 = (*((((&raw mut (DATARMNET713717107f))) as *mut u64)).wrapping_offset(((*(DATARMNETf632b170b1)).DATARMNET42a992465f) as isize));
    DATARMNET53ce143c7e = (*((((&raw mut (DATARMNET4793ed48af))) as *mut u64)).wrapping_offset(((*(DATARMNETf632b170b1)).DATARMNET42a992465f) as isize));
    DATARMNETace28a2c7f = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNET47a6995138);
    if ((DATARMNETace28a2c7f) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET47a6995138))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((19 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    (*(DATARMNETace28a2c7f)).DATARMNET42a992465f = (*(DATARMNETf632b170b1)).DATARMNET42a992465f;
    if ((flows) <= ((0 as i32))) {
        (*(DATARMNETace28a2c7f)).DATARMNET18b7a5b761 = DATARMNET264b01f4d5;
        (*(DATARMNETace28a2c7f)).DATARMNET4da6031170 = DATARMNET264b01f4d5;
        (*(DATARMNETace28a2c7f)).DATARMNET4df302dbd6 = (0 as u64);
        list_add((((&raw mut (*(DATARMNETace28a2c7f)).DATARMNET02523bfb57)) as *mut list_head), __loc_DATARMNETe46ae760db);
        return;
    }
    if (((*(DATARMNETf632b170b1)).DATARMNET324c1a8f98) < (DATARMNET264b01f4d5)) {
        (*(DATARMNETace28a2c7f)).DATARMNET18b7a5b761 = ((DATARMNET264b01f4d5).wrapping_sub((*(DATARMNETf632b170b1)).DATARMNET324c1a8f98));
    } else {
        (*(DATARMNETace28a2c7f)).DATARMNET18b7a5b761 = (0 as u64);
    }
    if (((*(DATARMNETf632b170b1)).DATARMNET253a9fc708) < (DATARMNET264b01f4d5)) {
        (*(DATARMNETace28a2c7f)).DATARMNET4da6031170 = ((DATARMNET264b01f4d5).wrapping_sub((*(DATARMNETf632b170b1)).DATARMNET253a9fc708));
    } else {
        (*(DATARMNETace28a2c7f)).DATARMNET4da6031170 = (0 as u64);
    }
    (*(DATARMNETace28a2c7f)).DATARMNET4df302dbd6 = (*(DATARMNETf632b170b1)).DATARMNETbb80fccd97;
    list_add((((&raw mut (*(DATARMNETace28a2c7f)).DATARMNET02523bfb57)) as *mut list_head), __loc_DATARMNETe46ae760db);
}

// source line 356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETb177316a15(mut __loc_DATARMNETe46ae760db: *mut list_head) {
    let mut DATARMNETace28a2c7f: *mut DATARMNET47a6995138 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET47a6995138);
    let mut DATARMNET7b34b7b5be: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(__loc_DATARMNETe46ae760db).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    {
        { { let __v: *mut list_head = (*(__loc_DATARMNETe46ae760db)).next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } }; }
            if !((!((list_is_head(((DATARMNET7b34b7b5be) as *const list_head), ((__loc_DATARMNETe46ae760db) as *const list_head))) != 0))) { break '__kf_loop_1; }
            DATARMNETace28a2c7f = { {
}
(((((((DATARMNET7b34b7b5be) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET47a6995138) };
            list_del_init((((&raw mut (*(DATARMNETace28a2c7f)).DATARMNET02523bfb57)) as *mut list_head));
            kfree(((DATARMNETace28a2c7f) as *const core::ffi::c_void));
        }
    }
}

// source line 362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET312b06829d(mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24, mut __loc_DATARMNET922b4752e2: *mut list_head) {
    let mut DATARMNET4af6567922: *mut DATARMNETe176be7f7c = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETe176be7f7c);
    if (((!(!(DATARMNETd2a694d52a).is_null()))) || ((!(!(__loc_DATARMNET922b4752e2).is_null())))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    DATARMNET4af6567922 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((144u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((144u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNETe176be7f7c);
    if ((((DATARMNET4af6567922) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETe176be7f7c)))) && ((((*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2))))) {
        (*(DATARMNET4af6567922)).DATARMNET253a9fc708 = (*(DATARMNETd2a694d52a)).DATARMNET253a9fc708;
        (*(DATARMNET4af6567922)).DATARMNET42a992465f = (*(DATARMNETd2a694d52a)).DATARMNET7c894c2f8f;
        (*(DATARMNET4af6567922)).hash = (*(DATARMNETd2a694d52a)).hash;
        (*(DATARMNET4af6567922)).DATARMNET324c1a8f98 = (*(DATARMNETd2a694d52a)).DATARMNET324c1a8f98;
        (*(DATARMNET4af6567922)).DATARMNETbb80fccd97 = (*(DATARMNETd2a694d52a)).DATARMNETbb80fccd97;
        (*(DATARMNET4af6567922)).trans_proto = (*(DATARMNETd2a694d52a)).DATARMNET1e9d25d9ff;
        (*(DATARMNET4af6567922)).mux_id = (*(DATARMNETd2a694d52a)).mux_id;
        (*(DATARMNET4af6567922)).DATARMNET95266642d1 = (*(DATARMNETd2a694d52a)).DATARMNET95266642d1;
        (*(DATARMNET4af6567922)).DATARMNET0d682bcb29 = (*(DATARMNETd2a694d52a)).DATARMNET0d682bcb29;
        (*(DATARMNET4af6567922)).DATARMNET20e8fc9db8 = (*(DATARMNETd2a694d52a)).DATARMNET20e8fc9db8;
        (*(DATARMNET4af6567922)).DATARMNETda8e8ae7ed = (*(DATARMNETd2a694d52a)).DATARMNET29c6349349;
        {
        }
        {
        }
        memcpy((((((&raw mut (*(DATARMNET4af6567922)).ip_hdr)) as *mut __anon_rec_15590cb3d75d)) as *mut core::ffi::c_void), (((((&raw mut (*((*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5)).ip_hdr)) as *mut __anon_rec_e2dea64e9a14)) as *const core::ffi::c_void), (40u64));
        memcpy((((((&raw mut (*(DATARMNET4af6567922)).DATARMNETe33b41dad9)) as *mut __anon_rec_d6aaabd05c3f)) as *mut core::ffi::c_void), (((((&raw mut (*((*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5)).DATARMNETe33b41dad9)) as *mut __anon_rec_ce8dfded6030)) as *const core::ffi::c_void), (20u64));
        list_add((((&raw mut (*(DATARMNET4af6567922)).DATARMNET7287946e7b)) as *mut list_head), __loc_DATARMNET922b4752e2);
    } else {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((19 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}

// source line 392
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET6f4b0915d3(mut DATARMNETd2a694d52a: *mut DATARMNET6c78e47d24, mut __loc_DATARMNET3208cd0982: *mut list_head) {
    let mut DATARMNETf02b2a5be7: *mut DATARMNET13c47d154e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET13c47d154e);
    if (((!(!(DATARMNETd2a694d52a).is_null()))) || ((!(!(__loc_DATARMNET3208cd0982).is_null())))) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    DATARMNETf02b2a5be7 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((144u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((144u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut DATARMNET13c47d154e);
    if ((((DATARMNETf02b2a5be7) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET13c47d154e)))) && ((((*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET63d7680df2))))) {
        (*(DATARMNETf02b2a5be7)).DATARMNET253a9fc708 = (*(DATARMNETd2a694d52a)).DATARMNET253a9fc708;
        (*(DATARMNETf02b2a5be7)).DATARMNET42a992465f = (*(DATARMNETd2a694d52a)).DATARMNET7c894c2f8f;
        (*(DATARMNETf02b2a5be7)).hash = (*(DATARMNETd2a694d52a)).hash;
        (*(DATARMNETf02b2a5be7)).DATARMNET324c1a8f98 = (*(DATARMNETd2a694d52a)).DATARMNET324c1a8f98;
        (*(DATARMNETf02b2a5be7)).DATARMNETbb80fccd97 = (*(DATARMNETd2a694d52a)).DATARMNETbb80fccd97;
        (*(DATARMNETf02b2a5be7)).trans_proto = (*(DATARMNETd2a694d52a)).DATARMNET1e9d25d9ff;
        (*(DATARMNETf02b2a5be7)).mux_id = (*(DATARMNETd2a694d52a)).mux_id;
        (*(DATARMNETf02b2a5be7)).DATARMNET95266642d1 = (*(DATARMNETd2a694d52a)).DATARMNET95266642d1;
        (*(DATARMNETf02b2a5be7)).DATARMNET0d682bcb29 = (*(DATARMNETd2a694d52a)).DATARMNET0d682bcb29;
        (*(DATARMNETf02b2a5be7)).DATARMNET20e8fc9db8 = (*(DATARMNETd2a694d52a)).DATARMNET20e8fc9db8;
        {
        }
        {
        }
        memcpy((((((&raw mut (*(DATARMNETf02b2a5be7)).ip_hdr)) as *mut __anon_rec_ef3011244141)) as *mut core::ffi::c_void), (((((&raw mut (*((*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5)).ip_hdr)) as *mut __anon_rec_e2dea64e9a14)) as *const core::ffi::c_void), (40u64));
        memcpy((((((&raw mut (*(DATARMNETf02b2a5be7)).DATARMNETe33b41dad9)) as *mut __anon_rec_44e45cc0775f)) as *mut core::ffi::c_void), (((((&raw mut (*((*(DATARMNETd2a694d52a)).DATARMNET63b1a086d5)).DATARMNETe33b41dad9)) as *mut __anon_rec_ce8dfded6030)) as *const core::ffi::c_void), (20u64));
        list_add((((&raw mut (*(DATARMNETf02b2a5be7)).DATARMNETec0e3cb8f0)) as *mut list_head), __loc_DATARMNET3208cd0982);
    } else {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((19 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}

// source line 420
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETf7730d41c1(mut __loc_DATARMNET922b4752e2: *mut list_head) {
    let mut DATARMNET4af6567922: *mut DATARMNET13c47d154e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET13c47d154e);
    let mut DATARMNET7b34b7b5be: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(__loc_DATARMNET922b4752e2).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    {
        { { let __v: *mut list_head = (*(__loc_DATARMNET922b4752e2)).next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } }; }
            if !((!((list_is_head(((DATARMNET7b34b7b5be) as *const list_head), ((__loc_DATARMNET922b4752e2) as *const list_head))) != 0))) { break '__kf_loop_1; }
            DATARMNET4af6567922 = { {
}
(((((((DATARMNET7b34b7b5be) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET13c47d154e) };
            list_del_init((((&raw mut (*(DATARMNET4af6567922)).DATARMNETec0e3cb8f0)) as *mut list_head));
            kfree(((DATARMNET4af6567922) as *const core::ffi::c_void));
        }
    }
}

// source line 426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETcc489fbbad(mut __loc_DATARMNET3208cd0982: *mut list_head) {
    let mut DATARMNETf02b2a5be7: *mut DATARMNET13c47d154e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET13c47d154e);
    let mut DATARMNET7b34b7b5be: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(__loc_DATARMNET3208cd0982).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((18 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    {
        { { let __v: *mut list_head = (*(__loc_DATARMNET3208cd0982)).next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = next; DATARMNET7b34b7b5be = __v; __v }; { let __v: *mut list_head = (*(DATARMNET7b34b7b5be)).next; next = __v; __v } }; }
            if !((!((list_is_head(((DATARMNET7b34b7b5be) as *const list_head), ((__loc_DATARMNET3208cd0982) as *const list_head))) != 0))) { break '__kf_loop_1; }
            DATARMNETf02b2a5be7 = { {
}
(((((((DATARMNET7b34b7b5be) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET13c47d154e) };
            list_del_init((((&raw mut (*(DATARMNETf02b2a5be7)).DATARMNETec0e3cb8f0)) as *mut list_head));
            kfree(((DATARMNETf02b2a5be7) as *const core::ffi::c_void));
        }
    }
}

// source line 432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET5157210c44(mut __loc_DATARMNETe46ae760db: *mut list_head) {
    let mut DATARMNETace28a2c7f: *mut DATARMNET47a6995138 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET47a6995138);
    let mut DATARMNET3ef5021fcf: DATARMNET661e7a8566 = core::mem::zeroed::<DATARMNET661e7a8566>();
    let mut idx: u16 = (0 as u16);
    if (!(!(__loc_DATARMNETe46ae760db).is_null())) {
        {
        }
        return;
    }
    {
    }
    {
        DATARMNETace28a2c7f = { {
}
((((((((*(__loc_DATARMNETe46ae760db)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET47a6995138) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET47a6995138 = { {
}
(((((((((*(DATARMNETace28a2c7f)).DATARMNET02523bfb57).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET47a6995138) }; DATARMNETace28a2c7f = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(DATARMNETace28a2c7f)).DATARMNET02523bfb57)) as *mut list_head)) as *const list_head), ((__loc_DATARMNETe46ae760db) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((idx) as i32)) >= ((8 as i32))) {
                break '__kf_loop_1;
            }
            {
            }
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET63c47f3c37))) as *mut DATARMNET33582f7450)).wrapping_offset((idx) as isize))).DATARMNET4da6031170)) as *mut u64, (*(DATARMNETace28a2c7f)).DATARMNET4da6031170);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET63c47f3c37))) as *mut DATARMNET33582f7450)).wrapping_offset((idx) as isize))).DATARMNET18b7a5b761)) as *mut u64, (*(DATARMNETace28a2c7f)).DATARMNET18b7a5b761);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET63c47f3c37))) as *mut DATARMNET33582f7450)).wrapping_offset((idx) as isize))).DATARMNET4df302dbd6)) as *mut u64, (*(DATARMNETace28a2c7f)).DATARMNET4df302dbd6);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET63c47f3c37))) as *mut DATARMNET33582f7450)).wrapping_offset((idx) as isize))).DATARMNET42a992465f)) as *mut u16, (*(DATARMNETace28a2c7f)).DATARMNET42a992465f);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET63c47f3c37))) as *mut DATARMNET33582f7450)).wrapping_offset((idx) as isize))).DATARMNETf510b48c29)) as *mut u8, (DATARMNETecc0627c70).DATARMNETf510b48c29);
            { let __old = idx; let __nv = __old.wrapping_add((((1 as i32)) as u16)); idx = __nv; __nv };
        }
    }
    {
    }
    if (!(!(DATARMNET410036d5ac).is_null())) {
        {
        }
        return;
    }
    memcpy((((*(DATARMNET410036d5ac)).data) as *mut core::ffi::c_void), (((((((((((&raw mut (DATARMNET63c47f3c37))) as *mut DATARMNET33582f7450)).wrapping_offset(((0 as i32)) as isize))) as *mut DATARMNET33582f7450)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (216u64));
    {
    }
    memset((((((&raw mut (DATARMNET3ef5021fcf))) as *mut DATARMNET661e7a8566)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    (*((((&raw mut (DATARMNET3ef5021fcf).DATARMNET68a58889b0)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((init_net).ipv4).sysctl_tcp_rmem)) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (DATARMNET3ef5021fcf).DATARMNET68a58889b0)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((init_net).ipv4).sysctl_tcp_rmem)) as *mut i32)).wrapping_offset(((1 as i32)) as isize));
    (*((((&raw mut (DATARMNET3ef5021fcf).DATARMNET68a58889b0)) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((init_net).ipv4).sysctl_tcp_rmem)) as *mut i32)).wrapping_offset(((2 as i32)) as isize));
    (*((((&raw mut (DATARMNET3ef5021fcf).DATARMNET1c7c913c7b)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((init_net).ipv4).sysctl_tcp_wmem)) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (DATARMNET3ef5021fcf).DATARMNET1c7c913c7b)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((init_net).ipv4).sysctl_tcp_wmem)) as *mut i32)).wrapping_offset(((1 as i32)) as isize));
    (*((((&raw mut (DATARMNET3ef5021fcf).DATARMNET1c7c913c7b)) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((init_net).ipv4).sysctl_tcp_wmem)) as *mut i32)).wrapping_offset(((2 as i32)) as isize));
    memcpy(((((*(DATARMNET410036d5ac)).data).wrapping_offset(((216u64)) as isize)) as *mut core::ffi::c_void), (((((((&raw mut (DATARMNET3ef5021fcf))) as *mut DATARMNET661e7a8566)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (24u64));
}

// source line 475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET0e273eab79(mut DATARMNETb436c3f30b: *mut list_head) {
    let mut DATARMNET4238158b2a: *mut DATARMNET09a412b1c6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET09a412b1c6);
    let mut idx: u16 = (0 as u16);
    let mut DATARMNETcde08f6e7d: i32 = (0 as i32);
    if (!(!(DATARMNETb436c3f30b).is_null())) {
        {
        }
        return;
    }
    {
    }
    {
        DATARMNET4238158b2a = { {
}
((((((((*(DATARMNETb436c3f30b)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET09a412b1c6) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET09a412b1c6 = { {
}
(((((((((*(DATARMNET4238158b2a)).DATARMNETd502c0412a).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET09a412b1c6) }; DATARMNET4238158b2a = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(DATARMNET4238158b2a)).DATARMNETd502c0412a)) as *mut list_head)) as *const list_head), ((DATARMNETb436c3f30b) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(DATARMNET4238158b2a)).DATARMNET324c1a8f98) == ((0 as u64))) {
                continue '__kf_loop_1;
            }
            if ((((idx) as i32)) >= ((100 as i32))) {
                break '__kf_loop_1;
            }
            {
            }
            { let __old = DATARMNETcde08f6e7d; let __nv = __old.wrapping_add((1 as i32)); DATARMNETcde08f6e7d = __nv; __nv };
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET22b4032799))) as *mut DATARMNETf44cda1bf2)).wrapping_offset((idx) as isize))).DATARMNET42a992465f)) as *mut u16, (*(DATARMNET4238158b2a)).DATARMNET42a992465f);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET22b4032799))) as *mut DATARMNETf44cda1bf2)).wrapping_offset((idx) as isize))).hash)) as *mut u32, (*(DATARMNET4238158b2a)).hash);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET22b4032799))) as *mut DATARMNETf44cda1bf2)).wrapping_offset((idx) as isize))).DATARMNET253a9fc708)) as *mut u64, (*(DATARMNET4238158b2a)).DATARMNET253a9fc708);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET22b4032799))) as *mut DATARMNETf44cda1bf2)).wrapping_offset((idx) as isize))).DATARMNET324c1a8f98)) as *mut u64, (*(DATARMNET4238158b2a)).DATARMNET324c1a8f98);
            { let __old = idx; let __nv = __old.wrapping_add((((1 as i32)) as u16)); idx = __nv; __nv };
        }
    }
    {
    }
    if (!(!(DATARMNET19c47a9f3a).is_null())) {
        {
        }
        return;
    }
    {
    }
    memcpy((((*(DATARMNET19c47a9f3a)).data) as *mut core::ffi::c_void), (((((&raw mut (idx))) as *mut u16)) as *const core::ffi::c_void), (2u64));
    memcpy(((((*(DATARMNET19c47a9f3a)).data).wrapping_offset(((2u64)) as isize)) as *mut core::ffi::c_void), (((((((((((&raw mut (DATARMNET22b4032799))) as *mut DATARMNETf44cda1bf2)).wrapping_offset(((0 as i32)) as isize))) as *mut DATARMNETf44cda1bf2)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (3000u64));
}

// source line 501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETe15af8eb6d(mut DATARMNETf0fb155a9c: *mut list_head) {
    let mut DATARMNET0f551e8a47: *mut DATARMNETa52c09a590 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa52c09a590);
    let mut idx: u16 = (0 as u16);
    let mut DATARMNET6d96003717: i32 = (0 as i32);
    if (!(!(DATARMNETf0fb155a9c).is_null())) {
        {
        }
        return;
    }
    {
    }
    {
        DATARMNET0f551e8a47 = { {
}
((((((((*(DATARMNETf0fb155a9c)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETa52c09a590) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNETa52c09a590 = { {
}
(((((((((*(DATARMNET0f551e8a47)).DATARMNET6f898987df).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETa52c09a590) }; DATARMNET0f551e8a47 = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(DATARMNET0f551e8a47)).DATARMNET6f898987df)) as *mut list_head)) as *const list_head), ((DATARMNETf0fb155a9c) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(DATARMNET0f551e8a47)).DATARMNET324c1a8f98) == ((0 as u64))) {
                continue '__kf_loop_1;
            }
            if ((((idx) as i32)) >= ((100 as i32))) {
                break '__kf_loop_1;
            }
            {
            }
            { let __old = DATARMNET6d96003717; let __nv = __old.wrapping_add((1 as i32)); DATARMNET6d96003717 = __nv; __nv };
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETb0d78d576f))) as *mut DATARMNET3a84fbfeae)).wrapping_offset((idx) as isize))).DATARMNET42a992465f)) as *mut u16, (*(DATARMNET0f551e8a47)).DATARMNET42a992465f);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETb0d78d576f))) as *mut DATARMNET3a84fbfeae)).wrapping_offset((idx) as isize))).hash)) as *mut u32, (*(DATARMNET0f551e8a47)).hash);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETb0d78d576f))) as *mut DATARMNET3a84fbfeae)).wrapping_offset((idx) as isize))).DATARMNET253a9fc708)) as *mut u64, (*(DATARMNET0f551e8a47)).DATARMNET253a9fc708);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETb0d78d576f))) as *mut DATARMNET3a84fbfeae)).wrapping_offset((idx) as isize))).DATARMNET324c1a8f98)) as *mut u64, (*(DATARMNET0f551e8a47)).DATARMNET324c1a8f98);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETb0d78d576f))) as *mut DATARMNET3a84fbfeae)).wrapping_offset((idx) as isize))).DATARMNETbb80fccd97)) as *mut u64, (*(DATARMNET0f551e8a47)).DATARMNETbb80fccd97);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETb0d78d576f))) as *mut DATARMNET3a84fbfeae)).wrapping_offset((idx) as isize))).ack_thresh)) as *mut u32, (*(DATARMNET0f551e8a47)).ack_thresh);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETb0d78d576f))) as *mut DATARMNET3a84fbfeae)).wrapping_offset((idx) as isize))).bif)) as *mut u32, (*(DATARMNET0f551e8a47)).bif);
            { let __old = idx; let __nv = __old.wrapping_add((((1 as i32)) as u16)); idx = __nv; __nv };
        }
    }
    {
    }
    if (!(!(DATARMNET22e796eff3).is_null())) {
        {
        }
        return;
    }
    {
    }
    memcpy((((*(DATARMNET22e796eff3)).data) as *mut core::ffi::c_void), (((((&raw mut (idx))) as *mut u16)) as *const core::ffi::c_void), (2u64));
    memcpy(((((*(DATARMNET22e796eff3)).data).wrapping_offset(((2u64)) as isize)) as *mut core::ffi::c_void), (((((((((((&raw mut (DATARMNETb0d78d576f))) as *mut DATARMNET3a84fbfeae)).wrapping_offset(((0 as i32)) as isize))) as *mut DATARMNET3a84fbfeae)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (3800u64));
}

// source line 531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET78f3a0ca4f(mut __loc_DATARMNET3208cd0982: *mut list_head) {
    let mut DATARMNETf02b2a5be7: *mut DATARMNET13c47d154e = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET13c47d154e);
    let mut idx: u16 = (0 as u16);
    let mut DATARMNETd31ee74d2e: i32 = (0 as i32);
    if (!(!(__loc_DATARMNET3208cd0982).is_null())) {
        {
        }
        return;
    }
    {
    }
    {
        DATARMNETf02b2a5be7 = { {
}
((((((((*(__loc_DATARMNET3208cd0982)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET13c47d154e) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET13c47d154e = { {
}
(((((((((*(DATARMNETf02b2a5be7)).DATARMNETec0e3cb8f0).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET13c47d154e) }; DATARMNETf02b2a5be7 = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(DATARMNETf02b2a5be7)).DATARMNETec0e3cb8f0)) as *mut list_head)) as *const list_head), ((__loc_DATARMNET3208cd0982) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(DATARMNETf02b2a5be7)).DATARMNET324c1a8f98) == ((0 as u64))) {
                continue '__kf_loop_1;
            }
            if ((((idx) as i32)) >= ((30 as i32))) {
                break '__kf_loop_1;
            }
            {
            }
            { let __old = DATARMNETd31ee74d2e; let __nv = __old.wrapping_add((1 as i32)); DATARMNETd31ee74d2e = __nv; __nv };
            memcpy((((((&raw mut ((*((((&raw mut (DATARMNET3d25ff4ef4))) as *mut DATARMNETc13d990bf1)).wrapping_offset((idx) as isize))).ip_hdr)) as *mut __anon_rec_429b1d797085)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETf02b2a5be7)).ip_hdr)) as *mut __anon_rec_ef3011244141)) as *const core::ffi::c_void), (40u64));
            memcpy(((((DATARMNETc13d990bf1::__fld_ptr_DATARMNETe33b41dad9((((((((&raw mut (DATARMNET3d25ff4ef4))) as *mut DATARMNETc13d990bf1)).wrapping_offset((idx) as isize))) as *mut DATARMNETc13d990bf1))) as *mut __anon_rec_1fc5c60fac9c)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNETf02b2a5be7)).DATARMNETe33b41dad9)) as *mut __anon_rec_44e45cc0775f)) as *const core::ffi::c_void), (20u64));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET3d25ff4ef4))) as *mut DATARMNETc13d990bf1)).wrapping_offset((idx) as isize))).DATARMNET42a992465f)) as *mut u16, (*(DATARMNETf02b2a5be7)).DATARMNET42a992465f);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET3d25ff4ef4))) as *mut DATARMNETc13d990bf1)).wrapping_offset((idx) as isize))).hash)) as *mut u32, (*(DATARMNETf02b2a5be7)).hash);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET3d25ff4ef4))) as *mut DATARMNETc13d990bf1)).wrapping_offset((idx) as isize))).DATARMNET253a9fc708)) as *mut u64, (*(DATARMNETf02b2a5be7)).DATARMNET253a9fc708);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET3d25ff4ef4))) as *mut DATARMNETc13d990bf1)).wrapping_offset((idx) as isize))).DATARMNET324c1a8f98)) as *mut u64, (*(DATARMNETf02b2a5be7)).DATARMNET324c1a8f98);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET3d25ff4ef4))) as *mut DATARMNETc13d990bf1)).wrapping_offset((idx) as isize))).DATARMNETbb80fccd97)) as *mut u64, (*(DATARMNETf02b2a5be7)).DATARMNETbb80fccd97);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET3d25ff4ef4))) as *mut DATARMNETc13d990bf1)).wrapping_offset((idx) as isize))).trans_proto)) as *mut u16, (*(DATARMNETf02b2a5be7)).trans_proto);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET3d25ff4ef4))) as *mut DATARMNETc13d990bf1)).wrapping_offset((idx) as isize))).mux_id)) as *mut u8, (*(DATARMNETf02b2a5be7)).mux_id);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET3d25ff4ef4))) as *mut DATARMNETc13d990bf1)).wrapping_offset((idx) as isize))).DATARMNET95266642d1)) as *mut u64, (*(DATARMNETf02b2a5be7)).DATARMNET95266642d1);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET3d25ff4ef4))) as *mut DATARMNETc13d990bf1)).wrapping_offset((idx) as isize))).DATARMNET0d682bcb29)) as *mut u64, (*(DATARMNETf02b2a5be7)).DATARMNET0d682bcb29);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET3d25ff4ef4))) as *mut DATARMNETc13d990bf1)).wrapping_offset((idx) as isize))).DATARMNET20e8fc9db8)) as *mut u64, (*(DATARMNETf02b2a5be7)).DATARMNET20e8fc9db8);
            { let __old = idx; let __nv = __old.wrapping_add((((1 as i32)) as u16)); idx = __nv; __nv };
        }
    }
    {
    }
    if (!(!(DATARMNET9b8000d2a7).is_null())) {
        {
        }
        return;
    }
    {
    }
    memcpy((((*(DATARMNET9b8000d2a7)).data) as *mut core::ffi::c_void), (((((&raw mut (idx))) as *mut u16)) as *const core::ffi::c_void), (2u64));
    memcpy(((((*(DATARMNET9b8000d2a7)).data).wrapping_offset(((2u64)) as isize)) as *mut core::ffi::c_void), (((((((((((&raw mut (DATARMNET3d25ff4ef4))) as *mut DATARMNETc13d990bf1)).wrapping_offset(((0 as i32)) as isize))) as *mut DATARMNETc13d990bf1)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (3510u64));
}

// source line 568
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETa3d6c4072d(mut __loc_DATARMNET922b4752e2: *mut list_head) {
    let mut DATARMNET4af6567922: *mut DATARMNETe176be7f7c = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETe176be7f7c);
    let mut idx: u16 = (0 as u16);
    let mut DATARMNET5c1d9cb9dd: i32 = (0 as i32);
    if (!(!(__loc_DATARMNET922b4752e2).is_null())) {
        {
        }
        return;
    }
    {
    }
    {
        DATARMNET4af6567922 = { {
}
((((((((*(__loc_DATARMNET922b4752e2)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETe176be7f7c) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNETe176be7f7c = { {
}
(((((((((*(DATARMNET4af6567922)).DATARMNET7287946e7b).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNETe176be7f7c) }; DATARMNET4af6567922 = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(DATARMNET4af6567922)).DATARMNET7287946e7b)) as *mut list_head)) as *const list_head), ((__loc_DATARMNET922b4752e2) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((idx) as i32)) >= ((30 as i32))) {
                break '__kf_loop_1;
            }
            {
            }
            { let __old = DATARMNET5c1d9cb9dd; let __nv = __old.wrapping_add((1 as i32)); DATARMNET5c1d9cb9dd = __nv; __nv };
            memcpy((((((&raw mut ((*((((&raw mut (DATARMNET2fdef9da24))) as *mut DATARMNET26737fb11e)).wrapping_offset((idx) as isize))).ip_hdr)) as *mut __anon_rec_9f771425ae4a)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNET4af6567922)).ip_hdr)) as *mut __anon_rec_15590cb3d75d)) as *const core::ffi::c_void), (40u64));
            memcpy(((((DATARMNET26737fb11e::__fld_ptr_DATARMNETe33b41dad9((((((((&raw mut (DATARMNET2fdef9da24))) as *mut DATARMNET26737fb11e)).wrapping_offset((idx) as isize))) as *mut DATARMNET26737fb11e))) as *mut __anon_rec_108c52a4a254)) as *mut core::ffi::c_void), (((((&raw mut (*(DATARMNET4af6567922)).DATARMNETe33b41dad9)) as *mut __anon_rec_d6aaabd05c3f)) as *const core::ffi::c_void), (20u64));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET2fdef9da24))) as *mut DATARMNET26737fb11e)).wrapping_offset((idx) as isize))).DATARMNET42a992465f)) as *mut u16, (*(DATARMNET4af6567922)).DATARMNET42a992465f);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET2fdef9da24))) as *mut DATARMNET26737fb11e)).wrapping_offset((idx) as isize))).hash)) as *mut u32, (*(DATARMNET4af6567922)).hash);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET2fdef9da24))) as *mut DATARMNET26737fb11e)).wrapping_offset((idx) as isize))).DATARMNET253a9fc708)) as *mut u64, (*(DATARMNET4af6567922)).DATARMNET253a9fc708);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET2fdef9da24))) as *mut DATARMNET26737fb11e)).wrapping_offset((idx) as isize))).DATARMNET324c1a8f98)) as *mut u64, (*(DATARMNET4af6567922)).DATARMNET324c1a8f98);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET2fdef9da24))) as *mut DATARMNET26737fb11e)).wrapping_offset((idx) as isize))).DATARMNETda8e8ae7ed)) as *mut u8, (*(DATARMNET4af6567922)).DATARMNETda8e8ae7ed);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET2fdef9da24))) as *mut DATARMNET26737fb11e)).wrapping_offset((idx) as isize))).DATARMNETbb80fccd97)) as *mut u64, (*(DATARMNET4af6567922)).DATARMNETbb80fccd97);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET2fdef9da24))) as *mut DATARMNET26737fb11e)).wrapping_offset((idx) as isize))).trans_proto)) as *mut u16, (*(DATARMNET4af6567922)).trans_proto);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET2fdef9da24))) as *mut DATARMNET26737fb11e)).wrapping_offset((idx) as isize))).mux_id)) as *mut u8, (*(DATARMNET4af6567922)).mux_id);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET2fdef9da24))) as *mut DATARMNET26737fb11e)).wrapping_offset((idx) as isize))).DATARMNET95266642d1)) as *mut u64, (*(DATARMNET4af6567922)).DATARMNET95266642d1);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET2fdef9da24))) as *mut DATARMNET26737fb11e)).wrapping_offset((idx) as isize))).DATARMNET0d682bcb29)) as *mut u64, (*(DATARMNET4af6567922)).DATARMNET0d682bcb29);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNET2fdef9da24))) as *mut DATARMNET26737fb11e)).wrapping_offset((idx) as isize))).DATARMNET20e8fc9db8)) as *mut u64, (*(DATARMNET4af6567922)).DATARMNET20e8fc9db8);
            { let __old = idx; let __nv = __old.wrapping_add((((1 as i32)) as u16)); idx = __nv; __nv };
        }
    }
    {
    }
    if (!(!(DATARMNET835a28686c).is_null())) {
        {
        }
        return;
    }
    {
    }
    memcpy((((*(DATARMNET835a28686c)).data) as *mut core::ffi::c_void), (((((&raw mut (idx))) as *mut u16)) as *const core::ffi::c_void), (2u64));
    memcpy(((((*(DATARMNET835a28686c)).data).wrapping_offset(((2u64)) as isize)) as *mut core::ffi::c_void), (((((((((((&raw mut (DATARMNET2fdef9da24))) as *mut DATARMNET26737fb11e)).wrapping_offset(((0 as i32)) as isize))) as *mut DATARMNET26737fb11e)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (3540u64));
}

// source line 605
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET78666f33a1() {
    let mut r#priv: *mut rmnet_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_priv);
    let mut port: *mut rmnet_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_port);
    let mut ep: *mut DATARMNET9b44b71ee9 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNET9b44b71ee9);
    let mut idx: u16 = (0 as u16);
    let mut count: u16 = (0 as u16);
    port = (DATARMNETecc0627c70).port;
    if (!(!(port).is_null())) {
        { let __lp = ((((((&raw mut (DATARMNET68d84e7b98))) as *mut u64)).wrapping_offset(((11 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    {
    }
    {
        ep = { {
}
((((((((*((((&raw mut (DATARMNET30a3e83974))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut DATARMNET9b44b71ee9 = { {
}
(((((((((*(ep)).DATARMNET0763436b8d).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut DATARMNET9b44b71ee9) }; ep = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ep)).DATARMNET0763436b8d)) as *mut list_head)) as *const list_head), (((((&raw mut (DATARMNET30a3e83974))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __old = count; let __nv = __old.wrapping_add((((1 as i32)) as u16)); count = __nv; __nv };
            {
            }
            if (!(((*(ep)).DATARMNET4a4e6f66b5) != 0)) {
                {
                }
                continue '__kf_loop_1;
            }
            {
            }
            if ((((idx) as i32)) >= ((40 as i32))) {
                break '__kf_loop_1;
            }
            r#priv = ((netdev_priv((((*(ep)).ep) as *const net_device))) as *mut rmnet_priv);
            if (!(!(r#priv).is_null())) {
                {
                }
                continue '__kf_loop_1;
            }
            {
            }
            {
            }
            {
            }
            {
            }
            {
            }
            {
            }
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETf46265286b))) as *mut DATARMNET57ccbe14f3)).wrapping_offset((idx) as isize))).DATARMNET77de6e34f2)) as *mut u64, ((((*(r#priv)).stats).coal).close).ip_miss);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETf46265286b))) as *mut DATARMNET57ccbe14f3)).wrapping_offset((idx) as isize))).hw_evict)) as *mut u64, ((((*(r#priv)).stats).coal).close).hw_evict);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETf46265286b))) as *mut DATARMNET57ccbe14f3)).wrapping_offset((idx) as isize))).coal_tcp)) as *mut u64, (((*(r#priv)).stats).coal).coal_tcp);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETf46265286b))) as *mut DATARMNET57ccbe14f3)).wrapping_offset((idx) as isize))).coal_tcp_bytes)) as *mut u64, (((*(r#priv)).stats).coal).coal_tcp_bytes);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETf46265286b))) as *mut DATARMNET57ccbe14f3)).wrapping_offset((idx) as isize))).coal_udp)) as *mut u64, (((*(r#priv)).stats).coal).coal_udp);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETf46265286b))) as *mut DATARMNET57ccbe14f3)).wrapping_offset((idx) as isize))).coal_udp_bytes)) as *mut u64, (((*(r#priv)).stats).coal).coal_udp_bytes);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETf46265286b))) as *mut DATARMNET57ccbe14f3)).wrapping_offset((idx) as isize))).mux_id)) as *mut u8, (*(r#priv)).mux_id);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETf46265286b))) as *mut DATARMNET57ccbe14f3)).wrapping_offset((idx) as isize))).pb_marker_seq)) as *mut u64, ((*(port)).stats).pb_marker_seq);
            sized_strscpy((((&raw mut ((*((((&raw mut (DATARMNETf46265286b))) as *mut DATARMNET57ccbe14f3)).wrapping_offset((idx) as isize))).name)) as *mut u8), (((((&raw mut (*((*(ep)).ep)).name)) as *mut u8)) as *const u8), (16 as u64));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETf46265286b))) as *mut DATARMNET57ccbe14f3)).wrapping_offset((idx) as isize))).DATARMNET870c3dafcb)) as *mut u64, (((*(r#priv)).stats).coal).coal_pkts);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETf46265286b))) as *mut DATARMNET57ccbe14f3)).wrapping_offset((idx) as isize))).DATARMNET4eb77c78e6)) as *mut u64, (*(ep)).DATARMNET4eb77c78e6);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (DATARMNETf46265286b))) as *mut DATARMNET57ccbe14f3)).wrapping_offset((idx) as isize))).DATARMNET257fc4b2d4)) as *mut u64, (*(ep)).DATARMNET257fc4b2d4);
            { let __old = idx; let __nv = __old.wrapping_add((((1 as i32)) as u16)); idx = __nv; __nv };
        }
    }
    {
    }
    if (!(!(DATARMNET67d31dc40a).is_null())) {
        {
        }
        return;
    }
    memcpy((((*(DATARMNET67d31dc40a)).data) as *mut core::ffi::c_void), (((((&raw mut (idx))) as *mut u16)) as *const core::ffi::c_void), (2u64));
    memcpy(((((*(DATARMNET67d31dc40a)).data).wrapping_offset(((2u64)) as isize)) as *mut core::ffi::c_void), (((((((((((&raw mut (DATARMNETf46265286b))) as *mut DATARMNET57ccbe14f3)).wrapping_offset(((0 as i32)) as isize))) as *mut DATARMNET57ccbe14f3)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (3880u64));
}

// source line 650
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNETf5f83b943f() {
    let mut DATARMNETdaca088404: kuid_t = core::mem::zeroed::<kuid_t>();
    let mut DATARMNET254aa091f2: kgid_t = core::mem::zeroed::<kgid_t>();
    DATARMNETe4c5563cdb = proc_mkdir(((b"shs\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
    if (!(!(DATARMNETe4c5563cdb).is_null())) {
        {
        }
        return;
    }
    DATARMNETdaca088404 = make_kuid((((&raw mut (init_user_ns))) as *mut user_namespace), (((1001 as i32)) as u32));
    DATARMNET254aa091f2 = make_kgid((((&raw mut (init_user_ns))) as *mut user_namespace), (((1001 as i32)) as u32));
    if (((((uid_valid(DATARMNETdaca088404)) as i32)) != 0) && ((((gid_valid(DATARMNET254aa091f2)) as i32)) != 0)) {
        proc_set_user(DATARMNETe4c5563cdb, DATARMNETdaca088404, DATARMNET254aa091f2);
    }
    proc_create(((b"rmnet_shs_caps\0".as_ptr()) as *const u8), (((420 as i32)) as u16), DATARMNETe4c5563cdb, (((&raw const (DATARMNET668485bd14))) as *const proc_ops));
    proc_create(((b"rmnet_shs_flows\0".as_ptr()) as *const u8), (((420 as i32)) as u16), DATARMNETe4c5563cdb, (((&raw const (DATARMNETe84fbaa6af))) as *const proc_ops));
    proc_create(((b"rmnet_shs_ss_flows\0".as_ptr()) as *const u8), (((420 as i32)) as u16), DATARMNETe4c5563cdb, (((&raw const (DATARMNET8fe5f892a8))) as *const proc_ops));
    proc_create(((b"rmnet_shs_fflows\0".as_ptr()) as *const u8), (((420 as i32)) as u16), DATARMNETe4c5563cdb, (((&raw const (DATARMNET0104d40d4b))) as *const proc_ops));
    proc_create(((b"rmnet_shs_ll_flows\0".as_ptr()) as *const u8), (((420 as i32)) as u16), DATARMNETe4c5563cdb, (((&raw const (DATARMNETddcdf7bd4e))) as *const proc_ops));
    proc_create(((b"rmnet_shs_netdev\0".as_ptr()) as *const u8), (((420 as i32)) as u16), DATARMNETe4c5563cdb, (((&raw const (DATARMNET6eb63d9ad0))) as *const proc_ops));
    DATARMNET6bf538fa23();
    DATARMNET410036d5ac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNET19c47a9f3a = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNET22e796eff3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNET9b8000d2a7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNET835a28686c = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNET67d31dc40a = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNETaea4c85748();
}

// source line 668
#[unsafe(no_mangle)]
pub unsafe extern "C" fn DATARMNET28d33bd09f() {
    remove_proc_entry(((b"rmnet_shs_caps\0".as_ptr()) as *const u8), DATARMNETe4c5563cdb);
    remove_proc_entry(((b"rmnet_shs_flows\0".as_ptr()) as *const u8), DATARMNETe4c5563cdb);
    remove_proc_entry(((b"rmnet_shs_ss_flows\0".as_ptr()) as *const u8), DATARMNETe4c5563cdb);
    remove_proc_entry(((b"rmnet_shs_fflows\0".as_ptr()) as *const u8), DATARMNETe4c5563cdb);
    remove_proc_entry(((b"rmnet_shs_ll_flows\0".as_ptr()) as *const u8), DATARMNETe4c5563cdb);
    remove_proc_entry(((b"rmnet_shs_netdev\0".as_ptr()) as *const u8), DATARMNETe4c5563cdb);
    remove_proc_entry(((b"shs\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
    DATARMNET6bf538fa23();
    DATARMNET410036d5ac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNET19c47a9f3a = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNET22e796eff3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNET9b8000d2a7 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNET835a28686c = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNET67d31dc40a = (core::ptr::null_mut::<core::ffi::c_void>() as *mut DATARMNETa41d4c4a12);
    DATARMNETaea4c85748();
}

