// ===========================================================================
// LAYER 1: Module Core Logic — wlan_green_ap_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/green_ap/dispatcher/src/wlan_green_ap_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_get_capab(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut green_ap_tx_ops: *mut wlan_lmac_if_green_ap_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_green_ap_tx_ops);
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_get_capab\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    green_ap_tx_ops = wlan_psoc_get_green_ap_tx_ops(green_ap_ctx);
    if (!(!(green_ap_tx_ops).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap tx ops obtained are NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_get_capab\0".as_ptr()) as *const u8));
        return (((14 as i32)) as u32);
    }
    if ((*(green_ap_tx_ops)).get_capab).is_some() {
        return (((*(green_ap_tx_ops)).get_capab).unwrap_unchecked())(pdev);
    }
    return (0 as u32);
}

// source line 67
unsafe extern "C" fn wlan_green_ap_pdev_obj_create_notification(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    let mut status: u32 = 0 as u32;
    '__lbl_err_pdev_attach: {
        status = (0 as u32);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_pdev_obj_create_notification\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        green_ap_ctx = ((__qdf_mem_malloc((160u64), ((b"wlan_green_ap_pdev_obj_create_notification\0".as_ptr()) as *const u8), (((78 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
        if (!(!(green_ap_ctx).is_null())) {
            return (((2 as i32)) as u32);
        }
        (*(green_ap_ctx)).ps_state = (((1 as i32)) as u32);
        (*(green_ap_ctx)).ps_event = (((8 as i32)) as u32);
        (*(green_ap_ctx)).ps_mode = (((1 as i32)) as u8);
        (*(green_ap_ctx)).num_nodes = (0 as u32);
        (*(green_ap_ctx)).num_nodes_multistream = (0 as u32);
        (*(green_ap_ctx)).ps_on_time = (0 as u8);
        (*(green_ap_ctx)).ps_trans_time = (((20 as i32)) as u32);
        (*(green_ap_ctx)).pdev = pdev;
        qdf_timer_init((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(green_ap_ctx)).ps_timer)) as *mut __qdf_timer_t), Some(wlan_green_ap_timer_fn), ((pdev) as *mut core::ffi::c_void), (((1 as i32)) as u32));
        qdf_spinlock_create((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock), ((b"wlan_green_ap_pdev_obj_create_notification\0".as_ptr()) as *const u8), (96 as i32));
        if ((wlan_objmgr_pdev_component_obj_attach(pdev, (((22 as i32)) as u32), ((green_ap_ctx) as *mut core::ffi::c_void), (0 as u32))) != ((0 as u32))) {
            qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach green ap ctx in pdev ctx\0".as_ptr()) as *const u8), ((b"wlan_green_ap_pdev_obj_create_notification\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_err_pdev_attach;
        }
        qdf_trace_msg((((93 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Green AP creation successful, green ap ctx: %pK, pdev: %pK\0".as_ptr()) as *const u8), ((b"wlan_green_ap_pdev_obj_create_notification\0".as_ptr()) as *const u8), green_ap_ctx, pdev);
        return (0 as u32);
    } // label: err_pdev_attach
    qdf_spinlock_destroy((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
    qdf_timer_free((((&raw mut (*(green_ap_ctx)).ps_timer)) as *mut __qdf_timer_t));
    __qdf_mem_free(((green_ap_ctx) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 129
unsafe extern "C" fn wlan_green_ap_pdev_obj_destroy_notification(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_pdev_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context is already NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_pdev_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_trace_msg((((93 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Deleting green ap pdev obj, green ap ctx: %pK, pdev: %pK\0".as_ptr()) as *const u8), ((b"wlan_green_ap_pdev_obj_destroy_notification\0".as_ptr()) as *const u8), green_ap_ctx, pdev);
    if ((wlan_objmgr_pdev_component_obj_detach(pdev, (((22 as i32)) as u32), ((green_ap_ctx) as *mut core::ffi::c_void))) != ((0 as u32))) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach green ap ctx in psoc ctx\0".as_ptr()) as *const u8), ((b"wlan_green_ap_pdev_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_timer_free((((&raw mut (*(green_ap_ctx)).ps_timer)) as *mut __qdf_timer_t));
    qdf_spinlock_destroy((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((green_ap_ctx) as *mut core::ffi::c_void));
    qdf_trace_msg((((93 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: green ap deletion successful\0".as_ptr()) as *const u8), ((b"wlan_green_ap_pdev_obj_destroy_notification\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_err_pdev_create: {
        '__lbl_err_pdev_delete: {
            status = (0 as u32);
            status = wlan_objmgr_register_pdev_create_handler((((22 as i32)) as u32), Some(wlan_green_ap_pdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register green ap obj create handler\0".as_ptr()) as *const u8), ((b"wlan_green_ap_init\0".as_ptr()) as *const u8));
                break '__lbl_err_pdev_create;
            }
            status = wlan_objmgr_register_pdev_destroy_handler((((22 as i32)) as u32), Some(wlan_green_ap_pdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register green ap obj destroy handler\0".as_ptr()) as *const u8), ((b"wlan_green_ap_init\0".as_ptr()) as *const u8));
                break '__lbl_err_pdev_delete;
            }
            qdf_trace_msg((((93 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Successfully registered create and destroy handlers with objmgr\0".as_ptr()) as *const u8), ((b"wlan_green_ap_init\0".as_ptr()) as *const u8));
            return (0 as u32);
        } // label: err_pdev_delete
        wlan_objmgr_unregister_pdev_create_handler((((22 as i32)) as u32), Some(wlan_green_ap_pdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: err_pdev_create
    return status;
    0 as u32
}

// source line 199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_deinit() -> u32 {
    if ((wlan_objmgr_unregister_pdev_create_handler((((22 as i32)) as u32), Some(wlan_green_ap_pdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_pdev_destroy_handler((((22 as i32)) as u32), Some(wlan_green_ap_pdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    qdf_trace_msg((((93 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Successfully unregistered create and destroy handlers with objmgr\0".as_ptr()) as *const u8), ((b"wlan_green_ap_deinit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 228
unsafe extern "C" fn wlan_green_ap_set_bcn_mult(mut pdev: *mut wlan_objmgr_pdev) {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_set_bcn_mult\0".as_ptr()) as *const u8));
        return;
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_set_bcn_mult\0".as_ptr()) as *const u8));
        return;
    }
    (*(green_ap_ctx)).bcn_mult = (*(cfg_psoc_get_values(psoc))).__CFG_GAP_LL_PS_LOW_BEACON_MULT_internal;
}

// source line 255
unsafe extern "C" fn wlan_green_ap_init_cmd_count(mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx) {
    qdf_atomic_init((((&raw mut (*(green_ap_ctx)).ps_dis_cmd_cnt)) as *mut atomic_t));
    qdf_atomic_set((((&raw mut (*(green_ap_ctx)).ps_en_cmd_cnt)) as *mut atomic_t), (1 as i32));
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_pdev_open(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_pdev_open\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_pdev_open\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_pdev_open\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock), ((b"wlan_green_ap_pdev_open\0".as_ptr()) as *const u8));
    (*(green_ap_ctx)).ps_enable = (((*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_GREEN_AP_FEATURE_internal) as u8);
    ((*(green_ap_ctx)).egap_params).host_enable_egap = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_EGAP_FEATURE_internal;
    ((*(green_ap_ctx)).egap_params).egap_inactivity_time = (*(cfg_psoc_get_values(psoc))).__CFG_EGAP_INACT_TIME_FEATURE_internal;
    ((*(green_ap_ctx)).egap_params).egap_wait_time = (*(cfg_psoc_get_values(psoc))).__CFG_EGAP_WAIT_TIME_FEATURE_internal;
    ((*(green_ap_ctx)).egap_params).egap_feature_flags = (*(cfg_psoc_get_values(psoc))).__CFG_EGAP_FLAGS_FEATURE_internal;
    wlan_green_ap_set_bcn_mult(pdev);
    wlan_green_ap_init_cmd_count(green_ap_ctx);
    qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_start(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_start\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_start\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((93 as i32)) as u32), ((b"Green AP start received\0".as_ptr()) as *const u8));
    qdf_spin_lock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock), ((b"wlan_green_ap_start\0".as_ptr()) as *const u8));
    if wlan_is_egap_enabled(green_ap_ctx) {
        qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
        __qdf_trace_noop((((93 as i32)) as u32), ((b"enhanced green ap support is enabled\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if (((*(green_ap_ctx)).ps_state) == ((((1 as i32)) as u32))) {
        if ((*(green_ap_ctx)).ps_enable) != 0 {
            qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
            return wlan_green_ap_state_mc(green_ap_ctx, (((1 as i32)) as u32));
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
    return (((6 as i32)) as u32);
}

// source line 357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_stop(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_stop\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_stop\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((93 as i32)) as u32), ((b"Green AP stop received\0".as_ptr()) as *const u8));
    qdf_spin_lock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock), ((b"wlan_green_ap_stop\0".as_ptr()) as *const u8));
    if wlan_is_egap_enabled(green_ap_ctx) {
        qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
        __qdf_trace_noop((((93 as i32)) as u32), ((b"enhanced green ap support is enabled\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_timer_stop((((&raw mut (*(green_ap_ctx)).ps_timer)) as *mut __qdf_timer_t));
    (*(green_ap_ctx)).ps_enable = (0 as u8);
    qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
    return wlan_green_ap_state_mc(green_ap_ctx, (((2 as i32)) as u32));
}

// source line 393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_add_sta(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_add_sta\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_add_sta\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((93 as i32)) as u32), ((b"Green AP add sta received\0".as_ptr()) as *const u8));
    qdf_spin_lock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock), ((b"wlan_green_ap_add_sta\0".as_ptr()) as *const u8));
    if wlan_is_egap_enabled(green_ap_ctx) {
        qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
        __qdf_trace_noop((((93 as i32)) as u32), ((b"enhanced green ap support is enabled\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
    return wlan_green_ap_state_mc(green_ap_ctx, (((3 as i32)) as u32));
}

// source line 423
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_add_multistream_sta(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_add_multistream_sta\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_add_multistream_sta\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((93 as i32)) as u32), ((b"Green AP add multistream sta received\0".as_ptr()) as *const u8));
    qdf_spin_lock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock), ((b"wlan_green_ap_add_multistream_sta\0".as_ptr()) as *const u8));
    if wlan_is_egap_enabled(green_ap_ctx) {
        qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
        __qdf_trace_noop((((93 as i32)) as u32), ((b"enhanced green ap support is enabled\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
    return wlan_green_ap_state_mc(green_ap_ctx, (((5 as i32)) as u32));
}

// source line 453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_del_sta(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_del_sta\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_del_sta\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((93 as i32)) as u32), ((b"Green AP del sta received\0".as_ptr()) as *const u8));
    qdf_spin_lock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock), ((b"wlan_green_ap_del_sta\0".as_ptr()) as *const u8));
    if wlan_is_egap_enabled(green_ap_ctx) {
        qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
        __qdf_trace_noop((((93 as i32)) as u32), ((b"enhanced green ap support is enabled\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
    return wlan_green_ap_state_mc(green_ap_ctx, (((4 as i32)) as u32));
}

// source line 483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_del_multistream_sta(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_del_multistream_sta\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_del_multistream_sta\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((93 as i32)) as u32), ((b"Green AP del multistream sta received\0".as_ptr()) as *const u8));
    qdf_spin_lock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock), ((b"wlan_green_ap_del_multistream_sta\0".as_ptr()) as *const u8));
    if wlan_is_egap_enabled(green_ap_ctx) {
        qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((93 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: enhanced green ap support is enabled\0".as_ptr()) as *const u8), ((b"wlan_green_ap_del_multistream_sta\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
    return wlan_green_ap_state_mc(green_ap_ctx, (((6 as i32)) as u32));
}

// source line 513
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_is_ps_enabled(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_is_ps_enabled\0".as_ptr()) as *const u8));
        return ((4 as i32)) != 0;
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_is_ps_enabled\0".as_ptr()) as *const u8));
        return ((16 as i32)) != 0;
    }
    if (((((*(green_ap_ctx)).ps_state) == ((((4 as i32)) as u32)))) && (((((*(green_ap_ctx)).ps_enable) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 537
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_suspend_handle(mut pdev: *mut wlan_objmgr_pdev) {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_suspend_handle\0".as_ptr()) as *const u8));
        return;
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_suspend_handle\0".as_ptr()) as *const u8));
        return;
    }
    wlan_green_ap_stop(pdev);
    (*(green_ap_ctx)).ps_enable = (((2 as i32)) as u8);
}

// source line 559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_is_ps_waiting(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_is_ps_waiting\0".as_ptr()) as *const u8));
        return ((4 as i32)) != 0;
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_is_ps_waiting\0".as_ptr()) as *const u8));
        return ((16 as i32)) != 0;
    }
    if (((((*(green_ap_ctx)).ps_state) == ((((3 as i32)) as u32)))) && (((((*(green_ap_ctx)).ps_enable) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

