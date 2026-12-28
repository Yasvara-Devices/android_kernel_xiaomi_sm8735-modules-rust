// ===========================================================================
// LAYER 1: Module Core Logic — wma_power
// Source: qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_power.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 65
unsafe extern "C" fn wma_unified_modem_power_state(mut wmi_handle: *mut wmi_unified, mut param_value: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cmd: *mut wmi_modem_power_state_cmd_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_modem_power_state_cmd_param);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u16 = (((8u64)) as u16);
    buf = wmi_buf_alloc_fl(wmi_handle, ((len) as u32), ((b"wma_unified_modem_power_state\0".as_ptr()) as *const u8), (((72 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as u32);
    }
    cmd = ((qdf_nbuf_data(buf)) as *mut wmi_modem_power_state_cmd_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (17104900 as u32);
    (*(cmd)).modem_power_state = param_value;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Setting cmd->modem_power_state = %u\0".as_ptr()) as *const u8), param_value);
    status = wmi_unified_cmd_send_fl(wmi_handle, buf, ((len) as u32), (((167937 as i32)) as u32), ((b"wma_unified_modem_power_state\0".as_ptr()) as *const u8), (((84 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
    }
    return status;
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_unified_set_sta_ps_param(mut wmi_handle: *mut wmi_unified, mut vdev_id: u32, mut param: u32, mut value: u32) -> u32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut sta_ps_param: sta_ps_params = { let mut __init: sta_ps_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_unified_set_sta_ps_param\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!(wma_is_vdev_valid(vdev_id))) {
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Set Sta Ps param vdevId %d Param %d val %d\0".as_ptr()) as *const u8), vdev_id, param, value);
    iface = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    (sta_ps_param).vdev_id = vdev_id;
    (sta_ps_param).param_id = param;
    (sta_ps_param).value = value;
    status = wmi_unified_sta_ps_cmd_send(wmi_handle, (((&raw mut (sta_ps_param))) as *mut sta_ps_params));
    if (((0 as u32)) != (status)) {
        return status;
    }
    return status;
}

// source line 139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_ap_peer_uapsd(mut wma: *mut t_wma_handle, mut vdev_id: u32, mut peer_addr: *mut u8, mut uapsd_value: u8, mut max_sp: u8) -> u32 {
    let mut uapsd: u32 = (0 as u32);
    let mut max_sp_len: u32 = (0 as u32);
    let mut ret: u32 = 0 as u32;
    let mut param: ap_ps_params = { let mut __init: ap_ps_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    if (((((uapsd_value) as i32)) & ((1 as i32)))) != 0 {
        { let __old = uapsd; let __nv = (__old | ((((192 as i32)) as u32))); uapsd = __nv; __nv };
    }
    if (((((uapsd_value) as i32)) & ((2 as i32)))) != 0 {
        { let __old = uapsd; let __nv = (__old | ((((48 as i32)) as u32))); uapsd = __nv; __nv };
    }
    if (((((uapsd_value) as i32)) & ((4 as i32)))) != 0 {
        { let __old = uapsd; let __nv = (__old | ((((12 as i32)) as u32))); uapsd = __nv; __nv };
    }
    if (((((uapsd_value) as i32)) & ((8 as i32)))) != 0 {
        { let __old = uapsd; let __nv = (__old | ((((3 as i32)) as u32))); uapsd = __nv; __nv };
    }
    match ((((max_sp) as i32)) as i128) {
        2 => '__kf_sw_1: {
            max_sp_len = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            max_sp_len = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            max_sp_len = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            max_sp_len = (0 as u32);
            break '__kf_sw_1;
        },
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Set WMI_AP_PS_PEER_PARAM_UAPSD 0x%x for %pM\0".as_ptr()) as *const u8), uapsd, peer_addr);
    (param).vdev_id = vdev_id;
    (param).param = (0 as u32);
    (param).value = uapsd;
    ret = wmi_unified_ap_ps_cmd_send((((*(wma)).wmi_handle) as *mut wmi_unified), peer_addr, (((&raw mut (param))) as *mut ap_ps_params));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set WMI_AP_PS_PEER_PARAM_UAPSD for %pM\0".as_ptr()) as *const u8), ((b"wma_set_ap_peer_uapsd\0".as_ptr()) as *const u8), peer_addr);
        return ret;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Set WMI_AP_PS_PEER_PARAM_MAX_SP 0x%x for %pM\0".as_ptr()) as *const u8), max_sp_len, peer_addr);
    (param).vdev_id = vdev_id;
    (param).param = (((1 as i32)) as u32);
    (param).value = max_sp_len;
    ret = wmi_unified_ap_ps_cmd_send((((*(wma)).wmi_handle) as *mut wmi_unified), peer_addr, (((&raw mut (param))) as *mut ap_ps_params));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set WMI_AP_PS_PEER_PARAM_MAX_SP for %pM\0".as_ptr()) as *const u8), ((b"wma_set_ap_peer_uapsd\0".as_ptr()) as *const u8), peer_addr);
        return ret;
    }
    return (0 as u32);
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_edca_params_for_ac(mut edca_param: *mut sSirMacEdcaParamRecord, mut wmm_param: *mut wmi_host_wme_vparams, mut ac: i32, mut mu_edca_param: bool, mut debug_str: *mut u8, mut debug_str_size: u32, mut len: *mut u32) {
    (*(wmm_param)).cwmin = (((((((1 as i32)) << ((((sSirMacCW::__bf_get_min((((&raw mut (*(edca_param)).cw)) as *const sSirMacCW))) as i32)) as u32))).wrapping_sub((1 as i32)))) as u32);
    (*(wmm_param)).cwmax = (((((((1 as i32)) << ((((sSirMacCW::__bf_get_max((((&raw mut (*(edca_param)).cw)) as *const sSirMacCW))) as i32)) as u32))).wrapping_sub((1 as i32)))) as u32);
    (*(wmm_param)).aifs = ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut (*(edca_param)).aci)) as *const sSirMacAciAifsn))) as u32);
    if mu_edca_param {
        (*(wmm_param)).mu_edca_timer = ((core::ptr::read_unaligned(((&raw mut (*(edca_param)).mu_edca_timer)) as *const u16)) as u32);
    } else {
        wmi_host_wme_vparams::__fld_set_txoplimit(((wmm_param) as *mut wmi_host_wme_vparams), ((sSirMacEdcaParamRecord::__fld_get_txoplimit(((edca_param) as *const sSirMacEdcaParamRecord))) as u32));
    }
    (*(wmm_param)).acm = ((sSirMacAciAifsn::__bf_get_acm((((&raw mut (*(edca_param)).aci)) as *const sSirMacAciAifsn))) as u32);
    (*(wmm_param)).noackpolicy = ((core::ptr::read_unaligned(((&raw mut (*(edca_param)).no_ack)) as *const u8)) as u32);
    { let __lp = (len) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((scnprintf((debug_str).wrapping_offset(((*(len))) as isize), ((((debug_str_size).wrapping_sub((*(len))))) as u64), ((b"AC[%d]: AIFS %d Min %d Max %d %s %d ACM %d NOACK %d, \0".as_ptr()) as *const u8), ac, (*(wmm_param)).aifs, (*(wmm_param)).cwmin, (*(wmm_param)).cwmax, (if (((mu_edca_param) as i32)) != 0 { ((b"MU_EDCA TIMER\0".as_ptr()) as *mut u8) } else { ((b"TXOP\0".as_ptr()) as *mut u8) }), (if (((mu_edca_param) as i32)) != 0 { (*(wmm_param)).mu_edca_timer } else { wmi_host_wme_vparams::__fld_get_txoplimit(((wmm_param) as *const wmi_host_wme_vparams)) }), (*(wmm_param)).acm, (*(wmm_param)).noackpolicy)) as u32)); *__lp = __nv; __nv };
}

// source line 258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_tx_power(mut handle: *mut core::ffi::c_void, mut tx_pwr_params: *mut sMaxTxPowerParams) {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut vdev_id: u8 = 0 as u8;
    let mut ret: u32 = 0 as u32;
    let mut max_reg_power: i8 = 0 as i8;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    '__lbl_end: {
        wma_handle = ((handle) as *mut t_wma_handle);
        ret = (((16 as i32)) as u32);
        if (((((*(tx_pwr_params)).dev_mode) == ((((1 as i32)) as u32)))) || ((((*(tx_pwr_params)).dev_mode) == ((((3 as i32)) as u32))))) {
            ret = wma_find_vdev_id_by_addr(wma_handle, (((&raw mut ((*(tx_pwr_params)).bssId).bytes)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8));
        } else {
            ret = wma_find_vdev_id_by_bssid(wma_handle, (((&raw mut ((*(tx_pwr_params)).bssId).bytes)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8));
        }
        if (ret) != 0 {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id is invalid for %pM\0".as_ptr()) as *const u8), ((b"wma_set_tx_power\0".as_ptr()) as *const u8), (((&raw mut ((*(tx_pwr_params)).bssId).bytes)) as *mut u8));
            __qdf_mem_free(((tx_pwr_params) as *mut core::ffi::c_void));
            return;
        }
        if (!(wma_is_vdev_up(vdev_id))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id %d is not up for %pM\0".as_ptr()) as *const u8), ((b"wma_set_tx_power\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((&raw mut ((*(tx_pwr_params)).bssId).bytes)) as *mut u8));
            __qdf_mem_free(((tx_pwr_params) as *mut core::ffi::c_void));
            return;
        }
        iface = (((((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
        if (((((*(tx_pwr_params)).power) as i32)) == ((0 as i32))) {
            mlme_set_tx_power((*(iface)).vdev, (*(tx_pwr_params)).power);
            ret = (0 as u32);
            break '__lbl_end;
        }
        max_reg_power = mlme_get_max_reg_power((*(iface)).vdev);
        if ((((max_reg_power) as i32)) != ((0 as i32))) {
            if (((((*(tx_pwr_params)).power) as i32)) > (((max_reg_power) as i32))) {
                (*(tx_pwr_params)).power = max_reg_power;
            }
        }
        if ((((mlme_get_tx_power((*(iface)).vdev)) as i32)) != ((((*(tx_pwr_params)).power) as i32))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"TXP[W][set_tx_pwr]: %d\0".as_ptr()) as *const u8), (((*(tx_pwr_params)).power) as i32));
            ret = wma_vdev_set_param((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((56 as i32)) as u32), (((*(tx_pwr_params)).power) as u32));
            if ((ret) == ((0 as u32))) {
                mlme_set_tx_power((*(iface)).vdev, (*(tx_pwr_params)).power);
            }
        } else {
            ret = (0 as u32);
        }
    } // label: end
    __qdf_mem_free(((tx_pwr_params) as *mut core::ffi::c_void));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set vdev param wmi_vdev_param_tx_pwrlimit\0".as_ptr()) as *const u8), ((b"wma_set_tx_power\0".as_ptr()) as *const u8));
    }
}

// source line 335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_max_tx_power(mut handle: *mut core::ffi::c_void, mut tx_pwr_params: *mut sMaxTxPowerParams) {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut vdev_id: u8 = 0 as u8;
    let mut ret: u32 = (((16 as i32)) as u32);
    let mut max_reg_power: i8 = 0 as i8;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut max_tx_power: i8 = 0 as i8;
    let mut channel: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut ch_freq: u16 = 0 as u16;
    if (((((*(tx_pwr_params)).dev_mode) == ((((1 as i32)) as u32)))) || ((((*(tx_pwr_params)).dev_mode) == ((((3 as i32)) as u32))))) {
        ret = wma_find_vdev_id_by_addr(wma_handle, (((&raw mut ((*(tx_pwr_params)).bssId).bytes)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8));
    } else {
        ret = wma_find_vdev_id_by_bssid(wma_handle, (((&raw mut ((*(tx_pwr_params)).bssId).bytes)) as *mut u8), (((&raw mut (vdev_id))) as *mut u8));
    }
    if (ret) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id is invalid for %pM\0".as_ptr()) as *const u8), ((b"wma_set_max_tx_power\0".as_ptr()) as *const u8), (((&raw mut ((*(tx_pwr_params)).bssId).bytes)) as *mut u8));
        __qdf_mem_free(((tx_pwr_params) as *mut core::ffi::c_void));
        return;
    }
    if (!(wma_is_vdev_up(vdev_id))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id %d is not up\0".as_ptr()) as *const u8), ((b"wma_set_max_tx_power\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        __qdf_mem_free(((tx_pwr_params) as *mut core::ffi::c_void));
        return;
    }
    iface = (((((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    channel = wlan_vdev_get_active_channel((*(iface)).vdev);
    if !(channel).is_null() {
        ch_freq = (*(channel)).ch_freq;
    } else {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get active channel\0".as_ptr()) as *const u8), ((b"wma_set_max_tx_power\0".as_ptr()) as *const u8));
        __qdf_mem_free(((tx_pwr_params) as *mut core::ffi::c_void));
        return;
    }
    max_reg_power = ((wlan_reg_get_channel_reg_power_for_freq((*((*(wma_handle)).mac_context)).pdev, ((ch_freq) as u32))) as i8);
    if (((((*(tx_pwr_params)).power) as i32)) == ((0 as i32))) {
        max_tx_power = max_reg_power;
    } else {
        max_tx_power = (((if (((((*(tx_pwr_params)).power) as i32)) < (((max_reg_power) as i32))) { (((*(tx_pwr_params)).power) as i32) } else { ((max_reg_power) as i32) })) as i8);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"TXP[W][set_max_pwr_req]: %d\0".as_ptr()) as *const u8), ((max_tx_power) as i32));
    ret = wma_vdev_set_param((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((56 as i32)) as u32), ((max_tx_power) as u32));
    if ((ret) == ((0 as u32))) {
        mlme_set_tx_power((*(iface)).vdev, max_tx_power);
    }
    __qdf_mem_free(((tx_pwr_params) as *mut core::ffi::c_void));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set vdev param wmi_vdev_param_tx_pwrlimit\0".as_ptr()) as *const u8), ((b"wma_set_max_tx_power\0".as_ptr()) as *const u8));
    }
}

// source line 411
unsafe extern "C" fn wmi_unified_set_sta_ps(mut wmi_handle: *mut wmi_unified, mut vdev_id: u32, mut val: u8) -> u32 {
    let mut ret: u32 = wmi_unified_set_sta_ps_mode(wmi_handle, vdev_id, val);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set Mimo PS ret = %d\0".as_ptr()) as *const u8), ((b"wmi_unified_set_sta_ps\0".as_ptr()) as *const u8), ret);
    }
    return (0 as u32);
}

// source line 430
#[inline(always)]
unsafe extern "C" fn wma_get_uapsd_mask(mut uapsd_params: *mut sUapsd_Params) -> u32 {
    let mut uapsd_val: u32 = (0 as u32);
    if (sUapsd_Params::__bf_get_beDeliveryEnabled(((uapsd_params) as *const sUapsd_Params))) != 0 {
        { let __old = uapsd_val; let __nv = (__old | ((((1 as i32)) as u32))); uapsd_val = __nv; __nv };
    }
    if (sUapsd_Params::__bf_get_beTriggerEnabled(((uapsd_params) as *const sUapsd_Params))) != 0 {
        { let __old = uapsd_val; let __nv = (__old | ((((2 as i32)) as u32))); uapsd_val = __nv; __nv };
    }
    if (sUapsd_Params::__bf_get_bkDeliveryEnabled(((uapsd_params) as *const sUapsd_Params))) != 0 {
        { let __old = uapsd_val; let __nv = (__old | ((((4 as i32)) as u32))); uapsd_val = __nv; __nv };
    }
    if (sUapsd_Params::__bf_get_bkTriggerEnabled(((uapsd_params) as *const sUapsd_Params))) != 0 {
        { let __old = uapsd_val; let __nv = (__old | ((((8 as i32)) as u32))); uapsd_val = __nv; __nv };
    }
    if (sUapsd_Params::__bf_get_viDeliveryEnabled(((uapsd_params) as *const sUapsd_Params))) != 0 {
        { let __old = uapsd_val; let __nv = (__old | ((((16 as i32)) as u32))); uapsd_val = __nv; __nv };
    }
    if (sUapsd_Params::__bf_get_viTriggerEnabled(((uapsd_params) as *const sUapsd_Params))) != 0 {
        { let __old = uapsd_val; let __nv = (__old | ((((32 as i32)) as u32))); uapsd_val = __nv; __nv };
    }
    if (sUapsd_Params::__bf_get_voDeliveryEnabled(((uapsd_params) as *const sUapsd_Params))) != 0 {
        { let __old = uapsd_val; let __nv = (__old | ((((64 as i32)) as u32))); uapsd_val = __nv; __nv };
    }
    if (sUapsd_Params::__bf_get_voTriggerEnabled(((uapsd_params) as *const sUapsd_Params))) != 0 {
        { let __old = uapsd_val; let __nv = (__old | ((((128 as i32)) as u32))); uapsd_val = __nv; __nv };
    }
    return uapsd_val;
}

// source line 471
unsafe extern "C" fn wma_set_force_sleep(mut wma: *mut t_wma_handle, mut vdev_id: u32, mut enable: u8, mut ps_params: *mut wma_ps_params, mut enable_ps: bool) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_set_force_sleep\0".as_ptr()) as *const u8))) as *mut mac_context);
    let mut rx_wake_policy: u32 = 0 as u32;
    let mut tx_wake_threshold: u32 = 0 as u32;
    let mut pspoll_count: u32 = 0 as u32;
    let mut psmode: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut listen_interval: u32 = (0 as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Set Force Sleep vdevId %d val %d\0".as_ptr()) as *const u8), vdev_id, ((enable) as i32));
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get PE context\0".as_ptr()) as *const u8), ((b"wma_set_force_sleep\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    if (enable) != 0 {
        rx_wake_policy = (((1 as i32)) as u32);
        tx_wake_threshold = (0 as u32);
        if (ucfg_pmo_get_max_ps_poll((*(mac)).psoc)) != 0 {
            pspoll_count = ((ucfg_pmo_get_max_ps_poll((*(mac)).psoc)) as u32);
        } else {
            pspoll_count = (((1 as i32)) as u32);
        }
        psmode = (((1 as i32)) as u32);
    } else {
        if (ucfg_pmo_get_max_ps_poll((*(mac)).psoc)) != 0 {
            rx_wake_policy = (((1 as i32)) as u32);
            pspoll_count = ((ucfg_pmo_get_max_ps_poll((*(mac)).psoc)) as u32);
            tx_wake_threshold = (0 as u32);
        } else {
            rx_wake_policy = (0 as u32);
            pspoll_count = (0 as u32);
            tx_wake_threshold = (((1 as i32)) as u32);
        }
        psmode = (((1 as i32)) as u32);
    }
    ret = wma_unified_set_sta_ps_param((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, (((6 as i32)) as u32), (*(ps_params)).opm_mode);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s(%d) Power Failed vdevId %d\0".as_ptr()) as *const u8), ((b"wma_set_force_sleep\0".as_ptr()) as *const u8), (if ((*(ps_params)).opm_mode) != 0 { ((b"Enable\0".as_ptr()) as *mut u8) } else { ((b"Disable\0".as_ptr()) as *mut u8) }), (*(ps_params)).opm_mode, vdev_id);
        return ret;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Power %s(%d) vdevId %d\0".as_ptr()) as *const u8), (if ((*(ps_params)).opm_mode) != 0 { ((b"Enabled\0".as_ptr()) as *mut u8) } else { ((b"Disabled\0".as_ptr()) as *mut u8) }), (*(ps_params)).opm_mode, vdev_id);
    ret = wma_unified_set_sta_ps_param((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, (((3 as i32)) as u32), (((*(ps_params)).ps_ito) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Setting Tx/Rx InActivity Failed vdevId %d InAct %d\0".as_ptr()) as *const u8), ((b"wma_set_force_sleep\0".as_ptr()) as *const u8), vdev_id, (((*(ps_params)).ps_ito) as i32));
        return ret;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Set Tx/Rx InActivity vdevId %d InAct %d\0".as_ptr()) as *const u8), vdev_id, (((*(ps_params)).ps_ito) as i32));
    ret = wma_unified_set_sta_ps_param((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, (((13 as i32)) as u32), (((*(ps_params)).ps_opm_level) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Setting opm level Failed vdevId %d InAct %d\0".as_ptr()) as *const u8), ((b"wma_set_force_sleep\0".as_ptr()) as *const u8), vdev_id, (((*(ps_params)).ps_opm_level) as i32));
        return ret;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Set opm level vdevId %d InAct %d\0".as_ptr()) as *const u8), vdev_id, (((*(ps_params)).ps_opm_level) as i32));
    ret = wma_unified_set_sta_ps_param((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, (((12 as i32)) as u32), (((*(ps_params)).spec_wake) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Setting Spec wake Failed vdevId %d InAct %d\0".as_ptr()) as *const u8), ((b"wma_set_force_sleep\0".as_ptr()) as *const u8), vdev_id, (((*(ps_params)).spec_wake) as i32));
        return ret;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Set Spec wake vdevId %d InAct %d\0".as_ptr()) as *const u8), vdev_id, (((*(ps_params)).spec_wake) as i32));
    ret = wma_unified_set_sta_ps_param((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, (0 as u32), rx_wake_policy);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Setting wake policy Failed vdevId %d\0".as_ptr()) as *const u8), ((b"wma_set_force_sleep\0".as_ptr()) as *const u8), vdev_id);
        return ret;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Setting wake policy to %d vdevId %d\0".as_ptr()) as *const u8), rx_wake_policy, vdev_id);
    ret = wma_unified_set_sta_ps_param((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, (((1 as i32)) as u32), tx_wake_threshold);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Setting TxWake Threshold vdevId %d\0".as_ptr()) as *const u8), ((b"wma_set_force_sleep\0".as_ptr()) as *const u8), vdev_id);
        return ret;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Setting TxWake Threshold to %d vdevId %d\0".as_ptr()) as *const u8), tx_wake_threshold, vdev_id);
    ret = wma_unified_set_sta_ps_param((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, (((2 as i32)) as u32), pspoll_count);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set Ps Poll Count Failed vdevId %d ps poll cnt %d\0".as_ptr()) as *const u8), ((b"wma_set_force_sleep\0".as_ptr()) as *const u8), vdev_id, pspoll_count);
        return ret;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Set Ps Poll Count vdevId %d ps poll cnt %d\0".as_ptr()) as *const u8), vdev_id, pspoll_count);
    if enable_ps {
        ret = wmi_unified_set_sta_ps((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, (((1 as i32)) as u8));
        if (((0 as u32)) != (ret)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Enable Sta Mode Ps Failed vdevId %d\0".as_ptr()) as *const u8), ((b"wma_set_force_sleep\0".as_ptr()) as *const u8), vdev_id);
            return ret;
        }
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(mac)).psoc, ((vdev_id) as u8), (((8 as i32)) as u32));
    if !(vdev).is_null() {
        ret = wlan_pmo_get_listen_interval(vdev, (((&raw mut (listen_interval))) as *mut u32));
        wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
    }
    if (((!((listen_interval) != 0))) || ((((0 as u32)) != (ret)))) {
        listen_interval = ((((*((*(mac)).mlme_cfg)).sap_cfg).listen_interval) as u32);
        ret = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, (((4 as i32)) as u32), listen_interval);
    }
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to Set Listen Interval vdevId %d\0".as_ptr()) as *const u8), ((b"wma_set_force_sleep\0".as_ptr()) as *const u8), vdev_id);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Set Listen Interval vdevId %d Listen Intv %d\0".as_ptr()) as *const u8), vdev_id, listen_interval);
    return (0 as u32);
}

// source line 651
unsafe extern "C" fn wma_wlan_pmo_get_ps_params(mut vdev: *mut wlan_objmgr_vdev, mut ps_params: *mut wma_ps_params) -> u32 {
    let mut pmo_ps_param: pmo_ps_params = { let mut __init: pmo_ps_params = core::mem::zeroed();
__init.opm_mode = (0 as u32);
__init };
    let mut status: u32 = wlan_pmo_get_ps_params(vdev, (((&raw mut (pmo_ps_param))) as *mut pmo_ps_params));
    if (((0 as u32)) != (status)) {
        return status;
    }
    match (((pmo_ps_param).opm_mode) as i128) {
        0 => '__kf_sw_1: {
            (*(ps_params)).opm_mode = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(ps_params)).opm_mode = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(ps_params)).opm_mode = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(ps_params)).opm_mode = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid opm_mode:%d\0".as_ptr()) as *const u8), ((b"wma_wlan_pmo_get_ps_params\0".as_ptr()) as *const u8), (pmo_ps_param).opm_mode);
            return (((4 as i32)) as u32);
        },
    }
    (*(ps_params)).ps_ito = (pmo_ps_param).ps_ito;
    (*(ps_params)).ps_opm_level = (pmo_ps_param).ps_opm_level;
    (*(ps_params)).spec_wake = (pmo_ps_param).spec_wake;
    return status;
}

// source line 685
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_enable_sta_ps_mode(mut ps_req: *mut sEnablePsParams) {
    let mut vdev_id: u32 = (*(ps_req)).sessionid;
    let mut ret: u32 = 0 as u32;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut ps_params: wma_ps_params = { let mut __init: wma_ps_params = core::mem::zeroed();
__init.opm_mode = (0 as u32);
__init };
    wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_enable_sta_ps_mode\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return;
    }
    iface = (((((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    if (((!(!(iface).is_null()))) || ((!(!((*(iface)).vdev).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_enable_sta_ps_mode\0".as_ptr()) as *const u8), vdev_id);
        return;
    }
    ret = wma_wlan_pmo_get_ps_params((*(iface)).vdev, (((&raw mut (ps_params))) as *mut wma_ps_params));
    if (((0 as u32)) != (ret)) {
        return;
    }
    if (((0 as u32)) == ((*(ps_req)).psSetting)) {
        if ((((ps_params).opm_mode) != 0) && (((*(iface)).uapsd_cached_val) != 0)) {
            (ps_params).opm_mode = (0 as u32);
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Advanced power save is disabled\0".as_ptr()) as *const u8));
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Enable Sta Mode Ps vdevId %d\0".as_ptr()) as *const u8), vdev_id);
        ret = wma_unified_set_sta_ps_param((((*(wma_handle)).wmi_handle) as *mut wmi_unified), vdev_id, (((4 as i32)) as u32), (0 as u32));
        if (((0 as u32)) != (ret)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set Uapsd param 0 Failed vdevId %d\0".as_ptr()) as *const u8), ((b"wma_enable_sta_ps_mode\0".as_ptr()) as *const u8), vdev_id);
            return;
        }
        ret = wma_set_force_sleep(wma_handle, vdev_id, (0 as u8), (((&raw mut (ps_params))) as *mut wma_ps_params), ((1 as i32)) != 0);
        if (((0 as u32)) != (ret)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Enable Sta Ps Failed vdevId %d\0".as_ptr()) as *const u8), ((b"wma_enable_sta_ps_mode\0".as_ptr()) as *const u8), vdev_id);
            return;
        }
    } else {
        if (((((1 as i32)) as u32)) == ((*(ps_req)).psSetting)) {
            let mut uapsd_val: u32 = (0 as u32);
            uapsd_val = wma_get_uapsd_mask((((&raw mut (*(ps_req)).uapsdParams)) as *mut sUapsd_Params));
            if ((uapsd_val) != ((*(iface)).uapsd_cached_val)) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Enable Uapsd vdevId %d Mask %d\0".as_ptr()) as *const u8), vdev_id, uapsd_val);
                ret = wma_unified_set_sta_ps_param((((*(wma_handle)).wmi_handle) as *mut wmi_unified), vdev_id, (((4 as i32)) as u32), uapsd_val);
                if (((0 as u32)) != (ret)) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Enable Uapsd Failed vdevId %d\0".as_ptr()) as *const u8), ((b"wma_enable_sta_ps_mode\0".as_ptr()) as *const u8), vdev_id);
                    return;
                }
                (*(iface)).uapsd_cached_val = uapsd_val;
            } else {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Already Uapsd Enabled vdevId %d Mask %d\0".as_ptr()) as *const u8), vdev_id, uapsd_val);
            }
            if (((!((!(((ps_params).opm_mode) != 0))))) && ((!((!(((*(iface)).uapsd_cached_val) != 0)))))) {
                (ps_params).opm_mode = (0 as u32);
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Qpower is disabled\0".as_ptr()) as *const u8));
            }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Enable Forced Sleep vdevId %d\0".as_ptr()) as *const u8), vdev_id);
            ret = wma_set_force_sleep(wma_handle, vdev_id, (((1 as i32)) as u8), (((&raw mut (ps_params))) as *mut wma_ps_params), ((1 as i32)) != 0);
            if (((0 as u32)) != (ret)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Enable Forced Sleep Failed vdevId %d\0".as_ptr()) as *const u8), ((b"wma_enable_sta_ps_mode\0".as_ptr()) as *const u8), vdev_id);
                return;
            }
        }
    }
    if ((*(wma_handle)).ito_repeat_count) != 0 {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Set ITO count to %d for vdevId %d\0".as_ptr()) as *const u8), (((*(wma_handle)).ito_repeat_count) as i32), vdev_id);
        ret = wma_unified_set_sta_ps_param((((*(wma_handle)).wmi_handle) as *mut wmi_unified), vdev_id, (((10 as i32)) as u32), (((*(wma_handle)).ito_repeat_count) as u32));
        if (((0 as u32)) != (ret)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set ITO count failed vdevId %d Error %d\0".as_ptr()) as *const u8), ((b"wma_enable_sta_ps_mode\0".as_ptr()) as *const u8), vdev_id, ret);
            return;
        }
    }
    (*(iface)).in_bmps = ((1 as i32)) != 0;
}

// source line 793
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_disable_sta_ps_mode(mut ps_req: *mut sDisablePsParams) {
    let mut ret: u32 = 0 as u32;
    let mut vdev_id: u32 = (*(ps_req)).sessionid;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_disable_sta_ps_mode\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return;
    }
    iface = (((((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Disable Sta Mode Ps vdevId %d\0".as_ptr()) as *const u8), vdev_id);
    ret = wmi_unified_set_sta_ps((((*(wma_handle)).wmi_handle) as *mut wmi_unified), vdev_id, (0 as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Disable Sta Mode Ps Failed vdevId %d\0".as_ptr()) as *const u8), ((b"wma_disable_sta_ps_mode\0".as_ptr()) as *const u8), vdev_id);
        return;
    }
    (*(iface)).in_bmps = ((0 as i32)) != 0;
    if (((((2 as i32)) as u32)) == ((*(ps_req)).psSetting)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Disable Uapsd vdevId %d\0".as_ptr()) as *const u8), vdev_id);
        ret = wma_unified_set_sta_ps_param((((*(wma_handle)).wmi_handle) as *mut wmi_unified), vdev_id, (((4 as i32)) as u32), (0 as u32));
        if (((0 as u32)) != (ret)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Disable Uapsd Failed vdevId %d\0".as_ptr()) as *const u8), ((b"wma_disable_sta_ps_mode\0".as_ptr()) as *const u8), vdev_id);
        }
    }
}

// source line 839
unsafe extern "C" fn wma_convert_opm_mode(mut opm_mode: u32) -> u32 {
    match ((opm_mode) as i128) {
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
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid opm_mode: %d\0".as_ptr()) as *const u8), ((b"wma_convert_opm_mode\0".as_ptr()) as *const u8), opm_mode);
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 856
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_power_config(mut vdev_id: u8, mut power: u32) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_power_config\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (((4 as i32)) as u32);
    }
    qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: configuring power: %d\0".as_ptr()) as *const u8), ((b"wma_set_power_config\0".as_ptr()) as *const u8), power);
    return wma_unified_set_sta_ps_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((6 as i32)) as u32), wma_convert_opm_mode(power));
}

// source line 871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_power_config_ito(mut vdev_id: u8, mut ps_ito: u16) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_power_config_ito\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_handle is NULL\0".as_ptr()) as *const u8), ((b"wma_set_power_config_ito\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wma_unified_set_sta_ps_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((3 as i32)) as u32), ((ps_ito) as u32));
}

// source line 886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_power_config_opm_level(mut vdev_id: u8, mut ps_opm_level: u8) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_power_config_opm_level\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_handle is NULL\0".as_ptr()) as *const u8), ((b"wma_set_power_config_opm_level\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wma_unified_set_sta_ps_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((13 as i32)) as u32), ((ps_opm_level) as u32));
}

// source line 900
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_power_config_spec_wake(mut vdev_id: u8, mut spec_wake: u16) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_power_config_spec_wake\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_handle is NULL\0".as_ptr()) as *const u8), ((b"wma_set_power_config_spec_wake\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return wma_unified_set_sta_ps_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((12 as i32)) as u32), ((spec_wake) as u32));
}

// source line 914
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_enable_uapsd_mode(mut wma: *mut t_wma_handle, mut ps_req: *mut sEnableUapsdParams) {
    let mut ret: u32 = 0 as u32;
    let mut vdev_id: u32 = (*(ps_req)).sessionid;
    let mut uapsd_val: u32 = (0 as u32);
    let mut ps_params: wma_ps_params = { let mut __init: wma_ps_params = core::mem::zeroed();
__init.opm_mode = (0 as u32);
__init };
    let mut iface: *mut wma_txrx_node = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    if (!(!((*(iface)).vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_enable_uapsd_mode\0".as_ptr()) as *const u8), vdev_id);
        return;
    }
    ret = wma_wlan_pmo_get_ps_params((*(iface)).vdev, (((&raw mut (ps_params))) as *mut wma_ps_params));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ps_param is invalid for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_enable_uapsd_mode\0".as_ptr()) as *const u8), vdev_id);
        return;
    }
    ret = wmi_unified_set_sta_ps((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, (0 as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Disable Sta Mode Ps Failed vdevId %d\0".as_ptr()) as *const u8), ((b"wma_enable_uapsd_mode\0".as_ptr()) as *const u8), vdev_id);
        return;
    }
    uapsd_val = wma_get_uapsd_mask((((&raw mut (*(ps_req)).uapsdParams)) as *mut sUapsd_Params));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enable Uapsd vdevId %d Mask %d\0".as_ptr()) as *const u8), vdev_id, uapsd_val);
    ret = wma_unified_set_sta_ps_param((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, (((4 as i32)) as u32), uapsd_val);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Enable Uapsd Failed vdevId %d\0".as_ptr()) as *const u8), ((b"wma_enable_uapsd_mode\0".as_ptr()) as *const u8), vdev_id);
        return;
    }
    if (((!((!(((ps_params).opm_mode) != 0))))) && ((!((!((uapsd_val) != 0)))))) {
        (ps_params).opm_mode = (0 as u32);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Disable power %d\0".as_ptr()) as *const u8), vdev_id);
    }
    (*(iface)).uapsd_cached_val = uapsd_val;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enable Forced Sleep vdevId %d\0".as_ptr()) as *const u8), vdev_id);
    ret = wma_set_force_sleep(wma, vdev_id, (((1 as i32)) as u8), (((&raw mut (ps_params))) as *mut wma_ps_params), ((*(ps_req)).uapsdParams).enable_ps);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Enable Forced Sleep Failed vdevId %d\0".as_ptr()) as *const u8), ((b"wma_enable_uapsd_mode\0".as_ptr()) as *const u8), vdev_id);
        return;
    }
}

// source line 972
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_disable_uapsd_mode(mut wma: *mut t_wma_handle, mut ps_req: *mut sDisableUapsdParams) {
    let mut ret: u32 = 0 as u32;
    let mut vdev_id: u32 = (*(ps_req)).sessionid;
    let mut ps_params: wma_ps_params = { let mut __init: wma_ps_params = core::mem::zeroed();
__init.opm_mode = (0 as u32);
__init };
    let mut iface: *mut wma_txrx_node = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    if (!(!((*(iface)).vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_disable_uapsd_mode\0".as_ptr()) as *const u8), vdev_id);
        return;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Disable Uapsd vdevId %d\0".as_ptr()) as *const u8), vdev_id);
    ret = wma_wlan_pmo_get_ps_params((*(iface)).vdev, (((&raw mut (ps_params))) as *mut wma_ps_params));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ps_param is invalid for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_disable_uapsd_mode\0".as_ptr()) as *const u8), vdev_id);
        return;
    }
    ret = wmi_unified_set_sta_ps((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, (0 as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Disable Sta Mode Ps Failed vdevId %d\0".as_ptr()) as *const u8), ((b"wma_disable_uapsd_mode\0".as_ptr()) as *const u8), vdev_id);
        return;
    }
    ret = wma_unified_set_sta_ps_param((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, (((4 as i32)) as u32), (0 as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Disable Uapsd Failed vdevId %d\0".as_ptr()) as *const u8), ((b"wma_disable_uapsd_mode\0".as_ptr()) as *const u8), vdev_id);
        return;
    }
    ret = wma_set_force_sleep(wma, vdev_id, (0 as u8), (((&raw mut (ps_params))) as *mut wma_ps_params), ((1 as i32)) != 0);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Disable Forced Sleep Failed vdevId %d\0".as_ptr()) as *const u8), ((b"wma_disable_uapsd_mode\0".as_ptr()) as *const u8), vdev_id);
        return;
    }
}

// source line 1032
unsafe extern "C" fn wma_set_sta_uapsd_auto_trig_cmd(mut wmi_handle: *mut wmi_unified, mut vdevid: u32, mut peer_addr: *mut u8, mut trig_param: *mut sta_uapsd_params, mut num_ac: u32) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut cmd: sta_uapsd_trig_params = { let mut __init: sta_uapsd_trig_params = core::mem::zeroed();
__init.vdevid = (0 as u32);
__init };
    (cmd).vdevid = vdevid;
    (cmd).auto_triggerparam = trig_param;
    (cmd).num_ac = num_ac;
    qdf_mem_copy((((((&raw mut (cmd).peer_addr)) as *mut u8)) as *mut core::ffi::c_void), ((peer_addr) as *const core::ffi::c_void), (((6 as u64)) as u32));
    ret = wmi_unified_set_sta_uapsd_auto_trig_cmd(wmi_handle, (((&raw mut (cmd))) as *mut sta_uapsd_trig_params));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set uapsd param ret = %d\0".as_ptr()) as *const u8), ((b"wma_set_sta_uapsd_auto_trig_cmd\0".as_ptr()) as *const u8), ret);
    }
    return ret;
}

// source line 1055
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_trigger_uapsd_params(mut wma_handle: *mut t_wma_handle, mut vdev_id: u32, mut trigger_uapsd_params: *mut wma_trigger_uapsd_params) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut bssid: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut uapsd_trigger_param: sta_uapsd_params = core::mem::zeroed::<sta_uapsd_params>();
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Trigger uapsd params vdev id %d\0".as_ptr()) as *const u8), vdev_id);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"WMM AC %d User Priority %d SvcIntv %d DelIntv %d SusIntv %d\0".as_ptr()) as *const u8), (*(trigger_uapsd_params)).wmm_ac, (*(trigger_uapsd_params)).user_priority, (*(trigger_uapsd_params)).service_interval, (*(trigger_uapsd_params)).delay_interval, (*(trigger_uapsd_params)).suspend_interval);
    if (((!(wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((28 as i32)) as u32))))) || ((!(wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((29 as i32)) as u32)))))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Trigger uapsd is not supported vdev id %d\0".as_ptr()) as *const u8), vdev_id);
        return (0 as u32);
    }
    (uapsd_trigger_param).wmm_ac = (*(trigger_uapsd_params)).wmm_ac;
    (uapsd_trigger_param).user_priority = (*(trigger_uapsd_params)).user_priority;
    (uapsd_trigger_param).service_interval = (*(trigger_uapsd_params)).service_interval;
    (uapsd_trigger_param).suspend_interval = (*(trigger_uapsd_params)).suspend_interval;
    (uapsd_trigger_param).delay_interval = (*(trigger_uapsd_params)).delay_interval;
    bssid = wma_get_vdev_bssid(((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).vdev);
    if (!(!(bssid).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get bssid for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_trigger_uapsd_params\0".as_ptr()) as *const u8), vdev_id);
        return (((16 as i32)) as u32);
    }
    ret = wma_set_sta_uapsd_auto_trig_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), vdev_id, bssid, (((&raw mut (uapsd_trigger_param))) as *mut sta_uapsd_params), (((1 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to send uapsd param cmd for vdevid %d ret = %d\0".as_ptr()) as *const u8), ((b"wma_trigger_uapsd_params\0".as_ptr()) as *const u8), ret, vdev_id);
        return ret;
    }
    return ret;
}

// source line 1106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_disable_uapsd_per_ac(mut wma_handle: *mut t_wma_handle, mut vdev_id: u32, mut ac: u32) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut bssid: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut iface: *mut wma_txrx_node = (((((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    let mut uapsd_trigger_param: sta_uapsd_params = core::mem::zeroed::<sta_uapsd_params>();
    let mut user_priority: u32 = 0 as u32;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Disable Uapsd per ac vdevId %d ac %d\0".as_ptr()) as *const u8), vdev_id, ac);
    match ((ac) as i128) {
        3 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(iface)).uapsd_cached_val)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((192 as i32)))) as u32))); *__lp = __nv; __nv };
            user_priority = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(iface)).uapsd_cached_val)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((48 as i32)))) as u32))); *__lp = __nv; __nv };
            user_priority = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(iface)).uapsd_cached_val)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((12 as i32)))) as u32))); *__lp = __nv; __nv };
            user_priority = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(iface)).uapsd_cached_val)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((3 as i32)))) as u32))); *__lp = __nv; __nv };
            user_priority = (0 as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid AC vdevId %d ac %d\0".as_ptr()) as *const u8), ((b"wma_disable_uapsd_per_ac\0".as_ptr()) as *const u8), vdev_id, ac);
            return (((16 as i32)) as u32);
        },
    }
    (uapsd_trigger_param).wmm_ac = ac;
    (uapsd_trigger_param).user_priority = user_priority;
    (uapsd_trigger_param).service_interval = (0 as u32);
    (uapsd_trigger_param).suspend_interval = (0 as u32);
    (uapsd_trigger_param).delay_interval = (0 as u32);
    bssid = wma_get_vdev_bssid(((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).vdev);
    if (!(!(bssid).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get bssid for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_disable_uapsd_per_ac\0".as_ptr()) as *const u8), vdev_id);
        return (((16 as i32)) as u32);
    }
    ret = wma_set_sta_uapsd_auto_trig_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), vdev_id, bssid, (((&raw mut (uapsd_trigger_param))) as *mut sta_uapsd_params), (((1 as i32)) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to send auto trig cmd for vdevid %d ret = %d\0".as_ptr()) as *const u8), ((b"wma_disable_uapsd_per_ac\0".as_ptr()) as *const u8), ret, vdev_id);
        return ret;
    }
    ret = wma_unified_set_sta_ps_param((((*(wma_handle)).wmi_handle) as *mut wmi_unified), vdev_id, (((4 as i32)) as u32), (*(iface)).uapsd_cached_val);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Disable Uapsd per ac Failed vdevId %d ac %d\0".as_ptr()) as *const u8), ((b"wma_disable_uapsd_per_ac\0".as_ptr()) as *const u8), vdev_id, ac);
        return ret;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Disable Uapsd per ac vdevId %d val %d\0".as_ptr()) as *const u8), vdev_id, (*(iface)).uapsd_cached_val);
    return (0 as u32);
}

// source line 1191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_temperature(mut wma_handle: *mut t_wma_handle) -> u32 {
    let mut ret: u32 = (0 as u32);
    ret = wmi_unified_get_temperature((((*(wma_handle)).wmi_handle) as *mut wmi_unified));
    if (ret) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set Mimo PS ret = %d\0".as_ptr()) as *const u8), ((b"wma_get_temperature\0".as_ptr()) as *const u8), ret);
    }
    return ret;
}

// source line 1210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_pdev_temperature_evt_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut qdf_status: u32 = (0 as u32);
    let mut sme_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut param_buf: *mut WMI_PDEV_TEMPERATURE_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PDEV_TEMPERATURE_EVENTID_param_tlvs);
    let mut wmi_event: *mut wmi_pdev_temperature_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_temperature_event_fixed_param);
    param_buf = ((event) as *mut WMI_PDEV_TEMPERATURE_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev_temperature event buffer\0".as_ptr()) as *const u8), ((b"wma_pdev_temperature_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_event = (*(param_buf)).fixed_param;
    qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: temperature: %d\0".as_ptr()) as *const u8), ((b"wma_pdev_temperature_evt_handler\0".as_ptr()) as *const u8), (*(wmi_event)).value);
    (sme_msg).r#type = (((5221 as i32)) as u16);
    (sme_msg).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (sme_msg).bodyval = (((*(wmi_event)).value) as u32);
    qdf_status = scheduler_post_message_debug((((54 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (sme_msg))) as *mut scheduler_msg), (1233 as i32), ((b"wma_pdev_temperature_evt_handler\0".as_ptr()) as *const u8));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to post get temperature ind msg\0".as_ptr()) as *const u8), ((b"wma_pdev_temperature_evt_handler\0".as_ptr()) as *const u8));
    }
    return (0 as i32);
}

// source line 1252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_tx_power_limits(mut handle: *mut core::ffi::c_void, mut ptxlim: *mut tx_power_limit) -> u32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut ret: i32 = 0 as i32;
    let mut txpower_params2g: u32 = 0 as u32;
    let mut txpower_params5g: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut setparam: [dev_set_param; 2] = core::mem::zeroed::<[dev_set_param; 2]>();
    let mut index: u8 = 0 as u8;
    '__lbl_error: {
        wma = ((handle) as *mut t_wma_handle);
        ret = (0 as i32);
        txpower_params2g = (0 as u32);
        txpower_params5g = (0 as u32);
        setparam = core::mem::zeroed::<[dev_set_param; 2]>();
        index = (0 as u8);
        if (__wma_validate_handle(wma, ((b"wma_process_tx_power_limits\0".as_ptr()) as *const u8))) != 0 {
            return (((4 as i32)) as u32);
        }
        wmi_handle = (((*(wma)).wmi_handle) as *mut wmi_unified);
        if (__wmi_validate_handle(wmi_handle, ((b"wma_process_tx_power_limits\0".as_ptr()) as *const u8))) != 0 {
            return (((4 as i32)) as u32);
        }
        { { let __old = txpower_params2g; let __nv = (__old & ((((!((65280 as i32)))) as u32))); txpower_params2g = __nv; __nv }; { let __old = txpower_params2g; let __nv = (__old | ((((256 as i32)) as u32))); txpower_params2g = __nv; __nv } };
        { { let __old = txpower_params2g; let __nv = (__old & ((((!((255 as i32)))) as u32))); txpower_params2g = __nv; __nv }; { let __old = txpower_params2g; let __nv = (__old | ((*(ptxlim)).txPower2g)); txpower_params2g = __nv; __nv } };
        { { let __old = txpower_params5g; let __nv = (__old & ((((!((65280 as i32)))) as u32))); txpower_params5g = __nv; __nv }; { let __old = txpower_params5g; let __nv = (__old | ((((256 as i32)) as u32))); txpower_params5g = __nv; __nv } };
        { { let __old = txpower_params5g; let __nv = (__old & ((((!((255 as i32)))) as u32))); txpower_params5g = __nv; __nv }; { let __old = txpower_params5g; let __nv = (__old | ((*(ptxlim)).txPower5g)); txpower_params5g = __nv; __nv } };
        __qdf_trace_noop((((54 as i32)) as u32), ((b"txpower2g: %x txpower5g: %x\0".as_ptr()) as *const u8), txpower_params2g, txpower_params5g);
        ret = ((mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((3 as i32)) as u32), txpower_params2g, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((2 as i32)) as u8))) as i32);
        if (((0 as i32)) != (ret)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed at wmi_pdev_param_txpower_limit2g\0".as_ptr()) as *const u8), ((b"wma_process_tx_power_limits\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ret = ((mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((4 as i32)) as u32), txpower_params5g, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((2 as i32)) as u8))) as i32);
        if (((0 as i32)) != (ret)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed at wmi_pdev_param_txpower_limit5g\0".as_ptr()) as *const u8), ((b"wma_process_tx_power_limits\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ret = ((wma_send_multi_pdev_vdev_set_params((0 as u32), (0 as u8), (((&raw mut (setparam))) as *mut dev_set_param), index)) as i32);
        if (((0 as i32)) != (ret)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send tx power pdev set params\0".as_ptr()) as *const u8), ((b"wma_process_tx_power_limits\0".as_ptr()) as *const u8));
        }
    } // label: error
    return ((ret) as u32);
    0 as u32
}

// source line 1314
unsafe extern "C" fn wma_add_p2p_ie(mut frm: *mut u8) -> *mut u8 {
    let mut wfa_oui: [u8; 3] = { let mut __init: [u8; 3] = core::mem::zeroed();
__init[0] = (((80 as i32)) as u8);
__init[1] = (((111 as i32)) as u8);
__init[2] = (((154 as i32)) as u8);
__init };
    let mut p2p_ie: *mut p2p_ie = ((frm) as *mut p2p_ie);
    core::ptr::write_unaligned(((&raw mut (*(p2p_ie)).p2p_id)) as *mut u8, (((221 as i32)) as u8));
    (*((((&raw mut (*(p2p_ie)).p2p_oui)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (wfa_oui))) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (*(p2p_ie)).p2p_oui)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (wfa_oui))) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
    (*((((&raw mut (*(p2p_ie)).p2p_oui)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut (wfa_oui))) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
    core::ptr::write_unaligned(((&raw mut (*(p2p_ie)).p2p_oui_type)) as *mut u8, (((9 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(p2p_ie)).p2p_len)) as *mut u8, (((4 as i32)) as u8));
    return (frm).wrapping_offset(((6u64)) as isize);
}

// source line 1335
unsafe extern "C" fn wma_update_beacon_noa_ie(mut bcn: *mut beacon_info, mut new_noa_sub_ie_len: u16) {
    let mut p2p_ie: *mut p2p_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut p2p_ie);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((((new_noa_sub_ie_len) as i32)) == ((0 as i32))) {
        if ((((((*(bcn)).noa_sub_ie_len) as i32)) != 0) && (!((*(bcn)).noa_ie).is_null())) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"NoA is present in previous beacon, but not present in swba event, So Reset the NoA\0".as_ptr()) as *const u8));
            qdf_mem_zero((((*(bcn)).noa_ie) as *mut core::ffi::c_void), (((((((*(bcn)).noa_sub_ie_len) as u64)).wrapping_add((6u64)))) as u32));
            if (((((*(bcn)).len) as u64)) < ((((((*(bcn)).noa_sub_ie_len) as u64)).wrapping_add((6u64))))) {
                (*(bcn)).len = (0 as u32);
            } else {
                { let __lp = ((&raw mut (*(bcn)).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((((((((*(bcn)).noa_sub_ie_len) as u64)).wrapping_add((6u64)))) as u32)); *__lp = __nv; __nv };
            }
            (*(bcn)).noa_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            (*(bcn)).noa_sub_ie_len = (0 as u16);
        }
        return;
    }
    if ((((((*(bcn)).noa_sub_ie_len) as i32)) != 0) && (!((*(bcn)).noa_ie).is_null())) {
        if (((((*(bcn)).len) as u64)) < ((((((*(bcn)).noa_sub_ie_len) as u64)).wrapping_add((6u64))))) {
            (*(bcn)).len = (0 as u32);
        } else {
            { let __lp = ((&raw mut (*(bcn)).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((((((((*(bcn)).noa_sub_ie_len) as u64)).wrapping_add((6u64)))) as u32)); *__lp = __nv; __nv };
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NoA present in previous beacon, update the NoA IE, bcn->len %u bcn->noa_sub_ie_len %u\0".as_ptr()) as *const u8), (*(bcn)).len, (((*(bcn)).noa_sub_ie_len) as i32));
        qdf_mem_zero((((*(bcn)).noa_ie) as *mut core::ffi::c_void), (((((((*(bcn)).noa_sub_ie_len) as u64)).wrapping_add((6u64)))) as u32));
    } else {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NoA not present in previous beacon, add it bcn->len %u\0".as_ptr()) as *const u8), (*(bcn)).len);
        buf = qdf_nbuf_data((*(bcn)).buf);
        (*(bcn)).noa_ie = (buf).wrapping_offset(((*(bcn)).len) as isize);
    }
    if (((((((((*(bcn)).len) as u64)).wrapping_add((6u64)))).wrapping_add(((new_noa_sub_ie_len) as u64)))) > ((((512 as i32)) as u64))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: exceed max beacon length, bcn->len %d, new_noa_sub_ie_len %d, p2p len %u\0".as_ptr()) as *const u8), ((b"wma_update_beacon_noa_ie\0".as_ptr()) as *const u8), (*(bcn)).len, ((new_noa_sub_ie_len) as i32), (((6u64)) as u32));
        return;
    }
    (*(bcn)).noa_sub_ie_len = new_noa_sub_ie_len;
    wma_add_p2p_ie((*(bcn)).noa_ie);
    p2p_ie = (((*(bcn)).noa_ie) as *mut p2p_ie);
    { let __up = ((&raw mut (*(p2p_ie)).p2p_len)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_add(((((new_noa_sub_ie_len) as i32)) as u8)); core::ptr::write_unaligned(__up, __nv); __nv };
    qdf_mem_copy(((((*(bcn)).noa_ie).wrapping_offset(((6u64)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn)).noa_sub_ie)) as *mut u8)) as *const core::ffi::c_void), ((new_noa_sub_ie_len) as u32));
    { let __lp = ((&raw mut (*(bcn)).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((((new_noa_sub_ie_len) as u64)).wrapping_add((6u64)))) as u32)); *__lp = __nv; __nv };
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Updated beacon length with NoA Ie is %u\0".as_ptr()) as *const u8), (*(bcn)).len);
}

// source line 1406
unsafe extern "C" fn wma_p2p_create_sub_ie_noa(mut buf: *mut u8, mut noa: *mut p2p_sub_element_noa, mut new_noa_sub_ie_len: *mut u16) {
    let mut tmp_octet: u8 = (0 as u8);
    let mut i: i32 = 0 as i32;
    let mut buf_start: *mut u8 = buf;
    (*({ let __old = buf; let __nv = (__old).wrapping_offset(1); buf = __nv; __old })) = (((12 as i32)) as u8);
    {
        (*(buf).wrapping_offset(((1 as i32)) as isize)) = (((((((((((2 as i32)).wrapping_add((((13 as i32)).wrapping_mul((((*(noa)).num_descriptors) as i32)))))) as u16)) as i32)) >> (((8 as i32)) as u32))) as u8);
        (*(buf).wrapping_offset(((0 as i32)) as isize)) = (((((((((((2 as i32)).wrapping_add((((13 as i32)).wrapping_mul((((*(noa)).num_descriptors) as i32)))))) as u16)) as i32)) & ((255 as i32)))) as u8);
    }
    { let __old = buf; let __nv = __old.wrapping_offset(((2 as i32)) as isize); buf = __nv; __nv };
    (*({ let __old = buf; let __nv = (__old).wrapping_offset(1); buf = __nv; __old })) = (*(noa)).index;
    tmp_octet = ((((((p2p_sub_element_noa::__bf_get_ctwindow(((noa) as *const p2p_sub_element_noa))) as i32)) & ((127 as i32)))) as u8);
    if (p2p_sub_element_noa::__bf_get_oppPS(((noa) as *const p2p_sub_element_noa))) != 0 {
        { let __old = tmp_octet; let __nv = (__old | ((((128 as i32)) as u8))); tmp_octet = __nv; __nv };
    }
    (*({ let __old = buf; let __nv = (__old).wrapping_offset(1); buf = __nv; __old })) = tmp_octet;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(noa)).num_descriptors) as i32)))) { break '__kf_loop_1; }
            (*({ let __old = buf; let __nv = (__old).wrapping_offset(1); buf = __nv; __old })) = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).type_count)) as *const u8);
            {
                (*(buf).wrapping_offset(((3 as i32)) as isize)) = ((((((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).duration)) as *const u32)) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*(buf).wrapping_offset(((2 as i32)) as isize)) = ((((((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).duration)) as *const u32)) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*(buf).wrapping_offset(((1 as i32)) as isize)) = ((((((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).duration)) as *const u32)) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*(buf).wrapping_offset(((0 as i32)) as isize)) = ((((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).duration)) as *const u32)) & ((((255 as i32)) as u32)))) as u8);
            }
            { let __old = buf; let __nv = __old.wrapping_offset(((4 as i32)) as isize); buf = __nv; __nv };
            {
                (*(buf).wrapping_offset(((3 as i32)) as isize)) = ((((((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).interval)) as *const u32)) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*(buf).wrapping_offset(((2 as i32)) as isize)) = ((((((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).interval)) as *const u32)) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*(buf).wrapping_offset(((1 as i32)) as isize)) = ((((((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).interval)) as *const u32)) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*(buf).wrapping_offset(((0 as i32)) as isize)) = ((((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).interval)) as *const u32)) & ((((255 as i32)) as u32)))) as u8);
            }
            { let __old = buf; let __nv = __old.wrapping_offset(((4 as i32)) as isize); buf = __nv; __nv };
            {
                (*(buf).wrapping_offset(((3 as i32)) as isize)) = ((((((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).start_time)) as *const u32)) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*(buf).wrapping_offset(((2 as i32)) as isize)) = ((((((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).start_time)) as *const u32)) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*(buf).wrapping_offset(((1 as i32)) as isize)) = ((((((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).start_time)) as *const u32)) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*(buf).wrapping_offset(((0 as i32)) as isize)) = ((((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset((i) as isize))).start_time)) as *const u32)) & ((((255 as i32)) as u32)))) as u8);
            }
            { let __old = buf; let __nv = __old.wrapping_offset(((4 as i32)) as isize); buf = __nv; __nv };
        }
    }
    (*(new_noa_sub_ie_len)) = ((((((((buf) as usize as isize).wrapping_sub((buf_start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16);
}

// source line 1453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_noa(mut beacon: *mut beacon_info, mut noa_ie: *mut p2p_sub_element_noa) {
    let mut new_noa_sub_ie_len: u16 = 0 as u16;
    if !(noa_ie).is_null() {
        if ((((((((p2p_sub_element_noa::__bf_get_ctwindow(((noa_ie) as *const p2p_sub_element_noa))) as i32)) == ((0 as i32)))) && (((((p2p_sub_element_noa::__bf_get_oppPS(((noa_ie) as *const p2p_sub_element_noa))) as i32)) == ((0 as i32)))))) && ((((((*(noa_ie)).num_descriptors) as i32)) == ((0 as i32))))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"NoA is not present\0".as_ptr()) as *const u8));
            new_noa_sub_ie_len = (0 as u16);
        } else {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Create NOA sub ie\0".as_ptr()) as *const u8));
            wma_p2p_create_sub_ie_noa((((((((&raw mut (*(beacon)).noa_sub_ie)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), noa_ie, (((&raw mut (new_noa_sub_ie_len))) as *mut u16));
        }
    } else {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"No need to add NOA\0".as_ptr()) as *const u8));
        new_noa_sub_ie_len = (0 as u16);
    }
    wma_update_beacon_noa_ie(beacon, new_noa_sub_ie_len);
}

// source line 1487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_probe_resp_noa(mut wma_handle: *mut t_wma_handle, mut noa_ie: *mut p2p_sub_element_noa) {
    let mut noa_attr: *mut sSirP2PNoaAttr = ((__qdf_mem_malloc((36u64), ((b"wma_update_probe_resp_noa\0".as_ptr()) as *const u8), (((1490 as i32)) as u32))) as *mut sSirP2PNoaAttr);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Received update NoA event\0".as_ptr()) as *const u8));
    if (!(!(noa_attr).is_null())) {
        return;
    }
    qdf_mem_zero(((noa_attr) as *mut core::ffi::c_void), (((36u64)) as u32));
    sSirP2PNoaAttr::__bf_set_index(((noa_attr) as *mut sSirP2PNoaAttr), (((*(noa_ie)).index) as u32));
    sSirP2PNoaAttr::__bf_set_oppPsFlag(((noa_attr) as *mut sSirP2PNoaAttr), ((p2p_sub_element_noa::__bf_get_oppPS(((noa_ie) as *const p2p_sub_element_noa))) as u32));
    sSirP2PNoaAttr::__bf_set_ctWin(((noa_attr) as *mut sSirP2PNoaAttr), ((p2p_sub_element_noa::__bf_get_ctwindow(((noa_ie) as *const p2p_sub_element_noa))) as u32));
    if (!(((*(noa_ie)).num_descriptors) != 0)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Zero NoA descriptors\0".as_ptr()) as *const u8));
    } else {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"%d NoA descriptors\0".as_ptr()) as *const u8), (((*(noa_ie)).num_descriptors) as i32));
        sSirP2PNoaAttr::__bf_set_uNoa1IntervalCnt(((noa_attr) as *mut sSirP2PNoaAttr), ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa_ie)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset(((0 as i32)) as isize))).type_count)) as *const u8)) as u32));
        (*(noa_attr)).uNoa1Duration = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa_ie)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset(((0 as i32)) as isize))).duration)) as *const u32);
        (*(noa_attr)).uNoa1Interval = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa_ie)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset(((0 as i32)) as isize))).interval)) as *const u32);
        (*(noa_attr)).uNoa1StartTime = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa_ie)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset(((0 as i32)) as isize))).start_time)) as *const u32);
        if (((((*(noa_ie)).num_descriptors) as i32)) > ((1 as i32))) {
            sSirP2PNoaAttr::__bf_set_uNoa2IntervalCnt(((noa_attr) as *mut sSirP2PNoaAttr), ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa_ie)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset(((1 as i32)) as isize))).type_count)) as *const u8)) as u32));
            (*(noa_attr)).uNoa2Duration = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa_ie)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset(((1 as i32)) as isize))).duration)) as *const u32);
            (*(noa_attr)).uNoa2Interval = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa_ie)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset(((1 as i32)) as isize))).interval)) as *const u32);
            (*(noa_attr)).uNoa2StartTime = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(noa_ie)).noa_descriptors)) as *mut p2p_noa_descriptor)).wrapping_offset(((1 as i32)) as isize))).start_time)) as *const u32);
        }
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Sending SIR_HAL_P2P_NOA_ATTR_IND to LIM\0".as_ptr()) as *const u8));
    wma_send_msg(wma_handle, (((4240 as i32)) as u16), ((noa_attr) as *mut core::ffi::c_void), (0 as u32));
}

// source line 1563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_set_mimops_req(mut wma_handle: *mut t_wma_handle, mut mimops: *mut sSet_MIMOPS) {
    if (((*(mimops)).htMIMOPSState) == ((((1 as i32)) as u32))) {
        (*(mimops)).htMIMOPSState = (((2 as i32)) as u32);
    } else {
        if (((*(mimops)).htMIMOPSState) == ((0 as u32))) {
            (*(mimops)).htMIMOPSState = (((1 as i32)) as u32);
        } else {
            if (((*(mimops)).htMIMOPSState) == ((((3 as i32)) as u32))) {
                (*(mimops)).htMIMOPSState = (0 as u32);
            }
        }
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"htMIMOPSState = %d, sessionId = %d peerMac <%pM>\0".as_ptr()) as *const u8), (*(mimops)).htMIMOPSState, (((*(mimops)).sessionId) as i32), (((&raw mut (*(mimops)).peerMac)) as *mut u8));
    wma_set_peer_param(((wma_handle) as *mut core::ffi::c_void), (((&raw mut (*(mimops)).peerMac)) as *mut u8), (((1 as i32)) as u32), (*(mimops)).htMIMOPSState, (((*(mimops)).sessionId) as u32));
}

// source line 1591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_mimops(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut value: i32) -> u32 {
    let mut ret: u32 = wmi_unified_set_mimops((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, value);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set Mimo PS ret = %d\0".as_ptr()) as *const u8), ((b"wma_set_mimops\0".as_ptr()) as *const u8), ret);
    }
    return ret;
}

// source line 1610
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_notify_modem_power_state(mut wma_ptr: *mut core::ffi::c_void, mut pReq: *mut tSirModemPowerStateInd) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wma: *mut t_wma_handle = ((wma_ptr) as *mut t_wma_handle);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"WMA notify Modem Power State %d\0".as_ptr()) as *const u8), (*(pReq)).param);
    status = wma_unified_modem_power_state((((*(wma)).wmi_handle) as *mut wmi_unified), (*(pReq)).param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to notify Modem Power State %d\0".as_ptr()) as *const u8), ((b"wma_notify_modem_power_state\0".as_ptr()) as *const u8), (*(pReq)).param);
        return status;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Successfully notify Modem Power State %d\0".as_ptr()) as *const u8), (*(pReq)).param);
    return (0 as u32);
}

// source line 1636
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_idle_ps_config(mut wma_ptr: *mut core::ffi::c_void, mut idle_ps: u32) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut wma: *mut t_wma_handle = ((wma_ptr) as *mut t_wma_handle);
    let mut pdevparam: pdev_params = core::mem::zeroed::<pdev_params>();
    __qdf_trace_noop((((54 as i32)) as u32), ((b"WMA Set Idle Ps Config [1:set 0:clear] val %d\0".as_ptr()) as *const u8), idle_ps);
    (pdevparam).param_id = (((44 as i32)) as u32);
    (pdevparam).param_value = idle_ps;
    ret = ((wmi_unified_pdev_param_send((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (pdevparam))) as *mut pdev_params), (0 as u8))) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to Set Idle Ps Config %d\0".as_ptr()) as *const u8), ((b"wma_set_idle_ps_config\0".as_ptr()) as *const u8), idle_ps);
        return (((16 as i32)) as u32);
    }
    (*(wma)).in_imps = (!((!((idle_ps) != 0))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Successfully Set Idle Ps Config %d\0".as_ptr()) as *const u8), idle_ps);
    return (0 as u32);
}

// source line 1669
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_smps_params(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut value: i32) -> u32 {
    let mut ret: u32 = 0 as u32;
    if (!(wma_is_vdev_valid(((vdev_id) as u32)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid VDEV ID: %d\0".as_ptr()) as *const u8), ((b"wma_set_smps_params\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    ret = wmi_unified_set_smps_params((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, value);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set Mimo PS ret = %d\0".as_ptr()) as *const u8), ((b"wma_set_smps_params\0".as_ptr()) as *const u8), ret);
    }
    return ret;
}

// source line 1688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_is_both_psd_eirp_support_present_for_sp(mut param: *mut reg_tpc_power_info, mut value: *mut bool) {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_is_both_psd_eirp_support_present_for_sp\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        (*(value)) = ((0 as i32)) != 0;
        return;
    }
    (*(value)) = is_both_psd_eirp_support_present_for_sp((((*(wma_handle)).wmi_handle) as *mut wmi_unified), param);
}

// source line 1710
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_tx_power_scale(mut vdev_id: u8, mut value: i32) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_tx_power_scale\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!(wma_is_vdev_up(vdev_id))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id %d is not up\0".as_ptr()) as *const u8), ((b"wma_set_tx_power_scale\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    ret = wma_vdev_set_param((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((80 as i32)) as u32), ((value) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set tx power scale failed\0".as_ptr()) as *const u8), ((b"wma_set_tx_power_scale\0".as_ptr()) as *const u8));
    }
    return ret;
}

// source line 1738
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_tx_power_scale_decr_db(mut vdev_id: u8, mut value: i32) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_tx_power_scale_decr_db\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!(wma_is_vdev_up(vdev_id))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id %d is not up\0".as_ptr()) as *const u8), ((b"wma_set_tx_power_scale_decr_db\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    ret = wma_vdev_set_param((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((81 as i32)) as u32), ((value) as u32));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Decrease tx power value failed\0".as_ptr()) as *const u8), ((b"wma_set_tx_power_scale_decr_db\0".as_ptr()) as *const u8));
    }
    return ret;
}

// source line 1766
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_enable_disable_imps(mut pdev_id: u32, mut param_val: u32) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_enable_disable_imps\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut pparam: pdev_params = { let mut __init: pdev_params = core::mem::zeroed();
__init.param_id = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    if (!(!(wma).is_null())) {
        return (((16 as i32)) as u32);
    }
    (pparam).is_host_pdev_id = ((0 as i32)) != 0;
    (pparam).param_id = (((44 as i32)) as u32);
    (pparam).param_value = param_val;
    status = wmi_unified_pdev_param_send((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (pparam))) as *mut pdev_params), ((pdev_id) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to enable/disable:(%d) IMPS\0".as_ptr()) as *const u8), ((b"wma_enable_disable_imps\0".as_ptr()) as *const u8), param_val);
    }
    (*(wma)).in_imps = (!((!((param_val) != 0))));
    return status;
}

