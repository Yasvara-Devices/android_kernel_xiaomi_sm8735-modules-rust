// ===========================================================================
// LAYER 1: Module Core Logic — wlan_gpio_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/gpio/core/src/wlan_gpio_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 35
unsafe extern "C" fn gpio_psoc_obj_created_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut gpio_obj: *mut gpio_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpio_psoc_priv_obj);
    '__lbl_gpio_psoc_attach_failed: {
        status = (0 as u32);
        gpio_obj = ((__qdf_mem_malloc((24u64), ((b"gpio_psoc_obj_created_notification\0".as_ptr()) as *const u8), (((41 as i32)) as u32))) as *mut gpio_psoc_priv_obj);
        if (!(!(gpio_obj).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_spinlock_create((((&raw mut (*(gpio_obj)).lock)) as *mut qdf_spinlock), ((b"gpio_psoc_obj_created_notification\0".as_ptr()) as *const u8), (45 as i32));
        status = wlan_objmgr_psoc_component_obj_attach(psoc, (((39 as i32)) as u32), ((gpio_obj) as *mut core::ffi::c_void), (0 as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((122 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: obj attach with psoc failed\0".as_ptr()) as *const u8), ((b"gpio_psoc_obj_created_notification\0".as_ptr()) as *const u8));
            break '__lbl_gpio_psoc_attach_failed;
        }
        return (0 as u32);
    } // label: gpio_psoc_attach_failed
    qdf_spinlock_destroy((((&raw mut (*(gpio_obj)).lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((gpio_obj) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 74
unsafe extern "C" fn gpio_psoc_obj_destroyed_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut gpio_obj: *mut gpio_psoc_priv_obj = gpio_get_psoc_priv_obj(psoc);
    if (!(!(gpio_obj).is_null())) {
        qdf_trace_msg((((122 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: gpio_obj is NULL\0".as_ptr()) as *const u8), ((b"gpio_psoc_obj_destroyed_notification\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((39 as i32)) as u32), ((gpio_obj) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((122 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: gpio_obj detach failed\0".as_ptr()) as *const u8), ((b"gpio_psoc_obj_destroyed_notification\0".as_ptr()) as *const u8));
    }
    qdf_spinlock_destroy((((&raw mut (*(gpio_obj)).lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((gpio_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 99
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_gpio_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_fail_delete_psoc: {
        status = wlan_objmgr_register_psoc_create_handler((((39 as i32)) as u32), Some(gpio_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((122 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: register create handler failed\0".as_ptr()) as *const u8), ((b"wlan_gpio_init\0".as_ptr()) as *const u8));
            return status;
        }
        status = wlan_objmgr_register_psoc_destroy_handler((((39 as i32)) as u32), Some(gpio_psoc_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((122 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: register destroy handler failed\0".as_ptr()) as *const u8), ((b"wlan_gpio_init\0".as_ptr()) as *const u8));
            break '__lbl_fail_delete_psoc;
        }
        return status;
    } // label: fail_delete_psoc
    wlan_objmgr_unregister_psoc_create_handler((((39 as i32)) as u32), Some(gpio_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_gpio_deinit() -> u32 {
    let mut ret: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    status = wlan_objmgr_unregister_psoc_destroy_handler((((39 as i32)) as u32), Some(gpio_psoc_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((122 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unregister destroy handler failed\0".as_ptr()) as *const u8), ((b"wlan_gpio_deinit\0".as_ptr()) as *const u8));
        ret = status;
    }
    status = wlan_objmgr_unregister_psoc_create_handler((((39 as i32)) as u32), Some(gpio_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((122 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unregister create handler failed\0".as_ptr()) as *const u8), ((b"wlan_gpio_deinit\0".as_ptr()) as *const u8));
        ret = status;
    }
    return ret;
}

