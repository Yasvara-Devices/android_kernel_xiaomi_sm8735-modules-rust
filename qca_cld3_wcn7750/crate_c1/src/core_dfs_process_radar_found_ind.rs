// ===========================================================================
// LAYER 1: Module Core Logic — dfs_process_radar_found_ind
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/misc/dfs_process_radar_found_ind.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_set_nol_subchannel_marking(mut dfs: *mut wlan_dfs, mut nol_subchannel_marking: bool) -> i32 {
    let mut status: u32 = (0 as u32);
    if (!(!(dfs).is_null())) {
        return ((5 as i32)).wrapping_neg();
    }
    (*(dfs)).dfs_use_nol_subchannel_marking = nol_subchannel_marking;
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: NOL subchannel marking is %s \0".as_ptr()) as *const u8), ((b"dfs_set_nol_subchannel_marking\0".as_ptr()) as *const u8), (if (((nol_subchannel_marking) as i32)) != 0 { ((b"set\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
        }
    }
    if (*(dfs)).dfs_is_offload_enabled {
        status = tgt_dfs_send_subchan_marking((*(dfs)).dfs_pdev_obj, nol_subchannel_marking);
    }
    return qdf_status_to_os_return(status);
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_get_nol_subchannel_marking(mut dfs: *mut wlan_dfs, mut nol_subchannel_marking: *mut bool) -> i32 {
    if (!(!(dfs).is_null())) {
        return ((5 as i32)).wrapping_neg();
    }
    (*(nol_subchannel_marking)) = (*(dfs)).dfs_use_nol_subchannel_marking;
    return (0 as i32);
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_radar_add_channel_list_to_nol_for_freq(mut dfs: *mut wlan_dfs, mut freq_list: *mut u16, mut nol_freq_list: *mut u16, mut num_channels: *mut u8) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut last_chan_freq: u16 = (0 as u16);
    let mut num_ch: u8 = (0 as u8);
    if (((((*(num_channels))) as i32)) > ((16 as i32))) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((256 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS : %s: Invalid num channels: %d\0".as_ptr()) as *const u8), ((b"dfs_radar_add_channel_list_to_nol_for_freq\0".as_ptr()) as *const u8), (((*(num_channels))) as i32));
            }
        }
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(num_channels))) as i32)))) { break '__kf_loop_1; }
            if (((((((*(freq_list).wrapping_offset((i) as isize))) as i32)) == ((0 as i32)))) || ((((((*(freq_list).wrapping_offset((i) as isize))) as i32)) == (((last_chan_freq) as i32))))) {
                continue '__kf_loop_1;
            }
            if (!(utils_is_dfs_chan_for_freq((*(dfs)).dfs_pdev_obj, (((*(freq_list).wrapping_offset((i) as isize))) as u32)))) {
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((256 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS : %s: ch=%d is not dfs, skip\0".as_ptr()) as *const u8), ((b"dfs_radar_add_channel_list_to_nol_for_freq\0".as_ptr()) as *const u8), (((*(freq_list).wrapping_offset((i) as isize))) as i32));
                    }
                }
                continue '__kf_loop_1;
            }
            last_chan_freq = (*(freq_list).wrapping_offset((i) as isize));
            {
                qdf_spin_lock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock), ((b"dfs_radar_add_channel_list_to_nol_for_freq\0".as_ptr()) as *const u8));
                dfs_nol_addchan(dfs, (*(freq_list).wrapping_offset((i) as isize)), (((*(dfs)).wlan_dfs_nol_timeout) as u32));
                qdf_spin_unlock_bh((((&raw mut (*(dfs)).dfs_nol_lock)) as *mut qdf_spinlock));
            }
            (*(nol_freq_list).wrapping_offset(({ let __old = num_ch; let __nv = (__old).wrapping_add(1); num_ch = __nv; __old }) as isize)) = last_chan_freq;
            utils_dfs_deliver_event((*(dfs)).dfs_pdev_obj, (*(freq_list).wrapping_offset((i) as isize)), (((4 as i32)) as u32));
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((8192 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_NOL : %s: ch=%d Added to NOL\0".as_ptr()) as *const u8), ((b"dfs_radar_add_channel_list_to_nol_for_freq\0".as_ptr()) as *const u8), ((last_chan_freq) as i32));
                }
            }
        }
    }
    if (!((num_ch) != 0)) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((256 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS : %s: dfs channels not found in channel list\0".as_ptr()) as *const u8), ((b"dfs_radar_add_channel_list_to_nol_for_freq\0".as_ptr()) as *const u8));
            }
        }
        return (((16 as i32)) as u32);
    }
    (*(num_channels)) = num_ch;
    dfs_update_cac_elements(dfs, nol_freq_list, num_ch, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_channel), (((4 as i32)) as u32));
    if (!(dfs_get_disable_radar_marking(dfs))) {
        utils_dfs_reg_update_nol_chan_for_freq((*(dfs)).dfs_pdev_obj, nol_freq_list, num_ch, ((1 as i32)) != 0);
        if (*(dfs)).dfs_is_stadfs_enabled {
            if dfs_mlme_is_opmode_sta((*(dfs)).dfs_pdev_obj) {
                utils_dfs_reg_update_nol_history_chan_for_freq((*(dfs)).dfs_pdev_obj, nol_freq_list, num_ch, ((1 as i32)) != 0);
            }
        }
    }
    dfs_nol_update(dfs);
    utils_dfs_save_nol((*(dfs)).dfs_pdev_obj);
    return (0 as u32);
}

// source line 233
unsafe extern "C" fn dfs_find_20mhz_subchans_from_offsets(mut freq_offset: *mut freqs_offsets, mut center_freq: u32, mut ch_width: u16) {
    let mut first_chan20_cen: u16 = ((((((center_freq).wrapping_sub((({ let __a: i32 = ((ch_width) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u16);
    let mut i: u16 = 0 as u16;
    let mut j: u16 = 0 as u16;
    let mut num_20mhz_subchans: u8 = (({ let __a: i32 = ((ch_width) as i32); let __b: i32 = (20 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            let mut radar_found_freq: u16 = ((((center_freq).wrapping_add((((*((((&raw mut (*(freq_offset)).offset)) as *mut i32)).wrapping_offset((i) as isize))) as u32)))) as u16);
            let mut chan20_cen: u16 = first_chan20_cen;
            {
                j = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((num_20mhz_subchans) as i32)))) { break '__kf_loop_2; }
                    if ((((((radar_found_freq) as i32)) > (((((chan20_cen) as i32)).wrapping_sub((10 as i32)))))) && (((((radar_found_freq) as i32)) < (((((chan20_cen) as i32)).wrapping_add((10 as i32))))))) {
                        (*((((&raw mut (*(freq_offset)).freq)) as *mut u32)).wrapping_offset((i) as isize)) = ((chan20_cen) as u32);
                        break '__kf_loop_2;
                    }
                    { let __old = chan20_cen; let __nv = __old.wrapping_add((((20 as i32)) as u16)); chan20_cen = __nv; __nv };
                }
            }
        }
    }
}

// source line 272
#[inline(always)]
unsafe extern "C" fn dfs_radar_detect_center_freq_adjust(mut curchan: *mut dfs_channel, mut freq_center: *mut u32) {
    if (((((((((((*(curchan)).dfs_ch_flags) & ((((67109120 as i32)) as u64)))) == ((((67109120 as i32)) as u64)))) || ((((((((*(curchan)).dfs_ch_flags) & ((((17179869440 as i64)) as u64)))) == ((((17179869440 as i64)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((85899345920 as i64)) as u64)))) == ((((85899345920 as i64)) as u64)))))))) || ((((((((*(curchan)).dfs_ch_flags) & ((((1099511628032 as i64)) as u64)))) == ((((1099511628032 as i64)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((1168231104512 as i64)) as u64)))) == ((((1168231104512 as i64)) as u64)))))))) || ((((((((*(curchan)).dfs_ch_flags) & ((((2199023255808 as i64)) as u64)))) == ((((2199023255808 as i64)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((2267742732288 as i64)) as u64)))) == ((((2267742732288 as i64)) as u64))))))) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: center freq %d override to %d\0".as_ptr()) as *const u8), ((b"dfs_radar_detect_center_freq_adjust\0".as_ptr()) as *const u8), (*(freq_center)), (((*(curchan)).dfs_ch_mhz_freq_seg2) as i32));
            }
        }
        (*(freq_center)) = (((*(curchan)).dfs_ch_mhz_freq_seg2) as u32);
    }
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_compute_radar_found_cfreq(mut dfs: *mut wlan_dfs, mut radar_found: *mut radar_found_info, mut freq_center: *mut u32) {
    let mut curchan: *mut dfs_channel = (*(dfs)).dfs_curchan;
    if (*(dfs)).dfs_is_radar_found_chan_freq_eq_center_freq {
        (*(freq_center)) = (*(radar_found)).chan_freq;
        return;
    }
    if (((*(radar_found)).detector_id) == (((dfs_get_agile_detector_id(dfs)) as u32))) {
        (*(freq_center)) = (((*(dfs)).dfs_agile_precac_freq_mhz) as u32);
        if (((*(dfs)).dfs_precac_chwidth) == ((((3 as i32)) as u32))) {
            if (((*(radar_found)).segment_id) == ((0 as u32))) {
                { let __lp = (freq_center) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((((40 as i32)) as u32)); *__lp = __nv; __nv };
            } else {
                { let __lp = (freq_center) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((40 as i32)) as u32)); *__lp = __nv; __nv };
            }
        } else {
            if (((((*(dfs)).dfs_precac_chwidth) == ((((4 as i32)) as u32)))) && ((((((*(dfs)).dfs_agile_precac_freq_mhz) as i32)) == ((5730 as i32))))) {
                if (((*(radar_found)).segment_id) == ((0 as u32))) {
                    { let __lp = (freq_center) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((((40 as i32)) as u32)); *__lp = __nv; __nv };
                } else {
                    { let __lp = (freq_center) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((45 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
        }
    } else {
        if (!(((*(radar_found)).segment_id) != 0)) {
            (*(freq_center)) = (((*(curchan)).dfs_ch_mhz_freq_seg1) as u32);
            dfs_radar_detect_center_freq_adjust(curchan, freq_center);
        } else {
            (*(freq_center)) = (((*(curchan)).dfs_ch_mhz_freq_seg2) as u32);
            if (((((((((*(curchan)).dfs_ch_flags) & ((((67109120 as i32)) as u64)))) == ((((67109120 as i32)) as u64)))) || ((((((((*(curchan)).dfs_ch_flags) & ((((17179869440 as i64)) as u64)))) == ((((17179869440 as i64)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((85899345920 as i64)) as u64)))) == ((((85899345920 as i64)) as u64)))))))) || ((((((((*(curchan)).dfs_ch_flags) & ((((1099511628032 as i64)) as u64)))) == ((((1099511628032 as i64)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((1168231104512 as i64)) as u64)))) == ((((1168231104512 as i64)) as u64))))))) {
                if (((((*(curchan)).dfs_ch_mhz_freq_seg2) as i32)) < ((((*(curchan)).dfs_ch_mhz_freq_seg1) as i32))) {
                    { let __lp = (freq_center) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((((40 as i32)) as u32)); *__lp = __nv; __nv };
                } else {
                    { let __lp = (freq_center) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((40 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
        }
    }
}

// source line 372
unsafe extern "C" fn dfs_find_radar_affected_subchans_for_freq(mut dfs: *mut wlan_dfs, mut radar_found: *mut radar_found_info, mut freq_list: *mut u16, mut freq_center: u32) -> u8 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut num_radar_subchans: u8 = 0 as u8;
    let mut flag: u32 = 0 as u32;
    let mut sidx: i32 = 0 as i32;
    let mut candidate_subchan_freq: u16 = 0 as u16;
    let mut cur_subchans: [u16; 16] = core::mem::zeroed::<[u16; 16]>();
    let mut n_cur_subchans: u8 = 0 as u8;
    let mut curchan: *mut dfs_channel = (*(dfs)).dfs_curchan;
    let mut freq_offset: freqs_offsets = core::mem::zeroed::<freqs_offsets>();
    let mut ch_width: u16 = 0 as u16;
    qdf_mem_zero((((((&raw mut (freq_offset))) as *mut freqs_offsets)) as *mut core::ffi::c_void), (((24u64)) as u32));
    flag = (((*(curchan)).dfs_ch_flags) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (freq_offset).offset)) as *mut i32)).wrapping_offset((i) as isize)) = (*(radar_found)).freq_offset;
        }
    }
    sidx = { let __a: i32 = (((32 as i32)).wrapping_mul((*(radar_found)).freq_offset)); let __b: i32 = (10 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((256 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS : %s: seg=%d, det=%d, sidx=%d, offset=%d, chirp=%d, flag=%d, f=%d\0".as_ptr()) as *const u8), ((b"dfs_find_radar_affected_subchans_for_freq\0".as_ptr()) as *const u8), (*(radar_found)).segment_id, (*(radar_found)).detector_id, sidx, (*(radar_found)).freq_offset, (*(radar_found)).is_chirp, flag, freq_center);
        }
    }
    ch_width = dfs_chan_to_ch_width(curchan);
    if ((((ch_width) as i32)) == ((0 as i32))) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((256 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS : %s: channel flag=%d is invalid\0".as_ptr()) as *const u8), ((b"dfs_find_radar_affected_subchans_for_freq\0".as_ptr()) as *const u8), flag);
            }
        }
        return (0 as u8);
    }
    if ((((*(radar_found)).is_chirp) != 0) || ((!(({ let __a: i32 = { let mut __x: i32 = sidx;
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }; let __b: i32 = (32 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0)))) {
        { let __lp = ((((((&raw mut (freq_offset).offset)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub((10 as i32)); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (freq_offset).offset)) as *mut i32)).wrapping_offset(((2 as i32)) as isize))) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((10 as i32)); *__lp = __nv; __nv };
    }
    dfs_find_20mhz_subchans_from_offsets((((&raw mut (freq_offset))) as *mut freqs_offsets), freq_center, ch_width);
    n_cur_subchans = dfs_get_bonding_channels_for_freq(dfs, curchan, (*(radar_found)).segment_id, (((*(radar_found)).detector_id) as u8), (((&raw mut (cur_subchans))) as *mut u16));
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: u8 = (0 as u8); num_radar_subchans = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_2; }
            candidate_subchan_freq = (((*((((&raw mut (freq_offset).freq)) as *mut u32)).wrapping_offset((i) as isize))) as u16);
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (((n_cur_subchans) as i32)))) { break '__kf_loop_3; }
                    if (((((*((((&raw mut (cur_subchans))) as *mut u16)).wrapping_offset((j) as isize))) as i32)) == (((candidate_subchan_freq) as i32))) {
                        (*(freq_list).wrapping_offset(({ let __old = num_radar_subchans; let __nv = (__old).wrapping_add(1); num_radar_subchans = __nv; __old }) as isize)) = candidate_subchan_freq;
                        {
                            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((256 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                                qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS : %s: offset=%d, channel=%d\0".as_ptr()) as *const u8), ((b"dfs_find_radar_affected_subchans_for_freq\0".as_ptr()) as *const u8), ((num_radar_subchans) as i32), (((*(freq_list).wrapping_offset((((((num_radar_subchans) as i32)).wrapping_sub((1 as i32)))) as isize))) as i32));
                            }
                        }
                        break '__kf_loop_3;
                    }
                }
            }
        }
    }
    return num_radar_subchans;
}

// source line 455
unsafe extern "C" fn dfs_calc_bonding_freqs(mut center_freq: u32, mut ch_width: u16, mut freq_list: *mut u16) {
    let mut nchans: u8 = (({ let __a: i32 = ((ch_width) as i32); let __b: i32 = (20 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    let mut first_subchan_cfreq: u32 = ((((center_freq).wrapping_sub((({ let __a: i32 = ((ch_width) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32)))).wrapping_add((((10 as i32)) as u32)));
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as i32)) < (((nchans) as i32)))) { break '__kf_loop_1; }
            (*(freq_list).wrapping_offset((i) as isize)) = ((((first_subchan_cfreq).wrapping_add(((((((i) as i32)).wrapping_mul((20 as i32)))) as u32)))) as u16);
        }
    }
}

// source line 479
unsafe extern "C" fn dfs_get_20mhz_bonding_channels(mut center_freq: u16, mut freq_list: *mut u16) {
    let mut chwidth: u16 = (((20 as i32)) as u16);
    dfs_calc_bonding_freqs(((center_freq) as u32), chwidth, freq_list);
}

// source line 495
unsafe extern "C" fn dfs_get_40mhz_bonding_channels(mut center_freq: u16, mut freq_list: *mut u16) {
    let mut chwidth: u16 = (((40 as i32)) as u16);
    dfs_calc_bonding_freqs(((center_freq) as u32), chwidth, freq_list);
}

// source line 511
unsafe extern "C" fn dfs_get_80mhz_bonding_channels(mut center_freq: u16, mut freq_list: *mut u16) {
    let mut chwidth: u16 = (((80 as i32)) as u16);
    dfs_calc_bonding_freqs(((center_freq) as u32), chwidth, freq_list);
}

// source line 527
unsafe extern "C" fn dfs_get_160mhz_bonding_channels(mut center_freq: u16, mut freq_list: *mut u16) {
    let mut chwidth: u16 = (((160 as i32)) as u16);
    dfs_calc_bonding_freqs(((center_freq) as u32), chwidth, freq_list);
}

// source line 545
unsafe extern "C" fn dfs_get_320mhz_bonding_channels(mut center_freq: u16, mut freq_list: *mut u16, mut nchannels: *mut u8) {
    let mut chwidth: u16 = (((320 as i32)) as u16);
    (*(nchannels)) = (((12 as i32)) as u8);
    dfs_calc_bonding_freqs(((center_freq) as u32), chwidth, freq_list);
}

// source line 577
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_get_bonding_channel_without_seg_info_for_freq(mut chan: *mut dfs_channel, mut freq_list: *mut u16) -> u8 {
    let mut center_freq: u16 = 0 as u16;
    let mut nchannels: u8 = (0 as u8);
    center_freq = (*(chan)).dfs_ch_mhz_freq_seg1;
    if (((((((((((((*(chan)).dfs_ch_flags) & ((((320 as i32)) as u64)))) == ((((320 as i32)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((65792 as i32)) as u64)))) == ((((65792 as i32)) as u64)))))) || ((((((*(chan)).dfs_ch_flags) & ((((1048832 as i32)) as u64)))) == ((((1048832 as i32)) as u64)))))) || ((((((((*(chan)).dfs_ch_flags) & ((((268435712 as i32)) as u64)))) == ((((268435712 as i32)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((68987912192 as i64)) as u64)))) == ((((68987912192 as i64)) as u64)))))))) || ((((((((*(chan)).dfs_ch_flags) & ((((68719476992 as i64)) as u64)))) == ((((68719476992 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((68719476736 as i64)) as u64)))) == ((((68719476736 as i64)) as u64))))))) {
        nchannels = (((1 as i32)) as u8);
        dfs_get_20mhz_bonding_channels(center_freq, freq_list);
    } else {
        if (((((((((((((((((((*(chan)).dfs_ch_flags) & ((((2097408 as i32)) as u64)))) == ((((2097408 as i32)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((4194560 as i32)) as u64)))) == ((((4194560 as i32)) as u64)))))) || ((((((*(chan)).dfs_ch_flags) & ((((131328 as i32)) as u64)))) == ((((131328 as i32)) as u64)))))) || ((((((*(chan)).dfs_ch_flags) & ((((262400 as i32)) as u64)))) == ((((262400 as i32)) as u64)))))) || ((((((((*(chan)).dfs_ch_flags) & ((((536871168 as i32)) as u64)))) == ((((536871168 as i32)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((69256347648 as i64)) as u64)))) == ((((69256347648 as i64)) as u64)))))))) || ((((((((*(chan)).dfs_ch_flags) & ((((1073742080 as i32)) as u64)))) == ((((1073742080 as i32)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((69793218560 as i64)) as u64)))) == ((((69793218560 as i64)) as u64)))))))) || ((((((((*(chan)).dfs_ch_flags) & ((((137438953728 as i64)) as u64)))) == ((((137438953728 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((206158430208 as i64)) as u64)))) == ((((206158430208 as i64)) as u64)))))))) || ((((((((*(chan)).dfs_ch_flags) & ((((274877907200 as i64)) as u64)))) == ((((274877907200 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((343597383680 as i64)) as u64)))) == ((((343597383680 as i64)) as u64))))))) {
            nchannels = (((2 as i32)) as u8);
            dfs_get_40mhz_bonding_channels(center_freq, freq_list);
        } else {
            if (((((((((*(chan)).dfs_ch_flags) & ((((8388864 as i32)) as u64)))) == ((((8388864 as i32)) as u64)))) || ((((((((*(chan)).dfs_ch_flags) & ((((8589934848 as i64)) as u64)))) == ((((8589934848 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((77309411328 as i64)) as u64)))) == ((((77309411328 as i64)) as u64)))))))) || ((((((((*(chan)).dfs_ch_flags) & ((((549755814144 as i64)) as u64)))) == ((((549755814144 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((618475290624 as i64)) as u64)))) == ((((618475290624 as i64)) as u64))))))) {
                nchannels = (((4 as i32)) as u8);
                dfs_get_80mhz_bonding_channels(center_freq, freq_list);
            } else {
                if (((((((*(chan)).dfs_ch_flags) & ((((134217984 as i32)) as u64)))) == ((((134217984 as i32)) as u64)))) || ((((((((*(chan)).dfs_ch_flags) & ((((34359738624 as i64)) as u64)))) == ((((34359738624 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((103079215104 as i64)) as u64)))) == ((((103079215104 as i64)) as u64))))))) {
                    nchannels = (((8 as i32)) as u8);
                    dfs_get_80mhz_bonding_channels(center_freq, freq_list);
                    center_freq = (*(chan)).dfs_ch_mhz_freq_seg2;
                    dfs_get_80mhz_bonding_channels(center_freq, (freq_list).wrapping_offset(((4 as i32)) as isize));
                } else {
                    if (((((((((*(chan)).dfs_ch_flags) & ((((67109120 as i32)) as u64)))) == ((((67109120 as i32)) as u64)))) || ((((((((*(chan)).dfs_ch_flags) & ((((17179869440 as i64)) as u64)))) == ((((17179869440 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((85899345920 as i64)) as u64)))) == ((((85899345920 as i64)) as u64)))))))) || ((((((((*(chan)).dfs_ch_flags) & ((((1099511628032 as i64)) as u64)))) == ((((1099511628032 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((1168231104512 as i64)) as u64)))) == ((((1168231104512 as i64)) as u64))))))) {
                        nchannels = (((8 as i32)) as u8);
                        center_freq = (*(chan)).dfs_ch_mhz_freq_seg2;
                        dfs_get_160mhz_bonding_channels(center_freq, freq_list);
                    } else {
                        if (((((((*(chan)).dfs_ch_flags) & ((((2199023255808 as i64)) as u64)))) == ((((2199023255808 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((2267742732288 as i64)) as u64)))) == ((((2267742732288 as i64)) as u64))))) {
                            center_freq = (*(chan)).dfs_ch_mhz_freq_seg2;
                            dfs_get_320mhz_bonding_channels(center_freq, freq_list, (((&raw mut (nchannels))) as *mut u8));
                        }
                    }
                }
            }
        }
    }
    return nchannels;
}

// source line 631
unsafe extern "C" fn dfs_get_agile_subchans_for_curchan_160(mut dfs: *mut wlan_dfs, mut center_freq: u16, mut segment_id: u32, mut freq_list: *mut u16, mut nchannels: *mut u8) {
    if (((*(dfs)).dfs_precac_chwidth) == ((((2 as i32)) as u32))) {
        (*(nchannels)) = (((4 as i32)) as u8);
        dfs_get_80mhz_bonding_channels(center_freq, freq_list);
    } else {
        if (((*(dfs)).dfs_precac_chwidth) == ((((3 as i32)) as u32))) {
            dfs_get_160mhz_bonding_channels(center_freq, freq_list);
        } else {
            if (((*(dfs)).dfs_precac_chwidth) == ((((4 as i32)) as u32))) {
                (*(nchannels)) = (((4 as i32)) as u8);
                center_freq = (((if (segment_id) != 0 { ((((center_freq) as i32)).wrapping_add((45 as i32))) } else { ((((center_freq) as i32)).wrapping_sub((40 as i32))) })) as u16);
                dfs_get_80mhz_bonding_channels(center_freq, freq_list);
            }
        }
    }
}

// source line 682
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_get_bonding_channels_for_freq(mut dfs: *mut wlan_dfs, mut curchan: *mut dfs_channel, mut segment_id: u32, mut detector_id: u8, mut freq_list: *mut u16) -> u8 {
    let mut center_freq: u16 = 0 as u16;
    let mut nchannels: u8 = (0 as u8);
    if ((((detector_id) as i32)) == (((dfs_get_agile_detector_id(dfs)) as i32))) {
        center_freq = (*(dfs)).dfs_agile_precac_freq_mhz;
    } else {
        if (((((((((((*(curchan)).dfs_ch_flags) & ((((67109120 as i32)) as u64)))) == ((((67109120 as i32)) as u64)))) || ((((((((*(curchan)).dfs_ch_flags) & ((((17179869440 as i64)) as u64)))) == ((((17179869440 as i64)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((85899345920 as i64)) as u64)))) == ((((85899345920 as i64)) as u64)))))))) || ((((((((*(curchan)).dfs_ch_flags) & ((((1099511628032 as i64)) as u64)))) == ((((1099511628032 as i64)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((1168231104512 as i64)) as u64)))) == ((((1168231104512 as i64)) as u64)))))))) || ((((((((*(curchan)).dfs_ch_flags) & ((((2199023255808 as i64)) as u64)))) == ((((2199023255808 as i64)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((2267742732288 as i64)) as u64)))) == ((((2267742732288 as i64)) as u64))))))) {
            center_freq = (*(curchan)).dfs_ch_mhz_freq_seg2;
        } else {
            if (!((segment_id) != 0)) {
                center_freq = (*(curchan)).dfs_ch_mhz_freq_seg1;
            } else {
                center_freq = (*(curchan)).dfs_ch_mhz_freq_seg2;
            }
        }
    }
    if (((((((((((((*(curchan)).dfs_ch_flags) & ((((320 as i32)) as u64)))) == ((((320 as i32)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((65792 as i32)) as u64)))) == ((((65792 as i32)) as u64)))))) || ((((((*(curchan)).dfs_ch_flags) & ((((1048832 as i32)) as u64)))) == ((((1048832 as i32)) as u64)))))) || ((((((((*(curchan)).dfs_ch_flags) & ((((268435712 as i32)) as u64)))) == ((((268435712 as i32)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((68987912192 as i64)) as u64)))) == ((((68987912192 as i64)) as u64)))))))) || ((((((((*(curchan)).dfs_ch_flags) & ((((68719476992 as i64)) as u64)))) == ((((68719476992 as i64)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((68719476736 as i64)) as u64)))) == ((((68719476736 as i64)) as u64))))))) {
        nchannels = (((1 as i32)) as u8);
        dfs_get_20mhz_bonding_channels(center_freq, freq_list);
    } else {
        if (((((((((((((((((((*(curchan)).dfs_ch_flags) & ((((2097408 as i32)) as u64)))) == ((((2097408 as i32)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((4194560 as i32)) as u64)))) == ((((4194560 as i32)) as u64)))))) || ((((((*(curchan)).dfs_ch_flags) & ((((131328 as i32)) as u64)))) == ((((131328 as i32)) as u64)))))) || ((((((*(curchan)).dfs_ch_flags) & ((((262400 as i32)) as u64)))) == ((((262400 as i32)) as u64)))))) || ((((((((*(curchan)).dfs_ch_flags) & ((((536871168 as i32)) as u64)))) == ((((536871168 as i32)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((69256347648 as i64)) as u64)))) == ((((69256347648 as i64)) as u64)))))))) || ((((((((*(curchan)).dfs_ch_flags) & ((((1073742080 as i32)) as u64)))) == ((((1073742080 as i32)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((69793218560 as i64)) as u64)))) == ((((69793218560 as i64)) as u64)))))))) || ((((((((*(curchan)).dfs_ch_flags) & ((((137438953728 as i64)) as u64)))) == ((((137438953728 as i64)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((206158430208 as i64)) as u64)))) == ((((206158430208 as i64)) as u64)))))))) || ((((((((*(curchan)).dfs_ch_flags) & ((((274877907200 as i64)) as u64)))) == ((((274877907200 as i64)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((343597383680 as i64)) as u64)))) == ((((343597383680 as i64)) as u64))))))) {
            nchannels = (((2 as i32)) as u8);
            dfs_get_40mhz_bonding_channels(center_freq, freq_list);
        } else {
            if (((((((((*(curchan)).dfs_ch_flags) & ((((8388864 as i32)) as u64)))) == ((((8388864 as i32)) as u64)))) || ((((((((*(curchan)).dfs_ch_flags) & ((((8589934848 as i64)) as u64)))) == ((((8589934848 as i64)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((77309411328 as i64)) as u64)))) == ((((77309411328 as i64)) as u64)))))))) || ((((((((*(curchan)).dfs_ch_flags) & ((((549755814144 as i64)) as u64)))) == ((((549755814144 as i64)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((618475290624 as i64)) as u64)))) == ((((618475290624 as i64)) as u64))))))) {
                nchannels = (((4 as i32)) as u8);
                dfs_get_80mhz_bonding_channels(center_freq, freq_list);
            } else {
                if (((((((((*(curchan)).dfs_ch_flags) & ((((67109120 as i32)) as u64)))) == ((((67109120 as i32)) as u64)))) || ((((((((*(curchan)).dfs_ch_flags) & ((((17179869440 as i64)) as u64)))) == ((((17179869440 as i64)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((85899345920 as i64)) as u64)))) == ((((85899345920 as i64)) as u64)))))))) || ((((((((*(curchan)).dfs_ch_flags) & ((((1099511628032 as i64)) as u64)))) == ((((1099511628032 as i64)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((1168231104512 as i64)) as u64)))) == ((((1168231104512 as i64)) as u64))))))) {
                    nchannels = (((8 as i32)) as u8);
                    if ((((detector_id) as i32)) == (((dfs_get_agile_detector_id(dfs)) as i32))) {
                        dfs_get_agile_subchans_for_curchan_160(dfs, center_freq, segment_id, freq_list, (((&raw mut (nchannels))) as *mut u8));
                    } else {
                        dfs_get_160mhz_bonding_channels(center_freq, freq_list);
                    }
                } else {
                    if (((((((*(curchan)).dfs_ch_flags) & ((((2199023255808 as i64)) as u64)))) == ((((2199023255808 as i64)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((2267742732288 as i64)) as u64)))) == ((((2267742732288 as i64)) as u64))))) {
                        dfs_get_320mhz_bonding_channels(center_freq, freq_list, (((&raw mut (nchannels))) as *mut u8));
                    } else {
                        if (((((((*(curchan)).dfs_ch_flags) & ((((134217984 as i32)) as u64)))) == ((((134217984 as i32)) as u64)))) || ((((((((*(curchan)).dfs_ch_flags) & ((((34359738624 as i64)) as u64)))) == ((((34359738624 as i64)) as u64)))) || ((((((*(curchan)).dfs_ch_flags) & ((((103079215104 as i64)) as u64)))) == ((((103079215104 as i64)) as u64))))))) {
                            if ((((detector_id) as i32)) == (((dfs_get_agile_detector_id(dfs)) as i32))) {
                                if (((*(dfs)).dfs_precac_chwidth) == ((((3 as i32)) as u32))) {
                                    nchannels = (((8 as i32)) as u8);
                                    dfs_get_160mhz_bonding_channels(center_freq, freq_list);
                                } else {
                                    if (((*(dfs)).dfs_precac_chwidth) == ((((2 as i32)) as u32))) {
                                        nchannels = (((4 as i32)) as u8);
                                        dfs_get_80mhz_bonding_channels(center_freq, freq_list);
                                    } else {
                                        {
                                            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                                                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Incorrect precac width %u\0".as_ptr()) as *const u8), ((b"dfs_get_bonding_channels_for_freq\0".as_ptr()) as *const u8), (*(dfs)).dfs_precac_chwidth);
                                            }
                                        }
                                    }
                                }
                            } else {
                                nchannels = (((4 as i32)) as u8);
                                dfs_get_80mhz_bonding_channels(center_freq, freq_list);
                            }
                        }
                    }
                }
            }
        }
    }
    return nchannels;
}

// source line 768
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_reset_bangradar(mut dfs: *mut wlan_dfs) {
    (*(dfs)).dfs_bangradar_type = (0 as u32);
}

// source line 783
unsafe extern "C" fn dfs_radar_found_event_basic_sanity(mut dfs: *mut wlan_dfs, mut chan: *mut dfs_channel) -> bool {
    if (!(!(chan).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: dfs->dfs_curchan is NULL\0".as_ptr()) as *const u8), ((b"dfs_radar_found_event_basic_sanity\0".as_ptr()) as *const u8));
            }
        }
        return ((0 as i32)) != 0;
    }
    if (!((((((((((*(chan)).dfs_ch_flagext) as i32)) & ((10 as i32)))) == ((2 as i32)))) || ((((((((((((((((((*(chan)).dfs_ch_flags) & ((((67109120 as i32)) as u64)))) == ((((67109120 as i32)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((134217984 as i32)) as u64)))) == ((((134217984 as i32)) as u64)))))) || ((((((((*(chan)).dfs_ch_flags) & ((((17179869440 as i64)) as u64)))) == ((((17179869440 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((85899345920 as i64)) as u64)))) == ((((85899345920 as i64)) as u64)))))))) || ((((((((*(chan)).dfs_ch_flags) & ((((34359738624 as i64)) as u64)))) == ((((34359738624 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((103079215104 as i64)) as u64)))) == ((((103079215104 as i64)) as u64)))))))) || ((((((((*(chan)).dfs_ch_flags) & ((((1099511628032 as i64)) as u64)))) == ((((1099511628032 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((1168231104512 as i64)) as u64)))) == ((((1168231104512 as i64)) as u64)))))))) || ((((((((*(chan)).dfs_ch_flags) & ((((2199023255808 as i64)) as u64)))) == ((((2199023255808 as i64)) as u64)))) || ((((((*(chan)).dfs_ch_flags) & ((((2267742732288 as i64)) as u64)))) == ((((2267742732288 as i64)) as u64)))))))) && ((((((((*(chan)).dfs_ch_flagext) as i32)) & ((12 as i32)))) == ((4 as i32))))))))) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: radar event on non-DFS chan\0".as_ptr()) as *const u8), ((b"dfs_radar_found_event_basic_sanity\0".as_ptr()) as *const u8));
            }
        }
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 801
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_send_csa_to_current_chan(mut dfs: *mut wlan_dfs) {
    wlan_dfs::__bf_set_wlan_dfstest(((dfs) as *mut wlan_dfs), (((1 as i32)) as u32));
    (*(dfs)).wlan_dfstest_ieeechan = (*((*(dfs)).dfs_curchan)).dfs_ch_ieee;
    (*(dfs)).wlan_dfstesttime = (((1 as i32)) as u32);
    qdf_timer_sync_cancel((((&raw mut (*(dfs)).wlan_dfstesttimer)) as *mut __qdf_timer_t));
    qdf_timer_start((((&raw mut (*(dfs)).wlan_dfstesttimer)) as *mut __qdf_timer_t), (((*(dfs)).wlan_dfstesttime) as i32));
}

// source line 810
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_second_segment_radar_disable(mut dfs: *mut wlan_dfs) -> i32 {
    { let __lp = ((&raw mut (*(dfs)).dfs_proc_phyerr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((536870912 as i32)))) as u32))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 818
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_inc_num_radar(mut dfs: *mut wlan_dfs) {
    { let __lp = ((&raw mut ((*(dfs)).wlan_dfs_stats).num_radar_detects)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 898
unsafe extern "C" fn dfs_radar_action_for_hw_mode_switch(mut dfs: *mut wlan_dfs, mut radar_found: *mut radar_found_info) -> u32 {
    let mut radar_params: *mut radar_found_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut radar_found_info);
    radar_params = ((__qdf_mem_malloc((48u64), ((b"dfs_radar_action_for_hw_mode_switch\0".as_ptr()) as *const u8), (((903 as i32)) as u32))) as *mut radar_found_info);
    if (!(!(radar_params).is_null())) {
        return (((2 as i32)) as u32);
    }
    if (wlan_dfs::__bf_get_dfs_cac_timer_running(((dfs) as *const wlan_dfs))) != 0 {
        dfs_cac_stop(dfs);
    }
    if ((*(dfs)).dfs_defer_params).is_cac_completed {
        ((*(dfs)).dfs_defer_params).is_cac_completed = ((0 as i32)) != 0;
    }
    qdf_mem_copy(((radar_params) as *mut core::ffi::c_void), ((radar_found) as *const core::ffi::c_void), (((48u64)) as u32));
    ((*(dfs)).dfs_defer_params).radar_params = radar_params;
    ((*(dfs)).dfs_defer_params).is_radar_detected = ((1 as i32)) != 0;
    return (0 as u32);
}

// source line 928
unsafe extern "C" fn dfs_find_radar_full_bw_channels(mut dfs: *mut wlan_dfs, mut radar_found: *mut radar_found_info, mut freq_list: *mut u16) -> u8 {
    let mut num_channels: u8 = (0 as u8);
    if ((*(radar_found)).is_full_bw_nol) != 0 {
        num_channels = dfs_get_bonding_channel_without_seg_info_for_freq((*(dfs)).dfs_curchan, freq_list);
    }
    return num_channels;
}

// source line 952
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_find_radar_affected_channels(mut dfs: *mut wlan_dfs, mut radar_found: *mut radar_found_info, mut freq_list: *mut u16, mut freq_center: u32) -> u8 {
    let mut num_channels: u8 = dfs_find_radar_full_bw_channels(dfs, radar_found, freq_list);
    if (num_channels) != 0 {
        return num_channels;
    }
    if (((*(dfs)).dfs_bangradar_type) == ((((1 as i32)) as u32))) {
        num_channels = dfs_get_bonding_channel_without_seg_info_for_freq((*(dfs)).dfs_curchan, freq_list);
    } else {
        if ((((((*(dfs)).dfs_use_nol_subchannel_marking) as i32)) != 0) && ((((!(((*(dfs)).dfs_bangradar_type) != 0))) || ((((*(dfs)).dfs_bangradar_type) == ((((3 as i32)) as u32))))))) {
            num_channels = dfs_find_radar_affected_subchans_for_freq(dfs, radar_found, freq_list, freq_center);
        } else {
            num_channels = dfs_get_bonding_channels_for_freq(dfs, (*(dfs)).dfs_curchan, (*(radar_found)).segment_id, (((*(radar_found)).detector_id) as u8), freq_list);
        }
    }
    return num_channels;
}

// source line 1017
unsafe extern "C" fn dfs_is_radarsource_agile(mut dfs: *mut wlan_dfs, mut radar_found: *mut radar_found_info) -> bool {
    return ((0 as i32)) != 0;
}

// source line 1025
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_generate_radar_bitmap(mut dfs: *mut wlan_dfs, mut radar_freq_list: *mut u16, mut num_radar_channels: u8) -> u16 {
    let mut n_cur_channels: u8 = 0 as u8;
    let mut dfs_radar_bitmap: u16 = (0 as u16);
    let mut bits: u16 = (((1 as i32)) as u16);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut cur_freq_list: [u16; 16] = { let mut __init: [u16; 16] = core::mem::zeroed();
__init[0] = (0 as u16);
__init };
    n_cur_channels = dfs_get_bonding_channel_without_seg_info_for_freq((*(dfs)).dfs_curchan, (((&raw mut (cur_freq_list))) as *mut u16));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((n_cur_channels) as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((num_radar_channels) as i32)))) { break '__kf_loop_2; }
                    if (((((*((((&raw mut (cur_freq_list))) as *mut u16)).wrapping_offset((i) as isize))) as i32)) == ((((*(radar_freq_list).wrapping_offset((j) as isize))) as i32))) {
                        { let __old = dfs_radar_bitmap; let __nv = (__old | (((((bits) as i32)) as u16))); dfs_radar_bitmap = __nv; __nv };
                        break '__kf_loop_2;
                    }
                }
            }
            { let __old = bits; let __nv = ((((__old) as i32) << (((1 as i32)) as u32)) as u16); bits = __nv; __nv };
        }
    }
    if (!((dfs_radar_bitmap) != 0)) {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Radar bitmap is zero\0".as_ptr()) as *const u8), ((b"dfs_generate_radar_bitmap\0".as_ptr()) as *const u8));
        }
    }
    return dfs_radar_bitmap;
}

// source line 1057
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_process_radar_ind(mut dfs: *mut wlan_dfs, mut radar_found: *mut radar_found_info) -> u32 {
    let mut status: u32 = 0 as u32;
    dfs_mlme_acquire_radar_mode_switch_lock((*(dfs)).dfs_pdev_obj);
    if utils_dfs_can_ignore_radar_event((*(dfs)).dfs_pdev_obj) {
        dfs_mlme_release_radar_mode_switch_lock((*(dfs)).dfs_pdev_obj);
        return (0 as u32);
    }
    if dfs_is_hw_mode_switch_in_progress(dfs) {
        status = dfs_radar_action_for_hw_mode_switch(dfs, radar_found);
    } else {
        if dfs_is_radarsource_agile(dfs, radar_found) {
            status = dfs_process_radar_ind_on_agile_chan(dfs, radar_found);
        } else {
            status = dfs_process_radar_ind_on_home_chan(dfs, radar_found);
        }
    }
    dfs_mlme_release_radar_mode_switch_lock((*(dfs)).dfs_pdev_obj);
    return status;
}

// source line 1089
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_process_radar_ind_on_home_chan(mut dfs: *mut wlan_dfs, mut radar_found: *mut radar_found_info) -> u32 {
    let mut wait_for_csa: bool = false;
    let mut freq_list: [u16; 16] = core::mem::zeroed::<[u16; 16]>();
    let mut nol_freq_list: [u16; 16] = core::mem::zeroed::<[u16; 16]>();
    let mut num_channels: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut freq_center: u32 = 0 as u32;
    let mut radarfound_freq: u32 = 0 as u32;
    let mut dfs_curchan: *mut dfs_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_channel);
    let mut dfs_radar_bitmap: u16 = 0 as u16;
    let mut is_ignore_radar_puncture: bool = false;
    '__lbl_exit: {
        wait_for_csa = ((0 as i32)) != 0;
        status = (((16 as i32)) as u32);
        dfs_radar_bitmap = (0 as u16);
        dfs_curchan = (*(dfs)).dfs_curchan;
        if (!(dfs_radar_found_event_basic_sanity(dfs, dfs_curchan))) {
            break '__lbl_exit;
        }
        dfs_compute_radar_found_cfreq(dfs, radar_found, (((&raw mut (freq_center))) as *mut u32));
        radarfound_freq = ((freq_center).wrapping_add((((*(radar_found)).freq_offset) as u32)));
        if (((*(radar_found)).segment_id) == ((((1 as i32)) as u32))) {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (true))) || (((((2147483648 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Radar found on second segment.Radarfound Freq=%d MHz.Secondary Chan cfreq=%d MHz.\0".as_ptr()) as *const u8), ((b"dfs_process_radar_ind_on_home_chan\0".as_ptr()) as *const u8), radarfound_freq, freq_center);
            }
        } else {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: Radar found on channel=%d, freq=%d MHz. Primary beaconning chan:%d, freq=%d MHz.\0".as_ptr()) as *const u8), ((b"dfs_process_radar_ind_on_home_chan\0".as_ptr()) as *const u8), ((utils_dfs_freq_to_chan(radarfound_freq)) as i32), radarfound_freq, (((*(dfs_curchan)).dfs_ch_ieee) as i32), (((*(dfs_curchan)).dfs_ch_freq) as i32));
            }
        }
        num_channels = dfs_find_radar_affected_channels(dfs, radar_found, (((&raw mut (freq_list))) as *mut u16), freq_center);
        if (!(((*(dfs)).dfs_use_nol) != 0)) {
            if (!((*(dfs)).dfs_is_offload_enabled)) {
                dfs_disable_radar_and_flush_pulses(dfs);
            }
            dfs_reset_bangradar(dfs);
            dfs_send_csa_to_current_chan(dfs);
            status = (0 as u32);
            break '__lbl_exit;
        }
        dfs_reset_bangradar(dfs);
        if ((((((*(dfs)).dfs_use_puncture) as i32)) != 0) && ((!((*(dfs)).dfs_is_stadfs_enabled)))) {
            is_ignore_radar_puncture = ((0 as i32)) != 0;
            dfs_handle_radar_puncturing(dfs, (((&raw mut (dfs_radar_bitmap))) as *mut u16), (((&raw mut (freq_list))) as *mut u16), num_channels, (((&raw mut (is_ignore_radar_puncture))) as *mut bool));
            if is_ignore_radar_puncture {
                break '__lbl_exit;
            }
        }
        status = dfs_radar_add_channel_list_to_nol_for_freq(dfs, (((&raw mut (freq_list))) as *mut u16), (((&raw mut (nol_freq_list))) as *mut u16), (((&raw mut (num_channels))) as *mut u8));
        if (((0 as u32)) != (status)) {
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((256 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS : %s: radar event received on invalid channel\0".as_ptr()) as *const u8), ((b"dfs_process_radar_ind_on_home_chan\0".as_ptr()) as *const u8));
                }
            }
            break '__lbl_exit;
        }
        dfs_mlme_set_tx_flag((*(dfs)).dfs_pdev_obj, ((0 as i32)) != 0);
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((256 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS : %s: found_on_second=%d is_pre=%d\0".as_ptr()) as *const u8), ((b"dfs_process_radar_ind_on_home_chan\0".as_ptr()) as *const u8), (((*(dfs)).is_radar_found_on_secondary_seg) as i32), ((dfs_is_precac_timer_running(dfs)) as i32));
            }
        }
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((256 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS : %s: Radar found on dfs detector: %d\0".as_ptr()) as *const u8), ((b"dfs_process_radar_ind_on_home_chan\0".as_ptr()) as *const u8), (*(radar_found)).detector_id);
            }
        }
        dfs_mark_precac_nol_for_freq(dfs, (((*(dfs)).is_radar_found_on_secondary_seg) as u8), (((*(radar_found)).detector_id) as u8), (((&raw mut (nol_freq_list))) as *mut u16), num_channels);
        dfs_send_nol_ie_and_rcsa(dfs, radar_found, (((&raw mut (nol_freq_list))) as *mut u16), num_channels, (((&raw mut (wait_for_csa))) as *mut bool));
        if (((!((*(dfs)).dfs_is_offload_enabled))) && (((((*(dfs)).is_radar_found_on_secondary_seg) as i32)) != 0)) {
            dfs_second_segment_radar_disable(dfs);
            (*(dfs)).is_radar_found_on_secondary_seg = ((0 as i32)) != 0;
            if (*(dfs)).is_radar_during_precac {
                (*(dfs)).is_radar_during_precac = ((0 as i32)) != 0;
                break '__lbl_exit;
            }
        }
        if wait_for_csa {
            break '__lbl_exit;
        }
        if (!((*(dfs)).dfs_is_offload_enabled)) {
            dfs_disable_radar_and_flush_pulses(dfs);
        }
        dfs_mlme_mark_dfs((*(dfs)).dfs_pdev_obj, (*((*(dfs)).dfs_curchan)).dfs_ch_ieee, (*((*(dfs)).dfs_curchan)).dfs_ch_freq, (*((*(dfs)).dfs_curchan)).dfs_ch_mhz_freq_seg2, (*((*(dfs)).dfs_curchan)).dfs_ch_flags, dfs_radar_bitmap);
    } // label: exit
    if (((0 as u32)) == (status)) {
        utils_dfs_deliver_event((*(dfs)).dfs_pdev_obj, ((radarfound_freq) as u16), (0 as u32));
    }
    return status;
    0 as u32
}

