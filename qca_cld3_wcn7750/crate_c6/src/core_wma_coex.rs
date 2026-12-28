// ===========================================================================
// LAYER 1: Module Core Logic — wma_coex
// Source: qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_coex.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 32
unsafe extern "C" fn wma_mws_coex_state_host_event_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut param_tlvs: *mut WMI_VDEV_GET_MWS_COEX_STATE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_GET_MWS_COEX_STATE_EVENTID_param_tlvs);
    let mut param_buf: *mut wmi_vdev_get_mws_coex_state_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_get_mws_coex_state_fixed_param);
    let mut coex_state: mws_coex_state = core::mem::zeroed::<mws_coex_state>();
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_mws_coex_state_host_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    param_tlvs = ((event) as *mut WMI_VDEV_GET_MWS_COEX_STATE_EVENTID_param_tlvs);
    if (!(!(param_tlvs).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid stats event\0".as_ptr()) as *const u8), ((b"wma_mws_coex_state_host_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = (*(param_tlvs)).fixed_param;
    if (((((!(!(param_buf).is_null()))) || ((!(!(mac).is_null()))))) || ((!((((*(mac)).sme).mws_coex_info_state_resp_callback).is_some())))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL mac ptr or HDD callback is null\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(param_buf).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL mws coes state event fixed param\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (coex_state).vdev_id = (*(param_buf)).vdev_id;
    (coex_state).coex_scheme_bitmap = (*(param_buf)).coex_scheme_bitmap;
    (coex_state).active_conflict_count = (*(param_buf)).active_conflict_count;
    (coex_state).potential_conflict_count = (*(param_buf)).potential_conflict_count;
    (coex_state).chavd_group0_bitmap = (*(param_buf)).chavd_group0_bitmap;
    (coex_state).chavd_group1_bitmap = (*(param_buf)).chavd_group1_bitmap;
    (coex_state).chavd_group2_bitmap = (*(param_buf)).chavd_group2_bitmap;
    (coex_state).chavd_group3_bitmap = (*(param_buf)).chavd_group3_bitmap;
    ((((*(mac)).sme).mws_coex_info_state_resp_callback).unwrap_unchecked())((((((&raw mut (coex_state))) as *mut mws_coex_state)) as *mut core::ffi::c_void), ((*(mac)).sme).mws_coex_info_ctx, (((1 as i32)) as u32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id = %u coex_scheme_bitmap = %u active_conflict_count = %u potential_conflict_count = %u chavd_group0_bitmap = %u chavd_group1_bitmap = %u chavd_group2_bitmap = %u chavd_group3_bitmap = %u\0".as_ptr()) as *const u8), (*(param_buf)).vdev_id, (*(param_buf)).coex_scheme_bitmap, (*(param_buf)).active_conflict_count, (*(param_buf)).potential_conflict_count, (*(param_buf)).chavd_group0_bitmap, (*(param_buf)).chavd_group1_bitmap, (*(param_buf)).chavd_group2_bitmap, (*(param_buf)).chavd_group3_bitmap);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 92
unsafe extern "C" fn wma_mws_coex_state_dpwb_event_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut param_tlvs: *mut WMI_VDEV_GET_MWS_COEX_DPWB_STATE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_GET_MWS_COEX_DPWB_STATE_EVENTID_param_tlvs);
    let mut param_buf: *mut wmi_vdev_get_mws_coex_dpwb_state_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_get_mws_coex_dpwb_state_fixed_param);
    let mut coex_dpwb: mws_coex_dpwb_state = core::mem::zeroed::<mws_coex_dpwb_state>();
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_mws_coex_state_dpwb_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    param_tlvs = ((event) as *mut WMI_VDEV_GET_MWS_COEX_DPWB_STATE_EVENTID_param_tlvs);
    if (!(!(param_tlvs).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid coex mws event\0".as_ptr()) as *const u8), ((b"wma_mws_coex_state_dpwb_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = (*(param_tlvs)).fixed_param;
    if (((((!(!(param_buf).is_null()))) || ((!(!(mac).is_null()))))) || ((!((((*(mac)).sme).mws_coex_info_state_resp_callback).is_some())))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL mac ptr or HDD callback is null\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL mws dpwb info event fixed param\0".as_ptr()) as *const u8), ((b"wma_mws_coex_state_dpwb_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (coex_dpwb).vdev_id = (*(param_buf)).vdev_id;
    (coex_dpwb).current_dpwb_state = (((*(param_buf)).current_dpwb_state) as i32);
    (coex_dpwb).pnp1_value = (*(param_buf)).pnp1_value;
    (coex_dpwb).lte_dutycycle = (*(param_buf)).lte_dutycycle;
    (coex_dpwb).sinr_wlan_on = (*(param_buf)).sinr_wlan_on;
    (coex_dpwb).sinr_wlan_off = (*(param_buf)).sinr_wlan_off;
    (coex_dpwb).bler_count = (*(param_buf)).bler_count;
    (coex_dpwb).block_count = (*(param_buf)).block_count;
    (coex_dpwb).wlan_rssi_level = (*(param_buf)).wlan_rssi_level;
    (coex_dpwb).wlan_rssi = (*(param_buf)).wlan_rssi;
    (coex_dpwb).is_tdm_running = (*(param_buf)).is_tdm_running;
    ((((*(mac)).sme).mws_coex_info_state_resp_callback).unwrap_unchecked())((((((&raw mut (coex_dpwb))) as *mut mws_coex_dpwb_state)) as *mut core::ffi::c_void), ((*(mac)).sme).mws_coex_info_ctx, (((2 as i32)) as u32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id = %u current_dpwb_state = %d pnp1_value = %d lte_dutycycle = %d sinr_wlan_on = %d sinr_wlan_off = %d bler_count = %u block_count = %u wlan_rssi_level = %u wlan_rssi = %d is_tdm_running = %u\0".as_ptr()) as *const u8), (*(param_buf)).vdev_id, (*(param_buf)).current_dpwb_state, (*(param_buf)).pnp1_value, (*(param_buf)).lte_dutycycle, (*(param_buf)).sinr_wlan_on, (*(param_buf)).sinr_wlan_off, (*(param_buf)).bler_count, (*(param_buf)).block_count, (*(param_buf)).wlan_rssi_level, (*(param_buf)).wlan_rssi, (*(param_buf)).is_tdm_running);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 153
unsafe extern "C" fn wma_mws_coex_tdm_event_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut param_tlvs: *mut WMI_VDEV_GET_MWS_COEX_TDM_STATE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_GET_MWS_COEX_TDM_STATE_EVENTID_param_tlvs);
    let mut param_buf: *mut wmi_vdev_get_mws_coex_tdm_state_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_get_mws_coex_tdm_state_fixed_param);
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_mws_coex_tdm_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    let mut coex_tdm: mws_coex_tdm_state = core::mem::zeroed::<mws_coex_tdm_state>();
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    param_tlvs = ((event) as *mut WMI_VDEV_GET_MWS_COEX_TDM_STATE_EVENTID_param_tlvs);
    if (!(!(param_tlvs).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MWS coex event\0".as_ptr()) as *const u8), ((b"wma_mws_coex_tdm_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = (*(param_tlvs)).fixed_param;
    if (((((!(!(param_buf).is_null()))) || ((!(!(mac).is_null()))))) || ((!((((*(mac)).sme).mws_coex_info_state_resp_callback).is_some())))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL mac ptr or HDD callback is null\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(param_buf).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL mws tdm info event fixed param\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (coex_tdm).vdev_id = (*(param_buf)).vdev_id;
    (coex_tdm).tdm_policy_bitmap = (*(param_buf)).tdm_policy_bitmap;
    (coex_tdm).tdm_sf_bitmap = (*(param_buf)).tdm_sf_bitmap;
    ((((*(mac)).sme).mws_coex_info_state_resp_callback).unwrap_unchecked())((((((&raw mut (coex_tdm))) as *mut mws_coex_tdm_state)) as *mut core::ffi::c_void), ((*(mac)).sme).mws_coex_info_ctx, (((3 as i32)) as u32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id = %u tdm_policy_bitmap = %u tdm_sf_bitmap = %u\0".as_ptr()) as *const u8), (*(param_buf)).vdev_id, (*(param_buf)).tdm_policy_bitmap, (*(param_buf)).tdm_sf_bitmap);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 203
unsafe extern "C" fn wma_mws_coex_idrx_event_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut param_tlvs: *mut WMI_VDEV_GET_MWS_COEX_IDRX_STATE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_GET_MWS_COEX_IDRX_STATE_EVENTID_param_tlvs);
    let mut param_buf: *mut wmi_vdev_get_mws_coex_idrx_state_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_get_mws_coex_idrx_state_fixed_param);
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_mws_coex_idrx_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    let mut coex_idrx: mws_coex_idrx_state = core::mem::zeroed::<mws_coex_idrx_state>();
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    param_tlvs = ((event) as *mut WMI_VDEV_GET_MWS_COEX_IDRX_STATE_EVENTID_param_tlvs);
    if (!(!(param_tlvs).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid stats event\0".as_ptr()) as *const u8), ((b"wma_mws_coex_idrx_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = (*(param_tlvs)).fixed_param;
    if (((((!(!(param_buf).is_null()))) || ((!(!(mac).is_null()))))) || ((!((((*(mac)).sme).mws_coex_info_state_resp_callback).is_some())))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL mac ptr or HDD callback is null\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(param_buf).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL MWS Coex event fixed param\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (coex_idrx).vdev_id = (*(param_buf)).vdev_id;
    (coex_idrx).sub0_techid = (*(param_buf)).sub0_techid;
    (coex_idrx).sub0_policy = (*(param_buf)).sub0_policy;
    (coex_idrx).sub0_is_link_critical = (*(param_buf)).sub0_is_link_critical;
    (coex_idrx).sub0_static_power = (*(param_buf)).sub0_static_power;
    (coex_idrx).sub0_rssi = (*(param_buf)).sub0_rssi;
    (coex_idrx).sub1_techid = (*(param_buf)).sub1_techid;
    (coex_idrx).sub1_policy = (*(param_buf)).sub1_policy;
    (coex_idrx).sub1_is_link_critical = (*(param_buf)).sub1_is_link_critical;
    (coex_idrx).sub1_static_power = (*(param_buf)).sub1_static_power;
    (coex_idrx).sub1_rssi = (*(param_buf)).sub1_rssi;
    ((((*(mac)).sme).mws_coex_info_state_resp_callback).unwrap_unchecked())((((((&raw mut (coex_idrx))) as *mut mws_coex_idrx_state)) as *mut core::ffi::c_void), ((*(mac)).sme).mws_coex_info_ctx, (((4 as i32)) as u32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id = %u sub0_techid = %u sub0_policy = %u sub0_is_link_critical = %u sub0_static_power = %u sub0_rssi = %d sub1_techid = %d  sub1_policy = %d sub1_is_link_critical = %d sub1_static_power = %u sub1_rssi= %d\0".as_ptr()) as *const u8), (*(param_buf)).vdev_id, (*(param_buf)).sub0_techid, (*(param_buf)).sub0_policy, (*(param_buf)).sub0_is_link_critical, (*(param_buf)).sub0_static_power, (*(param_buf)).sub0_rssi, (*(param_buf)).sub1_techid, (*(param_buf)).sub1_policy, (*(param_buf)).sub1_is_link_critical, (*(param_buf)).sub1_static_power, (*(param_buf)).sub1_rssi);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"EXIT\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 265
unsafe extern "C" fn wma_mws_coex_antenna_sharing_event_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut param_tlvs: *mut WMI_VDEV_GET_MWS_COEX_ANTENNA_SHARING_STATE_EVENTID_param_tlvs = ((event) as *mut WMI_VDEV_GET_MWS_COEX_ANTENNA_SHARING_STATE_EVENTID_param_tlvs);
    let mut param_buf: *mut wmi_vdev_get_mws_coex_antenna_sharing_state_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_get_mws_coex_antenna_sharing_state_fixed_param);
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_mws_coex_antenna_sharing_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    let mut antenna_sharing: *mut mws_antenna_sharing_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mws_antenna_sharing_info);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    if (!(!(param_tlvs).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid stats event\0".as_ptr()) as *const u8), ((b"wma_mws_coex_antenna_sharing_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = (*(param_tlvs)).fixed_param;
    if (((((!(!(param_buf).is_null()))) || ((!(!(mac).is_null()))))) || ((!((((*(mac)).sme).mws_coex_info_state_resp_callback).is_some())))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL mac ptr or HDD callback is null\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(param_buf).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL MWS event fixed param\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    antenna_sharing = ((__qdf_mem_malloc((56u64), ((b"wma_mws_coex_antenna_sharing_event_handler\0".as_ptr()) as *const u8), (((293 as i32)) as u32))) as *mut mws_antenna_sharing_info);
    if (!(!(antenna_sharing).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(antenna_sharing)).vdev_id = (*(param_buf)).vdev_id;
    (*(antenna_sharing)).coex_flags = (*(param_buf)).coex_flags;
    (*(antenna_sharing)).coex_config = (*(param_buf)).coex_config;
    (*(antenna_sharing)).tx_chain_mask = (*(param_buf)).tx_chain_mask;
    (*(antenna_sharing)).rx_chain_mask = (*(param_buf)).rx_chain_mask;
    (*(antenna_sharing)).rx_nss = (*(param_buf)).rx_nss;
    (*(antenna_sharing)).force_mrc = (*(param_buf)).force_mrc;
    (*(antenna_sharing)).rssi_type = (*(param_buf)).rssi_type;
    (*(antenna_sharing)).chain0_rssi = (*(param_buf)).chain0_rssi;
    (*(antenna_sharing)).chain1_rssi = (*(param_buf)).chain1_rssi;
    (*(antenna_sharing)).combined_rssi = (*(param_buf)).combined_rssi;
    (*(antenna_sharing)).imbalance = (*(param_buf)).imbalance;
    (*(antenna_sharing)).mrc_threshold = (*(param_buf)).mrc_threshold;
    (*(antenna_sharing)).grant_duration = (*(param_buf)).grant_duration;
    ((((*(mac)).sme).mws_coex_info_state_resp_callback).unwrap_unchecked())(((antenna_sharing) as *mut core::ffi::c_void), ((*(mac)).sme).mws_coex_info_ctx, (((5 as i32)) as u32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id = %u coex_flags = %u coex_config = %u tx_chain_mask = %u rx_chain_mask = %u rx_nss = %u force_mrc = %u rssi_type = %u chain0_rssi = %d chain1_rssi = %d chain0_rssi = %d imbalance = %u mrc_threshold = %d grant_duration = %u\0".as_ptr()) as *const u8), (*(param_buf)).vdev_id, (*(param_buf)).coex_flags, (*(param_buf)).coex_config, (*(param_buf)).tx_chain_mask, (*(param_buf)).rx_chain_mask, (*(param_buf)).rx_nss, (*(param_buf)).force_mrc, (*(param_buf)).rssi_type, (*(param_buf)).chain0_rssi, (*(param_buf)).chain1_rssi, (*(param_buf)).combined_rssi, (*(param_buf)).imbalance, (*(param_buf)).mrc_threshold, (*(param_buf)).grant_duration);
    __qdf_mem_free(((antenna_sharing) as *mut core::ffi::c_void));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"EXIT\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_mws_coex_info_req(mut wma_handle: *mut t_wma_handle, mut req: *mut sir_get_mws_coex_info) {
    let mut status: u32 = wmi_unified_send_mws_coex_req_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (*(req)).vdev_id, (*(req)).cmd_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send mws coex info\0".as_ptr()) as *const u8), ((b"wma_get_mws_coex_info_req\0".as_ptr()) as *const u8));
    }
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_register_mws_coex_events(mut wma_handle: *mut t_wma_handle) {
    if (__wma_validate_handle(wma_handle, ((b"wma_register_mws_coex_events\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((211 as i32)) as u32), Some(wma_mws_coex_state_host_event_handler), (((2 as i32)) as u8));
    wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((212 as i32)) as u32), Some(wma_mws_coex_state_dpwb_event_handler), (((2 as i32)) as u8));
    wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((213 as i32)) as u32), Some(wma_mws_coex_tdm_event_handler), (((2 as i32)) as u8));
    wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((214 as i32)) as u32), Some(wma_mws_coex_idrx_event_handler), (((2 as i32)) as u8));
    wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((215 as i32)) as u32), Some(wma_mws_coex_antenna_sharing_event_handler), (((2 as i32)) as u8));
}

