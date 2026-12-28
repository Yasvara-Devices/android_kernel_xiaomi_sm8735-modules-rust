// ===========================================================================
// LAYER 1: Module Core Logic — target_if_vdev_mgr_tx_ops
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/vdev_mgr/src/target_if_vdev_mgr_tx_ops.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c4_t1_string_from_rsp_bit"]
    fn string_from_rsp_bit(bit: u32) -> *mut u8;
}

// source line 44
unsafe extern "C" fn target_if_vdev_mgr_register_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return target_if_vdev_mgr_wmi_event_register(psoc);
}

// source line 50
unsafe extern "C" fn target_if_vdev_mgr_unregister_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return target_if_vdev_mgr_wmi_event_unregister(psoc);
}

// source line 66
unsafe extern "C" fn _target_if_vdev_mgr_rsp_timer_stop(mut psoc: *mut wlan_objmgr_psoc, mut vdev_rsp: *mut vdev_response_timer, mut clear_bit: u32) -> u32 {
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = target_if_vdev_mgr_get_tx_ops(psoc);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).psoc_vdev_rsp_timer_deinit).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mlme txrx_ops VDEV_%d PSOC_%d\0".as_ptr()) as *const u8), ((b"_target_if_vdev_mgr_rsp_timer_stop\0".as_ptr()) as *const u8), (((*(vdev_rsp)).vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((16 as i32)) as u32);
    }
    if (qdf_atomic_test_and_clear_bit(((clear_bit) as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0 {
        if (((*(vdev_rsp)).timer_status) == ((((15 as i32)) as u32))) {
            if ((clear_bit) == ((((3 as i32)) as u32))) {
                (((*(txops)).psoc_vdev_rsp_timer_deinit).unwrap_unchecked())(psoc, (*(vdev_rsp)).vdev_id);
            }
        } else {
            if ((clear_bit) == ((((3 as i32)) as u32))) {
                (((*(txops)).psoc_vdev_rsp_timer_deinit).unwrap_unchecked())(psoc, (*(vdev_rsp)).vdev_id);
            } else {
                qdf_timer_stop((((&raw mut (*(vdev_rsp)).rsp_timer)) as *mut __qdf_timer_t));
            }
        }
        (*(vdev_rsp)).timer_status = (0 as u32);
        wlan_objmgr_psoc_release_ref(psoc, (((72 as i32)) as u32));
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 125
unsafe extern "C" fn _target_if_vdev_mgr_rsp_timer_start(mut psoc: *mut wlan_objmgr_psoc, mut vdev_rsp: *mut vdev_response_timer, mut set_bit: u32) -> u32 {
    let mut rsp_pos: u8 = 0 as u8;
    let mut vdev_id: u8 = 0 as u8;
    {
        rsp_pos = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rsp_pos; let __nv = (__old).wrapping_add(1); rsp_pos = __nv; __old }; }
            if !(((((rsp_pos) as i32)) <= ((7 as i32)))) { break '__kf_loop_1; }
            if ((((rsp_pos) as u32)) != (set_bit)) {
                if (qdf_atomic_test_bit(((rsp_pos) as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0 {
                    vdev_id = (*(vdev_rsp)).vdev_id;
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC_%d VDEV_%d: %s requested, waiting for %s response\0".as_ptr()) as *const u8), ((b"_target_if_vdev_mgr_rsp_timer_start\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32), ((vdev_id) as i32), string_from_rsp_bit(set_bit), string_from_rsp_bit(((rsp_pos) as u32)));
                    target_if_vdev_mgr_assert_mgmt(psoc, vdev_id);
                    target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, ((rsp_pos) as u32));
                }
            }
        }
    }
    if (qdf_atomic_test_and_set_bit(((set_bit) as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64))) != 0 {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC_%d VDEV_%d: %s requested, waiting for %s response\0".as_ptr()) as *const u8), ((b"_target_if_vdev_mgr_rsp_timer_start\0".as_ptr()) as *const u8), ((wlan_psoc_get_id(psoc)) as i32), (((*(vdev_rsp)).vdev_id) as i32), string_from_rsp_bit(set_bit), string_from_rsp_bit(set_bit));
        target_if_vdev_mgr_assert_mgmt(psoc, (*(vdev_rsp)).vdev_id);
        target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, set_bit);
        qdf_atomic_set_bit(((set_bit) as i32), (((((&raw mut (*(vdev_rsp)).rsp_status)) as *mut u64)) as *mut u64));
    }
    wlan_objmgr_psoc_get_ref(psoc, (((72 as i32)) as u32));
    qdf_timer_start((((&raw mut (*(vdev_rsp)).rsp_timer)) as *mut __qdf_timer_t), (((*(vdev_rsp)).expire_time) as i32));
    return (0 as u32);
}

// source line 172
unsafe extern "C" fn target_if_vdev_mgr_rsp_tmr_mutex_acquire(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    return qdf_mutex_acquire((((&raw mut (*(mlme_psoc_obj)).vdev_rsp_timer_mutex)) as *mut qdf_lock_s));
}

// source line 185
unsafe extern "C" fn target_if_vdev_mgr_rsp_tmr_mutex_release(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    return qdf_mutex_release((((&raw mut (*(mlme_psoc_obj)).vdev_rsp_timer_mutex)) as *mut qdf_lock_s));
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_vdev_mgr_rsp_timer_stop(mut psoc: *mut wlan_objmgr_psoc, mut vdev_rsp: *mut vdev_response_timer, mut clear_bit: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    target_if_vdev_mgr_rsp_tmr_mutex_acquire(psoc);
    status = _target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, clear_bit);
    target_if_vdev_mgr_rsp_tmr_mutex_release(psoc);
    return status;
}

// source line 212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_vdev_mgr_rsp_timer_start(mut psoc: *mut wlan_objmgr_psoc, mut vdev_rsp: *mut vdev_response_timer, mut set_bit: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    target_if_vdev_mgr_rsp_tmr_mutex_acquire(psoc);
    status = _target_if_vdev_mgr_rsp_timer_start(psoc, vdev_rsp, set_bit);
    target_if_vdev_mgr_rsp_tmr_mutex_release(psoc);
    return status;
}

// source line 226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_vdev_mgr_wmi_handle_get(mut vdev: *mut wlan_objmgr_vdev) -> *mut wmi_unified {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_wmi_handle_get\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    }
    wmi_handle = get_wmi_unified_hdl_from_pdev(pdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_wmi_handle_get\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    }
    return wmi_handle;
}

// source line 247
#[inline(always)]
unsafe extern "C" fn target_if_vdev_mlme_build_txbf_caps(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut txbf_cap: u32 = 0 as u32;
    let mut subfer: u32 = 0 as u32;
    let mut mubfer: u32 = 0 as u32;
    let mut subfee: u32 = 0 as u32;
    let mut mubfee: u32 = 0 as u32;
    let mut implicit_bf: u32 = 0 as u32;
    let mut sounding_dimension: u32 = 0 as u32;
    let mut bfee_sts_cap: u32 = 0 as u32;
    txbf_cap = (0 as u32);
    wlan_util_vdev_get_param(vdev, (((11 as i32)) as u32), (((&raw mut (subfee))) as *mut u32));
    wlan_util_vdev_get_param(vdev, (((12 as i32)) as u32), (((&raw mut (mubfee))) as *mut u32));
    wlan_util_vdev_get_param(vdev, (((9 as i32)) as u32), (((&raw mut (subfer))) as *mut u32));
    wlan_util_vdev_get_param(vdev, (((10 as i32)) as u32), (((&raw mut (mubfer))) as *mut u32));
    wlan_util_vdev_get_param(vdev, (((15 as i32)) as u32), (((&raw mut (bfee_sts_cap))) as *mut u32));
    wlan_util_vdev_get_param(vdev, (((13 as i32)) as u32), (((&raw mut (implicit_bf))) as *mut u32));
    wlan_util_vdev_get_param(vdev, (((14 as i32)) as u32), (((&raw mut (sounding_dimension))) as *mut u32));
    {
        { let __old = txbf_cap; let __nv = (__old & ((((!((1 as i32)))) as u32))); txbf_cap = __nv; __nv };
        { let __old = txbf_cap; let __nv = (__old | (((subfee) & ((((1 as i32)) as u32))))); txbf_cap = __nv; __nv };
    }
    {
        { let __old = txbf_cap; let __nv = (__old & ((((!((2 as i32)))) as u32))); txbf_cap = __nv; __nv };
        { let __old = txbf_cap; let __nv = (__old | (((((mubfee) << (((1 as i32)) as u32))) & ((((2 as i32)) as u32))))); txbf_cap = __nv; __nv };
    }
    {
        { let __old = txbf_cap; let __nv = (__old & ((((!((4 as i32)))) as u32))); txbf_cap = __nv; __nv };
        { let __old = txbf_cap; let __nv = (__old | (((((subfer) << (((2 as i32)) as u32))) & ((((4 as i32)) as u32))))); txbf_cap = __nv; __nv };
    }
    {
        { let __old = txbf_cap; let __nv = (__old & ((((!((8 as i32)))) as u32))); txbf_cap = __nv; __nv };
        { let __old = txbf_cap; let __nv = (__old | (((((mubfer) << (((3 as i32)) as u32))) & ((((8 as i32)) as u32))))); txbf_cap = __nv; __nv };
    }
    {
        { let __old = txbf_cap; let __nv = (__old & ((((!((112 as i32)))) as u32))); txbf_cap = __nv; __nv };
        { let __old = txbf_cap; let __nv = (__old | (((((bfee_sts_cap) << (((4 as i32)) as u32))) & ((((112 as i32)) as u32))))); txbf_cap = __nv; __nv };
    }
    {
        { let __old = txbf_cap; let __nv = (__old & ((((!((128 as i32)))) as u32))); txbf_cap = __nv; __nv };
        { let __old = txbf_cap; let __nv = (__old | (((((implicit_bf) << (((7 as i32)) as u32))) & ((((128 as i32)) as u32))))); txbf_cap = __nv; __nv };
    }
    {
        { let __old = txbf_cap; let __nv = (__old & ((((!((1792 as i32)))) as u32))); txbf_cap = __nv; __nv };
        { let __old = txbf_cap; let __nv = (__old | (((((sounding_dimension) << (((8 as i32)) as u32))) & ((((1792 as i32)) as u32))))); txbf_cap = __nv; __nv };
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"VHT su bfee:%d mu bfee:%d su bfer:%d mu bfer:%d impl bf:%d sounding dim:%d\0".as_ptr()) as *const u8), ((txbf_cap) & ((((1 as i32)) as u32))), ((((txbf_cap) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32)), ((((txbf_cap) & ((((4 as i32)) as u32)))) >> (((2 as i32)) as u32)), ((((txbf_cap) & ((((8 as i32)) as u32)))) >> (((3 as i32)) as u32)), ((((txbf_cap) & ((((128 as i32)) as u32)))) >> (((7 as i32)) as u32)), ((((txbf_cap) & ((((1792 as i32)) as u32)))) >> (((8 as i32)) as u32)));
    return txbf_cap;
}

// source line 294
#[inline(always)]
unsafe extern "C" fn target_if_vdev_mlme_id_2_wmi(mut cfg_id: u32) -> u32 {
    let mut wmi_id: i32 = 0 as i32;
    match ((cfg_id) as i128) {
        0 => '__kf_sw_1: {
            wmi_id = (13 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            wmi_id = (7 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            wmi_id = (26 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            wmi_id = (3 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            wmi_id = (29 as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            wmi_id = (34 as i32);
            break '__kf_sw_1;
        },
        9 | 10 | 11 | 12 | 13 | 14 | 16 => '__kf_sw_1: {
            wmi_id = (45 as i32);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            wmi_id = (32771 as i32);
            break '__kf_sw_1;
        },
        76 => '__kf_sw_1: {
            wmi_id = (32780 as i32);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            wmi_id = (1 as i32);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            wmi_id = (2 as i32);
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            wmi_id = (47 as i32);
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            wmi_id = (0 as i32);
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            wmi_id = (0 as i32);
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            wmi_id = (0 as i32);
            break '__kf_sw_1;
        },
        35 => '__kf_sw_1: {
            wmi_id = (40 as i32);
            break '__kf_sw_1;
        },
        36 => '__kf_sw_1: {
            wmi_id = (41 as i32);
            break '__kf_sw_1;
        },
        37 => '__kf_sw_1: {
            wmi_id = (42 as i32);
            break '__kf_sw_1;
        },
        60 => '__kf_sw_1: {
            wmi_id = (4 as i32);
            break '__kf_sw_1;
        },
        68 => '__kf_sw_1: {
            wmi_id = (94 as i32);
            break '__kf_sw_1;
        },
        42 => '__kf_sw_1: {
            wmi_id = (25 as i32);
            break '__kf_sw_1;
        },
        49 => '__kf_sw_1: {
            wmi_id = (4 as i32);
            break '__kf_sw_1;
        },
        70 => '__kf_sw_1: {
            wmi_id = (118 as i32);
            break '__kf_sw_1;
        },
        71 => '__kf_sw_1: {
            wmi_id = (119 as i32);
            break '__kf_sw_1;
        },
        61 => '__kf_sw_1: {
            wmi_id = (48 as i32);
            break '__kf_sw_1;
        },
        62 => '__kf_sw_1: {
            wmi_id = (91 as i32);
            break '__kf_sw_1;
        },
        74 => '__kf_sw_1: {
            wmi_id = (125 as i32);
            break '__kf_sw_1;
        },
        75 => '__kf_sw_1: {
            wmi_id = (154 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            wmi_id = ((cfg_id) as i32);
            break '__kf_sw_1;
        },
    }
    return ((wmi_id) as u32);
}

// source line 403
unsafe extern "C" fn target_if_vdev_set_tx_rx_decap_type(mut vdev: *mut wlan_objmgr_vdev, mut param_id: u32, mut value: u32) -> u32 {
    let mut soc_txrx_handle: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut val: cdp_config_param_t = { let mut __init: cdp_config_param_t = core::mem::zeroed();
__init.cdp_peer_param_nawds = ((0 as i32)) != 0;
__init };
    psoc = wlan_vdev_get_psoc(vdev);
    soc_txrx_handle = ((wlan_psoc_get_dp_handle(psoc)) as *mut cdp_soc_t);
    if (!(!(soc_txrx_handle).is_null())) {
        return (((4 as i32)) as u32);
    }
    if ((param_id) == ((((61 as i32)) as u32))) {
        (val).cdp_vdev_param_tx_encap = value;
        return cdp_txrx_set_vdev_param(soc_txrx_handle, vdev_id, (((12 as i32)) as u32), val);
    } else {
        if ((param_id) == ((((62 as i32)) as u32))) {
            (val).cdp_vdev_param_rx_decap = value;
            return cdp_txrx_set_vdev_param(soc_txrx_handle, vdev_id, (((13 as i32)) as u32), val);
        }
    }
    return (0 as u32);
}

// source line 433
unsafe extern "C" fn target_if_vdev_mgr_set_param_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut vdev_set_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut param_id: i32 = 0 as i32;
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_set_param_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_set_param_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    param_id = ((target_if_vdev_mlme_id_2_wmi((*(param)).param_id)) as i32);
    (*(param)).param_id = ((param_id) as u32);
    if (((*(param)).param_id) == ((((45 as i32)) as u32))) {
        (*(param)).param_value = target_if_vdev_mlme_build_txbf_caps(vdev);
    }
    status = wmi_unified_vdev_set_param_send(wmi_handle, param);
    return status;
}

// source line 462
unsafe extern "C" fn target_if_sap_is_suspend_support_enabled(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev NULL\0".as_ptr()) as *const u8), ((b"target_if_sap_is_suspend_support_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_sap_is_suspend_support_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((321 as i32)) as u32));
}

// source line 482
unsafe extern "C" fn target_if_sap_suspend_param_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut vdev_suspend_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev/param NULL\0".as_ptr()) as *const u8), ((b"target_if_sap_suspend_param_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_sap_suspend_param_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if wlan_vdev_is_mlo_ap_with_multi_vdev(vdev) {
        (*(param)).vdev_id = (((255 as i32)) as u32);
    }
    status = wmi_unified_sap_suspend_cmd_send(wmi_handle, param);
    return status;
}

// source line 506
unsafe extern "C" fn target_if_vdev_mgr_create_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut vdev_create_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut timer_status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut vap_addr: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut txops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = 0 as u8;
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_create_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc for VDEV_%d\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_create_send\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    txops = wlan_mlme_get_lmac_tx_ops(psoc);
    if (((!(!(txops).is_null()))) || ((!(((*(txops)).psoc_vdev_rsp_timer_init).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mlme txrx_ops for VDEV_%d PSOC_%d\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_create_send\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_create_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (vap_addr))) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    status = wmi_unified_vdev_create_send(wmi_handle, (((&raw mut (vap_addr))) as *mut u8), param);
    vdev_id = wlan_vdev_get_id(vdev);
    timer_status = (((*(txops)).psoc_vdev_rsp_timer_init).unwrap_unchecked())(psoc, vdev_id);
    if (((((0 as u32)) != (timer_status))) && ((((0 as u32)) == (status)))) {
        status = timer_status;
    }
    return status;
}

// source line 555
unsafe extern "C" fn target_if_vdev_mgr_start_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut vdev_start_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut vdev_id: u8 = 0 as u8;
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_start_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_start_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    psoc = wlan_vdev_get_psoc(vdev);
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_vdev_response_timer_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VEV_%d: PSOC_%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_start_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, vdev_id);
    if (!(!(vdev_rsp).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: PSOC_%d No vdev rsp timer\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_start_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    (*(vdev_rsp)).expire_time = (((10000 as i32)) as u32);
    target_if_wake_lock_timeout_acquire(psoc, (0 as u32));
    target_if_acquire_vdev_cmd_rt_lock(vdev_rsp);
    if (*(param)).is_restart {
        target_if_vdev_mgr_rsp_timer_start(psoc, vdev_rsp, (((1 as i32)) as u32));
    } else {
        target_if_vdev_mgr_rsp_timer_start(psoc, vdev_rsp, (0 as u32));
    }
    status = wmi_unified_vdev_start_send(wmi_handle, param);
    if (((0 as u32)) != (status)) {
        (*(vdev_rsp)).timer_status = (((9 as i32)) as u32);
        (*(vdev_rsp)).expire_time = (0 as u32);
        target_if_wake_lock_timeout_release(psoc, (0 as u32));
        target_if_release_vdev_cmd_rt_lock(psoc, vdev_id);
        if (*(param)).is_restart {
            target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, (((1 as i32)) as u32));
        } else {
            target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, (0 as u32));
        }
    } else {
        target_if_vdev_start_link_handler(vdev, (*(param)).is_restart);
    }
    return status;
}

// source line 623
unsafe extern "C" fn target_if_vdev_mgr_delete_response_send(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut rsp: vdev_delete_response = { let mut __init: vdev_delete_response = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    (rsp).vdev_id = vdev_id;
    status = (((*(rx_ops)).vdev_mgr_delete_response).unwrap_unchecked())(psoc, (((&raw mut (rsp))) as *mut vdev_delete_response));
    target_if_wake_lock_timeout_release(psoc, (((2 as i32)) as u32));
    return status;
}

// source line 640
unsafe extern "C" fn target_if_vdev_mgr_del_rsp_post_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    return (0 as u32);
}

// source line 647
unsafe extern "C" fn target_if_vdev_mgr_del_rsp_post_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut vdev_id: u8 = 0 as u8;
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Msg or Msg bodyptr is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_del_rsp_post_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = (((*(msg)).bodyptr) as *mut wlan_objmgr_psoc);
    vdev_id = (((*(msg)).bodyval) as u8);
    if ((((vdev_id) as i32)) >= ((6 as i32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid VDEV_ID %d\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_del_rsp_post_cb\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_del_rsp_post_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    target_if_vdev_mgr_delete_response_send(psoc, vdev_id, rx_ops);
    return (0 as u32);
}

// source line 678
unsafe extern "C" fn target_if_vdev_mgr_delete_rsp_post_ctx(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    (msg).callback = Some(target_if_vdev_mgr_del_rsp_post_cb);
    (msg).bodyptr = ((psoc) as *mut core::ffi::c_void);
    (msg).bodyval = ((vdev_id) as u32);
    (msg).flush_callback = Some(target_if_vdev_mgr_del_rsp_post_flush_cb);
    if ((scheduler_post_message_debug((((73 as i32)) as u32), (((73 as i32)) as u32), (((73 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (692 as i32), ((b"target_if_vdev_mgr_delete_rsp_post_ctx\0".as_ptr()) as *const u8))) == ((0 as u32))) {
        return;
    }
    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enqueue vdev delete response\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_delete_rsp_post_ctx\0".as_ptr()) as *const u8));
}

// source line 700
unsafe extern "C" fn target_if_vdev_mgr_delete_rsp_handler(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops) {
    target_if_vdev_mgr_delete_rsp_post_ctx(psoc, vdev_id);
}

// source line 718
unsafe extern "C" fn target_if_vdev_mgr_delete_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut vdev_delete_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut vdev_id: u8 = 0 as u8;
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_delete_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_delete_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    psoc = wlan_vdev_get_psoc(vdev);
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_vdev_response_timer_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d PSOC_%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_delete_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, vdev_id);
    if (!(!(vdev_rsp).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: PSOC_%d No vdev rsp timer\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_delete_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    (*(vdev_rsp)).expire_time = (((8000 as i32)) as u32);
    target_if_vdev_mgr_rsp_timer_start(psoc, vdev_rsp, (((3 as i32)) as u32));
    target_if_wake_lock_timeout_acquire(psoc, (((2 as i32)) as u32));
    target_if_acquire_vdev_cmd_rt_lock(vdev_rsp);
    status = wmi_unified_vdev_delete_send(wmi_handle, (*(param)).vdev_id);
    if (((0 as u32)) == (status)) {
        if (((!(wmi_service_enabled(wmi_handle, (((110 as i32)) as u32))))) || ((((wlan_psoc_nif_feat_cap_get(psoc, (((16777216 as i32)) as u32))) as i32)) != 0)) {
            target_if_release_vdev_cmd_rt_lock(psoc, vdev_id);
            target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, (((3 as i32)) as u32));
            target_if_vdev_mgr_delete_rsp_handler(psoc, vdev_id, rx_ops);
        }
    } else {
        (*(vdev_rsp)).expire_time = (0 as u32);
        (*(vdev_rsp)).timer_status = (((9 as i32)) as u32);
        target_if_release_vdev_cmd_rt_lock(psoc, vdev_id);
        target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, (((3 as i32)) as u32));
        target_if_wake_lock_timeout_release(psoc, (((2 as i32)) as u32));
    }
    return status;
}

// source line 788
unsafe extern "C" fn target_if_vdev_mgr_stop_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut vdev_stop_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = 0 as u8;
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_stop_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_stop_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    psoc = wlan_vdev_get_psoc(vdev);
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_vdev_response_timer_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d PSOC_%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_stop_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, vdev_id);
    if (!(!(vdev_rsp).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: PSOC_%d No vdev rsp timer\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_stop_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    (*(vdev_rsp)).expire_time = (((8000 as i32)) as u32);
    target_if_vdev_mgr_rsp_timer_start(psoc, vdev_rsp, (((2 as i32)) as u32));
    target_if_release_vdev_cmd_rt_lock(psoc, vdev_id);
    target_if_wake_lock_timeout_release(psoc, (0 as u32));
    target_if_acquire_vdev_cmd_rt_lock(vdev_rsp);
    target_if_wake_lock_timeout_acquire(psoc, (((1 as i32)) as u32));
    status = wmi_unified_vdev_stop_send(wmi_handle, param);
    if (((0 as u32)) != (status)) {
        (*(vdev_rsp)).expire_time = (0 as u32);
        (*(vdev_rsp)).timer_status = (((9 as i32)) as u32);
        target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, (((2 as i32)) as u32));
        target_if_wake_lock_timeout_release(psoc, (((1 as i32)) as u32));
        target_if_release_vdev_cmd_rt_lock(psoc, vdev_id);
    } else {
        target_if_vdev_stop_link_handler(vdev);
    }
    return status;
}

// source line 855
unsafe extern "C" fn target_if_vdev_mgr_down_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut vdev_down_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_down_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_down_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get PSOC Object\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_down_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_vdev_down_send(wmi_handle, (*(param)).vdev_id);
    target_if_wake_lock_timeout_release(psoc, (((1 as i32)) as u32));
    target_if_release_vdev_cmd_rt_lock(psoc, (*(param)).vdev_id);
    return status;
}

// source line 887
unsafe extern "C" fn target_if_vdev_mgr_up_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut vdev_up_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut bssid: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_up_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_up_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get PSOC Object\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_up_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ucfg_wlan_vdev_mgr_get_param_bssid(vdev, (((&raw mut (bssid))) as *mut u8));
    status = wmi_unified_vdev_up_send(wmi_handle, (((&raw mut (bssid))) as *mut u8), param);
    target_if_wake_lock_timeout_release(psoc, (0 as u32));
    target_if_release_vdev_cmd_rt_lock(psoc, (*(param)).vdev_id);
    return status;
}

// source line 921
unsafe extern "C" fn target_if_vdev_mgr_beacon_tmpl_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut beacon_tmpl_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_beacon_tmpl_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_beacon_tmpl_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_beacon_tmpl_send_cmd(wmi_handle, param);
    return status;
}

// source line 943
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_vdev_mgr_send_fd_tmpl(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut fils_discovery_tmpl_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_send_fd_tmpl\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_send_fd_tmpl\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_fd_tmpl_send_cmd(wmi_handle, param);
    return status;
}

// source line 965
unsafe extern "C" fn target_if_vdev_mgr_set_nac_rssi_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut vdev_scan_nac_rssi_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_set_nac_rssi_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_set_nac_rssi_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_vdev_set_nac_rssi_send(wmi_handle, param);
    return status;
}

// source line 988
unsafe extern "C" fn target_if_vdev_mgr_set_neighbour_rx_cmd_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut set_neighbour_rx_params, mut mac: *mut u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_set_neighbour_rx_cmd_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_set_neighbour_rx_cmd_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_vdev_set_neighbour_rx_cmd_send(wmi_handle, mac, param);
    return status;
}

// source line 1013
unsafe extern "C" fn target_if_vdev_mgr_sifs_trigger_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut sifs_trigger_param) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_sifs_trigger_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_sifs_trigger_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_sifs_trigger_send(wmi_handle, param);
    return status;
}

// source line 1036
unsafe extern "C" fn target_if_vdev_mgr_set_custom_aggr_size_cmd_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut set_custom_aggr_size_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_set_custom_aggr_size_cmd_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_set_custom_aggr_size_cmd_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_vdev_set_custom_aggr_size_cmd_send(wmi_handle, param);
    return status;
}

// source line 1060
unsafe extern "C" fn target_if_vdev_mgr_config_ratemask_cmd_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut config_ratemask_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_config_ratemask_cmd_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_config_ratemask_cmd_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_vdev_config_ratemask_cmd_send(wmi_handle, param);
    return status;
}

// source line 1083
unsafe extern "C" fn target_if_vdev_mgr_peer_flush_tids_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut peer_flush_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_peer_flush_tids_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_peer_flush_tids_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_peer_flush_tids_send(wmi_handle, (((&raw mut (*(param)).peer_mac)) as *mut u8), param);
    return status;
}

// source line 1107
unsafe extern "C" fn target_if_vdev_mgr_multi_vdev_restart_get_ref(mut pdev: *mut wlan_objmgr_pdev, mut param: *mut multiple_vdev_restart_params, mut vdev_list: *mut *mut wlan_objmgr_vdev, mut vdev_timer_started: *mut bool) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tvdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut vdev_idx: i32 = ((1 as i32)).wrapping_neg();
    let mut last_vdev_idx: i32 = ((1 as i32)).wrapping_neg();
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    psoc = wlan_pdev_get_psoc(pdev);
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_vdev_response_timer_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multi_vdev_restart_get_ref\0".as_ptr()) as *const u8), vdev_idx);
        return last_vdev_idx;
    }
    {
        vdev_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_idx; let __nv = (__old).wrapping_add(1); vdev_idx = __nv; __old }; }
            if !(((((vdev_idx) as u32)) < ((*(param)).num_vdevs))) { break '__kf_loop_1; }
            (*(vdev_list).wrapping_offset((vdev_idx) as isize)) = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, (((*((*(param)).vdev_ids).wrapping_offset((vdev_idx) as isize))) as u8), (((49 as i32)) as u32));
            tvdev = (*(vdev_list).wrapping_offset((vdev_idx) as isize));
            if (!(!(tvdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multi_vdev_restart_get_ref\0".as_ptr()) as *const u8), vdev_idx);
                return last_vdev_idx;
            }
            vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, wlan_vdev_get_id(tvdev));
            if (!(!(vdev_rsp).is_null())) {
                wlan_objmgr_vdev_release_ref(tvdev, (((49 as i32)) as u32));
                (*(vdev_list).wrapping_offset((vdev_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d PSOC_%d No vdev rsp timer\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multi_vdev_restart_get_ref\0".as_ptr()) as *const u8), vdev_idx, ((wlan_psoc_get_id(psoc)) as i32));
                return last_vdev_idx;
            }
            last_vdev_idx = vdev_idx;
            target_if_vdev_mgr_rsp_timer_start(psoc, vdev_rsp, (((1 as i32)) as u32));
            (*(vdev_timer_started).wrapping_offset((vdev_idx) as isize)) = ((1 as i32)) != 0;
        }
    }
    return last_vdev_idx;
}

// source line 1160
unsafe extern "C" fn target_if_vdev_mgr_multi_vdev_restart_rel_ref(mut pdev: *mut wlan_objmgr_pdev, mut vdev_list: *mut *mut wlan_objmgr_vdev, mut vdev_timer_started: *mut bool, mut last_vdev_idx: i32, mut status: u32) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tvdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut vdev_idx: i32 = 0 as i32;
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    psoc = wlan_pdev_get_psoc(pdev);
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_vdev_response_timer_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multi_vdev_restart_rel_ref\0".as_ptr()) as *const u8), last_vdev_idx);
        return;
    }
    {
        vdev_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_idx; let __nv = (__old).wrapping_add(1); vdev_idx = __nv; __old }; }
            if !(((vdev_idx) <= (last_vdev_idx))) { break '__kf_loop_1; }
            tvdev = (*(vdev_list).wrapping_offset((vdev_idx) as isize));
            vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, ((vdev_idx) as u8));
            if (!(!(vdev_rsp).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: PSOC_%d No vdev rsp timer\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multi_vdev_restart_rel_ref\0".as_ptr()) as *const u8), vdev_idx, ((wlan_psoc_get_id(psoc)) as i32));
                return;
            }
            if (((0 as u32)) != (status)) {
                if (*(vdev_timer_started).wrapping_offset((vdev_idx) as isize)) {
                    target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, (((1 as i32)) as u32));
                    (*(vdev_timer_started).wrapping_offset((vdev_idx) as isize)) = ((0 as i32)) != 0;
                }
            }
            wlan_objmgr_vdev_release_ref(tvdev, (((49 as i32)) as u32));
        }
    }
}

// source line 1203
unsafe extern "C" fn target_if_vdev_mgr_multiple_vdev_restart_req_cmd(mut pdev: *mut wlan_objmgr_pdev, mut param: *mut multiple_vdev_restart_params) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_list: [*mut wlan_objmgr_vdev; 6] = { let mut __init: [*mut wlan_objmgr_vdev; 6] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    let mut vdev_timer_started: [bool; 6] = { let mut __init: [bool; 6] = core::mem::zeroed();
__init[0] = ((0 as i32)) != 0;
__init };
    let mut last_vdev_idx: i32 = ((1 as i32)).wrapping_neg();
    if (((!(!(pdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multiple_vdev_restart_req_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multiple_vdev_restart_req_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_pdev(pdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV WMI Handle is NULL!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multiple_vdev_restart_req_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(param)).num_vdevs) > ((((6 as i32)) as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: param->num_vdevs: %u exceed the limit\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multiple_vdev_restart_req_cmd\0".as_ptr()) as *const u8), (*(param)).num_vdevs);
        return (((4 as i32)) as u32);
    }
    last_vdev_idx = target_if_vdev_mgr_multi_vdev_restart_get_ref(pdev, param, (((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev), (((&raw mut (vdev_timer_started))) as *mut bool));
    if ((((last_vdev_idx) < ((0 as i32)))) || (((((last_vdev_idx) as u32)) != ((((*(param)).num_vdevs).wrapping_sub((((1 as i32)) as u32))))))) {
        target_if_vdev_mgr_multi_vdev_restart_rel_ref(pdev, (((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev), (((&raw mut (vdev_timer_started))) as *mut bool), last_vdev_idx, (((16 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_send_multiple_vdev_restart_req_cmd(wmi_handle, param);
    target_if_vdev_mgr_multi_vdev_restart_rel_ref(pdev, (((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev), (((&raw mut (vdev_timer_started))) as *mut bool), last_vdev_idx, status);
    return status;
}

// source line 1261
unsafe extern "C" fn target_if_vdev_mgr_multiple_vdev_set_param_cmd(mut pdev: *mut wlan_objmgr_pdev, mut param: *mut multiple_vdev_set_param) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut param_id: i32 = 0 as i32;
    if (((!(!(pdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multiple_vdev_set_param_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multiple_vdev_set_param_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_pdev(pdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV WMI Handle is NULL!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multiple_vdev_set_param_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(param)).num_vdevs) > ((((6 as i32)) as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: param->num_vdevs: %u exceed the limit\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_multiple_vdev_set_param_cmd\0".as_ptr()) as *const u8), (*(param)).num_vdevs);
        return (((4 as i32)) as u32);
    }
    param_id = ((target_if_vdev_mlme_id_2_wmi((*(param)).param_id)) as i32);
    (*(param)).param_id = ((param_id) as u32);
    status = wmi_unified_send_multiple_vdev_set_param_cmd(wmi_handle, param);
    return status;
}

// source line 1302
unsafe extern "C" fn target_if_vdev_mgr_beacon_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut beacon_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_beacon_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_beacon_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_beacon_send_cmd(wmi_handle, param);
    return status;
}

// source line 1325
unsafe extern "C" fn target_if_vdev_mgr_sta_ps_param_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut sta_ps_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut param_id: i32 = 0 as i32;
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_sta_ps_param_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_sta_ps_param_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    param_id = ((target_if_vdev_mlme_id_2_wmi((*(param)).param_id)) as i32);
    (*(param)).param_id = ((param_id) as u32);
    status = wmi_unified_sta_ps_cmd_send(wmi_handle, param);
    return status;
}

// source line 1352
unsafe extern "C" fn target_if_vdev_mgr_peer_delete_all_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut peer_delete_all_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = 0 as u8;
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_peer_delete_all_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_peer_delete_all_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    psoc = wlan_vdev_get_psoc(vdev);
    rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
    if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_vdev_response_timer_info).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d PSOC_%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_peer_delete_all_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, vdev_id);
    if (!(!(vdev_rsp).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: PSOC_%d No vdev rsp timer\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_peer_delete_all_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
        return (((4 as i32)) as u32);
    }
    (*(vdev_rsp)).expire_time = (((10000 as i32)) as u32);
    (*(vdev_rsp)).peer_type_bitmap = (*(param)).peer_type_bitmap;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"VDEV_%d: PSOC_%d vdev delete all: bitmap:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32), (*(vdev_rsp)).peer_type_bitmap);
    target_if_vdev_mgr_rsp_timer_start(psoc, vdev_rsp, (((4 as i32)) as u32));
    status = wmi_unified_peer_delete_all_send(wmi_handle, param);
    if (((0 as u32)) != (status)) {
        (*(vdev_rsp)).expire_time = (0 as u32);
        (*(vdev_rsp)).timer_status = (((9 as i32)) as u32);
        target_if_vdev_mgr_rsp_timer_stop(psoc, vdev_rsp, (((4 as i32)) as u32));
    }
    return status;
}

// source line 1411
unsafe extern "C" fn target_if_vdev_mgr_fils_enable_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut config_fils_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (((!(!(vdev).is_null()))) || ((!(!(param).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_fils_enable_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_fils_enable_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_vdev_fils_enable_cmd_send(wmi_handle, param);
    return status;
}

// source line 1434
unsafe extern "C" fn target_if_vdev_register_tx_fils(mut mlme_tx_ops: *mut wlan_lmac_if_mlme_tx_ops) {
    (*(mlme_tx_ops)).vdev_fils_enable_send = Some(target_if_vdev_mgr_fils_enable_send);
}

// source line 1449
unsafe extern "C" fn target_if_vdev_mgr_set_mac_address_send(mut mac_addr: qdf_mac_addr, mut mld_addr: qdf_mac_addr, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_rsp: *mut vdev_response_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_response_timer);
    let mut rx_ops: *mut wlan_lmac_if_mlme_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_rx_ops);
    let mut params: set_mac_addr_params = core::mem::zeroed::<set_mac_addr_params>();
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_send_req: {
        params = { let mut __init: set_mac_addr_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        vdev_id = wlan_vdev_get_id(vdev);
        wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_set_mac_address_send\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!(wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev))) {
            break '__lbl_send_req;
        }
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC NULL\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_set_mac_address_send\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        rx_ops = target_if_vdev_mgr_get_rx_ops(psoc);
        if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).psoc_get_vdev_response_timer_info).is_some())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: PSOC_%d No Rx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_set_mac_address_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
            return (((4 as i32)) as u32);
        }
        vdev_rsp = (((*(rx_ops)).psoc_get_vdev_response_timer_info).unwrap_unchecked())(psoc, vdev_id);
        if (!(!(vdev_rsp).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV_%d: PSOC_%d No vdev rsp timer\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_set_mac_address_send\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_psoc_get_id(psoc)) as i32));
            return (((4 as i32)) as u32);
        }
        (*(vdev_rsp)).expire_time = (((10000 as i32)) as u32);
        status = target_if_vdev_mgr_rsp_timer_start(psoc, vdev_rsp, (((6 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Start VDEV response timer failed\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_set_mac_address_send\0".as_ptr()) as *const u8));
            return status;
        }
    } // label: send_req
    (params).vdev_id = vdev_id;
    (params).mac_addr = mac_addr;
    (params).mld_addr = mld_addr;
    return wmi_unified_send_set_mac_addr(wmi_handle, (((&raw mut (params))) as *mut set_mac_addr_params));
    0 as u32
}

// source line 1507
unsafe extern "C" fn target_if_vdev_register_set_mac_address(mut mlme_tx_ops: *mut wlan_lmac_if_mlme_tx_ops) {
    (*(mlme_tx_ops)).vdev_send_set_mac_addr = Some(target_if_vdev_mgr_set_mac_address_send);
}

// source line 1521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_phy_ch_width_to_wmi_chan_width(mut ch_width: u32) -> u32 {
    match ((ch_width) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 1546
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_wmi_chan_width_to_phy_ch_width(mut ch_width: u32) -> u32 {
    match ((ch_width) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 1580
unsafe extern "C" fn target_if_vdev_peer_mlme_param_2_wmi(mut mlme_id: u32, mut param_value: u32, mut param: *mut peer_set_params) {
    let mut bw: u32 = 0 as u32;
    match ((mlme_id) as i128) {
        0 => '__kf_sw_1: {
            (*(param)).param_id = (((39 as i32)) as u32);
            (*(param)).param_value = param_value;
            bw = ((param_value) & ((((255 as i32)) as u32)));
            {
                { let __lp = ((&raw mut (*(param)).param_value)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((255 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(param)).param_value)) as *mut u32; let __old = *__lp; let __nv = (__old | (((target_if_phy_ch_width_to_wmi_chan_width(bw)) & ((((255 as i32)) as u32))))); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(param)).param_id = mlme_id;
            (*(param)).param_value = param_value;
            break '__kf_sw_1;
        },
    }
}

// source line 1610
unsafe extern "C" fn target_if_vdev_peer_set_param_send(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac_addr: *mut u8, mut param_id: u32, mut param_value: u32) -> u32 {
    let mut param: peer_set_params = core::mem::zeroed::<peer_set_params>();
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (((!(!(peer_mac_addr).is_null()))) || ((!(!(vdev).is_null())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_peer_set_param_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"target_if_vdev_peer_set_param_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_zero((((((&raw mut (param))) as *mut peer_set_params)) as *mut core::ffi::c_void), (((12u64)) as u32));
    target_if_vdev_peer_mlme_param_2_wmi(param_id, param_value, (((&raw mut (param))) as *mut peer_set_params));
    (param).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    return wmi_set_peer_param_send(wmi_handle, peer_mac_addr, (((&raw mut (param))) as *mut peer_set_params));
}

// source line 1638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_vdev_mgr_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut mlme_tx_ops: *mut wlan_lmac_if_mlme_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlme_tx_ops);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_register_tx_ops\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mlme_tx_ops = (((&raw mut (*(tx_ops)).mops)) as *mut wlan_lmac_if_mlme_tx_ops);
    if (!(!(mlme_tx_ops).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Tx Ops\0".as_ptr()) as *const u8), ((b"target_if_vdev_mgr_register_tx_ops\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(mlme_tx_ops)).vdev_mlme_attach = Some(target_if_vdev_mgr_register_event_handler);
    (*(mlme_tx_ops)).vdev_mlme_detach = Some(target_if_vdev_mgr_unregister_event_handler);
    (*(mlme_tx_ops)).vdev_create_send = Some(target_if_vdev_mgr_create_send);
    (*(mlme_tx_ops)).vdev_start_send = Some(target_if_vdev_mgr_start_send);
    (*(mlme_tx_ops)).vdev_up_send = Some(target_if_vdev_mgr_up_send);
    (*(mlme_tx_ops)).vdev_delete_send = Some(target_if_vdev_mgr_delete_send);
    (*(mlme_tx_ops)).vdev_stop_send = Some(target_if_vdev_mgr_stop_send);
    (*(mlme_tx_ops)).vdev_down_send = Some(target_if_vdev_mgr_down_send);
    (*(mlme_tx_ops)).vdev_set_nac_rssi_send = Some(target_if_vdev_mgr_set_nac_rssi_send);
    (*(mlme_tx_ops)).vdev_set_neighbour_rx_cmd_send = Some(target_if_vdev_mgr_set_neighbour_rx_cmd_send);
    (*(mlme_tx_ops)).vdev_sifs_trigger_send = Some(target_if_vdev_mgr_sifs_trigger_send);
    (*(mlme_tx_ops)).vdev_set_custom_aggr_size_cmd_send = Some(target_if_vdev_mgr_set_custom_aggr_size_cmd_send);
    (*(mlme_tx_ops)).vdev_config_ratemask_cmd_send = Some(target_if_vdev_mgr_config_ratemask_cmd_send);
    (*(mlme_tx_ops)).peer_flush_tids_send = Some(target_if_vdev_mgr_peer_flush_tids_send);
    (*(mlme_tx_ops)).multiple_vdev_restart_req_cmd = Some(target_if_vdev_mgr_multiple_vdev_restart_req_cmd);
    (*(mlme_tx_ops)).multiple_vdev_set_param_cmd = Some(target_if_vdev_mgr_multiple_vdev_set_param_cmd);
    (*(mlme_tx_ops)).beacon_cmd_send = Some(target_if_vdev_mgr_beacon_send);
    (*(mlme_tx_ops)).beacon_tmpl_send = Some(target_if_vdev_mgr_beacon_tmpl_send);
    (*(mlme_tx_ops)).vdev_set_param_send = Some(target_if_vdev_mgr_set_param_send);
    (*(mlme_tx_ops)).vdev_set_tx_rx_decap_type = Some(target_if_vdev_set_tx_rx_decap_type);
    (*(mlme_tx_ops)).vdev_sta_ps_param_send = Some(target_if_vdev_mgr_sta_ps_param_send);
    (*(mlme_tx_ops)).psoc_vdev_rsp_timer_mod = Some(target_if_vdev_mgr_rsp_timer_mod);
    (*(mlme_tx_ops)).peer_delete_all_send = Some(target_if_vdev_mgr_peer_delete_all_send);
    target_if_vdev_register_tx_fils(mlme_tx_ops);
    (*(mlme_tx_ops)).psoc_vdev_rsp_timer_init = Some(target_if_psoc_vdev_rsp_timer_init);
    (*(mlme_tx_ops)).psoc_vdev_rsp_timer_deinit = Some(target_if_psoc_vdev_rsp_timer_deinit);
    (*(mlme_tx_ops)).psoc_vdev_rsp_timer_inuse = Some(target_if_psoc_vdev_rsp_timer_inuse);
    (*(mlme_tx_ops)).psoc_wake_lock_init = Some(target_if_wake_lock_init);
    (*(mlme_tx_ops)).psoc_wake_lock_deinit = Some(target_if_wake_lock_deinit);
    (*(mlme_tx_ops)).vdev_mgr_rsp_timer_stop = Some(target_if_vdev_mgr_rsp_timer_stop);
    target_if_vdev_register_set_mac_address(mlme_tx_ops);
    (*(mlme_tx_ops)).vdev_peer_set_param_send = Some(target_if_vdev_peer_set_param_send);
    (*(mlme_tx_ops)).sap_suspend_param_send = Some(target_if_sap_suspend_param_send);
    (*(mlme_tx_ops)).is_sap_suspend_support_enabled = Some(target_if_sap_is_suspend_support_enabled);
    return (0 as u32);
}

