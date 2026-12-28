// ===========================================================================
// LAYER 1: Module Core Logic — wlan_ftm_init_deinit
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/ftm/dispatcher/src/wlan_ftm_init_deinit.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dispatcher_ftm_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_err_pdev_create: {
        '__lbl_err_pdev_delete: {
            status = (0 as u32);
            status = wlan_objmgr_register_pdev_create_handler((((23 as i32)) as u32), Some(wlan_ftm_pdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if (((0 as u32)) != (status)) {
                break '__lbl_err_pdev_create;
            }
            status = wlan_objmgr_register_pdev_destroy_handler((((23 as i32)) as u32), Some(wlan_ftm_pdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if (((0 as u32)) != (status)) {
                break '__lbl_err_pdev_delete;
            }
            return (0 as u32);
        } // label: err_pdev_delete
        wlan_objmgr_unregister_pdev_create_handler((((23 as i32)) as u32), Some(wlan_ftm_pdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: err_pdev_create
    return status;
    0 as u32
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dispatcher_ftm_deinit() -> u32 {
    let mut status: u32 = (0 as u32);
    status = wlan_objmgr_unregister_pdev_create_handler((((23 as i32)) as u32), Some(wlan_ftm_pdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_unregister_pdev_destroy_handler((((23 as i32)) as u32), Some(wlan_ftm_pdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dispatcher_ftm_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_ftm_testmode_attach(psoc);
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dispatcher_ftm_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_ftm_testmode_detach(psoc);
}

