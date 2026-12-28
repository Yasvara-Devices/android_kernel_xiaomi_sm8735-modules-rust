// ===========================================================================
// LAYER 1: Module Core Logic — parser_api
// Source: qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/legacy/src/utils/src/parser_api.c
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
    pub static g_phy_rates_suppt: [[bool; 8]; 24] = unsafe { { let mut __init: [[bool; 8]; 24] = core::mem::zeroed();
__init[0][0] = ((1 as i32)) != 0;
__init[0][1] = ((1 as i32)) != 0;
__init[0][2] = ((1 as i32)) != 0;
__init[0][3] = ((1 as i32)) != 0;
__init[0][4] = ((1 as i32)) != 0;
__init[0][5] = ((1 as i32)) != 0;
__init[0][6] = ((1 as i32)) != 0;
__init[0][7] = ((1 as i32)) != 0;
__init[1][0] = ((1 as i32)) != 0;
__init[1][1] = ((1 as i32)) != 0;
__init[1][2] = ((1 as i32)) != 0;
__init[1][3] = ((1 as i32)) != 0;
__init[1][4] = ((1 as i32)) != 0;
__init[1][5] = ((1 as i32)) != 0;
__init[1][6] = ((1 as i32)) != 0;
__init[1][7] = ((1 as i32)) != 0;
__init[2][0] = ((1 as i32)) != 0;
__init[2][1] = ((1 as i32)) != 0;
__init[2][2] = ((1 as i32)) != 0;
__init[2][3] = ((1 as i32)) != 0;
__init[2][4] = ((1 as i32)) != 0;
__init[2][5] = ((1 as i32)) != 0;
__init[2][6] = ((1 as i32)) != 0;
__init[2][7] = ((1 as i32)) != 0;
__init[3][0] = ((1 as i32)) != 0;
__init[3][1] = ((1 as i32)) != 0;
__init[3][2] = ((1 as i32)) != 0;
__init[3][3] = ((1 as i32)) != 0;
__init[3][4] = ((1 as i32)) != 0;
__init[3][5] = ((1 as i32)) != 0;
__init[3][6] = ((1 as i32)) != 0;
__init[3][7] = ((1 as i32)) != 0;
__init[4][0] = ((0 as i32)) != 0;
__init[4][1] = ((0 as i32)) != 0;
__init[4][2] = ((1 as i32)) != 0;
__init[4][3] = ((1 as i32)) != 0;
__init[4][4] = ((0 as i32)) != 0;
__init[4][5] = ((0 as i32)) != 0;
__init[4][6] = ((1 as i32)) != 0;
__init[4][7] = ((1 as i32)) != 0;
__init[5][0] = ((1 as i32)) != 0;
__init[5][1] = ((1 as i32)) != 0;
__init[5][2] = ((1 as i32)) != 0;
__init[5][3] = ((1 as i32)) != 0;
__init[5][4] = ((1 as i32)) != 0;
__init[5][5] = ((1 as i32)) != 0;
__init[5][6] = ((1 as i32)) != 0;
__init[5][7] = ((1 as i32)) != 0;
__init[6][0] = ((1 as i32)) != 0;
__init[6][1] = ((1 as i32)) != 0;
__init[6][2] = ((1 as i32)) != 0;
__init[6][3] = ((1 as i32)) != 0;
__init[6][4] = ((1 as i32)) != 0;
__init[6][5] = ((1 as i32)) != 0;
__init[6][6] = ((1 as i32)) != 0;
__init[6][7] = ((1 as i32)) != 0;
__init[7][0] = ((0 as i32)) != 0;
__init[7][1] = ((0 as i32)) != 0;
__init[7][2] = ((1 as i32)) != 0;
__init[7][3] = ((1 as i32)) != 0;
__init[7][4] = ((0 as i32)) != 0;
__init[7][5] = ((1 as i32)) != 0;
__init[7][6] = ((1 as i32)) != 0;
__init[7][7] = ((1 as i32)) != 0;
__init[8][0] = ((0 as i32)) != 0;
__init[8][1] = ((0 as i32)) != 0;
__init[8][2] = ((1 as i32)) != 0;
__init[8][3] = ((1 as i32)) != 0;
__init[8][4] = ((0 as i32)) != 0;
__init[8][5] = ((1 as i32)) != 0;
__init[8][6] = ((1 as i32)) != 0;
__init[8][7] = ((1 as i32)) != 0;
__init[9][0] = ((1 as i32)) != 0;
__init[9][1] = ((1 as i32)) != 0;
__init[9][2] = ((1 as i32)) != 0;
__init[9][3] = ((1 as i32)) != 0;
__init[9][4] = ((1 as i32)) != 0;
__init[9][5] = ((1 as i32)) != 0;
__init[9][6] = ((1 as i32)) != 0;
__init[9][7] = ((1 as i32)) != 0;
__init[10][0] = ((1 as i32)) != 0;
__init[10][1] = ((1 as i32)) != 0;
__init[10][2] = ((1 as i32)) != 0;
__init[10][3] = ((1 as i32)) != 0;
__init[10][4] = ((1 as i32)) != 0;
__init[10][5] = ((1 as i32)) != 0;
__init[10][6] = ((1 as i32)) != 0;
__init[10][7] = ((1 as i32)) != 0;
__init[11][0] = ((0 as i32)) != 0;
__init[11][1] = ((1 as i32)) != 0;
__init[11][2] = ((1 as i32)) != 0;
__init[11][3] = ((1 as i32)) != 0;
__init[11][4] = ((0 as i32)) != 0;
__init[11][5] = ((1 as i32)) != 0;
__init[11][6] = ((1 as i32)) != 0;
__init[11][7] = ((1 as i32)) != 0;
__init[12][0] = ((0 as i32)) != 0;
__init[12][1] = ((0 as i32)) != 0;
__init[12][2] = ((1 as i32)) != 0;
__init[12][3] = ((1 as i32)) != 0;
__init[12][4] = ((0 as i32)) != 0;
__init[12][5] = ((1 as i32)) != 0;
__init[12][6] = ((1 as i32)) != 0;
__init[12][7] = ((1 as i32)) != 0;
__init[13][0] = ((0 as i32)) != 0;
__init[13][1] = ((0 as i32)) != 0;
__init[13][2] = ((1 as i32)) != 0;
__init[13][3] = ((1 as i32)) != 0;
__init[13][4] = ((0 as i32)) != 0;
__init[13][5] = ((1 as i32)) != 0;
__init[13][6] = ((1 as i32)) != 0;
__init[13][7] = ((1 as i32)) != 0;
__init[14][0] = ((0 as i32)) != 0;
__init[14][1] = ((1 as i32)) != 0;
__init[14][2] = ((1 as i32)) != 0;
__init[14][3] = ((1 as i32)) != 0;
__init[14][4] = ((0 as i32)) != 0;
__init[14][5] = ((1 as i32)) != 0;
__init[14][6] = ((1 as i32)) != 0;
__init[14][7] = ((1 as i32)) != 0;
__init[15][0] = ((0 as i32)) != 0;
__init[15][1] = ((1 as i32)) != 0;
__init[15][2] = ((1 as i32)) != 0;
__init[15][3] = ((1 as i32)) != 0;
__init[15][4] = ((0 as i32)) != 0;
__init[15][5] = ((1 as i32)) != 0;
__init[15][6] = ((1 as i32)) != 0;
__init[15][7] = ((1 as i32)) != 0;
__init[16][0] = ((0 as i32)) != 0;
__init[16][1] = ((0 as i32)) != 0;
__init[16][2] = ((1 as i32)) != 0;
__init[16][3] = ((1 as i32)) != 0;
__init[16][4] = ((0 as i32)) != 0;
__init[16][5] = ((1 as i32)) != 0;
__init[16][6] = ((1 as i32)) != 0;
__init[16][7] = ((1 as i32)) != 0;
__init[17][0] = ((0 as i32)) != 0;
__init[17][1] = ((0 as i32)) != 0;
__init[17][2] = ((1 as i32)) != 0;
__init[17][3] = ((1 as i32)) != 0;
__init[17][4] = ((0 as i32)) != 0;
__init[17][5] = ((1 as i32)) != 0;
__init[17][6] = ((1 as i32)) != 0;
__init[17][7] = ((1 as i32)) != 0;
__init[18][0] = ((0 as i32)) != 0;
__init[18][1] = ((0 as i32)) != 0;
__init[18][2] = ((0 as i32)) != 0;
__init[18][3] = ((1 as i32)) != 0;
__init[18][4] = ((0 as i32)) != 0;
__init[18][5] = ((0 as i32)) != 0;
__init[18][6] = ((0 as i32)) != 0;
__init[18][7] = ((1 as i32)) != 0;
__init[19][0] = ((0 as i32)) != 0;
__init[19][1] = ((0 as i32)) != 0;
__init[19][2] = ((0 as i32)) != 0;
__init[19][3] = ((1 as i32)) != 0;
__init[19][4] = ((0 as i32)) != 0;
__init[19][5] = ((0 as i32)) != 0;
__init[19][6] = ((0 as i32)) != 0;
__init[19][7] = ((1 as i32)) != 0;
__init[20][0] = ((0 as i32)) != 0;
__init[20][1] = ((0 as i32)) != 0;
__init[20][2] = ((0 as i32)) != 0;
__init[20][3] = ((1 as i32)) != 0;
__init[20][4] = ((0 as i32)) != 0;
__init[20][5] = ((0 as i32)) != 0;
__init[20][6] = ((0 as i32)) != 0;
__init[20][7] = ((1 as i32)) != 0;
__init[21][0] = ((0 as i32)) != 0;
__init[21][1] = ((0 as i32)) != 0;
__init[21][2] = ((0 as i32)) != 0;
__init[21][3] = ((1 as i32)) != 0;
__init[21][4] = ((0 as i32)) != 0;
__init[21][5] = ((0 as i32)) != 0;
__init[21][6] = ((0 as i32)) != 0;
__init[21][7] = ((1 as i32)) != 0;
__init[22][0] = ((0 as i32)) != 0;
__init[22][1] = ((0 as i32)) != 0;
__init[22][2] = ((0 as i32)) != 0;
__init[22][3] = ((1 as i32)) != 0;
__init[22][4] = ((0 as i32)) != 0;
__init[22][5] = ((0 as i32)) != 0;
__init[22][6] = ((0 as i32)) != 0;
__init[22][7] = ((1 as i32)) != 0;
__init[23][0] = ((0 as i32)) != 0;
__init[23][1] = ((0 as i32)) != 0;
__init[23][2] = ((0 as i32)) != 0;
__init[23][3] = ((1 as i32)) != 0;
__init[23][4] = ((0 as i32)) != 0;
__init[23][5] = ((0 as i32)) != 0;
__init[23][6] = ((0 as i32)) != 0;
__init[23][7] = ((1 as i32)) != 0;
__init } };
}
use __globals::g_phy_rates_suppt;

// source line 74
#[inline(always)]
unsafe extern "C" fn fils_convert_assoc_req_frame2_struct(mut ar: *mut sDot11fAssocRequest, mut pAssocReq: *mut sSirAssocReq) {
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn swap_bit_field16(mut r#in: u16, mut out: *mut u16) {
    (*(out)) = r#in;
}

// source line 102
#[inline(always)]
unsafe extern "C" fn __print_wmm_params(mut mac: *mut mac_context, mut pWmm: *mut sDot11fIEWMMParams) {
    __qdf_trace_noop((((53 as i32)) as u32), ((b"WMM: BE: aifsn %d, acm %d, aci %d, cwmin %d, cwmax %d, txop %d, BK: aifsn %d, acm %d, aci %d, cwmin %d, cwmax %d, txop %d, VI: aifsn %d, acm %d, aci %d, cwmin %d, cwmax %d, txop %d, VO: aifsn %d, acm %d, aci %d, cwmin %d, cwmax %d, txop %d\0".as_ptr()) as *const u8), ((sDot11fIEWMMParams::__bf_get_acbe_aifsn(((pWmm) as *const sDot11fIEWMMParams))) as i32), ((sDot11fIEWMMParams::__bf_get_acbe_acm(((pWmm) as *const sDot11fIEWMMParams))) as i32), ((sDot11fIEWMMParams::__bf_get_acbe_aci(((pWmm) as *const sDot11fIEWMMParams))) as i32), ((sDot11fIEWMMParams::__bf_get_acbe_acwmin(((pWmm) as *const sDot11fIEWMMParams))) as i32), ((sDot11fIEWMMParams::__bf_get_acbe_acwmax(((pWmm) as *const sDot11fIEWMMParams))) as i32), (((*(pWmm)).acbe_txoplimit) as i32), ((sDot11fIEWMMParams::__bf_get_acbk_aifsn(((pWmm) as *const sDot11fIEWMMParams))) as i32), ((sDot11fIEWMMParams::__bf_get_acbk_acm(((pWmm) as *const sDot11fIEWMMParams))) as i32), ((sDot11fIEWMMParams::__bf_get_acbk_aci(((pWmm) as *const sDot11fIEWMMParams))) as i32), ((sDot11fIEWMMParams::__bf_get_acbk_acwmin(((pWmm) as *const sDot11fIEWMMParams))) as i32), ((sDot11fIEWMMParams::__bf_get_acbk_acwmax(((pWmm) as *const sDot11fIEWMMParams))) as i32), (((*(pWmm)).acbk_txoplimit) as i32), ((sDot11fIEWMMParams::__bf_get_acvi_aifsn(((pWmm) as *const sDot11fIEWMMParams))) as i32), ((sDot11fIEWMMParams::__bf_get_acvi_acm(((pWmm) as *const sDot11fIEWMMParams))) as i32), ((sDot11fIEWMMParams::__bf_get_acvi_aci(((pWmm) as *const sDot11fIEWMMParams))) as i32), ((sDot11fIEWMMParams::__bf_get_acvi_acwmin(((pWmm) as *const sDot11fIEWMMParams))) as i32), ((sDot11fIEWMMParams::__bf_get_acvi_acwmax(((pWmm) as *const sDot11fIEWMMParams))) as i32), (((*(pWmm)).acvi_txoplimit) as i32), ((sDot11fIEWMMParams::__bf_get_acvo_aifsn(((pWmm) as *const sDot11fIEWMMParams))) as i32), ((sDot11fIEWMMParams::__bf_get_acvo_acm(((pWmm) as *const sDot11fIEWMMParams))) as i32), ((sDot11fIEWMMParams::__bf_get_acvo_aci(((pWmm) as *const sDot11fIEWMMParams))) as i32), ((sDot11fIEWMMParams::__bf_get_acvo_acwmin(((pWmm) as *const sDot11fIEWMMParams))) as i32), ((sDot11fIEWMMParams::__bf_get_acvo_acwmax(((pWmm) as *const sDot11fIEWMMParams))) as i32), (((*(pWmm)).acvo_txoplimit) as i32));
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn find_ie_location(mut mac: *mut mac_context, mut pRsnIe: *mut sSirRSNie, mut EID: u8) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut ieLen: i32 = 0 as i32;
    let mut bytesLeft: i32 = 0 as i32;
    let mut ret_val: i32 = ((1 as i32)).wrapping_neg();
    ieLen = (((((*((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)));
    idx = (0 as i32);
    bytesLeft = (((*(pRsnIe)).length) as i32);
    '__kf_loop_1: while ((1 as i32)) != 0 {
        if ((((EID) as i32)) == ((((*((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((idx) as isize))) as i32))) {
            return idx;
        }
        if ((((((EID) as i32)) != ((((*((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)))) && (((bytesLeft) <= (((((ieLen) as u16)) as i32))))) {
            return ret_val;
        }
        { let __old = bytesLeft; let __nv = __old.wrapping_sub(ieLen); bytesLeft = __nv; __nv };
        ieLen = (((((*((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((((idx).wrapping_add((1 as i32)))) as isize))) as i32)).wrapping_add((2 as i32)));
        { let __old = idx; let __nv = __old.wrapping_add(ieLen); idx = __nv; __nv };
    }
    return ret_val;
}

// source line 174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_capabilities(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fFfCapabilities, mut pe_session: *mut pe_session, mut update_cu: bool) -> u32 {
    let mut cfg: u16 = 0 as u16;
    let mut nSirStatus: u32 = lim_get_capability_info(mac, (((&raw mut (cfg))) as *mut u16), pe_session);
    if (((0 as u32)) != (nSirStatus)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to retrieve the Capabilities bitfield from CFG status: %d\0".as_ptr()) as *const u8), ((b"populate_dot11f_capabilities\0".as_ptr()) as *const u8), nSirStatus);
        return nSirStatus;
    }
    if update_cu {
        let mut pcap_info: *mut sSirMacCapabilityInfo = (((((&raw mut (cfg))) as *mut u16)) as *mut sSirMacCapabilityInfo);
        lim_update_cu_flag(pcap_info, pe_session);
    }
    swap_bit_field16(cfg, ((pDot11f) as *mut u16));
    return (0 as u32);
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot_11_f_ext_chann_switch_ann(mut mac_ptr: *mut mac_context, mut dot_11_ptr: *mut sDot11fIEext_chan_switch_ann, mut session_entry: *mut pe_session) {
    let mut ch_offset: u8 = 0 as u8;
    let mut sw_target_freq: u32 = 0 as u32;
    let mut ch_width: u32 = 0 as u32;
    sw_target_freq = ((*(session_entry)).gLimChannelSwitch).sw_target_freq;
    ch_width = ((*(session_entry)).gLimChannelSwitch).legacy_ch_width;
    ch_offset = ((*(session_entry)).gLimChannelSwitch).legacy_sec_ch_offset;
    (*(dot_11_ptr)).switch_mode = ((*(session_entry)).gLimChannelSwitch).switchMode;
    (*(dot_11_ptr)).new_reg_class = lim_op_class_from_bandwidth(mac_ptr, ((sw_target_freq) as u16), ch_width, ((ch_offset) as u32));
    (*(dot_11_ptr)).new_channel = ((*(session_entry)).gLimChannelSwitch).primaryChannel;
    (*(dot_11_ptr)).switch_count = ((((*(session_entry)).gLimChannelSwitch).switchCount) as u8);
    (*(dot_11_ptr)).present = (((1 as i32)) as u8);
}

// source line 236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_max_chan_switch_time(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEmax_chan_switch_time, mut pe_session: *mut pe_session) {
    let mut switch_time: u32 = (0 as u32);
    switch_time = wlan_utils_get_vdev_remaining_channel_switch_time((*(pe_session)).vdev);
    if (!((switch_time) != 0)) {
        wlan_util_vdev_mgr_compute_max_channel_switch_time((*(pe_session)).vdev, (((&raw mut (switch_time))) as *mut u32));
    }
    if (!((switch_time) != 0)) {
        (*(pDot11f)).present = (0 as u8);
        return;
    }
    switch_time = ((qdf_do_div(((((switch_time).wrapping_mul((((1000 as i32)) as u32)))) as u64), (((1024 as i32)) as u32))) as u32);
    (*((((&raw mut (*(pDot11f)).switch_time)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((switch_time) & ((((255 as i32)) as u32)))) as u8);
    (*((((&raw mut (*(pDot11f)).switch_time)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((switch_time) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*((((&raw mut (*(pDot11f)).switch_time)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((switch_time) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*(pDot11f)).present = (((1 as i32)) as u8);
}

// source line 262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_non_inheritance(mut mac_ctx: *mut mac_context, mut non_inheritance: *mut sDot11fIEnon_inheritance, mut non_inher_ie_lists: *mut u8, mut non_inher_ext_ie_lists: *mut u8, mut non_inher_len: u8, mut non_inher_ext_len: u8) {
    let mut non_inher_data: *mut u8 = (((&raw mut (*(non_inheritance)).data)) as *mut u8);
    (*(non_inheritance)).num_data = (0 as u8);
    (*(non_inheritance)).present = (((1 as i32)) as u8);
    (*({ let __old = non_inher_data; let __nv = (__old).wrapping_offset(1); non_inher_data = __nv; __old })) = non_inher_len;
    { let __lp = ((&raw mut (*(non_inheritance)).num_data)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    qdf_mem_copy(((non_inher_data) as *mut core::ffi::c_void), ((non_inher_ie_lists) as *const core::ffi::c_void), ((non_inher_len) as u32));
    { let __old = non_inher_data; let __nv = __old.wrapping_offset((((non_inher_len) as i32)) as isize); non_inher_data = __nv; __nv };
    { let __lp = ((&raw mut (*(non_inheritance)).num_data)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add(((((non_inher_len) as i32)) as u8)); *__lp = __nv; __nv };
    (*({ let __old = non_inher_data; let __nv = (__old).wrapping_offset(1); non_inher_data = __nv; __old })) = non_inher_ext_len;
    { let __lp = ((&raw mut (*(non_inheritance)).num_data)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    qdf_mem_copy(((non_inher_data) as *mut core::ffi::c_void), ((non_inher_ext_ie_lists) as *const core::ffi::c_void), ((non_inher_ext_len) as u32));
    { let __lp = ((&raw mut (*(non_inheritance)).num_data)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add(((((non_inher_ext_len) as i32)) as u8)); *__lp = __nv; __nv };
}

// source line 290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_chan_switch_ann(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEChanSwitchAnn, mut pe_session: *mut pe_session) {
    (*(pDot11f)).switchMode = ((*(pe_session)).gLimChannelSwitch).switchMode;
    (*(pDot11f)).newChannel = ((*(pe_session)).gLimChannelSwitch).primaryChannel;
    (*(pDot11f)).switchCount = ((((*(pe_session)).gLimChannelSwitch).switchCount) as u8);
    (*(pDot11f)).present = (((1 as i32)) as u8);
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11_supp_operating_classes(mut mac_ptr: *mut mac_context, mut dot_11_ptr: *mut sDot11fIESuppOperatingClasses, mut session_entry: *mut pe_session) {
    let mut ch_offset: u8 = 0 as u8;
    if (((*(session_entry)).ch_width) == ((((2 as i32)) as u32))) {
        ch_offset = (((4 as i32)) as u8);
    } else {
        match (((*(session_entry)).htSecondaryChannelOffset) as i128) {
            3 => '__kf_sw_1: {
                ch_offset = (((3 as i32)) as u8);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                ch_offset = (((1 as i32)) as u8);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                ch_offset = (0 as u8);
                break '__kf_sw_1;
            },
        }
    }
    wlan_reg_dmn_get_curr_opclasses((((&raw mut (*(dot_11_ptr)).num_classes)) as *mut u8), (((((((&raw mut (*(dot_11_ptr)).classes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8));
    (*((((&raw mut (*(dot_11_ptr)).classes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = lim_op_class_from_bandwidth(mac_ptr, (((*(session_entry)).curr_op_freq) as u16), (*(session_entry)).ch_width, ((ch_offset) as u32));
    { let __lp = ((&raw mut (*(dot_11_ptr)).num_classes)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(dot_11_ptr)).present = (((1 as i32)) as u8);
}

// source line 357
unsafe extern "C" fn update_ext_max_tpe_power(mut mac: *mut mac_context, mut tpe: *mut sDot11fIEtransmit_power_env, mut curr_freq: u32, mut ext_count: u8) {
    let mut eirp_power: u16 = 0 as u16;
    let mut psd_power: u16 = 0 as u16;
    let mut i: u8 = 0 as u8;
    let mut psd_tpe: bool = ((0 as i32)) != 0;
    wlan_reg_get_client_power_for_6ghz_ap((*(mac)).pdev, ((sDot11fIEtransmit_power_env::__bf_get_max_tx_pwr_category(((tpe) as *const sDot11fIEtransmit_power_env))) as u32), curr_freq, (((&raw mut (psd_tpe))) as *mut bool), (((((&raw mut (eirp_power))) as *mut u16)) as *mut i16), (((((&raw mut (psd_power))) as *mut u16)) as *mut i16));
    match ((((sDot11fIEtransmit_power_env::__bf_get_max_tx_pwr_interpret(((tpe) as *const sDot11fIEtransmit_power_env))) as i32)) as i128) {
        0 => '__kf_sw_1: {
            (((*(tpe)).ext_max_tx_power).ext_max_tx_power_local_eirp).max_tx_power_for_320 = ((eirp_power) as u8);
            __qdf_trace_noop((((53 as i32)) as u32), ((b"non-psd ext max tx power %d\0".as_ptr()) as *const u8), (((((*(tpe)).ext_max_tx_power).ext_max_tx_power_local_eirp).max_tx_power_for_320) as i32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            __anon_rec_d0db20115253::__bf_set_ext_count((((&raw mut ((*(tpe)).ext_max_tx_power).ext_max_tx_power_local_psd)) as *mut __anon_rec_d0db20115253), ext_count);
            __qdf_trace_noop((((53 as i32)) as u32), ((b"Ext count : %d \0".as_ptr()) as *const u8), ((ext_count) as i32));
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((ext_count) as i32)))) { break '__kf_loop_2; }
                    wlan_reg_get_client_power_for_6ghz_ap((*(mac)).pdev, ((sDot11fIEtransmit_power_env::__bf_get_max_tx_pwr_category(((tpe) as *const sDot11fIEtransmit_power_env))) as u32), curr_freq, (((&raw mut (psd_tpe))) as *mut bool), (((((&raw mut (eirp_power))) as *mut u16)) as *mut i16), (((((&raw mut (psd_power))) as *mut u16)) as *mut i16));
                    (*((((&raw mut (((*(tpe)).ext_max_tx_power).ext_max_tx_power_local_psd).max_tx_psd_power)) as *mut u8)).wrapping_offset((i) as isize)) = ((((((psd_power) as i32)).wrapping_mul((2 as i32)))) as u8);
                    { let __old = curr_freq; let __nv = __old.wrapping_add((((20 as i32)) as u32)); curr_freq = __nv; __nv };
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"psd ext max tx power %d\0".as_ptr()) as *const u8), (((*((((&raw mut (((*(tpe)).ext_max_tx_power).ext_max_tx_power_local_psd).max_tx_psd_power)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (((*(tpe)).ext_max_tx_power).ext_max_tx_power_reg_eirp).max_tx_power_for_320 = ((((((eirp_power) as i32)).wrapping_mul((2 as i32)))) as u8);
            __qdf_trace_noop((((53 as i32)) as u32), ((b"non-psd ext max tx power %d\0".as_ptr()) as *const u8), (((((*(tpe)).ext_max_tx_power).ext_max_tx_power_reg_eirp).max_tx_power_for_320) as i32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            __anon_rec_5d68c69f86d5::__bf_set_ext_count((((&raw mut ((*(tpe)).ext_max_tx_power).ext_max_tx_power_reg_psd)) as *mut __anon_rec_5d68c69f86d5), ext_count);
            __qdf_trace_noop((((53 as i32)) as u32), ((b"Ext count : %d \0".as_ptr()) as *const u8), ((ext_count) as i32));
            {
                i = (0 as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((ext_count) as i32)))) { break '__kf_loop_3; }
                    wlan_reg_get_client_power_for_6ghz_ap((*(mac)).pdev, ((sDot11fIEtransmit_power_env::__bf_get_max_tx_pwr_category(((tpe) as *const sDot11fIEtransmit_power_env))) as u32), curr_freq, (((&raw mut (psd_tpe))) as *mut bool), (((((&raw mut (eirp_power))) as *mut u16)) as *mut i16), (((((&raw mut (psd_power))) as *mut u16)) as *mut i16));
                    (*((((&raw mut (((*(tpe)).ext_max_tx_power).ext_max_tx_power_reg_psd).max_tx_psd_power)) as *mut u8)).wrapping_offset((i) as isize)) = ((((((psd_power) as i32)).wrapping_mul((2 as i32)))) as u8);
                    { let __old = curr_freq; let __nv = __old.wrapping_add((((20 as i32)) as u32)); curr_freq = __nv; __nv };
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"psd ext max tx power %d\0".as_ptr()) as *const u8), (((*((((&raw mut (((*(tpe)).ext_max_tx_power).ext_max_tx_power_reg_psd).max_tx_psd_power)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_tx_power_env(mut mac: *mut mac_context, mut session: *mut pe_session, mut tpe_ptr: *mut sDot11fIEtransmit_power_env, mut chan_width: u32, mut chan_freq: u32, mut num_tpe: *mut u16, mut is_chan_switch: bool) {
    let mut count: u8 = 0 as u8;
    let mut band_mask: u8 = 0 as u8;
    let mut eirp_power: u16 = 0 as u16;
    let mut psd_power: u16 = 0 as u16;
    let mut punct_bitmap: u16 = 0 as u16;
    let mut power_for_bss: i32 = 0 as i32;
    let mut add_eirp_power: bool = false;
    let mut chan_params: ch_params = core::mem::zeroed::<ch_params>();
    let mut psd_tpe: bool = false;
    let mut bw_threshold: u32 = 0 as u32;
    let mut bw_val: u32 = 0 as u32;
    let mut num_tpe_ies: i32 = 0 as i32;
    let mut num_tx_power: u32 = 0 as u32;
    let mut num_tx_power_psd: u32 = 0 as u32;
    let mut num_extn_tx_pwr: u32 = 0 as u32;
    let mut max_tx_pwr_count: u32 = 0 as u32;
    let mut max_tx_pwr_count_psd: u32 = 0 as u32;
    let mut total_tx_pwr_psd: u32 = 0 as u32;
    let mut psd_start_freq: u32 = 0 as u32;
    let mut curr_freq: u32 = 0 as u32;
    let mut legacy_bw: u32 = 0 as u32;
    '__lbl_end: {
        punct_bitmap = (0 as u16);
        add_eirp_power = ((0 as i32)) != 0;
        psd_tpe = ((0 as i32)) != 0;
        num_tpe_ies = (0 as i32);
        num_tx_power_psd = (0 as u32);
        num_extn_tx_pwr = (0 as u32);
        max_tx_pwr_count_psd = (0 as u32);
        curr_freq = chan_freq;
        if (!(wlan_reg_is_6ghz_chan_freq(((chan_freq) as u16)))) {
            psd_tpe = ((0 as i32)) != 0;
        } else {
            wlan_reg_get_client_power_for_6ghz_ap((*(mac)).pdev, (0 as u32), chan_freq, (((&raw mut (psd_tpe))) as *mut bool), (((((&raw mut (eirp_power))) as *mut u16)) as *mut i16), (((((&raw mut (psd_power))) as *mut u16)) as *mut i16));
            __qdf_trace_noop((((53 as i32)) as u32), ((b"chan_freq %d, eirp_power %d, psd_power %d\0".as_ptr()) as *const u8), chan_freq, ((eirp_power) as i32), ((psd_power) as i32));
        }
        let __kf_sw_s_1: usize = match ((chan_width) as i128) {
            0 => 0,
            1 => 1,
            2 => 2,
            7 => 3,
            3 => 4,
            4 => 5,
            _ => 6,
        };
        '__kf_sw_1: {
            if __kf_sw_s_1 <= 0 {
                max_tx_pwr_count = (0 as u32);
                num_tx_power = (((1 as i32)) as u32);
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 1 {
                max_tx_pwr_count = (((1 as i32)) as u32);
                num_tx_power = (((2 as i32)) as u32);
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 2 {
                max_tx_pwr_count = (((2 as i32)) as u32);
                num_tx_power = (((3 as i32)) as u32);
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 3 {
                num_extn_tx_pwr = (((1 as i32)) as u32);
            }
            if __kf_sw_s_1 <= 5 {
                max_tx_pwr_count = (((3 as i32)) as u32);
                num_tx_power = (((4 as i32)) as u32);
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 6 {
                return;
            }
        }
        if (!(psd_tpe)) {
            eirp_power = ((wlan_reg_get_channel_reg_power_for_freq((*(mac)).pdev, chan_freq)) as u16);
            (*(tpe_ptr)).present = (((1 as i32)) as u8);
            sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_count(((tpe_ptr) as *mut sDot11fIEtransmit_power_env), ((max_tx_pwr_count) as u8));
            sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_interpret(((tpe_ptr) as *mut sDot11fIEtransmit_power_env), (0 as u8));
            sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_category(((tpe_ptr) as *mut sDot11fIEtransmit_power_env), (0 as u8));
            (*(tpe_ptr)).num_tx_power = ((num_tx_power) as u8);
            {
                count = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                    if !(((((count) as u32)) < (num_tx_power))) { break '__kf_loop_2; }
                    (*((((&raw mut (*(tpe_ptr)).tx_power)) as *mut u8)).wrapping_offset((count) as isize)) = ((eirp_power) as u8);
                }
            }
            if (num_extn_tx_pwr) != 0 {
                update_ext_max_tpe_power(mac, tpe_ptr, curr_freq, (0 as u8));
            }
            { let __old = num_tpe_ies; let __nv = (__old).wrapping_add(1); num_tpe_ies = __nv; __old };
            { let __old = tpe_ptr; let __nv = (__old).wrapping_offset(1); tpe_ptr = __nv; __old };
            break '__lbl_end;
        }
        bw_val = ((wlan_reg_get_bw_value(chan_width)) as u32);
        bw_threshold = (((20 as i32)) as u32);
        power_for_bss = ((((psd_power) as i32)).wrapping_add((13 as i32)));
        '__kf_loop_3: while ((((((eirp_power) as i32)) > (power_for_bss))) && (((bw_threshold) < (bw_val)))) {
            bw_threshold = (((((2 as i32)) as u32)).wrapping_mul(bw_threshold));
            { let __old = power_for_bss; let __nv = __old.wrapping_add((3 as i32)); power_for_bss = __nv; __nv };
        }
        if ((bw_threshold) < (bw_val)) {
            add_eirp_power = ((1 as i32)) != 0;
        }
        __qdf_trace_noop((((53 as i32)) as u32), ((b"bw_threshold %d\0".as_ptr()) as *const u8), bw_threshold);
        if add_eirp_power {
            (*(tpe_ptr)).present = (((1 as i32)) as u8);
            sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_count(((tpe_ptr) as *mut sDot11fIEtransmit_power_env), ((max_tx_pwr_count) as u8));
            sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_interpret(((tpe_ptr) as *mut sDot11fIEtransmit_power_env), (((2 as i32)) as u8));
            sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_category(((tpe_ptr) as *mut sDot11fIEtransmit_power_env), (0 as u8));
            (*(tpe_ptr)).num_tx_power = ((num_tx_power) as u8);
            {
                count = (0 as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                    if !(((((count) as u32)) < (num_tx_power))) { break '__kf_loop_4; }
                    (*((((&raw mut (*(tpe_ptr)).tx_power)) as *mut u8)).wrapping_offset((count) as isize)) = ((((((eirp_power) as i32)).wrapping_mul((2 as i32)))) as u8);
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"non-psd default TPE %d %d\0".as_ptr()) as *const u8), ((count) as i32), (((*((((&raw mut (*(tpe_ptr)).tx_power)) as *mut u8)).wrapping_offset((count) as isize))) as i32));
                }
            }
            if (num_extn_tx_pwr) != 0 {
                update_ext_max_tpe_power(mac, tpe_ptr, curr_freq, (0 as u8));
            }
            { let __old = num_tpe_ies; let __nv = (__old).wrapping_add(1); num_tpe_ies = __nv; __old };
            { let __old = tpe_ptr; let __nv = (__old).wrapping_offset(1); tpe_ptr = __nv; __old };
        }
        wlan_reg_get_client_power_for_6ghz_ap((*(mac)).pdev, (((1 as i32)) as u32), chan_freq, (((&raw mut (psd_tpe))) as *mut bool), (((((&raw mut (eirp_power))) as *mut u16)) as *mut i16), (((((&raw mut (psd_power))) as *mut u16)) as *mut i16));
        if (eirp_power) != 0 {
            bw_val = ((wlan_reg_get_bw_value(chan_width)) as u32);
            bw_threshold = (((20 as i32)) as u32);
            power_for_bss = ((((psd_power) as i32)).wrapping_add((13 as i32)));
            '__kf_loop_5: while ((((((eirp_power) as i32)) > (power_for_bss))) && (((bw_threshold) < (bw_val)))) {
                bw_threshold = (((((2 as i32)) as u32)).wrapping_mul(bw_threshold));
                { let __old = power_for_bss; let __nv = __old.wrapping_add((3 as i32)); power_for_bss = __nv; __nv };
            }
            if ((bw_threshold) < (bw_val)) {
                add_eirp_power = ((1 as i32)) != 0;
            }
            if add_eirp_power {
                (*(tpe_ptr)).present = (((1 as i32)) as u8);
                sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_count(((tpe_ptr) as *mut sDot11fIEtransmit_power_env), ((max_tx_pwr_count) as u8));
                sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_interpret(((tpe_ptr) as *mut sDot11fIEtransmit_power_env), (((2 as i32)) as u8));
                sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_category(((tpe_ptr) as *mut sDot11fIEtransmit_power_env), (((1 as i32)) as u8));
                (*(tpe_ptr)).num_tx_power = ((num_tx_power) as u8);
                {
                    count = (0 as u8);
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                        if !(((((count) as u32)) < (num_tx_power))) { break '__kf_loop_6; }
                        (*((((&raw mut (*(tpe_ptr)).tx_power)) as *mut u8)).wrapping_offset((count) as isize)) = ((((((eirp_power) as i32)).wrapping_mul((2 as i32)))) as u8);
                        __qdf_trace_noop((((53 as i32)) as u32), ((b"non-psd subord TPE %d %d\0".as_ptr()) as *const u8), ((count) as i32), (((*((((&raw mut (*(tpe_ptr)).tx_power)) as *mut u8)).wrapping_offset((count) as isize))) as i32));
                    }
                }
                if (num_extn_tx_pwr) != 0 {
                    update_ext_max_tpe_power(mac, tpe_ptr, curr_freq, (0 as u8));
                }
                { let __old = num_tpe_ies; let __nv = (__old).wrapping_add(1); num_tpe_ies = __nv; __old };
                { let __old = tpe_ptr; let __nv = (__old).wrapping_offset(1); tpe_ptr = __nv; __old };
            }
        }
        bw_val = ((wlan_reg_get_bw_value(chan_width)) as u32);
        total_tx_pwr_psd = { let __a: u32 = bw_val; let __b: u32 = (((20 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        if lim_is_session_eht_capable(session) {
            band_mask = (((((1 as u64)) << ((wlan_reg_freq_to_band(chan_freq)) as u32))) as u8);
            if is_chan_switch {
                punct_bitmap = lim_get_chan_switch_puncture(session);
                (chan_params).mhz_freq_seg1 = wlan_reg_chan_band_to_freq((*(mac)).pdev, ((*(session)).gLimWiderBWChannelSwitch).newCenterChanFreq1, band_mask);
            } else {
                punct_bitmap = lim_get_punc_chan_bit_map(session);
                (chan_params).mhz_freq_seg1 = wlan_reg_chan_band_to_freq((*(mac)).pdev, (*(session)).ch_center_freq_seg1, band_mask);
            }
        }
        if (punct_bitmap) != 0 {
            wlan_reg_set_input_punc_bitmap((((&raw mut (chan_params))) as *mut ch_params), punct_bitmap);
        }
        (chan_params).ch_width = chan_width;
        wlan_reg_set_channel_params_for_pwrmode((*(mac)).pdev, chan_freq, chan_freq, (((&raw mut (chan_params))) as *mut ch_params), (0 as i32));
        if ((chan_params).mhz_freq_seg1) != 0 {
            psd_start_freq = (((((chan_params).mhz_freq_seg1).wrapping_sub({ let __a: u32 = bw_val; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_add((((10 as i32)) as u32)));
        } else {
            psd_start_freq = (((((chan_params).mhz_freq_seg0).wrapping_sub({ let __a: u32 = bw_val; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_add((((10 as i32)) as u32)));
        }
        if (punct_bitmap) != 0 {
            wlan_reg_set_non_eht_ch_params((((&raw mut (chan_params))) as *mut ch_params), ((1 as i32)) != 0);
            wlan_reg_set_channel_params_for_pwrmode((*(mac)).pdev, chan_freq, chan_freq, (((&raw mut (chan_params))) as *mut ch_params), (0 as i32));
            legacy_bw = (chan_params).ch_width;
        } else {
            if ((bw_val) == ((((320 as i32)) as u32))) {
                legacy_bw = (((3 as i32)) as u32);
            } else {
                legacy_bw = chan_width;
            }
        }
        match ((legacy_bw) as i128) {
            0 => '__kf_sw_7: {
                max_tx_pwr_count_psd = (((1 as i32)) as u32);
                num_tx_power_psd = (((1 as i32)) as u32);
                break '__kf_sw_7;
            },
            1 => '__kf_sw_7: {
                max_tx_pwr_count_psd = (((2 as i32)) as u32);
                num_tx_power_psd = (((2 as i32)) as u32);
                break '__kf_sw_7;
            },
            2 => '__kf_sw_7: {
                max_tx_pwr_count_psd = (((3 as i32)) as u32);
                num_tx_power_psd = (((4 as i32)) as u32);
                break '__kf_sw_7;
            },
            3 | 4 => '__kf_sw_7: {
                max_tx_pwr_count_psd = (((4 as i32)) as u32);
                num_tx_power_psd = (((8 as i32)) as u32);
                break '__kf_sw_7;
            },
            _ => '__kf_sw_7: {
                return;
            },
        }
        num_extn_tx_pwr = ((total_tx_pwr_psd).wrapping_sub(num_tx_power_psd));
        (*(tpe_ptr)).present = (((1 as i32)) as u8);
        sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_count(((tpe_ptr) as *mut sDot11fIEtransmit_power_env), ((max_tx_pwr_count_psd) as u8));
        sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_interpret(((tpe_ptr) as *mut sDot11fIEtransmit_power_env), (((3 as i32)) as u8));
        sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_category(((tpe_ptr) as *mut sDot11fIEtransmit_power_env), (0 as u8));
        (*(tpe_ptr)).num_tx_power = ((num_tx_power_psd) as u8);
        curr_freq = psd_start_freq;
        {
            count = (0 as u8);
            let mut __kf_first_8: bool = true;
            '__kf_loop_8: loop {
                if __kf_first_8 { __kf_first_8 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((((count) as u32)) < (num_tx_power_psd))) { break '__kf_loop_8; }
                wlan_reg_get_client_power_for_6ghz_ap((*(mac)).pdev, (0 as u32), curr_freq, (((&raw mut (psd_tpe))) as *mut bool), (((((&raw mut (eirp_power))) as *mut u16)) as *mut i16), (((((&raw mut (psd_power))) as *mut u16)) as *mut i16));
                (*((((&raw mut (*(tpe_ptr)).tx_power)) as *mut u8)).wrapping_offset((count) as isize)) = ((((((psd_power) as i32)).wrapping_mul((2 as i32)))) as u8);
                { let __old = curr_freq; let __nv = __old.wrapping_add((((20 as i32)) as u32)); curr_freq = __nv; __nv };
                __qdf_trace_noop((((53 as i32)) as u32), ((b"psd default TPE %d %d\0".as_ptr()) as *const u8), ((count) as i32), (((*((((&raw mut (*(tpe_ptr)).tx_power)) as *mut u8)).wrapping_offset((count) as isize))) as i32));
            }
        }
        if (num_extn_tx_pwr) != 0 {
            update_ext_max_tpe_power(mac, tpe_ptr, curr_freq, ((num_extn_tx_pwr) as u8));
        }
        { let __old = num_tpe_ies; let __nv = (__old).wrapping_add(1); num_tpe_ies = __nv; __old };
        { let __old = tpe_ptr; let __nv = (__old).wrapping_offset(1); tpe_ptr = __nv; __old };
        wlan_reg_get_client_power_for_6ghz_ap((*(mac)).pdev, (((1 as i32)) as u32), chan_freq, (((&raw mut (psd_tpe))) as *mut bool), (((((&raw mut (eirp_power))) as *mut u16)) as *mut i16), (((((&raw mut (psd_power))) as *mut u16)) as *mut i16));
        curr_freq = psd_start_freq;
        if (psd_power) != 0 {
            (*(tpe_ptr)).present = (((1 as i32)) as u8);
            sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_count(((tpe_ptr) as *mut sDot11fIEtransmit_power_env), ((max_tx_pwr_count_psd) as u8));
            sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_interpret(((tpe_ptr) as *mut sDot11fIEtransmit_power_env), (((3 as i32)) as u8));
            sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_category(((tpe_ptr) as *mut sDot11fIEtransmit_power_env), (((1 as i32)) as u8));
            (*(tpe_ptr)).num_tx_power = ((num_tx_power_psd) as u8);
            {
                count = (0 as u8);
                let mut __kf_first_9: bool = true;
                '__kf_loop_9: loop {
                    if __kf_first_9 { __kf_first_9 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                    if !(((((count) as u32)) < (num_tx_power_psd))) { break '__kf_loop_9; }
                    wlan_reg_get_client_power_for_6ghz_ap((*(mac)).pdev, (((1 as i32)) as u32), curr_freq, (((&raw mut (psd_tpe))) as *mut bool), (((((&raw mut (eirp_power))) as *mut u16)) as *mut i16), (((((&raw mut (psd_power))) as *mut u16)) as *mut i16));
                    (*((((&raw mut (*(tpe_ptr)).tx_power)) as *mut u8)).wrapping_offset((count) as isize)) = ((((((psd_power) as i32)).wrapping_mul((2 as i32)))) as u8);
                    { let __old = curr_freq; let __nv = __old.wrapping_add((((20 as i32)) as u32)); curr_freq = __nv; __nv };
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"psd subord TPE %d %d\0".as_ptr()) as *const u8), ((count) as i32), (((*((((&raw mut (*(tpe_ptr)).tx_power)) as *mut u8)).wrapping_offset((count) as isize))) as i32));
                }
            }
            if (num_extn_tx_pwr) != 0 {
                update_ext_max_tpe_power(mac, tpe_ptr, curr_freq, ((num_extn_tx_pwr) as u8));
            }
            { let __old = num_tpe_ies; let __nv = (__old).wrapping_add(1); num_tpe_ies = __nv; __old };
            { let __old = tpe_ptr; let __nv = (__old).wrapping_offset(1); tpe_ptr = __nv; __old };
        }
    } // label: end
    (*(num_tpe)) = ((num_tpe_ies) as u16);
}

// source line 706
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_chan_switch_wrapper(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEChannelSwitchWrapper, mut pe_session: *mut pe_session) {
    let mut num_tpe: u16 = 0 as u16;
    let mut target_freq: u32 = 0 as u32;
    let mut ccfs0: u8 = 0 as u8;
    let mut ccfs1: u8 = 0 as u8;
    let mut ch_width: u32 = 0 as u32;
    let mut vht_ch_width: u8 = (0 as u8);
    (*(pDot11f)).present = (((1 as i32)) as u8);
    target_freq = ((*(pe_session)).gLimChannelSwitch).sw_target_freq;
    ch_width = ((*(pe_session)).gLimChannelSwitch).legacy_ch_width;
    ccfs0 = ((*(pe_session)).gLimChannelSwitch).legacy_ccfs0;
    ccfs1 = ((*(pe_session)).gLimChannelSwitch).legacy_ccfs1;
    if ((ch_width) == ((((3 as i32)) as u32))) {
        vht_ch_width = (((1 as i32)) as u8);
    }
    ((*(pDot11f)).WiderBWChanSwitchAnn).newChanWidth = vht_ch_width;
    ((*(pDot11f)).WiderBWChanSwitchAnn).newCenterChanFreq0 = ccfs0;
    ((*(pDot11f)).WiderBWChanSwitchAnn).newCenterChanFreq1 = ccfs1;
    ((*(pDot11f)).WiderBWChanSwitchAnn).present = (((1 as i32)) as u8);
    if ((*(pe_session)).vhtCapability) != 0 {
        populate_dot11f_tx_power_env(mac, pe_session, (((((((&raw mut (*(pDot11f)).transmit_power_env)) as *mut sDot11fIEtransmit_power_env)).wrapping_offset(((0 as i32)) as isize))) as *mut sDot11fIEtransmit_power_env), ((*(pe_session)).gLimChannelSwitch).ch_width, ((*(pe_session)).gLimChannelSwitch).sw_target_freq, (((&raw mut (num_tpe))) as *mut u16), ((1 as i32)) != 0);
        (*(pDot11f)).num_transmit_power_env = num_tpe;
    }
}

// source line 785
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_country(mut mac: *mut mac_context, mut ctry_ie: *mut sDot11fIECountry, mut pe_session: *mut pe_session) -> u32 {
    let mut code: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut cur_triplet_num_chans: u8 = 0 as u8;
    let mut chan_enum: i32 = 0 as i32;
    let mut chan_num: i32 = 0 as i32;
    let mut sec_cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut cur_chan: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut start: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut prev: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut buffer_triplets: [[u8; 3]; 81] = core::mem::zeroed::<[[u8; 3]; 81]>();
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut num_triplets: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut six_gig_started: bool = false;
    let mut band_bitmap: u8 = 0 as u8;
    let mut band_capability: u32 = 0 as u32;
    let mut chan_spacing_for_2ghz: u8 = 0 as u8;
    let mut chan_spacing_for_5ghz_6ghz: u8 = 0 as u8;
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    '__lbl_out: {
        cur_triplet_num_chans = (0 as u8);
        num_triplets = (0 as u8);
        status = (0 as u32);
        six_gig_started = ((0 as i32)) != 0;
        chan_spacing_for_2ghz = (((1 as i32)) as u8);
        chan_spacing_for_5ghz_6ghz = (((4 as i32)) as u8);
        mlme_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
        sec_cur_chan_list = ((__qdf_mem_malloc((3672 as u64), ((b"populate_dot11f_country\0".as_ptr()) as *const u8), (((804 as i32)) as u32))) as *mut regulatory_channel);
        if (!(!(sec_cur_chan_list).is_null())) {
            return (((2 as i32)) as u32);
        }
        if !(pe_session).is_null() {
            mlme_priv = wlan_vdev_mlme_get_ext_hdl((*(pe_session)).vdev);
            if (!(!(mlme_priv).is_null())) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mlme priv object\0".as_ptr()) as *const u8), ((b"populate_dot11f_country\0".as_ptr()) as *const u8));
                status = (((16 as i32)) as u32);
                break '__lbl_out;
            }
        }
        if (((!(!(pe_session).is_null()))) || (((!(mlme_priv).is_null()) && (((((*(mlme_priv)).country_ie_for_all_band) as i32)) != 0)))) {
            status = wlan_mlme_get_band_capability((*(mac)).psoc, (((&raw mut (band_capability))) as *mut u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Band Capability\0".as_ptr()) as *const u8), ((b"populate_dot11f_country\0".as_ptr()) as *const u8));
                break '__lbl_out;
            }
            band_bitmap = ((band_capability) as u8);
        } else {
            if (((*(pe_session)).limRFBand) == ((((3 as i32)) as u32))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wrong reg band for country info\0".as_ptr()) as *const u8), ((b"populate_dot11f_country\0".as_ptr()) as *const u8));
                status = (((16 as i32)) as u32);
                break '__lbl_out;
            }
            band_bitmap = (((((1 as u64)) << (((*(pe_session)).limRFBand) as u32))) as u8);
        }
        chan_num = ((wlan_reg_get_secondary_band_channel_list((*(mac)).pdev, band_bitmap, sec_cur_chan_list)) as i32);
        if (!((chan_num) != 0)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get cur_chan list\0".as_ptr()) as *const u8), ((b"populate_dot11f_country\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        wlan_reg_read_current_country((*(mac)).psoc, (((&raw mut (code))) as *mut u8));
        qdf_mem_copy((((((&raw mut (*(ctry_ie)).country)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (code))) as *mut u8)) as *const core::ffi::c_void), (((2 as i32)) as u32));
        (*((((&raw mut (*(ctry_ie)).country)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((4 as i32)) as u8);
        start = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
        prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
        {
            chan_enum = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
                if !(((chan_enum) < (chan_num))) { break '__kf_loop_1; }
                cur_chan = ((((sec_cur_chan_list).wrapping_offset((chan_enum) as isize))) as *mut regulatory_channel);
                if ((((((*(cur_chan)).chan_flags) as u64)) & ((1 as u64)))) != 0 {
                    continue '__kf_loop_1;
                }
                if (((((wlan_reg_is_6ghz_chan_freq((((*(cur_chan)).center_freq) as u16))) as i32)) != 0) && ((!(six_gig_started)))) {
                    (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset((num_triplets) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((201 as i32)) as u8);
                    (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset((num_triplets) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((131 as i32)) as u8);
                    { let __old = num_triplets; let __nv = (__old).wrapping_add(1); num_triplets = __nv; __old };
                    six_gig_started = ((1 as i32)) != 0;
                }
                if ((((((!(start).is_null()) && (!(prev).is_null()))) && ((((((((((*(prev)).chan_num) as i32)).wrapping_add(((chan_spacing_for_2ghz) as i32)))) == ((((*(cur_chan)).chan_num) as i32)))) || ((((((((*(prev)).chan_num) as i32)).wrapping_add(((chan_spacing_for_5ghz_6ghz) as i32)))) == ((((*(cur_chan)).chan_num) as i32)))))))) && ((((*(start)).tx_power) == ((*(cur_chan)).tx_power)))) {
                    prev = cur_chan;
                    { let __old = cur_triplet_num_chans; let __nv = (__old).wrapping_add(1); cur_triplet_num_chans = __nv; __old };
                    continue '__kf_loop_1;
                }
                if ((!(start).is_null()) && (!(prev).is_null())) {
                    (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset((num_triplets) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*(start)).chan_num;
                    (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset((num_triplets) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((cur_triplet_num_chans) as i32)).wrapping_add((1 as i32)))) as u8);
                    (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset((num_triplets) as isize))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((*(start)).tx_power) as u8);
                    start = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
                    cur_triplet_num_chans = (0 as u8);
                    { let __old = num_triplets; let __nv = (__old).wrapping_add(1); num_triplets = __nv; __old };
                    if ((((num_triplets) as i32)) > ((80 as i32))) {
                        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Triplets number exceed max size\0".as_ptr()) as *const u8), ((b"populate_dot11f_country\0".as_ptr()) as *const u8));
                        status = (((16 as i32)) as u32);
                        break '__lbl_out;
                    }
                }
                if ((((chan_enum) == ((101 as i32)))) && ((((six_gig_started) as i32)) != 0)) {
                    (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset((num_triplets) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((201 as i32)) as u8);
                    (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset((num_triplets) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((132 as i32)) as u8);
                    { let __old = num_triplets; let __nv = (__old).wrapping_add(1); num_triplets = __nv; __old };
                    (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset((num_triplets) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((201 as i32)) as u8);
                    (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset((num_triplets) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((133 as i32)) as u8);
                    { let __old = num_triplets; let __nv = (__old).wrapping_add(1); num_triplets = __nv; __old };
                    (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset((num_triplets) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((201 as i32)) as u8);
                    (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset((num_triplets) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((134 as i32)) as u8);
                    { let __old = num_triplets; let __nv = (__old).wrapping_add(1); num_triplets = __nv; __old };
                }
                start = cur_chan;
                prev = cur_chan;
            }
        }
        if !(start).is_null() {
            (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset((num_triplets) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*(start)).chan_num;
            (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset((num_triplets) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((cur_triplet_num_chans) as i32)).wrapping_add((1 as i32)))) as u8);
            (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset((num_triplets) as isize))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((*(start)).tx_power) as u8);
            { let __old = num_triplets; let __nv = (__old).wrapping_add(1); num_triplets = __nv; __old };
        }
        if (!((num_triplets) != 0)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No triplet present\0".as_ptr()) as *const u8), ((b"populate_dot11f_country\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        (*(ctry_ie)).num_more_triplets = ((((((num_triplets) as i32)).wrapping_sub((1 as i32)))) as u8);
        (*((((&raw mut (*(ctry_ie)).first_triplet)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (*(ctry_ie)).first_triplet)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (*(ctry_ie)).first_triplet)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(ctry_ie)).num_more_triplets) as i32)))) { break '__kf_loop_2; }
                {
                    j = (0 as u8);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as i32)) < ((3 as i32)))) { break '__kf_loop_3; }
                        (*((((((((&raw mut (*(ctry_ie)).more_triplets)) as *mut [u8; 3])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset((j) as isize)) = (*((((((((&raw mut (buffer_triplets))) as *mut [u8; 3])).wrapping_offset((((((i) as i32)).wrapping_add((1 as i32)))) as isize))) as *mut u8)).wrapping_offset((j) as isize));
                    }
                }
            }
        }
        (*(ctry_ie)).present = (((1 as i32)) as u8);
    } // label: out
    __qdf_mem_free(((sec_cur_chan_list) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 958
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_ds_params(mut mac_ctx: *mut mac_context, mut dot11f_param: *mut sDot11fIEDSParams, mut freq: u32) -> u32 {
    if wlan_reg_is_24ghz_ch_freq(freq) {
        (*(dot11f_param)).curr_channel = wlan_reg_freq_to_chan((*(mac_ctx)).pdev, freq);
        (*(dot11f_param)).present = (((1 as i32)) as u8);
    }
    return (0 as u32);
}

// source line 975
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_edca_param_set(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEEDCAParamSet, mut pe_session: *mut pe_session) {
    if (pe_session::__bf_get_limQosEnabled(((pe_session) as *const pe_session))) != 0 {
        (*(pDot11f)).qos = (((((240 as i32)) & ((((((*(pe_session)).gLimEdcaParamSetCount) as i32)) << (((4 as i32)) as u32))))) as u8);
        sDot11fIEEDCAParamSet::__bf_set_acbe_aifsn(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((((15 as i32)) & ((if ((((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)) < ((2 as i32))) { (2 as i32) } else { ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32) })))) as u8));
        sDot11fIEEDCAParamSet::__bf_set_acbe_acm(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((((1 as i32)) & (((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)))) as u8));
        sDot11fIEEDCAParamSet::__bf_set_acbe_aci(((pDot11f) as *mut sDot11fIEEDCAParamSet), (0 as u8));
        sDot11fIEEDCAParamSet::__bf_set_acbe_acwmin(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((((15 as i32)) & (((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8));
        sDot11fIEEDCAParamSet::__bf_set_acbe_acwmax(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((((15 as i32)) & (((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8));
        (*(pDot11f)).acbe_txoplimit = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).txoplimit)) as *const u16);
        sDot11fIEEDCAParamSet::__bf_set_acbk_aifsn(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((((15 as i32)) & ((if ((((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)) < ((2 as i32))) { (2 as i32) } else { ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32) })))) as u8));
        sDot11fIEEDCAParamSet::__bf_set_acbk_acm(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((((1 as i32)) & (((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)))) as u8));
        sDot11fIEEDCAParamSet::__bf_set_acbk_aci(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((1 as i32)) as u8));
        sDot11fIEEDCAParamSet::__bf_set_acbk_acwmin(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((((15 as i32)) & (((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8));
        sDot11fIEEDCAParamSet::__bf_set_acbk_acwmax(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((((15 as i32)) & (((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8));
        (*(pDot11f)).acbk_txoplimit = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).txoplimit)) as *const u16);
        sDot11fIEEDCAParamSet::__bf_set_acvi_aifsn(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((((15 as i32)) & ((if ((((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)) < ((2 as i32))) { (2 as i32) } else { ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32) })))) as u8));
        sDot11fIEEDCAParamSet::__bf_set_acvi_acm(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((((1 as i32)) & (((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)))) as u8));
        sDot11fIEEDCAParamSet::__bf_set_acvi_aci(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((2 as i32)) as u8));
        sDot11fIEEDCAParamSet::__bf_set_acvi_acwmin(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((((15 as i32)) & (((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8));
        sDot11fIEEDCAParamSet::__bf_set_acvi_acwmax(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((((15 as i32)) & (((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8));
        (*(pDot11f)).acvi_txoplimit = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).txoplimit)) as *const u16);
        sDot11fIEEDCAParamSet::__bf_set_acvo_aifsn(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((((15 as i32)) & ((if ((((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)) < ((2 as i32))) { (2 as i32) } else { ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32) })))) as u8));
        sDot11fIEEDCAParamSet::__bf_set_acvo_acm(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((((1 as i32)) & (((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)))) as u8));
        sDot11fIEEDCAParamSet::__bf_set_acvo_aci(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((3 as i32)) as u8));
        sDot11fIEEDCAParamSet::__bf_set_acvo_acwmin(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((((15 as i32)) & (((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8));
        sDot11fIEEDCAParamSet::__bf_set_acvo_acwmax(((pDot11f) as *mut sDot11fIEEDCAParamSet), (((((15 as i32)) & (((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8));
        (*(pDot11f)).acvo_txoplimit = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).txoplimit)) as *const u16);
        (*(pDot11f)).present = (((1 as i32)) as u8);
    }
}

// source line 1045
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_erp_info(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEERPInfo, mut pe_session: *mut pe_session) -> u32 {
    let mut val: u32 = 0 as u32;
    let mut rfBand: u32 = (((3 as i32)) as u32);
    lim_get_rf_band_new(mac, (((&raw mut (rfBand))) as *mut u32), pe_session);
    if (((0 as u32)) == (rfBand)) {
        (*(pDot11f)).present = (((1 as i32)) as u8);
        val = sCfgProtection::__bf_get_fromllb((((&raw mut (*(pe_session)).cfgProtection)) as *const sCfgProtection));
        if (!((val) != 0)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 11B protection not enabled. Not populating ERP IE %d\0".as_ptr()) as *const u8), ((b"populate_dot11f_erp_info\0".as_ptr()) as *const u8), val);
            return (0 as u32);
        }
        if (((*(pe_session)).gLim11bParams).protectionEnabled) != 0 {
            sDot11fIEERPInfo::__bf_set_non_erp_present(((pDot11f) as *mut sDot11fIEERPInfo), (((1 as i32)) as u8));
            sDot11fIEERPInfo::__bf_set_use_prot(((pDot11f) as *mut sDot11fIEERPInfo), (((1 as i32)) as u8));
        }
        if (((*(pe_session)).gLimOlbcParams).protectionEnabled) != 0 {
            sDot11fIEERPInfo::__bf_set_use_prot(((pDot11f) as *mut sDot11fIEERPInfo), (((1 as i32)) as u8));
        }
        if (((((((*(pe_session)).gLimNoShortParams).numNonShortPreambleSta) as i32)) != 0) || ((!((((*(pe_session)).beaconParams).fShortPreamble) != 0)))) {
            sDot11fIEERPInfo::__bf_set_barker_preamble(((pDot11f) as *mut sDot11fIEERPInfo), (((1 as i32)) as u8));
        }
    }
    return (0 as u32);
}

// source line 1084
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_ext_supp_rates(mut mac: *mut mac_context, mut nChannelNum: u8, mut pDot11f: *mut sDot11fIEExtSuppRates, mut pe_session: *mut pe_session) -> u32 {
    let mut n_rates: u64 = (0 as u64);
    let mut rates: [u8; 12] = core::mem::zeroed::<[u8; 12]>();
    if (((255 as i32)) == (((nChannelNum) as i32))) {
        if !(pe_session).is_null() {
            n_rates = ((core::ptr::read_unaligned(((&raw mut ((*(pe_session)).extRateSet).numRates)) as *const u8)) as u64);
            qdf_mem_copy((((((&raw mut (rates))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(pe_session)).extRateSet).rate)) as *mut u8)) as *const core::ffi::c_void), ((n_rates) as u32));
        } else {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no session context exists while populating Operational Rate Set\0".as_ptr()) as *const u8), ((b"populate_dot11f_ext_supp_rates\0".as_ptr()) as *const u8));
        }
    } else {
        if (((14 as i32)) >= (((nChannelNum) as i32))) {
            if (!(!(pe_session).is_null())) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pe_session\0".as_ptr()) as *const u8), ((b"populate_dot11f_ext_supp_rates\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            n_rates = mlme_get_ext_opr_rate((*(pe_session)).vdev, (((&raw mut (rates))) as *mut u8), (12u64));
        }
    }
    if (((0 as u64)) != (n_rates)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"ext supp rates present, num %d\0".as_ptr()) as *const u8), ((((n_rates) as u8)) as i32));
        (*(pDot11f)).num_rates = ((n_rates) as u8);
        qdf_mem_copy((((((&raw mut (*(pDot11f)).rates)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (rates))) as *mut u8)) as *const core::ffi::c_void), ((n_rates) as u32));
        (*(pDot11f)).present = (((1 as i32)) as u8);
    }
    return (0 as u32);
}

// source line 1125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_ext_supp_rates1(mut mac: *mut mac_context, mut nChannelNum: u8, mut pDot11f: *mut sDot11fIEExtSuppRates) -> u32 {
    let mut nRates: u64 = 0 as u64;
    let mut nsir_status: u32 = 0 as u32;
    let mut rates: [u8; 12] = core::mem::zeroed::<[u8; 12]>();
    if (((14 as i32)) < (((nChannelNum) as i32))) {
        (*(pDot11f)).present = (0 as u8);
        return (0 as u32);
    }
    nRates = (((12 as i32)) as u64);
    nsir_status = wlan_mlme_get_cfg_str((((&raw mut (rates))) as *mut u8), (((&raw mut ((*((*(mac)).mlme_cfg)).rates).supported_11a)) as *mut mlme_cfg_str), (((&raw mut (nRates))) as *mut u64));
    if (((0 as u32)) != (nsir_status)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to retrieve nItem from CFG status: %d\0".as_ptr()) as *const u8), ((b"populate_dot11f_ext_supp_rates1\0".as_ptr()) as *const u8), nsir_status);
        return nsir_status;
    }
    if (((0 as u64)) != (nRates)) {
        (*(pDot11f)).num_rates = ((nRates) as u8);
        qdf_mem_copy((((((&raw mut (*(pDot11f)).rates)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (rates))) as *mut u8)) as *const core::ffi::c_void), ((nRates) as u32));
        (*(pDot11f)).present = (((1 as i32)) as u8);
    }
    return (0 as u32);
}

// source line 1161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_ht_caps(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut pDot11f: *mut sDot11fIEHTCaps) -> u32 {
    let mut ncfglen: u64 = 0 as u64;
    let mut nSirStatus: u32 = 0 as u32;
    let mut disable_high_ht_mcs_2x2: u8 = (0 as u8);
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut cb_mode: u8 = 0 as u8;
    let mut pTxBFCapabilityInfo: *mut sSirMacTxBFCapabilityInfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacTxBFCapabilityInfo);
    let mut pASCapabilityInfo: *mut sSirMacASCapabilityInfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacASCapabilityInfo);
    let mut ht_cap_info: *mut mlme_ht_capabilities_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_ht_capabilities_info);
    let mut vht_cap_info: *mut mlme_vht_capabilities_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_vht_capabilities_info);
    ht_cap_info = (((&raw mut ((*((*(mac)).mlme_cfg)).ht_caps).ht_cap_info)) as *mut mlme_ht_capabilities_info);
    vht_cap_info = (((&raw mut ((*((*(mac)).mlme_cfg)).vht_caps).vht_cap_info)) as *mut mlme_vht_capabilities_info);
    sDot11fIEHTCaps::__bf_set_greenField(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_green_field(((ht_cap_info) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_delayedBA(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_delayed_ba(((ht_cap_info) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_maximalAMSDUsize(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_maximal_amsdu_size(((ht_cap_info) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_dsssCckMode40MHz(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_dsss_cck_mode_40_mhz(((ht_cap_info) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_psmp(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_psmp(((ht_cap_info) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_stbcControlFrame(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_stbc_control_frame(((ht_cap_info) as *const mlme_ht_capabilities_info)));
    sDot11fIEHTCaps::__bf_set_lsigTXOPProtection(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_l_sig_tx_op_protection(((ht_cap_info) as *const mlme_ht_capabilities_info)));
    if (!(!(pe_session).is_null())) {
        sDot11fIEHTCaps::__bf_set_supportedChannelWidthSet(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_supported_channel_width_set(((ht_cap_info) as *const mlme_ht_capabilities_info)));
        sDot11fIEHTCaps::__bf_set_advCodingCap(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_adv_coding_cap(((ht_cap_info) as *const mlme_ht_capabilities_info)));
        sDot11fIEHTCaps::__bf_set_txSTBC(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_tx_stbc(((ht_cap_info) as *const mlme_ht_capabilities_info)));
        sDot11fIEHTCaps::__bf_set_rxSTBC(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_rx_stbc(((ht_cap_info) as *const mlme_ht_capabilities_info)));
        sDot11fIEHTCaps::__bf_set_shortGI20MHz(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_short_gi_20_mhz(((ht_cap_info) as *const mlme_ht_capabilities_info)));
        sDot11fIEHTCaps::__bf_set_shortGI40MHz(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_short_gi_40_mhz(((ht_cap_info) as *const mlme_ht_capabilities_info)));
        sDot11fIEHTCaps::__bf_set_mimoPowerSave(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_mimo_power_save(((ht_cap_info) as *const mlme_ht_capabilities_info)));
    } else {
        cb_mode = lim_get_cb_mode_for_freq(mac, pe_session, (*(pe_session)).curr_op_freq);
        if (((((((wlan_reg_is_24ghz_ch_freq((*(pe_session)).curr_op_freq)) as i32)) != 0) && ((((*(pe_session)).limSystemRole) == ((((2 as i32)) as u32)))))) && (((((cb_mode) as i32)) != ((0 as i32))))) {
            sDot11fIEHTCaps::__bf_set_supportedChannelWidthSet(((pDot11f) as *mut sDot11fIEHTCaps), (((1 as i32)) as u16));
            (ch_params).ch_width = (((1 as i32)) as u32);
            wlan_reg_set_channel_params_for_pwrmode((*(mac)).pdev, (*(pe_session)).curr_op_freq, (0 as u32), (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
            if (((ch_params).ch_width) != ((((1 as i32)) as u32))) {
                sDot11fIEHTCaps::__bf_set_supportedChannelWidthSet(((pDot11f) as *mut sDot11fIEHTCaps), (0 as u16));
            }
        } else {
            if (((*(pe_session)).limSystemRole) == ((((2 as i32)) as u32))) {
                if (((*(pe_session)).ch_width) == ((0 as u32))) {
                    sDot11fIEHTCaps::__bf_set_supportedChannelWidthSet(((pDot11f) as *mut sDot11fIEHTCaps), (0 as u16));
                } else {
                    sDot11fIEHTCaps::__bf_set_supportedChannelWidthSet(((pDot11f) as *mut sDot11fIEHTCaps), (((1 as i32)) as u16));
                }
            } else {
                sDot11fIEHTCaps::__bf_set_supportedChannelWidthSet(((pDot11f) as *mut sDot11fIEHTCaps), (((*(pe_session)).htSupportedChannelWidthSet) as u16));
            }
        }
        sDot11fIEHTCaps::__bf_set_advCodingCap(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_adv_coding_cap((((&raw mut (*(pe_session)).ht_config)) as *const mlme_ht_capabilities_info)));
        sDot11fIEHTCaps::__bf_set_txSTBC(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_tx_stbc((((&raw mut (*(pe_session)).ht_config)) as *const mlme_ht_capabilities_info)));
        sDot11fIEHTCaps::__bf_set_rxSTBC(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_rx_stbc((((&raw mut (*(pe_session)).ht_config)) as *const mlme_ht_capabilities_info)));
        sDot11fIEHTCaps::__bf_set_shortGI20MHz(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_short_gi_20_mhz((((&raw mut (*(pe_session)).ht_config)) as *const mlme_ht_capabilities_info)));
        sDot11fIEHTCaps::__bf_set_shortGI40MHz(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_short_gi_40_mhz((((&raw mut (*(pe_session)).ht_config)) as *const mlme_ht_capabilities_info)));
        sDot11fIEHTCaps::__bf_set_mimoPowerSave(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_capabilities_info::__bf_get_mimo_power_save((((&raw mut (*(pe_session)).ht_config)) as *const mlme_ht_capabilities_info)));
    }
    if ((((sDot11fIEHTCaps::__bf_get_supportedChannelWidthSet(((pDot11f) as *const sDot11fIEHTCaps))) as i32)) == ((0 as i32))) {
        sDot11fIEHTCaps::__bf_set_shortGI40MHz(((pDot11f) as *mut sDot11fIEHTCaps), (0 as u16));
    }
    sDot11fIEHTCaps::__bf_set_maxRxAMPDUFactor(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_param_info::__bf_get_max_rx_ampdu_factor((((&raw mut ((*((*(mac)).mlme_cfg)).ht_caps).ampdu_params)) as *const mlme_ht_param_info)));
    sDot11fIEHTCaps::__bf_set_mpduDensity(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_param_info::__bf_get_mpdu_density((((&raw mut ((*((*(mac)).mlme_cfg)).ht_caps).ampdu_params)) as *const mlme_ht_param_info)));
    sDot11fIEHTCaps::__bf_set_reserved1(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_param_info::__bf_get_reserved((((&raw mut ((*((*(mac)).mlme_cfg)).ht_caps).ampdu_params)) as *const mlme_ht_param_info)));
    ncfglen = (((16 as i32)) as u64);
    nSirStatus = wlan_mlme_get_cfg_str((((&raw mut (*(pDot11f)).supportedMCSSet)) as *mut u8), (((&raw mut ((*((*(mac)).mlme_cfg)).rates).supported_mcs_set)) as *mut mlme_cfg_str), (((&raw mut (ncfglen))) as *mut u64));
    if (((0 as u32)) != (nSirStatus)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to retrieve nItem from CFG status: %d\0".as_ptr()) as *const u8), ((b"populate_dot11f_ht_caps\0".as_ptr()) as *const u8), nSirStatus);
        return nSirStatus;
    }
    if !(pe_session).is_null() {
        disable_high_ht_mcs_2x2 = ((*((*(mac)).mlme_cfg)).rates).disable_high_ht_mcs_2x2;
        if (((((*(pe_session)).nss) as i32)) == ((1 as i32))) {
            (*((((&raw mut (*(pDot11f)).supportedMCSSet)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
            sDot11fIEHTCaps::__bf_set_txSTBC(((pDot11f) as *mut sDot11fIEHTCaps), (0 as u16));
        } else {
            if (((((((wlan_reg_is_24ghz_ch_freq((*(pe_session)).curr_op_freq)) as i32)) != 0) && ((((disable_high_ht_mcs_2x2) as i32)) != 0))) && ((((*(pe_session)).opmode) == ((0 as u32))))) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Disabling high HT MCS [%d]\0".as_ptr()) as *const u8), ((disable_high_ht_mcs_2x2) as i32));
                (*((((&raw mut (*(pDot11f)).supportedMCSSet)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(pDot11f)).supportedMCSSet)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) >> ((((disable_high_ht_mcs_2x2) as i32)) as u32))) as u8);
            }
        }
        wlan_ll_lt_sap_get_mcs((*(mac)).psoc, pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session)), (((&raw mut (*(pDot11f)).supportedMCSSet)) as *mut u8));
    }
    if ((((((((!(pe_session).is_null()) && ((((*(pe_session)).limSystemRole) == ((((2 as i32)) as u32)))))) && ((((((*((*(mac)).mlme_cfg)).ht_caps).enable_smps) as i32)) != 0))) && ((!((*(pe_session)).supported_nss_1x1))))) && (((((mlme_ht_capabilities_info::__bf_get_mimo_power_save((((&raw mut (*(pe_session)).ht_config)) as *const mlme_ht_capabilities_info))) as i32)) != ((3 as i32))))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Add SM power save IE: %d\0".as_ptr()) as *const u8), ((((*((*(mac)).mlme_cfg)).ht_caps).smps) as i32));
        sDot11fIEHTCaps::__bf_set_mimoPowerSave(((pDot11f) as *mut sDot11fIEHTCaps), ((((*((*(mac)).mlme_cfg)).ht_caps).smps) as u16));
    }
    sDot11fIEHTCaps::__bf_set_pco(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_ext_cap_info::__bf_get_pco((((&raw mut ((*((*(mac)).mlme_cfg)).ht_caps).ext_cap_info)) as *const mlme_ht_ext_cap_info)));
    sDot11fIEHTCaps::__bf_set_transitionTime(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_ext_cap_info::__bf_get_transition_time((((&raw mut ((*((*(mac)).mlme_cfg)).ht_caps).ext_cap_info)) as *const mlme_ht_ext_cap_info)));
    sDot11fIEHTCaps::__bf_set_mcsFeedback(((pDot11f) as *mut sDot11fIEHTCaps), mlme_ht_ext_cap_info::__bf_get_mcs_feedback((((&raw mut ((*((*(mac)).mlme_cfg)).ht_caps).ext_cap_info)) as *const mlme_ht_ext_cap_info)));
    pTxBFCapabilityInfo = (((((&raw mut (*(vht_cap_info)).tx_bf_cap)) as *mut u8)) as *mut sSirMacTxBFCapabilityInfo);
    sDot11fIEHTCaps::__bf_set_txBF(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_txBF(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_rxStaggeredSounding(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_rxStaggeredSounding(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_txStaggeredSounding(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_txStaggeredSounding(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_rxZLF(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_rxZLF(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_txZLF(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_txZLF(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_implicitTxBF(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_implicitTxBF(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_calibration(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_calibration(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_explicitCSITxBF(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_explicitCSITxBF(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_explicitUncompressedSteeringMatrix(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_explicitUncompressedSteeringMatrix(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_explicitBFCSIFeedback(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_explicitBFCSIFeedback(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_explicitUncompressedSteeringMatrixFeedback(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_explicitUncompressedSteeringMatrixFeedback(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_explicitCompressedSteeringMatrixFeedback(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_explicitCompressedSteeringMatrixFeedback(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_csiNumBFAntennae(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_csiNumBFAntennae(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_uncompressedSteeringMatrixBFAntennae(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_uncompressedSteeringMatrixBFAntennae(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_compressedSteeringMatrixBFAntennae(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacTxBFCapabilityInfo::__bf_get_compressedSteeringMatrixBFAntennae(((pTxBFCapabilityInfo) as *const sSirMacTxBFCapabilityInfo)));
    pASCapabilityInfo = (((((&raw mut (*(vht_cap_info)).as_cap)) as *mut u8)) as *mut sSirMacASCapabilityInfo);
    sDot11fIEHTCaps::__bf_set_antennaSelection(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacASCapabilityInfo::__bf_get_antennaSelection(((pASCapabilityInfo) as *const sSirMacASCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_explicitCSIFeedbackTx(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacASCapabilityInfo::__bf_get_explicitCSIFeedbackTx(((pASCapabilityInfo) as *const sSirMacASCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_antennaIndicesFeedbackTx(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacASCapabilityInfo::__bf_get_antennaIndicesFeedbackTx(((pASCapabilityInfo) as *const sSirMacASCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_explicitCSIFeedback(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacASCapabilityInfo::__bf_get_explicitCSIFeedback(((pASCapabilityInfo) as *const sSirMacASCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_antennaIndicesFeedback(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacASCapabilityInfo::__bf_get_antennaIndicesFeedback(((pASCapabilityInfo) as *const sSirMacASCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_rxAS(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacASCapabilityInfo::__bf_get_rxAS(((pASCapabilityInfo) as *const sSirMacASCapabilityInfo)));
    sDot11fIEHTCaps::__bf_set_txSoundingPPDUs(((pDot11f) as *mut sDot11fIEHTCaps), sSirMacASCapabilityInfo::__bf_get_txSoundingPPDUs(((pASCapabilityInfo) as *const sSirMacASCapabilityInfo)));
    (*(pDot11f)).present = (((1 as i32)) as u8);
    return (0 as u32);
}

// source line 1334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_cb_mode(mut mac: *mut mac_context, mut ch_freq: u32, mut ie_struct: *mut sDot11fBeaconIEs, mut pe_session: *mut pe_session) -> u32 {
    let mut crypto_params: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut cb_mode: u32 = (0 as u32);
    let mut sec_ch_freq: u32 = (0 as u32);
    let mut self_cb_mode: u32 = 0 as u32;
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    self_cb_mode = ((lim_get_cb_mode_for_freq(mac, pe_session, ch_freq)) as u32);
    if ((self_cb_mode) == ((0 as u32))) {
        return (0 as u32);
    }
    if (((((((((*(pe_session)).dot11mode) as i32)) == ((2 as i32)))) || ((((((*(pe_session)).dot11mode) as i32)) == ((4 as i32)))))) || ((((((*(pe_session)).dot11mode) as i32)) == ((3 as i32))))) {
        return (0 as u32);
    }
    if (!((((((((*(ie_struct)).HTCaps).present) as i32)) != 0) && ((((1 as i32)) == (((sDot11fIEHTCaps::__bf_get_supportedChannelWidthSet((((&raw mut (*(ie_struct)).HTCaps)) as *const sDot11fIEHTCaps))) as i32))))))) {
        return (0 as u32);
    }
    if (!((((*(ie_struct)).HTInfo).present) != 0)) {
        return (0 as u32);
    }
    crypto_params = wlan_crypto_vdev_get_crypto_params((*(pe_session)).vdev);
    if ((!(crypto_params).is_null()) && (((((*(crypto_params)).ucastcipherset) & ((((2 as i32)) as u32)))) != 0)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"No channel bonding in TKIP mode, ucast: %x\0".as_ptr()) as *const u8), (*(crypto_params)).ucastcipherset);
        return (0 as u32);
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"ch freq %d scws %u rtws %u sco %u\0".as_ptr()) as *const u8), ch_freq, ((sDot11fIEHTCaps::__bf_get_supportedChannelWidthSet((((&raw mut (*(ie_struct)).HTCaps)) as *const sDot11fIEHTCaps))) as i32), ((sDot11fIEHTInfo::__bf_get_recommendedTxWidthSet((((&raw mut (*(ie_struct)).HTInfo)) as *const sDot11fIEHTInfo))) as i32), ((sDot11fIEHTInfo::__bf_get_secondaryChannelOffset((((&raw mut (*(ie_struct)).HTInfo)) as *const sDot11fIEHTInfo))) as i32));
    if ((((sDot11fIEHTInfo::__bf_get_recommendedTxWidthSet((((&raw mut (*(ie_struct)).HTInfo)) as *const sDot11fIEHTInfo))) as i32)) == ((1 as i32))) {
        cb_mode = ((sDot11fIEHTInfo::__bf_get_secondaryChannelOffset((((&raw mut (*(ie_struct)).HTInfo)) as *const sDot11fIEHTInfo))) as u32);
    } else {
        cb_mode = (0 as u32);
    }
    match ((cb_mode) as i128) {
        1 => '__kf_sw_1: {
            sec_ch_freq = ((ch_freq).wrapping_add((((20 as i32)) as u32)));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            sec_ch_freq = ((ch_freq).wrapping_sub((((20 as i32)) as u32)));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if ((cb_mode) != ((0 as u32))) {
        (ch_params).ch_width = (((1 as i32)) as u32);
        wlan_reg_set_channel_params_for_pwrmode((*(mac)).pdev, ch_freq, sec_ch_freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
        if (((((ch_params).ch_width) == ((0 as u32)))) || ((((((ch_params).sec_ch_offset) as u32)) != (cb_mode)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ch freq %d :: Supported HT BW %d and cbmode %d, APs HT BW %d and cbmode %d, so switch to 20Mhz\0".as_ptr()) as *const u8), ((b"wlan_get_cb_mode\0".as_ptr()) as *const u8), ch_freq, (ch_params).ch_width, (((ch_params).sec_ch_offset) as i32), ((sDot11fIEHTInfo::__bf_get_recommendedTxWidthSet((((&raw mut (*(ie_struct)).HTInfo)) as *const sDot11fIEHTInfo))) as i32), cb_mode);
            cb_mode = (0 as u32);
        }
    }
    return cb_mode;
}

// source line 1411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_log_vht_cap(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEVHTCaps) {
}

// source line 1456
unsafe extern "C" fn lim_log_vht_operation(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEVHTOperation) {
}

// source line 1469
unsafe extern "C" fn lim_log_operating_mode(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEOperatingMode) {
}

// source line 1479
unsafe extern "C" fn lim_log_qos_map_set(mut mac: *mut mac_context, mut pQosMapSet: *mut qos_map_set) {
    if (((((*(pQosMapSet)).num_dscp_exceptions) as i32)) > ((21 as i32))) {
        (*(pQosMapSet)).num_dscp_exceptions = (((21 as i32)) as u8);
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"num of dscp exceptions: %d\0".as_ptr()) as *const u8), (((*(pQosMapSet)).num_dscp_exceptions) as i32));
    qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (*(pQosMapSet)).dscp_exceptions)) as *mut [u8; 2])) as *mut core::ffi::c_void), (((42u64)) as i32));
    qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (*(pQosMapSet)).dscp_range)) as *mut [u8; 2])) as *mut core::ffi::c_void), (((16u64)) as i32));
}

// source line 1495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_vht_caps(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut pDot11f: *mut sDot11fIEVHTCaps) -> u32 {
    let mut nCfgValue: u32 = (0 as u32);
    let mut vht_cap_info: *mut mlme_vht_capabilities_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_vht_capabilities_info);
    if (!(!((*(mac)).mlme_cfg).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mlme cfg\0".as_ptr()) as *const u8), ((b"populate_dot11f_vht_caps\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vht_cap_info = (((&raw mut ((*((*(mac)).mlme_cfg)).vht_caps).vht_cap_info)) as *mut mlme_vht_capabilities_info);
    (*(pDot11f)).present = (((1 as i32)) as u8);
    nCfgValue = (((*(vht_cap_info)).ampdu_len) as u32);
    sDot11fIEVHTCaps::__bf_set_maxMPDULen(((pDot11f) as *mut sDot11fIEVHTCaps), ((nCfgValue) & ((((3 as i32)) as u32))));
    nCfgValue = (((*(vht_cap_info)).supp_chan_width) as u32);
    sDot11fIEVHTCaps::__bf_set_supportedChannelWidthSet(((pDot11f) as *mut sDot11fIEVHTCaps), ((nCfgValue) & ((((3 as i32)) as u32))));
    nCfgValue = (0 as u32);
    if !(pe_session).is_null() {
        if lim_is_he_6ghz_band(pe_session) {
            (*(pDot11f)).present = (0 as u8);
            return (0 as u32);
        }
        if wlan_reg_is_24ghz_ch_freq((*(pe_session)).curr_op_freq) {
            sDot11fIEVHTCaps::__bf_set_supportedChannelWidthSet(((pDot11f) as *mut sDot11fIEVHTCaps), (0 as u32));
        }
        if (((((*(pe_session)).ch_width) < ((((2 as i32)) as u32)))) || ((((((*(pe_session)).ch_width) == ((((2 as i32)) as u32)))) && (((wlan_mlme_get_max_curr_bw((*(mac)).pdev, (*(pe_session)).curr_op_freq, (*(pe_session)).ch_width)) < ((((3 as i32)) as u32))))))) {
            sDot11fIEVHTCaps::__bf_set_supportedChannelWidthSet(((pDot11f) as *mut sDot11fIEVHTCaps), (0 as u32));
        }
        if (mlme_ht_capabilities_info::__bf_get_adv_coding_cap((((&raw mut (*(pe_session)).ht_config)) as *const mlme_ht_capabilities_info))) != 0 {
            sDot11fIEVHTCaps::__bf_set_ldpcCodingCap(((pDot11f) as *mut sDot11fIEVHTCaps), wlan_vht_config::__bf_get_ldpc_coding((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config)));
        }
        sDot11fIEVHTCaps::__bf_set_shortGI80MHz(((pDot11f) as *mut sDot11fIEVHTCaps), wlan_vht_config::__bf_get_shortgi80((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config)));
        if (sDot11fIEVHTCaps::__bf_get_supportedChannelWidthSet(((pDot11f) as *const sDot11fIEVHTCaps))) != 0 {
            sDot11fIEVHTCaps::__bf_set_shortGI160and80plus80MHz(((pDot11f) as *mut sDot11fIEVHTCaps), wlan_vht_config::__bf_get_shortgi160and80plus80((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config)));
        }
        if (mlme_ht_capabilities_info::__bf_get_tx_stbc((((&raw mut (*(pe_session)).ht_config)) as *const mlme_ht_capabilities_info))) != 0 {
            sDot11fIEVHTCaps::__bf_set_txSTBC(((pDot11f) as *mut sDot11fIEVHTCaps), wlan_vht_config::__bf_get_tx_stbc((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config)));
        }
        if (mlme_ht_capabilities_info::__bf_get_rx_stbc((((&raw mut (*(pe_session)).ht_config)) as *const mlme_ht_capabilities_info))) != 0 {
            sDot11fIEVHTCaps::__bf_set_rxSTBC(((pDot11f) as *mut sDot11fIEVHTCaps), wlan_vht_config::__bf_get_rx_stbc((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config)));
        }
        sDot11fIEVHTCaps::__bf_set_suBeamformeeCap(((pDot11f) as *mut sDot11fIEVHTCaps), wlan_vht_config::__bf_get_su_beam_formee((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config)));
        if (wlan_vht_config::__bf_get_su_beam_formee((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config))) != 0 {
            sDot11fIEVHTCaps::__bf_set_muBeamformeeCap(((pDot11f) as *mut sDot11fIEVHTCaps), wlan_vht_config::__bf_get_mu_beam_formee((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config)));
            sDot11fIEVHTCaps::__bf_set_csnofBeamformerAntSup(((pDot11f) as *mut sDot11fIEVHTCaps), wlan_vht_config::__bf_get_csnof_beamformer_antSup((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config)));
        } else {
            sDot11fIEVHTCaps::__bf_set_muBeamformeeCap(((pDot11f) as *mut sDot11fIEVHTCaps), (0 as u32));
        }
        sDot11fIEVHTCaps::__bf_set_suBeamFormerCap(((pDot11f) as *mut sDot11fIEVHTCaps), wlan_vht_config::__bf_get_su_beam_former((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config)));
        sDot11fIEVHTCaps::__bf_set_vhtTXOPPS(((pDot11f) as *mut sDot11fIEVHTCaps), wlan_vht_config::__bf_get_vht_txops((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config)));
        sDot11fIEVHTCaps::__bf_set_numSoundingDim(((pDot11f) as *mut sDot11fIEVHTCaps), wlan_vht_config::__bf_get_num_soundingdim((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config)));
        sDot11fIEVHTCaps::__bf_set_htcVHTCap(((pDot11f) as *mut sDot11fIEVHTCaps), wlan_vht_config::__bf_get_htc_vhtcap((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config)));
        sDot11fIEVHTCaps::__bf_set_rxAntPattern(((pDot11f) as *mut sDot11fIEVHTCaps), wlan_vht_config::__bf_get_rx_antpattern((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config)));
        sDot11fIEVHTCaps::__bf_set_txAntPattern(((pDot11f) as *mut sDot11fIEVHTCaps), wlan_vht_config::__bf_get_tx_antpattern((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config)));
        sDot11fIEVHTCaps::__bf_set_extended_nss_bw_supp(((pDot11f) as *mut sDot11fIEVHTCaps), wlan_vht_config::__bf_get_extended_nss_bw_supp((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config)));
        sDot11fIEVHTCaps::__bf_set_maxAMPDULenExp(((pDot11f) as *mut sDot11fIEVHTCaps), wlan_vht_config::__bf_get_max_ampdu_lenexp((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config)));
        sDot11fIEVHTCaps::__bf_set_vhtLinkAdaptCap(((pDot11f) as *mut sDot11fIEVHTCaps), wlan_vht_config::__bf_get_vht_link_adapt((((&raw mut (*(pe_session)).vht_config)) as *const wlan_vht_config)));
    } else {
        nCfgValue = (((*(vht_cap_info)).ldpc_coding_cap) as u32);
        sDot11fIEVHTCaps::__bf_set_ldpcCodingCap(((pDot11f) as *mut sDot11fIEVHTCaps), ((nCfgValue) & ((((1 as i32)) as u32))));
        nCfgValue = (((*(vht_cap_info)).short_gi_80mhz) as u32);
        sDot11fIEVHTCaps::__bf_set_shortGI80MHz(((pDot11f) as *mut sDot11fIEVHTCaps), ((nCfgValue) & ((((1 as i32)) as u32))));
        if (sDot11fIEVHTCaps::__bf_get_supportedChannelWidthSet(((pDot11f) as *const sDot11fIEVHTCaps))) != 0 {
            nCfgValue = (((*(vht_cap_info)).short_gi_160mhz) as u32);
            sDot11fIEVHTCaps::__bf_set_shortGI160and80plus80MHz(((pDot11f) as *mut sDot11fIEVHTCaps), ((nCfgValue) & ((((1 as i32)) as u32))));
        }
        nCfgValue = (((*(vht_cap_info)).tx_stbc) as u32);
        sDot11fIEVHTCaps::__bf_set_txSTBC(((pDot11f) as *mut sDot11fIEVHTCaps), ((nCfgValue) & ((((1 as i32)) as u32))));
        nCfgValue = (((*(vht_cap_info)).rx_stbc) as u32);
        sDot11fIEVHTCaps::__bf_set_rxSTBC(((pDot11f) as *mut sDot11fIEVHTCaps), ((nCfgValue) & ((((7 as i32)) as u32))));
        nCfgValue = (((*(vht_cap_info)).su_bformee) as u32);
        sDot11fIEVHTCaps::__bf_set_suBeamformeeCap(((pDot11f) as *mut sDot11fIEVHTCaps), ((nCfgValue) & ((((1 as i32)) as u32))));
        nCfgValue = (((*(vht_cap_info)).enable_mu_bformee) as u32);
        sDot11fIEVHTCaps::__bf_set_muBeamformeeCap(((pDot11f) as *mut sDot11fIEVHTCaps), ((nCfgValue) & ((((1 as i32)) as u32))));
        nCfgValue = (((*(vht_cap_info)).su_bformer) as u32);
        sDot11fIEVHTCaps::__bf_set_suBeamFormerCap(((pDot11f) as *mut sDot11fIEVHTCaps), ((nCfgValue) & ((((1 as i32)) as u32))));
        nCfgValue = (((*(vht_cap_info)).tx_bfee_ant_supp) as u32);
        sDot11fIEVHTCaps::__bf_set_csnofBeamformerAntSup(((pDot11f) as *mut sDot11fIEVHTCaps), ((nCfgValue) & ((((7 as i32)) as u32))));
        nCfgValue = (((*(vht_cap_info)).txop_ps) as u32);
        sDot11fIEVHTCaps::__bf_set_vhtTXOPPS(((pDot11f) as *mut sDot11fIEVHTCaps), ((nCfgValue) & ((((1 as i32)) as u32))));
        nCfgValue = (((*(vht_cap_info)).num_soundingdim) as u32);
        sDot11fIEVHTCaps::__bf_set_numSoundingDim(((pDot11f) as *mut sDot11fIEVHTCaps), ((nCfgValue) & ((((7 as i32)) as u32))));
        nCfgValue = (((*(vht_cap_info)).htc_vhtc) as u32);
        sDot11fIEVHTCaps::__bf_set_htcVHTCap(((pDot11f) as *mut sDot11fIEVHTCaps), ((nCfgValue) & ((((1 as i32)) as u32))));
        sDot11fIEVHTCaps::__bf_set_rxAntPattern(((pDot11f) as *mut sDot11fIEVHTCaps), (((*(vht_cap_info)).rx_antpattern) as u32));
        sDot11fIEVHTCaps::__bf_set_txAntPattern(((pDot11f) as *mut sDot11fIEVHTCaps), (((*(vht_cap_info)).tx_antpattern) as u32));
        nCfgValue = (((*(vht_cap_info)).ampdu_len_exponent) as u32);
        sDot11fIEVHTCaps::__bf_set_maxAMPDULenExp(((pDot11f) as *mut sDot11fIEVHTCaps), ((nCfgValue) & ((((7 as i32)) as u32))));
        nCfgValue = (((*(vht_cap_info)).link_adap_cap) as u32);
        sDot11fIEVHTCaps::__bf_set_vhtLinkAdaptCap(((pDot11f) as *mut sDot11fIEVHTCaps), ((nCfgValue) & ((((3 as i32)) as u32))));
        sDot11fIEVHTCaps::__bf_set_extended_nss_bw_supp(((pDot11f) as *mut sDot11fIEVHTCaps), (((*(vht_cap_info)).extended_nss_bw_supp) as u32));
    }
    sDot11fIEVHTCaps::__bf_set_max_nsts_total(((pDot11f) as *mut sDot11fIEVHTCaps), (((*(vht_cap_info)).max_nsts_total) as u16));
    sDot11fIEVHTCaps::__bf_set_vht_extended_nss_bw_cap(((pDot11f) as *mut sDot11fIEVHTCaps), (((*(vht_cap_info)).vht_extended_nss_bw_cap) as u16));
    nCfgValue = (((*(vht_cap_info)).mu_bformer) as u32);
    sDot11fIEVHTCaps::__bf_set_muBeamformerCap(((pDot11f) as *mut sDot11fIEVHTCaps), ((nCfgValue) & ((((1 as i32)) as u32))));
    nCfgValue = (*(vht_cap_info)).rx_mcs_map;
    (*(pDot11f)).rxMCSMap = ((((nCfgValue) & ((((65535 as i32)) as u32)))) as u16);
    nCfgValue = (*(vht_cap_info)).rx_supp_data_rate;
    sDot11fIEVHTCaps::__bf_set_rxHighSupDataRate(((pDot11f) as *mut sDot11fIEVHTCaps), ((((nCfgValue) & ((((8191 as i32)) as u32)))) as u16));
    nCfgValue = (*(vht_cap_info)).tx_mcs_map;
    (*(pDot11f)).txMCSMap = ((((nCfgValue) & ((((65535 as i32)) as u32)))) as u16);
    nCfgValue = (*(vht_cap_info)).tx_supp_data_rate;
    sDot11fIEVHTCaps::__bf_set_txSupDataRate(((pDot11f) as *mut sDot11fIEVHTCaps), ((((nCfgValue) & ((((8191 as i32)) as u32)))) as u16));
    if !(pe_session).is_null() {
        if (((((*(pe_session)).nss) as i32)) == ((1 as i32))) {
            { let __lp = ((&raw mut (*(pDot11f)).txMCSMap)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((12 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(pDot11f)).rxMCSMap)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((12 as i32)) as u16))); *__lp = __nv; __nv };
            sDot11fIEVHTCaps::__bf_set_txSupDataRate(((pDot11f) as *mut sDot11fIEVHTCaps), (((390 as i32)) as u16));
            sDot11fIEVHTCaps::__bf_set_rxHighSupDataRate(((pDot11f) as *mut sDot11fIEVHTCaps), (((390 as i32)) as u16));
            if (((((!(((*(pe_session)).ch_width) != 0))) && ((!((*(vht_cap_info)).enable_vht20_mcs9))))) && ((((((((*(pDot11f)).txMCSMap) as i32)) & ((3 as i32)))) == ((2 as i32))))) {
                (*(pDot11f)).txMCSMap = (((65533 as i32)) as u16);
                (*(pDot11f)).rxMCSMap = (((65533 as i32)) as u16);
            }
            sDot11fIEVHTCaps::__bf_set_txSTBC(((pDot11f) as *mut sDot11fIEVHTCaps), (0 as u32));
        } else {
            if (((((!(((*(pe_session)).ch_width) != 0))) && ((!((*(vht_cap_info)).enable_vht20_mcs9))))) && ((((((((*(pDot11f)).txMCSMap) as i32)) & ((15 as i32)))) == ((10 as i32))))) {
                (*(pDot11f)).txMCSMap = (((65525 as i32)) as u16);
                (*(pDot11f)).rxMCSMap = (((65525 as i32)) as u16);
            }
        }
    }
    lim_log_vht_cap(mac, pDot11f);
    return (0 as u32);
}

// source line 1691
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_vht_operation(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut pDot11f: *mut sDot11fIEVHTOperation) -> u32 {
    let mut mcs_set: u32 = 0 as u32;
    let mut vht_cap_info: *mut mlme_vht_capabilities_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_vht_capabilities_info);
    let mut band: u32 = 0 as u32;
    let mut band_mask: u8 = 0 as u8;
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut sec_chan_freq: u32 = (0 as u32);
    if (((!(!(pe_session).is_null()))) || ((!(((*(pe_session)).vhtCapability) != 0)))) {
        return (0 as u32);
    }
    band = wlan_reg_freq_to_band((*(pe_session)).curr_op_freq);
    band_mask = (((((1 as i32)) << ((band) as u32))) as u8);
    if (((((((*(pe_session)).opmode) == ((((1 as i32)) as u32)))) && ((((lim_is_session_eht_capable(pe_session)) as i32)) != 0))) && ((((((*(pe_session)).he_punc_chan_info).present) as i32)) != 0)) {
        (ch_params).mhz_freq_seg0 = ((((*(pe_session)).he_punc_chan_info).center_freq_seg0) as u32);
        (ch_params).mhz_freq_seg1 = ((((*(pe_session)).he_punc_chan_info).center_freq_seg1) as u32);
        (ch_params).ch_width = ((((*(pe_session)).he_punc_chan_info).chan_width) as u32);
    } else {
        (ch_params).ch_width = (*(pe_session)).ch_width;
        (ch_params).mhz_freq_seg0 = wlan_reg_chan_band_to_freq((*(mac)).pdev, (*(pe_session)).ch_center_freq_seg0, band_mask);
        if ((*(pe_session)).ch_center_freq_seg1) != 0 {
            (ch_params).mhz_freq_seg1 = wlan_reg_chan_band_to_freq((*(mac)).pdev, (*(pe_session)).ch_center_freq_seg1, band_mask);
        }
    }
    (ch_params).ch_width = wlan_dnw_update_bandwidth((*(pe_session)).vdev, (ch_params).ch_width);
    if ((((band) == ((0 as u32)))) && ((((ch_params).ch_width) == ((((1 as i32)) as u32))))) {
        if (((ch_params).mhz_freq_seg0) == ((((*(pe_session)).curr_op_freq).wrapping_add((((10 as i32)) as u32))))) {
            sec_chan_freq = (((*(pe_session)).curr_op_freq).wrapping_add((((20 as i32)) as u32)));
        }
        if (((ch_params).mhz_freq_seg0) == ((((*(pe_session)).curr_op_freq).wrapping_sub((((10 as i32)) as u32))))) {
            sec_chan_freq = (((*(pe_session)).curr_op_freq).wrapping_sub((((20 as i32)) as u32)));
        }
    }
    wlan_reg_set_channel_params_for_pwrmode((*(mac)).pdev, (*(pe_session)).curr_op_freq, sec_chan_freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
    (*(pDot11f)).present = (((1 as i32)) as u8);
    if (((ch_params).ch_width) > ((((1 as i32)) as u32))) {
        (*(pDot11f)).chanWidth = (((1 as i32)) as u8);
        (*(pDot11f)).chan_center_freq_seg0 = (ch_params).center_freq_seg0;
        if (((((ch_params).ch_width) == ((((4 as i32)) as u32)))) || ((((ch_params).ch_width) == ((((3 as i32)) as u32))))) {
            (*(pDot11f)).chan_center_freq_seg1 = (ch_params).center_freq_seg1;
        } else {
            (*(pDot11f)).chan_center_freq_seg1 = (0 as u8);
        }
    } else {
        (*(pDot11f)).chanWidth = (0 as u8);
        (*(pDot11f)).chan_center_freq_seg0 = (0 as u8);
        (*(pDot11f)).chan_center_freq_seg1 = (0 as u8);
    }
    vht_cap_info = (((&raw mut ((*((*(mac)).mlme_cfg)).vht_caps).vht_cap_info)) as *mut mlme_vht_capabilities_info);
    mcs_set = (*(vht_cap_info)).basic_mcs_set;
    mcs_set = ((((mcs_set) & ((((65532 as i32)) as u32)))) | ((*(vht_cap_info)).rx_mcs));
    if (((((*(pe_session)).nss) as i32)) == ((1 as i32))) {
        { let __old = mcs_set; let __nv = (__old | ((((12 as i32)) as u32))); mcs_set = __nv; __nv };
    } else {
        mcs_set = ((((mcs_set) & ((((65523 as i32)) as u32)))) | ((((((((*(vht_cap_info)).rx_mcs2x2) as i32)) << (((2 as i32)) as u32))) as u32)));
    }
    (*(pDot11f)).basicMCSSet = ((mcs_set) as u16);
    lim_log_vht_operation(mac, pDot11f);
    return (0 as u32);
}

// source line 1779
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_ext_cap(mut mac: *mut mac_context, mut isVHTEnabled: bool, mut pDot11f: *mut sDot11fIEExtCap, mut pe_session: *mut pe_session) -> u32 {
    let mut p_ext_cap: *mut s_ext_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut s_ext_cap);
    (*(pDot11f)).present = (((1 as i32)) as u8);
    if (!(!(pe_session).is_null())) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"11MC - enabled for non-SAP cases\0".as_ptr()) as *const u8));
        (*(pDot11f)).num_bytes = (((255 as i32)) as u8);
    } else {
        if (*(pe_session)).sap_dot11mc {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"11MC support enabled\0".as_ptr()) as *const u8));
            (*(pDot11f)).num_bytes = (((255 as i32)) as u8);
        } else {
            if (((((1 as i32)) as u32)) != ((*(pe_session)).limSystemRole)) {
                (*(pDot11f)).num_bytes = (((255 as i32)) as u8);
            } else {
                (*(pDot11f)).num_bytes = (((1 as i32)) as u8);
            }
        }
    }
    p_ext_cap = (((((&raw mut (*(pDot11f)).bytes)) as *mut u8)) as *mut s_ext_cap);
    if ((((isVHTEnabled) as i32)) == ((1 as i32))) {
        s_ext_cap::__bf_set_oper_mode_notification(((p_ext_cap) as *mut s_ext_cap), (((1 as i32)) as u8));
    }
    if ((*((*(mac)).mlme_cfg)).gen).rtt3_enabled {
        let mut ftm: u32 = ucfg_wifi_pos_get_ftm_cap((*(mac)).psoc);
        if (((!(!(pe_session).is_null()))) || ((((*(pe_session)).limSystemRole) == ((((2 as i32)) as u32))))) {
            s_ext_cap::__bf_set_fine_time_meas_initiator(((p_ext_cap) as *mut s_ext_cap), (((if (((ftm) & ((1 as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u8));
            s_ext_cap::__bf_set_fine_time_meas_responder(((p_ext_cap) as *mut s_ext_cap), (((if (((ftm) & ((2 as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u8));
        } else {
            if (((*(pe_session)).limSystemRole) == ((((1 as i32)) as u32))) {
                s_ext_cap::__bf_set_fine_time_meas_initiator(((p_ext_cap) as *mut s_ext_cap), (((if (((ftm) & ((64 as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u8));
                s_ext_cap::__bf_set_fine_time_meas_responder(((p_ext_cap) as *mut s_ext_cap), (((if (((ftm) & ((128 as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u8));
            }
        }
    }
    if (((*(mac)).roam).configParam).obssEnabled {
        s_ext_cap::__bf_set_bss_coexist_mgmt_support(((p_ext_cap) as *mut s_ext_cap), (((1 as i32)) as u8));
    }
    s_ext_cap::__bf_set_ext_chan_switch(((p_ext_cap) as *mut s_ext_cap), (((1 as i32)) as u8));
    if ((!(pe_session).is_null()) && (((((*(pe_session)).enable_bcast_probe_rsp) as i32)) != 0)) {
        s_ext_cap::__bf_set_fils_capability(((p_ext_cap) as *mut s_ext_cap), (((1 as i32)) as u8));
    }
    if ((!(pe_session).is_null()) && (((((*(pe_session)).is_mbssid_enabled) as i32)) != 0)) {
        s_ext_cap::__bf_set_multi_bssid(((p_ext_cap) as *mut s_ext_cap), (((1 as i32)) as u8));
    }
    if ((!(pe_session).is_null()) && ((((((*(pe_session)).opmode) == ((((1 as i32)) as u32)))) || ((((*(pe_session)).opmode) == ((((3 as i32)) as u32))))))) {
        s_ext_cap::__bf_set_beacon_protection_enable(((p_ext_cap) as *mut s_ext_cap), (((if !(pe_session).is_null() { ((mlme_get_bigtk_support((*(pe_session)).vdev)) as i32) } else { (0 as i32) })) as u8));
    }
    if ((!(pe_session).is_null()) && ((((((*(pe_session)).opmode) == ((((3 as i32)) as u32)))) || ((((*(pe_session)).opmode) == ((((2 as i32)) as u32))))))) {
        s_ext_cap::__bf_set_chan_usage(((p_ext_cap) as *mut s_ext_cap), (((1 as i32)) as u8));
        s_ext_cap::__bf_set_cap_notif_support(((p_ext_cap) as *mut s_ext_cap), (((1 as i32)) as u8));
    }
    if !(pe_session).is_null() {
        populate_dot11f_twt_extended_caps(mac, pe_session, pDot11f);
    }
    if ((*(pDot11f)).present) != 0 {
        (*(pDot11f)).num_bytes = lim_compute_ext_cap_ie_length(pDot11f);
    }
    return (0 as u32);
}

// source line 1854
unsafe extern "C" fn populate_dot11f_qcn_ie_he_params(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut qcn_ie: *mut sDot11fIEqcn_ie, mut attr_id: u8) {
    let mut mcs_12_13_supp: u16 = (0 as u16);
    if (!(lim_is_session_he_capable(pe_session))) {
        return;
    }
    if (((*(pe_session)).encryptType) == ((((5 as i32)) as u32))) {
        return;
    }
    if wlan_reg_is_24ghz_ch_freq((*(pe_session)).curr_op_freq) {
        if (!((((((((*(pe_session)).limSystemRole) == ((((1 as i32)) as u32)))) && ((((*(pe_session)).ch_width) == ((((1 as i32)) as u32)))))) && ((((((((*((*(mac)).mlme_cfg)).he_caps).disable_sap_mcs_12_13) as u64)) & ((2 as u64)))) != 0)))) {
            mcs_12_13_supp = ((*((*(mac)).mlme_cfg)).he_caps).he_mcs_12_13_supp_2g;
        }
    } else {
        mcs_12_13_supp = ((*((*(mac)).mlme_cfg)).he_caps).he_mcs_12_13_supp_5g;
    }
    if (!((mcs_12_13_supp) != 0)) {
        return;
    }
    (*(qcn_ie)).present = (((1 as i32)) as u8);
    ((*(qcn_ie)).he_mcs13_attr).present = (((1 as i32)) as u8);
    ((*(qcn_ie)).he_mcs13_attr).he_mcs_12_13_supp_80 = ((((((mcs_12_13_supp) as i32)) & ((255 as i32)))) as u8);
    ((*(qcn_ie)).he_mcs13_attr).he_mcs_12_13_supp_160 = ((((((mcs_12_13_supp) as i32)) >> (((8 as i32)) as u32))) as u8);
}

// source line 1894
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_bss_max_idle(mut mac: *mut mac_context, mut session: *mut pe_session, mut max_idle_ie: *mut sDot11fIEbss_max_idle_period) {
    (*(max_idle_ie)).present = (0 as u8);
    if (((((lim_is_session_he_capable(session)) as i32)) != 0) && ((((*((*(mac)).mlme_cfg)).sta).bss_max_idle_period) != 0)) {
        (*(max_idle_ie)).present = (((1 as i32)) as u8);
        (*(max_idle_ie)).max_idle_period = ((((*((*(mac)).mlme_cfg)).sta).bss_max_idle_period) as u16);
        sDot11fIEbss_max_idle_period::__bf_set_prot_keep_alive_reqd(((max_idle_ie) as *mut sDot11fIEbss_max_idle_period), pe_session::__bf_get_limRmfEnabled(((session) as *const pe_session)));
    }
}

// source line 1908
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_edca_pifs_param_set(mut mac: *mut mac_context, mut qcn_ie: *mut sDot11fIEqcn_ie) {
    let mut param: wlan_edca_pifs_param_ie = { let mut __init: wlan_edca_pifs_param_ie = core::mem::zeroed();
__init.edca_param_type = (0 as u8);
__init };
    let mut eparam: *mut edca_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut edca_param);
    let mut pparam: *mut pifs_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pifs_param);
    let mut edca_param_type: u8 = 0 as u8;
    (*(qcn_ie)).present = (((1 as i32)) as u8);
    ((*(qcn_ie)).edca_pifs_param_attr).present = (((1 as i32)) as u8);
    edca_param_type = ((((*((*(mac)).mlme_cfg)).edca_params).edca_param_type) as u8);
    wlan_mlme_set_edca_pifs_param((((&raw mut (param))) as *mut wlan_edca_pifs_param_ie), ((edca_param_type) as u32));
    ((*(qcn_ie)).edca_pifs_param_attr).edca_param_type = edca_param_type;
    if ((((edca_param_type) as i32)) == ((0 as i32))) {
        ((*(qcn_ie)).edca_pifs_param_attr).num_data = (((4u64)) as u8);
        eparam = (((((&raw mut ((*(qcn_ie)).edca_pifs_param_attr).data)) as *mut u8)) as *mut edca_param);
        qdf_mem_copy(((eparam) as *mut core::ffi::c_void), ((((__anon_rec_5765c2772176::__fld_ptr_eparam((((&raw mut (param).edca_pifs_param)) as *mut __anon_rec_5765c2772176))) as *mut edca_param)) as *const core::ffi::c_void), (((4u64)) as u32));
    } else {
        if ((((edca_param_type) as i32)) == ((1 as i32))) {
            ((*(qcn_ie)).edca_pifs_param_attr).num_data = (((3u64)) as u8);
            pparam = (((((&raw mut ((*(qcn_ie)).edca_pifs_param_attr).data)) as *mut u8)) as *mut pifs_param);
            qdf_mem_copy(((pparam) as *mut core::ffi::c_void), (((((&raw mut (*(((&raw mut (param).edca_pifs_param)) as *mut __anon_rec_5765c2772176)).pparam)) as *mut pifs_param)) as *const core::ffi::c_void), (((3u64)) as u32));
        }
    }
}

// source line 1937
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_ecsa_param_set_for_ll_sap(mut vdev: *mut wlan_objmgr_vdev, mut qcn_ie: *mut sDot11fIEqcn_ie) {
    let mut target_tsf: u64 = 0 as u64;
    if (!(!(vdev).is_null())) {
        return;
    }
    (*(qcn_ie)).present = (((1 as i32)) as u8);
    ((*(qcn_ie)).ecsa_target_tsf_info_attr).present = (((1 as i32)) as u8);
    ((*(qcn_ie)).ecsa_target_tsf_info_attr).twt_ch_sw_mode = (0 as u8);
    target_tsf = wlan_ll_sap_get_target_tsf(vdev, (0 as u32));
    qdf_mem_copy((((((&raw mut ((*(qcn_ie)).ecsa_target_tsf_info_attr).target_tsf)) as *mut [u32; 2])) as *mut core::ffi::c_void), (((((&raw mut (target_tsf))) as *mut u64)) as *const core::ffi::c_void), (((8u64)) as u32));
}

// source line 1959
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_qcn_ie(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut qcn_ie: *mut sDot11fIEqcn_ie, mut attr_id: u8) {
    (*(qcn_ie)).present = (0 as u8);
    if (((((((*((*(mac)).mlme_cfg)).sta).qcn_ie_support) as i32)) != 0) && (((((((attr_id) as i32)) == ((255 as i32)))) || (((((attr_id) as i32)) == ((1 as i32))))))) {
        (*(qcn_ie)).present = (((1 as i32)) as u8);
        ((*(qcn_ie)).qcn_version).present = (((1 as i32)) as u8);
        ((*(qcn_ie)).qcn_version).version = (((1 as i32)) as u8);
        ((*(qcn_ie)).qcn_version).sub_version = (0 as u8);
    }
    if ((((((*(pe_session)).vhtCapability) as i32)) != 0) && (((((((*((*(mac)).mlme_cfg)).vht_caps).vht_cap_info).vht_mcs_10_11_supp) as i32)) != 0)) {
        (*(qcn_ie)).present = (((1 as i32)) as u8);
        ((*(qcn_ie)).vht_mcs11_attr).present = (((1 as i32)) as u8);
        ((*(qcn_ie)).vht_mcs11_attr).vht_mcs_10_11_supp = (((1 as i32)) as u8);
    }
    populate_dot11f_qcn_ie_he_params(mac, pe_session, qcn_ie, attr_id);
    if policy_mgr_is_vdev_ll_lt_sap((*(mac)).psoc, ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as u32)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Populate edca/pifs param ie for ll sap\0".as_ptr()) as *const u8));
        populate_dot11f_edca_pifs_param_set(mac, qcn_ie);
    }
}

// source line 1988
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_operating_mode(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEOperatingMode, mut pe_session: *mut pe_session) -> u32 {
    (*(pDot11f)).present = (((1 as i32)) as u8);
    sDot11fIEOperatingMode::__bf_set_chanWidth(((pDot11f) as *mut sDot11fIEOperatingMode), sLimOperatingModeInfo::__bf_get_chanWidth((((&raw mut (*(pe_session)).gLimOperatingMode)) as *const sLimOperatingModeInfo)));
    sDot11fIEOperatingMode::__bf_set_rxNSS(((pDot11f) as *mut sDot11fIEOperatingMode), sLimOperatingModeInfo::__bf_get_rxNSS((((&raw mut (*(pe_session)).gLimOperatingMode)) as *const sLimOperatingModeInfo)));
    sDot11fIEOperatingMode::__bf_set_rxNSSType(((pDot11f) as *mut sDot11fIEOperatingMode), sLimOperatingModeInfo::__bf_get_rxNSSType((((&raw mut (*(pe_session)).gLimOperatingMode)) as *const sLimOperatingModeInfo)));
    return (0 as u32);
}

// source line 2002
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_ht_info(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEHTInfo, mut pe_session: *mut pe_session) -> u32 {
    let mut ncfglen: u64 = 0 as u64;
    let mut nSirStatus: u32 = 0 as u32;
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid session entry\0".as_ptr()) as *const u8), ((b"populate_dot11f_ht_info\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(pDot11f)).primaryChannel = wlan_reg_freq_to_chan((*(mac)).pdev, (*(pe_session)).curr_op_freq);
    sDot11fIEHTInfo::__bf_set_secondaryChannelOffset(((pDot11f) as *mut sDot11fIEHTInfo), (((*(pe_session)).htSecondaryChannelOffset) as u8));
    sDot11fIEHTInfo::__bf_set_recommendedTxWidthSet(((pDot11f) as *mut sDot11fIEHTInfo), (*(pe_session)).htRecommendedTxWidthSet);
    sDot11fIEHTInfo::__bf_set_rifsMode(((pDot11f) as *mut sDot11fIEHTInfo), ((*(pe_session)).beaconParams).fRIFSMode);
    sDot11fIEHTInfo::__bf_set_controlledAccessOnly(((pDot11f) as *mut sDot11fIEHTInfo), mlme_ht_info_field_1::__bf_get_controlled_access_only((((&raw mut ((*((*(mac)).mlme_cfg)).ht_caps).info_field_1)) as *const mlme_ht_info_field_1)));
    sDot11fIEHTInfo::__bf_set_serviceIntervalGranularity(((pDot11f) as *mut sDot11fIEHTInfo), ((*(mac)).lim).gHTServiceIntervalGranularity);
    if (((*(pe_session)).limSystemRole) == ((((1 as i32)) as u32))) {
        sDot11fIEHTInfo::__bf_set_opMode(((pDot11f) as *mut sDot11fIEHTInfo), (((*(pe_session)).htOperMode) as u16));
        sDot11fIEHTInfo::__bf_set_nonGFDevicesPresent(((pDot11f) as *mut sDot11fIEHTInfo), ((((*(pe_session)).beaconParams).llnNonGFCoexist) as u16));
        sDot11fIEHTInfo::__bf_set_obssNonHTStaPresent(((pDot11f) as *mut sDot11fIEHTInfo), ((((*(pe_session)).beaconParams).gHTObssMode) as u16));
        sDot11fIEHTInfo::__bf_set_reserved(((pDot11f) as *mut sDot11fIEHTInfo), (0 as u16));
    } else {
        sDot11fIEHTInfo::__bf_set_opMode(((pDot11f) as *mut sDot11fIEHTInfo), (0 as u16));
        sDot11fIEHTInfo::__bf_set_nonGFDevicesPresent(((pDot11f) as *mut sDot11fIEHTInfo), (0 as u16));
        sDot11fIEHTInfo::__bf_set_obssNonHTStaPresent(((pDot11f) as *mut sDot11fIEHTInfo), (0 as u16));
        sDot11fIEHTInfo::__bf_set_reserved(((pDot11f) as *mut sDot11fIEHTInfo), (0 as u16));
    }
    sDot11fIEHTInfo::__bf_set_basicSTBCMCS(((pDot11f) as *mut sDot11fIEHTInfo), ((((*(mac)).lim).gHTSTBCBasicMCS) as u16));
    sDot11fIEHTInfo::__bf_set_dualCTSProtection(((pDot11f) as *mut sDot11fIEHTInfo), ((((*(mac)).lim).gHTDualCTSProtection) as u16));
    sDot11fIEHTInfo::__bf_set_secondaryBeacon(((pDot11f) as *mut sDot11fIEHTInfo), ((((*(mac)).lim).gHTSecondaryBeacon) as u16));
    sDot11fIEHTInfo::__bf_set_lsigTXOPProtectionFullSupport(((pDot11f) as *mut sDot11fIEHTInfo), ((((*(pe_session)).beaconParams).fLsigTXOPProtectionFullSupport) as u16));
    sDot11fIEHTInfo::__bf_set_pcoActive(((pDot11f) as *mut sDot11fIEHTInfo), ((((*(mac)).lim).gHTPCOActive) as u16));
    sDot11fIEHTInfo::__bf_set_pcoPhase(((pDot11f) as *mut sDot11fIEHTInfo), ((((*(mac)).lim).gHTPCOPhase) as u16));
    sDot11fIEHTInfo::__bf_set_reserved2(((pDot11f) as *mut sDot11fIEHTInfo), (0 as u16));
    ncfglen = (((16 as i32)) as u64);
    nSirStatus = wlan_mlme_get_cfg_str((((&raw mut (*(pDot11f)).basicMCSSet)) as *mut u8), (((&raw mut ((*((*(mac)).mlme_cfg)).rates).basic_mcs_set)) as *mut mlme_cfg_str), (((&raw mut (ncfglen))) as *mut u64));
    if (((0 as u32)) != (nSirStatus)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to retrieve nItem from CFG status: %d\0".as_ptr()) as *const u8), ((b"populate_dot11f_ht_info\0".as_ptr()) as *const u8), nSirStatus);
        return nSirStatus;
    }
    (*(pDot11f)).present = (((1 as i32)) as u8);
    return (0 as u32);
}

// source line 2111
unsafe extern "C" fn populate_decimal_min_power(mut power: u8) -> i8 {
    let mut is_power_negative: i32 = ((((((((power) as i32)) & ((128 as i32)))) != ((0 as i32)))) as i32);
    if (is_power_negative) != 0 {
        return ((((((power) as i32)) | ((!((127 as i32)))))) as i8);
    } else {
        return ((power) as i8);
    }
    0 as i8
}

// source line 2124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_power_caps(mut mac: *mut mac_context, mut pCaps: *mut sDot11fIEPowerCaps, mut nAssocType: u8, mut pe_session: *mut pe_session) {
    let mut mlme_obj: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut min_power: i8 = 0 as i8;
    (*(pCaps)).minTxPower = (((*(pe_session)).min_11h_pwr) as u8);
    (*(pCaps)).maxTxPower = (((*(pe_session)).maxTxPower) as u8);
    (*(pCaps)).present = (((1 as i32)) as u8);
    mlme_obj = wlan_vdev_mlme_get_cmpt_obj((*(pe_session)).vdev);
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlme_obj invalid\0".as_ptr()) as *const u8), ((b"populate_dot11f_power_caps\0".as_ptr()) as *const u8));
        return;
    }
    if ((((*(mlme_obj)).mgmt).generic).tx_pwrlimit) != 0 {
        (*(pCaps)).maxTxPower = (((((*(mlme_obj)).mgmt).generic).tx_pwrlimit) as u8);
    }
    min_power = populate_decimal_min_power((((*(mlme_obj)).mgmt).generic).minpower);
    if ((((*(mlme_obj)).mgmt).generic).minpower) != 0 {
        (*(pCaps)).minTxPower = (((if (((((*(pCaps)).minTxPower) as i32)) < (((min_power) as i32))) { (((*(pCaps)).minTxPower) as i32) } else { ((min_power) as i32) })) as u8);
    }
}

// source line 2153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_power_constraints(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEPowerConstraints) -> u32 {
    (*(pDot11f)).localPowerConstraints = ((*((*(mac)).mlme_cfg)).power).local_power_constraint;
    (*(pDot11f)).present = (((1 as i32)) as u8);
    return (0 as u32);
}

// source line 2165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_qos_caps_station(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut pDot11f: *mut sDot11fIEQOSCapsStation) {
    let mut max_sp_length: u8 = (0 as u8);
    max_sp_length = ((*((*(mac)).mlme_cfg)).wmm_params).max_sp_length;
    sDot11fIEQOSCapsStation::__bf_set_more_data_ack(((pDot11f) as *mut sDot11fIEQOSCapsStation), (0 as u8));
    sDot11fIEQOSCapsStation::__bf_set_max_sp_length(((pDot11f) as *mut sDot11fIEQOSCapsStation), max_sp_length);
    sDot11fIEQOSCapsStation::__bf_set_qack(((pDot11f) as *mut sDot11fIEQOSCapsStation), (0 as u8));
    if (((*(mac)).lim).gUapsdEnable) != 0 {
        sDot11fIEQOSCapsStation::__bf_set_acbe_uapsd(((pDot11f) as *mut sDot11fIEQOSCapsStation), (((((((((*(pe_session)).gUapsdPerAcBitmask) as i32)) & ((8 as i32)))) >> (((3 as i32)) as u32))) as u8));
        sDot11fIEQOSCapsStation::__bf_set_acbk_uapsd(((pDot11f) as *mut sDot11fIEQOSCapsStation), (((((((((*(pe_session)).gUapsdPerAcBitmask) as i32)) & ((4 as i32)))) >> (((2 as i32)) as u32))) as u8));
        sDot11fIEQOSCapsStation::__bf_set_acvi_uapsd(((pDot11f) as *mut sDot11fIEQOSCapsStation), (((((((((*(pe_session)).gUapsdPerAcBitmask) as i32)) & ((2 as i32)))) >> (((1 as i32)) as u32))) as u8));
        sDot11fIEQOSCapsStation::__bf_set_acvo_uapsd(((pDot11f) as *mut sDot11fIEQOSCapsStation), (((((((*(pe_session)).gUapsdPerAcBitmask) as i32)) & ((1 as i32)))) as u8));
    }
    (*(pDot11f)).present = (((1 as i32)) as u8);
}

// source line 2190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_rsn(mut mac: *mut mac_context, mut pRsnIe: *mut sSirRSNie, mut pDot11f: *mut sDot11fIERSN) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut idx: i32 = 0 as i32;
    if ((*(pRsnIe)).length) != 0 {
        idx = find_ie_location(mac, pRsnIe, (((48 as i32)) as u8));
        if (((0 as i32)) <= (idx)) {
            status = dot11f_unpack_ie_rsn(((mac) as *mut core::ffi::c_void), (((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((idx) as isize)).wrapping_offset(((2 as i32)) as isize), (*((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((((idx).wrapping_add((1 as i32)))) as isize)), pDot11f, ((0 as i32)) != 0);
            if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Parse failure in Populate Dot11fRSN (0x%08x)\0".as_ptr()) as *const u8), ((b"populate_dot11f_rsn\0".as_ptr()) as *const u8), status);
                return (((16 as i32)) as u32);
            }
            __qdf_trace_noop((((53 as i32)) as u32), ((b"status 0x%08x\0".as_ptr()) as *const u8), status);
        }
    }
    return (0 as u32);
}

// source line 2215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_rsn_opaque(mut mac: *mut mac_context, mut pRsnIe: *mut sSirRSNie, mut pDot11f: *mut sDot11fIERSNOpaque) -> u32 {
    let mut idx: i32 = 0 as i32;
    if ((*(pRsnIe)).length) != 0 {
        idx = find_ie_location(mac, pRsnIe, (((48 as i32)) as u8));
        if (((0 as i32)) <= (idx)) {
            (*(pDot11f)).present = (((1 as i32)) as u8);
            (*(pDot11f)).num_data = (*((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((((idx).wrapping_add((1 as i32)))) as isize));
            qdf_mem_copy((((((&raw mut (*(pDot11f)).data)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((idx) as isize)).wrapping_offset(((2 as i32)) as isize)) as *const core::ffi::c_void), (((*((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((((idx).wrapping_add((1 as i32)))) as isize))) as u32));
        }
    }
    return (0 as u32);
}

// source line 2238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_wapi(mut mac: *mut mac_context, mut pRsnIe: *mut sSirRSNie, mut pDot11f: *mut sDot11fIEWAPI) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut idx: i32 = 0 as i32;
    if ((*(pRsnIe)).length) != 0 {
        idx = find_ie_location(mac, pRsnIe, (((68 as i32)) as u8));
        if (((0 as i32)) <= (idx)) {
            status = dot11f_unpack_ie_wapi(((mac) as *mut core::ffi::c_void), (((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((idx) as isize)).wrapping_offset(((2 as i32)) as isize), (*((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((((idx).wrapping_add((1 as i32)))) as isize)), pDot11f, ((0 as i32)) != 0);
            if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Parse failure (0x%08x)\0".as_ptr()) as *const u8), ((b"populate_dot11f_wapi\0".as_ptr()) as *const u8), status);
                return (((16 as i32)) as u32);
            }
            __qdf_trace_noop((((53 as i32)) as u32), ((b"status 0x%08x\0".as_ptr()) as *const u8), status);
        }
    }
    return (0 as u32);
}

// source line 2261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_wapi_opaque(mut mac: *mut mac_context, mut pRsnIe: *mut sSirRSNie, mut pDot11f: *mut sDot11fIEWAPIOpaque) -> u32 {
    let mut idx: i32 = 0 as i32;
    if ((*(pRsnIe)).length) != 0 {
        idx = find_ie_location(mac, pRsnIe, (((68 as i32)) as u8));
        if (((0 as i32)) <= (idx)) {
            (*(pDot11f)).present = (((1 as i32)) as u8);
            (*(pDot11f)).num_data = (*((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((((idx).wrapping_add((1 as i32)))) as isize));
            qdf_mem_copy((((((&raw mut (*(pDot11f)).data)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((idx) as isize)).wrapping_offset(((2 as i32)) as isize)) as *const core::ffi::c_void), (((*((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((((idx).wrapping_add((1 as i32)))) as isize))) as u32));
        }
    }
    return (0 as u32);
}

// source line 2284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_ssid(mut mac: *mut mac_context, mut pInternal: *mut sSirMacSSid, mut pDot11f: *mut sDot11fIESSID) {
    (*(pDot11f)).present = (((1 as i32)) as u8);
    (*(pDot11f)).num_ssid = core::ptr::read_unaligned(((&raw mut (*(pInternal)).length)) as *const u8);
    if (core::ptr::read_unaligned(((&raw mut (*(pInternal)).length)) as *const u8)) != 0 {
        qdf_mem_copy((((((&raw mut (*(pDot11f)).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(pInternal)).ssId)) as *mut [u8; 33])) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(pInternal)).length)) as *const u8)) as u32));
    }
}

// source line 2295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_ssid2(mut pe_session: *mut pe_session, mut pDot11f: *mut sDot11fIESSID) -> u32 {
    qdf_mem_copy((((((&raw mut (*(pDot11f)).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(pe_session)).ssId).ssId)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((*(pe_session)).ssId).length)) as *const u8)) as u32));
    (*(pDot11f)).num_ssid = core::ptr::read_unaligned(((&raw mut ((*(pe_session)).ssId).length)) as *const u8);
    (*(pDot11f)).present = (((1 as i32)) as u8);
    return (0 as u32);
}

// source line 2307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_schedule(mut pSchedule: *mut sSirMacScheduleIE, mut pDot11f: *mut sDot11fIESchedule) {
    sDot11fIESchedule::__bf_set_aggregation(((pDot11f) as *mut sDot11fIESchedule), sSirMacScheduleInfo::__bf_get_aggregation((((&raw mut (*(pSchedule)).info)) as *const sSirMacScheduleInfo)));
    sDot11fIESchedule::__bf_set_tsid(((pDot11f) as *mut sDot11fIESchedule), sSirMacScheduleInfo::__bf_get_tsid((((&raw mut (*(pSchedule)).info)) as *const sSirMacScheduleInfo)));
    sDot11fIESchedule::__bf_set_direction(((pDot11f) as *mut sDot11fIESchedule), sSirMacScheduleInfo::__bf_get_direction((((&raw mut (*(pSchedule)).info)) as *const sSirMacScheduleInfo)));
    sDot11fIESchedule::__bf_set_reserved(((pDot11f) as *mut sDot11fIESchedule), sSirMacScheduleInfo::__bf_get_rsvd((((&raw mut (*(pSchedule)).info)) as *const sSirMacScheduleInfo)));
    (*(pDot11f)).service_start_time = core::ptr::read_unaligned(((&raw mut (*(pSchedule)).svcStartTime)) as *const u32);
    (*(pDot11f)).service_interval = core::ptr::read_unaligned(((&raw mut (*(pSchedule)).svcInterval)) as *const u32);
    (*(pDot11f)).max_service_dur = core::ptr::read_unaligned(((&raw mut (*(pSchedule)).maxSvcDuration)) as *const u16);
    (*(pDot11f)).spec_interval = core::ptr::read_unaligned(((&raw mut (*(pSchedule)).specInterval)) as *const u16);
    (*(pDot11f)).present = (((1 as i32)) as u8);
}

// source line 2323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_supp_channels(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIESuppChannels, mut nAssocType: u8, mut pe_session: *mut pe_session) {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut p: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut supportedChannels: supported_channels = core::mem::zeroed::<supported_channels>();
    let mut channel: u8 = 0 as u8;
    let mut opclass: u8 = 0 as u8;
    let mut base_opclass: u8 = 0 as u8;
    let mut reg_cc: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                j = (0 as u8);
                supportedChannels = { let mut __init: supported_channels = core::mem::zeroed();
__init.numChnl = (0 as u8);
__init };
                if wlan_reg_is_5ghz_ch_freq((*(pe_session)).curr_op_freq) {
                    wlan_add_supported_5ghz_channels((*(mac)).psoc, (*(mac)).pdev, (((&raw mut (supportedChannels).channelList)) as *mut u8), (((&raw mut (supportedChannels).numChnl)) as *mut u8), ((0 as i32)) != 0);
                } else {
                    if wlan_reg_is_6ghz_chan_freq((((*(pe_session)).curr_op_freq) as u16)) {
                        wlan_add_supported_6ghz_channels((*(mac)).psoc, (*(mac)).pdev, (((&raw mut (supportedChannels).channelList)) as *mut u8), (((&raw mut (supportedChannels).numChnl)) as *mut u8), ((0 as i32)) != 0);
                    }
                }
                p = (((&raw mut (supportedChannels).channelList)) as *mut u8);
                (*(pDot11f)).num_bands = (supportedChannels).numChnl;
                wlan_reg_read_current_country((*(mac)).psoc, (((&raw mut (reg_cc))) as *mut u8));
                i = (0 as u8);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((((i) as i32)) < ((((*(pDot11f)).num_bands) as i32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                base_opclass = ((wlan_reg_dmn_get_opclass_from_channel((((&raw mut (reg_cc))) as *mut u8), (*(p).wrapping_offset((i) as isize)), (0 as u8))) as u8);
                (*((((((((&raw mut (*(pDot11f)).bands)) as *mut [u8; 2])).wrapping_offset((j) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*(p).wrapping_offset((i) as isize));
                (*((((((((&raw mut (*(pDot11f)).bands)) as *mut [u8; 2])).wrapping_offset((j) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u8);
                channel = (*(p).wrapping_offset((i) as isize));
                '__kf_loop_1: while ((((((((i) as i32)).wrapping_add((1 as i32)))) < ((((*(pDot11f)).num_bands) as i32)))) && ((((((*(p).wrapping_offset((((((i) as i32)).wrapping_add((1 as i32)))) as isize))) as i32)) == (((((channel) as i32)).wrapping_add((4 as i32))))))) {
                    opclass = ((wlan_reg_dmn_get_opclass_from_channel((((&raw mut (reg_cc))) as *mut u8), (*(p).wrapping_offset((((((i) as i32)).wrapping_add((1 as i32)))) as isize)), (0 as u8))) as u8);
                    if ((((base_opclass) as i32)) != (((opclass) as i32))) {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    { let __lp = ((((((((((&raw mut (*(pDot11f)).bands)) as *mut [u8; 2])).wrapping_offset((j) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    channel = (*(p).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }) as isize));
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: skip
            2 => {
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                (*(pDot11f)).num_bands = j;
                (*(pDot11f)).present = (((1 as i32)) as u8);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 2374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_supp_rates(mut mac: *mut mac_context, mut nChannelNum: u8, mut pDot11f: *mut sDot11fIESuppRates, mut pe_session: *mut pe_session) -> u32 {
    let mut nsir_status: u32 = 0 as u32;
    let mut nRates: u64 = 0 as u64;
    let mut rates: [u8; 12] = core::mem::zeroed::<[u8; 12]>();
    if (((255 as i32)) == (((nChannelNum) as i32))) {
        if !(pe_session).is_null() {
            nRates = ((core::ptr::read_unaligned(((&raw mut ((*(pe_session)).rateSet).numRates)) as *const u8)) as u64);
            qdf_mem_copy((((((&raw mut (rates))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(pe_session)).rateSet).rate)) as *mut u8)) as *const core::ffi::c_void), ((nRates) as u32));
        } else {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no session context exists while populating Operational Rate Set\0".as_ptr()) as *const u8), ((b"populate_dot11f_supp_rates\0".as_ptr()) as *const u8));
            nRates = (0 as u64);
        }
    } else {
        if (((14 as i32)) >= (((nChannelNum) as i32))) {
            nRates = (((12 as i32)) as u64);
            nsir_status = wlan_mlme_get_cfg_str((((&raw mut (rates))) as *mut u8), (((&raw mut ((*((*(mac)).mlme_cfg)).rates).supported_11b)) as *mut mlme_cfg_str), (((&raw mut (nRates))) as *mut u64));
            if (((0 as u32)) != (nsir_status)) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to retrieve nItem from CFG status: %d\0".as_ptr()) as *const u8), ((b"populate_dot11f_supp_rates\0".as_ptr()) as *const u8), nsir_status);
                return nsir_status;
            }
        } else {
            nRates = (((12 as i32)) as u64);
            nsir_status = wlan_mlme_get_cfg_str((((&raw mut (rates))) as *mut u8), (((&raw mut ((*((*(mac)).mlme_cfg)).rates).supported_11a)) as *mut mlme_cfg_str), (((&raw mut (nRates))) as *mut u64));
            if (((0 as u32)) != (nsir_status)) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to retrieve nItem from CFG status: %d\0".as_ptr()) as *const u8), ((b"populate_dot11f_supp_rates\0".as_ptr()) as *const u8), nsir_status);
                return nsir_status;
            }
        }
    }
    if (((0 as u64)) != (nRates)) {
        (*(pDot11f)).num_rates = ((nRates) as u8);
        qdf_mem_copy((((((&raw mut (*(pDot11f)).rates)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (rates))) as *mut u8)) as *const core::ffi::c_void), ((nRates) as u32));
        (*(pDot11f)).present = (((1 as i32)) as u8);
    }
    return (0 as u32);
}

// source line 2450
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_rates_tdls(mut p_mac: *mut mac_context, mut p_supp_rates: *mut sDot11fIESuppRates, mut p_ext_supp_rates: *mut sDot11fIEExtSuppRates, mut curr_oper_channel: u8) -> u32 {
    let mut temp_rateset: sSirMacRateSet = core::mem::zeroed::<sSirMacRateSet>();
    let mut temp_rateset2: sSirMacRateSet = core::mem::zeroed::<sSirMacRateSet>();
    let mut i: u32 = 0 as u32;
    let mut self_dot11mode: u32 = (0 as u32);
    let mut num_rates: u64 = 0 as u64;
    self_dot11mode = ((*((*(p_mac)).mlme_cfg)).dot11_mode).dot11_mode;
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Current operating channel %d self_dot11mode = %d\0".as_ptr()) as *const u8), ((curr_oper_channel) as i32), self_dot11mode);
    if ((((((curr_oper_channel) as i32)) <= ((14 as i32)))) && (((((((((((((self_dot11mode) == ((0 as u32)))) || (((self_dot11mode) == ((((2 as i32)) as u32)))))) || (((self_dot11mode) == ((((8 as i32)) as u32)))))) || (((self_dot11mode) == ((((5 as i32)) as u32)))))) || (((self_dot11mode) == ((((4 as i32)) as u32)))))) || (((self_dot11mode) == ((((3 as i32)) as u32))))))) {
        num_rates = (((*((*(p_mac)).mlme_cfg)).rates).supported_11b).len;
        wlan_mlme_get_cfg_str((((((&raw mut (temp_rateset).rate)) as *mut [u8; 12])) as *mut u8), (((&raw mut ((*((*(p_mac)).mlme_cfg)).rates).supported_11b)) as *mut mlme_cfg_str), (((&raw mut (num_rates))) as *mut u64));
        core::ptr::write_unaligned(((&raw mut (temp_rateset).numRates)) as *mut u8, ((num_rates) as u8));
    } else {
        core::ptr::write_unaligned(((&raw mut (temp_rateset).numRates)) as *mut u8, (0 as u8));
    }
    if (!(((if ((self_dot11mode) == ((((3 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0)) {
        num_rates = (((*((*(p_mac)).mlme_cfg)).rates).supported_11a).len;
        wlan_mlme_get_cfg_str((((((&raw mut (temp_rateset2).rate)) as *mut [u8; 12])) as *mut u8), (((&raw mut ((*((*(p_mac)).mlme_cfg)).rates).supported_11a)) as *mut mlme_cfg_str), (((&raw mut (num_rates))) as *mut u64));
        core::ptr::write_unaligned(((&raw mut (temp_rateset2).numRates)) as *mut u8, ((num_rates) as u8));
    } else {
        core::ptr::write_unaligned(((&raw mut (temp_rateset2).numRates)) as *mut u8, (0 as u8));
    }
    if ((((((core::ptr::read_unaligned(((&raw mut (temp_rateset).numRates)) as *const u8)) as i32)).wrapping_add(((core::ptr::read_unaligned(((&raw mut (temp_rateset2).numRates)) as *const u8)) as i32)))) > ((12 as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: more than %d rates in CFG\0".as_ptr()) as *const u8), ((b"populate_dot11f_rates_tdls\0".as_ptr()) as *const u8), (12 as i32));
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((core::ptr::read_unaligned(((&raw mut (temp_rateset2).numRates)) as *const u8)) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (temp_rateset).rate)) as *mut u8)).wrapping_offset((((i).wrapping_add(((core::ptr::read_unaligned(((&raw mut (temp_rateset).numRates)) as *const u8)) as u32)))) as isize)) = (*((((&raw mut (temp_rateset2).rate)) as *mut u8)).wrapping_offset((i) as isize));
        }
    }
    { let __up = ((&raw mut (temp_rateset).numRates)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_add(((((core::ptr::read_unaligned(((&raw mut (temp_rateset2).numRates)) as *const u8)) as i32)) as u8)); core::ptr::write_unaligned(__up, __nv); __nv };
    if ((((core::ptr::read_unaligned(((&raw mut (temp_rateset).numRates)) as *const u8)) as i32)) <= ((8 as i32))) {
        (*(p_supp_rates)).num_rates = core::ptr::read_unaligned(((&raw mut (temp_rateset).numRates)) as *const u8);
        qdf_mem_copy((((((&raw mut (*(p_supp_rates)).rates)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (temp_rateset).rate)) as *mut u8)) as *const core::ffi::c_void), (((*(p_supp_rates)).num_rates) as u32));
        (*(p_supp_rates)).present = (((1 as i32)) as u8);
    } else {
        (*(p_supp_rates)).num_rates = (((8 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(p_supp_rates)).rates)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (temp_rateset).rate)) as *mut u8)) as *const core::ffi::c_void), (((*(p_supp_rates)).num_rates) as u32));
        (*(p_supp_rates)).present = (((1 as i32)) as u8);
        (*(p_ext_supp_rates)).num_rates = ((((((core::ptr::read_unaligned(((&raw mut (temp_rateset).numRates)) as *const u8)) as i32)).wrapping_sub((8 as i32)))) as u8);
        qdf_mem_copy((((((&raw mut (*(p_ext_supp_rates)).rates)) as *mut u8)) as *mut core::ffi::c_void), ((((((&raw mut (temp_rateset).rate)) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) as *const core::ffi::c_void), (((*(p_ext_supp_rates)).num_rates) as u32));
        (*(p_ext_supp_rates)).present = (((1 as i32)) as u8);
    }
    return (0 as u32);
}

// source line 2543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_tpc_report(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIETPCReport, mut pe_session: *mut pe_session) -> u32 {
    let mut staid: u16 = 0 as u16;
    let mut tx_power: u8 = 0 as u8;
    let mut nSirStatus: u32 = lim_get_mgmt_staid(mac, (((&raw mut (staid))) as *mut u16), pe_session);
    if (((0 as u32)) != (nSirStatus)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get the STAID in Populate Dot11fTPCReport; lim_get_mgmt_staid returned status %d\0".as_ptr()) as *const u8), ((b"populate_dot11f_tpc_report\0".as_ptr()) as *const u8), nSirStatus);
        return (((16 as i32)) as u32);
    }
    tx_power = wlan_reg_get_channel_reg_power_for_freq((*(mac)).pdev, (*(pe_session)).curr_op_freq);
    (*(pDot11f)).tx_power = tx_power;
    (*(pDot11f)).link_margin = (0 as u8);
    (*(pDot11f)).present = (((1 as i32)) as u8);
    return (0 as u32);
}

// source line 2565
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_ts_info(mut pInfo: *mut mac_ts_info, mut pDot11f: *mut sDot11fFfTSInfo) {
    sDot11fFfTSInfo::__bf_set_traffic_type(((pDot11f) as *mut sDot11fFfTSInfo), ((mac_ts_info_tfc::__bf_get_trafficType((((&raw mut (*(pInfo)).traffic)) as *const mac_ts_info_tfc))) as u32));
    sDot11fFfTSInfo::__bf_set_tsid(((pDot11f) as *mut sDot11fFfTSInfo), ((mac_ts_info_tfc::__bf_get_tsid((((&raw mut (*(pInfo)).traffic)) as *const mac_ts_info_tfc))) as u32));
    sDot11fFfTSInfo::__bf_set_direction(((pDot11f) as *mut sDot11fFfTSInfo), ((mac_ts_info_tfc::__bf_get_direction((((&raw mut (*(pInfo)).traffic)) as *const mac_ts_info_tfc))) as u32));
    sDot11fFfTSInfo::__bf_set_access_policy(((pDot11f) as *mut sDot11fFfTSInfo), ((mac_ts_info_tfc::__bf_get_accessPolicy((((&raw mut (*(pInfo)).traffic)) as *const mac_ts_info_tfc))) as u32));
    sDot11fFfTSInfo::__bf_set_aggregation(((pDot11f) as *mut sDot11fFfTSInfo), ((mac_ts_info_tfc::__bf_get_aggregation((((&raw mut (*(pInfo)).traffic)) as *const mac_ts_info_tfc))) as u32));
    sDot11fFfTSInfo::__bf_set_psb(((pDot11f) as *mut sDot11fFfTSInfo), ((mac_ts_info_tfc::__bf_get_psb((((&raw mut (*(pInfo)).traffic)) as *const mac_ts_info_tfc))) as u32));
    sDot11fFfTSInfo::__bf_set_user_priority(((pDot11f) as *mut sDot11fFfTSInfo), ((mac_ts_info_tfc::__bf_get_userPrio((((&raw mut (*(pInfo)).traffic)) as *const mac_ts_info_tfc))) as u32));
    sDot11fFfTSInfo::__bf_set_tsinfo_ack_pol(((pDot11f) as *mut sDot11fFfTSInfo), ((mac_ts_info_tfc::__bf_get_ackPolicy((((&raw mut (*(pInfo)).traffic)) as *const mac_ts_info_tfc))) as u32));
    sDot11fFfTSInfo::__bf_set_schedule(((pDot11f) as *mut sDot11fFfTSInfo), ((mac_ts_info_sch::__bf_get_schedule((((&raw mut (*(pInfo)).schedule)) as *const mac_ts_info_sch))) as u32));
}

// source line 2579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_wmm(mut mac: *mut mac_context, mut pInfo: *mut sDot11fIEWMMInfoAp, mut pParams: *mut sDot11fIEWMMParams, mut pCaps: *mut sDot11fIEWMMCaps, mut pe_session: *mut pe_session) {
    if (pe_session::__bf_get_limWmeEnabled(((pe_session) as *const pe_session))) != 0 {
        populate_dot11f_wmm_params(mac, pParams, pe_session);
        if (pe_session::__bf_get_limWsmEnabled(((pe_session) as *const pe_session))) != 0 {
            populate_dot11f_wmm_caps(pCaps);
        }
    }
}

// source line 2592
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_wmm_caps(mut pCaps: *mut sDot11fIEWMMCaps) {
    (*(pCaps)).version = (((1 as i32)) as u8);
    sDot11fIEWMMCaps::__bf_set_qack(((pCaps) as *mut sDot11fIEWMMCaps), (0 as u8));
    sDot11fIEWMMCaps::__bf_set_queue_request(((pCaps) as *mut sDot11fIEWMMCaps), (((1 as i32)) as u8));
    sDot11fIEWMMCaps::__bf_set_txop_request(((pCaps) as *mut sDot11fIEWMMCaps), (0 as u8));
    sDot11fIEWMMCaps::__bf_set_more_ack(((pCaps) as *mut sDot11fIEWMMCaps), (0 as u8));
    (*(pCaps)).present = (((1 as i32)) as u8);
}

// source line 2629
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ese_populate_wmm_tspec(mut source: *mut mac_tspec_ie, mut dest: *mut ese_wmm_tspec_ie) {
    ese_wmm_tspec_ie::__bf_set_traffic_type(((dest) as *mut ese_wmm_tspec_ie), mac_ts_info_tfc::__bf_get_trafficType((((&raw mut (*(((&raw mut (*(source)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    ese_wmm_tspec_ie::__bf_set_tsid(((dest) as *mut ese_wmm_tspec_ie), mac_ts_info_tfc::__bf_get_tsid((((&raw mut (*(((&raw mut (*(source)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    ese_wmm_tspec_ie::__bf_set_direction(((dest) as *mut ese_wmm_tspec_ie), mac_ts_info_tfc::__bf_get_direction((((&raw mut (*(((&raw mut (*(source)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    ese_wmm_tspec_ie::__bf_set_access_policy(((dest) as *mut ese_wmm_tspec_ie), mac_ts_info_tfc::__bf_get_accessPolicy((((&raw mut (*(((&raw mut (*(source)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    ese_wmm_tspec_ie::__bf_set_aggregation(((dest) as *mut ese_wmm_tspec_ie), mac_ts_info_tfc::__bf_get_aggregation((((&raw mut (*(((&raw mut (*(source)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    ese_wmm_tspec_ie::__bf_set_psb(((dest) as *mut ese_wmm_tspec_ie), mac_ts_info_tfc::__bf_get_psb((((&raw mut (*(((&raw mut (*(source)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    ese_wmm_tspec_ie::__bf_set_user_priority(((dest) as *mut ese_wmm_tspec_ie), mac_ts_info_tfc::__bf_get_userPrio((((&raw mut (*(((&raw mut (*(source)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    ese_wmm_tspec_ie::__bf_set_tsinfo_ack_pol(((dest) as *mut ese_wmm_tspec_ie), mac_ts_info_tfc::__bf_get_ackPolicy((((&raw mut (*(((&raw mut (*(source)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    ese_wmm_tspec_ie::__bf_set_burst_size_defn(((dest) as *mut ese_wmm_tspec_ie), mac_ts_info_tfc::__bf_get_burstSizeDefn((((&raw mut (*(((&raw mut (*(source)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    ese_wmm_tspec_ie::__bf_set_size(((dest) as *mut ese_wmm_tspec_ie), ((((((core::ptr::read_unaligned(((&raw mut (*(source)).nomMsduSz)) as *const u16)) as i32)) & ((32767 as i32)))) as u16));
    ese_wmm_tspec_ie::__bf_set_fixed(((dest) as *mut ese_wmm_tspec_ie), (((if (((((core::ptr::read_unaligned(((&raw mut (*(source)).nomMsduSz)) as *const u16)) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u16));
    core::ptr::write_unaligned(((&raw mut (*(dest)).max_msdu_size)) as *mut u16, core::ptr::read_unaligned(((&raw mut (*(source)).maxMsduSz)) as *const u16));
    core::ptr::write_unaligned(((&raw mut (*(dest)).min_service_int)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(source)).minSvcInterval)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(dest)).max_service_int)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(source)).maxSvcInterval)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(dest)).inactivity_int)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(source)).inactInterval)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(dest)).suspension_int)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(source)).suspendInterval)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(dest)).service_start_time)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(source)).svcStartTime)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(dest)).min_data_rate)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(source)).minDataRate)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(dest)).mean_data_rate)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(source)).meanDataRate)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(dest)).peak_data_rate)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(source)).peakDataRate)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(dest)).burst_size)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(source)).maxBurstSz)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(dest)).delay_bound)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(source)).delayBound)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(dest)).min_phy_rate)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(source)).minPhyRate)) as *const u32));
    core::ptr::write_unaligned(((&raw mut (*(dest)).surplus_bw_allowance)) as *mut u16, core::ptr::read_unaligned(((&raw mut (*(source)).surplusBw)) as *const u16));
    core::ptr::write_unaligned(((&raw mut (*(dest)).medium_time)) as *mut u16, core::ptr::read_unaligned(((&raw mut (*(source)).mediumTime)) as *const u16));
}

// source line 2664
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_wmm_info_ap(mut mac: *mut mac_context, mut pInfo: *mut sDot11fIEWMMInfoAp, mut pe_session: *mut pe_session) {
    (*(pInfo)).version = (((1 as i32)) as u8);
    sDot11fIEWMMInfoAp::__bf_set_param_set_count(((pInfo) as *mut sDot11fIEWMMInfoAp), (((((15 as i32)) & ((((*(pe_session)).gLimEdcaParamSetCount) as i32)))) as u8));
    if (((*(pe_session)).limSystemRole) == ((((1 as i32)) as u32))) {
        sDot11fIEWMMInfoAp::__bf_set_uapsd(((pInfo) as *mut sDot11fIEWMMInfoAp), (((((1 as i32)) & ((((*(pe_session)).apUapsdEnable) as i32)))) as u8));
    } else {
        sDot11fIEWMMInfoAp::__bf_set_uapsd(((pInfo) as *mut sDot11fIEWMMInfoAp), (((((1 as i32)) & (((((*(mac)).lim).gUapsdEnable) as i32)))) as u8));
    }
    (*(pInfo)).present = (((1 as i32)) as u8);
}

// source line 2679
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_wmm_info_station_per_session(mut mac: *mut mac_context, mut pe_session: *mut pe_session, mut pInfo: *mut sDot11fIEWMMInfoStation) {
    let mut max_sp_length: u8 = (0 as u8);
    max_sp_length = ((*((*(mac)).mlme_cfg)).wmm_params).max_sp_length;
    (*(pInfo)).version = (((1 as i32)) as u8);
    sDot11fIEWMMInfoStation::__bf_set_acvo_uapsd(((pInfo) as *mut sDot11fIEWMMInfoStation), (((((((*(pe_session)).gUapsdPerAcBitmask) as i32)) & ((1 as i32)))) as u8));
    sDot11fIEWMMInfoStation::__bf_set_acvi_uapsd(((pInfo) as *mut sDot11fIEWMMInfoStation), (((((((((*(pe_session)).gUapsdPerAcBitmask) as i32)) & ((2 as i32)))) >> (((1 as i32)) as u32))) as u8));
    sDot11fIEWMMInfoStation::__bf_set_acbk_uapsd(((pInfo) as *mut sDot11fIEWMMInfoStation), (((((((((*(pe_session)).gUapsdPerAcBitmask) as i32)) & ((4 as i32)))) >> (((2 as i32)) as u32))) as u8));
    sDot11fIEWMMInfoStation::__bf_set_acbe_uapsd(((pInfo) as *mut sDot11fIEWMMInfoStation), (((((((((*(pe_session)).gUapsdPerAcBitmask) as i32)) & ((8 as i32)))) >> (((3 as i32)) as u32))) as u8));
    sDot11fIEWMMInfoStation::__bf_set_max_sp_length(((pInfo) as *mut sDot11fIEWMMInfoStation), max_sp_length);
    (*(pInfo)).present = (((1 as i32)) as u8);
}

// source line 2700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_wmm_params(mut mac: *mut mac_context, mut pParams: *mut sDot11fIEWMMParams, mut pe_session: *mut pe_session) {
    (*(pParams)).version = (((1 as i32)) as u8);
    if (((*(pe_session)).limSystemRole) == ((((1 as i32)) as u32))) {
        (*(pParams)).qosInfo = (((((((((*(pe_session)).apUapsdEnable) as i32)) << (((7 as i32)) as u32))) | ((((((((15 as i32)) & ((((*(pe_session)).gLimEdcaParamSetCount) as i32)))) as u8)) as i32)))) as u8);
    } else {
        (*(pParams)).qosInfo = ((((((((((*(mac)).lim).gUapsdEnable) as i32)) << (((7 as i32)) as u32))) | ((((((((15 as i32)) & ((((*(pe_session)).gLimEdcaParamSetCount) as i32)))) as u8)) as i32)))) as u8);
    }
    sDot11fIEWMMParams::__bf_set_acbe_aifsn(((pParams) as *mut sDot11fIEWMMParams), (((((15 as i32)) & ((if ((((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)) < ((2 as i32))) { (2 as i32) } else { ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32) })))) as u8));
    sDot11fIEWMMParams::__bf_set_acbe_acm(((pParams) as *mut sDot11fIEWMMParams), (((((1 as i32)) & (((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)))) as u8));
    sDot11fIEWMMParams::__bf_set_acbe_aci(((pParams) as *mut sDot11fIEWMMParams), (0 as u8));
    sDot11fIEWMMParams::__bf_set_acbe_acwmin(((pParams) as *mut sDot11fIEWMMParams), (((((15 as i32)) & (((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8));
    sDot11fIEWMMParams::__bf_set_acbe_acwmax(((pParams) as *mut sDot11fIEWMMParams), (((((15 as i32)) & (((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8));
    (*(pParams)).acbe_txoplimit = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((0 as i32)) as isize))).txoplimit)) as *const u16);
    sDot11fIEWMMParams::__bf_set_acbk_aifsn(((pParams) as *mut sDot11fIEWMMParams), (((((15 as i32)) & ((if ((((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)) < ((2 as i32))) { (2 as i32) } else { ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32) })))) as u8));
    sDot11fIEWMMParams::__bf_set_acbk_acm(((pParams) as *mut sDot11fIEWMMParams), (((((1 as i32)) & (((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)))) as u8));
    sDot11fIEWMMParams::__bf_set_acbk_aci(((pParams) as *mut sDot11fIEWMMParams), (((1 as i32)) as u8));
    sDot11fIEWMMParams::__bf_set_acbk_acwmin(((pParams) as *mut sDot11fIEWMMParams), (((((15 as i32)) & (((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8));
    sDot11fIEWMMParams::__bf_set_acbk_acwmax(((pParams) as *mut sDot11fIEWMMParams), (((((15 as i32)) & (((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8));
    (*(pParams)).acbk_txoplimit = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((1 as i32)) as isize))).txoplimit)) as *const u16);
    if (((*(pe_session)).limSystemRole) == ((((1 as i32)) as u32))) {
        sDot11fIEWMMParams::__bf_set_acvi_aifsn(((pParams) as *mut sDot11fIEWMMParams), (((((15 as i32)) & (((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)))) as u8));
    } else {
        sDot11fIEWMMParams::__bf_set_acvi_aifsn(((pParams) as *mut sDot11fIEWMMParams), (((((15 as i32)) & ((if ((((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)) < ((2 as i32))) { (2 as i32) } else { ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32) })))) as u8));
    }
    sDot11fIEWMMParams::__bf_set_acvi_acm(((pParams) as *mut sDot11fIEWMMParams), (((((1 as i32)) & (((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)))) as u8));
    sDot11fIEWMMParams::__bf_set_acvi_aci(((pParams) as *mut sDot11fIEWMMParams), (((2 as i32)) as u8));
    sDot11fIEWMMParams::__bf_set_acvi_acwmin(((pParams) as *mut sDot11fIEWMMParams), (((((15 as i32)) & (((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8));
    sDot11fIEWMMParams::__bf_set_acvi_acwmax(((pParams) as *mut sDot11fIEWMMParams), (((((15 as i32)) & (((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8));
    (*(pParams)).acvi_txoplimit = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((2 as i32)) as isize))).txoplimit)) as *const u16);
    if (((*(pe_session)).limSystemRole) == ((((1 as i32)) as u32))) {
        sDot11fIEWMMParams::__bf_set_acvo_aifsn(((pParams) as *mut sDot11fIEWMMParams), (((((15 as i32)) & (((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)))) as u8));
    } else {
        sDot11fIEWMMParams::__bf_set_acvo_aifsn(((pParams) as *mut sDot11fIEWMMParams), (((((15 as i32)) & ((if ((((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)) < ((2 as i32))) { (2 as i32) } else { ((sSirMacAciAifsn::__bf_get_aifsn((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32) })))) as u8));
    }
    sDot11fIEWMMParams::__bf_set_acvo_acm(((pParams) as *mut sDot11fIEWMMParams), (((((1 as i32)) & (((sSirMacAciAifsn::__bf_get_acm((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).aci)) as *const sSirMacAciAifsn))) as i32)))) as u8));
    sDot11fIEWMMParams::__bf_set_acvo_aci(((pParams) as *mut sDot11fIEWMMParams), (((3 as i32)) as u8));
    sDot11fIEWMMParams::__bf_set_acvo_acwmin(((pParams) as *mut sDot11fIEWMMParams), (((((15 as i32)) & (((sSirMacCW::__bf_get_min((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8));
    sDot11fIEWMMParams::__bf_set_acvo_acwmax(((pParams) as *mut sDot11fIEWMMParams), (((((15 as i32)) & (((sSirMacCW::__bf_get_max((((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).cw)) as *const sSirMacCW))) as i32)))) as u8));
    (*(pParams)).acvo_txoplimit = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(pe_session)).gLimEdcaParamsBC)) as *mut sSirMacEdcaParamRecord)).wrapping_offset(((3 as i32)) as isize))).txoplimit)) as *const u16);
    (*(pParams)).present = (((1 as i32)) as u8);
}

// source line 2775
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_wpa(mut mac: *mut mac_context, mut pRsnIe: *mut sSirRSNie, mut pDot11f: *mut sDot11fIEWPA) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut idx: i32 = 0 as i32;
    if ((*(pRsnIe)).length) != 0 {
        idx = find_ie_location(mac, pRsnIe, (((221 as i32)) as u8));
        if (((0 as i32)) <= (idx)) {
            status = dot11f_unpack_ie_wpa(((mac) as *mut core::ffi::c_void), ((((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((idx) as isize)).wrapping_offset(((2 as i32)) as isize)).wrapping_offset(((4 as i32)) as isize), (((((((*((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((((idx).wrapping_add((1 as i32)))) as isize))) as i32)).wrapping_sub((4 as i32)))) as u8), pDot11f, ((0 as i32)) != 0);
            if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Parse failure in Populate Dot11fWPA (0x%08x)\0".as_ptr()) as *const u8), ((b"populate_dot11f_wpa\0".as_ptr()) as *const u8), status);
                return (((16 as i32)) as u32);
            }
        }
    }
    return (0 as u32);
}

// source line 2798
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_wpa_opaque(mut mac: *mut mac_context, mut pRsnIe: *mut sSirRSNie, mut pDot11f: *mut sDot11fIEWPAOpaque) -> u32 {
    let mut idx: i32 = 0 as i32;
    if ((*(pRsnIe)).length) != 0 {
        idx = find_ie_location(mac, pRsnIe, (((221 as i32)) as u8));
        if (((0 as i32)) <= (idx)) {
            (*(pDot11f)).present = (((1 as i32)) as u8);
            (*(pDot11f)).num_data = (((((((*((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((((idx).wrapping_add((1 as i32)))) as isize))) as i32)).wrapping_sub((4 as i32)))) as u8);
            qdf_mem_copy((((((&raw mut (*(pDot11f)).data)) as *mut u8)) as *mut core::ffi::c_void), ((((((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((idx) as isize)).wrapping_offset(((2 as i32)) as isize)).wrapping_offset(((4 as i32)) as isize)) as *const core::ffi::c_void), (((((((*((((&raw mut (*(pRsnIe)).rsnIEdata)) as *mut u8)).wrapping_offset((((idx).wrapping_add((1 as i32)))) as isize))) as i32)).wrapping_sub((4 as i32)))) as u32));
        }
    }
    return (0 as u32);
}

// source line 2821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sir_convert_probe_req_frame2_struct(mut mac: *mut mac_context, mut pFrame: *mut u8, mut nFrame: u32, mut pProbeReq: *mut sSirProbeReq) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pr: *mut sDot11fProbeRequest = ((__qdf_mem_malloc((1400u64), ((b"sir_convert_probe_req_frame2_struct\0".as_ptr()) as *const u8), (((2828 as i32)) as u32))) as *mut sDot11fProbeRequest);
    if (!(!(pr).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for probe request\0".as_ptr()) as *const u8), ((b"sir_convert_probe_req_frame2_struct\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mem_zero(((((pProbeReq) as *mut u8)) as *mut core::ffi::c_void), (((452u64)) as u32));
    status = dot11f_unpack_probe_request(((mac) as *mut core::ffi::c_void), pFrame, nFrame, pr, ((0 as i32)) != 0);
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse a Probe Request (0x%08x, %d bytes):\0".as_ptr()) as *const u8), ((b"sir_convert_probe_req_frame2_struct\0".as_ptr()) as *const u8), status, nFrame);
        qdf_trace_hex_dump((((53 as i32)) as u32), (((2 as i32)) as u32), ((pFrame) as *mut core::ffi::c_void), ((nFrame) as i32));
        __qdf_mem_free(((pr) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"There were warnings while unpacking a Probe Request (0x%08x, %d bytes):\0".as_ptr()) as *const u8), status, nFrame);
        }
    }
    if (!((((*(pr)).SSID).present) != 0)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Mandatory IE SSID not present!\0".as_ptr()) as *const u8));
    } else {
        (*(pProbeReq)).ssidPresent = (((1 as i32)) as u8);
        convert_ssid(mac, (((&raw mut (*(pProbeReq)).ssId)) as *mut sSirMacSSid), (((&raw mut (*(pr)).SSID)) as *mut sDot11fIESSID));
    }
    if (!((((*(pr)).SuppRates).present) != 0)) {
        __qdf_trace_noop_ret((((53 as i32)) as u32), ((b"Mandatory IE Supported Rates not present!\0".as_ptr()) as *const u8));
        __qdf_mem_free(((pr) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    } else {
        (*(pProbeReq)).suppRatesPresent = (((1 as i32)) as u8);
        convert_supp_rates(mac, (((&raw mut (*(pProbeReq)).supportedRates)) as *mut sSirMacRateSet), (((&raw mut (*(pr)).SuppRates)) as *mut sDot11fIESuppRates));
    }
    if (((*(pr)).ExtSuppRates).present) != 0 {
        (*(pProbeReq)).extendedRatesPresent = (((1 as i32)) as u8);
        convert_ext_supp_rates(mac, (((&raw mut (*(pProbeReq)).extendedRates)) as *mut sSirMacRateSet), (((&raw mut (*(pr)).ExtSuppRates)) as *mut sDot11fIEExtSuppRates));
    }
    if (((*(pr)).HTCaps).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pProbeReq)).HTCaps)) as *mut sDot11fIEHTCaps)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).HTCaps)) as *mut sDot11fIEHTCaps)) as *const core::ffi::c_void), (((60u64)) as u32));
    }
    if (((*(pr)).WscProbeReq).present) != 0 {
        (*(pProbeReq)).wscIePresent = (((1 as i32)) as u8);
        memcpy((((((&raw mut (*(pProbeReq)).probeReqWscIeInfo)) as *mut sDot11fIEWscProbeReq)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).WscProbeReq)) as *mut sDot11fIEWscProbeReq)) as *const core::ffi::c_void), (246u64));
    }
    if (((*(pr)).VHTCaps).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pProbeReq)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (((16u64)) as u32));
    }
    if (((*(pr)).P2PProbeReq).present) != 0 {
        (*(pProbeReq)).p2pIePresent = (((1 as i32)) as u8);
    }
    if (((*(pr)).he_cap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pProbeReq)).he_cap)) as *mut sDot11fIEhe_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).he_cap)) as *mut sDot11fIEhe_cap)) as *const core::ffi::c_void), (((60u64)) as u32));
    }
    __qdf_mem_free(((pr) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 2919
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sir_validate_and_rectify_ies(mut mac_ctx: *mut mac_context, mut mgmt_frame: *mut u8, mut frame_bytes: u32, mut missing_rsn_bytes: *mut u32) -> u32 {
    let mut length: u32 = (((12 as i32)) as u32);
    let mut ref_frame: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((frame_bytes) > ((((14 as i32)) as u32))) {
        '__kf_loop_1: while ((length) < (frame_bytes)) {
            ref_frame = (mgmt_frame).wrapping_offset((length) as isize);
            { let __old = length; let __nv = __old.wrapping_add((((((2 as i32)).wrapping_add((((*((ref_frame).wrapping_offset(((1 as i32)) as isize)))) as i32)))) as u32)); length = __nv; __nv };
        }
        if ((length) != (frame_bytes)) {
            if ((((!(ref_frame).is_null()) && ((((((*(ref_frame))) as i32)) == ((48 as i32)))))) && (((length) == (((frame_bytes).wrapping_add((((2 as i32)) as u32))))))) {
                qdf_mem_set((((mgmt_frame).wrapping_offset((frame_bytes) as isize)) as *mut core::ffi::c_void), (((2 as i32)) as u32), (0 as u32));
                (*(missing_rsn_bytes)) = (((2 as i32)) as u32);
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Added RSN Capability to RSNIE as 0x00 0x00\0".as_ptr()) as *const u8));
                return (0 as u32);
            }
            return (((16 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 2963
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sir_copy_caps_info(mut mac_ctx: *mut mac_context, mut caps: sDot11fFfCapabilities, mut pProbeResp: *mut sSirProbeRespBeacon) {
    sSirMacCapabilityInfo::__bf_set_ess((((&raw mut (*(pProbeResp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_ess((((&raw mut (caps))) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_ibss((((&raw mut (*(pProbeResp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_ibss((((&raw mut (caps))) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_cfPollable((((&raw mut (*(pProbeResp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_cfPollable((((&raw mut (caps))) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_cfPollReq((((&raw mut (*(pProbeResp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_cfPollReq((((&raw mut (caps))) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_privacy((((&raw mut (*(pProbeResp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_privacy((((&raw mut (caps))) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_shortPreamble((((&raw mut (*(pProbeResp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_shortPreamble((((&raw mut (caps))) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_criticalUpdateFlag((((&raw mut (*(pProbeResp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_criticalUpdateFlag((((&raw mut (caps))) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_channelAgility((((&raw mut (*(pProbeResp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_channelAgility((((&raw mut (caps))) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_spectrumMgt((((&raw mut (*(pProbeResp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_spectrumMgt((((&raw mut (caps))) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_qos((((&raw mut (*(pProbeResp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_qos((((&raw mut (caps))) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_shortSlotTime((((&raw mut (*(pProbeResp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_shortSlotTime((((&raw mut (caps))) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_apsd((((&raw mut (*(pProbeResp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_apsd((((&raw mut (caps))) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_rrm((((&raw mut (*(pProbeResp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_rrm((((&raw mut (caps))) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_dsssOfdm((((&raw mut (*(pProbeResp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_dsssOfdm((((&raw mut (caps))) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_delayedBA((((&raw mut (*(pProbeResp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_delayedBA((((&raw mut (caps))) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_immediateBA((((&raw mut (*(pProbeResp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_immediateBA((((&raw mut (caps))) as *const sDot11fFfCapabilities)));
}

// source line 2985
unsafe extern "C" fn populate_dot11f_fils_rsn(mut mac_ctx: *mut mac_context, mut p_dot11f: *mut sDot11fIERSNOpaque, mut rsn_ie: *mut u8) {
    __qdf_trace_noop((((53 as i32)) as u32), ((b"FILS RSN IE length %d\0".as_ptr()) as *const u8), (((*(rsn_ie).wrapping_offset(((1 as i32)) as isize))) as i32));
    if ((*(rsn_ie).wrapping_offset(((1 as i32)) as isize))) != 0 {
        (*(p_dot11f)).present = (((1 as i32)) as u8);
        (*(p_dot11f)).num_data = (*(rsn_ie).wrapping_offset(((1 as i32)) as isize));
        qdf_mem_copy((((((&raw mut (*(p_dot11f)).data)) as *mut u8)) as *mut core::ffi::c_void), ((((((rsn_ie).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((*(rsn_ie).wrapping_offset(((1 as i32)) as isize))) as u32));
    }
}

// source line 2997
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_fils_params(mut mac_ctx: *mut mac_context, mut frm: *mut sDot11fAssocRequest, mut pe_session: *mut pe_session) {
    let mut fils_info: *mut pe_fils_session = (*(pe_session)).fils_info;
    populate_dot11f_fils_rsn(mac_ctx, (((&raw mut (*(frm)).RSNOpaque)) as *mut sDot11fIERSNOpaque), (((&raw mut (*(fils_info)).rsn_ie)) as *mut u8));
    ((*(frm)).fils_session).present = (((1 as i32)) as u8);
    qdf_mem_copy((((((&raw mut ((*(frm)).fils_session).session)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).fils_session)) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u32));
    if ((*(fils_info)).key_auth_len) != 0 {
        ((*(frm)).fils_key_confirmation).present = (((1 as i32)) as u8);
        ((*(frm)).fils_key_confirmation).num_key_auth = (*(fils_info)).key_auth_len;
        qdf_mem_copy((((((&raw mut ((*(frm)).fils_key_confirmation).key_auth)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(fils_info)).key_auth)) as *mut u8)) as *const core::ffi::c_void), (((*(fils_info)).key_auth_len) as u32));
    }
}

// source line 3093
#[unsafe(no_mangle)]
pub unsafe extern "C" fn update_fils_data(mut fils_ind: *mut sir_fils_indication, mut fils_indication: *mut sDot11fIEfils_indication) {
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut remaining_data: u8 = (*(fils_indication)).num_variable_data;
    data = (((&raw mut (*(fils_indication)).variable_data)) as *mut u8);
    (*(fils_ind)).is_present = ((1 as i32)) != 0;
    (*(fils_ind)).is_ip_config_supported = ((sDot11fIEfils_indication::__bf_get_is_ip_config_supported(((fils_indication) as *const sDot11fIEfils_indication))) as u8);
    (*(fils_ind)).is_fils_sk_auth_supported = ((sDot11fIEfils_indication::__bf_get_is_fils_sk_auth_supported(((fils_indication) as *const sDot11fIEfils_indication))) as u8);
    (*(fils_ind)).is_fils_sk_auth_pfs_supported = ((sDot11fIEfils_indication::__bf_get_is_fils_sk_auth_pfs_supported(((fils_indication) as *const sDot11fIEfils_indication))) as u8);
    (*(fils_ind)).is_pk_auth_supported = ((sDot11fIEfils_indication::__bf_get_is_pk_auth_supported(((fils_indication) as *const sDot11fIEfils_indication))) as u8);
    if (sDot11fIEfils_indication::__bf_get_is_cache_id_present(((fils_indication) as *const sDot11fIEfils_indication))) != 0 {
        if ((((remaining_data) as i32)) < ((2 as i32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to copy Cache Identifier, Invalid remaining data %d\0".as_ptr()) as *const u8), ((b"update_fils_data\0".as_ptr()) as *const u8), ((remaining_data) as i32));
            return;
        }
        ((*(fils_ind)).cache_identifier).is_present = ((1 as i32)) != 0;
        qdf_mem_copy((((((&raw mut ((*(fils_ind)).cache_identifier).identifier)) as *mut u8)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), (((2 as i32)) as u32));
        data = (data).wrapping_offset(((2 as i32)) as isize);
        remaining_data = ((((((remaining_data) as i32)).wrapping_sub((2 as i32)))) as u8);
    }
    if (sDot11fIEfils_indication::__bf_get_is_hessid_present(((fils_indication) as *const sDot11fIEfils_indication))) != 0 {
        if ((((remaining_data) as i32)) < ((6 as i32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to copy HESSID, Invalid remaining data %d\0".as_ptr()) as *const u8), ((b"update_fils_data\0".as_ptr()) as *const u8), ((remaining_data) as i32));
            return;
        }
        ((*(fils_ind)).hessid).is_present = ((1 as i32)) != 0;
        qdf_mem_copy((((((&raw mut ((*(fils_ind)).hessid).hessid)) as *mut u8)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), (((6 as i32)) as u32));
        data = (data).wrapping_offset(((6 as i32)) as isize);
        remaining_data = ((((((remaining_data) as i32)).wrapping_sub((6 as i32)))) as u8);
    }
    if (sDot11fIEfils_indication::__bf_get_realm_identifiers_cnt(((fils_indication) as *const sDot11fIEfils_indication))) != 0 {
        if ((((remaining_data) as i32)) < (((((sDot11fIEfils_indication::__bf_get_realm_identifiers_cnt(((fils_indication) as *const sDot11fIEfils_indication))) as i32)).wrapping_mul((2 as i32))))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to copy Realm Identifier, Invalid remaining data %d realm_cnt %d\0".as_ptr()) as *const u8), ((b"update_fils_data\0".as_ptr()) as *const u8), ((remaining_data) as i32), ((sDot11fIEfils_indication::__bf_get_realm_identifiers_cnt(((fils_indication) as *const sDot11fIEfils_indication))) as i32));
            return;
        }
        ((*(fils_ind)).realm_identifier).is_present = ((1 as i32)) != 0;
        ((*(fils_ind)).realm_identifier).realm_cnt = ((sDot11fIEfils_indication::__bf_get_realm_identifiers_cnt(((fils_indication) as *const sDot11fIEfils_indication))) as u8);
        qdf_mem_copy((((((&raw mut ((*(fils_ind)).realm_identifier).realm)) as *mut [u8; 2])) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((((((((*(fils_ind)).realm_identifier).realm_cnt) as i32)).wrapping_mul((2 as i32)))) as u32));
    }
}

// source line 3152
unsafe extern "C" fn update_bss_color_change_ie_from_probe_rsp(mut prb_frm: *mut sDot11fProbeResponse, mut prb_rsp_struct: *mut sSirProbeRespBeacon) {
    if (((*(prb_frm)).bss_color_change).present) != 0 {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"11AX: HE BSS color change present\0".as_ptr()) as *const u8));
        qdf_mem_copy((((((&raw mut (*(prb_rsp_struct)).vendor_he_bss_color_change)) as *mut sDot11fIEbss_color_change)) as *mut core::ffi::c_void), (((((&raw mut (*(prb_frm)).bss_color_change)) as *mut sDot11fIEbss_color_change)) as *const core::ffi::c_void), (((3u64)) as u32));
    }
}

// source line 3172
unsafe extern "C" fn sir_convert_probe_frame2_eht_struct(mut pr: *mut sDot11fProbeResponse, mut p_probe_resp: *mut sSirProbeRespBeacon) {
    if (((*(pr)).eht_cap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(p_probe_resp)).eht_cap)) as *mut sDot11fIEeht_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).eht_cap)) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (((92u64)) as u32));
    }
}

// source line 3190
unsafe extern "C" fn sir_convert_probe_frame2_mlo_struct(mut pframe: *mut u8, mut nframe: u32, mut pr: *mut sDot11fProbeResponse, mut p_probe_resp: *mut sSirProbeRespBeacon) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ml_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ml_ie_total_len: u64 = 0 as u64;
    if (((*(pr)).mlo_ie).present) != 0 {
        status = util_find_mlie((pframe).wrapping_offset(((12 as i32)) as isize), ((((nframe).wrapping_sub((((12 as i32)) as u32)))) as u64), (((&raw mut (ml_ie))) as *mut *mut u8), (((&raw mut (ml_ie_total_len))) as *mut u64));
        if (((0 as u32)) == (status)) {
            sir_convert_mlo_probe_rsp_frame2_struct(ml_ie, ((ml_ie_total_len) as u32), (((&raw mut (*(p_probe_resp)).mlo_ie)) as *mut sir_multi_link_ie));
        }
    }
    return (0 as u32);
}

// source line 3225
unsafe extern "C" fn sir_convert_probe_frame2_t2lm_struct(mut pr: *mut sDot11fProbeResponse, mut bcn_struct: *mut sSirProbeRespBeacon) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut t2lm_ctx: *mut wlan_t2lm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_context);
    let mut ie: [u8; 258] = core::mem::zeroed::<[u8; 258]>();
    let mut t2lm: wlan_t2lm_info = core::mem::zeroed::<wlan_t2lm_info>();
    let mut i: u8 = 0 as u8;
    t2lm_ctx = (((&raw mut (*(bcn_struct)).t2lm_ctx)) as *mut wlan_t2lm_context);
    qdf_mem_zero((((((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((52u64)) as u32));
    (((*(t2lm_ctx)).established_t2lm).t2lm).direction = (((4 as i32)) as u32);
    qdf_mem_zero((((((&raw mut ((*(t2lm_ctx)).upcoming_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((52u64)) as u32));
    (((*(t2lm_ctx)).upcoming_t2lm).t2lm).direction = (((4 as i32)) as u32);
    if (!(((*(pr)).num_t2lm_ie) != 0)) {
        return status;
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Number of T2LM IEs in probe rsp %d\0".as_ptr()) as *const u8), (((*(pr)).num_t2lm_ie) as i32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(pr)).num_t2lm_ie) as i32)))) { break '__kf_loop_1; }
            qdf_mem_zero((((((((((&raw mut (ie))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((258 as i32)) as u32));
            qdf_mem_zero((((((&raw mut (t2lm))) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((52u64)) as u32));
            (*((((&raw mut (ie))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((255 as i32)) as u8);
            (*((((&raw mut (ie))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((((*((((&raw mut (*(pr)).t2lm_ie)) as *mut sDot11fIEt2lm_ie)).wrapping_offset((i) as isize))).num_data) as i32)).wrapping_add((1 as i32)))) as u8);
            (*((((&raw mut (ie))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((109 as i32)) as u8);
            qdf_mem_copy((((((((((&raw mut (ie))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*((((&raw mut (*(pr)).t2lm_ie)) as *mut sDot11fIEt2lm_ie)).wrapping_offset((i) as isize))).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((((*((((&raw mut (*(pr)).t2lm_ie)) as *mut sDot11fIEt2lm_ie)).wrapping_offset((i) as isize))).num_data) as u32));
            qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), (((((((((&raw mut (ie))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((((((*((((&raw mut (*(pr)).t2lm_ie)) as *mut sDot11fIEt2lm_ie)).wrapping_offset((i) as isize))).num_data) as i32)).wrapping_add((3 as i32))));
            if (((((((*((((&raw mut (ie))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) > ((258 as i32))) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Invalid T2LM IE length\0".as_ptr()) as *const u8));
                return (((27 as i32)) as u32);
            }
            status = wlan_mlo_parse_t2lm_info((((((((&raw mut (ie))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((&raw mut (t2lm))) as *mut wlan_t2lm_info));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Parse T2LM IE fail\0".as_ptr()) as *const u8));
                return status;
            }
            if (((!((t2lm).mapping_switch_time_present))) && (((((t2lm).expected_duration_present) as i32)) != 0)) {
                qdf_mem_copy((((((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((((&raw mut (t2lm))) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Parse established T2LM IE success\0".as_ptr()) as *const u8));
            } else {
                if (t2lm).mapping_switch_time_present {
                    qdf_mem_copy((((((&raw mut ((*(t2lm_ctx)).upcoming_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((((&raw mut (t2lm))) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"Parse upcoming T2LM IE success\0".as_ptr()) as *const u8));
                }
            }
            __qdf_trace_noop((((53 as i32)) as u32), ((b"Parse T2LM IE success\0".as_ptr()) as *const u8));
        }
    }
    return status;
}

// source line 3294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sir_convert_probe_frame2_struct(mut mac: *mut mac_context, mut pFrame: *mut u8, mut nFrame: u32, mut pProbeResp: *mut sSirProbeRespBeacon) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pr: *mut sDot11fProbeResponse = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fProbeResponse);
    qdf_mem_zero(((((pProbeResp) as *mut u8)) as *mut core::ffi::c_void), (((5840u64)) as u32));
    pr = ((__qdf_mem_malloc((5272u64), ((b"sir_convert_probe_frame2_struct\0".as_ptr()) as *const u8), (((3305 as i32)) as u32))) as *mut sDot11fProbeResponse);
    if (!(!(pr).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = dot11f_unpack_probe_response(((mac) as *mut core::ffi::c_void), pFrame, nFrame, pr, ((0 as i32)) != 0);
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse a Probe Response (0x%08x, %d bytes):\0".as_ptr()) as *const u8), ((b"sir_convert_probe_frame2_struct\0".as_ptr()) as *const u8), status, nFrame);
        qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), ((pFrame) as *mut core::ffi::c_void), ((nFrame) as i32));
        __qdf_mem_free(((pr) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            __qdf_trace_noop_ret((((53 as i32)) as u32), ((b"Warned to parse a Probe Response (0x%08x, %d bytes) ch %d %d\0".as_ptr()) as *const u8), status, nFrame, ((((*(pr)).DSParams).curr_channel) as i32), ((((*(pr)).HTInfo).primaryChannel) as i32));
        }
    }
    qdf_mem_copy((((((((&raw mut (*(pProbeResp)).timeStamp)) as *mut u32)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(pr)).TimeStamp)) as *mut sDot11fFfTimeStamp)) as *mut u8)) as *const core::ffi::c_void), (((8u64)) as u32));
    (*(pProbeResp)).beaconInterval = ((*(pr)).BeaconInterval).interval;
    sir_copy_caps_info(mac, (*(pr)).Capabilities, pProbeResp);
    if (!((((*(pr)).SSID).present) != 0)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Mandatory IE SSID not present!\0".as_ptr()) as *const u8));
    } else {
        (*(pProbeResp)).ssidPresent = (((1 as i32)) as u8);
        convert_ssid(mac, (((&raw mut (*(pProbeResp)).ssId)) as *mut sSirMacSSid), (((&raw mut (*(pr)).SSID)) as *mut sDot11fIESSID));
    }
    if (!((((*(pr)).SuppRates).present) != 0)) {
        __qdf_trace_noop_ret((((53 as i32)) as u32), ((b"Mandatory IE Supported Rates not present!\0".as_ptr()) as *const u8));
    } else {
        (*(pProbeResp)).suppRatesPresent = (((1 as i32)) as u8);
        convert_supp_rates(mac, (((&raw mut (*(pProbeResp)).supportedRates)) as *mut sSirMacRateSet), (((&raw mut (*(pr)).SuppRates)) as *mut sDot11fIESuppRates));
    }
    if (((*(pr)).ExtSuppRates).present) != 0 {
        (*(pProbeResp)).extendedRatesPresent = (((1 as i32)) as u8);
        convert_ext_supp_rates(mac, (((&raw mut (*(pProbeResp)).extendedRates)) as *mut sSirMacRateSet), (((&raw mut (*(pr)).ExtSuppRates)) as *mut sDot11fIEExtSuppRates));
    }
    if (((*(pr)).CFParams).present) != 0 {
        (*(pProbeResp)).cfPresent = (((1 as i32)) as u8);
        convert_cf_params(mac, (((&raw mut (*(pProbeResp)).cfParamSet)) as *mut sSirMacCfParamSet), (((&raw mut (*(pr)).CFParams)) as *mut sDot11fIECFParams));
    }
    if (((*(pr)).Country).present) != 0 {
        (*(pProbeResp)).countryInfoPresent = (((1 as i32)) as u8);
        convert_country(mac, (((&raw mut (*(pProbeResp)).countryInfoParam)) as *mut sSirCountryInformation), (((&raw mut (*(pr)).Country)) as *mut sDot11fIECountry));
    }
    if (((*(pr)).EDCAParamSet).present) != 0 {
        (*(pProbeResp)).edcaPresent = (((1 as i32)) as u8);
        convert_edca_param(mac, (((&raw mut (*(pProbeResp)).edcaParams)) as *mut sSirMacEdcaParamSetIE), (((&raw mut (*(pr)).EDCAParamSet)) as *mut sDot11fIEEDCAParamSet));
    }
    if (((*(pr)).ChanSwitchAnn).present) != 0 {
        (*(pProbeResp)).channelSwitchPresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).channelSwitchIE)) as *mut sDot11fIEChanSwitchAnn)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).ChanSwitchAnn)) as *mut sDot11fIEChanSwitchAnn)) as *const core::ffi::c_void), (((4u64)) as u32));
    }
    if (((*(pr)).ext_chan_switch_ann).present) != 0 {
        (*(pProbeResp)).ext_chan_switch_present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).ext_chan_switch)) as *mut sDot11fIEext_chan_switch_ann)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).ext_chan_switch_ann)) as *mut sDot11fIEext_chan_switch_ann)) as *const core::ffi::c_void), (((5u64)) as u32));
    }
    if (((*(pr)).SuppOperatingClasses).present) != 0 {
        (*(pProbeResp)).supp_operating_class_present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).supp_operating_classes)) as *mut sDot11fIESuppOperatingClasses)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).SuppOperatingClasses)) as *mut sDot11fIESuppOperatingClasses)) as *const core::ffi::c_void), (((34u64)) as u32));
    }
    if (((*(pr)).sec_chan_offset_ele).present) != 0 {
        (*(pProbeResp)).sec_chan_offset_present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).sec_chan_offset)) as *mut sDot11fIEsec_chan_offset_ele)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).sec_chan_offset_ele)) as *mut sDot11fIEsec_chan_offset_ele)) as *const core::ffi::c_void), (((2u64)) as u32));
    }
    if (((*(pr)).TPCReport).present) != 0 {
        (*(pProbeResp)).tpcReportPresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).tpcReport)) as *mut sDot11fIETPCReport)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).TPCReport)) as *mut sDot11fIETPCReport)) as *const core::ffi::c_void), (((3u64)) as u32));
    }
    if (((*(pr)).PowerConstraints).present) != 0 {
        (*(pProbeResp)).powerConstraintPresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).localPowerConstraint)) as *mut sDot11fIEPowerConstraints)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).PowerConstraints)) as *mut sDot11fIEPowerConstraints)) as *const core::ffi::c_void), (((2u64)) as u32));
    }
    if (((*(pr)).Quiet).present) != 0 {
        (*(pProbeResp)).quietIEPresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).quietIE)) as *mut sDot11fIEQuiet)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).Quiet)) as *mut sDot11fIEQuiet)) as *const core::ffi::c_void), (((8u64)) as u32));
    }
    if (((*(pr)).HTCaps).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).HTCaps)) as *mut sDot11fIEHTCaps)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).HTCaps)) as *mut sDot11fIEHTCaps)) as *const core::ffi::c_void), (((60u64)) as u32));
    }
    if (((*(pr)).HTInfo).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).HTInfo)) as *mut sDot11fIEHTInfo)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).HTInfo)) as *mut sDot11fIEHTInfo)) as *const core::ffi::c_void), (((58u64)) as u32));
    }
    if (sDot11fIEhe_op::__bf_get_oper_info_6g_present((((&raw mut (*(pr)).he_op)) as *const sDot11fIEhe_op))) != 0 {
        (*(pProbeResp)).chan_freq = wlan_reg_chan_band_to_freq((*(mac)).pdev, ((((*(pr)).he_op).oper_info_6g).info).primary_ch, (((4 as u64)) as u8));
    } else {
        if (((*(pr)).DSParams).present) != 0 {
            (*(pProbeResp)).dsParamsPresent = (((1 as i32)) as u8);
            (*(pProbeResp)).chan_freq = wlan_reg_legacy_chan_to_freq((*(mac)).pdev, ((*(pr)).DSParams).curr_channel);
        } else {
            if (((*(pr)).HTInfo).present) != 0 {
                (*(pProbeResp)).chan_freq = wlan_reg_legacy_chan_to_freq((*(mac)).pdev, ((*(pr)).HTInfo).primaryChannel);
            }
        }
    }
    if (((*(pr)).RSNOpaque).present) != 0 {
        (*(pProbeResp)).rsnPresent = (((1 as i32)) as u8);
        convert_rsn_opaque(mac, (((&raw mut (*(pProbeResp)).rsn)) as *mut sSirMacWpaInfo), (((&raw mut (*(pr)).RSNOpaque)) as *mut sDot11fIERSNOpaque));
    }
    if (((*(pr)).WPA).present) != 0 {
        (*(pProbeResp)).wpaPresent = (((1 as i32)) as u8);
        convert_wpa(mac, (((&raw mut (*(pProbeResp)).wpa)) as *mut sSirMacWpaInfo), (((&raw mut (*(pr)).WPA)) as *mut sDot11fIEWPA));
    }
    if (((*(pr)).WMMParams).present) != 0 {
        (*(pProbeResp)).wmeEdcaPresent = (((1 as i32)) as u8);
        convert_wmm_params(mac, (((&raw mut (*(pProbeResp)).edcaParams)) as *mut sSirMacEdcaParamSetIE), (((&raw mut (*(pr)).WMMParams)) as *mut sDot11fIEWMMParams));
    }
    if (((*(pr)).WMMInfoAp).present) != 0 {
        (*(pProbeResp)).wmeInfoPresent = (((1 as i32)) as u8);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"WMM Information Element present in Probe Response Frame!\0".as_ptr()) as *const u8));
    }
    if (((*(pr)).WMMCaps).present) != 0 {
        (*(pProbeResp)).wsmCapablePresent = (((1 as i32)) as u8);
    }
    if (((*(pr)).ERPInfo).present) != 0 {
        (*(pProbeResp)).erpPresent = (((1 as i32)) as u8);
        convert_erp_info(mac, (((&raw mut (*(pProbeResp)).erpIEInfo)) as *mut sSirMacErpInfo), (((&raw mut (*(pr)).ERPInfo)) as *mut sDot11fIEERPInfo));
    }
    if (((*(pr)).MobilityDomain).present) != 0 {
        (*(pProbeResp)).mdiePresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((((((&raw mut (*(pProbeResp)).mdie)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut ((*(pr)).MobilityDomain).MDID)) as *mut u16)) as *mut u8)) as *const core::ffi::c_void), (((2u64)) as u32));
        (*((((&raw mut (*(pProbeResp)).mdie)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((sDot11fIEMobilityDomain::__bf_get_overDSCap((((&raw mut (*(pr)).MobilityDomain)) as *const sDot11fIEMobilityDomain))) as i32)) | (((((sDot11fIEMobilityDomain::__bf_get_resourceReqCap((((&raw mut (*(pr)).MobilityDomain)) as *const sDot11fIEMobilityDomain))) as i32)) << (((1 as i32)) as u32))))) as u8);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"mdie=%02x%02x%02x\0".as_ptr()) as *const u8), (((*((((&raw mut (*(pProbeResp)).mdie)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32), (((*((((&raw mut (*(pProbeResp)).mdie)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32), (((*((((&raw mut (*(pProbeResp)).mdie)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32));
    }
    if (((*(pr)).ESEVersion).present) != 0 {
        (*(pProbeResp)).is_ese_ver_ie_present = (((1 as i32)) as u8);
    }
    if (((*(pr)).QBSSLoad).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).QBSSLoad)) as *mut sDot11fIEQBSSLoad)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).QBSSLoad)) as *mut sDot11fIEQBSSLoad)) as *const core::ffi::c_void), (((8u64)) as u32));
    }
    if (((*(pr)).P2PProbeRes).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).P2PProbeRes)) as *mut sDot11fIEP2PProbeRes)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).P2PProbeRes)) as *mut sDot11fIEP2PProbeRes)) as *const core::ffi::c_void), (((1128u64)) as u32));
    }
    if (((*(pr)).VHTCaps).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (((16u64)) as u32));
    }
    if (((*(pr)).VHTOperation).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *const core::ffi::c_void), (((6u64)) as u32));
    }
    if (((*(pr)).VHTExtBssLoad).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).VHTExtBssLoad)) as *mut sDot11fIEVHTExtBssLoad)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).VHTExtBssLoad)) as *mut sDot11fIEVHTExtBssLoad)) as *const core::ffi::c_void), (((6u64)) as u32));
    }
    (*(pProbeResp)).Vendor1IEPresent = ((*(pr)).Vendor1IE).present;
    (*(pProbeResp)).Vendor3IEPresent = ((*(pr)).Vendor3IE).present;
    ((*(pProbeResp)).vendor_vht_ie).present = ((*(pr)).vendor_vht_ie).present;
    if (((*(pr)).vendor_vht_ie).present) != 0 {
        ((*(pProbeResp)).vendor_vht_ie).sub_type = ((*(pr)).vendor_vht_ie).sub_type;
    }
    if ((((*(pr)).vendor_vht_ie).VHTCaps).present) != 0 {
        qdf_mem_copy((((((&raw mut ((*(pProbeResp)).vendor_vht_ie).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *mut core::ffi::c_void), (((((&raw mut ((*(pr)).vendor_vht_ie).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (((16u64)) as u32));
    }
    if ((((*(pr)).vendor_vht_ie).VHTOperation).present) != 0 {
        qdf_mem_copy((((((&raw mut ((*(pProbeResp)).vendor_vht_ie).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *mut core::ffi::c_void), (((((&raw mut ((*(pr)).vendor_vht_ie).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *const core::ffi::c_void), (((6u64)) as u32));
    }
    if (((*(pr)).hs20vendor_ie).present) != 0 {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"HS20 Indication Element Present, rel#:%u, id:%u\0".as_ptr()) as *const u8), ((sDot11fIEhs20vendor_ie::__bf_get_release_num((((&raw mut (*(pr)).hs20vendor_ie)) as *const sDot11fIEhs20vendor_ie))) as i32), ((sDot11fIEhs20vendor_ie::__bf_get_hs_id_present((((&raw mut (*(pr)).hs20vendor_ie)) as *const sDot11fIEhs20vendor_ie))) as i32));
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).hs20vendor_ie)) as *mut sDot11fIEhs20vendor_ie)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).hs20vendor_ie)) as *mut sDot11fIEhs20vendor_ie)) as *const core::ffi::c_void), (((2 as u64)) as u32));
        if (sDot11fIEhs20vendor_ie::__bf_get_hs_id_present((((&raw mut (*(pr)).hs20vendor_ie)) as *const sDot11fIEhs20vendor_ie))) != 0 {
            qdf_mem_copy((((((&raw mut ((*(pProbeResp)).hs20vendor_ie).hs_id)) as *mut __anon_rec_e14e4bedb65a)) as *mut core::ffi::c_void), (((((&raw mut ((*(pr)).hs20vendor_ie).hs_id)) as *mut __anon_rec_e14e4bedb65a)) as *const core::ffi::c_void), (((2u64)) as u32));
        }
    }
    if (((*(pr)).MBO_IE).present) != 0 {
        (*(pProbeResp)).MBO_IE_present = ((1 as i32)) != 0;
        if ((((*(pr)).MBO_IE).cellular_data_cap).present) != 0 {
            (*(pProbeResp)).MBO_capability = (((*(pr)).MBO_IE).cellular_data_cap).cellular_connectivity;
        }
        if ((((*(pr)).MBO_IE).assoc_disallowed).present) != 0 {
            (*(pProbeResp)).assoc_disallowed = ((1 as i32)) != 0;
            (*(pProbeResp)).assoc_disallowed_reason = (((*(pr)).MBO_IE).assoc_disallowed).reason_code;
        }
    }
    if (((*(pr)).qcn_ie).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).qcn_ie)) as *mut sDot11fIEqcn_ie)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).qcn_ie)) as *mut sDot11fIEqcn_ie)) as *const core::ffi::c_void), (((44u64)) as u32));
    }
    if (((*(pr)).he_cap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).he_cap)) as *mut sDot11fIEhe_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).he_cap)) as *mut sDot11fIEhe_cap)) as *const core::ffi::c_void), (((60u64)) as u32));
    }
    if (((*(pr)).he_op).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pProbeResp)).he_op)) as *mut sDot11fIEhe_op)) as *mut core::ffi::c_void), (((((&raw mut (*(pr)).he_op)) as *mut sDot11fIEhe_op)) as *const core::ffi::c_void), (((18u64)) as u32));
    }
    sir_convert_probe_frame2_eht_struct(pr, pProbeResp);
    update_bss_color_change_ie_from_probe_rsp(pr, pProbeResp);
    sir_convert_probe_frame2_mlo_struct(pFrame, nFrame, pr, pProbeResp);
    sir_convert_probe_frame2_t2lm_struct(pr, pProbeResp);
    __qdf_mem_free(((pr) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 3578
unsafe extern "C" fn sir_convert_assoc_req_frame2_eht_struct(mut ar: *mut sDot11fAssocRequest, mut p_assoc_req: *mut sSirAssocReq) {
    if (((*(ar)).eht_cap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(p_assoc_req)).eht_cap)) as *mut sDot11fIEeht_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).eht_cap)) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (((92u64)) as u32));
    }
}

// source line 3603
unsafe extern "C" fn mlo_parse_peer_eml_cap(mut p_assoc_req: *mut sSirAssocReq, mut eml_cap: u16) {
    wlan_mlo_eml_cap::__bf_set_emlsr_supp((((&raw mut (*(p_assoc_req)).eml_info)) as *mut wlan_mlo_eml_cap), ((((((eml_cap) as i32)) & ((1 as i32)))) as u16));
    wlan_mlo_eml_cap::__bf_set_emlsr_pad_delay((((&raw mut (*(p_assoc_req)).eml_info)) as *mut wlan_mlo_eml_cap), ((((((((eml_cap) as i32)) >> (((1 as i32)) as u32))) & ((7 as i32)))) as u16));
    wlan_mlo_eml_cap::__bf_set_emlsr_trans_delay((((&raw mut (*(p_assoc_req)).eml_info)) as *mut wlan_mlo_eml_cap), ((((((((eml_cap) as i32)) >> (((4 as i32)) as u32))) & ((7 as i32)))) as u16));
    wlan_mlo_eml_cap::__bf_set_trans_timeout((((&raw mut (*(p_assoc_req)).eml_info)) as *mut wlan_mlo_eml_cap), ((((((((eml_cap) as i32)) >> (((11 as i32)) as u32))) & ((15 as i32)))) as u16));
    __qdf_trace_noop((((53 as i32)) as u32), ((b"emlsr support %d padding_delay %d trans_delay %d trans_timeout %d\0".as_ptr()) as *const u8), ((wlan_mlo_eml_cap::__bf_get_emlsr_supp((((&raw mut (*(p_assoc_req)).eml_info)) as *const wlan_mlo_eml_cap))) as i32), ((wlan_mlo_eml_cap::__bf_get_emlsr_pad_delay((((&raw mut (*(p_assoc_req)).eml_info)) as *const wlan_mlo_eml_cap))) as i32), ((wlan_mlo_eml_cap::__bf_get_emlsr_trans_delay((((&raw mut (*(p_assoc_req)).eml_info)) as *const wlan_mlo_eml_cap))) as i32), ((wlan_mlo_eml_cap::__bf_get_trans_timeout((((&raw mut (*(p_assoc_req)).eml_info)) as *const wlan_mlo_eml_cap))) as i32));
}

// source line 3635
unsafe extern "C" fn mlo_parse_peer_mld_cap(mut p_assoc_req: *mut sSirAssocReq, mut mld_cap: u16) {
    wlan_mlo_mld_cap::__bf_set_max_simult_link((((&raw mut (*(p_assoc_req)).mld_info)) as *mut wlan_mlo_mld_cap), ((((((mld_cap) as i32)) & ((15 as i32)))) as u16));
    wlan_mlo_mld_cap::__bf_set_srs_support((((&raw mut (*(p_assoc_req)).mld_info)) as *mut wlan_mlo_mld_cap), ((((((((mld_cap) as i32)) >> (((4 as i32)) as u32))) & ((1 as i32)))) as u16));
    wlan_mlo_mld_cap::__bf_set_tid2link_neg_support((((&raw mut (*(p_assoc_req)).mld_info)) as *mut wlan_mlo_mld_cap), ((((((((mld_cap) as i32)) >> (((5 as i32)) as u32))) & ((3 as i32)))) as u16));
    wlan_mlo_mld_cap::__bf_set_str_freq_sep((((&raw mut (*(p_assoc_req)).mld_info)) as *mut wlan_mlo_mld_cap), ((((((((mld_cap) as i32)) >> (((7 as i32)) as u32))) & ((31 as i32)))) as u16));
    wlan_mlo_mld_cap::__bf_set_aar_support((((&raw mut (*(p_assoc_req)).mld_info)) as *mut wlan_mlo_mld_cap), ((((((((mld_cap) as i32)) >> (((12 as i32)) as u32))) & ((1 as i32)))) as u16));
    __qdf_trace_noop((((53 as i32)) as u32), ((b"mld max link num %d srs %d t2lm %d str freq %d aar %d\0".as_ptr()) as *const u8), ((wlan_mlo_mld_cap::__bf_get_max_simult_link((((&raw mut (*(p_assoc_req)).mld_info)) as *const wlan_mlo_mld_cap))) as i32), ((wlan_mlo_mld_cap::__bf_get_srs_support((((&raw mut (*(p_assoc_req)).mld_info)) as *const wlan_mlo_mld_cap))) as i32), ((wlan_mlo_mld_cap::__bf_get_tid2link_neg_support((((&raw mut (*(p_assoc_req)).mld_info)) as *const wlan_mlo_mld_cap))) as i32), ((wlan_mlo_mld_cap::__bf_get_str_freq_sep((((&raw mut (*(p_assoc_req)).mld_info)) as *const wlan_mlo_mld_cap))) as i32), ((wlan_mlo_mld_cap::__bf_get_aar_support((((&raw mut (*(p_assoc_req)).mld_info)) as *const wlan_mlo_mld_cap))) as i32));
}

// source line 3666
unsafe extern "C" fn sir_convert_assoc_req_frame2_mlo_struct(mut pframe: *mut u8, mut nframe: u32, mut ar: *mut sDot11fAssocRequest, mut p_assoc_req: *mut sSirAssocReq) -> u32 {
    let mut ml_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ml_ie_total_len: u64 = 0 as u64;
    let mut mld_mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: u32 = 0 as u32;
    let mut eml_cap_found: bool = false;
    let mut eml_cap: u16 = 0 as u16;
    let mut mld_cap_found: bool = false;
    let mut mld_cap: u16 = 0 as u16;
    '__lbl_end: {
        status = (0 as u32);
        eml_cap_found = ((0 as i32)) != 0;
        mld_cap_found = ((0 as i32)) != 0;
        if (!((((*(ar)).mlo_ie).present) != 0)) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"Do not find mlie\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = util_find_mlie((pframe).wrapping_offset(((4 as i32)) as isize), ((((nframe).wrapping_sub((((4 as i32)) as u32)))) as u64), (((&raw mut (ml_ie))) as *mut *mut u8), (((&raw mut (ml_ie_total_len))) as *mut u64));
        if (((0 as u32)) == (status)) {
            util_get_bvmlie_persta_partner_info(ml_ie, ml_ie_total_len, (((&raw mut (*(p_assoc_req)).mlo_info)) as *mut mlo_partner_info), ((((1 as i32)).wrapping_neg()) as u8));
            util_get_bvmlie_eml_cap(ml_ie, ml_ie_total_len, (((&raw mut (eml_cap_found))) as *mut bool), (((&raw mut (eml_cap))) as *mut u16));
            if eml_cap_found {
                mlo_parse_peer_eml_cap(p_assoc_req, eml_cap);
            }
            util_get_bvmlie_mldmacaddr(ml_ie, ml_ie_total_len, (((&raw mut (mld_mac_addr))) as *mut qdf_mac_addr));
            qdf_mem_copy((((((&raw mut (*(p_assoc_req)).mld_mac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (mld_mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            util_get_bvmlie_mldcap(ml_ie, ml_ie_total_len, (((&raw mut (mld_cap_found))) as *mut bool), (((&raw mut (mld_cap))) as *mut u16));
            if mld_cap_found {
                mlo_parse_peer_mld_cap(p_assoc_req, mld_cap);
            }
            __qdf_trace_noop((((53 as i32)) as u32), ((b"Partner link count: %d, MLD mac addr: %pM\0".as_ptr()) as *const u8), ((((*(p_assoc_req)).mlo_info).num_partner_links) as i32), (((&raw mut (*(p_assoc_req)).mld_mac)) as *mut u8));
        }
    } // label: end
    return status;
    0 as u32
}

// source line 3728
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sir_convert_assoc_req_frame2_struct(mut mac: *mut mac_context, mut session: *mut pe_session, mut pFrame: *mut u8, mut nFrame: u32, mut pAssocReq: *mut sSirAssocReq, mut peer_mac_addr: *mut u8) -> u32 {
    let mut ar: *mut sDot11fAssocRequest = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fAssocRequest);
    let mut status: u32 = 0 as u32;
    let mut fils_info: *mut pe_fils_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_fils_session);
    ar = ((__qdf_mem_malloc((6076u64), ((b"sir_convert_assoc_req_frame2_struct\0".as_ptr()) as *const u8), (((3738 as i32)) as u32))) as *mut sDot11fAssocRequest);
    if (!(!(ar).is_null())) {
        return (((1 as i32)) as u32);
    }
    fils_info = lim_get_fils_info(session, peer_mac_addr);
    if ((!(fils_info).is_null()) && (((((*(fils_info)).is_fils_connection) as i32)) != 0)) {
        status = aead_decrypt_assoc_req(mac, session, ar, pFrame, (((&raw mut (nFrame))) as *mut u32), peer_mac_addr);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FILS Assoc Rsp AEAD decrypt fails\0".as_ptr()) as *const u8), ((b"sir_convert_assoc_req_frame2_struct\0".as_ptr()) as *const u8));
            __qdf_mem_free(((ar) as *mut core::ffi::c_void));
            return (((1 as i32)) as u32);
        }
    }
    status = dot11f_unpack_assoc_request(((mac) as *mut core::ffi::c_void), pFrame, nFrame, ar, ((0 as i32)) != 0);
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse an Association Request (0x%08x, %d bytes):\0".as_ptr()) as *const u8), ((b"sir_convert_assoc_req_frame2_struct\0".as_ptr()) as *const u8), status, nFrame);
        qdf_trace_hex_dump((((53 as i32)) as u32), (((2 as i32)) as u32), ((pFrame) as *mut core::ffi::c_void), ((nFrame) as i32));
        __qdf_mem_free(((ar) as *mut core::ffi::c_void));
        return (((1 as i32)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"There were warnings while unpacking an Association Request (0x%08x, %d bytes):\0".as_ptr()) as *const u8), status, nFrame);
        }
    }
    (*(pAssocReq)).reassocRequest = (0 as u8);
    sSirMacCapabilityInfo::__bf_set_ess((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_ess((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_ibss((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_ibss((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_cfPollable((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_cfPollable((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_cfPollReq((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_cfPollReq((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_privacy((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_privacy((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_shortPreamble((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_shortPreamble((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_criticalUpdateFlag((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_criticalUpdateFlag((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_channelAgility((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_channelAgility((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_spectrumMgt((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_spectrumMgt((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_qos((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_qos((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_shortSlotTime((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_shortSlotTime((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_apsd((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_apsd((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_rrm((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_rrm((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_dsssOfdm((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_dsssOfdm((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_delayedBA((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_delayedBA((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_immediateBA((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_immediateBA((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    (*(pAssocReq)).listenInterval = ((*(ar)).ListenInterval).interval;
    if (((*(ar)).SSID).present) != 0 {
        (*(pAssocReq)).ssidPresent = (((1 as i32)) as u8);
        convert_ssid(mac, (((&raw mut (*(pAssocReq)).ssId)) as *mut sSirMacSSid), (((&raw mut (*(ar)).SSID)) as *mut sDot11fIESSID));
    }
    if (((*(ar)).SuppRates).present) != 0 {
        (*(pAssocReq)).suppRatesPresent = (((1 as i32)) as u8);
        convert_supp_rates(mac, (((&raw mut (*(pAssocReq)).supportedRates)) as *mut sSirMacRateSet), (((&raw mut (*(ar)).SuppRates)) as *mut sDot11fIESuppRates));
    }
    if (((*(ar)).ExtSuppRates).present) != 0 {
        (*(pAssocReq)).extendedRatesPresent = (((1 as i32)) as u8);
        convert_ext_supp_rates(mac, (((&raw mut (*(pAssocReq)).extendedRates)) as *mut sSirMacRateSet), (((&raw mut (*(ar)).ExtSuppRates)) as *mut sDot11fIEExtSuppRates));
    }
    if (((*(ar)).QOSCapsStation).present) != 0 {
        (*(pAssocReq)).qosCapabilityPresent = (((1 as i32)) as u8);
        convert_qos_caps_station(mac, (((&raw mut (*(pAssocReq)).qosCapability)) as *mut sSirMacQosCapabilityStaIE), (((&raw mut (*(ar)).QOSCapsStation)) as *mut sDot11fIEQOSCapsStation));
    }
    if (((*(ar)).WPAOpaque).present) != 0 {
        (*(pAssocReq)).wpaPresent = (((1 as i32)) as u8);
        convert_wpa_opaque(mac, (((&raw mut (*(pAssocReq)).wpa)) as *mut sSirMacWpaInfo), (((&raw mut (*(ar)).WPAOpaque)) as *mut sDot11fIEWPAOpaque));
    }
    if (((*(ar)).WAPIOpaque).present) != 0 {
        (*(pAssocReq)).wapiPresent = (((1 as i32)) as u8);
        convert_wapi_opaque(mac, (((&raw mut (*(pAssocReq)).wapi)) as *mut sSirMacWapiInfo), (((&raw mut (*(ar)).WAPIOpaque)) as *mut sDot11fIEWAPIOpaque));
    }
    if (((*(ar)).RSNOpaque).present) != 0 {
        (*(pAssocReq)).rsnPresent = (((1 as i32)) as u8);
        convert_rsn_opaque(mac, (((&raw mut (*(pAssocReq)).rsn)) as *mut sSirMacWpaInfo), (((&raw mut (*(ar)).RSNOpaque)) as *mut sDot11fIERSNOpaque));
    }
    if (((*(ar)).WscIEOpaque).present) != 0 {
        (*(pAssocReq)).addIEPresent = (((1 as i32)) as u8);
        convert_wsc_opaque(mac, (((&raw mut (*(pAssocReq)).addIE)) as *mut sSirAddie), (((&raw mut (*(ar)).WscIEOpaque)) as *mut sDot11fIEWscIEOpaque));
    }
    if (((*(ar)).P2PIEOpaque).present) != 0 {
        (*(pAssocReq)).addIEPresent = (((1 as i32)) as u8);
        convert_p2p_opaque(mac, (((&raw mut (*(pAssocReq)).addIE)) as *mut sSirAddie), (((&raw mut (*(ar)).P2PIEOpaque)) as *mut sDot11fIEP2PIEOpaque));
    }
    if (((*(ar)).P2P2IEOpaque).present) != 0 {
        (*(pAssocReq)).addIEPresent = (((1 as i32)) as u8);
        convert_p2p2_opaque(mac, (((&raw mut (*(pAssocReq)).addIE)) as *mut sSirAddie), (((&raw mut (*(ar)).P2P2IEOpaque)) as *mut sDot11fIEP2P2IEOpaque));
    }
    if (((*(ar)).WFDIEOpaque).present) != 0 {
        (*(pAssocReq)).addIEPresent = (((1 as i32)) as u8);
        convert_wfd_opaque(mac, (((&raw mut (*(pAssocReq)).addIE)) as *mut sSirAddie), (((&raw mut (*(ar)).WFDIEOpaque)) as *mut sDot11fIEWFDIEOpaque));
    }
    if (((*(ar)).PowerCaps).present) != 0 {
        (*(pAssocReq)).powerCapabilityPresent = (((1 as i32)) as u8);
        convert_power_caps(mac, (((&raw mut (*(pAssocReq)).powerCapability)) as *mut sSirMacPowerCapabilityIE), (((&raw mut (*(ar)).PowerCaps)) as *mut sDot11fIEPowerCaps));
    }
    if (((*(ar)).SuppChannels).present) != 0 {
        (*(pAssocReq)).supportedChannelsPresent = (((1 as i32)) as u8);
        convert_supp_channels(mac, (((&raw mut (*(pAssocReq)).supportedChannels)) as *mut sSirMacSupportedChannelIE), (((&raw mut (*(ar)).SuppChannels)) as *mut sDot11fIESuppChannels));
    }
    if (((*(ar)).HTCaps).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).HTCaps)) as *mut sDot11fIEHTCaps)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).HTCaps)) as *mut sDot11fIEHTCaps)) as *const core::ffi::c_void), (((60u64)) as u32));
    }
    if (((*(ar)).WMMInfoStation).present) != 0 {
        (*(pAssocReq)).wmeInfoPresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).WMMInfoStation)) as *mut sDot11fIEWMMInfoStation)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).WMMInfoStation)) as *mut sDot11fIEWMMInfoStation)) as *const core::ffi::c_void), (((3u64)) as u32));
    }
    if (((*(ar)).WMMCaps).present) != 0 {
        (*(pAssocReq)).wsmCapablePresent = (((1 as i32)) as u8);
    }
    if (!(((*(pAssocReq)).ssidPresent) != 0)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Received Assoc without SSID IE\0".as_ptr()) as *const u8));
        __qdf_mem_free(((ar) as *mut core::ffi::c_void));
        return (((1 as i32)) as u32);
    }
    if (((!(((*(pAssocReq)).suppRatesPresent) != 0))) && ((!(((*(pAssocReq)).extendedRatesPresent) != 0)))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Received Assoc without supp rate IE\0".as_ptr()) as *const u8));
        __qdf_mem_free(((ar) as *mut core::ffi::c_void));
        return (((18 as i32)) as u32);
    }
    if (((*(ar)).VHTCaps).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (((16u64)) as u32));
        lim_log_vht_cap(mac, (((&raw mut (*(pAssocReq)).VHTCaps)) as *mut sDot11fIEVHTCaps));
    }
    if (((*(ar)).OperatingMode).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).operMode)) as *mut sDot11fIEOperatingMode)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).OperatingMode)) as *mut sDot11fIEOperatingMode)) as *const core::ffi::c_void), (((2u64)) as u32));
        lim_log_operating_mode(mac, (((&raw mut (*(pAssocReq)).operMode)) as *mut sDot11fIEOperatingMode));
    }
    if (((*(ar)).ExtCap).present) != 0 {
        let mut ext_cap: *mut s_ext_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut s_ext_cap);
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).ExtCap)) as *mut sDot11fIEExtCap)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).ExtCap)) as *mut sDot11fIEExtCap)) as *const core::ffi::c_void), (((257u64)) as u32));
        ext_cap = (((((&raw mut ((*(pAssocReq)).ExtCap).bytes)) as *mut [u8; 255])) as *mut s_ext_cap);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"timingMeas: %d, finetimingMeas Init: %d, Resp: %d\0".as_ptr()) as *const u8), ((s_ext_cap::__bf_get_timing_meas(((ext_cap) as *const s_ext_cap))) as i32), ((s_ext_cap::__bf_get_fine_time_meas_initiator(((ext_cap) as *const s_ext_cap))) as i32), ((s_ext_cap::__bf_get_fine_time_meas_responder(((ext_cap) as *const s_ext_cap))) as i32));
    }
    if (((*(ar)).SuppOperatingClasses).present) != 0 {
        let mut num_classes: u8 = ((*(ar)).SuppOperatingClasses).num_classes;
        if ((((num_classes) as u64)) > ((32u64))) {
            num_classes = (((32u64)) as u8);
        }
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).supp_operating_classes)) as *mut sDot11fIESuppOperatingClasses)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).SuppOperatingClasses)) as *mut sDot11fIESuppOperatingClasses)) as *const core::ffi::c_void), (((34u64)) as u32));
    }
    ((*(pAssocReq)).vendor_vht_ie).present = ((*(ar)).vendor_vht_ie).present;
    if (((*(ar)).vendor_vht_ie).present) != 0 {
        ((*(pAssocReq)).vendor_vht_ie).sub_type = ((*(ar)).vendor_vht_ie).sub_type;
        if ((((*(ar)).vendor_vht_ie).VHTCaps).present) != 0 {
            qdf_mem_copy((((((&raw mut ((*(pAssocReq)).vendor_vht_ie).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *mut core::ffi::c_void), (((((&raw mut ((*(ar)).vendor_vht_ie).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (((16u64)) as u32));
            lim_log_vht_cap(mac, (((&raw mut (*(pAssocReq)).VHTCaps)) as *mut sDot11fIEVHTCaps));
        }
    }
    if (((*(ar)).qcn_ie).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).qcn_ie)) as *mut sDot11fIEqcn_ie)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).qcn_ie)) as *mut sDot11fIEqcn_ie)) as *const core::ffi::c_void), (((44u64)) as u32));
    }
    if (((*(ar)).bss_max_idle_period).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).bss_max_idle_period)) as *mut sDot11fIEbss_max_idle_period)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).bss_max_idle_period)) as *mut sDot11fIEbss_max_idle_period)) as *const core::ffi::c_void), (((6u64)) as u32));
    }
    if (((*(ar)).he_cap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).he_cap)) as *mut sDot11fIEhe_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).he_cap)) as *mut sDot11fIEhe_cap)) as *const core::ffi::c_void), (((60u64)) as u32));
    }
    if (((*(ar)).he_6ghz_band_cap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).he_6ghz_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).he_6ghz_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap)) as *const core::ffi::c_void), (((4u64)) as u32));
    }
    sir_convert_assoc_req_frame2_eht_struct(ar, pAssocReq);
    fils_convert_assoc_req_frame2_struct(ar, pAssocReq);
    sir_convert_assoc_req_frame2_mlo_struct(pFrame, nFrame, ar, pAssocReq);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"ht %d vht %d opmode %d vendor vht %d he %d he 6ghband %d eht %d\0".as_ptr()) as *const u8), ((((*(ar)).HTCaps).present) as i32), ((((*(ar)).VHTCaps).present) as i32), ((((*(ar)).OperatingMode).present) as i32), (((((*(ar)).vendor_vht_ie).VHTCaps).present) as i32), ((((*(ar)).he_cap).present) as i32), ((((*(ar)).he_6ghz_band_cap).present) as i32), ((((*(ar)).eht_cap).present) as i32));
    __qdf_mem_free(((ar) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 3974
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dot11f_parse_assoc_response(mut mac_ctx: *mut mac_context, mut p_buf: *mut u8, mut n_buf: u32, mut p_frm: *mut sDot11fAssocResponse, mut append_ie: bool) -> u32 {
    let mut status: u32 = dot11f_unpack_assoc_response(((mac_ctx) as *mut core::ffi::c_void), p_buf, n_buf, p_frm, append_ie);
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse an Association Response (0x%08x, %d bytes):\0".as_ptr()) as *const u8), ((b"dot11f_parse_assoc_response\0".as_ptr()) as *const u8), status, n_buf);
        qdf_trace_hex_dump((((53 as i32)) as u32), (((2 as i32)) as u32), ((p_buf) as *mut core::ffi::c_void), ((n_buf) as i32));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 4001
unsafe extern "C" fn fils_convert_assoc_rsp_frame2_struct(mut ar: *mut sDot11fAssocResponse, mut pAssocRsp: *mut sSirAssocRsp) {
    if (((*(ar)).fils_session).present) != 0 {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"fils session IE present\0".as_ptr()) as *const u8));
        ((*(pAssocRsp)).fils_session).present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut ((*(pAssocRsp)).fils_session).session)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(ar)).fils_session).session)) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u32));
    }
    if (((*(ar)).fils_key_confirmation).present) != 0 {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"fils key conf IE present\0".as_ptr()) as *const u8));
        ((*(pAssocRsp)).fils_key_auth).num_key_auth = ((*(ar)).fils_key_confirmation).num_key_auth;
        qdf_mem_copy((((((&raw mut ((*(pAssocRsp)).fils_key_auth).key_auth)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(ar)).fils_key_confirmation).key_auth)) as *mut u8)) as *const core::ffi::c_void), ((((*(pAssocRsp)).fils_key_auth).num_key_auth) as u32));
    }
    if (((*(ar)).fils_kde).present) != 0 {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"fils kde IE present %d\0".as_ptr()) as *const u8), ((((*(ar)).fils_kde).num_kde_list) as i32));
        ((*(pAssocRsp)).fils_kde).num_kde_list = ((*(ar)).fils_kde).num_kde_list;
        qdf_mem_copy((((((&raw mut ((*(pAssocRsp)).fils_kde).key_rsc)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(ar)).fils_kde).key_rsc)) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u32));
        qdf_mem_copy((((((&raw mut ((*(pAssocRsp)).fils_kde).kde_list)) as *mut [u8; 255])) as *mut core::ffi::c_void), (((((&raw mut ((*(ar)).fils_kde).kde_list)) as *mut [u8; 255])) as *const core::ffi::c_void), ((((*(pAssocRsp)).fils_kde).num_kde_list) as u32));
    }
    if (((*(ar)).fils_hlp_container).present) != 0 {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"FILS HLP container IE present\0".as_ptr()) as *const u8));
        sir_copy_mac_addr((((&raw mut ((*(pAssocRsp)).dst_mac).bytes)) as *mut u8), (((&raw mut ((*(ar)).fils_hlp_container).dest_mac)) as *mut u8));
        sir_copy_mac_addr((((&raw mut ((*(pAssocRsp)).src_mac).bytes)) as *mut u8), (((&raw mut ((*(ar)).fils_hlp_container).src_mac)) as *mut u8));
        (*(pAssocRsp)).hlp_data_len = ((((*(ar)).fils_hlp_container).num_hlp_packet) as u16);
        qdf_mem_copy((((((&raw mut (*(pAssocRsp)).hlp_data)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(ar)).fils_hlp_container).hlp_packet)) as *mut u8)) as *const core::ffi::c_void), (((*(pAssocRsp)).hlp_data_len) as u32));
        if (((*(ar)).fragment_ie).present) != 0 {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"FILS fragment ie present\0".as_ptr()) as *const u8));
            qdf_mem_copy(((((((&raw mut (*(pAssocRsp)).hlp_data)) as *mut u8)).wrapping_offset(((((*(pAssocRsp)).hlp_data_len) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut ((*(ar)).fragment_ie).data)) as *mut u8)) as *const core::ffi::c_void), ((((*(ar)).fragment_ie).num_data) as u32));
            { let __lp = ((&raw mut (*(pAssocRsp)).hlp_data_len)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((((((*(ar)).fragment_ie).num_data) as i32)) as u16)); *__lp = __nv; __nv };
        }
    }
}

// source line 4112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_parse_ftie_sha384(mut frame: *mut u8, mut frame_len: u32, mut assoc_rsp: *mut sSirAssocRsp) -> u32 {
    let mut ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ie_end: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut pos: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ie_len: u8 = 0 as u8;
    let mut remaining_ie_len: u8 = 0 as u8;
    let mut ft_subelem: *mut wlan_sha384_ftinfo_subelem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_sha384_ftinfo_subelem);
    ie = wlan_get_ie_ptr_from_eid((((55 as i32)) as u8), ((frame) as *const u8), ((frame_len) as i32));
    if (!(!(ie).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FT IE not present\0".as_ptr()) as *const u8), ((b"wlan_parse_ftie_sha384\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(((*(ie).wrapping_offset(((1 as i32)) as isize))) != 0)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FT IE length is zero\0".as_ptr()) as *const u8), ((b"wlan_parse_ftie_sha384\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ie_len = (*(ie).wrapping_offset(((1 as i32)) as isize));
    if ((((ie_len) as u64)) < ((90u64))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid FTIE len:%d\0".as_ptr()) as *const u8), ((b"wlan_parse_ftie_sha384\0".as_ptr()) as *const u8), ((ie_len) as i32));
        return (((16 as i32)) as u32);
    }
    remaining_ie_len = ie_len;
    pos = (ie).wrapping_offset(((2 as i32)) as isize);
    qdf_mem_copy((((((&raw mut (*(assoc_rsp)).sha384_ft_info)) as *mut wlan_sha384_ftinfo)) as *mut core::ffi::c_void), ((pos) as *const core::ffi::c_void), (((90u64)) as u32));
    ie_end = (ie).wrapping_offset((((ie_len) as i32)) as isize);
    { let __old = pos; let __nv = __old.wrapping_offset(((90u64)) as isize); pos = __nv; __nv };
    { let __old = remaining_ie_len; let __nv = __old.wrapping_sub((((90u64)) as u8)); remaining_ie_len = __nv; __nv };
    ft_subelem = (((&raw mut (*(assoc_rsp)).sha384_ft_subelem)) as *mut wlan_sha384_ftinfo_subelem);
    qdf_mem_zero(((ft_subelem) as *mut core::ffi::c_void), (((88u64)) as u32));
    '__kf_loop_1: while ((((((((ie_end) as usize as isize).wrapping_sub((pos) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) >= ((((2 as i32)) as i64))) {
        let mut id: u8 = 0 as u8;
        let mut len: u8 = 0 as u8;
        id = (*({ let __old = pos; let __nv = (__old).wrapping_offset(1); pos = __nv; __old }));
        len = (*({ let __old = pos; let __nv = (__old).wrapping_offset(1); pos = __nv; __old }));
        if ((((((len) as i32)) < ((1 as i32)))) || (((((remaining_ie_len) as i32)) < (((((len) as i32)).wrapping_add((2 as i32))))))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid FT subelem length\0".as_ptr()) as *const u8), ((b"wlan_parse_ftie_sha384\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        { let __old = remaining_ie_len; let __nv = __old.wrapping_sub(((((((len) as i32)).wrapping_add((2 as i32)))) as u8)); remaining_ie_len = __nv; __nv };
        match ((((id) as i32)) as i128) {
            1 => '__kf_sw_2: {
                if ((((len) as i32)) != ((6 as i32))) {
                    qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid R1KH-ID length: %d\0".as_ptr()) as *const u8), ((b"wlan_parse_ftie_sha384\0".as_ptr()) as *const u8), ((len) as i32));
                    return (((16 as i32)) as u32);
                }
                ((*(ft_subelem)).r1kh_id).present = (((1 as i32)) as u8);
                qdf_mem_copy((((((&raw mut ((*(ft_subelem)).r1kh_id).PMK_R1_ID)) as *mut u8)) as *mut core::ffi::c_void), ((pos) as *const core::ffi::c_void), (((6 as i32)) as u32));
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                if !((*(ft_subelem)).gtk).is_null() {
                    qdf_mem_zero((((*(ft_subelem)).gtk) as *mut core::ffi::c_void), (((*(ft_subelem)).gtk_len) as u32));
                    (*(ft_subelem)).gtk_len = (0 as u8);
                    __qdf_mem_free((((*(ft_subelem)).gtk) as *mut core::ffi::c_void));
                }
                (*(ft_subelem)).gtk = ((__qdf_mem_malloc(((len) as u64), ((b"wlan_parse_ftie_sha384\0".as_ptr()) as *const u8), (((4181 as i32)) as u32))) as *mut u8);
                if (!(!((*(ft_subelem)).gtk).is_null())) {
                    return (((2 as i32)) as u32);
                }
                qdf_mem_copy((((*(ft_subelem)).gtk) as *mut core::ffi::c_void), ((pos) as *const core::ffi::c_void), ((len) as u32));
                (*(ft_subelem)).gtk_len = len;
                break '__kf_sw_2;
            },
            3 => '__kf_sw_2: {
                if ((((((len) as i32)) < ((1 as i32)))) || (((((len) as i32)) > ((48 as i32))))) {
                    qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid R0KH-ID length: %d\0".as_ptr()) as *const u8), ((b"wlan_parse_ftie_sha384\0".as_ptr()) as *const u8), ((len) as i32));
                    return (((16 as i32)) as u32);
                }
                ((*(ft_subelem)).r0kh_id).present = (((1 as i32)) as u8);
                ((*(ft_subelem)).r0kh_id).num_PMK_R0_ID = len;
                qdf_mem_copy((((((&raw mut ((*(ft_subelem)).r0kh_id).PMK_R0_ID)) as *mut u8)) as *mut core::ffi::c_void), ((pos) as *const core::ffi::c_void), ((len) as u32));
                break '__kf_sw_2;
            },
            4 => '__kf_sw_2: {
                if !((*(ft_subelem)).igtk).is_null() {
                    qdf_mem_zero((((*(ft_subelem)).igtk) as *mut core::ffi::c_void), (((*(ft_subelem)).igtk_len) as u32));
                    (*(ft_subelem)).igtk_len = (0 as u8);
                    __qdf_mem_free((((*(ft_subelem)).igtk) as *mut core::ffi::c_void));
                }
                (*(ft_subelem)).igtk = ((__qdf_mem_malloc(((len) as u64), ((b"wlan_parse_ftie_sha384\0".as_ptr()) as *const u8), (((4206 as i32)) as u32))) as *mut u8);
                if (!(!((*(ft_subelem)).igtk).is_null())) {
                    return (((2 as i32)) as u32);
                }
                qdf_mem_copy((((*(ft_subelem)).igtk) as *mut core::ffi::c_void), ((pos) as *const core::ffi::c_void), ((len) as u32));
                (*(ft_subelem)).igtk_len = len;
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Unknown subelem id %d len:%d\0".as_ptr()) as *const u8), ((id) as i32), ((len) as i32));
                break '__kf_sw_2;
            },
        }
        { let __old = pos; let __nv = __old.wrapping_offset((((len) as i32)) as isize); pos = __nv; __nv };
    }
    return (0 as u32);
}

// source line 4224
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_parse_wmm_params(mut frame: *const u8, mut frame_len: u32, mut wmm_params: *mut sDot11fIEWMMParams) -> u32 {
    let mut ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: u32 = 0 as u32;
    ie = wlan_get_vendor_ie_ptr_from_oui(((b"\x00P\xef\xbf\xbd\x02\x01\0".as_ptr()) as *const u8), (((5 as i32)) as u8), frame, ((frame_len) as u16));
    if (!(!(ie).is_null())) {
        return (((4 as i32)) as u32);
    }
    ret = dot11f_unpack_ie_wmm_params((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((((ie) as *mut u8)).wrapping_offset(((2 as i32)) as isize)).wrapping_offset(((5 as i32)) as isize), (((((((*(ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_sub((5 as i32)))) as u8), wmm_params, ((0 as i32)) != 0);
    if ((ret) == ((0 as u32))) {
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

// source line 4249
unsafe extern "C" fn sir_convert_assoc_resp_frame2_eht_struct(mut ar: *mut sDot11fAssocResponse, mut p_assoc_rsp: *mut sSirAssocRsp) {
    if (((*(ar)).eht_cap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(p_assoc_rsp)).eht_cap)) as *mut sDot11fIEeht_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).eht_cap)) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (((92u64)) as u32));
    }
    if (((*(ar)).eht_op).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(p_assoc_rsp)).eht_op)) as *mut sDot11fIEeht_op)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).eht_op)) as *mut sDot11fIEeht_op)) as *const core::ffi::c_void), (((12u64)) as u32));
    }
}

// source line 4270
unsafe extern "C" fn sir_copy_assoc_rsp_partner_info_to_session(mut session_entry: *mut pe_session, mut partner_info: *mut mlo_partner_info) -> u32 {
    let mut ml_partner_info: *mut mlo_partner_info = (((&raw mut (*(session_entry)).ml_partner_info)) as *mut mlo_partner_info);
    qdf_mem_zero(((ml_partner_info) as *mut core::ffi::c_void), (((176u64)) as u32));
    if ((*(partner_info)).num_partner_links) != 0 {
        qdf_mem_copy(((ml_partner_info) as *mut core::ffi::c_void), ((partner_info) as *const core::ffi::c_void), (((176u64)) as u32));
    }
    return (0 as u32);
}

// source line 4286
unsafe extern "C" fn sir_convert_assoc_resp_frame2_mlo_struct(mut mac: *mut mac_context, mut frame: *mut u8, mut frame_len: u32, mut session_entry: *mut pe_session, mut ar: *mut sDot11fAssocResponse, mut p_assoc_rsp: *mut sSirAssocRsp) -> u32 {
    let mut ml_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ml_ie_total_len: u64 = 0 as u64;
    let mut ml_ie_info: *mut wlan_mlo_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_ie);
    let mut link_id_found: bool = false;
    let mut link_id: u8 = 0 as u8;
    let mut eml_cap_found: bool = false;
    let mut msd_cap_found: bool = false;
    let mut eml_cap: u16 = 0 as u16;
    let mut msd_cap: u16 = 0 as u16;
    let mut mld_mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: u32 = (0 as u32);
    let mut partner_info: mlo_partner_info = core::mem::zeroed::<mlo_partner_info>();
    if (!((((*(ar)).mlo_ie).present) != 0)) {
        return status;
    }
    status = util_find_mlie((frame).wrapping_offset(((6 as i32)) as isize), ((((frame_len).wrapping_sub((((6 as i32)) as u32)))) as u64), (((&raw mut (ml_ie))) as *mut *mut u8), (((&raw mut (ml_ie_total_len))) as *mut u64));
    if (((0 as u32)) != (status)) {
        return status;
    }
    ml_ie_info = (((&raw mut ((*(p_assoc_rsp)).mlo_ie).mlo_ie)) as *mut wlan_mlo_ie);
    util_get_bvmlie_persta_partner_info(ml_ie, ml_ie_total_len, (((&raw mut (partner_info))) as *mut mlo_partner_info), (((1 as i32)) as u8));
    if (((((((((((*(p_assoc_rsp)).status_code) as i32)) == ((0 as i32)))) && ((!(wlan_vdev_mlme_is_mlo_link_vdev((*(session_entry)).vdev)))))) && ((((((*(session_entry)).ml_partner_info).num_partner_links) as i32)) != 0))) && ((!(wlan_cm_is_roam_sync_in_progress((*(mac)).psoc, pe_session::__fld_get_vdev_id(((session_entry) as *const pe_session))))))) {
        mlo_mgr_validate_connection_partner_links((*(session_entry)).vdev, (((&raw mut (partner_info))) as *mut mlo_partner_info));
        sir_copy_assoc_rsp_partner_info_to_session(session_entry, (((&raw mut (partner_info))) as *mut mlo_partner_info));
    }
    util_get_bvmlie_mldmacaddr(ml_ie, ml_ie_total_len, (((&raw mut (mld_mac_addr))) as *mut qdf_mac_addr));
    qdf_mem_copy((((((&raw mut (*(ml_ie_info)).mld_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (mld_mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    util_get_mlie_common_info_len(ml_ie, ml_ie_total_len, (((&raw mut (*(ml_ie_info)).common_info_length)) as *mut u8));
    util_get_bvmlie_primary_linkid(ml_ie, ml_ie_total_len, (((&raw mut (link_id_found))) as *mut bool), (((&raw mut (link_id))) as *mut u8));
    util_get_bvmlie_msd_cap(ml_ie, ml_ie_total_len, (((&raw mut (msd_cap_found))) as *mut bool), (((&raw mut (msd_cap))) as *mut u16));
    if msd_cap_found {
        wlan_mlo_ie::__bf_set_medium_sync_delay_info_present(((ml_ie_info) as *mut wlan_mlo_ie), ((msd_cap_found) as u16));
        medium_sync_delay::__bf_set_medium_sync_duration((((&raw mut (*(ml_ie_info)).medium_sync_delay_info)) as *mut medium_sync_delay), ((((((msd_cap) as i32)) & ((255 as i32)))) as u16));
        medium_sync_delay::__bf_set_medium_sync_ofdm_ed_thresh((((&raw mut (*(ml_ie_info)).medium_sync_delay_info)) as *mut medium_sync_delay), ((((((((msd_cap) as i32)) >> (((8 as i32)) as u32))) & ((15 as i32)))) as u16));
        medium_sync_delay::__bf_set_medium_sync_max_txop_num((((&raw mut (*(ml_ie_info)).medium_sync_delay_info)) as *mut medium_sync_delay), ((((((((msd_cap) as i32)) >> (((12 as i32)) as u32))) & ((15 as i32)))) as u16));
    }
    util_get_bvmlie_eml_cap(ml_ie, ml_ie_total_len, (((&raw mut (eml_cap_found))) as *mut bool), (((&raw mut (eml_cap))) as *mut u16));
    if eml_cap_found {
        wlan_mlo_ie::__bf_set_eml_capab_present(((ml_ie_info) as *mut wlan_mlo_ie), ((eml_cap_found) as u16));
        eml_capabilities::__bf_set_emlsr_support((((&raw mut (*(ml_ie_info)).eml_capabilities_info)) as *mut eml_capabilities), ((((((eml_cap) as i32)) & ((1 as i32)))) as u16));
        eml_capabilities::__bf_set_transition_timeout((((&raw mut (*(ml_ie_info)).eml_capabilities_info)) as *mut eml_capabilities), ((((((((eml_cap) as i32)) >> (((11 as i32)) as u32))) & ((15 as i32)))) as u16));
    }
    (*(ml_ie_info)).num_sta_profile = ((((*(session_entry)).ml_partner_info).num_partner_links) as u16);
    wlan_mlo_ie::__bf_set_link_id_info_present(((ml_ie_info) as *mut wlan_mlo_ie), ((link_id_found) as u16));
    (*(ml_ie_info)).link_id = link_id;
    __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev:%d Partner link count: %d, Link id: %d, MLD mac addr: %pM\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((session_entry) as *const pe_session))) as i32), (((*(ml_ie_info)).num_sta_profile) as i32), (((*(ml_ie_info)).link_id) as i32), (((&raw mut (*(ml_ie_info)).mld_mac_addr)) as *mut u8));
    return status;
}

// source line 4390
unsafe extern "C" fn sir_convert_assoc_resp_frame2_t2lm_struct(mut mac: *mut mac_context, mut frame: *mut u8, mut frame_len: u32, mut session_entry: *mut pe_session, mut ar: *mut sDot11fAssocResponse, mut p_assoc_rsp: *mut sSirAssocRsp) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut t2lm_ctx: *mut wlan_t2lm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_context);
    let mut ie: [u8; 258] = core::mem::zeroed::<[u8; 258]>();
    let mut t2lm: wlan_t2lm_info = core::mem::zeroed::<wlan_t2lm_info>();
    let mut i: u8 = 0 as u8;
    t2lm_ctx = (((&raw mut (*(p_assoc_rsp)).t2lm_ctx)) as *mut wlan_t2lm_context);
    qdf_mem_zero((((((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((52u64)) as u32));
    (((*(t2lm_ctx)).established_t2lm).t2lm).direction = (((4 as i32)) as u32);
    qdf_mem_zero((((((&raw mut ((*(t2lm_ctx)).upcoming_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((52u64)) as u32));
    (((*(t2lm_ctx)).upcoming_t2lm).t2lm).direction = (((4 as i32)) as u32);
    if (!(((*(ar)).num_t2lm_ie) != 0)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"T2LM IEs not present\0".as_ptr()) as *const u8));
        return status;
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Number of T2LM IEs in assoc resp %d\0".as_ptr()) as *const u8), (((*(ar)).num_t2lm_ie) as i32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(ar)).num_t2lm_ie) as i32)))) { break '__kf_loop_1; }
            qdf_mem_zero((((((((((&raw mut (ie))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((258 as i32)) as u32));
            qdf_mem_zero((((((&raw mut (t2lm))) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((52u64)) as u32));
            (*((((&raw mut (ie))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((255 as i32)) as u8);
            (*((((&raw mut (ie))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((((*((((&raw mut (*(ar)).t2lm_ie)) as *mut sDot11fIEt2lm_ie)).wrapping_offset((i) as isize))).num_data) as i32)).wrapping_add((1 as i32)))) as u8);
            (*((((&raw mut (ie))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((109 as i32)) as u8);
            qdf_mem_copy((((((((((&raw mut (ie))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*((((&raw mut (*(ar)).t2lm_ie)) as *mut sDot11fIEt2lm_ie)).wrapping_offset((i) as isize))).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((((*((((&raw mut (*(ar)).t2lm_ie)) as *mut sDot11fIEt2lm_ie)).wrapping_offset((i) as isize))).num_data) as u32));
            qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), (((((((((&raw mut (ie))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((((((*((((&raw mut (*(ar)).t2lm_ie)) as *mut sDot11fIEt2lm_ie)).wrapping_offset((i) as isize))).num_data) as i32)).wrapping_add((3 as i32))));
            if (((((((*((((&raw mut (ie))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) > ((258 as i32))) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Invalid T2LM IE length\0".as_ptr()) as *const u8));
                return (((27 as i32)) as u32);
            }
            status = wlan_mlo_parse_t2lm_info((((((((&raw mut (ie))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((&raw mut (t2lm))) as *mut wlan_t2lm_info));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Parse T2LM IE fail\0".as_ptr()) as *const u8));
                return status;
            }
            if (((!((t2lm).mapping_switch_time_present))) && (((((t2lm).expected_duration_present) as i32)) != 0)) {
                qdf_mem_copy((((((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((((&raw mut (t2lm))) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Parse established T2LM IE success\0".as_ptr()) as *const u8));
            } else {
                if (t2lm).mapping_switch_time_present {
                    qdf_mem_copy((((((&raw mut ((*(t2lm_ctx)).upcoming_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((((&raw mut (t2lm))) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"Parse upcoming T2LM IE success\0".as_ptr()) as *const u8));
                }
            }
            __qdf_trace_noop((((53 as i32)) as u32), ((b"Parse T2LM IE success\0".as_ptr()) as *const u8));
        }
    }
    return status;
}

// source line 4480
unsafe extern "C" fn sir_convert_assoc_resp_frame2_sr(mut pAssocRsp: *mut sSirAssocRsp, mut ar: *mut sDot11fAssocResponse) {
    if (((*(ar)).spatial_reuse).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocRsp)).srp_ie)) as *mut sDot11fIEspatial_reuse)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).spatial_reuse)) as *mut sDot11fIEspatial_reuse)) as *const core::ffi::c_void), (((21u64)) as u32));
    }
}

// source line 4495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sir_convert_assoc_resp_frame2_struct(mut mac: *mut mac_context, mut session_entry: *mut pe_session, mut frame: *mut u8, mut frame_len: u32, mut pAssocRsp: *mut sSirAssocRsp) -> u32 {
    let mut ar: *mut sDot11fAssocResponse = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fAssocResponse);
    let mut auth_type: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut ie_len: u32 = 0 as u32;
    let mut qdf_status: u32 = 0 as u32;
    let mut cnt: u8 = (0 as u8);
    let mut sha384_akm: bool = false;
    let mut ie_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut status_code: u16 = 0 as u16;
    ar = ((__qdf_mem_malloc((5120u64), ((b"sir_convert_assoc_resp_frame2_struct\0".as_ptr()) as *const u8), (((4509 as i32)) as u32))) as *mut sDot11fAssocResponse);
    if (!(!(ar).is_null())) {
        return (((16 as i32)) as u32);
    }
    status_code = sir_read_u16((frame).wrapping_offset(((2 as i32)) as isize));
    if (((((lim_is_fils_connection(session_entry)) as i32)) != 0) && ((((status_code) as i32)) != 0)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"FILS: assoc reject Status code:%d\0".as_ptr()) as *const u8), ((status_code) as i32));
    }
    if (((((lim_is_fils_connection(session_entry)) as i32)) != 0) && ((!((status_code) != 0)))) {
        status = aead_decrypt_assoc_rsp(mac, session_entry, ar, frame, (((&raw mut (frame_len))) as *mut u32));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FILS assoc rsp AEAD decrypt fails\0".as_ptr()) as *const u8), ((b"sir_convert_assoc_resp_frame2_struct\0".as_ptr()) as *const u8));
            __qdf_mem_free(((ar) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
    }
    status = dot11f_parse_assoc_response(mac, frame, frame_len, ar, ((0 as i32)) != 0);
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((ar) as *mut core::ffi::c_void));
        return status;
    }
    sSirMacCapabilityInfo::__bf_set_ess((((&raw mut (*(pAssocRsp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_ess((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_ibss((((&raw mut (*(pAssocRsp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_ibss((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_cfPollable((((&raw mut (*(pAssocRsp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_cfPollable((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_cfPollReq((((&raw mut (*(pAssocRsp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_cfPollReq((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_privacy((((&raw mut (*(pAssocRsp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_privacy((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_shortPreamble((((&raw mut (*(pAssocRsp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_shortPreamble((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_criticalUpdateFlag((((&raw mut (*(pAssocRsp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_criticalUpdateFlag((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_channelAgility((((&raw mut (*(pAssocRsp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_channelAgility((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_spectrumMgt((((&raw mut (*(pAssocRsp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_spectrumMgt((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_qos((((&raw mut (*(pAssocRsp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_qos((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_shortSlotTime((((&raw mut (*(pAssocRsp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_shortSlotTime((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_apsd((((&raw mut (*(pAssocRsp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_apsd((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_rrm((((&raw mut (*(pAssocRsp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_rrm((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_dsssOfdm((((&raw mut (*(pAssocRsp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_dsssOfdm((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_delayedBA((((&raw mut (*(pAssocRsp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_delayedBA((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_immediateBA((((&raw mut (*(pAssocRsp)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_immediateBA((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    (*(pAssocRsp)).status_code = ((*(ar)).Status).status;
    (*(pAssocRsp)).aid = ((*(ar)).AID).associd;
    if (((*(ar)).TimeoutInterval).present) != 0 {
        ((*(pAssocRsp)).TimeoutInterval).present = (((1 as i32)) as u8);
        ((*(pAssocRsp)).TimeoutInterval).timeoutType = ((*(ar)).TimeoutInterval).timeoutType;
        ((*(pAssocRsp)).TimeoutInterval).timeoutValue = ((*(ar)).TimeoutInterval).timeoutValue;
    }
    if (!((((*(ar)).SuppRates).present) != 0)) {
        (*(pAssocRsp)).suppRatesPresent = (0 as u8);
        __qdf_trace_noop_ret((((53 as i32)) as u32), ((b"Mandatory IE Supported Rates not present!\0".as_ptr()) as *const u8));
    } else {
        (*(pAssocRsp)).suppRatesPresent = (((1 as i32)) as u8);
        convert_supp_rates(mac, (((&raw mut (*(pAssocRsp)).supportedRates)) as *mut sSirMacRateSet), (((&raw mut (*(ar)).SuppRates)) as *mut sDot11fIESuppRates));
    }
    if (((*(ar)).ExtSuppRates).present) != 0 {
        (*(pAssocRsp)).extendedRatesPresent = (((1 as i32)) as u8);
        convert_ext_supp_rates(mac, (((&raw mut (*(pAssocRsp)).extendedRates)) as *mut sSirMacRateSet), (((&raw mut (*(ar)).ExtSuppRates)) as *mut sDot11fIEExtSuppRates));
    }
    if (((*(ar)).EDCAParamSet).present) != 0 {
        (*(pAssocRsp)).edcaPresent = (((1 as i32)) as u8);
        convert_edca_param(mac, (((&raw mut (*(pAssocRsp)).edca)) as *mut sSirMacEdcaParamSetIE), (((&raw mut (*(ar)).EDCAParamSet)) as *mut sDot11fIEEDCAParamSet));
    }
    if (((*(ar)).WMMParams).present) != 0 {
        (*(pAssocRsp)).wmeEdcaPresent = (((1 as i32)) as u8);
        convert_wmm_params(mac, (((&raw mut (*(pAssocRsp)).edca)) as *mut sSirMacEdcaParamSetIE), (((&raw mut (*(ar)).WMMParams)) as *mut sDot11fIEWMMParams));
    }
    if (((*(ar)).HTCaps).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocRsp)).HTCaps)) as *mut sDot11fIEHTCaps)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).HTCaps)) as *mut sDot11fIEHTCaps)) as *const core::ffi::c_void), (((60u64)) as u32));
    }
    if (((*(ar)).HTInfo).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocRsp)).HTInfo)) as *mut sDot11fIEHTInfo)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).HTInfo)) as *mut sDot11fIEHTInfo)) as *const core::ffi::c_void), (((58u64)) as u32));
    }
    if (((*(ar)).RRMEnabledCap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocRsp)).rrm_caps)) as *mut sDot11fIERRMEnabledCap)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).RRMEnabledCap)) as *mut sDot11fIERRMEnabledCap)) as *const core::ffi::c_void), (((6u64)) as u32));
    }
    if (((*(ar)).MobilityDomain).present) != 0 {
        (*(pAssocRsp)).mdiePresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((((((&raw mut (*(pAssocRsp)).mdie)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut ((*(ar)).MobilityDomain).MDID)) as *mut u16)) as *mut u8)) as *const core::ffi::c_void), (((2u64)) as u32));
        (*((((&raw mut (*(pAssocRsp)).mdie)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((sDot11fIEMobilityDomain::__bf_get_overDSCap((((&raw mut (*(ar)).MobilityDomain)) as *const sDot11fIEMobilityDomain))) as i32)) | (((((sDot11fIEMobilityDomain::__bf_get_resourceReqCap((((&raw mut (*(ar)).MobilityDomain)) as *const sDot11fIEMobilityDomain))) as i32)) << (((1 as i32)) as u32))))) as u8);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"new mdie=%02x%02x%02x\0".as_ptr()) as *const u8), (((*((((&raw mut (*(pAssocRsp)).mdie)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32), (((*((((&raw mut (*(pAssocRsp)).mdie)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32), (((*((((&raw mut (*(pAssocRsp)).mdie)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32));
    }
    auth_type = (*(session_entry)).connected_akm;
    sha384_akm = lim_is_sha384_akm(auth_type);
    ie_ptr = (frame).wrapping_offset(((6 as i32)) as isize);
    ie_len = ((frame_len).wrapping_sub((((6 as i32)) as u32)));
    if sha384_akm {
        qdf_status = wlan_parse_ftie_sha384(ie_ptr, ie_len, pAssocRsp);
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FT IE parsing failed status:%d\0".as_ptr()) as *const u8), ((b"sir_convert_assoc_resp_frame2_struct\0".as_ptr()) as *const u8), status);
        } else {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"FT: R0KH present:%d len:%d R1KH present%d\0".as_ptr()) as *const u8), (((((*(pAssocRsp)).sha384_ft_subelem).r0kh_id).present) as i32), (((((*(pAssocRsp)).sha384_ft_subelem).r0kh_id).num_PMK_R0_ID) as i32), (((((*(pAssocRsp)).sha384_ft_subelem).r1kh_id).present) as i32));
            ((*(ar)).FTInfo).present = (0 as u8);
        }
    } else {
        if (((*(ar)).FTInfo).present) != 0 {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"FT: R0KH present:%d, len:%d R1KH present:%d\0".as_ptr()) as *const u8), (((((*(ar)).FTInfo).R0KH_ID).present) as i32), (((((*(ar)).FTInfo).R0KH_ID).num_PMK_R0_ID) as i32), (((((*(ar)).FTInfo).R1KH_ID).present) as i32));
            (*(pAssocRsp)).ftinfoPresent = (((1 as i32)) as u8);
            qdf_mem_copy((((((&raw mut (*(pAssocRsp)).FTInfo)) as *mut sDot11fIEFTInfo)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).FTInfo)) as *mut sDot11fIEFTInfo)) as *const core::ffi::c_void), (((220u64)) as u32));
        }
    }
    if ((((((*(ar)).num_RICDataDesc) as i32)) != 0) && ((((((*(ar)).num_RICDataDesc) as i32)) <= ((2 as i32))))) {
        {
            cnt = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
                if !(((((cnt) as i32)) < ((((*(ar)).num_RICDataDesc) as i32)))) { break '__kf_loop_1; }
                if (((*((((&raw mut (*(ar)).RICDataDesc)) as *mut sDot11fIERICDataDesc)).wrapping_offset((cnt) as isize))).present) != 0 {
                    qdf_mem_copy((((((((((&raw mut (*(pAssocRsp)).RICData)) as *mut sDot11fIERICDataDesc)).wrapping_offset((cnt) as isize))) as *mut sDot11fIERICDataDesc)) as *mut core::ffi::c_void), (((((((((&raw mut (*(ar)).RICDataDesc)) as *mut sDot11fIERICDataDesc)).wrapping_offset((cnt) as isize))) as *mut sDot11fIERICDataDesc)) as *const core::ffi::c_void), (((636u64)) as u32));
                }
            }
        }
        (*(pAssocRsp)).num_RICData = (((*(ar)).num_RICDataDesc) as u8);
        (*(pAssocRsp)).ricPresent = (((1 as i32)) as u8);
    }
    if ((*(ar)).num_WMMTSPEC) != 0 {
        (*(pAssocRsp)).num_tspecs = (((*(ar)).num_WMMTSPEC) as u8);
        {
            cnt = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
                if !(((((cnt) as i32)) < ((((*(ar)).num_WMMTSPEC) as i32)))) { break '__kf_loop_2; }
                qdf_mem_copy((((((((((&raw mut (*(pAssocRsp)).TSPECInfo)) as *mut sDot11fIEWMMTSPEC)).wrapping_offset((cnt) as isize))) as *mut sDot11fIEWMMTSPEC)) as *mut core::ffi::c_void), (((((((((&raw mut (*(ar)).WMMTSPEC)) as *mut sDot11fIEWMMTSPEC)).wrapping_offset((cnt) as isize))) as *mut sDot11fIEWMMTSPEC)) as *const core::ffi::c_void), (((60u64)) as u32));
            }
        }
        (*(pAssocRsp)).tspecPresent = (((1 as i32)) as u8);
    }
    if (((*(ar)).ESETrafStrmMet).present) != 0 {
        (*(pAssocRsp)).tsmPresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut ((*(pAssocRsp)).tsmIE).tsid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(ar)).ESETrafStrmMet).tsid)) as *mut u8)) as *const core::ffi::c_void), (((4u64)) as u32));
    }
    if (((*(ar)).bss_max_idle_period).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocRsp)).bss_max_idle_period)) as *mut sDot11fIEbss_max_idle_period)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).bss_max_idle_period)) as *mut sDot11fIEbss_max_idle_period)) as *const core::ffi::c_void), (((6u64)) as u32));
    }
    if (((*(ar)).VHTCaps).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocRsp)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (((16u64)) as u32));
        lim_log_vht_cap(mac, (((&raw mut (*(pAssocRsp)).VHTCaps)) as *mut sDot11fIEVHTCaps));
    }
    if (((*(ar)).VHTOperation).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocRsp)).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *const core::ffi::c_void), (((6u64)) as u32));
        lim_log_vht_operation(mac, (((&raw mut (*(pAssocRsp)).VHTOperation)) as *mut sDot11fIEVHTOperation));
    }
    if (((*(ar)).ExtCap).present) != 0 {
        let mut ext_cap: *mut s_ext_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut s_ext_cap);
        qdf_mem_copy((((((&raw mut (*(pAssocRsp)).ExtCap)) as *mut sDot11fIEExtCap)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).ExtCap)) as *mut sDot11fIEExtCap)) as *const core::ffi::c_void), (((257u64)) as u32));
        ext_cap = (((((&raw mut ((*(pAssocRsp)).ExtCap).bytes)) as *mut [u8; 255])) as *mut s_ext_cap);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"timingMeas: %d, finetimingMeas Init: %d, Resp: %d\0".as_ptr()) as *const u8), ((s_ext_cap::__bf_get_timing_meas(((ext_cap) as *const s_ext_cap))) as i32), ((s_ext_cap::__bf_get_fine_time_meas_initiator(((ext_cap) as *const s_ext_cap))) as i32), ((s_ext_cap::__bf_get_fine_time_meas_responder(((ext_cap) as *const s_ext_cap))) as i32));
    }
    if (((*(ar)).OperatingMode).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocRsp)).oper_mode_ntf)) as *mut sDot11fIEOperatingMode)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).OperatingMode)) as *mut sDot11fIEOperatingMode)) as *const core::ffi::c_void), (((2u64)) as u32));
    }
    if (((*(ar)).QosMapSet).present) != 0 {
        ((*(pAssocRsp)).QosMapSet).present = (((1 as i32)) as u8);
        convert_qos_mapset_frame(mac, (((&raw mut (*(pAssocRsp)).QosMapSet)) as *mut qos_map_set), (((&raw mut (*(ar)).QosMapSet)) as *mut sDot11fIEQosMapSet));
        lim_log_qos_map_set(mac, (((&raw mut (*(pAssocRsp)).QosMapSet)) as *mut qos_map_set));
    }
    ((*(pAssocRsp)).vendor_vht_ie).present = ((*(ar)).vendor_vht_ie).present;
    if (((*(ar)).vendor_vht_ie).present) != 0 {
        ((*(pAssocRsp)).vendor_vht_ie).sub_type = ((*(ar)).vendor_vht_ie).sub_type;
    }
    if (((*(ar)).OBSSScanParameters).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocRsp)).obss_scanparams)) as *mut sDot11fIEOBSSScanParameters)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).OBSSScanParameters)) as *mut sDot11fIEOBSSScanParameters)) as *const core::ffi::c_void), (((16u64)) as u32));
    }
    if ((((*(ar)).vendor_vht_ie).VHTCaps).present) != 0 {
        qdf_mem_copy((((((&raw mut ((*(pAssocRsp)).vendor_vht_ie).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *mut core::ffi::c_void), (((((&raw mut ((*(ar)).vendor_vht_ie).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (((16u64)) as u32));
        lim_log_vht_cap(mac, (((&raw mut (*(pAssocRsp)).VHTCaps)) as *mut sDot11fIEVHTCaps));
    }
    if ((((*(ar)).vendor_vht_ie).VHTOperation).present) != 0 {
        qdf_mem_copy((((((&raw mut ((*(pAssocRsp)).vendor_vht_ie).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *mut core::ffi::c_void), (((((&raw mut ((*(ar)).vendor_vht_ie).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *const core::ffi::c_void), (((6u64)) as u32));
        lim_log_vht_operation(mac, (((&raw mut (*(pAssocRsp)).VHTOperation)) as *mut sDot11fIEVHTOperation));
    }
    if (((*(ar)).qcn_ie).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocRsp)).qcn_ie)) as *mut sDot11fIEqcn_ie)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).qcn_ie)) as *mut sDot11fIEqcn_ie)) as *const core::ffi::c_void), (((44u64)) as u32));
    }
    if (((*(ar)).he_cap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocRsp)).he_cap)) as *mut sDot11fIEhe_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).he_cap)) as *mut sDot11fIEhe_cap)) as *const core::ffi::c_void), (((60u64)) as u32));
    }
    if (((*(ar)).he_op).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocRsp)).he_op)) as *mut sDot11fIEhe_op)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).he_op)) as *mut sDot11fIEhe_op)) as *const core::ffi::c_void), (((18u64)) as u32));
    }
    sir_convert_assoc_resp_frame2_sr(pAssocRsp, ar);
    if (((*(ar)).he_6ghz_band_cap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocRsp)).he_6ghz_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).he_6ghz_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap)) as *const core::ffi::c_void), (((4u64)) as u32));
    }
    if (((*(ar)).mu_edca_param_set).present) != 0 {
        (*(pAssocRsp)).mu_edca_present = ((1 as i32)) != 0;
        convert_mu_edca_param(mac, (((&raw mut (*(pAssocRsp)).mu_edca)) as *mut sSirMacEdcaParamSetIE), (((&raw mut (*(ar)).mu_edca_param_set)) as *mut sDot11fIEmu_edca_param_set));
    }
    if (((((((*(ar)).MBO_IE).present) as i32)) != 0) && (((((((*(ar)).MBO_IE).rssi_assoc_rej).present) as i32)) != 0)) {
        qdf_mem_copy((((((&raw mut (*(pAssocRsp)).rssi_assoc_rej)) as *mut sDot11fTLVrssi_assoc_rej)) as *mut core::ffi::c_void), (((((&raw mut ((*(ar)).MBO_IE).rssi_assoc_rej)) as *mut sDot11fTLVrssi_assoc_rej)) as *const core::ffi::c_void), (((3u64)) as u32));
    }
    sir_convert_assoc_resp_frame2_eht_struct(ar, pAssocRsp);
    fils_convert_assoc_rsp_frame2_struct(ar, pAssocRsp);
    sir_convert_assoc_resp_frame2_mlo_struct(mac, frame, frame_len, session_entry, ar, pAssocRsp);
    sir_convert_assoc_resp_frame2_t2lm_struct(mac, frame, frame_len, session_entry, ar, pAssocRsp);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"ht %d vht %d vendor vht: cap %d op %d, he %d he 6ghband %d eht %d eht320 %d, max idle: present %d val %d, he mu edca %d wmm %d qos %d mlo %d\0".as_ptr()) as *const u8), ((((*(ar)).HTCaps).present) as i32), ((((*(ar)).VHTCaps).present) as i32), (((((*(ar)).vendor_vht_ie).VHTCaps).present) as i32), (((((*(ar)).vendor_vht_ie).VHTOperation).present) as i32), ((((*(ar)).he_cap).present) as i32), ((((*(ar)).he_6ghz_band_cap).present) as i32), ((((*(ar)).eht_cap).present) as i32), ((sDot11fIEeht_cap::__bf_get_support_320mhz_6ghz((((&raw mut (*(pAssocRsp)).eht_cap)) as *const sDot11fIEeht_cap))) as i32), ((((*(ar)).bss_max_idle_period).present) as i32), ((((*(pAssocRsp)).bss_max_idle_period).max_idle_period) as i32), ((((*(ar)).mu_edca_param_set).present) as i32), ((((*(ar)).WMMParams).present) as i32), ((((*(ar)).QosMapSet).present) as i32), ((((*(ar)).mlo_ie).present) as i32));
    if (((*(ar)).WMMParams).present) != 0 {
        __print_wmm_params(mac, (((&raw mut (*(ar)).WMMParams)) as *mut sDot11fIEWMMParams));
    }
    __qdf_mem_free(((ar) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 4804
unsafe extern "C" fn sir_convert_reassoc_req_frame2_eht_struct(mut ar: *mut sDot11fReAssocRequest, mut p_assoc_req: *mut sSirAssocReq) {
    if (((*(ar)).eht_cap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(p_assoc_req)).eht_cap)) as *mut sDot11fIEeht_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).eht_cap)) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (((92u64)) as u32));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Received Assoc Req with EHT Capability IE\0".as_ptr()) as *const u8));
        qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (*(p_assoc_req)).eht_cap)) as *mut sDot11fIEeht_cap)) as *mut core::ffi::c_void), (((92u64)) as i32));
    }
}

// source line 4826
unsafe extern "C" fn sir_convert_reassoc_req_frame2_mlo_struct(mut pframe: *mut u8, mut nframe: u32, mut ar: *mut sDot11fReAssocRequest, mut p_assoc_req: *mut sSirAssocReq) -> u32 {
    let mut ml_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ml_ie_total_len: u64 = 0 as u64;
    let mut mld_mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: u32 = 0 as u32;
    let mut eml_cap_found: bool = false;
    let mut eml_cap: u16 = 0 as u16;
    let mut mld_cap_found: bool = false;
    let mut mld_cap: u16 = 0 as u16;
    '__lbl_end: {
        status = (0 as u32);
        eml_cap_found = ((0 as i32)) != 0;
        mld_cap_found = ((0 as i32)) != 0;
        if (!((((*(ar)).mlo_ie).present) != 0)) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"Do not find ml ie\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = util_find_mlie((pframe).wrapping_offset(((10 as i32)) as isize), ((((nframe).wrapping_sub((((4 as i32)) as u32)))) as u64), (((&raw mut (ml_ie))) as *mut *mut u8), (((&raw mut (ml_ie_total_len))) as *mut u64));
        if (((0 as u32)) == (status)) {
            util_get_bvmlie_persta_partner_info(ml_ie, ml_ie_total_len, (((&raw mut (*(p_assoc_req)).mlo_info)) as *mut mlo_partner_info), ((((1 as i32)).wrapping_neg()) as u8));
            util_get_bvmlie_eml_cap(ml_ie, ml_ie_total_len, (((&raw mut (eml_cap_found))) as *mut bool), (((&raw mut (eml_cap))) as *mut u16));
            if eml_cap_found {
                mlo_parse_peer_eml_cap(p_assoc_req, eml_cap);
            }
            util_get_bvmlie_mldmacaddr(ml_ie, ml_ie_total_len, (((&raw mut (mld_mac_addr))) as *mut qdf_mac_addr));
            qdf_mem_copy((((((&raw mut (*(p_assoc_req)).mld_mac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (mld_mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            util_get_bvmlie_mldcap(ml_ie, ml_ie_total_len, (((&raw mut (mld_cap_found))) as *mut bool), (((&raw mut (mld_cap))) as *mut u16));
            if mld_cap_found {
                mlo_parse_peer_mld_cap(p_assoc_req, mld_cap);
            }
        }
    } // label: end
    return status;
    0 as u32
}

// source line 4881
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sir_convert_reassoc_req_frame2_struct(mut mac: *mut mac_context, mut pFrame: *mut u8, mut nFrame: u32, mut pAssocReq: *mut sSirAssocReq) -> u32 {
    let mut ar: *mut sDot11fReAssocRequest = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fReAssocRequest);
    let mut status: u32 = 0 as u32;
    ar = ((__qdf_mem_malloc((5252u64), ((b"sir_convert_reassoc_req_frame2_struct\0".as_ptr()) as *const u8), (((4888 as i32)) as u32))) as *mut sDot11fReAssocRequest);
    if (!(!(ar).is_null())) {
        return (((1 as i32)) as u32);
    }
    status = dot11f_unpack_re_assoc_request(((mac) as *mut core::ffi::c_void), pFrame, nFrame, ar, ((0 as i32)) != 0);
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse a Re-association Request (0x%08x, %d bytes):\0".as_ptr()) as *const u8), ((b"sir_convert_reassoc_req_frame2_struct\0".as_ptr()) as *const u8), status, nFrame);
        qdf_trace_hex_dump((((53 as i32)) as u32), (((2 as i32)) as u32), ((pFrame) as *mut core::ffi::c_void), ((nFrame) as i32));
        __qdf_mem_free(((ar) as *mut core::ffi::c_void));
        return (((1 as i32)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"There were warnings while unpacking a Re-association Request (0x%08x, %d bytes):\0".as_ptr()) as *const u8), status, nFrame);
        }
    }
    (*(pAssocReq)).reassocRequest = (((1 as i32)) as u8);
    sSirMacCapabilityInfo::__bf_set_ess((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_ess((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_ibss((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_ibss((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_cfPollable((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_cfPollable((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_cfPollReq((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_cfPollReq((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_privacy((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_privacy((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_shortPreamble((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_shortPreamble((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_criticalUpdateFlag((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_criticalUpdateFlag((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_channelAgility((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_channelAgility((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_spectrumMgt((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_spectrumMgt((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_qos((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_qos((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_shortSlotTime((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_shortSlotTime((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_apsd((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_apsd((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_rrm((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_rrm((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_dsssOfdm((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_dsssOfdm((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_delayedBA((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_delayedBA((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_immediateBA((((&raw mut (*(pAssocReq)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_immediateBA((((&raw mut (*(ar)).Capabilities)) as *const sDot11fFfCapabilities)));
    (*(pAssocReq)).listenInterval = ((*(ar)).ListenInterval).interval;
    if (((*(ar)).SSID).present) != 0 {
        (*(pAssocReq)).ssidPresent = (((1 as i32)) as u8);
        convert_ssid(mac, (((&raw mut (*(pAssocReq)).ssId)) as *mut sSirMacSSid), (((&raw mut (*(ar)).SSID)) as *mut sDot11fIESSID));
    }
    if (((*(ar)).SuppRates).present) != 0 {
        (*(pAssocReq)).suppRatesPresent = (((1 as i32)) as u8);
        convert_supp_rates(mac, (((&raw mut (*(pAssocReq)).supportedRates)) as *mut sSirMacRateSet), (((&raw mut (*(ar)).SuppRates)) as *mut sDot11fIESuppRates));
    }
    if (((*(ar)).ExtSuppRates).present) != 0 {
        (*(pAssocReq)).extendedRatesPresent = (((1 as i32)) as u8);
        convert_ext_supp_rates(mac, (((&raw mut (*(pAssocReq)).extendedRates)) as *mut sSirMacRateSet), (((&raw mut (*(ar)).ExtSuppRates)) as *mut sDot11fIEExtSuppRates));
    }
    if (((*(ar)).QOSCapsStation).present) != 0 {
        (*(pAssocReq)).qosCapabilityPresent = (((1 as i32)) as u8);
        convert_qos_caps_station(mac, (((&raw mut (*(pAssocReq)).qosCapability)) as *mut sSirMacQosCapabilityStaIE), (((&raw mut (*(ar)).QOSCapsStation)) as *mut sDot11fIEQOSCapsStation));
    }
    if (((*(ar)).WPAOpaque).present) != 0 {
        (*(pAssocReq)).wpaPresent = (((1 as i32)) as u8);
        convert_wpa_opaque(mac, (((&raw mut (*(pAssocReq)).wpa)) as *mut sSirMacWpaInfo), (((&raw mut (*(ar)).WPAOpaque)) as *mut sDot11fIEWPAOpaque));
    }
    if (((*(ar)).RSNOpaque).present) != 0 {
        (*(pAssocReq)).rsnPresent = (((1 as i32)) as u8);
        convert_rsn_opaque(mac, (((&raw mut (*(pAssocReq)).rsn)) as *mut sSirMacWpaInfo), (((&raw mut (*(ar)).RSNOpaque)) as *mut sDot11fIERSNOpaque));
    }
    if (((*(ar)).PowerCaps).present) != 0 {
        (*(pAssocReq)).powerCapabilityPresent = (((1 as i32)) as u8);
        convert_power_caps(mac, (((&raw mut (*(pAssocReq)).powerCapability)) as *mut sSirMacPowerCapabilityIE), (((&raw mut (*(ar)).PowerCaps)) as *mut sDot11fIEPowerCaps));
    }
    if (((*(ar)).SuppChannels).present) != 0 {
        (*(pAssocReq)).supportedChannelsPresent = (((1 as i32)) as u8);
        convert_supp_channels(mac, (((&raw mut (*(pAssocReq)).supportedChannels)) as *mut sSirMacSupportedChannelIE), (((&raw mut (*(ar)).SuppChannels)) as *mut sDot11fIESuppChannels));
    }
    if (((*(ar)).HTCaps).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).HTCaps)) as *mut sDot11fIEHTCaps)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).HTCaps)) as *mut sDot11fIEHTCaps)) as *const core::ffi::c_void), (((60u64)) as u32));
    }
    if (((*(ar)).WMMInfoStation).present) != 0 {
        (*(pAssocReq)).wmeInfoPresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).WMMInfoStation)) as *mut sDot11fIEWMMInfoStation)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).WMMInfoStation)) as *mut sDot11fIEWMMInfoStation)) as *const core::ffi::c_void), (((3u64)) as u32));
    }
    if (((*(ar)).WMMCaps).present) != 0 {
        (*(pAssocReq)).wsmCapablePresent = (((1 as i32)) as u8);
    }
    if (!(((*(pAssocReq)).ssidPresent) != 0)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Received Assoc without SSID IE\0".as_ptr()) as *const u8));
        __qdf_mem_free(((ar) as *mut core::ffi::c_void));
        return (((1 as i32)) as u32);
    }
    if (((!(((*(pAssocReq)).suppRatesPresent) != 0))) && ((!(((*(pAssocReq)).extendedRatesPresent) != 0)))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Received Assoc without supp rate IE\0".as_ptr()) as *const u8));
        __qdf_mem_free(((ar) as *mut core::ffi::c_void));
        return (((18 as i32)) as u32);
    }
    if (((*(ar)).WscIEOpaque).present) != 0 {
        (*(pAssocReq)).addIEPresent = (((1 as i32)) as u8);
        convert_wsc_opaque(mac, (((&raw mut (*(pAssocReq)).addIE)) as *mut sSirAddie), (((&raw mut (*(ar)).WscIEOpaque)) as *mut sDot11fIEWscIEOpaque));
    }
    if (((*(ar)).P2PIEOpaque).present) != 0 {
        (*(pAssocReq)).addIEPresent = (((1 as i32)) as u8);
        convert_p2p_opaque(mac, (((&raw mut (*(pAssocReq)).addIE)) as *mut sSirAddie), (((&raw mut (*(ar)).P2PIEOpaque)) as *mut sDot11fIEP2PIEOpaque));
    }
    if (((*(ar)).P2P2IEOpaque).present) != 0 {
        (*(pAssocReq)).addIEPresent = (((1 as i32)) as u8);
        convert_p2p2_opaque(mac, (((&raw mut (*(pAssocReq)).addIE)) as *mut sSirAddie), (((&raw mut (*(ar)).P2P2IEOpaque)) as *mut sDot11fIEP2P2IEOpaque));
    }
    if (((*(ar)).WFDIEOpaque).present) != 0 {
        (*(pAssocReq)).addIEPresent = (((1 as i32)) as u8);
        convert_wfd_opaque(mac, (((&raw mut (*(pAssocReq)).addIE)) as *mut sSirAddie), (((&raw mut (*(ar)).WFDIEOpaque)) as *mut sDot11fIEWFDIEOpaque));
    }
    if (((*(ar)).SuppOperatingClasses).present) != 0 {
        let mut num_classes: u8 = ((*(ar)).SuppOperatingClasses).num_classes;
        if ((((num_classes) as u64)) > ((32u64))) {
            num_classes = (((32u64)) as u8);
        }
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).supp_operating_classes)) as *mut sDot11fIESuppOperatingClasses)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).SuppOperatingClasses)) as *mut sDot11fIESuppOperatingClasses)) as *const core::ffi::c_void), (((34u64)) as u32));
        qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut ((*(ar)).SuppOperatingClasses).classes)) as *mut u8)) as *mut core::ffi::c_void), ((num_classes) as i32));
    }
    if (((*(ar)).VHTCaps).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (((16u64)) as u32));
    }
    if (((*(ar)).OperatingMode).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).operMode)) as *mut sDot11fIEOperatingMode)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).OperatingMode)) as *mut sDot11fIEOperatingMode)) as *const core::ffi::c_void), (((2u64)) as u32));
        qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Received Assoc Req with Operating Mode IE\0".as_ptr()) as *const u8), ((b"sir_convert_reassoc_req_frame2_struct\0".as_ptr()) as *const u8));
        lim_log_operating_mode(mac, (((&raw mut (*(pAssocReq)).operMode)) as *mut sDot11fIEOperatingMode));
    }
    if (((*(ar)).ExtCap).present) != 0 {
        let mut ext_cap: *mut s_ext_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut s_ext_cap);
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).ExtCap)) as *mut sDot11fIEExtCap)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).ExtCap)) as *mut sDot11fIEExtCap)) as *const core::ffi::c_void), (((257u64)) as u32));
        ext_cap = (((((&raw mut ((*(pAssocReq)).ExtCap).bytes)) as *mut [u8; 255])) as *mut s_ext_cap);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"timingMeas: %d, finetimingMeas Init: %d, Resp: %d\0".as_ptr()) as *const u8), ((s_ext_cap::__bf_get_timing_meas(((ext_cap) as *const s_ext_cap))) as i32), ((s_ext_cap::__bf_get_fine_time_meas_initiator(((ext_cap) as *const s_ext_cap))) as i32), ((s_ext_cap::__bf_get_fine_time_meas_responder(((ext_cap) as *const s_ext_cap))) as i32));
    }
    if (((*(ar)).he_cap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).he_cap)) as *mut sDot11fIEhe_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).he_cap)) as *mut sDot11fIEhe_cap)) as *const core::ffi::c_void), (((60u64)) as u32));
    }
    if (((*(ar)).he_6ghz_band_cap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pAssocReq)).he_6ghz_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(ar)).he_6ghz_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap)) as *const core::ffi::c_void), (((4u64)) as u32));
    }
    sir_convert_reassoc_req_frame2_eht_struct(ar, pAssocReq);
    sir_convert_reassoc_req_frame2_mlo_struct(pFrame, nFrame, ar, pAssocReq);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"ht %d vht %d opmode %d vendor vht %d he %d he 6ghband %d eht %d\0".as_ptr()) as *const u8), ((((*(ar)).HTCaps).present) as i32), ((((*(ar)).VHTCaps).present) as i32), ((((*(ar)).OperatingMode).present) as i32), (((((*(ar)).vendor_vht_ie).VHTCaps).present) as i32), ((((*(ar)).he_cap).present) as i32), ((((*(ar)).he_6ghz_band_cap).present) as i32), ((((*(ar)).eht_cap).present) as i32));
    __qdf_mem_free(((ar) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 5090
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sir_beacon_ie_ese_bcn_report(mut mac: *mut mac_context, mut pPayload: *mut u8, mut nPayload: u32, mut outIeBuf: *mut *mut u8, mut pOutIeLen: *mut u32) -> u32 {
    let mut pBies: *mut sDot11fBeaconIEs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fBeaconIEs);
    let mut status: u32 = 0 as u32;
    let mut retStatus: u32 = 0 as u32;
    let mut eseBcnReportMandatoryIe: sSirEseBcnReportMandatoryIe = core::mem::zeroed::<sSirEseBcnReportMandatoryIe>();
    let mut numBytes: u16 = 0 as u16;
    let mut freeBytes: u16 = 0 as u16;
    let mut pos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut freq: u32 = 0 as u32;
    '__lbl_err_bcnrep: {
        pBies = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fBeaconIEs);
        status = (0 as u32);
        retStatus = (0 as u32);
        numBytes = (0 as u16);
        freeBytes = (0 as u16);
        pos = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        freq = (*(((pPayload) as *mut packetmeta))).frequency;
        qdf_mem_zero((((((((&raw mut (eseBcnReportMandatoryIe))) as *mut sSirEseBcnReportMandatoryIe)) as *mut u8)) as *mut core::ffi::c_void), (((332u64)) as u32));
        pBies = ((__qdf_mem_malloc((5504u64), ((b"sir_beacon_ie_ese_bcn_report\0".as_ptr()) as *const u8), (((5109 as i32)) as u32))) as *mut sDot11fBeaconIEs);
        if (!(!(pBies).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_mem_zero(((pBies) as *mut core::ffi::c_void), (((5504u64)) as u32));
        status = dot11f_unpack_beacon_i_es(((mac) as *mut core::ffi::c_void), pPayload, nPayload, pBies, ((0 as i32)) != 0);
        if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse Beacon IEs (0x%08x, %d bytes):\0".as_ptr()) as *const u8), ((b"sir_beacon_ie_ese_bcn_report\0".as_ptr()) as *const u8), status, nPayload);
            __qdf_mem_free(((pBies) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        } else {
            if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"There were warnings while unpacking Beacon IEs (0x%08x, %d bytes):\0".as_ptr()) as *const u8), status, nPayload);
            }
        }
        status = lim_strip_and_decode_eht_op((pPayload).wrapping_offset(((12 as i32)) as isize), ((((nPayload).wrapping_sub((((12 as i32)) as u32)))) as u16), (((&raw mut (*(pBies)).eht_op)) as *mut sDot11fIEeht_op), (*(pBies)).VHTOperation, (*(pBies)).he_op, (*(pBies)).HTInfo);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract eht op\0".as_ptr()) as *const u8), ((b"sir_beacon_ie_ese_bcn_report\0".as_ptr()) as *const u8));
            __qdf_mem_free(((pBies) as *mut core::ffi::c_void));
            return status;
        }
        status = lim_strip_and_decode_eht_cap((pPayload).wrapping_offset(((12 as i32)) as isize), ((((nPayload).wrapping_sub((((12 as i32)) as u32)))) as u16), (((&raw mut (*(pBies)).eht_cap)) as *mut sDot11fIEeht_cap), (*(pBies)).he_cap, ((freq) as u16), ((0 as i32)) != 0);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract eht cap\0".as_ptr()) as *const u8), ((b"sir_beacon_ie_ese_bcn_report\0".as_ptr()) as *const u8));
            __qdf_mem_free(((pBies) as *mut core::ffi::c_void));
            return status;
        }
        status = lim_strip_and_decode_tpe_ie((pPayload).wrapping_offset(((12 as i32)) as isize), ((((nPayload).wrapping_sub((((12 as i32)) as u32)))) as u16), (((&raw mut (*(pBies)).transmit_power_env)) as *mut sDot11fIEtransmit_power_env), (((&raw mut (*(pBies)).num_transmit_power_env)) as *mut u16));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract tpe IE\0".as_ptr()) as *const u8), ((b"sir_beacon_ie_ese_bcn_report\0".as_ptr()) as *const u8));
            __qdf_mem_free(((pBies) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
        if (!((((*(pBies)).SSID).present) != 0)) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"Mandatory IE SSID not present!\0".as_ptr()) as *const u8));
        } else {
            (eseBcnReportMandatoryIe).ssidPresent = (((1 as i32)) as u8);
            convert_ssid(mac, (((&raw mut (eseBcnReportMandatoryIe).ssId)) as *mut sSirMacSSid), (((&raw mut (*(pBies)).SSID)) as *mut sDot11fIESSID));
            { let __old = numBytes; let __nv = __old.wrapping_add((((((2 as i32)).wrapping_add(((core::ptr::read_unaligned(((&raw mut ((eseBcnReportMandatoryIe).ssId).length)) as *const u8)) as i32)))) as u16)); numBytes = __nv; __nv };
        }
        if (!((((*(pBies)).SuppRates).present) != 0)) {
            __qdf_trace_noop_ret((((53 as i32)) as u32), ((b"Mandatory IE Supported Rates not present!\0".as_ptr()) as *const u8));
        } else {
            (eseBcnReportMandatoryIe).suppRatesPresent = (((1 as i32)) as u8);
            convert_supp_rates(mac, (((&raw mut (eseBcnReportMandatoryIe).supportedRates)) as *mut sSirMacRateSet), (((&raw mut (*(pBies)).SuppRates)) as *mut sDot11fIESuppRates));
            { let __old = numBytes; let __nv = __old.wrapping_add((((((2 as i32)).wrapping_add(((core::ptr::read_unaligned(((&raw mut ((eseBcnReportMandatoryIe).supportedRates).numRates)) as *const u8)) as i32)))) as u16)); numBytes = __nv; __nv };
        }
        if (((*(pBies)).FHParamSet).present) != 0 {
            (eseBcnReportMandatoryIe).fhParamPresent = (((1 as i32)) as u8);
            convert_fh_params(mac, (((&raw mut (eseBcnReportMandatoryIe).fhParamSet)) as *mut sSirMacFHParamSet), (((&raw mut (*(pBies)).FHParamSet)) as *mut sDot11fIEFHParamSet));
            { let __old = numBytes; let __nv = __old.wrapping_add((((7 as i32)) as u16)); numBytes = __nv; __nv };
        }
        if (((*(pBies)).DSParams).present) != 0 {
            (eseBcnReportMandatoryIe).dsParamsPresent = (((1 as i32)) as u8);
            core::ptr::write_unaligned(((&raw mut ((eseBcnReportMandatoryIe).dsParamSet).channelNumber)) as *mut u8, ((*(pBies)).DSParams).curr_channel);
            { let __old = numBytes; let __nv = __old.wrapping_add((((3 as i32)) as u16)); numBytes = __nv; __nv };
        }
        if (((*(pBies)).CFParams).present) != 0 {
            (eseBcnReportMandatoryIe).cfPresent = (((1 as i32)) as u8);
            convert_cf_params(mac, (((&raw mut (eseBcnReportMandatoryIe).cfParamSet)) as *mut sSirMacCfParamSet), (((&raw mut (*(pBies)).CFParams)) as *mut sDot11fIECFParams));
            { let __old = numBytes; let __nv = __old.wrapping_add((((8 as i32)) as u16)); numBytes = __nv; __nv };
        }
        if (((*(pBies)).TIM).present) != 0 {
            (eseBcnReportMandatoryIe).timPresent = (((1 as i32)) as u8);
            core::ptr::write_unaligned(((&raw mut ((eseBcnReportMandatoryIe).tim).dtimCount)) as *mut u8, ((*(pBies)).TIM).dtim_count);
            core::ptr::write_unaligned(((&raw mut ((eseBcnReportMandatoryIe).tim).dtimPeriod)) as *mut u8, ((*(pBies)).TIM).dtim_period);
            core::ptr::write_unaligned(((&raw mut ((eseBcnReportMandatoryIe).tim).bitmapControl)) as *mut u8, ((*(pBies)).TIM).bmpctl);
            { let __old = numBytes; let __nv = __old.wrapping_add((((5 as i32)) as u16)); numBytes = __nv; __nv };
        }
        if (((*(pBies)).RRMEnabledCap).present) != 0 {
            (eseBcnReportMandatoryIe).rrmPresent = (((1 as i32)) as u8);
            qdf_mem_copy((((((&raw mut (eseBcnReportMandatoryIe).rmEnabledCapabilities)) as *mut sSirMacRRMEnabledCap)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).RRMEnabledCap)) as *mut sDot11fIERRMEnabledCap)) as *const core::ffi::c_void), (((6u64)) as u32));
            { let __old = numBytes; let __nv = __old.wrapping_add((((7 as i32)) as u16)); numBytes = __nv; __nv };
        }
        (*(outIeBuf)) = ((__qdf_mem_malloc(((numBytes) as u64), ((b"sir_beacon_ie_ese_bcn_report\0".as_ptr()) as *const u8), (((5217 as i32)) as u32))) as *mut u8);
        if (!(!((*(outIeBuf))).is_null())) {
            __qdf_mem_free(((pBies) as *mut core::ffi::c_void));
            return (((2 as i32)) as u32);
        }
        pos = (*(outIeBuf));
        (*(pOutIeLen)) = ((numBytes) as u32);
        freeBytes = numBytes;
        if ((eseBcnReportMandatoryIe).ssidPresent) != 0 {
            if ((((freeBytes) as i32)) < ((((2 as i32)).wrapping_add(((core::ptr::read_unaligned(((&raw mut ((eseBcnReportMandatoryIe).ssId).length)) as *const u8)) as i32))))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient memory to copy SSID\0".as_ptr()) as *const u8), ((b"sir_beacon_ie_ese_bcn_report\0".as_ptr()) as *const u8));
                retStatus = (((16 as i32)) as u32);
                break '__lbl_err_bcnrep;
            }
            (*(pos)) = (0 as u8);
            { let __old = pos; let __nv = (__old).wrapping_offset(1); pos = __nv; __old };
            (*(pos)) = core::ptr::read_unaligned(((&raw mut ((eseBcnReportMandatoryIe).ssId).length)) as *const u8);
            { let __old = pos; let __nv = (__old).wrapping_offset(1); pos = __nv; __old };
            qdf_mem_copy(((pos) as *mut core::ffi::c_void), (((((&raw mut ((eseBcnReportMandatoryIe).ssId).ssId)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((eseBcnReportMandatoryIe).ssId).length)) as *const u8)) as u32));
            { let __old = pos; let __nv = __old.wrapping_offset((((core::ptr::read_unaligned(((&raw mut ((eseBcnReportMandatoryIe).ssId).length)) as *const u8)) as i32)) as isize); pos = __nv; __nv };
            { let __old = freeBytes; let __nv = __old.wrapping_sub((((((2 as i32)).wrapping_add(((core::ptr::read_unaligned(((&raw mut ((eseBcnReportMandatoryIe).ssId).length)) as *const u8)) as i32)))) as u16)); freeBytes = __nv; __nv };
        }
        if ((eseBcnReportMandatoryIe).suppRatesPresent) != 0 {
            if ((((freeBytes) as i32)) < ((((2 as i32)).wrapping_add(((core::ptr::read_unaligned(((&raw mut ((eseBcnReportMandatoryIe).supportedRates).numRates)) as *const u8)) as i32))))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient memory to copy Rates IE\0".as_ptr()) as *const u8), ((b"sir_beacon_ie_ese_bcn_report\0".as_ptr()) as *const u8));
                retStatus = (((16 as i32)) as u32);
                break '__lbl_err_bcnrep;
            }
            if ((((core::ptr::read_unaligned(((&raw mut ((eseBcnReportMandatoryIe).supportedRates).numRates)) as *const u8)) as i32)) <= ((12 as i32))) {
                (*(pos)) = (((1 as i32)) as u8);
                { let __old = pos; let __nv = (__old).wrapping_offset(1); pos = __nv; __old };
                (*(pos)) = core::ptr::read_unaligned(((&raw mut ((eseBcnReportMandatoryIe).supportedRates).numRates)) as *const u8);
                { let __old = pos; let __nv = (__old).wrapping_offset(1); pos = __nv; __old };
                qdf_mem_copy(((pos) as *mut core::ffi::c_void), (((((&raw mut ((eseBcnReportMandatoryIe).supportedRates).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((eseBcnReportMandatoryIe).supportedRates).numRates)) as *const u8)) as u32));
                { let __old = pos; let __nv = __old.wrapping_offset((((core::ptr::read_unaligned(((&raw mut ((eseBcnReportMandatoryIe).supportedRates).numRates)) as *const u8)) as i32)) as isize); pos = __nv; __nv };
                { let __old = freeBytes; let __nv = __old.wrapping_sub((((((2 as i32)).wrapping_add(((core::ptr::read_unaligned(((&raw mut ((eseBcnReportMandatoryIe).supportedRates).numRates)) as *const u8)) as i32)))) as u16)); freeBytes = __nv; __nv };
            }
        }
        if ((eseBcnReportMandatoryIe).fhParamPresent) != 0 {
            if ((((freeBytes) as i32)) < ((7 as i32))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient memory to copy FHIE\0".as_ptr()) as *const u8), ((b"sir_beacon_ie_ese_bcn_report\0".as_ptr()) as *const u8));
                retStatus = (((16 as i32)) as u32);
                break '__lbl_err_bcnrep;
            }
            (*(pos)) = (((2 as i32)) as u8);
            { let __old = pos; let __nv = (__old).wrapping_offset(1); pos = __nv; __old };
            (*(pos)) = (((5 as i32)) as u8);
            { let __old = pos; let __nv = (__old).wrapping_offset(1); pos = __nv; __old };
            qdf_mem_copy(((pos) as *mut core::ffi::c_void), (((((((&raw mut (eseBcnReportMandatoryIe).fhParamSet)) as *mut sSirMacFHParamSet)) as *mut u8)) as *const core::ffi::c_void), (((5 as i32)) as u32));
            { let __old = pos; let __nv = __old.wrapping_offset(((5 as i32)) as isize); pos = __nv; __nv };
            { let __old = freeBytes; let __nv = __old.wrapping_sub((((7 as i32)) as u16)); freeBytes = __nv; __nv };
        }
        if ((eseBcnReportMandatoryIe).dsParamsPresent) != 0 {
            if ((((freeBytes) as i32)) < ((3 as i32))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient memory to copy DS IE\0".as_ptr()) as *const u8), ((b"sir_beacon_ie_ese_bcn_report\0".as_ptr()) as *const u8));
                retStatus = (((16 as i32)) as u32);
                break '__lbl_err_bcnrep;
            }
            (*(pos)) = (((3 as i32)) as u8);
            { let __old = pos; let __nv = (__old).wrapping_offset(1); pos = __nv; __old };
            (*(pos)) = (((1 as i32)) as u8);
            { let __old = pos; let __nv = (__old).wrapping_offset(1); pos = __nv; __old };
            (*(pos)) = core::ptr::read_unaligned(((&raw mut ((eseBcnReportMandatoryIe).dsParamSet).channelNumber)) as *const u8);
            { let __old = pos; let __nv = __old.wrapping_offset(((1 as i32)) as isize); pos = __nv; __nv };
            { let __old = freeBytes; let __nv = __old.wrapping_sub((((3 as i32)) as u16)); freeBytes = __nv; __nv };
        }
        if ((eseBcnReportMandatoryIe).cfPresent) != 0 {
            if ((((freeBytes) as i32)) < ((8 as i32))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient memory to copy CF IE\0".as_ptr()) as *const u8), ((b"sir_beacon_ie_ese_bcn_report\0".as_ptr()) as *const u8));
                retStatus = (((16 as i32)) as u32);
                break '__lbl_err_bcnrep;
            }
            (*(pos)) = (((4 as i32)) as u8);
            { let __old = pos; let __nv = (__old).wrapping_offset(1); pos = __nv; __old };
            (*(pos)) = (((6 as i32)) as u8);
            { let __old = pos; let __nv = (__old).wrapping_offset(1); pos = __nv; __old };
            qdf_mem_copy(((pos) as *mut core::ffi::c_void), (((((((&raw mut (eseBcnReportMandatoryIe).cfParamSet)) as *mut sSirMacCfParamSet)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            { let __old = pos; let __nv = __old.wrapping_offset(((6 as i32)) as isize); pos = __nv; __nv };
            { let __old = freeBytes; let __nv = __old.wrapping_sub((((8 as i32)) as u16)); freeBytes = __nv; __nv };
        }
        if ((eseBcnReportMandatoryIe).timPresent) != 0 {
            if ((((freeBytes) as i32)) < ((5 as i32))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient memory to copy TIM IE\0".as_ptr()) as *const u8), ((b"sir_beacon_ie_ese_bcn_report\0".as_ptr()) as *const u8));
                retStatus = (((16 as i32)) as u32);
                break '__lbl_err_bcnrep;
            }
            (*(pos)) = (((5 as i32)) as u8);
            { let __old = pos; let __nv = (__old).wrapping_offset(1); pos = __nv; __old };
            (*(pos)) = (((3 as i32)) as u8);
            { let __old = pos; let __nv = (__old).wrapping_offset(1); pos = __nv; __old };
            qdf_mem_copy(((pos) as *mut core::ffi::c_void), (((((((&raw mut (eseBcnReportMandatoryIe).tim)) as *mut sSirMacTim)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
            { let __old = pos; let __nv = __old.wrapping_offset(((3 as i32)) as isize); pos = __nv; __nv };
            { let __old = freeBytes; let __nv = __old.wrapping_sub((((5 as i32)) as u16)); freeBytes = __nv; __nv };
        }
        if ((eseBcnReportMandatoryIe).rrmPresent) != 0 {
            if ((((freeBytes) as i32)) < ((7 as i32))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient memory to copy RRM IE\0".as_ptr()) as *const u8), ((b"sir_beacon_ie_ese_bcn_report\0".as_ptr()) as *const u8));
                retStatus = (((16 as i32)) as u32);
                break '__lbl_err_bcnrep;
            }
            (*(pos)) = (((70 as i32)) as u8);
            { let __old = pos; let __nv = (__old).wrapping_offset(1); pos = __nv; __old };
            (*(pos)) = (((5 as i32)) as u8);
            { let __old = pos; let __nv = (__old).wrapping_offset(1); pos = __nv; __old };
            qdf_mem_copy(((pos) as *mut core::ffi::c_void), (((((((&raw mut (eseBcnReportMandatoryIe).rmEnabledCapabilities)) as *mut sSirMacRRMEnabledCap)) as *mut u8)) as *const core::ffi::c_void), (((5 as i32)) as u32));
            { let __old = freeBytes; let __nv = __old.wrapping_sub((((7 as i32)) as u16)); freeBytes = __nv; __nv };
        }
        if ((((freeBytes) as i32)) != ((0 as i32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mismatch in allocation and copying of IE in Bcn Rep\0".as_ptr()) as *const u8), ((b"sir_beacon_ie_ese_bcn_report\0".as_ptr()) as *const u8));
            retStatus = (((16 as i32)) as u32);
        }
    } // label: err_bcnrep
    if ((retStatus) == ((((16 as i32)) as u32))) {
        __qdf_mem_free((((*(outIeBuf))) as *mut core::ffi::c_void));
        (*(outIeBuf)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    __qdf_mem_free(((pBies) as *mut core::ffi::c_void));
    return retStatus;
    0 as u32
}

// source line 5382
unsafe extern "C" fn update_bss_color_change_from_beacon_ies(mut bcn_ies: *mut sDot11fBeaconIEs, mut bcn_struct: *mut sSirProbeRespBeacon) {
    if (((*(bcn_ies)).bss_color_change).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(bcn_struct)).vendor_he_bss_color_change)) as *mut sDot11fIEbss_color_change)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_ies)).bss_color_change)) as *mut sDot11fIEbss_color_change)) as *const core::ffi::c_void), (((3u64)) as u32));
    }
}

// source line 5398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sir_parse_beacon_ie(mut mac: *mut mac_context, mut pBeaconStruct: *mut sSirProbeRespBeacon, mut pPayload: *mut u8, mut nPayload: u32) -> u32 {
    let mut pBies: *mut sDot11fBeaconIEs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fBeaconIEs);
    let mut status: u32 = 0 as u32;
    let mut freq: u32 = (*(((pPayload) as *mut packetmeta))).frequency;
    qdf_mem_zero(((((pBeaconStruct) as *mut u8)) as *mut core::ffi::c_void), (((5840u64)) as u32));
    pBies = ((__qdf_mem_malloc((5504u64), ((b"sir_parse_beacon_ie\0".as_ptr()) as *const u8), (((5410 as i32)) as u32))) as *mut sDot11fBeaconIEs);
    if (!(!(pBies).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_mem_zero(((pBies) as *mut core::ffi::c_void), (((5504u64)) as u32));
    status = dot11f_unpack_beacon_i_es(((mac) as *mut core::ffi::c_void), pPayload, nPayload, pBies, ((0 as i32)) != 0);
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse Beacon IEs (0x%08x, %d bytes):\0".as_ptr()) as *const u8), ((b"sir_parse_beacon_ie\0".as_ptr()) as *const u8), status, nPayload);
        qdf_trace_hex_dump((((53 as i32)) as u32), (((2 as i32)) as u32), ((pPayload) as *mut core::ffi::c_void), ((nPayload) as i32));
        __qdf_mem_free(((pBies) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"warnings (0x%08x, %d bytes):\0".as_ptr()) as *const u8), status, nPayload);
        }
    }
    status = lim_strip_and_decode_eht_op(pPayload, ((nPayload) as u16), (((&raw mut (*(pBies)).eht_op)) as *mut sDot11fIEeht_op), (*(pBies)).VHTOperation, (*(pBies)).he_op, (*(pBies)).HTInfo);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract eht op\0".as_ptr()) as *const u8), ((b"sir_parse_beacon_ie\0".as_ptr()) as *const u8));
        __qdf_mem_free(((pBies) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    status = lim_strip_and_decode_eht_cap(pPayload, ((nPayload) as u16), (((&raw mut (*(pBies)).eht_cap)) as *mut sDot11fIEeht_cap), (*(pBies)).he_cap, ((freq) as u16), ((0 as i32)) != 0);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract eht cap\0".as_ptr()) as *const u8), ((b"sir_parse_beacon_ie\0".as_ptr()) as *const u8));
        __qdf_mem_free(((pBies) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    status = lim_strip_and_decode_tpe_ie(pPayload, ((nPayload) as u16), (((&raw mut (*(pBies)).transmit_power_env)) as *mut sDot11fIEtransmit_power_env), (((&raw mut (*(pBies)).num_transmit_power_env)) as *mut u16));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract tpe IE\0".as_ptr()) as *const u8), ((b"sir_parse_beacon_ie\0".as_ptr()) as *const u8));
        __qdf_mem_free(((pBies) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    if (!((((*(pBies)).SSID).present) != 0)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Mandatory IE SSID not present!\0".as_ptr()) as *const u8));
    } else {
        (*(pBeaconStruct)).ssidPresent = (((1 as i32)) as u8);
        convert_ssid(mac, (((&raw mut (*(pBeaconStruct)).ssId)) as *mut sSirMacSSid), (((&raw mut (*(pBies)).SSID)) as *mut sDot11fIESSID));
    }
    if (!((((*(pBies)).SuppRates).present) != 0)) {
        __qdf_trace_noop_ret((((53 as i32)) as u32), ((b"Mandatory IE Supported Rates not present!\0".as_ptr()) as *const u8));
    } else {
        (*(pBeaconStruct)).suppRatesPresent = (((1 as i32)) as u8);
        convert_supp_rates(mac, (((&raw mut (*(pBeaconStruct)).supportedRates)) as *mut sSirMacRateSet), (((&raw mut (*(pBies)).SuppRates)) as *mut sDot11fIESuppRates));
    }
    if (((*(pBies)).ExtSuppRates).present) != 0 {
        (*(pBeaconStruct)).extendedRatesPresent = (((1 as i32)) as u8);
        convert_ext_supp_rates(mac, (((&raw mut (*(pBeaconStruct)).extendedRates)) as *mut sSirMacRateSet), (((&raw mut (*(pBies)).ExtSuppRates)) as *mut sDot11fIEExtSuppRates));
    }
    if (((*(pBies)).CFParams).present) != 0 {
        (*(pBeaconStruct)).cfPresent = (((1 as i32)) as u8);
        convert_cf_params(mac, (((&raw mut (*(pBeaconStruct)).cfParamSet)) as *mut sSirMacCfParamSet), (((&raw mut (*(pBies)).CFParams)) as *mut sDot11fIECFParams));
    }
    if (((*(pBies)).TIM).present) != 0 {
        (*(pBeaconStruct)).timPresent = (((1 as i32)) as u8);
        convert_tim(mac, (((&raw mut (*(pBeaconStruct)).tim)) as *mut sSirMacTim), (((&raw mut (*(pBies)).TIM)) as *mut sDot11fIETIM));
    }
    if (((*(pBies)).Country).present) != 0 {
        (*(pBeaconStruct)).countryInfoPresent = (((1 as i32)) as u8);
        convert_country(mac, (((&raw mut (*(pBeaconStruct)).countryInfoParam)) as *mut sSirCountryInformation), (((&raw mut (*(pBies)).Country)) as *mut sDot11fIECountry));
    }
    if (((*(pBies)).TPCReport).present) != 0 {
        (*(pBeaconStruct)).tpcReportPresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).tpcReport)) as *mut sDot11fIETPCReport)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).TPCReport)) as *mut sDot11fIETPCReport)) as *const core::ffi::c_void), (((3u64)) as u32));
    }
    if (((*(pBies)).PowerConstraints).present) != 0 {
        (*(pBeaconStruct)).powerConstraintPresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).localPowerConstraint)) as *mut sDot11fIEPowerConstraints)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).PowerConstraints)) as *mut sDot11fIEPowerConstraints)) as *const core::ffi::c_void), (((2u64)) as u32));
    }
    if (((*(pBies)).ESEVersion).present) != 0 {
        (*(pBeaconStruct)).is_ese_ver_ie_present = (((1 as i32)) as u8);
    }
    if (((*(pBies)).ESETxmitPower).present) != 0 {
        ((*(pBeaconStruct)).eseTxPwr).present = (((1 as i32)) as u8);
        ((*(pBeaconStruct)).eseTxPwr).power_limit = ((*(pBies)).ESETxmitPower).power_limit;
    }
    if (((*(pBies)).QBSSLoad).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).QBSSLoad)) as *mut sDot11fIEQBSSLoad)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).QBSSLoad)) as *mut sDot11fIEQBSSLoad)) as *const core::ffi::c_void), (((8u64)) as u32));
    }
    if (((*(pBies)).EDCAParamSet).present) != 0 {
        (*(pBeaconStruct)).edcaPresent = (((1 as i32)) as u8);
        convert_edca_param(mac, (((&raw mut (*(pBeaconStruct)).edcaParams)) as *mut sSirMacEdcaParamSetIE), (((&raw mut (*(pBies)).EDCAParamSet)) as *mut sDot11fIEEDCAParamSet));
    }
    if (((*(pBies)).QOSCapsAp).present) != 0 {
        (*(pBeaconStruct)).qosCapabilityPresent = (((1 as i32)) as u8);
        convert_qos_caps(mac, (((&raw mut (*(pBeaconStruct)).qosCapability)) as *mut sSirMacQosCapabilityIE), (((&raw mut (*(pBies)).QOSCapsAp)) as *mut sDot11fIEQOSCapsAp));
    }
    if (((*(pBies)).ChanSwitchAnn).present) != 0 {
        (*(pBeaconStruct)).channelSwitchPresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).channelSwitchIE)) as *mut sDot11fIEChanSwitchAnn)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).ChanSwitchAnn)) as *mut sDot11fIEChanSwitchAnn)) as *const core::ffi::c_void), (((4u64)) as u32));
    }
    if (((*(pBies)).SuppOperatingClasses).present) != 0 {
        (*(pBeaconStruct)).supp_operating_class_present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).supp_operating_classes)) as *mut sDot11fIESuppOperatingClasses)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).SuppOperatingClasses)) as *mut sDot11fIESuppOperatingClasses)) as *const core::ffi::c_void), (((34u64)) as u32));
    }
    if (((*(pBies)).ext_chan_switch_ann).present) != 0 {
        (*(pBeaconStruct)).ext_chan_switch_present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).ext_chan_switch)) as *mut sDot11fIEext_chan_switch_ann)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).ext_chan_switch_ann)) as *mut sDot11fIEext_chan_switch_ann)) as *const core::ffi::c_void), (((5u64)) as u32));
    }
    if (((*(pBies)).sec_chan_offset_ele).present) != 0 {
        (*(pBeaconStruct)).sec_chan_offset_present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).sec_chan_offset)) as *mut sDot11fIEsec_chan_offset_ele)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).sec_chan_offset_ele)) as *mut sDot11fIEsec_chan_offset_ele)) as *const core::ffi::c_void), (((2u64)) as u32));
    }
    if (((*(pBies)).Quiet).present) != 0 {
        (*(pBeaconStruct)).quietIEPresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).quietIE)) as *mut sDot11fIEQuiet)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).Quiet)) as *mut sDot11fIEQuiet)) as *const core::ffi::c_void), (((8u64)) as u32));
    }
    if (((*(pBies)).HTCaps).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).HTCaps)) as *mut sDot11fIEHTCaps)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).HTCaps)) as *mut sDot11fIEHTCaps)) as *const core::ffi::c_void), (((60u64)) as u32));
    }
    if (((*(pBies)).HTInfo).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).HTInfo)) as *mut sDot11fIEHTInfo)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).HTInfo)) as *mut sDot11fIEHTInfo)) as *const core::ffi::c_void), (((58u64)) as u32));
    }
    if (sDot11fIEhe_op::__bf_get_oper_info_6g_present((((&raw mut (*(pBies)).he_op)) as *const sDot11fIEhe_op))) != 0 {
        (*(pBeaconStruct)).chan_freq = wlan_reg_chan_band_to_freq((*(mac)).pdev, ((((*(pBies)).he_op).oper_info_6g).info).primary_ch, (((4 as u64)) as u8));
    } else {
        if (((*(pBies)).DSParams).present) != 0 {
            (*(pBeaconStruct)).dsParamsPresent = (((1 as i32)) as u8);
            (*(pBeaconStruct)).chan_freq = wlan_reg_legacy_chan_to_freq((*(mac)).pdev, ((*(pBies)).DSParams).curr_channel);
        } else {
            if (((*(pBies)).HTInfo).present) != 0 {
                (*(pBeaconStruct)).chan_freq = wlan_reg_legacy_chan_to_freq((*(mac)).pdev, ((*(pBies)).HTInfo).primaryChannel);
            }
        }
    }
    if (((*(pBies)).RSNOpaque).present) != 0 {
        (*(pBeaconStruct)).rsnPresent = (((1 as i32)) as u8);
        convert_rsn_opaque(mac, (((&raw mut (*(pBeaconStruct)).rsn)) as *mut sSirMacWpaInfo), (((&raw mut (*(pBies)).RSNOpaque)) as *mut sDot11fIERSNOpaque));
    } else {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"RSN IE is not present\0".as_ptr()) as *const u8));
    }
    if (((*(pBies)).WPA).present) != 0 {
        (*(pBeaconStruct)).wpaPresent = (((1 as i32)) as u8);
        convert_wpa(mac, (((&raw mut (*(pBeaconStruct)).wpa)) as *mut sSirMacWpaInfo), (((&raw mut (*(pBies)).WPA)) as *mut sDot11fIEWPA));
    }
    if (((*(pBies)).WMMParams).present) != 0 {
        (*(pBeaconStruct)).wmeEdcaPresent = (((1 as i32)) as u8);
        convert_wmm_params(mac, (((&raw mut (*(pBeaconStruct)).edcaParams)) as *mut sSirMacEdcaParamSetIE), (((&raw mut (*(pBies)).WMMParams)) as *mut sDot11fIEWMMParams));
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).wmm_params)) as *mut sDot11fIEWMMParams)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).WMMParams)) as *mut sDot11fIEWMMParams)) as *const core::ffi::c_void), (((20u64)) as u32));
    }
    if (((*(pBies)).WMMInfoAp).present) != 0 {
        (*(pBeaconStruct)).wmeInfoPresent = (((1 as i32)) as u8);
    }
    if (((*(pBies)).WMMCaps).present) != 0 {
        (*(pBeaconStruct)).wsmCapablePresent = (((1 as i32)) as u8);
    }
    if (((*(pBies)).ERPInfo).present) != 0 {
        (*(pBeaconStruct)).erpPresent = (((1 as i32)) as u8);
        convert_erp_info(mac, (((&raw mut (*(pBeaconStruct)).erpIEInfo)) as *mut sSirMacErpInfo), (((&raw mut (*(pBies)).ERPInfo)) as *mut sDot11fIEERPInfo));
    }
    if (((*(pBies)).VHTCaps).present) != 0 {
        ((*(pBeaconStruct)).VHTCaps).present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (((16u64)) as u32));
    }
    if (((*(pBies)).VHTOperation).present) != 0 {
        ((*(pBeaconStruct)).VHTOperation).present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *const core::ffi::c_void), (((6u64)) as u32));
    }
    if (((*(pBies)).VHTExtBssLoad).present) != 0 {
        ((*(pBeaconStruct)).VHTExtBssLoad).present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).VHTExtBssLoad)) as *mut sDot11fIEVHTExtBssLoad)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).VHTExtBssLoad)) as *mut sDot11fIEVHTExtBssLoad)) as *const core::ffi::c_void), (((6u64)) as u32));
    }
    if (((*(pBies)).OperatingMode).present) != 0 {
        ((*(pBeaconStruct)).OperatingMode).present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).OperatingMode)) as *mut sDot11fIEOperatingMode)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).OperatingMode)) as *mut sDot11fIEOperatingMode)) as *const core::ffi::c_void), (((2u64)) as u32));
    }
    if (((*(pBies)).MobilityDomain).present) != 0 {
        (*(pBeaconStruct)).mdiePresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).mdie)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(pBies)).MobilityDomain).MDID)) as *mut u16)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    }
    (*(pBeaconStruct)).Vendor1IEPresent = ((*(pBies)).Vendor1IE).present;
    (*(pBeaconStruct)).Vendor3IEPresent = ((*(pBies)).Vendor3IE).present;
    ((*(pBeaconStruct)).vendor_vht_ie).present = ((*(pBies)).vendor_vht_ie).present;
    if (((*(pBies)).vendor_vht_ie).present) != 0 {
        ((*(pBeaconStruct)).vendor_vht_ie).sub_type = ((*(pBies)).vendor_vht_ie).sub_type;
    }
    if ((((*(pBies)).vendor_vht_ie).VHTCaps).present) != 0 {
        (((*(pBeaconStruct)).vendor_vht_ie).VHTCaps).present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut ((*(pBeaconStruct)).vendor_vht_ie).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *mut core::ffi::c_void), (((((&raw mut ((*(pBies)).vendor_vht_ie).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (((16u64)) as u32));
    }
    if ((((*(pBies)).vendor_vht_ie).VHTOperation).present) != 0 {
        (((*(pBeaconStruct)).vendor_vht_ie).VHTOperation).present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut ((*(pBeaconStruct)).vendor_vht_ie).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *mut core::ffi::c_void), (((((&raw mut ((*(pBies)).vendor_vht_ie).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *const core::ffi::c_void), (((6u64)) as u32));
    }
    if (((*(pBies)).ExtCap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).ext_cap)) as *mut sDot11fIEExtCap)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).ExtCap)) as *mut sDot11fIEExtCap)) as *const core::ffi::c_void), (((257u64)) as u32));
    }
    if (((*(pBies)).hs20vendor_ie).present) != 0 {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"HS20 Indication Element Present, rel#:%u, id:%u\0".as_ptr()) as *const u8), ((sDot11fIEhs20vendor_ie::__bf_get_release_num((((&raw mut (*(pBies)).hs20vendor_ie)) as *const sDot11fIEhs20vendor_ie))) as i32), ((sDot11fIEhs20vendor_ie::__bf_get_hs_id_present((((&raw mut (*(pBies)).hs20vendor_ie)) as *const sDot11fIEhs20vendor_ie))) as i32));
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).hs20vendor_ie)) as *mut sDot11fIEhs20vendor_ie)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).hs20vendor_ie)) as *mut sDot11fIEhs20vendor_ie)) as *const core::ffi::c_void), (((2 as u64)) as u32));
        if (sDot11fIEhs20vendor_ie::__bf_get_hs_id_present((((&raw mut (*(pBies)).hs20vendor_ie)) as *const sDot11fIEhs20vendor_ie))) != 0 {
            qdf_mem_copy((((((&raw mut ((*(pBeaconStruct)).hs20vendor_ie).hs_id)) as *mut __anon_rec_e14e4bedb65a)) as *mut core::ffi::c_void), (((((&raw mut ((*(pBies)).hs20vendor_ie).hs_id)) as *mut __anon_rec_e14e4bedb65a)) as *const core::ffi::c_void), (((2u64)) as u32));
        }
    }
    if (((*(pBies)).MBO_IE).present) != 0 {
        (*(pBeaconStruct)).MBO_IE_present = ((1 as i32)) != 0;
        if ((((*(pBies)).MBO_IE).cellular_data_cap).present) != 0 {
            (*(pBeaconStruct)).MBO_capability = (((*(pBies)).MBO_IE).cellular_data_cap).cellular_connectivity;
        }
        if ((((*(pBies)).MBO_IE).assoc_disallowed).present) != 0 {
            (*(pBeaconStruct)).assoc_disallowed = ((1 as i32)) != 0;
            (*(pBeaconStruct)).assoc_disallowed_reason = (((*(pBies)).MBO_IE).assoc_disallowed).reason_code;
        }
    }
    if (((*(pBies)).qcn_ie).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).qcn_ie)) as *mut sDot11fIEqcn_ie)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).qcn_ie)) as *mut sDot11fIEqcn_ie)) as *const core::ffi::c_void), (((44u64)) as u32));
    }
    if (((*(pBies)).he_cap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).he_cap)) as *mut sDot11fIEhe_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).he_cap)) as *mut sDot11fIEhe_cap)) as *const core::ffi::c_void), (((60u64)) as u32));
    }
    if (((*(pBies)).he_op).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).he_op)) as *mut sDot11fIEhe_op)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).he_op)) as *mut sDot11fIEhe_op)) as *const core::ffi::c_void), (((18u64)) as u32));
    }
    if (((*(pBies)).eht_cap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).eht_cap)) as *mut sDot11fIEeht_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).eht_cap)) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (((92u64)) as u32));
    }
    if (((*(pBies)).eht_op).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).eht_op)) as *mut sDot11fIEeht_op)) as *mut core::ffi::c_void), (((((&raw mut (*(pBies)).eht_op)) as *mut sDot11fIEeht_op)) as *const core::ffi::c_void), (((12u64)) as u32));
    }
    update_bss_color_change_from_beacon_ies(pBies, pBeaconStruct);
    __qdf_mem_free(((pBies) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 5737
unsafe extern "C" fn convert_bcon_bss_color_change_ie(mut bcn_frm: *mut sDot11fBeacon, mut bcn_struct: *mut sSirProbeRespBeacon) {
    if (((*(bcn_frm)).bss_color_change).present) != 0 {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"11AX: HE BSS color change present\0".as_ptr()) as *const u8));
        qdf_mem_copy((((((&raw mut (*(bcn_struct)).vendor_he_bss_color_change)) as *mut sDot11fIEbss_color_change)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_frm)).bss_color_change)) as *mut sDot11fIEbss_color_change)) as *const core::ffi::c_void), (((3u64)) as u32));
    }
}

// source line 5754
unsafe extern "C" fn sir_convert_beacon_frame2_sr_struct(mut bcn_frm: *mut sDot11fBeacon, mut bcn_struct: *mut sSirProbeRespBeacon) {
    if (((*(bcn_frm)).spatial_reuse).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(bcn_struct)).srp_ie)) as *mut sDot11fIEspatial_reuse)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_frm)).spatial_reuse)) as *mut sDot11fIEspatial_reuse)) as *const core::ffi::c_void), (((21u64)) as u32));
    }
}

// source line 5771
unsafe extern "C" fn sir_convert_beacon_frame2_t2lm_struct(mut bcn_frm: *mut sDot11fBeacon, mut bcn_struct: *mut sSirProbeRespBeacon) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut t2lm_ctx: *mut wlan_t2lm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_t2lm_context);
    let mut ie: [u8; 258] = core::mem::zeroed::<[u8; 258]>();
    let mut t2lm: wlan_t2lm_info = core::mem::zeroed::<wlan_t2lm_info>();
    let mut i: u8 = 0 as u8;
    t2lm_ctx = (((&raw mut (*(bcn_struct)).t2lm_ctx)) as *mut wlan_t2lm_context);
    qdf_mem_zero((((((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((52u64)) as u32));
    (((*(t2lm_ctx)).established_t2lm).t2lm).direction = (((4 as i32)) as u32);
    qdf_mem_zero((((((&raw mut ((*(t2lm_ctx)).upcoming_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((52u64)) as u32));
    (((*(t2lm_ctx)).upcoming_t2lm).t2lm).direction = (((4 as i32)) as u32);
    if (!(((*(bcn_frm)).num_t2lm_ie) != 0)) {
        return status;
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Number of T2LM IEs in beacon %d\0".as_ptr()) as *const u8), (((*(bcn_frm)).num_t2lm_ie) as i32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(bcn_frm)).num_t2lm_ie) as i32)))) { break '__kf_loop_1; }
            qdf_mem_zero((((((((((&raw mut (ie))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((258 as i32)) as u32));
            qdf_mem_zero((((((&raw mut (t2lm))) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((52u64)) as u32));
            (*((((&raw mut (ie))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((255 as i32)) as u8);
            (*((((&raw mut (ie))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((((*((((&raw mut (*(bcn_frm)).t2lm_ie)) as *mut sDot11fIEt2lm_ie)).wrapping_offset((i) as isize))).num_data) as i32)).wrapping_add((1 as i32)))) as u8);
            (*((((&raw mut (ie))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((109 as i32)) as u8);
            qdf_mem_copy((((((((((&raw mut (ie))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*((((&raw mut (*(bcn_frm)).t2lm_ie)) as *mut sDot11fIEt2lm_ie)).wrapping_offset((i) as isize))).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((((*((((&raw mut (*(bcn_frm)).t2lm_ie)) as *mut sDot11fIEt2lm_ie)).wrapping_offset((i) as isize))).num_data) as u32));
            qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), (((((((((&raw mut (ie))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((((((*((((&raw mut (*(bcn_frm)).t2lm_ie)) as *mut sDot11fIEt2lm_ie)).wrapping_offset((i) as isize))).num_data) as i32)).wrapping_add((3 as i32))));
            if (((((((*((((&raw mut (ie))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) > ((258 as i32))) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Invalid T2LM IE length\0".as_ptr()) as *const u8));
                return (((27 as i32)) as u32);
            }
            status = wlan_mlo_parse_t2lm_info((((((((&raw mut (ie))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((&raw mut (t2lm))) as *mut wlan_t2lm_info));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Parse T2LM IE fail\0".as_ptr()) as *const u8));
                return status;
            }
            if (((!((t2lm).mapping_switch_time_present))) && (((((t2lm).expected_duration_present) as i32)) != 0)) {
                qdf_mem_copy((((((&raw mut ((*(t2lm_ctx)).established_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((((&raw mut (t2lm))) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Parse established T2LM IE success\0".as_ptr()) as *const u8));
            } else {
                if (t2lm).mapping_switch_time_present {
                    qdf_mem_copy((((((&raw mut ((*(t2lm_ctx)).upcoming_t2lm).t2lm)) as *mut wlan_t2lm_info)) as *mut core::ffi::c_void), (((((&raw mut (t2lm))) as *mut wlan_t2lm_info)) as *const core::ffi::c_void), (((52u64)) as u32));
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"Parse upcoming T2LM IE success\0".as_ptr()) as *const u8));
                }
            }
            __qdf_trace_noop((((53 as i32)) as u32), ((b"Parse T2LM IE success\0".as_ptr()) as *const u8));
        }
    }
    return status;
}

// source line 5841
unsafe extern "C" fn sir_convert_beacon_frame2_mlo_struct(mut pframe: *mut u8, mut nframe: u32, mut bcn_frm: *mut sDot11fBeacon, mut bcn_struct: *mut sSirProbeRespBeacon) -> u32 {
    let mut ml_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sta_prof: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ml_ie_total_len: u64 = 0 as u64;
    let mut common_info_len: u8 = (0 as u8);
    let mut partner_info: mlo_partner_info = core::mem::zeroed::<mlo_partner_info>();
    let mut status: u32 = (0 as u32);
    let mut bpcc: u8 = 0 as u8;
    let mut bpcc_found: bool = false;
    let mut ext_mld_cap_found: bool = ((0 as i32)) != 0;
    let mut ext_mld_cap: u16 = (0 as u16);
    if (((*(bcn_frm)).mlo_ie).present) != 0 {
        status = util_find_mlie((pframe).wrapping_offset(((12 as i32)) as isize), ((((nframe).wrapping_sub((((12 as i32)) as u32)))) as u64), (((&raw mut (ml_ie))) as *mut *mut u8), (((&raw mut (ml_ie_total_len))) as *mut u64));
        if (((0 as u32)) == (status)) {
            status = util_get_bvmlie_persta_partner_info(ml_ie, ml_ie_total_len, (((&raw mut (partner_info))) as *mut mlo_partner_info), ((((1 as i32)).wrapping_neg()) as u8));
            if (((0 as u32)) != (status)) {
                return status;
            }
            (((*(bcn_struct)).mlo_ie).mlo_ie).num_sta_profile = (((partner_info).num_partner_links) as u16);
            util_get_mlie_common_info_len(ml_ie, ml_ie_total_len, (((&raw mut (common_info_len))) as *mut u8));
            sta_prof = ((ml_ie).wrapping_offset(((5u64)) as isize)).wrapping_offset((((common_info_len) as i32)) as isize);
            lim_store_mlo_ie_raw_info(ml_ie, sta_prof, ((ml_ie_total_len) as u32), (((&raw mut ((*(bcn_struct)).mlo_ie).mlo_ie)) as *mut wlan_mlo_ie));
            util_get_bvmlie_ext_mld_cap_op_info(ml_ie, ml_ie_total_len, (((&raw mut (ext_mld_cap_found))) as *mut bool), (((&raw mut (ext_mld_cap))) as *mut u16));
            if ext_mld_cap_found {
                ext_mld_capab_and_op::__bf_set_rec_max_simultaneous_links((((&raw mut (((*(bcn_struct)).mlo_ie).mlo_ie).ext_mld_capab_and_op_info)) as *mut ext_mld_capab_and_op), ((((((((ext_mld_cap) as i32)) >> (((1 as i32)) as u32))) & ((15 as i32)))) as u16));
            }
            util_get_bvmlie_bssparamchangecnt(ml_ie, ml_ie_total_len, (((&raw mut (bpcc_found))) as *mut bool), (((&raw mut (bpcc))) as *mut u8));
            wlan_mlo_ie::__bf_set_bss_param_change_cnt_present((((&raw mut ((*(bcn_struct)).mlo_ie).mlo_ie)) as *mut wlan_mlo_ie), ((bpcc_found) as u16));
            (((*(bcn_struct)).mlo_ie).mlo_ie).bss_param_change_count = bpcc;
            ((*(bcn_struct)).mlo_ie).mlo_ie_present = ((1 as i32)) != 0;
        }
    }
    return status;
}

// source line 5911
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sir_convert_beacon_frame2_struct(mut mac: *mut mac_context, mut pFrame: *mut u8, mut pBeaconStruct: *mut sSirProbeRespBeacon) -> u32 {
    let mut pBeacon: *mut sDot11fBeacon = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fBeacon);
    let mut status: u32 = 0 as u32;
    let mut nPayload: u32 = 0 as u32;
    let mut pPayload: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pHdr: *mut sSirMacMgmtHdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacMgmtHdr);
    let mut freq: u32 = 0 as u32;
    pPayload = (*(((pFrame) as *mut packetmeta))).mpdu_data_ptr;
    nPayload = (*(((pFrame) as *mut packetmeta))).mpdu_data_len;
    pHdr = (((*(((pFrame) as *mut packetmeta))).mpdu_hdr_ptr) as *mut sSirMacMgmtHdr);
    freq = (*(((pFrame) as *mut packetmeta))).frequency;
    qdf_mem_zero(((((pBeaconStruct) as *mut u8)) as *mut core::ffi::c_void), (((5840u64)) as u32));
    pBeacon = ((qdf_mem_malloc_atomic_fl((4208u64), ((b"sir_convert_beacon_frame2_struct\0".as_ptr()) as *const u8), (((5929 as i32)) as u32))) as *mut sDot11fBeacon);
    if (!(!(pBeacon).is_null())) {
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pHdr)).sa)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    status = dot11f_unpack_beacon(((mac) as *mut core::ffi::c_void), pPayload, nPayload, pBeacon, ((0 as i32)) != 0);
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse Beacon IEs (0x%08x, %d bytes):\0".as_ptr()) as *const u8), ((b"sir_convert_beacon_frame2_struct\0".as_ptr()) as *const u8), status, nPayload);
        qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), ((pPayload) as *mut core::ffi::c_void), ((nPayload) as i32));
        __qdf_mem_free(((pBeacon) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    status = lim_strip_and_decode_eht_op((pPayload).wrapping_offset(((12 as i32)) as isize), ((((nPayload).wrapping_sub((((12 as i32)) as u32)))) as u16), (((&raw mut (*(pBeacon)).eht_op)) as *mut sDot11fIEeht_op), (*(pBeacon)).VHTOperation, (*(pBeacon)).he_op, (*(pBeacon)).HTInfo);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract eht op\0".as_ptr()) as *const u8), ((b"sir_convert_beacon_frame2_struct\0".as_ptr()) as *const u8));
        __qdf_mem_free(((pBeacon) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    status = lim_strip_and_decode_eht_cap((pPayload).wrapping_offset(((12 as i32)) as isize), ((((nPayload).wrapping_sub((((12 as i32)) as u32)))) as u16), (((&raw mut (*(pBeacon)).eht_cap)) as *mut sDot11fIEeht_cap), (*(pBeacon)).he_cap, ((freq) as u16), ((0 as i32)) != 0);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract eht cap\0".as_ptr()) as *const u8), ((b"sir_convert_beacon_frame2_struct\0".as_ptr()) as *const u8));
        __qdf_mem_free(((pBeacon) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    status = lim_strip_and_decode_tpe_ie((pPayload).wrapping_offset(((12 as i32)) as isize), ((((nPayload).wrapping_sub((((12 as i32)) as u32)))) as u16), (((&raw mut (*(pBeacon)).transmit_power_env)) as *mut sDot11fIEtransmit_power_env), (((&raw mut (*(pBeacon)).num_transmit_power_env)) as *mut u16));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract tpe IE\0".as_ptr()) as *const u8), ((b"sir_convert_beacon_frame2_struct\0".as_ptr()) as *const u8));
        __qdf_mem_free(((pBeacon) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy((((((((&raw mut (*(pBeaconStruct)).timeStamp)) as *mut u32)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(pBeacon)).TimeStamp)) as *mut sDot11fFfTimeStamp)) as *mut u8)) as *const core::ffi::c_void), (((8u64)) as u32));
    (*(pBeaconStruct)).beaconInterval = ((*(pBeacon)).BeaconInterval).interval;
    sSirMacCapabilityInfo::__bf_set_ess((((&raw mut (*(pBeaconStruct)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_ess((((&raw mut (*(pBeacon)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_ibss((((&raw mut (*(pBeaconStruct)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_ibss((((&raw mut (*(pBeacon)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_cfPollable((((&raw mut (*(pBeaconStruct)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_cfPollable((((&raw mut (*(pBeacon)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_cfPollReq((((&raw mut (*(pBeaconStruct)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_cfPollReq((((&raw mut (*(pBeacon)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_privacy((((&raw mut (*(pBeaconStruct)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_privacy((((&raw mut (*(pBeacon)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_shortPreamble((((&raw mut (*(pBeaconStruct)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_shortPreamble((((&raw mut (*(pBeacon)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_criticalUpdateFlag((((&raw mut (*(pBeaconStruct)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_criticalUpdateFlag((((&raw mut (*(pBeacon)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_channelAgility((((&raw mut (*(pBeaconStruct)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_channelAgility((((&raw mut (*(pBeacon)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_spectrumMgt((((&raw mut (*(pBeaconStruct)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_spectrumMgt((((&raw mut (*(pBeacon)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_qos((((&raw mut (*(pBeaconStruct)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_qos((((&raw mut (*(pBeacon)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_shortSlotTime((((&raw mut (*(pBeaconStruct)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_shortSlotTime((((&raw mut (*(pBeacon)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_apsd((((&raw mut (*(pBeaconStruct)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_apsd((((&raw mut (*(pBeacon)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_rrm((((&raw mut (*(pBeaconStruct)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_rrm((((&raw mut (*(pBeacon)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_dsssOfdm((((&raw mut (*(pBeaconStruct)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_dsssOfdm((((&raw mut (*(pBeacon)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_delayedBA((((&raw mut (*(pBeaconStruct)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_delayedBA((((&raw mut (*(pBeacon)).Capabilities)) as *const sDot11fFfCapabilities)));
    sSirMacCapabilityInfo::__bf_set_immediateBA((((&raw mut (*(pBeaconStruct)).capabilityInfo)) as *mut sSirMacCapabilityInfo), sDot11fFfCapabilities::__bf_get_immediateBA((((&raw mut (*(pBeacon)).Capabilities)) as *const sDot11fFfCapabilities)));
    if (!((((*(pBeacon)).SSID).present) != 0)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Mandatory IE SSID not present!\0".as_ptr()) as *const u8));
    } else {
        (*(pBeaconStruct)).ssidPresent = (((1 as i32)) as u8);
        convert_ssid(mac, (((&raw mut (*(pBeaconStruct)).ssId)) as *mut sSirMacSSid), (((&raw mut (*(pBeacon)).SSID)) as *mut sDot11fIESSID));
    }
    if (!((((*(pBeacon)).SuppRates).present) != 0)) {
        __qdf_trace_noop_ret((((53 as i32)) as u32), ((b"Mandatory IE Supported Rates not present!\0".as_ptr()) as *const u8));
    } else {
        (*(pBeaconStruct)).suppRatesPresent = (((1 as i32)) as u8);
        convert_supp_rates(mac, (((&raw mut (*(pBeaconStruct)).supportedRates)) as *mut sSirMacRateSet), (((&raw mut (*(pBeacon)).SuppRates)) as *mut sDot11fIESuppRates));
    }
    if (((*(pBeacon)).ExtSuppRates).present) != 0 {
        (*(pBeaconStruct)).extendedRatesPresent = (((1 as i32)) as u8);
        convert_ext_supp_rates(mac, (((&raw mut (*(pBeaconStruct)).extendedRates)) as *mut sSirMacRateSet), (((&raw mut (*(pBeacon)).ExtSuppRates)) as *mut sDot11fIEExtSuppRates));
    }
    if (((*(pBeacon)).CFParams).present) != 0 {
        (*(pBeaconStruct)).cfPresent = (((1 as i32)) as u8);
        convert_cf_params(mac, (((&raw mut (*(pBeaconStruct)).cfParamSet)) as *mut sSirMacCfParamSet), (((&raw mut (*(pBeacon)).CFParams)) as *mut sDot11fIECFParams));
    }
    if (((*(pBeacon)).TIM).present) != 0 {
        (*(pBeaconStruct)).timPresent = (((1 as i32)) as u8);
        convert_tim(mac, (((&raw mut (*(pBeaconStruct)).tim)) as *mut sSirMacTim), (((&raw mut (*(pBeacon)).TIM)) as *mut sDot11fIETIM));
    }
    if (((*(pBeacon)).Country).present) != 0 {
        (*(pBeaconStruct)).countryInfoPresent = (((1 as i32)) as u8);
        convert_country(mac, (((&raw mut (*(pBeaconStruct)).countryInfoParam)) as *mut sSirCountryInformation), (((&raw mut (*(pBeacon)).Country)) as *mut sDot11fIECountry));
    }
    if (((*(pBeacon)).QOSCapsAp).present) != 0 {
        (*(pBeaconStruct)).qosCapabilityPresent = (((1 as i32)) as u8);
        convert_qos_caps(mac, (((&raw mut (*(pBeaconStruct)).qosCapability)) as *mut sSirMacQosCapabilityIE), (((&raw mut (*(pBeacon)).QOSCapsAp)) as *mut sDot11fIEQOSCapsAp));
    }
    if (((*(pBeacon)).EDCAParamSet).present) != 0 {
        (*(pBeaconStruct)).edcaPresent = (((1 as i32)) as u8);
        convert_edca_param(mac, (((&raw mut (*(pBeaconStruct)).edcaParams)) as *mut sSirMacEdcaParamSetIE), (((&raw mut (*(pBeacon)).EDCAParamSet)) as *mut sDot11fIEEDCAParamSet));
    }
    if (((*(pBeacon)).ChanSwitchAnn).present) != 0 {
        (*(pBeaconStruct)).channelSwitchPresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).channelSwitchIE)) as *mut sDot11fIEChanSwitchAnn)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).ChanSwitchAnn)) as *mut sDot11fIEChanSwitchAnn)) as *const core::ffi::c_void), (((4u64)) as u32));
    }
    if (((*(pBeacon)).ext_chan_switch_ann).present) != 0 {
        (*(pBeaconStruct)).ext_chan_switch_present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).ext_chan_switch)) as *mut sDot11fIEext_chan_switch_ann)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).ext_chan_switch_ann)) as *mut sDot11fIEext_chan_switch_ann)) as *const core::ffi::c_void), (((5u64)) as u32));
    }
    if (((*(pBeacon)).sec_chan_offset_ele).present) != 0 {
        (*(pBeaconStruct)).sec_chan_offset_present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).sec_chan_offset)) as *mut sDot11fIEsec_chan_offset_ele)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).sec_chan_offset_ele)) as *mut sDot11fIEsec_chan_offset_ele)) as *const core::ffi::c_void), (((2u64)) as u32));
    }
    if (((*(pBeacon)).TPCReport).present) != 0 {
        (*(pBeaconStruct)).tpcReportPresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).tpcReport)) as *mut sDot11fIETPCReport)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).TPCReport)) as *mut sDot11fIETPCReport)) as *const core::ffi::c_void), (((3u64)) as u32));
    }
    if (((*(pBeacon)).PowerConstraints).present) != 0 {
        (*(pBeaconStruct)).powerConstraintPresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).localPowerConstraint)) as *mut sDot11fIEPowerConstraints)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).PowerConstraints)) as *mut sDot11fIEPowerConstraints)) as *const core::ffi::c_void), (((2u64)) as u32));
    }
    if (((*(pBeacon)).Quiet).present) != 0 {
        (*(pBeaconStruct)).quietIEPresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).quietIE)) as *mut sDot11fIEQuiet)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).Quiet)) as *mut sDot11fIEQuiet)) as *const core::ffi::c_void), (((8u64)) as u32));
    }
    if (((*(pBeacon)).HTCaps).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).HTCaps)) as *mut sDot11fIEHTCaps)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).HTCaps)) as *mut sDot11fIEHTCaps)) as *const core::ffi::c_void), (((60u64)) as u32));
    }
    if (((*(pBeacon)).HTInfo).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).HTInfo)) as *mut sDot11fIEHTInfo)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).HTInfo)) as *mut sDot11fIEHTInfo)) as *const core::ffi::c_void), (((58u64)) as u32));
    }
    if (sDot11fIEhe_op::__bf_get_oper_info_6g_present((((&raw mut (*(pBeacon)).he_op)) as *const sDot11fIEhe_op))) != 0 {
        (*(pBeaconStruct)).chan_freq = wlan_reg_chan_band_to_freq((*(mac)).pdev, ((((*(pBeacon)).he_op).oper_info_6g).info).primary_ch, (((4 as u64)) as u8));
        (*(pBeaconStruct)).ap_power_type = __anon_rec_18587cfda5e3::__bf_get_reg_info((((&raw mut (((*(pBeacon)).he_op).oper_info_6g).info)) as *const __anon_rec_18587cfda5e3));
    } else {
        if (((*(pBeacon)).DSParams).present) != 0 {
            (*(pBeaconStruct)).dsParamsPresent = (((1 as i32)) as u8);
            (*(pBeaconStruct)).chan_freq = wlan_reg_legacy_chan_to_freq((*(mac)).pdev, ((*(pBeacon)).DSParams).curr_channel);
        } else {
            if (((*(pBeacon)).HTInfo).present) != 0 {
                (*(pBeaconStruct)).chan_freq = wlan_reg_legacy_chan_to_freq((*(mac)).pdev, ((*(pBeacon)).HTInfo).primaryChannel);
            } else {
                (*(pBeaconStruct)).chan_freq = (*(((pFrame) as *mut packetmeta))).frequency;
                __qdf_trace_noop_ret((((53 as i32)) as u32), ((b"In Beacon No Channel info\0".as_ptr()) as *const u8));
            }
        }
    }
    if (((*(pBeacon)).RSNOpaque).present) != 0 {
        (*(pBeaconStruct)).rsnPresent = (((1 as i32)) as u8);
        convert_rsn_opaque(mac, (((&raw mut (*(pBeaconStruct)).rsn)) as *mut sSirMacWpaInfo), (((&raw mut (*(pBeacon)).RSNOpaque)) as *mut sDot11fIERSNOpaque));
    }
    if (((*(pBeacon)).WPA).present) != 0 {
        (*(pBeaconStruct)).wpaPresent = (((1 as i32)) as u8);
        convert_wpa(mac, (((&raw mut (*(pBeaconStruct)).wpa)) as *mut sSirMacWpaInfo), (((&raw mut (*(pBeacon)).WPA)) as *mut sDot11fIEWPA));
    }
    if (((*(pBeacon)).WMMParams).present) != 0 {
        (*(pBeaconStruct)).wmeEdcaPresent = (((1 as i32)) as u8);
        convert_wmm_params(mac, (((&raw mut (*(pBeaconStruct)).edcaParams)) as *mut sSirMacEdcaParamSetIE), (((&raw mut (*(pBeacon)).WMMParams)) as *mut sDot11fIEWMMParams));
    }
    if (((*(pBeacon)).WMMInfoAp).present) != 0 {
        (*(pBeaconStruct)).wmeInfoPresent = (((1 as i32)) as u8);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"WMM Info present in Beacon Frame!\0".as_ptr()) as *const u8));
    }
    if (((*(pBeacon)).WMMCaps).present) != 0 {
        (*(pBeaconStruct)).wsmCapablePresent = (((1 as i32)) as u8);
    }
    if (((*(pBeacon)).ERPInfo).present) != 0 {
        (*(pBeaconStruct)).erpPresent = (((1 as i32)) as u8);
        convert_erp_info(mac, (((&raw mut (*(pBeaconStruct)).erpIEInfo)) as *mut sSirMacErpInfo), (((&raw mut (*(pBeacon)).ERPInfo)) as *mut sDot11fIEERPInfo));
    }
    if (((*(pBeacon)).MobilityDomain).present) != 0 {
        (*(pBeaconStruct)).mdiePresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((((((&raw mut (*(pBeaconStruct)).mdie)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut ((*(pBeacon)).MobilityDomain).MDID)) as *mut u16)) as *mut u8)) as *const core::ffi::c_void), (((2u64)) as u32));
        (*((((&raw mut (*(pBeaconStruct)).mdie)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((sDot11fIEMobilityDomain::__bf_get_overDSCap((((&raw mut (*(pBeacon)).MobilityDomain)) as *const sDot11fIEMobilityDomain))) as i32)) | (((((sDot11fIEMobilityDomain::__bf_get_resourceReqCap((((&raw mut (*(pBeacon)).MobilityDomain)) as *const sDot11fIEMobilityDomain))) as i32)) << (((1 as i32)) as u32))))) as u8);
    }
    if (((*(pBeacon)).ESEVersion).present) != 0 {
        (*(pBeaconStruct)).is_ese_ver_ie_present = (((1 as i32)) as u8);
    }
    if (((*(pBeacon)).ESETxmitPower).present) != 0 {
        ((*(pBeaconStruct)).eseTxPwr).present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).eseTxPwr)) as *mut sDot11fIEESETxmitPower)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).ESETxmitPower)) as *mut sDot11fIEESETxmitPower)) as *const core::ffi::c_void), (((3u64)) as u32));
    }
    if (((*(pBeacon)).QBSSLoad).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).QBSSLoad)) as *mut sDot11fIEQBSSLoad)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).QBSSLoad)) as *mut sDot11fIEQBSSLoad)) as *const core::ffi::c_void), (((8u64)) as u32));
    }
    if (((*(pBeacon)).VHTCaps).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (((16u64)) as u32));
    }
    if (((*(pBeacon)).VHTOperation).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *const core::ffi::c_void), (((6u64)) as u32));
    }
    if (((*(pBeacon)).VHTExtBssLoad).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).VHTExtBssLoad)) as *mut sDot11fIEVHTExtBssLoad)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).VHTExtBssLoad)) as *mut sDot11fIEVHTExtBssLoad)) as *const core::ffi::c_void), (((6u64)) as u32));
    }
    if (((*(pBeacon)).OperatingMode).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).OperatingMode)) as *mut sDot11fIEOperatingMode)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).OperatingMode)) as *mut sDot11fIEOperatingMode)) as *const core::ffi::c_void), (((2u64)) as u32));
    }
    if (((*(pBeacon)).WiderBWChanSwitchAnn).present) != 0 {
        (*(pBeaconStruct)).WiderBWChanSwitchAnnPresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).WiderBWChanSwitchAnn)) as *mut sDot11fIEWiderBWChanSwitchAnn)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).WiderBWChanSwitchAnn)) as *mut sDot11fIEWiderBWChanSwitchAnn)) as *const core::ffi::c_void), (((4u64)) as u32));
    }
    (*(pBeaconStruct)).Vendor1IEPresent = ((*(pBeacon)).Vendor1IE).present;
    (*(pBeaconStruct)).Vendor3IEPresent = ((*(pBeacon)).Vendor3IE).present;
    ((*(pBeaconStruct)).vendor_vht_ie).present = ((*(pBeacon)).vendor_vht_ie).present;
    if (((*(pBeacon)).vendor_vht_ie).present) != 0 {
        ((*(pBeaconStruct)).vendor_vht_ie).sub_type = ((*(pBeacon)).vendor_vht_ie).sub_type;
    }
    if ((((*(pBeacon)).vendor_vht_ie).VHTCaps).present) != 0 {
        qdf_mem_copy((((((&raw mut ((*(pBeaconStruct)).vendor_vht_ie).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *mut core::ffi::c_void), (((((&raw mut ((*(pBeacon)).vendor_vht_ie).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (((16u64)) as u32));
    }
    if ((((*(pBeacon)).vendor_vht_ie).VHTOperation).present) != 0 {
        qdf_mem_copy((((((&raw mut ((*(pBeaconStruct)).vendor_vht_ie).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *const core::ffi::c_void), (((6u64)) as u32));
    }
    if (((*(pBeacon)).hs20vendor_ie).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).hs20vendor_ie)) as *mut sDot11fIEhs20vendor_ie)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).hs20vendor_ie)) as *mut sDot11fIEhs20vendor_ie)) as *const core::ffi::c_void), (((2 as u64)) as u32));
        if (sDot11fIEhs20vendor_ie::__bf_get_hs_id_present((((&raw mut (*(pBeacon)).hs20vendor_ie)) as *const sDot11fIEhs20vendor_ie))) != 0 {
            qdf_mem_copy((((((&raw mut ((*(pBeaconStruct)).hs20vendor_ie).hs_id)) as *mut __anon_rec_e14e4bedb65a)) as *mut core::ffi::c_void), (((((&raw mut ((*(pBeacon)).hs20vendor_ie).hs_id)) as *mut __anon_rec_e14e4bedb65a)) as *const core::ffi::c_void), (((2u64)) as u32));
        }
    }
    if (((*(pBeacon)).OBSSScanParameters).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).obss_scanparams)) as *mut sDot11fIEOBSSScanParameters)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).OBSSScanParameters)) as *mut sDot11fIEOBSSScanParameters)) as *const core::ffi::c_void), (((16u64)) as u32));
    }
    if (((*(pBeacon)).MBO_IE).present) != 0 {
        (*(pBeaconStruct)).MBO_IE_present = ((1 as i32)) != 0;
        if ((((*(pBeacon)).MBO_IE).cellular_data_cap).present) != 0 {
            (*(pBeaconStruct)).MBO_capability = (((*(pBeacon)).MBO_IE).cellular_data_cap).cellular_connectivity;
        }
        if ((((*(pBeacon)).MBO_IE).assoc_disallowed).present) != 0 {
            (*(pBeaconStruct)).assoc_disallowed = ((1 as i32)) != 0;
            (*(pBeaconStruct)).assoc_disallowed_reason = (((*(pBeacon)).MBO_IE).assoc_disallowed).reason_code;
        }
    }
    if (((*(pBeacon)).qcn_ie).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).qcn_ie)) as *mut sDot11fIEqcn_ie)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).qcn_ie)) as *mut sDot11fIEqcn_ie)) as *const core::ffi::c_void), (((44u64)) as u32));
    }
    if (((*(pBeacon)).he_cap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).he_cap)) as *mut sDot11fIEhe_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).he_cap)) as *mut sDot11fIEhe_cap)) as *const core::ffi::c_void), (((60u64)) as u32));
    }
    if (((*(pBeacon)).he_op).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).he_op)) as *mut sDot11fIEhe_op)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).he_op)) as *mut sDot11fIEhe_op)) as *const core::ffi::c_void), (((18u64)) as u32));
    }
    if (((*(pBeacon)).eht_cap).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).eht_cap)) as *mut sDot11fIEeht_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).eht_cap)) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (((92u64)) as u32));
    }
    if (((*(pBeacon)).eht_op).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).eht_op)) as *mut sDot11fIEeht_op)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).eht_op)) as *mut sDot11fIEeht_op)) as *const core::ffi::c_void), (((12u64)) as u32));
    }
    (*(pBeaconStruct)).num_transmit_power_env = (((*(pBeacon)).num_transmit_power_env) as u8);
    if ((*(pBeacon)).num_transmit_power_env) != 0 {
        qdf_mem_copy((((((&raw mut (*(pBeaconStruct)).transmit_power_env)) as *mut sDot11fIEtransmit_power_env)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeacon)).transmit_power_env)) as *mut sDot11fIEtransmit_power_env)) as *const core::ffi::c_void), (((((((*(pBeacon)).num_transmit_power_env) as u64)).wrapping_mul((27u64)))) as u32));
    }
    convert_bcon_bss_color_change_ie(pBeacon, pBeaconStruct);
    sir_convert_beacon_frame2_mlo_struct(pPayload, nPayload, pBeacon, pBeaconStruct);
    sir_convert_beacon_frame2_t2lm_struct(pBeacon, pBeaconStruct);
    sir_convert_beacon_frame2_sr_struct(pBeacon, pBeaconStruct);
    __qdf_mem_free(((pBeacon) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 6330
unsafe extern "C" fn update_ftie_in_fils_conf(mut auth: *mut sDot11fAuthentication, mut auth_frame: *mut sSirMacAuthFrameBody) {
    if (((*(auth)).FTInfo).present) != 0 {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"FT-FILS: r0kh_len:%d r1kh_present:%d\0".as_ptr()) as *const u8), (((((*(auth)).FTInfo).R0KH_ID).num_PMK_R0_ID) as i32), (((((*(auth)).FTInfo).R1KH_ID).present) as i32));
        core::ptr::write_unaligned(((&raw mut (*((sSirMacAuthFrameBody::__fld_ptr_ft_ie(((auth_frame) as *mut sSirMacAuthFrameBody))) as *mut mac_ft_ie)).present)) as *mut bool, ((1 as i32)) != 0);
        if ((((*(auth)).FTInfo).R1KH_ID).present) != 0 {
            qdf_mem_copy((((((&raw mut (*((sSirMacAuthFrameBody::__fld_ptr_ft_ie(((auth_frame) as *mut sSirMacAuthFrameBody))) as *mut mac_ft_ie)).r1kh_id)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*(auth)).FTInfo).R1KH_ID).PMK_R1_ID)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        }
        if ((((*(auth)).FTInfo).R0KH_ID).present) != 0 {
            qdf_mem_copy((((((&raw mut (*((sSirMacAuthFrameBody::__fld_ptr_ft_ie(((auth_frame) as *mut sSirMacAuthFrameBody))) as *mut mac_ft_ie)).r0kh_id)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*(auth)).FTInfo).R0KH_ID).PMK_R0_ID)) as *mut u8)) as *const core::ffi::c_void), (((((*(auth)).FTInfo).R0KH_ID).num_PMK_R0_ID) as u32));
            core::ptr::write_unaligned(((&raw mut (*((sSirMacAuthFrameBody::__fld_ptr_ft_ie(((auth_frame) as *mut sSirMacAuthFrameBody))) as *mut mac_ft_ie)).r0kh_id_len)) as *mut u8, (((*(auth)).FTInfo).R0KH_ID).num_PMK_R0_ID);
        }
        if (core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((sSirMacAuthFrameBody::__fld_ptr_ft_ie(((auth_frame) as *mut sSirMacAuthFrameBody))) as *mut mac_ft_ie)).gtk_ie)) as *mut mac_ft_gtk_ie)).present)) as *const u8)) != 0 {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"FT-FILS: GTK present\0".as_ptr()) as *const u8));
            qdf_mem_copy((((((&raw mut (*((sSirMacAuthFrameBody::__fld_ptr_ft_ie(((auth_frame) as *mut sSirMacAuthFrameBody))) as *mut mac_ft_ie)).gtk_ie)) as *mut mac_ft_gtk_ie)) as *mut core::ffi::c_void), (((((&raw mut ((*(auth)).FTInfo).GTK)) as *mut sDot11fIEGTK)) as *const core::ffi::c_void), (((46u64)) as u32));
        }
        if (core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((sSirMacAuthFrameBody::__fld_ptr_ft_ie(((auth_frame) as *mut sSirMacAuthFrameBody))) as *mut mac_ft_ie)).igtk_ie)) as *mut mac_ft_igtk_ie)).present)) as *const u8)) != 0 {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"FT-FILS: IGTK present\0".as_ptr()) as *const u8));
            qdf_mem_copy((((((&raw mut (*((sSirMacAuthFrameBody::__fld_ptr_ft_ie(((auth_frame) as *mut sSirMacAuthFrameBody))) as *mut mac_ft_ie)).igtk_ie)) as *mut mac_ft_igtk_ie)) as *mut core::ffi::c_void), (((((&raw mut ((*(auth)).FTInfo).IGTK)) as *mut sDot11fIEIGTK)) as *const core::ffi::c_void), (((34u64)) as u32));
        }
        qdf_mem_copy((((((&raw mut (*((sSirMacAuthFrameBody::__fld_ptr_ft_ie(((auth_frame) as *mut sSirMacAuthFrameBody))) as *mut mac_ft_ie)).anonce)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(auth)).FTInfo).Anonce)) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*((sSirMacAuthFrameBody::__fld_ptr_ft_ie(((auth_frame) as *mut sSirMacAuthFrameBody))) as *mut mac_ft_ie)).snonce)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(auth)).FTInfo).Snonce)) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*((sSirMacAuthFrameBody::__fld_ptr_ft_ie(((auth_frame) as *mut sSirMacAuthFrameBody))) as *mut mac_ft_ie)).mic)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(auth)).FTInfo).MIC)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
        core::ptr::write_unaligned(((&raw mut (*((sSirMacAuthFrameBody::__fld_ptr_ft_ie(((auth_frame) as *mut sSirMacAuthFrameBody))) as *mut mac_ft_ie)).element_count)) as *mut u8, ((sDot11fIEFTInfo::__bf_get_IECount((((&raw mut (*(auth)).FTInfo)) as *const sDot11fIEFTInfo))) as u8));
    }
}

// source line 6392
unsafe extern "C" fn sir_update_auth_frame2_struct_fils_conf(mut auth: *mut sDot11fAuthentication, mut auth_frame: *mut sSirMacAuthFrameBody) {
    if ((((((*(auth)).AuthAlgo).algo) as i32)) != ((4 as i32))) {
        return;
    }
    if (((*(auth)).fils_assoc_delay_info).present) != 0 {
        core::ptr::write_unaligned(((&raw mut (*(auth_frame)).assoc_delay_info)) as *mut u8, ((*(auth)).fils_assoc_delay_info).assoc_delay_info);
    }
    if (((*(auth)).fils_session).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(auth_frame)).session)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(auth)).fils_session).session)) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u32));
    }
    if (((*(auth)).fils_nonce).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(auth_frame)).nonce)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(auth)).fils_nonce).nonce)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    }
    if (((*(auth)).fils_wrapped_data).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(auth_frame)).wrapped_data)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(auth)).fils_wrapped_data).wrapped_data)) as *mut u8)) as *const core::ffi::c_void), ((((*(auth)).fils_wrapped_data).num_wrapped_data) as u32));
        core::ptr::write_unaligned(((&raw mut (*(auth_frame)).wrapped_data_len)) as *mut u8, ((*(auth)).fils_wrapped_data).num_wrapped_data);
    }
    if (((*(auth)).RSNOpaque).present) != 0 {
        qdf_mem_copy((((((&raw mut (*(((&raw mut (*(auth_frame)).rsn_ie)) as *mut sSirMacWpaInfo)).info)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(auth)).RSNOpaque).data)) as *mut u8)) as *const core::ffi::c_void), ((((*(auth)).RSNOpaque).num_data) as u32));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(auth_frame)).rsn_ie)) as *mut sSirMacWpaInfo)).length)) as *mut u8, ((*(auth)).RSNOpaque).num_data);
    }
    update_ftie_in_fils_conf(auth, auth_frame);
}

// source line 6433
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sir_convert_auth_frame2_struct(mut mac: *mut mac_context, mut pFrame: *mut u8, mut nFrame: u32, mut pAuth: *mut sSirMacAuthFrameBody) -> u32 {
    static mut auth: sDot11fAuthentication = unsafe { core::mem::zeroed() };
    let mut status: u32 = 0 as u32;
    qdf_mem_zero(((((pAuth) as *mut u8)) as *mut core::ffi::c_void), (((1023u64)) as u32));
    status = dot11f_unpack_authentication(((mac) as *mut core::ffi::c_void), pFrame, nFrame, (((&raw mut (auth))) as *mut sDot11fAuthentication), ((0 as i32)) != 0);
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse an Authentication frame (0x%08x, %d bytes):\0".as_ptr()) as *const u8), ((b"sir_convert_auth_frame2_struct\0".as_ptr()) as *const u8), status, nFrame);
        qdf_trace_hex_dump((((53 as i32)) as u32), (((2 as i32)) as u32), ((pFrame) as *mut core::ffi::c_void), ((nFrame) as i32));
        return (((16 as i32)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"There were warnings while unpacking an Authentication frame (0x%08x, %d bytes):\0".as_ptr()) as *const u8), status, nFrame);
        }
    }
    core::ptr::write_unaligned(((&raw mut (*(pAuth)).authAlgoNumber)) as *mut u16, ((auth).AuthAlgo).algo);
    core::ptr::write_unaligned(((&raw mut (*(pAuth)).authTransactionSeqNumber)) as *mut u16, ((auth).AuthSeqNo).no);
    core::ptr::write_unaligned(((&raw mut (*(pAuth)).authStatusCode)) as *mut u16, ((auth).Status).status);
    if (((auth).ChallengeText).present) != 0 {
        core::ptr::write_unaligned(((&raw mut (*(pAuth)).r#type)) as *mut u8, (((16 as i32)) as u8));
        core::ptr::write_unaligned(((&raw mut (*(pAuth)).length)) as *mut u8, ((auth).ChallengeText).num_text);
        qdf_mem_copy((((((&raw mut (*(pAuth)).challengeText)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((auth).ChallengeText).text)) as *mut u8)) as *const core::ffi::c_void), ((((auth).ChallengeText).num_text) as u32));
    }
    core::ptr::write_unaligned(((&raw mut (*(pAuth)).is_mlo_ie_present)) as *mut bool, (((auth).mlo_ie).present) != 0);
    if (((((core::ptr::read_unaligned(((&raw mut (*(pAuth)).is_mlo_ie_present)) as *const bool)) as i32)) != 0) && (((((((auth).mlo_ie).num_data) as i32)) >= ((9 as i32))))) {
        qdf_copy_macaddr((((&raw mut (*(pAuth)).peer_mld)) as *mut qdf_mac_addr), ((((((((&raw mut ((auth).mlo_ie).data)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    }
    sir_update_auth_frame2_struct_fils_conf((((&raw mut (auth))) as *mut sDot11fAuthentication), pAuth);
    return (0 as u32);
}

// source line 6488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sir_convert_addts_rsp2_struct(mut mac: *mut mac_context, mut pFrame: *mut u8, mut nFrame: u32, mut pAddTs: *mut sSirAddtsRspInfo) -> u32 {
    let mut addts: sDot11fAddTSResponse = { let mut __init: sDot11fAddTSResponse = core::mem::zeroed();
__init.Category.category = (0 as u8);
__init };
    let mut wmmaddts: sDot11fWMMAddTSResponse = { let mut __init: sDot11fWMMAddTSResponse = core::mem::zeroed();
__init.Category.category = (0 as u8);
__init };
    let mut j: u8 = 0 as u8;
    let mut i: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    if (((1 as i32)) != ((((*((pFrame).wrapping_offset(((1 as i32)) as isize)))) as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Action of %d; this is not supported & is probably an error\0".as_ptr()) as *const u8), ((b"sir_convert_addts_rsp2_struct\0".as_ptr()) as *const u8), (((*((pFrame).wrapping_offset(((1 as i32)) as isize)))) as i32));
        return (((16 as i32)) as u32);
    }
    qdf_mem_zero(((((pAddTs) as *mut u8)) as *mut core::ffi::c_void), (((188u64)) as u32));
    qdf_mem_zero((((((((&raw mut (addts))) as *mut sDot11fAddTSResponse)) as *mut u8)) as *mut core::ffi::c_void), (((380u64)) as u32));
    qdf_mem_zero((((((((&raw mut (wmmaddts))) as *mut sDot11fWMMAddTSResponse)) as *mut u8)) as *mut core::ffi::c_void), (((72u64)) as u32));
    match (((((*(pFrame))) as i32)) as i128) {
        1 => '__kf_sw_1: {
            status = dot11f_unpack_add_ts_response(((mac) as *mut core::ffi::c_void), pFrame, nFrame, (((&raw mut (addts))) as *mut sDot11fAddTSResponse), ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            status = dot11f_unpack_wmm_add_ts_response(((mac) as *mut core::ffi::c_void), pFrame, nFrame, (((&raw mut (wmmaddts))) as *mut sDot11fWMMAddTSResponse), ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Category of %d; this is not supported & is probably an error\0".as_ptr()) as *const u8), ((b"sir_convert_addts_rsp2_struct\0".as_ptr()) as *const u8), (((*(pFrame))) as i32));
            return (((16 as i32)) as u32);
        },
    }
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse an Add TS Response frame (0x%08x, %d bytes):\0".as_ptr()) as *const u8), ((b"sir_convert_addts_rsp2_struct\0".as_ptr()) as *const u8), status, nFrame);
        qdf_trace_hex_dump((((53 as i32)) as u32), (((2 as i32)) as u32), ((pFrame) as *mut core::ffi::c_void), ((nFrame) as i32));
        return (((16 as i32)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"There were warnings while unpacking an Add TS Response frame (0x%08x,%d bytes):\0".as_ptr()) as *const u8), status, nFrame);
        }
    }
    if (((1 as i32)) == ((((*(pFrame))) as i32))) {
        (*(pAddTs)).dialogToken = ((addts).DialogToken).token;
        (*(pAddTs)).status = ((((addts).Status).status) as u32);
        if (((addts).TSDelay).present) != 0 {
            convert_ts_delay(mac, (((&raw mut (*(pAddTs)).delay)) as *mut sSirMacTsDelayIE), (((&raw mut (addts).TSDelay)) as *mut sDot11fIETSDelay));
        }
        if (((((*(pAddTs)).status) == ((((47 as i32)) as u32)))) && ((!((((addts).TSDelay).present) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Missing TSDelay IE\0".as_ptr()) as *const u8), ((b"sir_convert_addts_rsp2_struct\0".as_ptr()) as *const u8));
        }
        if (((addts).TSPEC).present) != 0 {
            convert_tspec(mac, (((&raw mut (*(pAddTs)).tspec)) as *mut mac_tspec_ie), (((&raw mut (addts).TSPEC)) as *mut sDot11fIETSPEC));
        } else {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mandatory TSPEC element missing in Add TS Response\0".as_ptr()) as *const u8), ((b"sir_convert_addts_rsp2_struct\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if ((addts).num_TCLAS) != 0 {
            (*(pAddTs)).numTclas = (((addts).num_TCLAS) as u8);
            {
                i = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                    if !(((((i) as i32)) < ((((addts).num_TCLAS) as i32)))) { break '__kf_loop_2; }
                    if (((0 as u32)) != (convert_tclas(mac, (((((((&raw mut (*(pAddTs)).tclasInfo)) as *mut sSirTclasInfo)).wrapping_offset((i) as isize))) as *mut sSirTclasInfo), (((((((&raw mut (addts).TCLAS)) as *mut sDot11fIETCLAS)).wrapping_offset((i) as isize))) as *mut sDot11fIETCLAS)))) {
                        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to convert a TCLAS IE\0".as_ptr()) as *const u8), ((b"sir_convert_addts_rsp2_struct\0".as_ptr()) as *const u8));
                        return (((16 as i32)) as u32);
                    }
                }
            }
        }
        if (((addts).TCLASSPROC).present) != 0 {
            sSirAddtsRspInfo::__bf_set_tclasProcPresent(((pAddTs) as *mut sSirAddtsRspInfo), (((1 as i32)) as u8));
            (*(pAddTs)).tclasProc = ((addts).TCLASSPROC).processing;
        }
        if (((addts).ESETrafStrmMet).present) != 0 {
            sSirAddtsRspInfo::__bf_set_tsmPresent(((pAddTs) as *mut sSirAddtsRspInfo), (((1 as i32)) as u8));
            qdf_mem_copy((((((&raw mut ((*(pAddTs)).tsmIE).tsid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((addts).ESETrafStrmMet).tsid)) as *mut u8)) as *const core::ffi::c_void), (((4u64)) as u32));
        }
        if (((addts).Schedule).present) != 0 {
            sSirAddtsRspInfo::__bf_set_schedulePresent(((pAddTs) as *mut sSirAddtsRspInfo), (((1 as i32)) as u8));
            convert_schedule(mac, (((&raw mut (*(pAddTs)).schedule)) as *mut sSirMacScheduleIE), (((&raw mut (addts).Schedule)) as *mut sDot11fIESchedule));
        }
        if (((addts).WMMSchedule).present) != 0 {
            sSirAddtsRspInfo::__bf_set_schedulePresent(((pAddTs) as *mut sSirAddtsRspInfo), (((1 as i32)) as u8));
            convert_wmm_schedule(mac, (((&raw mut (*(pAddTs)).schedule)) as *mut sSirMacScheduleIE), (((&raw mut (addts).WMMSchedule)) as *mut sDot11fIEWMMSchedule));
        }
        if (((addts).WMMTSPEC).present) != 0 {
            sSirAddtsRspInfo::__bf_set_wsmTspecPresent(((pAddTs) as *mut sSirAddtsRspInfo), (((1 as i32)) as u8));
            convert_wmmtspec(mac, (((&raw mut (*(pAddTs)).tspec)) as *mut mac_tspec_ie), (((&raw mut (addts).WMMTSPEC)) as *mut sDot11fIEWMMTSPEC));
        }
        if ((addts).num_WMMTCLAS) != 0 {
            j = (((((((*(pAddTs)).numTclas) as i32)).wrapping_add((((addts).num_WMMTCLAS) as i32)))) as u8);
            if (((2 as i32)) < (((j) as i32))) {
                j = (((2 as i32)) as u8);
            }
            {
                i = (((*(pAddTs)).numTclas) as u16);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                    if !(((((i) as i32)) < (((j) as i32)))) { break '__kf_loop_3; }
                    if (((0 as u32)) != (convert_wmmtclas(mac, (((((((&raw mut (*(pAddTs)).tclasInfo)) as *mut sSirTclasInfo)).wrapping_offset((i) as isize))) as *mut sSirTclasInfo), (((((((&raw mut (addts).WMMTCLAS)) as *mut sDot11fIEWMMTCLAS)).wrapping_offset((i) as isize))) as *mut sDot11fIEWMMTCLAS)))) {
                        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to convert a TCLAS IE\0".as_ptr()) as *const u8), ((b"sir_convert_addts_rsp2_struct\0".as_ptr()) as *const u8));
                        return (((16 as i32)) as u32);
                    }
                }
            }
        }
        if (((addts).WMMTCLASPROC).present) != 0 {
            sSirAddtsRspInfo::__bf_set_tclasProcPresent(((pAddTs) as *mut sSirAddtsRspInfo), (((1 as i32)) as u8));
            (*(pAddTs)).tclasProc = ((addts).WMMTCLASPROC).processing;
        }
        if (((((1 as i32)) < ((((*(pAddTs)).numTclas) as i32)))) && ((!((sSirAddtsRspInfo::__bf_get_tclasProcPresent(((pAddTs) as *const sSirAddtsRspInfo))) != 0)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %d TCLAS IE but not TCLASPROC IE\0".as_ptr()) as *const u8), ((b"sir_convert_addts_rsp2_struct\0".as_ptr()) as *const u8), (((*(pAddTs)).numTclas) as i32));
            return (((16 as i32)) as u32);
        }
    } else {
        (*(pAddTs)).dialogToken = ((wmmaddts).DialogToken).token;
        (*(pAddTs)).status = ((((wmmaddts).StatusCode).statusCode) as u32);
        if (((wmmaddts).WMMTSPEC).present) != 0 {
            sSirAddtsRspInfo::__bf_set_wmeTspecPresent(((pAddTs) as *mut sSirAddtsRspInfo), (((1 as i32)) as u8));
            convert_wmmtspec(mac, (((&raw mut (*(pAddTs)).tspec)) as *mut mac_tspec_ie), (((&raw mut (wmmaddts).WMMTSPEC)) as *mut sDot11fIEWMMTSPEC));
        } else {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mandatory WME TSPEC element missing!\0".as_ptr()) as *const u8), ((b"sir_convert_addts_rsp2_struct\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if (((wmmaddts).ESETrafStrmMet).present) != 0 {
            sSirAddtsRspInfo::__bf_set_tsmPresent(((pAddTs) as *mut sSirAddtsRspInfo), (((1 as i32)) as u8));
            qdf_mem_copy((((((&raw mut ((*(pAddTs)).tsmIE).tsid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((wmmaddts).ESETrafStrmMet).tsid)) as *mut u8)) as *const core::ffi::c_void), (((4u64)) as u32));
        }
    }
    return (0 as u32);
}

// source line 6656
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sir_convert_delts_req2_struct(mut mac: *mut mac_context, mut pFrame: *mut u8, mut nFrame: u32, mut pDelTs: *mut delts_req_info) -> u32 {
    let mut delts: sDot11fDelTS = { let mut __init: sDot11fDelTS = core::mem::zeroed();
__init.Category.category = (0 as u8);
__init };
    let mut wmmdelts: sDot11fWMMDelTS = { let mut __init: sDot11fWMMDelTS = core::mem::zeroed();
__init.Category.category = (0 as u8);
__init };
    let mut status: u32 = 0 as u32;
    if (((2 as i32)) != ((((*((pFrame).wrapping_offset(((1 as i32)) as isize)))) as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sirConvertDeltsRsp2Struct invoked with an Action of %d; this is not supported & is probably an error\0".as_ptr()) as *const u8), ((b"sir_convert_delts_req2_struct\0".as_ptr()) as *const u8), (((*((pFrame).wrapping_offset(((1 as i32)) as isize)))) as i32));
        return (((16 as i32)) as u32);
    }
    qdf_mem_zero(((pDelTs) as *mut core::ffi::c_void), (((63u64)) as u32));
    match (((((*(pFrame))) as i32)) as i128) {
        1 => '__kf_sw_1: {
            status = dot11f_unpack_del_ts(((mac) as *mut core::ffi::c_void), pFrame, nFrame, (((&raw mut (delts))) as *mut sDot11fDelTS), ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            status = dot11f_unpack_wmm_del_ts(((mac) as *mut core::ffi::c_void), pFrame, nFrame, (((&raw mut (wmmdelts))) as *mut sDot11fWMMDelTS), ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sirConvertDeltsRsp2Struct invoked with a Category of %d; this is not supported & is probably an error\0".as_ptr()) as *const u8), ((b"sir_convert_delts_req2_struct\0".as_ptr()) as *const u8), (((*(pFrame))) as i32));
            return (((16 as i32)) as u32);
        },
    }
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse an Del TS Request frame (0x%08x, %d bytes):\0".as_ptr()) as *const u8), ((b"sir_convert_delts_req2_struct\0".as_ptr()) as *const u8), status, nFrame);
        qdf_trace_hex_dump((((53 as i32)) as u32), (((2 as i32)) as u32), ((pFrame) as *mut core::ffi::c_void), ((nFrame) as i32));
        return (((16 as i32)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"There were warnings while unpacking an Del TS Request frame (0x%08x,%d bytes):\0".as_ptr()) as *const u8), status, nFrame);
        }
    }
    if (((1 as i32)) == ((((*(pFrame))) as i32))) {
        mac_ts_info_tfc::__bf_set_trafficType((((&raw mut ((*(pDelTs)).tsinfo).traffic)) as *mut mac_ts_info_tfc), ((sDot11fFfTSInfo::__bf_get_traffic_type((((&raw mut (delts).TSInfo)) as *const sDot11fFfTSInfo))) as u16));
        mac_ts_info_tfc::__bf_set_tsid((((&raw mut ((*(pDelTs)).tsinfo).traffic)) as *mut mac_ts_info_tfc), ((sDot11fFfTSInfo::__bf_get_tsid((((&raw mut (delts).TSInfo)) as *const sDot11fFfTSInfo))) as u16));
        mac_ts_info_tfc::__bf_set_direction((((&raw mut ((*(pDelTs)).tsinfo).traffic)) as *mut mac_ts_info_tfc), ((sDot11fFfTSInfo::__bf_get_direction((((&raw mut (delts).TSInfo)) as *const sDot11fFfTSInfo))) as u16));
        mac_ts_info_tfc::__bf_set_accessPolicy((((&raw mut ((*(pDelTs)).tsinfo).traffic)) as *mut mac_ts_info_tfc), ((sDot11fFfTSInfo::__bf_get_access_policy((((&raw mut (delts).TSInfo)) as *const sDot11fFfTSInfo))) as u16));
        mac_ts_info_tfc::__bf_set_aggregation((((&raw mut ((*(pDelTs)).tsinfo).traffic)) as *mut mac_ts_info_tfc), ((sDot11fFfTSInfo::__bf_get_aggregation((((&raw mut (delts).TSInfo)) as *const sDot11fFfTSInfo))) as u16));
        mac_ts_info_tfc::__bf_set_psb((((&raw mut ((*(pDelTs)).tsinfo).traffic)) as *mut mac_ts_info_tfc), ((sDot11fFfTSInfo::__bf_get_psb((((&raw mut (delts).TSInfo)) as *const sDot11fFfTSInfo))) as u16));
        mac_ts_info_tfc::__bf_set_userPrio((((&raw mut ((*(pDelTs)).tsinfo).traffic)) as *mut mac_ts_info_tfc), ((sDot11fFfTSInfo::__bf_get_user_priority((((&raw mut (delts).TSInfo)) as *const sDot11fFfTSInfo))) as u16));
        mac_ts_info_tfc::__bf_set_ackPolicy((((&raw mut ((*(pDelTs)).tsinfo).traffic)) as *mut mac_ts_info_tfc), ((sDot11fFfTSInfo::__bf_get_tsinfo_ack_pol((((&raw mut (delts).TSInfo)) as *const sDot11fFfTSInfo))) as u16));
        mac_ts_info_sch::__bf_set_schedule((((&raw mut ((*(pDelTs)).tsinfo).schedule)) as *mut mac_ts_info_sch), ((sDot11fFfTSInfo::__bf_get_schedule((((&raw mut (delts).TSInfo)) as *const sDot11fFfTSInfo))) as u8));
    } else {
        if (((wmmdelts).WMMTSPEC).present) != 0 {
            delts_req_info::__bf_set_wmeTspecPresent(((pDelTs) as *mut delts_req_info), (((1 as i32)) as u8));
            convert_wmmtspec(mac, (((&raw mut (*(pDelTs)).tspec)) as *mut mac_tspec_ie), (((&raw mut (wmmdelts).WMMTSPEC)) as *mut sDot11fIEWMMTSPEC));
        } else {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mandatory WME TSPEC element missing!\0".as_ptr()) as *const u8), ((b"sir_convert_delts_req2_struct\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 6738
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sir_convert_qos_map_configure_frame2_struct(mut mac: *mut mac_context, mut pFrame: *mut u8, mut nFrame: u32, mut pQosMapSet: *mut qos_map_set) -> u32 {
    let mut mapConfigure: sDot11fQosMapConfigure = core::mem::zeroed::<sDot11fQosMapConfigure>();
    let mut status: u32 = dot11f_unpack_qos_map_configure(((mac) as *mut core::ffi::c_void), pFrame, nFrame, (((&raw mut (mapConfigure))) as *mut sDot11fQosMapConfigure), ((0 as i32)) != 0);
    if (((((status) & ((((268435456 as i32)) as u32)))) != 0) || ((!((((mapConfigure).QosMapSet).present) != 0)))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse Qos Map Configure frame (0x%08x, %d bytes):\0".as_ptr()) as *const u8), ((b"sir_convert_qos_map_configure_frame2_struct\0".as_ptr()) as *const u8), status, nFrame);
        qdf_trace_hex_dump((((53 as i32)) as u32), (((2 as i32)) as u32), ((pFrame) as *mut core::ffi::c_void), ((nFrame) as i32));
        return (((16 as i32)) as u32);
    } else {
        if (((!(((status) == ((0 as u32)))))) && ((!((((status) & ((((268435456 as i32)) as u32)))) != 0)))) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"There were warnings while unpacking Qos Map Configure frame (0x%08x, %d bytes):\0".as_ptr()) as *const u8), status, nFrame);
        }
    }
    (*(pQosMapSet)).present = ((mapConfigure).QosMapSet).present;
    convert_qos_mapset_frame(mac, pQosMapSet, (((&raw mut (mapConfigure).QosMapSet)) as *mut sDot11fIEQosMapSet));
    lim_log_qos_map_set(mac, pQosMapSet);
    return (0 as u32);
}

// source line 6872
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_tspec(mut pOld: *mut mac_tspec_ie, mut pDot11f: *mut sDot11fIETSPEC) {
    sDot11fIETSPEC::__bf_set_traffic_type(((pDot11f) as *mut sDot11fIETSPEC), mac_ts_info_tfc::__bf_get_trafficType((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    sDot11fIETSPEC::__bf_set_tsid(((pDot11f) as *mut sDot11fIETSPEC), mac_ts_info_tfc::__bf_get_tsid((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    sDot11fIETSPEC::__bf_set_direction(((pDot11f) as *mut sDot11fIETSPEC), mac_ts_info_tfc::__bf_get_direction((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    sDot11fIETSPEC::__bf_set_access_policy(((pDot11f) as *mut sDot11fIETSPEC), mac_ts_info_tfc::__bf_get_accessPolicy((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    sDot11fIETSPEC::__bf_set_aggregation(((pDot11f) as *mut sDot11fIETSPEC), mac_ts_info_tfc::__bf_get_aggregation((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    sDot11fIETSPEC::__bf_set_psb(((pDot11f) as *mut sDot11fIETSPEC), mac_ts_info_tfc::__bf_get_psb((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    sDot11fIETSPEC::__bf_set_user_priority(((pDot11f) as *mut sDot11fIETSPEC), mac_ts_info_tfc::__bf_get_userPrio((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    sDot11fIETSPEC::__bf_set_tsinfo_ack_pol(((pDot11f) as *mut sDot11fIETSPEC), mac_ts_info_tfc::__bf_get_ackPolicy((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    sDot11fIETSPEC::__bf_set_schedule(((pDot11f) as *mut sDot11fIETSPEC), mac_ts_info_sch::__bf_get_schedule((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).schedule)) as *const mac_ts_info_sch)));
    sDot11fIETSPEC::__bf_set_size(((pDot11f) as *mut sDot11fIETSPEC), ((((((core::ptr::read_unaligned(((&raw mut (*(pOld)).nomMsduSz)) as *const u16)) as i32)) & ((32767 as i32)))) as u16));
    sDot11fIETSPEC::__bf_set_fixed(((pDot11f) as *mut sDot11fIETSPEC), (((if (((((core::ptr::read_unaligned(((&raw mut (*(pOld)).nomMsduSz)) as *const u16)) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u16));
    (*(pDot11f)).max_msdu_size = core::ptr::read_unaligned(((&raw mut (*(pOld)).maxMsduSz)) as *const u16);
    (*(pDot11f)).min_service_int = core::ptr::read_unaligned(((&raw mut (*(pOld)).minSvcInterval)) as *const u32);
    (*(pDot11f)).max_service_int = core::ptr::read_unaligned(((&raw mut (*(pOld)).maxSvcInterval)) as *const u32);
    (*(pDot11f)).inactivity_int = core::ptr::read_unaligned(((&raw mut (*(pOld)).inactInterval)) as *const u32);
    (*(pDot11f)).suspension_int = core::ptr::read_unaligned(((&raw mut (*(pOld)).suspendInterval)) as *const u32);
    (*(pDot11f)).service_start_time = core::ptr::read_unaligned(((&raw mut (*(pOld)).svcStartTime)) as *const u32);
    (*(pDot11f)).min_data_rate = core::ptr::read_unaligned(((&raw mut (*(pOld)).minDataRate)) as *const u32);
    (*(pDot11f)).mean_data_rate = core::ptr::read_unaligned(((&raw mut (*(pOld)).meanDataRate)) as *const u32);
    (*(pDot11f)).peak_data_rate = core::ptr::read_unaligned(((&raw mut (*(pOld)).peakDataRate)) as *const u32);
    (*(pDot11f)).burst_size = core::ptr::read_unaligned(((&raw mut (*(pOld)).maxBurstSz)) as *const u32);
    (*(pDot11f)).delay_bound = core::ptr::read_unaligned(((&raw mut (*(pOld)).delayBound)) as *const u32);
    (*(pDot11f)).min_phy_rate = core::ptr::read_unaligned(((&raw mut (*(pOld)).minPhyRate)) as *const u32);
    (*(pDot11f)).surplus_bw_allowance = core::ptr::read_unaligned(((&raw mut (*(pOld)).surplusBw)) as *const u16);
    (*(pDot11f)).medium_time = core::ptr::read_unaligned(((&raw mut (*(pOld)).mediumTime)) as *const u16);
    (*(pDot11f)).present = (((1 as i32)) as u8);
}

// source line 6909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_mscs_dec_element(mut mscs_req: *mut mscs_req_info, mut dot11f: *mut sDot11fmscs_request_action_frame) {
    ((*(dot11f)).descriptor_element).request_type = ((*(mscs_req)).dec).request_type;
    ((*(dot11f)).descriptor_element).user_priority_control = ((*(mscs_req)).dec).user_priority_control;
    ((*(dot11f)).descriptor_element).stream_timeout = ((((*(mscs_req)).dec).stream_timeout) as u32);
    (((*(dot11f)).descriptor_element).tclas_mask).classifier_type = (((*(mscs_req)).dec).tclas_mask).classifier_type;
    (((*(dot11f)).descriptor_element).tclas_mask).classifier_mask = (((*(mscs_req)).dec).tclas_mask).classifier_mask;
    ((*(dot11f)).descriptor_element).present = (((1 as i32)) as u8);
    (((*(dot11f)).descriptor_element).tclas_mask).present = (((1 as i32)) as u8);
}

// source line 6929
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_wmmtspec(mut pOld: *mut mac_tspec_ie, mut pDot11f: *mut sDot11fIEWMMTSPEC) {
    sDot11fIEWMMTSPEC::__bf_set_traffic_type(((pDot11f) as *mut sDot11fIEWMMTSPEC), mac_ts_info_tfc::__bf_get_trafficType((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    sDot11fIEWMMTSPEC::__bf_set_tsid(((pDot11f) as *mut sDot11fIEWMMTSPEC), mac_ts_info_tfc::__bf_get_tsid((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    sDot11fIEWMMTSPEC::__bf_set_direction(((pDot11f) as *mut sDot11fIEWMMTSPEC), mac_ts_info_tfc::__bf_get_direction((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    sDot11fIEWMMTSPEC::__bf_set_access_policy(((pDot11f) as *mut sDot11fIEWMMTSPEC), mac_ts_info_tfc::__bf_get_accessPolicy((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    sDot11fIEWMMTSPEC::__bf_set_aggregation(((pDot11f) as *mut sDot11fIEWMMTSPEC), mac_ts_info_tfc::__bf_get_aggregation((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    sDot11fIEWMMTSPEC::__bf_set_psb(((pDot11f) as *mut sDot11fIEWMMTSPEC), mac_ts_info_tfc::__bf_get_psb((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    sDot11fIEWMMTSPEC::__bf_set_user_priority(((pDot11f) as *mut sDot11fIEWMMTSPEC), mac_ts_info_tfc::__bf_get_userPrio((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    sDot11fIEWMMTSPEC::__bf_set_tsinfo_ack_pol(((pDot11f) as *mut sDot11fIEWMMTSPEC), mac_ts_info_tfc::__bf_get_ackPolicy((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    sDot11fIEWMMTSPEC::__bf_set_burst_size_defn(((pDot11f) as *mut sDot11fIEWMMTSPEC), mac_ts_info_tfc::__bf_get_burstSizeDefn((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *const mac_ts_info_tfc)));
    sDot11fIEWMMTSPEC::__bf_set_size(((pDot11f) as *mut sDot11fIEWMMTSPEC), ((((((core::ptr::read_unaligned(((&raw mut (*(pOld)).nomMsduSz)) as *const u16)) as i32)) & ((32767 as i32)))) as u16));
    sDot11fIEWMMTSPEC::__bf_set_fixed(((pDot11f) as *mut sDot11fIEWMMTSPEC), (((if (((((core::ptr::read_unaligned(((&raw mut (*(pOld)).nomMsduSz)) as *const u16)) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u16));
    (*(pDot11f)).max_msdu_size = core::ptr::read_unaligned(((&raw mut (*(pOld)).maxMsduSz)) as *const u16);
    (*(pDot11f)).min_service_int = core::ptr::read_unaligned(((&raw mut (*(pOld)).minSvcInterval)) as *const u32);
    (*(pDot11f)).max_service_int = core::ptr::read_unaligned(((&raw mut (*(pOld)).maxSvcInterval)) as *const u32);
    (*(pDot11f)).inactivity_int = core::ptr::read_unaligned(((&raw mut (*(pOld)).inactInterval)) as *const u32);
    (*(pDot11f)).suspension_int = core::ptr::read_unaligned(((&raw mut (*(pOld)).suspendInterval)) as *const u32);
    (*(pDot11f)).service_start_time = core::ptr::read_unaligned(((&raw mut (*(pOld)).svcStartTime)) as *const u32);
    (*(pDot11f)).min_data_rate = core::ptr::read_unaligned(((&raw mut (*(pOld)).minDataRate)) as *const u32);
    (*(pDot11f)).mean_data_rate = core::ptr::read_unaligned(((&raw mut (*(pOld)).meanDataRate)) as *const u32);
    (*(pDot11f)).peak_data_rate = core::ptr::read_unaligned(((&raw mut (*(pOld)).peakDataRate)) as *const u32);
    (*(pDot11f)).burst_size = core::ptr::read_unaligned(((&raw mut (*(pOld)).maxBurstSz)) as *const u32);
    (*(pDot11f)).delay_bound = core::ptr::read_unaligned(((&raw mut (*(pOld)).delayBound)) as *const u32);
    (*(pDot11f)).min_phy_rate = core::ptr::read_unaligned(((&raw mut (*(pOld)).minPhyRate)) as *const u32);
    (*(pDot11f)).surplus_bw_allowance = core::ptr::read_unaligned(((&raw mut (*(pOld)).surplusBw)) as *const u16);
    (*(pDot11f)).medium_time = core::ptr::read_unaligned(((&raw mut (*(pOld)).mediumTime)) as *const u16);
    (*(pDot11f)).version = (((1 as i32)) as u8);
    (*(pDot11f)).present = (((1 as i32)) as u8);
}

// source line 6968
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_ese_version(mut pESEVersion: *mut sDot11fIEESEVersion) {
    (*(pESEVersion)).present = (((1 as i32)) as u8);
    (*(pESEVersion)).version = (((4 as i32)) as u8);
}

// source line 6977
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_ese_rad_mgmt_cap(mut pESERadMgmtCap: *mut sDot11fIEESERadMgmtCap) {
    (*(pESERadMgmtCap)).present = (((1 as i32)) as u8);
    (*(pESERadMgmtCap)).mgmt_state = (((1 as i32)) as u8);
    sDot11fIEESERadMgmtCap::__bf_set_mbssid_mask(((pESERadMgmtCap) as *mut sDot11fIEESERadMgmtCap), (0 as u8));
    sDot11fIEESERadMgmtCap::__bf_set_reserved(((pESERadMgmtCap) as *mut sDot11fIEESERadMgmtCap), (0 as u8));
}

// source line 6986
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_ese_cckm_opaque(mut mac: *mut mac_context, mut connect_info: *mut mlme_connect_info, mut pDot11f: *mut sDot11fIEESECckmOpaque) -> u32 {
    let mut idx: i32 = 0 as i32;
    let mut ie: sSirRSNie = core::mem::zeroed::<sSirRSNie>();
    if ((((((*(connect_info)).cckm_ie_len) as i32)) != 0) && ((((((*(connect_info)).cckm_ie_len) as i32)) < ((138 as i32))))) {
        qdf_mem_copy((((((&raw mut (ie).rsnIEdata)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(connect_info)).cckm_ie)) as *mut u8)) as *const core::ffi::c_void), (((*(connect_info)).cckm_ie_len) as u32));
        (ie).length = (((*(connect_info)).cckm_ie_len) as u16);
        idx = find_ie_location(mac, (((&raw mut (ie))) as *mut sSirRSNie), (((156 as i32)) as u8));
        if ((idx) >= ((0 as i32))) {
            (*(pDot11f)).present = (((1 as i32)) as u8);
            (*(pDot11f)).num_data = (((((((*((((&raw mut (ie).rsnIEdata)) as *mut u8)).wrapping_offset((((idx).wrapping_add((1 as i32)))) as isize))) as i32)).wrapping_sub((4 as i32)))) as u8);
            qdf_mem_copy((((((&raw mut (*(pDot11f)).data)) as *mut u8)) as *mut core::ffi::c_void), ((((((((&raw mut (ie).rsnIEdata)) as *mut u8)).wrapping_offset((idx) as isize)).wrapping_offset(((2 as i32)) as isize)).wrapping_offset(((4 as i32)) as isize)) as *const core::ffi::c_void), (((((((*((((&raw mut (ie).rsnIEdata)) as *mut u8)).wrapping_offset((((idx).wrapping_add((1 as i32)))) as isize))) as i32)).wrapping_sub((4 as i32)))) as u32));
        }
    }
    return (0 as u32);
}

// source line 7010
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11_tsrsie(mut mac: *mut mac_context, mut pOld: *mut ese_tsrs_ie, mut pDot11f: *mut sDot11fIEESETrafStrmRateSet, mut rate_length: u8) {
    (*(pDot11f)).tsid = (*(pOld)).tsid;
    qdf_mem_copy((((((&raw mut (*(pDot11f)).tsrates)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pOld)).rates)) as *mut u8)) as *const core::ffi::c_void), ((rate_length) as u32));
    (*(pDot11f)).num_tsrates = rate_length;
    (*(pDot11f)).present = (((1 as i32)) as u8);
}

// source line 7023
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_tclas(mut mac: *mut mac_context, mut pOld: *mut sSirTclasInfo, mut pDot11f: *mut sDot11fIETCLAS) -> u32 {
    (*(pDot11f)).user_priority = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pOld)).tclas)) as *mut sSirMacTclasIE)).userPrio)) as *const u8);
    (*(pDot11f)).classifier_type = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pOld)).tclas)) as *mut sSirMacTclasIE)).classifierType)) as *const u8);
    (*(pDot11f)).classifier_mask = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pOld)).tclas)) as *mut sSirMacTclasIE)).classifierMask)) as *const u8);
    match (((((*(pDot11f)).classifier_type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            qdf_mem_copy((((((((&raw mut (((*(pDot11f)).info).EthParams).source)) as *mut [u8; 6])) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).eth)) as *mut sSirMacTclasParamEthernet)).srcAddr)) as *mut [u8; 6])) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((((((&raw mut (((*(pDot11f)).info).EthParams).dest)) as *mut [u8; 6])) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).eth)) as *mut sSirMacTclasParamEthernet)).dstAddr)) as *mut [u8; 6])) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            (((*(pDot11f)).info).EthParams).r#type = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).eth)) as *mut sSirMacTclasParamEthernet)).r#type)) as *const u16);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (((*(pDot11f)).info).IpParams).version = core::ptr::read_unaligned(((&raw mut (*(pOld)).version)) as *const u8);
            if (((4 as i32)) == ((((((*(pDot11f)).info).IpParams).version) as i32))) {
                qdf_mem_copy((((((&raw mut (((((*(pDot11f)).info).IpParams).params).IpV4Params).source)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).srcIpAddr)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                qdf_mem_copy((((((&raw mut (((((*(pDot11f)).info).IpParams).params).IpV4Params).dest)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).dstIpAddr)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                (((((*(pDot11f)).info).IpParams).params).IpV4Params).src_port = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).srcPort)) as *const u16);
                (((((*(pDot11f)).info).IpParams).params).IpV4Params).dest_port = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).dstPort)) as *const u16);
                (((((*(pDot11f)).info).IpParams).params).IpV4Params).DSCP = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).dscp)) as *const u8);
                (((((*(pDot11f)).info).IpParams).params).IpV4Params).proto = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).protocol)) as *const u8);
                (((((*(pDot11f)).info).IpParams).params).IpV4Params).reserved = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).rsvd)) as *const u8);
            } else {
                qdf_mem_copy((((((((&raw mut (((((*(pDot11f)).info).IpParams).params).IpV6Params).source)) as *mut [u8; 16])) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).srcIpAddr)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
                qdf_mem_copy((((((((&raw mut (((((*(pDot11f)).info).IpParams).params).IpV6Params).dest)) as *mut [u8; 16])) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).dstIpAddr)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
                (((((*(pDot11f)).info).IpParams).params).IpV6Params).src_port = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).srcPort)) as *const u16);
                (((((*(pDot11f)).info).IpParams).params).IpV6Params).dest_port = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).dstPort)) as *const u16);
                qdf_mem_copy((((((((&raw mut (((((*(pDot11f)).info).IpParams).params).IpV6Params).flow_label)) as *mut [u8; 3])) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).flowLabel)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (((*(pDot11f)).info).Params8021dq).tag_type = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).t8021dq)) as *mut sSirMacTclasParam8021dq)).tag)) as *const u16);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Bad TCLAS type %d\0".as_ptr()) as *const u8), ((b"populate_dot11f_tclas\0".as_ptr()) as *const u8), (((*(pDot11f)).classifier_type) as i32));
            return (((16 as i32)) as u32);
        },
    }
    (*(pDot11f)).present = (((1 as i32)) as u8);
    return (0 as u32);
}

// source line 7091
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_wmmtclas(mut mac: *mut mac_context, mut pOld: *mut sSirTclasInfo, mut pDot11f: *mut sDot11fIEWMMTCLAS) -> u32 {
    (*(pDot11f)).version = (((1 as i32)) as u8);
    (*(pDot11f)).user_priority = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pOld)).tclas)) as *mut sSirMacTclasIE)).userPrio)) as *const u8);
    (*(pDot11f)).classifier_type = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pOld)).tclas)) as *mut sSirMacTclasIE)).classifierType)) as *const u8);
    (*(pDot11f)).classifier_mask = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pOld)).tclas)) as *mut sSirMacTclasIE)).classifierMask)) as *const u8);
    match (((((*(pDot11f)).classifier_type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            qdf_mem_copy((((((((&raw mut (((*(pDot11f)).info).EthParams).source)) as *mut [u8; 6])) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).eth)) as *mut sSirMacTclasParamEthernet)).srcAddr)) as *mut [u8; 6])) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((((((&raw mut (((*(pDot11f)).info).EthParams).dest)) as *mut [u8; 6])) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).eth)) as *mut sSirMacTclasParamEthernet)).dstAddr)) as *mut [u8; 6])) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            (((*(pDot11f)).info).EthParams).r#type = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).eth)) as *mut sSirMacTclasParamEthernet)).r#type)) as *const u16);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (((*(pDot11f)).info).IpParams).version = core::ptr::read_unaligned(((&raw mut (*(pOld)).version)) as *const u8);
            if (((4 as i32)) == ((((((*(pDot11f)).info).IpParams).version) as i32))) {
                qdf_mem_copy((((((((&raw mut (((((*(pDot11f)).info).IpParams).params).IpV4Params).source)) as *mut [u8; 4])) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).srcIpAddr)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                qdf_mem_copy((((((((&raw mut (((((*(pDot11f)).info).IpParams).params).IpV4Params).dest)) as *mut [u8; 4])) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).dstIpAddr)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                (((((*(pDot11f)).info).IpParams).params).IpV4Params).src_port = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).srcPort)) as *const u16);
                (((((*(pDot11f)).info).IpParams).params).IpV4Params).dest_port = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).dstPort)) as *const u16);
                (((((*(pDot11f)).info).IpParams).params).IpV4Params).DSCP = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).dscp)) as *const u8);
                (((((*(pDot11f)).info).IpParams).params).IpV4Params).proto = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).protocol)) as *const u8);
                (((((*(pDot11f)).info).IpParams).params).IpV4Params).reserved = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).rsvd)) as *const u8);
            } else {
                qdf_mem_copy((((((((&raw mut (((((*(pDot11f)).info).IpParams).params).IpV6Params).source)) as *mut [u8; 16])) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).srcIpAddr)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
                qdf_mem_copy((((((((&raw mut (((((*(pDot11f)).info).IpParams).params).IpV6Params).dest)) as *mut [u8; 16])) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).dstIpAddr)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
                (((((*(pDot11f)).info).IpParams).params).IpV6Params).src_port = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).srcPort)) as *const u16);
                (((((*(pDot11f)).info).IpParams).params).IpV6Params).dest_port = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).dstPort)) as *const u16);
                qdf_mem_copy((((((((&raw mut (((((*(pDot11f)).info).IpParams).params).IpV6Params).flow_label)) as *mut [u8; 3])) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).flowLabel)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (((*(pDot11f)).info).Params8021dq).tag_type = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).t8021dq)) as *mut sSirMacTclasParam8021dq)).tag)) as *const u16);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Bad TCLAS type %d in populate_dot11f_tclas\0".as_ptr()) as *const u8), ((b"populate_dot11f_wmmtclas\0".as_ptr()) as *const u8), (((*(pDot11f)).classifier_type) as i32));
            return (((16 as i32)) as u32);
        },
    }
    (*(pDot11f)).present = (((1 as i32)) as u8);
    return (0 as u32);
}

// source line 7163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_wsc(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEWscBeacon) -> u32 {
    let mut wpsState: u32 = 0 as u32;
    ((*(pDot11f)).Version).present = (((1 as i32)) as u8);
    sDot11fTLVVersion::__bf_set_major((((&raw mut (*(pDot11f)).Version)) as *mut sDot11fTLVVersion), (((1 as i32)) as u8));
    sDot11fTLVVersion::__bf_set_minor((((&raw mut (*(pDot11f)).Version)) as *mut sDot11fTLVVersion), (0 as u8));
    wpsState = ((((*((*(mac)).mlme_cfg)).wps_params).wps_state) as u32);
    ((*(pDot11f)).WPSState).present = (((1 as i32)) as u8);
    ((*(pDot11f)).WPSState).state = ((wpsState) as u8);
    ((*(pDot11f)).APSetupLocked).present = (0 as u8);
    ((*(pDot11f)).SelectedRegistrar).present = (0 as u8);
    ((*(pDot11f)).DevicePasswordID).present = (0 as u8);
    ((*(pDot11f)).SelectedRegistrarConfigMethods).present = (0 as u8);
    ((*(pDot11f)).UUID_E).present = (0 as u8);
    ((*(pDot11f)).RFBands).present = (0 as u8);
    (*(pDot11f)).present = (((1 as i32)) as u8);
    return (0 as u32);
}

// source line 7194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_wsc_registrar_info(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEWscBeacon) -> u32 {
    let mut pWscIeInfo: *const sLimWscIeInfo = (((((&raw mut ((*(mac)).lim).wscIeInfo)) as *mut sLimWscIeInfo)) as *const sLimWscIeInfo);
    ((*(pDot11f)).APSetupLocked).present = (((1 as i32)) as u8);
    ((*(pDot11f)).APSetupLocked).fLocked = (((*(pWscIeInfo)).apSetupLocked) as u8);
    ((*(pDot11f)).SelectedRegistrar).present = (((1 as i32)) as u8);
    ((*(pDot11f)).SelectedRegistrar).selected = (((*(pWscIeInfo)).selectedRegistrar) as u8);
    ((*(pDot11f)).DevicePasswordID).present = (((1 as i32)) as u8);
    ((*(pDot11f)).DevicePasswordID).id = ((((*((*(mac)).mlme_cfg)).wps_params).wps_device_password_id) as u16);
    ((*(pDot11f)).SelectedRegistrarConfigMethods).present = (((1 as i32)) as u8);
    ((*(pDot11f)).SelectedRegistrarConfigMethods).methods = (*(pWscIeInfo)).selectedRegistrarConfigMethods;
    return (0 as u32);
}

// source line 7218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn de_populate_dot11f_wsc_registrar_info(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEWscBeacon) -> u32 {
    ((*(pDot11f)).APSetupLocked).present = (0 as u8);
    ((*(pDot11f)).SelectedRegistrar).present = (0 as u8);
    ((*(pDot11f)).DevicePasswordID).present = (0 as u8);
    ((*(pDot11f)).SelectedRegistrarConfigMethods).present = (0 as u8);
    return (0 as u32);
}

// source line 7229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_probe_res_wpsi_es(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEWscProbeRes, mut pe_session: *mut pe_session) -> u32 {
    let mut pSirWPSProbeRspIE: *mut sSirWPSProbeRspIE = (((&raw mut ((*(pe_session)).APWPSIEs).SirWPSProbeRspIE)) as *mut sSirWPSProbeRspIE);
    if ((((*(pSirWPSProbeRspIE)).FieldPresent) & ((((1 as i32)) as u32)))) != 0 {
        (*(pDot11f)).present = (((1 as i32)) as u8);
        ((*(pDot11f)).Version).present = (((1 as i32)) as u8);
        sDot11fTLVVersion::__bf_set_major((((&raw mut (*(pDot11f)).Version)) as *mut sDot11fTLVVersion), (((((((*(pSirWPSProbeRspIE)).Version) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))) as u8));
        sDot11fTLVVersion::__bf_set_minor((((&raw mut (*(pDot11f)).Version)) as *mut sDot11fTLVVersion), (((((*(pSirWPSProbeRspIE)).Version) & ((((15 as i32)) as u32)))) as u8));
    } else {
        (*(pDot11f)).present = (0 as u8);
        ((*(pDot11f)).Version).present = (0 as u8);
    }
    if ((((*(pSirWPSProbeRspIE)).FieldPresent) & ((((2 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).WPSState).present = (((1 as i32)) as u8);
        ((*(pDot11f)).WPSState).state = (((*(pSirWPSProbeRspIE)).wpsState) as u8);
    } else {
        ((*(pDot11f)).WPSState).present = (0 as u8);
    }
    if ((((*(pSirWPSProbeRspIE)).FieldPresent) & ((((4 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).APSetupLocked).present = (((1 as i32)) as u8);
        ((*(pDot11f)).APSetupLocked).fLocked = (((*(pSirWPSProbeRspIE)).APSetupLocked) as u8);
    } else {
        ((*(pDot11f)).APSetupLocked).present = (0 as u8);
    }
    if ((((*(pSirWPSProbeRspIE)).FieldPresent) & ((((8 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).SelectedRegistrar).present = (((1 as i32)) as u8);
        ((*(pDot11f)).SelectedRegistrar).selected = (((*(pSirWPSProbeRspIE)).SelectedRegistra) as u8);
    } else {
        ((*(pDot11f)).SelectedRegistrar).present = (0 as u8);
    }
    if ((((*(pSirWPSProbeRspIE)).FieldPresent) & ((((16 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).DevicePasswordID).present = (((1 as i32)) as u8);
        ((*(pDot11f)).DevicePasswordID).id = (*(pSirWPSProbeRspIE)).DevicePasswordID;
    } else {
        ((*(pDot11f)).DevicePasswordID).present = (0 as u8);
    }
    if ((((*(pSirWPSProbeRspIE)).FieldPresent) & ((((32 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).SelectedRegistrarConfigMethods).present = (((1 as i32)) as u8);
        ((*(pDot11f)).SelectedRegistrarConfigMethods).methods = (*(pSirWPSProbeRspIE)).SelectedRegistraCfgMethod;
    } else {
        ((*(pDot11f)).SelectedRegistrarConfigMethods).present = (0 as u8);
    }
    if ((((*(pSirWPSProbeRspIE)).FieldPresent) & ((((64 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).ResponseType).present = (((1 as i32)) as u8);
        ((*(pDot11f)).ResponseType).resType = (*(pSirWPSProbeRspIE)).ResponseType;
    } else {
        ((*(pDot11f)).ResponseType).present = (0 as u8);
    }
    if ((((*(pSirWPSProbeRspIE)).FieldPresent) & ((((128 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).UUID_E).present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut ((*(pDot11f)).UUID_E).uuid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pSirWPSProbeRspIE)).UUID_E)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    } else {
        ((*(pDot11f)).UUID_E).present = (0 as u8);
    }
    if ((((*(pSirWPSProbeRspIE)).FieldPresent) & ((((256 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).Manufacturer).present = (((1 as i32)) as u8);
        ((*(pDot11f)).Manufacturer).num_name = ((*(pSirWPSProbeRspIE)).Manufacture).num_name;
        qdf_mem_copy((((((&raw mut ((*(pDot11f)).Manufacturer).name)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(pSirWPSProbeRspIE)).Manufacture).name)) as *mut u8)) as *const core::ffi::c_void), ((((*(pSirWPSProbeRspIE)).Manufacture).num_name) as u32));
    } else {
        ((*(pDot11f)).Manufacturer).present = (0 as u8);
    }
    if ((((*(pSirWPSProbeRspIE)).FieldPresent) & ((((1024 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).ModelName).present = (((1 as i32)) as u8);
        ((*(pDot11f)).ModelName).num_text = ((*(pSirWPSProbeRspIE)).ModelName).num_text;
        qdf_mem_copy((((((&raw mut ((*(pDot11f)).ModelName).text)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(pSirWPSProbeRspIE)).ModelName).text)) as *mut u8)) as *const core::ffi::c_void), ((((*(pDot11f)).ModelName).num_text) as u32));
    } else {
        ((*(pDot11f)).ModelName).present = (0 as u8);
    }
    if ((((*(pSirWPSProbeRspIE)).FieldPresent) & ((((1024 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).ModelNumber).present = (((1 as i32)) as u8);
        ((*(pDot11f)).ModelNumber).num_text = ((*(pSirWPSProbeRspIE)).ModelNumber).num_text;
        qdf_mem_copy((((((&raw mut ((*(pDot11f)).ModelNumber).text)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(pSirWPSProbeRspIE)).ModelNumber).text)) as *mut u8)) as *const core::ffi::c_void), ((((*(pDot11f)).ModelNumber).num_text) as u32));
    } else {
        ((*(pDot11f)).ModelNumber).present = (0 as u8);
    }
    if ((((*(pSirWPSProbeRspIE)).FieldPresent) & ((((2048 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).SerialNumber).present = (((1 as i32)) as u8);
        ((*(pDot11f)).SerialNumber).num_text = ((*(pSirWPSProbeRspIE)).SerialNumber).num_text;
        qdf_mem_copy((((((&raw mut ((*(pDot11f)).SerialNumber).text)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(pSirWPSProbeRspIE)).SerialNumber).text)) as *mut u8)) as *const core::ffi::c_void), ((((*(pDot11f)).SerialNumber).num_text) as u32));
    } else {
        ((*(pDot11f)).SerialNumber).present = (0 as u8);
    }
    if ((((*(pSirWPSProbeRspIE)).FieldPresent) & ((((4096 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).PrimaryDeviceType).present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut ((*(pDot11f)).PrimaryDeviceType).oui)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pSirWPSProbeRspIE)).PrimaryDeviceOUI)) as *mut u8)) as *const core::ffi::c_void), (((4u64)) as u32));
        ((*(pDot11f)).PrimaryDeviceType).primary_category = (((*(pSirWPSProbeRspIE)).PrimaryDeviceCategory) as u16);
        ((*(pDot11f)).PrimaryDeviceType).sub_category = (((*(pSirWPSProbeRspIE)).DeviceSubCategory) as u16);
    } else {
        ((*(pDot11f)).PrimaryDeviceType).present = (0 as u8);
    }
    if ((((*(pSirWPSProbeRspIE)).FieldPresent) & ((((8192 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).DeviceName).present = (((1 as i32)) as u8);
        ((*(pDot11f)).DeviceName).num_text = ((*(pSirWPSProbeRspIE)).DeviceName).num_text;
        qdf_mem_copy((((((&raw mut ((*(pDot11f)).DeviceName).text)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(pSirWPSProbeRspIE)).DeviceName).text)) as *mut u8)) as *const core::ffi::c_void), ((((*(pDot11f)).DeviceName).num_text) as u32));
    } else {
        ((*(pDot11f)).DeviceName).present = (0 as u8);
    }
    if ((((*(pSirWPSProbeRspIE)).FieldPresent) & ((((16384 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).ConfigMethods).present = (((1 as i32)) as u8);
        ((*(pDot11f)).ConfigMethods).methods = (*(pSirWPSProbeRspIE)).ConfigMethod;
    } else {
        ((*(pDot11f)).ConfigMethods).present = (0 as u8);
    }
    if ((((*(pSirWPSProbeRspIE)).FieldPresent) & ((((32768 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).RFBands).present = (((1 as i32)) as u8);
        ((*(pDot11f)).RFBands).bands = (*(pSirWPSProbeRspIE)).RFBand;
    } else {
        ((*(pDot11f)).RFBands).present = (0 as u8);
    }
    return (0 as u32);
}

// source line 7388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_beacon_wpsi_es(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEWscBeacon, mut pe_session: *mut pe_session) -> u32 {
    let mut pSirWPSBeaconIE: *mut sSirWPSBeaconIE = (((&raw mut ((*(pe_session)).APWPSIEs).SirWPSBeaconIE)) as *mut sSirWPSBeaconIE);
    if ((((*(pSirWPSBeaconIE)).FieldPresent) & ((((1 as i32)) as u32)))) != 0 {
        (*(pDot11f)).present = (((1 as i32)) as u8);
        ((*(pDot11f)).Version).present = (((1 as i32)) as u8);
        sDot11fTLVVersion::__bf_set_major((((&raw mut (*(pDot11f)).Version)) as *mut sDot11fTLVVersion), (((((((*(pSirWPSBeaconIE)).Version) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))) as u8));
        sDot11fTLVVersion::__bf_set_minor((((&raw mut (*(pDot11f)).Version)) as *mut sDot11fTLVVersion), (((((*(pSirWPSBeaconIE)).Version) & ((((15 as i32)) as u32)))) as u8));
    } else {
        (*(pDot11f)).present = (0 as u8);
        ((*(pDot11f)).Version).present = (0 as u8);
    }
    if ((((*(pSirWPSBeaconIE)).FieldPresent) & ((((2 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).WPSState).present = (((1 as i32)) as u8);
        ((*(pDot11f)).WPSState).state = (((*(pSirWPSBeaconIE)).wpsState) as u8);
    } else {
        ((*(pDot11f)).WPSState).present = (0 as u8);
    }
    if ((((*(pSirWPSBeaconIE)).FieldPresent) & ((((4 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).APSetupLocked).present = (((1 as i32)) as u8);
        ((*(pDot11f)).APSetupLocked).fLocked = (((*(pSirWPSBeaconIE)).APSetupLocked) as u8);
    } else {
        ((*(pDot11f)).APSetupLocked).present = (0 as u8);
    }
    if ((((*(pSirWPSBeaconIE)).FieldPresent) & ((((8 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).SelectedRegistrar).present = (((1 as i32)) as u8);
        ((*(pDot11f)).SelectedRegistrar).selected = (((*(pSirWPSBeaconIE)).SelectedRegistra) as u8);
    } else {
        ((*(pDot11f)).SelectedRegistrar).present = (0 as u8);
    }
    if ((((*(pSirWPSBeaconIE)).FieldPresent) & ((((16 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).DevicePasswordID).present = (((1 as i32)) as u8);
        ((*(pDot11f)).DevicePasswordID).id = (*(pSirWPSBeaconIE)).DevicePasswordID;
    } else {
        ((*(pDot11f)).DevicePasswordID).present = (0 as u8);
    }
    if ((((*(pSirWPSBeaconIE)).FieldPresent) & ((((32 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).SelectedRegistrarConfigMethods).present = (((1 as i32)) as u8);
        ((*(pDot11f)).SelectedRegistrarConfigMethods).methods = (*(pSirWPSBeaconIE)).SelectedRegistraCfgMethod;
    } else {
        ((*(pDot11f)).SelectedRegistrarConfigMethods).present = (0 as u8);
    }
    if ((((*(pSirWPSBeaconIE)).FieldPresent) & ((((128 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).UUID_E).present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut ((*(pDot11f)).UUID_E).uuid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pSirWPSBeaconIE)).UUID_E)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    } else {
        ((*(pDot11f)).UUID_E).present = (0 as u8);
    }
    if ((((*(pSirWPSBeaconIE)).FieldPresent) & ((((256 as i32)) as u32)))) != 0 {
        ((*(pDot11f)).RFBands).present = (((1 as i32)) as u8);
        ((*(pDot11f)).RFBands).bands = (*(pSirWPSBeaconIE)).RFBand;
    } else {
        ((*(pDot11f)).RFBands).present = (0 as u8);
    }
    return (0 as u32);
}

// source line 7462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_wsc_in_probe_res(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEWscProbeRes) -> u32 {
    let mut cfgStrLen: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut wpsVersion: u32 = 0 as u32;
    let mut wpsState: u32 = 0 as u32;
    wpsVersion = ((((*((*(mac)).mlme_cfg)).wps_params).wps_version) as u32);
    ((*(pDot11f)).Version).present = (((1 as i32)) as u8);
    sDot11fTLVVersion::__bf_set_major((((&raw mut (*(pDot11f)).Version)) as *mut sDot11fTLVVersion), ((((((wpsVersion) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))) as u8));
    sDot11fTLVVersion::__bf_set_minor((((&raw mut (*(pDot11f)).Version)) as *mut sDot11fTLVVersion), ((((wpsVersion) & ((((15 as i32)) as u32)))) as u8));
    wpsState = ((((*((*(mac)).mlme_cfg)).wps_params).wps_state) as u32);
    ((*(pDot11f)).WPSState).present = (((1 as i32)) as u8);
    ((*(pDot11f)).WPSState).state = ((wpsState) as u8);
    ((*(pDot11f)).APSetupLocked).present = (0 as u8);
    ((*(pDot11f)).SelectedRegistrar).present = (0 as u8);
    ((*(pDot11f)).DevicePasswordID).present = (0 as u8);
    ((*(pDot11f)).SelectedRegistrarConfigMethods).present = (0 as u8);
    ((*(pDot11f)).ResponseType).present = (((1 as i32)) as u8);
    if (((((((((*(mac)).lim).wscIeInfo).reqType) as i32)) == ((2 as i32)))) || ((((((((*(mac)).lim).wscIeInfo).reqType) as i32)) == ((3 as i32))))) {
        ((*(pDot11f)).ResponseType).resType = (((1 as i32)) as u8);
    } else {
        ((*(pDot11f)).ResponseType).resType = (((3 as i32)) as u8);
    }
    ((*(pDot11f)).UUID_E).present = (((1 as i32)) as u8);
    (*((((&raw mut ((*(pDot11f)).UUID_E).uuid)) as *mut u8))) = (0 as u8);
    wlan_mlme_get_wps_uuid((((&raw mut (*((*(mac)).mlme_cfg)).wps_params)) as *mut wlan_mlme_wps_params), (((&raw mut ((*(pDot11f)).UUID_E).uuid)) as *mut u8));
    ((*(pDot11f)).Manufacturer).present = (((1 as i32)) as u8);
    cfgStrLen = (((64u64)) as u32);
    if ((wlan_mlme_get_manufacturer_name((*(mac)).psoc, (((&raw mut ((*(pDot11f)).Manufacturer).name)) as *mut u8), (((&raw mut (cfgStrLen))) as *mut u32))) != ((0 as u32))) {
        ((*(pDot11f)).Manufacturer).num_name = (0 as u8);
    } else {
        ((*(pDot11f)).Manufacturer).num_name = ((((cfgStrLen) & ((((255 as i32)) as u32)))) as u8);
    }
    ((*(pDot11f)).ModelName).present = (((1 as i32)) as u8);
    cfgStrLen = (((32u64)) as u32);
    if ((wlan_mlme_get_model_name((*(mac)).psoc, (((&raw mut ((*(pDot11f)).ModelName).text)) as *mut u8), (((&raw mut (cfgStrLen))) as *mut u32))) != ((0 as u32))) {
        ((*(pDot11f)).ModelName).num_text = (0 as u8);
    } else {
        ((*(pDot11f)).ModelName).num_text = ((((cfgStrLen) & ((((255 as i32)) as u32)))) as u8);
    }
    ((*(pDot11f)).ModelNumber).present = (((1 as i32)) as u8);
    cfgStrLen = (((32u64)) as u32);
    if ((wlan_mlme_get_model_number((*(mac)).psoc, (((&raw mut ((*(pDot11f)).ModelNumber).text)) as *mut u8), (((&raw mut (cfgStrLen))) as *mut u32))) != ((0 as u32))) {
        ((*(pDot11f)).ModelNumber).num_text = (0 as u8);
    } else {
        ((*(pDot11f)).ModelNumber).num_text = ((((cfgStrLen) & ((((255 as i32)) as u32)))) as u8);
    }
    ((*(pDot11f)).SerialNumber).present = (((1 as i32)) as u8);
    cfgStrLen = (((32u64)) as u32);
    if ((wlan_mlme_get_manufacture_product_version((*(mac)).psoc, (((&raw mut ((*(pDot11f)).SerialNumber).text)) as *mut u8), (((&raw mut (cfgStrLen))) as *mut u32))) != ((0 as u32))) {
        ((*(pDot11f)).SerialNumber).num_text = (0 as u8);
    } else {
        ((*(pDot11f)).SerialNumber).num_text = ((((cfgStrLen) & ((((255 as i32)) as u32)))) as u8);
    }
    ((*(pDot11f)).PrimaryDeviceType).present = (((1 as i32)) as u8);
    ((*(pDot11f)).PrimaryDeviceType).primary_category = ((((*((*(mac)).mlme_cfg)).wps_params).wps_primary_device_category) as u16);
    val = ((*((*(mac)).mlme_cfg)).wps_params).wps_primary_device_oui;
    (*((((&raw mut ((*(pDot11f)).PrimaryDeviceType).oui)) as *mut u8))) = ((((((val) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*(((((&raw mut ((*(pDot11f)).PrimaryDeviceType).oui)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) = ((((((val) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*(((((&raw mut ((*(pDot11f)).PrimaryDeviceType).oui)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) = ((((((val) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*(((((&raw mut ((*(pDot11f)).PrimaryDeviceType).oui)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) = ((((val) & ((((255 as i32)) as u32)))) as u8);
    ((*(pDot11f)).PrimaryDeviceType).sub_category = ((*((*(mac)).mlme_cfg)).wps_params).wps_device_sub_category;
    ((*(pDot11f)).DeviceName).present = (((1 as i32)) as u8);
    cfgStrLen = (((32u64)) as u32);
    if ((wlan_mlme_get_manufacture_product_name((*(mac)).psoc, (((&raw mut ((*(pDot11f)).DeviceName).text)) as *mut u8), (((&raw mut (cfgStrLen))) as *mut u32))) != ((0 as u32))) {
        ((*(pDot11f)).DeviceName).num_text = (0 as u8);
    } else {
        ((*(pDot11f)).DeviceName).num_text = ((((cfgStrLen) & ((((255 as i32)) as u32)))) as u8);
    }
    ((*(pDot11f)).ConfigMethods).present = (((1 as i32)) as u8);
    ((*(pDot11f)).ConfigMethods).methods = ((((((*((*(mac)).mlme_cfg)).wps_params).wps_cfg_method) & ((((65535 as i32)) as u32)))) as u16);
    ((*(pDot11f)).RFBands).present = (0 as u8);
    (*(pDot11f)).present = (((1 as i32)) as u8);
    return (0 as u32);
}

// source line 7590
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_wsc_registrar_info_in_probe_res(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEWscProbeRes) -> u32 {
    let mut pWscIeInfo: *const sLimWscIeInfo = (((((&raw mut ((*(mac)).lim).wscIeInfo)) as *mut sLimWscIeInfo)) as *const sLimWscIeInfo);
    ((*(pDot11f)).APSetupLocked).present = (((1 as i32)) as u8);
    ((*(pDot11f)).APSetupLocked).fLocked = (((*(pWscIeInfo)).apSetupLocked) as u8);
    ((*(pDot11f)).SelectedRegistrar).present = (((1 as i32)) as u8);
    ((*(pDot11f)).SelectedRegistrar).selected = (((*(pWscIeInfo)).selectedRegistrar) as u8);
    ((*(pDot11f)).DevicePasswordID).present = (((1 as i32)) as u8);
    ((*(pDot11f)).DevicePasswordID).id = ((((*((*(mac)).mlme_cfg)).wps_params).wps_device_password_id) as u16);
    ((*(pDot11f)).SelectedRegistrarConfigMethods).present = (((1 as i32)) as u8);
    ((*(pDot11f)).SelectedRegistrarConfigMethods).methods = (*(pWscIeInfo)).selectedRegistrarConfigMethods;
    return (0 as u32);
}

// source line 7615
#[unsafe(no_mangle)]
pub unsafe extern "C" fn de_populate_dot11f_wsc_registrar_info_in_probe_res(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEWscProbeRes) -> u32 {
    ((*(pDot11f)).APSetupLocked).present = (0 as u8);
    ((*(pDot11f)).SelectedRegistrar).present = (0 as u8);
    ((*(pDot11f)).DevicePasswordID).present = (0 as u8);
    ((*(pDot11f)).SelectedRegistrarConfigMethods).present = (0 as u8);
    return (0 as u32);
}

// source line 7627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11_assoc_res_p2p_ie(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEP2PAssocRes, mut pRcvdAssocReq: *mut sSirAssocReq) -> u32 {
    let mut p2pIe: *const u8 = wlan_get_vendor_ie_ptr_from_oui(((b"Po\xef\xbf\xbd\t\0".as_ptr()) as *const u8), (((4 as i32)) as u8), (((((&raw mut ((*(pRcvdAssocReq)).addIE).addIEdata)) as *mut u8)) as *const u8), ((*(pRcvdAssocReq)).addIE).length);
    if !(p2pIe).is_null() {
        (*(pDot11f)).present = (((1 as i32)) as u8);
        ((*(pDot11f)).P2PStatus).present = (((1 as i32)) as u8);
        ((*(pDot11f)).P2PStatus).status = (0 as u8);
        ((*(pDot11f)).ExtendedListenTiming).present = (0 as u8);
    }
    return (0 as u32);
}

// source line 7645
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_wfatpc(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEWFATPC, mut txPower: u8, mut linkMargin: u8) -> u32 {
    (*(pDot11f)).txPower = txPower;
    (*(pDot11f)).linkMargin = linkMargin;
    (*(pDot11f)).present = (((1 as i32)) as u8);
    return (0 as u32);
}

// source line 7657
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_chan_load_report(mut mac: *mut mac_context, mut dot11f: *mut sDot11fIEMeasurementReport, mut channel_load_report: *mut chan_load_report) {
    (((*(dot11f)).report).channel_load_report).op_class = (*(channel_load_report)).op_class;
    (((*(dot11f)).report).channel_load_report).channel = (*(channel_load_report)).channel;
    qdf_mem_copy((((((&raw mut (((*(dot11f)).report).channel_load_report).meas_start_time)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(channel_load_report)).rrm_scan_tsf)) as *mut u64)) as *const core::ffi::c_void), (((8u64)) as u32));
    (((*(dot11f)).report).channel_load_report).meas_duration = (*(channel_load_report)).meas_duration;
    (((*(dot11f)).report).channel_load_report).chan_load = (*(channel_load_report)).chan_load;
    if (((*(channel_load_report)).wide_bw).is_wide_bw_chan_switch) != 0 {
        ((((*(dot11f)).report).channel_load_report).wide_bw_chan_switch).present = (((1 as i32)) as u8);
        ((((*(dot11f)).report).channel_load_report).wide_bw_chan_switch).new_chan_width = ((*(channel_load_report)).wide_bw).channel_width;
        ((((*(dot11f)).report).channel_load_report).wide_bw_chan_switch).new_center_chan_freq0 = ((*(channel_load_report)).wide_bw).center_chan_freq0;
        ((((*(dot11f)).report).channel_load_report).wide_bw_chan_switch).new_center_chan_freq1 = ((*(channel_load_report)).wide_bw).center_chan_freq1;
    }
    if ((*(channel_load_report)).bw_ind).is_bw_ind_element {
        ((((*(dot11f)).report).channel_load_report).bw_indication).present = (((1 as i32)) as u8);
        sDot11fIEbw_indication::__bf_set_channel_width((((&raw mut (((*(dot11f)).report).channel_load_report).bw_indication)) as *mut sDot11fIEbw_indication), ((*(channel_load_report)).bw_ind).channel_width);
        ((((*(dot11f)).report).channel_load_report).bw_indication).ccfs0 = ((*(channel_load_report)).bw_ind).center_freq_seg0;
        ((((*(dot11f)).report).channel_load_report).bw_indication).ccfs1 = ((*(channel_load_report)).bw_ind).center_freq_seg1;
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"regClass %d chan %d meas_time %lu meas_dur %d, chan_load %d\0".as_ptr()) as *const u8), (((((*(dot11f)).report).channel_load_report).op_class) as i32), (((((*(dot11f)).report).channel_load_report).channel) as i32), (*(channel_load_report)).rrm_scan_tsf, (((((*(dot11f)).report).channel_load_report).meas_duration) as i32), (((((*(dot11f)).report).channel_load_report).chan_load) as i32));
}

// source line 7696
unsafe extern "C" fn populate_dot11f_rrm_counter_stats(mut pdot11f: *mut sDot11fIEMeasurementReport, mut counter_stats: *mut counter_stats, mut reporting_reason_present: *mut bool) {
    let mut reporting_reason: *mut sDot11fIEreporting_reason = (((&raw mut (((*(pdot11f)).report).sta_stats).reporting_reason)) as *mut sDot11fIEreporting_reason);
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_counter_stats).transmitted_fragment_count = (*(counter_stats)).transmitted_fragment_count;
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_counter_stats).group_transmitted_frame_count = (*(counter_stats)).group_transmitted_frame_count;
    if ((*(counter_stats)).failed_count) != 0 {
        sDot11fIEreporting_reason::__bf_set_failed_count(((reporting_reason) as *mut sDot11fIEreporting_reason), (((1 as i32)) as u8));
        (*(reporting_reason_present)) = ((1 as i32)) != 0;
    }
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_counter_stats).failed_count = (*(counter_stats)).failed_count;
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_counter_stats).received_fragment_count = (*(counter_stats)).received_fragment_count;
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_counter_stats).group_received_frame_count = (*(counter_stats)).group_received_frame_count;
    if ((*(counter_stats)).fcs_error_count) != 0 {
        sDot11fIEreporting_reason::__bf_set_fcs_error(((reporting_reason) as *mut sDot11fIEreporting_reason), (((1 as i32)) as u8));
        (*(reporting_reason_present)) = ((1 as i32)) != 0;
    }
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_counter_stats).fcs_error_count = (*(counter_stats)).fcs_error_count;
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_counter_stats).transmitted_frame_count = (*(counter_stats)).transmitted_frame_count;
}

// source line 7734
unsafe extern "C" fn populate_dot11f_rrm_mac_stats(mut pdot11f: *mut sDot11fIEMeasurementReport, mut mac_stats: *mut mac_stats, mut reporting_reason_present: *mut bool) {
    let mut reporting_reason: *mut sDot11fIEreporting_reason = (((&raw mut (((*(pdot11f)).report).sta_stats).reporting_reason)) as *mut sDot11fIEreporting_reason);
    if ((*(mac_stats)).retry_count) != 0 {
        sDot11fIEreporting_reason::__bf_set_retry(((reporting_reason) as *mut sDot11fIEreporting_reason), (((1 as i32)) as u8));
        (*(reporting_reason_present)) = ((1 as i32)) != 0;
    }
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_mac_stats).retry_count = (*(mac_stats)).retry_count;
    if ((*(mac_stats)).multiple_retry_count) != 0 {
        sDot11fIEreporting_reason::__bf_set_multiple_retry(((reporting_reason) as *mut sDot11fIEreporting_reason), (((1 as i32)) as u8));
        (*(reporting_reason_present)) = ((1 as i32)) != 0;
    }
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_mac_stats).multiple_retry_count = (*(mac_stats)).multiple_retry_count;
    if ((*(mac_stats)).frame_duplicate_count) != 0 {
        sDot11fIEreporting_reason::__bf_set_frame_duplicate(((reporting_reason) as *mut sDot11fIEreporting_reason), (((1 as i32)) as u8));
        (*(reporting_reason_present)) = ((1 as i32)) != 0;
    }
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_mac_stats).frame_duplicate_count = (*(mac_stats)).frame_duplicate_count;
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_mac_stats).rts_success_count = (*(mac_stats)).rts_success_count;
    if ((*(mac_stats)).rts_failure_count) != 0 {
        sDot11fIEreporting_reason::__bf_set_rts_failure(((reporting_reason) as *mut sDot11fIEreporting_reason), (((1 as i32)) as u8));
        (*(reporting_reason_present)) = ((1 as i32)) != 0;
    }
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_mac_stats).rts_failure_count = (*(mac_stats)).rts_failure_count;
    if ((*(mac_stats)).ack_failure_count) != 0 {
        sDot11fIEreporting_reason::__bf_set_ack_failure(((reporting_reason) as *mut sDot11fIEreporting_reason), (((1 as i32)) as u8));
        (*(reporting_reason_present)) = ((1 as i32)) != 0;
    }
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_mac_stats).ack_failure_count = (*(mac_stats)).ack_failure_count;
}

// source line 7781
unsafe extern "C" fn populate_dot11f_rrm_access_delay_stats(mut pdot11f: *mut sDot11fIEMeasurementReport, mut access_delay_stats: *mut access_delay_stats) {
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_bss_average_access_delay).ap_average_access_delay = (*(access_delay_stats)).ap_average_access_delay;
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_bss_average_access_delay).average_access_delay_besteffort = (*(access_delay_stats)).average_access_delay_besteffort;
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_bss_average_access_delay).average_access_delay_background = (*(access_delay_stats)).average_access_delay_background;
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_bss_average_access_delay).average_access_delay_video = (*(access_delay_stats)).average_access_delay_video;
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_bss_average_access_delay).average_access_delay_voice = (*(access_delay_stats)).average_access_delay_voice;
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_bss_average_access_delay).station_count = (*(access_delay_stats)).station_count;
    (((((*(pdot11f)).report).sta_stats).statsgroupdata).dot11_bss_average_access_delay).channel_utilization = (*(access_delay_stats)).channel_utilization;
}

// source line 7808
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_rrm_sta_stats_report(mut mac: *mut mac_context, mut pdot11f: *mut sDot11fIEMeasurementReport, mut statistics_report: *mut statistics_report) -> u32 {
    let mut counter_stats: counter_stats = core::mem::zeroed::<counter_stats>();
    let mut mac_stats: mac_stats = core::mem::zeroed::<mac_stats>();
    let mut access_delay_stats: access_delay_stats = core::mem::zeroed::<access_delay_stats>();
    let mut reporting_reason_present: bool = ((0 as i32)) != 0;
    counter_stats = ((*(statistics_report)).group_stats).counter_stats;
    mac_stats = ((*(statistics_report)).group_stats).mac_stats;
    access_delay_stats = ((*(statistics_report)).group_stats).access_delay_stats;
    (((*(pdot11f)).report).sta_stats).meas_duration = (*(statistics_report)).meas_duration;
    (((*(pdot11f)).report).sta_stats).group_id = (*(statistics_report)).group_id;
    ((((*(pdot11f)).report).sta_stats).reporting_reason).present = (0 as u8);
    match (((((*(statistics_report)).group_id) as i32)) as i128) {
        0 => '__kf_sw_1: {
            populate_dot11f_rrm_counter_stats(pdot11f, (((&raw mut (counter_stats))) as *mut counter_stats), (((&raw mut (reporting_reason_present))) as *mut bool));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            populate_dot11f_rrm_mac_stats(pdot11f, (((&raw mut (mac_stats))) as *mut mac_stats), (((&raw mut (reporting_reason_present))) as *mut bool));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            populate_dot11f_rrm_access_delay_stats(pdot11f, (((&raw mut (access_delay_stats))) as *mut access_delay_stats));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: group id not supported %d\0".as_ptr()) as *const u8), ((b"populate_dot11f_rrm_sta_stats_report\0".as_ptr()) as *const u8), (((*(statistics_report)).group_id) as i32));
            return (0 as u32);
        },
    }
    if reporting_reason_present {
        ((((*(pdot11f)).report).sta_stats).reporting_reason).present = (((1 as i32)) as u8);
    }
    return (0 as u32);
}

// source line 7851
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_beacon_report(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEMeasurementReport, mut pBeaconReport: *mut sSirMacBeaconReport, mut is_last_frame: bool) -> u32 {
    let mut frm_body_frag_id: *mut sDot11fIEbeacon_report_frm_body_fragment_id = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fIEbeacon_report_frm_body_fragment_id);
    (((*(pDot11f)).report).Beacon).regClass = (*(pBeaconReport)).regClass;
    (((*(pDot11f)).report).Beacon).channel = (*(pBeaconReport)).channel;
    qdf_mem_copy((((((&raw mut (((*(pDot11f)).report).Beacon).meas_start_time)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeaconReport)).measStartTime)) as *mut u8)) as *const core::ffi::c_void), (((8u64)) as u32));
    (((*(pDot11f)).report).Beacon).meas_duration = (((*(pBeaconReport)).measDuration) as u16);
    __anon_rec_8c870756d77b::__bf_set_condensed_PHY((((&raw mut ((*(pDot11f)).report).Beacon)) as *mut __anon_rec_8c870756d77b), (*(pBeaconReport)).phyType);
    __anon_rec_8c870756d77b::__bf_set_reported_frame_type((((&raw mut ((*(pDot11f)).report).Beacon)) as *mut __anon_rec_8c870756d77b), (((!(((*(pBeaconReport)).bcnProbeRsp) != 0))) as u8));
    (((*(pDot11f)).report).Beacon).RCPI = (*(pBeaconReport)).rcpi;
    (((*(pDot11f)).report).Beacon).RSNI = (*(pBeaconReport)).rsni;
    qdf_mem_copy((((((&raw mut (((*(pDot11f)).report).Beacon).BSSID)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeaconReport)).bssid)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
    (((*(pDot11f)).report).Beacon).antenna_id = (*(pBeaconReport)).antennaId;
    (((*(pDot11f)).report).Beacon).parent_TSF = (*(pBeaconReport)).parentTSF;
    if ((*(pBeaconReport)).numIes) != 0 {
        ((((*(pDot11f)).report).Beacon).BeaconReportFrmBody).present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut ((((*(pDot11f)).report).Beacon).BeaconReportFrmBody).reportedFields)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pBeaconReport)).Ies)) as *mut u8)) as *const core::ffi::c_void), (((*(pBeaconReport)).numIes) as u32));
        ((((*(pDot11f)).report).Beacon).BeaconReportFrmBody).num_reportedFields = (*(pBeaconReport)).numIes;
    }
    if ((*(pBeaconReport)).last_bcn_report_ind_support) != 0 {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Including Last Beacon Report in RRM Frame\0".as_ptr()) as *const u8));
        frm_body_frag_id = (((&raw mut (((*(pDot11f)).report).Beacon).beacon_report_frm_body_fragment_id)) as *mut sDot11fIEbeacon_report_frm_body_fragment_id);
        (*(frm_body_frag_id)).present = (((1 as i32)) as u8);
        sDot11fIEbeacon_report_frm_body_fragment_id::__bf_set_beacon_report_id(((frm_body_frag_id) as *mut sDot11fIEbeacon_report_frm_body_fragment_id), ((((*(pBeaconReport)).frame_body_frag_id).id) as u16));
        sDot11fIEbeacon_report_frm_body_fragment_id::__bf_set_fragment_id_number(((frm_body_frag_id) as *mut sDot11fIEbeacon_report_frm_body_fragment_id), ((((*(pBeaconReport)).frame_body_frag_id).frag_id) as u16));
        sDot11fIEbeacon_report_frm_body_fragment_id::__bf_set_more_fragments(((frm_body_frag_id) as *mut sDot11fIEbeacon_report_frm_body_fragment_id), ((((*(pBeaconReport)).frame_body_frag_id).more_frags) as u16));
        ((((*(pDot11f)).report).Beacon).last_beacon_report_indication).present = (((1 as i32)) as u8);
        ((((*(pDot11f)).report).Beacon).last_beacon_report_indication).last_fragment = ((is_last_frame) as u8);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"id %d frag_id %d more_frags %d is_last_frame %d\0".as_ptr()) as *const u8), ((sDot11fIEbeacon_report_frm_body_fragment_id::__bf_get_beacon_report_id(((frm_body_frag_id) as *const sDot11fIEbeacon_report_frm_body_fragment_id))) as i32), ((sDot11fIEbeacon_report_frm_body_fragment_id::__bf_get_fragment_id_number(((frm_body_frag_id) as *const sDot11fIEbeacon_report_frm_body_fragment_id))) as i32), ((sDot11fIEbeacon_report_frm_body_fragment_id::__bf_get_more_fragments(((frm_body_frag_id) as *const sDot11fIEbeacon_report_frm_body_fragment_id))) as i32), ((is_last_frame) as i32));
    }
    return (0 as u32);
}

// source line 7911
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_rrm_ie(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIERRMEnabledCap, mut pe_session: *mut pe_session) -> u32 {
    let mut pRrmCaps: *mut sRRMCaps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sRRMCaps);
    let mut bytes: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    pRrmCaps = rrm_get_capabilities(mac, pe_session);
    sDot11fIERRMEnabledCap::__bf_set_LinkMeasurement(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_LinkMeasurement(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_NeighborRpt(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_NeighborRpt(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_parallel(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_parallel(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_repeated(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_repeated(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_BeaconPassive(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_BeaconPassive(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_BeaconActive(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_BeaconActive(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_BeaconTable(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_BeaconTable(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_BeaconRepCond(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_BeaconRepCond(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_FrameMeasurement(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_FrameMeasurement(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_ChannelLoad(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_ChannelLoad(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_NoiseHistogram(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_NoiseHistogram(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_statistics(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_statistics(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_LCIMeasurement(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_LCIMeasurement(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_LCIAzimuth(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_LCIAzimuth(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_TCMCapability(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_TCMCapability(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_triggeredTCM(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_triggeredTCM(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_APChanReport(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_APChanReport(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_RRMMIBEnabled(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_RRMMIBEnabled(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_operatingChanMax(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_operatingChanMax(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_nonOperatinChanMax(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_nonOperatingChanMax(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_MeasurementPilot(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_MeasurementPilot(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_MeasurementPilotEnabled(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_MeasurementPilotEnabled(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_NeighborTSFOffset(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_NeighborTSFOffset(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_RCPIMeasurement(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_RCPIMeasurement(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_RSNIMeasurement(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_RSNIMeasurement(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_BssAvgAccessDelay(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_BssAvgAccessDelay(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_BSSAvailAdmission(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_BSSAvailAdmission(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_AntennaInformation(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_AntennaInformation(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_fine_time_meas_rpt(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_fine_time_meas_rpt(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_lci_capability(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_lci_capability(((pRrmCaps) as *const sRRMCaps)));
    sDot11fIERRMEnabledCap::__bf_set_reserved(((pDot11f) as *mut sDot11fIERRMEnabledCap), sRRMCaps::__bf_get_reserved(((pRrmCaps) as *const sRRMCaps)));
    bytes = (((pDot11f) as *mut u8)).wrapping_offset(((1 as i32)) as isize);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"RRM Enabled Cap IE: %02x %02x %02x %02x %02x\0".as_ptr()) as *const u8), (((*(bytes).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(bytes).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(bytes).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(bytes).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(bytes).wrapping_offset(((4 as i32)) as isize))) as i32));
    (*(pDot11f)).present = (((1 as i32)) as u8);
    return (0 as u32);
}

// source line 7960
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_mdie(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIEMobilityDomain, mut mdie: *mut u8) {
    (*(pDot11f)).present = (((1 as i32)) as u8);
    (*(pDot11f)).MDID = (((((((((*(mdie).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*(mdie).wrapping_offset(((0 as i32)) as isize))) as i32)))) as u16);
    sDot11fIEMobilityDomain::__bf_set_overDSCap(((pDot11f) as *mut sDot11fIEMobilityDomain), (((((((*(mdie).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((1 as i32)))) as u8));
    sDot11fIEMobilityDomain::__bf_set_resourceReqCap(((pDot11f) as *mut sDot11fIEMobilityDomain), (((((((((*(mdie).wrapping_offset(((2 as i32)) as isize))) as i32)) >> (((1 as i32)) as u32))) & ((1 as i32)))) as u8));
}

// source line 7974
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_fils_ft_info(mut mac: *mut mac_context, mut ft_info: *mut sDot11fIEFTInfo, mut pe_session: *mut pe_session) {
    let mut ft_fils_info: *mut pe_fils_session = (*(pe_session)).fils_info;
    if (!(!(ft_fils_info).is_null())) {
        return;
    }
    if (!(((*(ft_fils_info)).ft_ie).present)) {
        (*(ft_info)).present = (0 as u8);
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FT IE doesn't exist\0".as_ptr()) as *const u8), ((b"populate_fils_ft_info\0".as_ptr()) as *const u8));
        return;
    }
    sDot11fIEFTInfo::__bf_set_IECount(((ft_info) as *mut sDot11fIEFTInfo), ((((*(ft_fils_info)).ft_ie).element_count) as u16));
    qdf_mem_copy((((((&raw mut (*(ft_info)).MIC)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(ft_fils_info)).ft_ie).mic)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(ft_info)).Anonce)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(ft_fils_info)).ft_ie).anonce)) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(ft_info)).Snonce)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(ft_fils_info)).ft_ie).snonce)) as *mut u8)) as *const core::ffi::c_void), (((32 as i32)) as u32));
    if ((((((*(ft_fils_info)).ft_ie).r0kh_id_len) as i32)) > ((0 as i32))) {
        ((*(ft_info)).R0KH_ID).present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut ((*(ft_info)).R0KH_ID).PMK_R0_ID)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(ft_fils_info)).ft_ie).r0kh_id)) as *mut u8)) as *const core::ffi::c_void), ((((*(ft_fils_info)).ft_ie).r0kh_id_len) as u32));
        ((*(ft_info)).R0KH_ID).num_PMK_R0_ID = ((*(ft_fils_info)).ft_ie).r0kh_id_len;
    }
    ((*(ft_info)).R1KH_ID).present = (((1 as i32)) as u8);
    qdf_mem_copy((((((&raw mut ((*(ft_info)).R1KH_ID).PMK_R1_ID)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(ft_fils_info)).ft_ie).r1kh_id)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(ft_info)).GTK)) as *mut sDot11fIEGTK)) as *mut core::ffi::c_void), (((((&raw mut ((*(ft_fils_info)).ft_ie).gtk_ie)) as *mut mac_ft_gtk_ie)) as *const core::ffi::c_void), (((46u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(ft_info)).IGTK)) as *mut sDot11fIEIGTK)) as *mut core::ffi::c_void), (((((&raw mut ((*(ft_fils_info)).ft_ie).igtk_ie)) as *mut mac_ft_igtk_ie)) as *const core::ffi::c_void), (((34u64)) as u32));
    (*(ft_info)).present = (((1 as i32)) as u8);
}

// source line 8022
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_assoc_rsp_rates(mut mac: *mut mac_context, mut pSupp: *mut sDot11fIESuppRates, mut pExt: *mut sDot11fIEExtSuppRates, mut _11bRates: *mut u16, mut _11aRates: *mut u16) {
    let mut num_supp: u8 = (0 as u8);
    let mut num_ext: u8 = (0 as u8);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = num_supp; let __nv = (__old).wrapping_add(1); num_supp = __nv; __old } }; }
            if !(((((((i) as i32)) < ((4 as i32)))) && (((((*(_11bRates).wrapping_offset((i) as isize))) as i32)) != 0))) { break '__kf_loop_1; }
            (*((((&raw mut (*(pSupp)).rates)) as *mut u8)).wrapping_offset((num_supp) as isize)) = (((*(_11bRates).wrapping_offset((i) as isize))) as u8);
        }
    }
    {
        j = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((((j) as i32)) < ((8 as i32)))) && (((((*(_11aRates).wrapping_offset((j) as isize))) as i32)) != 0))) { break '__kf_loop_2; }
            if ((((num_supp) as i32)) < ((8 as i32))) {
                (*((((&raw mut (*(pSupp)).rates)) as *mut u8)).wrapping_offset(({ let __old = num_supp; let __nv = (__old).wrapping_add(1); num_supp = __nv; __old }) as isize)) = (((*(_11aRates).wrapping_offset((j) as isize))) as u8);
            } else {
                (*((((&raw mut (*(pExt)).rates)) as *mut u8)).wrapping_offset(({ let __old = num_ext; let __nv = (__old).wrapping_add(1); num_ext = __nv; __old }) as isize)) = (((*(_11aRates).wrapping_offset((j) as isize))) as u8);
            }
        }
    }
    if (num_supp) != 0 {
        (*(pSupp)).num_rates = num_supp;
        (*(pSupp)).present = (((1 as i32)) as u8);
    }
    if (num_ext) != 0 {
        (*(pExt)).num_rates = num_ext;
        (*(pExt)).present = (((1 as i32)) as u8);
    }
}

// source line 8050
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_timeout_interval(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fIETimeoutInterval, mut r#type: u8, mut value: u32) {
    (*(pDot11f)).present = (((1 as i32)) as u8);
    (*(pDot11f)).timeoutType = r#type;
    (*(pDot11f)).timeoutValue = value;
}

// source line 8067
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_timing_advert_frame(mut mac_ctx: *mut mac_context, mut frame: *mut sDot11fTimingAdvertisementFrame) -> u32 {
    let mut val: u32 = (0 as u32);
    val = ((((*((*(mac_ctx)).mlme_cfg)).wep_params).is_privacy_enabled) as u32);
    if (val) != 0 {
        sDot11fFfCapabilities::__bf_set_privacy((((&raw mut (*(frame)).Capabilities)) as *mut sDot11fFfCapabilities), (((1 as i32)) as u16));
    }
    if ((*((*(mac_ctx)).mlme_cfg)).ht_caps).short_preamble {
        sDot11fFfCapabilities::__bf_set_shortPreamble((((&raw mut (*(frame)).Capabilities)) as *mut sDot11fFfCapabilities), (((1 as i32)) as u16));
    }
    if ((*((*(mac_ctx)).mlme_cfg)).gen).enabled_11h {
        sDot11fFfCapabilities::__bf_set_spectrumMgt((((&raw mut (*(frame)).Capabilities)) as *mut sDot11fFfCapabilities), (((1 as i32)) as u16));
    }
    if ((*((*(mac_ctx)).mlme_cfg)).wmm_params).qos_enabled {
        sDot11fFfCapabilities::__bf_set_qos((((&raw mut (*(frame)).Capabilities)) as *mut sDot11fFfCapabilities), (((1 as i32)) as u16));
    }
    if ((*((*(mac_ctx)).mlme_cfg)).roam_scoring).apsd_enabled {
        sDot11fFfCapabilities::__bf_set_apsd((((&raw mut (*(frame)).Capabilities)) as *mut sDot11fFfCapabilities), (((1 as i32)) as u16));
    }
    val = ((*((*(mac_ctx)).mlme_cfg)).feature_flags).enable_block_ack;
    sDot11fFfCapabilities::__bf_set_delayedBA((((&raw mut (*(frame)).Capabilities)) as *mut sDot11fFfCapabilities), ((((val) & ((((1 as i32)) as u32)))) as u16));
    sDot11fFfCapabilities::__bf_set_immediateBA((((&raw mut (*(frame)).Capabilities)) as *mut sDot11fFfCapabilities), ((((((val) >> (((1 as i32)) as u32))) & ((((1 as i32)) as u32)))) as u16));
    populate_dot11f_country(mac_ctx, (((&raw mut (*(frame)).Country)) as *mut sDot11fIECountry), (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session));
    ((*(frame)).PowerConstraints).localPowerConstraints = ((*((*(mac_ctx)).mlme_cfg)).power).local_power_constraint;
    ((*(frame)).PowerConstraints).present = (((1 as i32)) as u8);
    ((*(frame)).TimeAdvertisement).present = (((1 as i32)) as u8);
    ((*(frame)).TimeAdvertisement).timing_capabilities = (((1 as i32)) as u8);
    return (0 as u32);
}

// source line 8114
unsafe extern "C" fn twt_get_requestor_flag(mut mac: *mut mac_context) -> bool {
    let mut req_flag: bool = ((0 as i32)) != 0;
    wlan_twt_cfg_get_req_flag((*(mac)).psoc, (((&raw mut (req_flag))) as *mut bool));
    return req_flag;
}

// source line 8123
unsafe extern "C" fn twt_get_responder_flag(mut mac: *mut mac_context) -> bool {
    let mut res_flag: bool = ((0 as i32)) != 0;
    wlan_twt_cfg_get_res_flag((*(mac)).psoc, (((&raw mut (res_flag))) as *mut bool));
    return res_flag;
}

// source line 8148
unsafe extern "C" fn populate_dot11f_twt_he_cap(mut mac: *mut mac_context, mut session: *mut pe_session, mut he_cap: *mut sDot11fIEhe_cap) {
    let mut twt_requestor: bool = ((0 as i32)) != 0;
    let mut twt_responder: bool = ((0 as i32)) != 0;
    let mut bcast_requestor: bool = ((0 as i32)) != 0;
    let mut bcast_responder: bool = ((0 as i32)) != 0;
    wlan_twt_get_bcast_requestor_cfg((*(mac)).psoc, (((&raw mut (bcast_requestor))) as *mut bool));
    bcast_requestor = (((((bcast_requestor) as i32)) != 0) && ((!(((*((*(mac)).mlme_cfg)).twt_cfg).disable_btwt_usr_cfg))));
    wlan_twt_get_bcast_responder_cfg((*(mac)).psoc, (((&raw mut (bcast_responder))) as *mut bool));
    sDot11fIEhe_cap::__bf_set_broadcast_twt(((he_cap) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_twt_request(((he_cap) as *mut sDot11fIEhe_cap), (0 as u32));
    sDot11fIEhe_cap::__bf_set_twt_responder(((he_cap) as *mut sDot11fIEhe_cap), (0 as u32));
    match (((*(session)).opmode) as i128) {
        0 | 2 => '__kf_sw_1: {
            wlan_twt_get_requestor_cfg((*(mac)).psoc, (((&raw mut (twt_requestor))) as *mut bool));
            sDot11fIEhe_cap::__bf_set_twt_request(((he_cap) as *mut sDot11fIEhe_cap), (((((((twt_requestor) as i32)) != 0) && ((((twt_get_requestor_flag(mac)) as i32)) != 0))) as u32));
            sDot11fIEhe_cap::__bf_set_broadcast_twt(((he_cap) as *mut sDot11fIEhe_cap), ((bcast_requestor) as u32));
            break '__kf_sw_1;
        },
        1 | 3 => '__kf_sw_1: {
            wlan_twt_get_responder_cfg((*(mac)).psoc, (((&raw mut (twt_responder))) as *mut bool));
            if policy_mgr_is_vdev_ll_lt_sap((*(mac)).psoc, ((pe_session::__fld_get_vdev_id(((session) as *const pe_session))) as u32)) {
                sDot11fIEhe_cap::__bf_set_twt_responder(((he_cap) as *mut sDot11fIEhe_cap), ((twt_responder) as u32));
            } else {
                sDot11fIEhe_cap::__bf_set_twt_responder(((he_cap) as *mut sDot11fIEhe_cap), (((((((twt_responder) as i32)) != 0) && ((((twt_get_responder_flag(mac)) as i32)) != 0))) as u32));
            }
            sDot11fIEhe_cap::__bf_set_broadcast_twt(((he_cap) as *mut sDot11fIEhe_cap), ((bcast_responder) as u32));
            __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev:%d bcast_responder:%d twt_responder:%d\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((session) as *const pe_session))) as i32), ((sDot11fIEhe_cap::__bf_get_broadcast_twt(((he_cap) as *const sDot11fIEhe_cap))) as i32), ((sDot11fIEhe_cap::__bf_get_twt_responder(((he_cap) as *const sDot11fIEhe_cap))) as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 8209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_he_caps(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut opmode: u32, mut freq: u32, mut ch_width: u32, mut he_cap: *mut sDot11fIEhe_cap) -> u32 {
    let mut ppet: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut nss: u8 = 0 as u8;
    let mut value: u32 = 0 as u32;
    let mut max_ch_width: u32 = 0 as u32;
    '__lbl_fill_nss: {
        value = (0 as u32);
        (*(he_cap)).present = (((1 as i32)) as u8);
        nss = (((if !(session).is_null() { (((*(session)).nss) as i32) } else { (2 as i32) })) as u8);
        if (!(!(session).is_null())) {
            qdf_mem_copy(((he_cap) as *mut core::ffi::c_void), (((((&raw mut ((*((*(mac_ctx)).mlme_cfg)).he_caps).dot11_he_cap)) as *mut sDot11fIEhe_cap)) as *const core::ffi::c_void), (((60u64)) as u32));
            if (!((freq) != 0)) {
                break '__lbl_fill_nss;
            }
        } else {
            qdf_mem_copy(((he_cap) as *mut core::ffi::c_void), (((((&raw mut (*(session)).he_config)) as *mut sDot11fIEhe_cap)) as *const core::ffi::c_void), (((60u64)) as u32));
            populate_dot11f_twt_he_cap(mac_ctx, session, he_cap);
            if (((((*(session)).opmode) == ((0 as u32)))) || ((((*(session)).opmode) == ((((2 as i32)) as u32))))) {
                max_ch_width = wlan_mlme_get_max_bw();
                if ((((ch_width) == ((((2 as i32)) as u32)))) && (((max_ch_width) >= ((((3 as i32)) as u32))))) {
                    ch_width = (((3 as i32)) as u32);
                }
            }
        }
        if (sDot11fIEhe_cap::__bf_get_ppet_present(((he_cap) as *const sDot11fIEhe_cap))) != 0 {
            value = (((25 as i32)) as u32);
            if (!(wlan_reg_is_24ghz_ch_freq(freq))) {
                qdf_mem_copy((((((&raw mut (((*(he_cap)).ppet).ppe_threshold).ppe_th)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((*(mac_ctx)).mlme_cfg)).he_caps).he_ppet_5g)) as *mut u8)) as *const core::ffi::c_void), value);
            } else {
                qdf_mem_copy((((((&raw mut (((*(he_cap)).ppet).ppe_threshold).ppe_th)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((*(mac_ctx)).mlme_cfg)).he_caps).he_ppet_2g)) as *mut u8)) as *const core::ffi::c_void), value);
            }
            ppet = (((&raw mut (((*(he_cap)).ppet).ppe_threshold).ppe_th)) as *mut u8);
            (((*(he_cap)).ppet).ppe_threshold).num_ppe_th = ((lim_truncate_ppet(ppet, value)) as u8);
        } else {
            (((*(he_cap)).ppet).ppe_threshold).num_ppe_th = (0 as u8);
        }
        if wlan_reg_is_24ghz_ch_freq(freq) {
            sDot11fIEhe_cap::__bf_set_chan_width_1(((he_cap) as *mut sDot11fIEhe_cap), (0 as u32));
            sDot11fIEhe_cap::__bf_set_chan_width_2(((he_cap) as *mut sDot11fIEhe_cap), (0 as u32));
            sDot11fIEhe_cap::__bf_set_chan_width_3(((he_cap) as *mut sDot11fIEhe_cap), (0 as u32));
            sDot11fIEhe_cap::__bf_set_chan_width_5(((he_cap) as *mut sDot11fIEhe_cap), (0 as u32));
            sDot11fIEhe_cap::__bf_set_chan_width_6(((he_cap) as *mut sDot11fIEhe_cap), (0 as u32));
        } else {
            sDot11fIEhe_cap::__bf_set_chan_width_0(((he_cap) as *mut sDot11fIEhe_cap), (0 as u32));
            sDot11fIEhe_cap::__bf_set_chan_width_4(((he_cap) as *mut sDot11fIEhe_cap), (0 as u32));
            sDot11fIEhe_cap::__bf_set_chan_width_6(((he_cap) as *mut sDot11fIEhe_cap), (0 as u32));
            if ((ch_width) < ((((1 as i32)) as u32))) {
                sDot11fIEhe_cap::__bf_set_chan_width_1(((he_cap) as *mut sDot11fIEhe_cap), (0 as u32));
                sDot11fIEhe_cap::__bf_set_chan_width_2(((he_cap) as *mut sDot11fIEhe_cap), (0 as u32));
                sDot11fIEhe_cap::__bf_set_chan_width_3(((he_cap) as *mut sDot11fIEhe_cap), (0 as u32));
            } else {
                if ((ch_width) <= ((((2 as i32)) as u32))) {
                    sDot11fIEhe_cap::__bf_set_chan_width_2(((he_cap) as *mut sDot11fIEhe_cap), (0 as u32));
                    sDot11fIEhe_cap::__bf_set_chan_width_3(((he_cap) as *mut sDot11fIEhe_cap), (0 as u32));
                } else {
                    if ((ch_width) == ((((3 as i32)) as u32))) {
                        sDot11fIEhe_cap::__bf_set_chan_width_3(((he_cap) as *mut sDot11fIEhe_cap), (0 as u32));
                    }
                }
            }
        }
    } // label: fill_nss
    { let __lp = ((&raw mut (*(he_cap)).rx_he_mcs_map_lt_80)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((((65535 as i32)) as u64)) ^ ((((((1 as u64)) << ((((((nss) as i32)) << (((1 as i32)) as u32))) as u32))).wrapping_sub((((1 as i32)) as u64)))))) as u16))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(he_cap)).tx_he_mcs_map_lt_80)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((((65535 as i32)) as u64)) ^ ((((((1 as u64)) << ((((((nss) as i32)) << (((1 as i32)) as u32))) as u32))).wrapping_sub((((1 as i32)) as u64)))))) as u16))); *__lp = __nv; __nv };
    { let __lp = ((((((&raw mut (*(he_cap)).rx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((((65535 as i32)) as u64)) ^ ((((((1 as u64)) << ((((((nss) as i32)) << (((1 as i32)) as u32))) as u32))).wrapping_sub((((1 as i32)) as u64)))))) as u16))); *__lp = __nv; __nv };
    { let __lp = ((((((&raw mut (*(he_cap)).tx_he_mcs_map_160)) as *mut [u8; 2])) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((((65535 as i32)) as u64)) ^ ((((((1 as u64)) << ((((((nss) as i32)) << (((1 as i32)) as u32))) as u32))).wrapping_sub((((1 as i32)) as u64)))))) as u16))); *__lp = __nv; __nv };
    { let __lp = ((((((&raw mut (*(he_cap)).rx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((((65535 as i32)) as u64)) ^ ((((((1 as u64)) << ((((((nss) as i32)) << (((1 as i32)) as u32))) as u32))).wrapping_sub((((1 as i32)) as u64)))))) as u16))); *__lp = __nv; __nv };
    { let __lp = ((((((&raw mut (*(he_cap)).tx_he_mcs_map_80_80)) as *mut [u8; 2])) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((((65535 as i32)) as u64)) ^ ((((((1 as u64)) << ((((((nss) as i32)) << (((1 as i32)) as u32))) as u32))).wrapping_sub((((1 as i32)) as u64)))))) as u16))); *__lp = __nv; __nv };
    return (0 as u32);
    0 as u32
}

// source line 8307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_he_caps_by_band(mut mac_ctx: *mut mac_context, mut is_2g: bool, mut he_cap: *mut sDot11fIEhe_cap, mut session: *mut pe_session) -> u32 {
    let mut ppet: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ppet_value: u32 = (0 as u32);
    if is_2g {
        qdf_mem_copy(((he_cap) as *mut core::ffi::c_void), (((((&raw mut (*(mac_ctx)).he_cap_2g)) as *mut sDot11fIEhe_cap)) as *const core::ffi::c_void), (((60u64)) as u32));
        if !(session).is_null() {
            sDot11fIEhe_cap::__bf_set_chan_width_0(((he_cap) as *mut sDot11fIEhe_cap), ((lim_get_sta_cb_mode_for_24ghz(mac_ctx, pe_session::__fld_get_vdev_id(((session) as *const pe_session)))) as u32));
        }
    } else {
        qdf_mem_copy(((he_cap) as *mut core::ffi::c_void), (((((&raw mut (*(mac_ctx)).he_cap_5g)) as *mut sDot11fIEhe_cap)) as *const core::ffi::c_void), (((60u64)) as u32));
    }
    if !(session).is_null() {
        populate_dot11f_twt_he_cap(mac_ctx, session, he_cap);
    }
    if (sDot11fIEhe_cap::__bf_get_ppet_present(((he_cap) as *const sDot11fIEhe_cap))) != 0 {
        ppet_value = (((25 as i32)) as u32);
        if (!(is_2g)) {
            qdf_mem_copy((((((&raw mut (((*(he_cap)).ppet).ppe_threshold).ppe_th)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((*(mac_ctx)).mlme_cfg)).he_caps).he_ppet_5g)) as *mut u8)) as *const core::ffi::c_void), ppet_value);
        } else {
            qdf_mem_copy((((((&raw mut (((*(he_cap)).ppet).ppe_threshold).ppe_th)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((*(mac_ctx)).mlme_cfg)).he_caps).he_ppet_2g)) as *mut u8)) as *const core::ffi::c_void), ppet_value);
        }
        ppet = (((&raw mut (((*(he_cap)).ppet).ppe_threshold).ppe_th)) as *mut u8);
        (((*(he_cap)).ppet).ppe_threshold).num_ppe_th = ((lim_truncate_ppet(ppet, ppet_value)) as u8);
    } else {
        (((*(he_cap)).ppet).ppe_threshold).num_ppe_th = (0 as u8);
    }
    return (0 as u32);
}

// source line 8359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_he_operation(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut he_op: *mut sDot11fIEhe_op) -> u32 {
    let mut ap_pwr_type: u32 = 0 as u32;
    let mut ch_width: u32 = 0 as u32;
    qdf_mem_copy(((he_op) as *mut core::ffi::c_void), (((((&raw mut (*(session)).he_op)) as *mut sDot11fIEhe_op)) as *const core::ffi::c_void), (((18u64)) as u32));
    ch_width = wlan_dnw_update_bandwidth((*(session)).vdev, (*(session)).ch_width);
    (*(he_op)).present = (((1 as i32)) as u8);
    sDot11fIEhe_op::__bf_set_vht_oper_present(((he_op) as *mut sDot11fIEhe_op), (0 as u16));
    if ((((((*(session)).he_6ghz_band) as i32)) != 0) || ((((((policy_mgr_is_vdev_ll_lt_sap((*(mac_ctx)).psoc, ((pe_session::__fld_get_vdev_id(((session) as *const pe_session))) as u32))) as i32)) != 0) && ((((wlan_reg_is_6ghz_chan_freq((((*(session)).curr_op_freq) as u16))) as i32)) != 0)))) {
        sDot11fIEhe_op::__bf_set_oper_info_6g_present(((he_op) as *mut sDot11fIEhe_op), (((1 as i32)) as u8));
        if (((*(session)).bssType) != ((((1 as i32)) as u32))) {
            __anon_rec_18587cfda5e3::__bf_set_ch_width((((&raw mut ((*(he_op)).oper_info_6g).info)) as *mut __anon_rec_18587cfda5e3), ((ch_width) as u8));
            (((*(he_op)).oper_info_6g).info).center_freq_seg0 = (*(session)).ch_center_freq_seg0;
            if ((((ch_width) == ((((4 as i32)) as u32)))) || (((ch_width) == ((((3 as i32)) as u32))))) {
                (((*(he_op)).oper_info_6g).info).center_freq_seg1 = (*(session)).ch_center_freq_seg1;
                __anon_rec_18587cfda5e3::__bf_set_ch_width((((&raw mut ((*(he_op)).oper_info_6g).info)) as *mut __anon_rec_18587cfda5e3), (((3 as i32)) as u8));
            } else {
                (((*(he_op)).oper_info_6g).info).center_freq_seg1 = (0 as u8);
            }
        }
        (((*(he_op)).oper_info_6g).info).primary_ch = wlan_reg_freq_to_chan((*(mac_ctx)).pdev, (*(session)).curr_op_freq);
        __anon_rec_18587cfda5e3::__bf_set_dup_bcon((((&raw mut ((*(he_op)).oper_info_6g).info)) as *mut __anon_rec_18587cfda5e3), (0 as u8));
        (((*(he_op)).oper_info_6g).info).min_rate = (0 as u8);
        wlan_reg_get_cur_6g_ap_pwr_type((*(mac_ctx)).pdev, (((&raw mut (ap_pwr_type))) as *mut u32));
        __anon_rec_18587cfda5e3::__bf_set_reg_info((((&raw mut ((*(he_op)).oper_info_6g).info)) as *mut __anon_rec_18587cfda5e3), ((ap_pwr_type) as u8));
    }
    return (0 as u32);
}

// source line 8401
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_sr_info(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut sr_info: *mut sDot11fIEspatial_reuse) -> u32 {
    let mut non_srg_pd_offset: u8 = 0 as u8;
    let mut sr_ctrl: u8 = wlan_vdev_mlme_get_sr_ctrl((*(session)).vdev);
    let mut sr_enabled: bool = wlan_vdev_mlme_get_he_spr_enabled((*(session)).vdev);
    if (!(sr_enabled)) {
        return (0 as u32);
    }
    (*(sr_info)).present = (((1 as i32)) as u8);
    sDot11fIEspatial_reuse::__bf_set_psr_disallow(((sr_info) as *mut sDot11fIEspatial_reuse), (((1 as i32)) as u8));
    sDot11fIEspatial_reuse::__bf_set_srg_info_present(((sr_info) as *mut sDot11fIEspatial_reuse), (0 as u8));
    sDot11fIEspatial_reuse::__bf_set_non_srg_offset_present(((sr_info) as *mut sDot11fIEspatial_reuse), (0 as u8));
    sDot11fIEspatial_reuse::__bf_set_non_srg_pd_sr_disallow(((sr_info) as *mut sDot11fIEspatial_reuse), (((!((!((((((sr_ctrl) as i32)) & ((2 as i32)))) != 0))))) as u8));
    if (((!((sDot11fIEspatial_reuse::__bf_get_non_srg_pd_sr_disallow(((sr_info) as *const sDot11fIEspatial_reuse))) != 0))) && ((((((sr_ctrl) as i32)) & ((4 as i32)))) != 0)) {
        non_srg_pd_offset = wlan_vdev_mlme_get_non_srg_pd_offset((*(session)).vdev);
        sDot11fIEspatial_reuse::__bf_set_non_srg_offset_present(((sr_info) as *mut sDot11fIEspatial_reuse), (((1 as i32)) as u8));
        (((*(sr_info)).non_srg_offset).info).non_srg_pd_max_offset = non_srg_pd_offset;
    }
    if (((((sr_ctrl) as i32)) & ((16 as i32)))) != 0 {
        sDot11fIEspatial_reuse::__bf_set_sr_value15_allow(((sr_info) as *mut sDot11fIEspatial_reuse), (((1 as i32)) as u8));
    }
    return (0 as u32);
}

// source line 8435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_he_6ghz_cap(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut he_6g_cap: *mut sDot11fIEhe_6ghz_band_cap) -> u32 {
    let mut ht_cap_info: *mut mlme_ht_capabilities_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_ht_capabilities_info);
    let mut vht_cap_info: *mut mlme_vht_capabilities_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_vht_capabilities_info);
    if ((!(session).is_null()) && ((!((*(session)).he_6ghz_band)))) {
        return (0 as u32);
    }
    ht_cap_info = (((&raw mut ((*((*(mac_ctx)).mlme_cfg)).ht_caps).ht_cap_info)) as *mut mlme_ht_capabilities_info);
    vht_cap_info = (((&raw mut ((*((*(mac_ctx)).mlme_cfg)).vht_caps).vht_cap_info)) as *mut mlme_vht_capabilities_info);
    (*(he_6g_cap)).present = (((1 as i32)) as u8);
    sDot11fIEhe_6ghz_band_cap::__bf_set_min_mpdu_start_spacing(((he_6g_cap) as *mut sDot11fIEhe_6ghz_band_cap), ((mlme_ht_param_info::__bf_get_mpdu_density((((&raw mut ((*((*(mac_ctx)).mlme_cfg)).ht_caps).ampdu_params)) as *const mlme_ht_param_info))) as u16));
    if !(session).is_null() {
        sDot11fIEhe_6ghz_band_cap::__bf_set_max_ampdu_len_exp(((he_6g_cap) as *mut sDot11fIEhe_6ghz_band_cap), ((wlan_vht_config::__bf_get_max_ampdu_lenexp((((&raw mut (*(session)).vht_config)) as *const wlan_vht_config))) as u16));
    } else {
        sDot11fIEhe_6ghz_band_cap::__bf_set_max_ampdu_len_exp(((he_6g_cap) as *mut sDot11fIEhe_6ghz_band_cap), (((((((*(vht_cap_info)).ampdu_len_exponent) as i32)) & ((7 as i32)))) as u16));
    }
    sDot11fIEhe_6ghz_band_cap::__bf_set_max_mpdu_len(((he_6g_cap) as *mut sDot11fIEhe_6ghz_band_cap), (((*(vht_cap_info)).ampdu_len) as u16));
    sDot11fIEhe_6ghz_band_cap::__bf_set_sm_pow_save(((he_6g_cap) as *mut sDot11fIEhe_6ghz_band_cap), mlme_ht_capabilities_info::__bf_get_mimo_power_save(((ht_cap_info) as *const mlme_ht_capabilities_info)));
    sDot11fIEhe_6ghz_band_cap::__bf_set_rd_responder(((he_6g_cap) as *mut sDot11fIEhe_6ghz_band_cap), (0 as u16));
    sDot11fIEhe_6ghz_band_cap::__bf_set_rx_ant_pattern_consistency(((he_6g_cap) as *mut sDot11fIEhe_6ghz_band_cap), (0 as u16));
    sDot11fIEhe_6ghz_band_cap::__bf_set_tx_ant_pattern_consistency(((he_6g_cap) as *mut sDot11fIEhe_6ghz_band_cap), (0 as u16));
    lim_log_he_6g_cap(mac_ctx, he_6g_cap);
    return (0 as u32);
}

// source line 8478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_he_bss_color_change(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut he_bss_color: *mut sDot11fIEbss_color_change) -> u32 {
    if (!(((*(session)).bss_color_changing) != 0)) {
        (*(he_bss_color)).present = (0 as u8);
        return (0 as u32);
    }
    (*(he_bss_color)).present = (((1 as i32)) as u8);
    (*(he_bss_color)).countdown = ((*(session)).he_bss_color_change).countdown;
    sDot11fIEbss_color_change::__bf_set_new_color(((he_bss_color) as *mut sDot11fIEbss_color_change), sDot11fIEbss_color_change::__bf_get_new_color((((&raw mut (*(session)).he_bss_color_change)) as *const sDot11fIEbss_color_change)));
    lim_log_he_bss_color(mac_ctx, he_bss_color);
    return (0 as u32);
}

// source line 8513
unsafe extern "C" fn lim_get_ext_ie_ptr_from_ext_id(mut ie: *const u8, mut ie_len: u16, mut oui: *const u8, mut oui_size: u8) -> *const u8 {
    return wlan_get_ext_ie_ptr_from_ext_id(oui, oui_size, ie, ie_len);
}

// source line 9251
unsafe extern "C" fn lim_ieee80211_unpack_ehtop(mut eht_op_ie: *const u8, mut dot11f_eht_op: *mut sDot11fIEeht_op, mut dot11f_vht_op: sDot11fIEVHTOperation, mut dot11f_he_op: sDot11fIEhe_op, mut dot11f_ht_info: sDot11fIEHTInfo) -> u32 {
    let mut ehtop: *mut wlan_ie_ehtops = ((eht_op_ie) as *mut wlan_ie_ehtops);
    let mut i: u8 = 0 as u8;
    if (!(!(eht_op_ie).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid EHT op IE\0".as_ptr()) as *const u8), ((b"lim_ieee80211_unpack_ehtop\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((!((core::ptr::read_unaligned(((&raw mut (*(ehtop)).elem_len)) as *const u8)) != 0))) || (((((core::ptr::read_unaligned(((&raw mut (*(ehtop)).elem_len)) as *const u8)) as i32)) < ((6 as i32))))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid EHT op IE len %d\0".as_ptr()) as *const u8), ((b"lim_ieee80211_unpack_ehtop\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ehtop)).elem_len)) as *const u8)) as i32));
        return (((4 as i32)) as u32);
    }
    if (!(((((((core::ptr::read_unaligned(((&raw mut (*(ehtop)).elem_id)) as *const u8)) as i32)) == ((255 as i32)))) && (((((core::ptr::read_unaligned(((&raw mut (*(ehtop)).elem_id_extn)) as *const u8)) as i32)) == ((106 as i32))))))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid EHT op IE\0".as_ptr()) as *const u8), ((b"lim_ieee80211_unpack_ehtop\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_zero(((dot11f_eht_op) as *mut core::ffi::c_void), (((12u64)) as u32));
    (*(dot11f_eht_op)).present = (((1 as i32)) as u8);
    sDot11fIEeht_op::__bf_set_eht_op_information_present(((dot11f_eht_op) as *mut sDot11fIEeht_op), ((((((((core::ptr::read_unaligned(((&raw mut (*(ehtop)).ehtop_param)) as *const u8)) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u8));
    sDot11fIEeht_op::__bf_set_disabled_sub_chan_bitmap_present(((dot11f_eht_op) as *mut sDot11fIEeht_op), ((((((((core::ptr::read_unaligned(((&raw mut (*(ehtop)).ehtop_param)) as *const u8)) as i32)) >> ((qdf_do_div_rem((((1 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u8));
    sDot11fIEeht_op::__bf_set_eht_default_pe_duration(((dot11f_eht_op) as *mut sDot11fIEeht_op), ((((((((core::ptr::read_unaligned(((&raw mut (*(ehtop)).ehtop_param)) as *const u8)) as i32)) >> ((qdf_do_div_rem((((2 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u8));
    sDot11fIEeht_op::__bf_set_group_addr_bu_indication_limit(((dot11f_eht_op) as *mut sDot11fIEeht_op), ((((((((core::ptr::read_unaligned(((&raw mut (*(ehtop)).ehtop_param)) as *const u8)) as i32)) >> ((qdf_do_div_rem((((3 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u8));
    sDot11fIEeht_op::__bf_set_group_addr_bu_indication_exponent(((dot11f_eht_op) as *mut sDot11fIEeht_op), ((((((((core::ptr::read_unaligned(((&raw mut (*(ehtop)).ehtop_param)) as *const u8)) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((3 as i32)))) as u8));
    sDot11fIEeht_op::__bf_set_basic_rx_max_nss_for_mcs_0_to_7(((dot11f_eht_op) as *mut sDot11fIEeht_op), ((((((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_0_7)) as *const u8)) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
    sDot11fIEeht_op::__bf_set_basic_tx_max_nss_for_mcs_0_to_7(((dot11f_eht_op) as *mut sDot11fIEeht_op), ((((((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_0_7)) as *const u8)) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
    sDot11fIEeht_op::__bf_set_basic_rx_max_nss_for_mcs_8_and_9(((dot11f_eht_op) as *mut sDot11fIEeht_op), ((((((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_8_9)) as *const u8)) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
    sDot11fIEeht_op::__bf_set_basic_tx_max_nss_for_mcs_8_and_9(((dot11f_eht_op) as *mut sDot11fIEeht_op), ((((((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_8_9)) as *const u8)) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
    sDot11fIEeht_op::__bf_set_basic_rx_max_nss_for_mcs_10_and_11(((dot11f_eht_op) as *mut sDot11fIEeht_op), ((((((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_10_11)) as *const u8)) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
    sDot11fIEeht_op::__bf_set_basic_tx_max_nss_for_mcs_10_and_11(((dot11f_eht_op) as *mut sDot11fIEeht_op), ((((((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_10_11)) as *const u8)) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
    sDot11fIEeht_op::__bf_set_basic_rx_max_nss_for_mcs_12_and_13(((dot11f_eht_op) as *mut sDot11fIEeht_op), ((((((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_12_13)) as *const u8)) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
    sDot11fIEeht_op::__bf_set_basic_tx_max_nss_for_mcs_12_and_13(((dot11f_eht_op) as *mut sDot11fIEeht_op), ((((((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_12_13)) as *const u8)) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
    if (sDot11fIEeht_op::__bf_get_eht_op_information_present(((dot11f_eht_op) as *const sDot11fIEeht_op))) != 0 {
        if ((((core::ptr::read_unaligned(((&raw mut (*(ehtop)).elem_len)) as *const u8)) as i32)) < ((9 as i32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid length for EHT_OP param len %d\0".as_ptr()) as *const u8), ((b"lim_ieee80211_unpack_ehtop\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ehtop)).elem_len)) as *const u8)) as i32));
            return (((4 as i32)) as u32);
        }
        sDot11fIEeht_op::__bf_set_channel_width(((dot11f_eht_op) as *mut sDot11fIEeht_op), ((((((((core::ptr::read_unaligned(((&raw mut (*(ehtop)).control)) as *const u8)) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((7 as i32)))) as u8));
        (*(dot11f_eht_op)).ccfs0 = core::ptr::read_unaligned(((&raw mut (*(ehtop)).ccfs0)) as *const u8);
        (*(dot11f_eht_op)).ccfs1 = core::ptr::read_unaligned(((&raw mut (*(ehtop)).ccfs1)) as *const u8);
        if (sDot11fIEeht_op::__bf_get_disabled_sub_chan_bitmap_present(((dot11f_eht_op) as *const sDot11fIEeht_op))) != 0 {
            if ((((core::ptr::read_unaligned(((&raw mut (*(ehtop)).elem_len)) as *const u8)) as i32)) != ((11 as i32))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid length for EHT_OP sub chan bitmap len %d\0".as_ptr()) as *const u8), ((b"lim_ieee80211_unpack_ehtop\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ehtop)).elem_len)) as *const u8)) as i32));
                return (((4 as i32)) as u32);
            }
            {
                i = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                    (*((((((((&raw mut (*(dot11f_eht_op)).disabled_sub_chan_bitmap)) as *mut [u8; 2])).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(ehtop)).disabled_sub_chan_bitmap)) as *mut u8)).wrapping_offset((i) as isize));
                }
            }
        }
    }
    return (0 as u32);
}

// source line 9364
unsafe extern "C" fn lim_ieee80211_unpack_ehtcap(mut eht_cap_ie: *const u8, mut dot11f_eht_cap: *mut sDot11fIEeht_cap, mut dot11f_he_cap: sDot11fIEhe_cap, mut is_band_2g: bool, mut is_eht_cap_from_sta: bool) -> u32 {
    let mut ehtcap: *mut wlan_ie_ehtcaps = ((eht_cap_ie) as *mut wlan_ie_ehtcaps);
    let mut idx: u32 = (0 as u32);
    let mut var_length: u32 = (0 as u32);
    let mut mcs_map_len: u32 = 0 as u32;
    if (!(!(eht_cap_ie).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid EHT cap IE\0".as_ptr()) as *const u8), ((b"lim_ieee80211_unpack_ehtcap\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((!((core::ptr::read_unaligned(((&raw mut (*(ehtcap)).elem_len)) as *const u8)) != 0))) || (((((core::ptr::read_unaligned(((&raw mut (*(ehtcap)).elem_len)) as *const u8)) as i32)) < ((12 as i32))))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid EHT cap IE len %d\0".as_ptr()) as *const u8), ((b"lim_ieee80211_unpack_ehtcap\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ehtcap)).elem_len)) as *const u8)) as i32));
        return (((4 as i32)) as u32);
    }
    if (!(((((((core::ptr::read_unaligned(((&raw mut (*(ehtcap)).elem_id)) as *const u8)) as i32)) == ((255 as i32)))) && (((((core::ptr::read_unaligned(((&raw mut (*(ehtcap)).elem_id_extn)) as *const u8)) as i32)) == ((108 as i32))))))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid EHT cap IE\0".as_ptr()) as *const u8), ((b"lim_ieee80211_unpack_ehtcap\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_zero(((dot11f_eht_cap) as *mut core::ffi::c_void), (((92u64)) as u32));
    (*(dot11f_eht_cap)).present = (((1 as i32)) as u8);
    sDot11fIEeht_cap::__bf_set_epcs_pri_access(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u16));
    sDot11fIEeht_cap::__bf_set_eht_om_ctl(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((1 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u16));
    sDot11fIEeht_cap::__bf_set_triggered_txop_sharing_mode1(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((2 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u16));
    sDot11fIEeht_cap::__bf_set_triggered_txop_sharing_mode2(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((3 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u16));
    sDot11fIEeht_cap::__bf_set_restricted_twt(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u16));
    sDot11fIEeht_cap::__bf_set_scs_traffic_desc(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((5 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u16));
    sDot11fIEeht_cap::__bf_set_max_mpdu_len(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((6 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((3 as i32)))) as u16));
    sDot11fIEeht_cap::__bf_set_max_a_mpdu_len_exponent_ext(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((8 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u16));
    sDot11fIEeht_cap::__bf_set_eht_trs_support(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((9 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u16));
    sDot11fIEeht_cap::__bf_set_txop_return_support_txop_share_m2(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((10 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u16));
    sDot11fIEeht_cap::__bf_set_two_bqrs_support(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((11 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u16));
    sDot11fIEeht_cap::__bf_set_eht_link_adaptation_support(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((12 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((3 as i32)))) as u16));
    sDot11fIEeht_cap::__bf_set_support_320mhz_6ghz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((1 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_ru_242tone_wt_20mhz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((2 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_ndp_4x_eht_ltf_3dot2_us_gi(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((3 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_partial_bw_mu_mimo(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_su_beamformer(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((5 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_su_beamformee(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((6 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_bfee_ss_le_80mhz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((7 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    { let __bp = ((dot11f_eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bfee_ss_le_80mhz(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((8 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((3 as i32)))) << (((1 as i32)) as u32))) as u32))); sDot11fIEeht_cap::__bf_set_bfee_ss_le_80mhz(__bp, __nv); __nv };
    sDot11fIEeht_cap::__bf_set_bfee_ss_160mhz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((10 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((7 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_bfee_ss_320mhz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((13 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((7 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_num_sounding_dim_le_80mhz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((16 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((7 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_num_sounding_dim_160mhz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((19 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((7 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_num_sounding_dim_320mhz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((22 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((7 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_ng_16_su_feedback(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((25 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_ng_16_mu_feedback(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((26 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_cb_sz_4_2_su_feedback(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((27 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_cb_sz_7_5_su_feedback(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((28 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_trig_su_bforming_feedback(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((29 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_trig_mu_bforming_partial_bw_feedback(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((30 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_triggered_cqi_feedback(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((31 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_partial_bw_dl_mu_mimo(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((32 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_psr_based_sr(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((33 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_power_boost_factor(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((34 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_eht_mu_ppdu_4x_ltf_0_8_us_gi(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((35 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_max_nc(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((36 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_non_trig_cqi_feedback(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((40 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_tx_1024_4096_qam_lt_242_tone_ru(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((41 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_rx_1024_4096_qam_lt_242_tone_ru(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((42 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_ppet_present(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((43 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_common_nominal_pkt_padding(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((44 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((3 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_max_num_eht_ltf(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((46 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((31 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_mcs_15(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((51 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_eht_dup_6ghz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((55 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_op_sta_rx_ndp_wider_bw_20mhz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((56 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_non_ofdma_ul_mu_mimo_le_80mhz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((57 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_non_ofdma_ul_mu_mimo_160mhz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((58 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_non_ofdma_ul_mu_mimo_320mhz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((59 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_mu_bformer_le_80mhz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((60 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_mu_bformer_160mhz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((61 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_mu_bformer_320mhz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((62 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_tb_sounding_feedback_rl(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((63 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u32));
    sDot11fIEeht_cap::__bf_set_rx_1k_qam_in_wider_bw_dl_ofdma(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((64 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u8));
    sDot11fIEeht_cap::__bf_set_rx_4k_qam_in_wider_bw_dl_ofdma(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((65 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u8));
    sDot11fIEeht_cap::__bf_set_limited_cap_support_20mhz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((66 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u8));
    sDot11fIEeht_cap::__bf_set_triggered_mu_bf_full_bw_fb_and_dl_mumimo(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((67 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u8));
    sDot11fIEeht_cap::__bf_set_mru_support_20mhz(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as i32)) >> ((qdf_do_div_rem((((68 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) as u8));
    var_length = ((((((core::ptr::read_unaligned(((&raw mut (*(ehtcap)).elem_len)) as *const u8)) as u64)).wrapping_sub((12 as u64)))) as u32);
    if (((((((is_band_2g) as i32)) != 0) && ((!((sDot11fIEhe_cap::__bf_get_chan_width_0((((&raw mut (dot11f_he_cap))) as *const sDot11fIEhe_cap))) != 0))))) || ((((((((!(is_band_2g))) && ((!((sDot11fIEhe_cap::__bf_get_chan_width_1((((&raw mut (dot11f_he_cap))) as *const sDot11fIEhe_cap))) != 0))))) && ((!((sDot11fIEhe_cap::__bf_get_chan_width_2((((&raw mut (dot11f_he_cap))) as *const sDot11fIEhe_cap))) != 0))))) && ((!((sDot11fIEhe_cap::__bf_get_chan_width_3((((&raw mut (dot11f_he_cap))) as *const sDot11fIEhe_cap))) != 0)))))) {
        if ((((core::ptr::read_unaligned(((&raw mut (*(ehtcap)).elem_len)) as *const u8)) as i32)) < ((15 as i32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid EHT cap IE len %d for MCS NSS 20 MHz BW\0".as_ptr()) as *const u8), ((b"lim_ieee80211_unpack_ehtcap\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ehtcap)).elem_len)) as *const u8)) as i32));
            return (((4 as i32)) as u32);
        }
        sDot11fIEeht_cap::__bf_set_bw_20_rx_max_nss_for_mcs_0_to_7(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
        sDot11fIEeht_cap::__bf_set_bw_20_tx_max_nss_for_mcs_0_to_7(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
        if is_eht_cap_from_sta {
            if ((((core::ptr::read_unaligned(((&raw mut (*(ehtcap)).elem_len)) as *const u8)) as i32)) != ((16 as i32))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid EHT cap IE len %d for MCS NSS STA\0".as_ptr()) as *const u8), ((b"lim_ieee80211_unpack_ehtcap\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ehtcap)).elem_len)) as *const u8)) as i32));
                return (((4 as i32)) as u32);
            }
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        }
        sDot11fIEeht_cap::__bf_set_bw_20_rx_max_nss_for_mcs_8_and_9(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
        sDot11fIEeht_cap::__bf_set_bw_20_tx_max_nss_for_mcs_8_and_9(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        sDot11fIEeht_cap::__bf_set_bw_20_rx_max_nss_for_mcs_10_and_11(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
        sDot11fIEeht_cap::__bf_set_bw_20_tx_max_nss_for_mcs_10_and_11(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        sDot11fIEeht_cap::__bf_set_bw_20_rx_max_nss_for_mcs_12_and_13(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
        sDot11fIEeht_cap::__bf_set_bw_20_tx_max_nss_for_mcs_12_and_13(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
    } else {
        if ((((core::ptr::read_unaligned(((&raw mut (*(ehtcap)).elem_len)) as *const u8)) as i32)) < ((15 as i32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid EHT cap IE len %d for MCS NSS\0".as_ptr()) as *const u8), ((b"lim_ieee80211_unpack_ehtcap\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ehtcap)).elem_len)) as *const u8)) as i32));
            return (((4 as i32)) as u32);
        }
        if (((((((is_band_2g) as i32)) != 0) && ((((sDot11fIEhe_cap::__bf_get_chan_width_0((((&raw mut (dot11f_he_cap))) as *const sDot11fIEhe_cap))) as i32)) != 0))) || ((((!(is_band_2g))) && ((((sDot11fIEhe_cap::__bf_get_chan_width_1((((&raw mut (dot11f_he_cap))) as *const sDot11fIEhe_cap))) as i32)) != 0)))) {
            sDot11fIEeht_cap::__bf_set_bw_le_80_rx_max_nss_for_mcs_0_to_9(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
            sDot11fIEeht_cap::__bf_set_bw_20_rx_max_nss_for_mcs_0_to_7(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_bw_le_80_rx_max_nss_for_mcs_0_to_9(((dot11f_eht_cap) as *const sDot11fIEeht_cap)));
            sDot11fIEeht_cap::__bf_set_bw_20_rx_max_nss_for_mcs_8_and_9(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_bw_le_80_rx_max_nss_for_mcs_0_to_9(((dot11f_eht_cap) as *const sDot11fIEeht_cap)));
            sDot11fIEeht_cap::__bf_set_bw_le_80_tx_max_nss_for_mcs_0_to_9(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
            sDot11fIEeht_cap::__bf_set_bw_20_tx_max_nss_for_mcs_0_to_7(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_bw_le_80_tx_max_nss_for_mcs_0_to_9(((dot11f_eht_cap) as *const sDot11fIEeht_cap)));
            sDot11fIEeht_cap::__bf_set_bw_20_tx_max_nss_for_mcs_8_and_9(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_bw_le_80_tx_max_nss_for_mcs_0_to_9(((dot11f_eht_cap) as *const sDot11fIEeht_cap)));
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            sDot11fIEeht_cap::__bf_set_bw_le_80_rx_max_nss_for_mcs_10_and_11(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
            sDot11fIEeht_cap::__bf_set_bw_20_rx_max_nss_for_mcs_10_and_11(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_bw_le_80_rx_max_nss_for_mcs_10_and_11(((dot11f_eht_cap) as *const sDot11fIEeht_cap)));
            sDot11fIEeht_cap::__bf_set_bw_le_80_tx_max_nss_for_mcs_10_and_11(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
            sDot11fIEeht_cap::__bf_set_bw_20_tx_max_nss_for_mcs_10_and_11(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_bw_le_80_tx_max_nss_for_mcs_10_and_11(((dot11f_eht_cap) as *const sDot11fIEeht_cap)));
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            sDot11fIEeht_cap::__bf_set_bw_le_80_rx_max_nss_for_mcs_12_and_13(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
            sDot11fIEeht_cap::__bf_set_bw_20_rx_max_nss_for_mcs_12_and_13(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_bw_le_80_rx_max_nss_for_mcs_12_and_13(((dot11f_eht_cap) as *const sDot11fIEeht_cap)));
            sDot11fIEeht_cap::__bf_set_bw_le_80_tx_max_nss_for_mcs_12_and_13(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
            sDot11fIEeht_cap::__bf_set_bw_20_tx_max_nss_for_mcs_12_and_13(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), sDot11fIEeht_cap::__bf_get_bw_le_80_tx_max_nss_for_mcs_12_and_13(((dot11f_eht_cap) as *const sDot11fIEeht_cap)));
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        }
        if ((((((sDot11fIEhe_cap::__bf_get_chan_width_2((((&raw mut (dot11f_he_cap))) as *const sDot11fIEhe_cap))) as i32)) == ((1 as i32)))) && (((((idx).wrapping_add((((3 as i32)) as u32)))) > (var_length)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid EHT cap IE len %d for ch_width2\0".as_ptr()) as *const u8), ((b"lim_ieee80211_unpack_ehtcap\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ehtcap)).elem_len)) as *const u8)) as i32));
            return (((4 as i32)) as u32);
        }
        if ((((sDot11fIEhe_cap::__bf_get_chan_width_2((((&raw mut (dot11f_he_cap))) as *const sDot11fIEhe_cap))) as i32)) == ((1 as i32))) {
            sDot11fIEeht_cap::__bf_set_bw_160_rx_max_nss_for_mcs_0_to_9(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
            sDot11fIEeht_cap::__bf_set_bw_160_tx_max_nss_for_mcs_0_to_9(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            sDot11fIEeht_cap::__bf_set_bw_160_rx_max_nss_for_mcs_10_and_11(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
            sDot11fIEeht_cap::__bf_set_bw_160_tx_max_nss_for_mcs_10_and_11(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            sDot11fIEeht_cap::__bf_set_bw_160_rx_max_nss_for_mcs_12_and_13(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
            sDot11fIEeht_cap::__bf_set_bw_160_tx_max_nss_for_mcs_12_and_13(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        }
        if (((((sDot11fIEeht_cap::__bf_get_support_320mhz_6ghz(((dot11f_eht_cap) as *const sDot11fIEeht_cap))) as i32)) != 0) && (((((idx).wrapping_add((((3 as i32)) as u32)))) > (var_length)))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid EHT cap IE len %d for 320 MHz BW\0".as_ptr()) as *const u8), ((b"lim_ieee80211_unpack_ehtcap\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ehtcap)).elem_len)) as *const u8)) as i32));
            return (((4 as i32)) as u32);
        }
        if (sDot11fIEeht_cap::__bf_get_support_320mhz_6ghz(((dot11f_eht_cap) as *const sDot11fIEeht_cap))) != 0 {
            sDot11fIEeht_cap::__bf_set_bw_320_rx_max_nss_for_mcs_0_to_9(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
            sDot11fIEeht_cap::__bf_set_bw_320_tx_max_nss_for_mcs_0_to_9(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            sDot11fIEeht_cap::__bf_set_bw_320_rx_max_nss_for_mcs_10_and_11(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
            sDot11fIEeht_cap::__bf_set_bw_320_tx_max_nss_for_mcs_10_and_11(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u32));
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            sDot11fIEeht_cap::__bf_set_bw_320_rx_max_nss_for_mcs_12_and_13(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u8));
            sDot11fIEeht_cap::__bf_set_bw_320_tx_max_nss_for_mcs_12_and_13(((dot11f_eht_cap) as *mut sDot11fIEeht_cap), (((((((((*((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) >> ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) & ((15 as i32)))) as u8));
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        }
    }
    mcs_map_len = idx;
    return (0 as u32);
}

// source line 9841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_strip_and_decode_eht_cap(mut ie: *mut u8, mut ie_len: u16, mut dot11f_eht_cap: *mut sDot11fIEeht_cap, mut dot11f_he_cap: sDot11fIEhe_cap, mut freq: u16, mut is_eht_cap_from_sta: bool) -> u32 {
    let mut eht_cap_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut is_band_2g: bool = false;
    let mut status: u32 = 0 as u32;
    eht_cap_ie = lim_get_ext_ie_ptr_from_ext_id(((ie) as *const u8), ie_len, ((b"l\0".as_ptr()) as *const u8), (((1 as i32)) as u8));
    if (!(!(eht_cap_ie).is_null())) {
        return (0 as u32);
    }
    is_band_2g = wlan_reg_is_24ghz_ch_freq(((freq) as u32));
    status = lim_ieee80211_unpack_ehtcap(eht_cap_ie, dot11f_eht_cap, dot11f_he_cap, is_band_2g, is_eht_cap_from_sta);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract eht cap\0".as_ptr()) as *const u8), ((b"lim_strip_and_decode_eht_cap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 9871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_ieee80211_pack_ehtcap(mut ie: *mut u8, mut dot11f_eht_cap: sDot11fIEeht_cap, mut dot11f_he_cap: sDot11fIEhe_cap, mut is_band_2g: bool) {
    let mut ehtcap: *mut wlan_ie_ehtcaps = ((ie) as *mut wlan_ie_ehtcaps);
    let mut ehtcaplen: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut idx: u32 = (0 as u32);
    let mut chwidth_320: bool = false;
    let mut mcs_map_len: u32 = 0 as u32;
    if (!(!(ie).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ie is null\0".as_ptr()) as *const u8), ((b"lim_ieee80211_pack_ehtcap\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_zero(((ehtcap) as *mut core::ffi::c_void), (((23u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(ehtcap)).elem_id)) as *mut u8, (((255 as i32)) as u8));
    qdf_mem_copy((((((&raw mut (*(ehtcap)).elem_id_extn)) as *mut u8)) as *mut core::ffi::c_void), ((b"l\0".as_ptr()) as *const core::ffi::c_void), (((1 as i32)) as u32));
    val = ((sDot11fIEeht_cap::__bf_get_epcs_pri_access((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
    {
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_cap::__bf_get_eht_om_ctl((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
    {
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((1 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((1 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_cap::__bf_get_triggered_txop_sharing_mode1((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
    {
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((2 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((2 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_cap::__bf_get_triggered_txop_sharing_mode2((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
    {
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((3 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((3 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_cap::__bf_get_restricted_twt((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
    {
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_cap::__bf_get_scs_traffic_desc((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
    {
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((5 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((5 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_cap::__bf_get_max_mpdu_len((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
    {
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((3 as i32)) << ((qdf_do_div_rem((((6 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((3 as i32)) as u32)))) << ((qdf_do_div_rem((((6 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_cap::__bf_get_max_a_mpdu_len_exponent_ext((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
    {
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((8 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((8 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_cap::__bf_get_eht_trs_support((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
    {
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((9 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((9 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_cap::__bf_get_txop_return_support_txop_share_m2((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
    {
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((10 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((10 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_cap::__bf_get_two_bqrs_support((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
    {
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((11 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((11 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_cap::__bf_get_eht_link_adaptation_support((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
    {
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((3 as i32)) << ((qdf_do_div_rem((((12 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(ehtcap)).eht_mac_cap)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((3 as i32)) as u32)))) << ((qdf_do_div_rem((((12 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    chwidth_320 = (sDot11fIEeht_cap::__bf_get_support_320mhz_6ghz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) != 0;
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((1 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((((chwidth_320) as i32)) & ((1 as i32)))) << ((qdf_do_div_rem((((1 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_ru_242tone_wt_20mhz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((2 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((2 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_ndp_4x_eht_ltf_3dot2_us_gi((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((3 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((3 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_partial_bw_mu_mimo((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_su_beamformer((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((5 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((5 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_su_beamformee((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((6 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((6 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_bfee_ss_le_80mhz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((7 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((((val) & ((((1 as i32)) as u32)))) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((7 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((3 as i32)) << ((qdf_do_div_rem((((8 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((((val) >> (((1 as i32)) as u32))) & ((((3 as i32)) as u32)))) << ((qdf_do_div_rem((((8 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_bfee_ss_160mhz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((7 as i32)) << ((qdf_do_div_rem((((10 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((7 as i32)) as u32)))) << ((qdf_do_div_rem((((10 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_bfee_ss_320mhz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((7 as i32)) << ((qdf_do_div_rem((((13 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((7 as i32)) as u32)))) << ((qdf_do_div_rem((((13 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_num_sounding_dim_le_80mhz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((7 as i32)) << ((qdf_do_div_rem((((16 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((7 as i32)) as u32)))) << ((qdf_do_div_rem((((16 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_num_sounding_dim_160mhz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((7 as i32)) << ((qdf_do_div_rem((((19 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((7 as i32)) as u32)))) << ((qdf_do_div_rem((((19 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_num_sounding_dim_320mhz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((7 as i32)) << ((qdf_do_div_rem((((22 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((7 as i32)) as u32)))) << ((qdf_do_div_rem((((22 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_ng_16_su_feedback((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((25 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((25 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_ng_16_mu_feedback((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((26 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((26 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_cb_sz_4_2_su_feedback((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((27 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((27 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_cb_sz_7_5_su_feedback((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((28 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((28 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_trig_su_bforming_feedback((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((29 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((29 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_trig_mu_bforming_partial_bw_feedback((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((30 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((30 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_triggered_cqi_feedback((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((31 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((31 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_partial_bw_dl_mu_mimo((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((32 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((32 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_psr_based_sr((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((33 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((33 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_power_boost_factor((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((34 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((34 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_eht_mu_ppdu_4x_ltf_0_8_us_gi((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((35 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((35 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_max_nc((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((36 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((36 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_non_trig_cqi_feedback((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((40 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((40 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_tx_1024_4096_qam_lt_242_tone_ru((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((41 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((41 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_rx_1024_4096_qam_lt_242_tone_ru((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((42 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((42 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_ppet_present((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((43 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((43 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_common_nominal_pkt_padding((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((3 as i32)) << ((qdf_do_div_rem((((44 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((3 as i32)) as u32)))) << ((qdf_do_div_rem((((44 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_max_num_eht_ltf((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((31 as i32)) << ((qdf_do_div_rem((((46 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((31 as i32)) as u32)))) << ((qdf_do_div_rem((((46 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_mcs_15((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((51 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((51 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_eht_dup_6ghz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((55 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((55 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_op_sta_rx_ndp_wider_bw_20mhz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((56 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((56 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_non_ofdma_ul_mu_mimo_le_80mhz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((57 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((57 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_non_ofdma_ul_mu_mimo_160mhz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((58 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((58 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_non_ofdma_ul_mu_mimo_320mhz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((59 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((59 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_mu_bformer_le_80mhz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((60 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((60 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_mu_bformer_160mhz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((61 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((61 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_mu_bformer_320mhz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((62 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((62 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_cap::__bf_get_tb_sounding_feedback_rl((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((63 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((63 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_cap::__bf_get_rx_1k_qam_in_wider_bw_dl_ofdma((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((64 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((64 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_cap::__bf_get_rx_4k_qam_in_wider_bw_dl_ofdma((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((65 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((65 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_cap::__bf_get_limited_cap_support_20mhz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((66 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((66 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_cap::__bf_get_triggered_mu_bf_full_bw_fb_and_dl_mumimo((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((67 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((67 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_cap::__bf_get_mru_support_20mhz((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
    {
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((68 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((((&raw mut (*(((&raw mut (*(ehtcap)).eht_phy_cap)) as *mut __anon_rec_5abd480a0c7a)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((68 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    if (((((((is_band_2g) as i32)) != 0) && ((!((sDot11fIEhe_cap::__bf_get_chan_width_0((((&raw mut (dot11f_he_cap))) as *const sDot11fIEhe_cap))) != 0))))) || ((((((((!(is_band_2g))) && ((!((sDot11fIEhe_cap::__bf_get_chan_width_1((((&raw mut (dot11f_he_cap))) as *const sDot11fIEhe_cap))) != 0))))) && ((!((sDot11fIEhe_cap::__bf_get_chan_width_2((((&raw mut (dot11f_he_cap))) as *const sDot11fIEhe_cap))) != 0))))) && ((!((sDot11fIEhe_cap::__bf_get_chan_width_3((((&raw mut (dot11f_he_cap))) as *const sDot11fIEhe_cap))) != 0)))))) {
        val = sDot11fIEeht_cap::__bf_get_bw_20_rx_max_nss_for_mcs_0_to_7((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
        {
            { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
            { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
        }
        val = sDot11fIEeht_cap::__bf_get_bw_20_tx_max_nss_for_mcs_0_to_7((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
        {
            { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
            { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
        }
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        val = sDot11fIEeht_cap::__bf_get_bw_20_rx_max_nss_for_mcs_8_and_9((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
        {
            { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
            { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
        }
        val = sDot11fIEeht_cap::__bf_get_bw_20_tx_max_nss_for_mcs_8_and_9((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
        {
            { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
            { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
        }
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        val = sDot11fIEeht_cap::__bf_get_bw_20_rx_max_nss_for_mcs_10_and_11((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
        {
            { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
            { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
        }
        val = sDot11fIEeht_cap::__bf_get_bw_20_tx_max_nss_for_mcs_10_and_11((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
        {
            { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
            { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
        }
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        val = sDot11fIEeht_cap::__bf_get_bw_20_rx_max_nss_for_mcs_12_and_13((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
        {
            { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
            { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
        }
        val = sDot11fIEeht_cap::__bf_get_bw_20_tx_max_nss_for_mcs_12_and_13((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
        {
            { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
            { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
        }
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
    } else {
        if (((((((is_band_2g) as i32)) != 0) && ((((sDot11fIEhe_cap::__bf_get_chan_width_0((((&raw mut (dot11f_he_cap))) as *const sDot11fIEhe_cap))) as i32)) != 0))) || ((((!(is_band_2g))) && ((((sDot11fIEhe_cap::__bf_get_chan_width_1((((&raw mut (dot11f_he_cap))) as *const sDot11fIEhe_cap))) as i32)) != 0)))) {
            val = sDot11fIEeht_cap::__bf_get_bw_le_80_rx_max_nss_for_mcs_0_to_9((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            val = sDot11fIEeht_cap::__bf_get_bw_le_80_tx_max_nss_for_mcs_0_to_9((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            val = sDot11fIEeht_cap::__bf_get_bw_le_80_rx_max_nss_for_mcs_10_and_11((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            val = sDot11fIEeht_cap::__bf_get_bw_le_80_tx_max_nss_for_mcs_10_and_11((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            val = sDot11fIEeht_cap::__bf_get_bw_le_80_rx_max_nss_for_mcs_12_and_13((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            val = sDot11fIEeht_cap::__bf_get_bw_le_80_tx_max_nss_for_mcs_12_and_13((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        }
        if ((((sDot11fIEhe_cap::__bf_get_chan_width_2((((&raw mut (dot11f_he_cap))) as *const sDot11fIEhe_cap))) as i32)) == ((1 as i32))) {
            val = sDot11fIEeht_cap::__bf_get_bw_160_rx_max_nss_for_mcs_0_to_9((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            val = sDot11fIEeht_cap::__bf_get_bw_160_tx_max_nss_for_mcs_0_to_9((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            val = sDot11fIEeht_cap::__bf_get_bw_160_rx_max_nss_for_mcs_10_and_11((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            val = sDot11fIEeht_cap::__bf_get_bw_160_tx_max_nss_for_mcs_10_and_11((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            val = sDot11fIEeht_cap::__bf_get_bw_160_rx_max_nss_for_mcs_12_and_13((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            val = sDot11fIEeht_cap::__bf_get_bw_160_tx_max_nss_for_mcs_12_and_13((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        }
        if chwidth_320 {
            val = sDot11fIEeht_cap::__bf_get_bw_320_rx_max_nss_for_mcs_0_to_9((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            val = sDot11fIEeht_cap::__bf_get_bw_320_tx_max_nss_for_mcs_0_to_9((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            val = sDot11fIEeht_cap::__bf_get_bw_320_rx_max_nss_for_mcs_10_and_11((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            val = sDot11fIEeht_cap::__bf_get_bw_320_tx_max_nss_for_mcs_10_and_11((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap));
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
            val = ((sDot11fIEeht_cap::__bf_get_bw_320_rx_max_nss_for_mcs_12_and_13((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            val = ((sDot11fIEeht_cap::__bf_get_bw_320_tx_max_nss_for_mcs_12_and_13((((&raw mut (dot11f_eht_cap))) as *const sDot11fIEeht_cap))) as u32);
            {
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((((&raw mut (*(ehtcap)).mcs_nss_map_bytes)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
        }
    }
    mcs_map_len = idx;
    core::ptr::write_unaligned(((&raw mut (*(ehtcap)).elem_len)) as *mut u8, (((((((12 as i32)) as u32)).wrapping_add(mcs_map_len))) as u8));
    ehtcaplen = ((((((core::ptr::read_unaligned(((&raw mut (*(ehtcap)).elem_len)) as *const u8)) as i32)).wrapping_add((2 as i32)))) as u32);
}

// source line 10275
unsafe extern "C" fn populate_dot11f_rtwt_eht_cap(mut mac: *mut mac_context, mut eht_cap: *mut sDot11fIEeht_cap) {
    let mut restricted_support: bool = ((0 as i32)) != 0;
    wlan_twt_get_rtwt_support((*(mac)).psoc, (((&raw mut (restricted_support))) as *mut bool));
    __qdf_trace_noop((((53 as i32)) as u32), ((b"rTWT support: %d\0".as_ptr()) as *const u8), ((restricted_support) as i32));
    sDot11fIEeht_cap::__bf_set_restricted_twt(((eht_cap) as *mut sDot11fIEeht_cap), ((restricted_support) as u16));
}

// source line 10295
unsafe extern "C" fn populate_dot11f_revise_eht_caps(mut session: *mut pe_session, mut eht_cap: *mut sDot11fIEeht_cap) {
    if (((*(session)).ch_width) != ((((7 as i32)) as u32))) {
        sDot11fIEeht_cap::__bf_set_support_320mhz_6ghz(((eht_cap) as *mut sDot11fIEeht_cap), (0 as u32));
        sDot11fIEeht_cap::__bf_set_bfee_ss_320mhz(((eht_cap) as *mut sDot11fIEeht_cap), (0 as u32));
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"320 MHz support %d\0".as_ptr()) as *const u8), ((sDot11fIEeht_cap::__bf_get_support_320mhz_6ghz(((eht_cap) as *const sDot11fIEeht_cap))) as i32));
    if wlan_epcs_get_config((*(session)).vdev) {
        sDot11fIEeht_cap::__bf_set_epcs_pri_access(((eht_cap) as *mut sDot11fIEeht_cap), (((1 as i32)) as u16));
    } else {
        sDot11fIEeht_cap::__bf_set_epcs_pri_access(((eht_cap) as *mut sDot11fIEeht_cap), (0 as u16));
    }
}

// source line 10311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_eht_caps(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut eht_cap: *mut sDot11fIEeht_cap) -> u32 {
    (*(eht_cap)).present = (((1 as i32)) as u8);
    if (!(!(session).is_null())) {
        qdf_mem_copy(((eht_cap) as *mut core::ffi::c_void), (((((&raw mut ((*((*(mac_ctx)).mlme_cfg)).eht_caps).dot11_eht_cap)) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (((92u64)) as u32));
        return (0 as u32);
    }
    qdf_mem_copy(((eht_cap) as *mut core::ffi::c_void), (((((&raw mut (*(session)).eht_config)) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (((92u64)) as u32));
    populate_dot11f_revise_eht_caps(session, eht_cap);
    populate_dot11f_rtwt_eht_cap(mac_ctx, eht_cap);
    return (0 as u32);
}

// source line 10334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_eht_caps_by_band(mut mac_ctx: *mut mac_context, mut is_2g: bool, mut eht_cap: *mut sDot11fIEeht_cap, mut session: *mut pe_session) -> u32 {
    __qdf_trace_noop((((53 as i32)) as u32), ((b"is_2g %d\0".as_ptr()) as *const u8), ((is_2g) as i32));
    if is_2g {
        qdf_mem_copy(((eht_cap) as *mut core::ffi::c_void), (((((&raw mut (*(mac_ctx)).eht_cap_2g)) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (((92u64)) as u32));
    } else {
        qdf_mem_copy(((eht_cap) as *mut core::ffi::c_void), (((((&raw mut (*(mac_ctx)).eht_cap_5g)) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (((92u64)) as u32));
    }
    if !(session).is_null() {
        populate_dot11f_revise_eht_caps(session, eht_cap);
    }
    populate_dot11f_rtwt_eht_cap(mac_ctx, eht_cap);
    return (0 as u32);
}

// source line 10354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_strip_and_decode_eht_op(mut ie: *mut u8, mut ie_len: u16, mut dot11f_eht_op: *mut sDot11fIEeht_op, mut dot11f_vht_op: sDot11fIEVHTOperation, mut dot11f_he_op: sDot11fIEhe_op, mut dot11f_ht_info: sDot11fIEHTInfo) -> u32 {
    let mut eht_op_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut status: u32 = 0 as u32;
    eht_op_ie = lim_get_ext_ie_ptr_from_ext_id(((ie) as *const u8), ie_len, ((b"j\0".as_ptr()) as *const u8), (((1 as i32)) as u8));
    if (!(!(eht_op_ie).is_null())) {
        return (0 as u32);
    }
    status = lim_ieee80211_unpack_ehtop(eht_op_ie, dot11f_eht_op, dot11f_vht_op, dot11f_he_op, dot11f_ht_info);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract eht op\0".as_ptr()) as *const u8), ((b"lim_strip_and_decode_eht_op\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 10382
unsafe extern "C" fn lim_get_ht_chan_width(mut dot11f_ht_info: *mut sDot11fIEHTInfo) -> u32 {
    if (!(((*(dot11f_ht_info)).present) != 0)) {
        return (((8 as i32)) as u32);
    }
    if (sDot11fIEHTInfo::__bf_get_recommendedTxWidthSet(((dot11f_ht_info) as *const sDot11fIEHTInfo))) != 0 {
        return (((1 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 10394
unsafe extern "C" fn lim_get_vht_chan_width(mut dot11f_vht_op: *mut sDot11fIEVHTOperation, mut dot11f_ht_info: *mut sDot11fIEHTInfo) -> u32 {
    if (!(((*(dot11f_vht_op)).present) != 0)) {
        return lim_get_ht_chan_width(dot11f_ht_info);
    }
    if ((lim_get_ht_chan_width(dot11f_ht_info)) == ((0 as u32))) {
        return (0 as u32);
    }
    match (((((*(dot11f_vht_op)).chanWidth) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            if (!(((*(dot11f_vht_op)).chan_center_freq_seg1) != 0)) {
                return (((2 as i32)) as u32);
            } else {
                if (((((((*(dot11f_vht_op)).chan_center_freq_seg1) as i32)).wrapping_sub((((*(dot11f_vht_op)).chan_center_freq_seg0) as i32)))) == ((8 as i32))) {
                    return (((3 as i32)) as u32);
                } else {
                    if (((((((*(dot11f_vht_op)).chan_center_freq_seg1) as i32)).wrapping_sub((((*(dot11f_vht_op)).chan_center_freq_seg0) as i32)))) > ((16 as i32))) {
                        return (((4 as i32)) as u32);
                    } else {
                        return (((8 as i32)) as u32);
                    }
                }
            }
        },
        2 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            if ((((((*(dot11f_vht_op)).chan_center_freq_seg1) as i32)) != 0) && ((((((((*(dot11f_vht_op)).chan_center_freq_seg1) as i32)).wrapping_sub((((*(dot11f_vht_op)).chan_center_freq_seg0) as i32)))) > ((16 as i32))))) {
                return (((4 as i32)) as u32);
            } else {
                return (((8 as i32)) as u32);
            }
        },
        _ => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 10434
unsafe extern "C" fn lim_get_he_chan_width(mut dot11f_he_op: *mut sDot11fIEhe_op, mut dot11f_vht_op: *mut sDot11fIEVHTOperation, mut dot11f_ht_info: *mut sDot11fIEHTInfo) -> u32 {
    if (!(((*(dot11f_he_op)).present) != 0)) {
        return (((8 as i32)) as u32);
    }
    if (!((sDot11fIEhe_op::__bf_get_oper_info_6g_present(((dot11f_he_op) as *const sDot11fIEhe_op))) != 0)) {
        return lim_get_vht_chan_width(dot11f_vht_op, dot11f_ht_info);
    }
    match ((((__anon_rec_18587cfda5e3::__bf_get_ch_width((((&raw mut ((*(dot11f_he_op)).oper_info_6g).info)) as *const __anon_rec_18587cfda5e3))) as i32)) as i128) {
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
            if ((((((((*(dot11f_he_op)).oper_info_6g).info).center_freq_seg1) as i32)) != 0) && ((((((((((*(dot11f_he_op)).oper_info_6g).info).center_freq_seg1) as i32)).wrapping_sub((((((*(dot11f_he_op)).oper_info_6g).info).center_freq_seg0) as i32)))) == ((8 as i32))))) {
                return (((3 as i32)) as u32);
            } else {
                if ((((((((*(dot11f_he_op)).oper_info_6g).info).center_freq_seg1) as i32)) != 0) && ((((((((((*(dot11f_he_op)).oper_info_6g).info).center_freq_seg1) as i32)).wrapping_sub((((((*(dot11f_he_op)).oper_info_6g).info).center_freq_seg0) as i32)))) > ((16 as i32))))) {
                    return (((4 as i32)) as u32);
                } else {
                    return (((8 as i32)) as u32);
                }
            }
        },
        _ => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 10468
unsafe extern "C" fn lim_get_eht_chan_width(mut dot11f_eht_op: *mut sDot11fIEeht_op) -> u32 {
    match ((((sDot11fIEeht_op::__bf_get_channel_width(((dot11f_eht_op) as *const sDot11fIEeht_op))) as i32)) as i128) {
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
        4 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 10486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_ieee80211_pack_ehtop(mut ie: *mut u8, mut dot11f_eht_op: sDot11fIEeht_op, mut dot11f_vht_op: sDot11fIEVHTOperation, mut dot11f_he_op: sDot11fIEhe_op, mut dot11f_ht_info: sDot11fIEHTInfo) {
    let mut ehtop: *mut wlan_ie_ehtops = ((ie) as *mut wlan_ie_ehtops);
    let mut val: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut eht_op_info_len: u32 = (0 as u32);
    let mut ehtoplen: u32 = 0 as u32;
    if (!(!(ie).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ie is null\0".as_ptr()) as *const u8), ((b"lim_ieee80211_pack_ehtop\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_zero(((ehtop) as *mut core::ffi::c_void), (((13u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(ehtop)).elem_id)) as *mut u8, (((255 as i32)) as u8));
    qdf_mem_copy((((((&raw mut (*(ehtop)).elem_id_extn)) as *mut u8)) as *mut core::ffi::c_void), ((b"j\0".as_ptr()) as *const core::ffi::c_void), (((1 as i32)) as u32));
    if ((lim_get_eht_chan_width((((&raw mut (dot11f_eht_op))) as *mut sDot11fIEeht_op))) != (lim_get_he_chan_width((((&raw mut (dot11f_he_op))) as *mut sDot11fIEhe_op), (((&raw mut (dot11f_vht_op))) as *mut sDot11fIEVHTOperation), (((&raw mut (dot11f_ht_info))) as *mut sDot11fIEHTInfo)))) {
        val = ((sDot11fIEeht_op::__bf_get_eht_op_information_present((((&raw mut (dot11f_eht_op))) as *const sDot11fIEeht_op))) as u32);
        {
            { let __lp = ((((&raw mut (*(ehtop)).ehtop_param)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
            { let __lp = ((((&raw mut (*(ehtop)).ehtop_param)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
        }
    }
    val = ((sDot11fIEeht_op::__bf_get_eht_default_pe_duration((((&raw mut (dot11f_eht_op))) as *const sDot11fIEeht_op))) as u32);
    {
        { let __lp = ((((&raw mut (*(ehtop)).ehtop_param)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((2 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((&raw mut (*(ehtop)).ehtop_param)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((2 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_op::__bf_get_group_addr_bu_indication_limit((((&raw mut (dot11f_eht_op))) as *const sDot11fIEeht_op))) as u32);
    {
        { let __lp = ((((&raw mut (*(ehtop)).ehtop_param)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((3 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((&raw mut (*(ehtop)).ehtop_param)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((3 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = ((sDot11fIEeht_op::__bf_get_group_addr_bu_indication_exponent((((&raw mut (dot11f_eht_op))) as *const sDot11fIEeht_op))) as u32);
    {
        { let __lp = ((((&raw mut (*(ehtop)).ehtop_param)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((3 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((&raw mut (*(ehtop)).ehtop_param)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((3 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_op::__bf_get_basic_rx_max_nss_for_mcs_0_to_7((((&raw mut (dot11f_eht_op))) as *const sDot11fIEeht_op));
    {
        { let __lp = ((((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_0_7)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_0_7)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_op::__bf_get_basic_tx_max_nss_for_mcs_0_to_7((((&raw mut (dot11f_eht_op))) as *const sDot11fIEeht_op));
    {
        { let __lp = ((((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_0_7)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_0_7)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_op::__bf_get_basic_rx_max_nss_for_mcs_8_and_9((((&raw mut (dot11f_eht_op))) as *const sDot11fIEeht_op));
    {
        { let __lp = ((((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_8_9)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_8_9)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_op::__bf_get_basic_tx_max_nss_for_mcs_8_and_9((((&raw mut (dot11f_eht_op))) as *const sDot11fIEeht_op));
    {
        { let __lp = ((((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_8_9)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_8_9)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_op::__bf_get_basic_rx_max_nss_for_mcs_10_and_11((((&raw mut (dot11f_eht_op))) as *const sDot11fIEeht_op));
    {
        { let __lp = ((((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_10_11)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_10_11)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_op::__bf_get_basic_tx_max_nss_for_mcs_10_and_11((((&raw mut (dot11f_eht_op))) as *const sDot11fIEeht_op));
    {
        { let __lp = ((((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_10_11)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_10_11)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_op::__bf_get_basic_rx_max_nss_for_mcs_12_and_13((((&raw mut (dot11f_eht_op))) as *const sDot11fIEeht_op));
    {
        { let __lp = ((((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_12_13)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_12_13)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    val = sDot11fIEeht_op::__bf_get_basic_tx_max_nss_for_mcs_12_and_13((((&raw mut (dot11f_eht_op))) as *const sDot11fIEeht_op));
    {
        { let __lp = ((((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_12_13)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((15 as i32)) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((&raw mut (*(((&raw mut (*(ehtop)).basic_mcs_nss_set)) as *mut eht_basic_mcs_nss_set)).max_nss_mcs_12_13)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((15 as i32)) as u32)))) << ((qdf_do_div_rem((((4 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
    }
    if (((((((core::ptr::read_unaligned(((&raw mut (*(ehtop)).ehtop_param)) as *const u8)) as i32)) >> ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) & ((1 as i32)))) != 0 {
        val = ((sDot11fIEeht_op::__bf_get_channel_width((((&raw mut (dot11f_eht_op))) as *const sDot11fIEeht_op))) as u32);
        {
            { let __lp = ((((&raw mut (*(ehtop)).control)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((7 as i32)) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
            { let __lp = ((((&raw mut (*(ehtop)).control)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((7 as i32)) as u32)))) << ((qdf_do_div_rem((0 as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
        }
        core::ptr::write_unaligned(((&raw mut (*(ehtop)).ccfs0)) as *mut u8, (dot11f_eht_op).ccfs0);
        core::ptr::write_unaligned(((&raw mut (*(ehtop)).ccfs1)) as *mut u8, (dot11f_eht_op).ccfs1);
        { let __old = eht_op_info_len; let __nv = __old.wrapping_add((((3 as i32)) as u32)); eht_op_info_len = __nv; __nv };
        if (sDot11fIEeht_op::__bf_get_disabled_sub_chan_bitmap_present((((&raw mut (dot11f_eht_op))) as *const sDot11fIEeht_op))) != 0 {
            val = ((sDot11fIEeht_op::__bf_get_disabled_sub_chan_bitmap_present((((&raw mut (dot11f_eht_op))) as *const sDot11fIEeht_op))) as u32);
            {
                { let __lp = ((((&raw mut (*(ehtop)).ehtop_param)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << ((qdf_do_div_rem((((1 as i32)) as u64), (((8 as i32)) as u32))) as u32))))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((&raw mut (*(ehtop)).ehtop_param)) as *mut u8)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((1 as i32)) as u32)))) << ((qdf_do_div_rem((((1 as i32)) as u64), (((8 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
            { let __old = eht_op_info_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); eht_op_info_len = __nv; __nv };
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
                    (*((((&raw mut (*(ehtop)).disabled_sub_chan_bitmap)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((((((&raw mut (dot11f_eht_op).disabled_sub_chan_bitmap)) as *mut [u8; 2])).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset((i) as isize));
                }
            }
        }
    }
    core::ptr::write_unaligned(((&raw mut (*(ehtop)).elem_len)) as *mut u8, (((((((6 as i32)) as u32)).wrapping_add(eht_op_info_len))) as u8));
    ehtoplen = ((((((core::ptr::read_unaligned(((&raw mut (*(ehtop)).elem_len)) as *const u8)) as i32)).wrapping_add((2 as i32)))) as u32);
}

// source line 10588
unsafe extern "C" fn populate_dot11f_eht_op_puncture(mut session: *mut pe_session, mut eht_op: *mut sDot11fIEeht_op) {
    sDot11fIEeht_op::__bf_set_disabled_sub_chan_bitmap_present(((eht_op) as *mut sDot11fIEeht_op), (((if ((((*(session)).puncture_bitmap) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u8));
    (*((((((&raw mut (*(eht_op)).disabled_sub_chan_bitmap)) as *mut [u8; 2])) as *mut u16))) = (*(session)).puncture_bitmap;
}

// source line 10598
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_eht_operation(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut eht_op: *mut sDot11fIEeht_op) -> u32 {
    let mut oper_ch_width: u32 = 0 as u32;
    qdf_mem_copy(((eht_op) as *mut core::ffi::c_void), (((((&raw mut (*(session)).eht_op)) as *mut sDot11fIEeht_op)) as *const core::ffi::c_void), (((12u64)) as u32));
    (*(eht_op)).present = (((1 as i32)) as u8);
    sDot11fIEeht_op::__bf_set_eht_op_information_present(((eht_op) as *mut sDot11fIEeht_op), (((1 as i32)) as u8));
    oper_ch_width = wlan_mlme_get_ap_oper_ch_width((*(session)).vdev);
    oper_ch_width = wlan_dnw_update_bandwidth((*(session)).vdev, oper_ch_width);
    if ((oper_ch_width) == ((((7 as i32)) as u32))) {
        sDot11fIEeht_op::__bf_set_channel_width(((eht_op) as *mut sDot11fIEeht_op), (((4 as i32)) as u8));
        (*(eht_op)).ccfs0 = (*(session)).ch_center_freq_seg0;
        (*(eht_op)).ccfs1 = (*(session)).ch_center_freq_seg1;
    } else {
        if ((((oper_ch_width) == ((((3 as i32)) as u32)))) || (((oper_ch_width) == ((((4 as i32)) as u32))))) {
            sDot11fIEeht_op::__bf_set_channel_width(((eht_op) as *mut sDot11fIEeht_op), (((3 as i32)) as u8));
            (*(eht_op)).ccfs0 = (*(session)).ch_center_freq_seg0;
            (*(eht_op)).ccfs1 = (*(session)).ch_center_freq_seg1;
        } else {
            if ((oper_ch_width) == ((((2 as i32)) as u32))) {
                sDot11fIEeht_op::__bf_set_channel_width(((eht_op) as *mut sDot11fIEeht_op), (((2 as i32)) as u8));
                (*(eht_op)).ccfs0 = (*(session)).ch_center_freq_seg0;
                (*(eht_op)).ccfs1 = (0 as u8);
            } else {
                if ((oper_ch_width) == ((((1 as i32)) as u32))) {
                    sDot11fIEeht_op::__bf_set_channel_width(((eht_op) as *mut sDot11fIEeht_op), (((1 as i32)) as u8));
                    (*(eht_op)).ccfs0 = (*(session)).ch_center_freq_seg0;
                    (*(eht_op)).ccfs1 = (0 as u8);
                } else {
                    if ((oper_ch_width) == ((0 as u32))) {
                        sDot11fIEeht_op::__bf_set_channel_width(((eht_op) as *mut sDot11fIEeht_op), (0 as u8));
                        (*(eht_op)).ccfs0 = (*(session)).ch_center_freq_seg0;
                        (*(eht_op)).ccfs1 = (0 as u8);
                    }
                }
            }
        }
    }
    if ((((((oper_ch_width) == ((((7 as i32)) as u32)))) || (((oper_ch_width) == ((((3 as i32)) as u32)))))) || (((oper_ch_width) == ((((2 as i32)) as u32))))) {
        populate_dot11f_eht_op_puncture(session, eht_op);
    }
    lim_log_eht_op(mac_ctx, eht_op, session);
    return (0 as u32);
}

// source line 10648
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_bw_ind_element(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut bw_ind: *mut sDot11fIEbw_ind_element) -> u32 {
    let mut punct_bitmap: u16 = 0 as u16;
    let mut ch_switch: *mut sLimChannelSwitchInfo = (((&raw mut (*(session)).gLimChannelSwitch)) as *mut sLimChannelSwitchInfo);
    punct_bitmap = lim_get_chan_switch_puncture(session);
    if ((((((punct_bitmap) as i32)) == ((0 as i32)))) && (((((wlan_reg_get_bw_value((*(ch_switch)).ch_width)) as i32)) <= ((160 as i32))))) {
        (*(bw_ind)).present = (0 as u8);
        return (0 as u32);
    }
    (*(bw_ind)).present = (((1 as i32)) as u8);
    sDot11fIEbw_ind_element::__bf_set_channel_width(((bw_ind) as *mut sDot11fIEbw_ind_element), wlan_mlme_convert_phy_ch_width_to_eht_op_bw((*(ch_switch)).ch_width));
    if (punct_bitmap) != 0 {
        sDot11fIEbw_ind_element::__bf_set_disabled_sub_chan_bitmap_present(((bw_ind) as *mut sDot11fIEbw_ind_element), (((1 as i32)) as u8));
        (*((((((((&raw mut (*(bw_ind)).disabled_sub_chan_bitmap)) as *mut [u8; 2])).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((((punct_bitmap) as i32)) & ((255 as i32)))) as u8);
        (*((((((((&raw mut (*(bw_ind)).disabled_sub_chan_bitmap)) as *mut [u8; 2])).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((((punct_bitmap) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
    }
    (*(bw_ind)).ccfs0 = (*(ch_switch)).ch_center_freq_seg0;
    (*(bw_ind)).ccfs1 = (*(ch_switch)).ch_center_freq_seg1;
    __qdf_trace_noop((((53 as i32)) as u32), ((b"bw_ind:\0".as_ptr()) as *const u8));
    qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), ((bw_ind) as *mut core::ffi::c_void), (((7u64)) as i32));
    return (0 as u32);
}

// source line 10689
unsafe extern "C" fn lim_ieee80211_unpack_tpe(mut tpe_ie: *const u8, mut dot11f_tpe: *mut sDot11fIEtransmit_power_env) -> u32 {
    let mut buf: *mut u8 = ((tpe_ie) as *mut u8);
    let mut eid: u8 = 0 as u8;
    let mut ie_len: u8 = 0 as u8;
    let mut tmp: u8 = 0 as u8;
    let mut ext_psd_count: u8 = (0 as u8);
    if (!(!(tpe_ie).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid TPE IE\0".as_ptr()) as *const u8), ((b"lim_ieee80211_unpack_tpe\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    eid = (*(buf));
    { let __old = buf; let __nv = __old.wrapping_offset(((1 as i32)) as isize); buf = __nv; __nv };
    ie_len = (*(buf));
    { let __old = buf; let __nv = __old.wrapping_offset(((1 as i32)) as isize); buf = __nv; __nv };
    if ((((((eid) as i32)) != ((195 as i32)))) || ((!((ie_len) != 0)))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid TPE IE or IE len is 0\0".as_ptr()) as *const u8), ((b"lim_ieee80211_unpack_tpe\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_zero(((dot11f_tpe) as *mut core::ffi::c_void), (((27u64)) as u32));
    tmp = (*(buf));
    { let __old = buf; let __nv = __old.wrapping_offset(((1 as i32)) as isize); buf = __nv; __nv };
    { let __old = ie_len; let __nv = __old.wrapping_sub((((1 as i32)) as u8)); ie_len = __nv; __nv };
    (*(dot11f_tpe)).present = (((1 as i32)) as u8);
    sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_count(((dot11f_tpe) as *mut sDot11fIEtransmit_power_env), ((((((tmp) as i32)) & ((7 as i32)))) as u8));
    sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_interpret(((dot11f_tpe) as *mut sDot11fIEtransmit_power_env), ((((((((tmp) as i32)) >> (((3 as i32)) as u32))) & ((7 as i32)))) as u8));
    sDot11fIEtransmit_power_env::__bf_set_max_tx_pwr_category(((dot11f_tpe) as *mut sDot11fIEtransmit_power_env), ((((((((tmp) as i32)) >> (((6 as i32)) as u32))) & ((3 as i32)))) as u8));
    if ((((((((sDot11fIEtransmit_power_env::__bf_get_max_tx_pwr_interpret(((dot11f_tpe) as *const sDot11fIEtransmit_power_env))) as i32)) == ((0 as i32)))) || (((((sDot11fIEtransmit_power_env::__bf_get_max_tx_pwr_interpret(((dot11f_tpe) as *const sDot11fIEtransmit_power_env))) as i32)) == ((2 as i32)))))) || (((((sDot11fIEtransmit_power_env::__bf_get_max_tx_pwr_interpret(((dot11f_tpe) as *const sDot11fIEtransmit_power_env))) as i32)) == ((4 as i32))))) {
        (*(dot11f_tpe)).num_tx_power = ((((((sDot11fIEtransmit_power_env::__bf_get_max_tx_pwr_count(((dot11f_tpe) as *const sDot11fIEtransmit_power_env))) as i32)).wrapping_add((1 as i32)))) as u8);
    } else {
        if (!((sDot11fIEtransmit_power_env::__bf_get_max_tx_pwr_count(((dot11f_tpe) as *const sDot11fIEtransmit_power_env))) != 0)) {
            (*(dot11f_tpe)).num_tx_power = sDot11fIEtransmit_power_env::__bf_get_max_tx_pwr_count(((dot11f_tpe) as *const sDot11fIEtransmit_power_env));
            if (!((ie_len) != 0)) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TPE IE: no payload for tx_power\0".as_ptr()) as *const u8), ((b"lim_ieee80211_unpack_tpe\0".as_ptr()) as *const u8));
                return (((7 as i32)) as u32);
            }
            qdf_mem_copy((((((&raw mut (*(dot11f_tpe)).tx_power)) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), (((1 as i32)) as u32));
            return (0 as u32);
        } else {
            (*(dot11f_tpe)).num_tx_power = (((((1 as i32)) << ((((((sDot11fIEtransmit_power_env::__bf_get_max_tx_pwr_count(((dot11f_tpe) as *const sDot11fIEtransmit_power_env))) as i32)).wrapping_sub((1 as i32)))) as u32))) as u8);
        }
    }
    if (((((((*(dot11f_tpe)).num_tx_power) as u64)) > ((8u64)))) || (((((ie_len) as i32)) < ((((*(dot11f_tpe)).num_tx_power) as i32))))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TPE IE: invalid num_tx_power %u ie_len %u\0".as_ptr()) as *const u8), ((b"lim_ieee80211_unpack_tpe\0".as_ptr()) as *const u8), (((*(dot11f_tpe)).num_tx_power) as i32), ((ie_len) as i32));
        return (((7 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*(dot11f_tpe)).tx_power)) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), (((*(dot11f_tpe)).num_tx_power) as u32));
    { let __old = buf; let __nv = __old.wrapping_offset(((((*(dot11f_tpe)).num_tx_power) as i32)) as isize); buf = __nv; __nv };
    { let __old = ie_len; let __nv = __old.wrapping_sub((((((*(dot11f_tpe)).num_tx_power) as i32)) as u8)); ie_len = __nv; __nv };
    if (!((ie_len) != 0)) {
        return (0 as u32);
    }
    match ((((sDot11fIEtransmit_power_env::__bf_get_max_tx_pwr_interpret(((dot11f_tpe) as *const sDot11fIEtransmit_power_env))) as i32)) as i128) {
        0 => '__kf_sw_1: {
            (((*(dot11f_tpe)).ext_max_tx_power).ext_max_tx_power_local_eirp).max_tx_power_for_320 = (*(buf));
            { let __lp = ((&raw mut (*(dot11f_tpe)).num_tx_power)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __old = buf; let __nv = __old.wrapping_offset(((1 as i32)) as isize); buf = __nv; __nv };
            { let __old = ie_len; let __nv = __old.wrapping_sub((((1 as i32)) as u8)); ie_len = __nv; __nv };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            tmp = (*(buf));
            { let __old = buf; let __nv = __old.wrapping_offset(((1 as i32)) as isize); buf = __nv; __nv };
            { let __old = ie_len; let __nv = __old.wrapping_sub((((1 as i32)) as u8)); ie_len = __nv; __nv };
            __anon_rec_d0db20115253::__bf_set_ext_count((((&raw mut ((*(dot11f_tpe)).ext_max_tx_power).ext_max_tx_power_local_psd)) as *mut __anon_rec_d0db20115253), ((((((tmp) as i32)) & ((15 as i32)))) as u8));
            if core::hint::unlikely(((((ie_len) as i32)) < (((((tmp) as i32)) & ((15 as i32)))))) {
                return (((7 as i32)) as u32);
            }
            ext_psd_count = __anon_rec_d0db20115253::__bf_get_ext_count((((&raw mut ((*(dot11f_tpe)).ext_max_tx_power).ext_max_tx_power_local_psd)) as *const __anon_rec_d0db20115253));
            qdf_mem_copy((((((&raw mut (((*(dot11f_tpe)).ext_max_tx_power).ext_max_tx_power_local_psd).max_tx_psd_power)) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((ext_psd_count) as u32));
            { let __old = buf; let __nv = __old.wrapping_offset((((ext_psd_count) as i32)) as isize); buf = __nv; __nv };
            { let __old = ie_len; let __nv = __old.wrapping_sub(((((ext_psd_count) as i32)) as u8)); ie_len = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (((*(dot11f_tpe)).ext_max_tx_power).ext_max_tx_power_reg_eirp).max_tx_power_for_320 = (*(buf));
            { let __lp = ((&raw mut (*(dot11f_tpe)).num_tx_power)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __old = buf; let __nv = __old.wrapping_offset(((1 as i32)) as isize); buf = __nv; __nv };
            { let __old = ie_len; let __nv = __old.wrapping_sub((((1 as i32)) as u8)); ie_len = __nv; __nv };
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            tmp = (*(buf));
            { let __old = buf; let __nv = __old.wrapping_offset(((1 as i32)) as isize); buf = __nv; __nv };
            { let __old = ie_len; let __nv = __old.wrapping_sub((((1 as i32)) as u8)); ie_len = __nv; __nv };
            __anon_rec_5d68c69f86d5::__bf_set_ext_count((((&raw mut ((*(dot11f_tpe)).ext_max_tx_power).ext_max_tx_power_reg_psd)) as *mut __anon_rec_5d68c69f86d5), ((((((tmp) as i32)) & ((15 as i32)))) as u8));
            if core::hint::unlikely(((((ie_len) as i32)) < (((((tmp) as i32)) & ((15 as i32)))))) {
                return (((7 as i32)) as u32);
            }
            ext_psd_count = __anon_rec_5d68c69f86d5::__bf_get_ext_count((((&raw mut ((*(dot11f_tpe)).ext_max_tx_power).ext_max_tx_power_reg_psd)) as *const __anon_rec_5d68c69f86d5));
            qdf_mem_copy((((((&raw mut (((*(dot11f_tpe)).ext_max_tx_power).ext_max_tx_power_reg_psd).max_tx_psd_power)) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((ext_psd_count) as u32));
            { let __old = buf; let __nv = __old.wrapping_offset((((ext_psd_count) as i32)) as isize); buf = __nv; __nv };
            { let __old = ie_len; let __nv = __old.wrapping_sub(((((ext_psd_count) as i32)) as u8)); ie_len = __nv; __nv };
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (((*(dot11f_tpe)).ext_max_tx_power).ext_max_tx_power_addn_reg_eirp).max_tx_power_for_320 = (*(buf));
            { let __lp = ((&raw mut (*(dot11f_tpe)).num_tx_power)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __old = buf; let __nv = __old.wrapping_offset(((1 as i32)) as isize); buf = __nv; __nv };
            { let __old = ie_len; let __nv = __old.wrapping_sub((((1 as i32)) as u8)); ie_len = __nv; __nv };
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            tmp = (*(buf));
            { let __old = buf; let __nv = __old.wrapping_offset(((1 as i32)) as isize); buf = __nv; __nv };
            { let __old = ie_len; let __nv = __old.wrapping_sub((((1 as i32)) as u8)); ie_len = __nv; __nv };
            __anon_rec_673a229a70ef::__bf_set_ext_count((((&raw mut ((*(dot11f_tpe)).ext_max_tx_power).ext_max_tx_power_addn_reg_psd)) as *mut __anon_rec_673a229a70ef), ((((((tmp) as i32)) & ((15 as i32)))) as u8));
            if core::hint::unlikely(((((ie_len) as i32)) < (((((tmp) as i32)) & ((15 as i32)))))) {
                return (((7 as i32)) as u32);
            }
            ext_psd_count = __anon_rec_673a229a70ef::__bf_get_ext_count((((&raw mut ((*(dot11f_tpe)).ext_max_tx_power).ext_max_tx_power_addn_reg_psd)) as *const __anon_rec_673a229a70ef));
            qdf_mem_copy((((((&raw mut (((*(dot11f_tpe)).ext_max_tx_power).ext_max_tx_power_addn_reg_psd).max_tx_psd_power)) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((ext_psd_count) as u32));
            { let __old = buf; let __nv = __old.wrapping_offset((((ext_psd_count) as i32)) as isize); buf = __nv; __nv };
            { let __old = ie_len; let __nv = __old.wrapping_sub(((((ext_psd_count) as i32)) as u8)); ie_len = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as u32);
}

// source line 10831
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_strip_and_decode_tpe_ie(mut ie: *mut u8, mut ie_len: u16, mut transmit_power_env: *mut sDot11fIEtransmit_power_env, mut num_transmit_power_env: *mut u16) -> u32 {
    let mut tpe_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut pos: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut end: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut status: u32 = 0 as u32;
    let mut i: i32 = (0 as i32);
    pos = ((ie) as *const u8);
    end = (((ie).wrapping_offset((((ie_len) as i32)) as isize)) as *const u8);
    '__kf_loop_1: while ((!({ let __v: *const u8 = wlan_get_ie_ptr_from_eid((((195 as i32)) as u8), pos, ((((((((end) as usize as isize).wrapping_sub((pos) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as i32)); tpe_ie = __v; __v }).is_null()) && (((i) < ((8 as i32))))) {
        status = lim_ieee80211_unpack_tpe(tpe_ie, ((((transmit_power_env).wrapping_offset((i) as isize))) as *mut sDot11fIEtransmit_power_env));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract TPE IE\0".as_ptr()) as *const u8), ((b"lim_strip_and_decode_tpe_ie\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        pos = ((tpe_ie).wrapping_offset(((2 as i32)) as isize)).wrapping_offset(((((*(tpe_ie).wrapping_offset(((1 as i32)) as isize))) as i32)) as isize);
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    return (0 as u32);
}

// source line 10862
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_probe_req_mlo_ie(mut mac: *mut mac_context, mut session: *mut pe_session) -> u32 {
    let mut mlo_ie: *mut wlan_mlo_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_ie);
    let mut p_ml_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sta_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len_remaining: u16 = 0 as u16;
    let mut sta_len_left: u16 = 0 as u16;
    let mut sta_pro: *mut wlan_mlo_sta_profile = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_profile);
    let mut num_sta_pro: i32 = 0 as i32;
    let mut partner_info: mlo_partner_info = core::mem::zeroed::<mlo_partner_info>();
    let mut link: u8 = 0 as u8;
    '__lbl_no_sta_prof: {
        num_sta_pro = (0 as i32);
        if (((((!(!(session).is_null()))) || ((!(!((*(session)).vdev).is_null()))))) || ((!(!((*((*(session)).vdev)).mlo_dev_ctx).is_null())))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null value\0".as_ptr()) as *const u8), ((b"populate_dot11f_probe_req_mlo_ie\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        mlo_ie = (((&raw mut (*(session)).mlo_ie)) as *mut wlan_mlo_ie);
        p_ml_ie = (((&raw mut (*(mlo_ie)).data)) as *mut u8);
        len_remaining = (((257u64)) as u16);
        (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (((255 as i32)) as u8);
        { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
        (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (0 as u8);
        { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
        (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (((107 as i32)) as u8);
        { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
        wlan_mlo_ie::__bf_set_type(((mlo_ie) as *mut wlan_mlo_ie), (((1 as i32)) as u16));
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((7 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((wlan_mlo_ie::__bf_get_type(((mlo_ie) as *const wlan_mlo_ie))) as i32)) & ((7 as i32)))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((65520 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u16))); *__lp = __nv; __nv };
        }
        { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((2 as i32)) as isize); p_ml_ie = __nv; __nv };
        { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
        (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (((2 as i32)) as u8);
        { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
        (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (0 as u8);
        { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
        (*(mlo_ie)).num_data = ((((((((p_ml_ie) as usize as isize).wrapping_sub(((((&raw mut (*(mlo_ie)).data)) as *mut u8)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16);
        if (wlan_vdev_mlme_cap_get((*(session)).vdev, (((2048 as i32)) as u32))) != 0 {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"Do not populate sta profile in MLO IE\0".as_ptr()) as *const u8));
            break '__lbl_no_sta_prof;
        }
        partner_info = (*((*(session)).lim_join_req)).partner_info;
        {
            link = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old }; }
                if !(((((link) as i32)) < ((((partner_info).num_partner_links) as i32)))) { break '__kf_loop_1; }
                sta_pro = (((((((&raw mut (*(mlo_ie)).sta_profile)) as *mut wlan_mlo_sta_profile)).wrapping_offset((num_sta_pro) as isize))) as *mut wlan_mlo_sta_profile);
                sta_data = (((&raw mut (*(sta_pro)).data)) as *mut u8);
                sta_len_left = (((514u64)) as u16);
                (*({ let __old = sta_data; let __nv = (__old).wrapping_offset(1); sta_data = __nv; __old })) = (0 as u8);
                { let __old = sta_len_left; let __nv = (__old).wrapping_sub(1); sta_len_left = __nv; __old };
                (*({ let __old = sta_data; let __nv = (__old).wrapping_offset(1); sta_data = __nv; __old })) = (0 as u8);
                { let __old = sta_len_left; let __nv = (__old).wrapping_sub(1); sta_len_left = __nv; __old };
                {
                    { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u16))); *__lp = __nv; __nv };
                    { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((*((((&raw mut (partner_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((link) as isize))).link_id) as i32)) & ((15 as i32)))) as u16))); *__lp = __nv; __nv };
                }
                {
                    { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((16 as i32)))) as u16))); *__lp = __nv; __nv };
                    { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u16))); *__lp = __nv; __nv };
                }
                { let __old = sta_data; let __nv = __old.wrapping_offset(((2 as i32)) as isize); sta_data = __nv; __nv };
                { let __old = sta_len_left; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); sta_len_left = __nv; __nv };
                (*(sta_pro)).num_data = ((((((((sta_data) as usize as isize).wrapping_sub(((((&raw mut (*(sta_pro)).data)) as *mut u8)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16);
                (*((((&raw mut (*(sta_pro)).data)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*(sta_pro)).num_data) as i32)).wrapping_sub((2 as i32)))) as u8);
                { let __old = num_sta_pro; let __nv = (__old).wrapping_add(1); num_sta_pro = __nv; __old };
            }
        }
    } // label: no_sta_prof
    (*(mlo_ie)).num_sta_profile = ((num_sta_pro) as u16);
    if (((*(session)).limMlmState) == ((((2 as i32)) as u32))) {
        (*((*(session)).lim_join_req)).is_ml_probe_req_sent = ((1 as i32)) != 0;
    } else {
        (*((*(session)).lim_join_req)).is_ml_probe_req_sent = ((0 as i32)) != 0;
    }
    return (0 as u32);
    0 as u32
}

// source line 11298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_assoc_rsp_mlo_ie(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut sta: *mut sDphHashNode, mut frm: *mut sDot11fAssocResponse) -> u32 {
    let mut link: i32 = 0 as i32;
    let mut num_sta_pro: i32 = 0 as i32;
    let mut mlo_ie: *mut wlan_mlo_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_ie);
    let mut sta_pro: *mut wlan_mlo_sta_profile = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_profile);
    let mut link_info: *mut mlo_link_ie_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_ie_info);
    let mut link_ie: *mut mlo_link_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_ie);
    let mut assoc_req: *mut sSirAssocReq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirAssocReq);
    let mut link_assoc_req: *mut sSirAssocReq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirAssocReq);
    let mut reported_p2p_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut non_inher_ie_lists: [u8; 255] = core::mem::zeroed::<[u8; 255]>();
    let mut non_inher_len: u8 = 0 as u8;
    let mut non_inher_ext_len: u8 = 0 as u8;
    let mut non_inher_ext_ie_lists: [u8; 255] = core::mem::zeroed::<[u8; 255]>();
    let mut same_ie: bool = false;
    let mut reported_vendor_vht_ie_pres: bool = false;
    let mut reported_wmm_caps_pres: bool = false;
    let mut reported_wmm_param_pres: bool = false;
    let mut vendor_vht_ie: sDot11fIEvendor_vht_ie = core::mem::zeroed::<sDot11fIEvendor_vht_ie>();
    let mut link_sta: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut supp_rates: sDot11fIESuppRates = core::mem::zeroed::<sDot11fIESuppRates>();
    let mut ext_supp_rates: sDot11fIEExtSuppRates = core::mem::zeroed::<sDot11fIEExtSuppRates>();
    let mut lle_mode: u8 = 0 as u8;
    let mut link_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut assoc_id: u16 = 0 as u16;
    let mut link_id: u8 = 0 as u8;
    let mut sta_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sta_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sta_len_left: u32 = 0 as u32;
    let mut sta_len_consumed: u32 = 0 as u32;
    let mut sta_status: sDot11fFfStatus = core::mem::zeroed::<sDot11fFfStatus>();
    let mut sta_p2p_assoc_res: sDot11fIEP2PAssocRes = core::mem::zeroed::<sDot11fIEP2PAssocRes>();
    let mut sta_non_inheritance: sDot11fIEnon_inheritance = core::mem::zeroed::<sDot11fIEnon_inheritance>();
    let mut common_info_len: u8 = 0 as u8;
    let mut len: u8 = 0 as u8;
    let mut p_ml_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len_remaining: u16 = 0 as u16;
    let mut presence_bitmap: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    let mut vdev_count: u16 = 0 as u16;
    let mut wlan_vdev_list: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed::<[*mut wlan_objmgr_vdev; 2]>();
    let mut i: i32 = 0 as i32;
    let mut emlsr_cap: bool = false;
    let mut eml_cap: wlan_mlo_eml_cap = core::mem::zeroed::<wlan_mlo_eml_cap>();
    let mut emlsr: bool = false;
    let mut tmp_count: u16 = 0 as u16;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                num_sta_pro = (0 as i32);
                assoc_id = (0 as u16);
                common_info_len = (0 as u8);
                len = (0 as u8);
                presence_bitmap = (0 as u16);
                i = (0 as i32);
                eml_cap = { let mut __init: wlan_mlo_eml_cap = core::mem::zeroed();
wlan_mlo_eml_cap::__bf_set_emlsr_supp(&raw mut __init, (0 as u16));
__init };
                if (((((!(!(mac_ctx).is_null()))) || ((!(!(session).is_null()))))) || ((!(!(frm).is_null())))) {
                    return (((29 as i32)) as u32);
                }
                mlo_ie = (((&raw mut (*(session)).mlo_ie)) as *mut wlan_mlo_ie);
                p_ml_ie = (((&raw mut (*(mlo_ie)).data)) as *mut u8);
                len_remaining = (((257u64)) as u16);
                (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (((255 as i32)) as u8);
                { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
                (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (0 as u8);
                { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
                (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (((107 as i32)) as u8);
                { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
                wlan_mlo_ie::__bf_set_type(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
                { let __old = common_info_len; let __nv = __old.wrapping_add((((1 as i32)) as u8)); common_info_len = __nv; __nv };
                qdf_mem_copy((((((&raw mut (*(mlo_ie)).mld_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((*((*(session)).vdev)).mlo_dev_ctx)).mld_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
                { let __old = common_info_len; let __nv = __old.wrapping_add((((6 as i32)) as u8)); common_info_len = __nv; __nv };
                wlan_mlo_ie::__bf_set_link_id_info_present(((mlo_ie) as *mut wlan_mlo_ie), (((1 as i32)) as u16));
                { let __old = presence_bitmap; let __nv = (__old | ((((((((1 as u64)) as u16)) as i32)) as u16))); presence_bitmap = __nv; __nv };
                (*(mlo_ie)).link_id = wlan_vdev_get_link_id((*(session)).vdev);
                { let __old = common_info_len; let __nv = __old.wrapping_add((((1 as i32)) as u8)); common_info_len = __nv; __nv };
                wlan_mlo_ie::__bf_set_bss_param_change_cnt_present(((mlo_ie) as *mut wlan_mlo_ie), (((1 as i32)) as u16));
                { let __old = presence_bitmap; let __nv = (__old | ((((((((2 as u64)) as u16)) as i32)) as u16))); presence_bitmap = __nv; __nv };
                (*(mlo_ie)).bss_param_change_count = (((*(session)).mlo_link_info).link_ie).bss_param_change_cnt;
                { let __old = common_info_len; let __nv = __old.wrapping_add((((1 as i32)) as u8)); common_info_len = __nv; __nv };
                emlsr_cap = policy_mgr_is_hw_emlsr_capable((*(mac_ctx)).psoc);
                wlan_mlme_get_sap_emlsr_mode_enabled((*(mac_ctx)).psoc, (((&raw mut (emlsr))) as *mut bool));
                if (((((emlsr_cap) as i32)) != 0) && ((((emlsr) as i32)) != 0)) {
                    wlan_mlo_ie::__bf_set_eml_capab_present(((mlo_ie) as *mut wlan_mlo_ie), (((1 as i32)) as u16));
                    { let __old = presence_bitmap; let __nv = (__old | ((((((((8 as u64)) as u16)) as i32)) as u16))); presence_bitmap = __nv; __nv };
                    { let __old = common_info_len; let __nv = __old.wrapping_add((((2 as i32)) as u8)); common_info_len = __nv; __nv };
                    eml_capabilities::__bf_set_emlmr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), (0 as u16));
                    eml_capabilities::__bf_set_emlsr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), ((emlsr) as u16));
                    eml_capabilities::__bf_set_emlsr_padding_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), (0 as u16));
                    eml_capabilities::__bf_set_emlsr_transition_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), (0 as u16));
                    wlan_mlme_get_eml_params((*(mac_ctx)).psoc, (((&raw mut (eml_cap))) as *mut wlan_mlo_eml_cap));
                    eml_capabilities::__bf_set_transition_timeout((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), wlan_mlo_eml_cap::__bf_get_trans_timeout((((&raw mut (eml_cap))) as *const wlan_mlo_eml_cap)));
                }
                wlan_mlo_ie::__bf_set_mld_capab_and_op_present(((mlo_ie) as *mut wlan_mlo_ie), (((1 as i32)) as u16));
                { let __old = presence_bitmap; let __nv = (__old | ((((((((16 as u64)) as u16)) as i32)) as u16))); presence_bitmap = __nv; __nv };
                lim_get_mlo_vdev_list(session, (((&raw mut (vdev_count))) as *mut u16), (((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev));
                tmp_count = vdev_count;
                i = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((i) < (((vdev_count) as i32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (!(!((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if (((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))) == ((*(session)).vdev)) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (!(wlan_vdev_mlme_is_mlo_ap((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                link_session = pe_find_session_by_vdev_id(mac_ctx, wlan_vdev_get_id((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))));
                if (!(!(link_session).is_null())) {
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d pe session is not created\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)))) as i32));
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((((wlan_reg_is_dfs_for_freq((*(mac_ctx)).pdev, (*(link_session)).curr_op_freq)) as i32)) != 0) && (((((((*(mac_ctx)).sap).SapDfsInfo).is_dfs_cac_timer_running) as i32)) != 0)) {
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"link not active if cac running\0".as_ptr()) as *const u8));
                    { let __old = tmp_count; let __nv = (__old).wrapping_sub(1); tmp_count = __nv; __old };
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: release_ref
            2 => {
                lim_mlo_release_vdev_ref((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize)));
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                mld_capab_and_op::__bf_set_max_simultaneous_link_num((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *mut mld_capab_and_op), ((((((tmp_count) as i32)).wrapping_sub((1 as i32)))) as u16));
                { let __old = common_info_len; let __nv = __old.wrapping_add((((2 as i32)) as u8)); common_info_len = __nv; __nv };
                wlan_mlo_ie::__bf_set_mld_id_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
                wlan_mlo_ie::__bf_set_ext_mld_capab_and_op_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
                (*(mlo_ie)).common_info_length = common_info_len;
                {
                    { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((7 as i32)))) as u16))); *__lp = __nv; __nv };
                    { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((wlan_mlo_ie::__bf_get_type(((mlo_ie) as *const wlan_mlo_ie))) as i32)) & ((7 as i32)))) as u16))); *__lp = __nv; __nv };
                }
                {
                    { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((65520 as i32)))) as u16))); *__lp = __nv; __nv };
                    { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((presence_bitmap) as i32)) & ((4095 as i32)))) << (((4 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                }
                { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((2 as i32)) as isize); p_ml_ie = __nv; __nv };
                { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
                (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = common_info_len;
                { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
                qdf_mem_copy(((p_ml_ie) as *mut core::ffi::c_void), (((((&raw mut (*(mlo_ie)).mld_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((6 as i32)) as isize); p_ml_ie = __nv; __nv };
                { let __old = len_remaining; let __nv = __old.wrapping_sub((((6 as i32)) as u16)); len_remaining = __nv; __nv };
                {
                    { let __lp = (p_ml_ie) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u8))); *__lp = __nv; __nv };
                    { let __lp = (p_ml_ie) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((((*(mlo_ie)).link_id) as i32)) & ((15 as i32)))) as u8))); *__lp = __nv; __nv };
                }
                { let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old };
                { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
                (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (*(mlo_ie)).bss_param_change_count;
                { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
                if (wlan_mlo_ie::__bf_get_eml_capab_present(((mlo_ie) as *const wlan_mlo_ie))) != 0 {
                    {
                        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u16))); *__lp = __nv; __nv };
                        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((eml_capabilities::__bf_get_emlsr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((1 as i32)))) as u16))); *__lp = __nv; __nv };
                    }
                    {
                        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((14 as i32)))) as u16))); *__lp = __nv; __nv };
                        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_emlsr_padding_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((7 as i32)))) << (((1 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                    }
                    {
                        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((112 as i32)))) as u16))); *__lp = __nv; __nv };
                        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_emlsr_transition_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((7 as i32)))) << (((4 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                    }
                    {
                        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((128 as i32)))) as u16))); *__lp = __nv; __nv };
                        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_emlmr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((1 as i32)))) << (((7 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                    }
                    {
                        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((1792 as i32)))) as u16))); *__lp = __nv; __nv };
                        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_emlmr_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((7 as i32)))) << (((8 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                    }
                    {
                        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((30720 as i32)))) as u16))); *__lp = __nv; __nv };
                        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_transition_timeout((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((15 as i32)))) << (((11 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                    }
                    { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((2 as i32)) as isize); p_ml_ie = __nv; __nv };
                    { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
                }
                __qdf_trace_noop((((53 as i32)) as u32), ((b"EMLSR support: %d, padding delay: %d, transition delay: %d\0".as_ptr()) as *const u8), ((eml_capabilities::__bf_get_emlsr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32), ((eml_capabilities::__bf_get_emlsr_padding_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32), ((eml_capabilities::__bf_get_emlsr_transition_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32));
                {
                    { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u16))); *__lp = __nv; __nv };
                    { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((mld_capab_and_op::__bf_get_max_simultaneous_link_num((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *const mld_capab_and_op))) as i32)) & ((15 as i32)))) as u16))); *__lp = __nv; __nv };
                }
                { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((2 as i32)) as isize); p_ml_ie = __nv; __nv };
                { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
                (*(mlo_ie)).num_data = ((((((((p_ml_ie) as usize as isize).wrapping_sub(((((&raw mut (*(mlo_ie)).data)) as *mut u8)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16);
                assoc_req = (((*((*(session)).parsedAssocReq).wrapping_offset(((*(sta)).assocId) as isize))) as *mut sSirAssocReq);
                if (!(!(assoc_req).is_null())) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                {
                    link = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old }; }
                        if !(((link) < (((((*(assoc_req)).mlo_info).num_partner_links) as i32)))) { break '__kf_loop_1; }
                        lle_mode = (0 as u8);
                        sta_pro = (((((((&raw mut (*(mlo_ie)).sta_profile)) as *mut wlan_mlo_sta_profile)).wrapping_offset((num_sta_pro) as isize))) as *mut wlan_mlo_sta_profile);
                        link_id = ((*((((&raw mut ((*(assoc_req)).mlo_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((link) as isize))).link_id;
                        link_session = pe_find_partner_session_by_link_id(session, link_id);
                        if (!(!(link_session).is_null())) {
                            continue '__kf_loop_1;
                        }
                        link_info = (((&raw mut (*(link_session)).mlo_link_info)) as *mut mlo_link_ie_info);
                        link_ie = (((&raw mut (*(link_info)).link_ie)) as *mut mlo_link_ie);
                        sta_addr = (((&raw mut (((*((((&raw mut ((*(assoc_req)).mlo_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((link) as isize))).link_addr).bytes)) as *mut u8);
                        link_sta = dph_lookup_hash_entry(mac_ctx, sta_addr, (((&raw mut (assoc_id))) as *mut u16), (((&raw mut ((*(link_session)).dph).dphHashTable)) as *mut dph_hash_table));
                        if (!(!(link_sta).is_null())) {
                            lim_mlo_release_vdev_ref((*(link_session)).vdev);
                            continue '__kf_loop_1;
                        }
                        link_assoc_req = (((*((*(link_session)).parsedAssocReq).wrapping_offset(((*(link_sta)).assocId) as isize))) as *mut sSirAssocReq);
                        sta_data = (((&raw mut (*(sta_pro)).data)) as *mut u8);
                        sta_len_left = (((514u64)) as u32);
                        (*({ let __old = sta_data; let __nv = (__old).wrapping_offset(1); sta_data = __nv; __old })) = (0 as u8);
                        (*({ let __old = sta_data; let __nv = (__old).wrapping_offset(1); sta_data = __nv; __old })) = (0 as u8);
                        { let __old = sta_len_left; let __nv = __old.wrapping_sub((((2 as i32)) as u32)); sta_len_left = __nv; __nv };
                        {
                            { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u16))); *__lp = __nv; __nv };
                            { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((link_id) as i32)) & ((15 as i32)))) as u16))); *__lp = __nv; __nv };
                        }
                        {
                            { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((16 as i32)))) as u16))); *__lp = __nv; __nv };
                            { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u16))); *__lp = __nv; __nv };
                        }
                        {
                            { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((32 as i32)))) as u16))); *__lp = __nv; __nv };
                            { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u16))); *__lp = __nv; __nv };
                        }
                        if mlo_get_tsf_sync_support() {
                            { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((128 as i32)))) as u16))); *__lp = __nv; __nv };
                            { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u16))); *__lp = __nv; __nv };
                        }
                        {
                            { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((64 as i32)))) as u16))); *__lp = __nv; __nv };
                            { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u16))); *__lp = __nv; __nv };
                        }
                        {
                            { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((256 as i32)))) as u16))); *__lp = __nv; __nv };
                            { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u16))); *__lp = __nv; __nv };
                        }
                        {
                            { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((2048 as i32)))) as u16))); *__lp = __nv; __nv };
                            { let __lp = (((sta_data) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2048 as i32)) as u16))); *__lp = __nv; __nv };
                        }
                        { let __old = sta_data; let __nv = __old.wrapping_offset(((2 as i32)) as isize); sta_data = __nv; __nv };
                        { let __old = sta_len_left; let __nv = __old.wrapping_sub((((2 as i32)) as u32)); sta_len_left = __nv; __nv };
                        len = (((12 as u64)) as u8);
                        if mlo_get_tsf_sync_support() {
                            { let __old = len; let __nv = __old.wrapping_add((((8 as i32)) as u8)); len = __nv; __nv };
                        }
                        (*(sta_data)) = len;
                        { let __old = sta_data; let __nv = __old.wrapping_offset(((1 as i32)) as isize); sta_data = __nv; __nv };
                        { let __old = sta_len_left; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); sta_len_left = __nv; __nv };
                        qdf_mem_copy(((sta_data) as *mut core::ffi::c_void), (((((&raw mut (*(link_session)).self_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                        { let __old = sta_data; let __nv = __old.wrapping_offset(((6 as i32)) as isize); sta_data = __nv; __nv };
                        { let __old = sta_len_left; let __nv = __old.wrapping_sub((((6 as i32)) as u32)); sta_len_left = __nv; __nv };
                        (*(((sta_data) as *mut u16))) = ((*(link_session)).beaconParams).beaconInterval;
                        { let __old = sta_data; let __nv = __old.wrapping_offset(((2 as i32)) as isize); sta_data = __nv; __nv };
                        { let __old = sta_len_left; let __nv = __old.wrapping_sub((((2 as i32)) as u32)); sta_len_left = __nv; __nv };
                        if mlo_get_tsf_sync_support() {
                            (*(((sta_data) as *mut u64))) = (0 as u64);
                            { let __old = sta_data; let __nv = __old.wrapping_offset(((8 as i32)) as isize); sta_data = __nv; __nv };
                            { let __old = sta_len_left; let __nv = __old.wrapping_sub((((8 as i32)) as u32)); sta_len_left = __nv; __nv };
                        }
                        (*(sta_data)) = (0 as u8);
                        { let __old = sta_data; let __nv = __old.wrapping_offset(((1 as i32)) as isize); sta_data = __nv; __nv };
                        { let __old = sta_len_left; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); sta_len_left = __nv; __nv };
                        (*(sta_data)) = (*(link_session)).dtimPeriod;
                        { let __old = sta_data; let __nv = __old.wrapping_offset(((1 as i32)) as isize); sta_data = __nv; __nv };
                        { let __old = sta_len_left; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); sta_len_left = __nv; __nv };
                        (*(sta_data)) = (((*(link_session)).mlo_link_info).link_ie).bss_param_change_cnt;
                        { let __old = sta_data; let __nv = __old.wrapping_offset(((1 as i32)) as isize); sta_data = __nv; __nv };
                        { let __old = sta_len_left; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); sta_len_left = __nv; __nv };
                        if ((*(link_session)).mlo_link_info).bss_param_change {
                            sDot11fFfCapabilities::__bf_set_criticalUpdateFlag((((&raw mut (*(link_ie)).link_cap)) as *mut sDot11fFfCapabilities), (((1 as i32)) as u16));
                        } else {
                            sDot11fFfCapabilities::__bf_set_criticalUpdateFlag((((&raw mut (*(link_ie)).link_cap)) as *mut sDot11fFfCapabilities), (0 as u16));
                        }
                        dot11f_pack_ff_capabilities(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_cap)) as *mut sDot11fFfCapabilities), sta_data);
                        { let __old = sta_data; let __nv = __old.wrapping_offset(((2 as i32)) as isize); sta_data = __nv; __nv };
                        { let __old = sta_len_left; let __nv = __old.wrapping_sub((((2 as i32)) as u32)); sta_len_left = __nv; __nv };
                        (sta_status).status = (0 as u16);
                        dot11f_pack_ff_status(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (sta_status))) as *mut sDot11fFfStatus), sta_data);
                        { let __old = sta_data; let __nv = __old.wrapping_offset(((2 as i32)) as isize); sta_data = __nv; __nv };
                        { let __old = sta_len_left; let __nv = __old.wrapping_sub((((2 as i32)) as u32)); sta_len_left = __nv; __nv };
                        qdf_mem_zero((((((&raw mut (non_inher_ie_lists))) as *mut u8)) as *mut core::ffi::c_void), (((255u64)) as u32));
                        qdf_mem_zero((((((&raw mut (non_inher_ext_ie_lists))) as *mut u8)) as *mut core::ffi::c_void), (((255u64)) as u32));
                        qdf_mem_zero((((((&raw mut (supp_rates))) as *mut sDot11fIESuppRates)) as *mut core::ffi::c_void), (((14u64)) as u32));
                        qdf_mem_zero((((((&raw mut (ext_supp_rates))) as *mut sDot11fIEExtSuppRates)) as *mut core::ffi::c_void), (((14u64)) as u32));
                        qdf_mem_zero((((((&raw mut (sta_p2p_assoc_res))) as *mut sDot11fIEP2PAssocRes)) as *mut core::ffi::c_void), (((10u64)) as u32));
                        qdf_mem_zero((((((&raw mut (sta_non_inheritance))) as *mut sDot11fIEnon_inheritance)) as *mut core::ffi::c_void), (((257u64)) as u32));
                        non_inher_len = (0 as u8);
                        non_inher_ext_len = (0 as u8);
                        populate_dot11f_assoc_rsp_rates(mac_ctx, (((&raw mut (supp_rates))) as *mut sDot11fIESuppRates), (((&raw mut (ext_supp_rates))) as *mut sDot11fIEExtSuppRates), (((&raw mut ((*(link_sta)).supportedRates).llbRates)) as *mut u16), (((&raw mut ((*(link_sta)).supportedRates).llaRates)) as *mut u16));
                        if ((((((((((supp_rates).present) as i32)) != 0) && ((((((*(frm)).SuppRates).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (supp_rates))) as *mut sDot11fIESuppRates)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).SuppRates)) as *mut sDot11fIESuppRates)) as *const core::ffi::c_void), (14u64))) != 0))) || (((((((supp_rates).present) as i32)) != 0) && ((!((((*(frm)).SuppRates).present) != 0)))))) {
                            sta_len_consumed = (0 as u32);
                            dot11f_pack_ie_supp_rates(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (supp_rates))) as *mut sDot11fIESuppRates), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                            { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                            { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                        } else {
                            if (((((((*(frm)).SuppRates).present) as i32)) != 0) && ((!(((supp_rates).present) != 0)))) {
                                (*((((&raw mut (non_inher_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_len; let __nv = (__old).wrapping_add(1); non_inher_len = __nv; __old }) as isize)) = (((1 as i32)) as u8);
                            }
                        }
                        if (((((pe_session::__bf_get_limQosEnabled(((link_session) as *const pe_session))) as i32)) != 0) && ((((sDphHashNode::__bf_get_lleEnabled(((link_sta) as *const sDphHashNode))) as i32)) != 0)) {
                            lle_mode = (((1 as i32)) as u8);
                            if (((((((((((*(link_ie)).link_edca).present) as i32)) != 0) && ((((((*(frm)).EDCAParamSet).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (*(link_ie)).link_edca)) as *mut sDot11fIEEDCAParamSet)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).EDCAParamSet)) as *mut sDot11fIEEDCAParamSet)) as *const core::ffi::c_void), (20u64))) != 0))) || ((((((((*(link_ie)).link_edca).present) as i32)) != 0) && ((!((((*(frm)).EDCAParamSet).present) != 0)))))) {
                                sta_len_consumed = (0 as u32);
                                dot11f_pack_ie_edca_param_set(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_edca)) as *mut sDot11fIEEDCAParamSet), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                                { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                                { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                            } else {
                                if (((((((*(frm)).EDCAParamSet).present) as i32)) != 0) && ((!((((*(link_ie)).link_edca).present) != 0)))) {
                                    (*((((&raw mut (non_inher_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_len; let __nv = (__old).wrapping_add(1); non_inher_len = __nv; __old }) as isize)) = (((12 as i32)) as u8);
                                }
                            }
                        }
                        if (((((((((((*(link_ie)).link_ht_cap).present) as i32)) != 0) && ((((((*(frm)).HTCaps).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (*(link_ie)).link_ht_cap)) as *mut sDot11fIEHTCaps)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).HTCaps)) as *mut sDot11fIEHTCaps)) as *const core::ffi::c_void), (60u64))) != 0))) || ((((((((*(link_ie)).link_ht_cap).present) as i32)) != 0) && ((!((((*(frm)).HTCaps).present) != 0)))))) {
                            sta_len_consumed = (0 as u32);
                            dot11f_pack_ie_ht_caps(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_ht_cap)) as *mut sDot11fIEHTCaps), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                            { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                            { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                        } else {
                            if (((((((*(frm)).HTCaps).present) as i32)) != 0) && ((!((((*(link_ie)).link_ht_cap).present) != 0)))) {
                                (*((((&raw mut (non_inher_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_len; let __nv = (__old).wrapping_add(1); non_inher_len = __nv; __old }) as isize)) = (((45 as i32)) as u8);
                            }
                        }
                        if ((((((((((ext_supp_rates).present) as i32)) != 0) && ((((((*(frm)).ExtSuppRates).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (ext_supp_rates))) as *mut sDot11fIEExtSuppRates)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).ExtSuppRates)) as *mut sDot11fIEExtSuppRates)) as *const core::ffi::c_void), (14u64))) != 0))) || (((((((ext_supp_rates).present) as i32)) != 0) && ((!((((*(frm)).ExtSuppRates).present) != 0)))))) {
                            sta_len_consumed = (0 as u32);
                            dot11f_pack_ie_ext_supp_rates(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (ext_supp_rates))) as *mut sDot11fIEExtSuppRates), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                            { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                            { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                        } else {
                            if (((((((*(frm)).SuppRates).present) as i32)) != 0) && ((!(((ext_supp_rates).present) != 0)))) {
                                (*((((&raw mut (non_inher_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_len; let __nv = (__old).wrapping_add(1); non_inher_len = __nv; __old }) as isize)) = (((50 as i32)) as u8);
                            }
                        }
                        if (((((((((((*(link_ie)).link_ht_info).present) as i32)) != 0) && ((((((*(frm)).HTInfo).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (*(link_ie)).link_ht_info)) as *mut sDot11fIEHTInfo)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).HTInfo)) as *mut sDot11fIEHTInfo)) as *const core::ffi::c_void), (58u64))) != 0))) || ((((((((*(link_ie)).link_ht_info).present) as i32)) != 0) && ((!((((*(frm)).HTInfo).present) != 0)))))) {
                            sta_len_consumed = (0 as u32);
                            dot11f_pack_ie_ht_info(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_ht_info)) as *mut sDot11fIEHTInfo), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                            { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                            { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                        } else {
                            if (((((((*(frm)).HTInfo).present) as i32)) != 0) && ((!((((*(link_ie)).link_ht_info).present) != 0)))) {
                                (*((((&raw mut (non_inher_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_len; let __nv = (__old).wrapping_add(1); non_inher_len = __nv; __old }) as isize)) = (((61 as i32)) as u8);
                            }
                        }
                        if (((((((((((*(link_ie)).link_ext_cap).present) as i32)) != 0) && ((((((*(frm)).ExtCap).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (*(link_ie)).link_ext_cap)) as *mut sDot11fIEExtCap)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).ExtCap)) as *mut sDot11fIEExtCap)) as *const core::ffi::c_void), (257u64))) != 0))) || ((((((((*(link_ie)).link_ext_cap).present) as i32)) != 0) && ((!((((*(frm)).ExtCap).present) != 0)))))) {
                            sta_len_consumed = (0 as u32);
                            dot11f_pack_ie_ext_cap(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_ext_cap)) as *mut sDot11fIEExtCap), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                            { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                            { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                        } else {
                            if (((((((*(frm)).ExtCap).present) as i32)) != 0) && ((!((((*(link_ie)).link_ext_cap).present) != 0)))) {
                                (*((((&raw mut (non_inher_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_len; let __nv = (__old).wrapping_add(1); non_inher_len = __nv; __old }) as isize)) = (((127 as i32)) as u8);
                            }
                        }
                        if (((((((((((*(link_ie)).link_vht_cap).present) as i32)) != 0) && ((((((*(frm)).VHTCaps).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (*(link_ie)).link_vht_cap)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (16u64))) != 0))) || ((((((((*(link_ie)).link_vht_cap).present) as i32)) != 0) && ((!((((*(frm)).VHTCaps).present) != 0)))))) {
                            sta_len_consumed = (0 as u32);
                            dot11f_pack_ie_vht_caps(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_vht_cap)) as *mut sDot11fIEVHTCaps), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                            { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                            { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                        } else {
                            if (((((((*(frm)).VHTCaps).present) as i32)) != 0) && ((!((((*(link_ie)).link_vht_cap).present) != 0)))) {
                                (*((((&raw mut (non_inher_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_len; let __nv = (__old).wrapping_add(1); non_inher_len = __nv; __old }) as isize)) = (((191 as i32)) as u8);
                            }
                        }
                        if (((((((((((*(link_ie)).link_vht_op).present) as i32)) != 0) && ((((((*(frm)).VHTOperation).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (*(link_ie)).link_vht_op)) as *mut sDot11fIEVHTOperation)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *const core::ffi::c_void), (6u64))) != 0))) || ((((((((*(link_ie)).link_vht_op).present) as i32)) != 0) && ((!((((*(frm)).VHTOperation).present) != 0)))))) {
                            sta_len_consumed = (0 as u32);
                            dot11f_pack_ie_vht_operation(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_vht_op)) as *mut sDot11fIEVHTOperation), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                            { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                            { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                        } else {
                            if (((((((*(frm)).VHTOperation).present) as i32)) != 0) && ((!((((*(link_ie)).link_vht_op).present) != 0)))) {
                                (*((((&raw mut (non_inher_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_len; let __nv = (__old).wrapping_add(1); non_inher_len = __nv; __old }) as isize)) = (((192 as i32)) as u8);
                            }
                        }
                        if (wlan_utils_get_vdev_remaining_channel_switch_time((*(link_session)).vdev)) != 0 {
                            populate_dot11f_max_chan_switch_time(mac_ctx, (((&raw mut (*(link_ie)).link_swt_time)) as *mut sDot11fIEmax_chan_switch_time), link_session);
                            if (((*(link_ie)).link_swt_time).present) != 0 {
                                sta_len_consumed = (0 as u32);
                                dot11f_pack_ie_max_chan_switch_time(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_swt_time)) as *mut sDot11fIEmax_chan_switch_time), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                                { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                                { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                            }
                        }
                        same_ie = ((0 as i32)) != 0;
                        if !(link_assoc_req).is_null() {
                            reported_p2p_ie = wlan_get_vendor_ie_ptr_from_oui(((b"Po\xef\xbf\xbd\t\0".as_ptr()) as *const u8), (((4 as i32)) as u8), (((((&raw mut ((*(link_assoc_req)).addIE).addIEdata)) as *mut u8)) as *const u8), ((*(link_assoc_req)).addIE).length);
                        } else {
                            reported_p2p_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                        }
                        if ((((!(reported_p2p_ie).is_null()) && ((((((*(frm)).P2PAssocRes).present) as i32)) != 0))) || ((((!(!(reported_p2p_ie).is_null()))) && ((!((((*(frm)).P2PAssocRes).present) != 0)))))) {
                            same_ie = ((1 as i32)) != 0;
                        }
                        reported_vendor_vht_ie_pres = ((((((((((*(link_session)).vhtCapability) as i32)) != 0) && (((((*(link_session)).vendor_vht_sap) as i32)) != 0))) && (!(link_assoc_req).is_null()))) && (((((((*(link_assoc_req)).vendor_vht_ie).VHTCaps).present) as i32)) != 0));
                        if (((((((same_ie) as i32)) != 0) && (((((((*(frm)).vendor_vht_ie).VHTCaps).present) as i32)) != 0))) && ((((reported_vendor_vht_ie_pres) as i32)) != 0)) {
                            if (((qdf_mem_cmp((((((&raw mut (*(link_ie)).link_vht_cap)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (((((&raw mut ((*(frm)).vendor_vht_ie).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (16u64))) != 0) || ((qdf_mem_cmp((((((&raw mut (*(link_ie)).link_vht_op)) as *mut sDot11fIEVHTOperation)) as *const core::ffi::c_void), (((((&raw mut ((*(frm)).vendor_vht_ie).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *const core::ffi::c_void), (6u64))) != 0)) {
                                same_ie = ((0 as i32)) != 0;
                            }
                        } else {
                            if (((((same_ie) as i32)) != 0) && (((((((((((*(frm)).vendor_vht_ie).VHTCaps).present) as i32)) != 0) && ((!(reported_vendor_vht_ie_pres))))) || ((((!(((((*(frm)).vendor_vht_ie).VHTCaps).present) != 0))) && ((((reported_vendor_vht_ie_pres) as i32)) != 0)))))) {
                                same_ie = ((0 as i32)) != 0;
                            }
                        }
                        if (((((((same_ie) as i32)) != 0) && ((((((*(link_ie)).link_qcn_ie).present) as i32)) != 0))) && ((((((*(frm)).qcn_ie).present) as i32)) != 0)) {
                            if (qdf_mem_cmp((((((&raw mut (*(link_ie)).link_qcn_ie)) as *mut sDot11fIEqcn_ie)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).qcn_ie)) as *mut sDot11fIEqcn_ie)) as *const core::ffi::c_void), (44u64))) != 0 {
                                same_ie = ((0 as i32)) != 0;
                            }
                        } else {
                            if (((((same_ie) as i32)) != 0) && ((((((((((*(link_ie)).link_qcn_ie).present) as i32)) != 0) && ((!((((*(frm)).qcn_ie).present) != 0))))) || ((((!((((*(link_ie)).link_qcn_ie).present) != 0))) && ((((((*(frm)).qcn_ie).present) as i32)) != 0)))))) {
                                same_ie = ((0 as i32)) != 0;
                            }
                        }
                        reported_wmm_caps_pres = ((0 as i32)) != 0;
                        reported_wmm_param_pres = ((0 as i32)) != 0;
                        if (((((!((lle_mode) != 0))) && ((((pe_session::__bf_get_limWmeEnabled(((link_session) as *const pe_session))) as i32)) != 0))) && ((((sDphHashNode::__bf_get_wmeEnabled(((link_sta) as *const sDphHashNode))) as i32)) != 0)) {
                            if (((*(link_ie)).link_wmm_params).present) != 0 {
                                reported_wmm_param_pres = ((1 as i32)) != 0;
                            }
                            if (((((sDphHashNode::__bf_get_wsmEnabled(((link_sta) as *const sDphHashNode))) as i32)) != 0) && ((((((*(link_ie)).link_wmm_caps).present) as i32)) != 0)) {
                                reported_wmm_caps_pres = ((1 as i32)) != 0;
                            }
                        }
                        if (((((((same_ie) as i32)) != 0) && ((((reported_wmm_param_pres) as i32)) != 0))) && ((((((*(frm)).WMMParams).present) as i32)) != 0)) {
                            if (qdf_mem_cmp((((((&raw mut (*(link_ie)).link_wmm_params)) as *mut sDot11fIEWMMParams)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).WMMParams)) as *mut sDot11fIEWMMParams)) as *const core::ffi::c_void), (20u64))) != 0 {
                                same_ie = ((0 as i32)) != 0;
                            }
                        } else {
                            if (((((same_ie) as i32)) != 0) && ((((((((reported_wmm_param_pres) as i32)) != 0) && ((!((((*(frm)).WMMParams).present) != 0))))) || ((((!(reported_wmm_param_pres))) && ((((((*(frm)).WMMParams).present) as i32)) != 0)))))) {
                                same_ie = ((0 as i32)) != 0;
                            }
                        }
                        if (((((((same_ie) as i32)) != 0) && ((((reported_wmm_caps_pres) as i32)) != 0))) && ((((((*(frm)).WMMCaps).present) as i32)) != 0)) {
                            if (qdf_mem_cmp((((((&raw mut (*(link_ie)).link_wmm_caps)) as *mut sDot11fIEWMMCaps)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).WMMCaps)) as *mut sDot11fIEWMMCaps)) as *const core::ffi::c_void), (3u64))) != 0 {
                                same_ie = ((0 as i32)) != 0;
                            }
                        } else {
                            if (((((same_ie) as i32)) != 0) && ((((((((reported_wmm_caps_pres) as i32)) != 0) && ((!((((*(frm)).WMMCaps).present) != 0))))) || ((((!(reported_wmm_caps_pres))) && ((((((*(frm)).WMMCaps).present) as i32)) != 0)))))) {
                                same_ie = ((0 as i32)) != 0;
                            }
                        }
                        if (!(same_ie)) {
                            if ((!(reported_p2p_ie).is_null()) && (!(link_assoc_req).is_null())) {
                                populate_dot11_assoc_res_p2p_ie(mac_ctx, (((&raw mut (sta_p2p_assoc_res))) as *mut sDot11fIEP2PAssocRes), link_assoc_req);
                                sta_len_consumed = (0 as u32);
                                dot11f_pack_ie_p2_p_assoc_res(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (sta_p2p_assoc_res))) as *mut sDot11fIEP2PAssocRes), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                                { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                                { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                            }
                            if reported_vendor_vht_ie_pres {
                                qdf_mem_zero((((((&raw mut (vendor_vht_ie))) as *mut sDot11fIEvendor_vht_ie)) as *mut core::ffi::c_void), (((28u64)) as u32));
                                (vendor_vht_ie).present = (((1 as i32)) as u8);
                                (vendor_vht_ie).sub_type = (*(link_session)).vendor_specific_vht_ie_sub_type;
                                populate_dot11f_vht_caps(mac_ctx, link_session, (((&raw mut (vendor_vht_ie).VHTCaps)) as *mut sDot11fIEVHTCaps));
                                populate_dot11f_vht_operation(mac_ctx, link_session, (((&raw mut (vendor_vht_ie).VHTOperation)) as *mut sDot11fIEVHTOperation));
                                sta_len_consumed = (0 as u32);
                                dot11f_pack_ie_vendor_vht_ie(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (vendor_vht_ie))) as *mut sDot11fIEvendor_vht_ie), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                                { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                                { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                            }
                            sta_len_consumed = (0 as u32);
                            dot11f_pack_ie_qcn_ie(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_qcn_ie)) as *mut sDot11fIEqcn_ie), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                            { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                            { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                            if reported_wmm_param_pres {
                                sta_len_consumed = (0 as u32);
                                dot11f_pack_ie_wmm_params(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_wmm_params)) as *mut sDot11fIEWMMParams), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                                { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                                { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                            }
                            if reported_wmm_caps_pres {
                                sta_len_consumed = (0 as u32);
                                dot11f_pack_ie_wmm_caps(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_wmm_caps)) as *mut sDot11fIEWMMCaps), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                                { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                                { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                            }
                            if (((((((((!(!(reported_p2p_ie).is_null()))) && ((!((((*(link_ie)).link_qcn_ie).present) != 0))))) && ((!(reported_vendor_vht_ie_pres))))) && ((!(reported_wmm_caps_pres))))) && ((!(reported_wmm_param_pres)))) {
                                (*((((&raw mut (non_inher_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_len; let __nv = (__old).wrapping_add(1); non_inher_len = __nv; __old }) as isize)) = (((221 as i32)) as u8);
                            }
                        }
                        if (((((((((((*(link_ie)).link_he_cap).present) as i32)) != 0) && ((((((*(frm)).he_cap).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (*(link_ie)).link_he_cap)) as *mut sDot11fIEhe_cap)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).he_cap)) as *mut sDot11fIEhe_cap)) as *const core::ffi::c_void), (60u64))) != 0))) || ((((((((*(link_ie)).link_he_cap).present) as i32)) != 0) && ((!((((*(frm)).he_cap).present) != 0)))))) {
                            sta_len_consumed = (0 as u32);
                            dot11f_pack_ie_he_cap(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_he_cap)) as *mut sDot11fIEhe_cap), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                            { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                            { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                        } else {
                            if (((((((*(frm)).he_cap).present) as i32)) != 0) && ((!((((*(link_ie)).link_he_cap).present) != 0)))) {
                                (*((((&raw mut (non_inher_ext_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_ext_len; let __nv = (__old).wrapping_add(1); non_inher_ext_len = __nv; __old }) as isize)) = (((35 as i32)) as u8);
                            }
                        }
                        if (((((((((((*(link_ie)).link_he_op).present) as i32)) != 0) && ((((((*(frm)).he_op).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (*(link_ie)).link_he_op)) as *mut sDot11fIEhe_op)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).he_op)) as *mut sDot11fIEhe_op)) as *const core::ffi::c_void), (18u64))) != 0))) || ((((((((*(link_ie)).link_he_op).present) as i32)) != 0) && ((!((((*(frm)).he_op).present) != 0)))))) {
                            sta_len_consumed = (0 as u32);
                            dot11f_pack_ie_he_op(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_he_op)) as *mut sDot11fIEhe_op), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                            { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                            { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                        } else {
                            if (((((((*(frm)).he_op).present) as i32)) != 0) && ((!((((*(link_ie)).link_he_op).present) != 0)))) {
                                (*((((&raw mut (non_inher_ext_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_ext_len; let __nv = (__old).wrapping_add(1); non_inher_ext_len = __nv; __old }) as isize)) = (((36 as i32)) as u8);
                            }
                        }
                        if (((((((((((*(link_ie)).link_he_6ghz_band_cap).present) as i32)) != 0) && ((((((*(frm)).he_6ghz_band_cap).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (*(link_ie)).link_he_6ghz_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).he_6ghz_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap)) as *const core::ffi::c_void), (4u64))) != 0))) || ((((((((*(link_ie)).link_he_6ghz_band_cap).present) as i32)) != 0) && ((!((((*(frm)).he_6ghz_band_cap).present) != 0)))))) {
                            sta_len_consumed = (0 as u32);
                            dot11f_pack_ie_he_6ghz_band_cap(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_he_6ghz_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                            { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                            { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                        } else {
                            if (((((((*(frm)).he_6ghz_band_cap).present) as i32)) != 0) && ((!((((*(link_ie)).link_he_6ghz_band_cap).present) != 0)))) {
                                (*((((&raw mut (non_inher_ext_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_ext_len; let __nv = (__old).wrapping_add(1); non_inher_ext_len = __nv; __old }) as isize)) = (((59 as i32)) as u8);
                            }
                        }
                        if (((((((((((*(link_ie)).link_eht_op).present) as i32)) != 0) && ((((((*(frm)).eht_op).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (*(link_ie)).link_eht_op)) as *mut sDot11fIEeht_op)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).eht_op)) as *mut sDot11fIEeht_op)) as *const core::ffi::c_void), (12u64))) != 0))) || ((((((((*(link_ie)).link_eht_op).present) as i32)) != 0) && ((!((((*(frm)).eht_op).present) != 0)))))) {
                            sta_len_consumed = (0 as u32);
                            dot11f_pack_ie_eht_op(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_eht_op)) as *mut sDot11fIEeht_op), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                            { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                            { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                        } else {
                            if (((((((*(frm)).eht_op).present) as i32)) != 0) && ((!((((*(link_ie)).link_eht_op).present) != 0)))) {
                                (*((((&raw mut (non_inher_ext_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_ext_len; let __nv = (__old).wrapping_add(1); non_inher_ext_len = __nv; __old }) as isize)) = (((106 as i32)) as u8);
                            }
                        }
                        if (((((((((((*(link_ie)).link_eht_cap).present) as i32)) != 0) && ((((((*(frm)).eht_cap).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (*(link_ie)).link_eht_cap)) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).eht_cap)) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (92u64))) != 0))) || ((((((((*(link_ie)).link_eht_cap).present) as i32)) != 0) && ((!((((*(frm)).eht_cap).present) != 0)))))) {
                            sta_len_consumed = (0 as u32);
                            dot11f_pack_ie_eht_cap(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_eht_cap)) as *mut sDot11fIEeht_cap), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                            { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                            { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                        } else {
                            if (((((((*(frm)).eht_cap).present) as i32)) != 0) && ((!((((*(link_ie)).link_eht_cap).present) != 0)))) {
                                (*((((&raw mut (non_inher_ext_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_ext_len; let __nv = (__old).wrapping_add(1); non_inher_ext_len = __nv; __old }) as isize)) = (((108 as i32)) as u8);
                            }
                        }
                        populate_dot11f_non_inheritance(mac_ctx, (((&raw mut (sta_non_inheritance))) as *mut sDot11fIEnon_inheritance), (((&raw mut (non_inher_ie_lists))) as *mut u8), (((&raw mut (non_inher_ext_ie_lists))) as *mut u8), non_inher_len, non_inher_ext_len);
                        if ((sta_non_inheritance).present) != 0 {
                            sta_len_consumed = (0 as u32);
                            dot11f_pack_ie_non_inheritance(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (sta_non_inheritance))) as *mut sDot11fIEnon_inheritance), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                            { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                            { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                        }
                        (*(sta_pro)).num_data = ((((((((sta_data) as usize as isize).wrapping_sub(((((&raw mut (*(sta_pro)).data)) as *mut u8)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16);
                        if (((((*(sta_pro)).num_data) as i32)) > ((257 as i32))) {
                            (*((((&raw mut (*(sta_pro)).data)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((255 as i32)) as u8);
                            status = lim_add_frag_ie_for_sta_profile((((&raw mut (*(sta_pro)).data)) as *mut u8), (((&raw mut (*(sta_pro)).num_data)) as *mut u16));
                            if ((status) != ((0 as u32))) {
                                __qdf_trace_noop((((53 as i32)) as u32), ((b"add frg ie for sta profile error.\0".as_ptr()) as *const u8));
                                (*(sta_pro)).num_data = (((257 as i32)) as u16);
                            }
                        } else {
                            (*((((&raw mut (*(sta_pro)).data)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*(sta_pro)).num_data) as i32)).wrapping_sub((2 as i32)))) as u8);
                        }
                        lim_mlo_release_vdev_ref((*(link_session)).vdev);
                        { let __old = num_sta_pro; let __nv = (__old).wrapping_add(1); num_sta_pro = __nv; __old };
                    }
                }
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: no_partner
            5 => {
                (*(mlo_ie)).num_sta_profile = ((num_sta_pro) as u16);
                return (0 as u32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 12126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_bcn_mlo_ie(mut mac_ctx: *mut mac_context, mut session: *mut pe_session) -> u32 {
    let mut link: i32 = 0 as i32;
    let mut num_sta_pro: i32 = (0 as i32);
    let mut mlo_ie: *mut wlan_mlo_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_ie);
    let mut sta_pro: *mut wlan_mlo_sta_profile = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_profile);
    let mut link_ie: *mut mlo_link_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_ie);
    let mut vdev_count: u16 = (0 as u16);
    let mut wlan_vdev_list: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed::<[*mut wlan_objmgr_vdev; 2]>();
    let mut link_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut tmp_offset: u16 = (0 as u16);
    let mut tmp_info: *mut ml_sch_partner_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_sch_partner_info);
    let mut sch_info: *mut mlo_sch_partner_links = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_sch_partner_links);
    let mut sta_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sta_len_left: u32 = 0 as u32;
    let mut sta_len_consumed: u32 = 0 as u32;
    let mut common_info_length: u8 = (0 as u8);
    let mut p_ml_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len_remaining: u16 = 0 as u16;
    let mut presence_bitmap: u16 = (0 as u16);
    let mut sta_pro_present: bool = false;
    let mut status: u32 = 0 as u32;
    let mut emlsr_cap: bool = false;
    let mut eml_cap: wlan_mlo_eml_cap = { let mut __init: wlan_mlo_eml_cap = core::mem::zeroed();
wlan_mlo_eml_cap::__bf_set_emlsr_supp(&raw mut __init, (0 as u16));
__init };
    let mut emlsr: bool = false;
    let mut tmp_count: u16 = (0 as u16);
    if (((!(!(mac_ctx).is_null()))) || ((!(!(session).is_null())))) {
        return (((29 as i32)) as u32);
    }
    mlo_ie = (((&raw mut (*(session)).mlo_ie)) as *mut wlan_mlo_ie);
    { let __old = common_info_length; let __nv = __old.wrapping_add((((1 as i32)) as u8)); common_info_length = __nv; __nv };
    qdf_mem_zero((((((&raw mut ((*(mac_ctx)).sch).sch_mlo_partner)) as *mut mlo_sch_partner_links)) as *mut core::ffi::c_void), (((68u64)) as u32));
    sch_info = (((&raw mut ((*(mac_ctx)).sch).sch_mlo_partner)) as *mut mlo_sch_partner_links);
    wlan_mlo_ie::__bf_set_type(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    { let __old = tmp_offset; let __nv = __old.wrapping_add((((1 as i32)) as u16)); tmp_offset = __nv; __nv };
    { let __old = tmp_offset; let __nv = __old.wrapping_add((((1 as i32)) as u16)); tmp_offset = __nv; __nv };
    { let __old = tmp_offset; let __nv = __old.wrapping_add((((1 as i32)) as u16)); tmp_offset = __nv; __nv };
    { let __old = tmp_offset; let __nv = __old.wrapping_add((((2 as i32)) as u16)); tmp_offset = __nv; __nv };
    qdf_mem_copy((((((&raw mut (*(mlo_ie)).mld_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((*((*(session)).vdev)).mlo_dev_ctx)).mld_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
    { let __old = tmp_offset; let __nv = __old.wrapping_add((((1 as i32)) as u16)); tmp_offset = __nv; __nv };
    { let __old = tmp_offset; let __nv = __old.wrapping_add((((6 as i32)) as u16)); tmp_offset = __nv; __nv };
    { let __old = common_info_length; let __nv = __old.wrapping_add((((6 as i32)) as u8)); common_info_length = __nv; __nv };
    wlan_mlo_ie::__bf_set_link_id_info_present(((mlo_ie) as *mut wlan_mlo_ie), (((1 as i32)) as u16));
    { let __old = presence_bitmap; let __nv = (__old | ((((((((1 as u64)) as u16)) as i32)) as u16))); presence_bitmap = __nv; __nv };
    (*(mlo_ie)).link_id = wlan_vdev_get_link_id((*(session)).vdev);
    { let __old = tmp_offset; let __nv = __old.wrapping_add((((1 as i32)) as u16)); tmp_offset = __nv; __nv };
    { let __old = common_info_length; let __nv = __old.wrapping_add((((1 as i32)) as u8)); common_info_length = __nv; __nv };
    wlan_mlo_ie::__bf_set_bss_param_change_cnt_present(((mlo_ie) as *mut wlan_mlo_ie), (((1 as i32)) as u16));
    { let __old = presence_bitmap; let __nv = (__old | ((((((((2 as u64)) as u16)) as i32)) as u16))); presence_bitmap = __nv; __nv };
    (*(mlo_ie)).bss_param_change_count = (((*(session)).mlo_link_info).link_ie).bss_param_change_cnt;
    { let __old = tmp_offset; let __nv = __old.wrapping_add((((1 as i32)) as u16)); tmp_offset = __nv; __nv };
    { let __old = common_info_length; let __nv = __old.wrapping_add((((1 as i32)) as u8)); common_info_length = __nv; __nv };
    emlsr_cap = policy_mgr_is_hw_emlsr_capable((*(mac_ctx)).psoc);
    wlan_mlme_get_sap_emlsr_mode_enabled((*(mac_ctx)).psoc, (((&raw mut (emlsr))) as *mut bool));
    if (((((emlsr_cap) as i32)) != 0) && ((((emlsr) as i32)) != 0)) {
        wlan_mlo_ie::__bf_set_eml_capab_present(((mlo_ie) as *mut wlan_mlo_ie), (((1 as i32)) as u16));
        { let __old = presence_bitmap; let __nv = (__old | ((((((((8 as u64)) as u16)) as i32)) as u16))); presence_bitmap = __nv; __nv };
        { let __old = tmp_offset; let __nv = __old.wrapping_add((((2 as i32)) as u16)); tmp_offset = __nv; __nv };
        { let __old = common_info_length; let __nv = __old.wrapping_add((((2 as i32)) as u8)); common_info_length = __nv; __nv };
        eml_capabilities::__bf_set_emlmr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), (0 as u16));
        eml_capabilities::__bf_set_emlsr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), ((emlsr) as u16));
        eml_capabilities::__bf_set_emlsr_padding_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), (0 as u16));
        eml_capabilities::__bf_set_emlsr_transition_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), (0 as u16));
        wlan_mlme_get_eml_params((*(mac_ctx)).psoc, (((&raw mut (eml_cap))) as *mut wlan_mlo_eml_cap));
        eml_capabilities::__bf_set_transition_timeout((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), wlan_mlo_eml_cap::__bf_get_trans_timeout((((&raw mut (eml_cap))) as *const wlan_mlo_eml_cap)));
    }
    wlan_mlo_ie::__bf_set_mld_capab_and_op_present(((mlo_ie) as *mut wlan_mlo_ie), (((1 as i32)) as u16));
    { let __old = presence_bitmap; let __nv = (__old | ((((((((16 as u64)) as u16)) as i32)) as u16))); presence_bitmap = __nv; __nv };
    lim_get_mlo_vdev_list(session, (((&raw mut (vdev_count))) as *mut u16), (((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev));
    tmp_count = vdev_count;
    {
        link = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old }; }
            if !(((link) < (((vdev_count) as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if (((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize))) == ((*(session)).vdev)) {
                continue '__kf_loop_1;
            }
            if (!(wlan_vdev_mlme_is_mlo_ap((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize))))) {
                continue '__kf_loop_1;
            }
            link_session = pe_find_session_by_vdev_id(mac_ctx, wlan_vdev_get_id((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize))));
            if (!(!(link_session).is_null())) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d pe session is not created\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize)))) as i32));
                continue '__kf_loop_1;
            }
            if (((((wlan_reg_is_dfs_for_freq((*(mac_ctx)).pdev, (*(link_session)).curr_op_freq)) as i32)) != 0) && (((((((*(mac_ctx)).sap).SapDfsInfo).is_dfs_cac_timer_running) as i32)) != 0)) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"link not active if cac running\0".as_ptr()) as *const u8));
                { let __old = tmp_count; let __nv = (__old).wrapping_sub(1); tmp_count = __nv; __old };
            }
        }
    }
    mld_capab_and_op::__bf_set_max_simultaneous_link_num((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *mut mld_capab_and_op), ((((((tmp_count) as i32)).wrapping_sub((1 as i32)))) as u16));
    { let __old = tmp_offset; let __nv = __old.wrapping_add((((2 as i32)) as u16)); tmp_offset = __nv; __nv };
    { let __old = common_info_length; let __nv = __old.wrapping_add((((2 as i32)) as u8)); common_info_length = __nv; __nv };
    wlan_mlo_ie::__bf_set_mld_id_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_ext_mld_capab_and_op_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    (*(sch_info)).num_links = (0 as u8);
    (*(mlo_ie)).common_info_length = common_info_length;
    (*(sch_info)).mlo_ie_link_info_ofst = tmp_offset;
    p_ml_ie = (((&raw mut (*(mlo_ie)).data)) as *mut u8);
    len_remaining = (((257u64)) as u16);
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (((255 as i32)) as u8);
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (0 as u8);
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (((107 as i32)) as u8);
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    {
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((7 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((wlan_mlo_ie::__bf_get_type(((mlo_ie) as *const wlan_mlo_ie))) as i32)) & ((7 as i32)))) as u16))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((65520 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((presence_bitmap) as i32)) & ((4095 as i32)))) << (((4 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
    }
    { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((2 as i32)) as isize); p_ml_ie = __nv; __nv };
    { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = common_info_length;
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    qdf_mem_copy(((p_ml_ie) as *mut core::ffi::c_void), (((((&raw mut (*(mlo_ie)).mld_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((6 as i32)) as isize); p_ml_ie = __nv; __nv };
    { let __old = len_remaining; let __nv = __old.wrapping_sub((((6 as i32)) as u16)); len_remaining = __nv; __nv };
    {
        { let __lp = (p_ml_ie) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u8))); *__lp = __nv; __nv };
        { let __lp = (p_ml_ie) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((((*(mlo_ie)).link_id) as i32)) & ((15 as i32)))) as u8))); *__lp = __nv; __nv };
    }
    { let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old };
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (*(mlo_ie)).bss_param_change_count;
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    if (wlan_mlo_ie::__bf_get_eml_capab_present(((mlo_ie) as *const wlan_mlo_ie))) != 0 {
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((eml_capabilities::__bf_get_emlsr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((1 as i32)))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((14 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_emlsr_padding_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((7 as i32)))) << (((1 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((112 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_emlsr_transition_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((7 as i32)))) << (((4 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((128 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_emlmr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((1 as i32)))) << (((7 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((1792 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_emlmr_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((7 as i32)))) << (((8 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((30720 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_transition_timeout((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((15 as i32)))) << (((11 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
        { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((2 as i32)) as isize); p_ml_ie = __nv; __nv };
        { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"EMLSR support: %d, padding delay: %d, transition delay: %d\0".as_ptr()) as *const u8), ((eml_capabilities::__bf_get_emlsr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32), ((eml_capabilities::__bf_get_emlsr_padding_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32), ((eml_capabilities::__bf_get_emlsr_transition_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32));
    {
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((mld_capab_and_op::__bf_get_max_simultaneous_link_num((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *const mld_capab_and_op))) as i32)) & ((15 as i32)))) as u16))); *__lp = __nv; __nv };
    }
    { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((2 as i32)) as isize); p_ml_ie = __nv; __nv };
    { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
    (*(mlo_ie)).num_data = ((((((((p_ml_ie) as usize as isize).wrapping_sub(((((&raw mut (*(mlo_ie)).data)) as *mut u8)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16);
    {
        link = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old }; }
            if !(((link) < (((vdev_count) as i32)))) { break '__kf_loop_2; }
            if (!(!((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize))).is_null())) {
                continue '__kf_loop_2;
            }
            if (((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize))) == ((*(session)).vdev)) {
                lim_mlo_release_vdev_ref((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize)));
                continue '__kf_loop_2;
            }
            if (!(wlan_vdev_mlme_is_mlo_ap((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize))))) {
                lim_mlo_release_vdev_ref((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize)));
                continue '__kf_loop_2;
            }
            link_session = pe_find_session_by_vdev_id(mac_ctx, ((*((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize)))).vdev_objmgr).vdev_id);
            if (!(!(link_session).is_null())) {
                lim_mlo_release_vdev_ref((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize)));
                continue '__kf_loop_2;
            }
            sta_pro = (((((((&raw mut (*(mlo_ie)).sta_profile)) as *mut wlan_mlo_sta_profile)).wrapping_offset((num_sta_pro) as isize))) as *mut wlan_mlo_sta_profile);
            link_ie = (((&raw mut ((*(link_session)).mlo_link_info).link_ie)) as *mut mlo_link_ie);
            tmp_info = (((((((&raw mut (*(sch_info)).partner_info)) as *mut ml_sch_partner_info)).wrapping_offset(({ let __lp = ((&raw mut (*(sch_info)).num_links)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize))) as *mut ml_sch_partner_info);
            (*(tmp_info)).vdev_id = ((wlan_vdev_get_id((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize)))) as u32);
            (*(tmp_info)).beacon_interval = ((((*(link_session)).beaconParams).beaconInterval) as u32);
            sta_pro_present = ((0 as i32)) != 0;
            sta_data = (((&raw mut (*(sta_pro)).data)) as *mut u8);
            sta_len_left = (((514u64)) as u32);
            (*({ let __old = sta_data; let __nv = (__old).wrapping_offset(1); sta_data = __nv; __old })) = (0 as u8);
            (*({ let __old = sta_data; let __nv = (__old).wrapping_offset(1); sta_data = __nv; __old })) = (0 as u8);
            { let __old = sta_data; let __nv = __old.wrapping_offset(((2 as i32)) as isize); sta_data = __nv; __nv };
            { let __old = sta_len_left; let __nv = __old.wrapping_sub((((4 as i32)) as u32)); sta_len_left = __nv; __nv };
            tmp_offset = (((1 as i32)) as u16);
            { let __old = tmp_offset; let __nv = __old.wrapping_add((((1 as i32)) as u16)); tmp_offset = __nv; __nv };
            if (((*(link_ie)).link_csa).present) != 0 {
                sta_len_consumed = (0 as u32);
                dot11f_pack_ie_chan_switch_ann(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_csa)) as *mut sDot11fIEChanSwitchAnn), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                sta_pro_present = ((1 as i32)) != 0;
                (*(tmp_info)).csa_ext_csa_exist = ((1 as i32)) != 0;
            }
            if (((*(link_ie)).link_ecsa).present) != 0 {
                sta_len_consumed = (0 as u32);
                dot11f_pack_ie_ext_chan_switch_ann(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_ecsa)) as *mut sDot11fIEext_chan_switch_ann), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                sta_pro_present = ((1 as i32)) != 0;
                (*(tmp_info)).csa_ext_csa_exist = ((1 as i32)) != 0;
            }
            if (((*(link_ie)).link_quiet).present) != 0 {
                sta_len_consumed = (0 as u32);
                dot11f_pack_ie_quiet(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_quiet)) as *mut sDot11fIEQuiet), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                sta_pro_present = ((1 as i32)) != 0;
            }
            if (((*(link_ie)).link_swt_time).present) != 0 {
                sta_len_consumed = (0 as u32);
                dot11f_pack_ie_max_chan_switch_time(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (*(link_ie)).link_swt_time)) as *mut sDot11fIEmax_chan_switch_time), sta_data, sta_len_left, (((&raw mut (sta_len_consumed))) as *mut u32));
                { let __old = sta_data; let __nv = __old.wrapping_offset((sta_len_consumed) as isize); sta_data = __nv; __nv };
                { let __old = sta_len_left; let __nv = __old.wrapping_sub(sta_len_consumed); sta_len_left = __nv; __nv };
                sta_pro_present = ((1 as i32)) != 0;
            }
            if sta_pro_present {
                (*(sta_pro)).num_data = ((((((((sta_data) as usize as isize).wrapping_sub(((((&raw mut (*(sta_pro)).data)) as *mut u8)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16);
                if (((((*(sta_pro)).num_data) as i32)) > ((257 as i32))) {
                    (*((((&raw mut (*(sta_pro)).data)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((255 as i32)) as u8);
                    status = lim_add_frag_ie_for_sta_profile((((&raw mut (*(sta_pro)).data)) as *mut u8), (((&raw mut (*(sta_pro)).num_data)) as *mut u16));
                    if ((status) != ((0 as u32))) {
                        __qdf_trace_noop((((53 as i32)) as u32), ((b"STA profile flag error\0".as_ptr()) as *const u8));
                        (*(sta_pro)).num_data = (((257 as i32)) as u16);
                    }
                } else {
                    (*((((&raw mut (*(sta_pro)).data)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*(sta_pro)).num_data) as i32)).wrapping_sub((2 as i32)))) as u8);
                }
                {
                    { let __lp = (((((((&raw mut (*(sta_pro)).data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u16))); *__lp = __nv; __nv };
                    { let __lp = (((((((&raw mut (*(sta_pro)).data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((wlan_vdev_get_link_id((*(link_session)).vdev)) as i32)) & ((15 as i32)))) as u16))); *__lp = __nv; __nv };
                }
                { let __old = num_sta_pro; let __nv = (__old).wrapping_add(1); num_sta_pro = __nv; __old };
                { let __old = tmp_offset; let __nv = __old.wrapping_add((((2 as i32)) as u16)); tmp_offset = __nv; __nv };
                (*(tmp_info)).link_info_sta_prof_ofst = tmp_offset;
            }
            lim_mlo_release_vdev_ref((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize)));
        }
    }
    (*(mlo_ie)).num_sta_profile = ((num_sta_pro) as u16);
    return (0 as u32);
}

// source line 12447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_tdls_mgmt_mlo_ie(mut mac_ctx: *mut mac_context, mut session: *mut pe_session) -> u32 {
    let mut mlo_ie: *mut wlan_mlo_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_ie);
    let mut p_ml_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len_remaining: u16 = 0 as u16;
    let mut presence_bitmap: u16 = (0 as u16);
    let mut common_info_length: u8 = (0 as u8);
    if (((!(!(mac_ctx).is_null()))) || ((!(!(session).is_null())))) {
        return (((29 as i32)) as u32);
    }
    mlo_ie = (((&raw mut (*(session)).mlo_ie)) as *mut wlan_mlo_ie);
    p_ml_ie = (((&raw mut (*(mlo_ie)).data)) as *mut u8);
    len_remaining = (((257u64)) as u16);
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (((255 as i32)) as u8);
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (0 as u8);
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (((107 as i32)) as u8);
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    { let __old = common_info_length; let __nv = __old.wrapping_add((((1 as i32)) as u8)); common_info_length = __nv; __nv };
    { let __old = presence_bitmap; let __nv = (__old | ((((((((2 as u64)) as u16)) as i32)) as u16))); presence_bitmap = __nv; __nv };
    { let __old = common_info_length; let __nv = __old.wrapping_add((((1 as i32)) as u8)); common_info_length = __nv; __nv };
    {
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((7 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((3 as i32)) as u16))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((65520 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((presence_bitmap) as i32)) & ((4095 as i32)))) << (((4 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
    }
    { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((2 as i32)) as isize); p_ml_ie = __nv; __nv };
    { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = common_info_length;
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    qdf_mem_copy(((p_ml_ie) as *mut core::ffi::c_void), (((((&raw mut ((*((*((*(session)).vdev)).mlo_dev_ctx)).mld_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((6 as i32)) as isize); p_ml_ie = __nv; __nv };
    { let __old = len_remaining; let __nv = __old.wrapping_sub((((6 as i32)) as u16)); len_remaining = __nv; __nv };
    (*(mlo_ie)).num_data = ((((((((p_ml_ie) as usize as isize).wrapping_sub(((((&raw mut (*(mlo_ie)).data)) as *mut u8)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16);
    return (0 as u32);
}

// source line 12532
#[inline(always)]
unsafe extern "C" fn populate_2link_rnr_info(mut session: *mut pe_session, mut dot11f: *mut sDot11fIEreduced_neighbor_report) {
}

// source line 12538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_mlo_rnr(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut dot11f: *mut sDot11fIEreduced_neighbor_report, mut num_rnr: *mut u16) {
    let mut link: i32 = 0 as i32;
    let mut vdev_count: u16 = 0 as u16;
    let mut wlan_vdev_list: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed::<[*mut wlan_objmgr_vdev; 2]>();
    let mut link_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut rnr_populated: bool = false;
    let mut i: i32 = 0 as i32;
    let mut num: u16 = 0 as u16;
    let mut mac_addr1: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut mac_addr2: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rnr_populated = ((0 as i32)) != 0;
                i = (0 as i32);
                num = (0 as u16);
                lim_get_mlo_vdev_list(session, (((&raw mut (vdev_count))) as *mut u16), (((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev));
                link = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((link) < (((vdev_count) as i32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (!(!((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize))).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if (((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize))) == ((*(session)).vdev)) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (!(wlan_vdev_mlme_is_mlo_ap((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                link_session = pe_find_session_by_vdev_id(mac_ctx, wlan_vdev_get_id((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize))));
                if (!(!(link_session).is_null())) {
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d pe session is not created\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize)))) as i32));
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((((wlan_reg_is_dfs_for_freq((*(mac_ctx)).pdev, (*(link_session)).curr_op_freq)) as i32)) != 0) && (((((((*(mac_ctx)).sap).SapDfsInfo).is_dfs_cac_timer_running) as i32)) != 0)) {
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"skip rnrie populate if cac running\0".as_ptr()) as *const u8));
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                        qdf_mem_copy((((((&raw mut (mac_addr1).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((((*((((&raw mut (*(session)).start_bss_rnr_ie)) as *mut sDot11fIEreduced_neighbor_report)).wrapping_offset((i) as isize))).tbtt_info).tbtt_info_16).bssid)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                        qdf_mem_copy((((((&raw mut (mac_addr2).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(link_session)).self_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                        if ((((((sDot11fIEreduced_neighbor_report::__bf_get_tbtt_info_len((((((((&raw mut (*(session)).start_bss_rnr_ie)) as *mut sDot11fIEreduced_neighbor_report)).wrapping_offset((i) as isize))) as *const sDot11fIEreduced_neighbor_report))) as i32)) == ((16 as i32)))) && ((((qdf_is_macaddr_equal((((((&raw mut (mac_addr1))) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (mac_addr2))) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
                            rnr_populated = ((1 as i32)) != 0;
                            break '__kf_loop_1;
                        }
                    }
                }
                if (((((rnr_populated) as i32)) != 0) && (((((num) as i32)) < ((2 as i32))))) {
                    populate_dot11f_rnr_tbtt_info_16(mac_ctx, session, link_session, (dot11f).wrapping_offset((((((num) as u64)).wrapping_mul((28u64)))) as isize), (((((((&raw mut (*(session)).start_bss_rnr_ie)) as *mut sDot11fIEreduced_neighbor_report)).wrapping_offset((i) as isize))) as *mut sDot11fIEreduced_neighbor_report));
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"mlo vdev id %d populate vdev id %d link id %d op class %d chan num %d in RNR IE\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(session)).vdev)) as i32), ((wlan_vdev_get_id((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize)))) as i32), ((__anon_rec_9b345db34837::__bf_get_link_id((((&raw mut ((*(dot11f)).tbtt_info).tbtt_info_16)) as *const __anon_rec_9b345db34837))) as i32), (((*(dot11f)).op_class) as i32), (((*(dot11f)).channel_num) as i32));
                    { let __old = num; let __nv = (__old).wrapping_add(1); num = __nv; __old };
                    rnr_populated = ((0 as i32)) != 0;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: release_ref
            2 => {
                lim_mlo_release_vdev_ref((*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize)));
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                (*(num_rnr)) = num;
                populate_2link_rnr_info(session, dot11f);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 12626
unsafe extern "C" fn mlo_rnr_get_6g_20mhz_psd(mut mac_ctx: *mut mac_context, mut freq: u32) -> i8 {
    let mut is_psd_pwr: bool = ((0 as i32)) != 0;
    let mut max_reg_eirp_pwr: u16 = (0 as u16);
    let mut max_reg_eirp_psd_pwr: u16 = (0 as u16);
    let mut psd_20mhz: i8 = (0 as i8);
    wlan_reg_get_client_power_for_6ghz_ap((*(mac_ctx)).pdev, (0 as u32), freq, (((&raw mut (is_psd_pwr))) as *mut bool), (((((&raw mut (max_reg_eirp_pwr))) as *mut u16)) as *mut i16), (((((&raw mut (max_reg_eirp_psd_pwr))) as *mut u16)) as *mut i16));
    __qdf_trace_noop((((53 as i32)) as u32), ((b"chan_freq %d, is_psd_pwr %d eirp_pwr %d, eirp_psd_pwr %d\0".as_ptr()) as *const u8), freq, ((is_psd_pwr) as i32), ((max_reg_eirp_pwr) as i32), ((max_reg_eirp_psd_pwr) as i32));
    if is_psd_pwr {
        psd_20mhz = ((((((((max_reg_eirp_psd_pwr) as i8)) as i32)).wrapping_mul((2 as i32)))) as i8);
    } else {
        psd_20mhz = ((((-2i128) as i32)) as i8);
    }
    return psd_20mhz;
}

// source line 12659
unsafe extern "C" fn mlo_rnr_get_non6g_20mhz_psd(mut mac_ctx: *mut mac_context, mut freq: u32, mut phy_chan_width: u32) -> i8 {
    let mut eirp: i16 = (0 as i16);
    let mut psd_20mhz_value: i16 = (0 as i16);
    let mut psd_20mhz: i8 = (0 as i8);
    let mut ch_bw: u16 = (0 as u16);
    eirp = ((wlan_reg_get_channel_reg_power_for_freq((*(mac_ctx)).pdev, freq)) as i16);
    ch_bw = wlan_reg_get_bw_value(phy_chan_width);
    wlan_reg_eirp_2_psd((*(mac_ctx)).pdev, ch_bw, eirp, (((&raw mut (psd_20mhz_value))) as *mut i16));
    psd_20mhz = ((((((((psd_20mhz_value) as i8)) as i32)).wrapping_mul((2 as i32)))) as i8);
    return psd_20mhz;
}

// source line 12684
unsafe extern "C" fn mlo_rnr_get_20mhz_psd(mut mac_ctx: *mut mac_context, mut freq: u32, mut ch_bw: u32) -> i8 {
    if wlan_reg_is_6ghz_chan_freq(((freq) as u16)) {
        return mlo_rnr_get_6g_20mhz_psd(mac_ctx, freq);
    } else {
        return mlo_rnr_get_non6g_20mhz_psd(mac_ctx, freq, ch_bw);
    }
    0 as i8
}

// source line 12695
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_rnr_tbtt_info_16(mut mac_ctx: *mut mac_context, mut pe_session: *mut pe_session, mut rnr_session: *mut pe_session, mut dot11f_out: *mut sDot11fIEreduced_neighbor_report, mut dot11f_in: *mut sDot11fIEreduced_neighbor_report) {
    let mut reg_class: u8 = 0 as u8;
    let mut ch_offset: u8 = 0 as u8;
    (*(dot11f_out)).present = (((1 as i32)) as u8);
    sDot11fIEreduced_neighbor_report::__bf_set_tbtt_type(((dot11f_out) as *mut sDot11fIEreduced_neighbor_report), (0 as u16));
    if (((*(rnr_session)).ch_width) == ((((2 as i32)) as u32))) {
        ch_offset = (((4 as i32)) as u8);
    } else {
        match (((*(rnr_session)).htSecondaryChannelOffset) as i128) {
            3 => '__kf_sw_1: {
                ch_offset = (((3 as i32)) as u8);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                ch_offset = (((1 as i32)) as u8);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                ch_offset = (0 as u8);
                break '__kf_sw_1;
            },
        }
    }
    reg_class = lim_op_class_from_bandwidth(mac_ctx, (((*(rnr_session)).curr_op_freq) as u16), (*(rnr_session)).ch_width, ((ch_offset) as u32));
    (*(dot11f_out)).op_class = reg_class;
    (*(dot11f_out)).channel_num = wlan_reg_freq_to_chan((*(mac_ctx)).pdev, (*(rnr_session)).curr_op_freq);
    sDot11fIEreduced_neighbor_report::__bf_set_filtered_neighbor_ap(((dot11f_out) as *mut sDot11fIEreduced_neighbor_report), sDot11fIEreduced_neighbor_report::__bf_get_filtered_neighbor_ap(((dot11f_in) as *const sDot11fIEreduced_neighbor_report)));
    sDot11fIEreduced_neighbor_report::__bf_set_tbtt_info_count(((dot11f_out) as *mut sDot11fIEreduced_neighbor_report), sDot11fIEreduced_neighbor_report::__bf_get_tbtt_info_count(((dot11f_in) as *const sDot11fIEreduced_neighbor_report)));
    sDot11fIEreduced_neighbor_report::__bf_set_tbtt_info_len(((dot11f_out) as *mut sDot11fIEreduced_neighbor_report), sDot11fIEreduced_neighbor_report::__bf_get_tbtt_info_len(((dot11f_in) as *const sDot11fIEreduced_neighbor_report)));
    (((*(dot11f_out)).tbtt_info).tbtt_info_16).tbtt_offset = (((*(dot11f_in)).tbtt_info).tbtt_info_16).tbtt_offset;
    qdf_mem_copy((((((&raw mut (((*(dot11f_out)).tbtt_info).tbtt_info_16).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(rnr_session)).self_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
    (((*(dot11f_out)).tbtt_info).tbtt_info_16).short_ssid = (((*(dot11f_in)).tbtt_info).tbtt_info_16).short_ssid;
    (((*(dot11f_out)).tbtt_info).tbtt_info_16).bss_params = (((*(dot11f_in)).tbtt_info).tbtt_info_16).bss_params;
    (((*(dot11f_out)).tbtt_info).tbtt_info_16).psd_20mhz = ((mlo_rnr_get_20mhz_psd(mac_ctx, (*(rnr_session)).curr_op_freq, (*(rnr_session)).ch_width)) as u8);
    (((*(dot11f_out)).tbtt_info).tbtt_info_16).mld_id = (0 as u8);
    __anon_rec_9b345db34837::__bf_set_link_id((((&raw mut ((*(dot11f_out)).tbtt_info).tbtt_info_16)) as *mut __anon_rec_9b345db34837), ((wlan_vdev_get_link_id((*(rnr_session)).vdev)) as u16));
    __anon_rec_9b345db34837::__bf_set_bss_param_change_cnt((((&raw mut ((*(dot11f_out)).tbtt_info).tbtt_info_16)) as *mut __anon_rec_9b345db34837), (((((*(rnr_session)).mlo_link_info).link_ie).bss_param_change_cnt) as u16));
}

// source line 12770
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_mlo_caps(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut mlo_ie: *mut wlan_mlo_ie) -> u32 {
    let mut mld_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut common_info_len: u8 = (0 as u8);
    wlan_mlo_ie::__bf_set_type(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    { let __old = common_info_len; let __nv = __old.wrapping_add((((1 as i32)) as u8)); common_info_len = __nv; __nv };
    mld_addr = wlan_vdev_mlme_get_mldaddr((*(session)).vdev);
    qdf_mem_copy((((((&raw mut (*(mlo_ie)).mld_mac_addr)) as *mut [u8; 6])) as *mut core::ffi::c_void), ((mld_addr) as *const core::ffi::c_void), (((6u64)) as u32));
    { let __old = common_info_len; let __nv = __old.wrapping_add((((6 as i32)) as u8)); common_info_len = __nv; __nv };
    wlan_mlo_ie::__bf_set_link_id_info_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_bss_param_change_cnt_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_medium_sync_delay_info_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    if (wlan_vdev_mlme_cap_get((*(session)).vdev, (((1024 as i32)) as u32))) != 0 {
        wlan_mlo_ie::__bf_set_eml_capab_present(((mlo_ie) as *mut wlan_mlo_ie), (((1 as i32)) as u16));
        eml_capabilities::__bf_set_emlmr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), (0 as u16));
        eml_capabilities::__bf_set_emlsr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), (((1 as i32)) as u16));
        { let __old = common_info_len; let __nv = __old.wrapping_add((((2 as i32)) as u8)); common_info_len = __nv; __nv };
    } else {
        wlan_mlo_ie::__bf_set_eml_capab_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    }
    { let __old = common_info_len; let __nv = __old.wrapping_add((((2 as i32)) as u8)); common_info_len = __nv; __nv };
    wlan_mlo_ie::__bf_set_ext_mld_capab_and_op_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_mld_id_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_mld_capab_and_op_present(((mlo_ie) as *mut wlan_mlo_ie), (((1 as i32)) as u16));
    mld_capab_and_op::__bf_set_tid_link_map_supported((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *mut mld_capab_and_op), ((wlan_mlme_get_t2lm_negotiation_supported((*(mac_ctx)).psoc)) as u16));
    wlan_mlo_ie::__bf_set_reserved(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_reserved_1(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    (*(mlo_ie)).common_info_length = common_info_len;
    return (0 as u32);
}

// source line 12812
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sir_convert_mlo_probe_rsp_frame2_struct(mut ml_ie: *mut u8, mut ml_ie_total_len: u32, mut mlo_ie_ptr: *mut sir_multi_link_ie) -> u32 {
    let mut link_id_found: bool = false;
    let mut link_id: u8 = 0 as u8;
    let mut bss_param_change_cnt_found: bool = false;
    let mut bss_param_change_cnt: u8 = 0 as u8;
    let mut mld_mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut sta_prof: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(ml_ie).is_null())) {
        return (((29 as i32)) as u32);
    }
    if (!((ml_ie_total_len) != 0)) {
        return (((29 as i32)) as u32);
    }
    qdf_mem_zero(((((mlo_ie_ptr) as *mut u8)) as *mut core::ffi::c_void), (((1318u64)) as u32));
    util_get_mlie_common_info_len(ml_ie, ((ml_ie_total_len) as u64), (((&raw mut ((*(mlo_ie_ptr)).mlo_ie).common_info_length)) as *mut u8));
    if ((((((*(mlo_ie_ptr)).mlo_ie).common_info_length) as u32)) > (ml_ie_total_len)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: common info length greater than mlie length %u %u\0".as_ptr()) as *const u8), ((b"sir_convert_mlo_probe_rsp_frame2_struct\0".as_ptr()) as *const u8), ((((*(mlo_ie_ptr)).mlo_ie).common_info_length) as i32), ml_ie_total_len);
        return (((4 as i32)) as u32);
    }
    sta_prof = ((ml_ie).wrapping_offset(((5u64)) as isize)).wrapping_offset((((((*(mlo_ie_ptr)).mlo_ie).common_info_length) as i32)) as isize);
    lim_store_mlo_ie_raw_info(ml_ie, sta_prof, ml_ie_total_len, (((&raw mut (*(mlo_ie_ptr)).mlo_ie)) as *mut wlan_mlo_ie));
    util_get_bvmlie_mldmacaddr(ml_ie, ((ml_ie_total_len) as u64), (((&raw mut (mld_mac_addr))) as *mut qdf_mac_addr));
    qdf_mem_copy((((((&raw mut ((*(mlo_ie_ptr)).mlo_ie).mld_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (mld_mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    util_get_bvmlie_primary_linkid(ml_ie, ((ml_ie_total_len) as u64), (((&raw mut (link_id_found))) as *mut bool), (((&raw mut (link_id))) as *mut u8));
    wlan_mlo_ie::__bf_set_link_id_info_present((((&raw mut (*(mlo_ie_ptr)).mlo_ie)) as *mut wlan_mlo_ie), ((link_id_found) as u16));
    ((*(mlo_ie_ptr)).mlo_ie).link_id = link_id;
    util_get_bvmlie_bssparamchangecnt(ml_ie, ((ml_ie_total_len) as u64), (((&raw mut (bss_param_change_cnt_found))) as *mut bool), (((&raw mut (bss_param_change_cnt))) as *mut u8));
    wlan_mlo_ie::__bf_set_bss_param_change_cnt_present((((&raw mut (*(mlo_ie_ptr)).mlo_ie)) as *mut wlan_mlo_ie), ((bss_param_change_cnt_found) as u16));
    ((*(mlo_ie_ptr)).mlo_ie).bss_param_change_count = bss_param_change_cnt;
    (*(mlo_ie_ptr)).mlo_ie_present = ((1 as i32)) != 0;
    return (0 as u32);
}

// source line 12867
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_twt_extended_caps(mut mac_ctx: *mut mac_context, mut pe_session: *mut pe_session, mut dot11f: *mut sDot11fIEExtCap) -> u32 {
    let mut p_ext_cap: *mut s_ext_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut s_ext_cap);
    let mut twt_responder: bool = ((0 as i32)) != 0;
    let mut twt_requestor: bool = ((0 as i32)) != 0;
    if (((((*(pe_session)).opmode) == ((0 as u32)))) && ((!((*(pe_session)).enable_session_twt_support)))) {
        return (0 as u32);
    }
    (*(dot11f)).num_bytes = (((255 as i32)) as u8);
    p_ext_cap = (((((&raw mut (*(dot11f)).bytes)) as *mut u8)) as *mut s_ext_cap);
    (*(dot11f)).present = (((1 as i32)) as u8);
    if (((((*(pe_session)).opmode) == ((0 as u32)))) || ((((*(pe_session)).opmode) == ((((2 as i32)) as u32))))) {
        wlan_twt_get_requestor_cfg((*(mac_ctx)).psoc, (((&raw mut (twt_requestor))) as *mut bool));
        s_ext_cap::__bf_set_twt_requestor_support(((p_ext_cap) as *mut s_ext_cap), (((((((twt_requestor) as i32)) != 0) && ((((twt_get_requestor_flag(mac_ctx)) as i32)) != 0))) as u8));
    }
    if (((((*(pe_session)).opmode) == ((((1 as i32)) as u32)))) || ((((*(pe_session)).opmode) == ((((3 as i32)) as u32))))) {
        wlan_twt_get_responder_cfg((*(mac_ctx)).psoc, (((&raw mut (twt_responder))) as *mut bool));
        if policy_mgr_is_vdev_ll_lt_sap((*(mac_ctx)).psoc, ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as u32)) {
            s_ext_cap::__bf_set_twt_responder_support(((p_ext_cap) as *mut s_ext_cap), ((twt_responder) as u8));
        } else {
            s_ext_cap::__bf_set_twt_responder_support(((p_ext_cap) as *mut s_ext_cap), (((((((twt_responder) as i32)) != 0) && ((((twt_get_responder_flag(mac_ctx)) as i32)) != 0))) as u8));
        }
    }
    (*(dot11f)).num_bytes = lim_compute_ext_cap_ie_length(dot11f);
    if (!(((*(dot11f)).num_bytes) != 0)) {
        (*(dot11f)).present = (0 as u8);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"ext ie length become 0, disable the ext caps\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 12923
unsafe extern "C" fn wlan_fill_single_pmk_ap_cap_from_scan_entry(mut mac_ctx: *mut mac_context, mut bss_desc: *mut bss_description, mut scan_entry: *mut scan_cache_entry) {
    (*(bss_desc)).is_single_pmk = (((((((util_scan_entry_single_pmk((*(mac_ctx)).psoc, scan_entry)) as i32)) != 0) && ((((((*((*(mac_ctx)).mlme_cfg)).lfr).sae_single_pmk_feature_enabled) as i32)) != 0))) as u32);
}

// source line 12940
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_parse_bss_description_ies(mut mac_ctx: *mut mac_context, mut bss_desc: *mut bss_description, mut ie_struct: *mut sDot11fBeaconIEs) -> u32 {
    let mut ie_len: i32 = ((wlan_get_ielen_from_bss_description(bss_desc)) as i32);
    let mut status: u32 = 0 as u32;
    if ((((ie_len) <= ((0 as i32)))) || ((!(!(ie_struct).is_null())))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BSS description has invalid IE : %d\0".as_ptr()) as *const u8), ((b"wlan_parse_bss_description_ies\0".as_ptr()) as *const u8), ie_len);
        return (((16 as i32)) as u32);
    }
    if (((dot11f_unpack_beacon_i_es(((mac_ctx) as *mut core::ffi::c_void), (((((&raw mut (*(bss_desc)).ieFields)) as *mut u32)) as *mut u8), ((ie_len) as u32), ie_struct, ((0 as i32)) != 0)) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Beacon IE parsing failed\0".as_ptr()) as *const u8), ((b"wlan_parse_bss_description_ies\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = lim_strip_and_decode_eht_op((((((&raw mut (*(bss_desc)).ieFields)) as *mut u32)) as *mut u8), ((ie_len) as u16), (((&raw mut (*(ie_struct)).eht_op)) as *mut sDot11fIEeht_op), (*(ie_struct)).VHTOperation, (*(ie_struct)).he_op, (*(ie_struct)).HTInfo);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract eht op\0".as_ptr()) as *const u8), ((b"wlan_parse_bss_description_ies\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = lim_strip_and_decode_eht_cap((((((&raw mut (*(bss_desc)).ieFields)) as *mut u32)) as *mut u8), ((ie_len) as u16), (((&raw mut (*(ie_struct)).eht_cap)) as *mut sDot11fIEeht_cap), (*(ie_struct)).he_cap, (((*(bss_desc)).chan_freq) as u16), ((0 as i32)) != 0);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract eht cap\0".as_ptr()) as *const u8), ((b"wlan_parse_bss_description_ies\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = lim_strip_and_decode_tpe_ie((((((&raw mut (*(bss_desc)).ieFields)) as *mut u32)) as *mut u8), ((ie_len) as u16), (((&raw mut (*(ie_struct)).transmit_power_env)) as *mut sDot11fIEtransmit_power_env), (((&raw mut (*(ie_struct)).num_transmit_power_env)) as *mut u16));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract TPE IE\0".as_ptr()) as *const u8), ((b"wlan_parse_bss_description_ies\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 12990
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_parsed_bss_description_ies(mut mac_ctx: *mut mac_context, mut bss_desc: *mut bss_description, mut ie_struct: *mut *mut sDot11fBeaconIEs) -> u32 {
    let mut status: u32 = 0 as u32;
    if (((!(!(bss_desc).is_null()))) || ((!(!(ie_struct).is_null())))) {
        return (((4 as i32)) as u32);
    }
    (*(ie_struct)) = ((__qdf_mem_malloc((5504u64), ((b"wlan_get_parsed_bss_description_ies\0".as_ptr()) as *const u8), (((12999 as i32)) as u32))) as *mut sDot11fBeaconIEs);
    if (!(!((*(ie_struct))).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = wlan_parse_bss_description_ies(mac_ctx, bss_desc, (*(ie_struct)));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free((((*(ie_struct))) as *mut core::ffi::c_void));
        (*(ie_struct)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fBeaconIEs);
    }
    return status;
}

// source line 13014
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_populate_basic_rates(mut rate_set: *mut sSirMacRateSet, mut is_ofdm_rates: bool, mut is_basic_rates: bool) {
    let mut ofdm_rates: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (((12 as i32)) as u8);
__init[1] = (((18 as i32)) as u8);
__init[2] = (((24 as i32)) as u8);
__init[3] = (((36 as i32)) as u8);
__init[4] = (((48 as i32)) as u8);
__init[5] = (((72 as i32)) as u8);
__init[6] = (((96 as i32)) as u8);
__init[7] = (((108 as i32)) as u8);
__init };
    let mut cck_rates: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (((2 as i32)) as u8);
__init[1] = (((4 as i32)) as u8);
__init[2] = (((11 as i32)) as u8);
__init[3] = (((22 as i32)) as u8);
__init };
    if ((((is_ofdm_rates) as i32)) == ((1 as i32))) {
        core::ptr::write_unaligned(((&raw mut (*(rate_set)).numRates)) as *mut u8, (((8 as i32)) as u8));
        qdf_mem_copy((((((&raw mut (*(rate_set)).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (ofdm_rates))) as *mut u8)) as *const core::ffi::c_void), (((8u64)) as u32));
        if is_basic_rates {
            { let __lp = ((((((&raw mut (*(rate_set)).rate)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u8))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (*(rate_set)).rate)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u8))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (*(rate_set)).rate)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u8))); *__lp = __nv; __nv };
        }
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Default OFDM Rates\0".as_ptr()) as *const u8));
        qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (*(rate_set)).rate)) as *mut u8)) as *mut core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(rate_set)).numRates)) as *const u8)) as i32));
    } else {
        core::ptr::write_unaligned(((&raw mut (*(rate_set)).numRates)) as *mut u8, (((4 as i32)) as u8));
        qdf_mem_copy((((((&raw mut (*(rate_set)).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (cck_rates))) as *mut u8)) as *const core::ffi::c_void), (((4u64)) as u32));
        if is_basic_rates {
            { let __lp = ((((((&raw mut (*(rate_set)).rate)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u8))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (*(rate_set)).rate)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u8))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (*(rate_set)).rate)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u8))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (*(rate_set)).rate)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u8))); *__lp = __nv; __nv };
        }
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Default CCK Rates\0".as_ptr()) as *const u8));
        qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (*(rate_set)).rate)) as *mut u8)) as *mut core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(rate_set)).numRates)) as *const u8)) as i32));
    }
}

// source line 13083
unsafe extern "C" fn wlan_is_aggregate_rate_supported(mut mac_ctx: *mut mac_context, mut rate: u16) -> bool {
    let mut supported: bool = ((0 as i32)) != 0;
    let mut idx: u16 = 0 as u16;
    let mut new_rate: u16 = 0 as u16;
    let mut self_dot11_mode: u32 = ((*((*(mac_ctx)).mlme_cfg)).dot11_mode).dot11_mode;
    new_rate = { let __old = rate; let __nv = (__old & ((((!((128 as i32)))) as u16))); rate = __nv; __nv };
    if ((self_dot11_mode) == ((((2 as i32)) as u32))) {
        match ((((new_rate) as i32)) as i128) {
            12 | 18 | 24 | 36 | 48 | 72 | 96 | 108 => '__kf_sw_1: {
                supported = ((1 as i32)) != 0;
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                supported = ((0 as i32)) != 0;
                break '__kf_sw_1;
            },
        }
    } else {
        if ((self_dot11_mode) == ((((3 as i32)) as u32))) {
            match ((((new_rate) as i32)) as i128) {
                2 | 4 | 11 | 22 => '__kf_sw_2: {
                    supported = ((1 as i32)) != 0;
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    supported = ((0 as i32)) != 0;
                    break '__kf_sw_2;
                },
            }
        } else {
            if (!((((*(mac_ctx)).roam).configParam).ProprietaryRatesEnabled)) {
                match ((((new_rate) as i32)) as i128) {
                    2 | 4 | 11 | 12 | 18 | 22 | 24 | 36 | 48 | 72 | 96 | 108 => '__kf_sw_3: {
                        supported = ((1 as i32)) != 0;
                        break '__kf_sw_3;
                    },
                    _ => '__kf_sw_3: {
                        supported = ((0 as i32)) != 0;
                        break '__kf_sw_3;
                    },
                }
            } else {
                if ((((((((((new_rate) as i32)) == ((2 as i32)))) || (((((new_rate) as i32)) == ((4 as i32)))))) || (((((new_rate) as i32)) == ((11 as i32)))))) || (((((new_rate) as i32)) == ((22 as i32))))) {
                    supported = ((1 as i32)) != 0;
                } else {
                    idx = (((1 as i32)) as u16);
                    match ((((new_rate) as i32)) as i128) {
                        12 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((0 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        18 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((1 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        24 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((2 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        36 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((3 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        40 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((4 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        48 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((5 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        72 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((6 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        80 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((7 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        84 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((8 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        96 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((9 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        108 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((10 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        144 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((11 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        160 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((12 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        168 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((13 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        192 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((14 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        216 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((15 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        240 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((16 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        252 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((17 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        288 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((18 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        320 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((19 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        336 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((20 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        384 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((21 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        432 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((22 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        480 => '__kf_sw_4: {
                            supported = (*((((((((&raw const (g_phy_rates_suppt))) as *mut [bool; 8])).wrapping_offset(((23 as i32)) as isize))) as *const bool)).wrapping_offset((idx) as isize));
                            break '__kf_sw_4;
                        },
                        _ => '__kf_sw_4: {
                            supported = ((0 as i32)) != 0;
                            break '__kf_sw_4;
                        },
                    }
                }
            }
        }
    }
    return supported;
}

// source line 13231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_rates_is_dot11_rate_supported(mut mac_ctx: *mut mac_context, mut rate: u8) -> bool {
    let mut n: u16 = (({ let __old = rate; let __nv = (__old & ((((!((128 as i32)))) as u8))); rate = __nv; __nv }) as u16);
    return wlan_is_aggregate_rate_supported(mac_ctx, n);
}

// source line 13239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_check_rate_bitmap(mut rate: u8, mut rate_bitmap: u16) -> bool {
    let mut n: u16 = (({ let __old = rate; let __nv = (__old & ((((!((128 as i32)))) as u8))); rate = __nv; __nv }) as u16);
    match ((((n) as i32)) as i128) {
        2 => '__kf_sw_1: {
            { let __old = rate_bitmap; let __nv = (__old & ((((1 as i32)) as u16))); rate_bitmap = __nv; __nv };
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            { let __old = rate_bitmap; let __nv = (__old & ((((2 as i32)) as u16))); rate_bitmap = __nv; __nv };
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            { let __old = rate_bitmap; let __nv = (__old & ((((4 as i32)) as u16))); rate_bitmap = __nv; __nv };
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            { let __old = rate_bitmap; let __nv = (__old & ((((8 as i32)) as u16))); rate_bitmap = __nv; __nv };
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            { let __old = rate_bitmap; let __nv = (__old & ((((16 as i32)) as u16))); rate_bitmap = __nv; __nv };
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            { let __old = rate_bitmap; let __nv = (__old & ((((32 as i32)) as u16))); rate_bitmap = __nv; __nv };
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            { let __old = rate_bitmap; let __nv = (__old & ((((64 as i32)) as u16))); rate_bitmap = __nv; __nv };
            break '__kf_sw_1;
        },
        36 => '__kf_sw_1: {
            { let __old = rate_bitmap; let __nv = (__old & ((((128 as i32)) as u16))); rate_bitmap = __nv; __nv };
            break '__kf_sw_1;
        },
        48 => '__kf_sw_1: {
            { let __old = rate_bitmap; let __nv = (__old & ((((256 as i32)) as u16))); rate_bitmap = __nv; __nv };
            break '__kf_sw_1;
        },
        72 => '__kf_sw_1: {
            { let __old = rate_bitmap; let __nv = (__old & ((((512 as i32)) as u16))); rate_bitmap = __nv; __nv };
            break '__kf_sw_1;
        },
        96 => '__kf_sw_1: {
            { let __old = rate_bitmap; let __nv = (__old & ((((1024 as i32)) as u16))); rate_bitmap = __nv; __nv };
            break '__kf_sw_1;
        },
        108 => '__kf_sw_1: {
            { let __old = rate_bitmap; let __nv = (__old & ((((2048 as i32)) as u16))); rate_bitmap = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (!((!((rate_bitmap) != 0))));
}

// source line 13284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_add_rate_bitmap(mut rate: u8, mut rate_bitmap: *mut u16) {
    let mut n: u16 = (({ let __old = rate; let __nv = (__old & ((((!((128 as i32)))) as u8))); rate = __nv; __nv }) as u16);
    match ((((n) as i32)) as i128) {
        2 => '__kf_sw_1: {
            { let __lp = (rate_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            { let __lp = (rate_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            { let __lp = (rate_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            { let __lp = (rate_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            { let __lp = (rate_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            { let __lp = (rate_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            { let __lp = (rate_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        36 => '__kf_sw_1: {
            { let __lp = (rate_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        48 => '__kf_sw_1: {
            { let __lp = (rate_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        72 => '__kf_sw_1: {
            { let __lp = (rate_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        96 => '__kf_sw_1: {
            { let __lp = (rate_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1024 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        108 => '__kf_sw_1: {
            { let __lp = (rate_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2048 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => {}
    }
}

// source line 13328
unsafe extern "C" fn is_ofdm_rates(mut rate: u16) -> bool {
    let mut n: u16 = { let __old = rate; let __nv = (__old & ((((!((128 as i32)))) as u16))); rate = __nv; __nv };
    match ((((n) as i32)) as i128) {
        12 | 18 | 24 | 36 | 48 | 72 | 96 | 108 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ((0 as i32)) != 0;
}

// source line 13349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_rate_set(mut mac: *mut mac_context, mut ie_struct: *mut sDot11fBeaconIEs, mut pe_session: *mut pe_session) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut i: i32 = 0 as i32;
    let mut dst_rate: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rateBitmap: u16 = (0 as u16);
    let mut is_24ghz_freq: bool = false;
    let mut op_rate: *mut sSirMacRateSet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRateSet);
    let mut ext_rate: *mut sSirMacRateSet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacRateSet);
    let mut rate_set: sSirMacRateSet = core::mem::zeroed::<sSirMacRateSet>();
    if (!(!(pe_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pe session is NULL\0".as_ptr()) as *const u8), ((b"wlan_get_rate_set\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    op_rate = (((&raw mut (*(pe_session)).rateSet)) as *mut sSirMacRateSet);
    ext_rate = (((&raw mut (*(pe_session)).extRateSet)) as *mut sSirMacRateSet);
    is_24ghz_freq = wlan_reg_is_24ghz_ch_freq((*(pe_session)).curr_op_freq);
    qdf_mem_zero(((op_rate) as *mut core::ffi::c_void), (((13u64)) as u32));
    qdf_mem_zero(((ext_rate) as *mut core::ffi::c_void), (((13u64)) as u32));
    qdf_mem_zero((((((&raw mut (rate_set))) as *mut sSirMacRateSet)) as *mut core::ffi::c_void), (((13u64)) as u32));
    {
        if (!(!(ie_struct).is_null())) {
        }
    }
    dst_rate = (((&raw mut (*(op_rate)).rate)) as *mut u8);
    if (((*(ie_struct)).SuppRates).present) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((((*(ie_struct)).SuppRates).num_rates) as i32)))) { break '__kf_loop_1; }
                if (((!(is_24ghz_freq))) && ((!(is_ofdm_rates((((*((((&raw mut ((*(ie_struct)).SuppRates).rates)) as *mut u8)).wrapping_offset((i) as isize))) as u16)))))) {
                    continue '__kf_loop_1;
                }
                if (((((wlan_rates_is_dot11_rate_supported(mac, (*((((&raw mut ((*(ie_struct)).SuppRates).rates)) as *mut u8)).wrapping_offset((i) as isize)))) as i32)) != 0) && ((!(wlan_check_rate_bitmap((*((((&raw mut ((*(ie_struct)).SuppRates).rates)) as *mut u8)).wrapping_offset((i) as isize)), rateBitmap))))) {
                    wlan_add_rate_bitmap((*((((&raw mut ((*(ie_struct)).SuppRates).rates)) as *mut u8)).wrapping_offset((i) as isize)), (((&raw mut (rateBitmap))) as *mut u16));
                    (*({ let __old = dst_rate; let __nv = (__old).wrapping_offset(1); dst_rate = __nv; __old })) = (*((((&raw mut ((*(ie_struct)).SuppRates).rates)) as *mut u8)).wrapping_offset((i) as isize));
                    { let __up = ((&raw mut (*(op_rate)).numRates)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old).wrapping_add(1); core::ptr::write_unaligned(__up, __nv); __old };
                }
            }
        }
    }
    if (((*(ie_struct)).ExtSuppRates).present) != 0 {
        dst_rate = (((&raw mut (*(ext_rate)).rate)) as *mut u8);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((((*(ie_struct)).ExtSuppRates).num_rates) as i32)))) { break '__kf_loop_2; }
                if (((((wlan_rates_is_dot11_rate_supported(mac, (*((((&raw mut ((*(ie_struct)).ExtSuppRates).rates)) as *mut u8)).wrapping_offset((i) as isize)))) as i32)) != 0) && ((!(wlan_check_rate_bitmap((*((((&raw mut ((*(ie_struct)).ExtSuppRates).rates)) as *mut u8)).wrapping_offset((i) as isize)), rateBitmap))))) {
                    (*({ let __old = dst_rate; let __nv = (__old).wrapping_offset(1); dst_rate = __nv; __old })) = (*((((&raw mut ((*(ie_struct)).ExtSuppRates).rates)) as *mut u8)).wrapping_offset((i) as isize));
                    { let __up = ((&raw mut (*(ext_rate)).numRates)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old).wrapping_add(1); core::ptr::write_unaligned(__up, __nv); __old };
                }
            }
        }
    }
    if (!((core::ptr::read_unaligned(((&raw mut (*(op_rate)).numRates)) as *const u8)) != 0)) {
        dst_rate = (((&raw mut (*(op_rate)).rate)) as *mut u8);
        wlan_populate_basic_rates((((&raw mut (rate_set))) as *mut sSirMacRateSet), (!(is_24ghz_freq)), ((1 as i32)) != 0);
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((core::ptr::read_unaligned(((&raw mut (rate_set).numRates)) as *const u8)) as i32)))) { break '__kf_loop_3; }
                if (!(wlan_check_rate_bitmap((*((((&raw mut (rate_set).rate)) as *mut u8)).wrapping_offset((i) as isize)), rateBitmap))) {
                    wlan_add_rate_bitmap((*((((&raw mut (rate_set).rate)) as *mut u8)).wrapping_offset((i) as isize)), (((&raw mut (rateBitmap))) as *mut u16));
                    (*({ let __old = dst_rate; let __nv = (__old).wrapping_offset(1); dst_rate = __nv; __old })) = (*((((&raw mut (rate_set).rate)) as *mut u8)).wrapping_offset((i) as isize));
                    { let __up = ((&raw mut (*(op_rate)).numRates)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old).wrapping_add(1); core::ptr::write_unaligned(__up, __nv); __old };
                }
            }
        }
        if (!(is_24ghz_freq)) {
            return (0 as u32);
        }
        wlan_populate_basic_rates((((&raw mut (rate_set))) as *mut sSirMacRateSet), ((1 as i32)) != 0, ((0 as i32)) != 0);
        {
            i = ((core::ptr::read_unaligned(((&raw mut (*(op_rate)).numRates)) as *const u8)) as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((12 as i32)))) { break '__kf_loop_4; }
                if (!(wlan_check_rate_bitmap((*((((&raw mut (rate_set).rate)) as *mut u8)).wrapping_offset((i) as isize)), rateBitmap))) {
                    wlan_add_rate_bitmap((*((((&raw mut (rate_set).rate)) as *mut u8)).wrapping_offset((i) as isize)), (((&raw mut (rateBitmap))) as *mut u16));
                    (*({ let __old = dst_rate; let __nv = (__old).wrapping_offset(1); dst_rate = __nv; __old })) = (*((((&raw mut (rate_set).rate)) as *mut u8)).wrapping_offset((i) as isize));
                    { let __up = ((&raw mut (*(op_rate)).numRates)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old).wrapping_add(1); core::ptr::write_unaligned(__up, __nv); __old };
                }
            }
        }
    }
    if ((((((core::ptr::read_unaligned(((&raw mut (*(op_rate)).numRates)) as *const u8)) as i32)) > ((0 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut (*(ext_rate)).numRates)) as *const u8)) as i32)) > ((0 as i32))))) {
        status = (0 as u32);
    }
    return status;
}

// source line 13458
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_11h_power_constraint(mut mac_ctx: *mut mac_context, mut constraints: *mut sDot11fIEPowerConstraints) -> u32 {
    let mut local_power_constraint: u32 = (0 as u32);
    if (((((((*((*(mac_ctx)).mlme_cfg)).gen).enabled_11h) as i32)) != 0) && (((((*(constraints)).present) as i32)) != 0)) {
        local_power_constraint = (((*(constraints)).localPowerConstraints) as u32);
    }
    return local_power_constraint;
}

// source line 13474
unsafe extern "C" fn wlan_update_bss_with_fils_data(mut mac_ctx: *mut mac_context, mut scan_entry: *mut scan_cache_entry, mut bss_descr: *mut bss_description) {
    let mut ret: i32 = 0 as i32;
    let mut fils_indication: *mut sDot11fIEfils_indication = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fIEfils_indication);
    let mut fils_ind: *mut sir_fils_indication = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_fils_indication);
    if (!(!(((*(scan_entry)).ie_list).fils_indication).is_null())) {
        return;
    }
    fils_indication = ((__qdf_mem_malloc((260u64), ((b"wlan_update_bss_with_fils_data\0".as_ptr()) as *const u8), (((13485 as i32)) as u32))) as *mut sDot11fIEfils_indication);
    if (!(!(fils_indication).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for fils_indication\0".as_ptr()) as *const u8), ((b"wlan_update_bss_with_fils_data\0".as_ptr()) as *const u8));
        return;
    }
    ret = ((dot11f_unpack_ie_fils_indication(((mac_ctx) as *mut core::ffi::c_void), (((*(scan_entry)).ie_list).fils_indication).wrapping_offset(((2 as i32)) as isize), (*((((*(scan_entry)).ie_list).fils_indication).wrapping_offset(((1 as i32)) as isize))), fils_indication, ((0 as i32)) != 0)) as i32);
    if (((ret) & ((268435456 as i32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unpack failed ret: 0x%x\0".as_ptr()) as *const u8), ((b"wlan_update_bss_with_fils_data\0".as_ptr()) as *const u8), ret);
        __qdf_mem_free(((fils_indication) as *mut core::ffi::c_void));
        return;
    }
    fils_ind = ((__qdf_mem_malloc((371u64), ((b"wlan_update_bss_with_fils_data\0".as_ptr()) as *const u8), (((13502 as i32)) as u32))) as *mut sir_fils_indication);
    if (!(!(fils_ind).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for fils_ind\0".as_ptr()) as *const u8), ((b"wlan_update_bss_with_fils_data\0".as_ptr()) as *const u8));
        __qdf_mem_free(((fils_indication) as *mut core::ffi::c_void));
        return;
    }
    update_fils_data(fils_ind, fils_indication);
    if ((((((*(fils_ind)).realm_identifier).realm_cnt) as i32)) > ((7 as i32))) {
        ((*(fils_ind)).realm_identifier).realm_cnt = (((7 as i32)) as u8);
    }
    ((*(bss_descr)).fils_info_element).realm_cnt = ((((*(fils_ind)).realm_identifier).realm_cnt) as u16);
    qdf_mem_copy((((((&raw mut ((*(bss_descr)).fils_info_element).realm)) as *mut [u8; 2])) as *mut core::ffi::c_void), (((((&raw mut ((*(fils_ind)).realm_identifier).realm)) as *mut [u8; 2])) as *const core::ffi::c_void), ((((((((*(bss_descr)).fils_info_element).realm_cnt) as i32)).wrapping_mul((2 as i32)))) as u32));
    __qdf_trace_noop((((53 as i32)) as u32), ((b"FILS: bssid:%pMis_present:%d cache_id[0x%x%x]\0".as_ptr()) as *const u8), (((&raw mut (*(bss_descr)).bssId)) as *mut u8), ((((*(fils_ind)).cache_identifier).is_present) as i32), (((*((((&raw mut ((*(fils_ind)).cache_identifier).identifier)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut ((*(fils_ind)).cache_identifier).identifier)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32));
    if ((*(fils_ind)).cache_identifier).is_present {
        ((*(bss_descr)).fils_info_element).is_cache_id_present = ((1 as i32)) != 0;
        qdf_mem_copy((((((&raw mut ((*(bss_descr)).fils_info_element).cache_id)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(fils_ind)).cache_identifier).identifier)) as *mut u8)) as *const core::ffi::c_void), (((2 as i32)) as u32));
    }
    if ((*(fils_ind)).is_fils_sk_auth_supported) != 0 {
        ((*(bss_descr)).fils_info_element).is_fils_sk_supported = ((1 as i32)) != 0;
    }
    __qdf_mem_free(((fils_ind) as *mut core::ffi::c_void));
    __qdf_mem_free(((fils_indication) as *mut core::ffi::c_void));
}

// source line 13542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_fill_bss_desc_from_scan_entry(mut mac_ctx: *mut mac_context, mut bss_desc: *mut bss_description, mut scan_entry: *mut scan_cache_entry) -> u32 {
    let mut ie_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ie_len: u32 = 0 as u32;
    let mut hdr: *mut sSirMacMgmtHdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacMgmtHdr);
    let mut bcn_ies: *mut sDot11fBeaconIEs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fBeaconIEs);
    let mut status: u32 = 0 as u32;
    hdr = ((((*(scan_entry)).raw_frame).ptr) as *mut sSirMacMgmtHdr);
    ie_len = ((util_scan_entry_ie_len(scan_entry)) as u32);
    ie_ptr = util_scan_entry_ie_data(scan_entry);
    (*(bss_desc)).length = (((((102 as u64)).wrapping_add(((ie_len) as u64)))) as u16);
    qdf_mem_copy((((((&raw mut (*(bss_desc)).bssId)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(scan_entry)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(bss_desc)).timeStamp)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*(scan_entry)).tsf_info).data)) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u32));
    (*(bss_desc)).beaconInterval = (*(scan_entry)).bcn_int;
    (*(bss_desc)).capabilityInfo = wlan_capability::__fld_get_value((((&raw mut (*(scan_entry)).cap_info)) as *const wlan_capability));
    if (((((wlan_reg_is_5ghz_ch_freq(((*(scan_entry)).channel).chan_freq)) as i32)) != 0) || ((((wlan_reg_is_6ghz_chan_freq(((((*(scan_entry)).channel).chan_freq) as u16))) as i32)) != 0)) {
        (*(bss_desc)).nwType = (0 as u32);
    } else {
        if (((*(scan_entry)).phy_mode) == ((((2 as i32)) as u32))) {
            (*(bss_desc)).nwType = (((1 as i32)) as u32);
        } else {
            (*(bss_desc)).nwType = (((2 as i32)) as u32);
        }
    }
    (*(bss_desc)).rssi = (*(scan_entry)).rssi_raw;
    (*(bss_desc)).rssi_raw = (*(scan_entry)).rssi_raw;
    (*(bss_desc)).chan_freq = ((*(scan_entry)).channel).chan_freq;
    (*((((&raw mut (*(bss_desc)).startTSF)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (((*(mac_ctx)).rrm).rrmPEContext).startTSF)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (*(bss_desc)).startTSF)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (((*(mac_ctx)).rrm).rrmPEContext).startTSF)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    (*(bss_desc)).parentTSF = (*(scan_entry)).rrm_parent_tsf;
    (*(bss_desc)).fProbeRsp = (((((((*(scan_entry)).frm_subtype) as i32)) == ((80 as i32)))) as u8);
    (*(bss_desc)).adaptive_11r_ap = (((*(scan_entry)).adaptive_11r_ap) as u32);
    (*(bss_desc)).is_ml_ap = (((if !(util_scan_entry_bv_ml_ie(scan_entry)).is_null() { (1 as i32) } else { (0 as i32) })) as u32);
    (*(bss_desc)).mbo_oce_enabled_ap = (((if !(util_scan_entry_mbo_oce(scan_entry)).is_null() { (1 as i32) } else { (0 as i32) })) as u32);
    wlan_fill_single_pmk_ap_cap_from_scan_entry(mac_ctx, bss_desc, scan_entry);
    qdf_mem_copy((((((&raw mut (*(bss_desc)).mbssid_info)) as *mut scan_mbssid_info)) as *mut core::ffi::c_void), (((((&raw mut (*(scan_entry)).mbssid_info)) as *mut scan_mbssid_info)) as *const core::ffi::c_void), (((18u64)) as u32));
    qdf_mem_copy((((((((&raw mut (*(bss_desc)).ieFields)) as *mut [u32; 0])) as *mut u8)) as *mut core::ffi::c_void), ((ie_ptr) as *const core::ffi::c_void), ie_len);
    status = wlan_get_parsed_bss_description_ies(mac_ctx, bss_desc, (((&raw mut (bcn_ies))) as *mut *mut sDot11fBeaconIEs));
    if (((0 as u32)) != (status)) {
        return status;
    }
    if (((*(bcn_ies)).MobilityDomain).present) != 0 {
        (*(bss_desc)).mdiePresent = (((1 as i32)) as u8);
        qdf_mem_copy((((((((((&raw mut (*(bss_desc)).mdie)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut ((*(bcn_ies)).MobilityDomain).MDID)) as *mut u16)) as *mut u8)) as *const core::ffi::c_void), (((2u64)) as u32));
        (*((((&raw mut (*(bss_desc)).mdie)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((sDot11fIEMobilityDomain::__bf_get_overDSCap((((&raw mut (*(bcn_ies)).MobilityDomain)) as *const sDot11fIEMobilityDomain))) as i32)) | (((((sDot11fIEMobilityDomain::__bf_get_resourceReqCap((((&raw mut (*(bcn_ies)).MobilityDomain)) as *const sDot11fIEMobilityDomain))) as i32)) << (((1 as i32)) as u32))))) as u8);
    }
    wlan_update_bss_with_fils_data(mac_ctx, scan_entry, bss_desc);
    __qdf_mem_free(((bcn_ies) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 13627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_ielen_from_bss_description(mut bss_desc: *mut bss_description) -> u16 {
    let mut ielen: u16 = 0 as u16;
    let mut ieFields_offset: u16 = 0 as u16;
    ieFields_offset = (((104 as u64)) as u16);
    if (!(!(bss_desc).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Bss_desc is NULL\0".as_ptr()) as *const u8), ((b"wlan_get_ielen_from_bss_description\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (0 as u16);
    }
    if (((((*(bss_desc)).length) as u64)) <= (((((ieFields_offset) as u64)).wrapping_sub((2u64))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid bss_desc len:%d ie_fields_offset:%d\0".as_ptr()) as *const u8), ((b"wlan_get_ielen_from_bss_description\0".as_ptr()) as *const u8), (((*(bss_desc)).length) as i32), ((ieFields_offset) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (0 as u16);
    }
    ielen = (((((((((*(bss_desc)).length) as u64)).wrapping_add((2u64)))).wrapping_sub(((ieFields_offset) as u64)))) as u16);
    return ielen;
}

// source line 13663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_btm_extended_caps(mut mac_ctx: *mut mac_context, mut pe_session: *mut pe_session, mut dot11f: *mut sDot11fIEExtCap) -> u32 {
    let mut p_ext_cap: *mut s_ext_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut s_ext_cap);
    let mut status: u32 = 0 as u32;
    let mut is_disable_btm: bool = false;
    let mut temp: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    '__lbl_compute_len: {
        (*(dot11f)).num_bytes = (((255 as i32)) as u8);
        p_ext_cap = (((((&raw mut (*(dot11f)).bytes)) as *mut u8)) as *mut s_ext_cap);
        (*(dot11f)).present = (((1 as i32)) as u8);
        status = cm_akm_roam_allowed((*(mac_ctx)).psoc, (*(pe_session)).vdev);
        if (((0 as u32)) != (status)) {
            s_ext_cap::__bf_set_bss_transition(((p_ext_cap) as *mut s_ext_cap), (0 as u8));
            __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev:%d, Disable btm for roaming not suppprted\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as i32));
        }
        wlan_cm_roam_cfg_get_value((*(mac_ctx)).psoc, pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session)), (((31 as i32)) as u32), (((&raw mut (temp))) as *mut cm_roam_values_copy));
        is_disable_btm = (temp).bool_value;
        if is_disable_btm {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev:%d, Disable BTM as BTM roam disabled by user\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as i32));
            s_ext_cap::__bf_set_bss_transition(((p_ext_cap) as *mut s_ext_cap), (0 as u8));
        }
        if (!(!((*(pe_session)).lim_join_req).is_null())) {
            break '__lbl_compute_len;
        }
        if (((((((((s_ext_cap::__bf_get_bss_transition(((p_ext_cap) as *const s_ext_cap))) as i32)) != 0) && ((!(cm_is_open_mode((*(pe_session)).vdev)))))) && ((((*((*(pe_session)).lim_join_req)).bssDescription).mbo_oce_enabled_ap) != 0))) && ((!((pe_session::__bf_get_limRmfEnabled(((pe_session) as *const pe_session))) != 0)))) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev:%d, Disable BTM as MBO AP doesn't support PMF\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((pe_session) as *const pe_session))) as i32));
            s_ext_cap::__bf_set_bss_transition(((p_ext_cap) as *mut s_ext_cap), (0 as u8));
        }
    } // label: compute_len
    (*(dot11f)).num_bytes = lim_compute_ext_cap_ie_length(dot11f);
    if (!(((*(dot11f)).num_bytes) != 0)) {
        (*(dot11f)).present = (0 as u8);
        __qdf_trace_noop((((53 as i32)) as u32), ((b"ext ie length become 0, disable the ext caps\0".as_ptr()) as *const u8));
    }
    wlan_cm_set_assoc_btm_cap((*(pe_session)).vdev, (s_ext_cap::__bf_get_bss_transition(((p_ext_cap) as *const s_ext_cap))) != 0);
    return (0 as u32);
    0 as u32
}

// source line 13721
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_reg_connectivity(mut mac_ctx: *mut mac_context, mut dot11f: *mut sDot11fIEreg_connect) -> u32 {
    (*(dot11f)).present = (((1 as i32)) as u8);
    if (((((0 as u32)) == (wlan_reg_check_if_6g_pwr_type_supp_for_chan((*(mac_ctx)).pdev, (((2 as i32)) as u32), (((43 as i32)) as u32))))) || ((((0 as u32)) == (wlan_reg_check_if_6g_pwr_type_supp_for_chan((*(mac_ctx)).pdev, (0 as u32), (((43 as i32)) as u32)))))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Indoor AP connectivity is valid\0".as_ptr()) as *const u8));
        sDot11fIEreg_connect::__bf_set_indoor_ap_valid(((dot11f) as *mut sDot11fIEreg_connect), (((1 as i32)) as u8));
        sDot11fIEreg_connect::__bf_set_indoor_ap_support(((dot11f) as *mut sDot11fIEreg_connect), (((1 as i32)) as u8));
    }
    if (((((0 as u32)) == (wlan_reg_check_if_6g_pwr_type_supp_for_chan((*(mac_ctx)).pdev, (((2 as i32)) as u32), (((43 as i32)) as u32))))) || ((((0 as u32)) == (wlan_reg_check_if_6g_pwr_type_supp_for_chan((*(mac_ctx)).pdev, (((1 as i32)) as u32), (((43 as i32)) as u32)))))) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"SP AP connectivity is valid\0".as_ptr()) as *const u8));
        sDot11fIEreg_connect::__bf_set_sp_ap_valid(((dot11f) as *mut sDot11fIEreg_connect), (((1 as i32)) as u8));
        sDot11fIEreg_connect::__bf_set_sp_ap_support(((dot11f) as *mut sDot11fIEreg_connect), (((1 as i32)) as u8));
    }
    return (0 as u32);
}

// source line 13760
unsafe extern "C" fn populate_dot11f_mlo_partner_sta_cap(mut mac: *mut mac_context, mut pDot11f: *mut sDot11fFfCapabilities) -> u32 {
    let mut cap: u16 = (0 as u16);
    let mut val: u32 = (0 as u32);
    let mut pcap_info: *mut sSirMacCapabilityInfo = (((((&raw mut (cap))) as *mut u16)) as *mut sSirMacCapabilityInfo);
    sSirMacCapabilityInfo::__bf_set_ess(((pcap_info) as *mut sSirMacCapabilityInfo), (((1 as i32)) as u16));
    if ((*((*(mac)).mlme_cfg)).wep_params).is_privacy_enabled {
        sSirMacCapabilityInfo::__bf_set_privacy(((pcap_info) as *mut sSirMacCapabilityInfo), (((1 as i32)) as u16));
    }
    if ((*((*(mac)).mlme_cfg)).ht_caps).short_preamble {
        sSirMacCapabilityInfo::__bf_set_shortPreamble(((pcap_info) as *mut sSirMacCapabilityInfo), ((((*((*(mac)).mlme_cfg)).ht_caps).short_preamble) as u16));
    }
    sSirMacCapabilityInfo::__bf_set_criticalUpdateFlag(((pcap_info) as *mut sSirMacCapabilityInfo), (0 as u16));
    sSirMacCapabilityInfo::__bf_set_channelAgility(((pcap_info) as *mut sSirMacCapabilityInfo), (0 as u16));
    if ((*((*(mac)).mlme_cfg)).feature_flags).enable_short_slot_time_11g {
        sSirMacCapabilityInfo::__bf_set_shortSlotTime(((pcap_info) as *mut sSirMacCapabilityInfo), (((1 as i32)) as u16));
    }
    if ((*((*(mac)).mlme_cfg)).gen).enabled_11h {
        sSirMacCapabilityInfo::__bf_set_spectrumMgt(((pcap_info) as *mut sSirMacCapabilityInfo), (((1 as i32)) as u16));
    }
    if ((*((*(mac)).mlme_cfg)).wmm_params).qos_enabled {
        sSirMacCapabilityInfo::__bf_set_qos(((pcap_info) as *mut sSirMacCapabilityInfo), (((1 as i32)) as u16));
    }
    if ((*((*(mac)).mlme_cfg)).roam_scoring).apsd_enabled {
        sSirMacCapabilityInfo::__bf_set_apsd(((pcap_info) as *mut sSirMacCapabilityInfo), (((1 as i32)) as u16));
    }
    sSirMacCapabilityInfo::__bf_set_rrm(((pcap_info) as *mut sSirMacCapabilityInfo), (((((*(mac)).rrm).rrmConfig).rrm_enabled) as u16));
    val = ((*((*(mac)).mlme_cfg)).feature_flags).enable_block_ack;
    sSirMacCapabilityInfo::__bf_set_delayedBA(((pcap_info) as *mut sSirMacCapabilityInfo), ((((val) & ((((1 as i32)) as u32)))) as u16));
    sSirMacCapabilityInfo::__bf_set_immediateBA(((pcap_info) as *mut sSirMacCapabilityInfo), ((((((val) >> (((1 as i32)) as u32))) & ((((1 as i32)) as u32)))) as u16));
    swap_bit_field16(cap, ((pDot11f) as *mut u16));
    return (0 as u32);
}

// source line 13816
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_auth_mlo_ie(mut mac_ctx: *mut mac_context, mut pe_session: *mut pe_session, mut mlo_ie: *mut wlan_mlo_ie) -> u32 {
    let mut mld_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut p_ml_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len_remaining: u16 = 0 as u16;
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Populate Auth MLO IEs\0".as_ptr()) as *const u8));
    wlan_mlo_ie::__bf_set_type(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    (*(mlo_ie)).common_info_length = (((1 as i32)) as u8);
    mld_addr = ((wlan_vdev_mlme_get_mldaddr((*(pe_session)).vdev)) as *mut qdf_mac_addr);
    qdf_mem_copy((((((&raw mut (*(mlo_ie)).mld_mac_addr)) as *mut [u8; 6])) as *mut core::ffi::c_void), ((mld_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    { let __lp = ((&raw mut (*(mlo_ie)).common_info_length)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((6 as i32)) as u8)); *__lp = __nv; __nv };
    __qdf_trace_noop((((53 as i32)) as u32), ((b"MLD mac addr: %pM\0".as_ptr()) as *const u8), (((&raw mut (*(mld_addr)).bytes)) as *mut u8));
    wlan_mlo_ie::__bf_set_link_id_info_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_bss_param_change_cnt_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_medium_sync_delay_info_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_eml_capab_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_mld_capab_and_op_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_mld_id_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_ext_mld_capab_and_op_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    p_ml_ie = (((&raw mut (*(mlo_ie)).data)) as *mut u8);
    len_remaining = (((257u64)) as u16);
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (((255 as i32)) as u8);
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (0 as u8);
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (((107 as i32)) as u8);
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    {
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((7 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((wlan_mlo_ie::__bf_get_type(((mlo_ie) as *const wlan_mlo_ie))) as i32)) & ((7 as i32)))) as u16))); *__lp = __nv; __nv };
    }
    { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((2 as i32)) as isize); p_ml_ie = __nv; __nv };
    { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (*(mlo_ie)).common_info_length;
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    qdf_mem_copy(((p_ml_ie) as *mut core::ffi::c_void), (((((&raw mut (*(mlo_ie)).mld_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((6 as i32)) as isize); p_ml_ie = __nv; __nv };
    { let __old = len_remaining; let __nv = __old.wrapping_sub((((6 as i32)) as u16)); len_remaining = __nv; __nv };
    (*(mlo_ie)).num_data = ((((((((p_ml_ie) as usize as isize).wrapping_sub(((((&raw mut (*(mlo_ie)).data)) as *mut u8)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16);
    return (0 as u32);
}

// source line 13873
#[inline(always)]
unsafe extern "C" fn populate_dot11f_use_reporting_bss_ext_cap(mut reporting_ext_cap: *mut sDot11fIEExtCap, mut reported_ext_cap: *mut sDot11fIEExtCap) {
    let mut reporting_caps: *mut s_ext_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut s_ext_cap);
    let mut reported_caps: *mut s_ext_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut s_ext_cap);
    reporting_caps = (((((((((&raw mut (*(reporting_ext_cap)).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut s_ext_cap);
    reported_caps = (((((((((&raw mut (*(reported_ext_cap)).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut s_ext_cap);
    if ((((s_ext_cap::__bf_get_scs(((reported_caps) as *const s_ext_cap))) as i32)) != (((s_ext_cap::__bf_get_scs(((reporting_caps) as *const s_ext_cap))) as i32))) {
        s_ext_cap::__bf_set_scs(((reported_caps) as *mut s_ext_cap), s_ext_cap::__bf_get_scs(((reporting_caps) as *const s_ext_cap)));
    }
}

// source line 13885
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_assoc_req_mlo_ie(mut mac_ctx: *mut mac_context, mut pe_session: *mut pe_session, mut frm: *mut sDot11fAssocRequest) -> u32 {
    let mut link: u8 = 0 as u8;
    let mut num_sta_prof: u8 = (0 as u8);
    let mut total_sta_prof: u8 = 0 as u8;
    let mut mlo_ie: *mut wlan_mlo_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_ie);
    let mut sta_prof: *mut wlan_mlo_sta_profile = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta_profile);
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut partner_info: *mut mlo_partner_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_partner_info);
    let mut mld_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut b_rates: sSirMacRateSet = core::mem::zeroed::<sSirMacRateSet>();
    let mut e_rates: sSirMacRateSet = core::mem::zeroed::<sSirMacRateSet>();
    let mut non_inher_len: u8 = 0 as u8;
    let mut non_inher_ie_lists: [u8; 255] = core::mem::zeroed::<[u8; 255]>();
    let mut non_inher_ext_len: u8 = 0 as u8;
    let mut non_inher_ext_ie_lists: [u8; 255] = core::mem::zeroed::<[u8; 255]>();
    let mut chan_freq: u32 = (0 as u32);
    let mut chan: u8 = 0 as u8;
    let mut op_class: u8 = 0 as u8;
    let mut p_sta_prof: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut p_ml_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len_consumed: u32 = 0 as u32;
    let mut len_remaining: u16 = 0 as u16;
    let mut len: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut sta_prof_non_inherit: sDot11fIEnon_inheritance = core::mem::zeroed::<sDot11fIEnon_inheritance>();
    let mut mlo_cap: sDot11fFfCapabilities = core::mem::zeroed::<sDot11fFfCapabilities>();
    let mut ht_caps: sDot11fIEHTCaps = core::mem::zeroed::<sDot11fIEHTCaps>();
    let mut vht_caps: sDot11fIEVHTCaps = core::mem::zeroed::<sDot11fIEVHTCaps>();
    let mut ext_cap: sDot11fIEExtCap = core::mem::zeroed::<sDot11fIEExtCap>();
    let mut he_caps: sDot11fIEhe_cap = core::mem::zeroed::<sDot11fIEhe_cap>();
    let mut he_6ghz_band_cap: sDot11fIEhe_6ghz_band_cap = core::mem::zeroed::<sDot11fIEhe_6ghz_band_cap>();
    let mut eht_caps: sDot11fIEeht_cap = core::mem::zeroed::<sDot11fIEeht_cap>();
    let mut supp_rates: sDot11fIESuppRates = core::mem::zeroed::<sDot11fIESuppRates>();
    let mut ext_supp_rates: sDot11fIEExtSuppRates = core::mem::zeroed::<sDot11fIEExtSuppRates>();
    let mut eml_cap: wlan_mlo_eml_cap = { let mut __init: wlan_mlo_eml_cap = core::mem::zeroed();
wlan_mlo_eml_cap::__bf_set_emlsr_supp(&raw mut __init, (0 as u16));
__init };
    let mut presence_bitmap: u16 = (0 as u16);
    let mut is_2g: bool = false;
    let mut cb_mode: u8 = 0 as u8;
    let mut eht_cap_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sta_prof_he_ie: bool = ((0 as i32)) != 0;
    if (((((!(!(mac_ctx).is_null()))) || ((!(!(pe_session).is_null()))))) || ((!(!(frm).is_null())))) {
        return (((29 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc((*(pe_session)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc\0".as_ptr()) as *const u8), ((b"populate_dot11f_assoc_req_mlo_ie\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"Populate Assoc req MLO IEs\0".as_ptr()) as *const u8));
    mlo_ie = (((&raw mut (*(pe_session)).mlo_ie)) as *mut wlan_mlo_ie);
    wlan_mlo_ie::__bf_set_type(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    (*(mlo_ie)).common_info_length = (((1 as i32)) as u8);
    mld_addr = ((wlan_vdev_mlme_get_mldaddr((*(pe_session)).vdev)) as *mut qdf_mac_addr);
    qdf_mem_copy((((((&raw mut (*(mlo_ie)).mld_mac_addr)) as *mut [u8; 6])) as *mut core::ffi::c_void), ((mld_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    { let __lp = ((&raw mut (*(mlo_ie)).common_info_length)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((6 as i32)) as u8)); *__lp = __nv; __nv };
    wlan_mlo_ie::__bf_set_link_id_info_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_bss_param_change_cnt_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_medium_sync_delay_info_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_eml_capab_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_mld_capab_and_op_present(((mlo_ie) as *mut wlan_mlo_ie), (((1 as i32)) as u16));
    wlan_mlo_ie::__bf_set_mld_id_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_ext_mld_capab_and_op_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    if (!(!((*(pe_session)).lim_join_req).is_null())) {
        return (((16 as i32)) as u32);
    }
    partner_info = (((&raw mut (*((*(pe_session)).lim_join_req)).partner_info)) as *mut mlo_partner_info);
    if (wlan_mlo_ie::__bf_get_mld_capab_and_op_present(((mlo_ie) as *const wlan_mlo_ie))) != 0 {
        { let __old = presence_bitmap; let __nv = (__old | ((((((((16 as u64)) as u16)) as i32)) as u16))); presence_bitmap = __nv; __nv };
        { let __lp = ((&raw mut (*(mlo_ie)).common_info_length)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((2 as i32)) as u8)); *__lp = __nv; __nv };
        mld_capab_and_op::__bf_set_max_simultaneous_link_num((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *mut mld_capab_and_op), (((if (((((*(partner_info)).num_partner_links) as i32)) < (((wlan_mlme_get_sta_mlo_simultaneous_links(psoc)) as i32))) { (((*(partner_info)).num_partner_links) as i32) } else { ((wlan_mlme_get_sta_mlo_simultaneous_links(psoc)) as i32) })) as u16));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"max_simultaneous_link_num %d\0".as_ptr()) as *const u8), ((mld_capab_and_op::__bf_get_max_simultaneous_link_num((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *const mld_capab_and_op))) as i32));
        mld_capab_and_op::__bf_set_srs_support((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *mut mld_capab_and_op), (0 as u16));
        mld_capab_and_op::__bf_set_tid_link_map_supported((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *mut mld_capab_and_op), ((wlan_mlme_get_t2lm_negotiation_supported((*(mac_ctx)).psoc)) as u16));
        mld_capab_and_op::__bf_set_str_freq_separation((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *mut mld_capab_and_op), (0 as u16));
        mld_capab_and_op::__bf_set_aar_support((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *mut mld_capab_and_op), (0 as u16));
    }
    if (wlan_vdev_mlme_cap_get((*(pe_session)).vdev, (((1024 as i32)) as u32))) != 0 {
        wlan_mlme_get_eml_params(psoc, (((&raw mut (eml_cap))) as *mut wlan_mlo_eml_cap));
        wlan_mlo_ie::__bf_set_eml_capab_present(((mlo_ie) as *mut wlan_mlo_ie), (((1 as i32)) as u16));
        { let __old = presence_bitmap; let __nv = (__old | ((((((((8 as u64)) as u16)) as i32)) as u16))); presence_bitmap = __nv; __nv };
        { let __lp = ((&raw mut (*(mlo_ie)).common_info_length)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((2 as i32)) as u8)); *__lp = __nv; __nv };
        eml_capabilities::__bf_set_emlsr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), wlan_mlo_eml_cap::__bf_get_emlsr_supp((((&raw mut (eml_cap))) as *const wlan_mlo_eml_cap)));
        eml_capabilities::__bf_set_emlmr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), wlan_mlo_eml_cap::__bf_get_emlmr_supp((((&raw mut (eml_cap))) as *const wlan_mlo_eml_cap)));
        eml_capabilities::__bf_set_transition_timeout((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), (0 as u16));
        eml_capabilities::__bf_set_emlsr_padding_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), wlan_mlo_eml_cap::__bf_get_emlsr_pad_delay((((&raw mut (eml_cap))) as *const wlan_mlo_eml_cap)));
        eml_capabilities::__bf_set_emlsr_transition_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), wlan_mlo_eml_cap::__bf_get_emlsr_trans_delay((((&raw mut (eml_cap))) as *const wlan_mlo_eml_cap)));
    }
    p_ml_ie = (((&raw mut (*(mlo_ie)).data)) as *mut u8);
    len_remaining = (((257u64)) as u16);
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (((255 as i32)) as u8);
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (0 as u8);
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (((107 as i32)) as u8);
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    {
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((7 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((wlan_mlo_ie::__bf_get_type(((mlo_ie) as *const wlan_mlo_ie))) as i32)) & ((7 as i32)))) as u16))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((65520 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((presence_bitmap) as i32)) & ((4095 as i32)))) << (((4 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
    }
    { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((2 as i32)) as isize); p_ml_ie = __nv; __nv };
    { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (*(mlo_ie)).common_info_length;
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    qdf_mem_copy(((p_ml_ie) as *mut core::ffi::c_void), ((mld_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((6 as i32)) as isize); p_ml_ie = __nv; __nv };
    { let __old = len_remaining; let __nv = __old.wrapping_sub((((6 as i32)) as u16)); len_remaining = __nv; __nv };
    if (wlan_mlo_ie::__bf_get_eml_capab_present(((mlo_ie) as *const wlan_mlo_ie))) != 0 {
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((eml_capabilities::__bf_get_emlsr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((1 as i32)))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((14 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_emlsr_padding_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((7 as i32)))) << (((1 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((112 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_emlsr_transition_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((7 as i32)))) << (((4 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((128 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_emlmr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((1 as i32)))) << (((7 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((1792 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_emlmr_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((7 as i32)))) << (((8 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((30720 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_transition_timeout((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((15 as i32)))) << (((11 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
        { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((2 as i32)) as isize); p_ml_ie = __nv; __nv };
        { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
    }
    __qdf_trace_noop((((53 as i32)) as u32), ((b"EMLSR support: %d, padding delay: %d, transition delay: %d\0".as_ptr()) as *const u8), ((eml_capabilities::__bf_get_emlsr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32), ((eml_capabilities::__bf_get_emlsr_padding_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32), ((eml_capabilities::__bf_get_emlsr_transition_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32));
    if (wlan_mlo_ie::__bf_get_mld_capab_and_op_present(((mlo_ie) as *const wlan_mlo_ie))) != 0 {
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((mld_capab_and_op::__bf_get_max_simultaneous_link_num((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *const mld_capab_and_op))) as i32)) & ((15 as i32)))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((96 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((mld_capab_and_op::__bf_get_tid_link_map_supported((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *const mld_capab_and_op))) as i32)) & ((3 as i32)))) << (((5 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
        { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((2 as i32)) as isize); p_ml_ie = __nv; __nv };
        { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
    }
    (*(mlo_ie)).num_data = ((((((((p_ml_ie) as usize as isize).wrapping_sub(((((&raw mut (*(mlo_ie)).data)) as *mut u8)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16);
    total_sta_prof = (*(partner_info)).num_partner_links;
    mlo_dev_ctx = (*((*(pe_session)).vdev)).mlo_dev_ctx;
    if (!(!(mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_dev_ctx is null\0".as_ptr()) as *const u8), ((b"populate_dot11f_assoc_req_mlo_ie\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    {
        link = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old }; }
            if !(((((((link) as i32)) < (((total_sta_prof) as i32)))) && (((((total_sta_prof) as i32)) != (((num_sta_prof) as i32)))))) { break '__kf_loop_1; }
            let mut ml_link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
            if (!(((*(partner_info)).num_partner_links) != 0)) {
                continue '__kf_loop_1;
            }
            sta_prof = (((((((&raw mut (*(mlo_ie)).sta_profile)) as *mut wlan_mlo_sta_profile)).wrapping_offset((num_sta_prof) as isize))) as *mut wlan_mlo_sta_profile);
            link_info = (((((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((link) as isize))) as *mut mlo_link_info);
            p_sta_prof = (((&raw mut (*(sta_prof)).data)) as *mut u8);
            len_remaining = (((514u64)) as u16);
            ml_link_info = mlo_mgr_get_ap_link_by_link_id((*((*(pe_session)).vdev)).mlo_dev_ctx, (((*(link_info)).link_id) as i32));
            if (!(!(ml_link_info).is_null())) {
                continue '__kf_loop_1;
            }
            (*({ let __old = p_sta_prof; let __nv = (__old).wrapping_offset(1); p_sta_prof = __nv; __old })) = (0 as u8);
            (*({ let __old = p_sta_prof; let __nv = (__old).wrapping_offset(1); p_sta_prof = __nv; __old })) = (0 as u8);
            { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
            qdf_mem_zero((((((&raw mut (non_inher_ie_lists))) as *mut u8)) as *mut core::ffi::c_void), (((255u64)) as u32));
            qdf_mem_zero((((((&raw mut (non_inher_ext_ie_lists))) as *mut u8)) as *mut core::ffi::c_void), (((255u64)) as u32));
            non_inher_len = (0 as u8);
            non_inher_ext_len = (0 as u8);
            {
                { let __lp = (((((((&raw mut (*(sta_prof)).data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u16))); *__lp = __nv; __nv };
                { let __lp = (((((((&raw mut (*(sta_prof)).data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((((*(link_info)).link_id) as i32)) & ((15 as i32)))) as u16))); *__lp = __nv; __nv };
            }
            {
                { let __lp = (((((((&raw mut (*(sta_prof)).data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((16 as i32)))) as u16))); *__lp = __nv; __nv };
                { let __lp = (((((((&raw mut (*(sta_prof)).data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u16))); *__lp = __nv; __nv };
            }
            {
                { let __lp = (((((((&raw mut (*(sta_prof)).data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((32 as i32)))) as u16))); *__lp = __nv; __nv };
                { let __lp = (((((((&raw mut (*(sta_prof)).data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u16))); *__lp = __nv; __nv };
            }
            { let __old = p_sta_prof; let __nv = __old.wrapping_offset(((2 as i32)) as isize); p_sta_prof = __nv; __nv };
            { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
            len = (((7 as i32)) as u16);
            (*(p_sta_prof)) = ((len) as u8);
            { let __old = p_sta_prof; let __nv = __old.wrapping_offset(((1 as i32)) as isize); p_sta_prof = __nv; __nv };
            { let __old = len_remaining; let __nv = __old.wrapping_sub((((1 as i32)) as u16)); len_remaining = __nv; __nv };
            qdf_mem_copy(((p_sta_prof) as *mut core::ffi::c_void), (((((&raw mut ((*(ml_link_info)).link_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            { let __old = p_sta_prof; let __nv = __old.wrapping_offset(((6 as i32)) as isize); p_sta_prof = __nv; __nv };
            { let __old = len_remaining; let __nv = __old.wrapping_sub((((6 as i32)) as u16)); len_remaining = __nv; __nv };
            __qdf_trace_noop((((53 as i32)) as u32), ((b"Sta profile mac: %pM\0".as_ptr()) as *const u8), (((&raw mut ((*(ml_link_info)).link_addr).bytes)) as *mut u8));
            {
                { let __lp = (((((((&raw mut (*(sta_prof)).data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((64 as i32)))) as u16))); *__lp = __nv; __nv };
                { let __lp = (((((((&raw mut (*(sta_prof)).data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((0 as u16))); *__lp = __nv; __nv };
            }
            {
                { let __lp = (((((((&raw mut (*(sta_prof)).data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((256 as i32)))) as u16))); *__lp = __nv; __nv };
                { let __lp = (((((((&raw mut (*(sta_prof)).data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((0 as u16))); *__lp = __nv; __nv };
            }
            {
                { let __lp = (((((((&raw mut (*(sta_prof)).data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((512 as i32)))) as u16))); *__lp = __nv; __nv };
                { let __lp = (((((((&raw mut (*(sta_prof)).data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((0 as u16))); *__lp = __nv; __nv };
            }
            {
                { let __lp = (((((((&raw mut (*(sta_prof)).data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((1024 as i32)))) as u16))); *__lp = __nv; __nv };
                { let __lp = (((((((&raw mut (*(sta_prof)).data)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | ((0 as u16))); *__lp = __nv; __nv };
            }
            qdf_mem_zero((((((&raw mut (mlo_cap))) as *mut sDot11fFfCapabilities)) as *mut core::ffi::c_void), (((2u64)) as u32));
            qdf_mem_zero((((((&raw mut (b_rates))) as *mut sSirMacRateSet)) as *mut core::ffi::c_void), (((13u64)) as u32));
            qdf_mem_zero((((((&raw mut (e_rates))) as *mut sSirMacRateSet)) as *mut core::ffi::c_void), (((13u64)) as u32));
            qdf_mem_zero((((((&raw mut (supp_rates))) as *mut sDot11fIESuppRates)) as *mut core::ffi::c_void), (((14u64)) as u32));
            qdf_mem_zero((((((&raw mut (ext_supp_rates))) as *mut sDot11fIEExtSuppRates)) as *mut core::ffi::c_void), (((14u64)) as u32));
            qdf_mem_zero((((((&raw mut (sta_prof_non_inherit))) as *mut sDot11fIEnon_inheritance)) as *mut core::ffi::c_void), (((257u64)) as u32));
            qdf_mem_zero((((((&raw mut (ht_caps))) as *mut sDot11fIEHTCaps)) as *mut core::ffi::c_void), (((60u64)) as u32));
            qdf_mem_zero((((((&raw mut (ext_cap))) as *mut sDot11fIEExtCap)) as *mut core::ffi::c_void), (((257u64)) as u32));
            qdf_mem_zero((((((&raw mut (vht_caps))) as *mut sDot11fIEVHTCaps)) as *mut core::ffi::c_void), (((16u64)) as u32));
            qdf_mem_zero((((((&raw mut (he_caps))) as *mut sDot11fIEhe_cap)) as *mut core::ffi::c_void), (((60u64)) as u32));
            qdf_mem_zero((((((&raw mut (he_6ghz_band_cap))) as *mut sDot11fIEhe_6ghz_band_cap)) as *mut core::ffi::c_void), (((4u64)) as u32));
            qdf_mem_zero((((((&raw mut (eht_caps))) as *mut sDot11fIEeht_cap)) as *mut core::ffi::c_void), (((92u64)) as u32));
            populate_dot11f_mlo_partner_sta_cap(mac_ctx, (((&raw mut (mlo_cap))) as *mut sDot11fFfCapabilities));
            dot11f_pack_ff_capabilities(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (mlo_cap))) as *mut sDot11fFfCapabilities), p_sta_prof);
            { let __old = p_sta_prof; let __nv = __old.wrapping_offset(((2 as i32)) as isize); p_sta_prof = __nv; __nv };
            { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
            wlan_get_chan_by_bssid_from_rnr((*(pe_session)).vdev, (*(pe_session)).cm_id, (((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr), (((&raw mut (chan))) as *mut u8), (((&raw mut (op_class))) as *mut u8));
            if (!((chan) != 0)) {
                wlan_get_chan_by_link_id_from_rnr((*(pe_session)).vdev, (*(pe_session)).cm_id, (*(link_info)).link_id, (((&raw mut (chan))) as *mut u8), (((&raw mut (op_class))) as *mut u8));
            }
            if (!((chan) != 0)) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid parter link id %d link mac: %pM\0".as_ptr()) as *const u8), ((b"populate_dot11f_assoc_req_mlo_ie\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32), (((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8));
                continue '__kf_loop_1;
            }
            chan_freq = wlan_reg_chan_opclass_to_freq_auto(chan, op_class, ((0 as i32)) != 0);
            if (!((chan_freq) != 0)) {
                __qdf_trace_noop_ret((((53 as i32)) as u32), ((b"Invalid op_class %d\0".as_ptr()) as *const u8), ((op_class) as i32));
                continue '__kf_loop_1;
            }
            is_2g = wlan_reg_is_24ghz_ch_freq(chan_freq);
            if is_2g {
                wlan_populate_basic_rates((((&raw mut (b_rates))) as *mut sSirMacRateSet), ((0 as i32)) != 0, ((1 as i32)) != 0);
                wlan_populate_basic_rates((((&raw mut (e_rates))) as *mut sSirMacRateSet), ((1 as i32)) != 0, ((0 as i32)) != 0);
            } else {
                wlan_populate_basic_rates((((&raw mut (b_rates))) as *mut sSirMacRateSet), ((1 as i32)) != 0, ((1 as i32)) != 0);
            }
            if (((((((((core::ptr::read_unaligned(((&raw mut (b_rates).numRates)) as *const u8)) as i32)) != 0) && ((((((*(frm)).SuppRates).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut ((*(frm)).SuppRates).rates)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (b_rates).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (b_rates).numRates)) as *const u8)) as u64))) != 0))) || ((((((core::ptr::read_unaligned(((&raw mut (b_rates).numRates)) as *const u8)) as i32)) != 0) && ((!((((*(frm)).SuppRates).present) != 0)))))) {
                (supp_rates).num_rates = core::ptr::read_unaligned(((&raw mut (b_rates).numRates)) as *const u8);
                qdf_mem_copy((((((&raw mut (supp_rates).rates)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (b_rates).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (b_rates).numRates)) as *const u8)) as u32));
                (supp_rates).present = (((1 as i32)) as u8);
                len_consumed = (0 as u32);
                dot11f_pack_ie_supp_rates(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (supp_rates))) as *mut sDot11fIESuppRates), p_sta_prof, ((len_remaining) as u32), (((&raw mut (len_consumed))) as *mut u32));
                { let __old = p_sta_prof; let __nv = __old.wrapping_offset((len_consumed) as isize); p_sta_prof = __nv; __nv };
                { let __old = len_remaining; let __nv = __old.wrapping_sub(((len_consumed) as u16)); len_remaining = __nv; __nv };
            } else {
                if (((((((*(frm)).SuppRates).present) as i32)) != 0) && ((!((core::ptr::read_unaligned(((&raw mut (b_rates).numRates)) as *const u8)) != 0)))) {
                    (*((((&raw mut (non_inher_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_len; let __nv = (__old).wrapping_add(1); non_inher_len = __nv; __old }) as isize)) = (((1 as i32)) as u8);
                }
            }
            if (!(wlan_reg_is_6ghz_chan_freq(((chan_freq) as u16)))) {
                cb_mode = lim_get_cb_mode_for_freq(mac_ctx, pe_session, chan_freq);
                populate_dot11f_ht_caps(mac_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session), (((&raw mut (ht_caps))) as *mut sDot11fIEHTCaps));
                if (!((cb_mode) != 0)) {
                    sDot11fIEHTCaps::__bf_set_supportedChannelWidthSet((((&raw mut (ht_caps))) as *mut sDot11fIEHTCaps), (0 as u16));
                    sDot11fIEHTCaps::__bf_set_shortGI40MHz((((&raw mut (ht_caps))) as *mut sDot11fIEHTCaps), (0 as u16));
                } else {
                    sDot11fIEHTCaps::__bf_set_supportedChannelWidthSet((((&raw mut (ht_caps))) as *mut sDot11fIEHTCaps), (((1 as i32)) as u16));
                    sDot11fIEHTCaps::__bf_set_shortGI40MHz((((&raw mut (ht_caps))) as *mut sDot11fIEHTCaps), (((1 as i32)) as u16));
                }
            }
            if ((((((((((ht_caps).present) as i32)) != 0) && ((((((*(frm)).HTCaps).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (ht_caps))) as *mut sDot11fIEHTCaps)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).HTCaps)) as *mut sDot11fIEHTCaps)) as *const core::ffi::c_void), (60u64))) != 0))) || (((((((ht_caps).present) as i32)) != 0) && ((!((((*(frm)).HTCaps).present) != 0)))))) {
                len_consumed = (0 as u32);
                dot11f_pack_ie_ht_caps(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (ht_caps))) as *mut sDot11fIEHTCaps), p_sta_prof, ((len_remaining) as u32), (((&raw mut (len_consumed))) as *mut u32));
                { let __old = p_sta_prof; let __nv = __old.wrapping_offset((len_consumed) as isize); p_sta_prof = __nv; __nv };
                { let __old = len_remaining; let __nv = __old.wrapping_sub(((len_consumed) as u16)); len_remaining = __nv; __nv };
            } else {
                if (((((((*(frm)).HTCaps).present) as i32)) != 0) && ((!(((ht_caps).present) != 0)))) {
                    (*((((&raw mut (non_inher_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_len; let __nv = (__old).wrapping_add(1); non_inher_len = __nv; __old }) as isize)) = (((45 as i32)) as u8);
                }
            }
            if (((((((((core::ptr::read_unaligned(((&raw mut (e_rates).numRates)) as *const u8)) as i32)) != 0) && ((((((*(frm)).ExtSuppRates).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut ((*(frm)).ExtSuppRates).rates)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (e_rates).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (e_rates).numRates)) as *const u8)) as u64))) != 0))) || ((((((core::ptr::read_unaligned(((&raw mut (e_rates).numRates)) as *const u8)) as i32)) != 0) && ((!((((*(frm)).ExtSuppRates).present) != 0)))))) {
                (ext_supp_rates).num_rates = core::ptr::read_unaligned(((&raw mut (e_rates).numRates)) as *const u8);
                qdf_mem_copy((((((&raw mut (ext_supp_rates).rates)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (e_rates).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (e_rates).numRates)) as *const u8)) as u32));
                (ext_supp_rates).present = (((1 as i32)) as u8);
                len_consumed = (0 as u32);
                dot11f_pack_ie_ext_supp_rates(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (ext_supp_rates))) as *mut sDot11fIEExtSuppRates), p_sta_prof, ((len_remaining) as u32), (((&raw mut (len_consumed))) as *mut u32));
                { let __old = p_sta_prof; let __nv = __old.wrapping_offset((len_consumed) as isize); p_sta_prof = __nv; __nv };
                { let __old = len_remaining; let __nv = __old.wrapping_sub(((len_consumed) as u16)); len_remaining = __nv; __nv };
            } else {
                if (((*(frm)).ExtSuppRates).present) != 0 {
                    (*((((&raw mut (non_inher_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_len; let __nv = (__old).wrapping_add(1); non_inher_len = __nv; __old }) as isize)) = (((50 as i32)) as u8);
                }
            }
            populate_dot11f_ext_cap(mac_ctx, ((1 as i32)) != 0, (((&raw mut (ext_cap))) as *mut sDot11fIEExtCap), (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session));
            populate_dot11f_btm_extended_caps(mac_ctx, pe_session, (((&raw mut (ext_cap))) as *mut sDot11fIEExtCap));
            populate_dot11f_use_reporting_bss_ext_cap((((&raw mut (*(frm)).ExtCap)) as *mut sDot11fIEExtCap), (((&raw mut (ext_cap))) as *mut sDot11fIEExtCap));
            if ((((((((((ext_cap).present) as i32)) != 0) && ((((((*(frm)).ExtCap).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (ext_cap))) as *mut sDot11fIEExtCap)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).ExtCap)) as *mut sDot11fIEExtCap)) as *const core::ffi::c_void), (257u64))) != 0))) || (((((((ext_cap).present) as i32)) != 0) && ((!((((*(frm)).ExtCap).present) != 0)))))) {
                len_consumed = (0 as u32);
                dot11f_pack_ie_ext_cap(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (ext_cap))) as *mut sDot11fIEExtCap), p_sta_prof, ((len_remaining) as u32), (((&raw mut (len_consumed))) as *mut u32));
                { let __old = p_sta_prof; let __nv = __old.wrapping_offset((len_consumed) as isize); p_sta_prof = __nv; __nv };
                { let __old = len_remaining; let __nv = __old.wrapping_sub(((len_consumed) as u16)); len_remaining = __nv; __nv };
            } else {
                if (((!(((ext_cap).present) != 0))) && ((((((*(frm)).ExtCap).present) as i32)) != 0)) {
                    (*((((&raw mut (non_inher_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_len; let __nv = (__old).wrapping_add(1); non_inher_len = __nv; __old }) as isize)) = (((127 as i32)) as u8);
                }
            }
            if (((((((is_2g) as i32)) != 0) && (((((((*((*(mac_ctx)).mlme_cfg)).vht_caps).vht_cap_info).b24ghz_band) as i32)) != 0))) || ((((wlan_reg_is_5ghz_ch_freq(chan_freq)) as i32)) != 0)) {
                populate_dot11f_vht_caps(mac_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session), (((&raw mut (vht_caps))) as *mut sDot11fIEVHTCaps));
                if is_2g {
                    sDot11fIEVHTCaps::__bf_set_supportedChannelWidthSet((((&raw mut (vht_caps))) as *mut sDot11fIEVHTCaps), (0 as u32));
                    sDot11fIEVHTCaps::__bf_set_shortGI80MHz((((&raw mut (vht_caps))) as *mut sDot11fIEVHTCaps), (0 as u32));
                    sDot11fIEVHTCaps::__bf_set_shortGI160and80plus80MHz((((&raw mut (vht_caps))) as *mut sDot11fIEVHTCaps), (0 as u32));
                }
            }
            if ((((((((((vht_caps).present) as i32)) != 0) && ((((((*(frm)).VHTCaps).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (vht_caps))) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (16u64))) != 0))) || (((((((vht_caps).present) as i32)) != 0) && ((!((((*(frm)).VHTCaps).present) != 0)))))) {
                len_consumed = (0 as u32);
                dot11f_pack_ie_vht_caps(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (vht_caps))) as *mut sDot11fIEVHTCaps), p_sta_prof, ((len_remaining) as u32), (((&raw mut (len_consumed))) as *mut u32));
                { let __old = p_sta_prof; let __nv = __old.wrapping_offset((len_consumed) as isize); p_sta_prof = __nv; __nv };
                { let __old = len_remaining; let __nv = __old.wrapping_sub(((len_consumed) as u16)); len_remaining = __nv; __nv };
            } else {
                if (((((((*(frm)).VHTCaps).present) as i32)) != 0) && ((!(((vht_caps).present) != 0)))) {
                    (*((((&raw mut (non_inher_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_len; let __nv = (__old).wrapping_add(1); non_inher_len = __nv; __old }) as isize)) = (((191 as i32)) as u8);
                }
            }
            populate_dot11f_he_caps_by_band(mac_ctx, is_2g, (((&raw mut (he_caps))) as *mut sDot11fIEhe_cap), pe_session);
            if ((((((((((he_caps).present) as i32)) != 0) && ((((((*(frm)).he_cap).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (he_caps))) as *mut sDot11fIEhe_cap)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).he_cap)) as *mut sDot11fIEhe_cap)) as *const core::ffi::c_void), (60u64))) != 0))) || (((((((he_caps).present) as i32)) != 0) && ((!((((*(frm)).he_cap).present) != 0)))))) {
                len_consumed = (0 as u32);
                dot11f_pack_ie_he_cap(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (he_caps))) as *mut sDot11fIEhe_cap), p_sta_prof, ((len_remaining) as u32), (((&raw mut (len_consumed))) as *mut u32));
                { let __old = p_sta_prof; let __nv = __old.wrapping_offset((len_consumed) as isize); p_sta_prof = __nv; __nv };
                { let __old = len_remaining; let __nv = __old.wrapping_sub(((len_consumed) as u16)); len_remaining = __nv; __nv };
                sta_prof_he_ie = ((1 as i32)) != 0;
            } else {
                if (((((((*(frm)).he_cap).present) as i32)) != 0) && ((!(((he_caps).present) != 0)))) {
                    (*((((&raw mut (non_inher_ext_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_ext_len; let __nv = (__old).wrapping_add(1); non_inher_ext_len = __nv; __old }) as isize)) = (((35 as i32)) as u8);
                }
            }
            if wlan_reg_is_6ghz_chan_freq(((chan_freq) as u16)) {
                populate_dot11f_he_6ghz_cap(mac_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session), (((&raw mut (he_6ghz_band_cap))) as *mut sDot11fIEhe_6ghz_band_cap));
            }
            if ((((((((((he_6ghz_band_cap).present) as i32)) != 0) && ((((((*(frm)).he_6ghz_band_cap).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (he_6ghz_band_cap))) as *mut sDot11fIEhe_6ghz_band_cap)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).he_6ghz_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap)) as *const core::ffi::c_void), (4u64))) != 0))) || (((((((he_6ghz_band_cap).present) as i32)) != 0) && ((!((((*(frm)).he_6ghz_band_cap).present) != 0)))))) {
                len_consumed = (0 as u32);
                dot11f_pack_ie_he_6ghz_band_cap(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (he_6ghz_band_cap))) as *mut sDot11fIEhe_6ghz_band_cap), p_sta_prof, ((len_remaining) as u32), (((&raw mut (len_consumed))) as *mut u32));
                { let __old = p_sta_prof; let __nv = __old.wrapping_offset((len_consumed) as isize); p_sta_prof = __nv; __nv };
                { let __old = len_remaining; let __nv = __old.wrapping_sub(((len_consumed) as u16)); len_remaining = __nv; __nv };
            } else {
                if (((((((*(frm)).he_6ghz_band_cap).present) as i32)) != 0) && ((!(((he_6ghz_band_cap).present) != 0)))) {
                    (*((((&raw mut (non_inher_ext_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_ext_len; let __nv = (__old).wrapping_add(1); non_inher_ext_len = __nv; __old }) as isize)) = (((59 as i32)) as u8);
                }
            }
            populate_dot11f_eht_caps_by_band(mac_ctx, is_2g, (((&raw mut (eht_caps))) as *mut sDot11fIEeht_cap), (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session));
            if (!(wlan_reg_is_6ghz_chan_freq(((chan_freq) as u16)))) {
                sDot11fIEeht_cap::__bf_set_support_320mhz_6ghz((((&raw mut (eht_caps))) as *mut sDot11fIEeht_cap), (0 as u32));
                sDot11fIEeht_cap::__bf_set_bfee_ss_320mhz((((&raw mut (eht_caps))) as *mut sDot11fIEeht_cap), (0 as u32));
            }
            if (((!((sDot11fIEeht_cap::__bf_get_support_320mhz_6ghz((((&raw mut (eht_caps))) as *const sDot11fIEeht_cap))) != 0))) || ((!((sDot11fIEeht_cap::__bf_get_su_beamformer((((&raw mut (eht_caps))) as *const sDot11fIEeht_cap))) != 0)))) {
                sDot11fIEeht_cap::__bf_set_num_sounding_dim_320mhz((((&raw mut (eht_caps))) as *mut sDot11fIEeht_cap), (0 as u32));
            }
            if ((((((((((((eht_caps).present) as i32)) != 0) && ((((((*(frm)).eht_cap).present) as i32)) != 0))) && ((qdf_mem_cmp((((((&raw mut (eht_caps))) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (((((&raw mut (*(frm)).eht_cap)) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (92u64))) != 0))) || (((((((eht_caps).present) as i32)) != 0) && ((!((((*(frm)).eht_cap).present) != 0))))))) || ((((sta_prof_he_ie) as i32)) != 0)) {
                eht_cap_ie = ((__qdf_mem_malloc((((257 as i32)) as u64), ((b"populate_dot11f_assoc_req_mlo_ie\0".as_ptr()) as *const u8), (((14374 as i32)) as u32))) as *mut u8);
                if !(eht_cap_ie).is_null() {
                    len_consumed = (0 as u32);
                    lim_ieee80211_pack_ehtcap(eht_cap_ie, eht_caps, he_caps, is_2g);
                    len_consumed = (((((((*(eht_cap_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u32);
                    qdf_mem_copy(((p_sta_prof) as *mut core::ffi::c_void), ((eht_cap_ie) as *const core::ffi::c_void), len_consumed);
                    __qdf_mem_free(((eht_cap_ie) as *mut core::ffi::c_void));
                    { let __old = p_sta_prof; let __nv = __old.wrapping_offset((len_consumed) as isize); p_sta_prof = __nv; __nv };
                    { let __old = len_remaining; let __nv = __old.wrapping_sub(((len_consumed) as u16)); len_remaining = __nv; __nv };
                } else {
                    qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for eht_cap_ie\0".as_ptr()) as *const u8), ((b"populate_dot11f_assoc_req_mlo_ie\0".as_ptr()) as *const u8));
                }
            } else {
                if (((((((*(frm)).eht_cap).present) as i32)) != 0) && ((!(((eht_caps).present) != 0)))) {
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"eht non inher\0".as_ptr()) as *const u8));
                    (*((((&raw mut (non_inher_ext_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_ext_len; let __nv = (__old).wrapping_add(1); non_inher_ext_len = __nv; __old }) as isize)) = (((108 as i32)) as u8);
                } else {
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"eht ie not included\0".as_ptr()) as *const u8));
                }
            }
            if (((*(frm)).OperatingMode).present) != 0 {
                qdf_trace_msg((((53 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: opmode in assoc req, add to non inher list\0".as_ptr()) as *const u8), ((b"populate_dot11f_assoc_req_mlo_ie\0".as_ptr()) as *const u8));
                (*((((&raw mut (non_inher_ie_lists))) as *mut u8)).wrapping_offset(({ let __old = non_inher_len; let __nv = (__old).wrapping_add(1); non_inher_len = __nv; __old }) as isize)) = (((199 as i32)) as u8);
            }
            populate_dot11f_non_inheritance(mac_ctx, (((&raw mut (sta_prof_non_inherit))) as *mut sDot11fIEnon_inheritance), (((&raw mut (non_inher_ie_lists))) as *mut u8), (((&raw mut (non_inher_ext_ie_lists))) as *mut u8), non_inher_len, non_inher_ext_len);
            if ((sta_prof_non_inherit).present) != 0 {
                len_consumed = (0 as u32);
                dot11f_pack_ie_non_inheritance(((mac_ctx) as *mut core::ffi::c_void), (((&raw mut (sta_prof_non_inherit))) as *mut sDot11fIEnon_inheritance), p_sta_prof, ((len_remaining) as u32), (((&raw mut (len_consumed))) as *mut u32));
                { let __old = p_sta_prof; let __nv = __old.wrapping_offset((len_consumed) as isize); p_sta_prof = __nv; __nv };
                { let __old = len_remaining; let __nv = __old.wrapping_sub(((len_consumed) as u16)); len_remaining = __nv; __nv };
            }
            (*(sta_prof)).num_data = ((((((((p_sta_prof) as usize as isize).wrapping_sub(((((&raw mut (*(sta_prof)).data)) as *mut u8)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16);
            if (((((*(sta_prof)).num_data) as i32)) > ((257 as i32))) {
                (*((((&raw mut (*(sta_prof)).data)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((255 as i32)) as u8);
                status = lim_add_frag_ie_for_sta_profile((((&raw mut (*(sta_prof)).data)) as *mut u8), (((&raw mut (*(sta_prof)).num_data)) as *mut u16));
                if ((status) != ((0 as u32))) {
                    __qdf_trace_noop((((53 as i32)) as u32), ((b"STA profile frag error\0".as_ptr()) as *const u8));
                    (*(sta_prof)).num_data = (((257 as i32)) as u16);
                }
            } else {
                (*((((&raw mut (*(sta_prof)).data)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*(sta_prof)).num_data) as i32)).wrapping_sub((2 as i32)))) as u8);
            }
            { let __old = num_sta_prof; let __nv = (__old).wrapping_add(1); num_sta_prof = __nv; __old };
        }
    }
    (*(mlo_ie)).num_sta_profile = ((num_sta_prof) as u16);
    return (0 as u32);
}

// source line 14436
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_mlo_ie(mut mac_ctx: *mut mac_context, mut vdev: *mut wlan_objmgr_vdev, mut mlo_ie: *mut wlan_mlo_ie) -> u32 {
    let mut mld_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut p_ml_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len_remaining: u16 = 0 as u16;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut eml_cap: wlan_mlo_eml_cap = { let mut __init: wlan_mlo_eml_cap = core::mem::zeroed();
wlan_mlo_eml_cap::__bf_set_emlsr_supp(&raw mut __init, (0 as u16));
__init };
    let mut presence_bitmap: u16 = (0 as u16);
    let mut emlsr_cap: bool = false;
    let mut emlsr_enabled: bool = ((0 as i32)) != 0;
    let mut aux_emlsr_support: bool = ((0 as i32)) != 0;
    if (((!(!(mac_ctx).is_null()))) || ((!(!(mlo_ie).is_null())))) {
        return (((29 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc\0".as_ptr()) as *const u8), ((b"populate_dot11f_mlo_ie\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_mlo_ie::__bf_set_type(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    (*(mlo_ie)).common_info_length = (((1 as i32)) as u8);
    mld_addr = ((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr);
    qdf_mem_copy((((((&raw mut (*(mlo_ie)).mld_mac_addr)) as *mut [u8; 6])) as *mut core::ffi::c_void), ((mld_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    { let __lp = ((&raw mut (*(mlo_ie)).common_info_length)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((6 as i32)) as u8)); *__lp = __nv; __nv };
    wlan_mlo_ie::__bf_set_link_id_info_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_bss_param_change_cnt_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_medium_sync_delay_info_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_eml_capab_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_mld_capab_and_op_present(((mlo_ie) as *mut wlan_mlo_ie), (((1 as i32)) as u16));
    wlan_mlo_ie::__bf_set_mld_id_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    wlan_mlo_ie::__bf_set_ext_mld_capab_and_op_present(((mlo_ie) as *mut wlan_mlo_ie), (0 as u16));
    if (wlan_mlo_ie::__bf_get_mld_capab_and_op_present(((mlo_ie) as *const wlan_mlo_ie))) != 0 {
        { let __old = presence_bitmap; let __nv = (__old | ((((((((16 as u64)) as u16)) as i32)) as u16))); presence_bitmap = __nv; __nv };
        { let __lp = ((&raw mut (*(mlo_ie)).common_info_length)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((2 as i32)) as u8)); *__lp = __nv; __nv };
        mld_capab_and_op::__bf_set_max_simultaneous_link_num((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *mut mld_capab_and_op), ((wlan_mlme_get_sta_mlo_simultaneous_links(psoc)) as u16));
        mld_capab_and_op::__bf_set_srs_support((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *mut mld_capab_and_op), (0 as u16));
        mld_capab_and_op::__bf_set_tid_link_map_supported((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *mut mld_capab_and_op), ((wlan_mlme_get_t2lm_negotiation_supported((*(mac_ctx)).psoc)) as u16));
        mld_capab_and_op::__bf_set_str_freq_separation((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *mut mld_capab_and_op), (0 as u16));
        mld_capab_and_op::__bf_set_aar_support((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *mut mld_capab_and_op), (0 as u16));
    }
    emlsr_cap = policy_mgr_is_hw_emlsr_capable((*(mac_ctx)).psoc);
    wlan_mlme_get_emlsr_mode_enabled((*(mac_ctx)).psoc, (((&raw mut (emlsr_enabled))) as *mut bool));
    aux_emlsr_support = wlan_mlme_is_aux_emlsr_support((*(mac_ctx)).psoc);
    if (((((((emlsr_cap) as i32)) != 0) && ((((emlsr_enabled) as i32)) != 0))) || ((((aux_emlsr_support) as i32)) != 0)) {
        wlan_mlme_get_eml_params(psoc, (((&raw mut (eml_cap))) as *mut wlan_mlo_eml_cap));
        wlan_mlo_ie::__bf_set_eml_capab_present(((mlo_ie) as *mut wlan_mlo_ie), (((1 as i32)) as u16));
        { let __old = presence_bitmap; let __nv = (__old | ((((((((8 as u64)) as u16)) as i32)) as u16))); presence_bitmap = __nv; __nv };
        { let __lp = ((&raw mut (*(mlo_ie)).common_info_length)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((2 as i32)) as u8)); *__lp = __nv; __nv };
        eml_capabilities::__bf_set_emlsr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), wlan_mlo_eml_cap::__bf_get_emlsr_supp((((&raw mut (eml_cap))) as *const wlan_mlo_eml_cap)));
        eml_capabilities::__bf_set_emlmr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), wlan_mlo_eml_cap::__bf_get_emlmr_supp((((&raw mut (eml_cap))) as *const wlan_mlo_eml_cap)));
        eml_capabilities::__bf_set_transition_timeout((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), (0 as u16));
        eml_capabilities::__bf_set_emlsr_padding_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), wlan_mlo_eml_cap::__bf_get_emlsr_pad_delay((((&raw mut (eml_cap))) as *const wlan_mlo_eml_cap)));
        eml_capabilities::__bf_set_emlsr_transition_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *mut eml_capabilities), wlan_mlo_eml_cap::__bf_get_emlsr_trans_delay((((&raw mut (eml_cap))) as *const wlan_mlo_eml_cap)));
    }
    p_ml_ie = (((&raw mut (*(mlo_ie)).data)) as *mut u8);
    len_remaining = (((257u64)) as u16);
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (((255 as i32)) as u8);
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (0 as u8);
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (((107 as i32)) as u8);
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    {
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((7 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((wlan_mlo_ie::__bf_get_type(((mlo_ie) as *const wlan_mlo_ie))) as i32)) & ((7 as i32)))) as u16))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((65520 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((presence_bitmap) as i32)) & ((4095 as i32)))) << (((4 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
    }
    { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((2 as i32)) as isize); p_ml_ie = __nv; __nv };
    { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
    (*({ let __old = p_ml_ie; let __nv = (__old).wrapping_offset(1); p_ml_ie = __nv; __old })) = (*(mlo_ie)).common_info_length;
    { let __old = len_remaining; let __nv = (__old).wrapping_sub(1); len_remaining = __nv; __old };
    qdf_mem_copy(((p_ml_ie) as *mut core::ffi::c_void), ((mld_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((6 as i32)) as isize); p_ml_ie = __nv; __nv };
    { let __old = len_remaining; let __nv = __old.wrapping_sub((((6 as i32)) as u16)); len_remaining = __nv; __nv };
    if (wlan_mlo_ie::__bf_get_eml_capab_present(((mlo_ie) as *const wlan_mlo_ie))) != 0 {
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((eml_capabilities::__bf_get_emlsr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((1 as i32)))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((14 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_emlsr_padding_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((7 as i32)))) << (((1 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((112 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_emlsr_transition_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((7 as i32)))) << (((4 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((128 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_emlmr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((1 as i32)))) << (((7 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((1792 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_emlmr_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((7 as i32)))) << (((8 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((30720 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((eml_capabilities::__bf_get_transition_timeout((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32)) & ((15 as i32)))) << (((11 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
        { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((2 as i32)) as isize); p_ml_ie = __nv; __nv };
        { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
    }
    if (wlan_mlo_ie::__bf_get_mld_capab_and_op_present(((mlo_ie) as *const wlan_mlo_ie))) != 0 {
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((mld_capab_and_op::__bf_get_max_simultaneous_link_num((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *const mld_capab_and_op))) as i32)) & ((15 as i32)))) as u16))); *__lp = __nv; __nv };
        }
        {
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((96 as i32)))) as u16))); *__lp = __nv; __nv };
            { let __lp = (((p_ml_ie) as *mut u16)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((mld_capab_and_op::__bf_get_tid_link_map_supported((((&raw mut (*(mlo_ie)).mld_capab_and_op_info)) as *const mld_capab_and_op))) as i32)) & ((3 as i32)))) << (((5 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
        }
        { let __old = p_ml_ie; let __nv = __old.wrapping_offset(((2 as i32)) as isize); p_ml_ie = __nv; __nv };
        { let __old = len_remaining; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); len_remaining = __nv; __nv };
    }
    (*(mlo_ie)).num_data = ((((((((p_ml_ie) as usize as isize).wrapping_sub(((((&raw mut (*(mlo_ie)).data)) as *mut u8)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"VDEV %d ML-IE common info len %d eMLSR support %d pad_delay %d, trans_delay %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (((*(mlo_ie)).num_data) as i32), ((eml_capabilities::__bf_get_emlsr_support((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32), ((eml_capabilities::__bf_get_emlsr_padding_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32), ((eml_capabilities::__bf_get_emlsr_transition_delay((((&raw mut (*(mlo_ie)).eml_capabilities_info)) as *const eml_capabilities))) as i32));
    return (0 as u32);
}

// source line 14593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_rnr_tbtt_info(mut mac_ctx: *mut mac_context, mut pe_session: *mut pe_session, mut rnr_session: *mut pe_session, mut dot11f: *mut sDot11fIEreduced_neighbor_report, mut tbtt_len: u8) -> u32 {
    let mut reg_class: u8 = 0 as u8;
    let mut ch_offset: u8 = 0 as u8;
    let mut psd_power: u8 = 0 as u8;
    (*(dot11f)).present = (((1 as i32)) as u8);
    sDot11fIEreduced_neighbor_report::__bf_set_tbtt_type(((dot11f) as *mut sDot11fIEreduced_neighbor_report), (0 as u16));
    if (((*(rnr_session)).ch_width) == ((((2 as i32)) as u32))) {
        ch_offset = (((4 as i32)) as u8);
    } else {
        match (((*(rnr_session)).htSecondaryChannelOffset) as i128) {
            3 => '__kf_sw_1: {
                ch_offset = (((3 as i32)) as u8);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                ch_offset = (((1 as i32)) as u8);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                ch_offset = (0 as u8);
                break '__kf_sw_1;
            },
        }
    }
    reg_class = lim_op_class_from_bandwidth(mac_ctx, (((*(rnr_session)).curr_op_freq) as u16), (*(rnr_session)).ch_width, ((ch_offset) as u32));
    psd_power = wlan_mlme_get_sap_psd_for_20mhz((*(rnr_session)).vdev);
    (*(dot11f)).op_class = reg_class;
    (*(dot11f)).channel_num = wlan_reg_freq_to_chan((*(mac_ctx)).pdev, (*(rnr_session)).curr_op_freq);
    sDot11fIEreduced_neighbor_report::__bf_set_tbtt_info_count(((dot11f) as *mut sDot11fIEreduced_neighbor_report), (0 as u16));
    sDot11fIEreduced_neighbor_report::__bf_set_tbtt_info_len(((dot11f) as *mut sDot11fIEreduced_neighbor_report), ((tbtt_len) as u16));
    match ((((tbtt_len) as i32)) as i128) {
        7 => '__kf_sw_2: {
            (((*(dot11f)).tbtt_info).tbtt_info_7).tbtt_offset = (((255 as i32)) as u8);
            qdf_mem_copy((((((&raw mut (((*(dot11f)).tbtt_info).tbtt_info_7).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(rnr_session)).self_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
            break '__kf_sw_2;
        },
        9 => '__kf_sw_2: {
            (((*(dot11f)).tbtt_info).tbtt_info_9).tbtt_offset = (((255 as i32)) as u8);
            qdf_mem_copy((((((&raw mut (((*(dot11f)).tbtt_info).tbtt_info_9).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(rnr_session)).self_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
            (((*(dot11f)).tbtt_info).tbtt_info_9).bss_params = (((64 as i32)) as u8);
            if (!((lim_cmp_ssid((((&raw mut (*(rnr_session)).ssId)) as *mut sSirMacSSid), pe_session)) != 0)) {
                { let __lp = ((&raw mut (((*(dot11f)).tbtt_info).tbtt_info_9).bss_params)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u8))); *__lp = __nv; __nv };
            }
            if (psd_power) != 0 {
                (((*(dot11f)).tbtt_info).tbtt_info_9).psd_20mhz = psd_power;
            } else {
                (((*(dot11f)).tbtt_info).tbtt_info_9).psd_20mhz = (((127 as i32)) as u8);
            }
            break '__kf_sw_2;
        },
        13 => '__kf_sw_2: {
            (((*(dot11f)).tbtt_info).tbtt_info_13).tbtt_offset = (((255 as i32)) as u8);
            qdf_mem_copy((((((&raw mut (((*(dot11f)).tbtt_info).tbtt_info_13).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(rnr_session)).self_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
            (((*(dot11f)).tbtt_info).tbtt_info_13).short_ssid = wlan_construct_shortssid((((&raw mut ((*(rnr_session)).ssId).ssId)) as *mut u8), core::ptr::read_unaligned(((&raw mut ((*(rnr_session)).ssId).length)) as *const u8));
            (((*(dot11f)).tbtt_info).tbtt_info_13).bss_params = (((64 as i32)) as u8);
            if (!((lim_cmp_ssid((((&raw mut (*(rnr_session)).ssId)) as *mut sSirMacSSid), pe_session)) != 0)) {
                { let __lp = ((&raw mut (((*(dot11f)).tbtt_info).tbtt_info_13).bss_params)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u8))); *__lp = __nv; __nv };
            }
            if (psd_power) != 0 {
                (((*(dot11f)).tbtt_info).tbtt_info_13).psd_20mhz = psd_power;
            } else {
                (((*(dot11f)).tbtt_info).tbtt_info_13).psd_20mhz = (((127 as i32)) as u8);
            }
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            sDot11fIEreduced_neighbor_report::__bf_set_tbtt_info_len(((dot11f) as *mut sDot11fIEreduced_neighbor_report), (0 as u16));
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 14693
unsafe extern "C" fn lim_is_6g_vdev(mut psoc: *mut wlan_objmgr_psoc, mut obj: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = ((obj) as *mut wlan_objmgr_vdev);
    let mut vdev_id_list: *mut u8 = ((args) as *mut u8);
    let mut i: i32 = 0 as i32;
    if (((!(!(vdev).is_null()))) || (((wlan_vdev_mlme_get_opmode(vdev)) != ((((1 as i32)) as u32))))) {
        return;
    }
    if (((0 as u32)) != (wlan_vdev_chan_config_valid(vdev))) {
        return;
    }
    if (!(wlan_reg_is_6ghz_chan_freq(((wlan_get_operation_chan_freq(vdev)) as u16)))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if (((((*(vdev_id_list).wrapping_offset((i) as isize))) as i32)) == ((255 as i32))) {
                (*(vdev_id_list).wrapping_offset((i) as isize)) = wlan_vdev_get_id(vdev);
                break '__kf_loop_1;
            }
        }
    }
}

// source line 14714
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_6g_rnr(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut dot11f: *mut sDot11fIEreduced_neighbor_report, mut num_rnr: *mut u16) {
    let mut co_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: i32 = 0 as i32;
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    if (((((((!(!(session).is_null()))) || ((!(!(mac_ctx).is_null()))))) || ((!(!(dot11f).is_null()))))) || ((!(!((*(session)).vdev).is_null())))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid params\0".as_ptr()) as *const u8), ((b"populate_dot11f_6g_rnr\0".as_ptr()) as *const u8));
        return;
    }
    psoc = wlan_vdev_get_psoc((*(session)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc\0".as_ptr()) as *const u8), ((b"populate_dot11f_6g_rnr\0".as_ptr()) as *const u8));
        return;
    }
    {
        vdev_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((vdev_id) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((vdev_id) as isize)) = (((255 as i32)) as u8);
        }
    }
    wlan_objmgr_iterate_obj_list(psoc, (((2 as i32)) as u32), Some(lim_is_6g_vdev), (((((&raw mut (vdev_id_list))) as *mut u8)) as *mut core::ffi::c_void), (((1 as i32)) as u8), (((7 as i32)) as u32));
    if (((((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32))) {
        return;
    }
    co_session = pe_find_session_by_vdev_id(mac_ctx, (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)));
    if (!(!(co_session).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid co located session\0".as_ptr()) as *const u8), ((b"populate_dot11f_6g_rnr\0".as_ptr()) as *const u8));
        return;
    }
    populate_dot11f_rnr_tbtt_info(mac_ctx, session, co_session, dot11f, (((13 as i32)) as u8));
    __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d populate RNR IE with 6G vdev id %d op class %d chan num %d tbtt_len %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(session)).vdev)) as i32), ((wlan_vdev_get_id((*(co_session)).vdev)) as i32), (((*(dot11f)).op_class) as i32), (((*(dot11f)).channel_num) as i32), ((sDot11fIEreduced_neighbor_report::__bf_get_tbtt_info_len(((dot11f) as *const sDot11fIEreduced_neighbor_report))) as i32));
    (*(num_rnr)) = (((1 as i32)) as u16);
}

// source line 14763
#[unsafe(no_mangle)]
pub unsafe extern "C" fn populate_dot11f_bcn_prot_extcaps(mut mac_ctx: *mut mac_context, mut pe_session: *mut pe_session, mut dot11f: *mut sDot11fIEExtCap) -> u32 {
    let mut p_ext_cap: *mut s_ext_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut s_ext_cap);
    if (((((((((*(pe_session)).opmode) != ((((1 as i32)) as u32)))) || ((!(wlan_mlme_is_bcn_prot_disabled_for_sap((*(mac_ctx)).psoc)))))) || ((((wlan_reg_is_6ghz_chan_freq((((*(pe_session)).curr_op_freq) as u16))) as i32)) != 0))) || ((((((*(pe_session)).dot11mode) as i32)) > ((11 as i32))))) {
        return (0 as u32);
    }
    p_ext_cap = (((((&raw mut (*(dot11f)).bytes)) as *mut u8)) as *mut s_ext_cap);
    if (((!(((*(dot11f)).present) != 0))) || ((!((s_ext_cap::__bf_get_beacon_protection_enable(((p_ext_cap) as *const s_ext_cap))) != 0)))) {
        return (0 as u32);
    }
    s_ext_cap::__bf_set_beacon_protection_enable(((p_ext_cap) as *mut s_ext_cap), (0 as u8));
    (*(dot11f)).num_bytes = lim_compute_ext_cap_ie_length(dot11f);
    return (0 as u32);
}

