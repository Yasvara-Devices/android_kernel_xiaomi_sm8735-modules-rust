// ===========================================================================
// LAYER 1: Module Core Logic — target_if_dfs_full_offload
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/dfs/src/target_if_dfs_full_offload.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 46
unsafe extern "C" fn target_if_dfs_cac_complete_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut dfs_rx_ops: *mut wlan_lmac_if_dfs_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_rx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ret: i32 = (0 as i32);
    let mut vdev_id: u32 = (0 as u32);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: %pK, data: %pK\0".as_ptr()) as *const u8), ((b"target_if_dfs_cac_complete_event_handler\0".as_ptr()) as *const u8), scn, data);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_dfs_cac_complete_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    dfs_rx_ops = target_if_dfs_get_rx_ops(psoc);
    if (((!(!(dfs_rx_ops).is_null()))) || ((!(((*(dfs_rx_ops)).dfs_dfs_cac_complete_ind).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid dfs_rx_ops: %pK\0".as_ptr()) as *const u8), ((b"target_if_dfs_cac_complete_event_handler\0".as_ptr()) as *const u8), dfs_rx_ops);
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"target_if_dfs_cac_complete_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((wmi_extract_dfs_cac_complete_event(wmi_handle, data, (((&raw mut (vdev_id))) as *mut u32), datalen)) != ((0 as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to extract cac complete event\0".as_ptr()) as *const u8), ((b"target_if_dfs_cac_complete_event_handler\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, ((vdev_id) as u8), (((14 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null vdev\0".as_ptr()) as *const u8), ((b"target_if_dfs_cac_complete_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"target_if_dfs_cac_complete_event_handler\0".as_ptr()) as *const u8));
        ret = ((22 as i32)).wrapping_neg();
    }
    if (((!((ret) != 0))) && ((((0 as u32)) != ((((*(dfs_rx_ops)).dfs_dfs_cac_complete_ind).unwrap_unchecked())(pdev, vdev_id))))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dfs_dfs_cac_complete_ind failed\0".as_ptr()) as *const u8), ((b"target_if_dfs_cac_complete_event_handler\0".as_ptr()) as *const u8));
        ret = ((22 as i32)).wrapping_neg();
    }
    wlan_objmgr_vdev_release_ref(vdev, (((14 as i32)) as u32));
    return ret;
}

// source line 198
unsafe extern "C" fn target_if_dfs_get_pdev(mut psoc: *mut wlan_objmgr_psoc, mut id: u8, mut dbg_id: u32) -> *mut wlan_objmgr_pdev {
    let mut pdev: *mut wlan_objmgr_pdev = wlan_objmgr_get_pdev_by_id(psoc, id, dbg_id);
    if (!(!(pdev).is_null())) {
        pdev = wlan_objmgr_get_pdev_by_id(psoc, (0 as u8), dbg_id);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev id %d null pdev\0".as_ptr()) as *const u8), ((b"target_if_dfs_get_pdev\0".as_ptr()) as *const u8), (0 as i32));
        }
    }
    return pdev;
}

// source line 233
unsafe extern "C" fn target_if_dfs_radar_detection_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut radar: radar_found_info = core::mem::zeroed::<radar_found_info>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut dfs_rx_ops: *mut wlan_lmac_if_dfs_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dfs_rx_ops);
    let mut ret: i32 = (0 as i32);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: %pK, data: %pK\0".as_ptr()) as *const u8), ((b"target_if_dfs_radar_detection_event_handler\0".as_ptr()) as *const u8), scn, data);
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_dfs_radar_detection_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    dfs_rx_ops = target_if_dfs_get_rx_ops(psoc);
    if (((!(!(dfs_rx_ops).is_null()))) || ((!(((*(dfs_rx_ops)).dfs_process_radar_ind).is_some())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid dfs_rx_ops: %pK\0".as_ptr()) as *const u8), ((b"target_if_dfs_radar_detection_event_handler\0".as_ptr()) as *const u8), dfs_rx_ops);
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"target_if_dfs_radar_detection_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((wmi_extract_dfs_radar_detection_event(wmi_handle, data, (((&raw mut (radar))) as *mut radar_found_info), datalen)) != ((0 as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to extract cac complete event\0".as_ptr()) as *const u8), ((b"target_if_dfs_radar_detection_event_handler\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    pdev = target_if_dfs_get_pdev(psoc, (((radar).pdev_id) as u8), (((14 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev id %d null pdev\0".as_ptr()) as *const u8), ((b"target_if_dfs_radar_detection_event_handler\0".as_ptr()) as *const u8), (radar).pdev_id);
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(dfs_rx_ops)).dfs_process_radar_ind).unwrap_unchecked())(pdev, (((&raw mut (radar))) as *mut radar_found_info))) != ((0 as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dfs_process_radar_ind failed pdev_id=%d\0".as_ptr()) as *const u8), ((b"target_if_dfs_radar_detection_event_handler\0".as_ptr()) as *const u8), (radar).pdev_id);
        ret = ((22 as i32)).wrapping_neg();
    }
    wlan_objmgr_pdev_release_ref(pdev, (((14 as i32)) as u32));
    return ret;
}

// source line 307
unsafe extern "C" fn target_if_dfs_reg_ocac_event(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dfs_reg_offload_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ret1: u32 = 0 as u32;
    let mut ret2: u32 = 0 as u32;
    let mut ret3: u32 = 0 as u32;
    ret1 = wmi_unified_register_event(get_wmi_unified_hdl_from_psoc(psoc), (((150 as i32)) as u32), Some(target_if_dfs_radar_detection_event_handler));
    __qdf_trace_noop((((73 as i32)) as u32), ((b"wmi_dfs_radar_detection_event_id ret=%d\0".as_ptr()) as *const u8), ret1);
    ret2 = wmi_unified_register_event(get_wmi_unified_hdl_from_psoc(psoc), (((149 as i32)) as u32), Some(target_if_dfs_cac_complete_event_handler));
    __qdf_trace_noop((((73 as i32)) as u32), ((b"wmi_dfs_cac_complete_id ret=%d\0".as_ptr()) as *const u8), ret2);
    ret3 = target_if_dfs_reg_ocac_event(psoc);
    __qdf_trace_noop((((73 as i32)) as u32), ((b"wmi_vdev_ocac_complete_event_id ret=%d\0".as_ptr()) as *const u8), ret3);
    if (((((((0 as u32)) != (ret1))) || ((((0 as u32)) != (ret2))))) || ((((0 as u32)) != (ret3)))) {
        return (((16 as i32)) as u32);
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_process_bang_radar_cmd(mut pdev: *mut wlan_objmgr_pdev, mut dfs_unit_test: *mut dfs_emulate_bang_radar_test_cmd) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi_utest: wmi_unit_test_cmd = core::mem::zeroed::<wmi_unit_test_cmd>();
    let mut i: i32 = 0 as i32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut target_pdev_id: u32 = (0 as u32);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"target_process_bang_radar_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_pdev(pdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null wmi_handle\0".as_ptr()) as *const u8), ((b"target_process_bang_radar_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (wmi_utest).vdev_id = (*(dfs_unit_test)).vdev_id;
    (wmi_utest).module_id = (((43 as i32)) as u32);
    (wmi_utest).num_args = (*(dfs_unit_test)).num_args;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(dfs_unit_test)).num_args))) { break '__kf_loop_1; }
            (*((((&raw mut (wmi_utest).args)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(dfs_unit_test)).args)) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    if ((wmi_convert_pdev_id_host_to_target(wmi_handle, ((((*(pdev)).pdev_objmgr).wlan_pdev_id) as u32), (((&raw mut (target_pdev_id))) as *mut u32))) != ((0 as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to convert host pdev id to target\0".as_ptr()) as *const u8), ((b"target_process_bang_radar_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut (wmi_utest).args)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = target_pdev_id;
    status = wmi_unified_unit_test_cmd(wmi_handle, (((&raw mut (wmi_utest))) as *mut wmi_unit_test_cmd));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dfs: unit_test_cmd send failed %d\0".as_ptr()) as *const u8), ((b"target_process_bang_radar_cmd\0".as_ptr()) as *const u8), status);
    }
    return status;
}

