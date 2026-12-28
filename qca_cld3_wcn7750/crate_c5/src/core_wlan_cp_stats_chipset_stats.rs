// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cp_stats_chipset_stats
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/core/src/wlan_cp_stats_chipset_stats.c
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
    pub static mut cstats: chipset_stats = unsafe { core::mem::zeroed() };
    pub static mut gcstats_buffer: [*mut cstats_node; 2] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut cstats_node); 2];
}
use __globals::cstats;
use __globals::gcstats_buffer;

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_cstats_init(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tmp_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    if (!(wlan_cp_stats_get_chipset_stats_enable(psoc))) {
        qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Chipset Stats feature is disabled\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_cstats_init\0".as_ptr()) as *const u8));
        (cstats).is_cstats_ini_enabled = ((0 as i32)) != 0;
        return (0 as u32);
    }
    (cstats).is_cstats_ini_enabled = ((1 as i32)) != 0;
    (cstats).chipset_stats_push_rbs_delay_val_ms = wlan_cp_stats_get_user_delay_value_ms(psoc);
    (cstats).chipset_stats_push_rbs_delay_interval = wlan_cp_stats_get_user_delay_interval(psoc);
    (cstats).is_cp_stats_debug_logging_enable = wlan_cp_stats_is_debug_logging_enabled(psoc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            qdf_spinlock_create((((((((&raw mut (cstats).cstats_lock)) as *mut qdf_spinlock)).wrapping_offset((i) as isize))) as *mut qdf_spinlock), ((b"wlan_cp_stats_cstats_init\0".as_ptr()) as *const u8), (49 as i32));
            (*((((&raw mut (gcstats_buffer))) as *mut *mut cstats_node)).wrapping_offset((i) as isize)) = ((__qdf_mem_valloc((532480 as u64), ((b"wlan_cp_stats_cstats_init\0".as_ptr()) as *const u8), (((52 as i32)) as u32))) as *mut cstats_node);
            if (!(!((*((((&raw mut (gcstats_buffer))) as *mut *mut cstats_node)).wrapping_offset((i) as isize))).is_null())) {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not allocate memory for chipset stats\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_cstats_init\0".as_ptr()) as *const u8));
                {
                    k = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                        if !(((k) < (i))) { break '__kf_loop_2; }
                        qdf_spin_lock_bh((((((((&raw mut (cstats).cstats_lock)) as *mut qdf_spinlock)).wrapping_offset((k) as isize))) as *mut qdf_spinlock), ((b"wlan_cp_stats_cstats_init\0".as_ptr()) as *const u8));
                        (*((((&raw mut (cstats).ccur_node)) as *mut *mut cstats_node)).wrapping_offset((k) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cstats_node);
                        qdf_spin_unlock_bh((((((((&raw mut (cstats).cstats_lock)) as *mut qdf_spinlock)).wrapping_offset((k) as isize))) as *mut qdf_spinlock));
                        if !((*((((&raw mut (gcstats_buffer))) as *mut *mut cstats_node)).wrapping_offset((k) as isize))).is_null() {
                            __qdf_mem_vfree((((*((((&raw mut (gcstats_buffer))) as *mut *mut cstats_node)).wrapping_offset((k) as isize))) as *mut core::ffi::c_void));
                        }
                    }
                }
                return (((2 as i32)) as u32);
            }
            qdf_mem_zero((((*((((&raw mut (gcstats_buffer))) as *mut *mut cstats_node)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void), (((532480 as u64)) as u32));
            qdf_spin_lock_bh((((((((&raw mut (cstats).cstats_lock)) as *mut qdf_spinlock)).wrapping_offset((i) as isize))) as *mut qdf_spinlock), ((b"wlan_cp_stats_cstats_init\0".as_ptr()) as *const u8));
            qdf_init_list_head((((&raw mut ((*((((&raw mut (cstats).cstat_free_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))).anchor)) as *mut list_head));
            qdf_init_list_head((((&raw mut ((*((((&raw mut (cstats).cstat_filled_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))).anchor)) as *mut list_head));
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((256 as i32)))) { break '__kf_loop_3; }
                    qdf_list_insert_front((((((((&raw mut (cstats).cstat_free_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), (((&raw mut ((*((*((((&raw mut (gcstats_buffer))) as *mut *mut cstats_node)).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))).node)) as *mut list_head));
                    ((*((*((((&raw mut (gcstats_buffer))) as *mut *mut cstats_node)).wrapping_offset((i) as isize))).wrapping_offset((j) as isize))).index = ((j) as u32);
                }
            }
            qdf_list_remove_front((((((((&raw mut (cstats).cstat_free_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), (((&raw mut (tmp_node))) as *mut *mut list_head));
            (*((((&raw mut (cstats).ccur_node)) as *mut *mut cstats_node)).wrapping_offset((i) as isize)) = { {
}
(((((((tmp_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cstats_node) };
            (*((((&raw mut (cstats).cstats_no_flush)) as *mut bool)).wrapping_offset((i) as isize)) = ((1 as i32)) != 0;
            qdf_spin_unlock_bh((((((((&raw mut (cstats).cstats_lock)) as *mut qdf_spinlock)).wrapping_offset((i) as isize))) as *mut qdf_spinlock));
        }
    }
    return (0 as u32);
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_cstats_deinit() {
    let mut i: i32 = 0 as i32;
    if (!((cstats).is_cstats_ini_enabled)) {
        qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Chipset Stats feature is disabled\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_cstats_deinit\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            qdf_spin_lock_bh((((((((&raw mut (cstats).cstats_lock)) as *mut qdf_spinlock)).wrapping_offset((i) as isize))) as *mut qdf_spinlock), ((b"wlan_cp_stats_cstats_deinit\0".as_ptr()) as *const u8));
            (*((((&raw mut (cstats).ccur_node)) as *mut *mut cstats_node)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cstats_node);
            (*((((&raw mut (cstats).cstat_drop_cnt)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
            qdf_spin_unlock_bh((((((((&raw mut (cstats).cstats_lock)) as *mut qdf_spinlock)).wrapping_offset((i) as isize))) as *mut qdf_spinlock));
            if !((*((((&raw mut (gcstats_buffer))) as *mut *mut cstats_node)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_vfree((((*((((&raw mut (gcstats_buffer))) as *mut *mut cstats_node)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
                (*((((&raw mut (gcstats_buffer))) as *mut *mut cstats_node)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cstats_node);
            }
        }
    }
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_cstats_register_tx_rx_ops(mut ops: *mut cstats_tx_rx_ops) {
    ((cstats).ops).cstats_send_data_to_usr = (*(ops)).cstats_send_data_to_usr;
}

// source line 119
unsafe extern "C" fn wlan_cp_stats_get_cstats_free_node(mut r#type: u32) {
    let mut tmp_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if ((*((*((((&raw mut (cstats).ccur_node)) as *mut *mut cstats_node)).wrapping_offset((r#type) as isize)))).filled_length) != 0 {
        qdf_list_insert_back((((((((&raw mut (cstats).cstat_filled_list)) as *mut qdf_list_s)).wrapping_offset((r#type) as isize))) as *mut qdf_list_s), (((&raw mut (*((*((((&raw mut (cstats).ccur_node)) as *mut *mut cstats_node)).wrapping_offset((r#type) as isize)))).node)) as *mut list_head));
    } else {
        return;
    }
    if (!(qdf_list_empty((((((((&raw mut (cstats).cstat_free_list)) as *mut qdf_list_s)).wrapping_offset((r#type) as isize))) as *mut qdf_list_s)))) {
        qdf_list_remove_front((((((((&raw mut (cstats).cstat_free_list)) as *mut qdf_list_s)).wrapping_offset((r#type) as isize))) as *mut qdf_list_s), (((&raw mut (tmp_node))) as *mut *mut list_head));
        (*((((&raw mut (cstats).ccur_node)) as *mut *mut cstats_node)).wrapping_offset((r#type) as isize)) = { {
}
(((((((tmp_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cstats_node) };
    } else {
        if (!(qdf_list_empty((((((((&raw mut (cstats).cstat_filled_list)) as *mut qdf_list_s)).wrapping_offset((r#type) as isize))) as *mut qdf_list_s)))) {
            qdf_list_remove_front((((((((&raw mut (cstats).cstat_filled_list)) as *mut qdf_list_s)).wrapping_offset((r#type) as isize))) as *mut qdf_list_s), (((&raw mut (tmp_node))) as *mut *mut list_head));
            (*((((&raw mut (cstats).ccur_node)) as *mut *mut cstats_node)).wrapping_offset((r#type) as isize)) = { {
}
(((((((tmp_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cstats_node) };
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Dropping a chipset stats node : count %d\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_get_cstats_free_node\0".as_ptr()) as *const u8), { let __lp = ((((((&raw mut (cstats).cstat_drop_cnt)) as *mut u32)).wrapping_offset((r#type) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv });
        }
    }
    (*((*((((&raw mut (cstats).ccur_node)) as *mut *mut cstats_node)).wrapping_offset((r#type) as isize)))).filled_length = (0 as u32);
}

// source line 147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_cstats_write_to_buff(mut r#type: u32, mut to_be_sent: *mut core::ffi::c_void, mut plen: u32) {
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pfilled_length: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut tlen: u32 = 0 as u32;
    let mut event_l: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut second_64_hex: u64 = 0 as u64;
    if (!((cstats).is_cstats_ini_enabled)) {
        return;
    }
    tlen = (((36 as u64)) as u32);
    if ((((tlen).wrapping_add(plen))) > ((((2048 as i32)) as u32))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: The Buffer is too long\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_cstats_write_to_buff\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!((*((((&raw mut (cstats).ccur_node)) as *mut *mut cstats_node)).wrapping_offset((r#type) as isize))).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Current Node is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_cstats_write_to_buff\0".as_ptr()) as *const u8));
        return;
    }
    if (cstats).is_cp_stats_debug_logging_enable {
        event_l = ((to_be_sent) as *mut u64);
        qdf_mem_copy((((((&raw mut (second_64_hex))) as *mut u64)) as *mut core::ffi::c_void), (((event_l).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), (((8 as i32)) as u32));
        __qdf_trace_noop((((98 as i32)) as u32), ((b"CSTATS FW EVENT received at timestamp: %llu, event_len: %d\0".as_ptr()) as *const u8), second_64_hex, plen);
    }
    qdf_spin_lock_bh((((((((&raw mut (cstats).cstats_lock)) as *mut qdf_spinlock)).wrapping_offset((r#type) as isize))) as *mut qdf_spinlock), ((b"wlan_cp_stats_cstats_write_to_buff\0".as_ptr()) as *const u8));
    pfilled_length = (((&raw mut (*((*((((&raw mut (cstats).ccur_node)) as *mut *mut cstats_node)).wrapping_offset((r#type) as isize)))).filled_length)) as *mut u32);
    if (((((((2048 as i32)) as u32)).wrapping_sub((*(pfilled_length))))) < (((tlen).wrapping_add(plen)))) {
        wlan_cp_stats_get_cstats_free_node(r#type);
        pfilled_length = (((&raw mut (*((*((((&raw mut (cstats).ccur_node)) as *mut *mut cstats_node)).wrapping_offset((r#type) as isize)))).filled_length)) as *mut u32);
    }
    if ((r#type) == ((0 as u32))) {
        ptr = (((((((&raw mut (*((*((((&raw mut (cstats).ccur_node)) as *mut *mut cstats_node)).wrapping_offset((r#type) as isize)))).logbuf)) as *mut u8)).wrapping_offset(((10 as u64)) as isize))) as *mut u8);
        memcpy(((((((ptr).wrapping_offset(((*(pfilled_length))) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((to_be_sent) as *const core::ffi::c_void), ((plen) as u64));
        { let __lp = (pfilled_length) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(plen); *__lp = __nv; __nv };
    } else {
        if ((r#type) == ((((1 as i32)) as u32))) {
            ptr = (((((((&raw mut (*((*((((&raw mut (cstats).ccur_node)) as *mut *mut cstats_node)).wrapping_offset((r#type) as isize)))).logbuf)) as *mut u8)).wrapping_offset(((4u64)) as isize))) as *mut u8);
            memcpy(((((((ptr).wrapping_offset(((*(pfilled_length))) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((b"CS_FSM\0".as_ptr()) as *const core::ffi::c_void), (((6 as i32)) as u64));
            memcpy(((((((ptr).wrapping_offset(((((*(pfilled_length))).wrapping_add((((6 as i32)) as u32)))) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((to_be_sent) as *const core::ffi::c_void), ((plen) as u64));
            memcpy(((((((ptr).wrapping_offset(((((((*(pfilled_length))).wrapping_add((((6 as i32)) as u32)))).wrapping_add(plen))) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((b"CS_FEM\0".as_ptr()) as *const core::ffi::c_void), (((6 as i32)) as u64));
            { let __lp = (pfilled_length) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((plen).wrapping_add((((12 as i32)) as u32)))); *__lp = __nv; __nv };
        }
    }
    qdf_spin_unlock_bh((((((((&raw mut (cstats).cstats_lock)) as *mut qdf_spinlock)).wrapping_offset((r#type) as isize))) as *mut qdf_spinlock));
}

// source line 211
unsafe extern "C" fn wlan_cp_stats_cstats_send_version_to_usr() -> i32 {
    let mut buff: [u8; 100] = { let mut __init: [u8; 100] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut n: u8 = 0 as u8;
    let mut metadata_len: i32 = 0 as i32;
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    metadata_len = (((16 as u64)) as i32);
    memcpy((((((((((&raw mut (buff))) as *mut u8)).wrapping_offset(((4u64)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((b"CS_HSM\0".as_ptr()) as *const core::ffi::c_void), (((6 as i32)) as u64));
    n = ((scnprintf((((((((&raw mut (buff))) as *mut u8)).wrapping_offset(((10 as u64)) as isize))) as *mut u8), (((((100 as i32)).wrapping_sub(metadata_len))) as u64), ((b"[%s : %d, %s : %d, %s : %d]\0".as_ptr()) as *const u8), ((b"Chispet stats - hdr_version\0".as_ptr()) as *mut u8), (1 as i32), ((b"Endianness\0".as_ptr()) as *mut u8), (0 as i32), ((b"Drop cnt\0".as_ptr()) as *mut u8), (*((((&raw mut (cstats).cstat_drop_cnt)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) as u8);
    qdf_mem_copy((((((((((&raw mut (buff))) as *mut u8)).wrapping_offset(((((10 as u64)).wrapping_add(((n) as u64)))) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((b"CS_HEM\0".as_ptr()) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (*((((&raw mut (buff))) as *mut u8)).wrapping_offset((((metadata_len).wrapping_add(((n) as i32)))) as isize)) = (0 as u8);
    if (((cstats).ops).cstats_send_data_to_usr).is_some() {
        ret = ((((cstats).ops).cstats_send_data_to_usr).unwrap_unchecked())((((&raw mut (buff))) as *mut u8), ((((metadata_len).wrapping_add(((n) as i32)))) as u32), (0 as u32), ((0 as i32)) != 0);
    }
    if (ret) != 0 {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send version info\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_cstats_send_version_to_usr\0".as_ptr()) as *const u8));
    }
    return ret;
}

// source line 249
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_cstats_send_buffer_to_user(mut r#type: u32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut counter: u64 = (((1 as i32)) as u64);
    let mut clog_msg: *mut cstats_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cstats_node);
    let mut next: *mut cstats_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cstats_node);
    let mut payload_len: i32 = 0 as i32;
    let mut mark_total: i32 = 0 as i32;
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut fw_list_len: u64 = (0 as u64);
    let mut host_list_len: u64 = (0 as u64);
    if (!((cstats).is_cstats_ini_enabled)) {
        return (0 as i32);
    }
    qdf_spin_lock_bh((((((((&raw mut (cstats).cstats_lock)) as *mut qdf_spinlock)).wrapping_offset((r#type) as isize))) as *mut qdf_spinlock), ((b"wlan_cp_stats_cstats_send_buffer_to_user\0".as_ptr()) as *const u8));
    wlan_cp_stats_get_cstats_free_node(r#type);
    qdf_spin_unlock_bh((((((((&raw mut (cstats).cstats_lock)) as *mut qdf_spinlock)).wrapping_offset((r#type) as isize))) as *mut qdf_spinlock));
    if ((r#type) == ((0 as u32))) {
        ret = wlan_cp_stats_cstats_send_version_to_usr();
        if (ret) != 0 {
            return ret;
        }
    }
    if ((r#type) == ((0 as u32))) {
        mark_total = (12 as i32);
    } else {
        if ((r#type) == ((((1 as i32)) as u32))) {
            mark_total = (0 as i32);
        }
    }
    {
        { { let __v: *mut cstats_node = { {
}
((((((((*((((&raw mut (*((((((((&raw mut (cstats).cstat_filled_list)) as *mut qdf_list_s)).wrapping_offset((r#type) as isize))) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cstats_node) }; clog_msg = __v; __v }; { let __v: *mut cstats_node = { {
}
(((((((((*(clog_msg)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cstats_node) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cstats_node = next; clog_msg = __v; __v }; { let __v: *mut cstats_node = { {
}
(((((((((*(next)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cstats_node) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(clog_msg)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((((((&raw mut (cstats).cstat_filled_list)) as *mut qdf_list_s)).wrapping_offset((r#type) as isize))) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            qdf_spin_lock_bh((((((((&raw mut (cstats).cstats_lock)) as *mut qdf_spinlock)).wrapping_offset((r#type) as isize))) as *mut qdf_spinlock), ((b"wlan_cp_stats_cstats_send_buffer_to_user\0".as_ptr()) as *const u8));
            if ((r#type) == ((0 as u32))) {
                ptr = (((((((&raw mut (*(clog_msg)).logbuf)) as *mut u8)).wrapping_offset(((4u64)) as isize))) as *mut u8);
                qdf_mem_copy(((ptr) as *mut core::ffi::c_void), ((b"CS_HSM\0".as_ptr()) as *const core::ffi::c_void), (((6 as i32)) as u32));
                ptr = (((((((&raw mut (*(clog_msg)).logbuf)) as *mut u8)).wrapping_offset(((((10 as u64)).wrapping_add((((*(clog_msg)).filled_length) as u64)))) as isize))) as *mut u8);
                qdf_mem_copy(((ptr) as *mut core::ffi::c_void), ((b"CS_HEM\0".as_ptr()) as *const core::ffi::c_void), (((6 as i32)) as u32));
            }
            if ((r#type) == ((((1 as i32)) as u32))) {
                { let __old = fw_list_len; let __nv = (__old).wrapping_add(1); fw_list_len = __nv; __old };
            } else {
                if ((r#type) == ((0 as u32))) {
                    { let __old = host_list_len; let __nv = (__old).wrapping_add(1); host_list_len = __nv; __old };
                }
            }
            if (!((*((((&raw mut (cstats).cstats_no_flush)) as *mut bool)).wrapping_offset((r#type) as isize)))) {
                qdf_list_remove_node((((((((&raw mut (cstats).cstat_free_list)) as *mut qdf_list_s)).wrapping_offset((r#type) as isize))) as *mut qdf_list_s), (((&raw mut (*(clog_msg)).node)) as *mut list_head));
            }
            qdf_spin_unlock_bh((((((((&raw mut (cstats).cstats_lock)) as *mut qdf_spinlock)).wrapping_offset((r#type) as isize))) as *mut qdf_spinlock));
            payload_len = (((((((((*(clog_msg)).filled_length) as u64)).wrapping_add((4u64)))).wrapping_add(((mark_total) as u64)))) as i32);
            if ((((cstats).chipset_stats_push_rbs_delay_interval) != 0) && ((!(({ let __a: u64 = counter; let __b: u64 = (cstats).chipset_stats_push_rbs_delay_interval; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)))) {
                qdf_mdelay((((cstats).chipset_stats_push_rbs_delay_val_ms) as i32));
            }
            if (((cstats).ops).cstats_send_data_to_usr).is_some() {
                ret = ((((cstats).ops).cstats_send_data_to_usr).unwrap_unchecked())((((&raw mut (*(clog_msg)).logbuf)) as *mut u8), ((payload_len) as u32), r#type, (cstats).is_cp_stats_debug_logging_enable);
            }
            if (ret) != 0 {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Send Failed %d drop_count = %u\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_cstats_send_buffer_to_user\0".as_ptr()) as *const u8), ret, { let __lp = ((((((&raw mut (cstats).cstat_drop_cnt)) as *mut u32)).wrapping_offset((r#type) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv });
            }
            if (!((*((((&raw mut (cstats).cstats_no_flush)) as *mut bool)).wrapping_offset((r#type) as isize)))) {
                qdf_spin_lock_bh((((((((&raw mut (cstats).cstats_lock)) as *mut qdf_spinlock)).wrapping_offset((r#type) as isize))) as *mut qdf_spinlock), ((b"wlan_cp_stats_cstats_send_buffer_to_user\0".as_ptr()) as *const u8));
                qdf_list_insert_back((((((((&raw mut (cstats).cstat_free_list)) as *mut qdf_list_s)).wrapping_offset((r#type) as isize))) as *mut qdf_list_s), (((&raw mut (*(clog_msg)).node)) as *mut list_head));
                qdf_spin_unlock_bh((((((((&raw mut (cstats).cstats_lock)) as *mut qdf_spinlock)).wrapping_offset((r#type) as isize))) as *mut qdf_spinlock));
            }
            { let __old = counter; let __nv = (__old).wrapping_add(1); counter = __nv; __old };
        }
    }
    if (cstats).is_cp_stats_debug_logging_enable {
        if ((r#type) == ((((1 as i32)) as u32))) {
            __qdf_trace_noop((((56 as i32)) as u32), ((b"FW List len : %zu\0".as_ptr()) as *const u8), fw_list_len);
        } else {
            if ((r#type) == ((0 as u32))) {
                __qdf_trace_noop((((56 as i32)) as u32), ((b"HOST List len : %zu\0".as_ptr()) as *const u8), host_list_len);
            }
        }
    }
    return ret;
}

// source line 351
#[inline(always)]
unsafe extern "C" fn get_cstat_type(mut r#type: u32, mut subtype: u32) -> u32 {
    if ((r#type) == ((((1 as i32)) as u32))) {
        if ((subtype) == ((((1 as i32)) as u32))) {
            return (((1 as i32)) as u32);
        } else {
            if ((subtype) == ((((2 as i32)) as u32))) {
                return (((2 as i32)) as u32);
            } else {
                if ((subtype) == ((((3 as i32)) as u32))) {
                    return (((3 as i32)) as u32);
                } else {
                    if ((subtype) == ((((4 as i32)) as u32))) {
                        return (((4 as i32)) as u32);
                    }
                }
            }
        }
    } else {
        if ((r#type) == ((0 as u32))) {
            if ((subtype) == ((((5 as i32)) as u32))) {
                return (((5 as i32)) as u32);
            } else {
                if ((subtype) == ((((6 as i32)) as u32))) {
                    return (((7 as i32)) as u32);
                } else {
                    if ((subtype) == ((((7 as i32)) as u32))) {
                        return (((6 as i32)) as u32);
                    } else {
                        if ((subtype) == ((((8 as i32)) as u32))) {
                            return (((8 as i32)) as u32);
                        } else {
                            if ((subtype) == ((((9 as i32)) as u32))) {
                                return (((9 as i32)) as u32);
                            } else {
                                if ((subtype) == ((((10 as i32)) as u32))) {
                                    return (((10 as i32)) as u32);
                                } else {
                                    if ((subtype) == ((((12 as i32)) as u32))) {
                                        return (((12 as i32)) as u32);
                                    } else {
                                        if ((subtype) == ((((11 as i32)) as u32))) {
                                            return (((11 as i32)) as u32);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return (0 as u32);
}

// source line 386
#[inline(always)]
unsafe extern "C" fn get_cstat_dir(mut dir: u32) -> u32 {
    match ((dir) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 399
#[inline(always)]
unsafe extern "C" fn get_cstat_pkt_status(mut status: u32) -> u32 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_cstats_pkt_log(mut sa: *mut u8, mut da: *mut u8, mut pkt_type: u32, mut subtype: u32, mut dir: u32, mut status: u32, mut vdev_id: u8, mut op_mode: u32) {
    let mut stat: cstats_pkt_info = { let mut __init: cstats_pkt_info = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((46 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((29 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((op_mode) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, vdev_id);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    {
        (*((((&raw mut (stat).src_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*(sa).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).src_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*(sa).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).src_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*(sa).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).src_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*(sa).wrapping_offset(((5 as i32)) as isize));
    }
    {
        (*((((&raw mut (stat).dst_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*(da).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).dst_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*(da).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).dst_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*(da).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).dst_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*(da).wrapping_offset(((5 as i32)) as isize));
    }
    core::ptr::write_unaligned(((&raw mut (stat).r#type)) as *mut u8, ((get_cstat_type(pkt_type, subtype)) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).dir)) as *mut u8, ((get_cstat_dir(dir)) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).status)) as *mut u8, ((get_cstat_pkt_status(status)) as u8));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_pkt_info)) as *mut core::ffi::c_void), (((33u64)) as u32));
}

