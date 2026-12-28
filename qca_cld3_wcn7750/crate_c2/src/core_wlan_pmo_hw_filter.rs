// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_hw_filter
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/core/src/wlan_pmo_hw_filter.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_enable_hw_filter_in_fwr(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc_priv: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut mode_bitmap: u32 = 0 as u32;
    let mut req: pmo_hw_filter_params = core::mem::zeroed::<pmo_hw_filter_params>();
    '__lbl_exit_with_status: {
        req = { let mut __init: pmo_hw_filter_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            break '__lbl_exit_with_status;
        }
        if ((wlan_vdev_is_up(vdev)) != ((0 as u32))) {
            status = (((11 as i32)) as u32);
            wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
            break '__lbl_exit_with_status;
        }
        psoc_priv = pmo_vdev_get_psoc_priv(vdev);
        qdf_spin_lock_bh((((&raw mut (*(psoc_priv)).lock)) as *mut qdf_spinlock), ((b"pmo_core_enable_hw_filter_in_fwr\0".as_ptr()) as *const u8));
        mode_bitmap = ((*(psoc_priv)).psoc_cfg).hw_filter_mode_bitmap;
        qdf_spin_unlock_bh((((&raw mut (*(psoc_priv)).lock)) as *mut qdf_spinlock));
        (req).vdev_id = pmo_vdev_get_id(vdev);
        (req).mode_bitmap = ((*(psoc_priv)).psoc_cfg).hw_filter_mode_bitmap;
        (req).enable = ((1 as i32)) != 0;
        status = pmo_tgt_conf_hw_filter(pmo_vdev_get_psoc(vdev), (((&raw mut (req))) as *mut pmo_hw_filter_params));
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: exit_with_status
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_core_disable_hw_filter_in_fwr(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc_priv: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut mode_bitmap: u32 = 0 as u32;
    let mut req: pmo_hw_filter_params = core::mem::zeroed::<pmo_hw_filter_params>();
    '__lbl_exit_with_status: {
        req = { let mut __init: pmo_hw_filter_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        status = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            break '__lbl_exit_with_status;
        }
        if ((wlan_vdev_is_up(vdev)) != ((0 as u32))) {
            status = (((11 as i32)) as u32);
            wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
            break '__lbl_exit_with_status;
        }
        psoc_priv = pmo_vdev_get_psoc_priv(vdev);
        qdf_spin_lock_bh((((&raw mut (*(psoc_priv)).lock)) as *mut qdf_spinlock), ((b"pmo_core_disable_hw_filter_in_fwr\0".as_ptr()) as *const u8));
        mode_bitmap = ((*(psoc_priv)).psoc_cfg).hw_filter_mode_bitmap;
        qdf_spin_unlock_bh((((&raw mut (*(psoc_priv)).lock)) as *mut qdf_spinlock));
        (req).vdev_id = pmo_vdev_get_id(vdev);
        (req).mode_bitmap = mode_bitmap;
        (req).enable = ((0 as i32)) != 0;
        status = pmo_tgt_conf_hw_filter(pmo_vdev_get_psoc(vdev), (((&raw mut (req))) as *mut pmo_hw_filter_params));
        wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    } // label: exit_with_status
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

