// ===========================================================================
// LAYER 1: Module Core Logic — reg_lte
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_lte.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 45
unsafe extern "C" fn reg_process_ch_avoid_freq(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut ch_loop: u32 = 0 as u32;
    let mut start_ch_idx: u32 = 0 as u32;
    let mut end_ch_idx: u32 = 0 as u32;
    let mut start_channel: u8 = 0 as u8;
    let mut end_channel: u8 = 0 as u8;
    let mut i: u32 = 0 as u32;
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut range: *mut ch_avoid_freq_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_avoid_freq_type);
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_process_ch_avoid_freq\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*(psoc_priv_obj)).avoid_freq_list).ch_avoid_range_cnt))) { break '__kf_loop_1; }
            if ((((((*(psoc_priv_obj)).unsafe_chan_list).chan_cnt) as i32)) >= ((102 as i32))) {
                qdf_trace_msg((((81 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: LTE Coex unsafe channel list full\0".as_ptr()) as *const u8), ((b"reg_process_ch_avoid_freq\0".as_ptr()) as *const u8));
                break '__kf_loop_1;
            }
            start_ch_idx = (((102 as i32)) as u32);
            end_ch_idx = (((102 as i32)) as u32);
            range = (((((((&raw mut ((*(psoc_priv_obj)).avoid_freq_list).avoid_freq_range)) as *mut ch_avoid_freq_type)).wrapping_offset((i) as isize))) as *mut ch_avoid_freq_type);
            start_channel = reg_freq_to_chan(pdev, (*(range)).start_freq);
            end_channel = reg_freq_to_chan(pdev, (*(range)).end_freq);
            __qdf_trace_noop((((81 as i32)) as u32), ((b"start: freq %d, ch %d, end: freq %d, ch %d\0".as_ptr()) as *const u8), (*(range)).start_freq, ((start_channel) as i32), (*(range)).end_freq, ((end_channel) as i32));
            if ((((((start_channel) as i32)) == ((0 as i32)))) || (((((end_channel) as i32)) == ((0 as i32))))) {
                continue '__kf_loop_1;
            }
            {
                ch_loop = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = ch_loop; let __nv = (__old).wrapping_add(1); ch_loop = __nv; __old }; }
                    if !(((ch_loop) < ((((102 as i32)) as u32)))) { break '__kf_loop_2; }
                    if ((((*(channel_map).wrapping_offset((ch_loop) as isize))).center_freq) >= ((*(range)).start_freq)) {
                        start_ch_idx = ch_loop;
                        break '__kf_loop_2;
                    }
                }
            }
            {
                ch_loop = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = ch_loop; let __nv = (__old).wrapping_add(1); ch_loop = __nv; __old }; }
                    if !(((ch_loop) < ((((102 as i32)) as u32)))) { break '__kf_loop_3; }
                    if ((((*(channel_map).wrapping_offset((ch_loop) as isize))).center_freq) >= ((*(range)).end_freq)) {
                        end_ch_idx = ch_loop;
                        if ((((*(channel_map).wrapping_offset((ch_loop) as isize))).center_freq) > ((*(range)).end_freq)) {
                            { let __old = end_ch_idx; let __nv = (__old).wrapping_sub(1); end_ch_idx = __nv; __old };
                        }
                        break '__kf_loop_3;
                    }
                }
            }
            if (((((reg_is_chan_enum_invalid(start_ch_idx)) as i32)) != 0) || ((((reg_is_chan_enum_invalid(end_ch_idx)) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            {
                ch_loop = start_ch_idx;
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = ch_loop; let __nv = (__old).wrapping_add(1); ch_loop = __nv; __old }; }
                    if !(((ch_loop) <= (end_ch_idx))) { break '__kf_loop_4; }
                    (*((((&raw mut ((*(psoc_priv_obj)).unsafe_chan_list).chan_freq_list)) as *mut u16)).wrapping_offset(({ let __lp = ((&raw mut ((*(psoc_priv_obj)).unsafe_chan_list).chan_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((((*(channel_map).wrapping_offset((ch_loop) as isize))).center_freq) as u16);
                    if ((((((*(psoc_priv_obj)).unsafe_chan_list).chan_cnt) as i32)) >= ((102 as i32))) {
                        qdf_trace_msg((((81 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: LTECoex unsafe ch list full\0".as_ptr()) as *const u8), ((b"reg_process_ch_avoid_freq\0".as_ptr()) as *const u8));
                        break '__kf_loop_4;
                    }
                }
            }
        }
    }
    if (!((((*(psoc_priv_obj)).unsafe_chan_list).chan_cnt) != 0)) {
        return (0 as u32);
    }
    {
        ch_loop = (0 as u32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = ch_loop; let __nv = (__old).wrapping_add(1); ch_loop = __nv; __old }; }
            if !(((ch_loop) < (((((*(psoc_priv_obj)).unsafe_chan_list).chan_cnt) as u32)))) { break '__kf_loop_5; }
            if ((ch_loop) >= ((((102 as i32)) as u32))) {
                break '__kf_loop_5;
            }
            __qdf_trace_noop((((81 as i32)) as u32), ((b"Unsafe freq %d\0".as_ptr()) as *const u8), (((*((((&raw mut ((*(psoc_priv_obj)).unsafe_chan_list).chan_freq_list)) as *mut u16)).wrapping_offset((ch_loop) as isize))) as i32));
        }
    }
    return (0 as u32);
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_update_unsafe_ch(mut psoc: *mut wlan_objmgr_psoc, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut pdev: *mut wlan_objmgr_pdev = ((object) as *mut wlan_objmgr_pdev);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut status: u32 = 0 as u32;
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_update_unsafe_ch\0".as_ptr()) as *const u8));
        return;
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_update_unsafe_ch\0".as_ptr()) as *const u8));
        return;
    }
    if ((*(psoc_priv_obj)).ch_avoid_ind) != 0 {
        status = reg_process_ch_avoid_freq(psoc, pdev);
        if (((0 as u32)) != (status)) {
            (*(psoc_priv_obj)).ch_avoid_ind = (0 as u8);
        }
    }
    reg_compute_pdev_current_chan_list(pdev_priv_obj);
    status = reg_send_scheduler_msg_nb(psoc, pdev);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: channel change msg schedule failed\0".as_ptr()) as *const u8), ((b"reg_update_unsafe_ch\0".as_ptr()) as *const u8));
    }
}

// source line 176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_process_ch_avoid_event(mut psoc: *mut wlan_objmgr_psoc, mut ch_avoid_event: *mut ch_avoid_ind_type) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_process_ch_avoid_event\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if reg_check_coex_unsafe_nb_user_prefer(psoc) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: skipping LTE Coex unsafe channel change\0".as_ptr()) as *const u8), ((b"reg_process_ch_avoid_event\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((0 as u32)) == ((*(psoc_priv_obj)).restart_beaconing)) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"skipping all LTE Coex unsafe channel range\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"band count %d\0".as_ptr()) as *const u8), (*(ch_avoid_event)).ch_avoid_range_cnt);
    qdf_mem_zero((((((&raw mut (*(psoc_priv_obj)).avoid_freq_list)) as *mut ch_avoid_ind_type)) as *mut core::ffi::c_void), (((680u64)) as u32));
    qdf_mem_zero((((((&raw mut (*(psoc_priv_obj)).unsafe_chan_list)) as *mut unsafe_ch_list)) as *mut core::ffi::c_void), (((720u64)) as u32));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ch_avoid_event)).ch_avoid_range_cnt))) { break '__kf_loop_1; }
            if (((((((2 as i32)) as u32)) == ((*(psoc_priv_obj)).restart_beaconing))) && (((((((*((((&raw mut (*(ch_avoid_event)).avoid_freq_range)) as *mut ch_avoid_freq_type)).wrapping_offset((i) as isize))).start_freq) >= (((*(channel_map).wrapping_offset(((14 as i32)) as isize))).center_freq))) && (((((*((((&raw mut (*(ch_avoid_event)).avoid_freq_range)) as *mut ch_avoid_freq_type)).wrapping_offset((i) as isize))).start_freq) <= (((*(channel_map).wrapping_offset(((41 as i32)) as isize))).center_freq)))))) {
                __qdf_trace_noop((((81 as i32)) as u32), ((b"skipping 5Ghz LTE Coex unsafe channel range\0".as_ptr()) as *const u8));
                continue '__kf_loop_1;
            }
            ((*((((&raw mut ((*(psoc_priv_obj)).avoid_freq_list).avoid_freq_range)) as *mut ch_avoid_freq_type)).wrapping_offset((i) as isize))).start_freq = ((*((((&raw mut (*(ch_avoid_event)).avoid_freq_range)) as *mut ch_avoid_freq_type)).wrapping_offset((i) as isize))).start_freq;
            ((*((((&raw mut ((*(psoc_priv_obj)).avoid_freq_list).avoid_freq_range)) as *mut ch_avoid_freq_type)).wrapping_offset((i) as isize))).end_freq = ((*((((&raw mut (*(ch_avoid_event)).avoid_freq_range)) as *mut ch_avoid_freq_type)).wrapping_offset((i) as isize))).end_freq;
        }
    }
    ((*(psoc_priv_obj)).avoid_freq_list).ch_avoid_range_cnt = (*(ch_avoid_event)).ch_avoid_range_cnt;
    (*(psoc_priv_obj)).ch_avoid_ind = (((1 as i32)) as u8);
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((22 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error taking psoc ref cnt\0".as_ptr()) as *const u8), ((b"reg_process_ch_avoid_event\0".as_ptr()) as *const u8));
        return status;
    }
    status = wlan_objmgr_iterate_obj_list(psoc, (((1 as i32)) as u32), Some(reg_update_unsafe_ch), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((1 as i32)) as u8), (((22 as i32)) as u32));
    wlan_objmgr_psoc_release_ref(psoc, (((22 as i32)) as u32));
    return status;
}

