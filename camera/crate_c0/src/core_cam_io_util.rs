// ===========================================================================
// LAYER 1: Module Core Logic — cam_io_util
// Source: qcom/opensource/camera-kernel/drivers/cam_utils/cam_io_util.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 14
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_io_w(mut data: u32, mut addr: *mut core::ffi::c_void) -> i32 {
    if (!(!(addr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((536870912 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (29 as i32), (4 as i32), ((b"cam_io_w\0".as_ptr()) as *const u8), (19 as i32), ((b"0x%pK %08x\0".as_ptr()) as *const u8), addr, data);
 };
}
 };
    writel_relaxed(data, ((addr) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_io_w_mb(mut data: u32, mut addr: *mut core::ffi::c_void) -> i32 {
    if (!(!(addr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((536870912 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (29 as i32), (4 as i32), ((b"cam_io_w_mb\0".as_ptr()) as *const u8), (30 as i32), ((b"0x%pK %08x\0".as_ptr()) as *const u8), addr, data);
 };
}
 };
    writel(data, ((addr) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_io_r(mut addr: *mut core::ffi::c_void) -> u32 {
    let mut data: u32 = 0 as u32;
    if (!(!(addr).is_null())) {
        { cam_print_log((3 as i32), (29 as i32), (1 as i32), ((b"cam_io_r\0".as_ptr()) as *const u8), (41 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return (0 as u32);
    }
    data = readl_relaxed(((addr) as *const core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((536870912 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (29 as i32), (4 as i32), ((b"cam_io_r\0".as_ptr()) as *const u8), (46 as i32), ((b"0x%pK %08x\0".as_ptr()) as *const u8), addr, data);
 };
}
 };
    return data;
}

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_io_r_mb(mut addr: *mut core::ffi::c_void) -> u32 {
    let mut data: u32 = 0 as u32;
    if (!(!(addr).is_null())) {
        { cam_print_log((3 as i32), (29 as i32), (1 as i32), ((b"cam_io_r_mb\0".as_ptr()) as *const u8), (56 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return (0 as u32);
    }
    data = readl(((addr) as *const core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((536870912 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (29 as i32), (4 as i32), ((b"cam_io_r_mb\0".as_ptr()) as *const u8), (61 as i32), ((b"0x%pK %08x\0".as_ptr()) as *const u8), addr, data);
 };
}
 };
    return data;
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_io_memcpy(mut dest_addr: *mut core::ffi::c_void, mut src_addr: *mut core::ffi::c_void, mut len: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut d: *mut u32 = ((dest_addr) as *mut u32);
    let mut s: *mut u32 = ((src_addr) as *mut u32);
    if (((!(!(dest_addr).is_null()))) || ((!(!(src_addr).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((536870912 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (29 as i32), (4 as i32), ((b"cam_io_memcpy\0".as_ptr()) as *const u8), (76 as i32), ((b"%pK %pK %d\0".as_ptr()) as *const u8), dest_addr, src_addr, len);
 };
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ({ let __a: u32 = len; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((536870912 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (29 as i32), (4 as i32), ((b"cam_io_memcpy\0".as_ptr()) as *const u8), (79 as i32), ((b"0x%pK %08x\0".as_ptr()) as *const u8), d, (*(s)));
 };
}
 };
            writel_relaxed((*({ let __old = s; let __nv = (__old).wrapping_offset(1); s = __nv; __old })), (({ let __old = d; let __nv = (__old).wrapping_offset(1); d = __nv; __old }) as *mut core::ffi::c_void));
        }
    }
    return (0 as i32);
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_io_memcpy_mb(mut dest_addr: *mut core::ffi::c_void, mut src_addr: *mut core::ffi::c_void, mut len: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut d: *mut u32 = ((dest_addr) as *mut u32);
    let mut s: *mut u32 = ((src_addr) as *mut u32);
    if (((!(!(dest_addr).is_null()))) || ((!(!(src_addr).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((536870912 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (29 as i32), (4 as i32), ((b"cam_io_memcpy_mb\0".as_ptr()) as *const u8), (96 as i32), ((b"%pK %pK %d\0".as_ptr()) as *const u8), dest_addr, src_addr, len);
 };
}
 };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ({ let __a: u32 = len; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((536870912 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (29 as i32), (4 as i32), ((b"cam_io_memcpy_mb\0".as_ptr()) as *const u8), (104 as i32), ((b"0x%pK %08x\0".as_ptr()) as *const u8), d, (*(s)));
 };
}
 };
            writel_relaxed((*({ let __old = s; let __nv = (__old).wrapping_offset(1); s = __nv; __old })), (({ let __old = d; let __nv = (__old).wrapping_offset(1); d = __nv; __old }) as *mut core::ffi::c_void));
        }
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return (0 as i32);
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_io_poll_value(mut addr: *mut core::ffi::c_void, mut wait_data: u32, mut retry: u32, mut min_usecs: u64, mut max_usecs: u64) -> i32 {
    let mut tmp: u32 = 0 as u32;
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if (!(!(addr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    tmp = readl_relaxed(((addr) as *const core::ffi::c_void));
    '__kf_loop_1: while ((((tmp) != (wait_data))) && ((({ let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }) < (retry)))) {
        if ((((min_usecs) > ((0 as u64)))) && (((max_usecs) > ((0 as u64))))) {
            usleep_range(min_usecs, max_usecs);
        }
        tmp = readl_relaxed(((addr) as *const core::ffi::c_void));
    }
    if ((cnt) > (retry)) {
        { if core::hint::unlikely((((((debug_mdl) & ((536870912 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (29 as i32), (4 as i32), ((b"cam_io_poll_value\0".as_ptr()) as *const u8), (130 as i32), ((b"Poll failed by value\0".as_ptr()) as *const u8));
 };
}
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_io_poll_value_wmask(mut addr: *mut core::ffi::c_void, mut wait_data: u32, mut bmask: u32, mut retry: u32, mut min_usecs: u64, mut max_usecs: u64) -> i32 {
    let mut tmp: u32 = 0 as u32;
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if (!(!(addr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    tmp = readl_relaxed(((addr) as *const core::ffi::c_void));
    '__kf_loop_1: while ((((((tmp) & (bmask))) != (wait_data))) && ((({ let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }) < (retry)))) {
        if ((((min_usecs) > ((0 as u64)))) && (((max_usecs) > ((0 as u64))))) {
            usleep_range(min_usecs, max_usecs);
        }
        tmp = readl_relaxed(((addr) as *const core::ffi::c_void));
    }
    if ((cnt) > (retry)) {
        { if core::hint::unlikely((((((debug_mdl) & ((536870912 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (29 as i32), (4 as i32), ((b"cam_io_poll_value_wmask\0".as_ptr()) as *const u8), (155 as i32), ((b"Poll failed with mask\0".as_ptr()) as *const u8));
 };
}
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_io_w_same_offset_block(mut data: *const u32, mut addr: *mut core::ffi::c_void, mut len: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    if (((((!(!(data).is_null()))) || ((!((len) != 0))))) || ((!(!(addr).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (len))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((536870912 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (29 as i32), (4 as i32), ((b"cam_io_w_same_offset_block\0".as_ptr()) as *const u8), (172 as i32), ((b"i= %d len =%d val=%x addr =%pK\0".as_ptr()) as *const u8), i, len, (*(data).wrapping_offset((i) as isize)), addr);
 };
}
 };
            writel_relaxed((*(data).wrapping_offset((i) as isize)), ((addr) as *mut core::ffi::c_void));
        }
    }
    return (0 as i32);
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_io_w_mb_same_offset_block(mut data: *const u32, mut addr: *mut core::ffi::c_void, mut len: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    if (((((!(!(data).is_null()))) || ((!((len) != 0))))) || ((!(!(addr).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (len))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((536870912 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (29 as i32), (4 as i32), ((b"cam_io_w_mb_same_offset_block\0".as_ptr()) as *const u8), (189 as i32), ((b"i= %d len =%d val=%x addr =%pK\0".as_ptr()) as *const u8), i, len, (*(data).wrapping_offset((i) as isize)), addr);
 };
}
 };
            {
                {
                }
                core::arch::asm!("dsb st", options(nostack));
            }
            writel_relaxed((*(data).wrapping_offset((i) as isize)), ((addr) as *mut core::ffi::c_void));
        }
    }
    return (0 as i32);
}

// source line 200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_io_w_offset_val_block(mut data: *mut [u32; 2], mut addr_base: *mut core::ffi::c_void, mut len: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    if (((((!(!(data).is_null()))) || ((!((len) != 0))))) || ((!(!(addr_base).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (len))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((536870912 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (29 as i32), (4 as i32), ((b"cam_io_w_offset_val_block\0".as_ptr()) as *const u8), (211 as i32), ((b"i= %d len =%d val=%x addr_base =%pK reg=%x\0".as_ptr()) as *const u8), i, len, (*(((((data).wrapping_offset((i) as isize))) as *const u32)).wrapping_offset(((1 as i32)) as isize)), addr_base, (*(((((data).wrapping_offset((i) as isize))) as *const u32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
            writel_relaxed((*(((((data).wrapping_offset((i) as isize))) as *const u32)).wrapping_offset(((1 as i32)) as isize)), (((((addr_base) as *mut u8).wrapping_offset(((*(((((data).wrapping_offset((i) as isize))) as *const u32)).wrapping_offset(((0 as i32)) as isize))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    return (0 as i32);
}

// source line 218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_io_w_mb_offset_val_block(mut data: *mut [u32; 2], mut addr_base: *mut core::ffi::c_void, mut len: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    if (((((!(!(data).is_null()))) || ((!((len) != 0))))) || ((!(!(addr_base).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (len))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((536870912 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (29 as i32), (4 as i32), ((b"cam_io_w_mb_offset_val_block\0".as_ptr()) as *const u8), (231 as i32), ((b"i= %d len =%d val=%x addr_base =%pK reg=%x\0".as_ptr()) as *const u8), i, len, (*(((((data).wrapping_offset((i) as isize))) as *const u32)).wrapping_offset(((1 as i32)) as isize)), addr_base, (*(((((data).wrapping_offset((i) as isize))) as *const u32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
            writel_relaxed((*(((((data).wrapping_offset((i) as isize))) as *const u32)).wrapping_offset(((1 as i32)) as isize)), (((((addr_base) as *mut u8).wrapping_offset(((*(((((data).wrapping_offset((i) as isize))) as *const u32)).wrapping_offset(((0 as i32)) as isize))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
    }
    return (0 as i32);
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_io_dump(mut base_addr: *mut core::ffi::c_void, mut start_offset: u32, mut size: i32) -> i32 {
    let mut line_str: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut p_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut bytes_written: i32 = 0 as i32;
    let mut used_size: i32 = 0 as i32;
    let mut data: u32 = 0 as u32;
    { if core::hint::unlikely((((((debug_mdl) & ((274877906944 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (38 as i32), (4 as i32), ((b"cam_io_dump\0".as_ptr()) as *const u8), (250 as i32), ((b"addr=%pK offset=0x%x size=%d\0".as_ptr()) as *const u8), base_addr, start_offset, size);
 };
}
 };
    if (((!(!(base_addr).is_null()))) || (((size) <= ((0 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (line_str))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    p_str = (((&raw mut (line_str))) as *mut u8);
    used_size = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            if (({ let __a: i32 = i; let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) {
                bytes_written = scnprintf(p_str, (((128u64)).wrapping_sub(((used_size) as u64))), ((b"0x%08x: \0".as_ptr()) as *const u8), ((start_offset).wrapping_add(((((i).wrapping_mul((4 as i32)))) as u32))));
                { let __old = p_str; let __nv = __old.wrapping_offset((bytes_written) as isize); p_str = __nv; __nv };
                { let __old = used_size; let __nv = __old.wrapping_add(bytes_written); used_size = __nv; __nv };
            }
            data = readl_relaxed((((((base_addr) as *mut u8).wrapping_offset((((start_offset).wrapping_add(((((i).wrapping_mul((4 as i32)))) as u32)))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            bytes_written = scnprintf(p_str, (((128u64)).wrapping_sub(((used_size) as u64))), ((b"%08x  \0".as_ptr()) as *const u8), data);
            { let __old = p_str; let __nv = __old.wrapping_offset((bytes_written) as isize); p_str = __nv; __nv };
            { let __old = used_size; let __nv = __old.wrapping_add(bytes_written); used_size = __nv; __nv };
            if (({ let __a: i32 = ((i).wrapping_add((1 as i32))); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((274877906944 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (38 as i32), (4 as i32), ((b"cam_io_dump\0".as_ptr()) as *const u8), (272 as i32), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (line_str))) as *mut u8));
 };
}
 };
                (*((((&raw mut (line_str))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                p_str = (((&raw mut (line_str))) as *mut u8);
                used_size = (0 as i32);
            }
        }
    }
    if (((((*((((&raw mut (line_str))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((274877906944 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (38 as i32), (4 as i32), ((b"cam_io_dump\0".as_ptr()) as *const u8), (279 as i32), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (line_str))) as *mut u8));
 };
}
 };
    }
    return (0 as i32);
}

