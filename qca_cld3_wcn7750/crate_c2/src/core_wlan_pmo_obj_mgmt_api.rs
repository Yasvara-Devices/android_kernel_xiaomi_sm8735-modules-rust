// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_obj_mgmt_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/src/wlan_pmo_obj_mgmt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_init() -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pmo_ctx: *mut wlan_pmo_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pmo_ctx);
    '__lbl_out: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if ((pmo_allocate_ctx()) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to allocate psoc ctx\0".as_ptr()) as *const u8), ((b"pmo_init\0".as_ptr()) as *const u8));
            status = (((5 as i32)) as u32);
            break '__lbl_out;
        }
        pmo_ctx = pmo_get_context();
        if (!(!(pmo_ctx).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get pmo ctx\0".as_ptr()) as *const u8), ((b"pmo_init\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        status = wlan_objmgr_register_psoc_create_handler((((4 as i32)) as u32), Some(pmo_psoc_object_created_notification), ((pmo_ctx) as *mut core::ffi::c_void));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to register psoc create handle\0".as_ptr()) as *const u8), ((b"pmo_init\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        status = wlan_objmgr_register_psoc_destroy_handler((((4 as i32)) as u32), Some(pmo_psoc_object_destroyed_notification), ((pmo_ctx) as *mut core::ffi::c_void));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to register psoc create handle\0".as_ptr()) as *const u8), ((b"pmo_init\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        status = wlan_objmgr_register_vdev_create_handler((((4 as i32)) as u32), Some(pmo_vdev_object_created_notification), ((pmo_ctx) as *mut core::ffi::c_void));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to register vdev create handle\0".as_ptr()) as *const u8), ((b"pmo_init\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        status = wlan_objmgr_register_vdev_destroy_handler((((4 as i32)) as u32), Some(pmo_vdev_object_destroyed_notification), ((pmo_ctx) as *mut core::ffi::c_void));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to register vdev create handle\0".as_ptr()) as *const u8), ((b"pmo_init\0".as_ptr()) as *const u8));
        }
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_deinit() -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pmo_ctx: *mut wlan_pmo_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pmo_ctx);
    '__lbl_out: {
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        pmo_ctx = pmo_get_context();
        if (!(!(pmo_ctx).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get pmo ctx\0".as_ptr()) as *const u8), ((b"pmo_deinit\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        status = wlan_objmgr_unregister_psoc_create_handler((((4 as i32)) as u32), Some(pmo_psoc_object_created_notification), ((pmo_ctx) as *mut core::ffi::c_void));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to unregister psoc create handle\0".as_ptr()) as *const u8), ((b"pmo_deinit\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        status = wlan_objmgr_unregister_psoc_destroy_handler((((4 as i32)) as u32), Some(pmo_psoc_object_destroyed_notification), ((pmo_ctx) as *mut core::ffi::c_void));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to unregister psoc create handle\0".as_ptr()) as *const u8), ((b"pmo_deinit\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        status = wlan_objmgr_unregister_vdev_create_handler((((4 as i32)) as u32), Some(pmo_vdev_object_created_notification), ((pmo_ctx) as *mut core::ffi::c_void));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to unregister vdev create handle\0".as_ptr()) as *const u8), ((b"pmo_deinit\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        status = wlan_objmgr_unregister_vdev_destroy_handler((((4 as i32)) as u32), Some(pmo_vdev_object_destroyed_notification), ((pmo_ctx) as *mut core::ffi::c_void));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to unregister vdev create handle\0".as_ptr()) as *const u8), ((b"pmo_deinit\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
    } // label: out
    pmo_free_ctx();
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_psoc_object_created_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut pmo_ctx: *mut wlan_pmo_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pmo_ctx);
    '__lbl_out: {
        psoc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        pmo_ctx = pmo_get_context();
        if (!(!(pmo_ctx).is_null())) {
            {
                {
                }
            }
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get pmo ctx\0".as_ptr()) as *const u8), ((b"pmo_psoc_object_created_notification\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        psoc_ctx = ((__qdf_mem_malloc((1032u64), ((b"pmo_psoc_object_created_notification\0".as_ptr()) as *const u8), (((160 as i32)) as u32))) as *mut pmo_psoc_priv_obj);
        if (!(!(psoc_ctx).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_out;
        }
        status = wlan_objmgr_psoc_component_obj_attach(psoc, (((4 as i32)) as u32), ((psoc_ctx) as *mut core::ffi::c_void), (0 as u32));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach psoc_ctx with psoc\0".as_ptr()) as *const u8), ((b"pmo_psoc_object_created_notification\0".as_ptr()) as *const u8));
            __qdf_mem_free(((psoc_ctx) as *mut core::ffi::c_void));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_spinlock_create((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock), ((b"pmo_psoc_object_created_notification\0".as_ptr()) as *const u8), (176 as i32));
        __qdf_wake_lock_create((((&raw mut ((*(psoc_ctx)).wow).wow_wake_lock)) as *mut qdf_wake_lock), ((b"pmo_wow_wl\0".as_ptr()) as *const u8), ((b"pmo_psoc_object_created_notification\0".as_ptr()) as *const u8), (((177 as i32)) as u32));
        status = qdf_event_create((((&raw mut ((*(psoc_ctx)).wow).target_suspend)) as *mut qdf_evt));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target suspend event initialization failed\0".as_ptr()) as *const u8), ((b"pmo_psoc_object_created_notification\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        status = qdf_event_create((((&raw mut ((*(psoc_ctx)).wow).target_resume)) as *mut qdf_evt));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target resume event initialization failed\0".as_ptr()) as *const u8), ((b"pmo_psoc_object_created_notification\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_atomic_init((((&raw mut ((*(psoc_ctx)).wow).wow_initial_wake_up)) as *mut atomic_t));
        target_if_pmo_register_tx_ops((((&raw mut (*(psoc_ctx)).pmo_tx_ops)) as *mut wlan_pmo_tx_ops));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_psoc_object_destroyed_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        psoc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc_ctx = pmo_psoc_get_priv(psoc);
        status = wlan_objmgr_psoc_component_obj_detach(psoc, (((4 as i32)) as u32), ((psoc_ctx) as *mut core::ffi::c_void));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach psoc_ctx from psoc\0".as_ptr()) as *const u8), ((b"pmo_psoc_object_destroyed_notification\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_spinlock_destroy((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock));
        qdf_event_destroy((((&raw mut ((*(psoc_ctx)).wow).target_suspend)) as *mut qdf_evt));
        qdf_event_destroy((((&raw mut ((*(psoc_ctx)).wow).target_resume)) as *mut qdf_evt));
        __qdf_wake_lock_destroy((((&raw mut ((*(psoc_ctx)).wow).wow_wake_lock)) as *mut qdf_wake_lock), ((b"pmo_psoc_object_destroyed_notification\0".as_ptr()) as *const u8), (((222 as i32)) as u32));
        qdf_mem_zero(((psoc_ctx) as *mut core::ffi::c_void), (((1032u64)) as u32));
        __qdf_mem_free(((psoc_ctx) as *mut core::ffi::c_void));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 245
#[inline(always)]
unsafe extern "C" fn pmo_vdev_dynamic_arp_ns_offload_init(mut vdev_ctx: *mut pmo_vdev_priv_obj) {
}

// source line 248
#[inline(always)]
unsafe extern "C" fn pmo_vdev_dynamic_arp_ns_offload_deinit(mut vdev_ctx: *mut pmo_vdev_priv_obj) {
}

// source line 251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_vdev_object_created_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        psoc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = pmo_vdev_get_psoc(vdev);
        psoc_ctx = pmo_psoc_get_priv(psoc);
        vdev_ctx = ((__qdf_mem_malloc((1080u64), ((b"pmo_vdev_object_created_notification\0".as_ptr()) as *const u8), (((265 as i32)) as u32))) as *mut pmo_vdev_priv_obj);
        if (!(!(vdev_ctx).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_out;
        }
        status = wlan_objmgr_vdev_component_obj_attach(vdev, (((4 as i32)) as u32), ((vdev_ctx) as *mut core::ffi::c_void), (0 as u32));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach vdev_ctx with vdev\0".as_ptr()) as *const u8), ((b"pmo_vdev_object_created_notification\0".as_ptr()) as *const u8));
            __qdf_mem_free(((vdev_ctx) as *mut core::ffi::c_void));
            break '__lbl_out;
        }
        qdf_spinlock_create((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_vdev_object_created_notification\0".as_ptr()) as *const u8), (280 as i32));
        (*(vdev_ctx)).magic_ptrn_enable = ((*(psoc_ctx)).psoc_cfg).magic_ptrn_enable;
        (*(vdev_ctx)).ptrn_match_enable = ((*(psoc_ctx)).psoc_cfg).ptrn_match_enable_all_vdev;
        (*(vdev_ctx)).pmo_psoc_ctx = psoc_ctx;
        qdf_atomic_init((((&raw mut (*(vdev_ctx)).gtk_err_enable)) as *mut atomic_t));
        pmo_vdev_dynamic_arp_ns_offload_init(vdev_ctx);
        ((*(vdev_ctx)).ps_params).opm_mode = ((*(psoc_ctx)).psoc_cfg).power_save_mode;
        ((*(vdev_ctx)).ps_params).ps_ito = (((200 as i32)) as u16);
        ((*(vdev_ctx)).ps_params).ps_opm_level = (((1 as i32)) as u8);
        ((*(vdev_ctx)).ps_params).spec_wake = (0 as u16);
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as u32);
    0 as u32
}

// source line 306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_vdev_ready(mut vdev: *mut wlan_objmgr_vdev, mut bridgeaddr: *mut qdf_mac_addr) -> u32 {
    let mut status: u32 = wlan_objmgr_vdev_try_get_ref(vdev, (((10 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        return status;
    }
    pmo_set_vdev_bridge_addr(vdev, bridgeaddr);
    pmo_register_wow_wakeup_events(vdev);
    pmo_register_wow_default_patterns(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((10 as i32)) as u32));
    return (0 as u32);
}

// source line 333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_vdev_object_destroyed_notification(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut status: u32 = (0 as u32);
    vdev_ctx = pmo_vdev_get_priv(vdev);
    status = wlan_objmgr_vdev_component_obj_detach(vdev, (((4 as i32)) as u32), ((vdev_ctx) as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach vdev_ctx with vdev\0".as_ptr()) as *const u8), ((b"pmo_vdev_object_destroyed_notification\0".as_ptr()) as *const u8));
    }
    qdf_spinlock_destroy((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    pmo_vdev_dynamic_arp_ns_offload_deinit(vdev_ctx);
    __qdf_mem_free(((vdev_ctx) as *mut core::ffi::c_void));
    return status;
}

// source line 354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_register_suspend_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut pmo_ctx: *mut wlan_pmo_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pmo_ctx);
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        status = (0 as u32);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        pmo_ctx = pmo_get_context();
        if (!(!(pmo_ctx).is_null())) {
            {
                {
                }
            }
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get pmo ctx\0".as_ptr()) as *const u8), ((b"pmo_register_suspend_handler\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        if ((((id) < ((0 as u32)))) || (((id) >= ((((54 as i32)) as u32))))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: component id: %d is %s then valid components id\0".as_ptr()) as *const u8), ((b"pmo_register_suspend_handler\0".as_ptr()) as *const u8), id, (if ((id) < ((0 as u32))) { ((b"Less\0".as_ptr()) as *mut u8) } else { ((b"More\0".as_ptr()) as *mut u8) }));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_spin_lock_bh((((&raw mut (*(pmo_ctx)).lock)) as *mut qdf_spinlock), ((b"pmo_register_suspend_handler\0".as_ptr()) as *const u8));
        (*((((&raw mut (*(pmo_ctx)).pmo_suspend_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = handler;
        (*((((&raw mut (*(pmo_ctx)).pmo_suspend_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = arg;
        qdf_spin_unlock_bh((((&raw mut (*(pmo_ctx)).lock)) as *mut qdf_spinlock));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_unregister_suspend_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>) -> u32 {
    let mut pmo_ctx: *mut wlan_pmo_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pmo_ctx);
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        status = (0 as u32);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        pmo_ctx = pmo_get_context();
        if (!(!(pmo_ctx).is_null())) {
            {
                {
                }
            }
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get pmo ctx\0".as_ptr()) as *const u8), ((b"pmo_unregister_suspend_handler\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        if ((((id) < ((0 as u32)))) || (((id) >= ((((54 as i32)) as u32))))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: component id: %d is %s then valid components id\0".as_ptr()) as *const u8), ((b"pmo_unregister_suspend_handler\0".as_ptr()) as *const u8), id, (if ((id) < ((0 as u32))) { ((b"Less\0".as_ptr()) as *mut u8) } else { ((b"More\0".as_ptr()) as *mut u8) }));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_spin_lock_bh((((&raw mut (*(pmo_ctx)).lock)) as *mut qdf_spinlock), ((b"pmo_unregister_suspend_handler\0".as_ptr()) as *const u8));
        if ((((match ((*((((&raw mut (*(pmo_ctx)).pmo_suspend_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match (handler) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
            (*((((&raw mut (*(pmo_ctx)).pmo_suspend_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>::None);
            (*((((&raw mut (*(pmo_ctx)).pmo_suspend_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            qdf_spin_unlock_bh((((&raw mut (*(pmo_ctx)).lock)) as *mut qdf_spinlock));
        } else {
            qdf_spin_unlock_bh((((&raw mut (*(pmo_ctx)).lock)) as *mut qdf_spinlock));
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't find suspend handler for component id: %d \0".as_ptr()) as *const u8), ((b"pmo_unregister_suspend_handler\0".as_ptr()) as *const u8), id);
            status = (((16 as i32)) as u32);
        }
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_register_resume_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut pmo_ctx: *mut wlan_pmo_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pmo_ctx);
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        status = (0 as u32);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        pmo_ctx = pmo_get_context();
        if (!(!(pmo_ctx).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get pmo ctx\0".as_ptr()) as *const u8), ((b"pmo_register_resume_handler\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        if ((((id) < ((0 as u32)))) || (((id) >= ((((54 as i32)) as u32))))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: component id: %d is %s then valid components id\0".as_ptr()) as *const u8), ((b"pmo_register_resume_handler\0".as_ptr()) as *const u8), id, (if ((id) < ((0 as u32))) { ((b"Less\0".as_ptr()) as *mut u8) } else { ((b"More\0".as_ptr()) as *mut u8) }));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_spin_lock_bh((((&raw mut (*(pmo_ctx)).lock)) as *mut qdf_spinlock), ((b"pmo_register_resume_handler\0".as_ptr()) as *const u8));
        (*((((&raw mut (*(pmo_ctx)).pmo_resume_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = handler;
        (*((((&raw mut (*(pmo_ctx)).pmo_resume_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = arg;
        qdf_spin_unlock_bh((((&raw mut (*(pmo_ctx)).lock)) as *mut qdf_spinlock));
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_unregister_resume_handler(mut id: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>) -> u32 {
    let mut pmo_ctx: *mut wlan_pmo_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pmo_ctx);
    let mut status: u32 = 0 as u32;
    '__lbl_out: {
        status = (0 as u32);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        pmo_ctx = pmo_get_context();
        if (!(!(pmo_ctx).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get pmo ctx\0".as_ptr()) as *const u8), ((b"pmo_unregister_resume_handler\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        if ((((id) < ((0 as u32)))) || (((id) >= ((((54 as i32)) as u32))))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: component id: %d is %s then valid components id\0".as_ptr()) as *const u8), ((b"pmo_unregister_resume_handler\0".as_ptr()) as *const u8), id, (if ((id) < ((0 as u32))) { ((b"Less\0".as_ptr()) as *mut u8) } else { ((b"More\0".as_ptr()) as *mut u8) }));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_spin_lock_bh((((&raw mut (*(pmo_ctx)).lock)) as *mut qdf_spinlock), ((b"pmo_unregister_resume_handler\0".as_ptr()) as *const u8));
        if ((((match ((*((((&raw mut (*(pmo_ctx)).pmo_resume_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match (handler) { Some(__f) => __f as usize, None => 0usize }) as u64))) {
            (*((((&raw mut (*(pmo_ctx)).pmo_resume_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((id) as isize)) = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>::None);
            (*((((&raw mut (*(pmo_ctx)).pmo_resume_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            qdf_spin_unlock_bh((((&raw mut (*(pmo_ctx)).lock)) as *mut qdf_spinlock));
        } else {
            qdf_spin_unlock_bh((((&raw mut (*(pmo_ctx)).lock)) as *mut qdf_spinlock));
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't find resume handler for component id: %d \0".as_ptr()) as *const u8), ((b"pmo_unregister_resume_handler\0".as_ptr()) as *const u8), id);
            status = (((16 as i32)) as u32);
        }
    } // label: out
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_suspend_all_components(mut psoc: *mut wlan_objmgr_psoc, mut suspend_type: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut resume_status: u32 = 0 as u32;
    let mut pmo_ctx: *mut wlan_pmo_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pmo_ctx);
    let mut i: i32 = 0 as i32;
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit_with_status: {
        '__lbl_suspend_recovery: {
            status = (0 as u32);
            pmo_ctx = pmo_get_context();
            if (!(!(pmo_ctx).is_null())) {
                qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get pmo ctx\0".as_ptr()) as *const u8), ((b"pmo_suspend_all_components\0".as_ptr()) as *const u8));
                status = (((16 as i32)) as u32);
                break '__lbl_exit_with_status;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((54 as i32)))) { break '__kf_loop_1; }
                    qdf_spin_lock_bh((((&raw mut (*(pmo_ctx)).lock)) as *mut qdf_spinlock), ((b"pmo_suspend_all_components\0".as_ptr()) as *const u8));
                    handler = (*((((&raw mut (*(pmo_ctx)).pmo_suspend_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((i) as isize));
                    arg = (*((((&raw mut (*(pmo_ctx)).pmo_suspend_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize));
                    qdf_spin_unlock_bh((((&raw mut (*(pmo_ctx)).lock)) as *mut qdf_spinlock));
                    if (!((handler).is_some())) {
                        continue '__kf_loop_1;
                    }
                    status = ((handler).unwrap_unchecked())(psoc, arg);
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: component %d failed to suspend; status: %d\0".as_ptr()) as *const u8), ((b"pmo_suspend_all_components\0".as_ptr()) as *const u8), i, status);
                        break '__lbl_suspend_recovery;
                    }
                }
            }
            break '__lbl_exit_with_status;
        } // label: suspend_recovery
        {
            { let __old = i; let __nv = __old.wrapping_sub((1 as i32)); i = __nv; __nv };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                qdf_spin_lock_bh((((&raw mut (*(pmo_ctx)).lock)) as *mut qdf_spinlock), ((b"pmo_suspend_all_components\0".as_ptr()) as *const u8));
                handler = (*((((&raw mut (*(pmo_ctx)).pmo_resume_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((i) as isize));
                arg = (*((((&raw mut (*(pmo_ctx)).pmo_resume_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize));
                qdf_spin_unlock_bh((((&raw mut (*(pmo_ctx)).lock)) as *mut qdf_spinlock));
                if (!((handler).is_some())) {
                    continue '__kf_loop_2;
                }
                resume_status = ((handler).unwrap_unchecked())(psoc, arg);
                if (((0 as u32)) != (resume_status)) {
                }
            }
        }
    } // label: exit_with_status
    return status;
    0 as u32
}

// source line 556
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_resume_all_components(mut psoc: *mut wlan_objmgr_psoc, mut suspend_type: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pmo_ctx: *mut wlan_pmo_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pmo_ctx);
    let mut i: u8 = 0 as u8;
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>::None);
    let mut arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit_with_status: {
        status = (0 as u32);
        pmo_ctx = pmo_get_context();
        if (!(!(pmo_ctx).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get pmo ctx\0".as_ptr()) as *const u8), ((b"pmo_resume_all_components\0".as_ptr()) as *const u8));
            {
                {
                }
            }
            status = (((16 as i32)) as u32);
            break '__lbl_exit_with_status;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
                qdf_spin_lock_bh((((&raw mut (*(pmo_ctx)).lock)) as *mut qdf_spinlock), ((b"pmo_resume_all_components\0".as_ptr()) as *const u8));
                handler = (*((((&raw mut (*(pmo_ctx)).pmo_resume_handler)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>)).wrapping_offset((i) as isize));
                arg = (*((((&raw mut (*(pmo_ctx)).pmo_resume_handler_arg)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize));
                qdf_spin_unlock_bh((((&raw mut (*(pmo_ctx)).lock)) as *mut qdf_spinlock));
                if (!((handler).is_some())) {
                    continue '__kf_loop_1;
                }
                status = ((handler).unwrap_unchecked())(psoc, arg);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((77 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Non-recoverable failure occurred!\0".as_ptr()) as *const u8), ((b"pmo_resume_all_components\0".as_ptr()) as *const u8));
                    qdf_trace_msg((((77 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: component %d failed to resume; status: %d\0".as_ptr()) as *const u8), ((b"pmo_resume_all_components\0".as_ptr()) as *const u8), ((i) as i32), status);
                    {
                        {
                        }
                    }
                }
            }
        }
    } // label: exit_with_status
    return status;
    0 as u32
}

// source line 596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_register_pause_bitmap_notifier(mut psoc: *mut wlan_objmgr_psoc, mut handler: Option<unsafe extern "C" fn(u8, u16)>) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_register_pause_bitmap_notifier\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((handler).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo_notify_vdev_pause_bitmap is null\0".as_ptr()) as *const u8), ((b"pmo_register_pause_bitmap_notifier\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_register_pause_bitmap_notifier\0".as_ptr()) as *const u8));
        return status;
    }
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            (*(psoc_ctx)).pause_bitmap_notifier = handler;
        }
    }
    wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    return (0 as u32);
}

// source line 627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_unregister_pause_bitmap_notifier(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_unregister_pause_bitmap_notifier\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_unregister_pause_bitmap_notifier\0".as_ptr()) as *const u8));
        return status;
    }
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            (*(psoc_ctx)).pause_bitmap_notifier = (Option::<unsafe extern "C" fn(u8, u16)>::None);
        }
    }
    wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    return (0 as u32);
}

// source line 652
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_register_get_pause_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut handler: Option<unsafe extern "C" fn(u8) -> u16>) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_register_get_pause_bitmap\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((handler).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo_get_pause_bitmap is null\0".as_ptr()) as *const u8), ((b"pmo_register_get_pause_bitmap\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_register_get_pause_bitmap\0".as_ptr()) as *const u8));
        return status;
    }
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            (*(psoc_ctx)).get_pause_bitmap = handler;
        }
    }
    wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    return (0 as u32);
}

// source line 683
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_unregister_get_pause_bitmap(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_unregister_get_pause_bitmap\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_unregister_get_pause_bitmap\0".as_ptr()) as *const u8));
        return status;
    }
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            (*(psoc_ctx)).get_pause_bitmap = (Option::<unsafe extern "C" fn(u8) -> u16>::None);
        }
    }
    wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    return (0 as u32);
}

// source line 708
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_register_is_device_in_low_pwr_mode(mut psoc: *mut wlan_objmgr_psoc, mut handler: Option<unsafe extern "C" fn(u8) -> bool>) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_register_is_device_in_low_pwr_mode\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((handler).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo_get_pause_bitmap is null\0".as_ptr()) as *const u8), ((b"pmo_register_is_device_in_low_pwr_mode\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_register_is_device_in_low_pwr_mode\0".as_ptr()) as *const u8));
        return status;
    }
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            (*(psoc_ctx)).is_device_in_low_pwr_mode = handler;
        }
    }
    wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    return (0 as u32);
}

// source line 740
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_unregister_is_device_in_low_pwr_mode(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_unregister_is_device_in_low_pwr_mode\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_unregister_is_device_in_low_pwr_mode\0".as_ptr()) as *const u8));
        return status;
    }
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            (*(psoc_ctx)).is_device_in_low_pwr_mode = (Option::<unsafe extern "C" fn(u8) -> bool>::None);
        }
    }
    wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    return (0 as u32);
}

// source line 765
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_register_get_dtim_period_callback(mut psoc: *mut wlan_objmgr_psoc, mut handler: Option<unsafe extern "C" fn(u8, *mut u8) -> u32>) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_register_get_dtim_period_callback\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((handler).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo_get_dtim_period is null\0".as_ptr()) as *const u8), ((b"pmo_register_get_dtim_period_callback\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_register_get_dtim_period_callback\0".as_ptr()) as *const u8));
        return status;
    }
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            (*(psoc_ctx)).get_dtim_period = handler;
        }
    }
    wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    return (0 as u32);
}

// source line 796
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_unregister_get_dtim_period_callback(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_unregister_get_dtim_period_callback\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_unregister_get_dtim_period_callback\0".as_ptr()) as *const u8));
        return status;
    }
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            (*(psoc_ctx)).get_dtim_period = (Option::<unsafe extern "C" fn(u8, *mut u8) -> u32>::None);
        }
    }
    wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    return (0 as u32);
}

// source line 821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_register_get_beacon_interval_callback(mut psoc: *mut wlan_objmgr_psoc, mut handler: Option<unsafe extern "C" fn(u8, *mut u16) -> u32>) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_register_get_beacon_interval_callback\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((handler).is_some())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo_get_beacon_interval is null\0".as_ptr()) as *const u8), ((b"pmo_register_get_beacon_interval_callback\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_register_get_beacon_interval_callback\0".as_ptr()) as *const u8));
        return status;
    }
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            (*(psoc_ctx)).get_beacon_interval = handler;
        }
    }
    wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    return (0 as u32);
}

// source line 852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_unregister_get_beacon_interval_callback(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_ctx: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"pmo_unregister_get_beacon_interval_callback\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((10 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmo cannot get the reference out of psoc\0".as_ptr()) as *const u8), ((b"pmo_unregister_get_beacon_interval_callback\0".as_ptr()) as *const u8));
        return status;
    }
    {
        psoc_ctx = pmo_psoc_get_priv(psoc);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { qdf_spin_unlock_bh((((&raw mut (*(psoc_ctx)).lock)) as *mut qdf_spinlock)); { let __v: *mut pmo_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_psoc_priv_obj); psoc_ctx = __v; __v } }; }
            if !(__pmo_spinlock_bh_safe(psoc_ctx)) { break '__kf_loop_1; }
            (*(psoc_ctx)).get_beacon_interval = (Option::<unsafe extern "C" fn(u8, *mut u16) -> u32>::None);
        }
    }
    wlan_objmgr_psoc_release_ref(psoc, (((10 as i32)) as u32));
    return (0 as u32);
}

// source line 877
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pmo_get_sap_mode_bus_suspend(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    if (!(!(pmo_psoc_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ((*(pmo_psoc_ctx)).psoc_cfg).is_bus_suspend_enabled_in_sap_mode;
}

// source line 888
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pmo_get_go_mode_bus_suspend(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut pmo_psoc_ctx: *mut pmo_psoc_priv_obj = pmo_psoc_get_priv(psoc);
    if (!(!(pmo_psoc_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ((*(pmo_psoc_ctx)).psoc_cfg).is_bus_suspend_enabled_in_go_mode;
}

// source line 898
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pmo_no_op_on_page_fault(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return pmo_no_op_on_page_fault(psoc);
}

// source line 903
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pmo_enable_ssr_on_page_fault(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return pmo_enable_ssr_on_page_fault(psoc);
}

// source line 909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pmo_get_min_pagefault_wakeups_for_action(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    return pmo_get_min_pagefault_wakeups_for_action(psoc);
}

// source line 915
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pmo_get_interval_for_pagefault_wakeup_counts(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return pmo_get_interval_for_pagefault_wakeup_counts(psoc);
}

// source line 920
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pmo_get_listen_interval(mut vdev: *mut wlan_objmgr_vdev, mut listen_interval: *mut u32) -> u32 {
    return pmo_core_get_listen_interval(vdev, listen_interval);
}

// source line 926
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pmo_set_ps_params(mut vdev: *mut wlan_objmgr_vdev, mut ps_params: *mut pmo_ps_params) {
    pmo_core_vdev_set_ps_params(vdev, ps_params);
}

// source line 932
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pmo_get_ps_params(mut vdev: *mut wlan_objmgr_vdev, mut ps_params: *mut pmo_ps_params) -> u32 {
    return pmo_core_vdev_get_ps_params(vdev, ps_params);
}

