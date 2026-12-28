// ===========================================================================
// LAYER 1: Module Core Logic — utils_parser
// Source: qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/legacy/src/utils/src/utils_parser.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_ssid(mut mac: *mut mac_context, mut pOld: *mut sSirMacSSid, mut pNew: *mut sDot11fIESSID) {
    core::ptr::write_unaligned(((&raw mut (*(pOld)).length)) as *mut u8, (*(pNew)).num_ssid);
    qdf_mem_copy((((((&raw mut (*(pOld)).ssId)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pNew)).ssid)) as *mut u8)) as *const core::ffi::c_void), (((*(pNew)).num_ssid) as u32));
}

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_supp_rates(mut mac: *mut mac_context, mut pOld: *mut sSirMacRateSet, mut pNew: *mut sDot11fIESuppRates) {
    core::ptr::write_unaligned(((&raw mut (*(pOld)).numRates)) as *mut u8, (*(pNew)).num_rates);
    qdf_mem_copy((((((&raw mut (*(pOld)).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pNew)).rates)) as *mut u8)) as *const core::ffi::c_void), (((*(pNew)).num_rates) as u32));
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_ext_supp_rates(mut mac: *mut mac_context, mut pOld: *mut sSirMacRateSet, mut pNew: *mut sDot11fIEExtSuppRates) {
    core::ptr::write_unaligned(((&raw mut (*(pOld)).numRates)) as *mut u8, (*(pNew)).num_rates);
    qdf_mem_copy((((((&raw mut (*(pOld)).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pNew)).rates)) as *mut u8)) as *const core::ffi::c_void), (((*(pNew)).num_rates) as u32));
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_qos_caps(mut mac: *mut mac_context, mut pOld: *mut sSirMacQosCapabilityIE, mut pNew: *mut sDot11fIEQOSCapsAp) {
    core::ptr::write_unaligned(((&raw mut (*(pOld)).r#type)) as *mut u8, (((46 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pOld)).length)) as *mut u8, (((1 as i32)) as u8));
    sSirMacQosInfo::__bf_set_count((((&raw mut (*(pOld)).qosInfo)) as *mut sSirMacQosInfo), sDot11fIEQOSCapsAp::__bf_get_count(((pNew) as *const sDot11fIEQOSCapsAp)));
}

// source line 68
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_qos_caps_station(mut mac: *mut mac_context, mut pOld: *mut sSirMacQosCapabilityStaIE, mut pNew: *mut sDot11fIEQOSCapsStation) {
    core::ptr::write_unaligned(((&raw mut (*(pOld)).r#type)) as *mut u8, (((46 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pOld)).length)) as *mut u8, (((1 as i32)) as u8));
    sSirMacQosInfoStation::__bf_set_moreDataAck((((&raw mut (*(pOld)).qosInfo)) as *mut sSirMacQosInfoStation), sDot11fIEQOSCapsStation::__bf_get_more_data_ack(((pNew) as *const sDot11fIEQOSCapsStation)));
    sSirMacQosInfoStation::__bf_set_maxSpLen((((&raw mut (*(pOld)).qosInfo)) as *mut sSirMacQosInfoStation), sDot11fIEQOSCapsStation::__bf_get_max_sp_length(((pNew) as *const sDot11fIEQOSCapsStation)));
    sSirMacQosInfoStation::__bf_set_qack((((&raw mut (*(pOld)).qosInfo)) as *mut sSirMacQosInfoStation), sDot11fIEQOSCapsStation::__bf_get_qack(((pNew) as *const sDot11fIEQOSCapsStation)));
    sSirMacQosInfoStation::__bf_set_acbe_uapsd((((&raw mut (*(pOld)).qosInfo)) as *mut sSirMacQosInfoStation), sDot11fIEQOSCapsStation::__bf_get_acbe_uapsd(((pNew) as *const sDot11fIEQOSCapsStation)));
    sSirMacQosInfoStation::__bf_set_acbk_uapsd((((&raw mut (*(pOld)).qosInfo)) as *mut sSirMacQosInfoStation), sDot11fIEQOSCapsStation::__bf_get_acbk_uapsd(((pNew) as *const sDot11fIEQOSCapsStation)));
    sSirMacQosInfoStation::__bf_set_acvi_uapsd((((&raw mut (*(pOld)).qosInfo)) as *mut sSirMacQosInfoStation), sDot11fIEQOSCapsStation::__bf_get_acvi_uapsd(((pNew) as *const sDot11fIEQOSCapsStation)));
    sSirMacQosInfoStation::__bf_set_acvo_uapsd((((&raw mut (*(pOld)).qosInfo)) as *mut sSirMacQosInfoStation), sDot11fIEQOSCapsStation::__bf_get_acvo_uapsd(((pNew) as *const sDot11fIEQOSCapsStation)));
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_wpa(mut mac: *mut mac_context, mut pOld: *mut sSirMacWpaInfo, mut pNew: *mut sDot11fIEWPA) -> u32 {
    let mut buffer: [u8; 257] = core::mem::zeroed::<[u8; 257]>();
    let mut status: u32 = 0 as u32;
    let mut written: u32 = (0 as u32);
    let mut nbuffer: u32 = (((257 as i32)) as u32);
    status = dot11f_pack_ie_wpa(((mac) as *mut core::ffi::c_void), pNew, (((&raw mut (buffer))) as *mut u8), nbuffer, (((&raw mut (written))) as *mut u32));
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to re-pack the WPA IE (0x%0x8)\0".as_ptr()) as *const u8), ((b"convert_wpa\0".as_ptr()) as *const u8), status);
        return (((16 as i32)) as u32);
    }
    core::ptr::write_unaligned(((&raw mut (*(pOld)).length)) as *mut u8, ((((((((written) as u8)) as i32)).wrapping_sub((2 as i32)))) as u8));
    qdf_mem_copy((((((&raw mut (*(pOld)).info)) as *mut u8)) as *mut core::ffi::c_void), ((((((&raw mut (buffer))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(pOld)).length)) as *const u8)) as u32));
    return (0 as u32);
}

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_wpa_opaque(mut mac: *mut mac_context, mut pOld: *mut sSirMacWpaInfo, mut pNew: *mut sDot11fIEWPAOpaque) -> u32 {
    core::ptr::write_unaligned(((&raw mut (*(pOld)).length)) as *mut u8, (((((((*(pNew)).num_data) as i32)).wrapping_add((4 as i32)))) as u8));
    (*((((&raw mut (*(pOld)).info)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (*(pOld)).info)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((80 as i32)) as u8);
    (*((((&raw mut (*(pOld)).info)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((242 as i32)) as u8);
    (*((((&raw mut (*(pOld)).info)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((1 as i32)) as u8);
    qdf_mem_copy(((((((&raw mut (*(pOld)).info)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*(pNew)).data)) as *mut u8)) as *const core::ffi::c_void), (((*(pNew)).num_data) as u32));
    return (0 as u32);
}

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_wapi_opaque(mut mac: *mut mac_context, mut pOld: *mut sSirMacWapiInfo, mut pNew: *mut sDot11fIEWAPIOpaque) -> u32 {
    core::ptr::write_unaligned(((&raw mut (*(pOld)).length)) as *mut u8, (*(pNew)).num_data);
    qdf_mem_copy((((((&raw mut (*(pOld)).info)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pNew)).data)) as *mut u8)) as *const core::ffi::c_void), (((*(pNew)).num_data) as u32));
    return (0 as u32);
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_wsc_opaque(mut mac: *mut mac_context, mut pOld: *mut sSirAddie, mut pNew: *mut sDot11fIEWscIEOpaque) -> u32 {
    let mut curAddIELen: u16 = (*(pOld)).length;
    (*(pOld)).length = ((((((((curAddIELen) as i32)).wrapping_add((((*(pNew)).num_data) as i32)))).wrapping_add((6 as i32)))) as u16);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((221 as i32)) as u8);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((((((*(pNew)).num_data) as i32)).wrapping_add((4 as i32)))) as u8);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (0 as u8);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((80 as i32)) as u8);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((242 as i32)) as u8);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((4 as i32)) as u8);
    qdf_mem_copy(((((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset((((curAddIELen) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*(pNew)).data)) as *mut u8)) as *const core::ffi::c_void), (((*(pNew)).num_data) as u32));
    return (0 as u32);
}

// source line 152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_p2p_opaque(mut mac: *mut mac_context, mut pOld: *mut sSirAddie, mut pNew: *mut sDot11fIEP2PIEOpaque) -> u32 {
    let mut curAddIELen: u16 = (*(pOld)).length;
    (*(pOld)).length = ((((((((curAddIELen) as i32)).wrapping_add((((*(pNew)).num_data) as i32)))).wrapping_add((6 as i32)))) as u16);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((221 as i32)) as u8);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((((((*(pNew)).num_data) as i32)).wrapping_add((4 as i32)))) as u8);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((80 as i32)) as u8);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((111 as i32)) as u8);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((154 as i32)) as u8);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((9 as i32)) as u8);
    qdf_mem_copy(((((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset((((curAddIELen) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*(pNew)).data)) as *mut u8)) as *const core::ffi::c_void), (((*(pNew)).num_data) as u32));
    return (0 as u32);
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_p2p2_opaque(mut mac: *mut mac_context, mut pOld: *mut sSirAddie, mut pNew: *mut sDot11fIEP2P2IEOpaque) -> u32 {
    let mut curAddIELen: u16 = (*(pOld)).length;
    (*(pOld)).length = ((((((((((curAddIELen) as i32)).wrapping_add((((*(pNew)).num_data) as i32)))).wrapping_add((4 as i32)))).wrapping_add((2 as i32)))) as u16);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((221 as i32)) as u8);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((((((*(pNew)).num_data) as i32)).wrapping_add((4 as i32)))) as u8);
    qdf_mem_copy(((((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset((((curAddIELen) as i32)) as isize)) as *mut core::ffi::c_void), ((b"Po\xef\xbf\xbd(\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u32));
    { let __old = curAddIELen; let __nv = __old.wrapping_add((((4 as i32)) as u16)); curAddIELen = __nv; __nv };
    qdf_mem_copy(((((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset((((curAddIELen) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*(pNew)).data)) as *mut u8)) as *const core::ffi::c_void), (((*(pNew)).num_data) as u32));
    return (0 as u32);
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_wfd_opaque(mut mac: *mut mac_context, mut pOld: *mut sSirAddie, mut pNew: *mut sDot11fIEWFDIEOpaque) -> u32 {
    let mut curAddIELen: u16 = (*(pOld)).length;
    (*(pOld)).length = ((((((((curAddIELen) as i32)).wrapping_add((((*(pNew)).num_data) as i32)))).wrapping_add((6 as i32)))) as u16);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((221 as i32)) as u8);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((((((*(pNew)).num_data) as i32)).wrapping_add((4 as i32)))) as u8);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((80 as i32)) as u8);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((111 as i32)) as u8);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((154 as i32)) as u8);
    (*((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset(({ let __old = curAddIELen; let __nv = (__old).wrapping_add(1); curAddIELen = __nv; __old }) as isize)) = (((10 as i32)) as u8);
    qdf_mem_copy(((((((&raw mut (*(pOld)).addIEdata)) as *mut u8)).wrapping_offset((((curAddIELen) as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*(pNew)).data)) as *mut u8)) as *const core::ffi::c_void), (((*(pNew)).num_data) as u32));
    return (0 as u32);
}

// source line 213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_rsn(mut mac: *mut mac_context, mut pOld: *mut sSirMacWpaInfo, mut pNew: *mut sDot11fIERSN) -> u32 {
    let mut buffer: [u8; 257] = core::mem::zeroed::<[u8; 257]>();
    let mut status: u32 = 0 as u32;
    let mut written: u32 = (0 as u32);
    let mut nbuffer: u32 = (((257 as i32)) as u32);
    status = dot11f_pack_ie_rsn(((mac) as *mut core::ffi::c_void), pNew, (((&raw mut (buffer))) as *mut u8), nbuffer, (((&raw mut (written))) as *mut u32));
    if (((status) & ((((268435456 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to re-pack the RSN IE (0x%0x8)\0".as_ptr()) as *const u8), ((b"convert_rsn\0".as_ptr()) as *const u8), status);
        return (((16 as i32)) as u32);
    }
    core::ptr::write_unaligned(((&raw mut (*(pOld)).length)) as *mut u8, ((((((((written) as u8)) as i32)).wrapping_sub((2 as i32)))) as u8));
    qdf_mem_copy((((((&raw mut (*(pOld)).info)) as *mut u8)) as *mut core::ffi::c_void), ((((((&raw mut (buffer))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(pOld)).length)) as *const u8)) as u32));
    return (0 as u32);
}

// source line 231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_rsn_opaque(mut mac: *mut mac_context, mut pOld: *mut sSirMacWpaInfo, mut pNew: *mut sDot11fIERSNOpaque) -> u32 {
    core::ptr::write_unaligned(((&raw mut (*(pOld)).length)) as *mut u8, (*(pNew)).num_data);
    qdf_mem_copy((((((&raw mut (*(pOld)).info)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pNew)).data)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(pOld)).length)) as *const u8)) as u32));
    return (0 as u32);
}

// source line 242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_power_caps(mut mac: *mut mac_context, mut pOld: *mut sSirMacPowerCapabilityIE, mut pNew: *mut sDot11fIEPowerCaps) {
    (*(pOld)).r#type = (((33 as i32)) as u8);
    (*(pOld)).length = (((2 as i32)) as u8);
    (*(pOld)).minTxPower = (*(pNew)).minTxPower;
    (*(pOld)).maxTxPower = (*(pNew)).maxTxPower;
}

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_supp_channels(mut mac: *mut mac_context, mut pOld: *mut sSirMacSupportedChannelIE, mut pNew: *mut sDot11fIESuppChannels) {
    (*(pOld)).r#type = (((36 as i32)) as u8);
    (*(pOld)).length = (((((((*(pNew)).num_bands) as i32)).wrapping_mul((2 as i32)))) as u8);
    qdf_mem_copy((((((&raw mut (*(pOld)).supportedChannels)) as *mut u8)) as *mut core::ffi::c_void), (((((((&raw mut (*(pNew)).bands)) as *mut [u8; 2])) as *mut u8)) as *const core::ffi::c_void), (((*(pOld)).length) as u32));
}

// source line 262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_cf_params(mut mac: *mut mac_context, mut pOld: *mut sSirMacCfParamSet, mut pNew: *mut sDot11fIECFParams) {
    core::ptr::write_unaligned(((&raw mut (*(pOld)).cfpCount)) as *mut u8, (*(pNew)).cfp_count);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).cfpPeriod)) as *mut u8, (*(pNew)).cfp_period);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).cfpMaxDuration)) as *mut u16, (*(pNew)).cfp_maxduration);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).cfpDurRemaining)) as *mut u16, (*(pNew)).cfp_durremaining);
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_fh_params(mut mac: *mut mac_context, mut pOld: *mut sSirMacFHParamSet, mut pNew: *mut sDot11fIEFHParamSet) {
    (*(pOld)).dwellTime = (*(pNew)).dwell_time;
    (*(pOld)).hopSet = (*(pNew)).hop_set;
    (*(pOld)).hopPattern = (*(pNew)).hop_pattern;
    (*(pOld)).hopIndex = (*(pNew)).hop_index;
}

// source line 280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_tim(mut mac: *mut mac_context, mut pOld: *mut sSirMacTim, mut pNew: *mut sDot11fIETIM) {
    core::ptr::write_unaligned(((&raw mut (*(pOld)).dtimCount)) as *mut u8, (*(pNew)).dtim_count);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).dtimPeriod)) as *mut u8, (*(pNew)).dtim_period);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).bitmapControl)) as *mut u8, (*(pNew)).bmpctl);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).bitmapLength)) as *mut u8, (*(pNew)).num_vbmp);
    qdf_mem_copy((((((&raw mut (*(pOld)).bitmap)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pNew)).vbmp)) as *mut u8)) as *const core::ffi::c_void), (((*(pNew)).num_vbmp) as u32));
}

// source line 290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_country(mut mac: *mut mac_context, mut pOld: *mut sSirCountryInformation, mut pNew: *mut sDot11fIECountry) {
    let mut i: u8 = (0 as u8);
    qdf_mem_copy((((((&raw mut (*(pOld)).countryString)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pNew)).country)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    (*(pOld)).numIntervals = (*(pNew)).num_more_triplets;
    ((*((((&raw mut (*(pOld)).channelTransmitPower)) as *mut channelPowerLim)).wrapping_offset((i) as isize))).channelNumber = (*((((&raw mut (*(pNew)).first_triplet)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
    ((*((((&raw mut (*(pOld)).channelTransmitPower)) as *mut channelPowerLim)).wrapping_offset((i) as isize))).numChannel = (*((((&raw mut (*(pNew)).first_triplet)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
    ((*((((&raw mut (*(pOld)).channelTransmitPower)) as *mut channelPowerLim)).wrapping_offset((i) as isize))).maxTransmitPower = (*((((&raw mut (*(pNew)).first_triplet)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(pNew)).num_more_triplets) as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(pOld)).channelTransmitPower)) as *mut channelPowerLim)).wrapping_offset((((((i) as i32)).wrapping_add((1 as i32)))) as isize))).channelNumber = (*((((((((&raw mut (*(pNew)).more_triplets)) as *mut [u8; 3])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
            ((*((((&raw mut (*(pOld)).channelTransmitPower)) as *mut channelPowerLim)).wrapping_offset((((((i) as i32)).wrapping_add((1 as i32)))) as isize))).numChannel = (*((((((((&raw mut (*(pNew)).more_triplets)) as *mut [u8; 3])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
            ((*((((&raw mut (*(pOld)).channelTransmitPower)) as *mut channelPowerLim)).wrapping_offset((((((i) as i32)).wrapping_add((1 as i32)))) as isize))).maxTransmitPower = (*((((((((&raw mut (*(pNew)).more_triplets)) as *mut [u8; 3])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        }
    }
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_wmm_params(mut mac: *mut mac_context, mut pOld: *mut sSirMacEdcaParamSetIE, mut pNew: *mut sDot11fIEWMMParams) {
    core::ptr::write_unaligned(((&raw mut (*(pOld)).r#type)) as *mut u8, (((221 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pOld)).length)) as *mut u8, (((24 as i32)) as u8));
    qdf_mem_copy((((((((&raw mut (*(pOld)).qosInfo)) as *mut sSirMacQosInfo)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pNew)).qosInfo)) as *mut u8)) as *const core::ffi::c_void), (((1 as i32)) as u32));
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut (*(((&raw mut (*(pOld)).acbe)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acbe_aifsn(((pNew) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut (*(((&raw mut (*(pOld)).acbe)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acbe_acm(((pNew) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut (*(((&raw mut (*(pOld)).acbe)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acbe_aci(((pNew) as *const sDot11fIEWMMParams)));
    sSirMacCW::__bf_set_min((((&raw mut (*(((&raw mut (*(pOld)).acbe)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEWMMParams::__bf_get_acbe_acwmin(((pNew) as *const sDot11fIEWMMParams)));
    sSirMacCW::__bf_set_max((((&raw mut (*(((&raw mut (*(pOld)).acbe)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEWMMParams::__bf_get_acbe_acwmax(((pNew) as *const sDot11fIEWMMParams)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).acbe)) as *mut sSirMacEdcaParamRecord)).txoplimit)) as *mut u16, (*(pNew)).acbe_txoplimit);
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut (*(((&raw mut (*(pOld)).acbk)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acbk_aifsn(((pNew) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut (*(((&raw mut (*(pOld)).acbk)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acbk_acm(((pNew) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut (*(((&raw mut (*(pOld)).acbk)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acbk_aci(((pNew) as *const sDot11fIEWMMParams)));
    sSirMacCW::__bf_set_min((((&raw mut (*(((&raw mut (*(pOld)).acbk)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEWMMParams::__bf_get_acbk_acwmin(((pNew) as *const sDot11fIEWMMParams)));
    sSirMacCW::__bf_set_max((((&raw mut (*(((&raw mut (*(pOld)).acbk)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEWMMParams::__bf_get_acbk_acwmax(((pNew) as *const sDot11fIEWMMParams)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).acbk)) as *mut sSirMacEdcaParamRecord)).txoplimit)) as *mut u16, (*(pNew)).acbk_txoplimit);
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut (*(((&raw mut (*(pOld)).acvi)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acvi_aifsn(((pNew) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut (*(((&raw mut (*(pOld)).acvi)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acvi_acm(((pNew) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut (*(((&raw mut (*(pOld)).acvi)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acvi_aci(((pNew) as *const sDot11fIEWMMParams)));
    sSirMacCW::__bf_set_min((((&raw mut (*(((&raw mut (*(pOld)).acvi)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEWMMParams::__bf_get_acvi_acwmin(((pNew) as *const sDot11fIEWMMParams)));
    sSirMacCW::__bf_set_max((((&raw mut (*(((&raw mut (*(pOld)).acvi)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEWMMParams::__bf_get_acvi_acwmax(((pNew) as *const sDot11fIEWMMParams)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).acvi)) as *mut sSirMacEdcaParamRecord)).txoplimit)) as *mut u16, (*(pNew)).acvi_txoplimit);
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut (*(((&raw mut (*(pOld)).acvo)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acvo_aifsn(((pNew) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut (*(((&raw mut (*(pOld)).acvo)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acvo_acm(((pNew) as *const sDot11fIEWMMParams)));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut (*(((&raw mut (*(pOld)).acvo)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEWMMParams::__bf_get_acvo_aci(((pNew) as *const sDot11fIEWMMParams)));
    sSirMacCW::__bf_set_min((((&raw mut (*(((&raw mut (*(pOld)).acvo)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEWMMParams::__bf_get_acvo_acwmin(((pNew) as *const sDot11fIEWMMParams)));
    sSirMacCW::__bf_set_max((((&raw mut (*(((&raw mut (*(pOld)).acvo)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEWMMParams::__bf_get_acvo_acwmax(((pNew) as *const sDot11fIEWMMParams)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).acvo)) as *mut sSirMacEdcaParamRecord)).txoplimit)) as *mut u16, (*(pNew)).acvo_txoplimit);
}

// source line 351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_erp_info(mut mac: *mut mac_context, mut pOld: *mut sSirMacErpInfo, mut pNew: *mut sDot11fIEERPInfo) {
    sSirMacErpInfo::__bf_set_nonErpPresent(((pOld) as *mut sSirMacErpInfo), sDot11fIEERPInfo::__bf_get_non_erp_present(((pNew) as *const sDot11fIEERPInfo)));
    sSirMacErpInfo::__bf_set_useProtection(((pOld) as *mut sSirMacErpInfo), sDot11fIEERPInfo::__bf_get_use_prot(((pNew) as *const sDot11fIEERPInfo)));
    sSirMacErpInfo::__bf_set_barkerPreambleMode(((pOld) as *mut sSirMacErpInfo), sDot11fIEERPInfo::__bf_get_barker_preamble(((pNew) as *const sDot11fIEERPInfo)));
}

// source line 359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_edca_param(mut mac: *mut mac_context, mut pOld: *mut sSirMacEdcaParamSetIE, mut pNew: *mut sDot11fIEEDCAParamSet) {
    core::ptr::write_unaligned(((&raw mut (*(pOld)).r#type)) as *mut u8, (((12 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pOld)).length)) as *mut u8, (((20 as i32)) as u8));
    qdf_mem_copy((((((((&raw mut (*(pOld)).qosInfo)) as *mut sSirMacQosInfo)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pNew)).qos)) as *mut u8)) as *const core::ffi::c_void), (((1 as i32)) as u32));
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut (*(((&raw mut (*(pOld)).acbe)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEEDCAParamSet::__bf_get_acbe_aifsn(((pNew) as *const sDot11fIEEDCAParamSet)));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut (*(((&raw mut (*(pOld)).acbe)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEEDCAParamSet::__bf_get_acbe_acm(((pNew) as *const sDot11fIEEDCAParamSet)));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut (*(((&raw mut (*(pOld)).acbe)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEEDCAParamSet::__bf_get_acbe_aci(((pNew) as *const sDot11fIEEDCAParamSet)));
    sSirMacCW::__bf_set_min((((&raw mut (*(((&raw mut (*(pOld)).acbe)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEEDCAParamSet::__bf_get_acbe_acwmin(((pNew) as *const sDot11fIEEDCAParamSet)));
    sSirMacCW::__bf_set_max((((&raw mut (*(((&raw mut (*(pOld)).acbe)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEEDCAParamSet::__bf_get_acbe_acwmax(((pNew) as *const sDot11fIEEDCAParamSet)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).acbe)) as *mut sSirMacEdcaParamRecord)).txoplimit)) as *mut u16, (*(pNew)).acbe_txoplimit);
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut (*(((&raw mut (*(pOld)).acbk)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEEDCAParamSet::__bf_get_acbk_aifsn(((pNew) as *const sDot11fIEEDCAParamSet)));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut (*(((&raw mut (*(pOld)).acbk)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEEDCAParamSet::__bf_get_acbk_acm(((pNew) as *const sDot11fIEEDCAParamSet)));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut (*(((&raw mut (*(pOld)).acbk)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEEDCAParamSet::__bf_get_acbk_aci(((pNew) as *const sDot11fIEEDCAParamSet)));
    sSirMacCW::__bf_set_min((((&raw mut (*(((&raw mut (*(pOld)).acbk)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEEDCAParamSet::__bf_get_acbk_acwmin(((pNew) as *const sDot11fIEEDCAParamSet)));
    sSirMacCW::__bf_set_max((((&raw mut (*(((&raw mut (*(pOld)).acbk)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEEDCAParamSet::__bf_get_acbk_acwmax(((pNew) as *const sDot11fIEEDCAParamSet)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).acbk)) as *mut sSirMacEdcaParamRecord)).txoplimit)) as *mut u16, (*(pNew)).acbk_txoplimit);
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut (*(((&raw mut (*(pOld)).acvi)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEEDCAParamSet::__bf_get_acvi_aifsn(((pNew) as *const sDot11fIEEDCAParamSet)));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut (*(((&raw mut (*(pOld)).acvi)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEEDCAParamSet::__bf_get_acvi_acm(((pNew) as *const sDot11fIEEDCAParamSet)));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut (*(((&raw mut (*(pOld)).acvi)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEEDCAParamSet::__bf_get_acvi_aci(((pNew) as *const sDot11fIEEDCAParamSet)));
    sSirMacCW::__bf_set_min((((&raw mut (*(((&raw mut (*(pOld)).acvi)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEEDCAParamSet::__bf_get_acvi_acwmin(((pNew) as *const sDot11fIEEDCAParamSet)));
    sSirMacCW::__bf_set_max((((&raw mut (*(((&raw mut (*(pOld)).acvi)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEEDCAParamSet::__bf_get_acvi_acwmax(((pNew) as *const sDot11fIEEDCAParamSet)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).acvi)) as *mut sSirMacEdcaParamRecord)).txoplimit)) as *mut u16, (*(pNew)).acvi_txoplimit);
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut (*(((&raw mut (*(pOld)).acvo)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEEDCAParamSet::__bf_get_acvo_aifsn(((pNew) as *const sDot11fIEEDCAParamSet)));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut (*(((&raw mut (*(pOld)).acvo)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEEDCAParamSet::__bf_get_acvo_acm(((pNew) as *const sDot11fIEEDCAParamSet)));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut (*(((&raw mut (*(pOld)).acvo)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEEDCAParamSet::__bf_get_acvo_aci(((pNew) as *const sDot11fIEEDCAParamSet)));
    sSirMacCW::__bf_set_min((((&raw mut (*(((&raw mut (*(pOld)).acvo)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEEDCAParamSet::__bf_get_acvo_acwmin(((pNew) as *const sDot11fIEEDCAParamSet)));
    sSirMacCW::__bf_set_max((((&raw mut (*(((&raw mut (*(pOld)).acvo)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEEDCAParamSet::__bf_get_acvo_acwmax(((pNew) as *const sDot11fIEEDCAParamSet)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).acvo)) as *mut sSirMacEdcaParamRecord)).txoplimit)) as *mut u16, (*(pNew)).acvo_txoplimit);
}

// source line 398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_mu_edca_param(mut mac_ctx: *mut mac_context, mut mu_edca: *mut sSirMacEdcaParamSetIE, mut ie: *mut sDot11fIEmu_edca_param_set) {
    qdf_mem_copy((((((((&raw mut (*(mu_edca)).qosInfo)) as *mut sSirMacQosInfo)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(ie)).qos)) as *mut u8)) as *const core::ffi::c_void), (((1 as i32)) as u32));
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut (*(((&raw mut (*(mu_edca)).acbe)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEmu_edca_param_set::__bf_get_acbe_aifsn(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut (*(((&raw mut (*(mu_edca)).acbe)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEmu_edca_param_set::__bf_get_acbe_acm(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut (*(((&raw mut (*(mu_edca)).acbe)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEmu_edca_param_set::__bf_get_acbe_aci(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacCW::__bf_set_min((((&raw mut (*(((&raw mut (*(mu_edca)).acbe)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEmu_edca_param_set::__bf_get_acbe_acwmin(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacCW::__bf_set_max((((&raw mut (*(((&raw mut (*(mu_edca)).acbe)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEmu_edca_param_set::__bf_get_acbe_acwmax(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacEdcaParamRecord::__fld_set_mu_edca_timer((((&raw mut (*(mu_edca)).acbe)) as *mut sSirMacEdcaParamRecord), (((*(ie)).acbe_muedca_timer) as u16));
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut (*(((&raw mut (*(mu_edca)).acbk)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEmu_edca_param_set::__bf_get_acbk_aifsn(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut (*(((&raw mut (*(mu_edca)).acbk)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEmu_edca_param_set::__bf_get_acbk_acm(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut (*(((&raw mut (*(mu_edca)).acbk)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEmu_edca_param_set::__bf_get_acbk_aci(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacCW::__bf_set_min((((&raw mut (*(((&raw mut (*(mu_edca)).acbk)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEmu_edca_param_set::__bf_get_acbk_acwmin(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacCW::__bf_set_max((((&raw mut (*(((&raw mut (*(mu_edca)).acbk)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEmu_edca_param_set::__bf_get_acbk_acwmax(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacEdcaParamRecord::__fld_set_mu_edca_timer((((&raw mut (*(mu_edca)).acbk)) as *mut sSirMacEdcaParamRecord), (((*(ie)).acbk_muedca_timer) as u16));
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut (*(((&raw mut (*(mu_edca)).acvi)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEmu_edca_param_set::__bf_get_acvi_aifsn(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut (*(((&raw mut (*(mu_edca)).acvi)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEmu_edca_param_set::__bf_get_acvi_acm(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut (*(((&raw mut (*(mu_edca)).acvi)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEmu_edca_param_set::__bf_get_acvi_aci(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacCW::__bf_set_min((((&raw mut (*(((&raw mut (*(mu_edca)).acvi)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEmu_edca_param_set::__bf_get_acvi_acwmin(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacCW::__bf_set_max((((&raw mut (*(((&raw mut (*(mu_edca)).acvi)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEmu_edca_param_set::__bf_get_acvi_acwmax(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacEdcaParamRecord::__fld_set_mu_edca_timer((((&raw mut (*(mu_edca)).acvi)) as *mut sSirMacEdcaParamRecord), (((*(ie)).acvi_muedca_timer) as u16));
    sSirMacAciAifsn::__bf_set_aifsn((((&raw mut (*(((&raw mut (*(mu_edca)).acvo)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEmu_edca_param_set::__bf_get_acvo_aifsn(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacAciAifsn::__bf_set_acm((((&raw mut (*(((&raw mut (*(mu_edca)).acvo)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEmu_edca_param_set::__bf_get_acvo_acm(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacAciAifsn::__bf_set_aci((((&raw mut (*(((&raw mut (*(mu_edca)).acvo)) as *mut sSirMacEdcaParamRecord)).aci)) as *mut sSirMacAciAifsn), sDot11fIEmu_edca_param_set::__bf_get_acvo_aci(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacCW::__bf_set_min((((&raw mut (*(((&raw mut (*(mu_edca)).acvo)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEmu_edca_param_set::__bf_get_acvo_acwmin(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacCW::__bf_set_max((((&raw mut (*(((&raw mut (*(mu_edca)).acvo)) as *mut sSirMacEdcaParamRecord)).cw)) as *mut sSirMacCW), sDot11fIEmu_edca_param_set::__bf_get_acvo_acwmax(((ie) as *const sDot11fIEmu_edca_param_set)));
    sSirMacEdcaParamRecord::__fld_set_mu_edca_timer((((&raw mut (*(mu_edca)).acvo)) as *mut sSirMacEdcaParamRecord), (((*(ie)).acvo_muedca_timer) as u16));
}

// source line 434
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_tspec(mut mac: *mut mac_context, mut pOld: *mut mac_tspec_ie, mut pNew: *mut sDot11fIETSPEC) {
    mac_ts_info_tfc::__bf_set_trafficType((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *mut mac_ts_info_tfc), sDot11fIETSPEC::__bf_get_traffic_type(((pNew) as *const sDot11fIETSPEC)));
    mac_ts_info_tfc::__bf_set_tsid((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *mut mac_ts_info_tfc), sDot11fIETSPEC::__bf_get_tsid(((pNew) as *const sDot11fIETSPEC)));
    mac_ts_info_tfc::__bf_set_direction((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *mut mac_ts_info_tfc), sDot11fIETSPEC::__bf_get_direction(((pNew) as *const sDot11fIETSPEC)));
    mac_ts_info_tfc::__bf_set_accessPolicy((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *mut mac_ts_info_tfc), sDot11fIETSPEC::__bf_get_access_policy(((pNew) as *const sDot11fIETSPEC)));
    mac_ts_info_tfc::__bf_set_aggregation((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *mut mac_ts_info_tfc), sDot11fIETSPEC::__bf_get_aggregation(((pNew) as *const sDot11fIETSPEC)));
    mac_ts_info_tfc::__bf_set_psb((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *mut mac_ts_info_tfc), sDot11fIETSPEC::__bf_get_psb(((pNew) as *const sDot11fIETSPEC)));
    mac_ts_info_tfc::__bf_set_userPrio((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *mut mac_ts_info_tfc), sDot11fIETSPEC::__bf_get_user_priority(((pNew) as *const sDot11fIETSPEC)));
    mac_ts_info_tfc::__bf_set_ackPolicy((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *mut mac_ts_info_tfc), sDot11fIETSPEC::__bf_get_tsinfo_ack_pol(((pNew) as *const sDot11fIETSPEC)));
    mac_ts_info_sch::__bf_set_schedule((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).schedule)) as *mut mac_ts_info_sch), sDot11fIETSPEC::__bf_get_schedule(((pNew) as *const sDot11fIETSPEC)));
    core::ptr::write_unaligned(((&raw mut (*(pOld)).nomMsduSz)) as *mut u16, sDot11fIETSPEC::__bf_get_size(((pNew) as *const sDot11fIETSPEC)));
    core::ptr::write_unaligned(((&raw mut (*(pOld)).maxMsduSz)) as *mut u16, (*(pNew)).max_msdu_size);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).minSvcInterval)) as *mut u32, (*(pNew)).min_service_int);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).maxSvcInterval)) as *mut u32, (*(pNew)).max_service_int);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).inactInterval)) as *mut u32, (*(pNew)).inactivity_int);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).suspendInterval)) as *mut u32, (*(pNew)).suspension_int);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).svcStartTime)) as *mut u32, (*(pNew)).service_start_time);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).minDataRate)) as *mut u32, (*(pNew)).min_data_rate);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).meanDataRate)) as *mut u32, (*(pNew)).mean_data_rate);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).peakDataRate)) as *mut u32, (*(pNew)).peak_data_rate);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).maxBurstSz)) as *mut u32, (*(pNew)).burst_size);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).delayBound)) as *mut u32, (*(pNew)).delay_bound);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).minPhyRate)) as *mut u32, (*(pNew)).min_phy_rate);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).surplusBw)) as *mut u16, (*(pNew)).surplus_bw_allowance);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).mediumTime)) as *mut u16, (*(pNew)).medium_time);
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_tclas(mut mac: *mut mac_context, mut pOld: *mut sSirTclasInfo, mut pNew: *mut sDot11fIETCLAS) -> u32 {
    let mut length: u32 = (0 as u32);
    if (((dot11f_get_packed_ietclas(((mac) as *mut core::ffi::c_void), pNew, (((&raw mut (length))) as *mut u32))) & ((((268435456 as i32)) as u32)))) != 0 {
        return (((16 as i32)) as u32);
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).tclas)) as *mut sSirMacTclasIE)).r#type)) as *mut u8, (((14 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).tclas)) as *mut sSirMacTclasIE)).length)) as *mut u8, ((length) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).tclas)) as *mut sSirMacTclasIE)).userPrio)) as *mut u8, (*(pNew)).user_priority);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).tclas)) as *mut sSirMacTclasIE)).classifierType)) as *mut u8, (*(pNew)).classifier_type);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).tclas)) as *mut sSirMacTclasIE)).classifierMask)) as *mut u8, (*(pNew)).classifier_mask);
    match (((((*(pNew)).classifier_type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            qdf_mem_copy((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).eth)) as *mut sSirMacTclasParamEthernet)).srcAddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*(pNew)).info).EthParams).source)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).eth)) as *mut sSirMacTclasParamEthernet)).dstAddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*(pNew)).info).EthParams).dest)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).eth)) as *mut sSirMacTclasParamEthernet)).r#type)) as *mut u16, (((*(pNew)).info).EthParams).r#type);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            core::ptr::write_unaligned(((&raw mut (*(pOld)).version)) as *mut u8, (((*(pNew)).info).IpParams).version);
            if (((4 as i32)) == ((((((*(pNew)).info).IpParams).version) as i32))) {
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).version)) as *mut u8, (((4 as i32)) as u8));
                qdf_mem_copy((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).srcIpAddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((((*(pNew)).info).IpParams).params).IpV4Params).source)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                qdf_mem_copy((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).dstIpAddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((((*(pNew)).info).IpParams).params).IpV4Params).dest)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).srcPort)) as *mut u16, (((((*(pNew)).info).IpParams).params).IpV4Params).src_port);
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).dstPort)) as *mut u16, (((((*(pNew)).info).IpParams).params).IpV4Params).dest_port);
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).dscp)) as *mut u8, (((((*(pNew)).info).IpParams).params).IpV4Params).DSCP);
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).protocol)) as *mut u8, (((((*(pNew)).info).IpParams).params).IpV4Params).proto);
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).rsvd)) as *mut u8, (((((*(pNew)).info).IpParams).params).IpV4Params).reserved);
            } else {
                if (((6 as i32)) == ((((((*(pNew)).info).IpParams).version) as i32))) {
                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).version)) as *mut u8, (((6 as i32)) as u8));
                    qdf_mem_copy((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).srcIpAddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((((*(pNew)).info).IpParams).params).IpV6Params).source)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
                    qdf_mem_copy((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).dstIpAddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((((*(pNew)).info).IpParams).params).IpV6Params).dest)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).srcPort)) as *mut u16, (((((*(pNew)).info).IpParams).params).IpV6Params).src_port);
                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).dstPort)) as *mut u16, (((((*(pNew)).info).IpParams).params).IpV6Params).dest_port);
                    qdf_mem_copy((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).flowLabel)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((((*(pNew)).info).IpParams).params).IpV6Params).flow_label)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
                } else {
                    return (((16 as i32)) as u32);
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).t8021dq)) as *mut sSirMacTclasParam8021dq)).tag)) as *mut u16, (((*(pNew)).info).Params8021dq).tag_type);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_wmmtspec(mut mac: *mut mac_context, mut pOld: *mut mac_tspec_ie, mut pNew: *mut sDot11fIEWMMTSPEC) {
    mac_ts_info_tfc::__bf_set_trafficType((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *mut mac_ts_info_tfc), sDot11fIEWMMTSPEC::__bf_get_traffic_type(((pNew) as *const sDot11fIEWMMTSPEC)));
    mac_ts_info_tfc::__bf_set_tsid((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *mut mac_ts_info_tfc), sDot11fIEWMMTSPEC::__bf_get_tsid(((pNew) as *const sDot11fIEWMMTSPEC)));
    mac_ts_info_tfc::__bf_set_direction((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *mut mac_ts_info_tfc), sDot11fIEWMMTSPEC::__bf_get_direction(((pNew) as *const sDot11fIEWMMTSPEC)));
    mac_ts_info_tfc::__bf_set_accessPolicy((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *mut mac_ts_info_tfc), sDot11fIEWMMTSPEC::__bf_get_access_policy(((pNew) as *const sDot11fIEWMMTSPEC)));
    mac_ts_info_tfc::__bf_set_aggregation((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *mut mac_ts_info_tfc), sDot11fIEWMMTSPEC::__bf_get_aggregation(((pNew) as *const sDot11fIEWMMTSPEC)));
    mac_ts_info_tfc::__bf_set_psb((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *mut mac_ts_info_tfc), sDot11fIEWMMTSPEC::__bf_get_psb(((pNew) as *const sDot11fIEWMMTSPEC)));
    mac_ts_info_tfc::__bf_set_userPrio((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *mut mac_ts_info_tfc), sDot11fIEWMMTSPEC::__bf_get_user_priority(((pNew) as *const sDot11fIEWMMTSPEC)));
    mac_ts_info_tfc::__bf_set_ackPolicy((((&raw mut (*(((&raw mut (*(pOld)).tsinfo)) as *mut mac_ts_info)).traffic)) as *mut mac_ts_info_tfc), sDot11fIEWMMTSPEC::__bf_get_tsinfo_ack_pol(((pNew) as *const sDot11fIEWMMTSPEC)));
    core::ptr::write_unaligned(((&raw mut (*(pOld)).nomMsduSz)) as *mut u16, ((((((((sDot11fIEWMMTSPEC::__bf_get_fixed(((pNew) as *const sDot11fIEWMMTSPEC))) as i32)) << (((15 as i32)) as u32))) | (((sDot11fIEWMMTSPEC::__bf_get_size(((pNew) as *const sDot11fIEWMMTSPEC))) as i32)))) as u16));
    core::ptr::write_unaligned(((&raw mut (*(pOld)).maxMsduSz)) as *mut u16, (*(pNew)).max_msdu_size);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).minSvcInterval)) as *mut u32, (*(pNew)).min_service_int);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).maxSvcInterval)) as *mut u32, (*(pNew)).max_service_int);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).inactInterval)) as *mut u32, (*(pNew)).inactivity_int);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).suspendInterval)) as *mut u32, (*(pNew)).suspension_int);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).svcStartTime)) as *mut u32, (*(pNew)).service_start_time);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).minDataRate)) as *mut u32, (*(pNew)).min_data_rate);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).meanDataRate)) as *mut u32, (*(pNew)).mean_data_rate);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).peakDataRate)) as *mut u32, (*(pNew)).peak_data_rate);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).maxBurstSz)) as *mut u32, (*(pNew)).burst_size);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).delayBound)) as *mut u32, (*(pNew)).delay_bound);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).minPhyRate)) as *mut u32, (*(pNew)).min_phy_rate);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).surplusBw)) as *mut u16, (*(pNew)).surplus_bw_allowance);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).mediumTime)) as *mut u16, (*(pNew)).medium_time);
}

// source line 569
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_wmmtclas(mut mac: *mut mac_context, mut pOld: *mut sSirTclasInfo, mut pNew: *mut sDot11fIEWMMTCLAS) -> u32 {
    let mut length: u32 = (0 as u32);
    if (((dot11f_get_packed_iewmmtclas(((mac) as *mut core::ffi::c_void), pNew, (((&raw mut (length))) as *mut u32))) & ((((268435456 as i32)) as u32)))) != 0 {
        return (((16 as i32)) as u32);
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).tclas)) as *mut sSirMacTclasIE)).r#type)) as *mut u8, (((221 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).tclas)) as *mut sSirMacTclasIE)).length)) as *mut u8, ((length) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).tclas)) as *mut sSirMacTclasIE)).userPrio)) as *mut u8, (*(pNew)).user_priority);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).tclas)) as *mut sSirMacTclasIE)).classifierType)) as *mut u8, (*(pNew)).classifier_type);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pOld)).tclas)) as *mut sSirMacTclasIE)).classifierMask)) as *mut u8, (*(pNew)).classifier_mask);
    match (((((*(pNew)).classifier_type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            qdf_mem_copy((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).eth)) as *mut sSirMacTclasParamEthernet)).srcAddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*(pNew)).info).EthParams).source)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).eth)) as *mut sSirMacTclasParamEthernet)).dstAddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*(pNew)).info).EthParams).dest)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).eth)) as *mut sSirMacTclasParamEthernet)).r#type)) as *mut u16, (((*(pNew)).info).EthParams).r#type);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            core::ptr::write_unaligned(((&raw mut (*(pOld)).version)) as *mut u8, (((*(pNew)).info).IpParams).version);
            if (((4 as i32)) == ((((((*(pNew)).info).IpParams).version) as i32))) {
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).version)) as *mut u8, (((4 as i32)) as u8));
                qdf_mem_copy((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).srcIpAddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((((*(pNew)).info).IpParams).params).IpV4Params).source)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                qdf_mem_copy((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).dstIpAddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((((*(pNew)).info).IpParams).params).IpV4Params).dest)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u32));
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).srcPort)) as *mut u16, (((((*(pNew)).info).IpParams).params).IpV4Params).src_port);
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).dstPort)) as *mut u16, (((((*(pNew)).info).IpParams).params).IpV4Params).dest_port);
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).dscp)) as *mut u8, (((((*(pNew)).info).IpParams).params).IpV4Params).DSCP);
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).protocol)) as *mut u8, (((((*(pNew)).info).IpParams).params).IpV4Params).proto);
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv4)) as *mut sSirMacTclasParamIPv4)).rsvd)) as *mut u8, (((((*(pNew)).info).IpParams).params).IpV4Params).reserved);
            } else {
                if (((6 as i32)) == ((((((*(pNew)).info).IpParams).version) as i32))) {
                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).version)) as *mut u8, (((6 as i32)) as u8));
                    qdf_mem_copy((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).srcIpAddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((((*(pNew)).info).IpParams).params).IpV6Params).source)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
                    qdf_mem_copy((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).dstIpAddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((((*(pNew)).info).IpParams).params).IpV6Params).dest)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).srcPort)) as *mut u16, (((((*(pNew)).info).IpParams).params).IpV6Params).src_port);
                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).dstPort)) as *mut u16, (((((*(pNew)).info).IpParams).params).IpV6Params).dest_port);
                    qdf_mem_copy((((((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).ipv6)) as *mut sSirMacTclasParamIPv6)).flowLabel)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((((*(pNew)).info).IpParams).params).IpV6Params).flow_label)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
                } else {
                    return (((16 as i32)) as u32);
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(pOld)).tclasParams)) as *mut __anon_rec_0b6f4d1904ce)).t8021dq)) as *mut sSirMacTclasParam8021dq)).tag)) as *mut u16, (((*(pNew)).info).Params8021dq).tag_type);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (((16 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 645
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_ts_delay(mut mac: *mut mac_context, mut pOld: *mut sSirMacTsDelayIE, mut pNew: *mut sDot11fIETSDelay) {
    core::ptr::write_unaligned(((&raw mut (*(pOld)).r#type)) as *mut u8, (((43 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pOld)).length)) as *mut u8, (((4 as u32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pOld)).delay)) as *mut u32, (*(pNew)).delay);
}

// source line 653
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_schedule(mut mac: *mut mac_context, mut pOld: *mut sSirMacScheduleIE, mut pNew: *mut sDot11fIESchedule) {
    core::ptr::write_unaligned(((&raw mut (*(pOld)).r#type)) as *mut u8, (((15 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pOld)).length)) as *mut u8, (((14 as i32)) as u8));
    sSirMacScheduleInfo::__bf_set_aggregation((((&raw mut (*(pOld)).info)) as *mut sSirMacScheduleInfo), sDot11fIESchedule::__bf_get_aggregation(((pNew) as *const sDot11fIESchedule)));
    sSirMacScheduleInfo::__bf_set_tsid((((&raw mut (*(pOld)).info)) as *mut sSirMacScheduleInfo), sDot11fIESchedule::__bf_get_tsid(((pNew) as *const sDot11fIESchedule)));
    sSirMacScheduleInfo::__bf_set_direction((((&raw mut (*(pOld)).info)) as *mut sSirMacScheduleInfo), sDot11fIESchedule::__bf_get_direction(((pNew) as *const sDot11fIESchedule)));
    core::ptr::write_unaligned(((&raw mut (*(pOld)).svcStartTime)) as *mut u32, (*(pNew)).service_start_time);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).svcInterval)) as *mut u32, (*(pNew)).service_interval);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).specInterval)) as *mut u16, (*(pNew)).spec_interval);
}

// source line 668
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_wmm_schedule(mut mac: *mut mac_context, mut pOld: *mut sSirMacScheduleIE, mut pNew: *mut sDot11fIEWMMSchedule) {
    core::ptr::write_unaligned(((&raw mut (*(pOld)).r#type)) as *mut u8, (((221 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pOld)).length)) as *mut u8, (((20 as i32)) as u8));
    sSirMacScheduleInfo::__bf_set_aggregation((((&raw mut (*(pOld)).info)) as *mut sSirMacScheduleInfo), sDot11fIEWMMSchedule::__bf_get_aggregation(((pNew) as *const sDot11fIEWMMSchedule)));
    sSirMacScheduleInfo::__bf_set_tsid((((&raw mut (*(pOld)).info)) as *mut sSirMacScheduleInfo), sDot11fIEWMMSchedule::__bf_get_tsid(((pNew) as *const sDot11fIEWMMSchedule)));
    sSirMacScheduleInfo::__bf_set_direction((((&raw mut (*(pOld)).info)) as *mut sSirMacScheduleInfo), sDot11fIEWMMSchedule::__bf_get_direction(((pNew) as *const sDot11fIEWMMSchedule)));
    core::ptr::write_unaligned(((&raw mut (*(pOld)).svcStartTime)) as *mut u32, (*(pNew)).service_start_time);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).svcInterval)) as *mut u32, (*(pNew)).service_interval);
    core::ptr::write_unaligned(((&raw mut (*(pOld)).specInterval)) as *mut u16, (*(pNew)).spec_interval);
}

// source line 683
#[unsafe(no_mangle)]
pub unsafe extern "C" fn convert_qos_mapset_frame(mut mac: *mut mac_context, mut qos: *mut qos_map_set, mut dot11f_ie: *mut sDot11fIEQosMapSet) {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = (0 as u8);
    let mut dot11_dscp_exception_sz: u8 = 0 as u8;
    if (((((((*(dot11f_ie)).num_dscp_exceptions) as i32)) < ((16 as i32)))) || (({ let __a: i32 = (((*(dot11f_ie)).num_dscp_exceptions) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"Invalid num_dscp_exceptions %d\0".as_ptr()) as *const u8), (((*(dot11f_ie)).num_dscp_exceptions) as i32));
        return;
    }
    dot11_dscp_exception_sz = (((((((*(dot11f_ie)).num_dscp_exceptions) as i32)).wrapping_sub((16 as i32)))) as u8);
    (*(qos)).num_dscp_exceptions = (({ let __a: i32 = ((dot11_dscp_exception_sz) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    if (((((*(qos)).num_dscp_exceptions) as i32)) > ((21 as i32))) {
        (*(qos)).num_dscp_exceptions = (((21 as i32)) as u8);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as i32)) < ((((*(qos)).num_dscp_exceptions) as i32)))) && (((((j) as i32)) < (((((dot11_dscp_exception_sz) as i32)).wrapping_sub((1 as i32)))))))) { break '__kf_loop_1; }
            (*((((((((&raw mut (*(qos)).dscp_exceptions)) as *mut [u8; 2])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(dot11f_ie)).dscp_exceptions)) as *mut u8)).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize));
            (*((((((((&raw mut (*(qos)).dscp_exceptions)) as *mut [u8; 2])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(dot11f_ie)).dscp_exceptions)) as *mut u8)).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize));
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as i32)) < ((8 as i32)))) && (((((j) as i32)) < ((((((*(dot11f_ie)).num_dscp_exceptions) as i32)).wrapping_sub((1 as i32)))))))) { break '__kf_loop_2; }
            (*((((((((&raw mut (*(qos)).dscp_range)) as *mut [u8; 2])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(dot11f_ie)).dscp_exceptions)) as *mut u8)).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize));
            (*((((((((&raw mut (*(qos)).dscp_range)) as *mut [u8; 2])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(dot11f_ie)).dscp_exceptions)) as *mut u8)).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize));
        }
    }
}

