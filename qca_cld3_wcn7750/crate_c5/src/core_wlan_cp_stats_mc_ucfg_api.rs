// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cp_stats_mc_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/src/wlan_cp_stats_mc_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 57
unsafe extern "C" fn ucfg_twt_get_peer_session_param_by_dlg_id(mut mc_stats: *mut peer_mc_cp_stats, mut input_dialog_id: u32, mut dest_param: *mut wmi_host_twt_session_stats_info, mut num_twt_session: *mut i32) -> u32 {
    let mut src_param: *mut wmi_host_twt_session_stats_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_host_twt_session_stats_info);
    let mut event_type: u32 = 0 as u32;
    let mut i: i32 = (0 as i32);
    let mut qdf_status: u32 = (((4 as i32)) as u32);
    if (((!(!(mc_stats).is_null()))) || ((!(!(dest_param).is_null())))) {
        return qdf_status;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            event_type = ((*((((&raw mut (*(mc_stats)).twt_param)) as *mut wmi_host_twt_session_stats_info)).wrapping_offset((i) as isize))).event_type;
            src_param = (((((((&raw mut (*(mc_stats)).twt_param)) as *mut wmi_host_twt_session_stats_info)).wrapping_offset((i) as isize))) as *mut wmi_host_twt_session_stats_info);
            if (((!((event_type) != 0))) || ((((((*(src_param)).dialog_id) != (input_dialog_id))) && (((input_dialog_id) != ((((255 as i32)) as u32))))))) {
                continue '__kf_loop_1;
            }
            if ((((event_type) == ((((1 as i32)) as u32)))) || (((event_type) == ((((3 as i32)) as u32))))) {
                qdf_mem_copy(((((((dest_param).wrapping_offset(((*(num_twt_session))) as isize))) as *mut wmi_host_twt_session_stats_info)) as *mut core::ffi::c_void), ((src_param) as *const core::ffi::c_void), (((52u64)) as u32));
                qdf_status = (0 as u32);
                { let __lp = (num_twt_session) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((1 as i32)); *__lp = __nv; __nv };
                if (((*(num_twt_session))) >= ((1 as i32))) {
                    break '__kf_loop_1;
                }
            }
        }
    }
    return qdf_status;
}

// source line 104
unsafe extern "C" fn ucfg_twt_get_single_peer_session_params(mut psoc_obj: *mut wlan_objmgr_psoc, mut mac_addr: *mut u8, mut dialog_id: u32, mut params: *mut wmi_host_twt_session_stats_info) -> i32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_cp_stats_priv: *mut peer_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
    let mut peer_mc_stats: *mut peer_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mc_cp_stats);
    let mut qdf_status: u32 = (((4 as i32)) as u32);
    let mut num_twt_session: i32 = (0 as i32);
    if (((!(!(psoc_obj).is_null()))) || ((!(!(params).is_null())))) {
        return num_twt_session;
    }
    peer = wlan_objmgr_get_peer_by_mac(psoc_obj, mac_addr, (((38 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return num_twt_session;
    }
    peer_cp_stats_priv = wlan_cp_stats_get_peer_stats_obj(peer);
    if (!(!(peer_cp_stats_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
        return num_twt_session;
    }
    wlan_cp_stats_peer_obj_lock(peer_cp_stats_priv);
    peer_mc_stats = (*(peer_cp_stats_priv)).peer_stats;
    qdf_status = ucfg_twt_get_peer_session_param_by_dlg_id(peer_mc_stats, dialog_id, params, (((&raw mut (num_twt_session))) as *mut i32));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No TWT session for %pM dialog_id %d\0".as_ptr()) as *const u8), ((b"ucfg_twt_get_single_peer_session_params\0".as_ptr()) as *const u8), mac_addr, dialog_id);
    }
    wlan_cp_stats_peer_obj_unlock(peer_cp_stats_priv);
    wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
    return num_twt_session;
}

// source line 159
unsafe extern "C" fn ucfg_twt_get_peer_session_param(mut mc_cp_stats: *mut peer_mc_cp_stats, mut params: *mut wmi_host_twt_session_stats_info, mut num_twt_session: *mut i32) -> u32 {
    let mut twt_params: *mut wmi_host_twt_session_stats_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_host_twt_session_stats_info);
    let mut qdf_status: u32 = (((4 as i32)) as u32);
    let mut event_type: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (((!(!(mc_cp_stats).is_null()))) || ((!(!(params).is_null())))) {
        return qdf_status;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            twt_params = (((((((&raw mut (*(mc_cp_stats)).twt_param)) as *mut wmi_host_twt_session_stats_info)).wrapping_offset((i) as isize))) as *mut wmi_host_twt_session_stats_info);
            event_type = ((*((((&raw mut (*(mc_cp_stats)).twt_param)) as *mut wmi_host_twt_session_stats_info)).wrapping_offset((i) as isize))).event_type;
            if ((((event_type) == ((((1 as i32)) as u32)))) || (((event_type) == ((((3 as i32)) as u32))))) {
                qdf_mem_copy(((((((params).wrapping_offset(((*(num_twt_session))) as isize))) as *mut wmi_host_twt_session_stats_info)) as *mut core::ffi::c_void), ((twt_params) as *const core::ffi::c_void), (((52u64)) as u32));
                qdf_status = (0 as u32);
                { let __lp = (num_twt_session) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((1 as i32)); *__lp = __nv; __nv };
            }
        }
    }
    return qdf_status;
}

// source line 197
unsafe extern "C" fn ucfg_twt_get_all_peer_session_params(mut psoc_obj: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut params: *mut wmi_host_twt_session_stats_info) -> i32 {
    let mut peer_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut cp_stats_peer_obj: *mut peer_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
    let mut peer_cp_stat_prv: *mut peer_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
    let mut mc_cp_stats: *mut peer_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mc_cp_stats);
    let mut num_twt_session: i32 = 0 as i32;
    let mut opmode: u32 = 0 as u32;
    let mut sap_max_peer: i32 = 0 as i32;
    '__lbl_done: {
        num_twt_session = (0 as i32);
        sap_max_peer = (0 as i32);
        if (!(!(psoc_obj).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"ucfg_twt_get_all_peer_session_params\0".as_ptr()) as *const u8));
            return num_twt_session;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc_obj, vdev_id, (((38 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL, vdev_id: %d\0".as_ptr()) as *const u8), ((b"ucfg_twt_get_all_peer_session_params\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return num_twt_session;
        }
        wlan_mlme_get_sap_max_peers(psoc_obj, (((&raw mut (sap_max_peer))) as *mut i32));
        opmode = wlan_vdev_mlme_get_opmode(vdev);
        peer_list = (((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s);
        if (!(!(peer_list).is_null())) {
            wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer list for vdev obj is NULL\0".as_ptr()) as *const u8), ((b"ucfg_twt_get_all_peer_session_params\0".as_ptr()) as *const u8));
            return num_twt_session;
        }
        peer = wlan_vdev_peer_list_peek_active_head(vdev, peer_list, (((38 as i32)) as u32));
        '__kf_loop_1: while !(peer).is_null() {
            cp_stats_peer_obj = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((27 as i32)) as u32))) as *mut peer_cp_stats);
            mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mc_cp_stats);
            if !(cp_stats_peer_obj).is_null() {
                mc_cp_stats = (*(cp_stats_peer_obj)).peer_stats;
            }
            peer_cp_stat_prv = wlan_cp_stats_get_peer_stats_obj(peer);
            if ((!(peer_cp_stat_prv).is_null()) && (!(mc_cp_stats).is_null())) {
                wlan_cp_stats_peer_obj_lock(peer_cp_stat_prv);
                ucfg_twt_get_peer_session_param(mc_cp_stats, params, (((&raw mut (num_twt_session))) as *mut i32));
                wlan_cp_stats_peer_obj_unlock(peer_cp_stat_prv);
            }
            if ((((opmode) == ((0 as u32)))) && (((num_twt_session) >= ((1 as i32))))) {
                wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
                break '__lbl_done;
            }
            if ((((opmode) == ((((1 as i32)) as u32)))) && (((num_twt_session) >= (sap_max_peer)))) {
                wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
                break '__lbl_done;
            }
            peer_next = wlan_peer_get_next_active_peer_of_vdev(vdev, peer_list, peer, (((38 as i32)) as u32));
            wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
            peer = peer_next;
        }
    } // label: done
    if (!((num_twt_session) != 0)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to find a peer with twt session established\0".as_ptr()) as *const u8), ((b"ucfg_twt_get_all_peer_session_params\0".as_ptr()) as *const u8));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
    return num_twt_session;
    0 as i32
}

// source line 284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_twt_get_peer_session_params(mut psoc_obj: *mut wlan_objmgr_psoc, mut params: *mut wmi_host_twt_session_stats_info) -> i32 {
    let mut mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dialog_id: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut num_twt_session: i32 = (0 as i32);
    if (((!(!(psoc_obj).is_null()))) || ((!(!(params).is_null())))) {
        return num_twt_session;
    }
    mac_addr = (((&raw mut ((*(params).wrapping_offset(((0 as i32)) as isize))).peer_mac)) as *mut u8);
    dialog_id = ((*(params).wrapping_offset(((0 as i32)) as isize))).dialog_id;
    vdev_id = ((((*(params).wrapping_offset(((0 as i32)) as isize))).vdev_id) as u8);
    if (!((((((((((((((((*(mac_addr).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*(mac_addr).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(mac_addr).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(mac_addr).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(mac_addr).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(mac_addr).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32))))))) {
        num_twt_session = ucfg_twt_get_single_peer_session_params(psoc_obj, mac_addr, dialog_id, params);
    } else {
        num_twt_session = ucfg_twt_get_all_peer_session_params(psoc_obj, vdev_id, params);
    }
    return num_twt_session;
}

// source line 323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_psoc_cs_init(mut psoc_cs: *mut psoc_cp_stats) -> u32 {
    (*(psoc_cs)).obj_stats = ((__qdf_mem_malloc((472u64), ((b"wlan_cp_stats_psoc_cs_init\0".as_ptr()) as *const u8), (((325 as i32)) as u32))) as *mut psoc_mc_cp_stats);
    if (!(!((*(psoc_cs)).obj_stats).is_null())) {
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_psoc_cs_deinit(mut psoc_cs: *mut psoc_cp_stats) -> u32 {
    __qdf_mem_free((((*(psoc_cs)).obj_stats) as *mut core::ffi::c_void));
    (*(psoc_cs)).obj_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mc_cp_stats);
    return (0 as u32);
}

// source line 339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_vdev_cs_init(mut vdev_cs: *mut vdev_cp_stats) -> u32 {
    (*(vdev_cs)).vdev_stats = ((__qdf_mem_malloc((312u64), ((b"wlan_cp_stats_vdev_cs_init\0".as_ptr()) as *const u8), (((341 as i32)) as u32))) as *mut vdev_mc_cp_stats);
    if (!(!((*(vdev_cs)).vdev_stats).is_null())) {
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_vdev_cs_deinit(mut vdev_cs: *mut vdev_cp_stats) -> u32 {
    __qdf_mem_free((((*(vdev_cs)).vdev_stats) as *mut core::ffi::c_void));
    (*(vdev_cs)).vdev_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mc_cp_stats);
    return (0 as u32);
}

// source line 355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_pdev_cs_init(mut pdev_cs: *mut pdev_cp_stats) -> u32 {
    (*(pdev_cs)).pdev_stats = ((__qdf_mem_malloc((25344 as u64), ((b"wlan_cp_stats_pdev_cs_init\0".as_ptr()) as *const u8), (((358 as i32)) as u32))) as *mut pdev_mc_cp_stats);
    if (!(!((*(pdev_cs)).pdev_stats).is_null())) {
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_pdev_cs_deinit(mut pdev_cs: *mut pdev_cp_stats) -> u32 {
    __qdf_mem_free((((*(pdev_cs)).pdev_stats) as *mut core::ffi::c_void));
    (*(pdev_cs)).pdev_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mc_cp_stats);
    return (0 as u32);
}

// source line 372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_peer_cs_init(mut peer_cs: *mut peer_cp_stats) -> u32 {
    let mut peer_mc_stats: *mut peer_mc_cp_stats = ((__qdf_mem_malloc((88u64), ((b"wlan_cp_stats_peer_cs_init\0".as_ptr()) as *const u8), (((376 as i32)) as u32))) as *mut peer_mc_cp_stats);
    if (!(!(peer_mc_stats).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(peer_mc_stats)).adv_stats = ((__qdf_mem_malloc((24u64), ((b"wlan_cp_stats_peer_cs_init\0".as_ptr()) as *const u8), (((381 as i32)) as u32))) as *mut peer_adv_mc_cp_stats);
    if (!(!((*(peer_mc_stats)).adv_stats).is_null())) {
        __qdf_mem_free(((peer_mc_stats) as *mut core::ffi::c_void));
        peer_mc_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mc_cp_stats);
        return (((2 as i32)) as u32);
    }
    (*(peer_mc_stats)).extd_stats = ((__qdf_mem_malloc((32u64), ((b"wlan_cp_stats_peer_cs_init\0".as_ptr()) as *const u8), (((390 as i32)) as u32))) as *mut peer_extd_stats);
    if (!(!((*(peer_mc_stats)).extd_stats).is_null())) {
        __qdf_mem_free((((*(peer_mc_stats)).adv_stats) as *mut core::ffi::c_void));
        (*(peer_mc_stats)).adv_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_adv_mc_cp_stats);
        __qdf_mem_free(((peer_mc_stats) as *mut core::ffi::c_void));
        peer_mc_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mc_cp_stats);
        return (((2 as i32)) as u32);
    }
    (*(peer_cs)).peer_stats = peer_mc_stats;
    return (0 as u32);
}

// source line 404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_peer_cs_deinit(mut peer_cs: *mut peer_cp_stats) -> u32 {
    let mut peer_mc_stats: *mut peer_mc_cp_stats = (*(peer_cs)).peer_stats;
    __qdf_mem_free((((*(peer_mc_stats)).adv_stats) as *mut core::ffi::c_void));
    (*(peer_mc_stats)).adv_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_adv_mc_cp_stats);
    __qdf_mem_free((((*(peer_mc_stats)).extd_stats) as *mut core::ffi::c_void));
    (*(peer_mc_stats)).extd_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_extd_stats);
    __qdf_mem_free((((*(peer_cs)).peer_stats) as *mut core::ffi::c_void));
    (*(peer_cs)).peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mc_cp_stats);
    return (0 as u32);
}

// source line 418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_inc_wake_lock_stats_by_protocol(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut protocol: u32) -> u32 {
    let mut stats: *mut wake_lock_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wake_lock_stats);
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_cp_stats);
    let mut psoc_mc_stats: *mut psoc_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mc_cp_stats);
    psoc_cp_stats_priv = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_inc_wake_lock_stats_by_protocol\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cp_stats_priv);
    psoc_mc_stats = (*(psoc_cp_stats_priv)).obj_stats;
    if (!(!(psoc_mc_stats).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc mc stats is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_inc_wake_lock_stats_by_protocol\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    stats = (((&raw mut (*(psoc_mc_stats)).wow_stats)) as *mut wake_lock_stats);
    match ((protocol) as i128) {
        15 | 16 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).icmpv4_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        17 | 18 | 19 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).icmpv6_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).icmpv6_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut (*(stats)).ipv6_mcast_ra_stats)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).icmpv6_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut (*(stats)).ipv6_mcast_ns_stats)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).icmpv6_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut (*(stats)).ipv6_mcast_na_stats)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
    return (0 as u32);
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_inc_wake_lock_stats_by_dst_addr(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut dest_mac: *mut u8) -> u32 {
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_cp_stats);
    let mut psoc_mc_stats: *mut psoc_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mc_cp_stats);
    let mut stats: *mut wake_lock_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wake_lock_stats);
    psoc_cp_stats_priv = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_inc_wake_lock_stats_by_dst_addr\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cp_stats_priv);
    psoc_mc_stats = (*(psoc_cp_stats_priv)).obj_stats;
    if (!(!(psoc_mc_stats).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc mc stats is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_inc_wake_lock_stats_by_dst_addr\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    stats = (((&raw mut (*(psoc_mc_stats)).wow_stats)) as *mut wake_lock_stats);
    match (((((*(dest_mac))) as i32)) as i128) {
        255 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).bcast_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).ipv4_mcast_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        51 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).ipv6_mcast_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(stats)).ucast_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
    }
    wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
    return (0 as u32);
}

// source line 514
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_inc_wake_lock_stats(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut reason: u32) -> u32 {
    let mut stats: *mut wake_lock_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wake_lock_stats);
    let mut status: u32 = (0 as u32);
    let mut psoc_mc_stats: *mut psoc_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mc_cp_stats);
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_inc_wake_lock_stats\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cp_stats_priv);
    psoc_mc_stats = (*(psoc_cp_stats_priv)).obj_stats;
    if (!(!(psoc_mc_stats).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc mc stats is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_inc_wake_lock_stats\0".as_ptr()) as *const u8));
        wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
        return (((29 as i32)) as u32);
    }
    stats = (((&raw mut (*(psoc_mc_stats)).wow_stats)) as *mut wake_lock_stats);
    status = tgt_mc_cp_stats_inc_wake_lock_stats(psoc, reason, stats, (((&raw mut (*(psoc_mc_stats)).wow_unspecified_wake_up_count)) as *mut u32));
    wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
    return status;
}

// source line 556
unsafe extern "C" fn vdev_iterator(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev_stats: *mut wake_lock_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wake_lock_stats);
    let mut stats: *mut wake_lock_stats = ((arg) as *mut wake_lock_stats);
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_cp_stats);
    let mut psoc_mc_stats: *mut psoc_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mc_cp_stats);
    psoc_cp_stats_priv = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"vdev_iterator\0".as_ptr()) as *const u8));
        return;
    }
    psoc_mc_stats = (*(psoc_cp_stats_priv)).obj_stats;
    if (!(!(psoc_mc_stats).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc mc stats is null\0".as_ptr()) as *const u8), ((b"vdev_iterator\0".as_ptr()) as *const u8));
        return;
    }
    vdev_stats = (((&raw mut (*(psoc_mc_stats)).wow_stats)) as *mut wake_lock_stats);
    { let __lp = ((&raw mut (*(stats)).ucast_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).ucast_wake_up_count); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).bcast_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).bcast_wake_up_count); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).ipv4_mcast_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).ipv4_mcast_wake_up_count); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).ipv6_mcast_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).ipv6_mcast_wake_up_count); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).ipv6_mcast_ra_stats)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).ipv6_mcast_ra_stats); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).ipv6_mcast_ns_stats)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).ipv6_mcast_ns_stats); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).ipv6_mcast_na_stats)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).ipv6_mcast_na_stats); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).icmpv4_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).icmpv4_count); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).icmpv6_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).icmpv6_count); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).rssi_breach_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).rssi_breach_wake_up_count); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).low_rssi_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).low_rssi_wake_up_count); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).gscan_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).gscan_wake_up_count); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).pno_complete_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).pno_complete_wake_up_count); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).pno_match_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).pno_match_wake_up_count); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).oem_response_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).oem_response_wake_up_count); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).uc_drop_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).uc_drop_wake_up_count); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).fatal_event_wake_up_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).fatal_event_wake_up_count); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).pwr_save_fail_detected)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).pwr_save_fail_detected); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).scan_11d)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(vdev_stats)).scan_11d); *__lp = __nv; __nv };
}

// source line 602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_get_psoc_wake_lock_stats(mut psoc: *mut wlan_objmgr_psoc, mut stats: *mut wake_lock_stats) -> u32 {
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_cp_stats);
    let mut psoc_mc_stats: *mut psoc_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mc_cp_stats);
    psoc_cp_stats_priv = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_get_psoc_wake_lock_stats\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cp_stats_priv);
    psoc_mc_stats = (*(psoc_cp_stats_priv)).obj_stats;
    wlan_objmgr_iterate_obj_list(psoc, (((2 as i32)) as u32), Some(vdev_iterator), ((stats) as *mut core::ffi::c_void), (((1 as i32)) as u8), (((38 as i32)) as u32));
    wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
    return (0 as u32);
}

// source line 625
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_get_vdev_wake_lock_stats(mut vdev: *mut wlan_objmgr_vdev, mut stats: *mut wake_lock_stats) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_cp_stats);
    let mut psoc_mc_stats: *mut psoc_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mc_cp_stats);
    wlan_vdev_obj_lock(vdev);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        wlan_vdev_obj_unlock(vdev);
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc NULL\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_get_vdev_wake_lock_stats\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_vdev_obj_unlock(vdev);
    psoc_cp_stats_priv = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_get_vdev_wake_lock_stats\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cp_stats_priv);
    psoc_mc_stats = (*(psoc_cp_stats_priv)).obj_stats;
    if (!(!(psoc_mc_stats).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc mc stats is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_get_vdev_wake_lock_stats\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    qdf_mem_copy(((stats) as *mut core::ffi::c_void), (((((&raw mut (*(psoc_mc_stats)).wow_stats)) as *mut wake_lock_stats)) as *const core::ffi::c_void), (((108u64)) as u32));
    wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
    return (0 as u32);
}

// source line 663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_write_wow_stats(mut psoc: *mut wlan_objmgr_psoc, mut buffer: *mut u8, mut max_len: u16, mut ret: *mut i32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut unspecified_wake_count: u32 = 0 as u32;
    let mut wow_stats: wake_lock_stats = { let mut __init: wake_lock_stats = core::mem::zeroed();
__init.ucast_wake_up_count = (0 as u32);
__init };
    let mut psoc_mc_stats: *mut psoc_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mc_cp_stats);
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_write_wow_stats\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = ucfg_mc_cp_stats_get_psoc_wake_lock_stats(psoc, (((&raw mut (wow_stats))) as *mut wake_lock_stats));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WoW stats\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_write_wow_stats\0".as_ptr()) as *const u8));
        return status;
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cp_stats_priv);
    psoc_mc_stats = (*(psoc_cp_stats_priv)).obj_stats;
    unspecified_wake_count = (*(psoc_mc_stats)).wow_unspecified_wake_up_count;
    wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
    (*(ret)) = scnprintf(buffer, ((max_len) as u64), ((b"WoW Wake Reasons\n\tunspecified wake count: %u\n\tunicast: %u\n\tbroadcast: %u\n\tIPv4 multicast: %u\n\tIPv6 multicast: %u\n\tIPv6 multicast RA: %u\n\tIPv6 multicast NS: %u\n\tIPv6 multicast NA: %u\n\tICMPv4: %u\n\tICMPv6: %u\n\tRSSI Breach: %u\n\tLow RSSI: %u\n\tG-Scan: %u\n\tPNO Complete: %u\n\tPNO Match: %u\n\tUC Drop wake_count: %u\n\twake count due to fatal event: %u\n\tOEM rsp wake_count: %u\n\twake count due to pwr_save_fail_detected: %u\n\twake count due to 11d scan: %u\n\0".as_ptr()) as *const u8), unspecified_wake_count, (wow_stats).ucast_wake_up_count, (wow_stats).bcast_wake_up_count, (wow_stats).ipv4_mcast_wake_up_count, (wow_stats).ipv6_mcast_wake_up_count, (wow_stats).ipv6_mcast_ra_stats, (wow_stats).ipv6_mcast_ns_stats, (wow_stats).ipv6_mcast_na_stats, (wow_stats).icmpv4_count, (wow_stats).icmpv6_count, (wow_stats).rssi_breach_wake_up_count, (wow_stats).low_rssi_wake_up_count, (wow_stats).gscan_wake_up_count, (wow_stats).pno_complete_wake_up_count, (wow_stats).pno_match_wake_up_count, (wow_stats).uc_drop_wake_up_count, (wow_stats).fatal_event_wake_up_count, (wow_stats).oem_response_wake_up_count, (wow_stats).pwr_save_fail_detected, (wow_stats).scan_11d);
    return (0 as u32);
}

// source line 737
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_send_stats_request(mut vdev: *mut wlan_objmgr_vdev, mut r#type: u32, mut info: *mut request_info) -> u32 {
    let mut status: u32 = ucfg_mc_cp_stats_set_pending_req(wlan_vdev_get_psoc(vdev), r#type, info);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mc_cp_stats_set_pending_req pdev failed: %d\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_send_stats_request\0".as_ptr()) as *const u8), status);
        return status;
    }
    return tgt_send_mc_cp_stats_req(wlan_vdev_get_psoc(vdev), r#type, info);
}

// source line 755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_send_big_data_stats_request(mut vdev: *mut wlan_objmgr_vdev, mut r#type: u32, mut info: *mut request_info) -> u32 {
    let mut status: u32 = ucfg_mc_cp_stats_set_pending_req(wlan_vdev_get_psoc(vdev), r#type, info);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mc_cp_stats_set_pending_req pdev failed: %d\0".as_ptr()) as *const u8), ((b"ucfg_send_big_data_stats_request\0".as_ptr()) as *const u8), status);
        return status;
    }
    return tgt_send_mc_cp_stats_req(wlan_vdev_get_psoc(vdev), r#type, info);
}

// source line 771
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_set_big_data_fw_support(mut psoc: *mut wlan_objmgr_psoc, mut enable: bool) {
    let mut psoc_mc_stats: *mut psoc_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mc_cp_stats);
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_set_big_data_fw_support\0".as_ptr()) as *const u8));
        return;
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cp_stats_priv);
    psoc_mc_stats = (*(psoc_cp_stats_priv)).obj_stats;
    (*(psoc_mc_stats)).big_data_fw_support_enable = enable;
    wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
}

// source line 789
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_get_big_data_fw_support(mut psoc: *mut wlan_objmgr_psoc, mut enable: *mut bool) {
    let mut psoc_mc_stats: *mut psoc_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mc_cp_stats);
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_get_big_data_fw_support\0".as_ptr()) as *const u8));
        return;
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cp_stats_priv);
    psoc_mc_stats = (*(psoc_cp_stats_priv)).obj_stats;
    (*(enable)) = (*(psoc_mc_stats)).big_data_fw_support_enable;
    wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
}

// source line 808
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_get_tx_power(mut vdev: *mut wlan_objmgr_vdev, mut dbm: *mut i32) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut pdev_mc_stats: *mut pdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mc_cp_stats);
    let mut pdev_cp_stats_priv: *mut pdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cp_stats);
    let mut vdev_mc_stats: *mut vdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mc_cp_stats);
    let mut vdev_cp_stat: *mut vdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_cp_stats);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_power: u32 = (0 as u32);
    let mut mac_id: u32 = 0 as u32;
    vdev_cp_stat = wlan_cp_stats_get_vdev_stats_obj(vdev);
    if !(vdev_cp_stat).is_null() {
        wlan_cp_stats_vdev_obj_lock(vdev_cp_stat);
        vdev_mc_stats = (*(vdev_cp_stat)).vdev_stats;
        vdev_power = ((*(vdev_mc_stats)).vdev_extd_stats).vdev_tx_power;
        wlan_cp_stats_vdev_obj_unlock(vdev_cp_stat);
        if (vdev_power) != 0 {
            (*(dbm)) = ((vdev_power) as i32);
            return (0 as u32);
        }
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_get_tx_power\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc = ((*(pdev)).pdev_objmgr).wlan_psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_get_tx_power\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    mac_id = policy_mgr_mode_get_macid_by_vdev_id(psoc, ((((*(vdev)).vdev_objmgr).vdev_id) as u32));
    if ((mac_id) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mac_id %d\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_get_tx_power\0".as_ptr()) as *const u8), mac_id);
        return (((4 as i32)) as u32);
    }
    pdev_cp_stats_priv = wlan_cp_stats_get_pdev_stats_obj(pdev);
    if (!(!(pdev_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_get_tx_power\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_cp_stats_pdev_obj_lock(pdev_cp_stats_priv);
    pdev_mc_stats = (((((*(pdev_cp_stats_priv)).pdev_stats).wrapping_offset((mac_id) as isize))) as *mut pdev_mc_cp_stats);
    (*(dbm)) = (*(pdev_mc_stats)).max_pwr;
    wlan_cp_stats_pdev_obj_unlock(pdev_cp_stats_priv);
    return (0 as u32);
}

// source line 865
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_is_req_pending(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32) -> bool {
    let mut pending_req_map: u32 = 0 as u32;
    let mut psoc_mc_stats: *mut psoc_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mc_cp_stats);
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_is_req_pending\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cp_stats_priv);
    psoc_mc_stats = (*(psoc_cp_stats_priv)).obj_stats;
    pending_req_map = ((*(psoc_mc_stats)).pending).type_map;
    wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
    return (((pending_req_map) & ((((((1 as i32)) << ((r#type) as u32))) as u32)))) != 0;
}

// source line 886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_set_pending_req(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32, mut req: *mut request_info) -> u32 {
    let mut psoc_mc_stats: *mut psoc_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mc_cp_stats);
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_set_pending_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if ((r#type) >= ((((7 as i32)) as u32))) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid type index: %d\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_set_pending_req\0".as_ptr()) as *const u8), r#type);
        return (((4 as i32)) as u32);
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cp_stats_priv);
    psoc_mc_stats = (*(psoc_cp_stats_priv)).obj_stats;
    if (*(psoc_mc_stats)).is_cp_stats_suspended {
        __qdf_trace_noop((((98 as i32)) as u32), ((b"cp stats is suspended try again after resume\0".as_ptr()) as *const u8));
        wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
        return (((3 as i32)) as u32);
    }
    if (((((*(psoc_mc_stats)).pending).type_map) & ((((((1 as i32)) << ((r#type) as u32))) as u32)))) != 0 {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Stats request of type %d is in progress\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_set_pending_req\0".as_ptr()) as *const u8), r#type);
        wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
        return (((4 as i32)) as u32);
    }
    { let __lp = ((&raw mut ((*(psoc_mc_stats)).pending).type_map)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((r#type) as u32))) as u32))); *__lp = __nv; __nv };
    (*((((&raw mut ((*(psoc_mc_stats)).pending).req)) as *mut request_info)).wrapping_offset((r#type) as isize)) = (*(req));
    wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
    return (0 as u32);
}

// source line 925
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_reset_pending_req(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32, mut last_req: *mut request_info, mut pending: *mut bool) -> u32 {
    let mut psoc_mc_stats: *mut psoc_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mc_cp_stats);
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_reset_pending_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if ((r#type) >= ((((7 as i32)) as u32))) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid type index: %d\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_reset_pending_req\0".as_ptr()) as *const u8), r#type);
        return (((4 as i32)) as u32);
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cp_stats_priv);
    psoc_mc_stats = (*(psoc_cp_stats_priv)).obj_stats;
    if (((((*(psoc_mc_stats)).pending).type_map) & ((((((1 as i32)) << ((r#type) as u32))) as u32)))) != 0 {
        (*(last_req)) = (*((((&raw mut ((*(psoc_mc_stats)).pending).req)) as *mut request_info)).wrapping_offset((r#type) as isize));
        (*(pending)) = ((1 as i32)) != 0;
    } else {
        (*(pending)) = ((0 as i32)) != 0;
    }
    { let __lp = ((&raw mut ((*(psoc_mc_stats)).pending).type_map)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((r#type) as u32))))) as u32))); *__lp = __nv; __nv };
    qdf_mem_zero((((((((((&raw mut ((*(psoc_mc_stats)).pending).req)) as *mut request_info)).wrapping_offset((r#type) as isize))) as *mut request_info)) as *mut core::ffi::c_void), (((48u64)) as u32));
    wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
    return (0 as u32);
}

// source line 960
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_get_pending_req(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32, mut info: *mut request_info) -> u32 {
    let mut psoc_mc_stats: *mut psoc_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mc_cp_stats);
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_get_pending_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if ((r#type) >= ((((7 as i32)) as u32))) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid type index: %d\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_get_pending_req\0".as_ptr()) as *const u8), r#type);
        return (((4 as i32)) as u32);
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cp_stats_priv);
    psoc_mc_stats = (*(psoc_cp_stats_priv)).obj_stats;
    (*(info)) = (*((((&raw mut ((*(psoc_mc_stats)).pending).req)) as *mut request_info)).wrapping_offset((r#type) as isize));
    wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
    return (0 as u32);
}

// source line 992
unsafe extern "C" fn ucfg_mc_cp_stats_free_peer_stats_info_ext(mut ev: *mut stats_event) {
    let mut peer_stats_info: *mut peer_stats_info_ext_event = (*(ev)).peer_stats_info_ext;
    let mut i: u16 = 0 as u16;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ev)).num_peer_stats_info_ext))) { break '__kf_loop_1; }
            __qdf_mem_free((((*(peer_stats_info)).tx_pkt_per_mcs) as *mut core::ffi::c_void));
            __qdf_mem_free((((*(peer_stats_info)).rx_pkt_per_mcs) as *mut core::ffi::c_void));
            { let __old = peer_stats_info; let __nv = (__old).wrapping_offset(1); peer_stats_info = __nv; __old };
        }
    }
    __qdf_mem_free((((*(ev)).peer_stats_info_ext) as *mut core::ffi::c_void));
}

// source line 1007
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_free_stats_resources(mut ev: *mut stats_event) {
    if (!(!(ev).is_null())) {
        return;
    }
    __qdf_mem_free((((*(ev)).pdev_stats) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(ev)).pdev_extd_stats) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(ev)).peer_adv_stats) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(ev)).peer_stats) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(ev)).cca_stats) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(ev)).vdev_summary_stats) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(ev)).vdev_chain_rssi) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(ev)).peer_extended_stats) as *mut core::ffi::c_void));
    ucfg_mc_cp_stats_free_peer_stats_info_ext(ev);
    __qdf_mem_free((((*(ev)).vdev_extd_stats) as *mut core::ffi::c_void));
    if !((*(ev)).bcn_stats).is_null() {
        __qdf_mem_free((((*(ev)).bcn_stats) as *mut core::ffi::c_void));
    }
    qdf_mem_zero(((ev) as *mut core::ffi::c_void), (((216u64)) as u32));
}

// source line 1027
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_cca_stats_get(mut vdev: *mut wlan_objmgr_vdev, mut cca_stats: *mut cca_stats) -> u32 {
    let mut vdev_cp_stats_priv: *mut vdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_cp_stats);
    let mut vdev_mc_stats: *mut vdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mc_cp_stats);
    vdev_cp_stats_priv = wlan_cp_stats_get_vdev_stats_obj(vdev);
    if (!(!(vdev_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_cca_stats_get\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_cp_stats_vdev_obj_lock(vdev_cp_stats_priv);
    vdev_mc_stats = (*(vdev_cp_stats_priv)).vdev_stats;
    (*(cca_stats)).congestion = ((*(vdev_mc_stats)).cca).congestion;
    wlan_cp_stats_vdev_obj_unlock(vdev_cp_stats_priv);
    return (0 as u32);
}

// source line 1046
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_set_rate_flags(mut vdev: *mut wlan_objmgr_vdev, mut flags: u32) -> u32 {
    let mut vdev_mc_stats: *mut vdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mc_cp_stats);
    let mut vdev_cp_stats_priv: *mut vdev_cp_stats = wlan_cp_stats_get_vdev_stats_obj(vdev);
    if (!(!(vdev_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_set_rate_flags\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_cp_stats_vdev_obj_lock(vdev_cp_stats_priv);
    vdev_mc_stats = (*(vdev_cp_stats_priv)).vdev_stats;
    (*(vdev_mc_stats)).tx_rate_flags = flags;
    wlan_cp_stats_vdev_obj_unlock(vdev_cp_stats_priv);
    return (0 as u32);
}

// source line 1066
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_register_lost_link_info_cb(mut psoc: *mut wlan_objmgr_psoc, mut lost_link_cp_stats_info_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>) {
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_register_lost_link_info_cb\0".as_ptr()) as *const u8));
        return;
    }
    (*(psoc_cp_stats_priv)).legacy_stats_cb = lost_link_cp_stats_info_cb;
}

// source line 1082
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_get_rx_clear_count(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut req_freq: u32) -> u8 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev_cp_stats_priv: *mut pdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cp_stats);
    let mut channel_stats: *mut per_channel_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut per_channel_stats);
    let mut channel_status_list: *mut channel_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_status);
    let mut pdev_mc_stats: *mut pdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mc_cp_stats);
    let mut total_channel: u8 = 0 as u8;
    let mut chan_load: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut rx_clear_count: u32 = 0 as u32;
    let mut cycle_count: u32 = 0 as u32;
    let mut found: bool = false;
    let mut mac_id: u32 = 0 as u32;
    '__lbl_release_ref: {
        chan_load = (0 as u8);
        rx_clear_count = (0 as u32);
        cycle_count = (0 as u32);
        found = ((0 as i32)) != 0;
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((38 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return (0 as u8);
        }
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object is null\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_get_rx_clear_count\0".as_ptr()) as *const u8));
            break '__lbl_release_ref;
        }
        mac_id = policy_mgr_mode_get_macid_by_vdev_id(psoc, ((vdev_id) as u32));
        if ((mac_id) >= ((((2 as i32)) as u32))) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mac_id %d\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_get_rx_clear_count\0".as_ptr()) as *const u8), mac_id);
            break '__lbl_release_ref;
        }
        pdev_cp_stats_priv = wlan_cp_stats_get_pdev_stats_obj(pdev);
        if (!(!(pdev_cp_stats_priv).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev cp stats object is null\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_get_rx_clear_count\0".as_ptr()) as *const u8));
            break '__lbl_release_ref;
        }
        pdev_mc_stats = (((((*(pdev_cp_stats_priv)).pdev_stats).wrapping_offset((mac_id) as isize))) as *mut pdev_mc_cp_stats);
        channel_stats = (((&raw mut (*(pdev_mc_stats)).chan_stats)) as *mut per_channel_stats);
        channel_status_list = (((&raw mut (*(channel_stats)).channel_status_list)) as *mut channel_status);
        total_channel = (*(channel_stats)).total_channel;
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((total_channel) as i32)))) { break '__kf_loop_1; }
                if ((((*(channel_status_list).wrapping_offset((i) as isize))).channel_freq) == (req_freq)) {
                    rx_clear_count = ((*(channel_status_list).wrapping_offset((i) as isize))).rx_clear_count;
                    cycle_count = ((*(channel_status_list).wrapping_offset((i) as isize))).cycle_count;
                    found = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
        if (!(found)) {
            __qdf_trace_noop((((98 as i32)) as u32), ((b"no channel found for freq:%d\0".as_ptr()) as *const u8), req_freq);
            break '__lbl_release_ref;
        }
        if ((cycle_count) == ((0 as u32))) {
            __qdf_trace_noop((((98 as i32)) as u32), ((b"cycle_count is zero\0".as_ptr()) as *const u8));
            break '__lbl_release_ref;
        }
        chan_load = (({ let __a: u32 = ((rx_clear_count).wrapping_mul((((255 as i32)) as u32))); let __b: u32 = cycle_count; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
        __qdf_trace_noop((((98 as i32)) as u32), ((b"t_chan:%d, freq:%d, rcc:%u, cc:%u, chan_load:%d\0".as_ptr()) as *const u8), ((total_channel) as i32), req_freq, rx_clear_count, cycle_count, ((chan_load) as i32));
    } // label: release_ref
    wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
    return chan_load;
    0 as u8
}

// source line 1158
unsafe extern "C" fn ucfg_mc_cp_stats_suspend_req_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_mc_stats: *mut psoc_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mc_cp_stats);
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_suspend_req_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cp_stats_priv);
    psoc_mc_stats = (*(psoc_cp_stats_priv)).obj_stats;
    (*(psoc_mc_stats)).is_cp_stats_suspended = ((1 as i32)) != 0;
    wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
    return (0 as u32);
}

// source line 1178
unsafe extern "C" fn ucfg_mc_cp_stats_resume_req_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_mc_stats: *mut psoc_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mc_cp_stats);
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_resume_req_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cp_stats_priv);
    psoc_mc_stats = (*(psoc_cp_stats_priv)).obj_stats;
    (*(psoc_mc_stats)).is_cp_stats_suspended = ((0 as i32)) != 0;
    wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
    return (0 as u32);
}

// source line 1198
unsafe extern "C" fn ucfg_mc_cp_stats_resume_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    return ucfg_mc_cp_stats_resume_req_handler(psoc);
}

// source line 1205
unsafe extern "C" fn ucfg_mc_cp_stats_suspend_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    return ucfg_mc_cp_stats_suspend_req_handler(psoc);
}

// source line 1211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_register_pmo_handler() {
    pmo_register_suspend_handler((((27 as i32)) as u32), Some(ucfg_mc_cp_stats_suspend_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    pmo_register_resume_handler((((27 as i32)) as u32), Some(ucfg_mc_cp_stats_resume_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1227
unsafe extern "C" fn wlan_cp_stats_get_ch_width_from_chan_info(mut channel_stat: *mut channel_status) -> u32 {
    let mut scanned_ch_width: u32 = 0 as u32;
    match ((((((*(channel_stat)).subband_info).num_chan) as i32)) as i128) {
        1 => '__kf_sw_1: {
            scanned_ch_width = (0 as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            scanned_ch_width = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            scanned_ch_width = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            scanned_ch_width = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            scanned_ch_width = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return scanned_ch_width;
}

// source line 1263
unsafe extern "C" fn wlan_cp_stats_update_per_channel_stats(mut channel_stats: *mut per_channel_stats, mut ev_channel_stat: *mut channel_status, mut freq: u32, mut rx_clear_count: u32) {
    let mut channel_status_list: *mut channel_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_status);
    let mut total_channel: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut found: bool = ((0 as i32)) != 0;
    channel_status_list = (((&raw mut (*(channel_stats)).channel_status_list)) as *mut channel_status);
    total_channel = (*(channel_stats)).total_channel;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((total_channel) as i32)))) { break '__kf_loop_1; }
            if ((((*(channel_status_list).wrapping_offset((i) as isize))).channel_freq) == (freq)) {
                __qdf_trace_noop((((98 as i32)) as u32), ((b"update rcc: %d, cc:%d at index: %d, freq: %d\0".as_ptr()) as *const u8), (*(ev_channel_stat)).rx_clear_count, (*(ev_channel_stat)).cycle_count, ((i) as i32), freq);
                ((*(channel_status_list).wrapping_offset((i) as isize))).rx_clear_count = rx_clear_count;
                ((*(channel_status_list).wrapping_offset((i) as isize))).cycle_count = (*(ev_channel_stat)).cycle_count;
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        if ((((total_channel) as i32)) < ((102 as i32))) {
            (*(ev_channel_stat)).rx_clear_count = rx_clear_count;
            (*(ev_channel_stat)).channel_freq = freq;
            __qdf_trace_noop((((98 as i32)) as u32), ((b"Add rcc: %d cc: %d, at index: %d, freq: %d\0".as_ptr()) as *const u8), (*(ev_channel_stat)).rx_clear_count, (*(ev_channel_stat)).rx_clear_count, ((total_channel) as i32), freq);
            qdf_mem_copy(((((((channel_status_list).wrapping_offset(({ let __old = total_channel; let __nv = (__old).wrapping_add(1); total_channel = __nv; __old }) as isize))) as *mut channel_status)) as *mut core::ffi::c_void), ((ev_channel_stat) as *const core::ffi::c_void), (((124u64)) as u32));
            (*(channel_stats)).total_channel = total_channel;
        } else {
            __qdf_trace_noop((((98 as i32)) as u32), ((b"Chan cnt exceed, channel_id: %d\0".as_ptr()) as *const u8), (*(ev_channel_stat)).channel_id);
        }
    }
}

// source line 1318
unsafe extern "C" fn wlan_cp_stats_update_channel_stats(mut channel_stats: *mut per_channel_stats, mut ev_channel_stat: *mut channel_status) {
    let mut index: u8 = 0 as u8;
    let mut freq_info_num: u8 = 0 as u8;
    let mut scanned_ch_width: u32 = 0 as u32;
    let mut range: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    let mut start_freq: u16 = 0 as u16;
    let mut end_freq: u16 = 0 as u16;
    let mut rx_clear_count: u32 = 0 as u32;
    scanned_ch_width = wlan_cp_stats_get_ch_width_from_chan_info(ev_channel_stat);
    if ((scanned_ch_width) == ((((8 as i32)) as u32))) {
        __qdf_trace_noop((((98 as i32)) as u32), ((b"Invalid scanned_ch_width\0".as_ptr()) as *const u8));
        return;
    }
    if ((scanned_ch_width) == ((0 as u32))) {
        start_freq = (((*(ev_channel_stat)).channel_freq) as u16);
        end_freq = (((*(ev_channel_stat)).channel_freq) as u16);
    } else {
        range = wlan_reg_get_bonded_chan_entry((*(ev_channel_stat)).channel_freq, scanned_ch_width, (0 as u32));
        if (!(!(range).is_null())) {
            __qdf_trace_noop((((98 as i32)) as u32), ((b"range is NULL for freq %d, ch_width %d\0".as_ptr()) as *const u8), (*(ev_channel_stat)).channel_freq, scanned_ch_width);
            return;
        }
        start_freq = (*(range)).start_freq;
        end_freq = (*(range)).end_freq;
    }
    freq_info_num = ((*(ev_channel_stat)).subband_info).num_chan;
    index = (0 as u8);
    __qdf_trace_noop((((98 as i32)) as u32), ((b"freq :%d bw %d, range [%d-%d], num_freq:%d\0".as_ptr()) as *const u8), (*(ev_channel_stat)).channel_freq, scanned_ch_width, ((start_freq) as i32), ((end_freq) as i32), ((freq_info_num) as i32));
    {
        '__kf_loop_1: while ((((start_freq) as i32)) <= (((end_freq) as i32))) {
            if ((((((index) as i32)) >= (((freq_info_num) as i32)))) || (((((index) as i32)) >= ((16 as i32))))) {
                break '__kf_loop_1;
            }
            rx_clear_count = (*((((&raw mut ((*(ev_channel_stat)).subband_info).cca_busy_subband_info)) as *mut u32)).wrapping_offset((index) as isize));
            wlan_cp_stats_update_per_channel_stats(channel_stats, ev_channel_stat, ((start_freq) as u32), rx_clear_count);
            { let __old = start_freq; let __nv = __old.wrapping_add((((20 as i32)) as u16)); start_freq = __nv; __nv };
            { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
        }
    }
}

// source line 1373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_update_chan_info(mut psoc: *mut wlan_objmgr_psoc, mut ev_channel_stat: *mut channel_status, mut vdev_id: u8) {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev_cp_stats_priv: *mut pdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cp_stats);
    let mut channel_stats: *mut per_channel_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut per_channel_stats);
    let mut channel_status_list: *mut channel_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_status);
    let mut pdev_mc_stats: *mut pdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mc_cp_stats);
    let mut total_channel: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut found: bool = ((0 as i32)) != 0;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((38 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return;
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object is null\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_update_chan_info\0".as_ptr()) as *const u8));
        return;
    }
    pdev_cp_stats_priv = wlan_cp_stats_get_pdev_stats_obj(pdev);
    if (!(!(pdev_cp_stats_priv).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev cp stats object is null\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_update_chan_info\0".as_ptr()) as *const u8));
        return;
    }
    pdev_mc_stats = (((((*(pdev_cp_stats_priv)).pdev_stats).wrapping_offset(((0 as i32)) as isize))) as *mut pdev_mc_cp_stats);
    channel_stats = (((&raw mut (*(pdev_mc_stats)).chan_stats)) as *mut per_channel_stats);
    channel_status_list = (((&raw mut (*(channel_stats)).channel_status_list)) as *mut channel_status);
    total_channel = (*(channel_stats)).total_channel;
    if ((*(ev_channel_stat)).subband_info).is_wide_band_scan {
        wlan_cp_stats_update_channel_stats(channel_stats, ev_channel_stat);
        wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((total_channel) as i32)))) { break '__kf_loop_1; }
            if ((((*(channel_status_list).wrapping_offset((i) as isize))).channel_id) == ((*(ev_channel_stat)).channel_id)) {
                if (((((*(ev_channel_stat)).cmd_flags) == ((((1 as i32)) as u32)))) && (((((*(channel_status_list).wrapping_offset((i) as isize))).cmd_flags) == ((0 as u32))))) {
                    { let __lp = ((&raw mut (*(ev_channel_stat)).rx_clear_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((*(channel_status_list).wrapping_offset((i) as isize))).rx_clear_count); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (*(ev_channel_stat)).cycle_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((*(channel_status_list).wrapping_offset((i) as isize))).cycle_count); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (*(ev_channel_stat)).rx_frame_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((*(channel_status_list).wrapping_offset((i) as isize))).rx_frame_count); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (*(ev_channel_stat)).tx_frame_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((*(channel_status_list).wrapping_offset((i) as isize))).tx_frame_count); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (*(ev_channel_stat)).bss_rx_cycle_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((*(channel_status_list).wrapping_offset((i) as isize))).bss_rx_cycle_count); *__lp = __nv; __nv };
                }
                qdf_mem_copy(((((((channel_status_list).wrapping_offset((i) as isize))) as *mut channel_status)) as *mut core::ffi::c_void), ((ev_channel_stat) as *const core::ffi::c_void), (((124u64)) as u32));
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        if ((((total_channel) as i32)) < ((102 as i32))) {
            qdf_mem_copy(((((((channel_status_list).wrapping_offset(({ let __old = total_channel; let __nv = (__old).wrapping_add(1); total_channel = __nv; __old }) as isize))) as *mut channel_status)) as *mut core::ffi::c_void), ((ev_channel_stat) as *const core::ffi::c_void), (((124u64)) as u32));
            (*(channel_stats)).total_channel = total_channel;
        } else {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Chan cnt exceed, channel_id=%d\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_update_chan_info\0".as_ptr()) as *const u8), (*(ev_channel_stat)).channel_id);
        }
    }
    wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
}

// source line 1464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_get_channel_status(mut pdev: *mut wlan_objmgr_pdev, mut chan_freq: u32) -> *mut channel_status {
    let mut pdev_cp_stats_priv: *mut pdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cp_stats);
    let mut channel_stats: *mut per_channel_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut per_channel_stats);
    let mut entry: *mut channel_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_status);
    let mut pdev_mc_stats: *mut pdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mc_cp_stats);
    let mut i: u8 = 0 as u8;
    let mut mac_id: u8 = 0 as u8;
    pdev_cp_stats_priv = wlan_cp_stats_get_pdev_stats_obj(pdev);
    if (!(!(pdev_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_get_channel_status\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_status);
    }
    {
        mac_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((((mac_id) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            pdev_mc_stats = (((((*(pdev_cp_stats_priv)).pdev_stats).wrapping_offset((mac_id) as isize))) as *mut pdev_mc_cp_stats);
            channel_stats = (((&raw mut (*(pdev_mc_stats)).chan_stats)) as *mut per_channel_stats);
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((((*(channel_stats)).total_channel) as i32)))) { break '__kf_loop_2; }
                    entry = (((((((&raw mut (*(channel_stats)).channel_status_list)) as *mut channel_status)).wrapping_offset((i) as isize))) as *mut channel_status);
                    if (((*(entry)).channel_freq) == (chan_freq)) {
                        return entry;
                    }
                }
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_status);
}

// source line 1493
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_mc_cp_stats_clear_channel_status(mut pdev: *mut wlan_objmgr_pdev) {
    let mut pdev_cp_stats_priv: *mut pdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cp_stats);
    let mut channel_stats: *mut per_channel_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut per_channel_stats);
    let mut pdev_mc_stats: *mut pdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mc_cp_stats);
    let mut mac_id: u8 = 0 as u8;
    pdev_cp_stats_priv = wlan_cp_stats_get_pdev_stats_obj(pdev);
    if (!(!(pdev_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev cp stats object is null\0".as_ptr()) as *const u8), ((b"ucfg_mc_cp_stats_clear_channel_status\0".as_ptr()) as *const u8));
        return;
    }
    {
        mac_id = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_id; let __nv = (__old).wrapping_add(1); mac_id = __nv; __old }; }
            if !(((((mac_id) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            pdev_mc_stats = (((((*(pdev_cp_stats_priv)).pdev_stats).wrapping_offset((mac_id) as isize))) as *mut pdev_mc_cp_stats);
            channel_stats = (((&raw mut (*(pdev_mc_stats)).chan_stats)) as *mut per_channel_stats);
            (*(channel_stats)).total_channel = (0 as u8);
        }
    }
}

