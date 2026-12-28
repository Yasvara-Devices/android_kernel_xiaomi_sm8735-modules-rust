// ===========================================================================
// LAYER 1: Module Core Logic — wlan_epcs_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/src/wlan_epcs_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut default_epcs_edca: [ac_param_record; 4] = unsafe { { let mut __init: [ac_param_record; 4] = core::mem::zeroed();
__init[0].aci_aifsn = (((112 as i32)) as u8);
__init[0].ecw_min_max = (((89 as i32)) as u8);
__init[0].txop_limit = (((79 as i32)) as u16);
__init[1].aci_aifsn = (((48 as i32)) as u8);
__init[1].ecw_min_max = (((89 as i32)) as u8);
__init[1].txop_limit = (((79 as i32)) as u16);
__init[2].aci_aifsn = (((32 as i32)) as u8);
__init[2].ecw_min_max = (((69 as i32)) as u8);
__init[2].txop_limit = (((128 as i32)) as u16);
__init[3].aci_aifsn = (((32 as i32)) as u8);
__init[3].ecw_min_max = (((52 as i32)) as u8);
__init[3].txop_limit = (((65 as i32)) as u16);
__init } };
}
use __globals::default_epcs_edca;

// source line 49
unsafe extern "C" fn epcs_get_event_str(mut event: u32) -> *const u8 {
    if ((event) > ((((6 as i32)) as u32))) {
        return ((b"\0".as_ptr()) as *const u8);
    }
    match ((event) as i128) {
        0 => '__kf_sw_1: {
            return ((b"WLAN_EPCS_EV_ACTION_FRAME_RX_REQ\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"WLAN_EPCS_EV_ACTION_FRAME_TX_RESP\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"WLAN_EPCS_EV_ACTION_FRAME_TX_REQ\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"WLAN_EPCS_EV_ACTION_FRAME_RX_RESP\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"WLAN_EPCS_EV_ACTION_FRAME_RX_TEARDOWN\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"WLAN_EPCS_EV_ACTION_FRAME_TX_TEARDOWN\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 67
unsafe extern "C" fn epcs_gen_dialog_token(mut epcs_info: *mut wlan_mlo_peer_epcs_info) -> u8 {
    if (!(!(epcs_info).is_null())) {
        return (0 as u8);
    }
    if (((((*(epcs_info)).self_gen_dialog_token) as i32)) == ((255 as i32))) {
        (*(epcs_info)).self_gen_dialog_token = (((1 as i32)) as u8);
    } else {
        { let __lp = ((&raw mut (*(epcs_info)).self_gen_dialog_token)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u8)); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"gen dialog token %d\0".as_ptr()) as *const u8), (((*(epcs_info)).self_gen_dialog_token) as i32));
    return (*(epcs_info)).self_gen_dialog_token;
}

// source line 82
unsafe extern "C" fn epcs_update_ac_value(mut edca: *mut sSirMacEdcaParamRecord, mut epcs: *mut ac_param_record) {
    sSirMacAciAifsn::__bf_set_rsvd((((&raw mut (*(edca)).aci)) as *mut sSirMacAciAifsn), ((((((((core::ptr::read_unaligned(((&raw mut (*(epcs)).aci_aifsn)) as *const u8)) as i32)) >> (((7 as i32)) as u32))) & ((1 as i32)))) as u8));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut (*(edca)).aci)) as *mut sSirMacAciAifsn), ((((((((core::ptr::read_unaligned(((&raw mut (*(epcs)).aci_aifsn)) as *const u8)) as i32)) >> (((5 as i32)) as u32))) & ((3 as i32)))) as u8));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut (*(edca)).aci)) as *mut sSirMacAciAifsn), ((((((((core::ptr::read_unaligned(((&raw mut (*(epcs)).aci_aifsn)) as *const u8)) as i32)) >> (((4 as i32)) as u32))) & ((1 as i32)))) as u8));
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut (*(edca)).aci)) as *mut sSirMacAciAifsn), ((((((core::ptr::read_unaligned(((&raw mut (*(epcs)).aci_aifsn)) as *const u8)) as i32)) & ((15 as i32)))) as u8));
    sSirMacCW::__bf_set_max((((&raw mut (*(edca)).cw)) as *mut sSirMacCW), ((((((((core::ptr::read_unaligned(((&raw mut (*(epcs)).ecw_min_max)) as *const u8)) as i32)) >> (((4 as i32)) as u32))) & ((15 as i32)))) as u8));
    sSirMacCW::__bf_set_min((((&raw mut (*(edca)).cw)) as *mut sSirMacCW), ((((((core::ptr::read_unaligned(((&raw mut (*(epcs)).ecw_min_max)) as *const u8)) as i32)) & ((15 as i32)))) as u8));
    core::ptr::write_unaligned(((&raw mut (*(edca)).txoplimit)) as *mut u16, core::ptr::read_unaligned(((&raw mut (*(epcs)).txop_limit)) as *const u16));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"edca rsvd %d, aci %d, acm %d, aifsn %d, cwmax %d, cwmin %d\0".as_ptr()) as *const u8), ((sSirMacAciAifsn::__bf_get_rsvd((((&raw mut (*(edca)).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_aci((((&raw mut (*(edca)).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_acm((((&raw mut (*(edca)).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut (*(edca)).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacCW::__bf_get_max((((&raw mut (*(edca)).cw)) as *const sSirMacCW))) as i32), ((sSirMacCW::__bf_get_min((((&raw mut (*(edca)).cw)) as *const sSirMacCW))) as i32));
}

// source line 99
unsafe extern "C" fn epcs_update_mu_ac_value(mut edca: *mut sSirMacEdcaParamRecord, mut epcs: *mut muac_param_record) {
    sSirMacAciAifsn::__bf_set_rsvd((((&raw mut (*(edca)).aci)) as *mut sSirMacAciAifsn), ((((((((core::ptr::read_unaligned(((&raw mut (*(epcs)).aci_aifsn)) as *const u8)) as i32)) >> (((7 as i32)) as u32))) & ((1 as i32)))) as u8));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut (*(edca)).aci)) as *mut sSirMacAciAifsn), ((((((((core::ptr::read_unaligned(((&raw mut (*(epcs)).aci_aifsn)) as *const u8)) as i32)) >> (((5 as i32)) as u32))) & ((3 as i32)))) as u8));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut (*(edca)).aci)) as *mut sSirMacAciAifsn), ((((((((core::ptr::read_unaligned(((&raw mut (*(epcs)).aci_aifsn)) as *const u8)) as i32)) >> (((4 as i32)) as u32))) & ((1 as i32)))) as u8));
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut (*(edca)).aci)) as *mut sSirMacAciAifsn), ((((((core::ptr::read_unaligned(((&raw mut (*(epcs)).aci_aifsn)) as *const u8)) as i32)) & ((15 as i32)))) as u8));
    sSirMacCW::__bf_set_max((((&raw mut (*(edca)).cw)) as *mut sSirMacCW), ((((((((core::ptr::read_unaligned(((&raw mut (*(epcs)).ecw_min_max)) as *const u8)) as i32)) >> (((4 as i32)) as u32))) & ((15 as i32)))) as u8));
    sSirMacCW::__bf_set_min((((&raw mut (*(edca)).cw)) as *mut sSirMacCW), ((((((core::ptr::read_unaligned(((&raw mut (*(epcs)).ecw_min_max)) as *const u8)) as i32)) & ((15 as i32)))) as u8));
    core::ptr::write_unaligned(((&raw mut (*(edca)).txoplimit)) as *mut u16, ((core::ptr::read_unaligned(((&raw mut (*(epcs)).mu_edca_timer)) as *const u8)) as u16));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"muac rsvd %d, aci %d, acm %d, aifsn %d, cwmax %d, cwmin %d\0".as_ptr()) as *const u8), ((sSirMacAciAifsn::__bf_get_rsvd((((&raw mut (*(edca)).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_aci((((&raw mut (*(edca)).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_acm((((&raw mut (*(edca)).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut (*(edca)).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacCW::__bf_get_max((((&raw mut (*(edca)).cw)) as *const sSirMacCW))) as i32), ((sSirMacCW::__bf_get_min((((&raw mut (*(edca)).cw)) as *const sSirMacCW))) as i32));
}

// source line 117
unsafe extern "C" fn epcs_update_def_edca_param(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut edca: [sSirMacEdcaParamRecord; 4] = { let mut __init: [sSirMacEdcaParamRecord; 4] = core::mem::zeroed();
__init };
    mac_ctx = ((__cds_get_context((((53 as i32)) as u32), ((b"epcs_update_def_edca_param\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            epcs_update_ac_value((((((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))) as *mut sSirMacEdcaParamRecord), (((((((&raw mut (default_epcs_edca))) as *mut ac_param_record)).wrapping_offset((i) as isize))) as *mut ac_param_record));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).no_ack)) as *mut u8, (*((((&raw mut (*(mac_ctx)).no_ack_policy_cfg)) as *mut u8)).wrapping_offset((i) as isize)));
        }
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"using default edca info\0".as_ptr()) as *const u8));
    return lim_send_epcs_update_edca_params(vdev, (((&raw mut (edca))) as *mut sSirMacEdcaParamRecord), ((0 as i32)) != 0);
}

// source line 137
unsafe extern "C" fn epcs_update_edca_param(mut vdev: *mut wlan_objmgr_vdev, mut edca_ie: *mut edca_ie) -> u32 {
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut ac_record: *mut ac_param_record = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ac_param_record);
    let mut edca: [sSirMacEdcaParamRecord; 4] = { let mut __init: [sSirMacEdcaParamRecord; 4] = core::mem::zeroed();
__init };
    let mut i: i32 = 0 as i32;
    mac_ctx = ((__cds_get_context((((53 as i32)) as u32), ((b"epcs_update_edca_param\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    if ((((((core::ptr::read_unaligned(((&raw mut (*(edca_ie)).ie)) as *const u8)) as i32)) != ((12 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(edca_ie)).len)) as *const u8)) as i32)) != ((18 as i32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"edca info is not valid or not exist\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ac_record = (((&raw mut (*(edca_ie)).ac_record)) as *mut ac_param_record);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            epcs_update_ac_value((((((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))) as *mut sSirMacEdcaParamRecord), ((((ac_record).wrapping_offset((i) as isize))) as *mut ac_param_record));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).no_ack)) as *mut u8, (*((((&raw mut (*(mac_ctx)).no_ack_policy_cfg)) as *mut u8)).wrapping_offset((i) as isize)));
        }
    }
    return lim_send_epcs_update_edca_params(vdev, (((&raw mut (edca))) as *mut sSirMacEdcaParamRecord), ((0 as i32)) != 0);
}

// source line 165
unsafe extern "C" fn epcs_update_ven_wmm_param(mut vdev: *mut wlan_objmgr_vdev, mut ven_wme_ie: *mut u8) -> u32 {
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut wmm_para: sDot11fIEWMMParams = { let mut __init: sDot11fIEWMMParams = core::mem::zeroed();
__init.present = (0 as u8);
__init };
    let mut edca: [sSirMacEdcaParamRecord; 4] = { let mut __init: [sSirMacEdcaParamRecord; 4] = core::mem::zeroed();
__init };
    let mut status: u32 = 0 as u32;
    mac_ctx = ((__cds_get_context((((53 as i32)) as u32), ((b"epcs_update_ven_wmm_param\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    status = dot11f_unpack_ie_wmm_params(((mac_ctx) as *mut core::ffi::c_void), (ven_wme_ie).wrapping_offset(((7 as i32)) as isize), (((24 as i32)) as u8), (((&raw mut (wmm_para))) as *mut sDot11fIEWMMParams), ((0 as i32)) != 0);
    if ((status) != ((0 as u32))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"EPCS parsing wmm ie error\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    sSirMacAciAifsn::__bf_set_rsvd((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_unused1((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acbe_aci((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acbe_acm((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acbe_aifsn((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacCW::__bf_set_max((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).cw)) as *mut sSirMacCW), sDot11fIEWMMParams::__bf_get_acbe_acwmax((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacCW::__bf_set_min((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).cw)) as *mut sSirMacCW), sDot11fIEWMMParams::__bf_get_acbe_acwmin((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).txoplimit)) as *mut u16, (wmm_para).acbe_txoplimit);
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).no_ack)) as *mut u8, (*((((&raw mut (*(mac_ctx)).no_ack_policy_cfg)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"WMM BE aci %d, acm %d, aifsn %d, cwmax %d, cwmin %d\0".as_ptr()) as *const u8), ((sSirMacAciAifsn::__bf_get_aci((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32), ((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32));
    sSirMacAciAifsn::__bf_set_rsvd((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_unused2((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acbk_aci((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acbk_acm((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acbk_aifsn((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacCW::__bf_set_max((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).cw)) as *mut sSirMacCW), sDot11fIEWMMParams::__bf_get_acbk_acwmax((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacCW::__bf_set_min((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).cw)) as *mut sSirMacCW), sDot11fIEWMMParams::__bf_get_acbk_acwmin((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).txoplimit)) as *mut u16, (wmm_para).acbk_txoplimit);
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).no_ack)) as *mut u8, (*((((&raw mut (*(mac_ctx)).no_ack_policy_cfg)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"WMM BK aci %d, acm %d, aifsn %d, cwmax %d, cwmin %d\0".as_ptr()) as *const u8), ((sSirMacAciAifsn::__bf_get_aci((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32), ((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32));
    sSirMacAciAifsn::__bf_set_rsvd((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_unused3((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acvi_aci((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acvi_acm((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acvi_aifsn((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacCW::__bf_set_max((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).cw)) as *mut sSirMacCW), sDot11fIEWMMParams::__bf_get_acvi_acwmax((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacCW::__bf_set_min((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).cw)) as *mut sSirMacCW), sDot11fIEWMMParams::__bf_get_acvi_acwmin((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).txoplimit)) as *mut u16, (wmm_para).acvi_txoplimit);
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).no_ack)) as *mut u8, (*((((&raw mut (*(mac_ctx)).no_ack_policy_cfg)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"WMM VI aci %d, acm %d, aifsn %d, cwmax %d, cwmin %d\0".as_ptr()) as *const u8), ((sSirMacAciAifsn::__bf_get_aci((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32), ((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32));
    sSirMacAciAifsn::__bf_set_rsvd((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_unused4((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acvo_aci((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acvo_acm((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acvo_aifsn((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacCW::__bf_set_max((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).cw)) as *mut sSirMacCW), sDot11fIEWMMParams::__bf_get_acvo_acwmax((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    sSirMacCW::__bf_set_min((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).cw)) as *mut sSirMacCW), sDot11fIEWMMParams::__bf_get_acvo_acwmin((((&raw mut (wmm_para))) as *const sDot11fIEWMMParams)));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).txoplimit)) as *mut u16, (wmm_para).acvo_txoplimit);
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).no_ack)) as *mut u8, (*((((&raw mut (*(mac_ctx)).no_ack_policy_cfg)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"WMM VO aci %d, acm %d, aifsn %d, cwmax %d, cwmin %d\0".as_ptr()) as *const u8), ((sSirMacAciAifsn::__bf_get_aci((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32), ((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32), ((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32));
    return lim_send_epcs_update_edca_params(vdev, (((&raw mut (edca))) as *mut sSirMacEdcaParamRecord), ((0 as i32)) != 0);
}

// source line 253
unsafe extern "C" fn epcs_update_mu_edca_param(mut vdev: *mut wlan_objmgr_vdev, mut muedca: *mut muedca_ie) -> u32 {
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut mu_record: *mut muac_param_record = (core::ptr::null_mut::<core::ffi::c_void>() as *mut muac_param_record);
    let mut edca: [sSirMacEdcaParamRecord; 4] = { let mut __init: [sSirMacEdcaParamRecord; 4] = core::mem::zeroed();
__init };
    let mut i: i32 = 0 as i32;
    if ((((((core::ptr::read_unaligned(((&raw mut (*(muedca)).elem_id)) as *const u8)) as i32)) != ((255 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(muedca)).elem_len)) as *const u8)) as i32)) != ((14 as i32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"mu edca info for epcs is not valid or not exist\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    mac_ctx = ((__cds_get_context((((53 as i32)) as u32), ((b"epcs_update_mu_edca_param\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    mu_record = (((&raw mut (*(muedca)).mu_record)) as *mut muac_param_record);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            epcs_update_mu_ac_value((((((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))) as *mut sSirMacEdcaParamRecord), ((((mu_record).wrapping_offset((i) as isize))) as *mut muac_param_record));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (edca))) as *mut sSirMacEdcaParamRecord)).wrapping_offset((i) as isize))).no_ack)) as *mut u8, (*((((&raw mut (*(mac_ctx)).no_ack_policy_cfg)) as *mut u8)).wrapping_offset((i) as isize)));
        }
    }
    return lim_send_epcs_update_edca_params(vdev, (((&raw mut (edca))) as *mut sSirMacEdcaParamRecord), ((1 as i32)) != 0);
}

// source line 281
unsafe extern "C" fn epcs_restore_edca_param(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: i32 = 0 as i32;
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_dev_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            link_vdev = (*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
            if (!(!(link_vdev).is_null())) {
                continue '__kf_loop_1;
            }
            lim_send_epcs_restore_edca_params(link_vdev);
        }
    }
    return (0 as u32);
}

// source line 304
unsafe extern "C" fn epcs_handle_rx_req(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer, mut event_data: *mut core::ffi::c_void, mut len: u32) -> u32 {
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut epcs_info: *mut wlan_mlo_peer_epcs_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_epcs_info);
    let mut epcs_req: wlan_epcs_info = { let mut __init: wlan_epcs_info = core::mem::zeroed();
__init.cat = (0 as u32);
__init };
    let mut args: wlan_action_frame_args = core::mem::zeroed::<wlan_action_frame_args>();
    let mut edca_info: *mut ml_pa_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_pa_info);
    let mut link: *mut ml_pa_partner_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_pa_partner_link_info);
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if (((!(!(vdev).is_null()))) || ((!(!(peer).is_null())))) {
        return (((4 as i32)) as u32);
    }
    ml_peer = (*(peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    epcs_info = (((&raw mut (*(ml_peer)).epcs_info)) as *mut wlan_mlo_peer_epcs_info);
    if (((*(epcs_info)).state) == ((((1 as i32)) as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: EPCS has been enable, ignore the req.\0".as_ptr()) as *const u8), ((b"epcs_handle_rx_req\0".as_ptr()) as *const u8));
        return (((6 as i32)) as u32);
    }
    status = wlan_mlo_parse_epcs_action_frame((((&raw mut (epcs_req))) as *mut wlan_epcs_info), ((event_data) as *mut wlan_action_frame), len);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to parse EPCS request action frame\0".as_ptr()) as *const u8), ((b"epcs_handle_rx_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(epcs_info)).self_gen_dialog_token = (epcs_req).dialog_token;
    edca_info = (((&raw mut (epcs_req).pa_info)) as *mut ml_pa_info);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(edca_info)).num_links) as u32)))) { break '__kf_loop_1; }
            link = (((((((&raw mut (*(edca_info)).link_info)) as *mut ml_pa_partner_link_info)).wrapping_offset((i) as isize))) as *mut ml_pa_partner_link_info);
            link_vdev = mlo_get_vdev_by_link_id(vdev, (*(link)).link_id, (((90 as i32)) as u32));
            if (!(!(link_vdev).is_null())) {
                continue '__kf_loop_1;
            }
            if (ml_pa_partner_link_info::__bf_get_edca_ie_present(((link) as *const ml_pa_partner_link_info))) != 0 {
                epcs_update_edca_param(link_vdev, (((&raw mut (*(link)).edca)) as *mut edca_ie));
            } else {
                if (ml_pa_partner_link_info::__bf_get_ven_wme_ie_present(((link) as *const ml_pa_partner_link_info))) != 0 {
                    epcs_update_ven_wmm_param(link_vdev, ((((((ml_pa_partner_link_info::__fld_ptr_ven_wme_ie_bytes(((link) as *mut ml_pa_partner_link_info))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
                } else {
                    epcs_update_def_edca_param(link_vdev);
                }
            }
            if (ml_pa_partner_link_info::__bf_get_muedca_ie_present(((link) as *const ml_pa_partner_link_info))) != 0 {
                epcs_update_mu_edca_param(link_vdev, (((&raw mut (*(link)).muedca)) as *mut muedca_ie));
            }
            wlan_objmgr_vdev_release_ref(link_vdev, (((90 as i32)) as u32));
        }
    }
    (args).category = (((37 as i32)) as u8);
    (args).action = (((4 as i32)) as u8);
    (args).arg1 = (((*(epcs_info)).self_gen_dialog_token) as u32);
    (args).arg2 = (0 as u32);
    status = lim_send_epcs_action_rsp_frame(vdev, wlan_peer_get_macaddr(peer), (((&raw mut (args))) as *mut wlan_action_frame_args));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Send EPCS response frame error\0".as_ptr()) as *const u8), ((b"epcs_handle_rx_req\0".as_ptr()) as *const u8));
        epcs_restore_edca_param(vdev);
    } else {
        (*(epcs_info)).state = (((1 as i32)) as u32);
        __qdf_trace_noop((((104 as i32)) as u32), ((b"EPCS (responder) state: Teardown -> Enable\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 379
unsafe extern "C" fn epcs_handle_rx_resp(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer, mut event_data: *mut core::ffi::c_void, mut len: u32) -> u32 {
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut epcs_info: *mut wlan_mlo_peer_epcs_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_epcs_info);
    let mut epcs_rsp: wlan_epcs_info = { let mut __init: wlan_epcs_info = core::mem::zeroed();
__init.cat = (0 as u32);
__init };
    let mut edca_info: *mut ml_pa_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_pa_info);
    let mut link: *mut ml_pa_partner_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_pa_partner_link_info);
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if (((!(!(vdev).is_null()))) || ((!(!(peer).is_null())))) {
        return (((29 as i32)) as u32);
    }
    ml_peer = (*(peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        return (((29 as i32)) as u32);
    }
    epcs_info = (((&raw mut (*(ml_peer)).epcs_info)) as *mut wlan_mlo_peer_epcs_info);
    if (((*(epcs_info)).state) == ((((1 as i32)) as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: EPCS has been enable, ignore the rsp.\0".as_ptr()) as *const u8), ((b"epcs_handle_rx_resp\0".as_ptr()) as *const u8));
        return (((6 as i32)) as u32);
    }
    status = wlan_mlo_parse_epcs_action_frame((((&raw mut (epcs_rsp))) as *mut wlan_epcs_info), ((event_data) as *mut wlan_action_frame), len);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to parse EPCS response action frame\0".as_ptr()) as *const u8), ((b"epcs_handle_rx_resp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((((*(epcs_info)).self_gen_dialog_token) as i32)) != ((((epcs_rsp).dialog_token) as i32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: epcs rsp dialog token %d does not match\0".as_ptr()) as *const u8), ((b"epcs_handle_rx_resp\0".as_ptr()) as *const u8), (((epcs_rsp).dialog_token) as i32));
        return (((16 as i32)) as u32);
    }
    if ((epcs_rsp).status) != 0 {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: epcs rsp status error %d\0".as_ptr()) as *const u8), ((b"epcs_handle_rx_resp\0".as_ptr()) as *const u8), (((epcs_rsp).status) as i32));
        return (((16 as i32)) as u32);
    }
    edca_info = (((&raw mut (epcs_rsp).pa_info)) as *mut ml_pa_info);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(edca_info)).num_links) as u32)))) { break '__kf_loop_1; }
            link = (((((((&raw mut (*(edca_info)).link_info)) as *mut ml_pa_partner_link_info)).wrapping_offset((i) as isize))) as *mut ml_pa_partner_link_info);
            link_vdev = mlo_get_vdev_by_link_id(vdev, (*(link)).link_id, (((90 as i32)) as u32));
            if (!(!(link_vdev).is_null())) {
                continue '__kf_loop_1;
            }
            if (ml_pa_partner_link_info::__bf_get_edca_ie_present(((link) as *const ml_pa_partner_link_info))) != 0 {
                epcs_update_edca_param(link_vdev, (((&raw mut (*(link)).edca)) as *mut edca_ie));
            } else {
                if (ml_pa_partner_link_info::__bf_get_ven_wme_ie_present(((link) as *const ml_pa_partner_link_info))) != 0 {
                    epcs_update_ven_wmm_param(link_vdev, ((((((ml_pa_partner_link_info::__fld_ptr_ven_wme_ie_bytes(((link) as *mut ml_pa_partner_link_info))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
                } else {
                    epcs_update_def_edca_param(link_vdev);
                }
            }
            if (ml_pa_partner_link_info::__bf_get_muedca_ie_present(((link) as *const ml_pa_partner_link_info))) != 0 {
                epcs_update_mu_edca_param(link_vdev, (((&raw mut (*(link)).muedca)) as *mut muedca_ie));
            }
            wlan_objmgr_vdev_release_ref(link_vdev, (((90 as i32)) as u32));
        }
    }
    (*(epcs_info)).state = (((1 as i32)) as u32);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"EPCS (initiator) state: Teardown -> Enable\0".as_ptr()) as *const u8));
    return status;
}

// source line 450
unsafe extern "C" fn epcs_handle_rx_teardown(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer, mut event_data: *mut core::ffi::c_void, mut len: u32) -> u32 {
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut epcs_info: *mut wlan_mlo_peer_epcs_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_epcs_info);
    let mut epcs_req: wlan_epcs_info = { let mut __init: wlan_epcs_info = core::mem::zeroed();
__init.cat = (0 as u32);
__init };
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut status: u32 = 0 as u32;
    if (((!(!(vdev).is_null()))) || ((!(!(peer).is_null())))) {
        return (((4 as i32)) as u32);
    }
    mac_ctx = ((__cds_get_context((((53 as i32)) as u32), ((b"epcs_handle_rx_teardown\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    ml_peer = (*(peer)).mlo_peer_ctx;
    if (!(!(ml_peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    epcs_info = (((&raw mut (*(ml_peer)).epcs_info)) as *mut wlan_mlo_peer_epcs_info);
    if (((*(epcs_info)).state) == ((0 as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: EPCS has been down, ignore the teardown req.\0".as_ptr()) as *const u8), ((b"epcs_handle_rx_teardown\0".as_ptr()) as *const u8));
        return (((6 as i32)) as u32);
    }
    status = wlan_mlo_parse_epcs_action_frame((((&raw mut (epcs_req))) as *mut wlan_epcs_info), ((event_data) as *mut wlan_action_frame), len);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to parse EPCS teardown action frame\0".as_ptr()) as *const u8), ((b"epcs_handle_rx_teardown\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    epcs_restore_edca_param(vdev);
    (*(epcs_info)).state = (0 as u32);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"EPCS state: Enale -> Teardown.\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 491
unsafe extern "C" fn epcs_handle_tx_req(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut args: wlan_action_frame_args = core::mem::zeroed::<wlan_action_frame_args>();
    let mut epcs_info: *mut wlan_mlo_peer_epcs_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_epcs_info);
    let mut status: u32 = 0 as u32;
    '__lbl_release_peer: {
        if (!(!(vdev).is_null())) {
            return (((29 as i32)) as u32);
        }
        peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((90 as i32)) as u32));
        if (!(!(peer).is_null())) {
            return (((29 as i32)) as u32);
        }
        ml_peer = (*(peer)).mlo_peer_ctx;
        if (!(!(ml_peer).is_null())) {
            status = (((29 as i32)) as u32);
            break '__lbl_release_peer;
        }
        epcs_info = (((&raw mut (*(ml_peer)).epcs_info)) as *mut wlan_mlo_peer_epcs_info);
        if (((*(epcs_info)).state) == ((((1 as i32)) as u32))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: EPCS has been enable, ignore the req cmd.\0".as_ptr()) as *const u8), ((b"epcs_handle_tx_req\0".as_ptr()) as *const u8));
            status = (((6 as i32)) as u32);
            break '__lbl_release_peer;
        }
        (args).category = (((37 as i32)) as u8);
        (args).action = (((3 as i32)) as u8);
        (args).arg1 = ((epcs_gen_dialog_token(epcs_info)) as u32);
        status = lim_send_epcs_action_req_frame(vdev, wlan_peer_get_macaddr(peer), (((&raw mut (args))) as *mut wlan_action_frame_args));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send EPCS action request frame\0".as_ptr()) as *const u8), ((b"epcs_handle_tx_req\0".as_ptr()) as *const u8));
        }
    } // label: release_peer
    wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
    return status;
    0 as u32
}

// source line 535
unsafe extern "C" fn epcs_handle_tx_teardown(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut args: wlan_action_frame_args = core::mem::zeroed::<wlan_action_frame_args>();
    let mut epcs_info: *mut wlan_mlo_peer_epcs_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_epcs_info);
    let mut status: u32 = 0 as u32;
    '__lbl_release_peer: {
        if (!(!(vdev).is_null())) {
            return (((29 as i32)) as u32);
        }
        peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((90 as i32)) as u32));
        if (!(!(peer).is_null())) {
            return (((29 as i32)) as u32);
        }
        ml_peer = (*(peer)).mlo_peer_ctx;
        if (!(!(ml_peer).is_null())) {
            status = (((29 as i32)) as u32);
            break '__lbl_release_peer;
        }
        epcs_info = (((&raw mut (*(ml_peer)).epcs_info)) as *mut wlan_mlo_peer_epcs_info);
        if (((*(epcs_info)).state) == ((0 as u32))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: EPCS has been down, ignore the teardwon cmd.\0".as_ptr()) as *const u8), ((b"epcs_handle_tx_teardown\0".as_ptr()) as *const u8));
            status = (((6 as i32)) as u32);
            break '__lbl_release_peer;
        }
        (args).category = (((37 as i32)) as u8);
        (args).action = (((5 as i32)) as u8);
        status = lim_send_epcs_action_teardown_frame(vdev, wlan_peer_get_macaddr(peer), (((&raw mut (args))) as *mut wlan_action_frame_args));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send EPCS tear down frame\0".as_ptr()) as *const u8), ((b"epcs_handle_tx_teardown\0".as_ptr()) as *const u8));
        } else {
            epcs_restore_edca_param(vdev);
            (*(epcs_info)).state = (0 as u32);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"EPCS state: Enale -> Teardown.\0".as_ptr()) as *const u8));
        }
    } // label: release_peer
    wlan_objmgr_peer_release_ref(peer, (((90 as i32)) as u32));
    return status;
    0 as u32
}

// source line 584
unsafe extern "C" fn epcs_deliver_event(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer, mut event: u32, mut event_data: *mut core::ffi::c_void, mut len: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"EPCS event received: %s(%d)\0".as_ptr()) as *const u8), epcs_get_event_str(event), event);
    match ((event) as i128) {
        0 => '__kf_sw_1: {
            status = epcs_handle_rx_req(vdev, peer, event_data, len);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = epcs_handle_rx_resp(vdev, peer, event_data, len);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            status = epcs_handle_rx_teardown(vdev, peer, event_data, len);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = (((16 as i32)) as u32);
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unhandled EPCS event\0".as_ptr()) as *const u8), ((b"epcs_deliver_event\0".as_ptr()) as *const u8));
        },
    }
    return status;
}

// source line 612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_epcs_deliver_event(mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut wlan_objmgr_peer, mut event: u32, mut event_data: *mut core::ffi::c_void, mut len: u32) -> u32 {
    return epcs_deliver_event(vdev, peer, event, event_data, len);
}

// source line 620
unsafe extern "C" fn epcs_deliver_cmd(mut vdev: *mut wlan_objmgr_vdev, mut event: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"EPCS cmd received: %s(%d)\0".as_ptr()) as *const u8), epcs_get_event_str(event), event);
    match ((event) as i128) {
        2 => '__kf_sw_1: {
            status = epcs_handle_tx_req(vdev);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            status = epcs_handle_tx_teardown(vdev);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = (((16 as i32)) as u32);
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unhandled EPCS cmd\0".as_ptr()) as *const u8), ((b"epcs_deliver_cmd\0".as_ptr()) as *const u8));
        },
    }
    return status;
}

// source line 643
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_epcs_deliver_cmd(mut vdev: *mut wlan_objmgr_vdev, mut event: u32) -> u32 {
    if (!(!(vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (!(wlan_mlme_get_epcs_capability(wlan_vdev_get_psoc(vdev)))) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: EPCS has been disabled\0".as_ptr()) as *const u8), ((b"wlan_epcs_deliver_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return epcs_deliver_cmd(vdev, event);
}

// source line 657
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_epcs_set_config(mut vdev: *mut wlan_objmgr_vdev, mut flag: u8) -> u32 {
    let mut mac_ctx: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wlan_epcs_set_config\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (!(!(vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (flag) != 0 {
        wlan_mlme_set_epcs_capability(wlan_vdev_get_psoc(vdev), ((1 as i32)) != 0);
    } else {
        wlan_mlme_set_epcs_capability(wlan_vdev_get_psoc(vdev), ((0 as i32)) != 0);
    }
    return lim_send_eht_caps_ie(mac_ctx, (0 as u32), wlan_vdev_get_id(vdev));
}

// source line 677
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_epcs_get_config(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut epcs_flag: bool = false;
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    epcs_flag = wlan_mlme_get_epcs_capability(wlan_vdev_get_psoc(vdev));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"EPCS %s\0".as_ptr()) as *const u8), (if (((epcs_flag) as i32)) != 0 { ((b"Enabled\0".as_ptr()) as *mut u8) } else { ((b"Disabled\0".as_ptr()) as *mut u8) }));
    return epcs_flag;
}

