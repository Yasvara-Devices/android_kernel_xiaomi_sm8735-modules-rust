// ===========================================================================
// LAYER 1: Module Core Logic — dfs_nol
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/misc/dfs_nol.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_set_update_nol_flag(mut dfs: *mut wlan_dfs, mut val: bool) {
    (*(dfs)).update_nol = val;
}

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_get_update_nol_flag(mut dfs: *mut wlan_dfs) -> bool {
    return (*(dfs)).update_nol;
}

// source line 62
unsafe extern "C" fn dfs_nol_elem_free_work_cb(mut context: *mut core::ffi::c_void) {
    let mut dfs: *mut wlan_dfs = ((context) as *mut wlan_dfs);
    let mut nol_head: *mut dfs_nolelem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem);
    '__kf_loop_1: while ((1 as i32)) != 0 {
        qdf_spin_lock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock), ((b"dfs_nol_elem_free_work_cb\0".as_ptr()) as *const u8));
        nol_head = (*((((&raw mut (*(dfs)).dfs_nol_free_list)) as *mut __anon_rec_96f09d9a9c55))).tqh_first;
        if !(nol_head).is_null() {
            {
                if ((((*(nol_head)).nolelem_list).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem))) {
                    ((*(((*(nol_head)).nolelem_list).tqe_next)).nolelem_list).tqe_prev = ((*(nol_head)).nolelem_list).tqe_prev;
                } else {
                    (*((((&raw mut (*(dfs)).dfs_nol_free_list)) as *mut __anon_rec_96f09d9a9c55))).tqh_last = ((*(nol_head)).nolelem_list).tqe_prev;
                }
                (*(((*(nol_head)).nolelem_list).tqe_prev)) = ((*(nol_head)).nolelem_list).tqe_next;
                {
                    ((*(nol_head)).nolelem_list).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem);
                }
                {
                    ((*(nol_head)).nolelem_list).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dfs_nolelem);
                }
            }
            qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
            qdf_hrtimer_kill((((&raw mut (*(nol_head)).nol_timer)) as *mut __qdf_hrtimer_data_internal_t));
            __qdf_mem_free(((nol_head) as *mut core::ffi::c_void));
        } else {
            qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
            break '__kf_loop_1;
        }
    }
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_nol_attach(mut dfs: *mut wlan_dfs) {
    (*(dfs)).wlan_dfs_nol_timeout = (1800 as i32);
    qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(dfs)).dfs_nol_elem_free_work)) as *mut __qdf_work_t), Some(dfs_nol_elem_free_work_cb), ((dfs) as *mut core::ffi::c_void));
    {
        (*((((&raw mut (*(dfs)).dfs_nol_free_list)) as *mut __anon_rec_96f09d9a9c55))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem);
        (*((((&raw mut (*(dfs)).dfs_nol_free_list)) as *mut __anon_rec_96f09d9a9c55))).tqh_last = (((&raw mut (*((((&raw mut (*(dfs)).dfs_nol_free_list)) as *mut __anon_rec_96f09d9a9c55))).tqh_first)) as *mut *mut dfs_nolelem);
    }
    (*(dfs)).dfs_use_nol = (1 as i32);
    qdf_spinlock_create((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock), ((b"dfs_nol_attach\0".as_ptr()) as *const u8), (91 as i32));
    if (*(dfs)).is_retain_nol_cfg_enabled {
        (*(dfs)).dfs_mm_nolinfo = dfs_mlme_nol_alloc_nol((*(dfs)).dfs_pdev_obj);
    } else {
        (*(dfs)).dfs_mm_nolinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfsreq_nolinfo);
    }
}

// source line 99
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_nol_detach(mut dfs: *mut wlan_dfs) {
    dfs_nol_timer_cleanup(dfs);
    qdf_flush_work((((&raw mut (*(dfs)).dfs_nol_elem_free_work)) as *mut __qdf_work_t));
    qdf_destroy_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(dfs)).dfs_nol_elem_free_work)) as *mut __qdf_work_t));
    qdf_spinlock_destroy((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
}

// source line 113
unsafe extern "C" fn dfs_nol_delete(mut dfs: *mut wlan_dfs, mut delfreq: u16, mut delchwidth: u16) {
    let mut nol: *mut dfs_nolelem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem);
    let mut prev_next: *mut *mut dfs_nolelem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dfs_nolelem);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"dfs_nol_delete\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((8192 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_NOL : %s: remove channel=%d/%d MHz from NOL\0".as_ptr()) as *const u8), ((b"dfs_nol_delete\0".as_ptr()) as *const u8), ((delfreq) as i32), ((delchwidth) as i32));
        }
    }
    prev_next = (((&raw mut (*(dfs)).dfs_nol)) as *mut *mut dfs_nolelem);
    nol = (*(dfs)).dfs_nol;
    '__kf_loop_1: while !(nol).is_null() {
        if (((((*(nol)).nol_freq) == (((delfreq) as u32)))) && ((((*(nol)).nol_chwidth) == (((delchwidth) as u32))))) {
            (*(prev_next)) = (*(nol)).nol_next;
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((8192 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_NOL : %s: removing channel %d/%dMHz from NOL tstamp=%d\0".as_ptr()) as *const u8), ((b"dfs_nol_delete\0".as_ptr()) as *const u8), (*(nol)).nol_freq, (*(nol)).nol_chwidth, { let __a: u32 = qdf_system_ticks_to_msecs(qdf_system_ticks()); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
                }
            }
            {
                ((*(nol)).nolelem_list).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem);
                ((*(nol)).nolelem_list).tqe_prev = (*((((&raw mut (*(dfs)).dfs_nol_free_list)) as *mut __anon_rec_96f09d9a9c55))).tqh_last;
                (*((*((((&raw mut (*(dfs)).dfs_nol_free_list)) as *mut __anon_rec_96f09d9a9c55))).tqh_last)) = nol;
                (*((((&raw mut (*(dfs)).dfs_nol_free_list)) as *mut __anon_rec_96f09d9a9c55))).tqh_last = (((&raw mut ((*(nol)).nolelem_list).tqe_next)) as *mut *mut dfs_nolelem);
            }
            nol = (*(prev_next));
            { let __lp = ((&raw mut (*(dfs)).dfs_nol_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (((*(dfs)).dfs_nol_count) < ((0 as i32))) {
                {
                    {
                        qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs_nol_count < 0; eek!\0".as_ptr()) as *const u8), ((b"dfs_nol_delete\0".as_ptr()) as *const u8));
                    }
                }
                (*(dfs)).dfs_nol_count = (0 as i32);
            }
        } else {
            prev_next = (((&raw mut (*(nol)).nol_next)) as *mut *mut dfs_nolelem);
            nol = (*(nol)).nol_next;
        }
    }
}

// source line 168
unsafe extern "C" fn dfs_remove_from_nol(mut arg: *mut __qdf_hrtimer_data_internal_t) -> u32 {
    let mut dfs: *mut wlan_dfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs);
    let mut delfreq: u16 = 0 as u16;
    let mut nolfreq: u32 = 0 as u32;
    let mut delchwidth: u16 = 0 as u16;
    let mut chan: u8 = 0 as u8;
    let mut nol_arg: *mut dfs_nolelem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem);
    nol_arg = { {
}
(((((((arg) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dfs_nolelem) };
    dfs = (*(nol_arg)).nol_dfs;
    delfreq = (((*(nol_arg)).nol_freq) as u16);
    nolfreq = ((delfreq) as u32);
    delchwidth = (((*(nol_arg)).nol_chwidth) as u16);
    {
        qdf_spin_lock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock), ((b"dfs_remove_from_nol\0".as_ptr()) as *const u8));
        dfs_nol_delete(dfs, delfreq, delchwidth);
        qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(dfs)).dfs_nol_elem_free_work)) as *mut __qdf_work_t));
        qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
    }
    utils_dfs_reg_update_nol_chan_for_freq((*(dfs)).dfs_pdev_obj, (((&raw mut (delfreq))) as *mut u16), (((1 as i32)) as u8), ((0 as i32)) != 0);
    dfs_nol_update(dfs);
    dfs_mlme_nol_timeout_notification((*(dfs)).dfs_pdev_obj);
    chan = utils_dfs_freq_to_chan(((delfreq) as u32));
    utils_dfs_deliver_event((*(dfs)).dfs_pdev_obj, delfreq, (((5 as i32)) as u32));
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((8192 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_NOL : %s: remove channel %d from nol\0".as_ptr()) as *const u8), ((b"dfs_remove_from_nol\0".as_ptr()) as *const u8), ((chan) as i32));
        }
    }
    utils_dfs_unmark_precac_nol_for_freq((*(dfs)).dfs_pdev_obj, delfreq);
    utils_dfs_save_nol((*(dfs)).dfs_pdev_obj);
    if (*(dfs)).dfs_use_puncture {
        dfs_handle_nol_puncture(dfs, nolfreq);
    }
    if dfs_switch_to_postnol_chan_if_nol_expired(dfs) {
        return (0 as u32);
    }
    if (dfs_bwexpand_find_usr_cnf_chan(dfs)) != 0 {
        utils_dfs_agile_sm_deliver_evt((*(dfs)).dfs_pdev_obj, (((1 as i32)) as u32));
        utils_dfs_agile_sm_deliver_evt((*(dfs)).dfs_pdev_obj, (0 as u32));
    } else {
        if (!(dfs_restart_rcac_on_nol_expiry(dfs))) {
            utils_dfs_agile_sm_deliver_evt((*(dfs)).dfs_pdev_obj, (0 as u32));
        }
    }
    return (0 as u32);
}

// source line 248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_print_nol(mut dfs: *mut wlan_dfs) {
    let mut nol: *mut dfs_nolelem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem);
    let mut i: i32 = (0 as i32);
    let mut diff_ms: u32 = 0 as u32;
    let mut remaining_sec: u32 = 0 as u32;
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"dfs_print_nol\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    nol = (*(dfs)).dfs_nol;
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((8192 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_NOL : %s: NOL\0".as_ptr()) as *const u8), ((b"dfs_print_nol\0".as_ptr()) as *const u8));
        }
    }
    '__kf_loop_1: while !(nol).is_null() {
        diff_ms = ((qdf_do_div(((qdf_get_monotonic_boottime()).wrapping_sub((*(nol)).nol_start_us)), (((1000 as i32)) as u32))) as u32);
        if (((*(nol)).nol_timeout_ms) > (diff_ms)) {
            diff_ms = (((*(nol)).nol_timeout_ms).wrapping_sub(diff_ms));
        } else {
            diff_ms = (0 as u32);
        }
        remaining_sec = { let __a: u32 = diff_ms; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: nol:%d channel=%d MHz width=%d MHz time left=%u seconds nol start_us=%llu\0".as_ptr()) as *const u8), ((b"dfs_print_nol\0".as_ptr()) as *const u8), { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }, (*(nol)).nol_freq, (*(nol)).nol_chwidth, remaining_sec, (*(nol)).nol_start_us);
            }
        }
        nol = (*(nol)).nol_next;
    }
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_print_nolhistory(mut dfs: *mut wlan_dfs) {
    let mut chan_list: *mut dfs_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_channel);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut nchans: i32 = 0 as i32;
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"dfs_print_nolhistory\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    nchans = dfs_get_num_chans();
    chan_list = ((__qdf_mem_malloc(((((nchans) as u64)).wrapping_mul((32u64))), ((b"dfs_print_nolhistory\0".as_ptr()) as *const u8), (((292 as i32)) as u32))) as *mut dfs_channel);
    if (!(!(chan_list).is_null())) {
        return;
    }
    utils_dfs_get_nol_history_chan_list((*(dfs)).dfs_pdev_obj, ((chan_list) as *mut core::ffi::c_void), (((((&raw mut (nchans))) as *mut i32)) as *mut u32));
    if (!((nchans) != 0)) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: zero chans\0".as_ptr()) as *const u8), ((b"dfs_print_nolhistory\0".as_ptr()) as *const u8));
            }
        }
        __qdf_mem_free(((chan_list) as *mut core::ffi::c_void));
        return;
    }
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old } }; }
            if !(((i) < (nchans))) { break '__kf_loop_1; }
            {
                qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: nolhistory = %d channel = %d MHz\0".as_ptr()) as *const u8), ((b"dfs_print_nolhistory\0".as_ptr()) as *const u8), j, ((((*(chan_list).wrapping_offset((i) as isize))).dfs_ch_freq) as i32));
            }
        }
    }
    __qdf_mem_free(((chan_list) as *mut core::ffi::c_void));
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_get_nol(mut dfs: *mut wlan_dfs, mut dfs_nol: *mut dfsreq_nolelem, mut nchan: *mut i32) {
    let mut nol: *mut dfs_nolelem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem);
    (*(nchan)) = (0 as i32);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"dfs_get_nol\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    nol = (*(dfs)).dfs_nol;
    '__kf_loop_1: while !(nol).is_null() {
        ((*(dfs_nol).wrapping_offset(((*(nchan))) as isize))).nol_freq = (((*(nol)).nol_freq) as u16);
        ((*(dfs_nol).wrapping_offset(((*(nchan))) as isize))).nol_chwidth = (((*(nol)).nol_chwidth) as u16);
        ((*(dfs_nol).wrapping_offset(((*(nchan))) as isize))).nol_start_us = (*(nol)).nol_start_us;
        ((*(dfs_nol).wrapping_offset(((*(nchan))) as isize))).nol_timeout_ms = (*(nol)).nol_timeout_ms;
        { let __lp = (nchan) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        nol = (*(nol)).nol_next;
    }
}

// source line 337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_set_nol(mut dfs: *mut wlan_dfs, mut dfs_nol: *mut dfsreq_nolelem, mut nchan: i32) {
    let mut nol_time_lft_ms: u32 = 0 as u32;
    let mut chan: dfs_channel = core::mem::zeroed::<dfs_channel>();
    let mut i: i32 = 0 as i32;
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"dfs_set_nol\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (nchan))) { break '__kf_loop_1; }
            nol_time_lft_ms = ((qdf_do_div(((qdf_get_monotonic_boottime()).wrapping_sub(((*(dfs_nol).wrapping_offset((i) as isize))).nol_start_us)), (((1000 as i32)) as u32))) as u32);
            if ((nol_time_lft_ms) < (((*(dfs_nol).wrapping_offset((i) as isize))).nol_timeout_ms)) {
                (chan).dfs_ch_freq = ((*(dfs_nol).wrapping_offset((i) as isize))).nol_freq;
                (chan).dfs_ch_flags = (0 as u64);
                (chan).dfs_ch_flagext = (0 as u16);
                nol_time_lft_ms = ((((*(dfs_nol).wrapping_offset((i) as isize))).nol_timeout_ms).wrapping_sub(nol_time_lft_ms));
                {
                    qdf_spin_lock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock), ((b"dfs_set_nol\0".as_ptr()) as *const u8));
                    dfs_nol_addchan(dfs, (chan).dfs_ch_freq, { let __a: u32 = nol_time_lft_ms; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
                    qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
                }
                utils_dfs_deliver_event((*(dfs)).dfs_pdev_obj, (chan).dfs_ch_freq, (((4 as i32)) as u32));
                utils_dfs_reg_update_nol_chan_for_freq((*(dfs)).dfs_pdev_obj, (((&raw mut (chan).dfs_ch_freq)) as *mut u16), (((1 as i32)) as u8), ((1 as i32)) != 0);
            }
        }
    }
    dfs_nol_update(dfs);
}

// source line 381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_nol_addchan(mut dfs: *mut wlan_dfs, mut freq: u16, mut dfs_nol_timeout: u32) {
    let mut nol: *mut dfs_nolelem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem);
    let mut elem: *mut dfs_nolelem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem);
    let mut prev: *mut dfs_nolelem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem);
    let mut ch_width: i32 = 0 as i32;
    '__lbl_bad: {
        ch_width = (20 as i32);
        if (!(!(dfs).is_null())) {
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs is NULL\0".as_ptr()) as *const u8), ((b"dfs_nol_addchan\0".as_ptr()) as *const u8));
                }
            }
            return;
        }
        nol = (*(dfs)).dfs_nol;
        prev = (*(dfs)).dfs_nol;
        elem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem);
        '__kf_loop_1: while !(nol).is_null() {
            if (((((*(nol)).nol_freq) == (((freq) as u32)))) && ((((*(nol)).nol_chwidth) == (((ch_width) as u32))))) {
                (*(nol)).nol_start_us = qdf_get_monotonic_boottime();
                (*(nol)).nol_timeout_ms = ((dfs_nol_timeout).wrapping_mul((((1000 as i32)) as u32)));
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((8192 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_NOL : %s: Update OS Ticks for NOL %d MHz / %d MHz\0".as_ptr()) as *const u8), ((b"dfs_nol_addchan\0".as_ptr()) as *const u8), (*(nol)).nol_freq, (*(nol)).nol_chwidth);
                    }
                }
                qdf_hrtimer_cancel((((&raw mut (*(nol)).nol_timer)) as *mut __qdf_hrtimer_data_internal_t));
                qdf_hrtimer_start((((&raw mut (*(nol)).nol_timer)) as *mut __qdf_hrtimer_data_internal_t), qdf_time_ms_to_ktime((((*(nol)).nol_timeout_ms) as u64)), (((1 as i32)) as u32));
                return;
            }
            prev = nol;
            nol = (*(nol)).nol_next;
        }
        elem = ((__qdf_mem_malloc((160u64), ((b"dfs_nol_addchan\0".as_ptr()) as *const u8), (((419 as i32)) as u32))) as *mut dfs_nolelem);
        if (!(!(elem).is_null())) {
            break '__lbl_bad;
        }
        qdf_mem_zero(((elem) as *mut core::ffi::c_void), (((160u64)) as u32));
        (*(elem)).nol_dfs = dfs;
        (*(elem)).nol_freq = ((freq) as u32);
        (*(elem)).nol_chwidth = ((ch_width) as u32);
        (*(elem)).nol_start_us = qdf_get_monotonic_boottime();
        (*(elem)).nol_timeout_ms = ((dfs_nol_timeout).wrapping_mul((((1000 as i32)) as u32)));
        (*(elem)).nol_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem);
        if !(prev).is_null() {
            (*(prev)).nol_next = elem;
        } else {
            (*(dfs)).dfs_nol = elem;
        }
        qdf_hrtimer_init((((&raw mut (*(elem)).nol_timer)) as *mut __qdf_hrtimer_data_internal_t), Some(dfs_remove_from_nol), (((1 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
        qdf_hrtimer_start((((&raw mut (*(elem)).nol_timer)) as *mut __qdf_hrtimer_data_internal_t), qdf_time_ms_to_ktime(((((dfs_nol_timeout).wrapping_mul((((1000 as i32)) as u32)))) as u64)), (((1 as i32)) as u32));
        { let __lp = ((&raw mut (*(dfs)).dfs_nol_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((8192 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_NOL : %s: new NOL channel %d MHz / %d MHz\0".as_ptr()) as *const u8), ((b"dfs_nol_addchan\0".as_ptr()) as *const u8), (*(elem)).nol_freq, (*(elem)).nol_chwidth);
            }
        }
        return;
    } // label: bad
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((8448 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_NOL | WLAN_DEBUG_DFS : %s: failed to allocate memory for nol entry\0".as_ptr()) as *const u8), ((b"dfs_nol_addchan\0".as_ptr()) as *const u8));
        }
    }
}

// source line 460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_get_nol_chfreq_and_chwidth(mut dfs_nol: *mut dfsreq_nolelem, mut nol_chfreq: *mut u32, mut nol_chwidth: *mut u32, mut index: i32) {
    if (!(!(dfs_nol).is_null())) {
        return;
    }
    (*(nol_chfreq)) = ((((*(dfs_nol).wrapping_offset((index) as isize))).nol_freq) as u32);
    (*(nol_chwidth)) = ((((*(dfs_nol).wrapping_offset((index) as isize))).nol_chwidth) as u32);
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_nol_update(mut dfs: *mut wlan_dfs) {
    let mut dfs_nol: *mut dfsreq_nolelem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfsreq_nolelem);
    let mut nlen: i32 = 0 as i32;
    if (!(((*(dfs)).dfs_nol_count) != 0)) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((8192 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_NOL : %s: dfs_nol_count is zero\0".as_ptr()) as *const u8), ((b"dfs_nol_update\0".as_ptr()) as *const u8));
            }
        }
        dfs_mlme_clist_update((*(dfs)).dfs_pdev_obj, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as i32));
        return;
    }
    dfs_nol = ((__qdf_mem_malloc((((24u64)).wrapping_mul((((*(dfs)).dfs_nol_count) as u64))), ((b"dfs_nol_update\0".as_ptr()) as *const u8), (((490 as i32)) as u32))) as *mut dfsreq_nolelem);
    if (!(!(dfs_nol).is_null())) {
        return;
    }
    {
        qdf_spin_lock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock), ((b"dfs_nol_update\0".as_ptr()) as *const u8));
        dfs_get_nol(dfs, dfs_nol, (((&raw mut (nlen))) as *mut i32));
        qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
    }
    if ((nlen) != ((*(dfs)).dfs_nol_count)) {
        {
            qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: nlen (%d) != dfs->dfs_nol_count (%d)!\0".as_ptr()) as *const u8), ((b"dfs_nol_update\0".as_ptr()) as *const u8), nlen, (*(dfs)).dfs_nol_count);
        }
    }
    dfs_mlme_clist_update((*(dfs)).dfs_pdev_obj, (((if ((nlen) > ((0 as i32))) { dfs_nol } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfsreq_nolelem) })) as *mut core::ffi::c_void), nlen);
    __qdf_mem_free(((dfs_nol) as *mut core::ffi::c_void));
}

// source line 524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_nol_free_list(mut dfs: *mut wlan_dfs) {
    let mut nol: *mut dfs_nolelem = (*(dfs)).dfs_nol;
    let mut prev: *mut dfs_nolelem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem);
    '__kf_loop_1: while !(nol).is_null() {
        prev = nol;
        nol = (*(nol)).nol_next;
        __qdf_mem_free(((prev) as *mut core::ffi::c_void));
        { let __lp = ((&raw mut (*(dfs)).dfs_nol_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if (((*(dfs)).dfs_nol_count) < ((0 as i32))) {
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs_nol_count < 0\0".as_ptr()) as *const u8), ((b"dfs_nol_free_list\0".as_ptr()) as *const u8));
                }
            }
        }
    }
    (*(dfs)).dfs_nol = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem);
}

// source line 545
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_nol_timer_cleanup(mut dfs: *mut wlan_dfs) {
    let mut nol: *mut dfs_nolelem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem);
    let mut nol_freq: u16 = 0 as u16;
    '__kf_loop_1: while ((1 as i32)) != 0 {
        qdf_spin_lock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock), ((b"dfs_nol_timer_cleanup\0".as_ptr()) as *const u8));
        nol = (*(dfs)).dfs_nol;
        if !(nol).is_null() {
            (*(dfs)).dfs_nol = (*(nol)).nol_next;
            { let __lp = ((&raw mut (*(dfs)).dfs_nol_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            nol_freq = (((*(nol)).nol_freq) as u16);
            qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
            utils_dfs_reg_update_nol_chan_for_freq((*(dfs)).dfs_pdev_obj, (((&raw mut (nol_freq))) as *mut u16), (((1 as i32)) as u8), ((0 as i32)) != 0);
            qdf_hrtimer_kill((((&raw mut (*(nol)).nol_timer)) as *mut __qdf_hrtimer_data_internal_t));
            __qdf_mem_free(((nol) as *mut core::ffi::c_void));
        } else {
            qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
            break '__kf_loop_1;
        }
    }
}

// source line 574
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_nol_workqueue_cleanup(mut dfs: *mut wlan_dfs) {
    qdf_flush_work((((&raw mut (*(dfs)).dfs_nol_elem_free_work)) as *mut __qdf_work_t));
}

// source line 579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_get_use_nol(mut dfs: *mut wlan_dfs) -> i32 {
    return (*(dfs)).dfs_use_nol;
}

// source line 584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_get_nol_timeout(mut dfs: *mut wlan_dfs) -> i32 {
    return (*(dfs)).wlan_dfs_nol_timeout;
}

// source line 589
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_getnol(mut dfs: *mut wlan_dfs, mut dfs_nolinfo: *mut core::ffi::c_void) {
    let mut nolinfo: *mut dfsreq_nolinfo = ((dfs_nolinfo) as *mut dfsreq_nolinfo);
    {
        qdf_spin_lock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock), ((b"dfs_getnol\0".as_ptr()) as *const u8));
        dfs_get_nol(dfs, (((&raw mut (*(nolinfo)).dfs_nol)) as *mut dfsreq_nolelem), (((((&raw mut (*(nolinfo)).dfs_ch_nchans)) as *mut u32)) as *mut i32));
        qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
    }
}

