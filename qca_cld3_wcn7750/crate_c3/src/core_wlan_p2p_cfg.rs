// ===========================================================================
// LAYER 1: Module Core Logic — wlan_p2p_cfg
// Source: qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/src/wlan_p2p_cfg.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
#[inline(always)]
unsafe extern "C" fn wlan_psoc_get_p2p_object(mut psoc: *mut wlan_objmgr_psoc) -> *mut p2p_soc_priv_obj {
    return ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
}

// source line 38
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_p2p_get_go_keepalive_period(mut psoc: *mut wlan_objmgr_psoc, mut period: *mut u32) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = wlan_psoc_get_p2p_object(psoc);
    if (!(!(p2p_soc_obj).is_null())) {
        (*(period)) = (0 as u32);
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p psoc null\0".as_ptr()) as *const u8), ((b"cfg_p2p_get_go_keepalive_period\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(period)) = ((*(p2p_soc_obj)).param).go_keepalive_period;
    return (0 as u32);
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_p2p_get_go_link_monitor_period(mut psoc: *mut wlan_objmgr_psoc, mut period: *mut u32) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = wlan_psoc_get_p2p_object(psoc);
    if (!(!(p2p_soc_obj).is_null())) {
        (*(period)) = (0 as u32);
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p psoc null\0".as_ptr()) as *const u8), ((b"cfg_p2p_get_go_link_monitor_period\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(period)) = ((*(p2p_soc_obj)).param).go_link_monitor_period;
    return (0 as u32);
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_p2p_get_device_addr_admin(mut psoc: *mut wlan_objmgr_psoc, mut enable: *mut bool) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = wlan_psoc_get_p2p_object(psoc);
    if (!(!(p2p_soc_obj).is_null())) {
        (*(enable)) = ((0 as i32)) != 0;
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p psoc null\0".as_ptr()) as *const u8), ((b"cfg_p2p_get_device_addr_admin\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(enable)) = (p2p_param::__bf_get_p2p_device_addr_admin((((&raw mut (*(p2p_soc_obj)).param)) as *const p2p_param))) != 0;
    return (0 as u32);
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_p2p_is_roam_config_disabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut sta_roam_disable: u32 = (0 as u32);
    if ((ucfg_mlme_get_roam_disable_config(psoc, (((&raw mut (sta_roam_disable))) as *mut u32))) == ((0 as u32))) {
        return (((((sta_roam_disable) as u64)) & ((1 as u64)))) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_p2p_is_go_ignore_non_p2p_probe_req(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = wlan_psoc_get_p2p_object(psoc);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p psoc null\0".as_ptr()) as *const u8), ((b"cfg_p2p_is_go_ignore_non_p2p_probe_req\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (p2p_param::__bf_get_go_ignore_non_p2p_probe_req((((&raw mut (*(p2p_soc_obj)).param)) as *const p2p_param))) != 0;
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_p2p_get_sta_vdev_for_p2p_dev_cap(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = wlan_psoc_get_p2p_object(psoc);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p psoc null\0".as_ptr()) as *const u8), ((b"cfg_p2p_get_sta_vdev_for_p2p_dev_cap\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (p2p_param::__bf_get_sta_vdev_for_p2p_device((((&raw mut (*(p2p_soc_obj)).param)) as *const p2p_param))) != 0;
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_p2p_get_sta_vdev_for_p2p_dev_upon_vdev_exhaust_cap(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = wlan_psoc_get_p2p_object(psoc);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p psoc null\0".as_ptr()) as *const u8), ((b"cfg_p2p_get_sta_vdev_for_p2p_dev_upon_vdev_exhaust_cap\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (p2p_param::__bf_get_sta_vdev_for_p2p_device_upon_vdev_exhaust((((&raw mut (*(p2p_soc_obj)).param)) as *const p2p_param))) != 0;
}

