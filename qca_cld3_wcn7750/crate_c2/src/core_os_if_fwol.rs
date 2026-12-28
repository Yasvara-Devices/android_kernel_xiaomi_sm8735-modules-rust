// ===========================================================================
// LAYER 1: Module Core Logic — os_if_fwol
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/fw_offload/src/os_if_fwol.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_fwol_set_elna_bypass(mut vdev: *mut wlan_objmgr_vdev, mut attr: *const nlattr) -> i32 {
    let mut req: set_elna_bypass_request = core::mem::zeroed::<set_elna_bypass_request>();
    let mut status: u32 = 0 as u32;
    (req).vdev_id = ((*(vdev)).vdev_objmgr).vdev_id;
    (req).elna_mode = ((nla_get_u8(attr)) as u32);
    if (((req).elna_mode) > ((((2 as i32)) as u32))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid elna_bypass value %d\0".as_ptr()) as *const u8), ((b"os_if_fwol_set_elna_bypass\0".as_ptr()) as *const u8), (req).elna_mode);
        return ((22 as i32)).wrapping_neg();
    }
    status = ucfg_fwol_set_elna_bypass(vdev, (((&raw mut (req))) as *mut set_elna_bypass_request));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set ELNA BYPASS, %d\0".as_ptr()) as *const u8), ((b"os_if_fwol_set_elna_bypass\0".as_ptr()) as *const u8), status);
    }
    return qdf_status_to_os_return(status);
}

// source line 64
unsafe extern "C" fn os_if_fwol_get_elna_bypass_callback(mut context: *mut core::ffi::c_void, mut response: *mut get_elna_bypass_response) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut osif_get_elna_bypass_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_get_elna_bypass_priv);
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"os_if_fwol_get_elna_bypass_callback\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut osif_get_elna_bypass_priv);
    (*(r#priv)).elna_mode = (*(response)).elna_mode;
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_fwol_get_elna_bypass(mut vdev: *mut wlan_objmgr_vdev, mut skb: *mut sk_buff, mut attr: *const nlattr) -> i32 {
    let mut req: get_elna_bypass_request = core::mem::zeroed::<get_elna_bypass_request>();
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut osif_get_elna_bypass_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_get_elna_bypass_priv);
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((4u64)) as u32);
__init.timeout_ms = (((1500 as i32)) as u32);
__init } };
    '__lbl_end: {
        ret = (0 as i32);
        (req).vdev_id = ((*(vdev)).vdev_objmgr).vdev_id;
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"os_if_fwol_get_elna_bypass\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        cookie = osif_request_cookie(request);
        status = ucfg_fwol_get_elna_bypass(vdev, (((&raw mut (req))) as *mut get_elna_bypass_request), Some(os_if_fwol_get_elna_bypass_callback), cookie);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get ELNA BYPASS, %d\0".as_ptr()) as *const u8), ((b"os_if_fwol_get_elna_bypass\0".as_ptr()) as *const u8), status);
            ret = qdf_status_to_os_return(status);
            break '__lbl_end;
        }
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Operation timed out\0".as_ptr()) as *const u8), ((b"os_if_fwol_get_elna_bypass\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        r#priv = ((osif_request_priv(request)) as *mut osif_get_elna_bypass_priv);
        if (nla_put_u8(skb, (59 as i32), (((*(r#priv)).elna_mode) as u8))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail with elna_mode:%d\0".as_ptr()) as *const u8), ((b"os_if_fwol_get_elna_bypass\0".as_ptr()) as *const u8), (*(r#priv)).elna_mode);
            ret = ((22 as i32)).wrapping_neg();
        }
    } // label: end
    osif_request_put(request);
    return ret;
    0 as i32
}

// source line 150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_fwol_enable_mdns_offload(mut psoc: *mut wlan_objmgr_psoc, mut mdns_info: *mut mdns_config_info) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null pointer for psoc\0".as_ptr()) as *const u8), ((b"os_if_fwol_enable_mdns_offload\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(mdns_info).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mDNS config\0".as_ptr()) as *const u8), ((b"os_if_fwol_enable_mdns_offload\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = ucfg_fwol_set_mdns_config(psoc, mdns_info);
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set mDNS Config\0".as_ptr()) as *const u8), ((b"os_if_fwol_enable_mdns_offload\0".as_ptr()) as *const u8));
        ret = qdf_status_to_os_return(status);
    }
    return ret;
}

// source line 175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_fwol_disable_mdns_offload(mut psoc: *mut wlan_objmgr_psoc) -> i32 {
    let mut mdns_info: *mut mdns_config_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mdns_config_info);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        mdns_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mdns_config_info);
        ret = (0 as i32);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null pointer for psoc\0".as_ptr()) as *const u8), ((b"os_if_fwol_disable_mdns_offload\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mdns_info = ((__qdf_mem_malloc((600u64), ((b"os_if_fwol_disable_mdns_offload\0".as_ptr()) as *const u8), (((186 as i32)) as u32))) as *mut mdns_config_info);
        if (!(!(mdns_info).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        (*(mdns_info)).enable = ((0 as i32)) != 0;
        status = ucfg_fwol_set_mdns_config(psoc, mdns_info);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set mDNS Config\0".as_ptr()) as *const u8), ((b"os_if_fwol_disable_mdns_offload\0".as_ptr()) as *const u8));
        }
        ret = qdf_status_to_os_return(status);
    } // label: out
    __qdf_mem_free(((mdns_info) as *mut core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_fwol_get_thermal_stats_req(mut psoc: *mut wlan_objmgr_psoc, mut req: u32, mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut thermal_throttle_info)>, mut context: *mut core::ffi::c_void) -> i32 {
    let mut status: u32 = ucfg_fwol_send_get_thermal_stats_cmd(psoc, req, callback, context);
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send get thermal stats cmd to FW, %d\0".as_ptr()) as *const u8), ((b"os_if_fwol_get_thermal_stats_req\0".as_ptr()) as *const u8), status);
    }
    return qdf_status_to_os_return(status);
}

