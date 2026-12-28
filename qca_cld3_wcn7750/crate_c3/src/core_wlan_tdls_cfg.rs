// ===========================================================================
// LAYER 1: Module Core Logic — wlan_tdls_cfg
// Source: qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/src/wlan_tdls_cfg.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_get_support_enable(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_get_support_enable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((if (((((*(soc_obj)).tdls_configs).tdls_support_enable) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    return (0 as u32);
}

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_set_fw_support(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_set_fw_support\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(val)) {
        __qdf_trace_noop((0 as u32), ((b"fw doesn't support tdls\0".as_ptr()) as *const u8));
        ((*(soc_obj)).tdls_configs).tdls_support_enable = ((val) as u8);
    }
    return (0 as u32);
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_get_external_control(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_get_external_control\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(val)) = (((*(soc_obj)).tdls_configs).tdls_external_control) != 0;
    return (0 as u32);
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_get_uapsd_mask(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        (*(val)) = (0 as u32);
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_get_uapsd_mask\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(soc_obj)).tdls_configs).tdls_uapsd_mask;
    return (0 as u32);
}

// source line 102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_get_buffer_sta_enable(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_get_buffer_sta_enable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(soc_obj)).tdls_configs).tdls_buffer_sta_enable;
    return (0 as u32);
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_set_buffer_sta_enable(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_set_buffer_sta_enable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ((*(soc_obj)).tdls_configs).tdls_buffer_sta_enable = val;
    return (0 as u32);
}

// source line 137
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_get_uapsd_inactivity_time(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        (*(val)) = (0 as u32);
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_get_uapsd_inactivity_time\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(soc_obj)).tdls_configs).tdls_uapsd_inactivity_time;
    return (0 as u32);
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_get_rx_pkt_threshold(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        (*(val)) = (0 as u32);
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_get_rx_pkt_threshold\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(soc_obj)).tdls_configs).tdls_rx_pkt_threshold;
    return (0 as u32);
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_get_off_channel_enable(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_get_off_channel_enable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(soc_obj)).tdls_configs).tdls_off_chan_enable;
    return (0 as u32);
}

// source line 191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_set_off_channel_enable(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_set_off_channel_enable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ((*(soc_obj)).tdls_configs).tdls_off_chan_enable = val;
    return (0 as u32);
}

// source line 208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_get_off_channel_enable_orig(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_get_off_channel_enable_orig\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(soc_obj)).tdls_configs).tdls_off_chan_enable_orig;
    return (0 as u32);
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_store_off_channel_enable(mut psoc: *mut wlan_objmgr_psoc) {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_store_off_channel_enable\0".as_ptr()) as *const u8));
        return;
    }
    ((*(soc_obj)).tdls_configs).tdls_off_chan_enable_orig = ((*(soc_obj)).tdls_configs).tdls_off_chan_enable;
}

// source line 239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_restore_off_channel_enable(mut psoc: *mut wlan_objmgr_psoc) {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_restore_off_channel_enable\0".as_ptr()) as *const u8));
        return;
    }
    ((*(soc_obj)).tdls_configs).tdls_off_chan_enable = ((*(soc_obj)).tdls_configs).tdls_off_chan_enable_orig;
    ((*(soc_obj)).tdls_configs).tdls_off_chan_enable_orig = ((0 as i32)) != 0;
}

// source line 255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_get_wmm_mode_enable(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_get_wmm_mode_enable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(soc_obj)).tdls_configs).tdls_wmm_mode_enable;
    return (0 as u32);
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_set_vdev_nss_2g(mut psoc: *mut wlan_objmgr_psoc, mut val: u8) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_set_vdev_nss_2g\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ((*(soc_obj)).tdls_configs).tdls_vdev_nss_2g = val;
    return (0 as u32);
}

// source line 290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_set_vdev_nss_5g(mut psoc: *mut wlan_objmgr_psoc, mut val: u8) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_set_vdev_nss_5g\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ((*(soc_obj)).tdls_configs).tdls_vdev_nss_5g = val;
    return (0 as u32);
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_get_sleep_sta_enable(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_get_sleep_sta_enable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(soc_obj)).tdls_configs).tdls_sleep_sta_enable;
    return (0 as u32);
}

// source line 325
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_set_sleep_sta_enable(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_set_sleep_sta_enable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ((*(soc_obj)).tdls_configs).tdls_sleep_sta_enable = val;
    return (0 as u32);
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_get_scan_enable(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_get_scan_enable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(soc_obj)).tdls_configs).tdls_scan_enable;
    return (0 as u32);
}

// source line 360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_set_scan_enable(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_set_scan_enable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ((*(soc_obj)).tdls_configs).tdls_scan_enable = val;
    return (0 as u32);
}

// source line 376
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_get_link_id(mut psoc: *mut wlan_objmgr_psoc) -> i32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_get_link_id\0".as_ptr()) as *const u8));
        return (4 as i32);
    }
    return ((*(soc_obj)).tdls_configs).tdls_link_id;
}

// source line 390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_set_link_id(mut psoc: *mut wlan_objmgr_psoc, mut val: i32) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_set_link_id\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ((*(soc_obj)).tdls_configs).tdls_link_id = val;
    return (0 as u32);
}

// source line 406
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_get_max_peer_count(mut psoc: *mut wlan_objmgr_psoc) -> u16 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_get_max_peer_count\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u16);
    }
    return (*(soc_obj)).max_num_tdls_sta;
}

// source line 420
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_tdls_get_connected_peer_count(mut psoc: *mut wlan_objmgr_psoc) -> u16 {
    let mut soc_obj: *mut tdls_soc_priv_obj = wlan_psoc_get_tdls_soc_obj(psoc);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc null\0".as_ptr()) as *const u8), ((b"cfg_tdls_get_connected_peer_count\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    return (*(soc_obj)).connected_peer_count;
}

