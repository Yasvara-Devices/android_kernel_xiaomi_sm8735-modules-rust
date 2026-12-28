// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_bus_bandwidth
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_bus_bandwidth.c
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
    pub static bus_bw_table_default: [[u32; 9]; 7] = unsafe { { let mut __init: [[u32; 9]; 7] = core::mem::zeroed();
__init[0][0] = (0 as u32);
__init[0][1] = (((1 as i32)) as u32);
__init[0][2] = (((2 as i32)) as u32);
__init[0][3] = (((3 as i32)) as u32);
__init[0][4] = (((4 as i32)) as u32);
__init[0][5] = (((6 as i32)) as u32);
__init[0][6] = (((7 as i32)) as u32);
__init[0][7] = (((8 as i32)) as u32);
__init[0][8] = (((9 as i32)) as u32);
__init[1][0] = (0 as u32);
__init[1][1] = (((5 as i32)) as u32);
__init[1][2] = (((5 as i32)) as u32);
__init[1][3] = (((5 as i32)) as u32);
__init[1][4] = (((5 as i32)) as u32);
__init[1][5] = (((5 as i32)) as u32);
__init[1][6] = (((5 as i32)) as u32);
__init[1][7] = (((5 as i32)) as u32);
__init[1][8] = (((5 as i32)) as u32);
__init[3][0] = (0 as u32);
__init[3][1] = (((5 as i32)) as u32);
__init[3][2] = (((5 as i32)) as u32);
__init[3][3] = (((5 as i32)) as u32);
__init[3][4] = (((5 as i32)) as u32);
__init[3][5] = (((5 as i32)) as u32);
__init[3][6] = (((5 as i32)) as u32);
__init[3][7] = (((5 as i32)) as u32);
__init[3][8] = (((5 as i32)) as u32);
__init[2][0] = (0 as u32);
__init[2][1] = (((1 as i32)) as u32);
__init[2][2] = (((2 as i32)) as u32);
__init[2][3] = (((3 as i32)) as u32);
__init[2][4] = (((4 as i32)) as u32);
__init[2][5] = (((6 as i32)) as u32);
__init[2][6] = (((7 as i32)) as u32);
__init[2][7] = (((8 as i32)) as u32);
__init[2][8] = (((9 as i32)) as u32);
__init[4][0] = (0 as u32);
__init[4][1] = (((1 as i32)) as u32);
__init[4][2] = (((2 as i32)) as u32);
__init[4][3] = (((3 as i32)) as u32);
__init[4][4] = (((4 as i32)) as u32);
__init[4][5] = (((6 as i32)) as u32);
__init[4][6] = (((7 as i32)) as u32);
__init[4][7] = (((8 as i32)) as u32);
__init[4][8] = (((9 as i32)) as u32);
__init[5][0] = (0 as u32);
__init[5][1] = (((1 as i32)) as u32);
__init[5][2] = (((2 as i32)) as u32);
__init[5][3] = (((3 as i32)) as u32);
__init[5][4] = (((4 as i32)) as u32);
__init[5][5] = (((6 as i32)) as u32);
__init[5][6] = (((7 as i32)) as u32);
__init[5][7] = (((8 as i32)) as u32);
__init[5][8] = (((9 as i32)) as u32);
__init[6][0] = (0 as u32);
__init[6][1] = (((1 as i32)) as u32);
__init[6][2] = (((2 as i32)) as u32);
__init[6][3] = (((3 as i32)) as u32);
__init[6][4] = (((4 as i32)) as u32);
__init[6][5] = (((6 as i32)) as u32);
__init[6][6] = (((7 as i32)) as u32);
__init[6][7] = (((8 as i32)) as u32);
__init[6][8] = (((9 as i32)) as u32);
__init } };
    pub static bus_bw_table_low_latency: [[u32; 9]; 7] = unsafe { { let mut __init: [[u32; 9]; 7] = core::mem::zeroed();
__init[0][0] = (0 as u32);
__init[0][1] = (((9 as i32)) as u32);
__init[0][2] = (((9 as i32)) as u32);
__init[0][3] = (((9 as i32)) as u32);
__init[0][4] = (((9 as i32)) as u32);
__init[0][5] = (((9 as i32)) as u32);
__init[0][6] = (((9 as i32)) as u32);
__init[0][7] = (((9 as i32)) as u32);
__init[0][8] = (((9 as i32)) as u32);
__init[1][0] = (0 as u32);
__init[1][1] = (((9 as i32)) as u32);
__init[1][2] = (((9 as i32)) as u32);
__init[1][3] = (((9 as i32)) as u32);
__init[1][4] = (((9 as i32)) as u32);
__init[1][5] = (((9 as i32)) as u32);
__init[1][6] = (((9 as i32)) as u32);
__init[1][7] = (((9 as i32)) as u32);
__init[1][8] = (((9 as i32)) as u32);
__init[3][0] = (0 as u32);
__init[3][1] = (((9 as i32)) as u32);
__init[3][2] = (((9 as i32)) as u32);
__init[3][3] = (((9 as i32)) as u32);
__init[3][4] = (((9 as i32)) as u32);
__init[3][5] = (((9 as i32)) as u32);
__init[3][6] = (((9 as i32)) as u32);
__init[3][7] = (((9 as i32)) as u32);
__init[3][8] = (((9 as i32)) as u32);
__init[2][0] = (0 as u32);
__init[2][1] = (((9 as i32)) as u32);
__init[2][2] = (((9 as i32)) as u32);
__init[2][3] = (((9 as i32)) as u32);
__init[2][4] = (((9 as i32)) as u32);
__init[2][5] = (((9 as i32)) as u32);
__init[2][6] = (((9 as i32)) as u32);
__init[2][7] = (((9 as i32)) as u32);
__init[2][8] = (((9 as i32)) as u32);
__init[4][0] = (0 as u32);
__init[4][1] = (((9 as i32)) as u32);
__init[4][2] = (((9 as i32)) as u32);
__init[4][3] = (((9 as i32)) as u32);
__init[4][4] = (((9 as i32)) as u32);
__init[4][5] = (((9 as i32)) as u32);
__init[4][6] = (((9 as i32)) as u32);
__init[4][7] = (((9 as i32)) as u32);
__init[4][8] = (((9 as i32)) as u32);
__init[5][0] = (0 as u32);
__init[5][1] = (((9 as i32)) as u32);
__init[5][2] = (((9 as i32)) as u32);
__init[5][3] = (((9 as i32)) as u32);
__init[5][4] = (((9 as i32)) as u32);
__init[5][5] = (((9 as i32)) as u32);
__init[5][6] = (((9 as i32)) as u32);
__init[5][7] = (((9 as i32)) as u32);
__init[5][8] = (((9 as i32)) as u32);
__init[6][0] = (0 as u32);
__init[6][1] = (((9 as i32)) as u32);
__init[6][2] = (((9 as i32)) as u32);
__init[6][3] = (((9 as i32)) as u32);
__init[6][4] = (((9 as i32)) as u32);
__init[6][5] = (((9 as i32)) as u32);
__init[6][6] = (((9 as i32)) as u32);
__init[6][7] = (((9 as i32)) as u32);
__init[6][8] = (((9 as i32)) as u32);
__init } };
}
use __globals::bus_bw_table_default;
use __globals::bus_bw_table_low_latency;

// source line 142
unsafe extern "C" fn bbm_convert_to_pld_bus_lvl(mut vote_lvl: u32) -> u32 {
    match ((vote_lvl) as i128) {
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
            return (((8 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 178
unsafe extern "C" fn bbm_get_bus_bw_level_vote(mut dp_intf: *mut wlan_dp_intf, mut tput_level: u32) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut dot11_mode: u32 = 0 as u32;
    let mut vote_lvl: u32 = (0 as u32);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_intf)).dp_ctx;
    let mut bbm_ctx: *mut bbm_context = (*(dp_ctx)).bbm_ctx;
    let mut lkp_table: *mut [[u32; 9]; 7] = (*(bbm_ctx)).curr_bus_bw_lookup_table;
    let mut client_count: [u16; 7] = core::mem::zeroed::<[u16; 7]>();
    let mut cb_obj: *mut wlan_dp_psoc_callbacks = (((&raw mut (*(dp_ctx)).dp_ops)) as *mut wlan_dp_psoc_callbacks);
    let mut ctx: *mut opaque_hdd_callback_handle = (*(cb_obj)).callback_ctx;
    if ((tput_level) >= ((((9 as i32)) as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid tput level %d\0".as_ptr()) as *const u8), ((b"bbm_get_bus_bw_level_vote\0".as_ptr()) as *const u8), tput_level);
        return (0 as u32);
    }
    match (((*(dp_intf)).device_mode) as i128) {
        0 | 2 => '__kf_sw_1: {
            if (!((((*(cb_obj)).wlan_dp_sta_get_dot11mode).unwrap_unchecked())(ctx, (*(dp_intf)).dev, (((&raw mut (dot11_mode))) as *mut u32)))) {
                break '__kf_sw_1;
            }
            if ((dot11_mode) >= ((((7 as i32)) as u32))) {
                break '__kf_sw_1;
            }
            return (*(((((((lkp_table) as *mut [u32; 9])).wrapping_offset((dot11_mode) as isize))) as *const u32)).wrapping_offset((tput_level) as isize));
        },
        1 | 3 => '__kf_sw_1: {
            if (!((((*(cb_obj)).wlan_dp_get_ap_client_count).unwrap_unchecked())(ctx, (*(dp_intf)).dev, (((&raw mut (client_count))) as *mut u16)))) {
                break '__kf_sw_1;
            }
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((7 as i32)) as u32)))) { break '__kf_loop_2; }
                    if ((((((*((((&raw mut (client_count))) as *mut u16)).wrapping_offset((i) as isize))) as i32)) != 0) && ((((*(((((((lkp_table) as *mut [u32; 9])).wrapping_offset((i) as isize))) as *const u32)).wrapping_offset((tput_level) as isize))) > (vote_lvl)))) {
                        vote_lvl = (*(((((((lkp_table) as *mut [u32; 9])).wrapping_offset((i) as isize))) as *const u32)).wrapping_offset((tput_level) as isize));
                    }
                }
            }
            return vote_lvl;
        },
        11 => '__kf_sw_1: {
            if (!((((*(cb_obj)).wlan_dp_sta_ndi_connected).unwrap_unchecked())(ctx, (*(dp_intf)).dev))) {
                break '__kf_sw_1;
            }
            if ((tput_level) <= ((((4 as i32)) as u32))) {
                return (((5 as i32)) as u32);
            } else {
                return (*(((((((lkp_table) as *mut [u32; 9])).wrapping_offset(((5 as i32)) as isize))) as *const u32)).wrapping_offset((tput_level) as isize));
            }
        },
        17 => '__kf_sw_1: {
            return (*(((((((lkp_table) as *mut [u32; 9])).wrapping_offset(((6 as i32)) as isize))) as *const u32)).wrapping_offset((tput_level) as isize));
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return vote_lvl;
}

// source line 261
unsafe extern "C" fn bbm_apply_tput_policy(mut dp_ctx: *mut wlan_dp_psoc_context, mut tput_level: u32) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_intf_next: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut next_vote: u32 = (0 as u32);
    let mut tmp_vote: u32 = 0 as u32;
    let mut bbm_ctx: *mut bbm_context = (*(dp_ctx)).bbm_ctx;
    let mut ctx: *mut opaque_hdd_callback_handle = ((*(dp_ctx)).dp_ops).callback_ctx;
    if ((tput_level) == ((0 as u32))) {
        if ((((*(dp_ctx)).dp_ops).dp_any_adapter_connected).unwrap_unchecked())(ctx) {
            (*((((&raw mut (*(bbm_ctx)).per_policy_vote)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = next_vote;
        }
        return;
    }
    psoc = (*(dp_ctx)).psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"bbm_apply_tput_policy\0".as_ptr()) as *const u8));
        return;
    }
    {
        { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"bbm_apply_tput_policy\0".as_ptr()) as *const u8)); dp_get_front_intf_no_lock(dp_ctx, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf)) }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"bbm_apply_tput_policy\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_intf = dp_intf_next; dp_intf = __v; __v } }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(dp_intf).is_null()))))) { break '__kf_loop_1; }
            if (((((*(dp_intf)).num_links) as i32)) == ((0 as i32))) {
                continue '__kf_loop_1;
            }
            tmp_vote = bbm_get_bus_bw_level_vote(dp_intf, tput_level);
            if ((tmp_vote) > (next_vote)) {
                next_vote = tmp_vote;
            }
        }
    }
    (*((((&raw mut (*(bbm_ctx)).per_policy_vote)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = next_vote;
}

// source line 300
unsafe extern "C" fn bbm_apply_intf_mode_policy(mut bbm_ctx: *mut bbm_context, mut intf_mode: u32, mut set: bool) {
    let mut policy_vote: *mut u32 = (((((((&raw mut (*(bbm_ctx)).intf_policy_vote)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    let mut level: u32 = (0 as u32);
    let mut i: u8 = 0 as u8;
    match ((intf_mode) as i128) {
        17 => '__kf_sw_1: {
            (*(policy_vote).wrapping_offset((intf_mode) as isize)) = (((if (((set) as i32)) != 0 { (7 as i32) } else { (0 as i32) })) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((18 as i32)))) { break '__kf_loop_2; }
            if ((level) < ((*(policy_vote).wrapping_offset((i) as isize)))) {
                level = (*(policy_vote).wrapping_offset((i) as isize));
            }
        }
    }
    (*((((&raw mut (*(bbm_ctx)).per_policy_vote)) as *mut u32)).wrapping_offset(((5 as i32)) as isize)) = level;
}

// source line 336
unsafe extern "C" fn bbm_apply_driver_mode_policy(mut bbm_ctx: *mut bbm_context, mut driver_mode: u32) {
    match ((driver_mode) as i128) {
        4 | 5 => '__kf_sw_1: {
            (*((((&raw mut (*(bbm_ctx)).per_policy_vote)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((7 as i32)) as u32);
            return;
        },
        _ => '__kf_sw_1: {
            (*((((&raw mut (*(bbm_ctx)).per_policy_vote)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
            return;
        },
    }
}

// source line 361
unsafe extern "C" fn bbm_apply_non_persistent_policy(mut dp_ctx: *mut wlan_dp_psoc_context, mut flag: u32) {
    let mut ctx: *mut opaque_hdd_callback_handle = ((*(dp_ctx)).dp_ops).callback_ctx;
    match ((flag) as i128) {
        0 => '__kf_sw_1: {
            if ((((*(dp_ctx)).dp_ops).dp_any_adapter_connected).unwrap_unchecked())(ctx) {
                (*((*(dp_ctx)).bbm_ctx)).curr_vote_level = (((3 as i32)) as u32);
                pld_request_bus_bandwidth((*((*(dp_ctx)).qdf_dev)).dev, ((bbm_convert_to_pld_bus_lvl((((3 as i32)) as u32))) as i32));
            } else {
                (*((*(dp_ctx)).bbm_ctx)).curr_vote_level = (0 as u32);
                pld_request_bus_bandwidth((*((*(dp_ctx)).qdf_dev)).dev, ((bbm_convert_to_pld_bus_lvl((0 as u32))) as i32));
            }
            return;
        },
        1 => '__kf_sw_1: {
            (*((*(dp_ctx)).bbm_ctx)).curr_vote_level = (0 as u32);
            pld_request_bus_bandwidth((*((*(dp_ctx)).qdf_dev)).dev, ((bbm_convert_to_pld_bus_lvl((0 as u32))) as i32));
            return;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: flag %d not handled in res/sus BBM policy\0".as_ptr()) as *const u8), ((b"bbm_apply_non_persistent_policy\0".as_ptr()) as *const u8), flag);
            return;
        },
    }
}

// source line 398
unsafe extern "C" fn bbm_apply_wlm_policy(mut bbm_ctx: *mut bbm_context, mut wlm_level: u32) {
    match ((wlm_level) as i128) {
        0 => '__kf_sw_1: {
            (*(bbm_ctx)).curr_bus_bw_lookup_table = (((&raw const (bus_bw_table_default))) as *mut [[u32; 9]; 7]);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(bbm_ctx)).curr_bus_bw_lookup_table = (((&raw const (bus_bw_table_low_latency))) as *mut [[u32; 9]; 7]);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: wlm level %d not handled in BBM WLM policy\0".as_ptr()) as *const u8), ((b"bbm_apply_wlm_policy\0".as_ptr()) as *const u8), wlm_level);
            break '__kf_sw_1;
        },
    }
}

// source line 424
unsafe extern "C" fn bbm_apply_user_policy(mut bbm_ctx: *mut bbm_context, mut set: bool, mut user_level: u32) -> u32 {
    if ((user_level) >= ((((10 as i32)) as u32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid user vote level %d\0".as_ptr()) as *const u8), ((b"bbm_apply_user_policy\0".as_ptr()) as *const u8), user_level);
        return (((16 as i32)) as u32);
    }
    if set {
        (*((((&raw mut (*(bbm_ctx)).per_policy_vote)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = user_level;
    } else {
        (*((((&raw mut (*(bbm_ctx)).per_policy_vote)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (0 as u32);
    }
    return (0 as u32);
}

// source line 447
unsafe extern "C" fn bbm_request_bus_bandwidth(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut i: u32 = 0 as u32;
    let mut next_vote: u32 = (0 as u32);
    let mut pld_vote: u32 = 0 as u32;
    let mut bbm_ctx: *mut bbm_context = (*(dp_ctx)).bbm_ctx;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(bbm_ctx)).per_policy_vote)) as *mut u32)).wrapping_offset((i) as isize))) > (next_vote)) {
                next_vote = (*((((&raw mut (*(bbm_ctx)).per_policy_vote)) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
    }
    if ((next_vote) != ((*(bbm_ctx)).curr_vote_level)) {
        pld_vote = bbm_convert_to_pld_bus_lvl(next_vote);
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Bus bandwidth vote level change from %d to %d pld_vote: %d\0".as_ptr()) as *const u8), ((b"bbm_request_bus_bandwidth\0".as_ptr()) as *const u8), (*(bbm_ctx)).curr_vote_level, next_vote, pld_vote);
        (*(bbm_ctx)).curr_vote_level = next_vote;
        pld_request_bus_bandwidth((*((*(dp_ctx)).qdf_dev)).dev, ((pld_vote) as i32));
    }
}

// source line 468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_bbm_apply_independent_policy(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut bbm_params) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut bbm_ctx: *mut bbm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bbm_context);
    let mut status: u32 = 0 as u32;
    '__lbl_done: {
        dp_ctx = dp_psoc_get_priv(psoc);
        if (((!(!(dp_ctx).is_null()))) || ((!(!(params).is_null())))) {
            return;
        }
        bbm_ctx = (*(dp_ctx)).bbm_ctx;
        qdf_mutex_acquire((((&raw mut (*(bbm_ctx)).bbm_lock)) as *mut qdf_lock_s));
        match (((*(params)).policy) as i128) {
            1 => '__kf_sw_1: {
                bbm_apply_tput_policy(dp_ctx, ((*(params)).policy_info).tput_level);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                bbm_apply_non_persistent_policy(dp_ctx, ((*(params)).policy_info).flag);
                break '__lbl_done;
            },
            0 => '__kf_sw_1: {
                bbm_apply_driver_mode_policy(bbm_ctx, ((*(params)).policy_info).driver_mode);
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                bbm_apply_wlm_policy(bbm_ctx, ((*(params)).policy_info).wlm_level);
                break '__lbl_done;
            },
            2 => '__kf_sw_1: {
                status = bbm_apply_user_policy(bbm_ctx, (((*(params)).policy_info).usr).set, (((*(params)).policy_info).usr).user_level);
                if (((0 as u32)) != (status)) {
                    break '__lbl_done;
                }
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                bbm_apply_intf_mode_policy(bbm_ctx, (((*(params)).policy_info).intf).intf_mode, (((*(params)).policy_info).intf).set);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: BBM policy %d not handled\0".as_ptr()) as *const u8), ((b"dp_bbm_apply_independent_policy\0".as_ptr()) as *const u8), (*(params)).policy);
                break '__lbl_done;
            },
        }
        bbm_request_bus_bandwidth(dp_ctx);
    } // label: done
    qdf_mutex_release((((&raw mut (*(bbm_ctx)).bbm_lock)) as *mut qdf_lock_s));
}

// source line 524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_bbm_context_init(mut psoc: *mut wlan_objmgr_psoc) -> i32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut bbm_ctx: *mut bbm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bbm_context);
    let mut status: u32 = 0 as u32;
    '__lbl_free_ctx: {
        dp_ctx = dp_psoc_get_priv(psoc);
        if (!(!(dp_ctx).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        bbm_ctx = ((__qdf_mem_malloc((152u64), ((b"dp_bbm_context_init\0".as_ptr()) as *const u8), (((533 as i32)) as u32))) as *mut bbm_context);
        if (!(!(bbm_ctx).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(bbm_ctx)).curr_bus_bw_lookup_table = (((&raw const (bus_bw_table_default))) as *mut [[u32; 9]; 7]);
        status = qdf_mutex_create((((&raw mut (*(bbm_ctx)).bbm_lock)) as *mut qdf_lock_s), ((b"dp_bbm_context_init\0".as_ptr()) as *const u8), (539 as i32));
        if (((0 as u32)) != (status)) {
            break '__lbl_free_ctx;
        }
        (*(dp_ctx)).bbm_ctx = bbm_ctx;
        return (0 as i32);
    } // label: free_ctx
    __qdf_mem_free(((bbm_ctx) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_bbm_context_deinit(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut bbm_ctx: *mut bbm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bbm_context);
    dp_ctx = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        return;
    }
    bbm_ctx = (*(dp_ctx)).bbm_ctx;
    if (!(!(bbm_ctx).is_null())) {
        return;
    }
    (*(dp_ctx)).bbm_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bbm_context);
    qdf_mutex_destroy((((&raw mut (*(bbm_ctx)).bbm_lock)) as *mut qdf_lock_s));
    __qdf_mem_free(((bbm_ctx) as *mut core::ffi::c_void));
}

// source line 576
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rtpm_tput_policy_init(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut ctx: *mut dp_rtpm_tput_policy_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rtpm_tput_policy_context);
    dp_ctx = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"dp_rtpm_tput_policy_init\0".as_ptr()) as *const u8));
        return;
    }
    ctx = (((&raw mut (*(dp_ctx)).rtpm_tput_policy_ctx)) as *mut dp_rtpm_tput_policy_context);
    __qdf_runtime_lock_init((((&raw mut (*(ctx)).rtpm_lock)) as *mut qdf_runtime_lock), ((b"&ctx->rtpm_lock\0".as_ptr()) as *const u8));
}

// source line 591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rtpm_tput_policy_deinit(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"dp_rtpm_tput_policy_deinit\0".as_ptr()) as *const u8));
        return;
    }
    qdf_runtime_lock_deinit((((&raw mut ((*(dp_ctx)).rtpm_tput_policy_ctx).rtpm_lock)) as *mut qdf_runtime_lock));
}

// source line 604
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rtpm_tput_policy_apply(mut dp_ctx: *mut wlan_dp_psoc_context, mut tput_level: u32) {
    let mut ctx: *mut dp_rtpm_tput_policy_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_rtpm_tput_policy_context);
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"dp_rtpm_tput_policy_apply\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    if core::hint::unlikely((!(!(soc).is_null()))) {
        return;
    }
    ctx = (((&raw mut (*(dp_ctx)).rtpm_tput_policy_ctx)) as *mut dp_rtpm_tput_policy_context);
    if ((((tput_level) >= ((((3 as i32)) as u32)))) && ((!((qdf_atomic_test_and_set_bit((0 as i32), (((((&raw mut (*(ctx)).high_tput_vote)) as *mut u64)) as *mut u64))) != 0)))) {
        cdp_set_rtpm_tput_policy_requirement(soc, ((1 as i32)) != 0);
        qdf_runtime_pm_prevent_suspend((((&raw mut (*(ctx)).rtpm_lock)) as *mut qdf_runtime_lock));
    } else {
        if ((((tput_level) < ((((3 as i32)) as u32)))) && ((qdf_atomic_test_and_clear_bit((0 as i32), (((((&raw mut (*(ctx)).high_tput_vote)) as *mut u64)) as *mut u64))) != 0)) {
            cdp_set_rtpm_tput_policy_requirement(soc, ((0 as i32)) != 0);
            qdf_runtime_pm_allow_suspend((((&raw mut (*(ctx)).rtpm_lock)) as *mut qdf_runtime_lock));
        }
    }
}

// source line 626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_rtpm_tput_policy_get_vote(mut dp_ctx: *mut wlan_dp_psoc_context) -> u64 {
    let mut ctx: *mut dp_rtpm_tput_policy_context = (((&raw mut (*(dp_ctx)).rtpm_tput_policy_ctx)) as *mut dp_rtpm_tput_policy_context);
    return (*(ctx)).high_tput_vote;
}

// source line 635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_reset_tcp_delack(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    let mut next_level: u32 = (((1 as i32)) as u32);
    let mut rx_tp_data: wlan_rx_tp_data = { let mut __init: wlan_rx_tp_data = core::mem::zeroed();
__init.level = (0 as u32);
__init };
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"dp_reset_tcp_delack\0".as_ptr()) as *const u8));
        return;
    }
    if (!((*(dp_ctx)).en_tcp_delack_no_lro)) {
        return;
    }
    { let __lp = ((&raw mut (rx_tp_data).rx_tp_flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u16))); *__lp = __nv; __nv };
    (rx_tp_data).level = next_level;
    (*(dp_ctx)).rx_high_ind_cnt = (0 as u32);
    wlan_dp_update_tcp_rx_param(dp_ctx, (((&raw mut (rx_tp_data))) as *mut wlan_rx_tp_data));
}

// source line 666
unsafe extern "C" fn dp_reset_tcp_adv_win_scale(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut rx_tp_data: wlan_rx_tp_data = { let mut __init: wlan_rx_tp_data = core::mem::zeroed();
__init.level = (0 as u32);
__init };
    if (!((((*(dp_ctx)).dp_cfg).enable_tcp_adv_win_scale) != 0)) {
        return;
    }
    { let __lp = ((&raw mut (rx_tp_data).rx_tp_flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u16))); *__lp = __nv; __nv };
    if ((*(dp_ctx)).dp_cfg).tcp_adv_win_scl_disc_lvl_low {
        (rx_tp_data).level = (((1 as i32)) as u32);
    } else {
        (rx_tp_data).level = (0 as u32);
    }
    (*(dp_ctx)).cur_rx_level = (0 as i32);
    wlan_dp_update_tcp_rx_param(dp_ctx, (((&raw mut (rx_tp_data))) as *mut wlan_rx_tp_data));
}

// source line 682
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_update_tcp_rx_param(mut dp_ctx: *mut wlan_dp_psoc_context, mut data: *mut wlan_rx_tp_data) {
    let mut dp_ops: *mut wlan_dp_psoc_callbacks = (((&raw mut (*(dp_ctx)).dp_ops)) as *mut wlan_dp_psoc_callbacks);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_dp_update_tcp_rx_param\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(data).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Data is null\0".as_ptr()) as *const u8), ((b"wlan_dp_update_tcp_rx_param\0".as_ptr()) as *const u8));
        return;
    }
    if ((*(dp_ctx)).dp_cfg).enable_tcp_param_update {
        (((*(dp_ops)).osif_dp_send_tcp_param_update_event).unwrap_unchecked())((*(dp_ctx)).psoc, ((data) as *mut wlan_tp_data), (((1 as i32)) as u8));
    } else {
        (((*(dp_ops)).dp_send_svc_nlink_msg).unwrap_unchecked())(cds_get_radio_index(), (265 as i32), ((data) as *mut core::ffi::c_void), (((8u64)) as i32));
    }
}

// source line 715
unsafe extern "C" fn wlan_dp_update_tcp_tx_param(mut dp_ctx: *mut wlan_dp_psoc_context, mut data: *mut wlan_tx_tp_data) {
    let mut next_tx_level: u32 = 0 as u32;
    let mut tx_tp_data: *mut wlan_tx_tp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_tx_tp_data);
    let mut dp_ops: *mut wlan_dp_psoc_callbacks = (((&raw mut (*(dp_ctx)).dp_ops)) as *mut wlan_dp_psoc_callbacks);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_dp_update_tcp_tx_param\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(data).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Data is null\0".as_ptr()) as *const u8), ((b"wlan_dp_update_tcp_tx_param\0".as_ptr()) as *const u8));
        return;
    }
    tx_tp_data = data;
    next_tx_level = (*(tx_tp_data)).level;
    if ((*(dp_ctx)).dp_cfg).enable_tcp_param_update {
        (((*(dp_ops)).osif_dp_send_tcp_param_update_event).unwrap_unchecked())((*(dp_ctx)).psoc, ((data) as *mut wlan_tp_data), (0 as u8));
    } else {
        (((*(dp_ops)).dp_send_svc_nlink_msg).unwrap_unchecked())(cds_get_radio_index(), (267 as i32), (((((&raw mut (next_tx_level))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as i32));
    }
}

// source line 759
#[inline(always)]
unsafe extern "C" fn dp_low_tput_gro_flush_skip_handler(mut dp_ctx: *mut wlan_dp_psoc_context, mut next_vote_level: u32, mut legacy_client: bool) {
    let mut threshold: u32 = ((*(dp_ctx)).dp_cfg).bus_low_cnt_threshold;
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"dp_low_tput_gro_flush_skip_handler\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    let mut i: i32 = 0 as i32;
    if ((((next_vote_level) == ((((2 as i32)) as u32)))) && ((((legacy_client) as i32)) != 0)) {
        if (({ let __lp = ((&raw mut (*(dp_ctx)).bus_low_vote_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }) >= (threshold)) {
            qdf_atomic_set((((&raw mut (*(dp_ctx)).low_tput_gro_enable)) as *mut atomic_t), (1 as i32));
        }
    } else {
        if (((qdf_atomic_read((((&raw mut (*(dp_ctx)).low_tput_gro_enable)) as *mut atomic_t))) != 0) && (((((*(dp_ctx)).enable_dp_rx_threads) as i32)) != 0)) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: flush queued GRO pkts\0".as_ptr()) as *const u8), ((b"dp_low_tput_gro_flush_skip_handler\0".as_ptr()) as *const u8));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (cdp_get_num_rx_contexts(soc)))) { break '__kf_loop_1; }
                    dp_rx_gro_flush_ind(soc, i, (((1 as i32)) as u32));
                }
            }
        }
        (*(dp_ctx)).bus_low_vote_cnt = (0 as u32);
        qdf_atomic_set((((&raw mut (*(dp_ctx)).low_tput_gro_enable)) as *mut atomic_t), (0 as i32));
    }
}

// source line 805
unsafe extern "C" fn dp_ipa_set_perf_level(mut dp_ctx: *mut wlan_dp_psoc_context, mut tx_pkts: *mut u64, mut rx_pkts: *mut u64, mut ipa_tx_pkts: *mut u32, mut ipa_rx_pkts: *mut u32) {
    if ucfg_ipa_is_fw_wdi_activated((*(dp_ctx)).psoc) {
        ucfg_ipa_uc_stat_query((*(dp_ctx)).pdev, ipa_tx_pkts, ipa_rx_pkts);
        { let __lp = (tx_pkts) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(ipa_tx_pkts))) as u64)); *__lp = __nv; __nv };
        { let __lp = (rx_pkts) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(ipa_rx_pkts))) as u64)); *__lp = __nv; __nv };
        ucfg_ipa_set_perf_level((*(dp_ctx)).pdev, (*(tx_pkts)), (*(rx_pkts)));
        ucfg_ipa_uc_stat_request((*(dp_ctx)).pdev, (((2 as i32)) as u8));
    }
}

// source line 845
#[inline(always)]
unsafe extern "C" fn dp_set_vdev_bundle_require_flag(mut vdev_id: u16, mut dp_ctx: *mut wlan_dp_psoc_context, mut tx_bytes: u64) {
}

// source line 876
#[inline(always)]
unsafe extern "C" fn dp_set_driver_del_ack_enable(mut vdev_id: u16, mut dp_ctx: *mut wlan_dp_psoc_context, mut rx_packets: u64) {
}

// source line 886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_is_current_high_throughput(mut dp_ctx: *mut wlan_dp_psoc_context) -> bool {
    if (((*(dp_ctx)).cur_vote_level) < ((3 as i32))) {
        return ((0 as i32)) != 0;
    } else {
        return ((1 as i32)) != 0;
    }
    false
}

// source line 901
unsafe extern "C" fn wlan_dp_validate_context(mut dp_ctx: *mut wlan_dp_psoc_context) -> i32 {
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP context is null\0".as_ptr()) as *const u8), ((b"wlan_dp_validate_context\0".as_ptr()) as *const u8));
        return ((19 as i32)).wrapping_neg();
    }
    if cds_is_driver_recovering() {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Recovery in progress; state:0x%x\0".as_ptr()) as *const u8), ((b"wlan_dp_validate_context\0".as_ptr()) as *const u8), cds_get_driver_state());
        return ((11 as i32)).wrapping_neg();
    }
    if cds_is_load_or_unload_in_progress() {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Load/unload in progress; state:0x%x\0".as_ptr()) as *const u8), ((b"wlan_dp_validate_context\0".as_ptr()) as *const u8), cds_get_driver_state());
        return ((11 as i32)).wrapping_neg();
    }
    if cds_is_driver_in_bad_state() {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Driver in bad state; state:0x%x\0".as_ptr()) as *const u8), ((b"wlan_dp_validate_context\0".as_ptr()) as *const u8), cds_get_driver_state());
        return ((11 as i32)).wrapping_neg();
    }
    if cds_is_fw_down() {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: FW is down; state:0x%x\0".as_ptr()) as *const u8), ((b"wlan_dp_validate_context\0".as_ptr()) as *const u8), cds_get_driver_state());
        return ((11 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 940
unsafe extern "C" fn dp_tp_level_to_str(mut level: u32) -> *mut u8 {
    match ((level) as i128) {
        0 => '__kf_sw_1: {
            return ((b"NONE\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"LOW\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"MED\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"HIGH\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"INVAL\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 957
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_display_tx_rx_histogram(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    let mut i: i32 = 0 as i32;
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"wlan_dp_display_tx_rx_histogram\0".as_ptr()) as *const u8));
        return;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((4 as i32)) as u32), ((b"BW compute Interval: %d ms\0".as_ptr()) as *const u8), ((*(dp_ctx)).dp_cfg).bus_bw_compute_interval);
    qdf_trace_msg((((69 as i32)) as u32), (((4 as i32)) as u32), ((b"BW TH - Very High: %d Mid High: %d High: %d Med: %d Low: %d DBS: %d\0".as_ptr()) as *const u8), ((*(dp_ctx)).dp_cfg).bus_bw_very_high_threshold, ((*(dp_ctx)).dp_cfg).bus_bw_mid_high_threshold, ((*(dp_ctx)).dp_cfg).bus_bw_high_threshold, ((*(dp_ctx)).dp_cfg).bus_bw_medium_threshold, ((*(dp_ctx)).dp_cfg).bus_bw_low_threshold, ((*(dp_ctx)).dp_cfg).bus_bw_dbs_threshold);
    qdf_trace_msg((((69 as i32)) as u32), (((4 as i32)) as u32), ((b"Enable TCP DEL ACK: %d\0".as_ptr()) as *const u8), (((*(dp_ctx)).en_tcp_delack_no_lro) as i32));
    qdf_trace_msg((((69 as i32)) as u32), (((4 as i32)) as u32), ((b"TCP DEL High TH: %d TCP DEL Low TH: %d\0".as_ptr()) as *const u8), ((*(dp_ctx)).dp_cfg).tcp_delack_thres_high, ((*(dp_ctx)).dp_cfg).tcp_delack_thres_low);
    qdf_trace_msg((((69 as i32)) as u32), (((4 as i32)) as u32), ((b"TCP TX HIGH TP TH: %d (Use to set tcp_output_bytes_lim)\0".as_ptr()) as *const u8), ((*(dp_ctx)).dp_cfg).tcp_tx_high_tput_thres);
    qdf_trace_msg((((69 as i32)) as u32), (((4 as i32)) as u32), ((b"Total entries: %d Current index: %d\0".as_ptr()) as *const u8), (128 as i32), (((*(dp_ctx)).txrx_hist_idx) as i32));
    if !((*(dp_ctx)).txrx_hist).is_null() {
        qdf_trace_msg((((69 as i32)) as u32), (((4 as i32)) as u32), ((b"[index][timestamp]: interval_rx, interval_tx, bus_bw_level, RX TP Level, TX TP Level, Rx:Tx pm_qos\0".as_ptr()) as *const u8));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((128 as i32)))) { break '__kf_loop_1; }
                let mut hist: *mut tx_rx_histogram = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_rx_histogram);
                if ((((*((*(dp_ctx)).txrx_hist).wrapping_offset((i) as isize))).qtime) <= ((0 as u64))) {
                    continue '__kf_loop_1;
                }
                hist = (((((*(dp_ctx)).txrx_hist).wrapping_offset((i) as isize))) as *mut tx_rx_histogram);
                qdf_trace_msg((((69 as i32)) as u32), (((4 as i32)) as u32), ((b"[%3d][%15llu]: %6llu, %6llu, %s, %s, %s, %s:%s\0".as_ptr()) as *const u8), i, (*(hist)).qtime, (*(hist)).interval_rx, (*(hist)).interval_tx, pld_bus_width_type_to_str((*(hist)).next_vote_level), dp_tp_level_to_str((*(hist)).next_rx_level), dp_tp_level_to_str((*(hist)).next_tx_level), (if ((((*(hist)).is_rx_pm_qos_high) as i32)) != 0 { ((b"HIGH\0".as_ptr()) as *mut u8) } else { ((b"LOW\0".as_ptr()) as *mut u8) }), (if ((((*(hist)).is_tx_pm_qos_high) as i32)) != 0 { ((b"HIGH\0".as_ptr()) as *mut u8) } else { ((b"LOW\0".as_ptr()) as *mut u8) }));
            }
        }
    }
}

// source line 1009
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_clear_tx_rx_histogram(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"wlan_dp_clear_tx_rx_histogram\0".as_ptr()) as *const u8));
        return;
    }
    (*(dp_ctx)).txrx_hist_idx = (0 as u16);
    if !((*(dp_ctx)).txrx_hist).is_null() {
        qdf_mem_zero((((*(dp_ctx)).txrx_hist) as *mut core::ffi::c_void), (((5120 as u64)) as u32));
    }
}

// source line 1031
unsafe extern "C" fn wlan_dp_init_tx_rx_histogram(mut dp_ctx: *mut wlan_dp_psoc_context) -> i32 {
    (*(dp_ctx)).txrx_hist = ((__qdf_mem_malloc((5120 as u64), ((b"wlan_dp_init_tx_rx_histogram\0".as_ptr()) as *const u8), (((1034 as i32)) as u32))) as *mut tx_rx_histogram);
    if (!(!((*(dp_ctx)).txrx_hist).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1047
unsafe extern "C" fn wlan_dp_deinit_tx_rx_histogram(mut dp_ctx: *mut wlan_dp_psoc_context) {
    if (((!(!(dp_ctx).is_null()))) || ((!(!((*(dp_ctx)).txrx_hist).is_null())))) {
        return;
    }
    __qdf_mem_free((((*(dp_ctx)).txrx_hist) as *mut core::ffi::c_void));
    (*(dp_ctx)).txrx_hist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_rx_histogram);
}

// source line 1062
unsafe extern "C" fn wlan_dp_display_txrx_stats(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut next_dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut stats: *mut dp_tx_rx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_tx_rx_stats);
    let mut ctx: *mut opaque_hdd_callback_handle = ((*(dp_ctx)).dp_ops).callback_ctx;
    let mut i: i32 = (0 as i32);
    let mut total_rx_pkt: u32 = 0 as u32;
    let mut total_rx_dropped: u32 = 0 as u32;
    let mut total_rx_delv: u32 = 0 as u32;
    let mut total_rx_refused: u32 = 0 as u32;
    let mut total_tx_pkt: u32 = 0 as u32;
    let mut total_tx_dropped: u32 = 0 as u32;
    let mut total_tx_orphaned: u32 = 0 as u32;
    {
        { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"wlan_dp_display_txrx_stats\0".as_ptr()) as *const u8)); dp_get_front_intf_no_lock(dp_ctx, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf)) }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (next_dp_intf))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"wlan_dp_display_txrx_stats\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_intf = next_dp_intf; dp_intf = __v; __v } }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (next_dp_intf))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(dp_intf).is_null()))))) { break '__kf_loop_1; }
            total_rx_pkt = (0 as u32);
            total_rx_dropped = (0 as u32);
            total_rx_delv = (0 as u32);
            total_rx_refused = (0 as u32);
            total_tx_pkt = (0 as u32);
            total_tx_dropped = (0 as u32);
            total_tx_orphaned = (0 as u32);
            stats = (((&raw mut ((*(dp_intf)).dp_stats).tx_rx_stats)) as *mut dp_tx_rx_stats);
            if (!(((*(dp_intf)).num_links) != 0)) {
                continue '__kf_loop_1;
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: dp_intf: %pM\0".as_ptr()) as *const u8), ((b"wlan_dp_display_txrx_stats\0".as_ptr()) as *const u8), (((&raw mut ((*(dp_intf)).mac_addr).bytes)) as *mut u8));
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((32 as i32)))) { break '__kf_loop_2; }
                    { let __old = total_rx_pkt; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_packets); total_rx_pkt = __nv; __nv };
                    { let __old = total_rx_dropped; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_dropped); total_rx_dropped = __nv; __nv };
                    { let __old = total_rx_delv; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_delivered); total_rx_delv = __nv; __nv };
                    { let __old = total_rx_refused; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_refused); total_rx_refused = __nv; __nv };
                    { let __old = total_tx_pkt; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).tx_called); total_tx_pkt = __nv; __nv };
                    { let __old = total_tx_dropped; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).tx_dropped); total_tx_dropped = __nv; __nv };
                    { let __old = total_tx_orphaned; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).tx_orphaned); total_tx_orphaned = __nv; __nv };
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((32 as i32)))) { break '__kf_loop_3; }
                    if (!((((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).tx_called) != 0)) {
                        continue '__kf_loop_3;
                    }
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Tx CPU[%d]: called %u, dropped %u, orphaned %u\0".as_ptr()) as *const u8), ((b"wlan_dp_display_txrx_stats\0".as_ptr()) as *const u8), i, ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).tx_called, ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).tx_dropped, ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).tx_orphaned);
                }
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: TX - called %u, dropped %u orphan %u\0".as_ptr()) as *const u8), ((b"wlan_dp_display_txrx_stats\0".as_ptr()) as *const u8), total_tx_pkt, total_tx_dropped, total_tx_orphaned);
            ((((*(dp_ctx)).dp_ops).wlan_dp_display_tx_multiq_stats).unwrap_unchecked())(ctx, (*(dp_intf)).dev);
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((32 as i32)))) { break '__kf_loop_4; }
                    if ((((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_packets) == ((0 as u32))) {
                        continue '__kf_loop_4;
                    }
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Rx CPU[%d]: packets %u, dropped %u, delivered %u, refused %u\0".as_ptr()) as *const u8), ((b"wlan_dp_display_txrx_stats\0".as_ptr()) as *const u8), i, ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_packets, ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_dropped, ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_delivered, ((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_6bc95fa0bf28)).wrapping_offset((i) as isize))).rx_refused);
                }
            }
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: RX - packets %u, dropped %u, unsol_arp_mcast_drp %u, delivered %u, refused %u GRO - agg %u drop %u non-agg %u flush_skip %u low_tput_flush %u disabled(conc %u low-tput %u)\0".as_ptr()) as *const u8), ((b"wlan_dp_display_txrx_stats\0".as_ptr()) as *const u8), total_rx_pkt, total_rx_dropped, qdf_atomic_read((((&raw mut (*(stats)).rx_usolict_arp_n_mcast_drp)) as *mut atomic_t)), total_rx_delv, total_rx_refused, (*(stats)).rx_aggregated, (*(stats)).rx_gro_dropped, (*(stats)).rx_non_aggregated, (*(stats)).rx_gro_flush_skip, (*(stats)).rx_gro_low_tput_flush, qdf_atomic_read((((&raw mut (*(dp_ctx)).disable_rx_ol_in_concurrency)) as *mut atomic_t)), qdf_atomic_read((((&raw mut (*(dp_ctx)).disable_rx_ol_in_low_tput)) as *mut atomic_t)));
        }
    }
}

// source line 1149
unsafe extern "C" fn dp_display_periodic_stats(mut dp_ctx: *mut wlan_dp_psoc_context, mut data_in_interval: bool) {
    static mut counter: u32 = 0 as u32;
    static mut data_in_time_period: bool = false;
    let mut soc: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut periodic_stats_disp_time: u32 = (0 as u32);
    let mut ctx: *mut opaque_hdd_callback_handle = ((*(dp_ctx)).dp_ops).callback_ctx;
    wlan_mlme_stats_get_periodic_display_time((*(dp_ctx)).psoc, (((&raw mut (periodic_stats_disp_time))) as *mut u32));
    if (!((periodic_stats_disp_time) != 0)) {
        return;
    }
    soc = ((__cds_get_context((((71 as i32)) as u32), ((b"dp_display_periodic_stats\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    if (!(!(soc).is_null())) {
        return;
    }
    { let __old = counter; let __nv = (__old).wrapping_add(1); counter = __nv; __old };
    if data_in_interval {
        data_in_time_period = data_in_interval;
    }
    if ((((counter).wrapping_mul(((*(dp_ctx)).dp_cfg).bus_bw_compute_interval))) >= (((periodic_stats_disp_time).wrapping_mul((((1000 as i32)) as u32))))) {
        hif_rtpm_display_last_busy_hist(((__cds_get_context((((61 as i32)) as u32), ((b"dp_display_periodic_stats\0".as_ptr()) as *const u8))) as *mut hif_opaque_softc));
        if data_in_time_period {
            wlan_dp_display_txrx_stats(dp_ctx);
            dp_txrx_ext_dump_stats(soc, (((13 as i32)) as u8));
            cdp_display_stats(soc, (((11 as i32)) as u16), (0 as u32));
            cdp_display_stats(soc, (((12 as i32)) as u16), (0 as u32));
            cdp_display_stats(soc, (((1 as i32)) as u16), (0 as u32));
            cdp_display_stats(soc, (((5 as i32)) as u16), (0 as u32));
            cdp_display_stats(soc, (((27 as i32)) as u16), (0 as u32));
            ((((*(dp_ctx)).dp_ops).wlan_dp_display_netif_queue_history).unwrap_unchecked())(ctx, (0 as u32));
            cdp_display_txrx_hw_info(soc);
            qdf_dp_trace_dump_stats();
            dp_print_haps_stats((*(dp_ctx)).psoc);
        }
        counter = (0 as u32);
        data_in_time_period = ((0 as i32)) != 0;
    }
}

// source line 1213
#[inline(always)]
unsafe extern "C" fn dp_pm_qos_update_cpu_mask(mut mask: *mut cpumask, mut enable_perf_cluster: bool) {
    let mut package_id: i32 = 0 as i32;
    let mut cpus: u32 = 0 as u32;
    let mut perf_cpu_cluster: i32 = ((hif_get_perf_cluster_bitmap()) as i32);
    let mut little_cpu_cluster: i32 = (((1 as u64)) as i32);
    qdf_cpumask_clear(mask);
    {
        cpus = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpus; let __nv = (__old).wrapping_add(1); cpus = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_online_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpus) as u64))) as u32); cpus = __v; __v }; ((cpus) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            package_id = qdf_topology_physical_package_id(cpus);
            if ((((package_id) >= ((0 as i32)))) && (((((((((1 as u64)) << ((package_id) as u32))) & (((little_cpu_cluster) as u64)))) != 0) || ((((((enable_perf_cluster) as i32)) != 0) && (((((((1 as u64)) << ((package_id) as u32))) & (((perf_cpu_cluster) as u64)))) != 0)))))) {
                qdf_cpumask_set_cpu(cpus, mask);
            }
        }
    }
}

// source line 1249
unsafe extern "C" fn dp_bus_bandwidth_work_tune_rx(mut dp_ctx: *mut wlan_dp_psoc_context, mut rx_packets: u64, mut diff_us: u64, mut next_rx_level: *mut u32, mut cpu_mask: *mut cpumask, mut is_rx_pm_qos_high: *mut bool, mut connected: bool) -> bool {
    let mut rx_level_change: bool = ((0 as i32)) != 0;
    let mut rxthread_high_tput_req: bool = false;
    let mut bw_interval_us: u32 = 0 as u32;
    let mut delack_timer_cnt: u32 = ((*(dp_ctx)).dp_cfg).tcp_delack_timer_count;
    let mut avg_rx: u64 = 0 as u64;
    let mut no_rx_offload_pkts: u64 = 0 as u64;
    let mut avg_no_rx_offload_pkts: u64 = 0 as u64;
    let mut rx_offload_pkts: u64 = 0 as u64;
    let mut avg_rx_offload_pkts: u64 = 0 as u64;
    bw_interval_us = ((((*(dp_ctx)).dp_cfg).bus_bw_compute_interval).wrapping_mul((((1000 as i32)) as u32)));
    no_rx_offload_pkts = (*(dp_ctx)).no_rx_offload_pkt_cnt;
    (*(dp_ctx)).no_rx_offload_pkt_cnt = (0 as u64);
    no_rx_offload_pkts = ((no_rx_offload_pkts).wrapping_mul(((bw_interval_us) as u64)));
    no_rx_offload_pkts = qdf_do_div(no_rx_offload_pkts, ((diff_us) as u32));
    avg_no_rx_offload_pkts = { let __a: u64 = ((no_rx_offload_pkts).wrapping_add((*(dp_ctx)).prev_no_rx_offload_pkts)); let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(dp_ctx)).prev_no_rx_offload_pkts = no_rx_offload_pkts;
    if ((rx_packets) >= (no_rx_offload_pkts)) {
        rx_offload_pkts = ((rx_packets).wrapping_sub(no_rx_offload_pkts));
    } else {
        rx_offload_pkts = (0 as u64);
    }
    avg_rx_offload_pkts = { let __a: u64 = ((rx_offload_pkts).wrapping_add((*(dp_ctx)).prev_rx_offload_pkts)); let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(dp_ctx)).prev_rx_offload_pkts = rx_offload_pkts;
    avg_rx = ((avg_no_rx_offload_pkts).wrapping_add(avg_rx_offload_pkts));
    qdf_cpumask_clear(cpu_mask);
    if ((avg_no_rx_offload_pkts) > (((((*(dp_ctx)).dp_cfg).bus_bw_high_threshold) as u64))) {
        rxthread_high_tput_req = ((1 as i32)) != 0;
        (*(is_rx_pm_qos_high)) = ((1 as i32)) != 0;
        dp_pm_qos_update_cpu_mask(cpu_mask, ((1 as i32)) != 0);
    } else {
        if ((avg_rx) > (((((*(dp_ctx)).dp_cfg).bus_bw_high_threshold) as u64))) {
            rxthread_high_tput_req = ((0 as i32)) != 0;
            (*(is_rx_pm_qos_high)) = ((0 as i32)) != 0;
            dp_pm_qos_update_cpu_mask(cpu_mask, ((0 as i32)) != 0);
        } else {
            (*(is_rx_pm_qos_high)) = ((0 as i32)) != 0;
            rxthread_high_tput_req = ((0 as i32)) != 0;
        }
    }
    if (cds_sched_handle_throughput_req(rxthread_high_tput_req)) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Rx thread high_tput(%d) affinity request failed\0".as_ptr()) as *const u8), ((b"dp_bus_bandwidth_work_tune_rx\0".as_ptr()) as *const u8), ((rxthread_high_tput_req) as i32));
    }
    if ((avg_rx) > (((((*(dp_ctx)).dp_cfg).tcp_delack_thres_high) as u64))) {
        if (((((*(dp_ctx)).cur_rx_level) != ((3 as i32)))) && ((({ let __lp = ((&raw mut (*(dp_ctx)).rx_high_ind_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }) == (delack_timer_cnt)))) {
            (*(next_rx_level)) = (((3 as i32)) as u32);
        }
    } else {
        if (((((((*(dp_ctx)).dp_cfg).tcp_adv_win_scl_disc_lvl_low) as i32)) != 0) || ((((connected) as i32)) != 0)) {
            (*(dp_ctx)).rx_high_ind_cnt = (0 as u32);
            (*(next_rx_level)) = (((1 as i32)) as u32);
        } else {
            (*(dp_ctx)).rx_high_ind_cnt = (0 as u32);
            (*(next_rx_level)) = (0 as u32);
            (*(dp_ctx)).cur_rx_level = (0 as i32);
        }
    }
    if (((((*(dp_ctx)).cur_rx_level) as u32)) != ((*(next_rx_level)))) {
        let mut rx_tp_data: wlan_rx_tp_data = { let mut __init: wlan_rx_tp_data = core::mem::zeroed();
__init.level = (0 as u32);
__init };
        (*(dp_ctx)).cur_rx_level = (((*(next_rx_level))) as i32);
        rx_level_change = ((1 as i32)) != 0;
        if (*(dp_ctx)).en_tcp_delack_no_lro {
            { let __lp = ((&raw mut (rx_tp_data).rx_tp_flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u16))); *__lp = __nv; __nv };
        }
        if (((*(dp_ctx)).dp_cfg).enable_tcp_adv_win_scale) != 0 {
            { let __lp = ((&raw mut (rx_tp_data).rx_tp_flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u16))); *__lp = __nv; __nv };
        }
        (rx_tp_data).level = (*(next_rx_level));
        wlan_dp_update_tcp_rx_param(dp_ctx, (((&raw mut (rx_tp_data))) as *mut wlan_rx_tp_data));
    }
    return rx_level_change;
}

// source line 1369
unsafe extern "C" fn dp_bus_bandwidth_work_tune_tx(mut dp_ctx: *mut wlan_dp_psoc_context, mut tx_packets: u64, mut diff_us: u64, mut next_tx_level: *mut u32, mut cpu_mask: *mut cpumask, mut is_tx_pm_qos_high: *mut bool) -> bool {
    let mut tx_level_change: bool = ((0 as i32)) != 0;
    let mut bw_interval_us: u32 = 0 as u32;
    let mut no_tx_offload_pkts: u64 = 0 as u64;
    let mut avg_no_tx_offload_pkts: u64 = 0 as u64;
    let mut tx_offload_pkts: u64 = 0 as u64;
    let mut avg_tx_offload_pkts: u64 = 0 as u64;
    let mut avg_tx: u64 = 0 as u64;
    bw_interval_us = ((((*(dp_ctx)).dp_cfg).bus_bw_compute_interval).wrapping_mul((((1000 as i32)) as u32)));
    no_tx_offload_pkts = (*(dp_ctx)).no_tx_offload_pkt_cnt;
    no_tx_offload_pkts = ((no_tx_offload_pkts).wrapping_mul(((bw_interval_us) as u64)));
    no_tx_offload_pkts = qdf_do_div(no_tx_offload_pkts, ((diff_us) as u32));
    avg_no_tx_offload_pkts = { let __a: u64 = ((no_tx_offload_pkts).wrapping_add((*(dp_ctx)).prev_no_tx_offload_pkts)); let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(dp_ctx)).no_tx_offload_pkt_cnt = (0 as u64);
    (*(dp_ctx)).prev_no_tx_offload_pkts = no_tx_offload_pkts;
    if ((tx_packets) >= (no_tx_offload_pkts)) {
        tx_offload_pkts = ((tx_packets).wrapping_sub(no_tx_offload_pkts));
    } else {
        tx_offload_pkts = (0 as u64);
    }
    avg_tx_offload_pkts = { let __a: u64 = ((tx_offload_pkts).wrapping_add((*(dp_ctx)).prev_tx_offload_pkts)); let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(dp_ctx)).prev_tx_offload_pkts = tx_offload_pkts;
    avg_tx = ((avg_no_tx_offload_pkts).wrapping_add(avg_tx_offload_pkts));
    (*(dp_ctx)).prev_tx = tx_packets;
    qdf_cpumask_clear(cpu_mask);
    if ((avg_no_tx_offload_pkts) > (((((*(dp_ctx)).dp_cfg).bus_bw_very_high_threshold) as u64))) {
        dp_pm_qos_update_cpu_mask(cpu_mask, ((1 as i32)) != 0);
        (*(is_tx_pm_qos_high)) = ((1 as i32)) != 0;
    } else {
        if ((avg_tx) > (((((*(dp_ctx)).dp_cfg).bus_bw_high_threshold) as u64))) {
            dp_pm_qos_update_cpu_mask(cpu_mask, ((0 as i32)) != 0);
            (*(is_tx_pm_qos_high)) = ((0 as i32)) != 0;
        } else {
            (*(is_tx_pm_qos_high)) = ((0 as i32)) != 0;
        }
    }
    if ((avg_tx) > (((((*(dp_ctx)).dp_cfg).tcp_tx_high_tput_thres) as u64))) {
        (*(next_tx_level)) = (((3 as i32)) as u32);
    } else {
        (*(next_tx_level)) = (((1 as i32)) as u32);
    }
    if (((((((*(dp_ctx)).dp_cfg).enable_tcp_limit_output) as i32)) != 0) && ((((((*(dp_ctx)).cur_tx_level) as u32)) != ((*(next_tx_level)))))) {
        let mut tx_tp_data: wlan_tx_tp_data = { let mut __init: wlan_tx_tp_data = core::mem::zeroed();
__init.level = (0 as u32);
__init };
        (*(dp_ctx)).cur_tx_level = (((*(next_tx_level))) as i32);
        tx_level_change = ((1 as i32)) != 0;
        (tx_tp_data).level = (*(next_tx_level));
        (tx_tp_data).tcp_limit_output = ((1 as i32)) != 0;
        wlan_dp_update_tcp_tx_param(dp_ctx, (((&raw mut (tx_tp_data))) as *mut wlan_tx_tp_data));
    }
    return tx_level_change;
}

// source line 1450
#[inline(always)]
unsafe extern "C" fn dp_sap_p2p_update_mid_high_tput(mut dp_ctx: *mut wlan_dp_psoc_context, mut total_pkts: u64) -> bool {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_intf_next: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (((((*(dp_ctx)).dp_cfg).bus_bw_mid_high_threshold) != 0) && (((total_pkts) > (((((*(dp_ctx)).dp_cfg).bus_bw_mid_high_threshold) as u64))))) {
        {
            { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"dp_sap_p2p_update_mid_high_tput\0".as_ptr()) as *const u8)); dp_get_front_intf_no_lock(dp_ctx, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf)) }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"dp_sap_p2p_update_mid_high_tput\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_intf = dp_intf_next; dp_intf = __v; __v } }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) }; }
                if !((!((!(!(dp_intf).is_null()))))) { break '__kf_loop_1; }
                if (((((*(dp_intf)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(dp_intf)).device_mode) == ((((3 as i32)) as u32))))) {
                    return ((1 as i32)) != 0;
                }
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1468
#[inline(always)]
unsafe extern "C" fn dp_set_tx_irq_affinity(mut dp_ctx: *mut wlan_dp_psoc_context, mut tput_level: u32, mut prev_tput_level: u32) {
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"dp_set_tx_irq_affinity\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    let mut hif_ctx: *mut core::ffi::c_void = __cds_get_context((((61 as i32)) as u32), ((b"dp_set_tx_irq_affinity\0".as_ptr()) as *const u8));
    let mut dev: *mut device = (*((*(dp_ctx)).qdf_dev)).dev;
    let mut cpumask: u32 = (0 as u32);
    if ((((tput_level) >= ((((6 as i32)) as u32)))) && (((prev_tput_level) < ((((6 as i32)) as u32))))) {
        if core::hint::unlikely((((*(dp_ctx)).dp_cfg).dp_irq_affinity_mask) != 0) {
            cpumask = ((*(dp_ctx)).dp_cfg).dp_irq_affinity_mask;
        } else {
            pld_get_cpumask_for_wlan_tx_comp_interrupts(dev, (((&raw mut (cpumask))) as *mut u32));
        }
        hif_set_grp_intr_affinity(((hif_ctx) as *mut hif_opaque_softc), cdp_get_tx_rings_grp_bitmap(soc), cpumask, ((1 as i32)) != 0);
    } else {
        if ((((tput_level) < ((((6 as i32)) as u32)))) && (((prev_tput_level) >= ((((6 as i32)) as u32))))) {
            hif_set_grp_intr_affinity(((hif_ctx) as *mut hif_opaque_softc), cdp_get_tx_rings_grp_bitmap(soc), cpumask, ((0 as i32)) != 0);
        }
    }
}

// source line 1508
unsafe extern "C" fn dp_pld_request_bus_bandwidth(mut dp_ctx: *mut wlan_dp_psoc_context, mut tx_packets: u64, mut rx_packets: u64, mut diff_us: u64, mut connected: bool) {
    let mut index: u16 = 0 as u16;
    let mut vote_level_change: bool = ((0 as i32)) != 0;
    let mut rx_level_change: bool = false;
    let mut tx_level_change: bool = false;
    let mut dptrace_high_tput_req: bool = false;
    let mut total_pkts: u64 = ((tx_packets).wrapping_add(rx_packets));
    let mut next_vote_level: u32 = (((1 as i32)) as u32);
    static mut next_rx_level: u32 = (0 as u32);
    let mut next_tx_level: u32 = (0 as u32);
    let mut pm_qos_cpu_mask_tx: cpumask = core::mem::zeroed::<cpumask>();
    let mut pm_qos_cpu_mask_rx: cpumask = core::mem::zeroed::<cpumask>();
    let mut pm_qos_cpu_mask: cpumask = core::mem::zeroed::<cpumask>();
    let mut is_rx_pm_qos_high: bool = false;
    let mut is_tx_pm_qos_high: bool = false;
    let mut pmqos_on_low_tput: bool = ((0 as i32)) != 0;
    let mut tput_level: u32 = 0 as u32;
    let mut is_tput_level_high: bool = false;
    let mut param: bbm_params = { let mut __init: bbm_params = core::mem::zeroed();
__init.policy = (0 as u32);
__init };
    let mut legacy_client: bool = ((0 as i32)) != 0;
    let mut hif_ctx: *mut core::ffi::c_void = __cds_get_context((((61 as i32)) as u32), ((b"dp_pld_request_bus_bandwidth\0".as_ptr()) as *const u8));
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"dp_pld_request_bus_bandwidth\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    static mut prev_tput_level: u32 = (0 as u32);
    let mut dp_ops: *mut wlan_dp_psoc_callbacks = (((&raw mut (*(dp_ctx)).dp_ops)) as *mut wlan_dp_psoc_callbacks);
    let mut ctx: *mut opaque_hdd_callback_handle = (*(dp_ops)).callback_ctx;
    if (!(!(soc).is_null())) {
        return;
    }
    if ((*(dp_ctx)).high_bus_bw_request) != 0 {
        next_vote_level = (((5 as i32)) as u32);
        tput_level = (((6 as i32)) as u32);
    } else {
        if ((total_pkts) > (((((*(dp_ctx)).dp_cfg).bus_bw_super_high_threshold) as u64))) {
            next_vote_level = (((7 as i32)) as u32);
            tput_level = (((8 as i32)) as u32);
        } else {
            if ((total_pkts) > (((((*(dp_ctx)).dp_cfg).bus_bw_ultra_high_threshold) as u64))) {
                next_vote_level = (((6 as i32)) as u32);
                tput_level = (((7 as i32)) as u32);
            } else {
                if ((total_pkts) > (((((*(dp_ctx)).dp_cfg).bus_bw_very_high_threshold) as u64))) {
                    next_vote_level = (((5 as i32)) as u32);
                    tput_level = (((6 as i32)) as u32);
                } else {
                    if ((total_pkts) > (((((*(dp_ctx)).dp_cfg).bus_bw_high_threshold) as u64))) {
                        next_vote_level = (((4 as i32)) as u32);
                        tput_level = (((4 as i32)) as u32);
                        if dp_sap_p2p_update_mid_high_tput(dp_ctx, total_pkts) {
                            next_vote_level = (((9 as i32)) as u32);
                            tput_level = (((5 as i32)) as u32);
                        }
                    } else {
                        if ((total_pkts) > (((((*(dp_ctx)).dp_cfg).bus_bw_medium_threshold) as u64))) {
                            next_vote_level = (((3 as i32)) as u32);
                            tput_level = (((3 as i32)) as u32);
                        } else {
                            if ((total_pkts) > (((((*(dp_ctx)).dp_cfg).bus_bw_low_threshold) as u64))) {
                                next_vote_level = (((2 as i32)) as u32);
                                tput_level = (((2 as i32)) as u32);
                            } else {
                                next_vote_level = (((1 as i32)) as u32);
                                tput_level = (((1 as i32)) as u32);
                            }
                        }
                    }
                }
            }
        }
    }
    if (((((((!(ucfg_ipa_is_fw_wdi_activated((*(dp_ctx)).psoc)))) && ((((policy_mgr_is_current_hwmode_dbs((*(dp_ctx)).psoc)) as i32)) != 0))) && (((total_pkts) > (((((*(dp_ctx)).dp_cfg).bus_bw_dbs_threshold) as u64)))))) && (((tput_level) < ((((8 as i32)) as u32))))) {
        next_vote_level = (((6 as i32)) as u32);
        tput_level = (((7 as i32)) as u32);
    }
    (param).policy = (((1 as i32)) as u32);
    ((param).policy_info).tput_level = tput_level;
    dp_bbm_apply_independent_policy((*(dp_ctx)).psoc, (((&raw mut (param))) as *mut bbm_params));
    dp_rtpm_tput_policy_apply(dp_ctx, tput_level);
    dptrace_high_tput_req = ((if ((next_vote_level) > ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
    if (qdf_atomic_read((((&raw mut (*(dp_ctx)).num_latency_critical_clients)) as *mut atomic_t))) != 0 {
        legacy_client = ((1 as i32)) != 0;
    }
    dp_low_tput_gro_flush_skip_handler(dp_ctx, next_vote_level, legacy_client);
    if (((((*(dp_ctx)).cur_vote_level) as u32)) != (next_vote_level)) {
        dp_set_tx_irq_affinity(dp_ctx, tput_level, prev_tput_level);
        prev_tput_level = tput_level;
        (*(dp_ctx)).cur_vote_level = ((next_vote_level) as i32);
        vote_level_change = ((1 as i32)) != 0;
        if ((((next_vote_level) == ((((2 as i32)) as u32)))) || (((next_vote_level) == ((((1 as i32)) as u32))))) {
            (((*(dp_ops)).dp_pld_remove_pm_qos).unwrap_unchecked())(ctx);
            if (*(dp_ctx)).dynamic_rps {
                dp_clear_rps_cpu_mask(dp_ctx);
            }
        } else {
            (((*(dp_ops)).dp_pld_request_pm_qos).unwrap_unchecked())(ctx);
            if (*(dp_ctx)).dynamic_rps {
                dp_set_rps_cpu_mask(dp_ctx);
            }
        }
        if (((*(dp_ctx)).dp_cfg).rx_thread_ul_affinity_mask) != 0 {
            if ((((((next_vote_level) == ((((4 as i32)) as u32)))) && (((tx_packets) > (((((*(dp_ctx)).dp_cfg).bus_bw_high_threshold) as u64)))))) && (((rx_packets) > (((((*(dp_ctx)).dp_cfg).bus_bw_low_threshold) as u64))))) {
                cds_sched_handle_rx_thread_affinity_req(((1 as i32)) != 0);
            } else {
                if ((next_vote_level) != ((((4 as i32)) as u32))) {
                    cds_sched_handle_rx_thread_affinity_req(((0 as i32)) != 0);
                }
            }
        }
        (((*(dp_ops)).dp_napi_apply_throughput_policy).unwrap_unchecked())(ctx, tx_packets, rx_packets);
        if ((rx_packets) < (((((*(dp_ctx)).dp_cfg).bus_bw_low_threshold) as u64))) {
            dp_disable_rx_ol_for_low_tput(dp_ctx, ((1 as i32)) != 0);
        } else {
            dp_disable_rx_ol_for_low_tput(dp_ctx, ((0 as i32)) != 0);
        }
        if ((next_vote_level) >= ((((4 as i32)) as u32))) {
            (((*(dp_ops)).dp_pktlog_enable_disable).unwrap_unchecked())(ctx, ((0 as i32)) != 0, (0 as u8), (0 as i32));
        } else {
            if cds_is_packet_log_enabled() {
                (((*(dp_ops)).dp_pktlog_enable_disable).unwrap_unchecked())(ctx, ((1 as i32)) != 0, (0 as u8), (0 as i32));
            }
        }
    }
    qdf_dp_trace_apply_tput_policy(dptrace_high_tput_req);
    rx_level_change = dp_bus_bandwidth_work_tune_rx(dp_ctx, rx_packets, diff_us, (((&raw mut (next_rx_level))) as *mut u32), (((&raw mut (pm_qos_cpu_mask_rx))) as *mut cpumask), (((&raw mut (is_rx_pm_qos_high))) as *mut bool), connected);
    tx_level_change = dp_bus_bandwidth_work_tune_tx(dp_ctx, tx_packets, diff_us, (((&raw mut (next_tx_level))) as *mut u32), (((&raw mut (pm_qos_cpu_mask_tx))) as *mut cpumask), (((&raw mut (is_tx_pm_qos_high))) as *mut bool));
    index = (*(dp_ctx)).txrx_hist_idx;
    if vote_level_change {
        if ((next_vote_level) < ((((4 as i32)) as u32))) {
            is_rx_pm_qos_high = ((0 as i32)) != 0;
            is_tx_pm_qos_high = ((0 as i32)) != 0;
            qdf_cpumask_clear((((&raw mut (pm_qos_cpu_mask))) as *mut cpumask));
            if ((((((next_vote_level) == ((((2 as i32)) as u32)))) && (((rx_packets) > (tx_packets))))) && ((!(legacy_client)))) {
                pmqos_on_low_tput = ((1 as i32)) != 0;
                dp_pm_qos_update_cpu_mask((((&raw mut (pm_qos_cpu_mask))) as *mut cpumask), ((0 as i32)) != 0);
            }
        } else {
            qdf_cpumask_clear((((&raw mut (pm_qos_cpu_mask))) as *mut cpumask));
            qdf_cpumask_or((((&raw mut (pm_qos_cpu_mask))) as *mut cpumask), (((&raw mut (pm_qos_cpu_mask_tx))) as *mut cpumask), (((&raw mut (pm_qos_cpu_mask_rx))) as *mut cpumask));
            if qdf_cpumask_empty((((((&raw mut (pm_qos_cpu_mask))) as *mut cpumask)) as *const cpumask)) {
                dp_pm_qos_update_cpu_mask((((&raw mut (pm_qos_cpu_mask))) as *mut cpumask), ((0 as i32)) != 0);
            }
        }
        (((*(dp_ops)).dp_pm_qos_update_request).unwrap_unchecked())(ctx, (((&raw mut (pm_qos_cpu_mask))) as *mut cpumask));
        is_tput_level_high = ((if ((tput_level) >= ((((4 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
        cdp_set_bus_vote_lvl_high(soc, is_tput_level_high);
    }
    if (((((((vote_level_change) as i32)) != 0) || ((((tx_level_change) as i32)) != 0))) || ((((rx_level_change) as i32)) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: tx:%llu[%llu(off)+%llu(no-off)] rx:%llu[%llu(off)+%llu(no-off)] next_level(vote %u rx %u tx %u rtpm %lu) pm_qos(rx:%u,%*pb tx:%u,%*pb on_low_tput:%u)\0".as_ptr()) as *const u8), ((b"dp_pld_request_bus_bandwidth\0".as_ptr()) as *const u8), tx_packets, (*(dp_ctx)).prev_tx_offload_pkts, (*(dp_ctx)).prev_no_tx_offload_pkts, rx_packets, (*(dp_ctx)).prev_rx_offload_pkts, (*(dp_ctx)).prev_no_rx_offload_pkts, next_vote_level, next_rx_level, next_tx_level, dp_rtpm_tput_policy_get_vote(dp_ctx), ((is_rx_pm_qos_high) as i32), nr_cpu_ids, (((&raw mut (*((((&raw mut (pm_qos_cpu_mask_rx))) as *mut cpumask))).bits)) as *mut u64), ((is_tx_pm_qos_high) as i32), nr_cpu_ids, (((&raw mut (*((((&raw mut (pm_qos_cpu_mask_tx))) as *mut cpumask))).bits)) as *mut u64), ((pmqos_on_low_tput) as i32));
        if !((*(dp_ctx)).txrx_hist).is_null() {
            ((*((*(dp_ctx)).txrx_hist).wrapping_offset((index) as isize))).next_tx_level = next_tx_level;
            ((*((*(dp_ctx)).txrx_hist).wrapping_offset((index) as isize))).next_rx_level = next_rx_level;
            ((*((*(dp_ctx)).txrx_hist).wrapping_offset((index) as isize))).is_rx_pm_qos_high = is_rx_pm_qos_high;
            ((*((*(dp_ctx)).txrx_hist).wrapping_offset((index) as isize))).is_tx_pm_qos_high = is_tx_pm_qos_high;
            ((*((*(dp_ctx)).txrx_hist).wrapping_offset((index) as isize))).next_vote_level = next_vote_level;
            ((*((*(dp_ctx)).txrx_hist).wrapping_offset((index) as isize))).interval_rx = rx_packets;
            ((*((*(dp_ctx)).txrx_hist).wrapping_offset((index) as isize))).interval_tx = tx_packets;
            ((*((*(dp_ctx)).txrx_hist).wrapping_offset((index) as isize))).qtime = qdf_get_log_timestamp();
            { let __lp = ((&raw mut (*(dp_ctx)).txrx_hist_idx)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut (*(dp_ctx)).txrx_hist_idx)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((127 as i32)) as u16))); *__lp = __nv; __nv };
        }
    }
    if (!((((*(dp_ops)).dp_is_roaming_in_progress).unwrap_unchecked())(ctx))) {
        dp_display_periodic_stats(dp_ctx, ((if ((total_pkts) > ((0 as u64))) { (1 as i32) } else { (0 as i32) })) != 0);
        dp_periodic_sta_stats_display(dp_ctx);
    }
    hif_affinity_mgr_set_affinity(((hif_ctx) as *mut hif_opaque_softc));
    wlan_dp_lb_compute_stats_average(dp_ctx, tput_level);
}

// source line 1754
unsafe extern "C" fn wlan_dp_dynamic_rx_aggregation_ctrl(mut dp_intf: *mut wlan_dp_intf) {
    let mut id: i32 = 0 as i32;
    {
        id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((id) < ((2 as i32)))) { break '__kf_loop_1; }
            if (*((((&raw mut (*(dp_intf)).disable_rx_aggr)) as *mut bool)).wrapping_offset((id) as isize)) {
                if (qdf_atomic_read((((&raw mut (*(dp_intf)).gro_disallowed)) as *mut atomic_t))) != 0 {
                    return;
                }
                qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: disable Rx aggregation\0".as_ptr()) as *const u8), ((b"wlan_dp_dynamic_rx_aggregation_ctrl\0".as_ptr()) as *const u8));
                qdf_atomic_set((((&raw mut (*(dp_intf)).gro_disallowed)) as *mut atomic_t), (1 as i32));
                return;
            }
        }
    }
    if (qdf_atomic_read((((&raw mut (*(dp_intf)).gro_disallowed)) as *mut atomic_t))) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: enable Rx aggregation\0".as_ptr()) as *const u8), ((b"wlan_dp_dynamic_rx_aggregation_ctrl\0".as_ptr()) as *const u8));
        qdf_atomic_set((((&raw mut (*(dp_intf)).gro_disallowed)) as *mut atomic_t), (0 as i32));
    }
}

// source line 1786
unsafe extern "C" fn dp_rx_check_qdisc_for_intf(mut dp_intf: *mut wlan_dp_intf) {
    let mut dp_ops: *mut wlan_dp_psoc_callbacks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_callbacks);
    let mut status: u32 = 0 as u32;
    dp_ops = (((&raw mut (*((*(dp_intf)).dp_ctx)).dp_ops)) as *mut wlan_dp_psoc_callbacks);
    status = (((*(dp_ops)).dp_rx_check_qdisc_configured).unwrap_unchecked())((*(dp_intf)).dev, ((*((*(dp_intf)).dp_ctx)).dp_agg_param).tc_ingress_prio);
    if (((0 as u32)) == (status)) {
        wlan_dp_rx_aggr_dis_req(dp_intf, (((1 as i32)) as u32), ((1 as i32)) != 0);
    } else {
        if ((status) == ((((11 as i32)) as u32))) {
            wlan_dp_rx_aggr_dis_req(dp_intf, (((1 as i32)) as u32), ((0 as i32)) != 0);
        }
    }
}

// source line 1815
unsafe extern "C" fn dp_link_monitoring(mut dp_ctx: *mut wlan_dp_psoc_context, mut dp_intf: *mut wlan_dp_intf) {
    let mut peer_stats: *mut cdp_peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_stats);
    let mut status: u32 = 0 as u32;
    let mut soc: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut bss_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    static mut no_rx_times: u32 = 0 as u32;
    let mut rx_packets: u64 = 0 as u64;
    let mut link_speed: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut link_mon: link_monitoring = core::mem::zeroed::<link_monitoring>();
    let mut def_link: *mut wlan_dp_link = (*(dp_intf)).def_link;
    soc = ((__cds_get_context((((71 as i32)) as u32), ((b"dp_link_monitoring\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    if ((((cdp_get_bus_lvl_high(soc)) as i32)) == ((1 as i32))) {
        return;
    }
    link_mon = (*(dp_intf)).link_monitoring;
    if (!((((*(dp_ctx)).dp_ops).link_monitoring_cb).is_some())) {
        return;
    }
    psoc = (*(dp_ctx)).psoc;
    if ((link_mon).is_rx_linkspeed_good) != 0 {
        rx_packets = (((((((!((0 as u64)))).wrapping_sub((*(dp_intf)).prev_rx_packets))).wrapping_add(qdf_net_stats_get_rx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats))))).wrapping_add((((1 as i32)) as u64)));
        if (!((rx_packets) != 0)) {
            { let __old = no_rx_times; let __nv = (__old).wrapping_add(1); no_rx_times = __nv; __old };
        } else {
            no_rx_times = (0 as u32);
        }
        if ((no_rx_times) >= ((((50 as i32)) as u32))) {
            no_rx_times = (0 as u32);
            ((((*(dp_ctx)).dp_ops).link_monitoring_cb).unwrap_unchecked())(psoc, (*(def_link)).link_id, ((0 as i32)) != 0);
            ((*(dp_intf)).link_monitoring).is_rx_linkspeed_good = (0 as u8);
            return;
        }
    }
    peer_stats = ((__qdf_mem_malloc((4032u64), ((b"dp_link_monitoring\0".as_ptr()) as *const u8), (((1862 as i32)) as u32))) as *mut cdp_peer_stats);
    if (!(!(peer_stats).is_null())) {
        return;
    }
    bss_peer = wlan_vdev_get_bsspeer((*(def_link)).vdev);
    if (!(!(bss_peer).is_null())) {
        __qdf_trace_noop((((69 as i32)) as u32), ((b"Invalid bss peer\0".as_ptr()) as *const u8));
        __qdf_mem_free(((peer_stats) as *mut core::ffi::c_void));
        return;
    }
    status = cdp_host_get_peer_stats(soc, (*(def_link)).link_id, (((&raw mut (*(bss_peer)).macaddr)) as *mut u8), peer_stats);
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((peer_stats) as *mut core::ffi::c_void));
        return;
    }
    link_speed = { let __a: u32 = ((*(peer_stats)).rx).last_rx_rate; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if (!(((link_mon).rx_linkspeed_threshold) != 0)) {
        ((((*(dp_ctx)).dp_ops).link_monitoring_cb).unwrap_unchecked())(psoc, (*(def_link)).link_id, ((0 as i32)) != 0);
        ((*(dp_intf)).link_monitoring).is_rx_linkspeed_good = (0 as u8);
    } else {
        if ((((link_speed) > ((link_mon).rx_linkspeed_threshold))) && ((!(((link_mon).is_rx_linkspeed_good) != 0)))) {
            ((((*(dp_ctx)).dp_ops).link_monitoring_cb).unwrap_unchecked())(psoc, (*(def_link)).link_id, ((1 as i32)) != 0);
            ((*(dp_intf)).link_monitoring).is_rx_linkspeed_good = (((1 as i32)) as u8);
        } else {
            if ((((link_speed) < ((link_mon).rx_linkspeed_threshold))) && (((((link_mon).is_rx_linkspeed_good) as i32)) != 0)) {
                ((((*(dp_ctx)).dp_ops).link_monitoring_cb).unwrap_unchecked())(psoc, (*(def_link)).link_id, ((0 as i32)) != 0);
                ((*(dp_intf)).link_monitoring).is_rx_linkspeed_good = (0 as u8);
            }
        }
    }
    __qdf_mem_free(((peer_stats) as *mut core::ffi::c_void));
}

// source line 1922
unsafe extern "C" fn __dp_bus_bw_work_handler(mut dp_ctx: *mut wlan_dp_psoc_context) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut con_sap_dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_intf_next: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut dp_link_next: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut tx_packets: u64 = 0 as u64;
    let mut rx_packets: u64 = 0 as u64;
    let mut tx_bytes: u64 = 0 as u64;
    let mut fwd_tx_packets: u64 = 0 as u64;
    let mut fwd_rx_packets: u64 = 0 as u64;
    let mut fwd_tx_packets_temp: u64 = 0 as u64;
    let mut fwd_rx_packets_temp: u64 = 0 as u64;
    let mut fwd_tx_packets_diff: u64 = 0 as u64;
    let mut fwd_rx_packets_diff: u64 = 0 as u64;
    let mut total_tx: u64 = 0 as u64;
    let mut total_rx: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut connected: bool = false;
    let mut ipa_tx_packets: u32 = 0 as u32;
    let mut ipa_rx_packets: u32 = 0 as u32;
    let mut sta_tx_bytes: u64 = 0 as u64;
    let mut sap_tx_bytes: u64 = 0 as u64;
    let mut diff_us: u64 = 0 as u64;
    let mut curr_time_us: u64 = 0 as u64;
    let mut bw_interval_us: u32 = 0 as u32;
    let mut ctx: *mut opaque_hdd_callback_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_hdd_callback_handle);
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_stop_work: {
        dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
        con_sap_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
        dp_intf_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
        dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
        tx_packets = (0 as u64);
        rx_packets = (0 as u64);
        tx_bytes = (0 as u64);
        fwd_tx_packets = (0 as u64);
        fwd_rx_packets = (0 as u64);
        fwd_tx_packets_temp = (0 as u64);
        fwd_rx_packets_temp = (0 as u64);
        fwd_tx_packets_diff = (0 as u64);
        fwd_rx_packets_diff = (0 as u64);
        total_tx = (0 as u64);
        total_rx = (0 as u64);
        connected = ((0 as i32)) != 0;
        ipa_tx_packets = (0 as u32);
        ipa_rx_packets = (0 as u32);
        sta_tx_bytes = (0 as u64);
        sap_tx_bytes = (0 as u64);
        ctx = ((*(dp_ctx)).dp_ops).callback_ctx;
        if (wlan_dp_validate_context(dp_ctx)) != 0 {
            break '__lbl_stop_work;
        }
        if (*(dp_ctx)).is_suspend {
            return;
        }
        bw_interval_us = ((((*(dp_ctx)).dp_cfg).bus_bw_compute_interval).wrapping_mul((((1000 as i32)) as u32)));
        curr_time_us = qdf_get_log_timestamp();
        diff_us = qdf_log_timestamp_to_usecs(((curr_time_us).wrapping_sub((*(dp_ctx)).bw_vote_time)));
        if (!((diff_us) != 0)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: diff_us can't be 0 which will be used as divisor\0".as_ptr()) as *const u8), ((b"__dp_bus_bw_work_handler\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return;
        }
        (*(dp_ctx)).bw_vote_time = curr_time_us;
        {
            { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"__dp_bus_bw_work_handler\0".as_ptr()) as *const u8)); dp_get_front_intf_no_lock(dp_ctx, (((&raw mut (dp_intf))) as *mut *mut wlan_dp_intf)) }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock), ((b"__dp_bus_bw_work_handler\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_intf = dp_intf_next; dp_intf = __v; __v } }; dp_get_next_intf_no_lock(dp_ctx, dp_intf, (((&raw mut (dp_intf_next))) as *mut *mut wlan_dp_intf)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).intf_list_lock)) as *mut qdf_spinlock)) }; }
                if !((!((!(!(dp_intf).is_null()))))) { break '__kf_loop_1; }
                vdev = __dp_objmgr_get_vdev_by_user((*(dp_intf)).def_link, (((97 as i32)) as u32), ((b"__dp_bus_bw_work_handler\0".as_ptr()) as *const u8));
                if (!(!(vdev).is_null())) {
                    continue '__kf_loop_1;
                }
                if (((((((*(dp_intf)).device_mode) == ((0 as u32)))) || ((((*(dp_intf)).device_mode) == ((((2 as i32)) as u32)))))) && ((!(wlan_cm_is_vdev_active(vdev))))) {
                    __dp_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"__dp_bus_bw_work_handler\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                }
                if (((((((*(dp_intf)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(dp_intf)).device_mode) == ((((3 as i32)) as u32)))))) && ((!(((((*(dp_ctx)).dp_ops).dp_is_ap_active).unwrap_unchecked())(ctx, (*(dp_intf)).dev))))) {
                    __dp_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"__dp_bus_bw_work_handler\0".as_ptr()) as *const u8));
                    continue '__kf_loop_1;
                }
                if ((*(dp_ctx)).dp_agg_param).tc_based_dyn_gro {
                    dp_rx_check_qdisc_for_intf(dp_intf);
                }
                wlan_dp_dynamic_rx_aggregation_ctrl(dp_intf);
                { let __old = tx_packets; let __nv = __old.wrapping_add((((((((!((0 as u64)))).wrapping_sub((*(dp_intf)).prev_tx_packets))).wrapping_add(qdf_net_stats_get_tx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats))))).wrapping_add((((1 as i32)) as u64)))); tx_packets = __nv; __nv };
                { let __old = rx_packets; let __nv = __old.wrapping_add((((((((!((0 as u64)))).wrapping_sub((*(dp_intf)).prev_rx_packets))).wrapping_add(qdf_net_stats_get_rx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats))))).wrapping_add((((1 as i32)) as u64)))); rx_packets = __nv; __nv };
                tx_bytes = (((((((!((0 as u64)))).wrapping_sub((*(dp_intf)).prev_tx_bytes))).wrapping_add(qdf_net_stats_get_tx_bytes((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats))))).wrapping_add((((1 as i32)) as u64)));
                if (((((*(dp_intf)).device_mode) == ((0 as u32)))) && ((((wlan_cm_is_vdev_active(vdev)) as i32)) != 0)) {
                    ((((*(dp_ctx)).dp_ops).dp_send_mscs_action_frame).unwrap_unchecked())(ctx, (*(dp_intf)).dev);
                    if (((*(dp_intf)).link_monitoring).enabled) != 0 {
                        dp_link_monitoring(dp_ctx, dp_intf);
                    }
                }
                ret = ((-1i128) as i32);
                fwd_tx_packets = (0 as u64);
                fwd_rx_packets = (0 as u64);
                if (((((((*(dp_intf)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(dp_intf)).device_mode) == ((((3 as i32)) as u32)))))) || ((((*(dp_intf)).device_mode) == ((((11 as i32)) as u32))))) {
                    {
                        { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"__dp_bus_bw_work_handler\0".as_ptr()) as *const u8)); dp_get_front_link_no_lock(dp_intf, (((&raw mut (dp_link))) as *mut *mut wlan_dp_link)) }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) };
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"__dp_bus_bw_work_handler\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_link = dp_link_next; dp_link = __v; __v } }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) }; }
                            if !((!((!(!(dp_link).is_null()))))) { break '__kf_loop_2; }
                            ret = cdp_get_intra_bss_fwd_pkts_count(((__cds_get_context((((71 as i32)) as u32), ((b"__dp_bus_bw_work_handler\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (*(dp_link)).link_id, (((&raw mut (fwd_tx_packets_temp))) as *mut u64), (((&raw mut (fwd_rx_packets_temp))) as *mut u64));
                            if ((ret) == ((0 as i32))) {
                                { let __old = fwd_tx_packets; let __nv = __old.wrapping_add(fwd_tx_packets_temp); fwd_tx_packets = __nv; __nv };
                                { let __old = fwd_rx_packets; let __nv = __old.wrapping_add(fwd_rx_packets_temp); fwd_rx_packets = __nv; __nv };
                            } else {
                                break '__kf_loop_2;
                            }
                        }
                    }
                }
                if ((ret) == ((0 as i32))) {
                    { let __old = fwd_tx_packets_diff; let __nv = __old.wrapping_add((((((((!((0 as u64)))).wrapping_sub((*(dp_intf)).prev_fwd_tx_packets))).wrapping_add(fwd_tx_packets))).wrapping_add((((1 as i32)) as u64)))); fwd_tx_packets_diff = __nv; __nv };
                    { let __old = fwd_rx_packets_diff; let __nv = __old.wrapping_add((((((((!((0 as u64)))).wrapping_sub((*(dp_intf)).prev_fwd_rx_packets))).wrapping_add(fwd_rx_packets))).wrapping_add((((1 as i32)) as u64)))); fwd_rx_packets_diff = __nv; __nv };
                }
                if (((*(dp_intf)).device_mode) == ((((1 as i32)) as u32))) {
                    con_sap_dp_intf = dp_intf;
                    sap_tx_bytes = qdf_net_stats_get_tx_bytes((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats));
                }
                if (((*(dp_intf)).device_mode) == ((0 as u32))) {
                    sta_tx_bytes = qdf_net_stats_get_tx_bytes((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats));
                }
                {
                    { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"__dp_bus_bw_work_handler\0".as_ptr()) as *const u8)); dp_get_front_link_no_lock(dp_intf, (((&raw mut (dp_link))) as *mut *mut wlan_dp_link)) }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) };
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"__dp_bus_bw_work_handler\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_link = dp_link_next; dp_link = __v; __v } }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) }; }
                        if !((!((!(!(dp_link).is_null()))))) { break '__kf_loop_3; }
                        dp_set_driver_del_ack_enable((((*(dp_link)).link_id) as u16), dp_ctx, rx_packets);
                        dp_set_vdev_bundle_require_flag((((*(dp_link)).link_id) as u16), dp_ctx, tx_bytes);
                    }
                }
                { let __old = total_rx; let __nv = __old.wrapping_add(qdf_net_stats_get_rx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats))); total_rx = __nv; __nv };
                { let __old = total_tx; let __nv = __old.wrapping_add(qdf_net_stats_get_tx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats))); total_tx = __nv; __nv };
                qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).bus_bw_lock)) as *mut qdf_spinlock), ((b"__dp_bus_bw_work_handler\0".as_ptr()) as *const u8));
                (*(dp_intf)).prev_tx_packets = qdf_net_stats_get_tx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats));
                (*(dp_intf)).prev_rx_packets = qdf_net_stats_get_rx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats));
                (*(dp_intf)).prev_fwd_tx_packets = fwd_tx_packets;
                (*(dp_intf)).prev_fwd_rx_packets = fwd_rx_packets;
                (*(dp_intf)).prev_tx_bytes = qdf_net_stats_get_tx_bytes((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats));
                qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).bus_bw_lock)) as *mut qdf_spinlock));
                connected = ((1 as i32)) != 0;
                __dp_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"__dp_bus_bw_work_handler\0".as_ptr()) as *const u8));
            }
        }
        if (!(connected)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bus bandwidth timer running in disconnected state\0".as_ptr()) as *const u8), ((b"__dp_bus_bw_work_handler\0".as_ptr()) as *const u8));
            break '__lbl_stop_work;
        }
        { let __old = tx_packets; let __nv = __old.wrapping_add(fwd_tx_packets_diff); tx_packets = __nv; __nv };
        { let __old = rx_packets; let __nv = __old.wrapping_add(fwd_rx_packets_diff); rx_packets = __nv; __nv };
        ucfg_ipa_update_tx_stats((*(dp_ctx)).pdev, sta_tx_bytes, sap_tx_bytes);
        dp_ipa_set_perf_level(dp_ctx, (((&raw mut (tx_packets))) as *mut u64), (((&raw mut (rx_packets))) as *mut u64), (((&raw mut (ipa_tx_packets))) as *mut u32), (((&raw mut (ipa_rx_packets))) as *mut u32));
        if !(con_sap_dp_intf).is_null() {
            qdf_net_stats_add_tx_pkts((((&raw mut (*(con_sap_dp_intf)).stats)) as *mut net_device_stats), ipa_tx_packets);
            qdf_net_stats_add_rx_pkts((((&raw mut (*(con_sap_dp_intf)).stats)) as *mut net_device_stats), ipa_rx_packets);
        }
        tx_packets = ((tx_packets).wrapping_mul(((bw_interval_us) as u64)));
        tx_packets = qdf_do_div(tx_packets, ((diff_us) as u32));
        rx_packets = ((rx_packets).wrapping_mul(((bw_interval_us) as u64)));
        rx_packets = qdf_do_div(rx_packets, ((diff_us) as u32));
        dp_pld_request_bus_bandwidth(dp_ctx, tx_packets, rx_packets, diff_us, ((1 as i32)) != 0);
        return;
    } // label: stop_work
    qdf_periodic_work_stop_async((((&raw mut (*(dp_ctx)).bus_bw_work)) as *mut qdf_periodic_work));
    dp_reset_tcp_adv_win_scale(dp_ctx);
}

// source line 2117
unsafe extern "C" fn dp_bus_bw_work_handler(mut context: *mut core::ffi::c_void) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = ((context) as *mut wlan_dp_psoc_context);
    let mut op_sync: *mut qdf_op_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_op_sync);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"dp_bus_bw_work_handler\0".as_ptr()) as *const u8));
        return;
    }
    if (__qdf_op_protect((((&raw mut (op_sync))) as *mut *mut qdf_op_sync), ((b"dp_bus_bw_work_handler\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    __dp_bus_bw_work_handler(dp_ctx);
    __qdf_op_unprotect(op_sync, ((b"dp_bus_bw_work_handler\0".as_ptr()) as *const u8));
}

// source line 2135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_bus_bandwidth_init(mut psoc: *mut wlan_objmgr_psoc) -> i32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    let mut ctx: *mut opaque_hdd_callback_handle = ((*(dp_ctx)).dp_ops).callback_ctx;
    let mut status: u32 = 0 as u32;
    if (((((5 as i32)) as u32)) == (cds_get_conparam())) {
        return (0 as i32);
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    qdf_spinlock_create((((&raw mut (*(dp_ctx)).bus_bw_lock)) as *mut qdf_spinlock), ((b"dp_bus_bandwidth_init\0".as_ptr()) as *const u8), (2146 as i32));
    ((((*(dp_ctx)).dp_ops).dp_pm_qos_add_request).unwrap_unchecked())(ctx);
    wlan_dp_init_tx_rx_histogram(dp_ctx);
    status = __qdf_periodic_work_create((((&raw mut (*(dp_ctx)).bus_bw_work)) as *mut qdf_periodic_work), Some(dp_bus_bw_work_handler), ((dp_ctx) as *mut core::ffi::c_void), ((b"dp_bus_bandwidth_init\0".as_ptr()) as *const u8), (((2153 as i32)) as u32));
    __qdf_trace_noop((((69 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return qdf_status_to_os_return(status);
}

// source line 2160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_bus_bandwidth_deinit(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    let mut ctx: *mut opaque_hdd_callback_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_hdd_callback_handle);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"dp_bus_bandwidth_deinit\0".as_ptr()) as *const u8));
        return;
    }
    ctx = ((*(dp_ctx)).dp_ops).callback_ctx;
    if (((((5 as i32)) as u32)) == (cds_get_conparam())) {
        return;
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    {
        if (!((!(qdf_periodic_work_stop_sync((((&raw mut (*(dp_ctx)).bus_bw_work)) as *mut qdf_periodic_work)))))) {
        }
    }
    __qdf_periodic_work_destroy((((&raw mut (*(dp_ctx)).bus_bw_work)) as *mut qdf_periodic_work), ((b"dp_bus_bandwidth_deinit\0".as_ptr()) as *const u8), (((2182 as i32)) as u32));
    qdf_spinlock_destroy((((&raw mut (*(dp_ctx)).bus_bw_lock)) as *mut qdf_spinlock));
    wlan_dp_deinit_tx_rx_histogram(dp_ctx);
    ((((*(dp_ctx)).dp_ops).dp_pm_qos_remove_request).unwrap_unchecked())(ctx);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 2196
unsafe extern "C" fn __dp_bus_bw_compute_timer_start(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"__dp_bus_bw_compute_timer_start\0".as_ptr()) as *const u8));
        return;
    }
    if (((((5 as i32)) as u32)) == (cds_get_conparam())) {
        return;
    }
    if (((((8 as i32)) as u32)) == (cds_get_conparam())) {
        return;
    }
    qdf_periodic_work_start((((&raw mut (*(dp_ctx)).bus_bw_work)) as *mut qdf_periodic_work), ((*(dp_ctx)).dp_cfg).bus_bw_compute_interval);
    (*(dp_ctx)).bw_vote_time = qdf_get_log_timestamp();
}

// source line 2216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_bus_bw_compute_timer_start(mut psoc: *mut wlan_objmgr_psoc) {
    __qdf_trace_noop((((69 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    __dp_bus_bw_compute_timer_start(psoc);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 2225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_bus_bw_compute_timer_try_start(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    let mut ctx: *mut opaque_hdd_callback_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_hdd_callback_handle);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"dp_bus_bw_compute_timer_try_start\0".as_ptr()) as *const u8));
        return;
    }
    ctx = ((*(dp_ctx)).dp_ops).callback_ctx;
    if ((((*(dp_ctx)).dp_ops).dp_any_adapter_connected).unwrap_unchecked())(ctx) {
        __dp_bus_bw_compute_timer_start(psoc);
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 2251
unsafe extern "C" fn __dp_bus_bw_compute_timer_stop(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut ctx: *mut opaque_hdd_callback_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_hdd_callback_handle);
    let mut soc: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut param: bbm_params = core::mem::zeroed::<bbm_params>();
    let mut is_any_adapter_conn: bool = false;
    let mut interval_us: u64 = 0 as u64;
    '__lbl_exit: {
        dp_ctx = dp_psoc_get_priv(psoc);
        soc = ((__cds_get_context((((71 as i32)) as u32), ((b"__dp_bus_bw_compute_timer_stop\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
        param = { let mut __init: bbm_params = core::mem::zeroed();
__init.policy = (0 as u32);
__init };
        if (((((5 as i32)) as u32)) == (cds_get_conparam())) {
            return;
        }
        if (((((8 as i32)) as u32)) == (cds_get_conparam())) {
            return;
        }
        if (((!(!(dp_ctx).is_null()))) || ((!(!(soc).is_null())))) {
            return;
        }
        ctx = ((*(dp_ctx)).dp_ops).callback_ctx;
        is_any_adapter_conn = ((((*(dp_ctx)).dp_ops).dp_any_adapter_connected).unwrap_unchecked())(ctx);
        if (!(qdf_periodic_work_stop_sync((((&raw mut (*(dp_ctx)).bus_bw_work)) as *mut qdf_periodic_work)))) {
            break '__lbl_exit;
        }
        ucfg_ipa_set_perf_level((*(dp_ctx)).pdev, (0 as u64), (0 as u64));
        dp_reset_tcp_delack(psoc);
        cdp_pdev_reset_driver_del_ack(__cds_get_context((((71 as i32)) as u32), ((b"__dp_bus_bw_compute_timer_stop\0".as_ptr()) as *const u8)), (0 as u8));
        cdp_pdev_reset_bundle_require_flag(((__cds_get_context((((71 as i32)) as u32), ((b"__dp_bus_bw_compute_timer_stop\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (0 as u8));
        cdp_set_bus_vote_lvl_high(soc, ((0 as i32)) != 0);
        (*(dp_ctx)).bw_vote_time = (0 as u64);
    } // label: exit
    if (!(is_any_adapter_conn)) {
        interval_us = ((((((*(dp_ctx)).dp_cfg).bus_bw_compute_interval).wrapping_mul((((1000 as i32)) as u32)))) as u64);
        qdf_atomic_set((((&raw mut (*(dp_ctx)).num_latency_critical_clients)) as *mut atomic_t), (0 as i32));
        dp_pld_request_bus_bandwidth(dp_ctx, (0 as u64), (0 as u64), interval_us, ((0 as i32)) != 0);
    }
    (param).policy = (((1 as i32)) as u32);
    ((param).policy_info).tput_level = (0 as u32);
    dp_bbm_apply_independent_policy(psoc, (((&raw mut (param))) as *mut bbm_params));
}

// source line 2304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_bus_bw_compute_timer_stop(mut psoc: *mut wlan_objmgr_psoc) {
    __qdf_trace_noop((((69 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    __dp_bus_bw_compute_timer_stop(psoc);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 2313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_bus_bw_compute_timer_try_stop(mut psoc: *mut wlan_objmgr_psoc) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    let mut ctx: *mut opaque_hdd_callback_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_hdd_callback_handle);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"dp_bus_bw_compute_timer_try_stop\0".as_ptr()) as *const u8));
        return;
    }
    ctx = ((*(dp_ctx)).dp_ops).callback_ctx;
    if (!(((((*(dp_ctx)).dp_ops).dp_any_adapter_connected).unwrap_unchecked())(ctx))) {
        __dp_bus_bw_compute_timer_stop(psoc);
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 2333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_bus_bw_compute_prev_txrx_stats(mut vdev: *mut wlan_objmgr_vdev) {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No dp_link for objmgr vdev %pK\0".as_ptr()) as *const u8), ((b"dp_bus_bw_compute_prev_txrx_stats\0".as_ptr()) as *const u8), vdev);
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    if (!(!(dp_intf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid dp_intf for dp_link %pK (%pM)\0".as_ptr()) as *const u8), ((b"dp_bus_bw_compute_prev_txrx_stats\0".as_ptr()) as *const u8), dp_link, (((&raw mut ((*(dp_link)).mac_addr).bytes)) as *mut u8));
        return;
    }
    if (((((5 as i32)) as u32)) == (cds_get_conparam())) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).bus_bw_lock)) as *mut qdf_spinlock), ((b"dp_bus_bw_compute_prev_txrx_stats\0".as_ptr()) as *const u8));
    (*(dp_intf)).prev_tx_packets = qdf_net_stats_get_tx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats));
    (*(dp_intf)).prev_rx_packets = qdf_net_stats_get_rx_pkts((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats));
    (*(dp_intf)).prev_tx_bytes = qdf_net_stats_get_tx_bytes((((&raw mut (*(dp_intf)).stats)) as *mut net_device_stats));
    cdp_get_intra_bss_fwd_pkts_count(((__cds_get_context((((71 as i32)) as u32), ((b"dp_bus_bw_compute_prev_txrx_stats\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (*(dp_link)).link_id, (((&raw mut (*(dp_intf)).prev_fwd_tx_packets)) as *mut u64), (((&raw mut (*(dp_intf)).prev_fwd_rx_packets)) as *mut u64));
    qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).bus_bw_lock)) as *mut qdf_spinlock));
}

// source line 2371
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_bus_bw_compute_reset_prev_txrx_stats(mut vdev: *mut wlan_objmgr_vdev) {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No dp_link for objmgr vdev %pK\0".as_ptr()) as *const u8), ((b"dp_bus_bw_compute_reset_prev_txrx_stats\0".as_ptr()) as *const u8), vdev);
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    if (!(!(dp_intf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid dp_intf for dp_link %pK (%pM)\0".as_ptr()) as *const u8), ((b"dp_bus_bw_compute_reset_prev_txrx_stats\0".as_ptr()) as *const u8), dp_link, (((&raw mut ((*(dp_link)).mac_addr).bytes)) as *mut u8));
        return;
    }
    if (((((5 as i32)) as u32)) == (cds_get_conparam())) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(dp_ctx)).bus_bw_lock)) as *mut qdf_spinlock), ((b"dp_bus_bw_compute_reset_prev_txrx_stats\0".as_ptr()) as *const u8));
    (*(dp_intf)).prev_tx_packets = (0 as u64);
    (*(dp_intf)).prev_rx_packets = (0 as u64);
    (*(dp_intf)).prev_fwd_tx_packets = (0 as u64);
    (*(dp_intf)).prev_fwd_rx_packets = (0 as u64);
    (*(dp_intf)).prev_tx_bytes = (0 as u64);
    qdf_spin_unlock_bh((((&raw mut (*(dp_ctx)).bus_bw_lock)) as *mut qdf_spinlock));
}

