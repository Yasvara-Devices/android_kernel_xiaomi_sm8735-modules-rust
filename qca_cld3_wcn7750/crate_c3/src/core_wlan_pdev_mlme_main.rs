// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pdev_mlme_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/mlme_objmgr/dispatcher/src/wlan_pdev_mlme_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 32
unsafe extern "C" fn mlme_pdev_obj_create_handler(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut pdev_mlme: *mut pdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mlme_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_init_failed: {
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  PDEV is NULL\0".as_ptr()) as *const u8), ((b"mlme_pdev_obj_create_handler\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"mlme_pdev_obj_create_handler\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        pdev_mlme = ((__qdf_mem_malloc((144u64), ((b"mlme_pdev_obj_create_handler\0".as_ptr()) as *const u8), (((49 as i32)) as u32))) as *mut pdev_mlme_obj);
        if (!(!(pdev_mlme).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  MLME component object alloc failed\0".as_ptr()) as *const u8), ((b"mlme_pdev_obj_create_handler\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        wlan_minidump_log(((pdev_mlme) as *mut core::ffi::c_void), (144u64), ((psoc) as *mut core::ffi::c_void), (((52 as i32)) as u32), ((b"pdev_mlme\0".as_ptr()) as *const u8));
        (*(pdev_mlme)).pdev = pdev;
        if ((mlme_pdev_ops_ext_hdl_create(pdev_mlme)) != ((0 as u32))) {
            break '__lbl_init_failed;
        }
        wlan_objmgr_pdev_component_obj_attach(pdev, (0 as u32), ((pdev_mlme) as *mut core::ffi::c_void), (0 as u32));
        return (0 as u32);
    } // label: init_failed
    wlan_minidump_remove(((pdev_mlme) as *mut core::ffi::c_void), (144u64), ((psoc) as *mut core::ffi::c_void), (((52 as i32)) as u32), ((b"pdev_mlme\0".as_ptr()) as *const u8));
    __qdf_mem_free(((pdev_mlme) as *mut core::ffi::c_void));
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 76
unsafe extern "C" fn mlme_pdev_obj_destroy_handler(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut pdev_mlme: *mut pdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mlme_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    pdev_mlme = wlan_pdev_mlme_get_cmpt_obj(pdev);
    if (!(!(pdev_mlme).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV MLME component object is NULL\0".as_ptr()) as *const u8), ((b"mlme_pdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC object is NULL\0".as_ptr()) as *const u8), ((b"mlme_pdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    mlme_pdev_ops_ext_hdl_destroy(pdev_mlme);
    wlan_objmgr_pdev_component_obj_detach(pdev, (0 as u32), ((pdev_mlme) as *mut core::ffi::c_void));
    wlan_minidump_remove(((pdev_mlme) as *mut core::ffi::c_void), (144u64), ((psoc) as *mut core::ffi::c_void), (((52 as i32)) as u32), ((b"pdev_mlme\0".as_ptr()) as *const u8));
    __qdf_mem_free(((pdev_mlme) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pdev_mlme_init() -> u32 {
    if ((wlan_objmgr_register_pdev_create_handler((0 as u32), Some(mlme_pdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_register_pdev_destroy_handler((0 as u32), Some(mlme_pdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        if ((wlan_objmgr_unregister_pdev_create_handler((0 as u32), Some(mlme_pdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
            return (((16 as i32)) as u32);
        }
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pdev_mlme_deinit() -> u32 {
    if ((wlan_objmgr_unregister_pdev_create_handler((0 as u32), Some(mlme_pdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_pdev_destroy_handler((0 as u32), Some(mlme_pdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

