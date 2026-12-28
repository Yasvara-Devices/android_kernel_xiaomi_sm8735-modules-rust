// ===========================================================================
// LAYER 1: Module Core Logic — wlan_tdls_cmds_process
// Source: qcom/opensource/wlan/qcacld-3.0/components/tdls/core/src/wlan_tdls_cmds_process.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 45
unsafe extern "C" fn tdls_get_connected_peer_count(mut soc_obj: *mut tdls_soc_priv_obj) -> u16 {
    return (*(soc_obj)).connected_peer_count;
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_get_connected_peer_count_from_vdev(mut vdev: *mut wlan_objmgr_vdev) -> u16 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_vdev_get_tdls_soc_obj(vdev);
    if (!(!(soc_obj).is_null())) {
        return (0 as u16);
    }
    return tdls_get_connected_peer_count(soc_obj);
}

// source line 64
unsafe extern "C" fn tdls_get_mlme_ch_power(mut mlme_obj: *mut vdev_mlme_obj, mut freq: u32) -> u8 {
    let mut num_power: u8 = ((*(mlme_obj)).reg_tpc_obj).num_pwr_levels;
    let mut idx: u8 = 0 as u8;
    let mut reg_power_info: *mut reg_tpc_power_info = (((&raw mut (*(mlme_obj)).reg_tpc_obj)) as *mut reg_tpc_power_info);
    {
        idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < (((num_power) as i32)))) { break '__kf_loop_1; }
            if ((freq) == (((*((((&raw mut (*(reg_power_info)).chan_power_info)) as *mut chan_power_info)).wrapping_offset((idx) as isize))).chan_cfreq)) {
                return ((((*((((&raw mut (*(reg_power_info)).chan_power_info)) as *mut chan_power_info)).wrapping_offset((idx) as isize))).tx_power) as u8);
            }
        }
    }
    __qdf_trace_noop((0 as u32), ((b"channel %d not present in reg power info\0".as_ptr()) as *const u8), freq);
    return (0 as u8);
}

// source line 81
unsafe extern "C" fn tdls_set_mlme_ch_power(mut vdev: *mut wlan_objmgr_vdev, mut mlme_obj: *mut vdev_mlme_obj, mut tdls_soc_obj: *mut tdls_soc_priv_obj, mut freq: u32) {
    let mut num_power: u8 = ((*(mlme_obj)).reg_tpc_obj).num_pwr_levels;
    let mut idx: u8 = 0 as u8;
    let mut tx_power: u8 = 0 as u8;
    let mut reg_power_info: *mut reg_tpc_power_info = (((&raw mut (*(mlme_obj)).reg_tpc_obj)) as *mut reg_tpc_power_info);
    if (((2 as i32)) == ((((*(reg_power_info)).power_type_6g) as i32))) {
        tx_power = ((tdls_get_6g_pwr_for_power_type(vdev, freq, (6 as i32))) as u8);
    } else {
        tx_power = (*(tdls_soc_obj)).bss_sta_power;
    }
    {
        idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < (((num_power) as i32)))) { break '__kf_loop_1; }
            if ((freq) == (((*((((&raw mut (*(reg_power_info)).chan_power_info)) as *mut chan_power_info)).wrapping_offset((idx) as isize))).chan_cfreq)) {
                ((*((((&raw mut (*(reg_power_info)).chan_power_info)) as *mut chan_power_info)).wrapping_offset((idx) as isize))).tx_power = ((tx_power) as i16);
                return;
            }
        }
    }
    __qdf_trace_noop((0 as u32), ((b"channel %d not present in reg power info\0".as_ptr()) as *const u8), freq);
}

// source line 108
unsafe extern "C" fn tdls_update_6g_power(mut vdev: *mut wlan_objmgr_vdev, mut tdls_soc_obj: *mut tdls_soc_priv_obj, mut enable_link: bool) {
    let mut tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut mlme_obj: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    let mut freq: u32 = wlan_get_operation_chan_freq(vdev);
    if (((!(!(psoc).is_null()))) || ((!(!(pdev).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: psoc or pdev is NULL\0".as_ptr()) as *const u8), ((b"tdls_update_6g_power\0".as_ptr()) as *const u8));
        return;
    }
    if (!(tdls_is_6g_freq_allowed(pdev, freq))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: VLP not supported or non-psc freq %d\0".as_ptr()) as *const u8), ((b"tdls_update_6g_power\0".as_ptr()) as *const u8), freq);
        return;
    }
    if ((*(tdls_soc_obj)).connected_peer_count) != 0 {
        __qdf_trace_noop((0 as u32), ((b"Number of connected peer %d\0".as_ptr()) as *const u8), (((*(tdls_soc_obj)).connected_peer_count) as i32));
        return;
    }
    mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"tdls_update_6g_power\0".as_ptr()) as *const u8));
        return;
    }
    if enable_link {
        (*(tdls_soc_obj)).bss_sta_power_type = (((2 as i32)) as u8);
        if (((((*(tdls_soc_obj)).bss_sta_power_type) as i32)) == (((((*(mlme_obj)).reg_tpc_obj).power_type_6g) as i32))) {
            return;
        }
        (*(tdls_soc_obj)).bss_sta_power_type = ((*(mlme_obj)).reg_tpc_obj).power_type_6g;
        ((*(mlme_obj)).reg_tpc_obj).power_type_6g = (((2 as i32)) as u8);
        (*(tdls_soc_obj)).bss_sta_power = tdls_get_mlme_ch_power(mlme_obj, freq);
        __qdf_trace_noop((0 as u32), ((b"Updated power_type from %d to %d bss link power %d\0".as_ptr()) as *const u8), (((*(tdls_soc_obj)).bss_sta_power_type) as i32), ((((*(mlme_obj)).reg_tpc_obj).power_type_6g) as i32), (((*(tdls_soc_obj)).bss_sta_power) as i32));
    } else {
        if (((2 as i32)) == ((((*(tdls_soc_obj)).bss_sta_power_type) as i32))) {
            return;
        }
        __qdf_trace_noop((0 as u32), ((b"Updated power_type_6g from %d to %d\0".as_ptr()) as *const u8), ((((*(mlme_obj)).reg_tpc_obj).power_type_6g) as i32), (((*(tdls_soc_obj)).bss_sta_power_type) as i32));
        ((*(mlme_obj)).reg_tpc_obj).power_type_6g = (*(tdls_soc_obj)).bss_sta_power_type;
    }
    tdls_set_mlme_ch_power(vdev, mlme_obj, tdls_soc_obj, freq);
    tx_ops = wlan_reg_get_tx_ops(psoc);
    if ((*(tx_ops)).set_tpc_power).is_some() {
        (((*(tx_ops)).set_tpc_power).unwrap_unchecked())(psoc, wlan_vdev_get_id(vdev), (((&raw mut (*(mlme_obj)).reg_tpc_obj)) as *mut reg_tpc_power_info));
    }
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_decrement_peer_count(mut vdev: *mut wlan_objmgr_vdev, mut soc_obj: *mut tdls_soc_priv_obj) {
    if ((*(soc_obj)).connected_peer_count) != 0 {
        { let __lp = ((&raw mut (*(soc_obj)).connected_peer_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    __qdf_trace_noop((0 as u32), ((b"vdev %d connected peer count %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (((*(soc_obj)).connected_peer_count) as i32));
    if (((!(((*(soc_obj)).connected_peer_count) != 0))) && ((((*(soc_obj)).tdls_osif_update_cb).tdls_osif_disconn_update).is_some())) {
        ((((*(soc_obj)).tdls_osif_update_cb).tdls_osif_disconn_update).unwrap_unchecked())(vdev);
    }
    tdls_update_6g_power(vdev, soc_obj, ((0 as i32)) != 0);
    if (((((*(soc_obj)).connected_peer_count) as i32)) == ((1 as i32))) {
        tdls_set_tdls_offchannelmode(vdev, (1 as i32));
    }
}

// source line 242
unsafe extern "C" fn tdls_increment_peer_count(mut soc_obj: *mut tdls_soc_priv_obj) {
    { let __lp = ((&raw mut (*(soc_obj)).connected_peer_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    __qdf_trace_noop((0 as u32), ((b"Connected peer count %d\0".as_ptr()) as *const u8), (((*(soc_obj)).connected_peer_count) as i32));
}

// source line 254
unsafe extern "C" fn tdls_validate_current_mode(mut soc_obj: *mut tdls_soc_priv_obj) -> u32 {
    if (((((*(soc_obj)).tdls_current_mode) == ((0 as u32)))) || ((((*(soc_obj)).tdls_current_mode) == ((((1 as i32)) as u32))))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: TDLS mode disabled OR not enabled, current mode %d\0".as_ptr()) as *const u8), ((b"tdls_validate_current_mode\0".as_ptr()) as *const u8), (*(soc_obj)).tdls_current_mode);
        return (((11 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 265
unsafe extern "C" fn tdls_get_ser_cmd_str(mut r#type: u32) -> *mut u8 {
    match ((r#type) as i128) {
        13 => '__kf_sw_1: {
            return ((b"TDLS_ADD_PEER_CMD\0".as_ptr()) as *mut u8);
        },
        14 => '__kf_sw_1: {
            return ((b"TDLS_DEL_PEER_CMD\0".as_ptr()) as *mut u8);
        },
        12 => '__kf_sw_1: {
            return ((b"TDLS_SEND_MGMT_CMD\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_release_serialization_command(mut vdev: *mut wlan_objmgr_vdev, mut r#type: u32) {
    let mut cmd: wlan_serialization_queued_cmd_info = { let mut __init: wlan_serialization_queued_cmd_info = core::mem::zeroed();
__init.requestor = (0 as u32);
__init };
    (cmd).cmd_type = r#type;
    (cmd).cmd_id = (0 as u32);
    (cmd).vdev = vdev;
    __qdf_trace_noop((0 as u32), ((b"release %s\0".as_ptr()) as *const u8), tdls_get_ser_cmd_str(r#type));
    wlan_serialization_remove_cmd((((&raw mut (cmd))) as *mut wlan_serialization_queued_cmd_info));
}

// source line 300
unsafe extern "C" fn tdls_pe_add_peer(mut req: *mut tdls_add_peer_request) -> u32 {
    let mut addstareq: *mut tdls_add_sta_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_add_sta_req);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
        addstareq = ((__qdf_mem_malloc((160u64), ((b"tdls_pe_add_peer\0".as_ptr()) as *const u8), (((309 as i32)) as u32))) as *mut tdls_add_sta_req);
        if (!(!(addstareq).is_null())) {
            return (((2 as i32)) as u32);
        }
        vdev = (*(req)).vdev;
        soc_obj = wlan_vdev_get_tdls_soc_obj(vdev);
        if (!(!(soc_obj).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL tdls soc object\0".as_ptr()) as *const u8), ((b"tdls_pe_add_peer\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_error;
        }
        (*(addstareq)).tdls_oper = (((1 as i32)) as u32);
        (*(addstareq)).transaction_id = (0 as u16);
        (*(addstareq)).session_id = wlan_vdev_get_id(vdev);
        peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((17 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: bss peer is NULL\0".as_ptr()) as *const u8), ((b"tdls_pe_add_peer\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_error;
        }
        wlan_peer_obj_lock(peer);
        qdf_mem_copy((((((&raw mut ((*(addstareq)).bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        wlan_peer_obj_unlock(peer);
        wlan_objmgr_peer_release_ref(peer, (((17 as i32)) as u32));
        qdf_mem_copy((((((&raw mut ((*(addstareq)).peermac).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(req)).add_peer_req).peer_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        __qdf_trace_noop((0 as u32), ((b"for %pM\0".as_ptr()) as *const u8), (((&raw mut ((*(addstareq)).peermac).bytes)) as *mut u8));
        (msg).r#type = (*(soc_obj)).tdls_add_sta_req;
        (msg).bodyptr = ((addstareq) as *mut core::ffi::c_void);
        status = scheduler_post_message_debug((0 as u32), (((53 as i32)) as u32), (((53 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (345 as i32), ((b"tdls_pe_add_peer\0".as_ptr()) as *const u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: fail to post pe msg to add peer\0".as_ptr()) as *const u8), ((b"tdls_pe_add_peer\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        return status;
    } // label: error
    __qdf_mem_free(((addstareq) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_pe_del_peer(mut req: *mut tdls_del_peer_request) -> u32 {
    let mut delstareq: *mut tdls_del_sta_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_del_sta_req);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
        delstareq = ((__qdf_mem_malloc((20u64), ((b"tdls_pe_del_peer\0".as_ptr()) as *const u8), (((371 as i32)) as u32))) as *mut tdls_del_sta_req);
        if (!(!(delstareq).is_null())) {
            return (((2 as i32)) as u32);
        }
        vdev = (*(req)).vdev;
        soc_obj = wlan_vdev_get_tdls_soc_obj(vdev);
        if (!(!(soc_obj).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL tdls soc object\0".as_ptr()) as *const u8), ((b"tdls_pe_del_peer\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_error;
        }
        (*(delstareq)).transaction_id = (0 as u16);
        (*(delstareq)).session_id = wlan_vdev_get_id(vdev);
        peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((17 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: bss peer is NULL\0".as_ptr()) as *const u8), ((b"tdls_pe_del_peer\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_error;
        }
        wlan_peer_obj_lock(peer);
        qdf_mem_copy((((((&raw mut ((*(delstareq)).bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        wlan_peer_obj_unlock(peer);
        wlan_objmgr_peer_release_ref(peer, (((17 as i32)) as u32));
        qdf_mem_copy((((((&raw mut ((*(delstareq)).peermac).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((((*(req)).del_peer_req).peer_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        __qdf_trace_noop((0 as u32), ((b"for %pM\0".as_ptr()) as *const u8), (((&raw mut ((*(delstareq)).peermac).bytes)) as *mut u8));
        (msg).r#type = (*(soc_obj)).tdls_del_sta_req;
        (msg).bodyptr = ((delstareq) as *mut core::ffi::c_void);
        status = scheduler_post_message_debug((0 as u32), (((53 as i32)) as u32), (((53 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (407 as i32), ((b"tdls_pe_del_peer\0".as_ptr()) as *const u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: fail to post pe msg to del peer\0".as_ptr()) as *const u8), ((b"tdls_pe_del_peer\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        return status;
    } // label: error
    __qdf_mem_free(((delstareq) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 418
unsafe extern "C" fn tdls_pe_update_peer_6ghz_capa(mut addstareq: *mut tdls_add_sta_req, mut update_peer: *mut tdls_update_peer_params) {
    qdf_mem_copy((((((&raw mut (*(addstareq)).he_6ghz_cap)) as *mut hecap_6ghz)) as *mut core::ffi::c_void), (((((&raw mut (*(update_peer)).he_6ghz_cap)) as *mut hecap_6ghz)) as *const core::ffi::c_void), (((2u64)) as u32));
}

// source line 425
unsafe extern "C" fn tdls_pe_update_peer_he_capa(mut addstareq: *mut tdls_add_sta_req, mut update_peer: *mut tdls_update_peer_params) {
    (*(addstareq)).he_cap_len = (*(update_peer)).he_cap_len;
    qdf_mem_copy((((((&raw mut (*(addstareq)).he_cap)) as *mut hecap)) as *mut core::ffi::c_void), (((((&raw mut (*(update_peer)).he_cap)) as *mut hecap)) as *const core::ffi::c_void), (((29u64)) as u32));
    tdls_pe_update_peer_6ghz_capa(addstareq, update_peer);
}

// source line 444
#[inline(always)]
unsafe extern "C" fn tdls_pe_update_peer_eht_capa(mut addstareq: *mut tdls_add_sta_req, mut update_peer: *mut tdls_update_peer_params) {
    if ((*(update_peer)).ehtcap_present) != 0 {
        (*(addstareq)).ehtcap_present = (*(update_peer)).ehtcap_present;
        (*(addstareq)).eht_cap_len = (*(update_peer)).eht_cap_len;
        qdf_mem_copy((((((&raw mut (*(addstareq)).eht_cap)) as *mut ehtcap)) as *mut core::ffi::c_void), (((((&raw mut (*(update_peer)).eht_cap)) as *mut ehtcap)) as *const core::ffi::c_void), (((11u64)) as u32));
    }
}

// source line 468
unsafe extern "C" fn tdls_pe_update_peer(mut req: *mut tdls_update_peer_request) -> u32 {
    let mut addstareq: *mut tdls_add_sta_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_add_sta_req);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut update_peer: *mut tdls_update_peer_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_update_peer_params);
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
        addstareq = ((__qdf_mem_malloc((160u64), ((b"tdls_pe_update_peer\0".as_ptr()) as *const u8), (((478 as i32)) as u32))) as *mut tdls_add_sta_req);
        if (!(!(addstareq).is_null())) {
            return (((2 as i32)) as u32);
        }
        vdev = (*(req)).vdev;
        soc_obj = wlan_vdev_get_tdls_soc_obj(vdev);
        if (!(!(soc_obj).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL tdls soc object\0".as_ptr()) as *const u8), ((b"tdls_pe_update_peer\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_error;
        }
        update_peer = (((&raw mut (*(req)).update_peer_req)) as *mut tdls_update_peer_params);
        (*(addstareq)).tdls_oper = (((2 as i32)) as u32);
        (*(addstareq)).transaction_id = (0 as u16);
        (*(addstareq)).session_id = wlan_vdev_get_id(vdev);
        peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((17 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: bss peer is NULL\0".as_ptr()) as *const u8), ((b"tdls_pe_update_peer\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_error;
        }
        wlan_peer_obj_lock(peer);
        qdf_mem_copy((((((&raw mut ((*(addstareq)).bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        wlan_peer_obj_unlock(peer);
        wlan_objmgr_peer_release_ref(peer, (((17 as i32)) as u32));
        qdf_mem_copy((((((&raw mut ((*(addstareq)).peermac).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(update_peer)).peer_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        (*(addstareq)).capability = (*(update_peer)).capability;
        (*(addstareq)).uapsd_queues = (*(update_peer)).uapsd_queues;
        (*(addstareq)).max_sp = (*(update_peer)).max_sp;
        qdf_mem_copy((((((&raw mut (*(addstareq)).extn_capability)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(update_peer)).extn_capability)) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u32));
        (*(addstareq)).htcap_present = (*(update_peer)).htcap_present;
        qdf_mem_copy((((((&raw mut (*(addstareq)).ht_cap)) as *mut htcap_cmn_ie)) as *mut core::ffi::c_void), (((((&raw mut (*(update_peer)).ht_cap)) as *mut htcap_cmn_ie)) as *const core::ffi::c_void), (((26u64)) as u32));
        (*(addstareq)).vhtcap_present = (*(update_peer)).vhtcap_present;
        qdf_mem_copy((((((&raw mut (*(addstareq)).vht_cap)) as *mut vhtcap)) as *mut core::ffi::c_void), (((((&raw mut (*(update_peer)).vht_cap)) as *mut vhtcap)) as *const core::ffi::c_void), (((12u64)) as u32));
        tdls_pe_update_peer_he_capa(addstareq, update_peer);
        tdls_pe_update_peer_eht_capa(addstareq, update_peer);
        (*(addstareq)).supported_rates_length = (*(update_peer)).supported_rates_len;
        (*(addstareq)).is_pmf = (*(update_peer)).is_pmf;
        qdf_mem_copy((((((&raw mut (*(addstareq)).supported_rates)) as *mut [u8; 32])) as *mut core::ffi::c_void), (((((&raw mut (*(update_peer)).supported_rates)) as *mut u8)) as *const core::ffi::c_void), (((*(update_peer)).supported_rates_len) as u32));
        __qdf_trace_noop((0 as u32), ((b"for %pM\0".as_ptr()) as *const u8), (((&raw mut ((*(addstareq)).peermac).bytes)) as *mut u8));
        (msg).r#type = (*(soc_obj)).tdls_add_sta_req;
        (msg).bodyptr = ((addstareq) as *mut core::ffi::c_void);
        status = scheduler_post_message_debug((0 as u32), (((53 as i32)) as u32), (((53 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (536 as i32), ((b"tdls_pe_update_peer\0".as_ptr()) as *const u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: fail to post pe msg to update peer\0".as_ptr()) as *const u8), ((b"tdls_pe_update_peer\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        return status;
    } // label: error
    __qdf_mem_free(((addstareq) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 548
unsafe extern "C" fn tdls_internal_add_peer_rsp(mut req: *mut tdls_add_peer_request, mut status: u32) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ind: tdls_osif_indication = core::mem::zeroed::<tdls_osif_indication>();
    let mut ret: u32 = 0 as u32;
    if (((!(!(req).is_null()))) || ((!(!((*(req)).vdev).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: req: %pK\0".as_ptr()) as *const u8), ((b"tdls_internal_add_peer_rsp\0".as_ptr()) as *const u8), req);
        return (((4 as i32)) as u32);
    }
    vdev = (*(req)).vdev;
    ret = wlan_objmgr_vdev_try_get_ref(vdev, (((16 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev object\0".as_ptr()) as *const u8), ((b"tdls_internal_add_peer_rsp\0".as_ptr()) as *const u8));
        return ret;
    }
    soc_obj = wlan_vdev_get_tdls_soc_obj(vdev);
    if ((!(soc_obj).is_null()) && (((*(soc_obj)).tdls_event_cb).is_some())) {
        (ind).vdev = vdev;
        (ind).status = status;
        (((*(soc_obj)).tdls_event_cb).unwrap_unchecked())((*(soc_obj)).tdls_evt_cb_data, (((3 as i32)) as u32), (((&raw mut (ind))) as *mut tdls_osif_indication));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((16 as i32)) as u32));
    return (0 as u32);
}

// source line 580
unsafe extern "C" fn tdls_internal_update_peer_rsp(mut req: *mut tdls_update_peer_request, mut status: u32) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut ind: tdls_osif_indication = core::mem::zeroed::<tdls_osif_indication>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ret: u32 = 0 as u32;
    if (((!(!(req).is_null()))) || ((!(!((*(req)).vdev).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: req: %pK\0".as_ptr()) as *const u8), ((b"tdls_internal_update_peer_rsp\0".as_ptr()) as *const u8), req);
        return (((4 as i32)) as u32);
    }
    vdev = (*(req)).vdev;
    ret = wlan_objmgr_vdev_try_get_ref(vdev, (((16 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev object\0".as_ptr()) as *const u8), ((b"tdls_internal_update_peer_rsp\0".as_ptr()) as *const u8));
        return ret;
    }
    soc_obj = wlan_vdev_get_tdls_soc_obj(vdev);
    if ((!(soc_obj).is_null()) && (((*(soc_obj)).tdls_event_cb).is_some())) {
        (ind).vdev = vdev;
        (ind).status = status;
        (((*(soc_obj)).tdls_event_cb).unwrap_unchecked())((*(soc_obj)).tdls_evt_cb_data, (((3 as i32)) as u32), (((&raw mut (ind))) as *mut tdls_osif_indication));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((16 as i32)) as u32));
    return (0 as u32);
}

// source line 611
unsafe extern "C" fn tdls_internal_del_peer_rsp(mut req: *mut tdls_oper_request) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut ind: tdls_osif_indication = core::mem::zeroed::<tdls_osif_indication>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    if (((!(!(req).is_null()))) || ((!(!((*(req)).vdev).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: req: %pK\0".as_ptr()) as *const u8), ((b"tdls_internal_del_peer_rsp\0".as_ptr()) as *const u8), req);
        return (((4 as i32)) as u32);
    }
    vdev = (*(req)).vdev;
    status = wlan_objmgr_vdev_try_get_ref(vdev, (((17 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev object\0".as_ptr()) as *const u8), ((b"tdls_internal_del_peer_rsp\0".as_ptr()) as *const u8));
        return status;
    }
    soc_obj = wlan_vdev_get_tdls_soc_obj((*(req)).vdev);
    if ((!(soc_obj).is_null()) && (((*(soc_obj)).tdls_event_cb).is_some())) {
        (ind).vdev = (*(req)).vdev;
        (((*(soc_obj)).tdls_event_cb).unwrap_unchecked())((*(soc_obj)).tdls_evt_cb_data, (((4 as i32)) as u32), (((&raw mut (ind))) as *mut tdls_osif_indication));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    return (0 as u32);
}

// source line 640
unsafe extern "C" fn tdls_activate_add_peer(mut req: *mut tdls_add_peer_request) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut curr_tdls_peers: u16 = 0 as u16;
    let mut mac: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ind: tdls_osif_indication = core::mem::zeroed::<tdls_osif_indication>();
    '__lbl_addrsp: {
        '__lbl_setlink: {
            if (!(!((*(req)).vdev).is_null())) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev null when add tdls peer\0".as_ptr()) as *const u8), ((b"tdls_activate_add_peer\0".as_ptr()) as *const u8));
                {
                    {
                    }
                }
                return (((29 as i32)) as u32);
            }
            mac = (((((&raw mut ((*(req)).add_peer_req).peer_addr)) as *mut u8)) as *const u8);
            soc_obj = wlan_vdev_get_tdls_soc_obj((*(req)).vdev);
            vdev_obj = wlan_vdev_get_tdls_vdev_obj((*(req)).vdev);
            if (((!(!(soc_obj).is_null()))) || ((!(!(vdev_obj).is_null())))) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: soc_obj: %pK, vdev_obj: %pK\0".as_ptr()) as *const u8), ((b"tdls_activate_add_peer\0".as_ptr()) as *const u8), soc_obj, vdev_obj);
                return (((4 as i32)) as u32);
            }
            status = tdls_validate_current_mode(soc_obj);
            if (((0 as u32)) != (status)) {
                break '__lbl_addrsp;
            }
            peer = tdls_get_peer(vdev_obj, mac);
            if (!(!(peer).is_null())) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: peer: %pM not exist. invalid\0".as_ptr()) as *const u8), ((b"tdls_activate_add_peer\0".as_ptr()) as *const u8), mac);
                status = (((4 as i32)) as u32);
                break '__lbl_addrsp;
            }
            if (((((*(peer)).link_status) > ((((3 as i32)) as u32)))) || (((((*(peer)).valid_entry) as i32)) != 0)) {
                qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: link_status %d add peer ignored\0".as_ptr()) as *const u8), ((b"tdls_activate_add_peer\0".as_ptr()) as *const u8), (*(peer)).link_status);
                status = (0 as u32);
                break '__lbl_addrsp;
            }
            if !(tdls_is_progress(vdev_obj, mac, (((1 as i32)) as u8))).is_null() {
                qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: %pM TDLS setuping. Req declined.\0".as_ptr()) as *const u8), ((b"tdls_activate_add_peer\0".as_ptr()) as *const u8), mac);
                status = (((12 as i32)) as u32);
                break '__lbl_setlink;
            }
            curr_tdls_peers = tdls_get_connected_peer_count(soc_obj);
            if (((((*(soc_obj)).max_num_tdls_sta) as i32)) <= (((curr_tdls_peers) as i32))) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: %pM Request declined. Current %d, Max allowed %d.\0".as_ptr()) as *const u8), ((b"tdls_activate_add_peer\0".as_ptr()) as *const u8), mac, ((curr_tdls_peers) as i32), (((*(soc_obj)).max_num_tdls_sta) as i32));
                status = (((12 as i32)) as u32);
                break '__lbl_setlink;
            }
            tdls_set_peer_link_status(peer, (((3 as i32)) as u32), (0 as i32));
            status = tdls_pe_add_peer(req);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: %pM add peer failed with status %d\0".as_ptr()) as *const u8), ((b"tdls_activate_add_peer\0".as_ptr()) as *const u8), mac, status);
                break '__lbl_setlink;
            }
            return (0 as u32);
        } // label: setlink
        tdls_set_link_status(vdev_obj, mac, (0 as u32), ((-1i128) as i32));
    } // label: addrsp
    if ((*(soc_obj)).tdls_event_cb).is_some() {
        (ind).status = status;
        (ind).vdev = (*(req)).vdev;
        (((*(soc_obj)).tdls_event_cb).unwrap_unchecked())((*(soc_obj)).tdls_evt_cb_data, (((3 as i32)) as u32), (((&raw mut (ind))) as *mut tdls_osif_indication));
    }
    return (((12 as i32)) as u32);
    0 as u32
}

// source line 731
unsafe extern "C" fn tdls_add_peer_serialize_callback(mut cmd: *mut wlan_serialization_command, mut reason: u32) -> u32 {
    let mut req: *mut tdls_add_peer_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_add_peer_request);
    let mut status: u32 = (0 as u32);
    if (((!(!(cmd).is_null()))) || ((!(!((*(cmd)).umac_cmd).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: cmd: %pK, reason: %d\0".as_ptr()) as *const u8), ((b"tdls_add_peer_serialize_callback\0".as_ptr()) as *const u8), cmd, reason);
        return (((29 as i32)) as u32);
    }
    req = (((*(cmd)).umac_cmd) as *mut tdls_add_peer_request);
    match ((reason) as i128) {
        0 => '__kf_sw_1: {
            status = tdls_activate_add_peer(req);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            status = tdls_internal_add_peer_rsp(req, (((16 as i32)) as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = tdls_internal_add_peer_rsp(req, (((16 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            wlan_objmgr_vdev_release_ref((*(req)).vdev, (((17 as i32)) as u32));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                }
            }
            status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 781
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_reset_nss(mut tdls_soc: *mut tdls_soc_priv_obj, mut action_code: u8) {
    if (!(!(tdls_soc).is_null())) {
        return;
    }
    if (((((3 as i32)) != (((action_code) as i32)))) || ((!((*(tdls_soc)).tdls_nss_switch_in_progress)))) {
        return;
    }
    if (((*(tdls_soc)).tdls_teardown_peers_cnt) != ((0 as i32))) {
        { let __lp = ((&raw mut (*(tdls_soc)).tdls_teardown_peers_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    if (((*(tdls_soc)).tdls_teardown_peers_cnt) == ((0 as i32))) {
        if (((*(tdls_soc)).tdls_nss_transition_mode) == ((((2 as i32)) as u32))) {
            qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: TDLS NSS switch is fully completed\0".as_ptr()) as *const u8), ((b"tdls_reset_nss\0".as_ptr()) as *const u8));
            (*(tdls_soc)).tdls_nss_switch_in_progress = ((0 as i32)) != 0;
            (*(tdls_soc)).tdls_nss_teardown_complete = ((0 as i32)) != 0;
        } else {
            qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: teardown done & NSS switch in progress\0".as_ptr()) as *const u8), ((b"tdls_reset_nss\0".as_ptr()) as *const u8));
            (*(tdls_soc)).tdls_nss_teardown_complete = ((1 as i32)) != 0;
        }
        (*(tdls_soc)).tdls_nss_transition_mode = (0 as u32);
    }
}

// source line 824
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_cap(mut tdls_vdev: *mut tdls_vdev_priv_obj, mut mac: *const u8, mut cap: i32) -> i32 {
    let mut curr_peer: *mut tdls_peer = tdls_get_peer(tdls_vdev, mac);
    if (!(!(curr_peer).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: curr_peer is NULL\0".as_ptr()) as *const u8), ((b"tdls_set_cap\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(curr_peer)).tdls_support = cap;
    return (0 as i32);
}

// source line 839
unsafe extern "C" fn tdls_validate_setup_frames(mut tdls_soc: *mut tdls_soc_priv_obj, mut tdls_validate: *mut tdls_validate_action_req) -> i32 {
    if (((0 as i32)) == ((((*(tdls_validate)).action_code) as i32))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: %pM TDLS Max peer already connected. action (%d) declined. Num of peers (%d), Max allowed (%d).\0".as_ptr()) as *const u8), ((b"tdls_validate_setup_frames\0".as_ptr()) as *const u8), (((&raw mut (*(tdls_validate)).peer_mac)) as *mut u8), (((*(tdls_validate)).action_code) as i32), (((*(tdls_soc)).connected_peer_count) as i32), (((*(tdls_soc)).max_num_tdls_sta) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    (*(tdls_validate)).status_code = (((1 as i32)) as u8);
    qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: %pM TDLS Max peer already connected, send response status (%d). Num of peers (%d), Max allowed (%d).\0".as_ptr()) as *const u8), ((b"tdls_validate_setup_frames\0".as_ptr()) as *const u8), (((&raw mut (*(tdls_validate)).peer_mac)) as *mut u8), (((*(tdls_validate)).action_code) as i32), (((*(tdls_soc)).connected_peer_count) as i32), (((*(tdls_soc)).max_num_tdls_sta) as i32));
    return ((1 as i32)).wrapping_neg();
}

// source line 870
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_validate_mgmt_request(mut tdls_mgmt_req: *mut tdls_action_frame_request) -> i32 {
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut temp_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (*(tdls_mgmt_req)).vdev;
    let mut tdls_validate: *mut tdls_validate_action_req = (((&raw mut (*(tdls_mgmt_req)).chk_frame)) as *mut tdls_validate_action_req);
    if (((0 as u32)) != (tdls_get_vdev_objects(vdev, (((&raw mut (tdls_vdev))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc))) as *mut *mut tdls_soc_priv_obj)))) {
        return ((524 as i32)).wrapping_neg();
    }
    if (!(tdls_is_vdev_allowed_to_tx(vdev))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: STA is not connected or not authenticated.\0".as_ptr()) as *const u8), ((b"tdls_validate_mgmt_request\0".as_ptr()) as *const u8));
        return ((11 as i32)).wrapping_neg();
    }
    if mlo_mgr_is_link_switch_in_progress(vdev) {
        qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: vdev:%d Link Switch in progress. TDLS is not allowed\0".as_ptr()) as *const u8), ((b"tdls_validate_mgmt_request\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return ((11 as i32)).wrapping_neg();
    }
    if (((3 as i32)) != ((((*(tdls_validate)).action_code) as i32))) {
        if (!(tdls_check_is_tdls_allowed(vdev))) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: TDLS not allowed, reject MGMT, action = %d\0".as_ptr()) as *const u8), ((b"tdls_validate_mgmt_request\0".as_ptr()) as *const u8), (((*(tdls_validate)).action_code) as i32));
            return ((1 as i32)).wrapping_neg();
        }
        if (((((0 as u32)) == ((*(tdls_soc)).tdls_current_mode))) || ((((((1 as i32)) as u32)) == ((*(tdls_soc)).tdls_current_mode)))) {
            qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: %pM TDLS mode is disabled. action %d declined.\0".as_ptr()) as *const u8), ((b"tdls_validate_mgmt_request\0".as_ptr()) as *const u8), (((&raw mut (*(tdls_validate)).peer_mac)) as *mut u8), (((*(tdls_validate)).action_code) as i32));
            return ((524 as i32)).wrapping_neg();
        }
        if (*(tdls_soc)).tdls_nss_switch_in_progress {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: nss switch in progress, action %d declined %pM\0".as_ptr()) as *const u8), ((b"tdls_validate_mgmt_request\0".as_ptr()) as *const u8), (((*(tdls_validate)).action_code) as i32), (((&raw mut (*(tdls_validate)).peer_mac)) as *mut u8));
            return ((11 as i32)).wrapping_neg();
        }
    }
    if (((((0 as i32)) <= ((((*(tdls_validate)).action_code) as i32)))) && ((((2 as i32)) >= ((((*(tdls_validate)).action_code) as i32))))) {
        if ((!(tdls_is_progress(tdls_vdev, (((((&raw mut (*(tdls_validate)).peer_mac)) as *mut u8)) as *const u8), (((1 as i32)) as u8))).is_null()) && ((((((*(tdls_validate)).status_code) as i32)) == ((0 as i32))))) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: setup is ongoing. action %d declined for %pM\0".as_ptr()) as *const u8), ((b"tdls_validate_mgmt_request\0".as_ptr()) as *const u8), (((*(tdls_validate)).action_code) as i32), (((&raw mut (*(tdls_validate)).peer_mac)) as *mut u8));
            return ((1 as i32)).wrapping_neg();
        }
    }
    vdev_id = wlan_vdev_get_id(vdev);
    if (!((((*(tdls_soc)).tdls_wmm_cb).unwrap_unchecked())(vdev_id))) {
        __qdf_trace_noop((0 as u32), ((b"admission ctrl set to VI, send the frame with least AC (BK) for action %d\0".as_ptr()) as *const u8), (((*(tdls_validate)).action_code) as i32));
        (*(tdls_mgmt_req)).use_default_ac = ((0 as i32)) != 0;
    } else {
        (*(tdls_mgmt_req)).use_default_ac = ((1 as i32)) != 0;
    }
    if (((((0 as i32)) == ((((*(tdls_validate)).action_code) as i32)))) || ((((1 as i32)) == ((((*(tdls_validate)).action_code) as i32))))) {
        if (((((*(tdls_soc)).max_num_tdls_sta) as i32)) <= ((((*(tdls_soc)).connected_peer_count) as i32))) {
            status = ((tdls_validate_setup_frames(tdls_soc, tdls_validate)) as u32);
            if (((0 as u32)) != (status)) {
                return ((status) as i32);
            }
        } else {
            curr_peer = tdls_find_peer(tdls_vdev, (((((&raw mut (*(tdls_validate)).peer_mac)) as *mut u8)) as *const u8));
            if !(curr_peer).is_null() {
                if (((((((4 as i32)) as u32)) == ((*(curr_peer)).link_status))) || ((((((5 as i32)) as u32)) == ((*(curr_peer)).link_status)))) {
                    qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: %pM already connected action %d declined.\0".as_ptr()) as *const u8), ((b"tdls_validate_mgmt_request\0".as_ptr()) as *const u8), (((&raw mut (*(tdls_validate)).peer_mac)) as *mut u8), (((*(tdls_validate)).action_code) as i32));
                    return ((1 as i32)).wrapping_neg();
                }
            }
        }
    }
    __qdf_trace_noop((0 as u32), ((b"tdls_mgmt %pM action %d, dialog_token %d status %d, len = %zu\0".as_ptr()) as *const u8), (((&raw mut (*(tdls_validate)).peer_mac)) as *mut u8), (((*(tdls_validate)).action_code) as i32), (((*(tdls_validate)).dialog_token) as i32), (((*(tdls_validate)).status_code) as i32), (*(tdls_validate)).len);
    (*(tdls_validate)).responder = (0 as i32);
    if (((3 as i32)) == ((((*(tdls_validate)).action_code) as i32))) {
        temp_peer = tdls_find_peer(tdls_vdev, (((((&raw mut (*(tdls_validate)).peer_mac)) as *mut u8)) as *const u8));
        if (!(!(temp_peer).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: %pM peer doesn't exist\0".as_ptr()) as *const u8), ((b"tdls_validate_mgmt_request\0".as_ptr()) as *const u8), (((&raw mut (*(tdls_validate)).peer_mac)) as *mut u8));
            return ((1 as i32)).wrapping_neg();
        }
        if (((((((4 as i32)) as u32)) == ((*(temp_peer)).link_status))) || ((((((5 as i32)) as u32)) == ((*(temp_peer)).link_status)))) {
            (*(tdls_validate)).responder = (((*(temp_peer)).is_responder) as i32);
        } else {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: %pM peer doesn't exist or not connected %d dialog_token %d status %d, tdls_validate->len = %zu\0".as_ptr()) as *const u8), ((b"tdls_validate_mgmt_request\0".as_ptr()) as *const u8), (((&raw mut (*(tdls_validate)).peer_mac)) as *mut u8), (*(temp_peer)).link_status, (((*(tdls_validate)).dialog_token) as i32), (((*(tdls_validate)).status_code) as i32), (*(tdls_validate)).len);
            return ((1 as i32)).wrapping_neg();
        }
    }
    if (((((((((1 as i32)) == ((((*(tdls_validate)).action_code) as i32)))) || ((((2 as i32)) == ((((*(tdls_validate)).action_code) as i32)))))) || ((((14 as i32)) == ((((*(tdls_validate)).action_code) as i32)))))) || ((((10 as i32)) == ((((*(tdls_validate)).action_code) as i32))))) {
        if (((10 as i32)) != ((((*(tdls_validate)).action_code) as i32))) {
            tdls_set_cap(tdls_vdev, (((((&raw mut (*(tdls_validate)).peer_mac)) as *mut u8)) as *const u8), (1 as i32));
        }
    }
    return (0 as i32);
}

// source line 1028
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_add_peer(mut req: *mut tdls_add_peer_request) -> u32 {
    let mut cmd: wlan_serialization_command = core::mem::zeroed::<wlan_serialization_command>();
    let mut ser_cmd_status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_free_req: {
        '__lbl_error: {
            cmd = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
            status = (((4 as i32)) as u32);
            if (((!(!(req).is_null()))) || ((!(!((*(req)).vdev).is_null())))) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: req: %pK\0".as_ptr()) as *const u8), ((b"tdls_process_add_peer\0".as_ptr()) as *const u8), req);
                break '__lbl_free_req;
            }
            vdev = (*(req)).vdev;
            if (!(tdls_check_is_tdls_allowed(vdev))) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: TDLS not allowed, reject add station for vdev: %d\0".as_ptr()) as *const u8), ((b"tdls_process_add_peer\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
                break '__lbl_error;
            }
            if mlo_mgr_is_link_switch_in_progress(vdev) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Link Switch in progress, reject add sta for vdev: %d\0".as_ptr()) as *const u8), ((b"tdls_process_add_peer\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
                break '__lbl_error;
            }
            psoc = wlan_vdev_get_psoc(vdev);
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: can't get psoc\0".as_ptr()) as *const u8), ((b"tdls_process_add_peer\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            status = (0 as u32);
            (cmd).cmd_type = (((13 as i32)) as u32);
            (cmd).cmd_id = (0 as u32);
            (cmd).cmd_cb = Some(tdls_add_peer_serialize_callback);
            (cmd).umac_cmd = ((req) as *mut core::ffi::c_void);
            (cmd).source = (((10 as i32)) as u32);
            wlan_serialization_command::__bf_set_is_high_priority((((&raw mut (cmd))) as *mut wlan_serialization_command), (0 as u8));
            (cmd).cmd_timeout_duration = (((4000 as i32)) as u32);
            (cmd).vdev = vdev;
            wlan_serialization_command::__bf_set_is_blocking((((&raw mut (cmd))) as *mut wlan_serialization_command), (((1 as i32)) as u8));
            ser_cmd_status = wlan_serialization_request((((&raw mut (cmd))) as *mut wlan_serialization_command));
            __qdf_trace_noop((0 as u32), ((b"req: 0x%pK wlan_serialization_request status:%d\0".as_ptr()) as *const u8), req, ser_cmd_status);
            match ((ser_cmd_status) as i128) {
                0 => '__kf_sw_1: {
                    break '__kf_sw_1;
                },
                1 => '__kf_sw_1: {
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    break '__lbl_error;
                },
            }
            return status;
        } // label: error
        status = tdls_internal_add_peer_rsp(req, (((16 as i32)) as u32));
        wlan_objmgr_vdev_release_ref((*(req)).vdev, (((17 as i32)) as u32));
    } // label: free_req
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1097
unsafe extern "C" fn tdls_activate_update_peer(mut req: *mut tdls_update_peer_request) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut curr_tdls_peers: u16 = 0 as u16;
    let mut mac: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut update_peer: *mut tdls_update_peer_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_update_peer_params);
    let mut ind: tdls_osif_indication = core::mem::zeroed::<tdls_osif_indication>();
    '__lbl_updatersp: {
        '__lbl_setlink: {
            if (!(!((*(req)).vdev).is_null())) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev object NULL when add TDLS peer\0".as_ptr()) as *const u8), ((b"tdls_activate_update_peer\0".as_ptr()) as *const u8));
                {
                    {
                    }
                }
                return (((29 as i32)) as u32);
            }
            mac = (((((&raw mut ((*(req)).update_peer_req).peer_addr)) as *mut u8)) as *const u8);
            vdev = (*(req)).vdev;
            soc_obj = wlan_vdev_get_tdls_soc_obj(vdev);
            vdev_obj = wlan_vdev_get_tdls_vdev_obj(vdev);
            if (((!(!(soc_obj).is_null()))) || ((!(!(vdev_obj).is_null())))) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: soc_obj: %pK, vdev_obj: %pK\0".as_ptr()) as *const u8), ((b"tdls_activate_update_peer\0".as_ptr()) as *const u8), soc_obj, vdev_obj);
                return (((4 as i32)) as u32);
            }
            status = tdls_validate_current_mode(soc_obj);
            if (((0 as u32)) != (status)) {
                break '__lbl_updatersp;
            }
            curr_peer = tdls_find_peer(vdev_obj, mac);
            if (!(!(curr_peer).is_null())) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: %pM not exist. return invalid\0".as_ptr()) as *const u8), ((b"tdls_activate_update_peer\0".as_ptr()) as *const u8), mac);
                status = (((4 as i32)) as u32);
                break '__lbl_updatersp;
            }
            if (((((*(curr_peer)).link_status) == ((((5 as i32)) as u32)))) || ((!((*(curr_peer)).valid_entry)))) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: %pM link %d. update peer rejected\0".as_ptr()) as *const u8), ((b"tdls_activate_update_peer\0".as_ptr()) as *const u8), mac, (*(curr_peer)).link_status);
                status = (((12 as i32)) as u32);
                break '__lbl_updatersp;
            }
            if (((((*(curr_peer)).link_status) == ((((4 as i32)) as u32)))) && (((((*(curr_peer)).valid_entry) as i32)) != 0)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: %pM link %d. update peer is igonored as tdls state is already connected \0".as_ptr()) as *const u8), ((b"tdls_activate_update_peer\0".as_ptr()) as *const u8), mac, (*(curr_peer)).link_status);
                status = (0 as u32);
                break '__lbl_updatersp;
            }
            if !(tdls_is_progress(vdev_obj, mac, (((1 as i32)) as u8))).is_null() {
                qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: %pM TDLS setuping. Req declined.\0".as_ptr()) as *const u8), ((b"tdls_activate_update_peer\0".as_ptr()) as *const u8), mac);
                status = (((12 as i32)) as u32);
                break '__lbl_setlink;
            }
            curr_tdls_peers = tdls_get_connected_peer_count(soc_obj);
            if (((((*(soc_obj)).max_num_tdls_sta) as i32)) <= (((curr_tdls_peers) as i32))) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: %pM Request declined. Current: %d, Max allowed: %d.\0".as_ptr()) as *const u8), ((b"tdls_activate_update_peer\0".as_ptr()) as *const u8), mac, ((curr_tdls_peers) as i32), (((*(soc_obj)).max_num_tdls_sta) as i32));
                status = (((12 as i32)) as u32);
                break '__lbl_setlink;
            }
            update_peer = (((&raw mut (*(req)).update_peer_req)) as *mut tdls_update_peer_params);
            if ((*(update_peer)).htcap_present) != 0 {
                (*(curr_peer)).spatial_streams = (*((((&raw mut ((*(update_peer)).ht_cap).mcsset)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
            }
            tdls_set_peer_caps(vdev_obj, mac, (((&raw mut (*(req)).update_peer_req)) as *mut tdls_update_peer_params));
            status = tdls_pe_update_peer(req);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: %pM update peer failed with status %d\0".as_ptr()) as *const u8), ((b"tdls_activate_update_peer\0".as_ptr()) as *const u8), mac, status);
                break '__lbl_setlink;
            }
            return (0 as u32);
        } // label: setlink
        tdls_set_link_status(vdev_obj, mac, (0 as u32), ((-1i128) as i32));
    } // label: updatersp
    if ((*(soc_obj)).tdls_event_cb).is_some() {
        (ind).status = status;
        (ind).vdev = vdev;
        (((*(soc_obj)).tdls_event_cb).unwrap_unchecked())((*(soc_obj)).tdls_evt_cb_data, (((3 as i32)) as u32), (((&raw mut (ind))) as *mut tdls_osif_indication));
    }
    return (((12 as i32)) as u32);
    0 as u32
}

// source line 1200
unsafe extern "C" fn tdls_update_peer_serialize_callback(mut cmd: *mut wlan_serialization_command, mut reason: u32) -> u32 {
    let mut req: *mut tdls_update_peer_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_update_peer_request);
    let mut status: u32 = (0 as u32);
    if (((!(!(cmd).is_null()))) || ((!(!((*(cmd)).umac_cmd).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: cmd: %pK, reason: %d\0".as_ptr()) as *const u8), ((b"tdls_update_peer_serialize_callback\0".as_ptr()) as *const u8), cmd, reason);
        return (((29 as i32)) as u32);
    }
    req = (((*(cmd)).umac_cmd) as *mut tdls_update_peer_request);
    match ((reason) as i128) {
        0 => '__kf_sw_1: {
            status = tdls_activate_update_peer(req);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            status = tdls_internal_update_peer_rsp(req, (((16 as i32)) as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = tdls_internal_update_peer_rsp(req, (((16 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            wlan_objmgr_vdev_release_ref((*(req)).vdev, (((17 as i32)) as u32));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                }
            }
            status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_update_peer(mut req: *mut tdls_update_peer_request) -> u32 {
    let mut cmd: wlan_serialization_command = core::mem::zeroed::<wlan_serialization_command>();
    let mut ser_cmd_status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    '__lbl_free_req: {
        '__lbl_error: {
            cmd = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
            status = (0 as u32);
            if (((!(!(req).is_null()))) || ((!(!((*(req)).vdev).is_null())))) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: req: %pK\0".as_ptr()) as *const u8), ((b"tdls_process_update_peer\0".as_ptr()) as *const u8), req);
                status = (((16 as i32)) as u32);
                break '__lbl_free_req;
            }
            vdev = (*(req)).vdev;
            (cmd).cmd_type = (((13 as i32)) as u32);
            (cmd).cmd_id = (0 as u32);
            (cmd).cmd_cb = Some(tdls_update_peer_serialize_callback);
            (cmd).umac_cmd = ((req) as *mut core::ffi::c_void);
            (cmd).source = (((10 as i32)) as u32);
            wlan_serialization_command::__bf_set_is_high_priority((((&raw mut (cmd))) as *mut wlan_serialization_command), (0 as u8));
            (cmd).cmd_timeout_duration = (((4000 as i32)) as u32);
            (cmd).vdev = (*(req)).vdev;
            wlan_serialization_command::__bf_set_is_blocking((((&raw mut (cmd))) as *mut wlan_serialization_command), (((1 as i32)) as u8));
            ser_cmd_status = wlan_serialization_request((((&raw mut (cmd))) as *mut wlan_serialization_command));
            __qdf_trace_noop((0 as u32), ((b"req: 0x%pK wlan_serialization_request status:%d\0".as_ptr()) as *const u8), req, ser_cmd_status);
            match ((ser_cmd_status) as i128) {
                0 => '__kf_sw_1: {
                    break '__kf_sw_1;
                },
                1 => '__kf_sw_1: {
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    break '__lbl_error;
                },
            }
            return status;
        } // label: error
        status = tdls_internal_update_peer_rsp(req, (((16 as i32)) as u32));
        wlan_objmgr_vdev_release_ref((*(req)).vdev, (((17 as i32)) as u32));
    } // label: free_req
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1301
unsafe extern "C" fn tdls_activate_del_peer(mut req: *mut tdls_oper_request) -> u32 {
    let mut request: tdls_del_peer_request = { let mut __init: tdls_del_peer_request = core::mem::zeroed();
__init.vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    (request).vdev = (*(req)).vdev;
    ((request).del_peer_req).peer_addr = (((((&raw mut (*(req)).peer_addr)) as *mut u8)) as *const u8);
    return tdls_pe_del_peer((((&raw mut (request))) as *mut tdls_del_peer_request));
}

// source line 1312
unsafe extern "C" fn tdls_del_peer_serialize_callback(mut cmd: *mut wlan_serialization_command, mut reason: u32) -> u32 {
    let mut req: *mut tdls_oper_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_oper_request);
    let mut status: u32 = (0 as u32);
    if (((!(!(cmd).is_null()))) || ((!(!((*(cmd)).umac_cmd).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: cmd: %pK, reason: %d\0".as_ptr()) as *const u8), ((b"tdls_del_peer_serialize_callback\0".as_ptr()) as *const u8), cmd, reason);
        return (((29 as i32)) as u32);
    }
    req = (((*(cmd)).umac_cmd) as *mut tdls_oper_request);
    match ((reason) as i128) {
        0 => '__kf_sw_1: {
            status = tdls_activate_del_peer(req);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            status = tdls_internal_del_peer_rsp(req);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = tdls_internal_del_peer_rsp(req);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            wlan_objmgr_vdev_release_ref((*(req)).vdev, (((17 as i32)) as u32));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                }
            }
            status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_del_peer(mut req: *mut tdls_oper_request) -> u32 {
    let mut cmd: wlan_serialization_command = core::mem::zeroed::<wlan_serialization_command>();
    let mut ser_cmd_status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut status: u32 = 0 as u32;
    '__lbl_free_req: {
        '__lbl_error: {
            cmd = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
            status = (0 as u32);
            if (((!(!(req).is_null()))) || ((!(!((*(req)).vdev).is_null())))) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: req: %pK\0".as_ptr()) as *const u8), ((b"tdls_process_del_peer\0".as_ptr()) as *const u8), req);
                status = (((4 as i32)) as u32);
                break '__lbl_free_req;
            }
            vdev = (*(req)).vdev;
            vdev_obj = wlan_vdev_get_tdls_vdev_obj(vdev);
            soc_obj = wlan_vdev_get_tdls_soc_obj(vdev);
            if (((!(!(vdev_obj).is_null()))) || ((!(!(soc_obj).is_null())))) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls vdev_obj: %pK soc_obj: %pK\0".as_ptr()) as *const u8), ((b"tdls_process_del_peer\0".as_ptr()) as *const u8), vdev_obj, soc_obj);
                status = (((29 as i32)) as u32);
                break '__lbl_error;
            }
            mac = (((&raw mut (*(req)).peer_addr)) as *mut u8);
            peer = tdls_find_peer(vdev_obj, ((mac) as *const u8));
            if (!(!(peer).is_null())) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: %pM not found, ignore NL80211_TDLS_ENABLE_LINK\0".as_ptr()) as *const u8), ((b"tdls_process_del_peer\0".as_ptr()) as *const u8), mac);
                status = (((4 as i32)) as u32);
                break '__lbl_error;
            }
            if (!((*(peer)).valid_entry)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid peer:%pM link state %d\0".as_ptr()) as *const u8), ((b"tdls_process_del_peer\0".as_ptr()) as *const u8), mac, (*(peer)).link_status);
                status = (((4 as i32)) as u32);
                break '__lbl_error;
            }
            if ((*(soc_obj)).tdls_dp_vdev_update).is_some() {
                (((*(soc_obj)).tdls_dp_vdev_update).unwrap_unchecked())((((((&raw mut (*(soc_obj)).soc)) as *mut *mut wlan_objmgr_psoc)) as *mut core::ffi::c_void), wlan_vdev_get_id(vdev), (*(soc_obj)).tdls_update_dp_vdev_flags, ((0 as i32)) != 0);
            }
            (cmd).cmd_type = (((14 as i32)) as u32);
            (cmd).cmd_id = (0 as u32);
            (cmd).cmd_cb = Some(tdls_del_peer_serialize_callback);
            (cmd).umac_cmd = ((req) as *mut core::ffi::c_void);
            (cmd).source = (((10 as i32)) as u32);
            wlan_serialization_command::__bf_set_is_high_priority((((&raw mut (cmd))) as *mut wlan_serialization_command), (0 as u8));
            (cmd).cmd_timeout_duration = (((9000 as i32)) as u32);
            (cmd).vdev = vdev;
            wlan_serialization_command::__bf_set_is_blocking((((&raw mut (cmd))) as *mut wlan_serialization_command), (((1 as i32)) as u8));
            ser_cmd_status = wlan_serialization_request((((&raw mut (cmd))) as *mut wlan_serialization_command));
            __qdf_trace_noop((0 as u32), ((b"req: 0x%pK wlan_serialization_request status:%d\0".as_ptr()) as *const u8), req, ser_cmd_status);
            match ((ser_cmd_status) as i128) {
                0 => '__kf_sw_1: {
                    break '__kf_sw_1;
                },
                1 => '__kf_sw_1: {
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    break '__lbl_error;
                },
            }
            return status;
        } // label: error
        status = tdls_internal_del_peer_rsp(req);
        wlan_objmgr_vdev_release_ref((*(req)).vdev, (((17 as i32)) as u32));
    } // label: free_req
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1455
unsafe extern "C" fn tdls_update_peer_rsp(mut rsp: *mut tdls_add_sta_rsp) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut ind: tdls_osif_indication = core::mem::zeroed::<tdls_osif_indication>();
    '__lbl_error: {
        status = (0 as u32);
        psoc = (*(rsp)).psoc;
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"tdls_update_peer_rsp\0".as_ptr()) as *const u8));
            {
                {
                }
            }
            return (((16 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(rsp)).session_id, (((16 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev: %d\0".as_ptr()) as *const u8), ((b"tdls_update_peer_rsp\0".as_ptr()) as *const u8), (((*(rsp)).session_id) as i32));
            status = (((4 as i32)) as u32);
            break '__lbl_error;
        }
        tdls_release_serialization_command(vdev, (((13 as i32)) as u32));
        wlan_objmgr_vdev_release_ref(vdev, (((16 as i32)) as u32));
    } // label: error
    soc_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if ((!(soc_obj).is_null()) && (((*(soc_obj)).tdls_event_cb).is_some())) {
        (ind).status = (*(rsp)).status_code;
        (ind).vdev = vdev;
        (((*(soc_obj)).tdls_event_cb).unwrap_unchecked())((*(soc_obj)).tdls_evt_cb_data, (((3 as i32)) as u32), (((&raw mut (ind))) as *mut tdls_osif_indication));
    }
    __qdf_mem_free(((rsp) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_send_mgmt_rsp(mut rsp: *mut tdls_send_mgmt_rsp) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut ind: tdls_osif_indication = core::mem::zeroed::<tdls_osif_indication>();
    '__lbl_free_rsp: {
        tdls_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
        status = (0 as u32);
        psoc = (*(rsp)).psoc;
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(rsp)).vdev_id, (((16 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev\0".as_ptr()) as *const u8), ((b"tdls_process_send_mgmt_rsp\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            __qdf_mem_free(((rsp) as *mut core::ffi::c_void));
            return status;
        }
        tdls_soc = wlan_psoc_get_tdls_soc_obj(psoc);
        tdls_vdev = wlan_vdev_get_tdls_vdev_obj(vdev);
        if (((!(!(tdls_soc).is_null()))) || ((!(!(tdls_vdev).is_null())))) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: soc object:%pK, vdev object:%pK\0".as_ptr()) as *const u8), ((b"tdls_process_send_mgmt_rsp\0".as_ptr()) as *const u8), tdls_soc, tdls_vdev);
            status = (((16 as i32)) as u32);
        }
        tdls_release_serialization_command(vdev, (((12 as i32)) as u32));
        if (((0 as u32)) == ((*(rsp)).status_code)) {
            break '__lbl_free_rsp;
        }
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: send mgmt failed. status code(=%d)\0".as_ptr()) as *const u8), ((b"tdls_process_send_mgmt_rsp\0".as_ptr()) as *const u8), (*(rsp)).status_code);
        status = (((16 as i32)) as u32);
        if ((!(tdls_soc).is_null()) && (((*(tdls_soc)).tdls_event_cb).is_some())) {
            (ind).vdev = vdev;
            (ind).status = status;
            (((*(tdls_soc)).tdls_event_cb).unwrap_unchecked())((*(tdls_soc)).tdls_evt_cb_data, (((1 as i32)) as u32), (((&raw mut (ind))) as *mut tdls_osif_indication));
        }
    } // label: free_rsp
    __qdf_mem_free(((rsp) as *mut core::ffi::c_void));
    wlan_objmgr_vdev_release_ref(vdev, (((16 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_send_mgmt_tx_completion(mut tx_complete: *mut tdls_mgmt_tx_completion_ind) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut ind: tdls_osif_indication = core::mem::zeroed::<tdls_osif_indication>();
    '__lbl_free_tx_complete: {
        tdls_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
        status = (0 as u32);
        psoc = (*(tx_complete)).psoc;
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(tx_complete)).vdev_id, (((16 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev\0".as_ptr()) as *const u8), ((b"tdls_send_mgmt_tx_completion\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_free_tx_complete;
        }
        tdls_soc = wlan_psoc_get_tdls_soc_obj(psoc);
        tdls_vdev = wlan_vdev_get_tdls_vdev_obj(vdev);
        if (((!(!(tdls_soc).is_null()))) || ((!(!(tdls_vdev).is_null())))) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: soc object:%pK, vdev object:%pK\0".as_ptr()) as *const u8), ((b"tdls_send_mgmt_tx_completion\0".as_ptr()) as *const u8), tdls_soc, tdls_vdev);
            status = (((16 as i32)) as u32);
        }
        if ((!(tdls_soc).is_null()) && (((*(tdls_soc)).tdls_event_cb).is_some())) {
            (ind).vdev = vdev;
            (ind).status = (*(tx_complete)).tx_complete_status;
            (((*(tdls_soc)).tdls_event_cb).unwrap_unchecked())((*(tdls_soc)).tdls_evt_cb_data, (((1 as i32)) as u32), (((&raw mut (ind))) as *mut tdls_osif_indication));
        }
        wlan_objmgr_vdev_release_ref(vdev, (((16 as i32)) as u32));
    } // label: free_tx_complete
    __qdf_mem_free(((tx_complete) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1597
unsafe extern "C" fn tdls_add_peer_rsp(mut rsp: *mut tdls_add_sta_rsp) -> u32 {
    let mut sta_idx: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut conn_rec: *mut tdls_conn_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_conn_info);
    let mut status: u32 = 0 as u32;
    let mut ind: tdls_osif_indication = core::mem::zeroed::<tdls_osif_indication>();
    '__lbl_error: {
        '__lbl_cmddone: {
            soc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
            status = (0 as u32);
            psoc = (*(rsp)).psoc;
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(rsp)).session_id, (((16 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev: %d\0".as_ptr()) as *const u8), ((b"tdls_add_peer_rsp\0".as_ptr()) as *const u8), (((*(rsp)).session_id) as i32));
                status = (((4 as i32)) as u32);
                break '__lbl_error;
            }
            soc_obj = wlan_psoc_get_tdls_soc_obj(psoc);
            vdev_obj = wlan_vdev_get_tdls_vdev_obj(vdev);
            if (((!(!(soc_obj).is_null()))) || ((!(!(vdev_obj).is_null())))) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: soc object:%pK, vdev object:%pK\0".as_ptr()) as *const u8), ((b"tdls_add_peer_rsp\0".as_ptr()) as *const u8), soc_obj, vdev_obj);
                status = (((16 as i32)) as u32);
                break '__lbl_cmddone;
            }
            if ((*(rsp)).status_code) != 0 {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: add sta failed. status code(=%d)\0".as_ptr()) as *const u8), ((b"tdls_add_peer_rsp\0".as_ptr()) as *const u8), (*(rsp)).status_code);
                status = (((16 as i32)) as u32);
            } else {
                conn_rec = (((&raw mut (*(soc_obj)).tdls_conn_info)) as *mut tdls_conn_info);
                {
                    sta_idx = (0 as u8);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = sta_idx; let __nv = (__old).wrapping_add(1); sta_idx = __nv; __old }; }
                        if !(((((sta_idx) as i32)) < ((((*(soc_obj)).max_num_tdls_sta) as i32)))) { break '__kf_loop_1; }
                        if (!(((*(conn_rec).wrapping_offset((sta_idx) as isize))).valid_entry)) {
                            ((*(conn_rec).wrapping_offset((sta_idx) as isize))).session_id = (*(rsp)).session_id;
                            ((*(conn_rec).wrapping_offset((sta_idx) as isize))).valid_entry = ((1 as i32)) != 0;
                            ((*(conn_rec).wrapping_offset((sta_idx) as isize))).index = sta_idx;
                            qdf_copy_macaddr((((&raw mut ((*(conn_rec).wrapping_offset((sta_idx) as isize))).peer_mac)) as *mut qdf_mac_addr), (((((&raw mut (*(rsp)).peermac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                            __qdf_trace_noop((0 as u32), ((b"TDLS: Add sta mac at idx %d%pM\0".as_ptr()) as *const u8), ((sta_idx) as i32), (((&raw mut ((*(rsp)).peermac).bytes)) as *mut u8));
                            break '__kf_loop_1;
                        }
                    }
                }
                if ((((sta_idx) as i32)) < ((((*(soc_obj)).max_num_tdls_sta) as i32))) {
                    status = tdls_set_valid(vdev_obj, (((((&raw mut ((*(rsp)).peermac).bytes)) as *mut u8)) as *const u8));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: set staid failed\0".as_ptr()) as *const u8), ((b"tdls_add_peer_rsp\0".as_ptr()) as *const u8));
                        status = (((16 as i32)) as u32);
                    }
                } else {
                    status = (((16 as i32)) as u32);
                }
            }
        } // label: cmddone
        tdls_release_serialization_command(vdev, (((13 as i32)) as u32));
        wlan_objmgr_vdev_release_ref(vdev, (((16 as i32)) as u32));
    } // label: error
    if ((!(soc_obj).is_null()) && (((*(soc_obj)).tdls_event_cb).is_some())) {
        (ind).vdev = vdev;
        (ind).status = (*(rsp)).status_code;
        (((*(soc_obj)).tdls_event_cb).unwrap_unchecked())((*(soc_obj)).tdls_evt_cb_data, (((3 as i32)) as u32), (((&raw mut (ind))) as *mut tdls_osif_indication));
    }
    __qdf_mem_free(((rsp) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1670
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_add_peer_rsp(mut rsp: *mut tdls_add_sta_rsp) -> u32 {
    __qdf_trace_noop((0 as u32), ((b"peer oper %d\0".as_ptr()) as *const u8), (*(rsp)).tdls_oper);
    if (((*(rsp)).tdls_oper) == ((((1 as i32)) as u32))) {
        return tdls_add_peer_rsp(rsp);
    } else {
        if (((*(rsp)).tdls_oper) == ((((2 as i32)) as u32))) {
            return tdls_update_peer_rsp(rsp);
        }
    }
    return (((4 as i32)) as u32);
}

// source line 1682
unsafe extern "C" fn tdls_process_unforce_link_mode(mut vdev: *mut wlan_objmgr_vdev) {
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut head: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    let mut unforce: bool = false;
    let mut i: i32 = 0 as i32;
    '__lbl_unforce_exit: {
        unforce = ((1 as i32)) != 0;
        tdls_vdev = wlan_vdev_get_tdls_vdev_obj(vdev);
        if (!(!(tdls_vdev).is_null())) {
            return;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
                head = (((((((&raw mut (*(tdls_vdev)).peer_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s);
                status = qdf_list_peek_front(head, (((&raw mut (p_node))) as *mut *mut list_head));
                '__kf_loop_2: while (((0 as u32)) == (status)) {
                    peer = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tdls_peer) };
                    __qdf_trace_noop((0 as u32), ((b"Peer: %pMlink status %d, vdev id %d\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).peer_mac).bytes)) as *mut u8), (*(peer)).link_status, ((wlan_vdev_get_id(vdev)) as i32));
                    if (((((*(peer)).link_status) == ((((4 as i32)) as u32)))) || ((((*(peer)).link_status) == ((((3 as i32)) as u32))))) {
                        unforce = ((0 as i32)) != 0;
                        break '__lbl_unforce_exit;
                    }
                    status = qdf_list_peek_next(head, p_node, (((&raw mut (p_node))) as *mut *mut list_head));
                }
            }
        }
    } // label: unforce_exit
    if unforce {
        __qdf_trace_noop((0 as u32), ((b"try to set vdev %d to unforce\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        tdls_set_link_unforce(vdev);
    }
}

// source line 1724
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_del_peer_rsp(mut rsp: *mut tdls_del_sta_rsp) -> u32 {
    let mut sta_idx: u8 = 0 as u8;
    let mut id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut conn_rec: *mut tdls_conn_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_conn_info);
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut macaddr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ind: tdls_osif_indication = core::mem::zeroed::<tdls_osif_indication>();
    '__lbl_error: {
        '__lbl_cmddone: {
            status = (((16 as i32)) as u32);
            soc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
            curr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
            __qdf_trace_noop((0 as u32), ((b"del peer rsp: vdev %d  peer %pM\0".as_ptr()) as *const u8), (((*(rsp)).session_id) as i32), (((&raw mut ((*(rsp)).peermac).bytes)) as *mut u8));
            psoc = (*(rsp)).psoc;
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(rsp)).session_id, (((16 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev: %d\0".as_ptr()) as *const u8), ((b"tdls_process_del_peer_rsp\0".as_ptr()) as *const u8), (((*(rsp)).session_id) as i32));
                status = (((4 as i32)) as u32);
                break '__lbl_error;
            }
            soc_obj = wlan_psoc_get_tdls_soc_obj(psoc);
            vdev_obj = wlan_vdev_get_tdls_vdev_obj(vdev);
            if (((!(!(soc_obj).is_null()))) || ((!(!(vdev_obj).is_null())))) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: soc object:%pK, vdev object:%pK\0".as_ptr()) as *const u8), ((b"tdls_process_del_peer_rsp\0".as_ptr()) as *const u8), soc_obj, vdev_obj);
                status = (((16 as i32)) as u32);
                break '__lbl_cmddone;
            }
            conn_rec = (((&raw mut (*(soc_obj)).tdls_conn_info)) as *mut tdls_conn_info);
            {
                sta_idx = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = sta_idx; let __nv = (__old).wrapping_add(1); sta_idx = __nv; __old }; }
                    if !(((((sta_idx) as i32)) < ((((*(soc_obj)).max_num_tdls_sta) as i32)))) { break '__kf_loop_1; }
                    if ((((((((*(conn_rec).wrapping_offset((sta_idx) as isize))).session_id) as i32)) != ((((*(rsp)).session_id) as i32)))) || ((qdf_mem_cmp((((((&raw mut (((*(conn_rec).wrapping_offset((sta_idx) as isize))).peer_mac).bytes)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut ((*(rsp)).peermac).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                        continue '__kf_loop_1;
                    }
                    macaddr = (((((&raw mut ((*(rsp)).peermac).bytes)) as *mut u8)) as *const u8);
                    __qdf_trace_noop((0 as u32), ((b"TDLS: del STA with sta_idx %d\0".as_ptr()) as *const u8), ((sta_idx) as i32));
                    curr_peer = tdls_find_peer(vdev_obj, macaddr);
                    if !(curr_peer).is_null() {
                        __qdf_trace_noop((0 as u32), ((b"%pM status is %d\0".as_ptr()) as *const u8), macaddr, (*(curr_peer)).link_status);
                        id = wlan_vdev_get_id(vdev);
                        if (((((((4 as i32)) as u32)) == ((*(curr_peer)).link_status))) || ((((((5 as i32)) as u32)) == ((*(curr_peer)).link_status)))) {
                            tdls_decrement_peer_count(vdev, soc_obj);
                        }
                    }
                    tdls_reset_peer(vdev_obj, macaddr);
                    if (((((*(curr_peer)).sta_kickout_count) as i32)) >= ((3 as i32))) {
                        (*(curr_peer)).tdls_support = ((-1i128) as i32);
                        __qdf_trace_noop((0 as u32), ((b"Sta Kickout Threshold reached, set cap to unsupported\0".as_ptr()) as *const u8));
                    }
                    ((*(conn_rec).wrapping_offset((sta_idx) as isize))).valid_entry = ((0 as i32)) != 0;
                    ((*(conn_rec).wrapping_offset((sta_idx) as isize))).session_id = (((255 as i32)) as u8);
                    ((*(conn_rec).wrapping_offset((sta_idx) as isize))).index = (((255 as i32)) as u8);
                    qdf_mem_zero((((((&raw mut ((*(conn_rec).wrapping_offset((sta_idx) as isize))).peer_mac)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
                    status = (0 as u32);
                    break '__kf_loop_1;
                }
            }
            macaddr = (((((&raw mut ((*(rsp)).peermac).bytes)) as *mut u8)) as *const u8);
            if (!(!(curr_peer).is_null())) {
                curr_peer = tdls_find_peer(vdev_obj, macaddr);
                if !(curr_peer).is_null() {
                    tdls_set_peer_link_status(curr_peer, (0 as u32), (if (((*(curr_peer)).link_status) == ((((5 as i32)) as u32))) { ((-1i128) as i32) } else { ((-5i128) as i32) }));
                }
            }
            tdls_process_unforce_link_mode(vdev);
        } // label: cmddone
        tdls_release_serialization_command(vdev, (((14 as i32)) as u32));
        wlan_objmgr_vdev_release_ref(vdev, (((16 as i32)) as u32));
    } // label: error
    if ((!(soc_obj).is_null()) && (((*(soc_obj)).tdls_event_cb).is_some())) {
        (ind).vdev = vdev;
        (((*(soc_obj)).tdls_event_cb).unwrap_unchecked())((*(soc_obj)).tdls_evt_cb_data, (((4 as i32)) as u32), (((&raw mut (ind))) as *mut tdls_osif_indication));
    }
    __qdf_mem_free(((rsp) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1827
unsafe extern "C" fn tdls_wma_update_peer_state(mut soc_obj: *mut tdls_soc_priv_obj, mut peer_state: *mut tdls_peer_update_state) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = tdls_validate_current_mode(soc_obj);
    if (((0 as u32)) != (status)) {
        return status;
    }
    __qdf_trace_noop((0 as u32), ((b"update TDLS peer %pM vdev %d, state %d\0".as_ptr()) as *const u8), (((&raw mut (*(peer_state)).peer_macaddr)) as *mut u8), (*(peer_state)).vdev_id, (*(peer_state)).peer_state);
    (msg).r#type = (*(soc_obj)).tdls_update_peer_state;
    (msg).reserved = (0 as u16);
    (msg).bodyptr = ((peer_state) as *mut core::ffi::c_void);
    status = scheduler_post_message_debug((0 as u32), (((54 as i32)) as u32), (((54 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1846 as i32), ((b"tdls_wma_update_peer_state\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: scheduler_post_msg failed\0".as_ptr()) as *const u8), ((b"tdls_wma_update_peer_state\0".as_ptr()) as *const u8));
        status = (((16 as i32)) as u32);
    }
    return status;
}

// source line 1855
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_enable_link(mut req: *mut tdls_oper_request) -> u32 {
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut peer_update_param: *mut tdls_peer_update_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer_update_state);
    let mut status: u32 = 0 as u32;
    let mut feature: u32 = 0 as u32;
    let mut id: u8 = 0 as u8;
    '__lbl_error: {
        vdev = (*(req)).vdev;
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL vdev object\0".as_ptr()) as *const u8), ((b"tdls_process_enable_link\0".as_ptr()) as *const u8));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            return (((29 as i32)) as u32);
        }
        vdev_obj = wlan_vdev_get_tdls_vdev_obj(vdev);
        soc_obj = wlan_vdev_get_tdls_soc_obj(vdev);
        if (((!(!(vdev_obj).is_null()))) || ((!(!(soc_obj).is_null())))) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls vdev_obj: %pK soc_obj: %pK\0".as_ptr()) as *const u8), ((b"tdls_process_enable_link\0".as_ptr()) as *const u8), vdev_obj, soc_obj);
            status = (((29 as i32)) as u32);
            break '__lbl_error;
        }
        mac = (((&raw mut (*(req)).peer_addr)) as *mut u8);
        peer = tdls_find_peer(vdev_obj, ((mac) as *const u8));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: %pM not found, ignore NL80211_TDLS_ENABLE_LINK\0".as_ptr()) as *const u8), ((b"tdls_process_enable_link\0".as_ptr()) as *const u8), mac);
            status = (((4 as i32)) as u32);
            break '__lbl_error;
        }
        __qdf_trace_noop((0 as u32), ((b"enable link for peer %pM link state %d\0".as_ptr()) as *const u8), mac, (*(peer)).link_status);
        if (!((*(peer)).valid_entry)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid entry %pM\0".as_ptr()) as *const u8), ((b"tdls_process_enable_link\0".as_ptr()) as *const u8), mac);
            status = (((4 as i32)) as u32);
            break '__lbl_error;
        }
        if (((((*(soc_obj)).connected_peer_count) as i32)) == ((1 as i32))) {
            tdls_set_tdls_offchannelmode(vdev, (2 as i32));
        }
        (*(peer)).tdls_support = (1 as i32);
        if (((((4 as i32)) as u32)) != ((*(peer)).link_status)) {
            tdls_set_peer_link_status(peer, (((4 as i32)) as u32), (0 as i32));
        }
        id = wlan_vdev_get_id(vdev);
        status = (((*(soc_obj)).tdls_reg_peer).unwrap_unchecked())((*(soc_obj)).tdls_peer_context, ((id) as u32), ((mac) as *const u8), (*(peer)).qos);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: TDLS register peer fail, status %d\0".as_ptr()) as *const u8), ((b"tdls_process_enable_link\0".as_ptr()) as *const u8), status);
            break '__lbl_error;
        }
        peer_update_param = ((__qdf_mem_malloc((1092u64), ((b"tdls_process_enable_link\0".as_ptr()) as *const u8), (((1929 as i32)) as u32))) as *mut tdls_peer_update_state);
        if (!(!(peer_update_param).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_error;
        }
        tdls_extract_peer_state_param(peer_update_param, peer);
        status = tdls_wma_update_peer_state(soc_obj, peer_update_param);
        if (((0 as u32)) != (status)) {
            __qdf_mem_free(((peer_update_param) as *mut core::ffi::c_void));
            status = (((12 as i32)) as u32);
            break '__lbl_error;
        }
        tdls_update_6g_power(vdev, soc_obj, ((1 as i32)) != 0);
        tdls_increment_peer_count(soc_obj);
        if (((((((*(soc_obj)).connected_peer_count) as i32)) == ((1 as i32)))) && ((((*(soc_obj)).tdls_osif_update_cb).tdls_osif_conn_update).is_some())) {
            ((((*(soc_obj)).tdls_osif_update_cb).tdls_osif_conn_update).unwrap_unchecked())(vdev);
        }
        feature = ((*(soc_obj)).tdls_configs).tdls_feature_flags;
        if ((*(soc_obj)).tdls_dp_vdev_update).is_some() {
            (((*(soc_obj)).tdls_dp_vdev_update).unwrap_unchecked())((((((&raw mut (*(soc_obj)).soc)) as *mut *mut wlan_objmgr_psoc)) as *mut core::ffi::c_void), wlan_vdev_get_id(vdev), (*(soc_obj)).tdls_update_dp_vdev_flags, ((if (((*(peer)).link_status) == ((((4 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0);
        }
        __qdf_trace_noop((0 as u32), ((b"TDLS buffer sta: %d, uapsd_mask %d\0".as_ptr()) as *const u8), ((feature) & ((((4 as i32)) as u32))), ((*(soc_obj)).tdls_configs).tdls_uapsd_mask);
    } // label: error
    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1981
unsafe extern "C" fn tdls_config_force_peer(mut req: *mut tdls_oper_config_force_peer_request) -> u32 {
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut macaddr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut feature: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut chan_freq: u32 = 0 as u32;
    let mut peer_update_param: *mut tdls_peer_update_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer_update_state);
    '__lbl_error: {
        macaddr = (((((&raw mut (*(req)).peer_addr)) as *mut u8)) as *const u8);
        vdev = (*(req)).vdev;
        pdev = wlan_vdev_get_pdev(vdev);
        vdev_obj = wlan_vdev_get_tdls_vdev_obj(vdev);
        soc_obj = wlan_vdev_get_tdls_soc_obj(vdev);
        if (((((!(!(pdev).is_null()))) || ((!(!(vdev_obj).is_null()))))) || ((!(!(soc_obj).is_null())))) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: pdev: %pK, vdev_obj: %pK, soc_obj: %pK\0".as_ptr()) as *const u8), ((b"tdls_config_force_peer\0".as_ptr()) as *const u8), pdev, vdev_obj, soc_obj);
            return (((4 as i32)) as u32);
        }
        feature = ((*(soc_obj)).tdls_configs).tdls_feature_flags;
        if (((!((((((feature) & ((((128 as i32)) as u32)))) != 0) || ((((feature) & ((((256 as i32)) as u32)))) != 0))))) || ((!((((feature) & ((((64 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: TDLS ext ctrl or Imp Trig not enabled, %x\0".as_ptr()) as *const u8), ((b"tdls_config_force_peer\0".as_ptr()) as *const u8), feature);
            return (((11 as i32)) as u32);
        }
        if (((feature) & ((((256 as i32)) as u32)))) != 0 {
            __qdf_trace_noop((0 as u32), ((b"liberal mode set\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        peer_update_param = ((__qdf_mem_malloc((1092u64), ((b"tdls_config_force_peer\0".as_ptr()) as *const u8), (((2025 as i32)) as u32))) as *mut tdls_peer_update_state);
        if (!(!(peer_update_param).is_null())) {
            return (((2 as i32)) as u32);
        }
        peer = tdls_get_peer(vdev_obj, macaddr);
        if (!(!(peer).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: peer %pM does not exist\0".as_ptr()) as *const u8), ((b"tdls_config_force_peer\0".as_ptr()) as *const u8), macaddr);
            status = (((29 as i32)) as u32);
            break '__lbl_error;
        }
        status = tdls_set_force_peer(vdev_obj, macaddr, ((1 as i32)) != 0);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: set force peer failed\0".as_ptr()) as *const u8), ((b"tdls_config_force_peer\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        (*(peer_update_param)).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
        qdf_mem_copy((((((&raw mut (*(peer_update_param)).peer_macaddr)) as *mut u8)) as *mut core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        (*(peer_update_param)).peer_state = (((3 as i32)) as u32);
        status = tdls_wma_update_peer_state(soc_obj, peer_update_param);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: update peer state failed\0".as_ptr()) as *const u8), ((b"tdls_config_force_peer\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        { let __lp = ((&raw mut (*(soc_obj)).tdls_external_peer_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        chan_freq = (*(req)).ch_freq;
        if wlan_reg_is_dfs_for_freq(pdev, chan_freq) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Resetting TDLS off-channel freq from %d to %d\0".as_ptr()) as *const u8), ((b"tdls_config_force_peer\0".as_ptr()) as *const u8), (*(req)).ch_freq, (5180 as i32));
            (*(req)).ch_freq = (((5180 as i32)) as u32);
        }
        tdls_set_extctrl_param(peer, (*(req)).ch_freq, (*(req)).max_latency, (*(req)).op_class, (*(req)).min_bandwidth);
        tdls_set_callback(peer, (*(req)).callback);
        tdls_set_ct_mode((*(soc_obj)).soc, vdev);
        return status;
    } // label: error
    __qdf_mem_free(((peer_update_param) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 2084
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_setup_peer(mut req: *mut tdls_oper_request) -> u32 {
    let mut peer_req: tdls_oper_config_force_peer_request = core::mem::zeroed::<tdls_oper_config_force_peer_request>();
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut reg_bw_offset: u8 = 0 as u8;
    let mut pref_freq: u32 = 0 as u32;
    let mut pref_width: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    '__lbl_freereq: {
        '__lbl_error: {
            reg_bw_offset = (0 as u8);
            vdev = (*(req)).vdev;
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL vdev object\0".as_ptr()) as *const u8), ((b"tdls_process_setup_peer\0".as_ptr()) as *const u8));
                status = (((29 as i32)) as u32);
                break '__lbl_freereq;
            }
            if (!(tdls_check_is_tdls_allowed(vdev))) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: TDLS not allowed on vdev:%d, Reject setup peer\0".as_ptr()) as *const u8), ((b"tdls_process_setup_peer\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
                status = (((4 as i32)) as u32);
                break '__lbl_error;
            }
            if mlo_mgr_is_link_switch_in_progress(vdev) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: TDLS not allowed on vdev:%d, Link switch in progress\0".as_ptr()) as *const u8), ((b"tdls_process_setup_peer\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
                status = (((4 as i32)) as u32);
                break '__lbl_error;
            }
            __qdf_trace_noop((0 as u32), ((b"vdev:%d Configure external TDLS peer %pM\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (((&raw mut (*(req)).peer_addr)) as *mut u8));
            qdf_mem_zero((((((&raw mut (peer_req))) as *mut tdls_oper_config_force_peer_request)) as *mut core::ffi::c_void), (((48u64)) as u32));
            (peer_req).vdev = vdev;
            qdf_mem_copy((((((&raw mut (peer_req).peer_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(req)).peer_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            soc_obj = wlan_vdev_get_tdls_soc_obj(vdev);
            if (!(!(soc_obj).is_null())) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL soc object\0".as_ptr()) as *const u8), ((b"tdls_process_setup_peer\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_error;
            }
            pref_freq = tdls_get_offchan_freq(vdev, soc_obj);
            pdev = wlan_vdev_get_pdev(vdev);
            if (!(!(pdev).is_null())) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL pdev object\0".as_ptr()) as *const u8), ((b"tdls_process_setup_peer\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_error;
            }
            (peer_req).ch_freq = pref_freq;
            pref_width = tdls_get_offchan_bw(soc_obj, pref_freq);
            if (!(((peer_req).op_class) != 0)) {
                (peer_req).op_class = ((tdls_get_opclass_from_bandwidth(vdev, pref_freq, ((pref_width) as u8), (((&raw mut (reg_bw_offset))) as *mut u8))) as u32);
            }
            __qdf_trace_noop((0 as u32), ((b"peer chan %d peer opclass %d reg_bw_offset %d\0".as_ptr()) as *const u8), (peer_req).ch_freq, (peer_req).op_class, ((reg_bw_offset) as i32));
            status = tdls_config_force_peer((((&raw mut (peer_req))) as *mut tdls_oper_config_force_peer_request));
        } // label: error
        wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    } // label: freereq
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 2162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_remove_force_peer(mut req: *mut tdls_oper_request) -> u32 {
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut macaddr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut feature: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut peer_update_param: *mut tdls_peer_update_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer_update_state);
    let mut ind: tdls_osif_indication = core::mem::zeroed::<tdls_osif_indication>();
    '__lbl_error: {
        macaddr = (((((&raw mut (*(req)).peer_addr)) as *mut u8)) as *const u8);
        __qdf_trace_noop((0 as u32), ((b"NL80211_TDLS_TEARDOWN for %pM\0".as_ptr()) as *const u8), macaddr);
        vdev = (*(req)).vdev;
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL vdev object\0".as_ptr()) as *const u8), ((b"tdls_process_remove_force_peer\0".as_ptr()) as *const u8));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            return (((29 as i32)) as u32);
        }
        vdev_obj = wlan_vdev_get_tdls_vdev_obj((*(req)).vdev);
        soc_obj = wlan_vdev_get_tdls_soc_obj((*(req)).vdev);
        if (((!(!(soc_obj).is_null()))) || ((!(!(vdev_obj).is_null())))) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: soc_obj: %pK, vdev_obj: %pK\0".as_ptr()) as *const u8), ((b"tdls_process_remove_force_peer\0".as_ptr()) as *const u8), soc_obj, vdev_obj);
            status = (((4 as i32)) as u32);
            break '__lbl_error;
        }
        feature = ((*(soc_obj)).tdls_configs).tdls_feature_flags;
        if (((!((((((feature) & ((((128 as i32)) as u32)))) != 0) || ((((feature) & ((((256 as i32)) as u32)))) != 0))))) || ((!((((feature) & ((((64 as i32)) as u32)))) != 0)))) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: TDLS ext ctrl or Imp Trig not enabled, %x\0".as_ptr()) as *const u8), ((b"tdls_process_remove_force_peer\0".as_ptr()) as *const u8), feature);
            status = (((11 as i32)) as u32);
            break '__lbl_error;
        }
        peer = tdls_find_peer(vdev_obj, macaddr);
        if (!(!(peer).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: peer matching %pM not found\0".as_ptr()) as *const u8), ((b"tdls_process_remove_force_peer\0".as_ptr()) as *const u8), macaddr);
            status = (((29 as i32)) as u32);
            break '__lbl_error;
        }
        if (((*(peer)).link_status) == ((((4 as i32)) as u32))) {
            tdls_set_peer_link_status(peer, (((5 as i32)) as u32), ((-1i128) as i32));
        }
        if ((*(soc_obj)).tdls_dp_vdev_update).is_some() {
            (((*(soc_obj)).tdls_dp_vdev_update).unwrap_unchecked())((((((&raw mut (*(soc_obj)).soc)) as *mut *mut wlan_objmgr_psoc)) as *mut core::ffi::c_void), wlan_vdev_get_id(vdev), (*(soc_obj)).tdls_update_dp_vdev_flags, ((0 as i32)) != 0);
        }
        if ((*(soc_obj)).tdls_event_cb).is_some() {
            qdf_mem_copy((((((&raw mut (ind).peer_mac)) as *mut u8)) as *mut core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6 as i32)) as u32));
            (ind).vdev = vdev;
            (ind).reason = (((26 as i32)) as u16);
            (((*(soc_obj)).tdls_event_cb).unwrap_unchecked())((*(soc_obj)).tdls_evt_cb_data, (((6 as i32)) as u32), (((&raw mut (ind))) as *mut tdls_osif_indication));
        }
        status = tdls_set_force_peer(vdev_obj, macaddr, ((0 as i32)) != 0);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: set force peer failed\0".as_ptr()) as *const u8), ((b"tdls_process_remove_force_peer\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_error;
        }
        if ((*(soc_obj)).tdls_external_peer_count) != 0 {
            { let __lp = ((&raw mut (*(soc_obj)).tdls_external_peer_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
        tdls_set_callback(peer, (Option::<unsafe extern "C" fn(*const u8, u32, u32, u32, i32, *mut core::ffi::c_void) -> i32>::None));
        peer_update_param = ((__qdf_mem_malloc((1092u64), ((b"tdls_process_remove_force_peer\0".as_ptr()) as *const u8), (((2240 as i32)) as u32))) as *mut tdls_peer_update_state);
        if (!(!(peer_update_param).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_error;
        }
        (*(peer_update_param)).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
        qdf_mem_copy((((((&raw mut (*(peer_update_param)).peer_macaddr)) as *mut u8)) as *mut core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        (*(peer_update_param)).peer_state = (((4 as i32)) as u32);
        status = tdls_wma_update_peer_state(soc_obj, peer_update_param);
        if (((0 as u32)) != (status)) {
            __qdf_mem_free(((peer_update_param) as *mut core::ffi::c_void));
            break '__lbl_error;
        }
        tdls_set_ct_mode((*(soc_obj)).soc, vdev);
    } // label: error
    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 2264
unsafe extern "C" fn tdls_evt_to_str(mut r#type: u32) -> *const u8 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"SHOULD_DISCOVER\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"SHOULD_TEARDOWN\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"SHOULD_PEER_DISCONNECTED\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"CONNECTION_TRACKER_NOTIFICATION\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"INVALID_TYPE\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 2280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_should_discover(mut vdev: *mut wlan_objmgr_vdev, mut evt: *mut tdls_event_info) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut feature: u32 = 0 as u32;
    let mut r#type: u16 = 0 as u16;
    soc_obj = wlan_vdev_get_tdls_soc_obj(vdev);
    vdev_obj = wlan_vdev_get_tdls_vdev_obj(vdev);
    r#type = (*(evt)).message_type;
    __qdf_trace_noop((0 as u32), ((b"TDLS %s: %pMreason %d\0".as_ptr()) as *const u8), tdls_evt_to_str(((r#type) as u32)), (((&raw mut ((*(evt)).peermac).bytes)) as *mut u8), (*(evt)).peer_reason);
    if (((!(!(soc_obj).is_null()))) || ((!(!(vdev_obj).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: soc_obj: %pK, vdev_obj: %pK, ignore %s\0".as_ptr()) as *const u8), ((b"tdls_process_should_discover\0".as_ptr()) as *const u8), soc_obj, vdev_obj, tdls_evt_to_str(((r#type) as u32)));
        return (((29 as i32)) as u32);
    }
    if (*(soc_obj)).tdls_nss_switch_in_progress {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: TDLS antenna switching, ignore %s\0".as_ptr()) as *const u8), ((b"tdls_process_should_discover\0".as_ptr()) as *const u8), tdls_evt_to_str(((r#type) as u32)));
        return (0 as u32);
    }
    curr_peer = tdls_get_peer(vdev_obj, (((((&raw mut ((*(evt)).peermac).bytes)) as *mut u8)) as *const u8));
    if (!(!(curr_peer).is_null())) {
        qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: curr_peer is null\0".as_ptr()) as *const u8), ((b"tdls_process_should_discover\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (((((4 as i32)) as u32)) == ((*(curr_peer)).link_status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: TDLS link status is connected, ignore\0".as_ptr()) as *const u8), ((b"tdls_process_should_discover\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    feature = ((*(soc_obj)).tdls_configs).tdls_feature_flags;
    if (((((feature) & ((((128 as i32)) as u32)))) != 0) && ((!((*(curr_peer)).is_forced_peer)))) {
        __qdf_trace_noop((0 as u32), ((b"curr_peer is not forced, ignore %s\0".as_ptr()) as *const u8), tdls_evt_to_str(((r#type) as u32)));
        return (0 as u32);
    }
    __qdf_trace_noop((0 as u32), ((b"initiate TDLS setup on %s, ext: %d, force: %d, reason: %d\0".as_ptr()) as *const u8), tdls_evt_to_str(((r#type) as u32)), ((feature) & ((((128 as i32)) as u32))), (((*(curr_peer)).is_forced_peer) as i32), (*(evt)).peer_reason);
    (*(vdev_obj)).curr_candidate = curr_peer;
    tdls_implicit_send_discovery_request(vdev_obj);
    return (0 as u32);
}

// source line 2338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_should_teardown(mut vdev: *mut wlan_objmgr_vdev, mut evt: *mut tdls_event_info) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut reason: u32 = 0 as u32;
    let mut r#type: u16 = (*(evt)).message_type;
    soc_obj = wlan_vdev_get_tdls_soc_obj(vdev);
    vdev_obj = wlan_vdev_get_tdls_vdev_obj(vdev);
    __qdf_trace_noop((0 as u32), ((b"vdev %d TDLS %s: %pMreason %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), tdls_evt_to_str(((r#type) as u32)), (((&raw mut ((*(evt)).peermac).bytes)) as *mut u8), (*(evt)).peer_reason);
    if (((!(!(soc_obj).is_null()))) || ((!(!(vdev_obj).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: soc_obj: %pK, vdev_obj: %pK, ignore %s\0".as_ptr()) as *const u8), ((b"tdls_process_should_teardown\0".as_ptr()) as *const u8), soc_obj, vdev_obj, tdls_evt_to_str(((r#type) as u32)));
        return (((29 as i32)) as u32);
    }
    curr_peer = tdls_find_peer(vdev_obj, (((((&raw mut ((*(evt)).peermac).bytes)) as *mut u8)) as *const u8));
    if (!(!(curr_peer).is_null())) {
        qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: curr_peer is null\0".as_ptr()) as *const u8), ((b"tdls_process_should_teardown\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    reason = (*(evt)).peer_reason;
    if (((((4 as i32)) as u32)) == ((*(curr_peer)).link_status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev %d %s reason: %d link_state %d for%pM\0".as_ptr()) as *const u8), ((b"tdls_process_should_teardown\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), tdls_evt_to_str(((r#type) as u32)), (*(evt)).peer_reason, (*(curr_peer)).link_status, (((&raw mut ((*(evt)).peermac).bytes)) as *mut u8));
        if ((((((((reason) == ((((1 as i32)) as u32)))) || (((reason) == ((((6 as i32)) as u32)))))) || (((reason) == ((((3 as i32)) as u32)))))) || (((reason) == ((((5 as i32)) as u32))))) {
            reason = (((25 as i32)) as u32);
        } else {
            reason = (((26 as i32)) as u32);
        }
        tdls_indicate_teardown(vdev_obj, curr_peer, ((reason) as u16));
    } else {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: TDLS link is not connected, ignore %s\0".as_ptr()) as *const u8), ((b"tdls_process_should_teardown\0".as_ptr()) as *const u8), tdls_evt_to_str(((r#type) as u32)));
    }
    return (0 as u32);
}

// source line 2391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_connection_tracker_notify(mut vdev: *mut wlan_objmgr_vdev, mut evt: *mut tdls_event_info) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut r#type: u16 = (*(evt)).message_type;
    soc_obj = wlan_vdev_get_tdls_soc_obj(vdev);
    vdev_obj = wlan_vdev_get_tdls_vdev_obj(vdev);
    if (((!(!(soc_obj).is_null()))) || ((!(!(vdev_obj).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: soc_obj: %pK, vdev_obj: %pK, ignore %s\0".as_ptr()) as *const u8), ((b"tdls_process_connection_tracker_notify\0".as_ptr()) as *const u8), soc_obj, vdev_obj, tdls_evt_to_str(((r#type) as u32)));
        return (((29 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2419
unsafe extern "C" fn tdls_process_set_responder(mut set_req: *mut tdls_set_responder_req) -> i32 {
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    tdls_vdev = wlan_vdev_get_tdls_vdev_obj((*(set_req)).vdev);
    if (!(!(tdls_vdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls vdev obj is NULL\0".as_ptr()) as *const u8), ((b"tdls_process_set_responder\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    curr_peer = tdls_get_peer(tdls_vdev, (((((&raw mut (*(set_req)).peer_mac)) as *mut u8)) as *const u8));
    if (!(!(curr_peer).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: curr_peer is NULL\0".as_ptr()) as *const u8), ((b"tdls_process_set_responder\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(curr_peer)).is_responder = (*(set_req)).responder;
    psoc = wlan_vdev_get_psoc((*(tdls_vdev)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: psoc not found\0".as_ptr()) as *const u8), ((b"tdls_process_set_responder\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = policy_mgr_update_nss_req(psoc, wlan_vdev_get_id((*(tdls_vdev)).vdev));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Unable to process NSS request\0".as_ptr()) as *const u8), ((b"tdls_process_set_responder\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_responder(mut set_req: *mut tdls_set_responder_req) -> i32 {
    let mut status: i32 = 0 as i32;
    '__lbl_free_req: {
        '__lbl_error: {
            if (!(!(set_req).is_null())) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Invalid input params\0".as_ptr()) as *const u8), ((b"tdls_set_responder\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!((*(set_req)).vdev).is_null())) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Invalid input params %pK\0".as_ptr()) as *const u8), ((b"tdls_set_responder\0".as_ptr()) as *const u8), set_req);
                status = ((22 as i32)).wrapping_neg();
                break '__lbl_free_req;
            }
            status = ((wlan_objmgr_vdev_try_get_ref((*(set_req)).vdev, (((17 as i32)) as u32))) as i32);
            if (((0 as i32)) != (status)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev object is deleted\0".as_ptr()) as *const u8), ((b"tdls_set_responder\0".as_ptr()) as *const u8));
                status = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            status = tdls_process_set_responder(set_req);
        } // label: error
        wlan_objmgr_vdev_release_ref((*(set_req)).vdev, (((17 as i32)) as u32));
    } // label: free_req
    __qdf_mem_free(((set_req) as *mut core::ffi::c_void));
    return status;
    0 as i32
}

// source line 2493
unsafe extern "C" fn tdls_teardown_links(mut soc_obj: *mut tdls_soc_priv_obj, mut mode: u32) -> i32 {
    let mut staidx: u8 = 0 as u8;
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut conn_rec: *mut tdls_conn_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_conn_info);
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    conn_rec = (((&raw mut (*(soc_obj)).tdls_conn_info)) as *mut tdls_conn_info);
    {
        staidx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = staidx; let __nv = (__old).wrapping_add(1); staidx = __nv; __old }; }
            if !(((((staidx) as i32)) < ((((*(soc_obj)).max_num_tdls_sta) as i32)))) { break '__kf_loop_1; }
            if (!(((*(conn_rec).wrapping_offset((staidx) as isize))).valid_entry)) {
                continue '__kf_loop_1;
            }
            curr_peer = tdls_find_all_peer(soc_obj, (((((&raw mut (((*(conn_rec).wrapping_offset((staidx) as isize))).peer_mac).bytes)) as *mut u8)) as *const u8));
            if (!(!(curr_peer).is_null())) {
                continue '__kf_loop_1;
            }
            if (((((*(curr_peer)).spatial_streams) as i32)) == ((1 as i32))) {
                continue '__kf_loop_1;
            }
            __qdf_trace_noop((0 as u32), ((b"Indicate TDLS teardown peer bssid %pM\0".as_ptr()) as *const u8), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8));
            status = tdls_indicate_teardown((*(curr_peer)).vdev_priv, curr_peer, (((26 as i32)) as u16));
            if (((0 as u32)) != (status)) {
                return ((11 as i32)).wrapping_neg();
            }
            { let __lp = ((&raw mut (*(soc_obj)).tdls_teardown_peers_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    if (((*(soc_obj)).tdls_teardown_peers_cnt) >= ((1 as i32))) {
        (*(soc_obj)).tdls_nss_switch_in_progress = ((1 as i32)) != 0;
        __qdf_trace_noop((0 as u32), ((b"TDLS peers to be torn down = %d\0".as_ptr()) as *const u8), (*(soc_obj)).tdls_teardown_peers_cnt);
        if ((mode) == ((((1 as i32)) as u32))) {
            (*(soc_obj)).tdls_nss_transition_mode = (((1 as i32)) as u32);
            ret = ((11 as i32)).wrapping_neg();
        } else {
            (*(soc_obj)).tdls_nss_transition_mode = (((2 as i32)) as u32);
            ret = (0 as i32);
        }
        __qdf_trace_noop((0 as u32), ((b"TDLS teardown for antenna switch operation starts\0".as_ptr()) as *const u8));
    }
    return ret;
}

// source line 2548
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_antenna_switch(mut req: *mut tdls_antenna_switch_request) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_nss: u32 = 0 as u32;
    let mut ant_switch_state: i32 = 0 as i32;
    let mut vdev_id: u32 = 0 as u32;
    let mut opmode: u32 = 0 as u32;
    let mut freq: u32 = 0 as u32;
    let mut ind: tdls_osif_indication = core::mem::zeroed::<tdls_osif_indication>();
    let mut mode: u32 = 0 as u32;
    '__lbl_get_obj_err: {
        '__lbl_ant_sw_done: {
            '__lbl_ant_sw_in_progress: {
                vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
                ant_switch_state = (0 as i32);
                if (!(!(req).is_null())) {
                    qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: null req\0".as_ptr()) as *const u8), ((b"tdls_process_antenna_switch\0".as_ptr()) as *const u8));
                    return (((4 as i32)) as u32);
                }
                vdev = (*(req)).vdev;
                if (!(!(vdev).is_null())) {
                    qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: null vdev\0".as_ptr()) as *const u8), ((b"tdls_process_antenna_switch\0".as_ptr()) as *const u8));
                    __qdf_mem_free(((req) as *mut core::ffi::c_void));
                    return (((4 as i32)) as u32);
                }
                status = tdls_get_vdev_objects(vdev, (((&raw mut (vdev_obj))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (soc_obj))) as *mut *mut tdls_soc_priv_obj));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev_obj & soc_obj\0".as_ptr()) as *const u8), ((b"tdls_process_antenna_switch\0".as_ptr()) as *const u8));
                    break '__lbl_get_obj_err;
                }
                if (((((*(soc_obj)).connected_peer_count) as i32)) == ((0 as i32))) {
                    break '__lbl_ant_sw_done;
                }
                if (*(soc_obj)).tdls_nss_switch_in_progress {
                    if (!((*(soc_obj)).tdls_nss_teardown_complete)) {
                        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: TDLS antenna switch is in progress\0".as_ptr()) as *const u8), ((b"tdls_process_antenna_switch\0".as_ptr()) as *const u8));
                        break '__lbl_ant_sw_in_progress;
                    } else {
                        break '__lbl_ant_sw_done;
                    }
                }
                vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
                opmode = wlan_vdev_mlme_get_opmode(vdev);
                mode = policy_mgr_qdf_opmode_to_pm_con_mode(wlan_vdev_get_psoc(vdev), opmode, ((vdev_id) as u8));
                freq = policy_mgr_get_channel((*(soc_obj)).soc, mode, (((&raw mut (vdev_id))) as *mut u32));
                if wlan_reg_is_24ghz_ch_freq(freq) {
                    vdev_nss = ((((*(soc_obj)).tdls_configs).tdls_vdev_nss_2g) as u32);
                } else {
                    vdev_nss = ((((*(soc_obj)).tdls_configs).tdls_vdev_nss_5g) as u32);
                }
                if ((vdev_nss) == ((((1 as i32)) as u32))) {
                    __qdf_trace_noop((0 as u32), ((b"Supported NSS is 1x1, no need to teardown TDLS links\0".as_ptr()) as *const u8));
                    break '__lbl_ant_sw_done;
                }
                if ((tdls_teardown_links(soc_obj, (*(req)).mode)) == ((0 as i32))) {
                    break '__lbl_ant_sw_done;
                }
            } // label: ant_sw_in_progress
            ant_switch_state = ((11 as i32)).wrapping_neg();
        } // label: ant_sw_done
        if ((*(soc_obj)).tdls_event_cb).is_some() {
            (ind).vdev = vdev;
            (ind).status = ((ant_switch_state) as u32);
            (((*(soc_obj)).tdls_event_cb).unwrap_unchecked())((*(soc_obj)).tdls_evt_cb_data, (((10 as i32)) as u32), (((&raw mut (ind))) as *mut tdls_osif_indication));
        }
        if ((((((*(soc_obj)).tdls_nss_switch_in_progress) as i32)) != 0) && (((((*(soc_obj)).tdls_nss_teardown_complete) as i32)) != 0)) {
            (*(soc_obj)).tdls_nss_switch_in_progress = ((0 as i32)) != 0;
            (*(soc_obj)).tdls_nss_teardown_complete = ((0 as i32)) != 0;
        }
        __qdf_trace_noop((0 as u32), ((b"tdls_nss_switch_in_progress: %d tdls_nss_teardown_complete: %d\0".as_ptr()) as *const u8), (((*(soc_obj)).tdls_nss_switch_in_progress) as i32), (((*(soc_obj)).tdls_nss_teardown_complete) as i32));
    } // label: get_obj_err
    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 2640
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_antenna_switch_flush_callback(mut msg: *mut scheduler_msg) -> u32 {
    let mut req: *mut tdls_antenna_switch_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_antenna_switch_request);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: msg: 0x%pK\0".as_ptr()) as *const u8), ((b"tdls_antenna_switch_flush_callback\0".as_ptr()) as *const u8), msg);
        return (((29 as i32)) as u32);
    }
    req = (((*(msg)).bodyptr) as *mut tdls_antenna_switch_request);
    wlan_objmgr_vdev_release_ref((*(req)).vdev, (((17 as i32)) as u32));
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 2655
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_offchan_parms_callback(mut vdev: *mut wlan_objmgr_vdev) {
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_tdls_offchan_parms_callback\0".as_ptr()) as *const u8));
        return;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
}

// source line 2665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_set_offchannel(mut req: *mut tdls_set_offchannel) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut tdls_vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    '__lbl_free: {
        if ((tdls_get_vdev_objects((*(req)).vdev, (((&raw mut (tdls_vdev_obj))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc_obj))) as *mut *mut tdls_soc_priv_obj))) != ((0 as u32))) {
            status = ((524 as i32)).wrapping_neg();
            break '__lbl_free;
        }
        __qdf_trace_noop((0 as u32), ((b"TDLS offchannel to be configured %d\0".as_ptr()) as *const u8), (((*(req)).offchannel) as i32));
        if ((*(req)).offchannel) != 0 {
            status = tdls_set_tdls_offchannel(tdls_soc_obj, (((*(req)).offchannel) as i32));
        } else {
            status = ((524 as i32)).wrapping_neg();
        }
    } // label: free
    if ((*(req)).callback).is_some() {
        (((*(req)).callback).unwrap_unchecked())((*(req)).vdev);
    }
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as i32
}

// source line 2694
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_set_offchan_mode(mut req: *mut tdls_set_offchanmode) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    '__lbl_free: {
        status = (16 as i32);
        __qdf_trace_noop((0 as u32), ((b"TDLS offchan mode to be configured %d\0".as_ptr()) as *const u8), (((*(req)).offchan_mode) as i32));
        tdls_soc_obj = wlan_vdev_get_tdls_soc_obj((*(req)).vdev);
        if (!(!(tdls_soc_obj).is_null())) {
            break '__lbl_free;
        }
        if ((((((tdls_get_connected_peer_count(tdls_soc_obj)) as i32)) > ((1 as i32)))) && ((((((*(req)).offchan_mode) as i32)) == ((1 as i32))))) {
            __qdf_trace_noop((0 as u32), ((b"Reject off chan enable, Connected peer count %d\0".as_ptr()) as *const u8), ((tdls_get_connected_peer_count(tdls_soc_obj)) as i32));
            break '__lbl_free;
        }
        status = tdls_set_tdls_offchannelmode((*(req)).vdev, (((*(req)).offchan_mode) as i32));
        if ((*(req)).callback).is_some() {
            (((*(req)).callback).unwrap_unchecked())((*(req)).vdev);
        }
    } // label: free
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as i32
}

// source line 2723
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_process_set_secoffchanneloffset(mut req: *mut tdls_set_secoffchanneloffset) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut tdls_vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    '__lbl_free: {
        if ((tdls_get_vdev_objects((*(req)).vdev, (((&raw mut (tdls_vdev_obj))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc_obj))) as *mut *mut tdls_soc_priv_obj))) != ((0 as u32))) {
            status = ((524 as i32)).wrapping_neg();
            break '__lbl_free;
        }
        __qdf_trace_noop((0 as u32), ((b"TDLS offchannel offset to be configured %d\0".as_ptr()) as *const u8), (*(req)).offchan_offset);
        status = tdls_set_tdls_secoffchanneloffset(tdls_soc_obj, (*(req)).offchan_offset);
    } // label: free
    if ((*(req)).callback).is_some() {
        (((*(req)).callback).unwrap_unchecked())((*(req)).vdev);
    }
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as i32
}

