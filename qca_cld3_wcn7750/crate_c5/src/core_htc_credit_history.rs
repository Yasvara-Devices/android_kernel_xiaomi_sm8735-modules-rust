// ===========================================================================
// LAYER 1: Module Core Logic — htc_credit_history
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/htc/htc_credit_history.c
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
    pub static mut g_htc_credit_lock: qdf_spinlock = unsafe { core::mem::zeroed() };
    pub static mut g_htc_credit_history_idx: u32 = 0 as u32;
    pub static mut g_htc_credit_history_length: u32 = 0 as u32;
    pub static mut htc_credit_history_buffer: [HTC_CREDIT_HISTORY; 1024] = [unsafe { core::mem::zeroed() }; 1024];
}
use __globals::g_htc_credit_lock;
use __globals::g_htc_credit_history_idx;
use __globals::g_htc_credit_history_length;
use __globals::htc_credit_history_buffer;

// source line 61
#[inline(always)]
unsafe extern "C" fn htc_add_emulation_delay() {
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_credit_history_deinit() {
    qdf_ssr_driver_dump_unregister_region(((b"htc_credit_history_length\0".as_ptr()) as *mut u8));
    qdf_ssr_driver_dump_unregister_region(((b"htc_credit_history_idx\0".as_ptr()) as *mut u8));
    qdf_ssr_driver_dump_unregister_region(((b"htc_credit\0".as_ptr()) as *mut u8));
    qdf_minidump_remove((((((&raw mut (htc_credit_history_buffer))) as *mut [HTC_CREDIT_HISTORY; 1024])) as *mut core::ffi::c_void), (24576u64), ((b"htc_credit\0".as_ptr()) as *const u8));
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_credit_history_init() {
    qdf_spinlock_create((((&raw mut (g_htc_credit_lock))) as *mut qdf_spinlock), ((b"htc_credit_history_init\0".as_ptr()) as *const u8), (76 as i32));
    g_htc_credit_history_idx = (0 as u32);
    g_htc_credit_history_length = (0 as u32);
    qdf_minidump_log((((((&raw mut (htc_credit_history_buffer))) as *mut [HTC_CREDIT_HISTORY; 1024])) as *mut core::ffi::c_void), (24576u64), ((b"htc_credit\0".as_ptr()) as *const u8));
    qdf_ssr_driver_dump_register_region(((b"htc_credit\0".as_ptr()) as *mut u8), (((((&raw mut (htc_credit_history_buffer))) as *mut HTC_CREDIT_HISTORY)) as *mut core::ffi::c_void), (24576u64));
    qdf_ssr_driver_dump_register_region(((b"htc_credit_history_idx\0".as_ptr()) as *mut u8), (((((&raw mut (g_htc_credit_history_idx))) as *mut u32)) as *mut core::ffi::c_void), (4u64));
    qdf_ssr_driver_dump_register_region(((b"htc_credit_history_length\0".as_ptr()) as *mut u8), (((((&raw mut (g_htc_credit_history_length))) as *mut u32)) as *mut core::ffi::c_void), (4u64));
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_credit_record(mut r#type: u32, mut tx_credit: u32, mut htc_tx_queue_depth: u32) {
    qdf_spin_lock_bh((((&raw mut (g_htc_credit_lock))) as *mut qdf_spinlock), ((b"htc_credit_record\0".as_ptr()) as *const u8));
    if ((g_htc_credit_history_idx) >= ((((1024 as i32)) as u32))) {
        g_htc_credit_history_idx = (0 as u32);
    }
    ((*((((&raw mut (htc_credit_history_buffer))) as *mut HTC_CREDIT_HISTORY)).wrapping_offset((g_htc_credit_history_idx) as isize))).r#type = r#type;
    ((*((((&raw mut (htc_credit_history_buffer))) as *mut HTC_CREDIT_HISTORY)).wrapping_offset((g_htc_credit_history_idx) as isize))).time = qdf_get_log_timestamp();
    ((*((((&raw mut (htc_credit_history_buffer))) as *mut HTC_CREDIT_HISTORY)).wrapping_offset((g_htc_credit_history_idx) as isize))).tx_credit = tx_credit;
    ((*((((&raw mut (htc_credit_history_buffer))) as *mut HTC_CREDIT_HISTORY)).wrapping_offset((g_htc_credit_history_idx) as isize))).htc_tx_queue_depth = htc_tx_queue_depth;
    { let __old = g_htc_credit_history_idx; let __nv = (__old).wrapping_add(1); g_htc_credit_history_idx = __nv; __old };
    { let __old = g_htc_credit_history_length; let __nv = (__old).wrapping_add(1); g_htc_credit_history_length = __nv; __old };
    htc_add_emulation_delay();
    qdf_spin_unlock_bh((((&raw mut (g_htc_credit_lock))) as *mut qdf_spinlock));
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_print_credit_history(mut htc: *mut opaque_htc_handle, mut count: u32, mut print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, mut print_priv: *mut core::ffi::c_void) {
    let mut idx: u32 = 0 as u32;
    ((print).unwrap_unchecked())(print_priv, ((b"HTC Credit History (count %u)\0".as_ptr()) as *const u8), count);
    qdf_spin_lock_bh((((&raw mut (g_htc_credit_lock))) as *mut qdf_spinlock), ((b"htc_print_credit_history\0".as_ptr()) as *const u8));
    if ((count) > ((((1024 as i32)) as u32))) {
        count = (((1024 as i32)) as u32);
    }
    if ((count) > (g_htc_credit_history_length)) {
        count = g_htc_credit_history_length;
    }
    idx = (((((((1024 as i32)) as u32)).wrapping_add(g_htc_credit_history_idx))).wrapping_sub(count));
    { let __old = idx; let __nv = { let __b: u32 = (((1024 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; idx = __nv; __nv };
    ((print).unwrap_unchecked())(print_priv, ((b"Time (seconds)     Type                         Credits    Queue Depth\0".as_ptr()) as *const u8));
    '__kf_loop_1: while (count) != 0 {
        let mut hist: *mut HTC_CREDIT_HISTORY = (((((((&raw mut (htc_credit_history_buffer))) as *mut HTC_CREDIT_HISTORY)).wrapping_offset((idx) as isize))) as *mut HTC_CREDIT_HISTORY);
        let mut secs: u64 = 0 as u64;
        let mut usecs: u64 = 0 as u64;
        qdf_log_timestamp_to_secs((*(hist)).time, (((&raw mut (secs))) as *mut u64), (((&raw mut (usecs))) as *mut u64));
        ((print).unwrap_unchecked())(print_priv, ((b"% 8lld.%06lld    %-25s    %-7.d    %d\0".as_ptr()) as *const u8), secs, usecs, htc_credit_exchange_type_str((*(hist)).r#type), (*(hist)).tx_credit, (*(hist)).htc_tx_queue_depth);
        { let __old = count; let __nv = (__old).wrapping_sub(1); count = __nv; __nv };
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __nv };
        if ((idx) >= ((((1024 as i32)) as u32))) {
            idx = (0 as u32);
        }
    }
    qdf_spin_unlock_bh((((&raw mut (g_htc_credit_lock))) as *mut qdf_spinlock));
}

// source line 170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn htc_log_hang_credit_history(mut block: *mut notifier_block, mut data: *mut core::ffi::c_void) {
    let mut notif_block: *mut qdf_notif_block = { {
}
(((((((block) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_notif_block) };
    let mut htc_hang_data: *mut qdf_notifer_data = ((data) as *mut qdf_notifer_data);
    let mut count: u32 = (((1 as i32)) as u32);
    let mut idx: u32 = 0 as u32;
    let mut total_len: u32 = 0 as u32;
    let mut htc: *mut opaque_htc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_htc_handle);
    let mut cmd: *mut htc_hang_data_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htc_hang_data_fixed_param);
    let mut htc_buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    htc = (((*(notif_block)).priv_data) as *mut opaque_htc_handle);
    if (!(!(htc).is_null())) {
        return;
    }
    if (!(!(htc_hang_data).is_null())) {
        return;
    }
    total_len = (((26u64)) as u32);
    qdf_spin_lock_bh((((&raw mut (g_htc_credit_lock))) as *mut qdf_spinlock), ((b"htc_log_hang_credit_history\0".as_ptr()) as *const u8));
    if ((count) > ((((1024 as i32)) as u32))) {
        count = (((1024 as i32)) as u32);
    }
    if ((count) > (g_htc_credit_history_length)) {
        count = g_htc_credit_history_length;
    }
    idx = (((((((1024 as i32)) as u32)).wrapping_add(g_htc_credit_history_idx))).wrapping_sub(count));
    { let __old = idx; let __nv = { let __b: u32 = (((1024 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; idx = __nv; __nv };
    qdf_spin_unlock_bh((((&raw mut (g_htc_credit_lock))) as *mut qdf_spinlock));
    '__kf_loop_1: while (count) != 0 {
        let mut hist: *mut HTC_CREDIT_HISTORY = (((((((&raw mut (htc_credit_history_buffer))) as *mut HTC_CREDIT_HISTORY)).wrapping_offset((idx) as isize))) as *mut HTC_CREDIT_HISTORY);
        htc_buf_ptr = ((*(htc_hang_data)).hang_data).wrapping_offset(((*(htc_hang_data)).offset) as isize);
        cmd = ((htc_buf_ptr) as *mut htc_hang_data_fixed_param);
        if (((((*(htc_hang_data)).offset).wrapping_add(total_len))) > ((((195 as i32)) as u32))) {
            return;
        }
        (*((((&raw mut (*(cmd)).tlv_header)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((1560 as i32)) as u16);
        qdf_mem_copy((((((&raw mut (*(cmd)).credit_hist)) as *mut HTC_CREDIT_HISTORY)) as *mut core::ffi::c_void), ((hist) as *const core::ffi::c_void), (((24u64)) as u32));
        { let __old = count; let __nv = (__old).wrapping_sub(1); count = __nv; __nv };
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __nv };
        if ((idx) >= ((((1024 as i32)) as u32))) {
            idx = (0 as u32);
        }
        { let __lp = ((&raw mut (*(htc_hang_data)).offset)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(total_len); *__lp = __nv; __nv };
    }
}

