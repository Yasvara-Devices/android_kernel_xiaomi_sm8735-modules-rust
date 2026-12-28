// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mgmt_txrx_utils_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/mgmt_txrx/dispatcher/src/wlan_mgmt_txrx_utils_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 50
unsafe extern "C" fn wlan_mgmt_txrx_psoc_obj_create_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut mgmt_txrx_psoc_ctx: *mut mgmt_txrx_priv_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_priv_psoc_context);
    let mut status: u32 = 0 as u32;
    '__lbl_err_return: {
        '__lbl_err_psoc_attach: {
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_psoc_obj_create_notification\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_err_return;
            }
            mgmt_txrx_psoc_ctx = ((__qdf_mem_malloc((1112u64), ((b"wlan_mgmt_txrx_psoc_obj_create_notification\0".as_ptr()) as *const u8), (((63 as i32)) as u32))) as *mut mgmt_txrx_priv_psoc_context);
            if (!(!(mgmt_txrx_psoc_ctx).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_err_return;
            }
            (*(mgmt_txrx_psoc_ctx)).psoc = psoc;
            qdf_spinlock_create((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_txrx_psoc_ctx_lock)) as *mut qdf_spinlock), ((b"wlan_mgmt_txrx_psoc_obj_create_notification\0".as_ptr()) as *const u8), (71 as i32));
            status = wlan_mgmt_rx_reo_psoc_obj_create_notification(psoc);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to run mgmt Rx REO psoc create handler\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_psoc_obj_create_notification\0".as_ptr()) as *const u8));
                break '__lbl_err_psoc_attach;
            }
            if ((wlan_objmgr_psoc_component_obj_attach(psoc, (((1 as i32)) as u32), ((mgmt_txrx_psoc_ctx) as *mut core::ffi::c_void), (0 as u32))) != ((0 as u32))) {
                qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach mgmt txrx ctx in psoc ctx\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_psoc_obj_create_notification\0".as_ptr()) as *const u8));
                status = (((16 as i32)) as u32);
                break '__lbl_err_psoc_attach;
            }
            __qdf_trace_noop((((75 as i32)) as u32), ((b"Mgmt txrx creation successful, mgmt txrx ctx: %pK, psoc: %pK\0".as_ptr()) as *const u8), mgmt_txrx_psoc_ctx, psoc);
            return (0 as u32);
        } // label: err_psoc_attach
        qdf_spinlock_destroy((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_txrx_psoc_ctx_lock)) as *mut qdf_spinlock));
        __qdf_mem_free(((mgmt_txrx_psoc_ctx) as *mut core::ffi::c_void));
    } // label: err_return
    return status;
    0 as u32
}

// source line 111
unsafe extern "C" fn wlan_mgmt_txrx_psoc_obj_destroy_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut mgmt_txrx_psoc_ctx: *mut mgmt_txrx_priv_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_priv_psoc_context);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_psoc_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mgmt_txrx_psoc_ctx = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((1 as i32)) as u32))) as *mut mgmt_txrx_priv_psoc_context);
    if (!(!(mgmt_txrx_psoc_ctx).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mgmt txrx context is already NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_psoc_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((75 as i32)) as u32), ((b"deleting mgmt txrx psoc obj, mgmt txrx ctx: %pK, psoc: %pK\0".as_ptr()) as *const u8), mgmt_txrx_psoc_ctx, psoc);
    status = wlan_mgmt_rx_reo_psoc_obj_destroy_notification(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to run mgmt Rx REO psoc destroy handler\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_psoc_obj_destroy_notification\0".as_ptr()) as *const u8));
        return status;
    }
    if ((wlan_objmgr_psoc_component_obj_detach(psoc, (((1 as i32)) as u32), ((mgmt_txrx_psoc_ctx) as *mut core::ffi::c_void))) != ((0 as u32))) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach mgmt txrx ctx in psoc ctx\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_psoc_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_spinlock_destroy((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_txrx_psoc_ctx_lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((mgmt_txrx_psoc_ctx) as *mut core::ffi::c_void));
    __qdf_trace_noop((((75 as i32)) as u32), ((b"mgmt txrx deletion successful\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 166
unsafe extern "C" fn wlan_mgmt_txrx_pdev_obj_create_notification(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut mgmt_txrx_pdev_ctx: *mut mgmt_txrx_priv_pdev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_priv_pdev_context);
    let mut mgmt_txrx_stats: *mut mgmt_txrx_stats_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_stats_t);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev_id: u8 = 0 as u8;
    let mut psoc_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    '__lbl_err_return: {
        '__lbl_err_desc_pool_init: {
            '__lbl_err_mgmt_txrx_stats: {
                '__lbl_err_mgmt_rx_reo_attach: {
                    '__lbl_err_pdev_attach: {
                        if (!(!(pdev).is_null())) {
                            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_pdev_obj_create_notification\0".as_ptr()) as *const u8));
                            status = (((4 as i32)) as u32);
                            break '__lbl_err_return;
                        }
                        psoc = wlan_pdev_get_psoc(pdev);
                        if (!(!(psoc).is_null())) {
                            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context in pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_pdev_obj_create_notification\0".as_ptr()) as *const u8));
                            status = (((4 as i32)) as u32);
                            break '__lbl_err_return;
                        }
                        pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
                        psoc_id = wlan_psoc_get_id(psoc);
                        __qdf_trace_noop((((75 as i32)) as u32), ((b"enter pdev_id:%d psoc_id:%d\0".as_ptr()) as *const u8), ((pdev_id) as i32), ((psoc_id) as i32));
                        mgmt_txrx_pdev_ctx = ((__qdf_mem_malloc((272u64), ((b"wlan_mgmt_txrx_pdev_obj_create_notification\0".as_ptr()) as *const u8), (((197 as i32)) as u32))) as *mut mgmt_txrx_priv_pdev_context);
                        if (!(!(mgmt_txrx_pdev_ctx).is_null())) {
                            status = (((2 as i32)) as u32);
                            break '__lbl_err_return;
                        }
                        (*(mgmt_txrx_pdev_ctx)).pdev = pdev;
                        __qdf_trace_noop((((75 as i32)) as u32), ((b"pool init pdev_id:%d psoc_id:%d\0".as_ptr()) as *const u8), ((pdev_id) as i32), ((psoc_id) as i32));
                        status = wlan_mgmt_txrx_desc_pool_init(mgmt_txrx_pdev_ctx);
                        if ((status) != ((0 as u32))) {
                            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize mgmt desc. pool with status: %u\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_pdev_obj_create_notification\0".as_ptr()) as *const u8), status);
                            break '__lbl_err_desc_pool_init;
                        }
                        mgmt_txrx_stats = ((__qdf_mem_malloc((288u64), ((b"wlan_mgmt_txrx_pdev_obj_create_notification\0".as_ptr()) as *const u8), (((215 as i32)) as u32))) as *mut mgmt_txrx_stats_t);
                        if (!(!(mgmt_txrx_stats).is_null())) {
                            status = (((2 as i32)) as u32);
                            break '__lbl_err_mgmt_txrx_stats;
                        }
                        (*(mgmt_txrx_pdev_ctx)).mgmt_txrx_stats = mgmt_txrx_stats;
                        __qdf_trace_noop((((75 as i32)) as u32), ((b"lock create pdev_id:%d psoc_id:%d\0".as_ptr()) as *const u8), ((pdev_id) as i32), ((psoc_id) as i32));
                        __qdf_wake_lock_create((((&raw mut (*(mgmt_txrx_pdev_ctx)).wakelock_tx_cmp)) as *mut qdf_wake_lock), ((b"mgmt_txrx tx_cmp\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_pdev_obj_create_notification\0".as_ptr()) as *const u8), (((225 as i32)) as u32));
                        __qdf_runtime_lock_init((((&raw mut (*(mgmt_txrx_pdev_ctx)).wakelock_tx_runtime_cmp)) as *mut qdf_runtime_lock), ((b"&mgmt_txrx_pdev_ctx->wakelock_tx_runtime_cmp\0".as_ptr()) as *const u8));
                        __qdf_trace_noop((((75 as i32)) as u32), ((b"notification create pdev_id:%d psoc_id:%d\0".as_ptr()) as *const u8), ((pdev_id) as i32), ((psoc_id) as i32));
                        status = wlan_mgmt_rx_reo_pdev_obj_create_notification(pdev, mgmt_txrx_pdev_ctx);
                        if (((0 as u32)) != (status)) {
                            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create mgmt Rx REO pdev object\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_pdev_obj_create_notification\0".as_ptr()) as *const u8));
                            break '__lbl_err_mgmt_rx_reo_attach;
                        }
                        __qdf_trace_noop((((75 as i32)) as u32), ((b"obj attach pdev_id:%d psoc_id:%d\0".as_ptr()) as *const u8), ((pdev_id) as i32), ((psoc_id) as i32));
                        if ((wlan_objmgr_pdev_component_obj_attach(pdev, (((1 as i32)) as u32), ((mgmt_txrx_pdev_ctx) as *mut core::ffi::c_void), (0 as u32))) != ((0 as u32))) {
                            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach mgmt txrx ctx in pdev ctx\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_pdev_obj_create_notification\0".as_ptr()) as *const u8));
                            status = (((16 as i32)) as u32);
                            break '__lbl_err_pdev_attach;
                        }
                        __qdf_trace_noop((((75 as i32)) as u32), ((b"Mgmt txrx creation successful, mgmt txrx ctx: %pK, pdev: %pK\0".as_ptr()) as *const u8), mgmt_txrx_pdev_ctx, pdev);
                        wlan_minidump_log(((mgmt_txrx_pdev_ctx) as *mut core::ffi::c_void), (272u64), ((psoc) as *mut core::ffi::c_void), (((10 as i32)) as u32), ((b"mgmt_txrx_priv_pdev_context\0".as_ptr()) as *const u8));
                        wlan_minidump_log(((mgmt_txrx_stats) as *mut core::ffi::c_void), (288u64), ((psoc) as *mut core::ffi::c_void), (((11 as i32)) as u32), ((b"mgmt_txrx_stats_t\0".as_ptr()) as *const u8));
                        return (0 as u32);
                    } // label: err_pdev_attach
                    wlan_mgmt_rx_reo_pdev_obj_destroy_notification(pdev, mgmt_txrx_pdev_ctx);
                } // label: err_mgmt_rx_reo_attach
                qdf_runtime_lock_deinit((((&raw mut (*(mgmt_txrx_pdev_ctx)).wakelock_tx_runtime_cmp)) as *mut qdf_runtime_lock));
                __qdf_wake_lock_destroy((((&raw mut (*(mgmt_txrx_pdev_ctx)).wakelock_tx_cmp)) as *mut qdf_wake_lock), ((b"wlan_mgmt_txrx_pdev_obj_create_notification\0".as_ptr()) as *const u8), (((269 as i32)) as u32));
                __qdf_mem_free(((mgmt_txrx_stats) as *mut core::ffi::c_void));
            } // label: err_mgmt_txrx_stats
            wlan_mgmt_txrx_desc_pool_deinit(mgmt_txrx_pdev_ctx);
        } // label: err_desc_pool_init
        __qdf_mem_free(((mgmt_txrx_pdev_ctx) as *mut core::ffi::c_void));
    } // label: err_return
    return status;
    0 as u32
}

// source line 290
unsafe extern "C" fn wlan_mgmt_txrx_pdev_obj_destroy_notification(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut mgmt_txrx_pdev_ctx: *mut mgmt_txrx_priv_pdev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_priv_pdev_context);
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_pdev_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mgmt_txrx_pdev_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((1 as i32)) as u32))) as *mut mgmt_txrx_priv_pdev_context);
    if (!(!(mgmt_txrx_pdev_ctx).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mgmt txrx context is already NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_pdev_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((75 as i32)) as u32), ((b"deleting mgmt txrx pdev obj, mgmt txrx ctx: %pK, pdev: %pK\0".as_ptr()) as *const u8), mgmt_txrx_pdev_ctx, pdev);
    status = wlan_mgmt_rx_reo_pdev_obj_destroy_notification(pdev, mgmt_txrx_pdev_ctx);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy mgmt Rx REO pdev object\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_pdev_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_pdev_component_obj_detach(pdev, (((1 as i32)) as u32), ((mgmt_txrx_pdev_ctx) as *mut core::ffi::c_void))) != ((0 as u32))) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach mgmt txrx ctx in pdev ctx\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_pdev_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    wlan_minidump_remove(((mgmt_txrx_pdev_ctx) as *mut core::ffi::c_void), (272u64), ((psoc) as *mut core::ffi::c_void), (((10 as i32)) as u32), ((b"mgmt_txrx_priv_pdev_context\0".as_ptr()) as *const u8));
    wlan_minidump_remove((((*(mgmt_txrx_pdev_ctx)).mgmt_txrx_stats) as *mut core::ffi::c_void), (288u64), ((wlan_pdev_get_psoc(pdev)) as *mut core::ffi::c_void), (((11 as i32)) as u32), ((b"mgmt_txrx_stats_t\0".as_ptr()) as *const u8));
    wlan_mgmt_txrx_desc_pool_deinit(mgmt_txrx_pdev_ctx);
    __qdf_mem_free((((*(mgmt_txrx_pdev_ctx)).mgmt_txrx_stats) as *mut core::ffi::c_void));
    qdf_runtime_lock_deinit((((&raw mut (*(mgmt_txrx_pdev_ctx)).wakelock_tx_runtime_cmp)) as *mut qdf_runtime_lock));
    __qdf_wake_lock_destroy((((&raw mut (*(mgmt_txrx_pdev_ctx)).wakelock_tx_cmp)) as *mut qdf_wake_lock), ((b"wlan_mgmt_txrx_pdev_obj_destroy_notification\0".as_ptr()) as *const u8), (((342 as i32)) as u32));
    __qdf_mem_free(((mgmt_txrx_pdev_ctx) as *mut core::ffi::c_void));
    __qdf_trace_noop((((75 as i32)) as u32), ((b"mgmt txrx deletion successful\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_txrx_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_err_psoc_create: {
        '__lbl_err_psoc_delete: {
            '__lbl_err_pdev_create: {
                '__lbl_err_pdev_delete: {
                    '__lbl_err_reo_init: {
                        status = (0 as u32);
                        status = wlan_objmgr_register_psoc_create_handler((((1 as i32)) as u32), Some(wlan_mgmt_txrx_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if ((status) != ((0 as u32))) {
                            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register mgmt txrx psoc create handler\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_init\0".as_ptr()) as *const u8));
                            break '__lbl_err_psoc_create;
                        }
                        status = wlan_objmgr_register_psoc_destroy_handler((((1 as i32)) as u32), Some(wlan_mgmt_txrx_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if ((status) != ((0 as u32))) {
                            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register mgmt txrx psoc destroy handler\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_init\0".as_ptr()) as *const u8));
                            break '__lbl_err_psoc_delete;
                        }
                        status = wlan_objmgr_register_pdev_create_handler((((1 as i32)) as u32), Some(wlan_mgmt_txrx_pdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if ((status) != ((0 as u32))) {
                            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register mgmt txrx pdev obj create handler\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_init\0".as_ptr()) as *const u8));
                            break '__lbl_err_pdev_create;
                        }
                        status = wlan_objmgr_register_pdev_destroy_handler((((1 as i32)) as u32), Some(wlan_mgmt_txrx_pdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        if ((status) != ((0 as u32))) {
                            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register mgmt txrx obj destroy handler\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_init\0".as_ptr()) as *const u8));
                            break '__lbl_err_pdev_delete;
                        }
                        status = wlan_mgmt_rx_reo_init();
                        if ((status) != ((0 as u32))) {
                            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize mgmt Rx reo module\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_init\0".as_ptr()) as *const u8));
                            break '__lbl_err_reo_init;
                        }
                        __qdf_trace_noop((((75 as i32)) as u32), ((b"Successfully registered create and destroy handlers with objmgr\0".as_ptr()) as *const u8));
                        return (0 as u32);
                    } // label: err_reo_init
                    wlan_objmgr_unregister_pdev_destroy_handler((((1 as i32)) as u32), Some(wlan_mgmt_txrx_pdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                } // label: err_pdev_delete
                wlan_objmgr_unregister_pdev_create_handler((((1 as i32)) as u32), Some(wlan_mgmt_txrx_pdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } // label: err_pdev_create
            wlan_objmgr_unregister_psoc_destroy_handler((((1 as i32)) as u32), Some(wlan_mgmt_txrx_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: err_psoc_delete
        wlan_objmgr_unregister_psoc_create_handler((((1 as i32)) as u32), Some(wlan_mgmt_txrx_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: err_psoc_create
    return status;
    0 as u32
}

// source line 417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_txrx_deinit() -> u32 {
    if (((0 as u32)) != (wlan_mgmt_rx_reo_deinit())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to de-initialize mgmt Rx reo module\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_deinit\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_psoc_create_handler((((1 as i32)) as u32), Some(wlan_mgmt_txrx_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_psoc_destroy_handler((((1 as i32)) as u32), Some(wlan_mgmt_txrx_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_pdev_create_handler((((1 as i32)) as u32), Some(wlan_mgmt_txrx_pdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_pdev_destroy_handler((((1 as i32)) as u32), Some(wlan_mgmt_txrx_pdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((75 as i32)) as u32), ((b"Successfully unregistered create and destroy handlers with objmgr\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 458
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_txrx_mgmt_frame_tx(mut peer: *mut wlan_objmgr_peer, mut context: *mut core::ffi::c_void, mut buf: *mut sk_buff, mut tx_comp_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, bool) -> u32>, mut tx_ota_comp_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32>, mut comp_id: u32, mut mgmt_tx_params: *mut core::ffi::c_void) -> u32 {
    let mut desc: *mut mgmt_txrx_desc_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_desc_elem_t);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut txrx_ctx: *mut mgmt_txrx_priv_pdev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_priv_pdev_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    let mut wh: *mut ieee80211_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_frame);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_mgmt_frame_tx\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wlan_objmgr_peer_try_get_ref(peer, (((4 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get ref count for peer %pK\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_mgmt_frame_tx\0".as_ptr()) as *const u8), peer);
        return (((29 as i32)) as u32);
    }
    vdev = wlan_peer_get_vdev(peer);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev unavailable for peer %pK\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_mgmt_frame_tx\0".as_ptr()) as *const u8), peer);
        wlan_objmgr_peer_release_ref(peer, (((4 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc unavailable for peer %pK vdev %pK\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_mgmt_frame_tx\0".as_ptr()) as *const u8), peer, vdev);
        wlan_objmgr_peer_release_ref(peer, (((4 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev unavailable for peer %pK vdev %pK\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_mgmt_frame_tx\0".as_ptr()) as *const u8), peer, vdev);
        wlan_objmgr_peer_release_ref(peer, (((4 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    wh = ((qdf_nbuf_data(buf)) as *mut ieee80211_frame);
    if (((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((3 as i32)))) != ((0 as i32))) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Incorrect frame control version\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_mgmt_frame_tx\0".as_ptr()) as *const u8));
        wlan_objmgr_peer_release_ref(peer, (((4 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    txrx_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((1 as i32)) as u32))) as *mut mgmt_txrx_priv_pdev_context);
    if (!(!(txrx_ctx).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No txrx context for peer %pK pdev %pK\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_mgmt_frame_tx\0".as_ptr()) as *const u8), peer, pdev);
        wlan_objmgr_peer_release_ref(peer, (((4 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    desc = wlan_mgmt_txrx_desc_get(txrx_ctx);
    if (!(!(desc).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((4 as i32)) as u32));
        return (((1 as i32)) as u32);
    }
    (*(desc)).nbuf = buf;
    (*(desc)).tx_ota_cmpl_cb = tx_ota_comp_cb;
    (*(desc)).tx_dwnld_cmpl_cb = tx_comp_cb;
    (*(desc)).peer = peer;
    (*(desc)).vdev_id = wlan_vdev_get_id(vdev);
    (*(desc)).context = context;
    if (((((29 as i32)) as u32)) == (iot_sim_mgmt_tx_update(psoc, vdev, buf))) {
        wlan_objmgr_peer_release_ref(peer, (((4 as i32)) as u32));
        wlan_mgmt_txrx_desc_put(txrx_ctx, (*(desc)).desc_id);
        return (((29 as i32)) as u32);
    }
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_mgmt_frame_tx\0".as_ptr()) as *const u8));
        wlan_objmgr_peer_release_ref(peer, (((4 as i32)) as u32));
        wlan_mgmt_txrx_desc_put(txrx_ctx, (*(desc)).desc_id);
        return (((29 as i32)) as u32);
    }
    if (!((((*(tx_ops)).mgmt_txrx_tx_ops).mgmt_tx_send).is_some())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mgmt txrx txop to send mgmt frame is NULL for psoc: %pK\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_mgmt_frame_tx\0".as_ptr()) as *const u8), psoc);
        wlan_objmgr_peer_release_ref(peer, (((4 as i32)) as u32));
        (*(desc)).nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        wlan_mgmt_txrx_desc_put(txrx_ctx, (*(desc)).desc_id);
        return (((16 as i32)) as u32);
    }
    if (((((*(tx_ops)).mgmt_txrx_tx_ops).mgmt_tx_send).unwrap_unchecked())(vdev, buf, (*(desc)).desc_id, mgmt_tx_params)) != 0 {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mgmt send fail for peer %pK psoc %pK pdev: %pK\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_mgmt_frame_tx\0".as_ptr()) as *const u8), peer, psoc, pdev);
        wlan_objmgr_peer_release_ref(peer, (((4 as i32)) as u32));
        (*(desc)).nbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        wlan_mgmt_txrx_desc_put(txrx_ctx, (*(desc)).desc_id);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 576
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_txrx_beacon_frame_tx(mut peer: *mut wlan_objmgr_peer, mut buf: *mut sk_buff, mut comp_id: u32) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    vdev = wlan_peer_get_vdev(peer);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev unavailable for peer %pK\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_beacon_frame_tx\0".as_ptr()) as *const u8), peer);
        return (((29 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc unavailable for peer %pK\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_beacon_frame_tx\0".as_ptr()) as *const u8), peer);
        return (((29 as i32)) as u32);
    }
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_beacon_frame_tx\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((((*(tx_ops)).mgmt_txrx_tx_ops).beacon_send).is_some())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mgmt txrx tx op to send beacon frame is NULL for psoc: %pK\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_beacon_frame_tx\0".as_ptr()) as *const u8), psoc);
        return (((16 as i32)) as u32);
    }
    if (((((*(tx_ops)).mgmt_txrx_tx_ops).beacon_send).unwrap_unchecked())(vdev, buf)) != 0 {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Beacon send fail for peer %pK psoc %pK\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_beacon_frame_tx\0".as_ptr()) as *const u8), peer, psoc);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 616
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_is_rmf_mgmt_action_frame(mut action_category: u8) -> bool {
    match ((((action_category) as i32)) as i128) {
        0 | 1 | 2 | 3 | 5 | 6 | 8 | 9 | 10 | 13 | 14 | 16 | 18 | 19 | 23 | 24 | 25 | 26 | 27 | 28 | 29 | 126 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ((0 as i32)) != 0;
}

// source line 703
unsafe extern "C" fn wlan_mgmt_txrx_create_rx_handler(mut mgmt_txrx_psoc_ctx: *mut mgmt_txrx_priv_psoc_context, mut mgmt_rx_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_peer, *mut sk_buff, *mut mgmt_rx_event_params, i32) -> u32>, mut comp_id: u32, mut frm_type: i32) -> u32 {
    let mut rx_handler: *mut mgmt_rx_handler = ((__qdf_mem_malloc((24u64), ((b"wlan_mgmt_txrx_create_rx_handler\0".as_ptr()) as *const u8), (((711 as i32)) as u32))) as *mut mgmt_rx_handler);
    if (!(!(rx_handler).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(rx_handler)).comp_id = comp_id;
    (*(rx_handler)).rx_cb = mgmt_rx_cb;
    qdf_spin_lock_bh((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_txrx_psoc_ctx_lock)) as *mut qdf_spinlock), ((b"wlan_mgmt_txrx_create_rx_handler\0".as_ptr()) as *const u8));
    (*(rx_handler)).next = (*((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_rx_comp_cb)) as *mut *mut mgmt_rx_handler)).wrapping_offset((frm_type) as isize));
    (*((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_rx_comp_cb)) as *mut *mut mgmt_rx_handler)).wrapping_offset((frm_type) as isize)) = rx_handler;
    qdf_spin_unlock_bh((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_txrx_psoc_ctx_lock)) as *mut qdf_spinlock));
    __qdf_trace_noop((((75 as i32)) as u32), ((b"Callback registered for comp_id: %d, frm_type: %d\0".as_ptr()) as *const u8), comp_id, frm_type);
    return (0 as u32);
}

// source line 740
unsafe extern "C" fn wlan_mgmt_txrx_delete_rx_handler(mut mgmt_txrx_psoc_ctx: *mut mgmt_txrx_priv_psoc_context, mut mgmt_rx_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut wlan_objmgr_peer, *mut sk_buff, *mut mgmt_rx_event_params, i32) -> u32>, mut comp_id: u32, mut frm_type: i32) -> u32 {
    let mut rx_handler: *mut mgmt_rx_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_rx_handler);
    let mut rx_handler_prev: *mut mgmt_rx_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_rx_handler);
    let mut delete: bool = ((0 as i32)) != 0;
    qdf_spin_lock_bh((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_txrx_psoc_ctx_lock)) as *mut qdf_spinlock), ((b"wlan_mgmt_txrx_delete_rx_handler\0".as_ptr()) as *const u8));
    rx_handler = (*((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_rx_comp_cb)) as *mut *mut mgmt_rx_handler)).wrapping_offset((frm_type) as isize));
    '__kf_loop_1: while !(rx_handler).is_null() {
        if (((((*(rx_handler)).comp_id) == (comp_id))) && (((((match ((*(rx_handler)).rx_cb) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match (mgmt_rx_cb) { Some(__f) => __f as usize, None => 0usize }) as u64))))) {
            if !(rx_handler_prev).is_null() {
                (*(rx_handler_prev)).next = (*(rx_handler)).next;
            } else {
                (*((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_rx_comp_cb)) as *mut *mut mgmt_rx_handler)).wrapping_offset((frm_type) as isize)) = (*(rx_handler)).next;
            }
            __qdf_mem_free(((rx_handler) as *mut core::ffi::c_void));
            delete = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
        rx_handler_prev = rx_handler;
        rx_handler = (*(rx_handler)).next;
    }
    qdf_spin_unlock_bh((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_txrx_psoc_ctx_lock)) as *mut qdf_spinlock));
    if (!(delete)) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No callback registered for comp_id: %d, frm_type: %d\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_delete_rx_handler\0".as_ptr()) as *const u8), comp_id, frm_type);
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((75 as i32)) as u32), ((b"Callback deregistered for comp_id: %d, frm_type: %d\0".as_ptr()) as *const u8), comp_id, frm_type);
    return (0 as u32);
}

// source line 782
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_txrx_register_rx_cb(mut psoc: *mut wlan_objmgr_psoc, mut comp_id: u32, mut frm_cb_info: *mut mgmt_txrx_mgmt_frame_cb_info, mut num_entries: u8) -> u32 {
    let mut mgmt_txrx_psoc_ctx: *mut mgmt_txrx_priv_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_priv_psoc_context);
    let mut status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_register_rx_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((comp_id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid component id %d passed\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_register_rx_cb\0".as_ptr()) as *const u8), comp_id);
        return (((4 as i32)) as u32);
    }
    if (((!((num_entries) != 0))) || (((((num_entries) as i32)) >= ((136 as i32))))) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid value for num_entries: %d passed\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_register_rx_cb\0".as_ptr()) as *const u8), ((num_entries) as i32));
        return (((4 as i32)) as u32);
    }
    if (!(!(frm_cb_info).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: frame cb info pointer is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_register_rx_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mgmt_txrx_psoc_ctx = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((1 as i32)) as u32))) as *mut mgmt_txrx_priv_psoc_context);
    if (!(!(mgmt_txrx_psoc_ctx).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mgmt txrx context is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_register_rx_cb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_entries) as i32)))) { break '__kf_loop_1; }
            status = wlan_mgmt_txrx_create_rx_handler(mgmt_txrx_psoc_ctx, ((*(frm_cb_info).wrapping_offset((i) as isize))).mgmt_rx_cb, comp_id, ((*(frm_cb_info).wrapping_offset((i) as isize))).frm_type);
            if ((status) != ((0 as u32))) {
                {
                    j = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as i32)) < (((i) as i32)))) { break '__kf_loop_2; }
                        wlan_mgmt_txrx_delete_rx_handler(mgmt_txrx_psoc_ctx, ((*(frm_cb_info).wrapping_offset((j) as isize))).mgmt_rx_cb, comp_id, ((*(frm_cb_info).wrapping_offset((j) as isize))).frm_type);
                    }
                }
                return status;
            }
        }
    }
    return (0 as u32);
}

// source line 839
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_txrx_deregister_rx_cb(mut psoc: *mut wlan_objmgr_psoc, mut comp_id: u32, mut frm_cb_info: *mut mgmt_txrx_mgmt_frame_cb_info, mut num_entries: u8) -> u32 {
    let mut mgmt_txrx_psoc_ctx: *mut mgmt_txrx_priv_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_priv_psoc_context);
    let mut i: u8 = 0 as u8;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc context is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_deregister_rx_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((comp_id) >= ((((54 as i32)) as u32))) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid component id %d passed\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_deregister_rx_cb\0".as_ptr()) as *const u8), comp_id);
        return (((4 as i32)) as u32);
    }
    if (((!((num_entries) != 0))) || (((((num_entries) as i32)) >= ((136 as i32))))) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid value for num_entries: %d passed\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_deregister_rx_cb\0".as_ptr()) as *const u8), ((num_entries) as i32));
        return (((4 as i32)) as u32);
    }
    if (!(!(frm_cb_info).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: frame cb info pointer is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_deregister_rx_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mgmt_txrx_psoc_ctx = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((1 as i32)) as u32))) as *mut mgmt_txrx_priv_psoc_context);
    if (!(!(mgmt_txrx_psoc_ctx).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mgmt txrx context is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_deregister_rx_cb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_entries) as i32)))) { break '__kf_loop_1; }
            wlan_mgmt_txrx_delete_rx_handler(mgmt_txrx_psoc_ctx, ((*(frm_cb_info).wrapping_offset((i) as isize))).mgmt_rx_cb, comp_id, ((*(frm_cb_info).wrapping_offset((i) as isize))).frm_type);
        }
    }
    return (0 as u32);
}

// source line 886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_txrx_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 891
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_txrx_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 896
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_txrx_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return tgt_mgmt_txrx_register_ev_handler(psoc);
}

// source line 901
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_txrx_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return tgt_mgmt_txrx_unregister_ev_handler(psoc);
}

// source line 906
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_txrx_pdev_open(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return (0 as u32);
}

// source line 911
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_txrx_pdev_close(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mgmt_txrx_pdev_ctx: *mut mgmt_txrx_priv_pdev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_priv_pdev_context);
    let mut mgmt_desc: *mut mgmt_txrx_desc_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_desc_elem_t);
    let mut pool_size: u32 = 0 as u32;
    let mut index: u32 = 0 as u32;
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_pdev_close\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc unavailable for pdev %pK\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_pdev_close\0".as_ptr()) as *const u8), pdev);
        return (((29 as i32)) as u32);
    }
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_pdev_close\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    mgmt_txrx_pdev_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((1 as i32)) as u32))) as *mut mgmt_txrx_priv_pdev_context);
    if (!(!(mgmt_txrx_pdev_ctx).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mgmt txrx context is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_pdev_close\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pool_size = (((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).free_list).max_size;
    if (!((pool_size) != 0)) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pool size is 0\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_pdev_close\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < (pool_size))) { break '__kf_loop_1; }
            if ((*(((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool).wrapping_offset((index) as isize))).in_use {
                __qdf_trace_noop((((75 as i32)) as u32), ((b"mgmt descriptor with desc id: %d not in freelist\0".as_ptr()) as *const u8), index);
                mgmt_desc = ((((((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool).wrapping_offset((index) as isize))) as *mut mgmt_txrx_desc_elem_t);
                if (((*(tx_ops)).mgmt_txrx_tx_ops).tx_drain_nbuf_op).is_some() {
                    ((((*(tx_ops)).mgmt_txrx_tx_ops).tx_drain_nbuf_op).unwrap_unchecked())(pdev, (*(mgmt_desc)).nbuf);
                }
                qdf_nbuf_free((*(mgmt_desc)).nbuf);
                wlan_objmgr_peer_release_ref((*(mgmt_desc)).peer, (((4 as i32)) as u32));
                wlan_mgmt_txrx_desc_put(mgmt_txrx_pdev_ctx, index);
            }
        }
    }
    return (0 as u32);
}

// source line 972
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_mgmt_txrx_vdev_drain(mut vdev: *mut wlan_objmgr_vdev, mut mgmt_fill_peer_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_peer, *mut sk_buff) -> u32>, mut status: *mut core::ffi::c_void) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut mgmt_txrx_pdev_ctx: *mut mgmt_txrx_priv_pdev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_priv_pdev_context);
    let mut mgmt_desc: *mut mgmt_txrx_desc_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_desc_elem_t);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pool_size: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev context is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_vdev_drain\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_vdev_drain\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mgmt_txrx_pdev_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((1 as i32)) as u32))) as *mut mgmt_txrx_priv_pdev_context);
    if (!(!(mgmt_txrx_pdev_ctx).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mgmt txrx context is NULL\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_vdev_drain\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pool_size = (((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).free_list).max_size;
    if (!((pool_size) != 0)) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pool size is 0\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_vdev_drain\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (pool_size))) { break '__kf_loop_1; }
            if ((*(((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool).wrapping_offset((i) as isize))).in_use {
                mgmt_desc = ((((((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool).wrapping_offset((i) as isize))) as *mut mgmt_txrx_desc_elem_t);
                peer = mgmt_txrx_get_peer(pdev, (*(mgmt_desc)).desc_id);
                if !(peer).is_null() {
                    peer_vdev = wlan_peer_get_vdev(peer);
                    if ((peer_vdev) == (vdev)) {
                        if (mgmt_fill_peer_cb).is_some() {
                            ((mgmt_fill_peer_cb).unwrap_unchecked())(peer, (*(mgmt_desc)).nbuf);
                        }
                        mgmt_txrx_tx_completion_handler(pdev, (*(mgmt_desc)).desc_id, (0 as u32), status);
                    }
                }
            }
        }
    }
    return (0 as u32);
}

