// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cp_stats_comp_handler
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/core/src/wlan_cp_stats_comp_handler.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 39
unsafe extern "C" fn wlan_cp_stats_psoc_comp_obj_config(mut psoc: *mut wlan_objmgr_psoc, mut comp_id: u32, mut cfg_state: u32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut psoc_cs: *mut psoc_cp_stats = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cs).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_psoc_comp_obj_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cs);
    if ((cfg_state) == ((((1 as i32)) as u32))) {
        if !((*((((&raw mut (*(psoc_cs)).psoc_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize))).is_null() {
            wlan_cp_stats_psoc_obj_unlock(psoc_cs);
            return (((14 as i32)) as u32);
        }
        (*((((&raw mut (*(psoc_cs)).psoc_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize)) = data;
    } else {
        if ((cfg_state) == ((0 as u32))) {
            if (((*((((&raw mut (*(psoc_cs)).psoc_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize))) != (data)) {
                wlan_cp_stats_psoc_obj_unlock(psoc_cs);
                return (((4 as i32)) as u32);
            }
            data = (*((((&raw mut (*(psoc_cs)).psoc_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize));
            (*((((&raw mut (*(psoc_cs)).psoc_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        } else {
            if ((cfg_state) == ((((2 as i32)) as u32))) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cp stats cfg_state\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_psoc_comp_obj_config\0".as_ptr()) as *const u8));
                wlan_cp_stats_psoc_obj_unlock(psoc_cs);
                return (((4 as i32)) as u32);
            }
        }
    }
    wlan_cp_stats_psoc_obj_unlock(psoc_cs);
    return (0 as u32);
}

// source line 76
unsafe extern "C" fn wlan_cp_stats_pdev_comp_obj_config(mut pdev: *mut wlan_objmgr_pdev, mut comp_id: u32, mut cfg_state: u32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut pdev_cs: *mut pdev_cp_stats = wlan_cp_stats_get_pdev_stats_obj(pdev);
    if (!(!(pdev_cs).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev cp stats object is null\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_pdev_comp_obj_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_cp_stats_pdev_obj_lock(pdev_cs);
    if ((cfg_state) == ((((1 as i32)) as u32))) {
        if !((*((((&raw mut (*(pdev_cs)).pdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize))).is_null() {
            wlan_cp_stats_pdev_obj_unlock(pdev_cs);
            return (((14 as i32)) as u32);
        }
        (*((((&raw mut (*(pdev_cs)).pdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize)) = data;
    } else {
        if ((cfg_state) == ((0 as u32))) {
            if (((*((((&raw mut (*(pdev_cs)).pdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize))) != (data)) {
                wlan_cp_stats_pdev_obj_unlock(pdev_cs);
                return (((4 as i32)) as u32);
            }
            data = (*((((&raw mut (*(pdev_cs)).pdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize));
            (*((((&raw mut (*(pdev_cs)).pdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        } else {
            if ((cfg_state) == ((((2 as i32)) as u32))) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cp stats cfg_state\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_pdev_comp_obj_config\0".as_ptr()) as *const u8));
                wlan_cp_stats_pdev_obj_unlock(pdev_cs);
                return (((4 as i32)) as u32);
            }
        }
    }
    wlan_cp_stats_pdev_obj_unlock(pdev_cs);
    return (0 as u32);
}

// source line 113
unsafe extern "C" fn wlan_cp_stats_vdev_comp_obj_config(mut vdev: *mut wlan_objmgr_vdev, mut comp_id: u32, mut cfg_state: u32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut vdev_cs: *mut vdev_cp_stats = wlan_cp_stats_get_vdev_stats_obj(vdev);
    if (!(!(vdev_cs).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev cp stats object is null\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_vdev_comp_obj_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_cp_stats_vdev_obj_lock(vdev_cs);
    if ((cfg_state) == ((((1 as i32)) as u32))) {
        if !((*((((&raw mut (*(vdev_cs)).vdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize))).is_null() {
            wlan_cp_stats_vdev_obj_unlock(vdev_cs);
            return (((14 as i32)) as u32);
        }
        (*((((&raw mut (*(vdev_cs)).vdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize)) = data;
    } else {
        if ((cfg_state) == ((0 as u32))) {
            if (((*((((&raw mut (*(vdev_cs)).vdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize))) != (data)) {
                wlan_cp_stats_vdev_obj_unlock(vdev_cs);
                return (((4 as i32)) as u32);
            }
            data = (*((((&raw mut (*(vdev_cs)).vdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize));
            (*((((&raw mut (*(vdev_cs)).vdev_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        } else {
            if ((cfg_state) == ((((2 as i32)) as u32))) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cp stats cfg_state\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_vdev_comp_obj_config\0".as_ptr()) as *const u8));
                wlan_cp_stats_vdev_obj_unlock(vdev_cs);
                return (((4 as i32)) as u32);
            }
        }
    }
    wlan_cp_stats_vdev_obj_unlock(vdev_cs);
    return (0 as u32);
}

// source line 150
unsafe extern "C" fn wlan_cp_stats_peer_comp_obj_config(mut peer: *mut wlan_objmgr_peer, mut comp_id: u32, mut cfg_state: u32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut peer_cs: *mut peer_cp_stats = wlan_cp_stats_get_peer_stats_obj(peer);
    if (!(!(peer_cs).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer cp stats object is null\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_peer_comp_obj_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_cp_stats_peer_obj_lock(peer_cs);
    if ((cfg_state) == ((((1 as i32)) as u32))) {
        if !((*((((&raw mut (*(peer_cs)).peer_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize))).is_null() {
            wlan_cp_stats_peer_obj_unlock(peer_cs);
            return (((14 as i32)) as u32);
        }
        (*((((&raw mut (*(peer_cs)).peer_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize)) = data;
    } else {
        if ((cfg_state) == ((0 as u32))) {
            if (((*((((&raw mut (*(peer_cs)).peer_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize))) != (data)) {
                wlan_cp_stats_peer_obj_unlock(peer_cs);
                return (((4 as i32)) as u32);
            }
            data = (*((((&raw mut (*(peer_cs)).peer_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize));
            (*((((&raw mut (*(peer_cs)).peer_comp_priv_obj)) as *mut *mut core::ffi::c_void)).wrapping_offset((comp_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        } else {
            if ((cfg_state) == ((((2 as i32)) as u32))) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid cp stats cfg_state\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_peer_comp_obj_config\0".as_ptr()) as *const u8));
                wlan_cp_stats_peer_obj_unlock(peer_cs);
                return (((4 as i32)) as u32);
            }
        }
    }
    wlan_cp_stats_peer_obj_unlock(peer_cs);
    return (0 as u32);
}

// source line 187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_comp_obj_config(mut obj_type: u32, mut cfg_state: u32, mut comp_id: u32, mut cmn_obj: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    if (!(!(cmn_obj).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Common object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_comp_obj_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((comp_id) >= ((((1 as i32)) as u32))) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid component Id\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_comp_obj_config\0".as_ptr()) as *const u8));
        return (((38 as i32)) as u32);
    }
    match ((obj_type) as i128) {
        0 => '__kf_sw_1: {
            status = wlan_cp_stats_psoc_comp_obj_config(((cmn_obj) as *mut wlan_objmgr_psoc), comp_id, cfg_state, data);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            status = wlan_cp_stats_pdev_comp_obj_config(((cmn_obj) as *mut wlan_objmgr_pdev), comp_id, cfg_state, data);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            status = wlan_cp_stats_vdev_comp_obj_config(((cmn_obj) as *mut wlan_objmgr_vdev), comp_id, cfg_state, data);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = wlan_cp_stats_peer_comp_obj_config(((cmn_obj) as *mut wlan_objmgr_peer), comp_id, cfg_state, data);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid common object\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_comp_obj_config\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        },
    }
    return status;
}

// source line 240
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_twt_get_session_evt_handler(mut psoc: *mut wlan_objmgr_psoc, mut twt_params: *mut twt_session_stats_info) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut event_type: u32 = 0 as u32;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_cp_stats_priv: *mut peer_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
    let mut status: u32 = 0 as u32;
    '__lbl_cleanup: {
        status = (0 as u32);
        if (((!(!(psoc).is_null()))) || ((!(!(twt_params).is_null())))) {
            return (((4 as i32)) as u32);
        }
        peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut ((*(twt_params)).peer_mac).bytes)) as *mut u8), (((38 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_twt_get_session_evt_handler\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        peer_cp_stats_priv = wlan_cp_stats_get_peer_stats_obj(peer);
        if (!(!(peer_cp_stats_priv).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer_cp_stats_priv is null\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_twt_get_session_evt_handler\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_cleanup;
        }
        if (((((*(twt_params)).event_type) == ((((3 as i32)) as u32)))) || ((((*(twt_params)).event_type) == ((((2 as i32)) as u32))))) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
                    if ((((*((((&raw mut (*(peer_cp_stats_priv)).twt_param)) as *mut twt_session_stats_info)).wrapping_offset((i) as isize))).dialog_id) != ((*(twt_params)).dialog_id)) {
                        continue '__kf_loop_1;
                    }
                    qdf_mem_copy((((((((((&raw mut (*(peer_cp_stats_priv)).twt_param)) as *mut twt_session_stats_info)).wrapping_offset((i) as isize))) as *mut twt_session_stats_info)) as *mut core::ffi::c_void), ((twt_params) as *const core::ffi::c_void), (((52u64)) as u32));
                    break '__lbl_cleanup;
                }
            }
        } else {
            if (((*(twt_params)).event_type) == ((((1 as i32)) as u32))) {
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((1 as i32)))) { break '__kf_loop_2; }
                        event_type = ((*((((&raw mut (*(peer_cp_stats_priv)).twt_param)) as *mut twt_session_stats_info)).wrapping_offset((i) as isize))).event_type;
                        if ((((event_type) != ((((1 as i32)) as u32)))) && (((event_type) != ((((3 as i32)) as u32))))) {
                            qdf_mem_copy((((((((((&raw mut (*(peer_cp_stats_priv)).twt_param)) as *mut twt_session_stats_info)).wrapping_offset((i) as isize))) as *mut twt_session_stats_info)) as *mut core::ffi::c_void), ((twt_params) as *const core::ffi::c_void), (((52u64)) as u32));
                            break '__lbl_cleanup;
                        }
                    }
                }
            }
        }
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to save twt session params with dialog id %d\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_twt_get_session_evt_handler\0".as_ptr()) as *const u8), (*(twt_params)).dialog_id);
        status = (((4 as i32)) as u32);
    } // label: cleanup
    wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
    return status;
    0 as u32
}

