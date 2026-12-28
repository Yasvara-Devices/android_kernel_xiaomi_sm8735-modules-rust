// ===========================================================================
// LAYER 1: Module Core Logic — epping_helper
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/utils/epping/src/epping_helper.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_cookie_init(mut pEpping_ctx: *mut epping_context) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut cookie_mem: *mut epping_cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_cookie);
    '__lbl_error: {
        (*(pEpping_ctx)).cookie_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_cookie);
        (*(pEpping_ctx)).cookie_count = (0 as i32);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(pEpping_ctx)).s_cookie_mem)) as *mut *mut epping_cookie)).wrapping_offset((i) as isize)) = ((__qdf_mem_malloc((61440 as u64), ((b"epping_cookie_init\0".as_ptr()) as *const u8), (((55 as i32)) as u32))) as *mut epping_cookie);
                if (!(!((*((((&raw mut (*(pEpping_ctx)).s_cookie_mem)) as *mut *mut epping_cookie)).wrapping_offset((i) as isize))).is_null())) {
                    break '__lbl_error;
                }
            }
        }
        qdf_spinlock_create((((&raw mut (*(pEpping_ctx)).cookie_lock)) as *mut qdf_spinlock), ((b"epping_cookie_init\0".as_ptr()) as *const u8), (59 as i32));
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_2; }
                cookie_mem = (*((((&raw mut (*(pEpping_ctx)).s_cookie_mem)) as *mut *mut epping_cookie)).wrapping_offset((i) as isize));
                {
                    j = (0 as u32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((((512 as i32)) as u32)))) { break '__kf_loop_3; }
                        epping_free_cookie(pEpping_ctx, ((((cookie_mem).wrapping_offset((j) as isize))) as *mut epping_cookie));
                    }
                }
            }
        }
        return (0 as i32);
    } // label: error
    {
        i = (0 as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_4; }
            if !((*((((&raw mut (*(pEpping_ctx)).s_cookie_mem)) as *mut *mut epping_cookie)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut (*(pEpping_ctx)).s_cookie_mem)) as *mut *mut epping_cookie)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
                (*((((&raw mut (*(pEpping_ctx)).s_cookie_mem)) as *mut *mut epping_cookie)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_cookie);
            }
        }
    }
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_cookie_cleanup(mut pEpping_ctx: *mut epping_context) {
    let mut i: i32 = 0 as i32;
    qdf_spin_lock_bh((((&raw mut (*(pEpping_ctx)).cookie_lock)) as *mut qdf_spinlock), ((b"epping_cookie_cleanup\0".as_ptr()) as *const u8));
    (*(pEpping_ctx)).cookie_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_cookie);
    (*(pEpping_ctx)).cookie_count = (0 as i32);
    qdf_spin_unlock_bh((((&raw mut (*(pEpping_ctx)).cookie_lock)) as *mut qdf_spinlock));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(pEpping_ctx)).s_cookie_mem)) as *mut *mut epping_cookie)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut (*(pEpping_ctx)).s_cookie_mem)) as *mut *mut epping_cookie)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
                (*((((&raw mut (*(pEpping_ctx)).s_cookie_mem)) as *mut *mut epping_cookie)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_cookie);
            }
        }
    }
}

// source line 94
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_free_cookie(mut pEpping_ctx: *mut epping_context, mut cookie: *mut epping_cookie) {
    qdf_spin_lock_bh((((&raw mut (*(pEpping_ctx)).cookie_lock)) as *mut qdf_spinlock), ((b"epping_free_cookie\0".as_ptr()) as *const u8));
    (*(cookie)).next = (*(pEpping_ctx)).cookie_list;
    (*(pEpping_ctx)).cookie_list = cookie;
    { let __lp = ((&raw mut (*(pEpping_ctx)).cookie_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    qdf_spin_unlock_bh((((&raw mut (*(pEpping_ctx)).cookie_lock)) as *mut qdf_spinlock));
}

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_alloc_cookie(mut pEpping_ctx: *mut epping_context) -> *mut epping_cookie {
    let mut cookie: *mut epping_cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut epping_cookie);
    qdf_spin_lock_bh((((&raw mut (*(pEpping_ctx)).cookie_lock)) as *mut qdf_spinlock), ((b"epping_alloc_cookie\0".as_ptr()) as *const u8));
    cookie = (*(pEpping_ctx)).cookie_list;
    if !(cookie).is_null() {
        (*(pEpping_ctx)).cookie_list = (*(cookie)).next;
        { let __lp = ((&raw mut (*(pEpping_ctx)).cookie_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    qdf_spin_unlock_bh((((&raw mut (*(pEpping_ctx)).cookie_lock)) as *mut qdf_spinlock));
    return cookie;
}

// source line 118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_get_dummy_mac_addr(mut macAddr: *mut u8) {
    (*(macAddr).wrapping_offset(((0 as i32)) as isize)) = (((69 as i32)) as u8);
    (*(macAddr).wrapping_offset(((1 as i32)) as isize)) = (((80 as i32)) as u8);
    (*(macAddr).wrapping_offset(((2 as i32)) as isize)) = (((80 as i32)) as u8);
    (*(macAddr).wrapping_offset(((3 as i32)) as isize)) = (((73 as i32)) as u8);
    (*(macAddr).wrapping_offset(((4 as i32)) as isize)) = (((78 as i32)) as u8);
    (*(macAddr).wrapping_offset(((5 as i32)) as isize)) = (((71 as i32)) as u8);
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_hex_dump(mut data: *mut core::ffi::c_void, mut buf_len: i32, mut str: *const u8) {
    qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: E, %s\0".as_ptr()) as *const u8), ((b"epping_hex_dump\0".as_ptr()) as *const u8), str);
    qdf_trace_hex_dump((((51 as i32)) as u32), (((4 as i32)) as u32), data, buf_len);
    qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: X %s\0".as_ptr()) as *const u8), ((b"epping_hex_dump\0".as_ptr()) as *const u8), str);
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_get_qdf_ctx() -> *mut core::ffi::c_void {
    let mut qdf_ctx: *mut *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"epping_get_qdf_ctx\0".as_ptr()) as *const u8))) as *mut *mut __qdf_device);
    return ((qdf_ctx) as *mut core::ffi::c_void);
}

// source line 145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_log_packet(mut adapter: *mut epping_adapter_s, mut eppingHdr: *mut EPPING_HEADER, mut ret: i32, mut str: *const u8) {
    if (((((core::ptr::read_unaligned(((&raw mut (*(eppingHdr)).Cmd_h)) as *const u16)) as i32)) & ((8 as i32)))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: cmd = %d, seqNo = %u, flag = 0x%x, ret = %d, txCount = %lu, txDrop =  %lu, txBytes = %lu,rxCount = %lu, rxDrop = %lu, rxBytes = %lu\n\0".as_ptr()) as *const u8), str, ((core::ptr::read_unaligned(((&raw mut (*(eppingHdr)).Cmd_h)) as *const u16)) as i32), core::ptr::read_unaligned(((&raw mut (*(eppingHdr)).SeqNo)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*(eppingHdr)).CmdFlags_h)) as *const u16)) as i32), ret, ((*(adapter)).stats).tx_packets, ((*(adapter)).stats).tx_dropped, ((*(adapter)).stats).tx_bytes, ((*(adapter)).stats).rx_packets, ((*(adapter)).stats).rx_dropped, ((*(adapter)).stats).rx_bytes);
    }
}

// source line 164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_log_stats(mut adapter: *mut epping_adapter_s, mut str: *const u8) {
    qdf_trace_msg((((51 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: txCount = %lu, txDrop = %lu, tx_bytes = %lu, rxCount = %lu, rxDrop = %lu, rx_bytes = %lu, tx_acks = %u\n\0".as_ptr()) as *const u8), str, ((*(adapter)).stats).tx_packets, ((*(adapter)).stats).tx_dropped, ((*(adapter)).stats).tx_bytes, ((*(adapter)).stats).rx_packets, ((*(adapter)).stats).rx_dropped, ((*(adapter)).stats).rx_bytes, (*((*(adapter)).pEpping_ctx)).total_tx_acks);
}

// source line 179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn epping_set_kperf_flag(mut adapter: *mut epping_adapter_s, mut eid: i32, mut kperf_flag: u8) {
    (*((((&raw mut (*((*(adapter)).pEpping_ctx)).kperf_num_rx_recv)) as *mut u32)).wrapping_offset((eid) as isize)) = (0 as u32);
    (*((((&raw mut (*((*(adapter)).pEpping_ctx)).kperf_num_tx_acks)) as *mut u32)).wrapping_offset((eid) as isize)) = (0 as u32);
}

