// ===========================================================================
// LAYER 1: Module Core Logic — cfg_nan
// Source: qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/src/cfg_nan.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 32
#[inline(always)]
unsafe extern "C" fn cfg_nan_get_priv_obj(mut psoc: *mut wlan_objmgr_psoc) -> *mut nan_psoc_priv_obj {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC obj null\0".as_ptr()) as *const u8), ((b"cfg_nan_get_priv_obj\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    }
    return ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((15 as i32)) as u32))) as *mut nan_psoc_priv_obj);
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_nan_get_enable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut nan_obj: *mut nan_psoc_priv_obj = cfg_nan_get_priv_obj(psoc);
    if (!(!(nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN obj null\0".as_ptr()) as *const u8), ((b"cfg_nan_get_enable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (nan_cfg_params::__bf_get_enable((((&raw mut (*(nan_obj)).cfg_param)) as *const nan_cfg_params))) != 0;
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_nan_get_datapath_enable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut nan_obj: *mut nan_psoc_priv_obj = cfg_nan_get_priv_obj(psoc);
    if (!(!(nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN obj null\0".as_ptr()) as *const u8), ((b"cfg_nan_get_datapath_enable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (nan_cfg_params::__bf_get_dp_enable((((&raw mut (*(nan_obj)).cfg_param)) as *const nan_cfg_params))) != 0;
}

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_nan_get_ndi_mac_randomize(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut nan_obj: *mut nan_psoc_priv_obj = cfg_nan_get_priv_obj(psoc);
    if (!(!(nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN obj null\0".as_ptr()) as *const u8), ((b"cfg_nan_get_ndi_mac_randomize\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (nan_cfg_params::__bf_get_ndi_mac_randomize((((&raw mut (*(nan_obj)).cfg_param)) as *const nan_cfg_params))) != 0;
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_nan_get_ndp_inactivity_timeout(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u16) -> u32 {
    let mut nan_obj: *mut nan_psoc_priv_obj = cfg_nan_get_priv_obj(psoc);
    if (!(!(nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN obj null\0".as_ptr()) as *const u8), ((b"cfg_nan_get_ndp_inactivity_timeout\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(nan_obj)).cfg_param).ndp_inactivity_timeout;
    return (0 as u32);
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_nan_get_ndp_keepalive_period(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u16) -> u32 {
    let mut nan_obj: *mut nan_psoc_priv_obj = cfg_nan_get_priv_obj(psoc);
    if (!(!(nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN obj null\0".as_ptr()) as *const u8), ((b"cfg_nan_get_ndp_keepalive_period\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(nan_obj)).cfg_param).ndp_keep_alive_period;
    return (0 as u32);
}

// source line 102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_nan_get_ndp_max_sessions(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut nan_obj: *mut nan_psoc_priv_obj = cfg_nan_get_priv_obj(psoc);
    if (!(!(nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN obj null\0".as_ptr()) as *const u8), ((b"cfg_nan_get_ndp_max_sessions\0".as_ptr()) as *const u8));
        (*(val)) = (((8 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(nan_obj)).cfg_param).max_ndp_sessions;
    return (0 as u32);
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_nan_get_max_ndi(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut nan_obj: *mut nan_psoc_priv_obj = cfg_nan_get_priv_obj(psoc);
    if (!(!(nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN obj null\0".as_ptr()) as *const u8), ((b"cfg_nan_get_max_ndi\0".as_ptr()) as *const u8));
        (*(val)) = (((1 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(nan_obj)).cfg_param).max_ndi;
    return (0 as u32);
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_nan_get_support_mp0_discovery(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut nan_obj: *mut nan_psoc_priv_obj = cfg_nan_get_priv_obj(psoc);
    if (!(!(nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN obj null\0".as_ptr()) as *const u8), ((b"cfg_nan_get_support_mp0_discovery\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (nan_cfg_params::__bf_get_support_mp0_discovery((((&raw mut (*(nan_obj)).cfg_param)) as *const nan_cfg_params))) != 0;
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_nan_is_roam_config_disabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut sta_roam_disable: u32 = 0 as u32;
    if ((ucfg_mlme_get_roam_disable_config(psoc, (((&raw mut (sta_roam_disable))) as *mut u32))) == ((0 as u32))) {
        return (((((sta_roam_disable) as u64)) & ((2 as u64)))) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_nan_is_eht_cap_enable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut nan_obj: *mut nan_psoc_priv_obj = cfg_nan_get_priv_obj(psoc);
    if (!(!(nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"cfg_nan_is_eht_cap_enable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (nan_cfg_params::__bf_get_enable_nan_eht_cap((((&raw mut (*(nan_obj)).cfg_param)) as *const nan_cfg_params))) != 0;
}

// source line 166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_nan_get_support_sta_sap_ndp(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut nan_obj: *mut nan_psoc_priv_obj = cfg_nan_get_priv_obj(psoc);
    if (!(!(nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"cfg_nan_get_support_sta_sap_ndp\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return (nan_cfg_params::__bf_get_support_sta_sap_ndp((((&raw mut (*(nan_obj)).cfg_param)) as *const nan_cfg_params))) != 0;
}

// source line 178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_nan_get_support_sta_p2p_ndp(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut nan_obj: *mut nan_psoc_priv_obj = cfg_nan_get_priv_obj(psoc);
    if (!(!(nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"cfg_nan_get_support_sta_p2p_ndp\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return (nan_cfg_params::__bf_get_support_sta_p2p_ndp((((&raw mut (*(nan_obj)).cfg_param)) as *const nan_cfg_params))) != 0;
}

// source line 190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfg_nan_get_prefer_nan_chan_for_p2p(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut nan_obj: *mut nan_psoc_priv_obj = cfg_nan_get_priv_obj(psoc);
    if (!(!(nan_obj).is_null())) {
        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"cfg_nan_get_prefer_nan_chan_for_p2p\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (nan_cfg_params::__bf_get_prefer_nan_chan_for_p2p((((&raw mut (*(nan_obj)).cfg_param)) as *const nan_cfg_params))) != 0;
}

