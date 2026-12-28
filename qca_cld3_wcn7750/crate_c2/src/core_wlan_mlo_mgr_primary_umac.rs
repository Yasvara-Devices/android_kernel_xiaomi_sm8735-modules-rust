// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlo_mgr_primary_umac
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/src/wlan_mlo_mgr_primary_umac.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 65
unsafe extern "C" fn wlan_mlo_peer_get_rssi(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) {
    let mut mlo_peer_ctx: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut peer: *mut wlan_objmgr_peer = ((obj) as *mut wlan_objmgr_peer);
    let mut rssi_data: *mut mlo_all_link_rssi = ((args) as *mut mlo_all_link_rssi);
    let mut tqm_params: *mut mlpeer_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlpeer_data);
    let mut index: u8 = 0 as u8;
    mlo_peer_ctx = (*(peer)).mlo_peer_ctx;
    index = (*(rssi_data)).current_psoc_id;
    tqm_params = (((((((&raw mut (*(rssi_data)).psoc_tqm_parms)) as *mut mlpeer_data)).wrapping_offset((index) as isize))) as *mut mlpeer_data);
    if (((!((wlan_peer_is_mlo(peer)) != 0))) && ((!(!(mlo_peer_ctx).is_null())))) {
        if ((wlan_peer_get_peer_type(peer)) == ((((4 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(tqm_params)).num_non_ml_peers)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u16)); *__lp = __nv; __nv };
        }
        return;
    }
    if (!(!(mlo_peer_ctx).is_null())) {
        return;
    }
    if (((((*(mlo_peer_ctx)).migrate_primary_umac_psoc_id) as i32)) == ((((*(rssi_data)).current_psoc_id) as i32))) {
        { let __lp = ((&raw mut (*(tqm_params)).total_rssi)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((((*(mlo_peer_ctx)).avg_link_rssi) as i32)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(tqm_params)).num_ml_peers)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u16)); *__lp = __nv; __nv };
        return;
    }
    if (((((((*(mlo_peer_ctx)).primary_umac_psoc_id) as i32)) == ((((*(rssi_data)).current_psoc_id) as i32)))) && ((((((*(mlo_peer_ctx)).migrate_primary_umac_psoc_id) as i32)) == ((255 as i32))))) {
        { let __lp = ((&raw mut (*(tqm_params)).total_rssi)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((((*(mlo_peer_ctx)).avg_link_rssi) as i32)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(tqm_params)).num_ml_peers)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u16)); *__lp = __nv; __nv };
    }
}

// source line 108
unsafe extern "C" fn wlan_get_rssi_data_each_psoc(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void, mut index: u8) {
    let mut rssi_data: *mut mlo_all_link_rssi = ((arg) as *mut mlo_all_link_rssi);
    let mut tqm_params: *mut mlpeer_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlpeer_data);
    tqm_params = (((((((&raw mut (*(rssi_data)).psoc_tqm_parms)) as *mut mlpeer_data)).wrapping_offset((index) as isize))) as *mut mlpeer_data);
    (*(tqm_params)).total_rssi = (0 as i32);
    (*(tqm_params)).num_ml_peers = (0 as u16);
    (*(tqm_params)).num_non_ml_peers = (0 as u16);
    (*(tqm_params)).max_ml_peers = (((512 as i32)) as u16);
    (*(rssi_data)).current_psoc_id = index;
    { let __lp = ((&raw mut (*(rssi_data)).num_psocs)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    wlan_objmgr_iterate_obj_list(psoc, (((3 as i32)) as u32), Some(wlan_mlo_peer_get_rssi), ((rssi_data) as *mut core::ffi::c_void), (0 as u8), (((90 as i32)) as u32));
}

// source line 129
unsafe extern "C" fn mld_get_link_rssi(mut rssi_data: *mut mlo_all_link_rssi) -> u32 {
    (*(rssi_data)).num_psocs = (0 as u8);
    wlan_objmgr_iterate_psoc_list(Some(wlan_get_rssi_data_each_psoc), ((rssi_data) as *mut core::ffi::c_void), (((90 as i32)) as u32));
    return (0 as u32);
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mld_get_best_primary_umac_w_rssi(mut ml_peer: *mut wlan_mlo_peer_context, mut link_vdevs: *mut *mut wlan_objmgr_vdev, mut allow_all_links: bool, mut rssi_data: *const mlo_all_link_rssi) -> u8 {
    let mut i: u8 = 0 as u8;
    let mut avg_rssi: [i32; 5] = { let mut __init: [i32; 5] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    let mut diff_rssi: [i32; 5] = { let mut __init: [i32; 5] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    let mut diff_low: i32 = 0 as i32;
    let mut mld_sta_links: [bool; 5] = { let mut __init: [bool; 5] = core::mem::zeroed();
__init[0] = ((0 as i32)) != 0;
__init };
    let mut mld_no_sta: [bool; 5] = { let mut __init: [bool; 5] = core::mem::zeroed();
__init[0] = ((0 as i32)) != 0;
__init };
    let mut prim_link: u8 = 0 as u8;
    let mut id: u8 = 0 as u8;
    let mut prim_link_hi: u8 = 0 as u8;
    let mut num_psocs: u8 = 0 as u8;
    let mut tqm_params: *const mlpeer_data = (core::ptr::null_mut::<core::ffi::c_void>() as *const mlpeer_data);
    let mut channel: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut sec_hi_bw: u32 = 0 as u32;
    let mut hi_bw: u32 = 0 as u32;
    let mut cong: u8 = (((30 as i32)) as u8);
    let mut mld_ml_sta_count: [u16; 5] = { let mut __init: [u16; 5] = core::mem::zeroed();
__init[0] = (0 as u16);
__init };
    let mut mld_ch_width: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut psoc_w_nosta: u8 = 0 as u8;
    let mut ml_sta_count: u16 = (0 as u16);
    let mut total_cap: u32 = 0 as u32;
    let mut cap: u32 = 0 as u32;
    let mut bw: u16 = 0 as u16;
    let mut group_full: [bool; 5] = { let mut __init: [bool; 5] = core::mem::zeroed();
__init[0] = ((0 as i32)) != 0;
__init };
    let mut group_size: [u16; 5] = { let mut __init: [u16; 5] = core::mem::zeroed();
__init[0] = (0 as u16);
__init };
    let mut grp_size: u16 = (0 as u16);
    let mut group_full_count: u16 = (0 as u16);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(rssi_data)).num_psocs) as i32)))) { break '__kf_loop_1; }
            tqm_params = (((((((&raw const (*(rssi_data)).psoc_tqm_parms)) as *const mlpeer_data)).wrapping_offset((i) as isize))) as *const mlpeer_data);
            if ((*(tqm_params)).num_ml_peers) != 0 {
                (*((((&raw mut (avg_rssi))) as *mut i32)).wrapping_offset((i) as isize)) = { let __a: i32 = (*(tqm_params)).total_rssi; let __b: i32 = (((*(tqm_params)).num_ml_peers) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
            }
        }
    }
    num_psocs = (0 as u8);
    psoc_w_nosta = (0 as u8);
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut (mld_ch_width))) as *mut u32)).wrapping_offset((i) as isize)) = (((8 as i32)) as u32);
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_3; }
            if (!(!((*(link_vdevs).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_3;
            }
            id = wlan_vdev_get_psoc_id((*(link_vdevs).wrapping_offset((i) as isize)));
            if ((((id) as i32)) >= ((5 as i32))) {
                continue '__kf_loop_3;
            }
            if (((!(allow_all_links))) && ((((wlan_vdev_skip_pumac((*(link_vdevs).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Skip Radio for Primary MLO umac\0".as_ptr()) as *const u8), ((b"wlan_mld_get_best_primary_umac_w_rssi\0".as_ptr()) as *const u8));
                (*((((&raw mut (mld_sta_links))) as *mut bool)).wrapping_offset((id) as isize)) = ((0 as i32)) != 0;
                continue '__kf_loop_3;
            }
            tqm_params = (((((((&raw const (*(rssi_data)).psoc_tqm_parms)) as *const mlpeer_data)).wrapping_offset((id) as isize))) as *const mlpeer_data);
            (*((((&raw mut (mld_sta_links))) as *mut bool)).wrapping_offset((id) as isize)) = ((1 as i32)) != 0;
            channel = wlan_vdev_mlme_get_bss_chan((*(link_vdevs).wrapping_offset((i) as isize)));
            (*((((&raw mut (mld_ch_width))) as *mut u32)).wrapping_offset((id) as isize)) = (*(channel)).ch_width;
            if (((((((*(tqm_params)).num_ml_peers) as i32)).wrapping_add((((*(tqm_params)).num_non_ml_peers) as i32)))) == ((0 as i32))) {
                (*((((&raw mut (mld_no_sta))) as *mut bool)).wrapping_offset((id) as isize)) = ((1 as i32)) != 0;
                { let __old = psoc_w_nosta; let __nv = (__old).wrapping_add(1); psoc_w_nosta = __nv; __old };
            }
            (*((((&raw mut (mld_ml_sta_count))) as *mut u16)).wrapping_offset((id) as isize)) = (*(tqm_params)).num_ml_peers;
            { let __old = ml_sta_count; let __nv = __old.wrapping_add((((((*(tqm_params)).num_ml_peers) as i32)) as u16)); ml_sta_count = __nv; __nv };
            { let __old = num_psocs; let __nv = (__old).wrapping_add(1); num_psocs = __nv; __old };
            if (!(((*((((&raw mut (avg_rssi))) as *mut i32)).wrapping_offset((id) as isize))) != 0)) {
                (*((((&raw mut (diff_rssi))) as *mut i32)).wrapping_offset((id) as isize)) = ((((id) as i32)).wrapping_mul((20 as i32)));
                continue '__kf_loop_3;
            }
            (*((((&raw mut (diff_rssi))) as *mut i32)).wrapping_offset((id) as isize)) = (if (((((*(ml_peer)).avg_link_rssi) as i32)) >= ((*((((&raw mut (avg_rssi))) as *mut i32)).wrapping_offset((id) as isize)))) { (((((*(ml_peer)).avg_link_rssi) as i32)).wrapping_sub((*((((&raw mut (avg_rssi))) as *mut i32)).wrapping_offset((id) as isize)))) } else { (((*((((&raw mut (avg_rssi))) as *mut i32)).wrapping_offset((id) as isize))).wrapping_sub((((*(ml_peer)).avg_link_rssi) as i32))) });
        }
    }
    prim_link = (((255 as i32)) as u8);
    if ((((psoc_w_nosta) as i32)) == ((1 as i32))) {
        {
            i = (0 as u8);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_4; }
                if (*((((&raw mut (mld_no_sta))) as *mut bool)).wrapping_offset((i) as isize)) {
                    prim_link = i;
                    break '__kf_loop_4;
                }
            }
        }
    } else {
        if ((((psoc_w_nosta) as i32)) > ((1 as i32))) {
            hi_bw = (((8 as i32)) as u32);
            sec_hi_bw = (((8 as i32)) as u32);
            {
                i = (0 as u8);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_5; }
                    if (!((*((((&raw mut (mld_no_sta))) as *mut bool)).wrapping_offset((i) as isize)))) {
                        continue '__kf_loop_5;
                    }
                    if ((hi_bw) == ((((8 as i32)) as u32))) {
                        prim_link_hi = i;
                        hi_bw = (*((((&raw mut (mld_ch_width))) as *mut u32)).wrapping_offset((i) as isize));
                        continue '__kf_loop_5;
                    }
                    if (((*((((&raw mut (mld_ch_width))) as *mut u32)).wrapping_offset((i) as isize))) == ((((7 as i32)) as u32))) {
                        prim_link = prim_link_hi;
                        sec_hi_bw = hi_bw;
                        hi_bw = (*((((&raw mut (mld_ch_width))) as *mut u32)).wrapping_offset((i) as isize));
                        prim_link_hi = i;
                    }
                    if (((*((((&raw mut (mld_ch_width))) as *mut u32)).wrapping_offset((i) as isize))) <= ((((3 as i32)) as u32))) {
                        if ((hi_bw) < ((*((((&raw mut (mld_ch_width))) as *mut u32)).wrapping_offset((i) as isize)))) {
                            prim_link = prim_link_hi;
                            sec_hi_bw = hi_bw;
                            hi_bw = (*((((&raw mut (mld_ch_width))) as *mut u32)).wrapping_offset((i) as isize));
                            prim_link_hi = i;
                        } else {
                            if ((((sec_hi_bw) == ((((8 as i32)) as u32)))) || (((sec_hi_bw) < ((*((((&raw mut (mld_ch_width))) as *mut u32)).wrapping_offset((i) as isize)))))) {
                                sec_hi_bw = (*((((&raw mut (mld_ch_width))) as *mut u32)).wrapping_offset((i) as isize));
                                prim_link = i;
                            }
                        }
                    }
                }
            }
        } else {
            total_cap = (0 as u32);
            {
                i = (0 as u8);
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_6; }
                    bw = wlan_reg_get_bw_value((*((((&raw mut (mld_ch_width))) as *mut u32)).wrapping_offset((i) as isize)));
                    { let __old = total_cap; let __nv = __old.wrapping_add(((((((bw) as i32)).wrapping_mul((((100 as i32)).wrapping_sub(((cong) as i32)))))) as u32)); total_cap = __nv; __nv };
                }
            }
            group_full_count = (0 as u16);
            {
                i = (0 as u8);
                let mut __kf_first_7: bool = true;
                '__kf_loop_7: loop {
                    if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_7; }
                    if (!((*((((&raw mut (mld_sta_links))) as *mut bool)).wrapping_offset((i) as isize)))) {
                        continue '__kf_loop_7;
                    }
                    bw = wlan_reg_get_bw_value((*((((&raw mut (mld_ch_width))) as *mut u32)).wrapping_offset((i) as isize)));
                    cap = ((((((bw) as i32)).wrapping_mul((((100 as i32)).wrapping_sub(((cong) as i32)))))) as u32);
                    { let __old = ml_sta_count; let __nv = (__old).wrapping_add(1); ml_sta_count = __nv; __old };
                    grp_size = ((((((ml_sta_count) as u32)).wrapping_mul({ let __a: u32 = ((cap).wrapping_mul((((100 as i32)) as u32))); let __b: u32 = total_cap; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u16);
                    (*((((&raw mut (group_size))) as *mut u16)).wrapping_offset((i) as isize)) = (({ let __a: i32 = ((grp_size) as i32); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
                    if ({ let __a: i32 = ((grp_size) as i32); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
                        { let __lp = ((((((&raw mut (group_size))) as *mut u16)).wrapping_offset((i) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                    if (((((*((((&raw mut (group_size))) as *mut u16)).wrapping_offset((i) as isize))) as i32)) == ((0 as i32))) {
                        (*((((&raw mut (group_size))) as *mut u16)).wrapping_offset((i) as isize)) = (((1 as i32)) as u16);
                    }
                    if (((((*((((&raw mut (group_size))) as *mut u16)).wrapping_offset((i) as isize))) as i32)) <= ((((*((((&raw mut (mld_ml_sta_count))) as *mut u16)).wrapping_offset((i) as isize))) as i32))) {
                        (*((((&raw mut (group_full))) as *mut bool)).wrapping_offset((i) as isize)) = ((1 as i32)) != 0;
                        { let __old = group_full_count; let __nv = (__old).wrapping_add(1); group_full_count = __nv; __old };
                    }
                }
            }
            if ((((((num_psocs) as i32)).wrapping_sub(((group_full_count) as i32)))) == ((1 as i32))) {
                {
                    i = (0 as u8);
                    let mut __kf_first_8: bool = true;
                    '__kf_loop_8: loop {
                        if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_8; }
                        if (!((*((((&raw mut (mld_sta_links))) as *mut bool)).wrapping_offset((i) as isize)))) {
                            continue '__kf_loop_8;
                        }
                        if (*((((&raw mut (group_full))) as *mut bool)).wrapping_offset((i) as isize)) {
                            continue '__kf_loop_8;
                        }
                        prim_link = i;
                        break '__kf_loop_8;
                    }
                }
            } else {
                diff_low = (0 as i32);
                {
                    i = (0 as u8);
                    let mut __kf_first_9: bool = true;
                    '__kf_loop_9: loop {
                        if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((5 as i32)))) { break '__kf_loop_9; }
                        if (!((*((((&raw mut (mld_sta_links))) as *mut bool)).wrapping_offset((i) as isize)))) {
                            continue '__kf_loop_9;
                        }
                        if ((diff_low) == ((0 as i32))) {
                            diff_low = (*((((&raw mut (diff_rssi))) as *mut i32)).wrapping_offset((i) as isize));
                            prim_link = i;
                        } else {
                            if ((diff_low) > ((*((((&raw mut (diff_rssi))) as *mut i32)).wrapping_offset((i) as isize)))) {
                                diff_low = (*((((&raw mut (diff_rssi))) as *mut i32)).wrapping_offset((i) as isize));
                                prim_link = i;
                            }
                        }
                    }
                }
            }
        }
    }
    if ((((prim_link) as i32)) != ((255 as i32))) {
        return prim_link;
    }
    {
        i = (0 as u8);
        let mut __kf_first_10: bool = true;
        '__kf_loop_10: loop {
            if __kf_first_10 { __kf_first_10 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_10; }
            if (!(!((*(link_vdevs).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_10;
            }
            if (((!(allow_all_links))) && ((((wlan_vdev_skip_pumac((*(link_vdevs).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"Skip Radio for Primary MLO umac\0".as_ptr()) as *const u8));
                continue '__kf_loop_10;
            }
            id = wlan_vdev_get_psoc_id((*(link_vdevs).wrapping_offset((i) as isize)));
            if ((((id) as i32)) >= ((5 as i32))) {
                continue '__kf_loop_10;
            }
            return wlan_vdev_get_psoc_id((*(link_vdevs).wrapping_offset((i) as isize)));
        }
    }
    return (((255 as i32)) as u8);
}

// source line 365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_peer_assign_primary_umac(mut ml_peer: *mut wlan_mlo_peer_context, mut peer_entry: *mut wlan_mlo_link_peer_entry) {
    let mut peer_ent_iter: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut i: u8 = 0 as u8;
    let mut primary_umac_set: u8 = (0 as u8);
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (((((*(ml_peer)).primary_umac_psoc_id) as i32)) == ((255 as i32))) {
        if wlan_peer_mlme_is_assoc_peer((*(peer_entry)).link_peer) {
            (*(peer_entry)).is_primary = ((1 as i32)) != 0;
            (*(ml_peer)).primary_umac_psoc_id = wlan_peer_get_psoc_id((*(peer_entry)).link_peer);
        } else {
            (*(peer_entry)).is_primary = ((0 as i32)) != 0;
        }
    } else {
        if (((((((wlan_peer_mlme_is_assoc_peer((*(peer_entry)).link_peer)) as i32)) != 0) && ((((((*(ml_peer)).max_links) as i32)) > ((1 as i32)))))) && (((((*(mlo_ctx)).force_non_assoc_prim_umac) as i32)) != 0)) {
            (*(peer_entry)).is_primary = ((0 as i32)) != 0;
            return;
        }
        if ((((wlan_peer_get_psoc_id((*(peer_entry)).link_peer)) as i32)) != ((((*(ml_peer)).primary_umac_psoc_id) as i32))) {
            (*(peer_entry)).is_primary = ((0 as i32)) != 0;
            return;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                peer_ent_iter = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
                if (!(!((*(peer_ent_iter)).link_peer).is_null())) {
                    continue '__kf_loop_1;
                }
                if ((peer_ent_iter) == (peer_entry)) {
                    continue '__kf_loop_1;
                }
                if ((((wlan_peer_get_psoc_id((*(peer_ent_iter)).link_peer)) as i32)) != ((((*(ml_peer)).primary_umac_psoc_id) as i32))) {
                    continue '__kf_loop_1;
                }
                if (*(peer_ent_iter)).is_primary {
                    primary_umac_set = (((1 as i32)) as u8);
                }
            }
        }
        if (primary_umac_set) != 0 {
            (*(peer_entry)).is_primary = ((0 as i32)) != 0;
        } else {
            (*(peer_entry)).is_primary = ((1 as i32)) != 0;
        }
    }
}

// source line 464
unsafe extern "C" fn wlan_vdev_derive_link_rssi(mut vdev: *mut wlan_objmgr_vdev, mut assoc_vdev: *mut wlan_objmgr_vdev, mut rssi: i8) -> i8 {
    let mut channel: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut assoc_channel: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut ch_freq: u16 = 0 as u16;
    let mut assoc_freq: u16 = 0 as u16;
    let mut tx_pow: u8 = 0 as u8;
    let mut assoc_tx_pow: u8 = 0 as u8;
    let mut diff_txpow: i8 = 0 as i8;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut assoc_pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut log10_freq: u8 = 0 as u8;
    let mut derived_rssi: u8 = 0 as u8;
    let mut ten_derived_rssi: i16 = 0 as i16;
    let mut ten_diff_pl: i8 = (0 as i8);
    pdev = wlan_vdev_get_pdev(vdev);
    assoc_pdev = wlan_vdev_get_pdev(assoc_vdev);
    channel = wlan_vdev_get_active_channel(vdev);
    if !(channel).is_null() {
        ch_freq = (*(channel)).ch_freq;
    } else {
        ch_freq = (((1 as i32)) as u16);
    }
    assoc_channel = wlan_vdev_get_active_channel(assoc_vdev);
    if !(assoc_channel).is_null() {
        assoc_freq = (*(assoc_channel)).ch_freq;
    } else {
        assoc_freq = (((1 as i32)) as u16);
    }
    log10_freq = (({ let __a: i32 = ((((ch_freq) as i32)).wrapping_mul((10 as i32))); let __b: i32 = ((assoc_freq) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    if ((((((log10_freq) as i32)) >= ((20 as i32)))) && (((((log10_freq) as i32)) < ((30 as i32))))) {
        ten_diff_pl = (((4 as i32)) as i8);
    } else {
        if ((((((log10_freq) as i32)) >= ((11 as i32)))) && (((((log10_freq) as i32)) < ((20 as i32))))) {
            ten_diff_pl = (((1 as i32)) as i8);
        } else {
            if ((((((log10_freq) as i32)) >= ((8 as i32)))) && (((((log10_freq) as i32)) < ((11 as i32))))) {
                ten_diff_pl = (0 as i8);
            } else {
                if ((((((log10_freq) as i32)) >= ((4 as i32)))) && (((((log10_freq) as i32)) < ((8 as i32))))) {
                    ten_diff_pl = ((((1 as i32)).wrapping_neg()) as i8);
                } else {
                    if ((((((log10_freq) as i32)) >= ((1 as i32)))) && (((((log10_freq) as i32)) < ((4 as i32))))) {
                        ten_diff_pl = ((((4 as i32)).wrapping_neg()) as i8);
                    }
                }
            }
        }
    }
    assoc_tx_pow = wlan_reg_get_channel_reg_power_for_freq(assoc_pdev, ((assoc_freq) as u32));
    tx_pow = wlan_reg_get_channel_reg_power_for_freq(pdev, ((ch_freq) as u32));
    diff_txpow = ((((((tx_pow) as i32)).wrapping_sub(((assoc_tx_pow) as i32)))) as i8);
    ten_derived_rssi = ((((((((((diff_txpow) as i32)).wrapping_mul((10 as i32)))).wrapping_sub(((ten_diff_pl) as i32)))).wrapping_add(((((rssi) as i32)).wrapping_mul((10 as i32)))))) as i16);
    derived_rssi = (({ let __a: i32 = ((ten_derived_rssi) as i32); let __b: i32 = (10 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    return ((derived_rssi) as i8);
}

// source line 522
unsafe extern "C" fn mlo_peer_calculate_avg_rssi(mut ml_dev: *mut wlan_mlo_dev_context, mut ml_peer: *mut wlan_mlo_peer_context, mut rssi: i8, mut assoc_vdev: *mut wlan_objmgr_vdev) {
    let mut total_rssi: i32 = (0 as i32);
    let mut num_psocs: u8 = (0 as u8);
    let mut i: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            vdev = (*((((&raw mut (*(ml_dev)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            if (!(!(vdev).is_null())) {
                continue '__kf_loop_1;
            }
            { let __old = num_psocs; let __nv = (__old).wrapping_add(1); num_psocs = __nv; __old };
            if ((vdev) == (assoc_vdev)) {
                { let __old = total_rssi; let __nv = __old.wrapping_add(((rssi) as i32)); total_rssi = __nv; __nv };
            } else {
                { let __old = total_rssi; let __nv = __old.wrapping_add(((wlan_vdev_derive_link_rssi(vdev, assoc_vdev, rssi)) as i32)); total_rssi = __nv; __nv };
            }
        }
    }
    if (!((num_psocs) != 0)) {
        return;
    }
    (*(ml_peer)).avg_link_rssi = (({ let __a: i32 = total_rssi; let __b: i32 = ((num_psocs) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as i8);
}

// source line 840
unsafe extern "C" fn mlo_set_3_link_primary_umac(mut ml_peer: *mut wlan_mlo_peer_context, mut link_vdevs: *mut *mut wlan_objmgr_vdev) -> u32 {
    return (((16 as i32)) as u32);
}

// source line 848
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_peer_allocate_primary_umac(mut ml_dev: *mut wlan_mlo_dev_context, mut ml_peer: *mut wlan_mlo_peer_context, mut link_vdevs: *mut *mut wlan_objmgr_vdev) -> u32 {
    let mut peer_entry: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut assoc_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut rssi: i32 = 0 as i32;
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    let mut first_link_id: u8 = (0 as u8);
    let mut primary_umac_set: bool = ((0 as i32)) != 0;
    let mut i: u8 = 0 as u8;
    let mut psoc_id: u8 = 0 as u8;
    let mut rssi_data: mlo_all_link_rssi = core::mem::zeroed::<mlo_all_link_rssi>();
    peer_entry = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_mlo_link_peer_entry);
    assoc_peer = (*(peer_entry)).link_peer;
    if (!(!(assoc_peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    if ((((((*(mlo_ctx)).force_non_assoc_prim_umac) as i32)) != 0) && ((((((*(ml_peer)).max_links) as i32)) >= ((1 as i32))))) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                if (!(!((*(link_vdevs).wrapping_offset((i) as isize))).is_null())) {
                    continue '__kf_loop_1;
                }
                if ((wlan_peer_get_vdev(assoc_peer)) == ((*(link_vdevs).wrapping_offset((i) as isize)))) {
                    continue '__kf_loop_1;
                }
                psoc_id = wlan_vdev_get_psoc_id((*(link_vdevs).wrapping_offset((i) as isize)));
                (*(ml_peer)).primary_umac_psoc_id = psoc_id;
                break '__kf_loop_1;
            }
        }
        mlo_peer_assign_primary_umac(ml_peer, peer_entry);
        qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM primary umac soc %d \0".as_ptr()) as *const u8), ((b"mlo_peer_allocate_primary_umac\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8), (((*(ml_peer)).primary_umac_psoc_id) as i32));
        return (0 as u32);
    }
    if (((((((*(ml_peer)).max_links) as i32)) == ((1 as i32)))) || ((((mlo_vdevs_check_single_soc(link_vdevs, (*(ml_peer)).max_links)) as i32)) != 0)) {
        mlo_peer_assign_primary_umac(ml_peer, peer_entry);
        qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: MLD ID %d Assoc peer %pM primary umac soc %d \0".as_ptr()) as *const u8), ((b"mlo_peer_allocate_primary_umac\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8), (((*(ml_peer)).primary_umac_psoc_id) as i32));
        return (0 as u32);
    }
    if ((mlo_set_3_link_primary_umac(ml_peer, link_vdevs)) == ((0 as u32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM center primary umac soc %d \0".as_ptr()) as *const u8), ((b"mlo_peer_allocate_primary_umac\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8), (((*(ml_peer)).primary_umac_psoc_id) as i32));
        return (0 as u32);
    }
    if (*(mlo_ctx)).mlo_is_force_primary_umac {
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                if (!(!((*(link_vdevs).wrapping_offset((i) as isize))).is_null())) {
                    continue '__kf_loop_2;
                }
                psoc_id = wlan_vdev_get_psoc_id((*(link_vdevs).wrapping_offset((i) as isize)));
                if (!((first_link_id) != 0)) {
                    first_link_id = psoc_id;
                }
                if ((((psoc_id) as i32)) == ((((*(mlo_ctx)).mlo_forced_primary_umac_id) as i32))) {
                    (*(ml_peer)).primary_umac_psoc_id = psoc_id;
                    primary_umac_set = ((1 as i32)) != 0;
                    break '__kf_loop_2;
                }
            }
        }
        if (!(primary_umac_set)) {
            (*(ml_peer)).primary_umac_psoc_id = first_link_id;
        }
        mlo_peer_assign_primary_umac(ml_peer, peer_entry);
        qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM primary umac soc %d \0".as_ptr()) as *const u8), ((b"mlo_peer_allocate_primary_umac\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8), (((*(ml_peer)).primary_umac_psoc_id) as i32));
        return (0 as u32);
    }
    rssi = ((wlan_peer_get_rssi(assoc_peer)) as i32);
    mlo_peer_calculate_avg_rssi(ml_dev, ml_peer, ((rssi) as i8), wlan_peer_get_vdev(assoc_peer));
    mld_get_link_rssi((((&raw mut (rssi_data))) as *mut mlo_all_link_rssi));
    (*(ml_peer)).primary_umac_psoc_id = wlan_mld_get_best_primary_umac_w_rssi(ml_peer, link_vdevs, ((0 as i32)) != 0, (((((&raw mut (rssi_data))) as *mut mlo_all_link_rssi)) as *const mlo_all_link_rssi));
    mlo_peer_assign_primary_umac(ml_peer, peer_entry);
    qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: MLD ID %d ML Peer %pM avg RSSI %d primary umac soc %d \0".as_ptr()) as *const u8), ((b"mlo_peer_allocate_primary_umac\0".as_ptr()) as *const u8), (((*(ml_dev)).mld_id) as i32), (((&raw mut ((*(ml_peer)).peer_mld_addr).bytes)) as *mut u8), (((*(ml_peer)).avg_link_rssi) as i32), (((*(ml_peer)).primary_umac_psoc_id) as i32));
    return (0 as u32);
}

// source line 965
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_peer_free_primary_umac(mut ml_dev: *mut wlan_mlo_dev_context, mut ml_peer: *mut wlan_mlo_peer_context) -> u32 {
    return (0 as u32);
}

