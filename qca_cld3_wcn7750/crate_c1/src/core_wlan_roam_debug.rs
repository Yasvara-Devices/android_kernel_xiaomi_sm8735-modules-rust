// ===========================================================================
// LAYER 1: Module Core Logic — wlan_roam_debug
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/utils/logging/src/wlan_roam_debug.c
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
    pub static mut global_wlan_roam_debug_table: [wlan_roam_debug_info; 2] = unsafe { { let mut __init: [wlan_roam_debug_info; 2] = core::mem::zeroed();
__init[0].index.counter = (0 as i32);
__init[0].num_max_rec = (((128 as i32)) as u32);
__init[0].rec_print = Some(wlan_roam_rec_print);
__init[1].index.counter = (0 as i32);
__init[1].num_max_rec = (((128 as i32)) as u32);
__init[1].rec_print = Some(wlan_conn_rec_print);
__init } };
}
use __globals::global_wlan_roam_debug_table;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_roam_debug_log: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_roam_debug_log ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_rec_debug_log: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_rec_debug_log ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_rec_debug_dump_table: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_rec_debug_dump_table ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_roam_debug_dump_table: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_roam_debug_dump_table ; .previous");

// source line 110
#[inline(always)]
unsafe extern "C" fn wlan_roam_debug_get_table(mut r#type: u32) -> *mut wlan_roam_debug_info {
    if ((r#type) >= ((((2 as i32)) as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_debug_info);
    }
    return (((((((&raw mut (global_wlan_roam_debug_table))) as *mut wlan_roam_debug_info)).wrapping_offset((r#type) as isize))) as *mut wlan_roam_debug_info);
}

// source line 126
unsafe extern "C" fn wlan_roam_next_debug_log_index(mut index: *mut atomic_t, mut size: i32) -> i32 {
    let mut i: i32 = qdf_atomic_inc_return(index);
    if ((i) == ((128 as i32))) {
        qdf_atomic_sub((128 as i32), index);
    }
    '__kf_loop_1: while ((i) >= (size)) {
        { let __old = i; let __nv = __old.wrapping_sub((128 as i32)); i = __nv; __nv };
    }
    return i;
}

// source line 150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_roam_debug_log(mut vdev_id: u8, mut op: u8, mut peer_id: u16, mut mac_addr: *mut core::ffi::c_void, mut peer_obj: *mut core::ffi::c_void, mut arg1: u32, mut arg2: u32) {
    wlan_rec_debug_log((0 as u32), vdev_id, op, peer_id, ((mac_addr) as *const core::ffi::c_void), peer_obj, arg1, arg2);
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_rec_debug_log(mut rec_type: u32, mut vdev_id: u8, mut op: u8, mut peer_id: u16, mut mac_addr: *const core::ffi::c_void, mut peer_obj: *mut core::ffi::c_void, mut arg1: u32, mut arg2: u32) {
    let mut i: u32 = 0 as u32;
    let mut dbg_tbl: *mut wlan_roam_debug_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_debug_info);
    let mut rec: *mut wlan_roam_debug_rec = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_debug_rec);
    dbg_tbl = wlan_roam_debug_get_table(rec_type);
    if (!(!(dbg_tbl).is_null())) {
        return;
    }
    i = ((wlan_roam_next_debug_log_index((((&raw mut (*(dbg_tbl)).index)) as *mut atomic_t), (128 as i32))) as u32);
    rec = (((((((&raw mut (*(dbg_tbl)).rec)) as *mut wlan_roam_debug_rec)).wrapping_offset((i) as isize))) as *mut wlan_roam_debug_rec);
    (*(rec)).time = qdf_get_log_timestamp();
    (*(rec)).operation = ((op) as u32);
    (*(rec)).vdev_id = vdev_id;
    (*(rec)).peer_id = peer_id;
    if !(mac_addr).is_null() {
        qdf_mem_copy((((((&raw mut ((*(rec)).mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), mac_addr, (((6 as i32)) as u32));
    } else {
        qdf_mem_zero((((((&raw mut ((*(rec)).mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
    }
    (*(rec)).peer_obj = peer_obj;
    (*(rec)).arg1 = arg1;
    (*(rec)).arg2 = arg2;
}

// source line 199
unsafe extern "C" fn wlan_roam_debug_string(mut op: u32) -> *mut u8 {
    match ((op) as i128) {
        0 => '__kf_sw_1: {
            return ((b"peer create send\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"peer create resp_event\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"peer delete send\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"peer delete resp_event\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"peer map event\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"peer unmap event\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"peer unref delete\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"peer obj deleted\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"roam synch ind event\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"roam sync conf sent\0".as_ptr()) as *mut u8);
        },
        10 => '__kf_sw_1: {
            return ((b"roam sync fail event\0".as_ptr()) as *mut u8);
        },
        11 => '__kf_sw_1: {
            return ((b"roam event\0".as_ptr()) as *mut u8);
        },
        12 => '__kf_sw_1: {
            return ((b"wow wakeup roam event\0".as_ptr()) as *mut u8);
        },
        13 => '__kf_sw_1: {
            return ((b"host suspend\0".as_ptr()) as *mut u8);
        },
        14 => '__kf_sw_1: {
            return ((b"host wakeup\0".as_ptr()) as *mut u8);
        },
        15 => '__kf_sw_1: {
            return ((b"wow wakeup reason\0".as_ptr()) as *mut u8);
        },
        16 => '__kf_sw_1: {
            return ((b"conn\0".as_ptr()) as *mut u8);
        },
        17 => '__kf_sw_1: {
            return ((b"assoc\0".as_ptr()) as *mut u8);
        },
        18 => '__kf_sw_1: {
            return ((b"cnrlt\0".as_ptr()) as *mut u8);
        },
        19 => '__kf_sw_1: {
            return ((b"roaming\0".as_ptr()) as *mut u8);
        },
        20 => '__kf_sw_1: {
            return ((b"roamed\0".as_ptr()) as *mut u8);
        },
        21 => '__kf_sw_1: {
            return ((b"rmind\0".as_ptr()) as *mut u8);
        },
        22 => '__kf_sw_1: {
            return ((b"disc\0".as_ptr()) as *mut u8);
        },
        23 => '__kf_sw_1: {
            return ((b"dishdr\0".as_ptr()) as *mut u8);
        },
        24 => '__kf_sw_1: {
            return ((b"disind\0".as_ptr()) as *mut u8);
        },
        25 => '__kf_sw_1: {
            return ((b"rso\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"unknown\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 259
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_roam_rec_print(mut dbg_rec: *mut wlan_roam_debug_rec, mut idx: u32, mut delta: u32, mut to_kernel: bool) {
    __qdf_trace_noop((((89 as i32)) as u32), ((b"index = %5d timestamp = 0x%016llx delta ms = %-12u\0".as_ptr()) as *const u8), idx, (*(dbg_rec)).time, delta);
    __qdf_trace_noop((((89 as i32)) as u32), ((b"info = %-24s vdev_id = %-3d mac addr = %pM\0".as_ptr()) as *const u8), wlan_roam_debug_string((*(dbg_rec)).operation), (((((*(dbg_rec)).vdev_id) as i8)) as i32), (((&raw mut ((*(dbg_rec)).mac_addr).bytes)) as *mut u8));
    __qdf_trace_noop((((89 as i32)) as u32), ((b"peer obj = 0x%pK peer_id = %-4d\0".as_ptr()) as *const u8), (*(dbg_rec)).peer_obj, (((((*(dbg_rec)).peer_id) as i8)) as i32));
    __qdf_trace_noop((((89 as i32)) as u32), ((b"arg1 = 0x%-8x arg2 = 0x%-8x\0".as_ptr()) as *const u8), (*(dbg_rec)).arg1, (*(dbg_rec)).arg2);
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_conn_rec_print(mut dbg_rec: *mut wlan_roam_debug_rec, mut idx: u32, mut delta: u32, mut to_kernel: bool) {
    if to_kernel {
        qdf_trace_msg((((89 as i32)) as u32), (((4 as i32)) as u32), ((b"i %d ti 0x%08llx ms %u vdv %d %s a1 0x%x a2 0x%x %pM\0".as_ptr()) as *const u8), idx, (*(dbg_rec)).time, delta, (((((*(dbg_rec)).vdev_id) as i8)) as i32), wlan_roam_debug_string((*(dbg_rec)).operation), (*(dbg_rec)).arg1, (*(dbg_rec)).arg2, (((&raw mut ((*(dbg_rec)).mac_addr).bytes)) as *mut u8));
    } else {
        __qdf_trace_noop((((89 as i32)) as u32), ((b"i %d ti 0x%08llx ms %u vdv %d %s a1 0x%x a2 0x%x %pM\0".as_ptr()) as *const u8), idx, (*(dbg_rec)).time, delta, (((((*(dbg_rec)).vdev_id) as i8)) as i32), wlan_roam_debug_string((*(dbg_rec)).operation), (*(dbg_rec)).arg1, (*(dbg_rec)).arg2, (((&raw mut ((*(dbg_rec)).mac_addr).bytes)) as *mut u8));
    }
}

// source line 300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_rec_debug_dump_table(mut rec_type: u32, mut count: u32, mut to_kernel: bool) {
    let mut i: u32 = 0 as u32;
    let mut current_index: i32 = 0 as i32;
    let mut dbg_tbl: *mut wlan_roam_debug_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_debug_info);
    let mut dbg_rec: *mut wlan_roam_debug_rec = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_debug_rec);
    let mut startt: u64 = (0 as u64);
    let mut delta: u32 = 0 as u32;
    if ((count) > ((((128 as i32)) as u32))) {
        count = (((128 as i32)) as u32);
    }
    dbg_tbl = wlan_roam_debug_get_table(rec_type);
    if (!(!(dbg_tbl).is_null())) {
        return;
    }
    current_index = qdf_atomic_read((((&raw mut (*(dbg_tbl)).index)) as *mut atomic_t));
    if ((current_index) < ((0 as i32))) {
        __qdf_trace_noop((((89 as i32)) as u32), ((b"No records to dump\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((89 as i32)) as u32), ((b"dump %d rec type %d idx %d\0".as_ptr()) as *const u8), count, rec_type, current_index);
    i = { let __a: u32 = ((((((current_index).wrapping_add((128 as i32)))) as u32)).wrapping_sub(count)); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            i = { let __a: u32 = ((i).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
            dbg_rec = (((((((&raw mut (*(dbg_tbl)).rec)) as *mut wlan_roam_debug_rec)).wrapping_offset((i) as isize))) as *mut wlan_roam_debug_rec);
            if (((*(dbg_rec)).time) == ((0 as u64))) {
                break '__kf_dw_1;
            }
            if ((count) == ((0 as u32))) {
                break '__kf_loop_1;
            }
            { let __old = count; let __nv = (__old).wrapping_sub(1); count = __nv; __old };
            if ((startt) == ((0 as u64))) {
                startt = (*(dbg_rec)).time;
            }
            delta = (((((((((*(dbg_rec)).time).wrapping_sub(startt))) >> (((8 as i32)) as u32))) & ((((4294967295 as u32)) as u64)))) as u32);
            delta = { let __a: u32 = delta; let __b: u32 = (((75 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            if ((*(dbg_tbl)).rec_print).is_some() {
                (((*(dbg_tbl)).rec_print).unwrap_unchecked())(dbg_rec, i, delta, to_kernel);
            }
        }
        if !(((i) != (((current_index) as u32)))) { break '__kf_loop_1; }
    }
}

// source line 362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_roam_debug_dump_table() {
    wlan_rec_debug_dump_table((0 as u32), (((128 as i32)) as u32), ((0 as i32)) != 0);
}

