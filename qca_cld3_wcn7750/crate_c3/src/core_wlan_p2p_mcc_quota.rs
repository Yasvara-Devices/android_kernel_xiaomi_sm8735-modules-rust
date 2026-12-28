// ===========================================================================
// LAYER 1: Module Core Logic — wlan_p2p_mcc_quota
// Source: qcom/opensource/wlan/qcacld-3.0/components/p2p/core/src/wlan_p2p_mcc_quota.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 54
unsafe extern "C" fn wlan_indicate_quota_vdev_handler(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((obj) as *mut wlan_objmgr_vdev);
    let mut context: *mut wlan_mcc_quota_context = ((args) as *mut wlan_mcc_quota_context);
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (*(context)).p2p_soc_obj;
    let mut op_mode: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    op_mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((((((op_mode) != ((0 as u32)))) && (((op_mode) != ((((1 as i32)) as u32)))))) && (((op_mode) != ((((2 as i32)) as u32)))))) && (((op_mode) != ((((3 as i32)) as u32))))) {
        return;
    }
    status = (((*(p2p_soc_obj)).mcc_quota_ev_os_if_cb).unwrap_unchecked())(psoc, vdev, (*(context)).quota_info);
    if ((status) != ((0 as u32))) {
        return;
    }
    (*(context)).indicated = ((1 as i32)) != 0;
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_mcc_quota_event_process(mut psoc: *mut wlan_objmgr_psoc, mut event_info: *mut mcc_quota_info) -> u32 {
    let mut p2p_soc_obj: *mut p2p_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_soc_priv_obj);
    let mut context: wlan_mcc_quota_context = core::mem::zeroed::<wlan_mcc_quota_context>();
    if (!(!(event_info).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mcc quota event information\0".as_ptr()) as *const u8), ((b"p2p_mcc_quota_event_process\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"p2p_mcc_quota_event_process\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    p2p_soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((5 as i32)) as u32))) as *mut p2p_soc_priv_obj);
    if (!(!(p2p_soc_obj).is_null())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p2p soc object is NULL\0".as_ptr()) as *const u8), ((b"p2p_mcc_quota_event_process\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(((*(p2p_soc_obj)).mcc_quota_ev_os_if_cb).is_some())) {
        qdf_trace_msg((((78 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mcc_quota_ev_os_if_cb is NULL\0".as_ptr()) as *const u8), ((b"p2p_mcc_quota_event_process\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_zero((((((&raw mut (context))) as *mut wlan_mcc_quota_context)) as *mut core::ffi::c_void), (((24u64)) as u32));
    (context).quota_info = event_info;
    (context).p2p_soc_obj = p2p_soc_obj;
    wlan_objmgr_iterate_obj_list(psoc, (((2 as i32)) as u32), Some(wlan_indicate_quota_vdev_handler), (((((&raw mut (context))) as *mut wlan_mcc_quota_context)) as *mut core::ffi::c_void), (((1 as i32)) as u8), (((15 as i32)) as u32));
    if (context).indicated {
        return (0 as u32);
    } else {
        return (((*(p2p_soc_obj)).mcc_quota_ev_os_if_cb).unwrap_unchecked())(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev), event_info);
    }
    0 as u32
}

