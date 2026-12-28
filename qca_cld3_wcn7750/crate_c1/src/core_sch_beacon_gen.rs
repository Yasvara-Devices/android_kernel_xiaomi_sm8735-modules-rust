// ===========================================================================
// LAYER 1: Module Core Logic — sch_beacon_gen
// Source: qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/sch/sch_beacon_gen.c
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
    #[unsafe(no_mangle)]
    pub static p2p_oui: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (((80 as i32)) as u8);
__init[1] = (((111 as i32)) as u8);
__init[2] = (((154 as i32)) as u8);
__init[3] = (((9 as i32)) as u8);
__init } };
}
pub use __globals::p2p_oui;

// source line 52
unsafe extern "C" fn sch_get_csa_ecsa_count_offset(mut ie: *const u8, mut ie_len: u32, mut csa_count_offset: *mut u32, mut ecsa_count_offset: *mut u32) {
    let mut ptr: *const u8 = ie;
    let mut elem_id: u8 = 0 as u8;
    let mut elem_len: u16 = 0 as u16;
    let mut offset: u32 = (0 as u32);
    if (!((ie_len) != 0)) {
        return;
    }
    '__kf_loop_1: while ((ie_len) >= ((((2 as i32)) as u32))) {
        elem_id = (*(ptr).wrapping_offset(((0 as i32)) as isize));
        elem_len = (((*(ptr).wrapping_offset(((1 as i32)) as isize))) as u16);
        { let __old = ie_len; let __nv = __old.wrapping_sub((((2 as i32)) as u32)); ie_len = __nv; __nv };
        { let __old = offset; let __nv = __old.wrapping_add((((2 as i32)) as u32)); offset = __nv; __nv };
        if ((((((elem_id) as i32)) == ((37 as i32)))) && (((((elem_len) as i32)) == ((3 as i32))))) {
            (*(csa_count_offset)) = ((offset).wrapping_add((((2 as i32)) as u32)));
        }
        if ((((((elem_id) as i32)) == ((60 as i32)))) && (((((elem_len) as i32)) == ((4 as i32))))) {
            (*(ecsa_count_offset)) = ((offset).wrapping_add((((3 as i32)) as u32)));
        }
        if ((ie_len) < (((elem_len) as u32))) {
            return;
        }
        { let __old = ie_len; let __nv = __old.wrapping_sub(((elem_len) as u32)); ie_len = __nv; __nv };
        { let __old = offset; let __nv = __old.wrapping_add(((elem_len) as u32)); offset = __nv; __nv };
        { let __old = ptr; let __nv = __old.wrapping_offset((((((elem_len) as i32)).wrapping_add((2 as i32)))) as isize); ptr = __nv; __nv };
    }
}

// source line 93
unsafe extern "C" fn lim_update_cu_for_additional_inclusion_type_ie(mut link_ie: *mut mlo_link_ie, mut session: *mut pe_session, mut bcn_2: *mut sDot11fBeacon2, mut bss_param_change: *mut bool) {
    if (qdf_mem_cmp((((((&raw mut (*(link_ie)).link_bss_color_change)) as *mut sDot11fIEbss_color_change)) as *const core::ffi::c_void), (((((&raw mut (*(bcn_2)).bss_color_change)) as *mut sDot11fIEbss_color_change)) as *const core::ffi::c_void), (3u64))) != 0 {
        ((*(session)).mlo_link_info).upt_bcn_mlo_ie = ((1 as i32)) != 0;
        if ((((((*(link_ie)).link_bss_color_change).present) as i32)) != (((((*(bcn_2)).bss_color_change).present) as i32))) {
            (*(bss_param_change)) = ((1 as i32)) != 0;
            wlan_vdev_mlme_op_flags_set((*(session)).vdev, (((1048576 as i32)) as u32));
        }
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_bss_color_change)) as *mut sDot11fIEbss_color_change)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).bss_color_change)) as *mut sDot11fIEbss_color_change)) as *const core::ffi::c_void), (((3u64)) as u32));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d bss color change changed\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(session)).vdev)) as i32));
    }
    if (qdf_mem_cmp((((((&raw mut (*(link_ie)).link_operatingmode)) as *mut sDot11fIEOperatingMode)) as *const core::ffi::c_void), (((((&raw mut (*(bcn_2)).OperatingMode)) as *mut sDot11fIEOperatingMode)) as *const core::ffi::c_void), (2u64))) != 0 {
        ((*(session)).mlo_link_info).upt_bcn_mlo_ie = ((1 as i32)) != 0;
        if ((((((*(link_ie)).link_operatingmode).present) as i32)) != (((((*(bcn_2)).OperatingMode).present) as i32))) {
            (*(bss_param_change)) = ((1 as i32)) != 0;
            wlan_vdev_mlme_op_flags_set((*(session)).vdev, (((1048576 as i32)) as u32));
        }
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_operatingmode)) as *mut sDot11fIEOperatingMode)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).OperatingMode)) as *mut sDot11fIEOperatingMode)) as *const core::ffi::c_void), (((2u64)) as u32));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d operating mode changed\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(session)).vdev)) as i32));
    }
    if (qdf_mem_cmp((((((&raw mut (*(link_ie)).link_widerbwchanswitchann)) as *mut sDot11fIEWiderBWChanSwitchAnn)) as *const core::ffi::c_void), (((((&raw mut (*(bcn_2)).WiderBWChanSwitchAnn)) as *mut sDot11fIEWiderBWChanSwitchAnn)) as *const core::ffi::c_void), (4u64))) != 0 {
        ((*(session)).mlo_link_info).upt_bcn_mlo_ie = ((1 as i32)) != 0;
        if ((((((*(link_ie)).link_widerbwchanswitchann).present) as i32)) != (((((*(bcn_2)).WiderBWChanSwitchAnn).present) as i32))) {
            (*(bss_param_change)) = ((1 as i32)) != 0;
            wlan_vdev_mlme_op_flags_set((*(session)).vdev, (((1048576 as i32)) as u32));
        }
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_widerbwchanswitchann)) as *mut sDot11fIEWiderBWChanSwitchAnn)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).WiderBWChanSwitchAnn)) as *mut sDot11fIEWiderBWChanSwitchAnn)) as *const core::ffi::c_void), (((4u64)) as u32));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d wide bandwidth channel switch changed\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(session)).vdev)) as i32));
    }
}

// source line 161
unsafe extern "C" fn lim_update_link_info(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut bcn_1: *mut sDot11fBeacon1, mut bcn_2: *mut sDot11fBeacon2) {
    let mut link_ie: *mut mlo_link_ie = (((&raw mut ((*(session)).mlo_link_info).link_ie)) as *mut mlo_link_ie);
    let mut offset: u16 = 0 as u16;
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut n_bytes: u32 = 0 as u32;
    let mut bss_param_change: bool = ((0 as i32)) != 0;
    ((*(session)).mlo_link_info).upt_bcn_mlo_ie = ((0 as i32)) != 0;
    if (qdf_mem_cmp((((((&raw mut (*(link_ie)).link_ds)) as *mut sDot11fIEDSParams)) as *const core::ffi::c_void), (((((&raw mut (*(bcn_1)).DSParams)) as *mut sDot11fIEDSParams)) as *const core::ffi::c_void), (2u64))) != 0 {
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_ds)) as *mut sDot11fIEDSParams)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_1)).DSParams)) as *mut sDot11fIEDSParams)) as *const core::ffi::c_void), (((2u64)) as u32));
        bss_param_change = ((1 as i32)) != 0;
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d DSParams changed, critical update\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(session)).vdev)) as i32));
        wlan_vdev_mlme_op_flags_set((*(session)).vdev, (((1048576 as i32)) as u32));
    }
    if (qdf_mem_cmp((((((&raw mut (*(link_ie)).link_wmm_params)) as *mut sDot11fIEWMMParams)) as *const core::ffi::c_void), (((((&raw mut (*(bcn_2)).WMMParams)) as *mut sDot11fIEWMMParams)) as *const core::ffi::c_void), (20u64))) != 0 {
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_wmm_params)) as *mut sDot11fIEWMMParams)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).WMMParams)) as *mut sDot11fIEWMMParams)) as *const core::ffi::c_void), (((20u64)) as u32));
        bss_param_change = ((1 as i32)) != 0;
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d WMMParamSet changed, critical update\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(session)).vdev)) as i32));
        wlan_vdev_mlme_op_flags_set((*(session)).vdev, (((1048576 as i32)) as u32));
    }
    qdf_mem_copy((((((&raw mut (*(link_ie)).link_wmm_caps)) as *mut sDot11fIEWMMCaps)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).WMMCaps)) as *mut sDot11fIEWMMCaps)) as *const core::ffi::c_void), (((3u64)) as u32));
    if (qdf_mem_cmp((((((&raw mut (*(link_ie)).link_edca)) as *mut sDot11fIEEDCAParamSet)) as *const core::ffi::c_void), (((((&raw mut (*(bcn_2)).EDCAParamSet)) as *mut sDot11fIEEDCAParamSet)) as *const core::ffi::c_void), (20u64))) != 0 {
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_edca)) as *mut sDot11fIEEDCAParamSet)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).EDCAParamSet)) as *mut sDot11fIEEDCAParamSet)) as *const core::ffi::c_void), (((20u64)) as u32));
        bss_param_change = ((1 as i32)) != 0;
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d EDCAParamSet changed, critical update\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(session)).vdev)) as i32));
        wlan_vdev_mlme_op_flags_set((*(session)).vdev, (((1048576 as i32)) as u32));
    }
    if (qdf_mem_cmp((((((&raw mut (*(link_ie)).link_csa)) as *mut sDot11fIEChanSwitchAnn)) as *const core::ffi::c_void), (((((&raw mut (*(bcn_2)).ChanSwitchAnn)) as *mut sDot11fIEChanSwitchAnn)) as *const core::ffi::c_void), (4u64))) != 0 {
        ((*(session)).mlo_link_info).upt_bcn_mlo_ie = ((1 as i32)) != 0;
        if ((((((*(link_ie)).link_csa).present) as i32)) != (((((*(bcn_2)).ChanSwitchAnn).present) as i32))) {
            bss_param_change = ((1 as i32)) != 0;
            wlan_vdev_mlme_op_flags_set((*(session)).vdev, (((524288 as i32)) as u32));
        }
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_csa)) as *mut sDot11fIEChanSwitchAnn)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).ChanSwitchAnn)) as *mut sDot11fIEChanSwitchAnn)) as *const core::ffi::c_void), (((4u64)) as u32));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d csa added, critical update\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(session)).vdev)) as i32));
    }
    if (qdf_mem_cmp((((((&raw mut (*(link_ie)).link_ecsa)) as *mut sDot11fIEext_chan_switch_ann)) as *const core::ffi::c_void), (((((&raw mut (*(bcn_2)).ext_chan_switch_ann)) as *mut sDot11fIEext_chan_switch_ann)) as *const core::ffi::c_void), (5u64))) != 0 {
        ((*(session)).mlo_link_info).upt_bcn_mlo_ie = ((1 as i32)) != 0;
        if ((((((*(link_ie)).link_ecsa).present) as i32)) != (((((*(bcn_2)).ext_chan_switch_ann).present) as i32))) {
            bss_param_change = ((1 as i32)) != 0;
            wlan_vdev_mlme_op_flags_set((*(session)).vdev, (((524288 as i32)) as u32));
        }
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_ecsa)) as *mut sDot11fIEext_chan_switch_ann)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).ext_chan_switch_ann)) as *mut sDot11fIEext_chan_switch_ann)) as *const core::ffi::c_void), (((5u64)) as u32));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d ecsa added, critical update\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(session)).vdev)) as i32));
    }
    if (qdf_mem_cmp((((((&raw mut (*(link_ie)).link_swt_time)) as *mut sDot11fIEmax_chan_switch_time)) as *const core::ffi::c_void), (((((&raw mut (*(bcn_2)).max_chan_switch_time)) as *mut sDot11fIEmax_chan_switch_time)) as *const core::ffi::c_void), (4u64))) != 0 {
        ((*(session)).mlo_link_info).upt_bcn_mlo_ie = ((1 as i32)) != 0;
        if ((((((*(link_ie)).link_swt_time).present) as i32)) != (((((*(bcn_2)).max_chan_switch_time).present) as i32))) {
            bss_param_change = ((1 as i32)) != 0;
            wlan_vdev_mlme_op_flags_set((*(session)).vdev, (((524288 as i32)) as u32));
        }
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_swt_time)) as *mut sDot11fIEmax_chan_switch_time)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).max_chan_switch_time)) as *mut sDot11fIEmax_chan_switch_time)) as *const core::ffi::c_void), (((4u64)) as u32));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d max channel switch time added\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(session)).vdev)) as i32));
    }
    if (qdf_mem_cmp((((((&raw mut (*(link_ie)).link_quiet)) as *mut sDot11fIEQuiet)) as *const core::ffi::c_void), (((((&raw mut (*(bcn_2)).Quiet)) as *mut sDot11fIEQuiet)) as *const core::ffi::c_void), (8u64))) != 0 {
        ((*(session)).mlo_link_info).upt_bcn_mlo_ie = ((1 as i32)) != 0;
        if ((((((*(link_ie)).link_quiet).present) as i32)) != (((((*(bcn_2)).Quiet).present) as i32))) {
            bss_param_change = ((1 as i32)) != 0;
            wlan_vdev_mlme_op_flags_set((*(session)).vdev, (((524288 as i32)) as u32));
        }
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_quiet)) as *mut sDot11fIEQuiet)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).Quiet)) as *mut sDot11fIEQuiet)) as *const core::ffi::c_void), (((8u64)) as u32));
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d quiet added, critical update\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(session)).vdev)) as i32));
    }
    lim_update_cu_for_additional_inclusion_type_ie(link_ie, session, bcn_2, (((&raw mut (bss_param_change))) as *mut bool));
    if (qdf_mem_cmp((((((&raw mut (*(link_ie)).link_ht_info)) as *mut sDot11fIEHTInfo)) as *const core::ffi::c_void), (((((&raw mut (*(bcn_2)).HTInfo)) as *mut sDot11fIEHTInfo)) as *const core::ffi::c_void), (58u64))) != 0 {
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_ht_info)) as *mut sDot11fIEHTInfo)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).HTInfo)) as *mut sDot11fIEHTInfo)) as *const core::ffi::c_void), (((58u64)) as u32));
        bss_param_change = ((1 as i32)) != 0;
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d HTInfo changed, critical update\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(session)).vdev)) as i32));
        wlan_vdev_mlme_op_flags_set((*(session)).vdev, (((1048576 as i32)) as u32));
    }
    if (qdf_mem_cmp((((((&raw mut (*(link_ie)).link_vht_op)) as *mut sDot11fIEVHTOperation)) as *const core::ffi::c_void), (((((&raw mut (*(bcn_2)).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *const core::ffi::c_void), (6u64))) != 0 {
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_vht_op)) as *mut sDot11fIEVHTOperation)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *const core::ffi::c_void), (((6u64)) as u32));
        bss_param_change = ((1 as i32)) != 0;
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d VHTOperation changed, critical update\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(session)).vdev)) as i32));
        wlan_vdev_mlme_op_flags_set((*(session)).vdev, (((1048576 as i32)) as u32));
    }
    if (qdf_mem_cmp((((((&raw mut (*(link_ie)).link_he_op)) as *mut sDot11fIEhe_op)) as *const core::ffi::c_void), (((((&raw mut (*(bcn_2)).he_op)) as *mut sDot11fIEhe_op)) as *const core::ffi::c_void), (18u64))) != 0 {
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_he_op)) as *mut sDot11fIEhe_op)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).he_op)) as *mut sDot11fIEhe_op)) as *const core::ffi::c_void), (((18u64)) as u32));
        bss_param_change = ((1 as i32)) != 0;
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d he_op changed, critical update\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(session)).vdev)) as i32));
        wlan_vdev_mlme_op_flags_set((*(session)).vdev, (((1048576 as i32)) as u32));
    }
    if (qdf_mem_cmp((((((&raw mut (*(link_ie)).link_eht_op)) as *mut sDot11fIEeht_op)) as *const core::ffi::c_void), (((((&raw mut (*(bcn_2)).eht_op)) as *mut sDot11fIEeht_op)) as *const core::ffi::c_void), (12u64))) != 0 {
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_eht_op)) as *mut sDot11fIEeht_op)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).eht_op)) as *mut sDot11fIEeht_op)) as *const core::ffi::c_void), (((12u64)) as u32));
        bss_param_change = ((1 as i32)) != 0;
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev id %d eht_op changed, critical update\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(session)).vdev)) as i32));
        wlan_vdev_mlme_op_flags_set((*(session)).vdev, (((1048576 as i32)) as u32));
    }
    if ((*(session)).mlo_link_info).bcn_tmpl_exist {
        if (((((((((((((((((*(bcn_2)).ChanSwitchAnn).present) as i32)) != 0) || ((((((*(bcn_2)).ext_chan_switch_ann).present) as i32)) != 0))) || ((((((*(bcn_2)).Quiet).present) as i32)) != 0))) || ((((((*(bcn_2)).WiderBWChanSwitchAnn).present) as i32)) != 0))) || ((((((*(bcn_2)).ChannelSwitchWrapper).present) as i32)) != 0))) || ((((((*(bcn_2)).OperatingMode).present) as i32)) != 0))) || ((((((*(bcn_2)).bss_color_change).present) as i32)) != 0)) {
            bss_param_change = ((1 as i32)) != 0;
        }
        if bss_param_change {
            offset = (((28u64)) as u16);
            sDot11fFfCapabilities::__bf_set_criticalUpdateFlag((((&raw mut (*(bcn_1)).Capabilities)) as *mut sDot11fFfCapabilities), (((1 as i32)) as u16));
            ptr = ((*(session)).pSchBeaconFrameBegin).wrapping_offset((((offset) as i32)) as isize);
            dot11f_pack_beacon1(((mac_ctx) as *mut core::ffi::c_void), bcn_1, ptr, (((((512 as i32)).wrapping_sub(((offset) as i32)))) as u32), (((&raw mut (n_bytes))) as *mut u32));
            sDot11fFfCapabilities::__bf_set_criticalUpdateFlag((((&raw mut (*(bcn_1)).Capabilities)) as *mut sDot11fFfCapabilities), (0 as u16));
            mlme_set_notify_co_located_ap_update_rnr((*(session)).vdev, ((1 as i32)) != 0);
        }
    } else {
        ((*(session)).mlo_link_info).bcn_tmpl_exist = ((1 as i32)) != 0;
        (((*(session)).mlo_link_info).link_ie).bss_param_change_cnt = (0 as u8);
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_cap)) as *mut sDot11fFfCapabilities)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_1)).Capabilities)) as *mut sDot11fFfCapabilities)) as *const core::ffi::c_void), (((2u64)) as u32));
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_qcn_ie)) as *mut sDot11fIEqcn_ie)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).qcn_ie)) as *mut sDot11fIEqcn_ie)) as *const core::ffi::c_void), (((44u64)) as u32));
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_ht_cap)) as *mut sDot11fIEHTCaps)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).HTCaps)) as *mut sDot11fIEHTCaps)) as *const core::ffi::c_void), (((60u64)) as u32));
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_ext_cap)) as *mut sDot11fIEExtCap)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).ExtCap)) as *mut sDot11fIEExtCap)) as *const core::ffi::c_void), (((257u64)) as u32));
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_vht_cap)) as *mut sDot11fIEVHTCaps)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *const core::ffi::c_void), (((16u64)) as u32));
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_he_cap)) as *mut sDot11fIEhe_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).he_cap)) as *mut sDot11fIEhe_cap)) as *const core::ffi::c_void), (((60u64)) as u32));
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_he_6ghz_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).he_6ghz_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap)) as *const core::ffi::c_void), (((4u64)) as u32));
        qdf_mem_copy((((((&raw mut (*(link_ie)).link_eht_cap)) as *mut sDot11fIEeht_cap)) as *mut core::ffi::c_void), (((((&raw mut (*(bcn_2)).eht_cap)) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (((92u64)) as u32));
    }
}

// source line 389
unsafe extern "C" fn lim_upt_mlo_partner_info(mut mac: *mut mac_context, mut session: *mut pe_session, mut ie: *mut u8, mut ie_len: u32, mut ie_offset: u16) {
    let mut mlo_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut subie_len: u16 = 0 as u16;
    let mut subie_sta_prof: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut subie_sta_prof_len: u16 = 0 as u16;
    let mut link: i32 = 0 as i32;
    let mut sch_info: *mut ml_sch_partner_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ml_sch_partner_info);
    let mut per_sta_ofst: u16 = (((*(mac)).sch).sch_mlo_partner).mlo_ie_link_info_ofst;
    mlo_ie = wlan_get_ext_ie_ptr_from_ext_id(((b"k\0".as_ptr()) as *const u8), (((1 as i32)) as u8), ((ie) as *const u8), ((ie_len) as u16));
    if (!(!(mlo_ie).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no mlo ie in mlo ap vdev id %d\0".as_ptr()) as *const u8), ((b"lim_upt_mlo_partner_info\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((session) as *const pe_session))) as i32));
        return;
    }
    {
        link = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old }; }
            if !(((link) < ((((((*(mac)).sch).sch_mlo_partner).num_links) as i32)))) { break '__kf_loop_1; }
            sch_info = (((((((&raw mut (((*(mac)).sch).sch_mlo_partner).partner_info)) as *mut ml_sch_partner_info)).wrapping_offset((link) as isize))) as *mut ml_sch_partner_info);
            if (!(((*(sch_info)).link_info_sta_prof_ofst) != 0)) {
                continue '__kf_loop_1;
            }
            if (!((*(sch_info)).csa_ext_csa_exist)) {
                { let __old = per_sta_ofst; let __nv = __old.wrapping_add((((1 as i32)) as u16)); per_sta_ofst = __nv; __nv };
                subie_len = (((*(mlo_ie).wrapping_offset((per_sta_ofst) as isize))) as u16);
                { let __old = per_sta_ofst; let __nv = __old.wrapping_add((((1 as i32)) as u16)); per_sta_ofst = __nv; __nv };
                { let __old = per_sta_ofst; let __nv = __old.wrapping_add(((((subie_len) as i32)) as u16)); per_sta_ofst = __nv; __nv };
                continue '__kf_loop_1;
            }
            subie_sta_prof = ((mlo_ie).wrapping_offset((((per_sta_ofst) as i32)) as isize)).wrapping_offset(((((*(sch_info)).link_info_sta_prof_ofst) as i32)) as isize);
            { let __old = per_sta_ofst; let __nv = __old.wrapping_add((((1 as i32)) as u16)); per_sta_ofst = __nv; __nv };
            subie_len = (((*(mlo_ie).wrapping_offset((per_sta_ofst) as isize))) as u16);
            { let __old = per_sta_ofst; let __nv = __old.wrapping_add((((1 as i32)) as u16)); per_sta_ofst = __nv; __nv };
            { let __old = per_sta_ofst; let __nv = __old.wrapping_add(((((subie_len) as i32)) as u16)); per_sta_ofst = __nv; __nv };
            subie_sta_prof_len = ((((((((subie_len) as i32)).wrapping_add((2 as i32)))).wrapping_sub((((*(sch_info)).link_info_sta_prof_ofst) as i32)))) as u16);
            sch_get_csa_ecsa_count_offset(subie_sta_prof, ((subie_sta_prof_len) as u32), (((&raw mut (*(sch_info)).bcn_csa_cnt_ofst)) as *mut u32), (((&raw mut (*(sch_info)).bcn_ext_csa_cnt_ofst)) as *mut u32));
            if ((*(sch_info)).bcn_csa_cnt_ofst) != 0 {
                { let __lp = ((&raw mut (*(sch_info)).bcn_csa_cnt_ofst)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((((((((subie_sta_prof).wrapping_offset((((ie_offset) as i32)) as isize)) as usize as isize).wrapping_sub((ie) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32)); *__lp = __nv; __nv };
            }
            if ((*(sch_info)).bcn_ext_csa_cnt_ofst) != 0 {
                { let __lp = ((&raw mut (*(sch_info)).bcn_ext_csa_cnt_ofst)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((((((((subie_sta_prof).wrapping_offset((((ie_offset) as i32)) as isize)) as usize as isize).wrapping_sub((ie) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u32)); *__lp = __nv; __nv };
            }
            __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev %d mlo csa_count_offset %d ecsa_count_offset %d\0".as_ptr()) as *const u8), (*(sch_info)).vdev_id, (*(sch_info)).bcn_csa_cnt_ofst, (*(sch_info)).bcn_ext_csa_cnt_ofst);
        }
    }
}

// source line 461
unsafe extern "C" fn sch_get_p2p_ie_offset(mut pextra_ie: *mut u8, mut extra_ie_len: u32, mut pie_offset: *mut u16) -> u32 {
    let mut elem_id: u8 = 0 as u8;
    let mut elem_len: u8 = 0 as u8;
    let mut ie_ptr: *mut u8 = pextra_ie;
    let mut oui_size: u8 = (((4u64)) as u8);
    let mut p2p_ie_offset: u32 = (0 as u32);
    let mut left_len: u32 = extra_ie_len;
    let mut status: u32 = (((16 as i32)) as u32);
    (*(pie_offset)) = (0 as u16);
    '__kf_loop_1: while ((left_len) > ((((2 as i32)) as u32))) {
        elem_id = (*(ie_ptr).wrapping_offset(((0 as i32)) as isize));
        elem_len = (*(ie_ptr).wrapping_offset(((1 as i32)) as isize));
        { let __old = left_len; let __nv = __old.wrapping_sub((((2 as i32)) as u32)); left_len = __nv; __nv };
        if ((((elem_len) as u32)) > (left_len)) {
            return status;
        }
        if ((((((elem_id) as i32)) == ((221 as i32)))) && (((((elem_len) as i32)) >= (((oui_size) as i32))))) {
            if (!((qdf_mem_cmp(((((((ie_ptr).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((((&raw const (p2p_oui))) as *mut [u8; 4])) as *const core::ffi::c_void), ((oui_size) as u64))) != 0)) {
                (*(pie_offset)) = ((p2p_ie_offset) as u16);
                return (0 as u32);
            }
        }
        { let __old = left_len; let __nv = __old.wrapping_sub(((elem_len) as u32)); left_len = __nv; __nv };
        { let __old = ie_ptr; let __nv = __old.wrapping_offset((((((elem_len) as i32)).wrapping_add((2 as i32)))) as isize); ie_ptr = __nv; __nv };
        { let __old = p2p_ie_offset; let __nv = __old.wrapping_add(((((((elem_len) as i32)).wrapping_add((2 as i32)))) as u32)); p2p_ie_offset = __nv; __nv };
    }
    return status;
}

// source line 510
unsafe extern "C" fn sch_append_addn_ie(mut mac_ctx: *mut mac_context, mut session: *mut pe_session, mut frm: *mut u8, mut bcn_size_left: u32, mut num_bytes: *mut u32, mut addn_ie: *mut u8, mut addn_ielen: u16) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut add_ie: [u8; 255] = core::mem::zeroed::<[u8; 255]>();
    let mut p2p_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut noa_len: u8 = (0 as u8);
    let mut noa_strm: [u8; 37] = core::mem::zeroed::<[u8; 37]>();
    let mut ext_p2p_ie: [u8; 61] = core::mem::zeroed::<[u8; 61]>();
    let mut valid_ie: bool = ((((((((addn_ielen) as i32)) <= ((255 as i32)))) && ((((addn_ielen) as i32)) != 0))) && (((((addn_ielen) as u32)) <= (bcn_size_left))));
    if (!(valid_ie)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: addn_ielen %d exceed left %d\0".as_ptr()) as *const u8), ((b"sch_append_addn_ie\0".as_ptr()) as *const u8), ((addn_ielen) as i32), bcn_size_left);
        return status;
    }
    qdf_mem_zero((((((((((&raw mut (ext_p2p_ie))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((61 as i32)) as u32));
    status = lim_strip_ie(mac_ctx, addn_ie, (((&raw mut (addn_ielen))) as *mut u16), (((221 as i32)) as u8), (((1 as i32)) as u32), ((b"Po\xef\xbf\xbd\t\0".as_ptr()) as *mut u8), (((4 as i32)) as u8), (((&raw mut (ext_p2p_ie))) as *mut u8), (((59 as i32)) as u32));
    qdf_mem_copy((((((((((&raw mut (add_ie))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((addn_ie) as *const core::ffi::c_void), ((addn_ielen) as u32));
    if ((((((status) == ((0 as u32)))) && ((((((*((((&raw mut (ext_p2p_ie))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((221 as i32)))))) && ((!((qdf_mem_cmp((((((((((&raw mut (ext_p2p_ie))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((b"Po\xef\xbf\xbd\t\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0)))) {
        qdf_mem_copy((((((((((&raw mut (add_ie))) as *mut u8)).wrapping_offset((addn_ielen) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (ext_p2p_ie))) as *mut u8)) as *const core::ffi::c_void), (((((((*((((&raw mut (ext_p2p_ie))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u32));
        { let __old = addn_ielen; let __nv = __old.wrapping_add((((((((*((((&raw mut (ext_p2p_ie))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u16)); addn_ielen = __nv; __nv };
    }
    p2p_ie = ((wlan_get_vendor_ie_ptr_from_oui(((b"Po\xef\xbf\xbd\t\0".as_ptr()) as *const u8), (((4 as i32)) as u8), (((((((((&raw mut (add_ie))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const u8), addn_ielen)) as *mut u8);
    if ((!(p2p_ie).is_null()) && ((!(((*(mac_ctx)).beacon_offload) != 0)))) {
        noa_len = lim_get_noa_attr_stream(mac_ctx, (((&raw mut (noa_strm))) as *mut u8), session);
        if (noa_len) != 0 {
            if ((((((noa_len) as i32)).wrapping_add(((addn_ielen) as i32)))) <= ((255 as i32))) {
                qdf_mem_copy((((((((((&raw mut (add_ie))) as *mut u8)).wrapping_offset((addn_ielen) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (noa_strm))) as *mut u8)) as *const core::ffi::c_void), ((noa_len) as u32));
                { let __old = addn_ielen; let __nv = __old.wrapping_add(((((noa_len) as i32)) as u16)); addn_ielen = __nv; __nv };
                { let __lp = (((p2p_ie).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add(((((noa_len) as i32)) as u8)); *__lp = __nv; __nv };
            } else {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not able to insert NoA because of length constraint\0".as_ptr()) as *const u8), ((b"sch_append_addn_ie\0".as_ptr()) as *const u8));
            }
        }
    }
    if ((((addn_ielen) as i32)) <= ((255 as i32))) {
        qdf_mem_copy(((frm) as *mut core::ffi::c_void), (((((((((&raw mut (add_ie))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((addn_ielen) as u32));
        (*(num_bytes)) = (((*(num_bytes))).wrapping_add(((addn_ielen) as u32)));
    } else {
        qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Not able to insert because of len constraint %d\0".as_ptr()) as *const u8), ((b"sch_append_addn_ie\0".as_ptr()) as *const u8), ((addn_ielen) as i32));
    }
    return status;
}

// source line 579
unsafe extern "C" fn populate_channel_switch_ann(mut mac_ctx: *mut mac_context, mut bcn: *mut sDot11fBeacon2, mut pe_session: *mut pe_session) {
    populate_dot11f_chan_switch_ann(mac_ctx, (((&raw mut (*(bcn)).ChanSwitchAnn)) as *mut sDot11fIEChanSwitchAnn), pe_session);
    if (!(((*(pe_session)).dfsIncludeChanWrapperIe) != 0)) {
        return;
    }
    populate_dot11f_chan_switch_wrapper(mac_ctx, (((&raw mut (*(bcn)).ChannelSwitchWrapper)) as *mut sDot11fIEChannelSwitchWrapper), pe_session);
}

// source line 599
unsafe extern "C" fn sch_get_tim_size(mut max_aid: u32) -> u16 {
    let mut tim_size: u16 = 0 as u16;
    let mut N2: u8 = (({ let __a: u32 = max_aid; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    tim_size = ((((((N2) as i32)).wrapping_add((6 as i32)))) as u16);
    return tim_size;
}

// source line 638
#[inline(always)]
unsafe extern "C" fn omit_caps_for_2link_sap(mut bcn_2: *mut sDot11fBeacon2) {
}

// source line 654
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sch_set_fixed_beacon_fields(mut mac_ctx: *mut mac_context, mut session: *mut pe_session) -> u32 {
    let mut bcn_struct: *mut sAniBeaconStruct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sAniBeaconStruct);
    let mut mac: *mut sSirMacMgmtHdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacMgmtHdr);
    let mut offset: u16 = 0 as u16;
    let mut bcn_size_left: u16 = 0 as u16;
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut bcn_1: *mut sDot11fBeacon1 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fBeacon1);
    let mut bcn_2: *mut sDot11fBeacon2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fBeacon2);
    let mut i: u32 = 0 as u32;
    let mut n_status: u32 = 0 as u32;
    let mut n_bytes: u32 = 0 as u32;
    let mut wps_ap_enable: bool = false;
    let mut wsc_prb_res: *mut sDot11fIEWscProbeRes = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fIEWscProbeRes);
    let mut extra_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut extra_ie_len: u32 = 0 as u32;
    let mut extra_ie_offset: u16 = 0 as u16;
    let mut p2p_ie_offset: u16 = 0 as u16;
    let mut csa_count_offset: u32 = 0 as u32;
    let mut ecsa_count_offset: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut is_vht_enabled: bool = false;
    let mut addn_ielen: u16 = 0 as u16;
    let mut addn_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut extracted_extcap: sDot11fIEExtCap = core::mem::zeroed::<sDot11fIEExtCap>();
    let mut extcap_present: bool = false;
    let mut addnie_present: bool = false;
    let mut eht_op_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut eht_op_ie_len: u8 = 0 as u8;
    let mut eht_cap_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut eht_cap_ie_len: u8 = 0 as u8;
    let mut is_band_2g: bool = false;
    let mut ie_buf_size: u16 = 0 as u16;
    let mut mlo_ie_len: u16 = 0 as u16;
    let mut tim_size: u16 = 0 as u16;
    let mut reg_cc: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut tpe_ie_len: u16 = 0 as u16;
    let mut transmit_power_env: *mut sDot11fIEtransmit_power_env = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fIEtransmit_power_env);
    let mut num_transmit_power_env: u16 = 0 as u16;
    let mut ext_csa: *mut sDot11fIEext_chan_switch_ann = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fIEext_chan_switch_ann);
    '__lbl_free_and_exit: {
        bcn_struct = (((*(session)).pSchBeaconFrameBegin) as *mut sAniBeaconStruct);
        wps_ap_enable = ((0 as i32)) != 0;
        extra_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        extra_ie_len = (0 as u32);
        extra_ie_offset = (0 as u16);
        p2p_ie_offset = (0 as u16);
        csa_count_offset = (0 as u32);
        ecsa_count_offset = (0 as u32);
        status = (0 as u32);
        is_vht_enabled = ((0 as i32)) != 0;
        addn_ielen = (0 as u16);
        addn_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        extcap_present = ((1 as i32)) != 0;
        addnie_present = ((0 as i32)) != 0;
        eht_op_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        eht_op_ie_len = (0 as u8);
        eht_cap_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        eht_cap_ie_len = (0 as u8);
        mlo_ie_len = (0 as u16);
        tpe_ie_len = (0 as u16);
        transmit_power_env = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fIEtransmit_power_env);
        num_transmit_power_env = (0 as u16);
        tim_size = sch_get_tim_size((((41 as i32)) as u32));
        bcn_1 = ((__qdf_mem_malloc((64u64), ((b"sch_set_fixed_beacon_fields\0".as_ptr()) as *const u8), (((691 as i32)) as u32))) as *mut sDot11fBeacon1);
        if (!(!(bcn_1).is_null())) {
            return (((2 as i32)) as u32);
        }
        bcn_2 = ((__qdf_mem_malloc((3356u64), ((b"sch_set_fixed_beacon_fields\0".as_ptr()) as *const u8), (((695 as i32)) as u32))) as *mut sDot11fBeacon2);
        if (!(!(bcn_2).is_null())) {
            __qdf_mem_free(((bcn_1) as *mut core::ffi::c_void));
            return (((2 as i32)) as u32);
        }
        wsc_prb_res = ((__qdf_mem_malloc((272u64), ((b"sch_set_fixed_beacon_fields\0".as_ptr()) as *const u8), (((701 as i32)) as u32))) as *mut sDot11fIEWscProbeRes);
        if (!(!(wsc_prb_res).is_null())) {
            __qdf_mem_free(((bcn_1) as *mut core::ffi::c_void));
            __qdf_mem_free(((bcn_2) as *mut core::ffi::c_void));
            return (((2 as i32)) as u32);
        }
        qdf_mem_zero((((((((&raw mut (*(bcn_struct)).macHdr)) as *mut sSirMacMgmtHdr)) as *mut u8)) as *mut core::ffi::c_void), (((24u64)) as u32));
        mac = (((&raw mut (*(bcn_struct)).macHdr)) as *mut sSirMacMgmtHdr);
        sSirMacFrameCtl::__bf_set_type((((&raw mut (*(mac)).fc)) as *mut sSirMacFrameCtl), (0 as u8));
        sSirMacFrameCtl::__bf_set_subType((((&raw mut (*(mac)).fc)) as *mut sSirMacFrameCtl), (((8 as i32)) as u8));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(mac)).da)) as *mut u8)).wrapping_offset((i) as isize)) = (((255 as i32)) as u8);
            }
        }
        qdf_mem_copy((((((&raw mut (*(mac)).sa)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(session)).self_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
        qdf_mem_copy((((((&raw mut (*(mac)).bssId)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(session)).bssId)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
        sSirMacFrameCtl::__bf_set_fromDS((((&raw mut (*(mac)).fc)) as *mut sSirMacFrameCtl), (0 as u8));
        sSirMacFrameCtl::__bf_set_toDS((((&raw mut (*(mac)).fc)) as *mut sSirMacFrameCtl), (0 as u8));
        ((*(bcn_1)).BeaconInterval).interval = ((*(session)).beaconParams).beaconInterval;
        populate_dot11f_capabilities(mac_ctx, (((&raw mut (*(bcn_1)).Capabilities)) as *mut sDot11fFfCapabilities), session, ((0 as i32)) != 0);
        if ((*(session)).ssidHidden) != 0 {
            ((*(bcn_1)).SSID).present = (((1 as i32)) as u8);
            if (((((core::ptr::read_unaligned(((&raw mut ((*(session)).ssId).length)) as *const u8)) as i32)) != 0) && ((((((*(session)).ssidHidden) as i32)) == ((2 as i32))))) {
                ((*(bcn_1)).SSID).num_ssid = core::ptr::read_unaligned(((&raw mut ((*(session)).ssId).length)) as *const u8);
            }
        } else {
            populate_dot11f_ssid(mac_ctx, (((&raw mut (*(session)).ssId)) as *mut sSirMacSSid), (((&raw mut (*(bcn_1)).SSID)) as *mut sDot11fIESSID));
        }
        populate_dot11f_supp_rates(mac_ctx, (((255 as i32)) as u8), (((&raw mut (*(bcn_1)).SuppRates)) as *mut sDot11fIESuppRates), session);
        populate_dot11f_ds_params(mac_ctx, (((&raw mut (*(bcn_1)).DSParams)) as *mut sDot11fIEDSParams), (*(session)).curr_op_freq);
        offset = (((28u64)) as u16);
        ptr = ((*(session)).pSchBeaconFrameBegin).wrapping_offset((((offset) as i32)) as isize);
        if (((*(session)).limSystemRole) == ((((1 as i32)) as u32))) {
            qdf_mem_zero((((((((&raw mut (*(session)).DefProbeRspIeBitmap)) as *mut [u32; 8])) as *mut u8)) as *mut core::ffi::c_void), (((32 as u64)) as u32));
            qdf_mem_zero((((((((&raw mut (*(session)).probeRespFrame)) as *mut sDot11fProbeResponse)) as *mut u8)) as *mut core::ffi::c_void), (((5272u64)) as u32));
            if ((lim_update_probe_rsp_template_ie_bitmap_beacon1(mac_ctx, bcn_1, session)) != ((0 as u32))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to build ProbeRsp template\0".as_ptr()) as *const u8), ((b"sch_set_fixed_beacon_fields\0".as_ptr()) as *const u8));
            }
        }
        n_status = dot11f_pack_beacon1(((mac_ctx) as *mut core::ffi::c_void), bcn_1, ptr, (((((512 as i32)).wrapping_sub(((offset) as i32)))) as u32), (((&raw mut (n_bytes))) as *mut u32));
        if (((n_status) & ((((268435456 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to packed a tDot11fBeacon1 (0x%08x)\0".as_ptr()) as *const u8), ((b"sch_set_fixed_beacon_fields\0".as_ptr()) as *const u8), n_status);
            __qdf_mem_free(((bcn_1) as *mut core::ffi::c_void));
            __qdf_mem_free(((bcn_2) as *mut core::ffi::c_void));
            __qdf_mem_free(((wsc_prb_res) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        } else {
            if (((!(((n_status) == ((0 as u32)))))) && ((!((((n_status) & ((((268435456 as i32)) as u32)))) != 0)))) {
                qdf_trace_msg((((53 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Warnings while packing a tDot11fBeacon1(0x%08x)\0".as_ptr()) as *const u8), ((b"sch_set_fixed_beacon_fields\0".as_ptr()) as *const u8), n_status);
            }
        }
        (*(session)).schBeaconOffsetBegin = ((((((offset) as i32)).wrapping_add(((((n_bytes) as u16)) as i32)))) as u16);
        if (((((*(session)).limSystemRole) == ((((1 as i32)) as u32)))) && ((((((((*(session)).dfsIncludeChanSwIe) as i32)) == ((1 as i32)))) || ((((((*(session)).bw_update_include_ch_sw_ie) as i32)) == ((1 as i32))))))) {
            {
                ext_csa = (((&raw mut (*(bcn_2)).ext_chan_switch_ann)) as *mut sDot11fIEext_chan_switch_ann);
                populate_dot_11_f_ext_chann_switch_ann(mac_ctx, ext_csa, session);
                if lim_is_session_eht_capable(session) {
                    populate_dot11f_bw_ind_element(mac_ctx, session, (((&raw mut ((*(bcn_2)).ChannelSwitchWrapper).bw_ind_element)) as *mut sDot11fIEbw_ind_element));
                    if ((((*(bcn_2)).ChannelSwitchWrapper).bw_ind_element).present) != 0 {
                        ((*(bcn_2)).ChannelSwitchWrapper).present = (((1 as i32)) as u8);
                    }
                }
            }
            if ((*(session)).lim_non_ecsa_cap_num) != 0 {
                populate_channel_switch_ann(mac_ctx, bcn_2, session);
            }
        }
        populate_dot11_supp_operating_classes(mac_ctx, (((&raw mut (*(bcn_2)).SuppOperatingClasses)) as *mut sDot11fIESuppOperatingClasses), session);
        populate_dot11f_country(mac_ctx, (((&raw mut (*(bcn_2)).Country)) as *mut sDot11fIECountry), session);
        if (sDot11fFfCapabilities::__bf_get_qos((((&raw mut (*(bcn_1)).Capabilities)) as *const sDot11fFfCapabilities))) != 0 {
            populate_dot11f_edca_param_set(mac_ctx, (((&raw mut (*(bcn_2)).EDCAParamSet)) as *mut sDot11fIEEDCAParamSet), session);
        }
        if ((*(session)).lim11hEnable) != 0 {
            populate_dot11f_power_constraints(mac_ctx, (((&raw mut (*(bcn_2)).PowerConstraints)) as *mut sDot11fIEPowerConstraints));
            populate_dot11f_tpc_report(mac_ctx, (((&raw mut (*(bcn_2)).TPCReport)) as *mut sDot11fIETPCReport), session);
            if (((((((*(session)).limSystemRole) == ((((1 as i32)) as u32)))) || ((((*(session)).limSystemRole) == ((((4 as i32)) as u32)))))) && (((((*(session)).dfsIncludeChanSwIe) as i32)) != 0)) {
                populate_channel_switch_ann(mac_ctx, bcn_2, session);
            }
        } else {
            if (((((((*(session)).limSystemRole) == ((((1 as i32)) as u32)))) || ((((*(session)).limSystemRole) == ((((4 as i32)) as u32)))))) && (((((*(session)).dfsIncludeChanWrapperIe) as i32)) != 0)) {
                populate_dot11f_chan_switch_wrapper(mac_ctx, (((&raw mut (*(bcn_2)).ChannelSwitchWrapper)) as *mut sDot11fIEChannelSwitchWrapper), session);
            }
        }
        if (((((((*(bcn_2)).ext_chan_switch_ann).present) as i32)) != 0) || ((((((*(bcn_2)).ChanSwitchAnn).present) as i32)) != 0)) {
            populate_dot11f_max_chan_switch_time(mac_ctx, (((&raw mut (*(bcn_2)).max_chan_switch_time)) as *mut sDot11fIEmax_chan_switch_time), session);
        }
        if (((*(mac_ctx)).rrm).rrmConfig).sap_rrm_enabled {
            populate_dot11f_rrm_ie(mac_ctx, (((&raw mut (*(bcn_2)).RRMEnabledCap)) as *mut sDot11fIERRMEnabledCap), session);
        }
        if (((((*(session)).dot11mode) as i32)) != ((3 as i32))) {
            populate_dot11f_erp_info(mac_ctx, (((&raw mut (*(bcn_2)).ERPInfo)) as *mut sDot11fIEERPInfo), session);
        }
        populate_dot11f_qcn_ie(mac_ctx, session, (((&raw mut (*(bcn_2)).qcn_ie)) as *mut sDot11fIEqcn_ie), (((255 as i32)) as u8));
        if ((*(session)).htCapability) != 0 {
            populate_dot11f_ht_caps(mac_ctx, session, (((&raw mut (*(bcn_2)).HTCaps)) as *mut sDot11fIEHTCaps));
            populate_dot11f_ht_info(mac_ctx, (((&raw mut (*(bcn_2)).HTInfo)) as *mut sDot11fIEHTInfo), session);
        }
        if ((*(session)).vhtCapability) != 0 {
            populate_dot11f_vht_caps(mac_ctx, session, (((&raw mut (*(bcn_2)).VHTCaps)) as *mut sDot11fIEVHTCaps));
            populate_dot11f_vht_operation(mac_ctx, session, (((&raw mut (*(bcn_2)).VHTOperation)) as *mut sDot11fIEVHTOperation));
            is_vht_enabled = ((1 as i32)) != 0;
        }
        if ((((((*(session)).vhtCapability) as i32)) != 0) || ((((wlan_reg_is_6ghz_chan_freq((((*(session)).curr_op_freq) as u16))) as i32)) != 0)) {
            transmit_power_env = ((__qdf_mem_malloc((216 as u64), ((b"sch_set_fixed_beacon_fields\0".as_ptr()) as *const u8), (((868 as i32)) as u32))) as *mut sDot11fIEtransmit_power_env);
            if (!(!(transmit_power_env).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_free_and_exit;
            }
            populate_dot11f_tx_power_env(mac_ctx, session, transmit_power_env, (*(session)).ch_width, (*(session)).curr_op_freq, (((&raw mut (num_transmit_power_env))) as *mut u16), ((0 as i32)) != 0);
            tpe_ie_len = lim_get_tpe_ie_length((*(session)).ch_width, transmit_power_env, num_transmit_power_env);
        }
        if lim_is_session_he_capable(session) {
            populate_dot11f_he_caps(mac_ctx, session, (*(session)).opmode, (*(session)).curr_op_freq, (*(session)).ch_width, (((&raw mut (*(bcn_2)).he_cap)) as *mut sDot11fIEhe_cap));
            populate_dot11f_he_operation(mac_ctx, session, (((&raw mut (*(bcn_2)).he_op)) as *mut sDot11fIEhe_op));
            populate_dot11f_sr_info(mac_ctx, session, (((&raw mut (*(bcn_2)).spatial_reuse)) as *mut sDot11fIEspatial_reuse));
            populate_dot11f_he_6ghz_cap(mac_ctx, session, (((&raw mut (*(bcn_2)).he_6ghz_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap));
            populate_dot11f_he_bss_color_change(mac_ctx, session, (((&raw mut (*(bcn_2)).bss_color_change)) as *mut sDot11fIEbss_color_change));
        } else {
            if (((((wlan_reg_is_6ghz_chan_freq((((*(session)).curr_op_freq) as u16))) as i32)) != 0) && ((((policy_mgr_is_vdev_ll_lt_sap((*(mac_ctx)).psoc, ((pe_session::__fld_get_vdev_id(((session) as *const pe_session))) as u32))) as i32)) != 0)) {
                populate_dot11f_he_operation(mac_ctx, session, (((&raw mut (*(bcn_2)).he_op)) as *mut sDot11fIEhe_op));
            }
        }
        if lim_is_session_eht_capable(session) {
            populate_dot11f_eht_caps(mac_ctx, session, (((&raw mut (*(bcn_2)).eht_cap)) as *mut sDot11fIEeht_cap));
            populate_dot11f_eht_operation(mac_ctx, session, (((&raw mut (*(bcn_2)).eht_op)) as *mut sDot11fIEeht_op));
        }
        populate_dot11f_ext_cap(mac_ctx, is_vht_enabled, (((&raw mut (*(bcn_2)).ExtCap)) as *mut sDot11fIEExtCap), session);
        populate_dot11f_ext_supp_rates(mac_ctx, (((255 as i32)) as u8), (((&raw mut (*(bcn_2)).ExtSuppRates)) as *mut sDot11fIEExtSuppRates), session);
        if !((*(session)).pLimStartBssReq).is_null() {
            populate_dot11f_wpa(mac_ctx, (((&raw mut (*((*(session)).pLimStartBssReq)).rsnIE)) as *mut sSirRSNie), (((&raw mut (*(bcn_2)).WPA)) as *mut sDot11fIEWPA));
            populate_dot11f_rsn_opaque(mac_ctx, (((&raw mut (*((*(session)).pLimStartBssReq)).rsnIE)) as *mut sSirRSNie), (((&raw mut (*(bcn_2)).RSNOpaque)) as *mut sDot11fIERSNOpaque));
            populate_dot11f_wapi(mac_ctx, (((&raw mut (*((*(session)).pLimStartBssReq)).rsnIE)) as *mut sSirRSNie), (((&raw mut (*(bcn_2)).WAPI)) as *mut sDot11fIEWAPI));
        }
        if (pe_session::__bf_get_limWmeEnabled(((session) as *const pe_session))) != 0 {
            populate_dot11f_wmm(mac_ctx, (((&raw mut (*(bcn_2)).WMMInfoAp)) as *mut sDot11fIEWMMInfoAp), (((&raw mut (*(bcn_2)).WMMParams)) as *mut sDot11fIEWMMParams), (((&raw mut (*(bcn_2)).WMMCaps)) as *mut sDot11fIEWMMCaps), session);
        }
        if (((*(session)).limSystemRole) == ((((1 as i32)) as u32))) {
            if (((((*(session)).wps_state) as i32)) != ((0 as i32))) {
                populate_dot11f_beacon_wpsi_es(mac_ctx, (((&raw mut (*(bcn_2)).WscBeacon)) as *mut sDot11fIEWscBeacon), session);
            }
        } else {
            wps_ap_enable = (((((((*((*(mac_ctx)).mlme_cfg)).wps_params).enable_wps) as i32)) & ((1 as i32)))) != 0;
            if wps_ap_enable {
                populate_dot11f_wsc(mac_ctx, (((&raw mut (*(bcn_2)).WscBeacon)) as *mut sDot11fIEWscBeacon));
            }
            if (((((*(mac_ctx)).lim).wscIeInfo).wscEnrollmentState) == ((((1 as i32)) as u32))) {
                populate_dot11f_wsc_registrar_info(mac_ctx, (((&raw mut (*(bcn_2)).WscBeacon)) as *mut sDot11fIEWscBeacon));
                (((*(mac_ctx)).lim).wscIeInfo).wscEnrollmentState = (((2 as i32)) as u32);
            }
            if (((((*(mac_ctx)).lim).wscIeInfo).wscEnrollmentState) == ((((3 as i32)) as u32))) {
                de_populate_dot11f_wsc_registrar_info(mac_ctx, (((&raw mut (*(bcn_2)).WscBeacon)) as *mut sDot11fIEWscBeacon));
                (((*(mac_ctx)).lim).wscIeInfo).wscEnrollmentState = (0 as u32);
            }
        }
        if (((*(session)).limSystemRole) == ((((1 as i32)) as u32))) {
            if wlan_vdev_mlme_is_mlo_ap((*(session)).vdev) {
                lim_update_link_info(mac_ctx, session, bcn_1, bcn_2);
                mlo_ie_len = lim_send_bcn_frame_mlo(mac_ctx, session);
                populate_dot11f_mlo_rnr(mac_ctx, session, (((((((&raw mut (*(bcn_2)).reduced_neighbor_report)) as *mut sDot11fIEreduced_neighbor_report)).wrapping_offset(((0 as i32)) as isize))) as *mut sDot11fIEreduced_neighbor_report), (((&raw mut (*(bcn_2)).num_reduced_neighbor_report)) as *mut u16));
            } else {
                if (!(wlan_reg_is_6ghz_chan_freq((((*(session)).curr_op_freq) as u16)))) {
                    populate_dot11f_6g_rnr(mac_ctx, session, (((((((&raw mut (*(bcn_2)).reduced_neighbor_report)) as *mut sDot11fIEreduced_neighbor_report)).wrapping_offset(((0 as i32)) as isize))) as *mut sDot11fIEreduced_neighbor_report), (((&raw mut (*(bcn_2)).num_reduced_neighbor_report)) as *mut u16));
                }
            }
            lim_update_probe_rsp_template_ie_bitmap_beacon2(mac_ctx, bcn_2, (((((((&raw mut (*(session)).DefProbeRspIeBitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((&raw mut (*(session)).probeRespFrame)) as *mut sDot11fProbeResponse));
            qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), (((((((((&raw mut (*(bcn_2)).reduced_neighbor_report)) as *mut sDot11fIEreduced_neighbor_report)).wrapping_offset(((0 as i32)) as isize))) as *mut sDot11fIEreduced_neighbor_report)) as *mut core::ffi::c_void), (((28u64)) as i32));
            if (((((*(session)).wps_state) as i32)) != ((0 as i32))) {
                if ((((*(session)).APWPSIEs).SirWPSProbeRspIE).FieldPresent) != 0 {
                    populate_dot11f_probe_res_wpsi_es(mac_ctx, wsc_prb_res, session);
                } else {
                    (*(wsc_prb_res)).present = (0 as u8);
                }
                if ((*(wsc_prb_res)).present) != 0 {
                    set_probe_rsp_ie_bitmap((((((((&raw mut (*(session)).DefProbeRspIeBitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((221 as i32)) as u32));
                    qdf_mem_copy((((((&raw mut ((*(session)).probeRespFrame).WscProbeRes)) as *mut sDot11fIEWscProbeRes)) as *mut core::ffi::c_void), ((((wsc_prb_res) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((272u64)) as u32));
                }
            }
        }
        addnie_present = ((((((*(session)).add_ie_params).probeRespBCNDataLen) as i32)) != ((0 as i32)));
        if addnie_present {
            lim_strip_he_ies_from_add_ies(mac_ctx, session);
            lim_strip_eht_ies_from_add_ies(mac_ctx, session);
            lim_strip_wapi_ies_from_add_ies(mac_ctx, session);
            addn_ielen = ((*(session)).add_ie_params).probeRespBCNDataLen;
            addn_ie = ((__qdf_mem_malloc(((addn_ielen) as u64), ((b"sch_set_fixed_beacon_fields\0".as_ptr()) as *const u8), (((1017 as i32)) as u32))) as *mut u8);
            if (!(!(addn_ie).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_free_and_exit;
            }
            qdf_mem_copy(((addn_ie) as *mut core::ffi::c_void), ((((*(session)).add_ie_params).probeRespBCNData_buff) as *const core::ffi::c_void), ((addn_ielen) as u32));
            qdf_mem_zero((((((((&raw mut (extracted_extcap))) as *mut sDot11fIEExtCap)) as *mut u8)) as *mut core::ffi::c_void), (((257u64)) as u32));
            status = lim_strip_extcap_update_struct(mac_ctx, addn_ie, (((&raw mut (addn_ielen))) as *mut u16), (((&raw mut (extracted_extcap))) as *mut sDot11fIEExtCap));
            if (((0 as u32)) != (status)) {
                extcap_present = ((0 as i32)) != 0;
                __qdf_trace_noop((((53 as i32)) as u32), ((b"extcap not extracted\0".as_ptr()) as *const u8));
            }
            if extcap_present {
                lim_merge_extcap_struct((((&raw mut (*(bcn_2)).ExtCap)) as *mut sDot11fIEExtCap), (((&raw mut (extracted_extcap))) as *mut sDot11fIEExtCap), ((1 as i32)) != 0);
                populate_dot11f_bcn_prot_extcaps(mac_ctx, session, (((&raw mut (*(bcn_2)).ExtCap)) as *mut sDot11fIEExtCap));
                populate_dot11f_twt_extended_caps(mac_ctx, session, (((&raw mut (*(bcn_2)).ExtCap)) as *mut sDot11fIEExtCap));
            }
        }
        if ((((((*(session)).vhtCapability) as i32)) != 0) && ((((((*(session)).gLimOperatingMode).present) as i32)) != 0)) {
            populate_dot11f_operating_mode(mac_ctx, (((&raw mut (*(bcn_2)).OperatingMode)) as *mut sDot11fIEOperatingMode), session);
            lim_strip_ie(mac_ctx, addn_ie, (((&raw mut (addn_ielen))) as *mut u16), (((199 as i32)) as u8), (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (((1 as i32)) as u32));
        }
        omit_caps_for_2link_sap(bcn_2);
        n_status = dot11f_pack_beacon2(((mac_ctx) as *mut core::ffi::c_void), bcn_2, (*(session)).pSchBeaconFrameEnd, (((512 as i32)) as u32), (((&raw mut (n_bytes))) as *mut u32));
        if (((n_status) & ((((268435456 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to packed a tDot11fBeacon2 (0x%08x)\0".as_ptr()) as *const u8), ((b"sch_set_fixed_beacon_fields\0".as_ptr()) as *const u8), n_status);
            status = (((16 as i32)) as u32);
            break '__lbl_free_and_exit;
        } else {
            if (((!(((n_status) == ((0 as u32)))))) && ((!((((n_status) & ((((268435456 as i32)) as u32)))) != 0)))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Warnings while packing a tDot11fBeacon2(0x%08x)\0".as_ptr()) as *const u8), ((b"sch_set_fixed_beacon_fields\0".as_ptr()) as *const u8), n_status);
            }
        }
        if lim_is_session_eht_capable(session) {
            ie_buf_size = ((n_bytes) as u16);
            eht_op_ie = ((__qdf_mem_malloc((((257 as i32)) as u64), ((b"sch_set_fixed_beacon_fields\0".as_ptr()) as *const u8), (((1080 as i32)) as u32))) as *mut u8);
            if (!(!(eht_op_ie).is_null())) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for eht_op_ie\0".as_ptr()) as *const u8), ((b"sch_set_fixed_beacon_fields\0".as_ptr()) as *const u8));
                status = (((16 as i32)) as u32);
                break '__lbl_free_and_exit;
            }
            status = lim_strip_eht_op_ie(mac_ctx, (*(session)).pSchBeaconFrameEnd, (((&raw mut (ie_buf_size))) as *mut u16), eht_op_ie);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to strip EHT op IE\0".as_ptr()) as *const u8), ((b"sch_set_fixed_beacon_fields\0".as_ptr()) as *const u8));
                __qdf_mem_free(((eht_op_ie) as *mut core::ffi::c_void));
                status = (((16 as i32)) as u32);
                break '__lbl_free_and_exit;
            }
            lim_ieee80211_pack_ehtop(eht_op_ie, (*(bcn_2)).eht_op, (*(bcn_2)).VHTOperation, (*(bcn_2)).he_op, (*(bcn_2)).HTInfo);
            eht_op_ie_len = (((((((*(eht_op_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u8);
            qdf_mem_copy(((((*(session)).pSchBeaconFrameEnd).wrapping_offset((((ie_buf_size) as i32)) as isize)) as *mut core::ffi::c_void), ((eht_op_ie) as *const core::ffi::c_void), ((eht_op_ie_len) as u32));
            __qdf_mem_free(((eht_op_ie) as *mut core::ffi::c_void));
            n_bytes = ((((((ie_buf_size) as i32)).wrapping_add(((eht_op_ie_len) as i32)))) as u32);
            ie_buf_size = ((n_bytes) as u16);
            eht_cap_ie = ((__qdf_mem_malloc((((257 as i32)) as u64), ((b"sch_set_fixed_beacon_fields\0".as_ptr()) as *const u8), (((1110 as i32)) as u32))) as *mut u8);
            if (!(!(eht_cap_ie).is_null())) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: malloc failed for eht_cap_ie\0".as_ptr()) as *const u8), ((b"sch_set_fixed_beacon_fields\0".as_ptr()) as *const u8));
                status = (((16 as i32)) as u32);
                break '__lbl_free_and_exit;
            }
            status = lim_strip_eht_cap_ie(mac_ctx, (*(session)).pSchBeaconFrameEnd, (((&raw mut (ie_buf_size))) as *mut u16), eht_cap_ie);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to strip EHT cap IE\0".as_ptr()) as *const u8), ((b"sch_set_fixed_beacon_fields\0".as_ptr()) as *const u8));
                __qdf_mem_free(((eht_cap_ie) as *mut core::ffi::c_void));
                status = (((16 as i32)) as u32);
                break '__lbl_free_and_exit;
            }
            is_band_2g = wlan_reg_is_24ghz_ch_freq((*(session)).curr_op_freq);
            lim_ieee80211_pack_ehtcap(eht_cap_ie, (*(bcn_2)).eht_cap, (*(bcn_2)).he_cap, is_band_2g);
            eht_cap_ie_len = (((((((*(eht_cap_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u8);
            qdf_mem_copy(((((*(session)).pSchBeaconFrameEnd).wrapping_offset((((ie_buf_size) as i32)) as isize)) as *mut core::ffi::c_void), ((eht_cap_ie) as *const core::ffi::c_void), ((eht_cap_ie_len) as u32));
            __qdf_mem_free(((eht_cap_ie) as *mut core::ffi::c_void));
            n_bytes = ((((((ie_buf_size) as i32)).wrapping_add(((eht_cap_ie_len) as i32)))) as u32);
        }
        if (tpe_ie_len) != 0 {
            status = lim_fill_complete_tpe_ie((*(session)).ch_width, tpe_ie_len, transmit_power_env, num_transmit_power_env, ((*(session)).pSchBeaconFrameEnd).wrapping_offset((n_bytes) as isize));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"assemble tpe ie error\0".as_ptr()) as *const u8));
                tpe_ie_len = (0 as u16);
            }
            { let __old = n_bytes; let __nv = __old.wrapping_add(((tpe_ie_len) as u32)); n_bytes = __nv; __nv };
        }
        if (mlo_ie_len) != 0 {
            status = lim_fill_complete_mlo_ie(session, mlo_ie_len, ((*(session)).pSchBeaconFrameEnd).wrapping_offset((n_bytes) as isize));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"assemble ml ie error\0".as_ptr()) as *const u8));
                mlo_ie_len = (0 as u16);
            }
            { let __old = n_bytes; let __nv = __old.wrapping_add(((mlo_ie_len) as u32)); n_bytes = __nv; __nv };
        }
        ((*(mac_ctx)).sch).ecsa_count_offset = (0 as u32);
        ((*(mac_ctx)).sch).csa_count_offset = (0 as u32);
        if ((*(session)).dfsIncludeChanSwIe) != 0 {
            sch_get_csa_ecsa_count_offset((((*(session)).pSchBeaconFrameEnd) as *const u8), n_bytes, (((&raw mut (csa_count_offset))) as *mut u32), (((&raw mut (ecsa_count_offset))) as *mut u32));
        }
        if (csa_count_offset) != 0 {
            ((*(mac_ctx)).sch).csa_count_offset = (((((((((*(session)).schBeaconOffsetBegin) as i32)).wrapping_add(((tim_size) as i32)))) as u32)).wrapping_add(csa_count_offset));
        }
        if (ecsa_count_offset) != 0 {
            ((*(mac_ctx)).sch).ecsa_count_offset = (((((((((*(session)).schBeaconOffsetBegin) as i32)).wrapping_add(((tim_size) as i32)))) as u32)).wrapping_add(ecsa_count_offset));
        }
        if wlan_vdev_mlme_is_mlo_ap((*(session)).vdev) {
            lim_upt_mlo_partner_info(mac_ctx, session, (*(session)).pSchBeaconFrameEnd, n_bytes, (((((((*(session)).schBeaconOffsetBegin) as i32)).wrapping_add(((tim_size) as i32)))) as u16));
        }
        extra_ie = ((*(session)).pSchBeaconFrameEnd).wrapping_offset((n_bytes) as isize);
        extra_ie_offset = ((n_bytes) as u16);
        bcn_size_left = (((((((((512 as i32)).wrapping_sub(((tim_size) as i32)))).wrapping_sub((((*(session)).schBeaconOffsetBegin) as i32)))).wrapping_sub(((((n_bytes) as u16)) as i32)))) as u16);
        if ((((addn_ielen) as i32)) > ((0 as i32))) {
            sch_append_addn_ie(mac_ctx, session, ((*(session)).pSchBeaconFrameEnd).wrapping_offset((n_bytes) as isize), ((bcn_size_left) as u32), (((&raw mut (n_bytes))) as *mut u32), addn_ie, addn_ielen);
        }
        (*(session)).schBeaconOffsetEnd = ((n_bytes) as u16);
        extra_ie_len = ((n_bytes).wrapping_sub(((extra_ie_offset) as u32)));
        status = sch_get_p2p_ie_offset(extra_ie, extra_ie_len, (((&raw mut (p2p_ie_offset))) as *mut u16));
        if (((0 as u32)) == (status)) {
            ((*(mac_ctx)).sch).p2p_ie_offset = (((((((((((*(session)).schBeaconOffsetBegin) as i32)).wrapping_add(((tim_size) as i32)))).wrapping_add(((extra_ie_offset) as i32)))).wrapping_add(((p2p_ie_offset) as i32)))) as u16);
        } else {
            ((*(mac_ctx)).sch).p2p_ie_offset = (0 as u16);
        }
        __qdf_trace_noop((((53 as i32)) as u32), ((b"vdev %d: beacon begin offset %d fixed size %d csa_count_offset %d ecsa_count_offset %d max_bcn_size_left %d addn_ielen %d beacon end offset %d HT %d VHT %d HE %d EHT %d\0".as_ptr()) as *const u8), ((pe_session::__fld_get_vdev_id(((session) as *const pe_session))) as i32), ((offset) as i32), (((*(session)).schBeaconOffsetBegin) as i32), ((*(mac_ctx)).sch).csa_count_offset, ((*(mac_ctx)).sch).ecsa_count_offset, ((bcn_size_left) as i32), ((addn_ielen) as i32), (((*(session)).schBeaconOffsetEnd) as i32), ((((*(bcn_2)).HTCaps).present) as i32), ((((*(bcn_2)).VHTCaps).present) as i32), ((((*(bcn_2)).he_cap).present) as i32), ((((*(bcn_2)).eht_cap).present) as i32));
        if (((((*(mac_ctx)).sch).ecsa_count_offset) != 0) || ((((*(mac_ctx)).sch).csa_count_offset) != 0)) {
            wlan_reg_read_current_country((*(mac_ctx)).psoc, (((&raw mut (reg_cc))) as *mut u8));
            __qdf_trace_noop((((53 as i32)) as u32), ((b"ECSA/CSA : country:%s chan:%d freq %d width:%d reg:%d off:%d count %d mode %d\0".as_ptr()) as *const u8), (((&raw mut (reg_cc))) as *mut u8), ((((*(session)).gLimChannelSwitch).primaryChannel) as i32), ((*(session)).gLimChannelSwitch).sw_target_freq, ((*(session)).gLimChannelSwitch).ch_width, (if (((((*(bcn_2)).ext_chan_switch_ann).present) as i32)) != 0 { ((((*(bcn_2)).ext_chan_switch_ann).new_reg_class) as i32) } else { (0 as i32) }), ((((*(session)).gLimChannelSwitch).sec_ch_offset) as i32), ((((*(session)).gLimChannelSwitch).switchCount) as i32), ((((*(session)).gLimChannelSwitch).switchMode) as i32));
        }
        ((*(mac_ctx)).sch).beacon_changed = (((1 as i32)) as u8);
        status = (0 as u32);
    } // label: free_and_exit
    __qdf_mem_free(((bcn_1) as *mut core::ffi::c_void));
    __qdf_mem_free(((bcn_2) as *mut core::ffi::c_void));
    __qdf_mem_free(((wsc_prb_res) as *mut core::ffi::c_void));
    __qdf_mem_free(((addn_ie) as *mut core::ffi::c_void));
    __qdf_mem_free(((transmit_power_env) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1250
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_update_probe_rsp_template_ie_bitmap_beacon1(mut mac: *mut mac_context, mut beacon1: *mut sDot11fBeacon1, mut pe_session: *mut pe_session) -> u32 {
    let mut DefProbeRspIeBitmap: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut prb_rsp: *mut sDot11fProbeResponse = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDot11fProbeResponse);
    if (!(!(pe_session).is_null())) {
        __qdf_trace_noop((((53 as i32)) as u32), ((b"PESession is null!\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    DefProbeRspIeBitmap = (((((((&raw mut (*(pe_session)).DefProbeRspIeBitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
    prb_rsp = (((&raw mut (*(pe_session)).probeRespFrame)) as *mut sDot11fProbeResponse);
    (*(prb_rsp)).BeaconInterval = (*(beacon1)).BeaconInterval;
    qdf_mem_copy((((((&raw mut (*(prb_rsp)).Capabilities)) as *mut sDot11fFfCapabilities)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon1)).Capabilities)) as *mut sDot11fFfCapabilities)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((2u64)) as u32));
    if (((*(beacon1)).SSID).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (0 as u32));
        populate_dot11f_ssid(mac, (((&raw mut (*(pe_session)).ssId)) as *mut sSirMacSSid), (((&raw mut (*(prb_rsp)).SSID)) as *mut sDot11fIESSID));
    }
    if (((*(beacon1)).SuppRates).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((1 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).SuppRates)) as *mut sDot11fIESuppRates)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon1)).SuppRates)) as *mut sDot11fIESuppRates)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((14u64)) as u32));
    }
    if (((*(beacon1)).DSParams).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((3 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).DSParams)) as *mut sDot11fIEDSParams)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon1)).DSParams)) as *mut sDot11fIEDSParams)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((2u64)) as u32));
    }
    return (0 as u32);
}

// source line 1295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lim_update_probe_rsp_template_ie_bitmap_beacon2(mut mac: *mut mac_context, mut beacon2: *mut sDot11fBeacon2, mut DefProbeRspIeBitmap: *mut u32, mut prb_rsp: *mut sDot11fProbeResponse) {
    let mut i: u8 = 0 as u8;
    let mut num_tpe: u16 = (*(beacon2)).num_transmit_power_env;
    let mut num_rnr: u16 = (*(beacon2)).num_reduced_neighbor_report;
    if (((*(beacon2)).Country).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((7 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).Country)) as *mut sDot11fIECountry)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).Country)) as *mut sDot11fIECountry)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((248u64)) as u32));
    }
    if (((*(beacon2)).PowerConstraints).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((32 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).PowerConstraints)) as *mut sDot11fIEPowerConstraints)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).PowerConstraints)) as *mut sDot11fIEPowerConstraints)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((2u64)) as u32));
    }
    if (((*(beacon2)).ChanSwitchAnn).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((37 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).ChanSwitchAnn)) as *mut sDot11fIEChanSwitchAnn)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).ChanSwitchAnn)) as *mut sDot11fIEChanSwitchAnn)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((4u64)) as u32));
    }
    if (((*(beacon2)).ext_chan_switch_ann).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((60 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).ext_chan_switch_ann)) as *mut sDot11fIEext_chan_switch_ann)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).ext_chan_switch_ann)) as *mut sDot11fIEext_chan_switch_ann)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((5u64)) as u32));
    }
    if (((*(beacon2)).max_chan_switch_time).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((255 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).max_chan_switch_time)) as *mut sDot11fIEmax_chan_switch_time)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).max_chan_switch_time)) as *mut sDot11fIEmax_chan_switch_time)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((4u64)) as u32));
    }
    if (((*(beacon2)).SuppOperatingClasses).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((59 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).SuppOperatingClasses)) as *mut sDot11fIESuppOperatingClasses)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).SuppOperatingClasses)) as *mut sDot11fIESuppOperatingClasses)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((34u64)) as u32));
    }
    if (((*(beacon2)).ERPInfo).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((42 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).ERPInfo)) as *mut sDot11fIEERPInfo)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).ERPInfo)) as *mut sDot11fIEERPInfo)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((2u64)) as u32));
    }
    if (((*(beacon2)).ExtSuppRates).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((50 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).ExtSuppRates)) as *mut sDot11fIEExtSuppRates)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).ExtSuppRates)) as *mut sDot11fIEExtSuppRates)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((14u64)) as u32));
    }
    if (((*(beacon2)).WPA).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((221 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).WPA)) as *mut sDot11fIEWPA)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).WPA)) as *mut sDot11fIEWPA)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((48u64)) as u32));
    }
    if (((*(beacon2)).RSNOpaque).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((48 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).RSNOpaque)) as *mut sDot11fIERSNOpaque)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).RSNOpaque)) as *mut sDot11fIERSNOpaque)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((255u64)) as u32));
    }
    if (((*(beacon2)).WAPI).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((68 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).WAPI)) as *mut sDot11fIEWAPI)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).WAPI)) as *mut sDot11fIEWAPI)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((112u64)) as u32));
    }
    if (((*(beacon2)).EDCAParamSet).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((12 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).EDCAParamSet)) as *mut sDot11fIEEDCAParamSet)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).EDCAParamSet)) as *mut sDot11fIEEDCAParamSet)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((20u64)) as u32));
    }
    if (((*(beacon2)).HTCaps).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((45 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).HTCaps)) as *mut sDot11fIEHTCaps)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).HTCaps)) as *mut sDot11fIEHTCaps)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((60u64)) as u32));
    }
    if (((*(beacon2)).HTInfo).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((61 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).HTInfo)) as *mut sDot11fIEHTInfo)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).HTInfo)) as *mut sDot11fIEHTInfo)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((58u64)) as u32));
    }
    if (((*(beacon2)).VHTCaps).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((191 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).VHTCaps)) as *mut sDot11fIEVHTCaps)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((16u64)) as u32));
    }
    if (((*(beacon2)).VHTOperation).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((192 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).VHTOperation)) as *mut sDot11fIEVHTOperation)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((6u64)) as u32));
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_tpe) as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(beacon2)).transmit_power_env)) as *mut sDot11fIEtransmit_power_env)).wrapping_offset((i) as isize))).present) != 0 {
                set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((195 as i32)) as u32));
                qdf_mem_copy((((((((((&raw mut (*(prb_rsp)).transmit_power_env)) as *mut sDot11fIEtransmit_power_env)).wrapping_offset((i) as isize))) as *mut sDot11fIEtransmit_power_env)) as *mut core::ffi::c_void), (((((((((((&raw mut (*(beacon2)).transmit_power_env)) as *mut sDot11fIEtransmit_power_env)).wrapping_offset((i) as isize))) as *mut sDot11fIEtransmit_power_env)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((27u64)) as u32));
            }
        }
    }
    (*(prb_rsp)).num_transmit_power_env = num_tpe;
    if (((*(beacon2)).VHTExtBssLoad).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((193 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).VHTExtBssLoad)) as *mut sDot11fIEVHTExtBssLoad)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).VHTExtBssLoad)) as *mut sDot11fIEVHTExtBssLoad)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((6u64)) as u32));
    }
    if (((*(beacon2)).WMMParams).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((221 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).WMMParams)) as *mut sDot11fIEWMMParams)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).WMMParams)) as *mut sDot11fIEWMMParams)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((20u64)) as u32));
    }
    if (((*(beacon2)).WMMCaps).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((221 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).WMMCaps)) as *mut sDot11fIEWMMCaps)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).WMMCaps)) as *mut sDot11fIEWMMCaps)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((3u64)) as u32));
    }
    if (((*(beacon2)).qcn_ie).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((221 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).qcn_ie)) as *mut sDot11fIEqcn_ie)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).qcn_ie)) as *mut sDot11fIEqcn_ie)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((44u64)) as u32));
    }
    if (((*(beacon2)).ExtCap).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((127 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).ExtCap)) as *mut sDot11fIEExtCap)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).ExtCap)) as *mut sDot11fIEExtCap)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((257u64)) as u32));
    }
    if (((*(beacon2)).he_cap).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((255 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).he_cap)) as *mut sDot11fIEhe_cap)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).he_cap)) as *mut sDot11fIEhe_cap)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((60u64)) as u32));
    }
    if (((*(beacon2)).he_op).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((255 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).he_op)) as *mut sDot11fIEhe_op)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).he_op)) as *mut sDot11fIEhe_op)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((18u64)) as u32));
    }
    if (((*(beacon2)).spatial_reuse).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((255 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).spatial_reuse)) as *mut sDot11fIEspatial_reuse)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).spatial_reuse)) as *mut sDot11fIEspatial_reuse)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((21u64)) as u32));
    }
    if (((*(beacon2)).he_6ghz_band_cap).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((255 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).he_6ghz_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).he_6ghz_band_cap)) as *mut sDot11fIEhe_6ghz_band_cap)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((4u64)) as u32));
    }
    if (((*(beacon2)).eht_cap).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((255 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).eht_cap)) as *mut sDot11fIEeht_cap)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).eht_cap)) as *mut sDot11fIEeht_cap)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((92u64)) as u32));
    }
    if (((*(beacon2)).eht_op).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((255 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).eht_op)) as *mut sDot11fIEeht_op)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).eht_op)) as *mut sDot11fIEeht_op)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((12u64)) as u32));
    }
    if (((*(beacon2)).mlo_ie).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((255 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).mlo_ie)) as *mut sDot11fIEmlo_ie)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).mlo_ie)) as *mut sDot11fIEmlo_ie)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((257u64)) as u32));
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_rnr) as i32)))) { break '__kf_loop_2; }
            if (!((((*((((&raw mut (*(beacon2)).reduced_neighbor_report)) as *mut sDot11fIEreduced_neighbor_report)).wrapping_offset((i) as isize))).present) != 0)) {
                continue '__kf_loop_2;
            }
            set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((201 as i32)) as u32));
            qdf_mem_copy((((((((((&raw mut (*(prb_rsp)).reduced_neighbor_report)) as *mut sDot11fIEreduced_neighbor_report)).wrapping_offset((i) as isize))) as *mut sDot11fIEreduced_neighbor_report)) as *mut core::ffi::c_void), (((((((((&raw mut (*(beacon2)).reduced_neighbor_report)) as *mut sDot11fIEreduced_neighbor_report)).wrapping_offset((i) as isize))) as *mut sDot11fIEreduced_neighbor_report)) as *const core::ffi::c_void), (((28u64)) as u32));
        }
    }
    (*(prb_rsp)).num_reduced_neighbor_report = num_rnr;
    if (((*(beacon2)).TPCReport).present) != 0 {
        set_probe_rsp_ie_bitmap(DefProbeRspIeBitmap, (((35 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(prb_rsp)).TPCReport)) as *mut sDot11fIETPCReport)) as *mut core::ffi::c_void), (((((((&raw mut (*(beacon2)).TPCReport)) as *mut sDot11fIETPCReport)) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((3u64)) as u32));
    }
}

// source line 1575
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_probe_rsp_ie_bitmap(mut IeBitmap: *mut u32, mut pos: u32) {
    let mut index: u32 = 0 as u32;
    let mut temp: u32 = 0 as u32;
    index = ((pos) >> (((5 as i32)) as u32));
    if ((index) >= ((((8 as i32)) as u32))) {
        return;
    }
    temp = (*(IeBitmap).wrapping_offset((index) as isize));
    { let __old = temp; let __nv = (__old | ((((((1 as i32)) << ((((pos) & ((((31 as i32)) as u32)))) as u32))) as u32))); temp = __nv; __nv };
    (*(IeBitmap).wrapping_offset((index) as isize)) = temp;
}

// source line 1600
unsafe extern "C" fn write_beacon_to_memory(mut mac: *mut mac_context, mut size: u16, mut length: u16, mut pe_session: *mut pe_session, mut reason: u32) -> u32 {
    let mut i: u16 = 0 as u16;
    let mut pBeacon: *mut sAniBeaconStruct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sAniBeaconStruct);
    let mut status: u32 = 0 as u32;
    if ((((length) as i32)) > ((0 as i32))) {
        if ((((((size) as i32)).wrapping_add((((*(pe_session)).schBeaconOffsetEnd) as i32)))) > ((512 as i32))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: beacon tmp fail size %d BeaconOffsetEnd %d\0".as_ptr()) as *const u8), ((b"write_beacon_to_memory\0".as_ptr()) as *const u8), ((size) as i32), (((*(pe_session)).schBeaconOffsetEnd) as i32));
            return (((16 as i32)) as u32);
        }
        lim_reorder_vendor_ies(mac, (*(pe_session)).pSchBeaconFrameEnd, (*(pe_session)).schBeaconOffsetEnd);
        {
            i = (0 as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(pe_session)).schBeaconOffsetEnd) as i32)))) { break '__kf_loop_1; }
                (*((*(pe_session)).pSchBeaconFrameBegin).wrapping_offset(({ let __old = size; let __nv = (__old).wrapping_add(1); size = __nv; __old }) as isize)) = (*((*(pe_session)).pSchBeaconFrameEnd).wrapping_offset((i) as isize));
            }
        }
    }
    pBeacon = (((*(pe_session)).pSchBeaconFrameBegin) as *mut sAniBeaconStruct);
    if ((((length) as i32)) == ((0 as i32))) {
        core::ptr::write_unaligned(((&raw mut (*(pBeacon)).beaconLength)) as *mut u32, (0 as u32));
        size = (((4 as i32)) as u16);
    } else {
        core::ptr::write_unaligned(((&raw mut (*(pBeacon)).beaconLength)) as *mut u32, ((((((((size) as u32)) as u64)).wrapping_sub((4u64)))) as u32));
    }
    if (!((((*(mac)).sch).beacon_changed) != 0)) {
        return (((16 as i32)) as u32);
    }
    status = sch_send_beacon_req(mac, (*(pe_session)).pSchBeaconFrameBegin, size, pe_session, reason);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sch_send_beacon_req() returned an error %d, size %d\0".as_ptr()) as *const u8), ((b"write_beacon_to_memory\0".as_ptr()) as *const u8), status, ((size) as i32));
    }
    ((*(mac)).sch).beacon_changed = (0 as u8);
    return status;
}

// source line 1665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sch_generate_tim(mut mac: *mut mac_context, mut pPtr: *mut *mut u8, mut timLength: *mut u16, mut dtimPeriod: u8) {
    let mut ptr: *mut u8 = (*(pPtr));
    let mut val: u32 = (0 as u32);
    let mut minAid: u32 = (((1 as i32)) as u32);
    let mut maxAid: u32 = (((41 as i32)) as u32);
    let mut N1: u8 = (({ let __a: u32 = minAid; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    let mut N2: u8 = (({ let __a: u32 = maxAid; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    if (((((N1) as i32)) & ((1 as i32)))) != 0 {
        { let __old = N1; let __nv = (__old).wrapping_sub(1); N1 = __nv; __old };
    }
    (*(timLength)) = ((((((((N2) as i32)).wrapping_sub(((N1) as i32)))).wrapping_add((4 as i32)))) as u16);
    val = ((dtimPeriod) as u32);
    (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (((5 as i32)) as u8);
    (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (((*(timLength))) as u8);
    (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (((255 as i32)) as u8);
    (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = ((val) as u8);
    (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (((255 as i32)) as u8);
    { let __old = ptr; let __nv = __old.wrapping_offset((((((((N2) as i32)).wrapping_sub(((N1) as i32)))).wrapping_add((1 as i32)))) as isize); ptr = __nv; __nv };
    (*(pPtr)) = ptr;
}

// source line 1701
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sch_process_pre_beacon_ind(mut mac: *mut mac_context, mut limMsg: *mut scheduler_msg, mut reason: u32) -> u32 {
    let mut pMsg: *mut beacon_gen_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut beacon_gen_params);
    let mut beaconSize: u32 = 0 as u32;
    let mut pe_session: *mut pe_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session);
    let mut sessionId: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut timLength: u16 = 0 as u16;
    '__lbl_end: {
        pMsg = (((*(limMsg)).bodyptr) as *mut beacon_gen_params);
        status = (((16 as i32)) as u32);
        pe_session = pe_find_session_by_bssid(mac, (((&raw mut (*(pMsg)).bssid)) as *mut u8), (((&raw mut (sessionId))) as *mut u8));
        if (!(!(pe_session).is_null())) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: session lookup fails\0".as_ptr()) as *const u8), ((b"sch_process_pre_beacon_ind\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        beaconSize = (((*(pe_session)).schBeaconOffsetBegin) as u32);
        if (((*(pe_session)).limSmeState) != ((((16 as i32)) as u32))) {
            __qdf_trace_noop((((53 as i32)) as u32), ((b"PreBeaconInd received in invalid state: %d\0".as_ptr()) as *const u8), (*(pe_session)).limSmeState);
            break '__lbl_end;
        }
        match (((*(pe_session)).limSystemRole) as i128) {
            1 => '__kf_sw_1: {
                {
                    ptr = (((((*(pe_session)).pSchBeaconFrameBegin).wrapping_offset(((*(pe_session)).schBeaconOffsetBegin) as isize))) as *mut u8);
                    timLength = (0 as u16);
                    if (((((*(pe_session)).statypeForBss) as i32)) == ((0 as i32))) {
                        sch_generate_tim(mac, (((&raw mut (ptr))) as *mut *mut u8), (((&raw mut (timLength))) as *mut u16), (*(pe_session)).dtimPeriod);
                        { let __old = beaconSize; let __nv = __old.wrapping_add((((((2 as i32)).wrapping_add(((timLength) as i32)))) as u32)); beaconSize = __nv; __nv };
                        status = write_beacon_to_memory(mac, ((beaconSize) as u16), ((beaconSize) as u16), pe_session, reason);
                    } else {
                        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can not send beacon for PEER session entry\0".as_ptr()) as *const u8), ((b"sch_process_pre_beacon_ind\0".as_ptr()) as *const u8));
                    }
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error-PE has Receive PreBeconGenIndication when System is in %d role\0".as_ptr()) as *const u8), ((b"sch_process_pre_beacon_ind\0".as_ptr()) as *const u8), (*(pe_session)).limSystemRole);
            },
        }
    } // label: end
    __qdf_mem_free(((pMsg) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

