// ===========================================================================
// LAYER 1: Module Core Logic — wlan_action_oui_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/action_oui/core/src/wlan_action_oui_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 42
unsafe extern "C" fn action_oui_allocate(mut psoc_priv: *mut action_oui_psoc_priv) -> u32 {
    let mut oui_priv: *mut action_oui_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_priv);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    '__lbl_free_mem: {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((26 as i32)) as u32)))) { break '__kf_loop_1; }
                oui_priv = ((__qdf_mem_malloc((72u64), ((b"action_oui_allocate\0".as_ptr()) as *const u8), (((49 as i32)) as u32))) as *mut action_oui_priv);
                if (!(!(oui_priv).is_null())) {
                    qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mem alloc failed for oui_priv id: %u\0".as_ptr()) as *const u8), ((b"action_oui_allocate\0".as_ptr()) as *const u8), i);
                    break '__lbl_free_mem;
                }
                (*(oui_priv)).id = i;
                qdf_list_create((((&raw mut (*(oui_priv)).extension_list)) as *mut qdf_list_s), (((10 as i32)) as u32));
                qdf_mutex_create((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s), ((b"action_oui_allocate\0".as_ptr()) as *const u8), (58 as i32));
                (*((((&raw mut (*(psoc_priv)).oui_priv)) as *mut *mut action_oui_priv)).wrapping_offset((i) as isize)) = oui_priv;
            }
        }
        return (0 as u32);
    } // label: free_mem
    {
        j = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (i))) { break '__kf_loop_2; }
            oui_priv = (*((((&raw mut (*(psoc_priv)).oui_priv)) as *mut *mut action_oui_priv)).wrapping_offset((j) as isize));
            if (!(!(oui_priv).is_null())) {
                continue '__kf_loop_2;
            }
            qdf_list_destroy((((&raw mut (*(oui_priv)).extension_list)) as *mut qdf_list_s));
            qdf_mutex_destroy((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
            (*((((&raw mut (*(psoc_priv)).oui_priv)) as *mut *mut action_oui_priv)).wrapping_offset((j) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_priv);
        }
    }
    return (((2 as i32)) as u32);
    0 as u32
}

// source line 88
unsafe extern "C" fn action_oui_destroy(mut psoc_priv: *mut action_oui_psoc_priv) {
    let mut oui_priv: *mut action_oui_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_priv);
    let mut ext_priv: *mut action_oui_extension_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_extension_priv);
    let mut ext_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut status: u32 = 0 as u32;
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut i: u32 = 0 as u32;
    (*(psoc_priv)).total_extensions = (0 as u32);
    (*(psoc_priv)).max_extensions = (0 as u32);
    (*(psoc_priv)).host_only_extensions = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((26 as i32)) as u32)))) { break '__kf_loop_1; }
            oui_priv = (*((((&raw mut (*(psoc_priv)).oui_priv)) as *mut *mut action_oui_priv)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(psoc_priv)).oui_priv)) as *mut *mut action_oui_priv)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_priv);
            if (!(!(oui_priv).is_null())) {
                continue '__kf_loop_1;
            }
            ext_list = (((&raw mut (*(oui_priv)).extension_list)) as *mut qdf_list_s);
            qdf_mutex_acquire((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
            '__kf_loop_2: while (!(qdf_list_empty(ext_list))) {
                status = qdf_list_remove_front(ext_list, (((&raw mut (node))) as *mut *mut list_head));
                if (!((((0 as u32)) == (status)))) {
                    qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid delete in action: %u\0".as_ptr()) as *const u8), ((b"action_oui_destroy\0".as_ptr()) as *const u8), (*(oui_priv)).id);
                    break '__kf_loop_2;
                }
                ext_priv = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut action_oui_extension_priv) };
                __qdf_mem_free(((ext_priv) as *mut core::ffi::c_void));
                ext_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_extension_priv);
            }
            qdf_list_destroy(ext_list);
            qdf_mutex_release((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
            qdf_mutex_destroy((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
            __qdf_mem_free(((oui_priv) as *mut core::ffi::c_void));
            oui_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_priv);
        }
    }
}

// source line 131
unsafe extern "C" fn action_oui_load_config(mut psoc_priv: *mut action_oui_psoc_priv) {
    let mut psoc: *mut wlan_objmgr_psoc = (*(psoc_priv)).psoc;
    (*(psoc_priv)).action_oui_enable = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_ACTION_OUI_internal;
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_CONNECT_1X1_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((1 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_ITO_EXTENSION_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((2 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_CCKM_1X1_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((3 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_ITO_ALTERNATE_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((4 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_SWITCH_TO_11N_MODE_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((5 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_CONNECT_1X1_WITH_1_CHAIN_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((6 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_DISABLE_AGGRESSIVE_TX_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((21 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_DISABLE_AGGRESSIVE_EDCA_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((8 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_EXTEND_WOW_ITO_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((7 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_DISABLE_TWT_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((18 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_RECONN_ASSOCTIMEOUT_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((19 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_TAKE_ALL_BAND_INFO_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((9 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_11BE_ALLOW_LIST_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((10 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_DISABLE_DYNAMIC_QOS_NULL_TX_RATE_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((11 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_ENABLE_CTS2SELF_WITH_QOS_NULL_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((22 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_ENABLE_CTS2SELF_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((12 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_SEND_SMPS_FRAME_WITH_OMN_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((16 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_RESTRICT_MAX_MLO_LINKS_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((17 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_AUTH_ASSOC_6MBPS_2GHZ_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((20 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_DISABLE_BFORMEE_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((23 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_LIMIT_BW_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((13 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_DISABLE_AUX_LISTEN_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((24 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_DISABLE_DYNAMIC_SMPS_internal)) as *const u8), (((840 as i32)) as u32));
    qdf_str_lcopy((((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset(((25 as i32)) as isize))) as *mut u8), (((&raw mut (*(cfg_psoc_get_values(psoc))).__CFG_ACTION_OUI_SKIP_BCN_CH_MISMATCH_CHK_internal)) as *const u8), (((840 as i32)) as u32));
}

// source line 228
unsafe extern "C" fn action_oui_parse_config(mut psoc: *mut wlan_objmgr_psoc) {
    let mut status: u32 = 0 as u32;
    let mut id: u32 = 0 as u32;
    let mut str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut psoc_priv: *mut action_oui_psoc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_psoc_priv);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc\0".as_ptr()) as *const u8), ((b"action_oui_parse_config\0".as_ptr()) as *const u8));
        return;
    }
    psoc_priv = action_oui_psoc_get_priv(psoc);
    if (!(!(psoc_priv).is_null())) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv is NULL\0".as_ptr()) as *const u8), ((b"action_oui_parse_config\0".as_ptr()) as *const u8));
        return;
    }
    if (!((*(psoc_priv)).action_oui_enable)) {
        qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: action_oui is not enable\0".as_ptr()) as *const u8), ((b"action_oui_parse_config\0".as_ptr()) as *const u8));
        return;
    }
    {
        id = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((id) < ((((26 as i32)) as u32)))) { break '__kf_loop_1; }
            str = (((((((&raw mut (*(psoc_priv)).action_oui_str)) as *mut [u8; 840])).wrapping_offset((id) as isize))) as *mut u8);
            if (!((qdf_str_len(((str) as *const u8))) != 0)) {
                continue '__kf_loop_1;
            }
            status = action_oui_parse_string(psoc, ((str) as *const u8), id);
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse action_oui str: %u\0".as_ptr()) as *const u8), ((b"action_oui_parse_config\0".as_ptr()) as *const u8), id);
            }
        }
    }
    (*(psoc_priv)).max_extensions = (((((*(psoc_priv)).total_extensions).wrapping_sub((*(psoc_priv)).host_only_extensions))).wrapping_add((((10 as i32)) as u32)));
    qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: Extensions - Max: %d Total: %d host_only %d\0".as_ptr()) as *const u8), ((b"action_oui_parse_config\0".as_ptr()) as *const u8), (*(psoc_priv)).max_extensions, (*(psoc_priv)).total_extensions, (*(psoc_priv)).host_only_extensions);
}

// source line 273
unsafe extern "C" fn action_oui_send_config(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_priv: *mut action_oui_psoc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_psoc_priv);
    let mut status: u32 = 0 as u32;
    let mut id: u32 = 0 as u32;
    '__lbl_exit: {
        status = (((4 as i32)) as u32);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"action_oui_send_config\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        psoc_priv = action_oui_psoc_get_priv(psoc);
        if (!(!(psoc_priv).is_null())) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv is NULL\0".as_ptr()) as *const u8), ((b"action_oui_send_config\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        if (!((*(psoc_priv)).action_oui_enable)) {
            qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: action_oui is not enable\0".as_ptr()) as *const u8), ((b"action_oui_send_config\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        {
            id = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
                if !(((id) < ((((26 as i32)) as u32)))) { break '__kf_loop_1; }
                if ((id) >= ((((18 as i32)) as u32))) {
                    continue '__kf_loop_1;
                }
                if ((((id) == ((0 as u32)))) && ((((policy_mgr_is_hw_dbs_2x2_capable(psoc)) as i32)) != 0)) {
                    continue '__kf_loop_1;
                }
                status = action_oui_send(psoc_priv, id);
                if (!((((0 as u32)) == (status)))) {
                    qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send: %u\0".as_ptr()) as *const u8), ((b"action_oui_send_config\0".as_ptr()) as *const u8), id);
                }
            }
        }
    } // label: exit
    return status;
    0 as u32
}

// source line 311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn action_oui_psoc_create_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc_priv: *mut action_oui_psoc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_psoc_priv);
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        '__lbl_free_psoc_priv: {
            qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: enter\0".as_ptr()) as *const u8), ((b"action_oui_psoc_create_notification\0".as_ptr()) as *const u8));
            psoc_priv = ((__qdf_mem_malloc((22080u64), ((b"action_oui_psoc_create_notification\0".as_ptr()) as *const u8), (((318 as i32)) as u32))) as *mut action_oui_psoc_priv);
            if (!(!(psoc_priv).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_exit;
            }
            status = wlan_objmgr_psoc_component_obj_attach(psoc, (((28 as i32)) as u32), ((psoc_priv) as *mut core::ffi::c_void), (0 as u32));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach priv with psoc\0".as_ptr()) as *const u8), ((b"action_oui_psoc_create_notification\0".as_ptr()) as *const u8));
                break '__lbl_free_psoc_priv;
            }
            target_if_action_oui_register_tx_ops((((&raw mut (*(psoc_priv)).tx_ops)) as *mut action_oui_tx_ops));
            (*(psoc_priv)).psoc = psoc;
            action_oui_load_config(psoc_priv);
            qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: psoc priv attached\0".as_ptr()) as *const u8), ((b"action_oui_psoc_create_notification\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        } // label: free_psoc_priv
        __qdf_mem_free(((psoc_priv) as *mut core::ffi::c_void));
        status = (((4 as i32)) as u32);
    } // label: exit
    qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: exit\0".as_ptr()) as *const u8), ((b"action_oui_psoc_create_notification\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 346
#[unsafe(no_mangle)]
pub unsafe extern "C" fn action_oui_psoc_destroy_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc_priv: *mut action_oui_psoc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_psoc_priv);
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        psoc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_psoc_priv);
        status = (((16 as i32)) as u32);
        qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: enter\0".as_ptr()) as *const u8), ((b"action_oui_psoc_destroy_notification\0".as_ptr()) as *const u8));
        psoc_priv = action_oui_psoc_get_priv(psoc);
        if (!(!(psoc_priv).is_null())) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv is NULL\0".as_ptr()) as *const u8), ((b"action_oui_psoc_destroy_notification\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        status = wlan_objmgr_psoc_component_obj_detach(psoc, (((28 as i32)) as u32), ((psoc_priv) as *mut core::ffi::c_void));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach priv with psoc\0".as_ptr()) as *const u8), ((b"action_oui_psoc_destroy_notification\0".as_ptr()) as *const u8));
        }
        __qdf_mem_free(((psoc_priv) as *mut core::ffi::c_void));
    } // label: exit
    qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: exit\0".as_ptr()) as *const u8), ((b"action_oui_psoc_destroy_notification\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn action_oui_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) {
    let mut psoc_priv: *mut action_oui_psoc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_psoc_priv);
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        status = (((16 as i32)) as u32);
        qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: enter\0".as_ptr()) as *const u8), ((b"action_oui_psoc_enable\0".as_ptr()) as *const u8));
        psoc_priv = action_oui_psoc_get_priv(psoc);
        if (!(!(psoc_priv).is_null())) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv is NULL\0".as_ptr()) as *const u8), ((b"action_oui_psoc_enable\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        status = action_oui_allocate(psoc_priv);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to alloc action_oui\0".as_ptr()) as *const u8), ((b"action_oui_psoc_enable\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        action_oui_parse_config(psoc);
        action_oui_send_config(psoc);
    } // label: exit
    qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: exit\0".as_ptr()) as *const u8), ((b"action_oui_psoc_enable\0".as_ptr()) as *const u8));
}

// source line 396
#[unsafe(no_mangle)]
pub unsafe extern "C" fn action_oui_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) {
    let mut psoc_priv: *mut action_oui_psoc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_psoc_priv);
    '__lbl_exit: {
        qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: enter\0".as_ptr()) as *const u8), ((b"action_oui_psoc_disable\0".as_ptr()) as *const u8));
        psoc_priv = action_oui_psoc_get_priv(psoc);
        if (!(!(psoc_priv).is_null())) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv is NULL\0".as_ptr()) as *const u8), ((b"action_oui_psoc_disable\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        action_oui_destroy(psoc_priv);
    } // label: exit
    qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: exit\0".as_ptr()) as *const u8), ((b"action_oui_psoc_disable\0".as_ptr()) as *const u8));
}

// source line 413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_action_oui_search(mut psoc: *mut wlan_objmgr_psoc, mut attr: *mut action_oui_search_attr, mut action_id: u32) -> bool {
    let mut psoc_priv: *mut action_oui_psoc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_psoc_priv);
    let mut found: bool = false;
    '__lbl_exit: {
        found = ((0 as i32)) != 0;
        if (((!(!(psoc).is_null()))) || ((!(!(attr).is_null())))) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc or search attrs\0".as_ptr()) as *const u8), ((b"wlan_action_oui_search\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        if ((action_id) >= ((((26 as i32)) as u32))) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid action_oui id: %u\0".as_ptr()) as *const u8), ((b"wlan_action_oui_search\0".as_ptr()) as *const u8), action_id);
            break '__lbl_exit;
        }
        psoc_priv = action_oui_psoc_get_priv(psoc);
        if (!(!(psoc_priv).is_null())) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv is NULL\0".as_ptr()) as *const u8), ((b"wlan_action_oui_search\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        found = action_oui_search(psoc_priv, attr, action_id);
    } // label: exit
    return found;
    false
}

// source line 443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_action_oui_cleanup(mut psoc_priv: *mut action_oui_psoc_priv, mut action_id: u32) -> u32 {
    let mut oui_priv: *mut action_oui_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_priv);
    let mut ext_priv: *mut action_oui_extension_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_extension_priv);
    let mut ext_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut status: u32 = 0 as u32;
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if ((action_id) >= ((((26 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    oui_priv = (*((((&raw mut (*(psoc_priv)).oui_priv)) as *mut *mut action_oui_priv)).wrapping_offset((action_id) as isize));
    if (!(!(oui_priv).is_null())) {
        return (0 as u32);
    }
    ext_list = (((&raw mut (*(oui_priv)).extension_list)) as *mut qdf_list_s);
    qdf_mutex_acquire((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
    '__kf_loop_1: while (!(qdf_list_empty(ext_list))) {
        status = qdf_list_remove_front(ext_list, (((&raw mut (node))) as *mut *mut list_head));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid delete in action: %u\0".as_ptr()) as *const u8), ((b"wlan_action_oui_cleanup\0".as_ptr()) as *const u8), (*(oui_priv)).id);
            break '__kf_loop_1;
        }
        ext_priv = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut action_oui_extension_priv) };
        __qdf_mem_free(((ext_priv) as *mut core::ffi::c_void));
        ext_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_extension_priv);
        if ((*(psoc_priv)).total_extensions) != 0 {
            { let __lp = ((&raw mut (*(psoc_priv)).total_extensions)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        } else {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected total_extensions 0\0".as_ptr()) as *const u8), ((b"wlan_action_oui_cleanup\0".as_ptr()) as *const u8));
        }
        if ((action_id) >= ((((18 as i32)) as u32))) {
            if (!(((*(psoc_priv)).host_only_extensions) != 0)) {
                qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected total host extensions\0".as_ptr()) as *const u8), ((b"wlan_action_oui_cleanup\0".as_ptr()) as *const u8));
            } else {
                { let __lp = ((&raw mut (*(psoc_priv)).host_only_extensions)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
    return (0 as u32);
}

// source line 491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_action_oui_is_empty(mut psoc: *mut wlan_objmgr_psoc, mut action_id: u32) -> bool {
    let mut psoc_priv: *mut action_oui_psoc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_psoc_priv);
    let mut empty: bool = false;
    '__lbl_exit: {
        empty = ((1 as i32)) != 0;
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc\0".as_ptr()) as *const u8), ((b"wlan_action_oui_is_empty\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        if ((action_id) >= ((((26 as i32)) as u32))) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid action_oui id: %u\0".as_ptr()) as *const u8), ((b"wlan_action_oui_is_empty\0".as_ptr()) as *const u8), action_id);
            break '__lbl_exit;
        }
        psoc_priv = action_oui_psoc_get_priv(psoc);
        if (!(!(psoc_priv).is_null())) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv is NULL\0".as_ptr()) as *const u8), ((b"wlan_action_oui_is_empty\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        empty = action_oui_is_empty(psoc_priv, action_id);
    } // label: exit
    return empty;
    false
}

