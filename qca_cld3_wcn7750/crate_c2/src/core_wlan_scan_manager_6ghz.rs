// ===========================================================================
// LAYER 1: Module Core Logic — wlan_scan_manager_6ghz
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/core/src/wlan_scan_manager_6ghz.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 53
unsafe extern "C" fn scm_sort_6ghz_channel_list(mut vdev: *mut wlan_objmgr_vdev, mut chan_list: *mut chan_list) {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = (0 as u8);
    let mut max: u8 = 0 as u8;
    let mut tmp_list_count: u8 = 0 as u8;
    let mut channel: *mut meta_rnr_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut meta_rnr_channel);
    let mut temp_list: [chan_info; 101] = core::mem::zeroed::<[chan_info; 101]>();
    let mut rnr_chan_info: *mut rnr_chan_weight = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rnr_chan_weight);
    let mut temp: rnr_chan_weight = core::mem::zeroed::<rnr_chan_weight>();
    let mut weight: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Psoc is NULL\0".as_ptr()) as *const u8), ((b"scm_sort_6ghz_channel_list\0".as_ptr()) as *const u8));
        return;
    }
    scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"scm_sort_6ghz_channel_list\0".as_ptr()) as *const u8), (((70 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(chan_list)).num_chan) as i32)))) { break '__kf_loop_1; }
            if wlan_reg_is_6ghz_chan_freq(((((*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).freq) as u16)) {
                (*((((&raw mut (temp_list))) as *mut chan_info)).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset((i) as isize));
            }
        }
    }
    tmp_list_count = j;
    __qdf_trace_noop((((21 as i32)) as u32), ((b"Total 6 GHz channels %d\0".as_ptr()) as *const u8), ((tmp_list_count) as i32));
    if ((((tmp_list_count) as i32)) <= ((1 as i32))) {
        return;
    }
    rnr_chan_info = ((__qdf_mem_malloc((((16u64)).wrapping_mul(((tmp_list_count) as u64))), ((b"scm_sort_6ghz_channel_list\0".as_ptr()) as *const u8), (((85 as i32)) as u32))) as *mut rnr_chan_weight);
    if (!(!(rnr_chan_info).is_null())) {
        return;
    }
    qdf_mutex_acquire((((&raw mut ((*(scan_obj)).rnr_channel_db).rnr_db_lock)) as *mut qdf_lock_s));
    {
        { { let __v: u8 = (0 as u8); i = __v; __v }; { let __v: u8 = (0 as u8); j = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((tmp_list_count) as i32)))) { break '__kf_loop_2; }
            channel = scm_get_chan_meta(psoc, ((*((((&raw mut (temp_list))) as *mut chan_info)).wrapping_offset((i) as isize))).freq);
            if (!(!(channel).is_null())) {
                continue '__kf_loop_2;
            }
            weight = (((((*(channel)).bss_beacon_probe_count).wrapping_mul((((5 as i32)) as u32)))).wrapping_add((((*(channel)).saved_profile_count).wrapping_mul((((10 as i32)) as u32)))));
            ((*(rnr_chan_info).wrapping_offset((j) as isize))).weight = weight;
            ((*(rnr_chan_info).wrapping_offset((j) as isize))).chan_freq = ((*((((&raw mut (temp_list))) as *mut chan_info)).wrapping_offset((i) as isize))).freq;
            ((*(rnr_chan_info).wrapping_offset((j) as isize))).phymode = ((*((((&raw mut (temp_list))) as *mut chan_info)).wrapping_offset((i) as isize))).phymode;
            ((*(rnr_chan_info).wrapping_offset((j) as isize))).flags = ((*((((&raw mut (temp_list))) as *mut chan_info)).wrapping_offset((i) as isize))).flags;
            { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            if (((weight) != 0) || (((*(channel)).bss_beacon_probe_count) != 0)) {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"Freq %d weight %d bcn_cnt %d\0".as_ptr()) as *const u8), ((*((((&raw mut (temp_list))) as *mut chan_info)).wrapping_offset((i) as isize))).freq, weight, (*(channel)).bss_beacon_probe_count);
            }
        }
    }
    qdf_mutex_release((((&raw mut ((*(scan_obj)).rnr_channel_db).rnr_db_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((tmp_list_count) as i32)).wrapping_sub((1 as i32)))))) { break '__kf_loop_3; }
            max = i;
            {
                j = ((((((i) as i32)).wrapping_add((1 as i32)))) as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((tmp_list_count) as i32)))) { break '__kf_loop_4; }
                    if ((((*(rnr_chan_info).wrapping_offset((j) as isize))).weight) > (((*(rnr_chan_info).wrapping_offset((max) as isize))).weight)) {
                        max = j;
                    }
                }
            }
            if ((((max) as i32)) != (((i) as i32))) {
                qdf_mem_copy((((((&raw mut (temp))) as *mut rnr_chan_weight)) as *mut core::ffi::c_void), ((((((rnr_chan_info).wrapping_offset((max) as isize))) as *mut rnr_chan_weight)) as *const core::ffi::c_void), (((16u64)) as u32));
                qdf_mem_copy(((((((rnr_chan_info).wrapping_offset((max) as isize))) as *mut rnr_chan_weight)) as *mut core::ffi::c_void), ((((((rnr_chan_info).wrapping_offset((i) as isize))) as *mut rnr_chan_weight)) as *const core::ffi::c_void), (((16u64)) as u32));
                qdf_mem_copy(((((((rnr_chan_info).wrapping_offset((i) as isize))) as *mut rnr_chan_weight)) as *mut core::ffi::c_void), (((((&raw mut (temp))) as *mut rnr_chan_weight)) as *const core::ffi::c_void), (((16u64)) as u32));
            }
        }
    }
    {
        { { let __v: u8 = (0 as u8); i = __v; __v }; { let __v: u8 = (0 as u8); j = __v; __v } };
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as i32)) < ((102 as i32)))) && (((((j) as i32)) < (((tmp_list_count) as i32)))))) { break '__kf_loop_5; }
            if wlan_reg_is_6ghz_chan_freq(((((*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).freq) as u16)) {
                ((*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).freq = ((*(rnr_chan_info).wrapping_offset((j) as isize))).chan_freq;
                ((*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).flags = ((*(rnr_chan_info).wrapping_offset((j) as isize))).flags;
                ((*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).phymode = ((*(rnr_chan_info).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize))).phymode;
            }
        }
    }
    __qdf_mem_free(((rnr_chan_info) as *mut core::ffi::c_void));
}

// source line 143
unsafe extern "C" fn scm_update_rnr_info(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut scan_start_request) {
    let mut i: u8 = 0 as u8;
    let mut idx: u8 = 0 as u8;
    let mut num_bssid: u8 = 0 as u8;
    let mut num_ssid: u8 = 0 as u8;
    let mut total_count: u8 = 0 as u8;
    let mut freq_start: u8 = 0 as u8;
    let mut freq: u32 = 0 as u32;
    let mut chan: *mut meta_rnr_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut meta_rnr_channel);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut rnr_node: *mut scan_rnr_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_rnr_node);
    let mut chan_list: *mut chan_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut chan_list);
    let mut status: u32 = 0 as u32;
    let mut hint: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                num_bssid = (0 as u8);
                num_ssid = (0 as u8);
                total_count = (((15 as i32)) as u8);
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                hint = ((0 as i32)) != 0;
                if (!(!(req).is_null())) {
                    return;
                }
                chan_list = (((&raw mut ((*(req)).scan_req).chan_list)) as *mut chan_list);
                i = (0 as u8);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((((i) as i32)) < ((((*(chan_list)).num_chan) as i32))))) {
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                freq = ((*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).freq;
                chan = scm_get_chan_meta(psoc, freq);
                if (((!(!(chan).is_null()))) || ((((qdf_list_empty((((&raw mut (*(chan)).rnr_list)) as *mut qdf_list_s))) as i32)) != 0)) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                freq_start = num_ssid;
                qdf_list_peek_front((((&raw mut (*(chan)).rnr_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_1
            2 => {
                if (!(((!(cur_node).is_null()) && ((((total_count) as i32)) != 0)))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                rnr_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_rnr_node) };
                if (((!(qdf_is_macaddr_zero((((((&raw mut ((*(rnr_node)).entry).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))))) && (((((num_bssid) as i32)) < ((10 as i32))))) {
                    qdf_mem_copy((((((&raw mut ((*((((&raw mut ((*(req)).scan_req).hint_bssid)) as *mut hint_bssid)).wrapping_offset((num_bssid) as isize))).bssid)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut ((*(rnr_node)).entry).bssid)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                    ((*((((&raw mut ((*(req)).scan_req).hint_bssid)) as *mut hint_bssid)).wrapping_offset(({ let __old = num_bssid; let __nv = (__old).wrapping_add(1); num_bssid = __nv; __old }) as isize))).freq_flags = ((freq) << (((16 as i32)) as u32));
                    hint = ((1 as i32)) != 0;
                }
                if (((((*(rnr_node)).entry).short_ssid) != 0) && (((((num_ssid) as i32)) < ((10 as i32))))) {
                    {
                        idx = freq_start;
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                            if !(((((idx) as i32)) < (((num_ssid) as i32)))) { break '__kf_loop_1; }
                            if ((((*(rnr_node)).entry).short_ssid) == (((*((((&raw mut ((*(req)).scan_req).hint_s_ssid)) as *mut hint_short_ssid)).wrapping_offset((idx) as isize))).short_ssid)) {
                                __kforge_lbl = 3; continue '__kforge_sm;
                            }
                        }
                    }
                    ((*((((&raw mut ((*(req)).scan_req).hint_s_ssid)) as *mut hint_short_ssid)).wrapping_offset((num_ssid) as isize))).short_ssid = ((*(rnr_node)).entry).short_ssid;
                    ((*((((&raw mut ((*(req)).scan_req).hint_s_ssid)) as *mut hint_short_ssid)).wrapping_offset(({ let __old = num_ssid; let __nv = (__old).wrapping_add(1); num_ssid = __nv; __old }) as isize))).freq_flags = ((freq) << (((16 as i32)) as u32));
                    hint = ((1 as i32)) != 0;
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: peek_next
            3 => {
                if hint {
                    { let __old = total_count; let __nv = (__old).wrapping_sub(1); total_count = __nv; __old };
                    hint = ((0 as i32)) != 0;
                }
                status = qdf_list_peek_next((((&raw mut (*(chan)).rnr_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
                if (((0 as u32)) != (status)) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                cur_node = next_node;
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                __kforge_lbl = 2; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_wend_1
            4 => {
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            5 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            6 => {
                ((*(req)).scan_req).num_hint_bssid = ((num_bssid) as u32);
                ((*(req)).scan_req).num_hint_s_ssid = ((num_ssid) as u32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_add_rnr_info(mut pdev: *mut wlan_objmgr_pdev, mut req: *mut scan_start_request) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut rnr_db: *mut channel_list_db = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_list_db);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    rnr_db = scm_get_rnr_channel_db(psoc);
    if (!(!(rnr_db).is_null())) {
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(rnr_db)).rnr_db_lock)) as *mut qdf_lock_s));
    { let __lp = ((&raw mut (*(rnr_db)).scan_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((((*(rnr_db)).scan_count) as i32)) >= ((2 as i32))) {
        (*(rnr_db)).scan_count = (0 as u8);
        scm_rnr_db_flush(psoc);
        scm_update_rnr_from_scan_cache(pdev);
    }
    scm_update_rnr_info(psoc, req);
    qdf_mutex_release((((&raw mut (*(rnr_db)).rnr_db_lock)) as *mut qdf_lock_s));
}

// source line 264
#[inline(always)]
unsafe extern "C" fn scm_is_full_scan_by_userspace(mut chan_list: *mut chan_list) -> bool {
    return (((((*(chan_list)).num_chan) as i32)) >= ((11 as i32)));
}

// source line 270
#[inline(always)]
unsafe extern "C" fn scm_is_scan_type_exempted_from_optimization(mut req: *mut scan_start_request) -> bool {
    return ((((*(req)).scan_req).scan_type) == ((((3 as i32)) as u32)));
}

// source line 276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_add_all_valid_6g_channels(mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut chan_list, mut num_scan_ch: *mut u8, mut is_colocated_6ghz_scan_enabled: bool) {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut freq_idx: u32 = 0 as u32;
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut found: bool = false;
    let mut status: u32 = 0 as u32;
    let mut temp_num_chan: u8 = (0 as u8);
    if (!(is_colocated_6ghz_scan_enabled)) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"flag is not set in scan req\0".as_ptr()) as *const u8));
        return;
    }
    cur_chan_list = ((__qdf_mem_malloc((3672 as u64), ((b"scm_add_all_valid_6g_channels\0".as_ptr()) as *const u8), (((294 as i32)) as u32))) as *mut regulatory_channel);
    if (!(!(cur_chan_list).is_null())) {
        return;
    }
    status = wlan_reg_get_current_chan_list(pdev, cur_chan_list);
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((cur_chan_list) as *mut core::ffi::c_void));
        __qdf_trace_noop((((21 as i32)) as u32), ((b"Failed to get cur_chan list\0".as_ptr()) as *const u8));
        return;
    }
    freq_idx = wlan_reg_get_chan_enum_for_freq(((wlan_reg_min_6ghz_chan_freq()) as u32));
    if reg_is_chan_enum_invalid(freq_idx) {
        return;
    }
    __qdf_trace_noop((((21 as i32)) as u32), ((b"freq_idx:%d\0".as_ptr()) as *const u8), freq_idx);
    temp_num_chan = (*(chan_list)).num_chan;
    {
        i = ((freq_idx) as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((102 as i32)))) { break '__kf_loop_1; }
            found = ((0 as i32)) != 0;
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((temp_num_chan) as i32)))) { break '__kf_loop_2; }
                    if ((((*(cur_chan_list).wrapping_offset((i) as isize))).center_freq) == (((*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset((j) as isize))).freq)) {
                        found = ((1 as i32)) != 0;
                        break '__kf_loop_2;
                    }
                }
            }
            if (((((!(found))) && (((((*(cur_chan_list).wrapping_offset((i) as isize))).state) != ((0 as u32)))))) && (((((*(cur_chan_list).wrapping_offset((i) as isize))).state) != ((((4 as i32)) as u32))))) {
                ((*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset(((*(chan_list)).num_chan) as isize))).freq = ((*(cur_chan_list).wrapping_offset((i) as isize))).center_freq;
                ((*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset(((*(chan_list)).num_chan) as isize))).flags = (((1 as i32)) as u32);
                { let __lp = ((&raw mut (*(chan_list)).num_chan)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
    __qdf_trace_noop((((21 as i32)) as u32), ((b"prev num_chan:%d, current num_chan:%d\0".as_ptr()) as *const u8), ((temp_num_chan) as i32), (((*(chan_list)).num_chan) as i32));
    (*(num_scan_ch)) = (*(chan_list)).num_chan;
    __qdf_mem_free(((cur_chan_list) as *mut core::ffi::c_void));
}

// source line 338
unsafe extern "C" fn scm_copy_valid_channels(mut psoc: *mut wlan_objmgr_psoc, mut scan_mode: u32, mut req: *mut scan_start_request, mut num_scan_ch: *mut u8) {
    let mut i: u8 = 0 as u8;
    let mut num_ch: u8 = (*(num_scan_ch));
    let mut chan_list: *mut chan_list = (((&raw mut ((*(req)).scan_req).chan_list)) as *mut chan_list);
    let mut freq: u32 = 0 as u32;
    (*(chan_list)).num_chan = (({ let mut __UNIQUE_ID_x__1166: u8 = (*(chan_list)).num_chan;
let mut __UNIQUE_ID_y__1167: u8 = (((102 as i32)) as u8);
{
    {
    }
}
(if ((((__UNIQUE_ID_x__1166) as i32)) < (((__UNIQUE_ID_y__1167) as i32))) { ((__UNIQUE_ID_x__1166) as i32) } else { ((__UNIQUE_ID_y__1167) as i32) }) }) as u8);
    let __kf_sw_s_1: usize = match ((scan_mode) as i128) {
        0 => 0,
        1 => 1,
        4 => 2,
        _ => 3,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((((*(chan_list)).num_chan) as i32)))) { break '__kf_loop_2; }
                    if (!(wlan_reg_is_6ghz_chan_freq(((((*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).freq) as u16)))) {
                        (*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset(({ let __old = num_ch; let __nv = (__old).wrapping_add(1); num_ch = __nv; __old }) as isize)) = (*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset((i) as isize));
                    }
                }
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 2 {
            if (((!(scm_is_6ghz_scan_optimization_supported(psoc)))) && ((!(scm_is_scan_type_exempted_from_optimization(req))))) {
                {
                    i = (0 as u8);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((((*(chan_list)).num_chan) as i32)))) { break '__kf_loop_3; }
                        freq = ((*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).freq;
                        if (((!(wlan_reg_is_6ghz_chan_freq(((freq) as u16))))) || ((((((wlan_reg_is_6ghz_chan_freq(((freq) as u16))) as i32)) != 0) && ((((wlan_reg_is_6ghz_psc_chan_freq(((freq) as u16))) as i32)) != 0)))) {
                            (*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset(({ let __old = num_ch; let __nv = (__old).wrapping_add(1); num_ch = __nv; __old }) as isize)) = (*((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset((i) as isize));
                        }
                    }
                }
                break '__kf_sw_1;
            }
        }
        if __kf_sw_s_1 <= 3 {
            num_ch = (*(chan_list)).num_chan;
        }
    }
    (*(num_scan_ch)) = num_ch;
}

// source line 400
#[inline(always)]
unsafe extern "C" fn scm_set_rnr_flag_non_psc_6g_ch(mut chan: *mut chan_info, mut num_chan: u8) {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_chan) as i32)))) { break '__kf_loop_1; }
            if (((((wlan_reg_is_6ghz_chan_freq(((((*(chan).wrapping_offset((i) as isize))).freq) as u16))) as i32)) != 0) && ((!(wlan_reg_is_6ghz_psc_chan_freq(((((*(chan).wrapping_offset((i) as isize))).freq) as u16)))))) {
                ((*(chan).wrapping_offset((i) as isize))).flags = (((1 as i32)) as u32);
            }
        }
    }
}

// source line 411
#[inline(always)]
unsafe extern "C" fn scm_set_rnr_flag_all_6g_ch(mut chan: *mut chan_info, mut num_chan: u8) {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_chan) as i32)))) { break '__kf_loop_1; }
            if wlan_reg_is_6ghz_chan_freq(((((*(chan).wrapping_offset((i) as isize))).freq) as u16)) {
                ((*(chan).wrapping_offset((i) as isize))).flags = (((1 as i32)) as u32);
            }
        }
    }
}

// source line 420
unsafe extern "C" fn scm_is_duty_cycle_scan(mut scan_obj: *mut wlan_scan_obj) -> bool {
    let mut duty_cycle: bool = ((0 as i32)) != 0;
    { let __lp = ((&raw mut (*(scan_obj)).duty_cycle_cnt_6ghz)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((((*(scan_obj)).duty_cycle_cnt_6ghz) as i32)) == ((1 as i32))) {
        duty_cycle = ((1 as i32)) != 0;
    }
    if ((((((*(scan_obj)).scan_def).duty_cycle_6ghz) as i32)) == ((((*(scan_obj)).duty_cycle_cnt_6ghz) as i32))) {
        (*(scan_obj)).duty_cycle_cnt_6ghz = (0 as u16);
    }
    return duty_cycle;
}

// source line 434
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_is_6ghz_scan_optimization_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (wlan_psoc_nif_fw_ext_cap_get(psoc, (((16777216 as i32)) as u32))) != 0;
}

// source line 440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_add_channel_flags(mut vdev: *mut wlan_objmgr_vdev, mut chan_list: *mut chan_list, mut num_chan: *mut u8, mut is_colocated_6ghz_scan_enabled: bool, mut is_pno_scan: bool) {
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut scan_mode: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut num_scan_chan: u8 = (*(num_chan));
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return;
    }
    scan_obj = wlan_vdev_get_scan_obj(vdev);
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_obj is NULL\0".as_ptr()) as *const u8), ((b"scm_add_channel_flags\0".as_ptr()) as *const u8));
        return;
    }
    scan_mode = ((*(scan_obj)).scan_def).scan_mode_6g;
    let __kf_sw_s_1: usize = match ((scan_mode) as i128) {
        3 => 0,
        1 => 1,
        4 => 2,
        5 => 3,
        2 => 4,
        _ => 5,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            scm_set_rnr_flag_all_6g_ch((((((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset(((0 as i32)) as isize))) as *mut chan_info), num_scan_chan);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 1 {
            scm_set_rnr_flag_non_psc_6g_ch((((((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset(((0 as i32)) as isize))) as *mut chan_info), num_scan_chan);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 3 {
            if (((!(is_pno_scan))) && ((!(scm_is_duty_cycle_scan(scan_obj))))) {
                scm_set_rnr_flag_all_6g_ch((((((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset(((0 as i32)) as isize))) as *mut chan_info), num_scan_chan);
            } else {
                if ((scan_mode) == ((((4 as i32)) as u32))) {
                    if (!(is_pno_scan)) {
                        scm_set_rnr_flag_non_psc_6g_ch((((((((&raw mut (*(chan_list)).chan)) as *mut chan_info)).wrapping_offset(((0 as i32)) as isize))) as *mut chan_info), num_scan_chan);
                    }
                }
            }
        }
        if __kf_sw_s_1 <= 4 {
            scm_add_all_valid_6g_channels(pdev, chan_list, num_chan, is_colocated_6ghz_scan_enabled);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            break '__kf_sw_1;
        }
    }
}

// source line 520
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_update_6ghz_channel_list(mut req: *mut scan_start_request, mut scan_obj: *mut wlan_scan_obj) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut chan_list: *mut chan_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut chan_list);
    let mut scan_mode: u32 = 0 as u32;
    let mut num_scan_ch: u8 = 0 as u8;
    let mut op_mode: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_end: {
        vdev = (*(req)).vdev;
        chan_list = (((&raw mut ((*(req)).scan_req).chan_list)) as *mut chan_list);
        num_scan_ch = (0 as u8);
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            return;
        }
        psoc = wlan_pdev_get_psoc(pdev);
        op_mode = wlan_vdev_mlme_get_opmode((*(req)).vdev);
        if ((((((((op_mode) == ((((1 as i32)) as u32)))) || (((op_mode) == ((((7 as i32)) as u32)))))) || (((op_mode) == ((((2 as i32)) as u32)))))) || (((op_mode) == ((((3 as i32)) as u32))))) {
            return;
        }
        if (!(wlan_reg_is_6ghz_band_set(pdev))) {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"6 GHz band disabled.\0".as_ptr()) as *const u8));
            return;
        }
        scan_mode = ((*(scan_obj)).scan_def).scan_mode_6g;
        __qdf_trace_noop((((21 as i32)) as u32), ((b"6g scan mode %d\0".as_ptr()) as *const u8), scan_mode);
        if ((((((scan_mode) != ((0 as u32)))) && ((((scm_is_full_scan_by_userspace(chan_list)) as i32)) != 0))) && ((!(scm_is_scan_type_exempted_from_optimization(req))))) {
            scm_add_rnr_info(pdev, req);
        }
        scm_copy_valid_channels(psoc, scan_mode, req, (((&raw mut (num_scan_ch))) as *mut u8));
        if (((((!(scm_is_full_scan_by_userspace(chan_list)))) || ((!(scm_is_6ghz_scan_optimization_supported(psoc)))))) || ((((scm_is_scan_type_exempted_from_optimization(req)) as i32)) != 0)) {
            break '__lbl_end;
        }
        scm_add_channel_flags(vdev, chan_list, (((&raw mut (num_scan_ch))) as *mut u8), (scan_req_params::__bf_get_scan_policy_colocated_6ghz((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) != 0, ((0 as i32)) != 0);
    } // label: end
    (*(chan_list)).num_chan = num_scan_ch;
    scm_sort_6ghz_channel_list((*(req)).vdev, (((&raw mut ((*(req)).scan_req).chan_list)) as *mut chan_list));
}

