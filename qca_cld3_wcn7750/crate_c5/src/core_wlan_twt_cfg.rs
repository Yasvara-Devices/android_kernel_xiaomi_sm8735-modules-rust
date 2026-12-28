// ===========================================================================
// LAYER 1: Module Core Logic — wlan_twt_cfg
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/twt/core/src/wlan_twt_cfg.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_init(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_psoc_priv_obj);
    let mut twt_cfg: *mut twt_mc_cfg_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_mc_cfg_params);
    let mut bcast_conf: u32 = 0 as u32;
    let mut rtwt_conf: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"wlan_twt_cfg_init\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    twt_psoc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_cfg_init\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    twt_cfg = (((&raw mut (*(twt_psoc)).cfg_params)) as *mut twt_mc_cfg_params);
    bcast_conf = (*(cfg_psoc_get_values(psoc))).__CFG_BCAST_TWT_REQ_RESP_internal;
    rtwt_conf = (*(cfg_psoc_get_values(psoc))).__CFG_RTWT_REQ_RESP_internal;
    (*(twt_cfg)).enable_twt = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_TWT_internal;
    (*(twt_cfg)).twt_requestor = (*(cfg_psoc_get_values(psoc))).__CFG_TWT_REQUESTOR_internal;
    (*(twt_cfg)).twt_responder = (*(cfg_psoc_get_values(psoc))).__CFG_TWT_RESPONDER_internal;
    (*(twt_cfg)).twt_responder_orig = (*(cfg_psoc_get_values(psoc))).__CFG_TWT_RESPONDER_internal;
    (*(twt_cfg)).twt_congestion_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_TWT_CONGESTION_TIMEOUT_internal;
    (*(twt_cfg)).bcast_requestor_enabled = (((bcast_conf) & ((((1 as i32)) as u32)))) != 0;
    (*(twt_cfg)).bcast_responder_enabled = (((((bcast_conf) >> (((1 as i32)) as u32))) & ((((1 as i32)) as u32)))) != 0;
    (*(twt_cfg)).enable_twt_24ghz = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_TWT_24GHZ_internal;
    (*(twt_cfg)).flex_twt_sched = ((1 as i32)) != 0;
    (*(twt_cfg)).is_twt_enabled_in_11n = (*(cfg_psoc_get_values(psoc))).__CFG_TWT_ENABLE_IN_11N_internal;
    (*(twt_cfg)).req_flag = ((0 as i32)) != 0;
    (*(twt_cfg)).res_flag = ((0 as i32)) != 0;
    (*(twt_cfg)).rtwt_requestor_enabled = (((rtwt_conf) & ((((1 as i32)) as u32)))) != 0;
    (*(twt_cfg)).rtwt_responder_enabled = (((((rtwt_conf) >> (((1 as i32)) as u32))) & ((((1 as i32)) as u32)))) != 0;
    __qdf_trace_noop((((150 as i32)) as u32), ((b"req: %d resp: %d bcast_resp:%d\0".as_ptr()) as *const u8), (((*(twt_cfg)).twt_requestor) as i32), (((*(twt_cfg)).twt_responder) as i32), (((*(twt_cfg)).bcast_responder_enabled) as i32));
    return (0 as u32);
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_deinit(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_psoc_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"wlan_twt_cfg_deinit\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    twt_psoc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_cfg_deinit\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mem_zero((((((&raw mut (*(twt_psoc)).cfg_params)) as *mut twt_mc_cfg_params)) as *mut core::ffi::c_void), (((20u64)) as u32));
    return (0 as u32);
}

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_update(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut twt_psoc: *mut twt_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_psoc_priv_obj);
    let mut twt_cfg: *mut twt_mc_cfg_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_mc_cfg_params);
    let mut tgt_caps: *mut twt_tgt_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_tgt_caps);
    let mut enable_twt: bool = false;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"wlan_twt_cfg_update\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    twt_psoc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((44 as i32)) as u32))) as *mut twt_psoc_priv_obj);
    if (!(!(twt_psoc).is_null())) {
        qdf_trace_msg((((150 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null twt psoc priv obj\0".as_ptr()) as *const u8), ((b"wlan_twt_cfg_update\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    twt_cfg = (((&raw mut (*(twt_psoc)).cfg_params)) as *mut twt_mc_cfg_params);
    tgt_caps = (((&raw mut (*(twt_psoc)).twt_caps)) as *mut twt_tgt_caps);
    enable_twt = (*(twt_cfg)).enable_twt;
    (*(twt_cfg)).twt_requestor = ((if (((((*(tgt_caps)).twt_requestor) as i32)) < ((((((((enable_twt) as i32)) != 0) && (((((*(twt_cfg)).twt_requestor) as i32)) != 0))) as i32))) { (((*(tgt_caps)).twt_requestor) as i32) } else { (((((((enable_twt) as i32)) != 0) && (((((*(twt_cfg)).twt_requestor) as i32)) != 0))) as i32) })) != 0;
    (*(twt_cfg)).twt_responder = ((if (((((*(tgt_caps)).twt_responder) as i32)) < ((((((((enable_twt) as i32)) != 0) && (((((*(twt_cfg)).twt_responder) as i32)) != 0))) as i32))) { (((*(tgt_caps)).twt_responder) as i32) } else { (((((((enable_twt) as i32)) != 0) && (((((*(twt_cfg)).twt_responder) as i32)) != 0))) as i32) })) != 0;
    (*(twt_cfg)).twt_responder_orig = (*(twt_cfg)).twt_responder;
    (*(twt_cfg)).bcast_requestor_enabled = ((if ((((((((*(tgt_caps)).twt_bcast_req_support) as i32)) != 0) || (((((*(tgt_caps)).legacy_bcast_twt_support) as i32)) != 0))) < ((((((enable_twt) as i32)) != 0) && (((((*(twt_cfg)).bcast_requestor_enabled) as i32)) != 0)))) { ((((((((*(tgt_caps)).twt_bcast_req_support) as i32)) != 0) || (((((*(tgt_caps)).legacy_bcast_twt_support) as i32)) != 0))) as i32) } else { (((((((enable_twt) as i32)) != 0) && (((((*(twt_cfg)).bcast_requestor_enabled) as i32)) != 0))) as i32) })) != 0;
    (*(twt_cfg)).bcast_responder_enabled = ((if ((((((((*(tgt_caps)).twt_bcast_res_support) as i32)) != 0) || (((((*(tgt_caps)).legacy_bcast_twt_support) as i32)) != 0))) < ((((((enable_twt) as i32)) != 0) && (((((*(twt_cfg)).bcast_responder_enabled) as i32)) != 0)))) { ((((((((*(tgt_caps)).twt_bcast_res_support) as i32)) != 0) || (((((*(tgt_caps)).legacy_bcast_twt_support) as i32)) != 0))) as i32) } else { (((((((enable_twt) as i32)) != 0) && (((((*(twt_cfg)).bcast_responder_enabled) as i32)) != 0))) as i32) })) != 0;
    (*(twt_cfg)).flex_twt_sched = (((((enable_twt) as i32)) != 0) && ((((ucfg_mlme_is_flexible_twt_enabled(psoc)) as i32)) != 0));
    __qdf_trace_noop((((150 as i32)) as u32), ((b"req: %d resp: %d bcast_req: %d bcast_resp: %d flex_twt %d\0".as_ptr()) as *const u8), (((*(twt_cfg)).twt_requestor) as i32), (((*(twt_cfg)).twt_responder) as i32), (((*(twt_cfg)).bcast_requestor_enabled) as i32), (((*(twt_cfg)).bcast_responder_enabled) as i32), (((*(twt_cfg)).flex_twt_sched) as i32));
    return (0 as u32);
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_get_requestor(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        (*(val)) = ((1 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc_obj)).cfg_params).twt_requestor;
    return (0 as u32);
}

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_get_responder(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        (*(val)) = ((1 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc_obj)).cfg_params).twt_responder;
    return (0 as u32);
}

// source line 178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_reset_responder(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        ((*(twt_psoc_obj)).cfg_params).twt_responder = ((1 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    ((*(twt_psoc_obj)).cfg_params).twt_responder = ((*(twt_psoc_obj)).cfg_params).twt_responder_orig;
    return (0 as u32);
}

// source line 196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_set_responder(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    ((*(twt_psoc_obj)).cfg_params).twt_responder = val;
    return (0 as u32);
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_is_twt_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ((*(twt_psoc_obj)).cfg_params).enable_twt;
}

// source line 221
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_get_congestion_timeout(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        (*(val)) = (((100 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc_obj)).cfg_params).twt_congestion_timeout;
    return (0 as u32);
}

// source line 238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_set_congestion_timeout(mut psoc: *mut wlan_objmgr_psoc, mut val: u32) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    ((*(twt_psoc_obj)).cfg_params).twt_congestion_timeout = val;
    return (0 as u32);
}

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_get_requestor_flag(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc_obj)).cfg_params).req_flag;
    return (0 as u32);
}

// source line 268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_set_requestor_flag(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    ((*(twt_psoc_obj)).cfg_params).req_flag = val;
    return (0 as u32);
}

// source line 282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_get_responder_flag(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc_obj)).cfg_params).res_flag;
    return (0 as u32);
}

// source line 296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_set_responder_flag(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    ((*(twt_psoc_obj)).cfg_params).res_flag = val;
    return (0 as u32);
}

// source line 310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_get_flex_sched(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        (*(val)) = ((1 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc_obj)).cfg_params).flex_twt_sched;
    return (0 as u32);
}

// source line 326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_get_24ghz_enabled(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        (*(val)) = ((1 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc_obj)).cfg_params).enable_twt_24ghz;
    return (0 as u32);
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_get_bcast_requestor(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        let mut b_req_res: u32 = (((1 as i32)) as u32);
        (*(val)) = (((b_req_res) & ((((1 as i32)) as u32)))) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc_obj)).cfg_params).bcast_requestor_enabled;
    return (0 as u32);
}

// source line 361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_get_bcast_responder(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        let mut b_req_res: u32 = (((1 as i32)) as u32);
        (*(val)) = (((((b_req_res) >> (((1 as i32)) as u32))) & ((((1 as i32)) as u32)))) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc_obj)).cfg_params).bcast_responder_enabled;
    return (0 as u32);
}

// source line 380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_get_rtwt_requestor(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        let mut rtwt_req_res: u32 = (0 as u32);
        (*(val)) = (((rtwt_req_res) & ((((1 as i32)) as u32)))) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc_obj)).cfg_params).rtwt_requestor_enabled;
    return (0 as u32);
}

// source line 399
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_get_rtwt_responder(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        let mut rtwt_req_res: u32 = (0 as u32);
        (*(val)) = (((((rtwt_req_res) >> (((1 as i32)) as u32))) & ((((1 as i32)) as u32)))) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc_obj)).cfg_params).rtwt_responder_enabled;
    return (0 as u32);
}

// source line 418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_cfg_get_support_in_11n_mode(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_psoc_priv_obj);
    let mut twt_cfg: *mut twt_mc_cfg_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_mc_cfg_params);
    let mut tgt_caps: *mut twt_tgt_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_tgt_caps);
    let mut enable_twt: bool = false;
    twt_psoc_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    (*(val)) = ((*(twt_psoc_obj)).cfg_params).is_twt_enabled_in_11n;
    twt_cfg = (((&raw mut (*(twt_psoc_obj)).cfg_params)) as *mut twt_mc_cfg_params);
    tgt_caps = (((&raw mut (*(twt_psoc_obj)).twt_caps)) as *mut twt_tgt_caps);
    enable_twt = (*(twt_cfg)).enable_twt;
    (*(val)) = ((if (((((*(tgt_caps)).twt_requestor) as i32)) < ((((((((((enable_twt) as i32)) != 0) && (((((*(twt_cfg)).twt_requestor) as i32)) != 0))) && (((((*(val))) as i32)) != 0))) as i32))) { (((*(tgt_caps)).twt_requestor) as i32) } else { (((((((((enable_twt) as i32)) != 0) && (((((*(twt_cfg)).twt_requestor) as i32)) != 0))) && (((((*(val))) as i32)) != 0))) as i32) })) != 0;
    return (0 as u32);
}

// source line 444
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_get_restricted_support(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut bool) -> u32 {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_psoc_priv_obj);
    let mut twt_cfg: *mut twt_mc_cfg_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_mc_cfg_params);
    let mut tgt_caps: *mut twt_tgt_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_tgt_caps);
    let mut enable_twt: bool = false;
    twt_psoc_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (!(!(twt_psoc_obj).is_null())) {
        (*(val)) = ((0 as i32)) != 0;
        return (((4 as i32)) as u32);
    }
    twt_cfg = (((&raw mut (*(twt_psoc_obj)).cfg_params)) as *mut twt_mc_cfg_params);
    tgt_caps = (((&raw mut (*(twt_psoc_obj)).twt_caps)) as *mut twt_tgt_caps);
    enable_twt = (*(twt_cfg)).enable_twt;
    (*(val)) = ((if ((((((((*(tgt_caps)).twt_bcast_req_support) as i32)) != 0) && (((((*(tgt_caps)).restricted_twt_support) as i32)) != 0))) < (((((((((*(twt_cfg)).bcast_requestor_enabled) as i32)) != 0) && (((((*(twt_cfg)).rtwt_requestor_enabled) as i32)) != 0))) && ((((enable_twt) as i32)) != 0)))) { ((((((((*(tgt_caps)).twt_bcast_req_support) as i32)) != 0) && (((((*(tgt_caps)).restricted_twt_support) as i32)) != 0))) as i32) } else { ((((((((((*(twt_cfg)).bcast_requestor_enabled) as i32)) != 0) && (((((*(twt_cfg)).rtwt_requestor_enabled) as i32)) != 0))) && ((((enable_twt) as i32)) != 0))) as i32) })) != 0;
    return (0 as u32);
}

// source line 471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_twt_get_pmo_allowed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut twt_psoc_obj: *mut twt_psoc_priv_obj = wlan_twt_psoc_get_comp_private_obj(psoc);
    if (((!(!(twt_psoc_obj).is_null()))) || (((*(twt_psoc_obj)).twt_pmo_disabled) != 0)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

