// ===========================================================================
// LAYER 1: Module Core Logic — target_if_dfs
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/dfs/src/target_if_dfs.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 74
unsafe extern "C" fn target_if_dfs_register_host_status_check_event(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 87
unsafe extern "C" fn target_if_is_dfs_3(mut target_type: u32) -> bool {
    let mut is_dfs_3: bool = false;
    match ((target_type) as i128) {
        8 => '__kf_sw_1: {
            is_dfs_3 = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            is_dfs_3 = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            is_dfs_3 = ((1 as i32)) != 0;
        },
    }
    return is_dfs_3;
}

// source line 115
unsafe extern "C" fn target_if_radar_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut wlan_radar_event: radar_event_info = core::mem::zeroed::<radar_event_info>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut dfs_rx_ops: *mut wlan_lmac_if_dfs_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_rx_ops);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: %pK, data: %pK\0".as_ptr()) as *const u8), ((b"target_if_radar_event_handler\0".as_ptr()) as *const u8), scn, data);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_radar_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    dfs_rx_ops = target_if_dfs_get_rx_ops(psoc);
    if (((!(!(dfs_rx_ops).is_null()))) || ((!(((*(dfs_rx_ops)).dfs_process_phyerr_filter_offload).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid dfs_rx_ops: %pK\0".as_ptr()) as *const u8), ((b"target_if_radar_event_handler\0".as_ptr()) as *const u8), dfs_rx_ops);
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI context\0".as_ptr()) as *const u8), ((b"target_if_radar_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((0 as u32)) != (wmi_extract_wlan_radar_event_info(wmi_handle, data, (((&raw mut (wlan_radar_event))) as *mut radar_event_info), datalen))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to extract wlan radar event\0".as_ptr()) as *const u8), ((b"target_if_radar_event_handler\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, (wlan_radar_event).pdev_id, (((14 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"target_if_radar_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (((*(dfs_rx_ops)).dfs_process_phyerr_filter_offload).unwrap_unchecked())(pdev, (((&raw mut (wlan_radar_event))) as *mut radar_event_info));
    wlan_objmgr_pdev_release_ref(pdev, (((14 as i32)) as u32));
    return (0 as i32);
}

// source line 171
unsafe extern "C" fn target_if_reg_phyerr_events_dfs2(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_handle\0".as_ptr()) as *const u8), ((b"target_if_reg_phyerr_events_dfs2\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ret = wmi_unified_register_event(wmi_handle, (((60 as i32)) as u32), Some(target_if_radar_event_handler));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to register wmi_dfs_radar_event_id\0".as_ptr()) as *const u8), ((b"target_if_reg_phyerr_events_dfs2\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 201
unsafe extern "C" fn target_if_dfs_offload(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_handle\0".as_ptr()) as *const u8), ((b"target_if_dfs_offload\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((127 as i32)) as u32));
}

// source line 225
unsafe extern "C" fn target_if_dfs_bangradar_320_supp(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_handle\0".as_ptr()) as *const u8), ((b"target_if_dfs_bangradar_320_supp\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((235 as i32)) as u32));
}

// source line 254
unsafe extern "C" fn target_if_dfs_is_radar_found_chan_freq_eq_center_freq(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_handle\0".as_ptr()) as *const u8), ((b"target_if_dfs_is_radar_found_chan_freq_eq_center_freq\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((268 as i32)) as u32));
}

// source line 277
unsafe extern "C" fn target_if_dfs_get_target_type(mut pdev: *mut wlan_objmgr_pdev, mut target_type: *mut u32) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tgt_psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_dfs_get_target_type\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    tgt_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
    if (!(!(tgt_psoc_info).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null tgt_psoc_info\0".as_ptr()) as *const u8), ((b"target_if_dfs_get_target_type\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(target_type)) = target_psoc_get_target_type(tgt_psoc_info);
    return (0 as u32);
}

// source line 298
unsafe extern "C" fn target_if_dfs_register_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut tgt_psoc_info: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_dfs_register_event_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(target_if_dfs_offload(psoc))) {
        tgt_psoc_info = wlan_psoc_get_tgt_if_handle(psoc);
        if (!(!(tgt_psoc_info).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null tgt_psoc_info\0".as_ptr()) as *const u8), ((b"target_if_dfs_register_event_handler\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        target_if_dfs_register_host_status_check_event(psoc);
        if target_if_is_dfs_3(target_psoc_get_target_type(tgt_psoc_info)) {
            return target_if_dfs_reg_phyerr_events(psoc);
        } else {
            return target_if_reg_phyerr_events_dfs2(psoc);
        }
    } else {
        return target_if_dfs_reg_offload_events(psoc);
    }
    0 as u32
}

// source line 327
unsafe extern "C" fn target_if_dfs_is_pdev_5ghz(mut pdev: *mut wlan_objmgr_pdev, mut is_5ghz: *mut bool) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev_id: u8 = 0 as u8;
    let mut reg_cap_ptr: *mut wlan_psoc_host_hal_reg_capabilities_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_hal_reg_capabilities_ext);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dfs: null psoc\0".as_ptr()) as *const u8), ((b"target_if_dfs_is_pdev_5ghz\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    reg_cap_ptr = ucfg_reg_get_hal_reg_cap(psoc);
    if (!(!(reg_cap_ptr).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dfs: reg cap null\0".as_ptr()) as *const u8), ((b"target_if_dfs_is_pdev_5ghz\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((((*(reg_cap_ptr).wrapping_offset((pdev_id) as isize))).wireless_modes) & ((1 as u64)))) != 0 {
        (*(is_5ghz)) = ((1 as i32)) != 0;
    } else {
        (*(is_5ghz)) = ((0 as i32)) != 0;
    }
    return (0 as u32);
}

// source line 365
unsafe extern "C" fn target_if_dfs_set_phyerr_filter_offload(mut pdev: *mut wlan_objmgr_pdev, mut dfs_phyerr_filter_offload: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"target_if_dfs_set_phyerr_filter_offload\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wmi_handle = GET_WMI_HDL_FROM_PDEV(pdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_handle\0".as_ptr()) as *const u8), ((b"target_if_dfs_set_phyerr_filter_offload\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wmi_unified_dfs_phyerr_filter_offload_en_cmd(wmi_handle, dfs_phyerr_filter_offload);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: phyerr filter offload %d set fail: %d\0".as_ptr()) as *const u8), ((b"target_if_dfs_set_phyerr_filter_offload\0".as_ptr()) as *const u8), ((dfs_phyerr_filter_offload) as i32), status);
    }
    return status;
}

// source line 400
unsafe extern "C" fn target_send_dfs_offload_enable_cmd(mut pdev: *mut wlan_objmgr_pdev, mut enable: bool) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut pdev_id: u8 = 0 as u8;
    let mut wmi_hdl: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"target_send_dfs_offload_enable_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wmi_hdl = ((GET_WMI_HDL_FROM_PDEV(pdev)) as *mut core::ffi::c_void);
    if (!(!(wmi_hdl).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_hdl\0".as_ptr()) as *const u8), ((b"target_send_dfs_offload_enable_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    if enable {
        status = wmi_unified_dfs_phyerr_offload_en_cmd(((wmi_hdl) as *mut wmi_unified), ((pdev_id) as u32));
    } else {
        status = wmi_unified_dfs_phyerr_offload_dis_cmd(((wmi_hdl) as *mut wmi_unified), ((pdev_id) as u32));
    }
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dfs: dfs offload cmd failed, enable:%d, pdev:%d\0".as_ptr()) as *const u8), ((b"target_send_dfs_offload_enable_cmd\0".as_ptr()) as *const u8), ((enable) as i32), ((pdev_id) as i32));
    } else {
        __qdf_trace_noop((((73 as i32)) as u32), ((b"dfs: sent dfs offload cmd, enable:%d, pdev:%d\0".as_ptr()) as *const u8), ((enable) as i32), ((pdev_id) as i32));
    }
    return status;
}

// source line 445
#[inline(always)]
unsafe extern "C" fn target_if_register_dfs_tx_ops_send_avg(mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops) {
}

// source line 451
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_register_dfs_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut dfs_tx_ops: *mut wlan_lmac_if_dfs_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_tx_ops);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid tx_ops\0".as_ptr()) as *const u8), ((b"target_if_register_dfs_tx_ops\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    dfs_tx_ops = (((&raw mut (*(tx_ops)).dfs_tx_ops)) as *mut wlan_lmac_if_dfs_tx_ops);
    (*(dfs_tx_ops)).dfs_reg_ev_handler = Some(target_if_dfs_register_event_handler);
    (*(dfs_tx_ops)).dfs_process_emulate_bang_radar_cmd = Some(target_process_bang_radar_cmd);
    (*(dfs_tx_ops)).dfs_agile_ch_cfg_cmd = Some(target_send_agile_ch_cfg_cmd);
    (*(dfs_tx_ops)).dfs_ocac_abort_cmd = Some(target_send_ocac_abort_cmd);
    (*(dfs_tx_ops)).dfs_is_pdev_5ghz = Some(target_if_dfs_is_pdev_5ghz);
    (*(dfs_tx_ops)).dfs_send_offload_enable_cmd = Some(target_send_dfs_offload_enable_cmd);
    (*(dfs_tx_ops)).dfs_set_phyerr_filter_offload = Some(target_if_dfs_set_phyerr_filter_offload);
    (*(dfs_tx_ops)).dfs_get_caps = Some(target_if_dfs_get_caps);
    target_if_register_dfs_tx_ops_send_avg(dfs_tx_ops);
    (*(dfs_tx_ops)).dfs_is_tgt_offload = Some(target_if_dfs_offload);
    (*(dfs_tx_ops)).dfs_is_tgt_bangradar_320_supp = Some(target_if_dfs_bangradar_320_supp);
    (*(dfs_tx_ops)).dfs_is_tgt_radar_found_chan_freq_eq_center_freq = Some(target_if_dfs_is_radar_found_chan_freq_eq_center_freq);
    (*(dfs_tx_ops)).dfs_send_usenol_pdev_param = Some(target_send_usenol_pdev_param);
    (*(dfs_tx_ops)).dfs_send_subchan_marking_pdev_param = Some(target_send_subchan_marking_pdev_param);
    (*(dfs_tx_ops)).dfs_get_target_type = Some(target_if_dfs_get_target_type);
    return (0 as u32);
}

