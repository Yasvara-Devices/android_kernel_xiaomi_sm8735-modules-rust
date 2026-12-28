// ===========================================================================
// LAYER 1: Module Core Logic — target_if_crypto
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/crypto/src/target_if_crypto.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 52
unsafe extern "C" fn wlan_crypto_set_wapi_key(mut vdev: *mut wlan_objmgr_vdev, mut pairwise: bool, mut cipher_type: u32, mut params: *mut set_key_params) {
    static tx_iv: [u8; 16] = unsafe { { let mut __init: [u8; 16] = core::mem::zeroed();
__init[0] = (((92 as i32)) as u8);
__init[1] = (((54 as i32)) as u8);
__init[2] = (((92 as i32)) as u8);
__init[3] = (((54 as i32)) as u8);
__init[4] = (((92 as i32)) as u8);
__init[5] = (((54 as i32)) as u8);
__init[6] = (((92 as i32)) as u8);
__init[7] = (((54 as i32)) as u8);
__init[8] = (((92 as i32)) as u8);
__init[9] = (((54 as i32)) as u8);
__init[10] = (((92 as i32)) as u8);
__init[11] = (((54 as i32)) as u8);
__init[12] = (((92 as i32)) as u8);
__init[13] = (((54 as i32)) as u8);
__init[14] = (((92 as i32)) as u8);
__init[15] = (((54 as i32)) as u8);
__init } };
    static rx_iv: [u8; 16] = unsafe { { let mut __init: [u8; 16] = core::mem::zeroed();
__init[0] = (((92 as i32)) as u8);
__init[1] = (((54 as i32)) as u8);
__init[2] = (((92 as i32)) as u8);
__init[3] = (((54 as i32)) as u8);
__init[4] = (((92 as i32)) as u8);
__init[5] = (((54 as i32)) as u8);
__init[6] = (((92 as i32)) as u8);
__init[7] = (((54 as i32)) as u8);
__init[8] = (((92 as i32)) as u8);
__init[9] = (((54 as i32)) as u8);
__init[10] = (((92 as i32)) as u8);
__init[11] = (((54 as i32)) as u8);
__init[12] = (((92 as i32)) as u8);
__init[13] = (((54 as i32)) as u8);
__init[14] = (((92 as i32)) as u8);
__init[15] = (((55 as i32)) as u8);
__init } };
    if ((((cipher_type) != ((((4 as i32)) as u32)))) && (((cipher_type) != ((((13 as i32)) as u32))))) {
        return;
    }
    if ((((((*(vdev)).vdev_mlme).vdev_opmode) == ((((1 as i32)) as u32)))) || (((((*(vdev)).vdev_mlme).vdev_opmode) == ((((3 as i32)) as u32))))) {
        qdf_mem_copy((((((&raw mut (*(params)).rx_iv)) as *mut [u8; 16])) as *mut core::ffi::c_void), (((((&raw const (tx_iv))) as *mut [u8; 16])) as *const core::ffi::c_void), (((16 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(params)).tx_iv)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw const (rx_iv))) as *mut [u8; 16])) as *const core::ffi::c_void), (((16 as i32)) as u32));
    } else {
        qdf_mem_copy((((((&raw mut (*(params)).rx_iv)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw const (rx_iv))) as *mut [u8; 16])) as *const core::ffi::c_void), (((16 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(params)).tx_iv)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw const (tx_iv))) as *mut [u8; 16])) as *const core::ffi::c_void), (((16 as i32)) as u32));
    }
    (*(params)).key_txmic_len = (((8 as i32)) as u32);
    (*(params)).key_rxmic_len = (((8 as i32)) as u32);
}

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_crypto_vdev_set_param(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u32, mut param_id: u32, mut param_value: u32) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    let mut param: vdev_set_params = { let mut __init: vdev_set_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_crypto_vdev_set_param\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((vdev_id) >= ((((6 as i32)) as u32))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d is invalid, reject the req: param id %d val %d\0".as_ptr()) as *const u8), ((b"target_if_crypto_vdev_set_param\0".as_ptr()) as *const u8), vdev_id, param_id, param_value);
        return (((4 as i32)) as u32);
    }
    (param).vdev_id = vdev_id;
    (param).param_id = param_id;
    (param).param_value = param_value;
    return wmi_unified_vdev_set_param_send(wmi_handle, (((&raw mut (param))) as *mut vdev_set_params));
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_crypto_set_key(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_crypto_key, mut key_type: u32) -> u32 {
    let mut params: set_key_params = core::mem::zeroed::<set_key_params>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut sec_type: u32 = 0 as u32;
    let mut peer_type: u32 = 0 as u32;
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut pn: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut peer_exist: bool = false;
    let mut def_tx_idx: u8 = 0 as u8;
    let mut pdev_wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut pairwise: bool = false;
    let mut status: u32 = 0 as u32;
    '__lbl_send_install_key: {
        params = { let mut __init: set_key_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        sec_type = (0 as u32);
        peer_type = (0 as u32);
        soc = __cds_get_context((((71 as i32)) as u32), ((b"target_if_crypto_set_key\0".as_ptr()) as *const u8));
        pn = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (0 as u32);
__init[3] = (0 as u32);
__init };
        peer_exist = ((0 as i32)) != 0;
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PDEV\0".as_ptr()) as *const u8), ((b"target_if_crypto_set_key\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PSOC\0".as_ptr()) as *const u8), ((b"target_if_crypto_set_key\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        soc = wlan_psoc_get_dp_handle(psoc);
        if (!(!(soc).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid DP Handle\0".as_ptr()) as *const u8), ((b"target_if_crypto_set_key\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        (params).vdev_id = wlan_vdev_get_id(vdev);
        (params).key_idx = (((*(req)).keyix) as u32);
        qdf_mem_copy((((((&raw mut (params).peer_mac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(req)).macaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        pdev_wmi_handle = GET_WMI_HDL_FROM_PDEV(pdev);
        if (!(!(pdev_wmi_handle).is_null())) {
            qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PDEV WMI handle\0".as_ptr()) as *const u8), ((b"target_if_crypto_set_key\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        (params).key_flags = (((*(req)).flags) as u32);
        if ((key_type) != ((0 as u32))) {
            pairwise = ((0 as i32)) != 0;
            { let __lp = ((&raw mut (params).key_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        } else {
            pairwise = ((1 as i32)) != 0;
            { let __lp = ((&raw mut (params).key_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
        }
        qdf_mem_copy((((((&raw mut (params).key_rsc_counter)) as *mut u64)) as *mut core::ffi::c_void), (((((((((&raw mut (*(req)).keyrsc)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64)) as *const core::ffi::c_void), (((8u64)) as u32));
        __qdf_trace_noop((((73 as i32)) as u32), ((b"key_type %d, mac: %pM\0".as_ptr()) as *const u8), key_type, (((&raw mut (*(req)).macaddr)) as *mut u8));
        if ((wlan_vdev_mlme_get_opmode(vdev)) != ((((16 as i32)) as u32))) {
            peer_exist = cdp_find_peer_exist(((soc) as *mut cdp_soc_t), ((*(pdev)).pdev_objmgr).wlan_pdev_id, (((&raw mut (*(req)).macaddr)) as *mut u8));
            peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (*(req)).macaddr)) as *mut u8), (((19 as i32)) as u32));
            if !(peer).is_null() {
                peer_type = wlan_peer_get_peer_type(peer);
                if ((((peer_type) == ((((12 as i32)) as u32)))) && (((key_type) == ((0 as u32))))) {
                    peer_exist = ((1 as i32)) != 0;
                }
                wlan_objmgr_peer_release_ref(peer, (((19 as i32)) as u32));
            }
            if ((((key_type) == ((0 as u32)))) && ((!(peer_exist)))) {
                qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid peer\0".as_ptr()) as *const u8), ((b"target_if_crypto_set_key\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
        }
        (params).key_cipher = ((wlan_crypto_cipher_to_wmi_cipher((*(req)).cipher_type)) as u32);
        sec_type = wlan_crypto_cipher_to_cdp_sec_type((*(req)).cipher_type);
        wlan_crypto_set_wapi_key(vdev, pairwise, (*(req)).cipher_type, (((&raw mut (params))) as *mut set_key_params));
        match (((*(req)).cipher_type) as i128) {
            0 | 15 | 16 => '__kf_sw_1: {
                def_tx_idx = ((wlan_crypto_get_default_key_idx(vdev, ((0 as i32)) != 0)) as u8);
                if (((((pairwise) as i32)) != 0) && ((((params).key_idx) == (((def_tx_idx) as u32))))) {
                    { let __lp = ((&raw mut (params).key_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
                } else {
                    if ((((((*(vdev)).vdev_mlme).vdev_opmode) == ((((1 as i32)) as u32)))) && ((((params).key_idx) == (((def_tx_idx) as u32))))) {
                        { let __lp = ((&raw mut (params).key_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
                    }
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                (params).key_txmic_len = (((8 as i32)) as u32);
                (params).key_rxmic_len = (((8 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
        qdf_mem_copy((((((((((&raw mut (params).key_data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (*(req)).keyval)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((*(req)).keylen) as u32));
        (params).key_len = (((*(req)).keylen) as u16);
        qdf_mem_copy((((((((((&raw mut (pn))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (params).key_rsc_counter)) as *mut u64)) as *const core::ffi::c_void), (((8u64)) as u32));
        if ((peer_type) == ((((12 as i32)) as u32))) {
            break '__lbl_send_install_key;
        }
        cdp_set_pn_check(((soc) as *mut cdp_soc_t), ((*(vdev)).vdev_objmgr).vdev_id, (((&raw mut (*(req)).macaddr)) as *mut u8), sec_type, (((&raw mut (pn))) as *mut u32));
        cdp_set_key_sec_type(((soc) as *mut cdp_soc_t), ((*(vdev)).vdev_objmgr).vdev_id, (((&raw mut (*(req)).macaddr)) as *mut u8), sec_type, pairwise);
        cdp_set_key(((soc) as *mut cdp_soc_t), ((*(vdev)).vdev_objmgr).vdev_id, (((&raw mut (*(req)).macaddr)) as *mut u8), pairwise, (((((((&raw mut (*(req)).keyval)) as *mut u8)).wrapping_offset(((16 as i32)) as isize)).wrapping_offset(((8 as i32)) as isize)) as *mut u32));
    } // label: send_install_key
    __qdf_trace_noop((((73 as i32)) as u32), ((b"vdev_id:%d, key: idx:%d,len:%d\0".as_ptr()) as *const u8), (((params).vdev_id) as i32), (params).key_idx, (((params).key_len) as i32));
    __qdf_trace_noop((((73 as i32)) as u32), ((b"peer mac %pM\0".as_ptr()) as *const u8), (((&raw mut (params).peer_mac)) as *mut u8));
    qdf_trace_hex_dump((((28 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (params).key_rsc_counter)) as *mut u64)) as *mut core::ffi::c_void), (((8u64)) as i32));
    status = wmi_unified_setup_install_key_cmd(pdev_wmi_handle, (((&raw mut (params))) as *mut set_key_params));
    qdf_mem_zero((((((&raw mut (params))) as *mut set_key_params)) as *mut core::ffi::c_void), (((120u64)) as u32));
    return status;
    0 as u32
}

// source line 307
unsafe extern "C" fn target_if_crypto_install_key_comp_evt_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut priv_obj: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut params: wmi_install_key_comp_event = core::mem::zeroed::<wmi_install_key_comp_event>();
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut result: crypto_add_key_result = core::mem::zeroed::<crypto_add_key_result>();
    if (((!(!(event).is_null()))) || ((!(!(handle).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid param\0".as_ptr()) as *const u8), ((b"target_if_crypto_install_key_comp_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(handle);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_crypto_install_key_comp_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_crypto_install_key_comp_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = wmi_extract_install_key_comp_event(wmi_handle, ((event) as *mut core::ffi::c_void), len, (((&raw mut (params))) as *mut wmi_install_key_comp_event));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received invalid buf from target\0".as_ptr()) as *const u8), ((b"target_if_crypto_install_key_comp_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((73 as i32)) as u32), ((b"vdev %d mac %pM ix %x flags %x status %d\0".as_ptr()) as *const u8), (params).vdev_id, (((&raw mut (params).peer_macaddr)) as *mut u8), (params).key_ix, (params).key_flags, (params).status);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((params).vdev_id) as u8), (((19 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d is null\0".as_ptr()) as *const u8), ((b"target_if_crypto_install_key_comp_evt_handler\0".as_ptr()) as *const u8), (params).vdev_id);
        return ((22 as i32)).wrapping_neg();
    }
    priv_obj = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"target_if_crypto_install_key_comp_evt_handler\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((19 as i32)) as u32));
        return ((22 as i32)).wrapping_neg();
    }
    (result).vdev_id = (params).vdev_id;
    (result).key_ix = (params).key_ix;
    (result).key_flags = (params).key_flags;
    (result).status = (params).status;
    qdf_mem_copy((((((&raw mut (result).peer_macaddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (params).peer_macaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    if (!(((result).status) != 0)) {
        let mut crypto_key: *mut wlan_crypto_key = wlan_crypto_get_key(vdev, (((((&raw mut (result).peer_macaddr)) as *mut u8)) as *const u8), (((result).key_ix) as u8));
        if ((!(crypto_key).is_null()) && (((((*(crypto_key)).keylen) as i32)) != 0)) {
            wlan_peer_set_key_install_flag(psoc, (((&raw mut (result).peer_macaddr)) as *mut u8), ((1 as i32)) != 0);
        }
    }
    if ((*(priv_obj)).add_key_cb).is_some() {
        (((*(priv_obj)).add_key_cb).unwrap_unchecked())((*(priv_obj)).add_key_ctx, (((&raw mut (result))) as *mut crypto_add_key_result));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((19 as i32)) as u32));
    return (0 as i32);
}

// source line 388
unsafe extern "C" fn target_if_crypto_register_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    if (((!(!(psoc).is_null()))) || ((!(!(GET_WMI_HDL_FROM_PSOC(psoc)).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc or psoc->tgt_if_handle is null\0".as_ptr()) as *const u8), ((b"target_if_crypto_register_events\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_register_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((63 as i32)) as u32), Some(target_if_crypto_install_key_comp_evt_handler), (0 as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: register_event_handler failed: err %d\0".as_ptr()) as *const u8), ((b"target_if_crypto_register_events\0".as_ptr()) as *const u8), status);
        return status;
    }
    return (0 as u32);
}

// source line 411
unsafe extern "C" fn target_if_crypto_deregister_events(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    if (((!(!(psoc).is_null()))) || ((!(!(GET_WMI_HDL_FROM_PSOC(psoc)).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc or psoc->tgt_if_handle is null\0".as_ptr()) as *const u8), ((b"target_if_crypto_deregister_events\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_unified_unregister_event_handler(get_wmi_unified_hdl_from_psoc(psoc), (((63 as i32)) as u32));
    return (0 as u32);
}

// source line 426
unsafe extern "C" fn target_if_crypto_set_ltf_keyseed(mut psoc: *mut wlan_objmgr_psoc, mut data: *mut wlan_crypto_ltf_keyseed_data) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wmi: *mut wmi_unified = GET_WMI_HDL_FROM_PSOC(psoc);
    if (((!(!(psoc).is_null()))) || ((!(!(wmi).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s is null\0".as_ptr()) as *const u8), ((b"target_if_crypto_set_ltf_keyseed\0".as_ptr()) as *const u8), (if (!(!(psoc).is_null())) { ((b"psoc\0".as_ptr()) as *mut u8) } else { ((b"wmi_handle\0".as_ptr()) as *mut u8) }));
        return (((4 as i32)) as u32);
    }
    status = wmi_send_vdev_set_ltf_key_seed_cmd(wmi, data);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set LTF keyseed failed\0".as_ptr()) as *const u8), ((b"target_if_crypto_set_ltf_keyseed\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 444
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_crypto_register_tx_ops(mut tx_ops: *mut wlan_lmac_if_tx_ops) -> u32 {
    let mut crypto: *mut wlan_lmac_if_crypto_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_crypto_tx_ops);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: txops NULL\0".as_ptr()) as *const u8), ((b"target_if_crypto_register_tx_ops\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    crypto = (((&raw mut (*(tx_ops)).crypto_tx_ops)) as *mut wlan_lmac_if_crypto_tx_ops);
    (*(crypto)).set_key = Some(target_if_crypto_set_key);
    (*(crypto)).set_ltf_keyseed = Some(target_if_crypto_set_ltf_keyseed);
    (*(crypto)).set_vdev_param = Some(target_if_crypto_vdev_set_param);
    (*(crypto)).register_events = Some(target_if_crypto_register_events);
    (*(crypto)).deregister_events = Some(target_if_crypto_deregister_events);
    return (0 as u32);
}

