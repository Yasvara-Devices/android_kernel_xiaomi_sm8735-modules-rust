// ===========================================================================
// LAYER 1: Module Core Logic — wlan_ll_sap_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/core/src/wlan_ll_sap_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut global_ll_sap_ops: *mut ll_sap_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_ops);
}
pub use __globals::global_ll_sap_ops;

// source line 27
unsafe extern "C" fn ll_sap_tsf_timer_timeout(mut user_data: *mut core::ffi::c_void) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ll_sap_psoc_obj: *mut ll_sap_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_psoc_priv_obj);
    psoc = ((user_data) as *mut wlan_objmgr_psoc);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc\0".as_ptr()) as *const u8), ((b"ll_sap_tsf_timer_timeout\0".as_ptr()) as *const u8));
        return;
    }
    ll_sap_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((52 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
    if (!(!(ll_sap_psoc_obj).is_null())) {
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(ll_sap_psoc_obj)).timer_vdev_id, (((105 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return;
    }
    wlan_ll_sap_notify_chan_switch_started(vdev);
    wlan_ll_sap_send_continue_vdev_restart(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((105 as i32)) as u32));
}

// source line 63
unsafe extern "C" fn ll_sap_psoc_obj_created_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ll_sap_psoc_obj: *mut ll_sap_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_psoc_priv_obj);
    '__lbl_ll_sap_psoc_obj_fail: {
        status = (0 as u32);
        ll_sap_psoc_obj = ((__qdf_mem_malloc((248u64), ((b"ll_sap_psoc_obj_created_notification\0".as_ptr()) as *const u8), (((68 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
        if (!(!(ll_sap_psoc_obj).is_null())) {
            return (((2 as i32)) as u32);
        }
        status = wlan_objmgr_psoc_component_obj_attach(psoc, (((52 as i32)) as u32), ((ll_sap_psoc_obj) as *mut core::ffi::c_void), (0 as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ll_sap obj attach with psoc failed\0".as_ptr()) as *const u8), ((b"ll_sap_psoc_obj_created_notification\0".as_ptr()) as *const u8));
            break '__lbl_ll_sap_psoc_obj_fail;
        }
        target_if_ll_sap_register_tx_ops((((&raw mut (*(ll_sap_psoc_obj)).tx_ops)) as *mut wlan_ll_sap_tx_ops));
        target_if_ll_sap_register_rx_ops((((&raw mut (*(ll_sap_psoc_obj)).rx_ops)) as *mut wlan_ll_sap_rx_ops));
        qdf_mc_timer_init((((&raw mut (*(ll_sap_psoc_obj)).tsf_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(ll_sap_tsf_timer_timeout), ((psoc) as *mut core::ffi::c_void));
        __qdf_trace_noop((((161 as i32)) as u32), ((b"ll sap psoc object created\0".as_ptr()) as *const u8));
        return status;
    } // label: ll_sap_psoc_obj_fail
    __qdf_mem_free(((ll_sap_psoc_obj) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 98
unsafe extern "C" fn ll_sap_psoc_obj_destroyed_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut ll_sap_psoc_obj: *mut ll_sap_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((52 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
    qdf_mc_timer_destroy((((&raw mut (*(ll_sap_psoc_obj)).tsf_timer)) as *mut qdf_mc_timer_s));
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((52 as i32)) as u32), ((ll_sap_psoc_obj) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ll_sap detach failed\0".as_ptr()) as *const u8), ((b"ll_sap_psoc_obj_destroyed_notification\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((ll_sap_psoc_obj) as *mut core::ffi::c_void));
    __qdf_trace_noop((((161 as i32)) as u32), ((b"ll sap psoc object destroyed\0".as_ptr()) as *const u8));
    return status;
}

// source line 122
unsafe extern "C" fn ll_sap_vdev_obj_created_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ll_sap_obj: *mut ll_sap_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_vdev_priv_obj);
    '__lbl_ll_sap_vdev_attach_failed: {
        '__lbl_ll_sap_init_failed: {
            status = (0 as u32);
            if ((wlan_vdev_mlme_get_opmode(vdev)) != ((((1 as i32)) as u32))) {
                return (0 as u32);
            }
            ll_sap_obj = ((__qdf_mem_malloc((40u64), ((b"ll_sap_vdev_obj_created_notification\0".as_ptr()) as *const u8), (((131 as i32)) as u32))) as *mut ll_sap_vdev_priv_obj);
            if (!(!(ll_sap_obj).is_null())) {
                return (((2 as i32)) as u32);
            }
            status = wlan_objmgr_vdev_component_obj_attach(vdev, (((52 as i32)) as u32), ((ll_sap_obj) as *mut core::ffi::c_void), (0 as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d obj attach failed\0".as_ptr()) as *const u8), ((b"ll_sap_vdev_obj_created_notification\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
                break '__lbl_ll_sap_vdev_attach_failed;
            }
            status = ll_lt_sap_init(vdev);
            if (((0 as u32)) != (status)) {
                break '__lbl_ll_sap_init_failed;
            }
            return status;
        } // label: ll_sap_init_failed
        wlan_objmgr_vdev_component_obj_detach(vdev, (((52 as i32)) as u32), ((ll_sap_obj) as *mut core::ffi::c_void));
    } // label: ll_sap_vdev_attach_failed
    __qdf_mem_free(((ll_sap_obj) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 161
unsafe extern "C" fn ll_sap_vdev_obj_destroyed_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut ll_sap_obj: *mut ll_sap_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_vdev_priv_obj);
    let mut ll_sap_psoc_obj: *mut ll_sap_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_psoc_priv_obj);
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((((1 as i32)) as u32))) {
        return (0 as u32);
    }
    ll_sap_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(wlan_vdev_get_psoc(vdev), (((52 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
    if (!(!(ll_sap_psoc_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_ll_sap_obj is null\0".as_ptr()) as *const u8), ((b"ll_sap_vdev_obj_destroyed_notification\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((((((*(ll_sap_psoc_obj)).timer_vdev_id) as i32)) == (((wlan_vdev_get_id(vdev)) as i32)))) && ((((((21 as i32)) as u32)) == (qdf_mc_timer_get_current_state((((&raw mut (*(ll_sap_psoc_obj)).tsf_timer)) as *mut qdf_mc_timer_s)))))) {
        qdf_mc_timer_stop((((&raw mut (*(ll_sap_psoc_obj)).tsf_timer)) as *mut qdf_mc_timer_s));
    }
    ll_lt_sap_deinit(vdev);
    ll_sap_obj = ll_sap_get_vdev_priv_obj(vdev);
    if (!(!(ll_sap_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d ll sap obj null\0".as_ptr()) as *const u8), ((b"ll_sap_vdev_obj_destroyed_notification\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    status = wlan_objmgr_vdev_component_obj_detach(vdev, (((52 as i32)) as u32), ((ll_sap_obj) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d ll sap obj detach failed, status %d\0".as_ptr()) as *const u8), ((b"ll_sap_vdev_obj_destroyed_notification\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), status);
    }
    __qdf_mem_free(((ll_sap_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_sap_is_start_bss_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut obj: *mut ll_sap_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_vdev_priv_obj);
    let mut start_bss: bool = ((0 as i32)) != 0;
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((105 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d is null\0".as_ptr()) as *const u8), ((b"ll_sap_is_start_bss_in_progress\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return start_bss;
    }
    obj = ll_sap_get_vdev_priv_obj(vdev);
    if (!(!(obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d ll_sap obj null\0".as_ptr()) as *const u8), ((b"ll_sap_is_start_bss_in_progress\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((105 as i32)) as u32));
        return start_bss;
    }
    start_bss = (*(obj)).start_bss_in_progress;
    __qdf_trace_noop((((161 as i32)) as u32), ((b"vdev %d start bss %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((start_bss) as i32));
    wlan_objmgr_vdev_release_ref(vdev, (((105 as i32)) as u32));
    return start_bss;
}

// source line 234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_sap_set_start_bss_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut start_bss: bool) -> u32 {
    let mut obj: *mut ll_sap_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_vdev_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((105 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d is null\0".as_ptr()) as *const u8), ((b"ll_sap_set_start_bss_in_progress\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    obj = ll_sap_get_vdev_priv_obj(vdev);
    if (!(!(obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d ll_sap obj null\0".as_ptr()) as *const u8), ((b"ll_sap_set_start_bss_in_progress\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((105 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    (*(obj)).start_bss_in_progress = start_bss;
    __qdf_trace_noop((((161 as i32)) as u32), ((b"vdev %d set start bss %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((start_bss) as i32));
    wlan_objmgr_vdev_release_ref(vdev, (((105 as i32)) as u32));
    return (0 as u32);
}

// source line 262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_sap_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_err_psoc_destroy_reg: {
        '__lbl_err_vdev_create_reg: {
            '__lbl_err_vdev_destroy_reg: {
                status = wlan_objmgr_register_psoc_create_handler((((52 as i32)) as u32), Some(ll_sap_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: objmgr_register_psoc_create_handler failed\0".as_ptr()) as *const u8), ((b"ll_sap_init\0".as_ptr()) as *const u8));
                    return status;
                }
                status = wlan_objmgr_register_psoc_destroy_handler((((52 as i32)) as u32), Some(ll_sap_psoc_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: objmgr_register_psoc_destroy_handler failed\0".as_ptr()) as *const u8), ((b"ll_sap_init\0".as_ptr()) as *const u8));
                    break '__lbl_err_psoc_destroy_reg;
                }
                status = wlan_objmgr_register_vdev_create_handler((((52 as i32)) as u32), Some(ll_sap_vdev_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: objmgr_register_vdev_create_handler failed\0".as_ptr()) as *const u8), ((b"ll_sap_init\0".as_ptr()) as *const u8));
                    break '__lbl_err_vdev_create_reg;
                }
                status = wlan_objmgr_register_vdev_destroy_handler((((52 as i32)) as u32), Some(ll_sap_vdev_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: objmgr_register_vdev_destroy_handler failed\0".as_ptr()) as *const u8), ((b"ll_sap_init\0".as_ptr()) as *const u8));
                    break '__lbl_err_vdev_destroy_reg;
                }
                return status;
            } // label: err_vdev_destroy_reg
            wlan_objmgr_unregister_vdev_create_handler((((52 as i32)) as u32), Some(ll_sap_vdev_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: err_vdev_create_reg
        wlan_objmgr_unregister_psoc_destroy_handler((((52 as i32)) as u32), Some(ll_sap_psoc_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: err_psoc_destroy_reg
    wlan_objmgr_unregister_psoc_create_handler((((52 as i32)) as u32), Some(ll_sap_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_sap_deinit() -> u32 {
    let mut ret: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    status = wlan_objmgr_unregister_vdev_destroy_handler((((52 as i32)) as u32), Some(ll_sap_vdev_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: objmgr_unregister_vdev_destroy_handler failed\0".as_ptr()) as *const u8), ((b"ll_sap_deinit\0".as_ptr()) as *const u8));
        ret = status;
    }
    status = wlan_objmgr_unregister_vdev_create_handler((((52 as i32)) as u32), Some(ll_sap_vdev_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: objmgr_unregister_vdev_create_handler failed\0".as_ptr()) as *const u8), ((b"ll_sap_deinit\0".as_ptr()) as *const u8));
        ret = status;
    }
    status = wlan_objmgr_unregister_psoc_destroy_handler((((52 as i32)) as u32), Some(ll_sap_psoc_obj_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: objmgr_deregister_psoc_destroy_handler failed\0".as_ptr()) as *const u8), ((b"ll_sap_deinit\0".as_ptr()) as *const u8));
        ret = status;
    }
    status = wlan_objmgr_unregister_psoc_create_handler((((52 as i32)) as u32), Some(ll_sap_psoc_obj_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: objmgr_unregister_psoc_create_handler failed\0".as_ptr()) as *const u8), ((b"ll_sap_deinit\0".as_ptr()) as *const u8));
        ret = status;
    }
    return ret;
}

// source line 371
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_sap_register_os_if_cb(mut ll_sap_global_ops: *mut ll_sap_ops) {
    global_ll_sap_ops = ll_sap_global_ops;
}

// source line 376
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_sap_unregister_os_if_cb() {
    global_ll_sap_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_ops);
}

// source line 381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_sap_get_osif_cbk() -> *mut ll_sap_ops {
    return global_ll_sap_ops;
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_sap_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return target_if_ll_sap_register_events(psoc);
}

// source line 391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_sap_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return target_if_ll_sap_deregister_events(psoc);
}

