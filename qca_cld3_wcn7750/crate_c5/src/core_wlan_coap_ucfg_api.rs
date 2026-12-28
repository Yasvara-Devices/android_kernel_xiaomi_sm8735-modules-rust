// ===========================================================================
// LAYER 1: Module Core Logic — wlan_coap_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/coap/dispatcher/src/wlan_coap_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_coap_offload_reply_enable(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut coap_offload_reply_param) -> u32 {
    return wlan_coap_offload_reply_enable(vdev, param);
}

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_coap_offload_reply_disable(mut vdev: *mut wlan_objmgr_vdev, mut req_id: u32, mut cbk: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut coap_buf_info)>, mut context: *mut core::ffi::c_void) -> u32 {
    return wlan_coap_offload_reply_disable(vdev, req_id, cbk, context);
}

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_coap_offload_periodic_tx_enable(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut coap_offload_periodic_tx_param) -> u32 {
    return wlan_coap_offload_periodic_tx_enable(vdev, param);
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_coap_offload_periodic_tx_disable(mut vdev: *mut wlan_objmgr_vdev, mut req_id: u32) -> u32 {
    return wlan_coap_offload_periodic_tx_disable(vdev, req_id);
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_coap_offload_cache_get(mut vdev: *mut wlan_objmgr_vdev, mut req_id: u32, mut cbk: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut coap_buf_info)>, mut context: *mut core::ffi::c_void) -> u32 {
    return wlan_coap_offload_cache_get(vdev, req_id, cbk, context);
}

