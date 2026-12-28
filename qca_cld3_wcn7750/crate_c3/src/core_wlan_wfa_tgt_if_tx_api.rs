// ===========================================================================
// LAYER 1: Module Core Logic — wlan_wfa_tgt_if_tx_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/wfa_config/dispatcher/src/wlan_wfa_tgt_if_tx_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 33
#[inline(always)]
unsafe extern "C" fn wlan_wfatest_get_tx_ops_from_vdev(mut vdev: *mut wlan_objmgr_vdev) -> *mut wlan_wfa_cmd_tx_ops {
    let mut mlme_priv: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut tx_ops: *mut wlan_wfa_cmd_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_wfa_cmd_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc object is NULL\0".as_ptr()) as *const u8), ((b"wlan_wfatest_get_tx_ops_from_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_wfa_cmd_tx_ops);
    }
    mlme_priv = wlan_psoc_mlme_get_ext_hdl(psoc);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_wfatest_get_tx_ops_from_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_wfa_cmd_tx_ops);
    }
    tx_ops = (((&raw mut ((*(mlme_priv)).wfa_testcmd).tx_ops)) as *mut wlan_wfa_cmd_tx_ops);
    return tx_ops;
}

// source line 57
unsafe extern "C" fn wlan_wfa_set_test_feature_flags(mut psoc: *mut wlan_objmgr_psoc, mut feature: u32, mut value: u8) -> u32 {
    let mut mlme_priv: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc object is NULL\0".as_ptr()) as *const u8), ((b"wlan_wfa_set_test_feature_flags\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mlme_priv = wlan_psoc_mlme_get_ext_hdl(psoc);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_wfa_set_test_feature_flags\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    match ((feature) as i128) {
        1 => '__kf_sw_1: {
            if (value) != 0 {
                { let __lp = ((&raw mut ((*(mlme_priv)).wfa_testcmd).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
            } else {
                { let __lp = ((&raw mut ((*(mlme_priv)).wfa_testcmd).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((31 as i32)) as u32), ((b"Invalid feature flag: 0x%x\0".as_ptr()) as *const u8), feature);
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_wfa_get_test_feature_flags(mut psoc: *mut wlan_objmgr_psoc, mut feature: u32) -> bool {
    let mut mlme_priv: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut set: bool = ((0 as i32)) != 0;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc object is NULL\0".as_ptr()) as *const u8), ((b"wlan_wfa_get_test_feature_flags\0".as_ptr()) as *const u8));
        return set;
    }
    mlme_priv = wlan_psoc_mlme_get_ext_hdl(psoc);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_wfa_get_test_feature_flags\0".as_ptr()) as *const u8));
        return set;
    }
    match ((feature) as i128) {
        1 => '__kf_sw_1: {
            set = (!((!((((((*(mlme_priv)).wfa_testcmd).flags) & ((((1 as i32)) as u32)))) != 0))));
            if set {
                __qdf_trace_noop((((31 as i32)) as u32), ((b"IGNORE_RSNXE is set\0".as_ptr()) as *const u8));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((31 as i32)) as u32), ((b"Invalid feature flag: 0x%x\0".as_ptr()) as *const u8), feature);
            break '__kf_sw_1;
        },
    }
    return set;
}

// source line 121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_send_wfatest_cmd(mut vdev: *mut wlan_objmgr_vdev, mut wmi_wfatest: *mut set_wfatest_params) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut tx_ops: *mut wlan_wfa_cmd_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_wfa_cmd_tx_ops);
    let mut mlme_obj: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut param: config_fils_params = { let mut __init: config_fils_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    if (((!(!(vdev).is_null()))) || ((!(!(wmi_wfatest).is_null())))) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev or test params is NULL\0".as_ptr()) as *const u8), ((b"wlan_send_wfatest_cmd\0".as_ptr()) as *const u8));
        return status;
    }
    if (((*(wmi_wfatest)).cmd) == ((((4 as i32)) as u32))) {
        mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
        if (!(!(mlme_obj).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get mlme_obj\0".as_ptr()) as *const u8), ((b"wlan_send_wfatest_cmd\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        (param).vdev_id = (*(wmi_wfatest)).vdev_id;
        if ((*(wmi_wfatest)).value) != 0 {
            (param).fd_period = (((20 as i32)) as u32);
        }
        return tgt_vdev_mgr_fils_enable_send(mlme_obj, (((&raw mut (param))) as *mut config_fils_params));
    } else {
        if (((*(wmi_wfatest)).cmd) == ((((5 as i32)) as u32))) {
            return wlan_wfa_set_test_feature_flags(wlan_vdev_get_psoc(vdev), (((1 as i32)) as u32), (((*(wmi_wfatest)).value) as u8));
        }
    }
    tx_ops = wlan_wfatest_get_tx_ops_from_vdev(vdev);
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).send_wfa_test_cmd).is_some())))) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WFA test cmd\0".as_ptr()) as *const u8), ((b"wlan_send_wfatest_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (((*(tx_ops)).send_wfa_test_cmd).unwrap_unchecked())(vdev, wmi_wfatest);
}

