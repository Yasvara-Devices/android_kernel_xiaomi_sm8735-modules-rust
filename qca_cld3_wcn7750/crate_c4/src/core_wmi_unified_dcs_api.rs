// ===========================================================================
// LAYER 1: Module Core Logic — wmi_unified_dcs_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wmi/src/wmi_unified_dcs_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dcs_interference_type(mut wmi_hdl: *mut core::ffi::c_void, mut evt_buf: *mut core::ffi::c_void, mut param: *mut wlan_host_dcs_interference_param) -> u32 {
    let mut wmi: *mut wmi_unified = ((wmi_hdl) as *mut wmi_unified);
    if ((*((*(wmi)).ops)).extract_dcs_interference_type).is_some() {
        return (((*((*(wmi)).ops)).extract_dcs_interference_type).unwrap_unchecked())(wmi, evt_buf, param);
    }
    return (((16 as i32)) as u32);
}

// source line 38
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dcs_im_tgt_stats(mut wmi_hdl: *mut core::ffi::c_void, mut evt_buf: *mut core::ffi::c_void, mut wlan_stat: *mut wlan_host_dcs_im_tgt_stats) -> u32 {
    let mut wmi_handle: *mut wmi_unified = ((wmi_hdl) as *mut wmi_unified);
    if ((*((*(wmi_handle)).ops)).extract_dcs_im_tgt_stats).is_some() {
        return (((*((*(wmi_handle)).ops)).extract_dcs_im_tgt_stats).unwrap_unchecked())(wmi_handle, evt_buf, wlan_stat);
    }
    return (((16 as i32)) as u32);
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_extract_dcs_awgn_info(mut wmi_hdl: *mut wmi_unified, mut evt_buf: *mut core::ffi::c_void, mut awgn_info: *mut wlan_host_dcs_awgn_info) -> u32 {
    if ((!(wmi_hdl).is_null()) && (((*((*(wmi_hdl)).ops)).extract_dcs_awgn_info).is_some())) {
        return (((*((*(wmi_hdl)).ops)).extract_dcs_awgn_info).unwrap_unchecked())(wmi_hdl, evt_buf, awgn_info);
    }
    return (((16 as i32)) as u32);
}

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_dcs_pdev_param(mut wmi_handle: *mut wmi_unified, mut pdev_idx: u32, mut is_host_pdev_id: bool, mut dcs_enable: u32) -> u32 {
    let mut pparam: pdev_params = core::mem::zeroed::<pdev_params>();
    qdf_mem_zero((((((&raw mut (pparam))) as *mut pdev_params)) as *mut core::ffi::c_void), (((12u64)) as u32));
    (pparam).is_host_pdev_id = is_host_pdev_id;
    (pparam).param_id = (((36 as i32)) as u32);
    (pparam).param_value = dcs_enable;
    return wmi_unified_pdev_param_send(wmi_handle, (((&raw mut (pparam))) as *mut pdev_params), ((pdev_idx) as u8));
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_send_dcs_vdev_param(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8, mut dcs_enable: u32) -> u32 {
    let mut param: vdev_set_params = core::mem::zeroed::<vdev_set_params>();
    qdf_mem_zero((((((&raw mut (param))) as *mut vdev_set_params)) as *mut core::ffi::c_void), (((12u64)) as u32));
    (param).vdev_id = ((vdev_id) as u32);
    (param).param_id = (((194 as i32)) as u32);
    (param).param_value = dcs_enable;
    return wmi_unified_vdev_set_param_send(wmi_handle, (((&raw mut (param))) as *mut vdev_set_params));
}

