// ===========================================================================
// LAYER 1: Module Core Logic — dfs_random_chan_sel
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/core/src/misc/dfs_random_chan_sel.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 860
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mark_leaking_chan_for_freq(mut dfs: *mut wlan_dfs, mut ch_width: u32, mut temp_chan_lst_sz: u8, mut temp_freq_lst: *mut u16) -> u32 {
    return (0 as u32);
}

// source line 878
unsafe extern "C" fn dfs_populate_80mhz_available_channel_for_freq(mut dfs: *mut wlan_dfs, mut bitmap: *mut chan_bonding_bitmap, mut avail_freq_list: *mut u16) -> u8 {
    let mut i: u8 = (0 as u8);
    let mut chnl_count: u8 = (0 as u8);
    let mut start_chan_freq: u16 = (0 as u16);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((21 as i32)))) { break '__kf_loop_1; }
            start_chan_freq = ((*((((&raw mut (*(bitmap)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset((i) as isize))).start_chan_freq;
            if ((((chan_bonding_info::__bf_get_chan_map((((((((&raw mut (*(bitmap)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset((i) as isize))) as *const chan_bonding_info))) as i32)) == ((15 as i32))) {
                (*(avail_freq_list).wrapping_offset(({ let __old = chnl_count; let __nv = (__old).wrapping_add(1); chnl_count = __nv; __old }) as isize)) = ((((start_chan_freq) as i32)) as u16);
                (*(avail_freq_list).wrapping_offset(({ let __old = chnl_count; let __nv = (__old).wrapping_add(1); chnl_count = __nv; __old }) as isize)) = ((((((start_chan_freq) as i32)).wrapping_add((20 as i32)))) as u16);
                (*(avail_freq_list).wrapping_offset(({ let __old = chnl_count; let __nv = (__old).wrapping_add(1); chnl_count = __nv; __old }) as isize)) = ((((((start_chan_freq) as i32)).wrapping_add((40 as i32)))) as u16);
                (*(avail_freq_list).wrapping_offset(({ let __old = chnl_count; let __nv = (__old).wrapping_add(1); chnl_count = __nv; __old }) as isize)) = ((((((start_chan_freq) as i32)).wrapping_add((60 as i32)))) as u16);
            }
        }
    }
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: channel count %d\0".as_ptr()) as *const u8), ((b"dfs_populate_80mhz_available_channel_for_freq\0".as_ptr()) as *const u8), ((chnl_count) as i32));
        }
    }
    return chnl_count;
}

// source line 911
unsafe extern "C" fn dfs_populate_40mhz_available_channel_for_freq(mut dfs: *mut wlan_dfs, mut bmap: *mut chan_bonding_bitmap, mut avail_freq_list: *mut u16) -> u8 {
    let mut i: u8 = (0 as u8);
    let mut chnl_count: u8 = (0 as u8);
    let mut start_chan_freq: u16 = (0 as u16);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((21 as i32)))) { break '__kf_loop_1; }
            start_chan_freq = ((*((((&raw mut (*(bmap)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset((i) as isize))).start_chan_freq;
            if ((((((chan_bonding_info::__bf_get_chan_map((((((((&raw mut (*(bmap)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset((i) as isize))) as *const chan_bonding_info))) as i32)) & ((3 as i32)))) == ((3 as i32))) {
                (*(avail_freq_list).wrapping_offset(({ let __old = chnl_count; let __nv = (__old).wrapping_add(1); chnl_count = __nv; __old }) as isize)) = ((((start_chan_freq) as i32)) as u16);
                (*(avail_freq_list).wrapping_offset(({ let __old = chnl_count; let __nv = (__old).wrapping_add(1); chnl_count = __nv; __old }) as isize)) = ((((((start_chan_freq) as i32)).wrapping_add((20 as i32)))) as u16);
            }
            if ((((((chan_bonding_info::__bf_get_chan_map((((((((&raw mut (*(bmap)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset((i) as isize))) as *const chan_bonding_info))) as i32)) & ((12 as i32)))) == ((12 as i32))) {
                (*(avail_freq_list).wrapping_offset(({ let __old = chnl_count; let __nv = (__old).wrapping_add(1); chnl_count = __nv; __old }) as isize)) = ((((((start_chan_freq) as i32)).wrapping_add((40 as i32)))) as u16);
                (*(avail_freq_list).wrapping_offset(({ let __old = chnl_count; let __nv = (__old).wrapping_add(1); chnl_count = __nv; __old }) as isize)) = ((((((start_chan_freq) as i32)).wrapping_add((60 as i32)))) as u16);
            }
        }
    }
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: channel count %d\0".as_ptr()) as *const u8), ((b"dfs_populate_40mhz_available_channel_for_freq\0".as_ptr()) as *const u8), ((chnl_count) as i32));
        }
    }
    return chnl_count;
}

// source line 958
unsafe extern "C" fn dfs_populate_available_channel_for_freq(mut dfs: *mut wlan_dfs, mut bitmap: *mut chan_bonding_bitmap, mut chan_width: u16, mut freq_list: *mut u16) -> u8 {
    match ((((chan_width) as i32)) as i128) {
        7 | 3 | 4 | 2 => '__kf_sw_1: {
            return dfs_populate_80mhz_available_channel_for_freq(dfs, bitmap, freq_list);
        },
        1 => '__kf_sw_1: {
            return dfs_populate_40mhz_available_channel_for_freq(dfs, bitmap, freq_list);
        },
        _ => '__kf_sw_1: {
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: Invalid chan_width %d\0".as_ptr()) as *const u8), ((b"dfs_populate_available_channel_for_freq\0".as_ptr()) as *const u8), ((chan_width) as i32));
                }
            }
            break '__kf_sw_1;
        },
    }
    return (0 as u8);
}

// source line 998
unsafe extern "C" fn dfs_get_rand_from_lst_for_freq(mut dfs: *mut wlan_dfs, mut freq_lst: *mut u16, mut num_chan: u8) -> u16 {
    let mut i: u8 = 0 as u8;
    let mut rand_byte: u32 = (0 as u32);
    if (((!((num_chan) != 0))) || ((!(!(freq_lst).is_null())))) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: invalid param freq_lst %pK, num_chan = %d\0".as_ptr()) as *const u8), ((b"dfs_get_rand_from_lst_for_freq\0".as_ptr()) as *const u8), freq_lst, ((num_chan) as i32));
            }
        }
        return (0 as u16);
    }
    get_random_bytes((((((((&raw mut (rand_byte))) as *mut u32)) as *mut u8)) as *mut core::ffi::c_void), (((1 as i32)) as u64));
    i = (({ let __a: u64 = ((((rand_byte) as u64)).wrapping_add(qdf_mc_timer_get_system_ticks())); let __b: u64 = ((num_chan) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: random chan freq %d\0".as_ptr()) as *const u8), ((b"dfs_get_rand_from_lst_for_freq\0".as_ptr()) as *const u8), (((*(freq_lst).wrapping_offset((i) as isize))) as i32));
        }
    }
    return (*(freq_lst).wrapping_offset((i) as isize));
}

// source line 1037
unsafe extern "C" fn dfs_random_channel_sel_set_bitmap_for_freq(mut dfs: *mut wlan_dfs, mut bitmap: *mut chan_bonding_bitmap, mut chan_freq: u16) {
    let mut i: i32 = (0 as i32);
    let mut start_chan_freq: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((21 as i32)))) { break '__kf_loop_1; }
            start_chan_freq = ((((*((((&raw mut (*(bitmap)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset((i) as isize))).start_chan_freq) as i32);
            if ((((((chan_freq) as i32)) >= (start_chan_freq))) && (((((chan_freq) as i32)) <= (((start_chan_freq).wrapping_add((60 as i32))))))) {
                { let __bp = (((((((&raw mut (*(bitmap)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset((i) as isize))) as *mut chan_bonding_info); let __old = chan_bonding_info::__bf_get_chan_map(__bp as *const chan_bonding_info); let __nv = (__old | ((((((1 as i32)) << (({ let __a: i32 = ((((chan_freq) as i32)).wrapping_sub(start_chan_freq)); let __b: i32 = (20 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32))) as u8))); chan_bonding_info::__bf_set_chan_map(__bp, __nv); __nv };
                return;
            }
        }
    }
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: Frequency=%d is not in the bitmap\0".as_ptr()) as *const u8), ((b"dfs_random_channel_sel_set_bitmap_for_freq\0".as_ptr()) as *const u8), ((chan_freq) as i32));
        }
    }
}

// source line 1069
unsafe extern "C" fn dfs_assign_6g_channels(mut ch_map: *mut chan_bonding_bitmap) {
    ((*((((&raw mut (*(ch_map)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((7 as i32)) as isize))).start_chan_freq = (((5955 as i32)) as u16);
    ((*((((&raw mut (*(ch_map)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((8 as i32)) as isize))).start_chan_freq = (((6035 as i32)) as u16);
    ((*((((&raw mut (*(ch_map)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((9 as i32)) as isize))).start_chan_freq = (((6115 as i32)) as u16);
    ((*((((&raw mut (*(ch_map)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((10 as i32)) as isize))).start_chan_freq = (((6195 as i32)) as u16);
    ((*((((&raw mut (*(ch_map)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((11 as i32)) as isize))).start_chan_freq = (((6275 as i32)) as u16);
    ((*((((&raw mut (*(ch_map)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((12 as i32)) as isize))).start_chan_freq = (((6355 as i32)) as u16);
    ((*((((&raw mut (*(ch_map)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((13 as i32)) as isize))).start_chan_freq = (((6435 as i32)) as u16);
    ((*((((&raw mut (*(ch_map)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((14 as i32)) as isize))).start_chan_freq = (((6515 as i32)) as u16);
    ((*((((&raw mut (*(ch_map)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((15 as i32)) as isize))).start_chan_freq = (((6595 as i32)) as u16);
    ((*((((&raw mut (*(ch_map)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((16 as i32)) as isize))).start_chan_freq = (((6675 as i32)) as u16);
    ((*((((&raw mut (*(ch_map)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((17 as i32)) as isize))).start_chan_freq = (((6755 as i32)) as u16);
    ((*((((&raw mut (*(ch_map)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((18 as i32)) as isize))).start_chan_freq = (((6835 as i32)) as u16);
    ((*((((&raw mut (*(ch_map)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((19 as i32)) as isize))).start_chan_freq = (((6915 as i32)) as u16);
    ((*((((&raw mut (*(ch_map)).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((20 as i32)) as isize))).start_chan_freq = (((6995 as i32)) as u16);
}

// source line 1100
unsafe extern "C" fn dfs_find_num_sub_channels_for_chwidth_320_160(mut chan_width: u16) -> u8 {
    if ((((chan_width) as i32)) == ((3 as i32))) {
        return (((8 as i32)) as u8);
    } else {
        if ((((chan_width) as i32)) == ((7 as i32))) {
            return (((12 as i32)) as u8);
        }
    }
    return (0 as u8);
}

// source line 1124
unsafe extern "C" fn dfs_find_next_chan_start_freq_for_320_160(mut chan_count: u8, mut freq_list: *mut u16, mut chan_width: u16, mut chan_found: *mut bool) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut count: u8 = (0 as u8);
    let mut next_chan_start_freq: u32 = (0 as u32);
    let mut num_sub_chans: u8 = dfs_find_num_sub_channels_for_chwidth_320_160(chan_width);
    {
        i = (((1 as i32)) as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((chan_count) as i32)))) { break '__kf_loop_1; }
            if (((((((*(freq_list).wrapping_offset((i) as isize))) as i32)).wrapping_sub((((*(freq_list).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize))) as i32)))) == ((20 as i32))) {
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            } else {
                count = (0 as u8);
            }
            if ((((count) as i32)) == (((((num_sub_chans) as i32)).wrapping_sub((1 as i32))))) {
                (*(chan_found)) = ((1 as i32)) != 0;
                next_chan_start_freq = (((*(freq_list).wrapping_offset((((((i) as i32)).wrapping_sub(((count) as i32)))) as isize))) as u32);
                break '__kf_loop_1;
            }
        }
    }
    return next_chan_start_freq;
}

// source line 1163
unsafe extern "C" fn dfs_find_ch_with_fallback_for_freq(mut dfs: *mut wlan_dfs, mut chan_wd: *mut u16, mut center_freq_seg1: *mut u32, mut freq_lst: *mut u16, mut num_chan: u32) -> u16 {
    let mut flag: bool = ((0 as i32)) != 0;
    let mut rand_byte: u32 = (0 as u32);
    let mut ch_map: chan_bonding_bitmap = { let mut __init: chan_bonding_bitmap = core::mem::zeroed();
chan_bonding_info::__bf_set_chan_map(&raw mut __init.chan_bonding_set[0], (0 as u8));
__init };
    let mut i: u8 = 0 as u8;
    let mut index: u8 = (0 as u8);
    let mut final_cnt: u8 = (0 as u8);
    let mut target_channel: u16 = (0 as u16);
    let mut primary_seg_start_ch: u16 = (0 as u16);
    let mut sec_seg_ch: u16 = (0 as u16);
    let mut new_start_ch: u16 = (0 as u16);
    let mut final_lst: [u16; 102] = { let mut __init: [u16; 102] = core::mem::zeroed();
__init[0] = (0 as u16);
__init };
    ((*((((&raw mut (ch_map).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((0 as i32)) as isize))).start_chan_freq = (((5180 as i32)) as u16);
    ((*((((&raw mut (ch_map).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((1 as i32)) as isize))).start_chan_freq = (((5260 as i32)) as u16);
    ((*((((&raw mut (ch_map).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((2 as i32)) as isize))).start_chan_freq = (((5500 as i32)) as u16);
    ((*((((&raw mut (ch_map).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((3 as i32)) as isize))).start_chan_freq = (((5580 as i32)) as u16);
    ((*((((&raw mut (ch_map).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((4 as i32)) as isize))).start_chan_freq = (((5660 as i32)) as u16);
    ((*((((&raw mut (ch_map).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((5 as i32)) as isize))).start_chan_freq = (((5745 as i32)) as u16);
    ((*((((&raw mut (ch_map).chan_bonding_set)) as *mut chan_bonding_info)).wrapping_offset(((6 as i32)) as isize))).start_chan_freq = (((5825 as i32)) as u16);
    dfs_assign_6g_channels((((&raw mut (ch_map))) as *mut chan_bonding_bitmap));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_chan))) { break '__kf_loop_1; }
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: channel = %d added to bitmap\0".as_ptr()) as *const u8), ((b"dfs_find_ch_with_fallback_for_freq\0".as_ptr()) as *const u8), (((*(freq_lst).wrapping_offset((i) as isize))) as i32));
                }
            }
            dfs_random_channel_sel_set_bitmap_for_freq(dfs, (((&raw mut (ch_map))) as *mut chan_bonding_bitmap), (*(freq_lst).wrapping_offset((i) as isize)));
        }
    }
    final_cnt = dfs_populate_available_channel_for_freq(dfs, (((&raw mut (ch_map))) as *mut chan_bonding_bitmap), (*(chan_wd)), (((&raw mut (final_lst))) as *mut u16));
    if ((((final_cnt) as i32)) == ((0 as i32))) {
        if (((((((((((*(chan_wd))) as i32)) == ((7 as i32)))) || ((((((*(chan_wd))) as i32)) == ((3 as i32)))))) || ((((((*(chan_wd))) as i32)) == ((4 as i32)))))) || ((((((*(chan_wd))) as i32)) == ((2 as i32))))) {
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: from [%d] to 40Mhz\0".as_ptr()) as *const u8), ((b"dfs_find_ch_with_fallback_for_freq\0".as_ptr()) as *const u8), (((*(chan_wd))) as i32));
                }
            }
            (*(chan_wd)) = (((1 as i32)) as u16);
        } else {
            if (((((*(chan_wd))) as i32)) == ((1 as i32))) {
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: from 40Mhz to 20MHz\0".as_ptr()) as *const u8), ((b"dfs_find_ch_with_fallback_for_freq\0".as_ptr()) as *const u8));
                    }
                }
                (*(chan_wd)) = (0 as u16);
            }
        }
        return (0 as u16);
    }
    if (((((((((*(chan_wd))) as i32)) == ((3 as i32)))) || ((((((*(chan_wd))) as i32)) == ((4 as i32)))))) && (((((final_cnt) as i32)) < ((8 as i32))))) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: from [%d] to 80Mhz\0".as_ptr()) as *const u8), ((b"dfs_find_ch_with_fallback_for_freq\0".as_ptr()) as *const u8), (((*(chan_wd))) as i32));
            }
        }
        (*(chan_wd)) = (((2 as i32)) as u16);
        return (0 as u16);
    }
    if (((((*(chan_wd))) as i32)) == ((7 as i32))) {
        if ((((final_cnt) as i32)) < ((12 as i32))) {
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: from [%d] to 160Mhz\0".as_ptr()) as *const u8), ((b"dfs_find_ch_with_fallback_for_freq\0".as_ptr()) as *const u8), (((*(chan_wd))) as i32));
                }
            }
            (*(chan_wd)) = (((3 as i32)) as u16);
            return (0 as u16);
        }
    }
    if (((((((*(chan_wd))) as i32)) == ((7 as i32)))) || ((((((*(chan_wd))) as i32)) == ((3 as i32))))) {
        new_start_ch = ((dfs_find_next_chan_start_freq_for_320_160(final_cnt, (((&raw mut (final_lst))) as *mut u16), (*(chan_wd)), (((&raw mut (flag))) as *mut bool))) as u16);
    } else {
        if (((((*(chan_wd))) as i32)) == ((4 as i32))) {
            flag = ((1 as i32)) != 0;
        }
    }
    if (!(flag)) {
        if (((((*(chan_wd))) as i32)) == ((7 as i32))) {
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: from [%d] to 160Mhz\0".as_ptr()) as *const u8), ((b"dfs_find_ch_with_fallback_for_freq\0".as_ptr()) as *const u8), (((*(chan_wd))) as i32));
                }
            }
            (*(chan_wd)) = (((3 as i32)) as u16);
            return (0 as u16);
        } else {
            if (((((*(chan_wd))) as i32)) == ((3 as i32))) {
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: from [%d] to 80Mhz\0".as_ptr()) as *const u8), ((b"dfs_find_ch_with_fallback_for_freq\0".as_ptr()) as *const u8), (((*(chan_wd))) as i32));
                    }
                }
                (*(chan_wd)) = (((2 as i32)) as u16);
                return (0 as u16);
            }
        }
    }
    if (((((((*(chan_wd))) as i32)) == ((7 as i32)))) || ((((((*(chan_wd))) as i32)) == ((3 as i32))))) {
        get_random_bytes((((((((&raw mut (rand_byte))) as *mut u32)) as *mut u8)) as *mut core::ffi::c_void), (((1 as i32)) as u64));
        rand_byte = (({ let __a: u64 = ((((rand_byte) as u64)).wrapping_add(qdf_mc_timer_get_system_ticks())); let __b: u64 = ((dfs_find_num_sub_channels_for_chwidth_320_160((*(chan_wd)))) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
        target_channel = ((((((new_start_ch) as u32)).wrapping_add(((rand_byte).wrapping_mul((((20 as i32)) as u32)))))) as u16);
    } else {
        if (((((*(chan_wd))) as i32)) == ((4 as i32))) {
            get_random_bytes((((((((&raw mut (rand_byte))) as *mut u32)) as *mut u8)) as *mut core::ffi::c_void), (((1 as i32)) as u64));
            index = (({ let __a: u64 = ((((rand_byte) as u64)).wrapping_add(qdf_mc_timer_get_system_ticks())); let __b: u64 = ((final_cnt) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u8);
            target_channel = (*((((&raw mut (final_lst))) as *mut u16)).wrapping_offset((index) as isize));
            { let __old = index; let __nv = __old.wrapping_sub((({ let __a: i32 = ((index) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8)); index = __nv; __nv };
            primary_seg_start_ch = (*((((&raw mut (final_lst))) as *mut u16)).wrapping_offset((index) as isize));
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_2; }
                    (*((((&raw mut (final_lst))) as *mut u16)).wrapping_offset((((((i) as i32)).wrapping_add(((index) as i32)))) as isize)) = (0 as u16);
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ({ let __a: i32 = ((final_cnt) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_3; }
                    if ((((((*((((&raw mut (final_lst))) as *mut u16)).wrapping_offset((((((i) as i32)).wrapping_mul((4 as i32)))) as isize))) as i32)) != 0) && ((({ let mut __x: i32 = ((((primary_seg_start_ch) as i32)).wrapping_sub((((*((((&raw mut (final_lst))) as *mut u16)).wrapping_offset((((((i) as i32)).wrapping_mul((4 as i32)))) as isize))) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) > ((80 as i32))))) {
                        sec_seg_ch = (((((((*((((&raw mut (final_lst))) as *mut u16)).wrapping_offset((((((i) as i32)).wrapping_mul((4 as i32)))) as isize))) as i32)).wrapping_add((30 as i32)))) as u16);
                        break '__kf_loop_3;
                    }
                }
            }
            if (((!((sec_seg_ch) != 0))) && (((((final_cnt) as i32)) == ((8 as i32))))) {
                (*(chan_wd)) = (((3 as i32)) as u16);
            } else {
                if (!((sec_seg_ch) != 0)) {
                    (*(chan_wd)) = (((2 as i32)) as u16);
                }
            }
            (*(center_freq_seg1)) = ((sec_seg_ch) as u32);
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: Center frequency seg1 = %d\0".as_ptr()) as *const u8), ((b"dfs_find_ch_with_fallback_for_freq\0".as_ptr()) as *const u8), ((sec_seg_ch) as i32));
                }
            }
        } else {
            target_channel = dfs_get_rand_from_lst_for_freq(dfs, (((&raw mut (final_lst))) as *mut u16), final_cnt);
        }
    }
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: target channel = %d\0".as_ptr()) as *const u8), ((b"dfs_find_ch_with_fallback_for_freq\0".as_ptr()) as *const u8), ((target_channel) as i32));
        }
    }
    return target_channel;
}

// source line 1321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_is_freq_in_nol(mut dfs: *mut wlan_dfs, mut freq: u32) -> bool {
    let mut nol: *mut dfs_nolelem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_nolelem);
    if (!(!(dfs).is_null())) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: null dfs\0".as_ptr()) as *const u8), ((b"dfs_is_freq_in_nol\0".as_ptr()) as *const u8));
            }
        }
        return ((0 as i32)) != 0;
    }
    nol = (*(dfs)).dfs_nol;
    '__kf_loop_1: while !(nol).is_null() {
        if ((freq) == ((*(nol)).nol_freq)) {
            {
                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                    qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: %d is in nol\0".as_ptr()) as *const u8), ((b"dfs_is_freq_in_nol\0".as_ptr()) as *const u8), freq);
                }
            }
            return ((1 as i32)) != 0;
        }
        nol = (*(nol)).nol_next;
    }
    return ((0 as i32)) != 0;
}

// source line 1359
unsafe extern "C" fn dfs_apply_rules_for_freq(mut dfs: *mut wlan_dfs, mut flags: u32, mut random_chan_freq_list: *mut u16, mut random_chan_cnt: *mut u32, mut chan_list: *mut dfs_channel, mut chan_cnt: u32, mut dfs_region: u8, mut acs_info: *mut dfs_acs_info) {
    let mut chan: *mut dfs_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_channel);
    let mut flag_no_weather: bool = ((0 as i32)) != 0;
    let mut flag_no_lower_5g: bool = ((0 as i32)) != 0;
    let mut flag_no_upper_5g: bool = ((0 as i32)) != 0;
    let mut flag_no_dfs_chan: bool = ((0 as i32)) != 0;
    let mut flag_no_2g_chan: bool = ((0 as i32)) != 0;
    let mut flag_no_5g_chan: bool = ((0 as i32)) != 0;
    let mut flag_no_japan_w53: bool = ((0 as i32)) != 0;
    let mut flag_no_6g_freq: bool = false;
    let mut i: i32 = 0 as i32;
    let mut found: bool = ((0 as i32)) != 0;
    let mut j: u16 = 0 as u16;
    let mut freq_list: [u16; 16] = core::mem::zeroed::<[u16; 16]>();
    let mut num_channels: u8 = (0 as u8);
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: flags %d\0".as_ptr()) as *const u8), ((b"dfs_apply_rules_for_freq\0".as_ptr()) as *const u8), flags);
        }
    }
    flag_no_weather = ((if ((((dfs_region) as i32)) == ((2 as i32))) { ((flags) & ((((2 as i32)) as u32))) } else { (0 as u32) })) != 0;
    if ((((((dfs_region) as i32)) == ((3 as i32)))) || (((((dfs_region) as i32)) == ((6 as i32))))) {
        flag_no_lower_5g = (((flags) & ((((4 as i32)) as u32)))) != 0;
        flag_no_upper_5g = (((flags) & ((((8 as i32)) as u32)))) != 0;
        flag_no_japan_w53 = (((flags) & ((((256 as i32)) as u32)))) != 0;
    }
    flag_no_dfs_chan = (((flags) & ((((16 as i32)) as u32)))) != 0;
    flag_no_2g_chan = (((flags) & ((((64 as i32)) as u32)))) != 0;
    flag_no_5g_chan = (((flags) & ((((32 as i32)) as u32)))) != 0;
    flag_no_6g_freq = (((flags) & ((((1024 as i32)) as u32)))) != 0;
    if (((flags) & ((((1 as i32)) as u32)))) != 0 {
        num_channels = dfs_get_bonding_channel_without_seg_info_for_freq((*(dfs)).dfs_curchan, (((&raw mut (freq_list))) as *mut u16));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (chan_cnt))) { break '__kf_loop_1; }
            chan = ((((chan_list).wrapping_offset((i) as isize))) as *mut dfs_channel);
            found = ((0 as i32)) != 0;
            if (((((((*(chan)).dfs_ch_ieee) as i32)) == ((0 as i32)))) || ((((((*(chan)).dfs_ch_ieee) as i32)) > ((184 as i32))))) {
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: invalid channel %d\0".as_ptr()) as *const u8), ((b"dfs_apply_rules_for_freq\0".as_ptr()) as *const u8), (((*(chan)).dfs_ch_ieee) as i32));
                    }
                }
                continue '__kf_loop_1;
            }
            if (((flags) & ((((1 as i32)) as u32)))) != 0 {
                {
                    j = (0 as u16);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as i32)) < (((num_channels) as i32)))) { break '__kf_loop_2; }
                        if (((((*(chan)).dfs_ch_freq) as i32)) == ((((*((((&raw mut (freq_list))) as *mut u16)).wrapping_offset((j) as isize))) as i32))) {
                            {
                                if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                                    qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: skip %d current operating channel\0".as_ptr()) as *const u8), ((b"dfs_apply_rules_for_freq\0".as_ptr()) as *const u8), (((*(chan)).dfs_ch_freq) as i32));
                                }
                            }
                            found = ((1 as i32)) != 0;
                            break '__kf_loop_2;
                        }
                    }
                }
                if found {
                    continue '__kf_loop_1;
                }
            }
            if ((!(acs_info).is_null()) && (((((*(acs_info)).acs_mode) as i32)) != 0)) {
                {
                    j = (0 as u16);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as i32)) < ((((*(acs_info)).num_of_channel) as i32)))) { break '__kf_loop_3; }
                        if (((*((*(acs_info)).chan_freq_list).wrapping_offset((j) as isize))) == ((((*(chan)).dfs_ch_freq) as u32))) {
                            found = ((1 as i32)) != 0;
                            break '__kf_loop_3;
                        }
                    }
                }
                if (!(found)) {
                    {
                        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                            qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: skip ch freq %d not in acs range\0".as_ptr()) as *const u8), ((b"dfs_apply_rules_for_freq\0".as_ptr()) as *const u8), (((*(chan)).dfs_ch_freq) as i32));
                        }
                    }
                    continue '__kf_loop_1;
                }
                found = ((0 as i32)) != 0;
            }
            if (((((flag_no_2g_chan) as i32)) != 0) && ((((((*(chan)).dfs_ch_freq) as i32)) <= ((2484 as i32))))) {
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: skip 2.4 GHz channel=%d\0".as_ptr()) as *const u8), ((b"dfs_apply_rules_for_freq\0".as_ptr()) as *const u8), (((*(chan)).dfs_ch_ieee) as i32));
                    }
                }
                continue '__kf_loop_1;
            }
            if (((((flag_no_5g_chan) as i32)) != 0) && ((((wlan_reg_is_5ghz_ch_freq((((*(chan)).dfs_ch_freq) as u32))) as i32)) != 0)) {
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: skip 5 GHz channel=%d\0".as_ptr()) as *const u8), ((b"dfs_apply_rules_for_freq\0".as_ptr()) as *const u8), (((*(chan)).dfs_ch_ieee) as i32));
                    }
                }
                continue '__kf_loop_1;
            }
            if flag_no_weather {
                if (((((((*(chan)).dfs_ch_freq) as i32)) >= ((5600 as i32)))) && ((((((*(chan)).dfs_ch_freq) as i32)) <= ((5650 as i32))))) {
                    {
                        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                            qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: skip weather channel=%d\0".as_ptr()) as *const u8), ((b"dfs_apply_rules_for_freq\0".as_ptr()) as *const u8), (((*(chan)).dfs_ch_ieee) as i32));
                        }
                    }
                    continue '__kf_loop_1;
                }
            }
            if (((((flag_no_lower_5g) as i32)) != 0) && ((((((((*(chan)).dfs_ch_freq) as i32)) >= ((5180 as i32)))) && ((((((*(chan)).dfs_ch_freq) as i32)) <= ((5320 as i32))))))) {
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: skip indoor channel=%d\0".as_ptr()) as *const u8), ((b"dfs_apply_rules_for_freq\0".as_ptr()) as *const u8), (((*(chan)).dfs_ch_ieee) as i32));
                    }
                }
                continue '__kf_loop_1;
            }
            if (((((flag_no_upper_5g) as i32)) != 0) && ((((((((*(chan)).dfs_ch_freq) as i32)) >= ((5500 as i32)))) && ((((((*(chan)).dfs_ch_freq) as i32)) <= ((5720 as i32))))))) {
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: skip outdoor channel=%d\0".as_ptr()) as *const u8), ((b"dfs_apply_rules_for_freq\0".as_ptr()) as *const u8), (((*(chan)).dfs_ch_ieee) as i32));
                    }
                }
                continue '__kf_loop_1;
            }
            if (((((flag_no_6g_freq) as i32)) != 0) && ((((wlan_reg_is_6ghz_chan_freq((*(chan)).dfs_ch_freq)) as i32)) != 0)) {
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: skip 6 GHz channel=%d\0".as_ptr()) as *const u8), ((b"dfs_apply_rules_for_freq\0".as_ptr()) as *const u8), (((*(chan)).dfs_ch_ieee) as i32));
                    }
                }
                continue '__kf_loop_1;
            }
            if (((((flag_no_dfs_chan) as i32)) != 0) && (((((((*(chan)).dfs_ch_flagext) as i32)) & ((2 as i32)))) != 0)) {
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: skip dfs channel=%d\0".as_ptr()) as *const u8), ((b"dfs_apply_rules_for_freq\0".as_ptr()) as *const u8), (((*(chan)).dfs_ch_ieee) as i32));
                    }
                }
                continue '__kf_loop_1;
            }
            if (((((flag_no_japan_w53) as i32)) != 0) && ((((((((*(chan)).dfs_ch_freq) as i32)) >= ((5260 as i32)))) && ((((((*(chan)).dfs_ch_freq) as i32)) <= ((5320 as i32))))))) {
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: skip japan W53 channel=%d\0".as_ptr()) as *const u8), ((b"dfs_apply_rules_for_freq\0".as_ptr()) as *const u8), (((*(chan)).dfs_ch_ieee) as i32));
                    }
                }
                continue '__kf_loop_1;
            }
            if dfs_is_freq_in_nol(dfs, (((*(chan)).dfs_ch_freq) as u32)) {
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: skip nol channel=%d\0".as_ptr()) as *const u8), ((b"dfs_apply_rules_for_freq\0".as_ptr()) as *const u8), (((*(chan)).dfs_ch_ieee) as i32));
                    }
                }
                continue '__kf_loop_1;
            }
            (*(random_chan_freq_list).wrapping_offset(((*(random_chan_cnt))) as isize)) = (*(chan)).dfs_ch_freq;
            { let __lp = (random_chan_cnt) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
}

// source line 1530
unsafe extern "C" fn dfs_remove_spruce_spur_channels_for_bw_20_40(mut freq_list: *mut u16, mut freq_count: u8) {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((freq_count) as i32)))) { break '__kf_loop_1; }
            if (((((((*(freq_list).wrapping_offset((i) as isize))) as i32)) >= ((5200 as i32)))) && ((((((*(freq_list).wrapping_offset((i) as isize))) as i32)) <= ((5240 as i32))))) {
                (*(freq_list).wrapping_offset((i) as isize)) = (0 as u16);
            }
        }
    }
}

// source line 1542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_prepare_random_channel_for_freq(mut dfs: *mut wlan_dfs, mut chan_list: *mut dfs_channel, mut chan_cnt: u32, mut flags: u32, mut chan_params: *mut ch_params, mut dfs_region: u8, mut acs_info: *mut dfs_acs_info) -> u16 {
    let mut i: i32 = (0 as i32);
    let mut final_cnt: u8 = (0 as u8);
    let mut target_freq: u16 = (0 as u16);
    let mut random_chan_freq_list: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut random_chan_cnt: u32 = (0 as u32);
    let mut flag_no_weather: u16 = (0 as u16);
    let mut leakage_adjusted_lst: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut final_lst: [u16; 102] = { let mut __init: [u16; 102] = core::mem::zeroed();
__init[0] = (0 as u16);
__init };
    let mut chan_wd: *mut u16 = (((((&raw mut (*(chan_params)).ch_width)) as *mut u32)) as *mut u16);
    let mut flag_no_spur_leakage_adj_chans: bool = ((0 as i32)) != 0;
    if (((!(!(chan_list).is_null()))) || ((!((chan_cnt) != 0)))) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: Invalid params %pK, chan_cnt=%d\0".as_ptr()) as *const u8), ((b"dfs_prepare_random_channel_for_freq\0".as_ptr()) as *const u8), chan_list, chan_cnt);
            }
        }
        return (0 as u16);
    }
    if (((((((*(chan_wd))) as i32)) < ((0 as i32)))) || ((((((*(chan_wd))) as i32)) > ((7 as i32))))) {
        {
            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: Invalid chan_wd %d\0".as_ptr()) as *const u8), ((b"dfs_prepare_random_channel_for_freq\0".as_ptr()) as *const u8), (((*(chan_wd))) as i32));
            }
        }
        return (0 as u16);
    }
    random_chan_freq_list = ((__qdf_mem_malloc(((((chan_cnt) as u64)).wrapping_mul((2u64))), ((b"dfs_prepare_random_channel_for_freq\0".as_ptr()) as *const u8), (((1575 as i32)) as u32))) as *mut u16);
    if (!(!(random_chan_freq_list).is_null())) {
        return (0 as u16);
    }
    dfs_apply_rules_for_freq(dfs, flags, random_chan_freq_list, (((&raw mut (random_chan_cnt))) as *mut u32), chan_list, chan_cnt, dfs_region, acs_info);
    flag_no_weather = (((if ((((dfs_region) as i32)) == ((2 as i32))) { ((flags) & ((((2 as i32)) as u32))) } else { (0 as u32) })) as u16);
    flag_no_spur_leakage_adj_chans = (((flags) & ((((2048 as i32)) as u32)))) != 0;
    leakage_adjusted_lst = ((__qdf_mem_malloc(((((random_chan_cnt) as u64)).wrapping_mul((2u64))), ((b"dfs_prepare_random_channel_for_freq\0".as_ptr()) as *const u8), (((1589 as i32)) as u32))) as *mut u16);
    if (!(!(leakage_adjusted_lst).is_null())) {
        __qdf_mem_free(((random_chan_freq_list) as *mut core::ffi::c_void));
        return (0 as u16);
    }
    if (((((flag_no_spur_leakage_adj_chans) as i32)) != 0) && ((((((((*(chan_wd))) as i32)) == ((0 as i32)))) || ((((((*(chan_wd))) as i32)) == ((1 as i32))))))) {
        dfs_remove_spruce_spur_channels_for_bw_20_40(random_chan_freq_list, ((random_chan_cnt) as u8));
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            let mut ret: i32 = 0 as i32;
            qdf_mem_copy(((leakage_adjusted_lst) as *mut core::ffi::c_void), ((random_chan_freq_list) as *const core::ffi::c_void), ((((((random_chan_cnt) as u64)).wrapping_mul((2u64)))) as u32));
            ret = ((dfs_mark_leaking_chan_for_freq(dfs, (((*(chan_wd))) as u32), ((random_chan_cnt) as u8), leakage_adjusted_lst)) as i32);
            if (((0 as i32)) != (ret)) {
                __qdf_mem_free(((random_chan_freq_list) as *mut core::ffi::c_void));
                __qdf_mem_free(((leakage_adjusted_lst) as *mut core::ffi::c_void));
                return (0 as u16);
            }
            if (((((*(chan_wd))) as i32)) == ((0 as i32))) {
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < (random_chan_cnt))) { break '__kf_loop_2; }
                        if (((((*(leakage_adjusted_lst).wrapping_offset((i) as isize))) as i32)) == ((0 as i32))) {
                            continue '__kf_loop_2;
                        }
                        {
                            if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                                qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: Chan freq =%d added to available list\0".as_ptr()) as *const u8), ((b"dfs_prepare_random_channel_for_freq\0".as_ptr()) as *const u8), (((*(leakage_adjusted_lst).wrapping_offset((i) as isize))) as i32));
                            }
                        }
                        (*((((&raw mut (final_lst))) as *mut u16)).wrapping_offset((final_cnt) as isize)) = (*(leakage_adjusted_lst).wrapping_offset((i) as isize));
                        { let __old = final_cnt; let __nv = (__old).wrapping_add(1); final_cnt = __nv; __old };
                    }
                }
                target_freq = dfs_get_rand_from_lst_for_freq(dfs, (((&raw mut (final_lst))) as *mut u16), final_cnt);
                break '__kf_loop_1;
            }
            target_freq = dfs_find_ch_with_fallback_for_freq(dfs, chan_wd, (((&raw mut (*(chan_params)).mhz_freq_seg1)) as *mut u32), leakage_adjusted_lst, random_chan_cnt);
            if (((((((((*(chan_wd))) as i32)) == ((4 as i32)))) && ((((flags) & ((((512 as i32)) as u32)))) != 0))) && ((((target_freq) as i32)) != 0)) {
                wlan_reg_set_channel_params_for_pwrmode((*(dfs)).dfs_pdev_obj, ((target_freq) as u32), (0 as u32), chan_params, (0 as i32));
                if (!(((if (((((((((*(chan_params)).mhz_freq_seg0) >= ((((5660 as i32)) as u32)))) && ((((*(chan_params)).mhz_freq_seg0) <= ((((5805 as i32)) as u32)))))) && ((((*(chan_params)).mhz_freq_seg1) >= ((((5660 as i32)) as u32)))))) && ((((*(chan_params)).mhz_freq_seg1) <= ((((5805 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0)) {
                    (*(chan_wd)) = (((3 as i32)) as u16);
                    target_freq = dfs_find_ch_with_fallback_for_freq(dfs, chan_wd, (((&raw mut (*(chan_params)).mhz_freq_seg1)) as *mut u32), leakage_adjusted_lst, random_chan_cnt);
                }
            }
            if (((((((flag_no_weather) as i32)) != 0) && (((((target_freq) as i32)) == ((5580 as i32)))))) && ((((((*(chan_wd))) as i32)) == ((1 as i32))))) {
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: skip weather adjacent ch freq =%d\n\0".as_ptr()) as *const u8), ((b"dfs_prepare_random_channel_for_freq\0".as_ptr()) as *const u8), ((target_freq) as i32));
                    }
                }
                break '__kf_dw_1;
            }
            if (((((((flag_no_spur_leakage_adj_chans) as i32)) != 0) && (((((((((target_freq) as i32)) >= ((5180 as i32)))) && (((((target_freq) as i32)) <= ((5240 as i32)))))) && (((((target_freq) as i32)) != ((5200 as i32)))))))) && ((((((*(chan_wd))) as i32)) == ((2 as i32))))) {
                {
                    if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
                        qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: skip spruce spur causing (adjacent) channel=%hu\0".as_ptr()) as *const u8), ((b"dfs_prepare_random_channel_for_freq\0".as_ptr()) as *const u8), ((target_freq) as i32));
                    }
                }
                break '__kf_dw_1;
            }
            if (target_freq) != 0 {
                break '__kf_loop_1;
            }
        }
        if !(((1 as i32)) != 0) { break '__kf_loop_1; }
    }
    __qdf_mem_free(((random_chan_freq_list) as *mut core::ffi::c_void));
    __qdf_mem_free(((leakage_adjusted_lst) as *mut core::ffi::c_void));
    {
        if ((((((dfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dfs)))) || (false))) || (((((2097152 as u32)) & ((*(dfs)).dfs_debug_mask))) != 0)) {
            qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_RANDOM_CHAN : %s: target_freq = %d\0".as_ptr()) as *const u8), ((b"dfs_prepare_random_channel_for_freq\0".as_ptr()) as *const u8), ((target_freq) as i32));
        }
    }
    return target_freq;
}

