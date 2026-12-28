// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_vdev_connect
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/core/src/wlan_cm_vdev_connect.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_update_hlp_info(mut vdev: *mut wlan_objmgr_vdev, mut gen_ie: *const u8, mut len: u16, mut flush: bool) {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        return;
    }
    if flush {
        ((*(mlme_priv)).connect_info).hlp_ie_len = (0 as u32);
        if !(((*(mlme_priv)).connect_info).hlp_ie).is_null() {
            __qdf_mem_free(((((*(mlme_priv)).connect_info).hlp_ie) as *mut core::ffi::c_void));
            ((*(mlme_priv)).connect_info).hlp_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
    }
    if (((!((len) != 0))) || ((!(!(gen_ie).is_null())))) {
        return;
    }
    if ((((((*(mlme_priv)).connect_info).hlp_ie_len).wrapping_add(((len) as u32)))) > ((((2048 as i32)) as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HLP len exceeds: hlp_ie_len %d len %d\0".as_ptr()) as *const u8), ((b"cm_update_hlp_info\0".as_ptr()) as *const u8), ((*(mlme_priv)).connect_info).hlp_ie_len, ((len) as i32));
        return;
    }
    if (!(!(((*(mlme_priv)).connect_info).hlp_ie).is_null())) {
        ((*(mlme_priv)).connect_info).hlp_ie = ((__qdf_mem_malloc((((2048 as i32)) as u64), ((b"cm_update_hlp_info\0".as_ptr()) as *const u8), (((83 as i32)) as u32))) as *mut u8);
        if (!(!(((*(mlme_priv)).connect_info).hlp_ie).is_null())) {
            return;
        }
    }
    qdf_mem_copy((((((*(mlme_priv)).connect_info).hlp_ie).wrapping_offset((((*(mlme_priv)).connect_info).hlp_ie_len) as isize)) as *mut core::ffi::c_void), ((gen_ie) as *const core::ffi::c_void), ((len) as u32));
    { let __lp = ((&raw mut ((*(mlme_priv)).connect_info).hlp_ie_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((len) as u32)); *__lp = __nv; __nv };
    __qdf_trace_noop((((104 as i32)) as u32), ((b"hlp_ie_len %d len %d\0".as_ptr()) as *const u8), ((*(mlme_priv)).connect_info).hlp_ie_len, ((len) as i32));
}

// source line 96
unsafe extern "C" fn wlan_cm_is_vdev_id_roam_reassoc_state(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return wlan_cm_is_vdev_roam_reassoc_state(vdev);
}

// source line 102
unsafe extern "C" fn wlan_cm_disconnect_on_wait_key_timeout(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    mlo_disconnect(vdev, (((8 as i32)) as u32), (((65526 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_wait_for_key_time_out_handler(mut data: *mut core::ffi::c_void) {
    let mut vdev_id: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut wait_key_timer: *mut wait_for_key_timer = ((data) as *mut wait_for_key_timer);
    vdev = (*(wait_key_timer)).vdev;
    vdev_id = ((*(vdev)).vdev_objmgr).vdev_id;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc obj is NULL for vdev id %d\0".as_ptr()) as *const u8), ((b"cm_wait_for_key_time_out_handler\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_wait_for_key_time_out_handler\0".as_ptr()) as *const u8), (((126 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc mlme obj is NULL for vdev id %d\0".as_ptr()) as *const u8), ((b"cm_wait_for_key_time_out_handler\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    if cm_csr_is_ss_wait_for_key(vdev_id) {
        cm_csr_set_ss_none(vdev_id);
        if wlan_cm_is_vdev_id_roam_reassoc_state(vdev) {
            (((*(mlme_obj)).cfg).timeouts).heart_beat_threshold = (((40 as i32)) as u32);
        }
        wlan_cm_disconnect_on_wait_key_timeout(psoc, vdev);
    }
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_start_wait_for_key_timer(mut vdev: *mut wlan_objmgr_vdev, mut interval: u32) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut vdev_mlme: *mut vdev_mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev priv mlme obj is NULL\0".as_ptr()) as *const u8), ((b"cm_start_wait_for_key_timer\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_id = ((*(vdev)).vdev_objmgr).vdev_id;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc obj is NULL for vdev id %d\0".as_ptr()) as *const u8), ((b"cm_start_wait_for_key_timer\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_start_wait_for_key_timer\0".as_ptr()) as *const u8), (((163 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc mlme obj is NULL for vdev id %d\0".as_ptr()) as *const u8), ((b"cm_start_wait_for_key_timer\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    if wlan_cm_is_vdev_id_roam_reassoc_state(vdev) {
        (((*(mlme_obj)).cfg).timeouts).heart_beat_threshold = (0 as u32);
    }
    return qdf_mc_timer_start((((&raw mut ((*((*(vdev_mlme)).ext_vdev_ptr)).wait_key_timer).timer)) as *mut qdf_mc_timer_s), { let __a: u32 = interval; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
}

// source line 176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_stop_wait_for_key_timer(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    '__lbl_end: {
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL for vdev id %d\0".as_ptr()) as *const u8), ((b"cm_stop_wait_for_key_timer\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return;
        }
        vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
        if (!(!(vdev_mlme).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev priv mlme obj is NULL\0".as_ptr()) as *const u8), ((b"cm_stop_wait_for_key_timer\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_stop_wait_for_key_timer\0".as_ptr()) as *const u8), (((194 as i32)) as u32));
        if (!(!(mlme_obj).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc mlme obj is NULL for vdev id %d\0".as_ptr()) as *const u8), ((b"cm_stop_wait_for_key_timer\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_end;
        }
        if wlan_cm_is_vdev_id_roam_reassoc_state(vdev) {
            (((*(mlme_obj)).cfg).timeouts).heart_beat_threshold = (((40 as i32)) as u32);
        }
        qdf_mc_timer_stop((((&raw mut ((*((*(vdev_mlme)).ext_vdev_ptr)).wait_key_timer).timer)) as *mut qdf_mc_timer_s));
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_update_wait_for_key_timer(mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8, mut interval: u32) {
    cm_csr_set_ss_wait_for_key(vdev_id);
    if (((0 as u32)) != (cm_start_wait_for_key_timer(vdev, interval))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed wait for key timer start\0".as_ptr()) as *const u8), ((b"cm_update_wait_for_key_timer\0".as_ptr()) as *const u8));
        cm_csr_set_ss_none(vdev_id);
    }
}

// source line 221
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_update_prev_ap_ie(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut len: u32, mut bcn_ptr: *mut u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut bcn_ie: *mut element_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut element_info);
    '__lbl_end: {
        if (((!((len) != 0))) || ((!(!(bcn_ptr).is_null())))) {
            return;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL for vdev id %d\0".as_ptr()) as *const u8), ((b"cm_update_prev_ap_ie\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return;
        }
        rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_update_prev_ap_ie\0".as_ptr()) as *const u8), (((237 as i32)) as u32));
        if (!(!(rso_cfg).is_null())) {
            break '__lbl_end;
        }
        bcn_ie = (((&raw mut (*(rso_cfg)).prev_ap_bcn_ie)) as *mut element_info);
        if !((*(bcn_ie)).ptr).is_null() {
            __qdf_mem_free((((*(bcn_ie)).ptr) as *mut core::ffi::c_void));
            (*(bcn_ie)).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            (*(bcn_ie)).len = (0 as u32);
        }
        (*(bcn_ie)).ptr = ((__qdf_mem_malloc(((len) as u64), ((b"cm_update_prev_ap_ie\0".as_ptr()) as *const u8), (((247 as i32)) as u32))) as *mut u8);
        if (!(!((*(bcn_ie)).ptr).is_null())) {
            (*(bcn_ie)).len = (0 as u32);
            break '__lbl_end;
        }
        qdf_mem_copy((((*(bcn_ie)).ptr) as *mut core::ffi::c_void), ((bcn_ptr) as *const core::ffi::c_void), len);
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_rssi_snr_by_bssid(mut pdev: *mut wlan_objmgr_pdev, mut bssid: *mut qdf_mac_addr, mut rssi: *mut i8, mut snr: *mut i8) -> u32 {
    let mut scan_filter: *mut scan_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
    let mut list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut first_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
        first_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
        status = (0 as u32);
        if !(snr).is_null() {
            (*(snr)) = (0 as i8);
        }
        if !(rssi).is_null() {
            (*(rssi)) = (0 as i8);
        }
        scan_filter = ((__qdf_mem_malloc((728u64), ((b"cm_get_rssi_snr_by_bssid\0".as_ptr()) as *const u8), (((271 as i32)) as u32))) as *mut scan_filter);
        if (!(!(scan_filter).is_null())) {
            return (((2 as i32)) as u32);
        }
        (*(scan_filter)).num_of_bssid = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(scan_filter)).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((bssid) as *const core::ffi::c_void), (((6u64)) as u32));
        scan_filter::__bf_set_ignore_auth_enc_type(((scan_filter) as *mut scan_filter), (((1 as i32)) as u16));
        list = wlan_scan_get_result(pdev, scan_filter);
        __qdf_mem_free(((scan_filter) as *mut core::ffi::c_void));
        if (((!(!(list).is_null()))) || (((!(list).is_null()) && ((!((qdf_list_size(list)) != 0)))))) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"scan list empty\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_error;
        }
        qdf_list_peek_front(list, (((((&raw mut (first_node))) as *mut *mut scan_cache_node)) as *mut *mut list_head));
        if ((!(first_node).is_null()) && (!((*(first_node)).entry).is_null())) {
            if !(rssi).is_null() {
                (*(rssi)) = (*((*(first_node)).entry)).rssi_raw;
            }
            if !(snr).is_null() {
                (*(snr)) = (((*((*(first_node)).entry)).snr) as i8);
            }
        }
    } // label: error
    if !(list).is_null() {
        wlan_scan_purge_results(list);
    }
    return status;
    0 as u32
}

// source line 306
unsafe extern "C" fn cm_diag_get_eht_dot11_mode_str(mut dot11mode: u32) -> *const u8 {
    match ((dot11mode) as i128) {
        12 => '__kf_sw_1: {
            return ((b"DOT11_MODE_11BE\0".as_ptr()) as *const u8);
        },
        13 => '__kf_sw_1: {
            return ((b"DOT11_MODE_11BE_ONLY\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 317
unsafe extern "C" fn cm_diag_get_320_ch_width_str(mut ch_width: u8) -> *const u8 {
    match ((((ch_width) as i32)) as i128) {
        7 => '__kf_sw_1: {
            return ((b"BW_320MHZ\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 338
unsafe extern "C" fn cm_diag_get_ch_width_str(mut ch_width: u8) -> *const u8 {
    match ((((ch_width) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return ((b"BW_20MHZ\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"BW_40MHZ\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"BW_80MHZ\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"BW_160MHZ\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"BW_80P80MHZ\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"BW_5MHZ\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"BW_10MHZ\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return cm_diag_get_320_ch_width_str(ch_width);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 353
unsafe extern "C" fn cm_diag_get_dot11_mode_str(mut dot11mode: u32) -> *const u8 {
    match ((dot11mode) as i128) {
        9 => '__kf_sw_1: {
            return ((b"DOT11_MODE_AUTO\0".as_ptr()) as *const u8);
        },
        0 => '__kf_sw_1: {
            return ((b"DOT11_MODE_ABG\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"DOT11_MODE_11A\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"DOT11_MODE_11B\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"DOT11_MODE_11G\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"DOT11_MODE_11N\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"DOT11_MODE_11AC\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"DOT11_MODE_11G_ONLY\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"DOT11_MODE_11N_ONLY\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"DOT11_MODE_11AC_ONLY\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"DOT11_MODE_11AX\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"DOT11_MODE_11AX_ONLY\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return cm_diag_get_eht_dot11_mode_str(dot11mode);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 373
unsafe extern "C" fn cm_diag_get_encr_type_str(mut encr_type: u8) -> *const u8 {
    match ((((encr_type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return ((b"ENC_MODE_OPEN\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"ENC_MODE_WEP40\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"ENC_MODE_WEP104\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"ENC_MODE_TKIP\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"ENC_MODE_AES\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"ENC_MODE_AES_GCMP\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"ENC_MODE_AES_GCMP_256\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"ENC_MODE_SMS4\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 389
unsafe extern "C" fn cm_diag_get_akm_str(mut auth_type: u32, mut akm: u32) -> *const u8 {
    if ((auth_type) == ((0 as u32))) {
        return ((b"Open\0".as_ptr()) as *const u8);
    } else {
        if ((auth_type) == ((((1 as i32)) as u32))) {
            return ((b"Shared Key\0".as_ptr()) as *const u8);
        } else {
            if (((akm) & ((((2097152 as i32)) as u32)))) != 0 {
                return ((b"FT-FILS-SHA384\0".as_ptr()) as *const u8);
            } else {
                if (((akm) & ((((1048576 as i32)) as u32)))) != 0 {
                    return ((b"FT-FILS-SHA256\0".as_ptr()) as *const u8);
                } else {
                    if (((akm) & ((((524288 as i32)) as u32)))) != 0 {
                        return ((b"FILS-SHA384\0".as_ptr()) as *const u8);
                    } else {
                        if (((akm) & ((((262144 as i32)) as u32)))) != 0 {
                            return ((b"FILS-SHA256\0".as_ptr()) as *const u8);
                        } else {
                            if (((akm) & ((((268435456 as i32)) as u32)))) != 0 {
                                return ((b"FT-SAE-EXT-KEY\0".as_ptr()) as *const u8);
                            } else {
                                if (((akm) & ((((2048 as i32)) as u32)))) != 0 {
                                    return ((b"FT-SAE\0".as_ptr()) as *const u8);
                                } else {
                                    if (((akm) & ((((134217728 as i32)) as u32)))) != 0 {
                                        return ((b"SAE-EXT-KEY\0".as_ptr()) as *const u8);
                                    } else {
                                        if (((akm) & ((((1024 as i32)) as u32)))) != 0 {
                                            return ((b"SAE\0".as_ptr()) as *const u8);
                                        } else {
                                            if (((akm) & ((((8388608 as i32)) as u32)))) != 0 {
                                                return ((b"DPP\0".as_ptr()) as *const u8);
                                            } else {
                                                if (((akm) & ((((32768 as i32)) as u32)))) != 0 {
                                                    return ((b"OSEN\0".as_ptr()) as *const u8);
                                                } else {
                                                    if (((akm) & ((((4194304 as i32)) as u32)))) != 0 {
                                                        return ((b"OWE\0".as_ptr()) as *const u8);
                                                    } else {
                                                        if (((akm) & ((((32 as i32)) as u32)))) != 0 {
                                                            return ((b"FT-802.1x\0".as_ptr()) as *const u8);
                                                        } else {
                                                            if (((akm) & ((((64 as i32)) as u32)))) != 0 {
                                                                return ((b"FT-PSK\0".as_ptr()) as *const u8);
                                                            } else {
                                                                if (((akm) & ((((1 as i32)) as u32)))) != 0 {
                                                                    return ((b"EAP 802.1x\0".as_ptr()) as *const u8);
                                                                } else {
                                                                    if (((akm) & ((((2 as i32)) as u32)))) != 0 {
                                                                        return ((b"WPA2-PSK\0".as_ptr()) as *const u8);
                                                                    } else {
                                                                        if (((akm) & ((((16384 as i32)) as u32)))) != 0 {
                                                                            return ((b"RSN-CCKM\0".as_ptr()) as *const u8);
                                                                        } else {
                                                                            if (((akm) & ((((256 as i32)) as u32)))) != 0 {
                                                                                return ((b"PSK-SHA256\0".as_ptr()) as *const u8);
                                                                            } else {
                                                                                if (((akm) & ((((128 as i32)) as u32)))) != 0 {
                                                                                    return ((b"EAP 802.1x-SHA256\0".as_ptr()) as *const u8);
                                                                                } else {
                                                                                    if (((akm) & ((((65536 as i32)) as u32)))) != 0 {
                                                                                        return ((b"EAP Suite-B SHA256\0".as_ptr()) as *const u8);
                                                                                    } else {
                                                                                        if (((akm) & ((((131072 as i32)) as u32)))) != 0 {
                                                                                            return ((b"EAP Suite-B SHA384\0".as_ptr()) as *const u8);
                                                                                        } else {
                                                                                            if (((akm) & ((((16777216 as i32)) as u32)))) != 0 {
                                                                                                return ((b"FT-Suite-B SHA384\0".as_ptr()) as *const u8);
                                                                                            } else {
                                                                                                if (((akm) & ((((1 as i32)) as u32)))) != 0 {
                                                                                                    return ((b"WPA\0".as_ptr()) as *const u8);
                                                                                                } else {
                                                                                                    if (((akm) & ((((2 as i32)) as u32)))) != 0 {
                                                                                                        return ((b"WPA-PSK\0".as_ptr()) as *const u8);
                                                                                                    } else {
                                                                                                        if (((akm) & ((((16384 as i32)) as u32)))) != 0 {
                                                                                                            return ((b"WPA-CCKM\0".as_ptr()) as *const u8);
                                                                                                        } else {
                                                                                                            if (((akm) & ((((16 as i32)) as u32)))) != 0 {
                                                                                                                return ((b"WPA-NONE\0".as_ptr()) as *const u8);
                                                                                                            } else {
                                                                                                                if (((akm) & ((((8192 as i32)) as u32)))) != 0 {
                                                                                                                    return ((b"WAPI-CERT\0".as_ptr()) as *const u8);
                                                                                                                } else {
                                                                                                                    if (((akm) & ((((4096 as i32)) as u32)))) != 0 {
                                                                                                                        return ((b"WAPI-PSK\0".as_ptr()) as *const u8);
                                                                                                                    } else {
                                                                                                                        return ((b"NONE\0".as_ptr()) as *const u8);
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
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 456
unsafe extern "C" fn cm_diag_eht_dot11_mode_from_phy_mode(mut phymode: u32) -> u32 {
    if ({ let mut mode: u32 = phymode;
((((((((((((((((((((((mode) == ((((31 as i32)) as u32)))) || (((mode) == ((((32 as i32)) as u32)))))) || (((mode) == ((((33 as i32)) as u32)))))) || (((mode) == ((((36 as i32)) as u32)))))) || (((mode) == ((((34 as i32)) as u32)))))) || (((mode) == ((((35 as i32)) as u32)))))) || (((mode) == ((((37 as i32)) as u32)))))) || (((mode) == ((((38 as i32)) as u32)))))) || (((mode) == ((((39 as i32)) as u32)))))) || (((mode) == ((((40 as i32)) as u32)))))) as i32) }) != 0 {
        return (((12 as i32)) as u32);
    } else {
        return (((255 as i32)) as u32);
    }
    0 as u32
}

// source line 465
unsafe extern "C" fn cm_get_diag_eht_320_ch_width(mut ch_width: u32) -> u32 {
    if ((ch_width) == ((((7 as i32)) as u32))) {
        return (((7 as i32)) as u32);
    } else {
        return (((255 as i32)) as u32);
    }
    0 as u32
}

// source line 487
unsafe extern "C" fn cm_diag_dot11_mode_from_phy_mode(mut phymode: u32) -> u32 {
    match ((phymode) as i128) {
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
            return (((6 as i32)) as u32);
        },
        0 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            if ({ let mut mode: u32 = phymode;
((((((((((((((mode) == ((((5 as i32)) as u32)))) || (((mode) == ((((6 as i32)) as u32)))))) || (((mode) == ((((7 as i32)) as u32)))))) || (((mode) == ((((8 as i32)) as u32)))))) || (((mode) == ((((9 as i32)) as u32)))))) || (((mode) == ((((10 as i32)) as u32)))))) as i32) }) != 0 {
                return (((4 as i32)) as u32);
            } else {
                if ({ let mut mode: u32 = phymode;
((((((((((((((((((((((mode) == ((((11 as i32)) as u32)))) || (((mode) == ((((12 as i32)) as u32)))))) || (((mode) == ((((13 as i32)) as u32)))))) || (((mode) == ((((14 as i32)) as u32)))))) || (((mode) == ((((15 as i32)) as u32)))))) || (((mode) == ((((16 as i32)) as u32)))))) || (((mode) == ((((17 as i32)) as u32)))))) || (((mode) == ((((18 as i32)) as u32)))))) || (((mode) == ((((19 as i32)) as u32)))))) || (((mode) == ((((20 as i32)) as u32)))))) as i32) }) != 0 {
                    return (((5 as i32)) as u32);
                } else {
                    if ({ let mut mode: u32 = phymode;
((((((((((((((((((((((mode) == ((((21 as i32)) as u32)))) || (((mode) == ((((22 as i32)) as u32)))))) || (((mode) == ((((23 as i32)) as u32)))))) || (((mode) == ((((26 as i32)) as u32)))))) || (((mode) == ((((24 as i32)) as u32)))))) || (((mode) == ((((25 as i32)) as u32)))))) || (((mode) == ((((27 as i32)) as u32)))))) || (((mode) == ((((28 as i32)) as u32)))))) || (((mode) == ((((29 as i32)) as u32)))))) || (((mode) == ((((30 as i32)) as u32)))))) as i32) }) != 0 {
                        return (((10 as i32)) as u32);
                    } else {
                        return cm_diag_eht_dot11_mode_from_phy_mode(phymode);
                    }
                }
            }
        },
    }
    0 as u32
}

// source line 512
unsafe extern "C" fn cm_get_diag_ch_width(mut ch_width: u32) -> u32 {
    match ((ch_width) as i128) {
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
            return cm_get_diag_eht_320_ch_width(ch_width);
        },
    }
    0 as u32
}

// source line 534
unsafe extern "C" fn cm_get_diag_persona(mut persona: u32) -> u32 {
    match ((persona) as i128) {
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
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        12 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        13 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        14 => '__kf_sw_1: {
            return (((14 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((255 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 570
unsafe extern "C" fn cm_get_diag_enc_type(mut cipherset: u32) -> u32 {
    let mut n: u32 = (0 as u32);
    if (!((cipherset) != 0)) {
        return n;
    }
    if (((cipherset) & ((((1024 as i32)) as u32)))) != 0 {
        n = (((6 as i32)) as u32);
    } else {
        if (((cipherset) & ((((512 as i32)) as u32)))) != 0 {
            n = (((5 as i32)) as u32);
        } else {
            if (((((((((((((((cipherset) & ((((8 as i32)) as u32)))) != 0) || ((((cipherset) & ((((4 as i32)) as u32)))) != 0))) || ((((cipherset) & ((((128 as i32)) as u32)))) != 0))) || ((((cipherset) & ((((64 as i32)) as u32)))) != 0))) || ((((cipherset) & ((((256 as i32)) as u32)))) != 0))) || ((((cipherset) & ((((2048 as i32)) as u32)))) != 0))) || ((((cipherset) & ((((4096 as i32)) as u32)))) != 0)) {
                n = (((4 as i32)) as u32);
            } else {
                if (((cipherset) & ((((2 as i32)) as u32)))) != 0 {
                    n = (((3 as i32)) as u32);
                } else {
                    if (((((cipherset) & ((((8192 as i32)) as u32)))) != 0) || ((((cipherset) & ((((16 as i32)) as u32)))) != 0)) {
                        n = (((7 as i32)) as u32);
                    } else {
                        if (((cipherset) & ((((1 as i32)) as u32)))) != 0 {
                            n = (((1 as i32)) as u32);
                        } else {
                            if (((cipherset) & ((((32768 as i32)) as u32)))) != 0 {
                                n = (((1 as i32)) as u32);
                            } else {
                                if (((cipherset) & ((((65536 as i32)) as u32)))) != 0 {
                                    n = (((2 as i32)) as u32);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return n;
}

// source line 604
unsafe extern "C" fn cm_diag_fill_rsn_auth_type(mut auth_type: *mut u8, mut akm: u32) {
    if (((((((((((((akm) & ((((32 as i32)) as u32)))) != 0) || ((((akm) & ((((1 as i32)) as u32)))) != 0))) || ((((akm) & ((((128 as i32)) as u32)))) != 0))) || ((((akm) & ((((65536 as i32)) as u32)))) != 0))) || ((((akm) & ((((131072 as i32)) as u32)))) != 0))) || ((((akm) & ((((16777216 as i32)) as u32)))) != 0)) {
        (*(auth_type)) = (((4 as i32)) as u8);
    } else {
        (*(auth_type)) = (((5 as i32)) as u8);
    }
}

// source line 617
unsafe extern "C" fn cm_diag_fill_wpa_auth_type(mut auth_type: *mut u8, mut akm: u32) {
    if (((akm) & ((((1 as i32)) as u32)))) != 0 {
        (*(auth_type)) = (((2 as i32)) as u8);
    } else {
        (*(auth_type)) = (((3 as i32)) as u8);
    }
}

// source line 626
unsafe extern "C" fn cm_diag_fill_wapi_auth_type(mut auth_type: *mut u8, mut akm: u32) {
    if (((akm) & ((((8192 as i32)) as u32)))) != 0 {
        (*(auth_type)) = (((6 as i32)) as u8);
    } else {
        (*(auth_type)) = (((7 as i32)) as u8);
    }
}

// source line 635
unsafe extern "C" fn cm_diag_get_auth_type(mut auth_type: *mut u8, mut authmodeset: u32, mut akm: u32, mut ucastcipherset: u32) {
    if (!((authmodeset) != 0)) {
        (*(auth_type)) = (0 as u8);
        return;
    }
    if (((((authmodeset) & ((((1 as i32)) as u32)))) != 0) || ((((authmodeset) & ((((2 as i32)) as u32)))) != 0)) {
        (*(auth_type)) = (0 as u8);
        return;
    }
    if (((authmodeset) & ((((16 as i32)) as u32)))) != 0 {
        if (((((((ucastcipherset) & ((((1 as i32)) as u32)))) != 0) || ((((ucastcipherset) & ((((32768 as i32)) as u32)))) != 0))) || ((((ucastcipherset) & ((((65536 as i32)) as u32)))) != 0)) {
            (*(auth_type)) = (((1 as i32)) as u8);
        } else {
            (*(auth_type)) = (0 as u8);
        }
        return;
    }
    if (((authmodeset) & ((((4 as i32)) as u32)))) != 0 {
        (*(auth_type)) = (((1 as i32)) as u8);
        return;
    }
    if (((((((((((authmodeset) & ((((8 as i32)) as u32)))) != 0) || ((((authmodeset) & ((((64 as i32)) as u32)))) != 0))) || ((((authmodeset) & ((((128 as i32)) as u32)))) != 0))) || ((((authmodeset) & ((((512 as i32)) as u32)))) != 0))) || ((((authmodeset) & ((((1024 as i32)) as u32)))) != 0)) {
        cm_diag_fill_rsn_auth_type(auth_type, akm);
        return;
    }
    if (((authmodeset) & ((((32 as i32)) as u32)))) != 0 {
        cm_diag_fill_wpa_auth_type(auth_type, akm);
        return;
    }
    if (((authmodeset) & ((((256 as i32)) as u32)))) != 0 {
        cm_diag_fill_wapi_auth_type(auth_type, akm);
        return;
    }
    (*(auth_type)) = (0 as u8);
}

// source line 689
unsafe extern "C" fn cm_connect_success_diag(mut mlme_obj: *mut wlan_mlme_psoc_ext_obj, mut stats: *mut host_event_wlan_connection_stats) {
    let mut connect_status: host_event_wlan_status_payload_type = core::mem::zeroed::<host_event_wlan_status_payload_type>();
    qdf_mem_zero((((((&raw mut (connect_status))) as *mut host_event_wlan_status_payload_type)) as *mut core::ffi::c_void), (((41u64)) as u32));
    (connect_status).eventId = (0 as u8);
    (connect_status).bssType = (0 as u8);
    (((*(mlme_obj)).cfg).sta).current_rssi = ((core::ptr::read_unaligned(((&raw mut (*(stats)).rssi)) as *const i8)) as u8);
    (connect_status).qosCapability = core::ptr::read_unaligned(((&raw mut (*(stats)).qos_capability)) as *const u8);
    (connect_status).authType = core::ptr::read_unaligned(((&raw mut (*(stats)).auth_type)) as *const u8);
    (connect_status).encryptionType = core::ptr::read_unaligned(((&raw mut (*(stats)).encryption_type)) as *const u8);
    qdf_mem_copy((((((&raw mut (connect_status).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(stats)).ssid)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(stats)).ssid_len)) as *const u8)) as u32));
    (connect_status).reason = (0 as u8);
    qdf_mem_copy((((((&raw mut (((*(mlme_obj)).cfg).sta).event_payload)) as *mut host_event_wlan_status_payload_type)) as *mut core::ffi::c_void), (((((&raw mut (connect_status))) as *mut host_event_wlan_status_payload_type)) as *const core::ffi::c_void), (((41u64)) as u32));
    {
        host_diag_event_report_payload((((2739 as i32)) as u16), (((41u64)) as u16), (((((&raw mut (connect_status))) as *mut host_event_wlan_status_payload_type)) as *mut core::ffi::c_void));
    }
}

// source line 713
unsafe extern "C" fn cm_print_mlo_info(mut vdev: *mut wlan_objmgr_vdev) {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut mld_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        return;
    }
    mld_addr = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr);
    peer = wlan_vdev_get_bsspeer(vdev);
    if (!(!(peer).is_null())) {
        return;
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"self_mld_addr:%pM link_id:%d\0".as_ptr()) as *const u8), (((&raw mut (*(mld_addr)).bytes)) as *mut u8), ((wlan_vdev_get_link_id(vdev)) as i32));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"peer_mld_mac:%pM\0".as_ptr()) as *const u8), (((&raw mut (*(peer)).mldaddr)) as *mut u8));
}

// source line 738
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_connect_info(mut vdev: *mut wlan_objmgr_vdev, mut connect_success: bool, mut bssid: *mut qdf_mac_addr, mut ssid: *mut wlan_ssid, mut freq: u32) {
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut max_supported_nss: u8 = 0 as u8;
    let mut opmode: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut ch_width: u32 = (0 as u32);
    let mut phy_mode: u32 = (0 as u32);
    let mut conn_stats: host_event_wlan_connection_stats = core::mem::zeroed::<host_event_wlan_connection_stats>();
    if (((!(!(ssid).is_null()))) || ((!(!(bssid).is_null())))) {
        return;
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_connect_info\0".as_ptr()) as *const u8), (((764 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    qdf_mem_zero((((((&raw mut (conn_stats))) as *mut host_event_wlan_connection_stats)) as *mut core::ffi::c_void), (((60u64)) as u32));
    qdf_mem_copy((((((&raw mut (conn_stats).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(bssid)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (conn_stats).ssid_len)) as *mut u8, (*(ssid)).length);
    if ((((core::ptr::read_unaligned(((&raw mut (conn_stats).ssid_len)) as *const u8)) as i32)) > ((32 as i32))) {
        core::ptr::write_unaligned(((&raw mut (conn_stats).ssid_len)) as *mut u8, (((32 as i32)) as u8));
    }
    qdf_mem_copy((((((&raw mut (conn_stats).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(ssid)).ssid)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (conn_stats).ssid_len)) as *const u8)) as u32));
    cm_get_rssi_snr_by_bssid(pdev, bssid, (((&raw mut (conn_stats).rssi)) as *mut i8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i8));
    core::ptr::write_unaligned(((&raw mut (conn_stats).est_link_speed)) as *mut u32, (0 as u32));
    des_chan = wlan_vdev_mlme_get_des_chan(vdev);
    wlan_mlme_get_sta_ch_width(vdev, (((&raw mut (ch_width))) as *mut u32), (((&raw mut (phy_mode))) as *mut u32));
    core::ptr::write_unaligned(((&raw mut (conn_stats).chnl_bw)) as *mut u8, ((cm_get_diag_ch_width(ch_width)) as u8));
    if ((phy_mode) == ((0 as u32))) {
        phy_mode = (*(des_chan)).ch_phymode;
    }
    core::ptr::write_unaligned(((&raw mut (conn_stats).dot11mode)) as *mut u8, ((cm_diag_dot11_mode_from_phy_mode(phy_mode)) as u8));
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    core::ptr::write_unaligned(((&raw mut (conn_stats).bss_type)) as *mut u8, ((cm_get_diag_persona(opmode)) as u8));
    if (freq) != 0 {
        core::ptr::write_unaligned(((&raw mut (conn_stats).operating_channel)) as *mut u8, wlan_reg_freq_to_chan(pdev, freq));
    }
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"cm_connect_info\0".as_ptr()) as *const u8));
        return;
    }
    core::ptr::write_unaligned(((&raw mut (conn_stats).qos_capability)) as *mut u8, ((((*((*(vdev_mlme)).ext_vdev_ptr)).connect_info).qos_enabled) as u8));
    crypto_params = wlan_crypto_vdev_get_crypto_params(vdev);
    if (!(!(crypto_params).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto params is null\0".as_ptr()) as *const u8), ((b"cm_connect_info\0".as_ptr()) as *const u8));
        return;
    }
    cm_diag_get_auth_type((((&raw mut (conn_stats).auth_type)) as *mut u8), (*(crypto_params)).authmodeset, (*(crypto_params)).key_mgmt, (*(crypto_params)).ucastcipherset);
    core::ptr::write_unaligned(((&raw mut (conn_stats).encryption_type)) as *mut u8, ((cm_get_diag_enc_type((*(crypto_params)).ucastcipherset)) as u8));
    core::ptr::write_unaligned(((&raw mut (conn_stats).result_code)) as *mut u16, ((connect_success) as u16));
    core::ptr::write_unaligned(((&raw mut (conn_stats).reason_code)) as *mut u16, (0 as u16));
    core::ptr::write_unaligned(((&raw mut (conn_stats).op_freq)) as *mut u32, freq);
    max_supported_nss = (((if (((((((*(mlme_obj)).cfg).vht_caps).vht_cap_info).enable2x2) as i32)) != 0 { (2 as i32) } else { (1 as i32) })) as u8);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"+---------CONNECTION INFO START------------+\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"VDEV-ID: %d self_mac:%pM\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), wlan_vdev_mlme_get_macaddr(vdev));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"ssid: %.*s bssid: %pM RSSI: %d dBm\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (conn_stats).ssid_len)) as *const u8)) as i32), (((&raw mut (conn_stats).ssid)) as *mut u8), (((&raw mut (conn_stats).bssid)) as *mut u8), ((core::ptr::read_unaligned(((&raw mut (conn_stats).rssi)) as *const i8)) as i32));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Channel Freq: %d channel_bw: %s dot11Mode: %s\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (conn_stats).op_freq)) as *const u32), cm_diag_get_ch_width_str(core::ptr::read_unaligned(((&raw mut (conn_stats).chnl_bw)) as *const u8)), cm_diag_get_dot11_mode_str(((core::ptr::read_unaligned(((&raw mut (conn_stats).dot11mode)) as *const u8)) as u32)));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"AKM: %s Encry-type: %s\0".as_ptr()) as *const u8), cm_diag_get_akm_str(((core::ptr::read_unaligned(((&raw mut (conn_stats).auth_type)) as *const u8)) as u32), (*(crypto_params)).key_mgmt), cm_diag_get_encr_type_str(core::ptr::read_unaligned(((&raw mut (conn_stats).encryption_type)) as *const u8)));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"DUT_NSS: %d | Intersected NSS:%d\0".as_ptr()) as *const u8), ((max_supported_nss) as i32), ((wlan_vdev_mlme_get_nss(vdev)) as i32));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Qos enable: %d | Associated: %s\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (conn_stats).qos_capability)) as *const u8)) as i32), (if (((core::ptr::read_unaligned(((&raw mut (conn_stats).result_code)) as *const u16)) as i32)) != 0 { ((b"yes\0".as_ptr()) as *mut u8) } else { ((b"no\0".as_ptr()) as *mut u8) }));
    cm_print_mlo_info(vdev);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"+---------CONNECTION INFO END------------+\0".as_ptr()) as *const u8));
    {
        host_diag_event_report_payload((((3158 as i32)) as u16), (((60u64)) as u16), (((((&raw mut (conn_stats))) as *mut host_event_wlan_connection_stats)) as *mut core::ffi::c_void));
    }
    if (!(connect_success)) {
        return;
    }
    cm_connect_success_diag(mlme_obj, (((&raw mut (conn_stats))) as *mut host_event_wlan_connection_stats));
}

// source line 858
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_diag_get_auth_enc_type_vdev_id(mut psoc: *mut wlan_objmgr_psoc, mut auth_type: *mut u8, mut ucast_cipher: *mut u8, mut mcast_cipher: *mut u8, mut vdev_id: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"cm_diag_get_auth_enc_type_vdev_id\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    crypto_params = wlan_crypto_vdev_get_crypto_params(vdev);
    if (!(!(crypto_params).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto params is null\0".as_ptr()) as *const u8), ((b"cm_diag_get_auth_enc_type_vdev_id\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return;
    }
    if !(auth_type).is_null() {
        cm_diag_get_auth_type(auth_type, (*(crypto_params)).authmodeset, (*(crypto_params)).key_mgmt, (*(crypto_params)).ucastcipherset);
    }
    if !(ucast_cipher).is_null() {
        (*(ucast_cipher)) = ((cm_get_diag_enc_type((*(crypto_params)).ucastcipherset)) as u8);
    }
    if !(mcast_cipher).is_null() {
        (*(mcast_cipher)) = ((cm_get_diag_enc_type((*(crypto_params)).ucastcipherset)) as u8);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 1050
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_connect_start_ind(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_connect_req) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut src_cfg: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    if (((!(!(vdev).is_null()))) || ((!(!(req).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev or req is NULL\0".as_ptr()) as *const u8), ((b"cm_connect_start_ind\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d psoc not found\0".as_ptr()) as *const u8), ((b"cm_connect_start_ind\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    if (((!(wlan_dp_is_local_pkt_capture_active(psoc)))) && ((((policy_mgr_is_sta_mon_concurrency(psoc)) as i32)) != 0)) {
        return (((11 as i32)) as u32);
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_connect_start_ind\0".as_ptr()) as *const u8), (((1072 as i32)) as u32));
    if !(rso_cfg).is_null() {
        let mut rso_user_mfp: u8 = 0 as u8;
        ((*(rso_cfg)).orig_sec_info).rsn_caps = ((*(req)).crypto).rsn_caps;
        ((*(rso_cfg)).orig_sec_info).authmodeset = ((*(req)).crypto).auth_type;
        ((*(rso_cfg)).orig_sec_info).ucastcipherset = ((*(req)).crypto).ciphers_pairwise;
        ((*(rso_cfg)).orig_sec_info).mcastcipherset = ((*(req)).crypto).group_cipher;
        ((*(rso_cfg)).orig_sec_info).key_mgmt = ((*(req)).crypto).akm_suites;
        ((*(rso_cfg)).tried_candidate_freq_list).num_chan = (0 as u8);
        rso_user_mfp = ((*(req)).crypto).user_mfp;
        if ((((rso_user_mfp) as i32)) == ((64 as i32))) {
            rso_user_mfp = (((192 as i32)) as u8);
        }
        (*(rso_cfg)).rso_rsn_caps = ((((((((*(req)).crypto).rsn_caps) as i32)) & ((!((192 as i32)))))) as u16);
        (*(rso_cfg)).rso_rsn_caps = (((((((*(rso_cfg)).rso_rsn_caps) as i32)) | (((rso_user_mfp) as i32)))) as u16);
    }
    if !(wlan_get_vendor_ie_ptr_from_oui(((b"Po\xef\xbf\xbd\x10\0".as_ptr()) as *const u8), (((4 as i32)) as u8), ((((*(req)).assoc_ie).ptr) as *const u8), ((((*(req)).assoc_ie).len) as u16))).is_null() {
        (src_cfg).bool_value = ((1 as i32)) != 0;
    }
    wlan_cm_roam_cfg_set_value(wlan_vdev_get_psoc(vdev), wlan_vdev_get_id(vdev), (((23 as i32)) as u32), (((&raw mut (src_cfg))) as *mut cm_roam_values_copy));
    if (((*(req)).source) != ((((16 as i32)) as u32))) {
        ml_nlink_conn_change_notify(psoc, wlan_vdev_get_id(vdev), (((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
    }
    return (0 as u32);
}

// source line 1120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_free_join_req(mut join_req: *mut cm_vdev_join_req) {
    if (!(!(join_req).is_null())) {
        return;
    }
    util_scan_free_cache_entry((*(join_req)).entry);
    (*(join_req)).entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    __qdf_mem_free(((((*(join_req)).assoc_ie).ptr) as *mut core::ffi::c_void));
    __qdf_mem_free(((((*(join_req)).scan_ie).ptr) as *mut core::ffi::c_void));
    ((*(join_req)).assoc_ie).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(join_req)).scan_ie).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    __qdf_mem_free(((join_req) as *mut core::ffi::c_void));
}

// source line 1134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_flush_join_req(mut msg: *mut scheduler_msg) -> u32 {
    let mut join_req: *mut cm_vdev_join_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_vdev_join_req);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msg or msg->bodyptr is NULL\0".as_ptr()) as *const u8), ((b"cm_flush_join_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    join_req = (((*(msg)).bodyptr) as *mut cm_vdev_join_req);
    cm_free_join_req(join_req);
    return (0 as u32);
}

// source line 1165
unsafe extern "C" fn set_partner_info_for_2link_sap(mut scan_entry: *mut scan_cache_entry, mut partner_info: *mut mlo_partner_info) {
}

// source line 1172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_ml_partner_info(mut psoc: *mut wlan_objmgr_psoc, mut conn_req: *mut cm_connect_req, mut mlo_support_link_num: u8) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = (0 as u8);
    let mut scan_entry: *mut scan_cache_entry = (*((*(conn_req)).cur_candidate)).entry;
    let mut partner_info: *mut mlo_partner_info = (((&raw mut ((*(conn_req)).req).ml_parnter_info)) as *mut mlo_partner_info);
    (*(partner_info)).num_partner_links = (0 as u8);
    if (!(!(((*(scan_entry)).ie_list).multi_link_bv).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!((((*(scan_entry)).ml_info).num_links) != 0)) {
        return (0 as u32);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"sta mlo support link num: %d\0".as_ptr()) as *const u8), ((mlo_support_link_num) as i32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(scan_entry)).ml_info).num_links) as i32)))) { break '__kf_loop_1; }
            __qdf_trace_noop((((104 as i32)) as u32), ((b"freq: %d, link id: %d is valid %d %pM\0".as_ptr()) as *const u8), ((((*((((&raw mut ((*(scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).freq) as i32), ((((*((((&raw mut ((*(scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).link_id) as i32), ((((*((((&raw mut ((*(scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).is_valid_link) as i32), (((&raw mut (((*((((&raw mut ((*(scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).link_addr).bytes)) as *mut u8));
            if (((((mlo_support_link_num) as i32)) != 0) && (((((j) as i32)) >= (((((mlo_support_link_num) as i32)).wrapping_sub((1 as i32))))))) {
                break '__kf_loop_1;
            }
            if (!(((*((((&raw mut ((*(scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).is_valid_link)) {
                continue '__kf_loop_1;
            }
            if (((policy_mgr_mode_specific_connection_count(psoc, (((7 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0) && ((!(policy_mgr_is_concurrency_allowed(psoc, (0 as u32), ((((*((((&raw mut ((*(scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).freq) as u32), (((3 as i32)) as u32), (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_pcl_list)))))) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"Concurrency not allowed for partner link freq: %d\0".as_ptr()) as *const u8), ((((*((((&raw mut ((*(scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).freq) as i32));
                continue '__kf_loop_1;
            }
            ((*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((j) as isize))).link_addr = ((*((((&raw mut ((*(scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).link_addr;
            ((*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((j) as isize))).link_id = ((*((((&raw mut ((*(scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).link_id;
            ((*((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((j) as isize))).chan_freq = ((*((((&raw mut ((*(scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).freq;
            { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
        }
    }
    (*(partner_info)).num_partner_links = j;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"sta and ap intersect num of partner link: %d\0".as_ptr()) as *const u8), ((j) as i32));
    set_partner_info_for_2link_sap(scan_entry, partner_info);
    return (0 as u32);
}

// source line 1241
unsafe extern "C" fn cm_copy_join_req_info_from_cm_connect_req(mut vdev: *mut wlan_objmgr_vdev, mut join_req: *mut cm_vdev_join_req, mut req: *mut wlan_cm_vdev_connect_req) {
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        return;
    }
    qdf_mem_copy((((((&raw mut (*(join_req)).partner_info)) as *mut mlo_partner_info)) as *mut core::ffi::c_void), (((((&raw mut (*(req)).ml_parnter_info)) as *mut mlo_partner_info)) as *const core::ffi::c_void), (((176u64)) as u32));
    if (!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))) {
        (*(join_req)).assoc_link_id = ((*((*(join_req)).entry)).ml_info).self_link_id;
        mlo_mgr_reset_ap_link_info(vdev);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Num of partner links %d assoc_link_id:%d\0".as_ptr()) as *const u8), ((((*(join_req)).partner_info).num_partner_links) as i32), (((*(join_req)).assoc_link_id) as i32));
}

// source line 1271
unsafe extern "C" fn cm_copy_join_params(mut vdev: *mut wlan_objmgr_vdev, mut join_req: *mut cm_vdev_join_req, mut req: *mut wlan_cm_vdev_connect_req) -> u32 {
    if (((*(req)).assoc_ie).len) != 0 {
        ((*(join_req)).assoc_ie).ptr = ((__qdf_mem_malloc(((((*(req)).assoc_ie).len) as u64), ((b"cm_copy_join_params\0".as_ptr()) as *const u8), (((1276 as i32)) as u32))) as *mut u8);
        if (!(!(((*(join_req)).assoc_ie).ptr).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy(((((*(join_req)).assoc_ie).ptr) as *mut core::ffi::c_void), ((((*(req)).assoc_ie).ptr) as *const core::ffi::c_void), ((*(req)).assoc_ie).len);
        ((*(join_req)).assoc_ie).len = ((*(req)).assoc_ie).len;
    }
    if (((*(req)).scan_ie).len) != 0 {
        ((*(join_req)).scan_ie).ptr = ((__qdf_mem_malloc(((((*(req)).scan_ie).len) as u64), ((b"cm_copy_join_params\0".as_ptr()) as *const u8), (((1284 as i32)) as u32))) as *mut u8);
        if (!(!(((*(join_req)).scan_ie).ptr).is_null())) {
            return (((2 as i32)) as u32);
        }
        ((*(join_req)).scan_ie).len = ((*(req)).scan_ie).len;
        qdf_mem_copy(((((*(join_req)).scan_ie).ptr) as *mut core::ffi::c_void), ((((*(req)).scan_ie).ptr) as *const core::ffi::c_void), ((*(req)).scan_ie).len);
    }
    (*(join_req)).entry = util_scan_copy_cache_entry((*((*(req)).bss)).entry);
    if (!(!((*(join_req)).entry).is_null())) {
        return (((2 as i32)) as u32);
    }
    cm_copy_join_req_info_from_cm_connect_req(vdev, join_req, req);
    if (((*(req)).owe_trans_ssid).length) != 0 {
        (*(join_req)).owe_trans_ssid = (*(req)).owe_trans_ssid;
    }
    (*(join_req)).vdev_id = (*(req)).vdev_id;
    (*(join_req)).cm_id = (*(req)).cm_id;
    cm_vdev_join_req::__bf_set_force_rsne_override(((join_req) as *mut cm_vdev_join_req), wlan_cm_vdev_connect_req::__bf_get_force_rsne_override(((req) as *const wlan_cm_vdev_connect_req)));
    cm_vdev_join_req::__bf_set_is_wps_connection(((join_req) as *mut cm_vdev_join_req), wlan_cm_vdev_connect_req::__bf_get_is_wps_connection(((req) as *const wlan_cm_vdev_connect_req)));
    cm_vdev_join_req::__bf_set_is_osen_connection(((join_req) as *mut cm_vdev_join_req), wlan_cm_vdev_connect_req::__bf_get_is_osen_connection(((req) as *const wlan_cm_vdev_connect_req)));
    cm_vdev_join_req::__bf_set_is_ssid_hidden(((join_req) as *mut cm_vdev_join_req), (((*((*((*(req)).bss)).entry)).is_hidden_ssid) as u8));
    (*(join_req)).rsno_gen_used = (*(req)).rsno_gen_used;
    return (0 as u32);
}

// source line 1311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_send_connect_rsp(mut msg: *mut scheduler_msg) -> u32 {
    let mut rsp: *mut cm_vdev_join_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_vdev_join_rsp);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        return (((16 as i32)) as u32);
    }
    rsp = (((*(msg)).bodyptr) as *mut cm_vdev_join_rsp);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(rsp)).psoc, ((*(rsp)).connect_rsp).vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: vdev not found\0".as_ptr()) as *const u8), ((b"wlan_cm_send_connect_rsp\0".as_ptr()) as *const u8), ((((*(rsp)).connect_rsp).vdev_id) as i32), ((*(rsp)).connect_rsp).cm_id);
        wlan_cm_free_connect_rsp(rsp);
        return (((4 as i32)) as u32);
    }
    if (((((0 as u32)) != (((*(rsp)).connect_rsp).connect_status))) && (((wlan_vdev_mlme_is_init_state(vdev)) == ((0 as u32))))) {
        peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((77 as i32)) as u32));
        if !(peer).is_null() {
            cm_send_bss_peer_delete_req(vdev);
            wlan_objmgr_peer_release_ref(peer, (((77 as i32)) as u32));
        }
    }
    if (((0 as u32)) != (((*(rsp)).connect_rsp).connect_status)) {
        cm_update_tried_candidate_freq_list((*(rsp)).psoc, vdev, (((&raw mut (*(rsp)).connect_rsp)) as *mut wlan_cm_connect_resp));
    }
    cm_csr_connect_rsp(vdev, rsp);
    if (wlan_cm_connect_resp::__bf_get_is_reassoc((((&raw mut (*(rsp)).connect_rsp)) as *const wlan_cm_connect_resp))) != 0 {
        status = wlan_cm_reassoc_rsp(vdev, (((&raw mut (*(rsp)).connect_rsp)) as *mut wlan_cm_connect_resp));
    } else {
        status = wlan_cm_connect_rsp(vdev, (((&raw mut (*(rsp)).connect_rsp)) as *mut wlan_cm_connect_resp));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    wlan_cm_free_connect_rsp(rsp);
    return status;
}

// source line 1378
unsafe extern "C" fn cm_update_hlp_data_from_assoc_ie(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_vdev_connect_req) {
    let mut hlp_ext_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut fragment_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    cm_update_hlp_info(vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (0 as u16), ((1 as i32)) != 0);
    hlp_ext_ie = wlan_get_ext_ie_ptr_from_ext_id(((b"\x05\0".as_ptr()) as *const u8), (((1 as i32)) as u8), ((((*(req)).assoc_ie).ptr) as *const u8), ((((*(req)).assoc_ie).len) as u16));
    if !(hlp_ext_ie).is_null() {
        cm_update_hlp_info(vdev, hlp_ext_ie, (((((((*(hlp_ext_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u16), ((0 as i32)) != 0);
    }
    fragment_ie = wlan_get_ie_ptr_from_eid((((242 as i32)) as u8), ((((*(req)).assoc_ie).ptr) as *const u8), ((((*(req)).assoc_ie).len) as i32));
    if !(fragment_ie).is_null() {
        cm_update_hlp_info(vdev, fragment_ie, (((((((*(fragment_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u16), ((0 as i32)) != 0);
    }
}

// source line 1403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_handle_connect_req(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_vdev_connect_req) -> u32 {
    let mut join_req: *mut cm_vdev_join_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_vdev_join_req);
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    if (((!(!(vdev).is_null()))) || ((!(!(req).is_null())))) {
        return (((16 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: psoc not found\0".as_ptr()) as *const u8), ((b"cm_handle_connect_req\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32), (*(req)).cm_id);
        return (((4 as i32)) as u32);
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_handle_connect_req\0".as_ptr()) as *const u8), (((1422 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (((*(mlme_obj)).cfg).lfr).disable_btm_cfg {
        rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_handle_connect_req\0".as_ptr()) as *const u8), (((1435 as i32)) as u32));
        if !(rso_cfg).is_null() {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: restore disable_btm_cfg into rso_cfg\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32), (*(req)).cm_id);
            (*(rso_cfg)).is_disable_btm = ((1 as i32)) != 0;
        }
    }
    join_req = ((__qdf_mem_malloc((280u64), ((b"cm_handle_connect_req\0".as_ptr()) as *const u8), (((1443 as i32)) as u32))) as *mut cm_vdev_join_req);
    if (!(!(join_req).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = cm_copy_join_params(vdev, join_req, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to copy join req\0".as_ptr()) as *const u8), ((b"cm_handle_connect_req\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32), (*(req)).cm_id);
        cm_free_join_req(join_req);
        return (((16 as i32)) as u32);
    }
    cm_update_hlp_data_from_assoc_ie(vdev, req);
    status = cm_csr_handle_join_req(vdev, req, join_req, ((0 as i32)) != 0);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: fail to fill params from legacy\0".as_ptr()) as *const u8), ((b"cm_handle_connect_req\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32), (*(req)).cm_id);
        cm_free_join_req(join_req);
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: HT cap %x\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32), (*(req)).cm_id, (((*(req)).ht_caps) as i32));
    wlan_rec_debug_log((((1 as i32)) as u32), (*(req)).vdev_id, (((16 as i32)) as u8), (0 as u16), (((((&raw mut ((*((*((*(req)).bss)).entry)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((*((*((*(req)).bss)).entry)).neg_sec_info).key_mgmt, ((*((*((*(req)).bss)).entry)).channel).chan_freq);
    cm_process_join_req(join_req);
    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((0 as u32))) {
        wlan_register_txrx_packetdump((0 as u8));
    }
    return status;
}

// source line 1489
unsafe extern "C" fn cm_set_peer_mld_info(mut req: *mut cm_peer_create_req, mut mld_mac: *mut qdf_mac_addr, mut is_assoc_peer: bool) {
    if ((!(req).is_null()) && (!(mld_mac).is_null())) {
        qdf_copy_macaddr((((&raw mut (*(req)).mld_mac)) as *mut qdf_mac_addr), ((mld_mac) as *const qdf_mac_addr));
        (*(req)).is_assoc_peer = is_assoc_peer;
    }
}

// source line 1507
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_send_bss_peer_create_req(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *mut qdf_mac_addr, mut mld_mac: *mut qdf_mac_addr, mut is_assoc_peer: bool) -> u32 {
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut status: u32 = 0 as u32;
    let mut req: *mut cm_peer_create_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_peer_create_req);
    if (((!(!(vdev).is_null()))) || ((!(!(peer_mac).is_null())))) {
        return (((16 as i32)) as u32);
    }
    qdf_mem_zero((((((&raw mut (msg))) as *mut scheduler_msg)) as *mut core::ffi::c_void), (((48u64)) as u32));
    req = ((__qdf_mem_malloc((14u64), ((b"cm_send_bss_peer_create_req\0".as_ptr()) as *const u8), (((1520 as i32)) as u32))) as *mut cm_peer_create_req);
    if (!(!(req).is_null())) {
        return (((2 as i32)) as u32);
    }
    cm_set_peer_mld_info(req, mld_mac, is_assoc_peer);
    (*(req)).vdev_id = wlan_vdev_get_id(vdev);
    qdf_copy_macaddr((((&raw mut (*(req)).peer_mac)) as *mut qdf_mac_addr), ((peer_mac) as *const qdf_mac_addr));
    (msg).bodyptr = ((req) as *mut core::ffi::c_void);
    (msg).r#type = (((5291 as i32)) as u16);
    status = scheduler_post_message_debug((((31 as i32)) as u32), (((53 as i32)) as u32), (((53 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1534 as i32), ((b"cm_send_bss_peer_create_req\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: post fail\0".as_ptr()) as *const u8), ((b"cm_send_bss_peer_create_req\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32));
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 1545
#[inline(always)]
unsafe extern "C" fn is_fils_connection(mut resp: *mut wlan_cm_connect_resp) -> bool {
    return (*(resp)).is_fils_connection;
}

// source line 1556
unsafe extern "C" fn cm_process_connect_complete(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) {
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut ucast_cipher: i32 = 0 as i32;
    let mut akm: i32 = 0 as i32;
    let mut key_interval: u32 = 0 as u32;
    let mut bcn_probe_rsp: *mut element_info = (((&raw mut ((*(rsp)).connect_ies).bcn_probe_rsp)) as *mut element_info);
    if ((!((*(bcn_probe_rsp)).ptr).is_null()) && ((((((*(bcn_probe_rsp)).len) as u64)) > ((24u64))))) {
        cm_update_prev_ap_ie(psoc, vdev_id, (((((((*(bcn_probe_rsp)).len) as u64)).wrapping_sub((24u64)))) as u32), ((*(bcn_probe_rsp)).ptr).wrapping_offset(((24u64)) as isize));
    }
    akm = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
    if (((((akm) & ((2048 as i32)))) != 0) || ((((akm) & ((268435456 as i32)))) != 0)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Update the MDID in PMK cache for FT-SAE case\0".as_ptr()) as *const u8));
        cm_update_pmk_cache_ft(psoc, vdev_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_pmksa));
    }
    cm_update_owe_info(vdev, rsp, vdev_id);
    cm_csr_set_joined(vdev_id);
    cm_csr_send_set_ie(vdev);
    ucast_cipher = wlan_crypto_get_param(vdev, (((1 as i32)) as u32));
    if (((!((wlan_cm_connect_resp::__bf_get_is_wps_connection(((rsp) as *const wlan_cm_connect_resp))) != 0))) && ((((((((((((((is_fils_connection(rsp)) as i32)) != 0) || ((!((ucast_cipher) != 0))))) || (((((ucast_cipher) & ((131072 as i32)))) == (ucast_cipher))))) || ((((ucast_cipher) & ((32768 as i32)))) != 0))) || ((((ucast_cipher) & ((65536 as i32)))) != 0))) || ((((ucast_cipher) & ((1 as i32)))) != 0)))) {
        cm_csr_set_ss_none(vdev_id);
        if wlan_vdev_mlme_is_mlo_vdev(vdev) {
            mlo_enable_rso(pdev, vdev, rsp);
        } else {
            cm_roam_start_init_on_connect(pdev, vdev_id);
        }
    } else {
        if (wlan_cm_connect_resp::__bf_get_is_wps_connection(((rsp) as *const wlan_cm_connect_resp))) != 0 {
            key_interval = (((120000000 as i32)) as u32);
        } else {
            key_interval = (((70000000 as i32)) as u32);
        }
        cm_update_wait_for_key_timer(vdev, vdev_id, key_interval);
    }
}

// source line 1613
unsafe extern "C" fn cm_update_tid_mapping(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut t2lm_ctx: *mut wlan_t2lm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_context);
    let mut status: u32 = (0 as u32);
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        return (((29 as i32)) as u32);
    }
    if (!(wlan_cm_is_vdev_connected(vdev))) {
        return (((3 as i32)) as u32);
    }
    if (((!(wlan_vdev_mlme_is_mlo_link_vdev(vdev)))) || ((!(mlo_check_if_all_links_up(vdev))))) {
        return (((16 as i32)) as u32);
    }
    t2lm_ctx = (((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).sta_ctx)).copied_t2lm_ie_assoc_rsp)) as *mut wlan_t2lm_context);
    if (!(!(t2lm_ctx).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: T2LM ctx is NULL\0".as_ptr()) as *const u8), ((b"cm_update_tid_mapping\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wlan_update_t2lm_mapping(vdev, t2lm_ctx, (*(t2lm_ctx)).tsf);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: T2LM IE beacon process failed\0".as_ptr()) as *const u8), ((b"cm_update_tid_mapping\0".as_ptr()) as *const u8));
    }
    wlan_connectivity_t2lm_status_event(vdev);
    return status;
}

// source line 1650
unsafe extern "C" fn cm_install_link_vdev_keys(mut vdev: *mut wlan_objmgr_vdev) {
    let mut crypto_key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut op_mode: u32 = 0 as u32;
    let mut i: u16 = 0 as u16;
    let mut pairwise: bool = false;
    let mut vdev_id: u8 = 0 as u8;
    let mut link_id: u8 = 0 as u8;
    let mut key_present: bool = false;
    let mut status: u32 = 0 as u32;
    let mut max_key_index: u16 = 0 as u16;
    '__lbl_err: {
        key_present = ((0 as i32)) != 0;
        status = (0 as u32);
        max_key_index = (((8 as i32)) as u16);
        if (!(!(vdev).is_null())) {
            return;
        }
        vdev_id = wlan_vdev_get_id(vdev);
        op_mode = wlan_vdev_mlme_get_opmode(vdev);
        if ((((op_mode) != ((0 as u32)))) || ((!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))))) {
            return;
        }
        crypto_params = wlan_crypto_vdev_get_crypto_params(vdev);
        if (!(!(crypto_params).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto params is null\0".as_ptr()) as *const u8), ((b"cm_install_link_vdev_keys\0".as_ptr()) as *const u8));
            return;
        }
        if (((!(((*(crypto_params)).ucastcipherset) != 0))) || (((((*(crypto_params)).ucastcipherset) & ((((131072 as i32)) as u32)))) != 0)) {
            return;
        }
        link_id = wlan_vdev_get_link_id(vdev);
        if (((!(mlo_is_set_key_defered(vdev, link_id)))) && ((!(mlo_mgr_is_link_switch_in_progress(vdev))))) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"keys are not deferred for link_id %d\0".as_ptr()) as *const u8), ((link_id) as i32));
            return;
        }
        wlan_crypto_aquire_lock();
        {
            i = (0 as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((max_key_index) as i32)))) { break '__kf_loop_1; }
                crypto_key = wlan_crypto_get_key(vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((i) as u8));
                if (!(!(crypto_key).is_null())) {
                    continue '__kf_loop_1;
                }
                pairwise = ((if ((*(crypto_key)).key_type) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
                status = mlme_cm_osif_send_keys(vdev, ((i) as u8), pairwise, (*(crypto_key)).cipher_type);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLO: fail to send key for vdev_id %d link_id %d , key_idx %d, pairwise %d\0".as_ptr()) as *const u8), ((b"cm_install_link_vdev_keys\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((link_id) as i32), ((i) as i32), ((pairwise) as i32));
                    break '__lbl_err;
                } else {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"MLO: send keys for vdev_id %d link_id %d , key_idx %d, pairwise %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((link_id) as i32), ((i) as i32), ((pairwise) as i32));
                    if pairwise {
                        mlo_defer_set_keys(vdev, link_id, ((0 as i32)) != 0);
                    }
                }
                key_present = ((1 as i32)) != 0;
            }
        }
    } // label: err
    wlan_crypto_release_lock();
    if (!(key_present)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No key found for link_id %d\0".as_ptr()) as *const u8), ((b"cm_install_link_vdev_keys\0".as_ptr()) as *const u8), ((link_id) as i32));
        mlo_disconnect(vdev, (((5 as i32)) as u32), (((65514 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    }
    mlo_defer_set_keys(vdev, link_id, ((0 as i32)) != 0);
}

// source line 1726
unsafe extern "C" fn cm_cp_stats_cstats_log_connect_event(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut ch_width: u32 = (0 as u32);
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut stat: cstats_sta_connect_resp = { let mut __init: cstats_sta_connect_resp = core::mem::zeroed();
__init };
    if (((0 as u32)) == ((*(rsp)).connect_status)) {
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((8 as i32)) as u16));
    } else {
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((9 as i32)) as u16));
    }
    wlan_mlme_get_sta_ch_width(vdev, (((&raw mut (ch_width))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    des_chan = wlan_vdev_mlme_get_des_chan(vdev);
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"cm_cp_stats_cstats_log_connect_event\0".as_ptr()) as *const u8));
        return;
    }
    crypto_params = wlan_crypto_vdev_get_crypto_params(vdev);
    if (!(!(crypto_params).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto params is null\0".as_ptr()) as *const u8), ((b"cm_cp_stats_cstats_log_connect_event\0".as_ptr()) as *const u8));
        return;
    }
    cm_diag_get_auth_type((((&raw mut (stat).auth_type)) as *mut u8), (*(crypto_params)).authmodeset, (*(crypto_params)).key_mgmt, (*(crypto_params)).ucastcipherset);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((65 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).freq)) as *mut u16, (((*(rsp)).freq) as u16));
    core::ptr::write_unaligned(((&raw mut (stat).chnl_bw)) as *mut u8, ((cm_get_diag_ch_width(ch_width)) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).dot11mode)) as *mut u8, ((cm_diag_dot11_mode_from_phy_mode((*(des_chan)).ch_phymode)) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).qos_capability)) as *mut u8, ((((*((*(vdev_mlme)).ext_vdev_ptr)).connect_info).qos_enabled) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).encryption_type)) as *mut u8, ((cm_get_diag_enc_type((*(crypto_params)).ucastcipherset)) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).result_code)) as *mut u16, (((*(rsp)).connect_status) as u16));
    core::ptr::write_unaligned(((&raw mut (stat).ssid_len)) as *mut u8, ((*(rsp)).ssid).length);
    qdf_mem_copy((((((&raw mut (stat).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(rsp)).ssid).ssid)) as *mut u8)) as *const core::ffi::c_void), ((((*(rsp)).ssid).length) as u32));
    {
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_sta_connect_resp)) as *mut core::ffi::c_void), (((69u64)) as u32));
}

// source line 1790
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_connect_complete_ind(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut op_mode: u32 = 0 as u32;
    let mut eht_capab: bool = ((0 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    if (((!(!(vdev).is_null()))) || ((!(!(rsp).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev or rsp is NULL\0".as_ptr()) as *const u8), ((b"cm_connect_complete_ind\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    op_mode = wlan_vdev_mlme_get_opmode(vdev);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: pdev not found\0".as_ptr()) as *const u8), ((b"cm_connect_complete_ind\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(rsp)).cm_id);
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: psoc not found\0".as_ptr()) as *const u8), ((b"cm_connect_complete_ind\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(rsp)).cm_id);
        return (((4 as i32)) as u32);
    }
    cm_csr_connect_done_ind(vdev, rsp);
    cm_cp_stats_cstats_log_connect_event(vdev, rsp);
    cm_connect_info(vdev, ((if (((0 as u32)) == ((*(rsp)).connect_status)) { (1 as i32) } else { (0 as i32) })) != 0, (((&raw mut (*(rsp)).bssid)) as *mut qdf_mac_addr), (((&raw mut (*(rsp)).ssid)) as *mut wlan_ssid), (*(rsp)).freq);
    if (((0 as u32)) == ((*(rsp)).connect_status)) {
        if ((((*(rsp)).cm_id) & ((((268435456 as i32)) as u32)))) != 0 {
            ml_nlink_conn_change_notify(psoc, vdev_id, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
        }
        if (((((policy_mgr_ml_link_vdev_need_to_be_disabled(psoc, vdev, ((0 as i32)) != 0)) as i32)) != 0) || ((((((!(policy_mgr_is_hw_dbs_capable(psoc)))) && ((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0))) && ((((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as i32)) != 0)))) {
            policy_mgr_update_flow_pool_map(psoc, vdev);
            policy_mgr_move_vdev_from_connection_to_disabled_tbl(psoc, vdev_id);
        } else {
            policy_mgr_incr_active_session(psoc, op_mode, vdev_id, ((1 as i32)) != 0);
        }
        ml_nlink_conn_change_notify(psoc, vdev_id, (((6 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_nlink_change_event));
        cm_process_connect_complete(psoc, pdev, vdev, rsp);
        cm_install_link_vdev_keys(vdev);
        wlan_tdls_notify_sta_connect(vdev_id, mlme_get_tdls_chan_switch_prohibited(vdev), mlme_get_tdls_prohibited(vdev), vdev);
        wlan_p2p_status_connect(vdev);
        cm_update_tid_mapping(vdev);
        cm_update_associated_ch_info(vdev, ((1 as i32)) != 0);
        wlan_psoc_mlme_get_11be_capab(psoc, (((&raw mut (eht_capab))) as *mut bool));
        if eht_capab {
            status = policy_mgr_current_connections_update(psoc, ((vdev_id) as u32), (*(rsp)).freq, (((14 as i32)) as u32), (0 as u32));
            if ((status) == ((((16 as i32)) as u32))) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"Failed to take next action after connect\0".as_ptr()) as *const u8));
            }
        }
    }
    if (((((0 as u32)) != ((*(rsp)).connect_status))) && ((!(((((*(rsp)).cm_id) & ((((268435456 as i32)) as u32)))) != 0)))) {
        ucfg_policy_mgr_post_sta_p2p_start_failed(wlan_vdev_get_psoc(vdev), wlan_vdev_get_id(vdev));
    }
    mlo_roam_connect_complete(vdev);
    if ((((op_mode) == ((0 as u32)))) && ((((((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as i32)) != 0) || ((!(wlan_vdev_mlme_is_mlo_vdev(vdev))))))) {
        wlan_cm_roam_state_change(pdev, vdev_id, (((1 as i32)) as u32), (((1 as i32)) as u8));
    }
    return (0 as u32);
}

// source line 1895
unsafe extern "C" fn cm_free_tspec_ie(mut rsp: *mut cm_vdev_join_rsp) {
    __qdf_mem_free(((((*(rsp)).tspec_ie).ptr) as *mut core::ffi::c_void));
    ((*(rsp)).tspec_ie).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(rsp)).tspec_ie).len = (0 as u32);
}

// source line 1907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_free_connect_rsp(mut rsp: *mut cm_vdev_join_rsp) {
    cm_free_tspec_ie(rsp);
    __qdf_mem_free(((((*(rsp)).ric_resp_ie).ptr) as *mut core::ffi::c_void));
    cm_free_connect_rsp_ies((((&raw mut (*(rsp)).connect_rsp)) as *mut wlan_cm_connect_resp));
    qdf_mem_zero(((rsp) as *mut core::ffi::c_void), (((384u64)) as u32));
    __qdf_mem_free(((rsp) as *mut core::ffi::c_void));
}

// source line 1916
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_vdevid_connected(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut connected: bool = false;
    let mut opmode: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: vdev not found\0".as_ptr()) as *const u8), ((b"cm_is_vdevid_connected\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return ((0 as i32)) != 0;
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((opmode) != ((0 as u32)))) && (((opmode) != ((((2 as i32)) as u32))))) {
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return ((0 as i32)) != 0;
    }
    connected = cm_is_vdev_connected(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return connected;
}

// source line 1939
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_vdevid_active(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut active: bool = false;
    let mut opmode: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: vdev not found\0".as_ptr()) as *const u8), ((b"cm_is_vdevid_active\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return ((0 as i32)) != 0;
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((opmode) != ((0 as u32)))) && (((opmode) != ((((2 as i32)) as u32))))) {
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return ((0 as i32)) != 0;
    }
    active = cm_is_vdev_active(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return active;
}

// source line 1963
unsafe extern "C" fn cm_handle_hw_mode_change_resp_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut rsp: *mut cm_vdev_hw_mode_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_vdev_hw_mode_rsp);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        return (((16 as i32)) as u32);
    }
    rsp = (((*(msg)).bodyptr) as *mut cm_vdev_hw_mode_rsp);
    wlan_cm_hw_mode_change_resp((*(rsp)).pdev, (*(rsp)).vdev_id, (*(rsp)).cm_id, (*(rsp)).status);
    __qdf_mem_free(((rsp) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1980
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_handle_hw_mode_change_resp(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut cm_id: u32, mut status: u32) -> u32 {
    let mut rsp: *mut cm_vdev_hw_mode_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_vdev_hw_mode_rsp);
    let mut rsp_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut qdf_status: u32 = 0 as u32;
    rsp = ((__qdf_mem_malloc((24u64), ((b"wlan_cm_handle_hw_mode_change_resp\0".as_ptr()) as *const u8), (((1988 as i32)) as u32))) as *mut cm_vdev_hw_mode_rsp);
    if (!(!(rsp).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(rsp)).pdev = pdev;
    (*(rsp)).vdev_id = vdev_id;
    (*(rsp)).cm_id = cm_id;
    (*(rsp)).status = status;
    (rsp_msg).bodyptr = ((rsp) as *mut core::ffi::c_void);
    (rsp_msg).callback = Some(cm_handle_hw_mode_change_resp_cb);
    qdf_status = scheduler_post_message_debug((((31 as i32)) as u32), (((73 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (rsp_msg))) as *mut scheduler_msg), (2002 as i32), ((b"wlan_cm_handle_hw_mode_change_resp\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to post HW mode change rsp\0".as_ptr()) as *const u8), ((b"wlan_cm_handle_hw_mode_change_resp\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
        __qdf_mem_free(((rsp) as *mut core::ffi::c_void));
    }
    return qdf_status;
}

// source line 2013
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_send_force_bss_peer_delete_req(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut req: wlan_cm_vdev_connect_req = { let mut __init: wlan_cm_vdev_connect_req = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut join_req: *mut cm_vdev_join_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_vdev_join_req);
    let mut status: u32 = 0 as u32;
    if (!(cm_get_active_connect_req(vdev, (((&raw mut (req))) as *mut wlan_cm_vdev_connect_req)))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev %d active connect req\0".as_ptr()) as *const u8), ((b"cm_send_force_bss_peer_delete_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    join_req = ((__qdf_mem_malloc((280u64), ((b"cm_send_force_bss_peer_delete_req\0".as_ptr()) as *const u8), (((2025 as i32)) as u32))) as *mut cm_vdev_join_req);
    if (!(!(join_req).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc fail\0".as_ptr()) as *const u8), ((b"cm_send_force_bss_peer_delete_req\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    status = cm_copy_join_params(vdev, join_req, (((&raw mut (req))) as *mut wlan_cm_vdev_connect_req));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to copy join req\0".as_ptr()) as *const u8), ((b"cm_send_force_bss_peer_delete_req\0".as_ptr()) as *const u8), (((req).vdev_id) as i32), (req).cm_id);
        cm_free_join_req(join_req);
        return (((16 as i32)) as u32);
    }
    status = cm_remove_force_bss_on_join_fail(join_req);
    return (0 as u32);
}

