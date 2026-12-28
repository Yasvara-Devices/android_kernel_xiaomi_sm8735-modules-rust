// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlo_mgr_op
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/src/wlan_mlo_mgr_op.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_set_cu_bpcc(mut vdev: *mut wlan_objmgr_vdev, mut link_id: u8, mut bpcc: u8) -> u32 {
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev is NULL\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return mlo_set_cu_bpcc(vdev, link_id, bpcc);
}

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mlo_get_cu_bpcc(mut vdev: *mut wlan_objmgr_vdev, mut link_id: u8, mut bpcc: *mut u8) -> u32 {
    if (((!(!(vdev).is_null()))) || ((!(!(bpcc).is_null())))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev or bpcc is NULL\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return mlo_get_cu_bpcc(vdev, link_id, bpcc);
}

