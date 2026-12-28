// ===========================================================================
// LAYER 1: Module Core Logic — target_if_green_ap
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/green_ap/src/target_if_green_ap.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 40
unsafe extern "C" fn target_if_green_ap_ll_ps_cmd(mut vdev: *mut wlan_objmgr_vdev, mut ll_ps_params: *mut green_ap_ll_ps_cmd_param) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut wmi_hdl: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_green_ap_ll_ps_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_hdl = GET_WMI_HDL_FROM_PDEV(pdev);
    if (!(!(wmi_hdl).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_hdl\0".as_ptr()) as *const u8), ((b"target_if_green_ap_ll_ps_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return wmi_unified_green_ap_ll_ps_send(wmi_hdl, ll_ps_params);
}

// source line 61
#[inline(always)]
unsafe extern "C" fn target_if_register_ll_ps_tx_ops(mut tx_ops: *mut wlan_lmac_if_green_ap_tx_ops) {
    (*(tx_ops)).ll_ps = Some(target_if_green_ap_ll_ps_cmd);
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_register_green_ap_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut green_ap_tx_ops: *mut wlan_lmac_if_green_ap_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_green_ap_tx_ops);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid tx_ops\0".as_ptr()) as *const u8), ((b"target_if_register_green_ap_tx_ops\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    green_ap_tx_ops = (((&raw mut (*(tx_ops)).green_ap_tx_ops)) as *mut wlan_lmac_if_green_ap_tx_ops);
    (*(green_ap_tx_ops)).enable_egap = Some(target_if_green_ap_enable_egap);
    (*(green_ap_tx_ops)).ps_on_off_send = Some(target_if_green_ap_set_ps_on_off);
    (*(green_ap_tx_ops)).reset_dev = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> u32>::None);
    (*(green_ap_tx_ops)).get_current_channel = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> u16>::None);
    (*(green_ap_tx_ops)).get_current_channel_flags = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> u64>::None);
    (*(green_ap_tx_ops)).get_capab = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_pdev) -> u32>::None);
    target_if_register_ll_ps_tx_ops(green_ap_tx_ops);
    return (0 as u32);
}

// source line 107
unsafe extern "C" fn target_if_green_ap_ll_ps_event(mut scn: *mut core::ffi::c_void, mut evt_buf: *mut u8, mut data_len: u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut err: i32 = 0 as i32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ll_ps_param: *mut wlan_green_ap_ll_ps_event_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_green_ap_ll_ps_event_param);
    let mut wmi_hdl: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    '__lbl_free_event_param: {
        err = (0 as i32);
        psoc = target_if_get_psoc_from_scn_hdl(scn);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_green_ap_ll_ps_event\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        pdev = target_if_get_pdev_from_scn_hdl(scn);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_green_ap_ll_ps_event\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
        if (!(!(green_ap_ctx).is_null())) {
            qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green_ap_ctx not found\0".as_ptr()) as *const u8), ((b"target_if_green_ap_ll_ps_event\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        ll_ps_param = ((__qdf_mem_malloc((16u64), ((b"target_if_green_ap_ll_ps_event\0".as_ptr()) as *const u8), (((137 as i32)) as u32))) as *mut wlan_green_ap_ll_ps_event_param);
        if (!(!(ll_ps_param).is_null())) {
            qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to allocate memory\0".as_ptr()) as *const u8), ((b"target_if_green_ap_ll_ps_event\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        qdf_mem_zero(((ll_ps_param) as *mut core::ffi::c_void), (((16u64)) as u32));
        wmi_hdl = ((GET_WMI_HDL_FROM_PDEV(pdev)) as *mut core::ffi::c_void);
        if (!(!(wmi_hdl).is_null())) {
            qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_hdl\0".as_ptr()) as *const u8), ((b"target_if_green_ap_ll_ps_event\0".as_ptr()) as *const u8));
            err = ((22 as i32)).wrapping_neg();
            break '__lbl_free_event_param;
        }
        if (wmi_unified_extract_green_ap_ll_ps_param(((wmi_hdl) as *mut wmi_unified), evt_buf, ll_ps_param)) != 0 {
            qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to extract green ap ll ps event params\0".as_ptr()) as *const u8), ((b"target_if_green_ap_ll_ps_event\0".as_ptr()) as *const u8));
            err = ((22 as i32)).wrapping_neg();
            break '__lbl_free_event_param;
        }
        if ({ let __a: u32 = (*(ll_ps_param)).dialog_token; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
            (*(ll_ps_param)).bcn_mult = (((*(green_ap_ctx)).bcn_mult) as u16);
        } else {
            (*(ll_ps_param)).bcn_mult = (((1 as i32)) as u16);
        }
        __qdf_trace_noop((((93 as i32)) as u32), ((b"Next TSF: %llu Dialog Token: %u bcn_mult: %u\0".as_ptr()) as *const u8), (*(ll_ps_param)).next_tsf, (*(ll_ps_param)).dialog_token, (((*(ll_ps_param)).bcn_mult) as i32));
        status = wlan_green_ap_send_ll_ps_event_params(pdev, ll_ps_param);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_green_ap_send_ll_ps_event failed\0".as_ptr()) as *const u8), ((b"target_if_green_ap_ll_ps_event\0".as_ptr()) as *const u8));
            err = ((22 as i32)).wrapping_neg();
            break '__lbl_free_event_param;
        }
    } // label: free_event_param
    __qdf_mem_free(((ll_ps_param) as *mut core::ffi::c_void));
    return err;
    0 as i32
}

// source line 183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_green_ap_register_ll_ps_event_handler(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    let mut ret: u32 = 0 as u32;
    let mut wmi_hdl: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_green_ap_register_ll_ps_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_hdl = GET_WMI_HDL_FROM_PDEV(pdev);
    if (!(!(wmi_hdl).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_hdl\0".as_ptr()) as *const u8), ((b"target_if_green_ap_register_ll_ps_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"target_if_green_ap_register_ll_ps_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(wmi_hdl, (((269 as i32)) as u32), Some(target_if_green_ap_ll_ps_event), (((1 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register Enhance Green AP event\0".as_ptr()) as *const u8), ((b"target_if_green_ap_register_ll_ps_event_handler\0".as_ptr()) as *const u8));
    } else {
        __qdf_trace_noop((((93 as i32)) as u32), ((b"Set the Enhance Green AP event handler\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 231
unsafe extern "C" fn target_if_green_ap_egap_status_info_event(mut scn: *mut core::ffi::c_void, mut evt_buf: *mut u8, mut data_len: u32) -> i32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut egap_status_info_params: wlan_green_ap_egap_status_info = core::mem::zeroed::<wlan_green_ap_egap_status_info>();
    let mut wmi_hdl: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    pdev = target_if_get_pdev_from_scn_hdl(scn);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_green_ap_egap_status_info_event\0".as_ptr()) as *const u8));
        return (16 as i32);
    }
    wmi_hdl = ((GET_WMI_HDL_FROM_PDEV(pdev)) as *mut core::ffi::c_void);
    if (!(!(wmi_hdl).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_hdl\0".as_ptr()) as *const u8), ((b"target_if_green_ap_egap_status_info_event\0".as_ptr()) as *const u8));
        return (16 as i32);
    }
    if ((wmi_extract_green_ap_egap_status_info(((wmi_hdl) as *mut wmi_unified), evt_buf, (((&raw mut (egap_status_info_params))) as *mut wlan_green_ap_egap_status_info))) != ((0 as u32))) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to extract green ap egap status info\0".as_ptr()) as *const u8), ((b"target_if_green_ap_egap_status_info_event\0".as_ptr()) as *const u8));
        return (16 as i32);
    }
    __qdf_trace_noop((((93 as i32)) as u32), ((b"mac_id: %d, status: %d, tx_mask: %x, rx_mask: %d\0".as_ptr()) as *const u8), (egap_status_info_params).mac_id, (egap_status_info_params).status, (egap_status_info_params).tx_chainmask, (egap_status_info_params).rx_chainmask);
    return (0 as i32);
}

// source line 267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_green_ap_register_egap_event_handler(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    let mut egap_params: *mut wlan_green_ap_egap_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_green_ap_egap_params);
    let mut ret: u32 = 0 as u32;
    let mut wmi_hdl: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_green_ap_register_egap_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_hdl = GET_WMI_HDL_FROM_PDEV(pdev);
    if (!(!(wmi_hdl).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_hdl\0".as_ptr()) as *const u8), ((b"target_if_green_ap_register_egap_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"target_if_green_ap_register_egap_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    egap_params = (((&raw mut (*(green_ap_ctx)).egap_params)) as *mut wlan_green_ap_egap_params);
    ret = wmi_unified_register_event_handler(wmi_hdl, (((169 as i32)) as u32), Some(target_if_green_ap_egap_status_info_event), (((1 as i32)) as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register Enhance Green AP event\0".as_ptr()) as *const u8), ((b"target_if_green_ap_register_egap_event_handler\0".as_ptr()) as *const u8));
        (*(egap_params)).fw_egap_support = ((0 as i32)) != 0;
    } else {
        qdf_trace_msg((((93 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Set the Enhance Green AP event handler\0".as_ptr()) as *const u8), ((b"target_if_green_ap_register_egap_event_handler\0".as_ptr()) as *const u8));
        (*(egap_params)).fw_egap_support = ((1 as i32)) != 0;
    }
    return (0 as u32);
}

// source line 310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_green_ap_enable_egap(mut pdev: *mut wlan_objmgr_pdev, mut egap_params: *mut wlan_green_ap_egap_params) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pdev_green_ap_ctx);
    let mut wmi_hdl: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_green_ap_enable_egap\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_hdl = GET_WMI_HDL_FROM_PDEV(pdev);
    if (!(!(wmi_hdl).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_hdl\0".as_ptr()) as *const u8), ((b"target_if_green_ap_enable_egap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"target_if_green_ap_enable_egap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock), ((b"target_if_green_ap_enable_egap\0".as_ptr()) as *const u8));
    if (!(wlan_is_egap_enabled(green_ap_ctx))) {
        qdf_trace_msg((((93 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: enhanced green ap support is not present\0".as_ptr()) as *const u8), ((b"target_if_green_ap_enable_egap\0".as_ptr()) as *const u8));
        qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
        return (0 as u32);
    }
    qdf_spin_unlock_bh((((&raw mut (*(green_ap_ctx)).lock)) as *mut qdf_spinlock));
    return wmi_unified_egap_conf_params_cmd(wmi_hdl, egap_params);
}

// source line 347
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_green_ap_set_ps_on_off(mut pdev: *mut wlan_objmgr_pdev, mut value: bool, mut pdev_id: u8) -> u32 {
    let mut wmi_hdl: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev context passed is NULL\0".as_ptr()) as *const u8), ((b"target_if_green_ap_set_ps_on_off\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_hdl = GET_WMI_HDL_FROM_PDEV(pdev);
    if (!(!(wmi_hdl).is_null())) {
        qdf_trace_msg((((93 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_hdl\0".as_ptr()) as *const u8), ((b"target_if_green_ap_set_ps_on_off\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return wmi_unified_green_ap_ps_send(wmi_hdl, ((value) as u32), pdev_id);
}

