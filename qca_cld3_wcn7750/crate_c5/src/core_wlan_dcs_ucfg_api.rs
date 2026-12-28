// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dcs_ucfg_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/dcs/dispatcher/src/wlan_dcs_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dcs_register_cb(mut psoc: *mut wlan_objmgr_psoc, mut cbk: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut dcs_param, *mut core::ffi::c_void)>, mut arg: *mut core::ffi::c_void) {
    let mut dcs_psoc_priv: *mut dcs_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((36 as i32)) as u32))) as *mut dcs_psoc_priv_obj);
    if (!(!(dcs_psoc_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs psoc private object is null\0".as_ptr()) as *const u8), ((b"ucfg_dcs_register_cb\0".as_ptr()) as *const u8));
        return;
    }
    ((*(dcs_psoc_priv)).dcs_cbk).cbk = cbk;
    ((*(dcs_psoc_priv)).dcs_cbk).arg = arg;
}

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dcs_register_user_cb(mut psoc: *mut wlan_objmgr_psoc, mut mac_id: u8, mut vdev_id: u8, mut cb: Option<unsafe extern "C" fn(u8, *mut wlan_host_dcs_im_user_stats, i32)>) {
    let mut dcs_pdev_priv: *mut dcs_pdev_priv_obj = wlan_dcs_get_pdev_private_obj(psoc, ((mac_id) as u32));
    if (!(!(dcs_pdev_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs pdev private object is null\0".as_ptr()) as *const u8), ((b"ucfg_dcs_register_user_cb\0".as_ptr()) as *const u8));
        return;
    }
    (*(dcs_pdev_priv)).requestor_vdev_id = vdev_id;
    (*(dcs_pdev_priv)).user_cb = cb;
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dcs_get_trnsprt_switch_rjt_th_cu(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8) -> u32 {
    return dcs_get_trnsprt_switch_rjt_th_cu(psoc, pdev_id);
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dcs_register_awgn_cb(mut psoc: *mut wlan_objmgr_psoc, mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u32, u32) -> u32>) -> u32 {
    let mut dcs_psoc_priv: *mut dcs_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((36 as i32)) as u32))) as *mut dcs_psoc_priv_obj);
    if (!(!(dcs_psoc_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs psoc private object is null\0".as_ptr()) as *const u8), ((b"ucfg_dcs_register_awgn_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(dcs_psoc_priv)).switch_chan_cb = cb;
    return (0 as u32);
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dcs_register_afc_sel_chan_cb(mut psoc: *mut wlan_objmgr_psoc, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, u32, *mut u32) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut dcs_psoc_priv: *mut dcs_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((36 as i32)) as u32))) as *mut dcs_psoc_priv_obj);
    if (!(!(dcs_psoc_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs psoc private object is null\0".as_ptr()) as *const u8), ((b"ucfg_dcs_register_afc_sel_chan_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ((*(dcs_psoc_priv)).afc_sel_chan_cbk).cbk = cb;
    ((*(dcs_psoc_priv)).afc_sel_chan_cbk).arg = arg;
    return (0 as u32);
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wlan_dcs_cmd(mut psoc: *mut wlan_objmgr_psoc, mut mac_id: u32, mut is_host_pdev_id: bool) -> u32 {
    return wlan_dcs_cmd_send(psoc, mac_id, is_host_pdev_id);
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wlan_dcs_cmd_for_vdev(mut psoc: *mut wlan_objmgr_psoc, mut mac_id: u32, mut vdev_id: u8) -> u32 {
    return wlan_send_dcs_cmd_for_vdev(psoc, mac_id, vdev_id);
}

// source line 123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_is_vdev_level_dcs_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_is_vdev_level_dcs_supported(psoc);
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_config_dcs_enable(mut psoc: *mut wlan_objmgr_psoc, mut mac_id: u32, mut interference_type: u8) {
    let mut dcs_pdev_priv: *mut dcs_pdev_priv_obj = wlan_dcs_get_pdev_private_obj(psoc, mac_id);
    if (!(!(dcs_pdev_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs pdev private object is null\0".as_ptr()) as *const u8), ((b"ucfg_config_dcs_enable\0".as_ptr()) as *const u8));
        return;
    }
    { let __lp = ((&raw mut ((*(dcs_pdev_priv)).dcs_host_params).dcs_enable)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((interference_type) as i32)) as u8))); *__lp = __nv; __nv };
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_config_dcs_disable(mut psoc: *mut wlan_objmgr_psoc, mut mac_id: u32, mut interference_type: u8) {
    let mut dcs_pdev_priv: *mut dcs_pdev_priv_obj = wlan_dcs_get_pdev_private_obj(psoc, mac_id);
    if (!(!(dcs_pdev_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs pdev private object is null\0".as_ptr()) as *const u8), ((b"ucfg_config_dcs_disable\0".as_ptr()) as *const u8));
        return;
    }
    { let __lp = ((&raw mut ((*(dcs_pdev_priv)).dcs_host_params).dcs_enable)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!(((interference_type) as i32)))) as u8))); *__lp = __nv; __nv };
}

// source line 158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_dcs_enable(mut psoc: *mut wlan_objmgr_psoc, mut mac_id: u8) -> u8 {
    let mut dcs_pdev_priv: *mut dcs_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_pdev_priv_obj);
    let mut enable: u8 = (0 as u8);
    dcs_pdev_priv = wlan_dcs_get_pdev_private_obj(psoc, ((mac_id) as u32));
    if (!(!(dcs_pdev_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs pdev private object is null\0".as_ptr()) as *const u8), ((b"ucfg_get_dcs_enable\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    if (((*(dcs_pdev_priv)).dcs_host_params).dcs_enable_cfg) != 0 {
        enable = ((*(dcs_pdev_priv)).dcs_host_params).dcs_enable;
    }
    return enable;
}

// source line 175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dcs_clear(mut psoc: *mut wlan_objmgr_psoc, mut mac_id: u32) {
    wlan_dcs_clear(psoc, mac_id);
}

// source line 180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_config_dcs_event_data(mut psoc: *mut wlan_objmgr_psoc, mut mac_id: u32, mut dcs_algorithm_process: bool) {
    wlan_dcs_set_algorithm_process(psoc, mac_id, dcs_algorithm_process);
}

// source line 186
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dcs_reset_user_stats(mut psoc: *mut wlan_objmgr_psoc, mut mac_id: u8) {
    let mut dcs_pdev_priv: *mut dcs_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_pdev_priv_obj);
    let mut user_stats: *mut wlan_host_dcs_im_user_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_host_dcs_im_user_stats);
    dcs_pdev_priv = wlan_dcs_get_pdev_private_obj(psoc, ((mac_id) as u32));
    if (!(!(dcs_pdev_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs pdev private object is null\0".as_ptr()) as *const u8), ((b"ucfg_dcs_reset_user_stats\0".as_ptr()) as *const u8));
        return;
    }
    wlan_dcs_pdev_obj_lock(dcs_pdev_priv);
    ((*(dcs_pdev_priv)).dcs_host_params).user_request_count = (0 as u32);
    ((*(dcs_pdev_priv)).dcs_host_params).notify_user = (0 as u8);
    user_stats = (((&raw mut ((*(dcs_pdev_priv)).dcs_im_stats).user_dcs_im_stats)) as *mut wlan_host_dcs_im_user_stats);
    (*(user_stats)).cycle_count = (0 as u32);
    (*(user_stats)).rxclr_count = (0 as u32);
    (*(user_stats)).rx_frame_count = (0 as u32);
    (*(user_stats)).my_bss_rx_cycle_count = (0 as u32);
    (*(user_stats)).max_rssi = (0 as u32);
    (*(user_stats)).min_rssi = (0 as u32);
    wlan_dcs_pdev_obj_unlock(dcs_pdev_priv);
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dcs_set_user_request(mut psoc: *mut wlan_objmgr_psoc, mut mac_id: u8, mut user_request_count: u32) {
    let mut dcs_pdev_priv: *mut dcs_pdev_priv_obj = wlan_dcs_get_pdev_private_obj(psoc, ((mac_id) as u32));
    if (!(!(dcs_pdev_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs pdev private object is null\0".as_ptr()) as *const u8), ((b"ucfg_dcs_set_user_request\0".as_ptr()) as *const u8));
        return;
    }
    wlan_dcs_pdev_obj_lock(dcs_pdev_priv);
    ((*(dcs_pdev_priv)).dcs_host_params).user_request_count = user_request_count;
    wlan_dcs_pdev_obj_unlock(dcs_pdev_priv);
}

// source line 226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dcs_get_ch_util(mut psoc: *mut wlan_objmgr_psoc, mut mac_id: u8, mut dcs_stats: *mut wlan_host_dcs_ch_util_stats) -> u32 {
    let mut dcs_pdev_priv: *mut dcs_pdev_priv_obj = wlan_dcs_get_pdev_private_obj(psoc, ((mac_id) as u32));
    if (!(!(dcs_pdev_priv).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs pdev private object is null\0".as_ptr()) as *const u8), ((b"ucfg_dcs_get_ch_util\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_dcs_pdev_obj_lock(dcs_pdev_priv);
    qdf_mem_copy(((dcs_stats) as *mut core::ffi::c_void), (((((&raw mut ((*(dcs_pdev_priv)).dcs_im_stats).dcs_ch_util_im_stats)) as *mut wlan_host_dcs_ch_util_stats)) as *const core::ffi::c_void), (((20u64)) as u32));
    wlan_dcs_pdev_obj_unlock(dcs_pdev_priv);
    return (0 as u32);
}

// source line 248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dcs_trigger_dcs(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut vdev_id: u8, mut dcs_type: u32) {
    wlan_dcs_trigger_dcs(psoc, pdev_id, vdev_id, dcs_type);
}

// source line 255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dcs_switch_chan(mut vdev: *mut wlan_objmgr_vdev, mut tgt_freq: u32, mut tgt_width: u32) -> u32 {
    return wlan_dcs_switch_chan(vdev, tgt_freq, tgt_width);
}

