// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_icmp
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/core/src/wlan_pmo_icmp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_icmp_check_offload(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut opmode: u32 = 0 as u32;
    '__lbl_out: {
        status = (0 as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((10 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL. vdev_id is %d\0".as_ptr()) as *const u8), ((b"pmo_core_icmp_check_offload\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return (((4 as i32)) as u32);
        }
        opmode = pmo_get_vdev_opmode(vdev);
        if ((opmode) != ((0 as u32))) {
            __qdf_trace_noop((((77 as i32)) as u32), ((b"ICMP offload is supported in STA mode only\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
    } // label: out
    wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    return status;
    0 as u32
}

