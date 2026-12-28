// ===========================================================================
// LAYER 1: Module Core Logic — target_if_spatial_reuse
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/spatial_reuse/src/target_if_spatial_reuse.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
unsafe extern "C" fn spatial_reuse_send_cfg(mut vdev: *mut wlan_objmgr_vdev, mut sr_ctrl: u8, mut non_srg_max_pd_offset: u8) -> u32 {
    let mut pparam: pdev_params = core::mem::zeroed::<pdev_params>();
    let mut wmi_handle: *mut wmi_unified = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"spatial_reuse_send_cfg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_zero((((((&raw mut (pparam))) as *mut pdev_params)) as *mut core::ffi::c_void), (((12u64)) as u32));
    (pparam).param_id = (((188 as i32)) as u32);
    if (((!((((((sr_ctrl) as i32)) & ((2 as i32)))) != 0))) && ((((((sr_ctrl) as i32)) & ((4 as i32)))) != 0)) {
        {
            { let __lp = ((&raw mut (pparam).param_value)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!(((-2147483648i128) as i32)))) as u32))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (pparam).param_value)) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut (pparam).param_value)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((536870912 as i32)))) as u32))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (pparam).param_value)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((536870912 as i32)) as u32))); *__lp = __nv; __nv };
        }
        {
            { let __lp = ((&raw mut (pparam).param_value)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((255 as i32)))) as u32))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (pparam).param_value)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((non_srg_max_pd_offset) as i32)) & ((255 as i32)))) as u32))); *__lp = __nv; __nv };
        }
    }
    return wmi_unified_pdev_param_send(wmi_handle, (((&raw mut (pparam))) as *mut pdev_params), (0 as u8));
}

// source line 59
unsafe extern "C" fn spatial_reuse_send_sr_prohibit_cfg(mut vdev: *mut wlan_objmgr_vdev, mut he_siga_va15_allowed: bool) -> u32 {
    let mut srp_param: sr_prohibit_param = core::mem::zeroed::<sr_prohibit_param>();
    let mut wmi_handle: *mut wmi_unified = target_if_vdev_mgr_wmi_handle_get(vdev);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get WMI handle!\0".as_ptr()) as *const u8), ((b"spatial_reuse_send_sr_prohibit_cfg\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (srp_param).vdev_id = wlan_vdev_get_id(vdev);
    (srp_param).sr_he_siga_val15_allowed = he_siga_va15_allowed;
    return wmi_unified_vdev_param_sr_prohibit_send(wmi_handle, (((&raw mut (srp_param))) as *mut sr_prohibit_param));
}

// source line 79
unsafe extern "C" fn spatial_reuse_send_bss_color_bit_map(mut vdev: *mut wlan_objmgr_vdev, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut srg_color_bit_map: u64 = (0 as u64);
    let mut bit_map_0: u32 = (0 as u32);
    let mut bit_map_1: u32 = (0 as u32);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut status: u32 = (0 as u32);
    wmi_handle = lmac_get_pdev_wmi_handle(pdev);
    if (!(!(wmi_handle).is_null())) {
        return (((4 as i32)) as u32);
    }
    wlan_vdev_obj_lock(vdev);
    wlan_vdev_mlme_get_srg_bss_color_bit_map(vdev, (((&raw mut (srg_color_bit_map))) as *mut u64));
    wlan_vdev_obj_unlock(vdev);
    bit_map_0 = ((srg_color_bit_map) as u32);
    bit_map_1 = ((((srg_color_bit_map) >> (((32 as i32)) as u32))) as u32);
    status = wmi_unified_send_self_srg_bss_color_bitmap_set_cmd(wmi_handle, bit_map_0, bit_map_1, ((*(pdev)).pdev_objmgr).wlan_pdev_id);
    return status;
}

// source line 105
unsafe extern "C" fn spatial_reuse_send_partial_bssid_bit_map(mut vdev: *mut wlan_objmgr_vdev, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut partial_bssid_bit_map: u64 = (0 as u64);
    let mut bit_map_0: u32 = (0 as u32);
    let mut bit_map_1: u32 = (0 as u32);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut status: u32 = (0 as u32);
    wmi_handle = lmac_get_pdev_wmi_handle(pdev);
    if (!(!(wmi_handle).is_null())) {
        return (((4 as i32)) as u32);
    }
    wlan_vdev_obj_lock(vdev);
    wlan_vdev_mlme_get_srg_partial_bssid_bit_map(vdev, (((&raw mut (partial_bssid_bit_map))) as *mut u64));
    wlan_vdev_obj_unlock(vdev);
    bit_map_0 = ((partial_bssid_bit_map) as u32);
    bit_map_1 = ((((partial_bssid_bit_map) >> (((32 as i32)) as u32))) as u32);
    status = wmi_unified_send_self_srg_partial_bssid_bitmap_set_cmd(wmi_handle, bit_map_0, bit_map_1, ((*(pdev)).pdev_objmgr).wlan_pdev_id);
    return status;
}

// source line 147
unsafe extern "C" fn spatial_reuse_send_pd_threshold(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut val: u32) -> u32 {
    let mut vdev_param: vdev_set_params = core::mem::zeroed::<vdev_set_params>();
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut sr_supported: bool = false;
    wmi_handle = lmac_get_pdev_wmi_handle(pdev);
    if (!(!(wmi_handle).is_null())) {
        return (((4 as i32)) as u32);
    }
    sr_supported = wmi_service_enabled(wmi_handle, (((205 as i32)) as u32));
    if sr_supported {
        qdf_mem_zero((((((&raw mut (vdev_param))) as *mut vdev_set_params)) as *mut core::ffi::c_void), (((12u64)) as u32));
        (vdev_param).vdev_id = ((vdev_id) as u32);
        (vdev_param).param_id = (((158 as i32)) as u32);
        (vdev_param).param_value = val;
        return wmi_unified_vdev_set_param_send(wmi_handle, (((&raw mut (vdev_param))) as *mut vdev_set_params));
    } else {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Target doesn't support SR operations\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 186
unsafe extern "C" fn spatial_reuse_set_sr_enable_disable(mut vdev: *mut wlan_objmgr_vdev, mut pdev: *mut wlan_objmgr_pdev, mut is_sr_enable: bool, mut srg_pd_threshold: i32, mut non_srg_pd_threshold: i32) -> u32 {
    let mut val: u32 = (0 as u32);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = (0 as u32);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((17 as i32)) as u32);
    }
    if is_sr_enable {
        wlan_mlme_update_sr_data(vdev, (((((&raw mut (val))) as *mut u32)) as *mut i32), srg_pd_threshold, non_srg_pd_threshold, is_sr_enable);
        wlan_vdev_obj_lock(vdev);
        wlan_vdev_mlme_set_he_spr_enabled(vdev, ((1 as i32)) != 0);
        wlan_vdev_obj_unlock(vdev);
    } else {
        wlan_vdev_obj_lock(vdev);
        wlan_vdev_mlme_set_he_spr_enabled(vdev, ((0 as i32)) != 0);
        wlan_vdev_obj_unlock(vdev);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"srp param val: %x, enable: %d\0".as_ptr()) as *const u8), val, ((is_sr_enable) as i32));
    if is_sr_enable {
        status = spatial_reuse_send_bss_color_bit_map(vdev, pdev);
        if ((status) != ((0 as u32))) {
            return status;
        }
        status = spatial_reuse_send_partial_bssid_bit_map(vdev, pdev);
        if ((status) != ((0 as u32))) {
            return status;
        }
    }
    status = spatial_reuse_send_pd_threshold(pdev, ((*(vdev)).vdev_objmgr).vdev_id, val);
    if ((status) != ((0 as u32))) {
        return status;
    }
    return status;
}

// source line 231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spatial_reuse_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) {
    ((*(tx_ops)).spatial_reuse_tx_ops).send_cfg = Some(spatial_reuse_send_cfg);
    ((*(tx_ops)).spatial_reuse_tx_ops).send_sr_prohibit_cfg = Some(spatial_reuse_send_sr_prohibit_cfg);
    ((*(tx_ops)).spatial_reuse_tx_ops).target_if_set_sr_enable_disable = Some(spatial_reuse_set_sr_enable_disable);
    ((*(tx_ops)).spatial_reuse_tx_ops).target_if_sr_update = Some(spatial_reuse_send_pd_threshold);
}

