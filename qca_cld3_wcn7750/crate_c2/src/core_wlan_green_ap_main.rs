// ===========================================================================
// LAYER 1: Module Core Logic — wlan_green_ap_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/green_ap/core/src/wlan_green_ap_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_is_egap_enabled: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_is_egap_enabled ; .previous");

// source line 35
unsafe extern "C" fn wlan_green_ap_ant_ps_reset(mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx) -> u32 {
    let mut green_ap_tx_ops: *mut wlan_lmac_if_green_ap_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_green_ap_tx_ops);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_ant_ps_reset\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pdev = (*(green_ap_ctx)).pdev;
    green_ap_tx_ops = wlan_psoc_get_green_ap_tx_ops(green_ap_ctx);
    if (!(!(green_ap_tx_ops).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap tx ops obtained are NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_ant_ps_reset\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(((*(green_ap_tx_ops)).reset_dev).is_some())) {
        return (0 as u32);
    }
    if ((wlan_util_is_vdev_active(pdev, (((39 as i32)) as u32))) == ((0 as u32))) {
        (((*(green_ap_tx_ops)).reset_dev).unwrap_unchecked())(pdev);
    } else {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Green AP tried to enable IRQs when invalid\0".as_ptr()) as *const u8), ((b"wlan_green_ap_ant_ps_reset\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_psoc_get_green_ap_tx_ops(mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx) -> *mut wlan_lmac_if_green_ap_tx_ops {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (*(green_ap_ctx)).pdev;
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_psoc_get_green_ap_tx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_green_ap_tx_ops);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_psoc_get_green_ap_tx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_green_ap_tx_ops);
    }
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"wlan_psoc_get_green_ap_tx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_green_ap_tx_ops);
    }
    return (((&raw mut (*(tx_ops)).green_ap_tx_ops)) as *mut wlan_lmac_if_green_ap_tx_ops);
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_egap_enabled(mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx) -> bool {
    let mut egap_params: *mut wlan_green_ap_egap_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_green_ap_egap_params);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_is_egap_enabled\0".as_ptr()) as *const u8));
        return ((4 as i32)) != 0;
    }
    egap_params = (((&raw mut (*(green_ap_ctx)).egap_params)) as *mut wlan_green_ap_egap_params);
    if ((((((((*(egap_params)).fw_egap_support) as i32)) != 0) && (((((*(egap_params)).host_enable_egap) as i32)) != 0))) && (((*(egap_params)).egap_feature_flags) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 122
unsafe extern "C" fn wlan_green_ap_ps_event_state_update(mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx, mut state: u32, mut event: u32) -> u32 {
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_ps_event_state_update\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(green_ap_ctx)).ps_state = state;
    (*(green_ap_ctx)).ps_event = event;
    return (0 as u32);
}

// source line 138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_state_mc(mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx, mut event: u32) -> u32 {
    let mut green_ap_tx_ops: *mut wlan_lmac_if_green_ap_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_green_ap_tx_ops);
    let mut pdev_id: u8 = 0 as u8;
    let mut channel: u16 = 0 as u16;
    let mut channel_flags: u32 = 0 as u32;
    '__lbl_done: {
        channel = (((1 as i32)) as u16);
        channel_flags = (((1 as i32)) as u32);
        if (!(!(green_ap_ctx).is_null())) {
            qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_state_mc\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if (!(!((*(green_ap_ctx)).pdev).is_null())) {
            qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_state_mc\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        pdev_id = wlan_objmgr_pdev_get_pdev_id((*(green_ap_ctx)).pdev);
        green_ap_tx_ops = wlan_psoc_get_green_ap_tx_ops(green_ap_ctx);
        if (!(!(green_ap_tx_ops).is_null())) {
            qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap tx ops obtained are NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_state_mc\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if (!(((*(green_ap_tx_ops)).ps_on_off_send).is_some())) {
            qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx op for sending enable/disable green ap is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_state_mc\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        qdf_spin_lock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock), ((b"wlan_green_ap_state_mc\0".as_ptr()) as *const u8));
        if ((*(green_ap_tx_ops)).get_current_channel).is_some() {
            channel = (((*(green_ap_tx_ops)).get_current_channel).unwrap_unchecked())((*(green_ap_ctx)).pdev);
        }
        if ((*(green_ap_tx_ops)).get_current_channel_flags).is_some() {
            channel_flags = (((((*(green_ap_tx_ops)).get_current_channel_flags).unwrap_unchecked())((*(green_ap_ctx)).pdev)) as u32);
        }
        match ((event) as i128) {
            3 => '__kf_sw_1: {
                { let __lp = ((&raw mut (*(green_ap_ctx)).num_nodes)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                if ((*(green_ap_ctx)).num_nodes) != 0 {
                    { let __lp = ((&raw mut (*(green_ap_ctx)).num_nodes)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                { let __lp = ((&raw mut (*(green_ap_ctx)).num_nodes_multistream)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                if ((*(green_ap_ctx)).num_nodes_multistream) != 0 {
                    { let __lp = ((&raw mut (*(green_ap_ctx)).num_nodes_multistream)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
                break '__kf_sw_1;
            },
            1 | 2 | 7 | 8 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid event: %d\0".as_ptr()) as *const u8), ((b"wlan_green_ap_state_mc\0".as_ptr()) as *const u8), event);
                break '__kf_sw_1;
            },
        }
        __qdf_trace_noop((((93 as i32)) as u32), ((b"Green-AP event: %d, state: %d, num_nodes: %d\0".as_ptr()) as *const u8), event, (*(green_ap_ctx)).ps_state, (*(green_ap_ctx)).num_nodes);
        if (!(((*(green_ap_ctx)).ps_enable) != 0)) {
            __qdf_trace_noop((((93 as i32)) as u32), ((b"Green-AP is disabled\0".as_ptr()) as *const u8));
            if (((*(green_ap_ctx)).ps_state) == ((((4 as i32)) as u32))) {
                if ((((*(green_ap_tx_ops)).ps_on_off_send).unwrap_unchecked())((*(green_ap_ctx)).pdev, ((0 as i32)) != 0, pdev_id)) != 0 {
                    qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set green ap mode\0".as_ptr()) as *const u8), ((b"wlan_green_ap_state_mc\0".as_ptr()) as *const u8));
                }
                wlan_green_ap_ant_ps_reset(green_ap_ctx);
            }
            wlan_green_ap_ps_event_state_update(green_ap_ctx, (((1 as i32)) as u32), (((8 as i32)) as u32));
            break '__lbl_done;
        }
        match (((*(green_ap_ctx)).ps_state) as i128) {
            1 => '__kf_sw_2: {
                if ((((((*(green_ap_ctx)).num_nodes) != 0) && ((((((*(green_ap_ctx)).ps_mode) as i32)) == ((1 as i32)))))) || (((((*(green_ap_ctx)).num_nodes_multistream) != 0) && ((((((*(green_ap_ctx)).ps_mode) as i32)) == ((2 as i32))))))) {
                    qdf_trace_msg((((93 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Transition to OFF from IDLE\0".as_ptr()) as *const u8), ((b"wlan_green_ap_state_mc\0".as_ptr()) as *const u8));
                    wlan_green_ap_ps_event_state_update(green_ap_ctx, (((2 as i32)) as u32), (((8 as i32)) as u32));
                } else {
                    qdf_trace_msg((((93 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Transition to WAIT from IDLE\0".as_ptr()) as *const u8), ((b"wlan_green_ap_state_mc\0".as_ptr()) as *const u8));
                    wlan_green_ap_ps_event_state_update(green_ap_ctx, (((3 as i32)) as u32), (((8 as i32)) as u32));
                    qdf_timer_start((((&raw mut (*(green_ap_ctx)).ps_timer)) as *mut __qdf_timer_t), (((((*(green_ap_ctx)).ps_trans_time).wrapping_mul((((1000 as i32)) as u32)))) as i32));
                }
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                if (((((!(((*(green_ap_ctx)).num_nodes) != 0))) && ((((((*(green_ap_ctx)).ps_mode) as i32)) == ((1 as i32)))))) || ((((!(((*(green_ap_ctx)).num_nodes_multistream) != 0))) && ((((((*(green_ap_ctx)).ps_mode) as i32)) == ((2 as i32))))))) {
                    qdf_trace_msg((((93 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Transition to WAIT from OFF\0".as_ptr()) as *const u8), ((b"wlan_green_ap_state_mc\0".as_ptr()) as *const u8));
                    wlan_green_ap_ps_event_state_update(green_ap_ctx, (((3 as i32)) as u32), (((8 as i32)) as u32));
                    qdf_timer_start((((&raw mut (*(green_ap_ctx)).ps_timer)) as *mut __qdf_timer_t), (((((*(green_ap_ctx)).ps_trans_time).wrapping_mul((((1000 as i32)) as u32)))) as i32));
                }
                break '__kf_sw_2;
            },
            3 => '__kf_sw_2: {
                if (((((!(((*(green_ap_ctx)).num_nodes) != 0))) && ((((((*(green_ap_ctx)).ps_mode) as i32)) == ((1 as i32)))))) || ((((!(((*(green_ap_ctx)).num_nodes_multistream) != 0))) && ((((((*(green_ap_ctx)).ps_mode) as i32)) == ((2 as i32))))))) {
                    if ((event) == ((((6 as i32)) as u32))) {
                        break '__kf_sw_2;
                    }
                    if ((((((channel) as i32)) == ((0 as i32)))) || (((channel_flags) == ((0 as u32))))) {
                        qdf_timer_start((((&raw mut (*(green_ap_ctx)).ps_timer)) as *mut __qdf_timer_t), (((((*(green_ap_ctx)).ps_on_time) as i32)).wrapping_mul((1000 as i32))));
                    } else {
                        wlan_green_ap_ps_event_state_update(green_ap_ctx, (((4 as i32)) as u32), (((8 as i32)) as u32));
                        qdf_trace_msg((((93 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Transition to ON from WAIT\0".as_ptr()) as *const u8), ((b"wlan_green_ap_state_mc\0".as_ptr()) as *const u8));
                        (((*(green_ap_tx_ops)).ps_on_off_send).unwrap_unchecked())((*(green_ap_ctx)).pdev, ((1 as i32)) != 0, pdev_id);
                        wlan_green_ap_ant_ps_reset(green_ap_ctx);
                        if ((*(green_ap_ctx)).ps_on_time) != 0 {
                            qdf_timer_start((((&raw mut (*(green_ap_ctx)).ps_timer)) as *mut __qdf_timer_t), (((((*(green_ap_ctx)).ps_on_time) as i32)).wrapping_mul((1000 as i32))));
                        }
                    }
                } else {
                    qdf_trace_msg((((93 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Transition to OFF from WAIT\0".as_ptr()) as *const u8), ((b"wlan_green_ap_state_mc\0".as_ptr()) as *const u8));
                    qdf_timer_stop((((&raw mut (*(green_ap_ctx)).ps_timer)) as *mut __qdf_timer_t));
                    wlan_green_ap_ps_event_state_update(green_ap_ctx, (((2 as i32)) as u32), (((8 as i32)) as u32));
                }
                break '__kf_sw_2;
            },
            4 => '__kf_sw_2: {
                if ((((((*(green_ap_ctx)).num_nodes) != 0) && ((((((*(green_ap_ctx)).ps_mode) as i32)) == ((1 as i32)))))) || (((((*(green_ap_ctx)).num_nodes_multistream) != 0) && ((((((*(green_ap_ctx)).ps_mode) as i32)) == ((2 as i32))))))) {
                    qdf_timer_stop((((&raw mut (*(green_ap_ctx)).ps_timer)) as *mut __qdf_timer_t));
                    if ((((*(green_ap_tx_ops)).ps_on_off_send).unwrap_unchecked())((*(green_ap_ctx)).pdev, ((0 as i32)) != 0, pdev_id)) != 0 {
                        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set Green AP mode\0".as_ptr()) as *const u8), ((b"wlan_green_ap_state_mc\0".as_ptr()) as *const u8));
                        break '__lbl_done;
                    }
                    wlan_green_ap_ant_ps_reset(green_ap_ctx);
                    qdf_trace_msg((((93 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Transition to OFF from ON\n\0".as_ptr()) as *const u8), ((b"wlan_green_ap_state_mc\0".as_ptr()) as *const u8));
                    wlan_green_ap_ps_event_state_update(green_ap_ctx, (((2 as i32)) as u32), (((8 as i32)) as u32));
                } else {
                    if (((((*(green_ap_ctx)).ps_event) == ((((8 as i32)) as u32)))) && (((((*(green_ap_ctx)).ps_on_time) as i32)) != 0)) {
                        wlan_green_ap_ps_event_state_update(green_ap_ctx, (((3 as i32)) as u32), (((7 as i32)) as u32));
                        if ((((*(green_ap_tx_ops)).ps_on_off_send).unwrap_unchecked())((*(green_ap_ctx)).pdev, ((0 as i32)) != 0, pdev_id)) != 0 {
                            qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set Green AP mode\0".as_ptr()) as *const u8), ((b"wlan_green_ap_state_mc\0".as_ptr()) as *const u8));
                            break '__lbl_done;
                        }
                        wlan_green_ap_ant_ps_reset(green_ap_ctx);
                        qdf_trace_msg((((93 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Transition to WAIT from ON\n\0".as_ptr()) as *const u8), ((b"wlan_green_ap_state_mc\0".as_ptr()) as *const u8));
                        qdf_timer_start((((&raw mut (*(green_ap_ctx)).ps_timer)) as *mut __qdf_timer_t), (((((*(green_ap_ctx)).ps_trans_time).wrapping_mul((((1000 as i32)) as u32)))) as i32));
                    }
                }
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid state %d\0".as_ptr()) as *const u8), ((b"wlan_green_ap_state_mc\0".as_ptr()) as *const u8), (*(green_ap_ctx)).ps_state);
                wlan_green_ap_ps_event_state_update(green_ap_ctx, (((2 as i32)) as u32), (((8 as i32)) as u32));
                break '__kf_sw_2;
            },
        }
    } // label: done
    qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
    return (0 as u32);
    0 as u32
}

// source line 367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_timer_fn(mut pdev: *mut core::ffi::c_void) {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    let mut pdev_ctx: *mut wlan_objmgr_pdev = ((pdev) as *mut wlan_objmgr_pdev);
    if (!(!(pdev_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_timer_fn\0".as_ptr()) as *const u8));
        return;
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev_ctx, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_timer_fn\0".as_ptr()) as *const u8));
        return;
    }
    wlan_green_ap_state_mc(green_ap_ctx, (*(green_ap_ctx)).ps_event);
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_check_mode(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((object) as *mut wlan_objmgr_vdev);
    let mut flag: *mut u8 = ((arg) as *mut u8);
    let mut mode: u32 = (((18 as i32)) as u32);
    wlan_vdev_obj_lock(vdev);
    mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((((mode) != ((((1 as i32)) as u32)))) && (((mode) != ((0 as u32)))))) && (((mode) != ((((6 as i32)) as u32))))) {
        (*(flag)) = (((1 as i32)) as u8);
    }
    wlan_vdev_obj_unlock(vdev);
}

// source line 406
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_get_cookie_id(mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx, mut state: u32) -> u32 {
    let mut id: u32 = 0 as u32;
    let mut cmd_cnt: *mut atomic_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut atomic_t);
    qdf_spin_lock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock), ((b"wlan_green_ap_get_cookie_id\0".as_ptr()) as *const u8));
    if (!((state) != 0)) {
        cmd_cnt = (((&raw mut (*(green_ap_ctx)).ps_dis_cmd_cnt)) as *mut atomic_t);
    } else {
        cmd_cnt = (((&raw mut (*(green_ap_ctx)).ps_en_cmd_cnt)) as *mut atomic_t);
    }
    id = ((qdf_atomic_read(cmd_cnt)) as u32);
    if ((id) >= ((((128 as i32)) as u32))) {
        __qdf_trace_noop((((93 as i32)) as u32), ((b"Cookie id Max limit reached\0".as_ptr()) as *const u8));
        if (!((state) != 0)) {
            qdf_atomic_set(cmd_cnt, (0 as i32));
        } else {
            qdf_atomic_set(cmd_cnt, (1 as i32));
        }
        id = ((qdf_atomic_read(cmd_cnt)) as u32);
    }
    qdf_atomic_add((2 as i32), cmd_cnt);
    qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
    __qdf_trace_noop((((93 as i32)) as u32), ((b"Cookie id : %x\0".as_ptr()) as *const u8), id);
    return id;
}

// source line 441
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_green_ap_send_ll_ps_event_params(mut pdev: *mut wlan_objmgr_pdev, mut event_param: *mut wlan_green_ap_ll_ps_event_param) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"wlan_green_ap_send_ll_ps_event_params\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = ((((*(green_ap_ctx)).hdd_cback).send_event).unwrap_unchecked())((*(green_ap_ctx)).vdev, event_param);
    return status;
}

