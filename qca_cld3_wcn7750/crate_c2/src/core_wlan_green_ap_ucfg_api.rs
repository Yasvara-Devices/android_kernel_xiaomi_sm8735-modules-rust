// ===========================================================================
// LAYER 1: Module Core Logic — wlan_green_ap_ucfg_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/green_ap/dispatcher/src/wlan_green_ap_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_green_ap_enable_egap(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    let mut green_ap_tx_ops: *mut wlan_lmac_if_green_ap_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_green_ap_tx_ops);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_enable_egap\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_enable_egap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    green_ap_tx_ops = wlan_psoc_get_green_ap_tx_ops(green_ap_ctx);
    if (!(!(green_ap_tx_ops).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap tx ops obtained are NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_enable_egap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(((*(green_ap_tx_ops)).enable_egap).is_some())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx op for sending enable/disable green ap is NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_enable_egap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (((*(green_ap_tx_ops)).enable_egap).unwrap_unchecked())(pdev, (((&raw mut (*(green_ap_ctx)).egap_params)) as *mut wlan_green_ap_egap_params));
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_green_ap_set_ps_config(mut pdev: *mut wlan_objmgr_pdev, mut value: u8) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_set_ps_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_set_ps_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock), ((b"ucfg_green_ap_set_ps_config\0".as_ptr()) as *const u8));
    if wlan_is_egap_enabled(green_ap_ctx) {
        qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
        return (0 as u32);
    }
    (*(green_ap_ctx)).ps_enable = value;
    if ((((value) as i32)) == ((2 as i32))) {
        (*(green_ap_ctx)).ps_mode = (((2 as i32)) as u8);
    } else {
        (*(green_ap_ctx)).ps_mode = (((1 as i32)) as u8);
    }
    qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_green_ap_ll_ps(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut state: u32, mut bcn_interval: u32, mut cookie_id: *mut u64) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    let mut green_ap_tx_ops: *mut wlan_lmac_if_green_ap_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_green_ap_tx_ops);
    let mut green_ap_ll_ps_params: green_ap_ll_ps_cmd_param = core::mem::zeroed::<green_ap_ll_ps_cmd_param>();
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_ll_ps\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_ll_ps\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    green_ap_tx_ops = wlan_psoc_get_green_ap_tx_ops(green_ap_ctx);
    if (!(!(green_ap_tx_ops).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap tx ops obtained are NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_ll_ps\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(((*(green_ap_tx_ops)).ll_ps).is_some())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx op for sending green ap ll pwr save is NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_ll_ps\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(green_ap_ctx)).vdev = vdev;
    (green_ap_ll_ps_params).state = ((state) as u8);
    (green_ap_ll_ps_params).bcn_interval = ((bcn_interval) as u16);
    if (state) != 0 {
        { let __lp = ((&raw mut (green_ap_ll_ps_params).bcn_interval)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_mul((((*(green_ap_ctx)).bcn_mult) as u16)); *__lp = __nv; __nv };
    }
    (green_ap_ll_ps_params).cookie = wlan_green_ap_get_cookie_id(green_ap_ctx, state);
    (*(cookie_id)) = (((green_ap_ll_ps_params).cookie) as u64);
    return (((*(green_ap_tx_ops)).ll_ps).unwrap_unchecked())(vdev, (((&raw mut (green_ap_ll_ps_params))) as *mut green_ap_ll_ps_cmd_param));
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_green_ap_get_ps_config(mut pdev: *mut wlan_objmgr_pdev, mut ps_enable: *mut u8) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_get_ps_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_get_ps_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock), ((b"ucfg_green_ap_get_ps_config\0".as_ptr()) as *const u8));
    if wlan_is_egap_enabled(green_ap_ctx) {
        qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
        return (0 as u32);
    }
    (*(ps_enable)) = (*(green_ap_ctx)).ps_enable;
    qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_green_ap_set_transition_time(mut pdev: *mut wlan_objmgr_pdev, mut val: u32) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_set_transition_time\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_set_transition_time\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock), ((b"ucfg_green_ap_set_transition_time\0".as_ptr()) as *const u8));
    if wlan_is_egap_enabled(green_ap_ctx) {
        qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
        return (0 as u32);
    }
    (*(green_ap_ctx)).ps_trans_time = val;
    qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_green_ap_get_transition_time(mut pdev: *mut wlan_objmgr_pdev, mut ps_trans_time: *mut u32) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_get_transition_time\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_get_transition_time\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock), ((b"ucfg_green_ap_get_transition_time\0".as_ptr()) as *const u8));
    if wlan_is_egap_enabled(green_ap_ctx) {
        qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
        return (0 as u32);
    }
    (*(ps_trans_time)) = (*(green_ap_ctx)).ps_trans_time;
    qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_green_ap_config(mut pdev: *mut wlan_objmgr_pdev, mut val: u8) -> u32 {
    let mut flag: u8 = (0 as u8);
    if ((wlan_green_ap_get_capab(pdev)) == ((((11 as i32)) as u32))) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: GreenAP not supported on radio\n\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_config\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    if (val) != 0 {
        let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
        wlan_objmgr_pdev_iterate_obj_list(pdev, (((2 as i32)) as u32), Some(wlan_green_ap_check_mode), (((((&raw mut (flag))) as *mut u8)) as *mut core::ffi::c_void), (0 as u8), (((39 as i32)) as u32));
        if ((((flag) as i32)) == ((1 as i32))) {
            qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Radio not in AP/RE mode.Feature not supported\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_config\0".as_ptr()) as *const u8));
            return (((11 as i32)) as u32);
        }
        green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
        if (!(!(green_ap_ctx).is_null())) {
            qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_config\0".as_ptr()) as *const u8));
            return (((11 as i32)) as u32);
        }
        ucfg_green_ap_set_ps_config(pdev, val);
        if ((wlan_util_is_vdev_active(pdev, (((39 as i32)) as u32))) == ((0 as u32))) {
            wlan_green_ap_start(pdev);
        }
    } else {
        wlan_green_ap_stop(pdev);
    }
    return (0 as u32);
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_green_ap_enable_debug_prints(mut pdev: *mut wlan_objmgr_pdev, mut val: u32) {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_enable_debug_prints\0".as_ptr()) as *const u8));
        return;
    }
    (*(green_ap_ctx)).dbg_enable = (val) != 0;
}

// source line 297
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_green_ap_get_debug_prints(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"ucfg_green_ap_get_debug_prints\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(green_ap_ctx)).dbg_enable;
}

