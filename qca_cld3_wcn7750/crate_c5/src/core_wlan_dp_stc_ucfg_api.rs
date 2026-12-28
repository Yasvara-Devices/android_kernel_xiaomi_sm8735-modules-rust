// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_stc_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/src/wlan_dp_stc_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 20
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_flow_classify_result(mut flow_classify_result: *mut wlan_dp_stc_flow_classify_result) -> u32 {
    wlan_dp_stc_handle_flow_classify_result(flow_classify_result);
    return (0 as u32);
}

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_flow_stats_policy(mut r#type: u32, mut action: u32) -> u32 {
    return wlan_dp_stc_handle_flow_stats_policy(r#type, action);
}

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_stc_get_logmask(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"ucfg_dp_stc_get_logmask\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return wlan_dp_stc_get_logmask(dp_ctx);
}

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_stc_update_logmask(mut psoc: *mut wlan_objmgr_psoc, mut mask: u32) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_psoc_get_priv(psoc);
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP context\0".as_ptr()) as *const u8), ((b"ucfg_dp_stc_update_logmask\0".as_ptr()) as *const u8));
        return;
    }
    wlan_dp_stc_update_logmask(dp_ctx, mask);
}

