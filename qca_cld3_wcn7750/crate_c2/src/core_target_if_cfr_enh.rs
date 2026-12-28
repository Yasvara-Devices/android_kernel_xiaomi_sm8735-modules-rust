// ===========================================================================
// LAYER 1: Module Core Logic — target_if_cfr_enh
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/cfr/src/target_if_cfr_enh.c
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
    pub static mut end_magic: u32 = (3199196845 as u32);
}
use __globals::end_magic;

// source line 57
#[inline(always)]
unsafe extern "C" fn snr_to_signal_strength(mut snr: u8) -> u32 {
    return (((if ((((snr) as i32)) != ((128 as i32))) { ((((((snr) as i8)) as i32)).wrapping_add(((96 as i32)).wrapping_neg())) } else { ((((snr) as i8)) as i32) })) as u32);
}

// source line 76
#[inline(always)]
unsafe extern "C" fn target_if_snr_to_signal_strength(mut target_type: u32, mut meta: *mut enh_cfr_metadata, mut ppdu: *mut cdp_rx_indication_ppdu) {
    let mut i: u8 = 0 as u8;
    if ((target_type) == ((((36 as i32)) as u32))) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(meta)).chain_rssi)) as *mut u32)).wrapping_offset((i) as isize)) = (((((*((((&raw mut (*(ppdu)).per_chain_rssi)) as *mut u8)).wrapping_offset((i) as isize))) as i8)) as u32);
            }
        }
    } else {
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_2; }
                (*((((&raw mut (*(meta)).chain_rssi)) as *mut u32)).wrapping_offset((i) as isize)) = snr_to_signal_strength((*((((&raw mut (*(ppdu)).per_chain_rssi)) as *mut u8)).wrapping_offset((i) as isize)));
            }
        }
    }
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_dump_lut_enh(mut pdev: *mut wlan_objmgr_pdev) {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut lut: *mut look_up_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut look_up_table);
    let mut i: i32 = (0 as i32);
    let mut diff: u64 = 0 as u64;
    let mut retval: u32 = (0 as u32);
    retval = wlan_objmgr_pdev_try_get_ref(pdev, (((48 as i32)) as u32));
    if ((retval) != ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get pdev reference\0".as_ptr()) as *const u8), ((b"target_if_cfr_dump_lut_enh\0".as_ptr()) as *const u8));
        return;
    }
    pcfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(pcfr).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object for CFR is null\0".as_ptr()) as *const u8), ((b"target_if_cfr_dump_lut_enh\0".as_ptr()) as *const u8));
        wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(pcfr)).lut_lock)) as *mut qdf_spinlock), ((b"target_if_cfr_dump_lut_enh\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pcfr)).lut_num))) { break '__kf_loop_1; }
            lut = get_lut_entry(pcfr, i);
            if (!(!(lut).is_null())) {
                continue '__kf_loop_1;
            }
            if ((((((*(lut)).dbr_recv) as i32)) ^ ((((*(lut)).tx_recv) as i32)))) != 0 {
                diff = (if (((*(lut)).dbr_tstamp) > ((*(lut)).txrx_tstamp)) { (((*(lut)).dbr_tstamp).wrapping_sub((*(lut)).txrx_tstamp)) } else { (((*(lut)).txrx_tstamp).wrapping_sub((*(lut)).dbr_tstamp)) });
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(pcfr)).lut_lock)) as *mut qdf_spinlock));
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
}

// source line 148
unsafe extern "C" fn dump_freeze_tlv(mut freeze_tlv: *mut core::ffi::c_void, mut cookie: u32) {
    let mut freeze: *mut macrx_freeze_capture_channel = ((freeze_tlv) as *mut macrx_freeze_capture_channel);
    __qdf_trace_noop((((106 as i32)) as u32), ((b"<DBRCOMP><FREEZE><%u>\nfreeze: %d capture_reason: %d packet_type: 0x%x\npacket_subtype: 0x%x sw_peer_id_valid: %d sw_peer_id: %d\nphy_ppdu_id: 0x%04x packet_ta_upper_16: 0x%04x\npacket_ta_mid_16: 0x%04x packet_ta_lower_16: 0x%04x\npacket_ra_upper_16: 0x%04x packet_ra_mid_16: 0x%04x\npacket_ra_lower_16: 0x%04x tsf_timestamp_63_48: 0x%04x\ntsf_timestamp_47_32: 0x%04x tsf_timestamp_31_16: 0x%04x\ntsf_timestamp_15_0: 0x%04x user_index_or_user_mask_5_0: %d\ndirected: %d\n\0".as_ptr()) as *const u8), cookie, ((macrx_freeze_capture_channel::__bf_get_freeze(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_capture_reason(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_packet_type(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_packet_sub_type(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_sw_peer_id_valid(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_sw_peer_id(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_phy_ppdu_id(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_packet_ta_upper_16(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_packet_ta_mid_16(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_packet_ta_lower_16(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_packet_ra_upper_16(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_packet_ra_mid_16(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_packet_ra_lower_16(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_tsf_timestamp_63_48(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_tsf_timestamp_47_32(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_tsf_timestamp_31_16(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_tsf_timestamp_15_0(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_user_index_or_user_mask_5_0(((freeze) as *const macrx_freeze_capture_channel))) as i32), ((macrx_freeze_capture_channel::__bf_get_directed(((freeze) as *const macrx_freeze_capture_channel))) as i32));
}

// source line 192
unsafe extern "C" fn dump_freeze_tlv_v3(mut freeze_tlv: *mut core::ffi::c_void, mut cookie: u32) {
    let mut freeze: *mut macrx_freeze_capture_channel_v3 = ((freeze_tlv) as *mut macrx_freeze_capture_channel_v3);
    __qdf_trace_noop((((106 as i32)) as u32), ((b"<DBRCOMP><FREEZE><%u>\nfreeze: %d capture_reason: %d packet_type: 0x%x\npacket_subtype: 0x%x sw_peer_id_valid: %d sw_peer_id: %d\nphy_ppdu_id: 0x%04x packet_ta_upper_16: 0x%04x\npacket_ta_mid_16: 0x%04x packet_ta_lower_16: 0x%04x\npacket_ra_upper_16: 0x%04x packet_ra_mid_16: 0x%04x\npacket_ra_lower_16: 0x%04x\ntsf_63_48_or_user_mask_36_32: 0x%04x\ntsf_timestamp_47_32: 0x%04x\ntsf_timestamp_31_16: 0x%04x\ntsf_timestamp_15_0: 0x%04x\nuser_index_or_user_mask_15_0: 0x%04x\nuser_mask_31_16: 0x%04x\ndirected: %d\n\0".as_ptr()) as *const u8), cookie, ((macrx_freeze_capture_channel_v3::__bf_get_freeze(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_capture_reason(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_packet_type(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_packet_sub_type(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_sw_peer_id_valid(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_sw_peer_id(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_phy_ppdu_id(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_packet_ta_upper_16(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_packet_ta_mid_16(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_packet_ta_lower_16(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_packet_ra_upper_16(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_packet_ra_mid_16(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_packet_ra_lower_16(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_tsf_63_48_or_user_mask_36_32(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_tsf_timestamp_47_32(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_tsf_timestamp_31_16(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_tsf_timestamp_15_0(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_user_index_or_user_mask_15_0(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_user_mask_31_16(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32), ((macrx_freeze_capture_channel_v3::__bf_get_directed(((freeze) as *const macrx_freeze_capture_channel_v3))) as i32));
}

// source line 241
unsafe extern "C" fn dump_freeze_tlv_v5(mut freeze_tlv: *mut core::ffi::c_void, mut cookie: u32) {
    let mut freeze: *mut macrx_freeze_capture_channel_v5 = ((freeze_tlv) as *mut macrx_freeze_capture_channel_v5);
    __qdf_trace_noop((((106 as i32)) as u32), ((b"<DBRCOMP><FREEZE><%u>\nfreeze: %d capture_reason: %d packet_type: 0x%x\npacket_subtype: 0x%x sw_peer_id_valid: %d sw_peer_id: %d\nphy_ppdu_id: 0x%04x packet_ta_lower_16: 0x%04x\npacket_ta_mid_16: 0x%04x packet_ta_upper_16: 0x%04x\npacket_ra_lower_16: 0x%04x packet_ra_mid_16: 0x%04x\npacket_ra_upper_16: 0x%04x\ntsf_timestamp_15_0: 0x%04x\ntsf_timestamp_31_16: 0x%04x\ntsf_timestamp_47_32: 0x%04x\ntsf_timestamp_63_48: 0x%04x\nuser_index_or_user_mask_5_0: 0x%04x\ndirected: %d\nuser_mask_21_6: 0x%04x\nuser_mask_36_22: 0x%04x\n\0".as_ptr()) as *const u8), cookie, ((macrx_freeze_capture_channel_v5::__bf_get_freeze(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_capture_reason(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_packet_type(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_packet_sub_type(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_sw_peer_id_valid(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_sw_peer_id(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_phy_ppdu_id(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_packet_ta_lower_16(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_packet_ta_mid_16(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_packet_ta_upper_16(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_packet_ra_lower_16(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_packet_ra_mid_16(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_packet_ra_upper_16(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_tsf_timestamp_15_0(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_tsf_timestamp_31_16(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_tsf_timestamp_47_32(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_tsf_timestamp_63_48(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_user_index_or_user_mask_5_0(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_directed(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_user_mask_21_6(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32), ((macrx_freeze_capture_channel_v5::__bf_get_user_mask_36_22(((freeze) as *const macrx_freeze_capture_channel_v5))) as i32));
}

// source line 293
unsafe extern "C" fn dump_mu_rx_info(mut mu_rx_user_info: *mut core::ffi::c_void, mut mu_rx_num_users: u8, mut cookie: u32) {
    let mut i: u8 = 0 as u8;
    let mut ul_mu_user_info: *mut uplink_user_setup_info = ((mu_rx_user_info) as *mut uplink_user_setup_info);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((mu_rx_num_users) as i32)))) { break '__kf_loop_1; }
            __qdf_trace_noop((((106 as i32)) as u32), ((b"<DBRCOMP><MU><%u>\n<user_id:%d>\nbw_info_valid = %d\nuplink_receive_type = %d\nuplink_11ax_mcs = %d\nru_width = %d\nnss = %d\nstream_offset = %d\nsta_dcm = %d\nsta_coding = %d\nru_start_index = %d\n\0".as_ptr()) as *const u8), cookie, ((i) as i32), ((uplink_user_setup_info::__bf_get_bw_info_valid(((ul_mu_user_info) as *const uplink_user_setup_info))) as i32), ((uplink_user_setup_info::__bf_get_uplink_receive_type(((ul_mu_user_info) as *const uplink_user_setup_info))) as i32), ((uplink_user_setup_info::__bf_get_uplink_11ax_mcs(((ul_mu_user_info) as *const uplink_user_setup_info))) as i32), ((uplink_user_setup_info::__bf_get_ru_width(((ul_mu_user_info) as *const uplink_user_setup_info))) as i32), ((uplink_user_setup_info::__bf_get_nss(((ul_mu_user_info) as *const uplink_user_setup_info))) as i32), ((uplink_user_setup_info::__bf_get_stream_offset(((ul_mu_user_info) as *const uplink_user_setup_info))) as i32), ((uplink_user_setup_info::__bf_get_sta_dcm(((ul_mu_user_info) as *const uplink_user_setup_info))) as i32), ((uplink_user_setup_info::__bf_get_sta_coding(((ul_mu_user_info) as *const uplink_user_setup_info))) as i32), ((uplink_user_setup_info::__bf_get_ru_start_index(((ul_mu_user_info) as *const uplink_user_setup_info))) as i32));
            { let __old = ul_mu_user_info; let __nv = __old.wrapping_offset(((1 as i32)) as isize); ul_mu_user_info = __nv; __nv };
        }
    }
}

// source line 336
unsafe extern "C" fn dump_mu_rx_info_v2(mut mu_rx_user_info: *mut core::ffi::c_void, mut mu_rx_num_users: u8, mut cookie: u32) {
    let mut i: u8 = 0 as u8;
    let mut ul_mu_user_info: *mut uplink_user_setup_info_v2 = ((mu_rx_user_info) as *mut uplink_user_setup_info_v2);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((mu_rx_num_users) as i32)))) { break '__kf_loop_1; }
            __qdf_trace_noop((((106 as i32)) as u32), ((b"<DBRCOMP><MU><%u>\n<user_id:%d>\nbw_info_valid = %d\nuplink_receive_type = %d\nuplink_11ax_mcs = %d\nnss = %d\nstream_offset = %d\nsta_dcm = %d\nsta_coding = %d\nru_type_80_0 = %d\nru_type_80_1 = %d\nru_type_80_2 = %d\nru_type_80_3 = %d\nru_start_index_80_0 = %d\nru_start_index_80_1 = %d\nru_start_index_80_2 = %d\nru_start_index_80_3 = %d\n\0".as_ptr()) as *const u8), cookie, ((i) as i32), ((uplink_user_setup_info_v2::__bf_get_bw_info_valid(((ul_mu_user_info) as *const uplink_user_setup_info_v2))) as i32), ((uplink_user_setup_info_v2::__bf_get_uplink_receive_type(((ul_mu_user_info) as *const uplink_user_setup_info_v2))) as i32), ((uplink_user_setup_info_v2::__bf_get_uplink_11ax_mcs(((ul_mu_user_info) as *const uplink_user_setup_info_v2))) as i32), ((uplink_user_setup_info_v2::__bf_get_nss(((ul_mu_user_info) as *const uplink_user_setup_info_v2))) as i32), ((uplink_user_setup_info_v2::__bf_get_stream_offset(((ul_mu_user_info) as *const uplink_user_setup_info_v2))) as i32), ((uplink_user_setup_info_v2::__bf_get_sta_dcm(((ul_mu_user_info) as *const uplink_user_setup_info_v2))) as i32), ((uplink_user_setup_info_v2::__bf_get_sta_coding(((ul_mu_user_info) as *const uplink_user_setup_info_v2))) as i32), ((uplink_user_setup_info_v2::__bf_get_ru_type_80_0(((ul_mu_user_info) as *const uplink_user_setup_info_v2))) as i32), ((uplink_user_setup_info_v2::__bf_get_ru_type_80_1(((ul_mu_user_info) as *const uplink_user_setup_info_v2))) as i32), ((uplink_user_setup_info_v2::__bf_get_ru_type_80_2(((ul_mu_user_info) as *const uplink_user_setup_info_v2))) as i32), ((uplink_user_setup_info_v2::__bf_get_ru_type_80_3(((ul_mu_user_info) as *const uplink_user_setup_info_v2))) as i32), ((uplink_user_setup_info_v2::__bf_get_ru_start_index_80_0(((ul_mu_user_info) as *const uplink_user_setup_info_v2))) as i32), ((uplink_user_setup_info_v2::__bf_get_ru_start_index_80_1(((ul_mu_user_info) as *const uplink_user_setup_info_v2))) as i32), ((uplink_user_setup_info_v2::__bf_get_ru_start_index_80_2(((ul_mu_user_info) as *const uplink_user_setup_info_v2))) as i32), ((uplink_user_setup_info_v2::__bf_get_ru_start_index_80_3(((ul_mu_user_info) as *const uplink_user_setup_info_v2))) as i32));
            { let __old = ul_mu_user_info; let __nv = __old.wrapping_offset(((1 as i32)) as isize); ul_mu_user_info = __nv; __nv };
        }
    }
}

// source line 383
unsafe extern "C" fn dump_metadata(mut header: *mut csi_cfr_header, mut cookie: u32) {
    let mut user_id: u8 = 0 as u8;
    let mut chain_id: u8 = 0 as u8;
    let mut meta: *mut enh_cfr_metadata = (((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata);
    let mut usermac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    __qdf_trace_noop((((106 as i32)) as u32), ((b"<METADATA><%u>\nstart_magic_num = 0x%x\nvendorid = 0x%x\ncfr_metadata_version = %d\ncfr_data_version = %d\ncfr_metadata_len = %d\nchip_type = %d\nplatform_type = %d\nstatus = %d\ncapture_bw = %d\nchannel_bw = %d\nphy_mode = %d\nprim20_chan = %d\ncenter_freq1 = %d\ncenter_freq2 = %d\nack_capture_mode = %d\ncfr_capture_type = %d\nsts_count = %d\nnum_rx_chain = %d\ntimestamp = %llu\nlength = %d\nis_mu_ppdu = %d\nnum_users = %d\n\0".as_ptr()) as *const u8), cookie, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(header)).cmn)) as *mut cfr_header_cmn)).start_magic_num)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(header)).cmn)) as *mut cfr_header_cmn)).vendorid)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(header)).cmn)) as *mut cfr_header_cmn)).cfr_metadata_version)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(header)).cmn)) as *mut cfr_header_cmn)).cfr_data_version)) as *const u8)) as i32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(header)).cmn)) as *mut cfr_header_cmn)).cfr_metadata_len)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(header)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(header)).cmn)) as *mut cfr_header_cmn)).pltform_type)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(meta)).status)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(meta)).capture_bw)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(meta)).channel_bw)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(meta)).phy_mode)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(meta)).prim20_chan)) as *const u16)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(meta)).center_freq1)) as *const u16)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(meta)).center_freq2)) as *const u16)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(meta)).capture_mode)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(meta)).capture_type)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(meta)).sts_count)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(meta)).num_rx_chain)) as *const u8)) as i32), core::ptr::read_unaligned(((&raw mut (*(meta)).timestamp)) as *const u64), core::ptr::read_unaligned(((&raw mut (*(meta)).length)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*(meta)).is_mu_ppdu)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*(meta)).num_mu_users)) as *const u8)) as i32));
    if (core::ptr::read_unaligned(((&raw mut (*(meta)).is_mu_ppdu)) as *const u8)) != 0 {
        {
            user_id = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = user_id; let __nv = (__old).wrapping_add(1); user_id = __nv; __old }; }
                if !(((((user_id) as i32)) < (((core::ptr::read_unaligned(((&raw mut (*(meta)).num_mu_users)) as *const u8)) as i32)))) { break '__kf_loop_1; }
                usermac = (((((((&raw mut (*(((&raw mut (*(meta)).peer_addr)) as *mut __anon_rec_aa7e56d723aa)).mu_peer_addr)) as *mut [u8; 6])).wrapping_offset((user_id) as isize))) as *mut u8);
                __qdf_trace_noop((((106 as i32)) as u32), ((b"peermac[%d]: %pM\0".as_ptr()) as *const u8), ((user_id) as i32), usermac);
            }
        }
    } else {
        __qdf_trace_noop((((106 as i32)) as u32), ((b"peermac: %pM\0".as_ptr()) as *const u8), (((&raw mut (*(((&raw mut (*(meta)).peer_addr)) as *mut __anon_rec_aa7e56d723aa)).su_peer_addr)) as *mut u8));
    }
    {
        chain_id = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = chain_id; let __nv = (__old).wrapping_add(1); chain_id = __nv; __old }; }
            if !(((((chain_id) as i32)) < ((8 as i32)))) { break '__kf_loop_2; }
            __qdf_trace_noop((((106 as i32)) as u32), ((b"chain_rssi[%d] = %d\n\0".as_ptr()) as *const u8), ((chain_id) as i32), (*((((&raw mut (*(meta)).chain_rssi)) as *mut u32)).wrapping_offset((chain_id) as isize)));
        }
    }
    {
        chain_id = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = chain_id; let __nv = (__old).wrapping_add(1); chain_id = __nv; __old }; }
            if !(((((chain_id) as i32)) < ((8 as i32)))) { break '__kf_loop_3; }
            __qdf_trace_noop((((106 as i32)) as u32), ((b"chain_phase[%d] = %d\n\0".as_ptr()) as *const u8), ((chain_id) as i32), (((*((((&raw mut (*(meta)).chain_phase)) as *mut u16)).wrapping_offset((chain_id) as isize))) as i32));
        }
    }
    if ((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(header)).cmn)) as *mut cfr_header_cmn)).cfr_metadata_version)) as *const u8)) as i32)) >= ((5 as i32))) {
        __qdf_trace_noop((((106 as i32)) as u32), ((b"rtt_cfo_measurement = %d\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(meta)).rtt_cfo_measurement)) as *const u32));
        __qdf_trace_noop((((106 as i32)) as u32), ((b"rx_start_ts = %u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(meta)).rx_start_ts)) as *const u32));
        {
            chain_id = (0 as u8);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = chain_id; let __nv = (__old).wrapping_add(1); chain_id = __nv; __old }; }
                if !(((((chain_id) as i32)) < ((8 as i32)))) { break '__kf_loop_4; }
                __qdf_trace_noop((((106 as i32)) as u32), ((b"agc_gain[%d] = %d\n\0".as_ptr()) as *const u8), ((chain_id) as i32), (((*((((&raw mut (*(meta)).agc_gain)) as *mut u8)).wrapping_offset((chain_id) as isize))) as i32));
                __qdf_trace_noop((((106 as i32)) as u32), ((b"agc_gain_tbl_idx[%d] = %d\n\0".as_ptr()) as *const u8), ((chain_id) as i32), (((*((((&raw mut (*(meta)).agc_gain_tbl_index)) as *mut u8)).wrapping_offset((chain_id) as isize))) as i32));
            }
        }
        __qdf_trace_noop((((106 as i32)) as u32), ((b"mcs_rate = %u\n\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(meta)).mcs_rate)) as *const u16)) as i32));
        __qdf_trace_noop((((106 as i32)) as u32), ((b"gi_type = %u\n\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(meta)).gi_type)) as *const u16)) as i32));
    }
}

// source line 489
unsafe extern "C" fn dump_enh_dma_hdr(mut dma_hdr: *mut whal_cfir_enhanced_hdr, mut freeze_tlv: *mut core::ffi::c_void, mut mu_rx_user_info: *mut core::ffi::c_void, mut header: *mut csi_cfr_header, mut error: i32, mut cookie: u32) {
    if (!((error) != 0)) {
        if ((((whal_cfir_enhanced_hdr::__bf_get_header_version(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32)) == ((9 as i32))) {
            __qdf_trace_noop((((106 as i32)) as u32), ((b"<DBRCOMP><%u>\nTag: 0x%02x Length: %d udone: %d\nctype: %d preamble: %d Nss: %d\nnum_chains: %d bw: %d peervalid: %d\npeer_id: %d ppdu_id: 0x%04x\ntotal_bytes: %d header_version: %d\ntarget_id: %d cfr_fmt: %d\nmu_rx_data_incl: %d freeze_data_incl: %d\nmu_rx_num_users: %d decimation_factor: %d\nfreeze_tlv_version: %d\nhe_ltf_type: %u ext_preamble_type = %u\n\0".as_ptr()) as *const u8), cookie, ((whal_cfir_enhanced_hdr::__bf_get_tag(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_length(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_upload_done(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_capture_type(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_preamble_type(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_nss(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_num_chains(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_upload_pkt_bw(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_sw_peer_id_valid(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_sw_peer_id(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_phy_ppdu_id(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), (((*(dma_hdr)).total_bytes) as i32), ((whal_cfir_enhanced_hdr::__bf_get_header_version(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_target_id(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_cfr_fmt(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_mu_rx_data_incl(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_freeze_data_incl(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_mu_rx_num_users(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_decimation_factor(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_freeze_tlv_version(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_rsvd3(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), (((*(dma_hdr)).rsvd4) as i32));
        } else {
            __qdf_trace_noop((((106 as i32)) as u32), ((b"<DBRCOMP><%u>\nTag: 0x%02x Length: %d udone: %d\nctype: %d preamble: %d Nss: %d\nnum_chains: %d bw: %d peervalid: %d\npeer_id: %d ppdu_id: 0x%04x\ntotal_bytes: %d header_version: %d\ntarget_id: %d cfr_fmt: %d\nmu_rx_data_incl: %d freeze_data_incl: %d\nmu_rx_num_users: %d decimation_factor: %d\nfreeze_tlv_version: %d\n\0".as_ptr()) as *const u8), cookie, ((whal_cfir_enhanced_hdr::__bf_get_tag(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_length(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_upload_done(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_capture_type(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_preamble_type(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_nss(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_num_chains(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_upload_pkt_bw(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_sw_peer_id_valid(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_sw_peer_id(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_phy_ppdu_id(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), (((*(dma_hdr)).total_bytes) as i32), ((whal_cfir_enhanced_hdr::__bf_get_header_version(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_target_id(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_cfr_fmt(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_mu_rx_data_incl(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_freeze_data_incl(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_mu_rx_num_users(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_decimation_factor(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_freeze_tlv_version(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32));
        }
        if (whal_cfir_enhanced_hdr::__bf_get_freeze_data_incl(((dma_hdr) as *const whal_cfir_enhanced_hdr))) != 0 {
            if ((((whal_cfir_enhanced_hdr::__bf_get_freeze_tlv_version(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32)) == ((3 as i32))) {
                dump_freeze_tlv_v3(freeze_tlv, cookie);
            } else {
                if ((((whal_cfir_enhanced_hdr::__bf_get_freeze_tlv_version(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32)) == ((5 as i32))) {
                    dump_freeze_tlv_v5(freeze_tlv, cookie);
                } else {
                    dump_freeze_tlv(freeze_tlv, cookie);
                }
            }
        }
        if (((((whal_cfir_enhanced_hdr::__bf_get_mu_rx_data_incl(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32)) != 0) && (((((whal_cfir_enhanced_hdr::__bf_get_freeze_tlv_version(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32)) == ((5 as i32))))) {
            dump_mu_rx_info_v2(mu_rx_user_info, ((whal_cfir_enhanced_hdr::__bf_get_mu_rx_num_users(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as u8), cookie);
        } else {
            if (whal_cfir_enhanced_hdr::__bf_get_mu_rx_data_incl(((dma_hdr) as *const whal_cfir_enhanced_hdr))) != 0 {
                dump_mu_rx_info(mu_rx_user_info, ((whal_cfir_enhanced_hdr::__bf_get_mu_rx_num_users(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as u8), cookie);
            }
        }
    } else {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: <DBRCOMP><%u>\nTag: 0x%02x Length: %d udone: %d\nctype: %d preamble: %d Nss: %d\nnum_chains: %d bw: %d peervalid: %d\npeer_id: %d ppdu_id: 0x%04x total_bytes: %d\nheader_version: %d target_id: %d cfr_fmt: %d\nmu_rx_data_incl: %d freeze_data_incl: %d\nmu_rx_num_users: %d decimation_factor: %d\nfreeze_tlv_version: %d\n\0".as_ptr()) as *const u8), ((b"dump_enh_dma_hdr\0".as_ptr()) as *const u8), cookie, ((whal_cfir_enhanced_hdr::__bf_get_tag(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_length(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_upload_done(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_capture_type(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_preamble_type(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_nss(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_num_chains(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_upload_pkt_bw(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_sw_peer_id_valid(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_sw_peer_id(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_phy_ppdu_id(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), (((*(dma_hdr)).total_bytes) as i32), ((whal_cfir_enhanced_hdr::__bf_get_header_version(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_target_id(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_cfr_fmt(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_mu_rx_data_incl(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_freeze_data_incl(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_mu_rx_num_users(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_decimation_factor(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32), ((whal_cfir_enhanced_hdr::__bf_get_freeze_tlv_version(((dma_hdr) as *const whal_cfir_enhanced_hdr))) as i32));
    }
}

// source line 629
unsafe extern "C" fn extract_peer_mac_from_freeze_tlv(mut freeze_tlv: *mut core::ffi::c_void, mut peermac: *mut u8) {
    let mut freeze: *mut macrx_freeze_capture_channel = ((freeze_tlv) as *mut macrx_freeze_capture_channel);
    (*(peermac).wrapping_offset(((0 as i32)) as isize)) = ((((((macrx_freeze_capture_channel::__bf_get_packet_ta_lower_16(((freeze) as *const macrx_freeze_capture_channel))) as i32)) & ((255 as i32)))) as u8);
    (*(peermac).wrapping_offset(((1 as i32)) as isize)) = ((((((((macrx_freeze_capture_channel::__bf_get_packet_ta_lower_16(((freeze) as *const macrx_freeze_capture_channel))) as i32)) & ((65280 as i32)))) >> (((8 as i32)) as u32))) as u8);
    (*(peermac).wrapping_offset(((2 as i32)) as isize)) = ((((((macrx_freeze_capture_channel::__bf_get_packet_ta_mid_16(((freeze) as *const macrx_freeze_capture_channel))) as i32)) & ((255 as i32)))) as u8);
    (*(peermac).wrapping_offset(((3 as i32)) as isize)) = ((((((((macrx_freeze_capture_channel::__bf_get_packet_ta_mid_16(((freeze) as *const macrx_freeze_capture_channel))) as i32)) & ((65280 as i32)))) >> (((8 as i32)) as u32))) as u8);
    (*(peermac).wrapping_offset(((4 as i32)) as isize)) = ((((((macrx_freeze_capture_channel::__bf_get_packet_ta_upper_16(((freeze) as *const macrx_freeze_capture_channel))) as i32)) & ((255 as i32)))) as u8);
    (*(peermac).wrapping_offset(((5 as i32)) as isize)) = ((((((((macrx_freeze_capture_channel::__bf_get_packet_ta_upper_16(((freeze) as *const macrx_freeze_capture_channel))) as i32)) & ((65280 as i32)))) >> (((8 as i32)) as u32))) as u8);
}

// source line 653
unsafe extern "C" fn check_dma_length(mut lut: *mut look_up_table, mut target_type: u32) -> u32 {
    if ((target_type) == ((((26 as i32)) as u32))) {
        if (((((*(lut)).header_length) <= ((((50 as i32)) as u32)))) && ((((*(lut)).payload_length) <= ((((16384 as i32)) as u32))))) {
            return (0 as u32);
        }
    } else {
        if ((((target_type) == ((((30 as i32)) as u32)))) || (((target_type) == ((((36 as i32)) as u32))))) {
            if (((((*(lut)).header_length) <= ((((16 as i32)) as u32)))) && ((((*(lut)).payload_length) <= ((((16384 as i32)) as u32))))) {
                return (0 as u32);
            }
        } else {
            if ((target_type) == ((((29 as i32)) as u32))) {
                if (((((*(lut)).header_length) <= ((((16 as i32)) as u32)))) && ((((*(lut)).payload_length) <= ((((4096 as i32)) as u32))))) {
                    return (0 as u32);
                }
            } else {
                if ((target_type) == ((((32 as i32)) as u32))) {
                    if (((((*(lut)).header_length) <= ((((88 as i32)) as u32)))) && ((((*(lut)).payload_length) <= ((((64512 as i32)) as u32))))) {
                        return (0 as u32);
                    }
                } else {
                    if ((target_type) == ((((39 as i32)) as u32))) {
                        if (((((*(lut)).header_length) <= ((((30 as i32)) as u32)))) && ((((*(lut)).payload_length) <= ((((32152 as i32)) as u32))))) {
                            return (0 as u32);
                        }
                    } else {
                        if ((target_type) == ((((35 as i32)) as u32))) {
                            if (((((*(lut)).header_length) <= ((((22 as i32)) as u32)))) && ((((*(lut)).payload_length) <= ((((8192 as i32)) as u32))))) {
                                return (0 as u32);
                            }
                        } else {
                            if (((((*(lut)).header_length) <= ((((16 as i32)) as u32)))) && ((((*(lut)).payload_length) <= ((((16064 as i32)) as u32))))) {
                                return (0 as u32);
                            }
                        }
                    }
                }
            }
        }
    }
    return (((16 as i32)) as u32);
}

// source line 711
unsafe extern "C" fn correlate_and_relay_enh(mut pdev: *mut wlan_objmgr_pdev, mut cookie: u32, mut lut: *mut look_up_table, mut module_id: u8) -> i32 {
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut diff: u64 = 0 as u64;
    let mut status: i32 = 0 as i32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut target_type: u32 = 0 as u32;
    '__lbl_done: {
        status = ((1 as i32)).wrapping_neg();
        if ((((module_id) as i32)) > ((1 as i32))) {
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received request with invalid mod id. Investigate!!\0".as_ptr()) as *const u8), ((b"correlate_and_relay_enh\0".as_ptr()) as *const u8));
            {
                {
                }
            }
            status = ((1 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        pcfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
        psoc = wlan_pdev_get_psoc(pdev);
        if core::hint::unlikely((!(!(psoc).is_null()))) {
            qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"correlate_and_relay_enh\0".as_ptr()) as *const u8));
            status = ((1 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        target_type = ((target_if_cfr_get_target_type(psoc)) as u32);
        if ((((module_id) as i32)) == ((1 as i32))) {
            if (*(lut)).tx_recv {
                { let __lp = ((&raw mut (*(pcfr)).cfr_dma_aborts)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            (*(lut)).tx_recv = ((1 as i32)) != 0;
        } else {
            if ((((module_id) as i32)) == ((0 as i32))) {
                { let __lp = ((&raw mut (*(pcfr)).dbr_evt_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(lut)).dbr_recv = ((1 as i32)) != 0;
            }
        }
        if ((((((*(lut)).dbr_recv) as i32)) != 0) && (((((*(lut)).tx_recv) as i32)) != 0)) {
            if (((((*(lut)).dbr_ppdu_id) as i32)) == ((((*(lut)).tx_ppdu_id) as i32))) {
                (*(pcfr)).last_success_tstamp = (*(lut)).dbr_tstamp;
                if (((*(lut)).dbr_tstamp) > ((*(lut)).txrx_tstamp)) {
                    diff = (((*(lut)).dbr_tstamp).wrapping_sub((*(lut)).txrx_tstamp));
                    __qdf_trace_noop((((106 as i32)) as u32), ((b"<CORRELATE><%u>: TXRX evt -> DBR evt(delay = %llu ms)\n\0".as_ptr()) as *const u8), cookie, diff);
                } else {
                    if (((*(lut)).txrx_tstamp) > ((*(lut)).dbr_tstamp)) {
                        diff = (((*(lut)).txrx_tstamp).wrapping_sub((*(lut)).dbr_tstamp));
                        __qdf_trace_noop((((106 as i32)) as u32), ((b"<CORRELATE><%u>: DBR evt -> TXRX evt(delay = %llu ms)\n\0".as_ptr()) as *const u8), cookie, diff);
                    }
                }
                cfr_free_pending_dbr_events(pdev);
                if ((check_dma_length(lut, target_type)) == ((0 as u32))) {
                    { let __lp = ((&raw mut (*(pcfr)).release_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    __qdf_trace_noop((((106 as i32)) as u32), ((b"<CORRELATE><%u>:Stream and release CFR data for ppdu_id:0x%04x\n\0".as_ptr()) as *const u8), cookie, (((*(lut)).tx_ppdu_id) as i32));
                    status = (0 as i32);
                    break '__lbl_done;
                } else {
                    { let __lp = ((&raw mut (*(pcfr)).invalid_dma_length_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: <CORRELATE><%u>:CFR buffers received with invalid length header_length_words = %d cfr_payload_length_bytes = %d ppdu_id:0x%04x\n\0".as_ptr()) as *const u8), ((b"correlate_and_relay_enh\0".as_ptr()) as *const u8), cookie, (*(lut)).header_length, (*(lut)).payload_length, (((*(lut)).tx_ppdu_id) as i32));
                    {
                        {
                        }
                    }
                    status = ((1 as i32)).wrapping_neg();
                    break '__lbl_done;
                }
            } else {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received new dbr event for same cookie %u\n\0".as_ptr()) as *const u8), ((b"correlate_and_relay_enh\0".as_ptr()) as *const u8), cookie);
                (*(lut)).tx_recv = ((0 as i32)) != 0;
                (*(lut)).tx_ppdu_id = (0 as u16);
                { let __lp = ((&raw mut (*(pcfr)).clear_txrx_event)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut (*(pcfr)).cfr_dma_aborts)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                status = (1 as i32);
            }
        } else {
            status = (1 as i32);
        }
    } // label: done
    return status;
    0 as i32
}

// source line 829
#[inline(always)]
unsafe extern "C" fn target_if_cfr_get_11be_support_flag(mut pdev_id: u8, mut tgt_hdl: *mut target_psoc_info) -> bool {
    let mut mac_phy_cap_arr: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    mac_phy_cap_arr = target_psoc_get_mac_phy_cap(tgt_hdl);
    if (!(!(mac_phy_cap_arr).is_null())) {
        return ((0 as i32)) != 0;
    }
    mac_phy_cap = ((((mac_phy_cap_arr).wrapping_offset((pdev_id) as isize))) as *mut wlan_psoc_host_mac_phy_caps);
    if ((!(mac_phy_cap).is_null()) && ((((wlan_psoc_host_mac_phy_caps::__bf_get_supports_11be(((mac_phy_cap) as *const wlan_psoc_host_mac_phy_caps))) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 978
#[inline(always)]
unsafe extern "C" fn is_valid_gain_table_idx(mut tbl_idx: u16, mut pcfr: *mut pdev_cfr) -> bool {
    if (!((tbl_idx) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 988
#[inline(always)]
unsafe extern "C" fn get_max_agc_gain(mut vdev: *mut wlan_objmgr_vdev, mut tbl_idx: u16, mut pcfr: *mut pdev_cfr, mut supports_11be: bool) -> u16 {
    if (!(supports_11be)) {
        return (((62 as i32)) as u16);
    }
    return (((65535 as i32)) as u16);
}

// source line 999
unsafe extern "C" fn populate_enh_chain_phase(mut vdev: *mut wlan_objmgr_vdev, mut pcfr: *mut pdev_cfr, mut meta: *mut enh_cfr_metadata, mut invalid_gain_table_idx: bool) {
    let mut chain: u8 = 0 as u8;
    __qdf_trace_noop((((106 as i32)) as u32), ((b"Enahced AoA not supported.. Invsetigate\0".as_ptr()) as *const u8));
    {
        chain = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chain; let __nv = (__old).wrapping_add(1); chain = __nv; __old }; }
            if !(((((chain) as u32)) < ((*(pcfr)).max_aoa_chains))) { break '__kf_loop_1; }
            (*((((&raw mut (*(meta)).chain_phase)) as *mut u16)).wrapping_offset((chain) as isize)) = (((65535 as i32)) as u16);
        }
    }
}

// source line 1013
unsafe extern "C" fn populate_chain_phase(mut vdev: *mut wlan_objmgr_vdev, mut pcfr: *mut pdev_cfr, mut meta: *mut enh_cfr_metadata, mut invalid_gain_table_idx: bool) {
    let mut i: u8 = 0 as u8;
    let mut gain: u16 = 0 as u16;
    let mut pdelta: u16 = 0 as u16;
    if invalid_gain_table_idx {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(pcfr)).max_aoa_chains))) { break '__kf_loop_1; }
                if (((((wlan_vdev_mlme_is_special_vdev(vdev)) as i32)) != 0) && (((((i) as i32)) == ((2 as i32))))) {
                    (*((((&raw mut (*(meta)).chain_phase)) as *mut u16)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize)) = (((65535 as i32)) as u16);
                    break '__kf_loop_1;
                }
                (*((((&raw mut (*(meta)).chain_phase)) as *mut u16)).wrapping_offset((i) as isize)) = (((65535 as i32)) as u16);
            }
        }
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pcfr)).max_aoa_chains))) { break '__kf_loop_2; }
            gain = (((*((((&raw mut (*(meta)).agc_gain)) as *mut u8)).wrapping_offset((i) as isize))) as u16);
            if ((((gain) as i32)) < ((62 as i32))) {
                pdelta = (*((((((((&raw mut (*(pcfr)).phase_delta)) as *mut [u16; 62])).wrapping_offset((i) as isize))) as *mut u16)).wrapping_offset(((((61 as i32)).wrapping_sub(((gain) as i32)))) as isize));
            } else {
                pdelta = (0 as u16);
            }
            if ((((pdelta) as i32)) == ((65535 as i32))) {
                if (((((wlan_vdev_mlme_is_special_vdev(vdev)) as i32)) != 0) && (((((i) as i32)) == ((2 as i32))))) {
                    (*((((&raw mut (*(meta)).chain_phase)) as *mut u16)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize)) = (((65535 as i32)) as u16);
                    break '__kf_loop_2;
                }
                (*((((&raw mut (*(meta)).chain_phase)) as *mut u16)).wrapping_offset((i) as isize)) = (((65535 as i32)) as u16);
            } else {
                if (((((wlan_vdev_mlme_is_special_vdev(vdev)) as i32)) != 0) && (((((i) as i32)) == ((2 as i32))))) {
                    (*((((&raw mut (*(meta)).chain_phase)) as *mut u16)).wrapping_offset((((((i) as i32)).wrapping_sub((1 as i32)))) as isize)) = (((((((*((((&raw mut (*(pcfr)).ibf_cal_val)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_add(((pdelta) as u32)))) & ((((1023 as i32)) as u32)))) as u16);
                    break '__kf_loop_2;
                }
                (*((((&raw mut (*(meta)).chain_phase)) as *mut u16)).wrapping_offset((i) as isize)) = (((((((*((((&raw mut (*(pcfr)).ibf_cal_val)) as *mut u32)).wrapping_offset((i) as isize))).wrapping_add(((pdelta) as u32)))) & ((((1023 as i32)) as u32)))) as u16);
            }
        }
    }
}

// source line 1090
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_rx_tlv_process(mut pdev: *mut wlan_objmgr_pdev, mut nbuf: *mut core::ffi::c_void) {
    let mut cdp_rx_ppdu: *mut cdp_rx_indication_ppdu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_rx_indication_ppdu);
    let mut rx_stats_peruser: *mut cdp_rx_stats_ppdu_user = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_rx_stats_ppdu_user);
    let mut cfr_info: *mut cdp_rx_ppdu_cfr_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_rx_ppdu_cfr_info);
    let mut buf_addr: u64 = 0 as u64;
    let mut buf_addr_extn: u64 = 0 as u64;
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut lut: *mut look_up_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut look_up_table);
    let mut header: *mut csi_cfr_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csi_cfr_header);
    let mut cookie: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut bss_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut ch_phymode: u32 = 0 as u32;
    let mut ch_freq: u16 = 0 as u16;
    let mut ch_cfreq1: u32 = 0 as u32;
    let mut ch_cfreq2: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: i32 = 0 as i32;
    let mut status: i32 = 0 as i32;
    let mut retval: u32 = 0 as u32;
    let mut cfr_rx_ops: *mut wlan_lmac_if_cfr_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_rx_ops);
    let mut meta: *mut enh_cfr_metadata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut enh_cfr_metadata);
    let mut srng_id: u8 = 0 as u8;
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_rx_ops);
    let mut target_type: u32 = 0 as u32;
    let mut gain_info: [u16; 8] = core::mem::zeroed::<[u16; 8]>();
    let mut invalid_gain_table_idx: bool = false;
    let mut max_agc_gain: u32 = 0 as u32;
    let mut supports_11be: bool = false;
    let mut pdev_id: u8 = 0 as u8;
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    '__lbl_relref: {
        '__lbl_unlock: {
            buf_addr = (0 as u64);
            buf_addr_extn = (0 as u64);
            lut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut look_up_table);
            header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csi_cfr_header);
            vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
            status = (0 as i32);
            retval = (0 as u32);
            cfr_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_rx_ops);
            meta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut enh_cfr_metadata);
            srng_id = (0 as u8);
            invalid_gain_table_idx = ((0 as i32)) != 0;
            max_agc_gain = (0 as u32);
            if core::hint::unlikely((!(!(pdev).is_null()))) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\n\0".as_ptr()) as *const u8), ((b"target_if_cfr_rx_tlv_process\0".as_ptr()) as *const u8));
                qdf_nbuf_free(((nbuf) as *mut sk_buff));
                return;
            }
            retval = wlan_objmgr_pdev_try_get_ref(pdev, (((48 as i32)) as u32));
            if core::hint::unlikely(((retval) != ((0 as u32)))) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get pdev reference\0".as_ptr()) as *const u8), ((b"target_if_cfr_rx_tlv_process\0".as_ptr()) as *const u8));
                qdf_nbuf_free(((nbuf) as *mut sk_buff));
                return;
            }
            pcfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
            if core::hint::unlikely((!(!(pcfr).is_null()))) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object for CFR is NULL\0".as_ptr()) as *const u8), ((b"target_if_cfr_rx_tlv_process\0".as_ptr()) as *const u8));
                break '__lbl_relref;
            }
            cdp_rx_ppdu = ((qdf_nbuf_data(((nbuf) as *mut sk_buff))) as *mut cdp_rx_indication_ppdu);
            cfr_info = (((&raw mut (*(cdp_rx_ppdu)).cfr_info)) as *mut cdp_rx_ppdu_cfr_info);
            if (!((*(cfr_info)).bb_captured_channel)) {
                break '__lbl_relref;
            }
            psoc = wlan_pdev_get_psoc(pdev);
            if core::hint::unlikely((!(!(psoc).is_null()))) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\n\0".as_ptr()) as *const u8), ((b"target_if_cfr_rx_tlv_process\0".as_ptr()) as *const u8));
                break '__lbl_relref;
            }
            rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
            if (!(!(rx_ops).is_null())) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_cfr_rx_tlv_process\0".as_ptr()) as *const u8));
                break '__lbl_relref;
            }
            tgt_hdl = wlan_psoc_get_tgt_if_handle(psoc);
            if core::hint::unlikely((!(!(tgt_hdl).is_null()))) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tgt_hdl is NULL\0".as_ptr()) as *const u8), ((b"target_if_cfr_rx_tlv_process\0".as_ptr()) as *const u8));
                break '__lbl_relref;
            }
            pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
            supports_11be = target_if_cfr_get_11be_support_flag(pdev_id, tgt_hdl);
            target_type = ((target_if_cfr_get_target_type(psoc)) as u32);
            cfr_rx_ops = (((&raw mut (*(rx_ops)).cfr_rx_ops)) as *mut wlan_lmac_if_cfr_rx_ops);
            buf_addr_extn = (((((((*(cfr_info)).rtt_che_buffer_pointer_high8) as i32)) & ((15 as i32)))) as u64);
            buf_addr = (((((*(cfr_info)).rtt_che_buffer_pointer_low32) as u64)) | (((buf_addr_extn) << (((32 as i32)) as u32))));
            srng_id = ((*(pcfr)).rcc_param).srng_id;
            if (target_if_dbr_cookie_lookup(pdev, (((1 as i32)) as u8), buf_addr, (((&raw mut (cookie))) as *mut u32), srng_id)) != 0 {
                __qdf_trace_noop((((106 as i32)) as u32), ((b"Cookie lookup failure for addr: 0x%pK\0".as_ptr()) as *const u8), ((buf_addr) as *mut core::ffi::c_void));
                break '__lbl_relref;
            }
            __qdf_trace_noop((((106 as i32)) as u32), ((b"<RXTLV><%u>:buffer address: 0x%pK\n<WIFIRX_PPDU_START_E> ppdu_id: 0x%04x\n<WIFIRXPCU_PPDU_END_INFO_E> BB_CAPTURED_CHANNEL = %d\n<WIFIPHYRX_PKT_END_E> RX_LOCATION_INFO_VALID = %d\n<WIFIPHYRX_PKT_END_E> RTT_CHE_BUFFER_POINTER_LOW32 = %x\n<WIFIPHYRX_PKT_END_E> RTT_CHE_BUFFER_POINTER_HIGH8 = %x\n<WIFIPHYRX_PKT_END_E> CHAN_CAPTURE_STATUS = %d\n\0".as_ptr()) as *const u8), cookie, ((buf_addr) as *mut core::ffi::c_void), (*(cdp_rx_ppdu)).ppdu_id, (((*(cfr_info)).bb_captured_channel) as i32), (((*(cfr_info)).rx_location_info_valid) as i32), (*(cfr_info)).rtt_che_buffer_pointer_low32, (((*(cfr_info)).rtt_che_buffer_pointer_high8) as i32), (((*(cfr_info)).chan_capture_status) as i32));
            qdf_spin_lock_bh((((&raw mut (*(pcfr)).lut_lock)) as *mut qdf_spinlock), ((b"target_if_cfr_rx_tlv_process\0".as_ptr()) as *const u8));
            lut = get_lut_entry(pcfr, ((cookie) as i32));
            if core::hint::unlikely((!(!(lut).is_null()))) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lut is NULL\0".as_ptr()) as *const u8), ((b"target_if_cfr_rx_tlv_process\0".as_ptr()) as *const u8));
                break '__lbl_unlock;
            }
            if ((((((*(pcfr)).rcc_param).vdev_id) as i32)) == ((255 as i32))) {
                vdev = wlan_objmgr_pdev_get_first_vdev(pdev, (((48 as i32)) as u32));
            } else {
                vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, ((*(pcfr)).rcc_param).vdev_id, (((48 as i32)) as u32));
            }
            if core::hint::unlikely((!(!(vdev).is_null()))) {
                __qdf_trace_noop((((106 as i32)) as u32), ((b"vdev is null\n\0".as_ptr()) as *const u8));
                break '__lbl_unlock;
            }
            bss_chan = wlan_vdev_mlme_get_bss_chan(vdev);
            ch_freq = (*(bss_chan)).ch_freq;
            ch_cfreq1 = (*(bss_chan)).ch_cfreq1;
            ch_cfreq2 = (*(bss_chan)).ch_cfreq2;
            ch_phymode = (*(bss_chan)).ch_phymode;
            wlan_objmgr_vdev_release_ref(vdev, (((48 as i32)) as u32));
            { let __lp = ((&raw mut (*(pcfr)).rx_tlv_evt_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(lut)).tx_ppdu_id = (((*(cdp_rx_ppdu)).ppdu_id) as u16);
            (*(lut)).tx_address1 = (*(cfr_info)).rtt_che_buffer_pointer_low32;
            (*(lut)).tx_address2 = (((*(cfr_info)).rtt_che_buffer_pointer_high8) as u32);
            (*(lut)).txrx_tstamp = ((qdf_ktime_to_ms(qdf_ktime_get())) as u64);
            header = (((&raw mut (*(lut)).header)) as *mut csi_cfr_header);
            meta = (((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata);
            target_if_cfr_fill_header(header, ((0 as i32)) != 0, target_type, ((1 as i32)) != 0);
            core::ptr::write_unaligned(((&raw mut (*(meta)).status)) as *mut u8, (((1 as i32)) as u8));
            core::ptr::write_unaligned(((&raw mut (*(meta)).phy_mode)) as *mut u8, ((ch_phymode) as u8));
            core::ptr::write_unaligned(((&raw mut (*(meta)).prim20_chan)) as *mut u16, ch_freq);
            core::ptr::write_unaligned(((&raw mut (*(meta)).center_freq1)) as *mut u16, ((ch_cfreq1) as u16));
            core::ptr::write_unaligned(((&raw mut (*(meta)).center_freq2)) as *mut u16, ((ch_cfreq2) as u16));
            core::ptr::write_unaligned(((&raw mut (*(meta)).capture_mode)) as *mut u8, (0 as u8));
            core::ptr::write_unaligned(((&raw mut (*(meta)).timestamp)) as *mut u64, (*(cdp_rx_ppdu)).timestamp);
            core::ptr::write_unaligned(((&raw mut (*(meta)).is_mu_ppdu)) as *mut u8, (((if ((((__anon_rec_137a4a6a6640::__bf_get_ppdu_type((((&raw mut (*(cdp_rx_ppdu)).u)) as *const __anon_rec_137a4a6a6640))) as i32)) == ((0 as i32))) { (0 as i32) } else { (1 as i32) })) as u8));
            core::ptr::write_unaligned(((&raw mut (*(meta)).num_mu_users)) as *mut u8, (((if (((core::ptr::read_unaligned(((&raw mut (*(meta)).is_mu_ppdu)) as *const u8)) as i32)) != 0 { (((*(cdp_rx_ppdu)).num_users) as i32) } else { (0 as i32) })) as u8));
            core::ptr::write_unaligned(((&raw mut (*(meta)).rtt_cfo_measurement)) as *mut u32, (((*(cfr_info)).rtt_cfo_measurement) as u32));
            core::ptr::write_unaligned(((&raw mut (*(meta)).rx_start_ts)) as *mut u32, (*(cfr_info)).rx_start_ts);
            (*((((&raw mut (gain_info))) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((*(cfr_info)).agc_gain_info0) as u16);
            (*((((&raw mut (gain_info))) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = (((((*(cfr_info)).agc_gain_info0) >> (((16 as i32)) as u32))) as u16);
            (*((((&raw mut (gain_info))) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = (((*(cfr_info)).agc_gain_info1) as u16);
            (*((((&raw mut (gain_info))) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = (((((*(cfr_info)).agc_gain_info1) >> (((16 as i32)) as u32))) as u16);
            (*((((&raw mut (gain_info))) as *mut u16)).wrapping_offset(((4 as i32)) as isize)) = (((*(cfr_info)).agc_gain_info2) as u16);
            (*((((&raw mut (gain_info))) as *mut u16)).wrapping_offset(((5 as i32)) as isize)) = (((((*(cfr_info)).agc_gain_info2) >> (((16 as i32)) as u32))) as u16);
            (*((((&raw mut (gain_info))) as *mut u16)).wrapping_offset(((6 as i32)) as isize)) = (((*(cfr_info)).agc_gain_info3) as u16);
            (*((((&raw mut (gain_info))) as *mut u16)).wrapping_offset(((7 as i32)) as isize)) = (((((*(cfr_info)).agc_gain_info3) >> (((16 as i32)) as u32))) as u16);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                    (*((((&raw mut (*(meta)).agc_gain)) as *mut u8)).wrapping_offset((i) as isize)) = (((((((*((((&raw mut (gain_info))) as *mut u16)).wrapping_offset((i) as isize))) as i32)) & ((255 as i32)))) as u8);
                    (*((((&raw mut (*(meta)).agc_gain_tbl_index)) as *mut u8)).wrapping_offset((i) as isize)) = (((((((((*((((&raw mut (gain_info))) as *mut u16)).wrapping_offset((i) as isize))) as i32)) >> (((8 as i32)) as u32))) & ((3 as i32)))) as u8);
                    max_agc_gain = ((get_max_agc_gain(vdev, (((*((((&raw mut (*(meta)).agc_gain_tbl_index)) as *mut u8)).wrapping_offset((i) as isize))) as u16), pcfr, supports_11be)) as u32);
                    if (!(is_valid_gain_table_idx((((*((((&raw mut (*(meta)).agc_gain_tbl_index)) as *mut u8)).wrapping_offset((i) as isize))) as u16), pcfr))) {
                        __qdf_trace_noop((((106 as i32)) as u32), ((b"Invalid gain table index reported\0".as_ptr()) as *const u8));
                        invalid_gain_table_idx = ((1 as i32)) != 0;
                    }
                    if (((((*((((&raw mut (*(meta)).agc_gain)) as *mut u8)).wrapping_offset((i) as isize))) as u32)) > (max_agc_gain)) {
                        (*((((&raw mut (*(meta)).agc_gain)) as *mut u8)).wrapping_offset((i) as isize)) = ((max_agc_gain) as u8);
                    }
                }
            }
            if wlan_vdev_mlme_is_special_vdev(vdev) {
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(pcfr)).max_aoa_chains))) { break '__kf_loop_2; }
                        (*((((&raw mut (*(meta)).chain_phase)) as *mut u16)).wrapping_offset((i) as isize)) = (((65535 as i32)) as u16);
                    }
                }
            }
            if ((*(pcfr)).is_aoa_for_rcc_support) != 0 {
                if supports_11be {
                    populate_enh_chain_phase(vdev, pcfr, meta, invalid_gain_table_idx);
                } else {
                    populate_chain_phase(vdev, pcfr, meta, invalid_gain_table_idx);
                }
            }
            core::ptr::write_unaligned(((&raw mut (*(meta)).mcs_rate)) as *mut u16, (((*(cfr_info)).mcs_rate) as u16));
            core::ptr::write_unaligned(((&raw mut (*(meta)).gi_type)) as *mut u16, (((*(cfr_info)).gi_type) as u16));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(meta)).sig_info)) as *mut cfr_su_sig_info)).ltf_size)) as *mut u8, ((__anon_rec_137a4a6a6640::__bf_get_ltf_size((((&raw mut (*(cdp_rx_ppdu)).u)) as *const __anon_rec_137a4a6a6640))) as u8));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(meta)).sig_info)) as *mut cfr_su_sig_info)).stbc)) as *mut u8, ((__anon_rec_137a4a6a6640::__bf_get_stbc((((&raw mut (*(cdp_rx_ppdu)).u)) as *const __anon_rec_137a4a6a6640))) as u8));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(meta)).sig_info)) as *mut cfr_su_sig_info)).sgi)) as *mut u8, (((if ((((__anon_rec_137a4a6a6640::__bf_get_gi((((&raw mut (*(cdp_rx_ppdu)).u)) as *const __anon_rec_137a4a6a6640))) as i32)) == ((1 as i32))) { (1 as i32) } else { (0 as i32) })) as u8));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(meta)).sig_info)) as *mut cfr_su_sig_info)).dcm)) as *mut u8, ((__anon_rec_137a4a6a6640::__bf_get_dcm((((&raw mut (*(cdp_rx_ppdu)).u)) as *const __anon_rec_137a4a6a6640))) as u8));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(meta)).sig_info)) as *mut cfr_su_sig_info)).coding)) as *mut u8, ((__anon_rec_137a4a6a6640::__bf_get_ldpc((((&raw mut (*(cdp_rx_ppdu)).u)) as *const __anon_rec_137a4a6a6640))) as u8));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(meta)).sig_info)) as *mut cfr_su_sig_info)).beamformed)) as *mut u8, (*(cdp_rx_ppdu)).beamformed);
            if ((((core::ptr::read_unaligned(((&raw mut (*(meta)).num_mu_users)) as *const u8)) as u32)) > ((*(pcfr)).max_mu_users)) {
                core::ptr::write_unaligned(((&raw mut (*(meta)).num_mu_users)) as *mut u8, (((*(pcfr)).max_mu_users) as u8));
            }
            target_if_snr_to_signal_strength(target_type, meta, cdp_rx_ppdu);
            if ((((__anon_rec_137a4a6a6640::__bf_get_ppdu_type((((&raw mut (*(cdp_rx_ppdu)).u)) as *const __anon_rec_137a4a6a6640))) as i32)) != ((0 as i32))) {
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (((core::ptr::read_unaligned(((&raw mut (*(meta)).num_mu_users)) as *const u8)) as i32)))) { break '__kf_loop_3; }
                        rx_stats_peruser = (((((((&raw mut (*(cdp_rx_ppdu)).user)) as *mut cdp_rx_stats_ppdu_user)).wrapping_offset((i) as isize))) as *mut cdp_rx_stats_ppdu_user);
                        qdf_mem_copy((((((((((&raw mut (*(((&raw mut (*(meta)).peer_addr)) as *mut __anon_rec_aa7e56d723aa)).mu_peer_addr)) as *mut [u8; 6])).wrapping_offset((i) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(rx_stats_peruser)).mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                    }
                }
            }
            status = correlate_and_relay_enh(pdev, cookie, lut, (((1 as i32)) as u8));
            if ((status) == ((0 as i32))) {
                if ((*(cfr_rx_ops)).cfr_info_send).is_some() {
                    status = (((((*(cfr_rx_ops)).cfr_info_send).unwrap_unchecked())(pdev, (((((&raw mut (*(lut)).header)) as *mut csi_cfr_header)) as *mut core::ffi::c_void), (160u64), (((*(lut)).data) as *mut core::ffi::c_void), (((*(lut)).data_len) as u64), (((((&raw mut (end_magic))) as *mut u32)) as *mut core::ffi::c_void), (((4 as i32)) as u64))) as i32);
                }
                dump_metadata(header, cookie);
                release_lut_entry(pdev, lut);
                target_if_dbr_buf_release(pdev, (((1 as i32)) as u8), buf_addr, cookie, srng_id);
            }
        } // label: unlock
        qdf_spin_unlock_bh((((&raw mut (*(pcfr)).lut_lock)) as *mut qdf_spinlock));
    } // label: relref
    qdf_nbuf_free(((nbuf) as *mut sk_buff));
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
}

// source line 1346
unsafe extern "C" fn freeze_reason_to_capture_type(mut freeze_tlv: *mut core::ffi::c_void) -> u8 {
    let mut freeze: *mut macrx_freeze_capture_channel = ((freeze_tlv) as *mut macrx_freeze_capture_channel);
    match ((((macrx_freeze_capture_channel::__bf_get_capture_reason(((freeze) as *const macrx_freeze_capture_channel))) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return (((3 as i32)) as u8);
        },
        1 => '__kf_sw_1: {
            return (((4 as i32)) as u8);
        },
        3 => '__kf_sw_1: {
            return (((6 as i32)) as u8);
        },
        4 => '__kf_sw_1: {
            return (((7 as i32)) as u8);
        },
        5 => '__kf_sw_1: {
            return (((8 as i32)) as u8);
        },
        2 => '__kf_sw_1: {
            return (((5 as i32)) as u8);
        },
        _ => '__kf_sw_1: {
            return (((255 as i32)) as u8);
        },
    }
    return (((255 as i32)) as u8);
}

// source line 1382
unsafe extern "C" fn enh_cfr_dbr_event_handler(mut pdev: *mut wlan_objmgr_pdev, mut payload: *mut direct_buf_rx_data) -> bool {
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cookie: u32 = (0 as u32);
    let mut dma_hdr: whal_cfir_enhanced_hdr = { let mut __init: whal_cfir_enhanced_hdr = core::mem::zeroed();
whal_cfir_enhanced_hdr::__bf_set_tag(&raw mut __init, (0 as u16));
__init };
    let mut length: i32 = 0 as i32;
    let mut status: i32 = (0 as i32);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut lut: *mut look_up_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut look_up_table);
    let mut header: *mut csi_cfr_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csi_cfr_header);
    let mut mu_rx_user_info: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut freeze_tlv: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut capture_type: u8 = (((255 as i32)) as u8);
    let mut peer_macaddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cfr_rx_ops: *mut wlan_lmac_if_cfr_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_rx_ops);
    let mut meta: *mut enh_cfr_metadata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut enh_cfr_metadata);
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_rx_ops);
    if (((!(!(pdev).is_null()))) || ((!(!(payload).is_null())))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev or payload is null\0".as_ptr()) as *const u8), ((b"enh_cfr_dbr_event_handler\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"enh_cfr_dbr_event_handler\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
    if (!(!(rx_ops).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"enh_cfr_dbr_event_handler\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    cfr_rx_ops = (((&raw mut (*(rx_ops)).cfr_rx_ops)) as *mut wlan_lmac_if_cfr_rx_ops);
    pcfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(pcfr).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object for CFR is null\0".as_ptr()) as *const u8), ((b"enh_cfr_dbr_event_handler\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    data = (((*(payload)).vaddr) as *mut u8);
    cookie = (*(payload)).cookie;
    __qdf_trace_noop((((106 as i32)) as u32), ((b"<DBRCOMP><%u>:bufferaddr: 0x%pK cookie: %u\n\0".as_ptr()) as *const u8), cookie, (((*(payload)).paddr) as *mut core::ffi::c_void), cookie);
    qdf_mem_copy((((((&raw mut (dma_hdr))) as *mut whal_cfir_enhanced_hdr)) as *mut core::ffi::c_void), ((((((data).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((16u64)) as u32));
    if (whal_cfir_enhanced_hdr::__bf_get_freeze_data_incl((((&raw mut (dma_hdr))) as *const whal_cfir_enhanced_hdr))) != 0 {
        freeze_tlv = (((data).wrapping_offset(((16u64)) as isize)) as *mut core::ffi::c_void);
        capture_type = freeze_reason_to_capture_type(freeze_tlv);
    }
    if (whal_cfir_enhanced_hdr::__bf_get_mu_rx_data_incl((((&raw mut (dma_hdr))) as *const whal_cfir_enhanced_hdr))) != 0 {
        let mut freeze_tlv_len: u8 = 0 as u8;
        if ((((whal_cfir_enhanced_hdr::__bf_get_freeze_tlv_version((((&raw mut (dma_hdr))) as *const whal_cfir_enhanced_hdr))) as i32)) == ((3 as i32))) {
            freeze_tlv_len = (((30u64)) as u8);
        } else {
            if ((((whal_cfir_enhanced_hdr::__bf_get_freeze_tlv_version((((&raw mut (dma_hdr))) as *const whal_cfir_enhanced_hdr))) as i32)) == ((5 as i32))) {
                freeze_tlv_len = (((32u64)) as u8);
            } else {
                freeze_tlv_len = (((28u64)) as u8);
            }
        }
        mu_rx_user_info = ((((data).wrapping_offset(((16u64)) as isize)).wrapping_offset(((if (((whal_cfir_enhanced_hdr::__bf_get_freeze_data_incl((((&raw mut (dma_hdr))) as *const whal_cfir_enhanced_hdr))) as i32)) != 0 { ((freeze_tlv_len) as i32) } else { (0 as i32) })) as isize)) as *mut core::ffi::c_void);
    }
    length = ((((whal_cfir_enhanced_hdr::__bf_get_length((((&raw mut (dma_hdr))) as *const whal_cfir_enhanced_hdr))) as i32)).wrapping_mul((4 as i32)));
    { let __old = length; let __nv = __old.wrapping_add((((dma_hdr).total_bytes) as i32)); length = __nv; __nv };
    qdf_spin_lock_bh((((&raw mut (*(pcfr)).lut_lock)) as *mut qdf_spinlock), ((b"enh_cfr_dbr_event_handler\0".as_ptr()) as *const u8));
    lut = get_lut_entry(pcfr, ((cookie) as i32));
    if (!(!(lut).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lut is NULL\0".as_ptr()) as *const u8), ((b"enh_cfr_dbr_event_handler\0".as_ptr()) as *const u8));
        qdf_spin_unlock_bh((((&raw mut (*(pcfr)).lut_lock)) as *mut qdf_spinlock));
        return ((1 as i32)) != 0;
    }
    (*(lut)).data = data;
    (*(lut)).data_len = ((length) as u32);
    (*(lut)).dbr_ppdu_id = whal_cfir_enhanced_hdr::__bf_get_phy_ppdu_id((((&raw mut (dma_hdr))) as *const whal_cfir_enhanced_hdr));
    (*(lut)).dbr_address = (*(payload)).paddr;
    (*(lut)).dbr_tstamp = ((qdf_ktime_to_ms(qdf_ktime_get())) as u64);
    (*(lut)).header_length = ((whal_cfir_enhanced_hdr::__bf_get_length((((&raw mut (dma_hdr))) as *const whal_cfir_enhanced_hdr))) as u32);
    (*(lut)).payload_length = (((dma_hdr).total_bytes) as u32);
    qdf_mem_copy((((((&raw mut (*(lut)).dma_hdr)) as *mut whal_cfir_dma_hdr)) as *mut core::ffi::c_void), (((((&raw mut (dma_hdr))) as *mut whal_cfir_enhanced_hdr)) as *const core::ffi::c_void), (((8u64)) as u32));
    header = (((&raw mut (*(lut)).header)) as *mut csi_cfr_header);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(header)).cmn)) as *mut cfr_header_cmn)).chip_type)) as *mut u8, (*(pcfr)).chip_type);
    meta = (((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata);
    core::ptr::write_unaligned(((&raw mut (*(meta)).channel_bw)) as *mut u8, ((whal_cfir_enhanced_hdr::__bf_get_upload_pkt_bw((((&raw mut (dma_hdr))) as *const whal_cfir_enhanced_hdr))) as u8));
    core::ptr::write_unaligned(((&raw mut (*(meta)).num_rx_chain)) as *mut u8, (((((((1 as i32)) << ((((((whal_cfir_enhanced_hdr::__bf_get_num_chains((((&raw mut (dma_hdr))) as *const whal_cfir_enhanced_hdr))) as i32)).wrapping_add((1 as i32)))) as u32))).wrapping_sub((1 as i32)))) as u8));
    core::ptr::write_unaligned(((&raw mut (*(meta)).length)) as *mut u32, ((length) as u32));
    if ((((capture_type) as i32)) != ((5 as i32))) {
        core::ptr::write_unaligned(((&raw mut (*(meta)).capture_type)) as *mut u8, capture_type);
        core::ptr::write_unaligned(((&raw mut (*(meta)).sts_count)) as *mut u8, ((((((whal_cfir_enhanced_hdr::__bf_get_nss((((&raw mut (dma_hdr))) as *const whal_cfir_enhanced_hdr))) as i32)).wrapping_add((1 as i32)))) as u8));
        if (!((whal_cfir_enhanced_hdr::__bf_get_mu_rx_data_incl((((&raw mut (dma_hdr))) as *const whal_cfir_enhanced_hdr))) != 0)) {
            peer_macaddr = (((&raw mut (*(((&raw mut (*(meta)).peer_addr)) as *mut __anon_rec_aa7e56d723aa)).su_peer_addr)) as *mut u8);
            if (whal_cfir_enhanced_hdr::__bf_get_freeze_data_incl((((&raw mut (dma_hdr))) as *const whal_cfir_enhanced_hdr))) != 0 {
                extract_peer_mac_from_freeze_tlv(freeze_tlv, peer_macaddr);
            }
        }
    }
    if (whal_cfir_enhanced_hdr::__bf_get_freeze_data_incl((((&raw mut (dma_hdr))) as *const whal_cfir_enhanced_hdr))) != 0 {
        dump_enh_dma_hdr((((&raw mut (dma_hdr))) as *mut whal_cfir_enhanced_hdr), freeze_tlv, mu_rx_user_info, header, (0 as i32), cookie);
    }
    status = correlate_and_relay_enh(pdev, cookie, lut, (0 as u8));
    if ((status) == ((0 as i32))) {
        if ((*(cfr_rx_ops)).cfr_info_send).is_some() {
            status = (((((*(cfr_rx_ops)).cfr_info_send).unwrap_unchecked())(pdev, (((((&raw mut (*(lut)).header)) as *mut csi_cfr_header)) as *mut core::ffi::c_void), (160u64), (((*(lut)).data) as *mut core::ffi::c_void), (((*(lut)).data_len) as u64), (((((&raw mut (end_magic))) as *mut u32)) as *mut core::ffi::c_void), (((4 as i32)) as u64))) as i32);
        }
        dump_metadata(header, cookie);
        release_lut_entry(pdev, lut);
        status = (1 as i32);
    } else {
        if ((status) == ((1 as i32))) {
            status = (0 as i32);
        } else {
            status = (1 as i32);
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(pcfr)).lut_lock)) as *mut qdf_spinlock));
    return (status) != 0;
}

// source line 1541
unsafe extern "C" fn target_if_register_to_dbr_enh(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dbr_tx_ops: *mut wlan_lmac_if_direct_buf_rx_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_direct_buf_rx_tx_ops);
    let mut dbr_config: dbr_module_config = core::mem::zeroed::<dbr_module_config>();
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_register_to_dbr_enh\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    dbr_tx_ops = (((&raw mut (*(tx_ops)).dbr_tx_ops)) as *mut wlan_lmac_if_direct_buf_rx_tx_ops);
    (dbr_config).num_resp_per_event = (((1 as i32)) as u32);
    (dbr_config).event_timeout_in_ms = (((1 as i32)) as u32);
    if ((*(dbr_tx_ops)).direct_buf_rx_module_register).is_some() {
        return (((*(dbr_tx_ops)).direct_buf_rx_module_register).unwrap_unchecked())(pdev, (((1 as i32)) as u8), (((&raw mut (dbr_config))) as *mut dbr_module_config), Some(enh_cfr_dbr_event_handler));
    }
    return (0 as u32);
}

// source line 1573
unsafe extern "C" fn target_if_unregister_to_dbr_enh(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut dbr_tx_ops: *mut wlan_lmac_if_direct_buf_rx_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_direct_buf_rx_tx_ops);
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_unregister_to_dbr_enh\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    dbr_tx_ops = (((&raw mut (*(tx_ops)).dbr_tx_ops)) as *mut wlan_lmac_if_direct_buf_rx_tx_ops);
    if ((*(dbr_tx_ops)).direct_buf_rx_module_unregister).is_some() {
        return (((*(dbr_tx_ops)).direct_buf_rx_module_unregister).unwrap_unchecked())(pdev, (((1 as i32)) as u8));
    }
    return (0 as u32);
}

// source line 1603
unsafe extern "C" fn dump_cfr_peer_tx_event_enh(mut event: *mut wmi_cfr_peer_tx_event_param, mut cookie: u32) {
    __qdf_trace_noop((((106 as i32)) as u32), ((b"<TXCOMP><%u>CFR capture method: %d vdev_id: %d mac: %pM\0".as_ptr()) as *const u8), cookie, (*(event)).capture_method, (*(event)).vdev_id, (((&raw mut ((*(event)).peer_mac_addr).bytes)) as *mut u8));
    __qdf_trace_noop((((106 as i32)) as u32), ((b"<TXCOMP><%u>Chan: %d bw: %d phymode: %d cfreq1: %d cfrq2: %d nss: %d\n\0".as_ptr()) as *const u8), cookie, (*(event)).primary_20mhz_chan, (*(event)).bandwidth, (*(event)).phy_mode, (*(event)).band_center_freq1, (*(event)).band_center_freq2, (*(event)).spatial_streams);
    __qdf_trace_noop((((106 as i32)) as u32), ((b"<TXCOMP><%u>Correlation_info1: 0x%08x Correlation_info2: 0x%08x\n\0".as_ptr()) as *const u8), cookie, (*(event)).correlation_info_1, (*(event)).correlation_info_2);
    __qdf_trace_noop((((106 as i32)) as u32), ((b"<TXCOMP><%u>status: 0x%x ts: %d counter: %d rssi0: 0x%08x\n\0".as_ptr()) as *const u8), cookie, (*(event)).status, (*(event)).timestamp_us, (*(event)).counter, (*((((&raw mut (*(event)).chain_rssi)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
}

// source line 1630
unsafe extern "C" fn populate_phase_delta(mut pcfr: *mut pdev_cfr, mut param: wmi_cfr_phase_delta_param) {
    let mut c: i32 = 0 as i32;
    let mut g: i32 = 0 as i32;
    let mut pc: i32 = 0 as i32;
    let mut pg: i32 = 0 as i32;
    let mut c_mask: u32 = (param).chain_phase_mask;
    pc = (0 as i32);
    {
        c = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __old }; }
            if !(((((c) as u32)) < ((*(pcfr)).max_aoa_chains))) { break '__kf_loop_1; }
            pg = (0 as i32);
            if ((((((((((1 as i32)) << ((c) as u32))) as u32)) & (c_mask))) != 0) && (((pc) < ((2 as i32))))) {
                (*((((&raw mut (*(pcfr)).ibf_cal_val)) as *mut u32)).wrapping_offset((c) as isize)) = (*((((&raw mut (param).ibf_cal_val)) as *mut u32)).wrapping_offset((pc) as isize));
                {
                    g = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: i32 = ((g).wrapping_add((2 as i32))); g = __v; __v }; }
                        if !(((g) < ((62 as i32)))) { break '__kf_loop_2; }
                        if ((pg) < ((31 as i32))) {
                            (*((((((((&raw mut (*(pcfr)).phase_delta)) as *mut [u16; 62])).wrapping_offset((c) as isize))) as *mut u16)).wrapping_offset((g) as isize)) = (((*((((((((&raw mut (param).phase_delta)) as *mut [u32; 31])).wrapping_offset((pc) as isize))) as *mut u32)).wrapping_offset((pg) as isize))) as u16);
                            (*((((((((&raw mut (*(pcfr)).phase_delta)) as *mut [u16; 62])).wrapping_offset((c) as isize))) as *mut u16)).wrapping_offset((((g).wrapping_add((1 as i32)))) as isize)) = (((((*((((((((&raw mut (param).phase_delta)) as *mut [u32; 31])).wrapping_offset((pc) as isize))) as *mut u32)).wrapping_offset((pg) as isize))) >> (((16 as i32)) as u32))) as u16);
                            { let __old = pg; let __nv = (__old).wrapping_add(1); pg = __nv; __old };
                        }
                    }
                }
                { let __old = pc; let __nv = (__old).wrapping_add(1); pc = __nv; __old };
            }
        }
    }
}

// source line 1658
unsafe extern "C" fn target_if_pdev_aoa_phasedaelta_event_handler(mut sc: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut retval: u32 = (0 as u32);
    let mut param: wmi_cfr_phase_delta_param = { let mut __init: wmi_cfr_phase_delta_param = core::mem::zeroed();
__init.pdev_id = (0 as u32);
__init };
    if (((!(!(sc).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sc or data is null\0".as_ptr()) as *const u8), ((b"target_if_pdev_aoa_phasedaelta_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(sc);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_pdev_aoa_phasedaelta_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    retval = wlan_objmgr_psoc_try_get_ref(psoc, (((48 as i32)) as u32));
    if (((0 as u32)) != (retval)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get psoc reference\0".as_ptr()) as *const u8), ((b"target_if_pdev_aoa_phasedaelta_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_handle = GET_WMI_HDL_FROM_PSOC(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_pdev_aoa_phasedaelta_event_handler\0".as_ptr()) as *const u8));
        wlan_objmgr_psoc_release_ref(psoc, (((48 as i32)) as u32));
        return ((22 as i32)).wrapping_neg();
    }
    retval = wmi_extract_cfr_pdev_phase_delta_event(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (param))) as *mut wmi_cfr_phase_delta_param));
    if (((0 as u32)) != (retval)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract phase params\0".as_ptr()) as *const u8), ((b"target_if_pdev_aoa_phasedaelta_event_handler\0".as_ptr()) as *const u8));
        wlan_objmgr_psoc_release_ref(psoc, (((48 as i32)) as u32));
        return ((22 as i32)).wrapping_neg();
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, (((param).pdev_id) as u8), (((48 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_pdev_aoa_phasedaelta_event_handler\0".as_ptr()) as *const u8));
        wlan_objmgr_psoc_release_ref(psoc, (((48 as i32)) as u32));
        return ((22 as i32)).wrapping_neg();
    }
    pcfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(pcfr).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object for CFR is NULL\0".as_ptr()) as *const u8), ((b"target_if_pdev_aoa_phasedaelta_event_handler\0".as_ptr()) as *const u8));
        wlan_objmgr_psoc_release_ref(psoc, (((48 as i32)) as u32));
        wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(pcfr)).is_aoa_for_rcc_support) != 0)) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AoA data event from unsupported target\0".as_ptr()) as *const u8), ((b"target_if_pdev_aoa_phasedaelta_event_handler\0".as_ptr()) as *const u8));
    }
    (*(pcfr)).freq = (param).freq;
    (*(pcfr)).max_aoa_chains = (if (((param).max_chains) <= ((((8 as i32)) as u32))) { (param).max_chains } else { (((8 as i32)) as u32) });
    populate_phase_delta(pcfr, param);
    wlan_objmgr_psoc_release_ref(psoc, (((48 as i32)) as u32));
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return ((retval) as i32);
}

// source line 1894
unsafe extern "C" fn enh_prepare_cfr_header_txstatus(mut tx_evt_param: *mut wmi_cfr_peer_tx_event_param, mut header: *mut csi_cfr_header, mut target_type: u32) {
    target_if_cfr_fill_header(header, ((0 as i32)) != 0, target_type, ((0 as i32)) != 0);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).status)) as *mut u8, (0 as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).length)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).rtt_cfo_measurement)) as *mut u32, (((*(tx_evt_param)).cfo_measurement) as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).rx_start_ts)) as *mut u32, (*(tx_evt_param)).rx_start_ts);
    qdf_mem_copy((((((((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).peer_addr)) as *mut __anon_rec_aa7e56d723aa)).su_peer_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(tx_evt_param)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
}

// source line 1919
unsafe extern "C" fn target_if_peer_capture_event(mut sc: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut retval: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut cookie: u32 = 0 as u32;
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut lut: *mut look_up_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut look_up_table);
    let mut header: *mut csi_cfr_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csi_cfr_header);
    let mut header_error: csi_cfr_header = core::mem::zeroed::<csi_cfr_header>();
    let mut tx_evt_param: wmi_cfr_peer_tx_event_param = core::mem::zeroed::<wmi_cfr_peer_tx_event_param>();
    let mut buf_addr: u64 = 0 as u64;
    let mut buf_addr_temp: u64 = 0 as u64;
    let mut status: i32 = 0 as i32;
    let mut bss_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut cfr_rx_ops: *mut wlan_lmac_if_cfr_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_rx_ops);
    let mut rx_ops: *mut wlan_lmac_if_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_rx_ops);
    let mut target_type: u32 = 0 as u32;
    '__lbl_relref: {
        '__lbl_unlock: {
            retval = (0 as u32);
            lut = (core::ptr::null_mut::<core::ffi::c_void>() as *mut look_up_table);
            header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csi_cfr_header);
            header_error = { let mut __init: csi_cfr_header = core::mem::zeroed();
__init.cmn.start_magic_num = (0 as u32);
__init };
            tx_evt_param = { let mut __init: wmi_cfr_peer_tx_event_param = core::mem::zeroed();
__init.capture_method = (0 as u32);
__init };
            buf_addr = (0 as u64);
            buf_addr_temp = (0 as u64);
            cfr_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cfr_rx_ops);
            if (((!(!(sc).is_null()))) || ((!(!(data).is_null())))) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sc or data is null\0".as_ptr()) as *const u8), ((b"target_if_peer_capture_event\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            psoc = target_if_get_psoc_from_scn_hdl(sc);
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"target_if_peer_capture_event\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            rx_ops = wlan_psoc_get_lmac_if_rxops(psoc);
            if (!(!(rx_ops).is_null())) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"target_if_peer_capture_event\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            cfr_rx_ops = (((&raw mut (*(rx_ops)).cfr_rx_ops)) as *mut wlan_lmac_if_cfr_rx_ops);
            retval = wlan_objmgr_psoc_try_get_ref(psoc, (((48 as i32)) as u32));
            if (((0 as u32)) != (retval)) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get psoc reference\0".as_ptr()) as *const u8), ((b"target_if_peer_capture_event\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            wmi_handle = GET_WMI_HDL_FROM_PSOC(psoc);
            if (!(!(wmi_handle).is_null())) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_peer_capture_event\0".as_ptr()) as *const u8));
                wlan_objmgr_psoc_release_ref(psoc, (((48 as i32)) as u32));
                return ((22 as i32)).wrapping_neg();
            }
            retval = wmi_extract_cfr_peer_tx_event_param(wmi_handle, ((data) as *mut core::ffi::c_void), (((&raw mut (tx_evt_param))) as *mut wmi_cfr_peer_tx_event_param));
            if ((retval) != ((0 as u32))) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract cfr tx event param\0".as_ptr()) as *const u8), ((b"target_if_peer_capture_event\0".as_ptr()) as *const u8));
                wlan_objmgr_psoc_release_ref(psoc, (((48 as i32)) as u32));
                return ((22 as i32)).wrapping_neg();
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((tx_evt_param).vdev_id) as u8), (((48 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"target_if_peer_capture_event\0".as_ptr()) as *const u8));
                wlan_objmgr_psoc_release_ref(psoc, (((48 as i32)) as u32));
                return ((22 as i32)).wrapping_neg();
            }
            pdev = wlan_vdev_get_pdev(vdev);
            if (!(!(pdev).is_null())) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"target_if_peer_capture_event\0".as_ptr()) as *const u8));
                wlan_objmgr_psoc_release_ref(psoc, (((48 as i32)) as u32));
                wlan_objmgr_vdev_release_ref(vdev, (((48 as i32)) as u32));
                return ((22 as i32)).wrapping_neg();
            }
            retval = wlan_objmgr_pdev_try_get_ref(pdev, (((48 as i32)) as u32));
            if ((retval) != ((0 as u32))) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get pdev reference\0".as_ptr()) as *const u8), ((b"target_if_peer_capture_event\0".as_ptr()) as *const u8));
                wlan_objmgr_psoc_release_ref(psoc, (((48 as i32)) as u32));
                wlan_objmgr_vdev_release_ref(vdev, (((48 as i32)) as u32));
                return ((22 as i32)).wrapping_neg();
            }
            pcfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
            if (!(!(pcfr).is_null())) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object for CFR is NULL\0".as_ptr()) as *const u8), ((b"target_if_peer_capture_event\0".as_ptr()) as *const u8));
                retval = ((((22 as i32)).wrapping_neg()) as u32);
                break '__lbl_relref;
            }
            target_type = ((target_if_cfr_get_target_type(psoc)) as u32);
            if ((((tx_evt_param).status) & ((((1073741824 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CFR capture failed as peer is in powersave: %pM\0".as_ptr()) as *const u8), ((b"target_if_peer_capture_event\0".as_ptr()) as *const u8), (((&raw mut ((tx_evt_param).peer_mac_addr).bytes)) as *mut u8));
                enh_prepare_cfr_header_txstatus((((&raw mut (tx_evt_param))) as *mut wmi_cfr_peer_tx_event_param), (((&raw mut (header_error))) as *mut csi_cfr_header), target_type);
                if ((*(cfr_rx_ops)).cfr_info_send).is_some() {
                    (((*(cfr_rx_ops)).cfr_info_send).unwrap_unchecked())(pdev, (((((&raw mut (header_error))) as *mut csi_cfr_header)) as *mut core::ffi::c_void), (160u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u64), (((((&raw mut (end_magic))) as *mut u32)) as *mut core::ffi::c_void), (((4 as i32)) as u64));
                }
                retval = ((((22 as i32)).wrapping_neg()) as u32);
                break '__lbl_relref;
            }
            if (((((tx_evt_param).status) & ((2147483648 as u32)))) == ((0 as u32))) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CFR capture failed for peer: %pM\0".as_ptr()) as *const u8), ((b"target_if_peer_capture_event\0".as_ptr()) as *const u8), (((&raw mut ((tx_evt_param).peer_mac_addr).bytes)) as *mut u8));
                { let __lp = ((&raw mut (*(pcfr)).tx_peer_status_cfr_fail)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                retval = ((((22 as i32)).wrapping_neg()) as u32);
                break '__lbl_relref;
            }
            if ((((tx_evt_param).status) & ((((3 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TX packet returned status %d for peer: %pM\0".as_ptr()) as *const u8), ((b"target_if_peer_capture_event\0".as_ptr()) as *const u8), (((tx_evt_param).status) & ((((3 as i32)) as u32))), (((&raw mut ((tx_evt_param).peer_mac_addr).bytes)) as *mut u8));
                { let __lp = ((&raw mut (*(pcfr)).tx_evt_status_cfr_fail)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                retval = ((((22 as i32)).wrapping_neg()) as u32);
                break '__lbl_relref;
            }
            buf_addr_temp = (((((tx_evt_param).correlation_info_2) & ((((15 as i32)) as u32)))) as u64);
            buf_addr = (((((tx_evt_param).correlation_info_1) as u64)) | (((buf_addr_temp) << (((32 as i32)) as u32))));
            if (target_if_dbr_cookie_lookup(pdev, (((1 as i32)) as u8), buf_addr, (((&raw mut (cookie))) as *mut u32), (0 as u8))) != 0 {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cookie lookup failure for addr: 0x%pK status: 0x%x\0".as_ptr()) as *const u8), ((b"target_if_peer_capture_event\0".as_ptr()) as *const u8), ((buf_addr) as *mut core::ffi::c_void), (tx_evt_param).status);
                { let __lp = ((&raw mut (*(pcfr)).tx_dbr_cookie_lookup_fail)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                retval = ((((22 as i32)).wrapping_neg()) as u32);
                break '__lbl_relref;
            }
            __qdf_trace_noop((((106 as i32)) as u32), ((b"TX_comp: buffer address: 0x%pK cookie: %u\0".as_ptr()) as *const u8), ((buf_addr) as *mut core::ffi::c_void), cookie);
            dump_cfr_peer_tx_event_enh((((&raw mut (tx_evt_param))) as *mut wmi_cfr_peer_tx_event_param), cookie);
            qdf_spin_lock_bh((((&raw mut (*(pcfr)).lut_lock)) as *mut qdf_spinlock), ((b"target_if_peer_capture_event\0".as_ptr()) as *const u8));
            lut = get_lut_entry(pcfr, ((cookie) as i32));
            if (!(!(lut).is_null())) {
                qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lut is NULL\0".as_ptr()) as *const u8), ((b"target_if_peer_capture_event\0".as_ptr()) as *const u8));
                retval = ((((22 as i32)).wrapping_neg()) as u32);
                break '__lbl_unlock;
            }
            { let __lp = ((&raw mut (*(pcfr)).tx_evt_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut (*(pcfr)).total_tx_evt_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(lut)).tx_ppdu_id = (((((tx_evt_param).correlation_info_2) >> (((16 as i32)) as u32))) as u16);
            (*(lut)).tx_address1 = (tx_evt_param).correlation_info_1;
            (*(lut)).tx_address2 = (tx_evt_param).correlation_info_2;
            (*(lut)).txrx_tstamp = ((qdf_ktime_to_ms(qdf_ktime_get())) as u64);
            header = (((&raw mut (*(lut)).header)) as *mut csi_cfr_header);
            target_if_cfr_fill_header(header, ((0 as i32)) != 0, target_type, ((0 as i32)) != 0);
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).status)) as *mut u8, (((if ((((tx_evt_param).status) & ((2147483648 as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u8));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).capture_bw)) as *mut u8, (((tx_evt_param).bandwidth) as u8));
            bss_chan = wlan_vdev_mlme_get_bss_chan(vdev);
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).phy_mode)) as *mut u8, (((*(bss_chan)).ch_phymode) as u8));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).prim20_chan)) as *mut u16, (((tx_evt_param).primary_20mhz_chan) as u16));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).center_freq1)) as *mut u16, (((tx_evt_param).band_center_freq1) as u16));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).center_freq2)) as *mut u16, (((tx_evt_param).band_center_freq2) as u16));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).capture_mode)) as *mut u8, (((if ((tx_evt_param).bandwidth) != 0 { (1 as i32) } else { (0 as i32) })) as u8));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).capture_type)) as *mut u8, (((tx_evt_param).capture_method) as u8));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).num_rx_chain)) as *mut u8, wlan_vdev_mlme_get_rxchainmask(vdev));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).sts_count)) as *mut u8, (((tx_evt_param).spatial_streams) as u8));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).timestamp)) as *mut u64, (((tx_evt_param).timestamp_us) as u64));
            qdf_mem_copy((((((((((&raw mut (*(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).peer_addr)) as *mut __anon_rec_aa7e56d723aa)).su_peer_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((tx_evt_param).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_copy((((((((((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).chain_rssi)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((((((((&raw mut (tx_evt_param).chain_rssi)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *const core::ffi::c_void), (((32 as u64)) as u32));
            qdf_mem_copy((((((((((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).chain_phase)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as *mut u16)) as *mut core::ffi::c_void), (((((((((&raw mut (tx_evt_param).chain_phase)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as *mut u16)) as *const core::ffi::c_void), (((16 as u64)) as u32));
            qdf_mem_copy((((((((((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).agc_gain)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (tx_evt_param).agc_gain)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((8 as u64)) as u32));
            qdf_mem_copy((((((((((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).agc_gain_tbl_index)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (tx_evt_param).agc_gain_tbl_index)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((8 as u64)) as u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).rtt_cfo_measurement)) as *mut u32, (((tx_evt_param).cfo_measurement) as u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).rx_start_ts)) as *mut u32, (tx_evt_param).rx_start_ts);
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).mcs_rate)) as *mut u16, (((tx_evt_param).mcs_rate) as u16));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(header)).u)) as *mut __anon_rec_f8b2135168ce)).meta_enh)) as *mut enh_cfr_metadata)).gi_type)) as *mut u16, (((tx_evt_param).gi_type) as u16));
            status = correlate_and_relay_enh(pdev, cookie, lut, (((1 as i32)) as u8));
            if ((status) == ((0 as i32))) {
                if ((*(cfr_rx_ops)).cfr_info_send).is_some() {
                    status = (((((*(cfr_rx_ops)).cfr_info_send).unwrap_unchecked())(pdev, (((((&raw mut (*(lut)).header)) as *mut csi_cfr_header)) as *mut core::ffi::c_void), (160u64), (((*(lut)).data) as *mut core::ffi::c_void), (((*(lut)).data_len) as u64), (((((&raw mut (end_magic))) as *mut u32)) as *mut core::ffi::c_void), (((4 as i32)) as u64))) as i32);
                }
                dump_metadata(header, cookie);
                release_lut_entry(pdev, lut);
                target_if_dbr_buf_release(pdev, (((1 as i32)) as u8), buf_addr, cookie, (0 as u8));
            } else {
                retval = ((((22 as i32)).wrapping_neg()) as u32);
            }
        } // label: unlock
        qdf_spin_unlock_bh((((&raw mut (*(pcfr)).lut_lock)) as *mut qdf_spinlock));
    } // label: relref
    wlan_objmgr_psoc_release_ref(psoc, (((48 as i32)) as u32));
    wlan_objmgr_vdev_release_ref(vdev, (((48 as i32)) as u32));
    wlan_objmgr_pdev_release_ref(pdev, (((48 as i32)) as u32));
    return ((retval) as i32);
    0 as i32
}

// source line 2176
unsafe extern "C" fn target_if_register_phase_delta_for_rcc_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut wmi_hdl: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut ret: u32 = (0 as u32);
    wmi_hdl = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_hdl).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get wmi handle\0".as_ptr()) as *const u8), ((b"target_if_register_phase_delta_for_rcc_event_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(wmi_hdl, (((244 as i32)) as u32), Some(target_if_pdev_aoa_phasedaelta_event_handler), (((1 as i32)) as u8));
    if ((ret) == ((((16 as i32)) as u32))) {
        ret = (0 as u32);
    }
    return ret;
}

// source line 2211
unsafe extern "C" fn target_if_unregister_phase_delta_for_rcc_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut wmi_hdl: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut status: u32 = (0 as u32);
    wmi_hdl = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_hdl).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get wmi handle\0".as_ptr()) as *const u8), ((b"target_if_unregister_phase_delta_for_rcc_event_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wmi_unified_unregister_event(wmi_hdl, (((244 as i32)) as u32));
    return status;
}

// source line 2278
unsafe extern "C" fn target_if_register_enh_phase_for_rcc_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 2285
unsafe extern "C" fn target_if_unregister_enh_phase_for_rcc_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 2300
unsafe extern "C" fn target_if_register_tx_completion_enh_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut wmi_hdl: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut ret: u32 = (0 as u32);
    wmi_hdl = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_hdl).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get wmi handle\0".as_ptr()) as *const u8), ((b"target_if_register_tx_completion_enh_event_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    ret = wmi_unified_register_event_handler(wmi_hdl, (((209 as i32)) as u32), Some(target_if_peer_capture_event), (((1 as i32)) as u8));
    if ((ret) == ((((16 as i32)) as u32))) {
        ret = (0 as u32);
    }
    return ret;
}

// source line 2335
unsafe extern "C" fn target_if_unregister_tx_completion_enh_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut wmi_hdl: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut status: u32 = (0 as u32);
    wmi_hdl = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_hdl).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get wmi handle\0".as_ptr()) as *const u8), ((b"target_if_unregister_tx_completion_enh_event_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = wmi_unified_unregister_event(wmi_hdl, (((209 as i32)) as u32));
    return status;
}

// source line 2360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_cfr_update_global_cfg(mut pdev: *mut wlan_objmgr_pdev) {
    let mut grp_id: i32 = 0 as i32;
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut curr_cfg: *mut ta_ra_cfr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ta_ra_cfr_cfg);
    let mut glbl_cfg: *mut ta_ra_cfr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ta_ra_cfr_cfg);
    pcfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(pcfr).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pcfr is null\0".as_ptr()) as *const u8), ((b"target_if_cfr_update_global_cfg\0".as_ptr()) as *const u8));
        return;
    }
    {
        grp_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = grp_id; let __nv = (__old).wrapping_add(1); grp_id = __nv; __old }; }
            if !(((grp_id) < ((16 as i32)))) { break '__kf_loop_1; }
            if (qdf_atomic_test_bit(grp_id, (((((&raw mut ((*(pcfr)).rcc_param).modified_in_curr_session)) as *mut u64)) as *mut u64))) != 0 {
                glbl_cfg = (((((((&raw mut (*(pcfr)).global)) as *mut ta_ra_cfr_cfg)).wrapping_offset((grp_id) as isize))) as *mut ta_ra_cfr_cfg);
                curr_cfg = (((((((&raw mut ((*(pcfr)).rcc_param).curr)) as *mut ta_ra_cfr_cfg)).wrapping_offset((grp_id) as isize))) as *mut ta_ra_cfr_cfg);
                if (ta_ra_cfr_cfg::__bf_get_valid_ta(((curr_cfg) as *const ta_ra_cfr_cfg))) != 0 {
                    qdf_mem_copy((((((&raw mut (*(glbl_cfg)).tx_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(curr_cfg)).tx_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                }
                if (ta_ra_cfr_cfg::__bf_get_valid_ra(((curr_cfg) as *const ta_ra_cfr_cfg))) != 0 {
                    qdf_mem_copy((((((&raw mut (*(glbl_cfg)).rx_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(curr_cfg)).rx_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                }
                if (ta_ra_cfr_cfg::__bf_get_valid_ta_mask(((curr_cfg) as *const ta_ra_cfr_cfg))) != 0 {
                    qdf_mem_copy((((((&raw mut (*(glbl_cfg)).tx_addr_mask)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(curr_cfg)).tx_addr_mask)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                }
                if (ta_ra_cfr_cfg::__bf_get_valid_ra_mask(((curr_cfg) as *const ta_ra_cfr_cfg))) != 0 {
                    qdf_mem_copy((((((&raw mut (*(glbl_cfg)).rx_addr_mask)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(curr_cfg)).rx_addr_mask)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                }
                if (ta_ra_cfr_cfg::__bf_get_valid_bw_mask(((curr_cfg) as *const ta_ra_cfr_cfg))) != 0 {
                    ta_ra_cfr_cfg::__bf_set_bw(((glbl_cfg) as *mut ta_ra_cfr_cfg), ta_ra_cfr_cfg::__bf_get_bw(((curr_cfg) as *const ta_ra_cfr_cfg)));
                }
                if (ta_ra_cfr_cfg::__bf_get_valid_nss_mask(((curr_cfg) as *const ta_ra_cfr_cfg))) != 0 {
                    ta_ra_cfr_cfg::__bf_set_nss(((glbl_cfg) as *mut ta_ra_cfr_cfg), ta_ra_cfr_cfg::__bf_get_nss(((curr_cfg) as *const ta_ra_cfr_cfg)));
                }
                if (ta_ra_cfr_cfg::__bf_get_valid_mgmt_subtype(((curr_cfg) as *const ta_ra_cfr_cfg))) != 0 {
                    core::ptr::write_unaligned(((&raw mut (*(glbl_cfg)).mgmt_subtype_filter)) as *mut u16, core::ptr::read_unaligned(((&raw mut (*(curr_cfg)).mgmt_subtype_filter)) as *const u16));
                }
                if (ta_ra_cfr_cfg::__bf_get_valid_ctrl_subtype(((curr_cfg) as *const ta_ra_cfr_cfg))) != 0 {
                    core::ptr::write_unaligned(((&raw mut (*(glbl_cfg)).ctrl_subtype_filter)) as *mut u16, core::ptr::read_unaligned(((&raw mut (*(curr_cfg)).ctrl_subtype_filter)) as *const u16));
                }
                if (ta_ra_cfr_cfg::__bf_get_valid_data_subtype(((curr_cfg) as *const ta_ra_cfr_cfg))) != 0 {
                    core::ptr::write_unaligned(((&raw mut (*(glbl_cfg)).data_subtype_filter)) as *mut u16, core::ptr::read_unaligned(((&raw mut (*(curr_cfg)).data_subtype_filter)) as *const u16));
                }
            }
        }
    }
}

// source line 2431
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfr_enh_init_pdev(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut pcfr: *mut pdev_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cfr);
    let mut target_type: u32 = 0 as u32;
    let mut cfr_sc: *mut psoc_cfr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_cfr);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL!\0".as_ptr()) as *const u8), ((b"cfr_enh_init_pdev\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"cfr_enh_init_pdev\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    pcfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(pcfr).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pcfr is NULL!\0".as_ptr()) as *const u8), ((b"cfr_enh_init_pdev\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    cfr_sc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((30 as i32)) as u32))) as *mut psoc_cfr);
    if (!(!(cfr_sc).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfr_sc is NULL\0".as_ptr()) as *const u8), ((b"cfr_enh_init_pdev\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    target_type = ((target_if_cfr_get_target_type(psoc)) as u32);
    status = target_if_register_to_dbr_enh(pdev);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register with dbr\0".as_ptr()) as *const u8), ((b"cfr_enh_init_pdev\0".as_ptr()) as *const u8));
        return status;
    }
    status = target_if_register_tx_completion_enh_event_handler(psoc);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register with tx event handler\0".as_ptr()) as *const u8), ((b"cfr_enh_init_pdev\0".as_ptr()) as *const u8));
        return status;
    }
    status = target_if_register_enh_phase_for_rcc_event_handler(psoc);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register with phase delta event handler\0".as_ptr()) as *const u8), ((b"cfr_enh_init_pdev\0".as_ptr()) as *const u8));
        return status;
    }
    status = target_if_register_phase_delta_for_rcc_event_handler(psoc);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register with phase delta event handler\0".as_ptr()) as *const u8), ((b"cfr_enh_init_pdev\0".as_ptr()) as *const u8));
        return status;
    }
    (*(pcfr)).is_cfr_rcc_capable = (((1 as i32)) as u8);
    ((*(pcfr)).rcc_param).pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    (*((((&raw mut ((*(pcfr)).rcc_param).modified_in_curr_session)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (((65535 as i32)) as u64);
    ((*(pcfr)).rcc_param).num_grp_tlvs = (((16 as i32)) as u8);
    ((*(pcfr)).rcc_param).vdev_id = (((255 as i32)) as u8);
    ((*(pcfr)).rcc_param).srng_id = (0 as u8);
    (*(pcfr)).is_cap_interval_mode_sel_support = (*(cfr_sc)).is_cap_interval_mode_sel_support;
    (*(pcfr)).is_mo_marking_support = (*(cfr_sc)).is_mo_marking_support;
    (*(pcfr)).is_aoa_for_rcc_support = (*(cfr_sc)).is_aoa_for_rcc_support;
    if ((*(pcfr)).is_aoa_for_rcc_support) != 0 {
        qdf_mem_set((((((&raw mut (*(pcfr)).ibf_cal_val)) as *mut u32)) as *mut core::ffi::c_void), (((32 as u64)) as u32), (0 as u32));
        qdf_mem_set((((((&raw mut (*(pcfr)).phase_delta)) as *mut [u16; 62])) as *mut core::ffi::c_void), (((992 as u64)) as u32), (0 as u32));
        (*(pcfr)).max_aoa_chains = (0 as u32);
    }
    target_if_cfr_default_ta_ra_config((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param), ((1 as i32)) != 0, (((65535 as i32)) as u16));
    status = target_if_cfr_config_rcc(pdev, (((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param));
    if ((status) == ((0 as u32))) {
        target_if_cfr_update_global_cfg(pdev);
    } else {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Sending WMI to configure default has failed\0".as_ptr()) as *const u8), ((b"cfr_enh_init_pdev\0".as_ptr()) as *const u8));
        return status;
    }
    (*((((&raw mut ((*(pcfr)).rcc_param).modified_in_curr_session)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (0 as u64);
    (*(pcfr)).cfr_max_sta_count = (((10 as i32)) as u16);
    if ((target_type) == ((((26 as i32)) as u32))) {
        (*(pcfr)).subbuf_size = (((16744 as u64)) as u32);
        (*(pcfr)).num_subbufs = (((255 as i32)) as u32);
        (*(pcfr)).chip_type = (((26 as i32)) as u8);
        (*(pcfr)).max_mu_users = (((37 as i32)) as u32);
    } else {
        if ((target_type) == ((((29 as i32)) as u32))) {
            (*(pcfr)).subbuf_size = (((4320 as u64)) as u32);
            (*(pcfr)).num_subbufs = (((255 as i32)) as u32);
            (*(pcfr)).chip_type = (((28 as i32)) as u8);
            (*(pcfr)).max_mu_users = (((4 as i32)) as u32);
        } else {
            if ((((target_type) == ((((30 as i32)) as u32)))) || (((target_type) == ((((36 as i32)) as u32))))) {
                (*(pcfr)).subbuf_size = (((16608 as u64)) as u32);
                (*(pcfr)).num_subbufs = (((255 as i32)) as u32);
                (*(pcfr)).chip_type = (((if ((target_type) == ((((30 as i32)) as u32))) { (30 as i32) } else { (36 as i32) })) as u8);
                (*(pcfr)).max_mu_users = (((4 as i32)) as u32);
            } else {
                if ((target_type) == ((((32 as i32)) as u32))) {
                    (*(pcfr)).subbuf_size = (((65024 as u64)) as u32);
                    (*(pcfr)).num_subbufs = (((127 as i32)) as u32);
                    (*(pcfr)).chip_type = (((32 as i32)) as u8);
                    (*(pcfr)).max_mu_users = (((37 as i32)) as u32);
                } else {
                    if ((target_type) == ((((39 as i32)) as u32))) {
                        (*(pcfr)).subbuf_size = (((32432 as u64)) as u32);
                        (*(pcfr)).num_subbufs = (((128 as i32)) as u32);
                        (*(pcfr)).chip_type = (((38 as i32)) as u8);
                        (*(pcfr)).max_mu_users = (((8 as i32)) as u32);
                    } else {
                        if ((target_type) == ((((35 as i32)) as u32))) {
                            (*(pcfr)).subbuf_size = (((8440 as u64)) as u32);
                            (*(pcfr)).num_subbufs = (((255 as i32)) as u32);
                            (*(pcfr)).chip_type = (((35 as i32)) as u8);
                            (*(pcfr)).max_mu_users = (((4 as i32)) as u32);
                        } else {
                            (*(pcfr)).subbuf_size = (((16288 as u64)) as u32);
                            (*(pcfr)).num_subbufs = (((255 as i32)) as u32);
                            (*(pcfr)).chip_type = (((24 as i32)) as u8);
                            (*(pcfr)).max_mu_users = (((4 as i32)) as u32);
                        }
                    }
                }
            }
        }
    }
    if (!(((*(pcfr)).lut_timer_init) != 0)) {
        qdf_timer_init((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(pcfr)).lut_age_timer)) as *mut __qdf_timer_t), Some(lut_ageout_timer_task), ((pcfr) as *mut core::ffi::c_void), (((1 as i32)) as u32));
        (*(pcfr)).lut_timer_init = (((1 as i32)) as u8);
    }
    qdf_spinlock_create((((&raw mut (*(pcfr)).lut_lock)) as *mut qdf_spinlock), ((b"cfr_enh_init_pdev\0".as_ptr()) as *const u8), (2576 as i32));
    (*(pcfr)).lut_lock_initialised = ((1 as i32)) != 0;
    return status;
}

// source line 2589
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cfr_enh_deinit_pdev(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut pcfr: *mut pdev_cfr = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((30 as i32)) as u32))) as *mut pdev_cfr);
    if (!(!(pcfr).is_null())) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pcfr is NULL\0".as_ptr()) as *const u8), ((b"cfr_enh_deinit_pdev\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if ((*(pcfr)).lut_timer_init) != 0 {
        qdf_timer_stop((((&raw mut (*(pcfr)).lut_age_timer)) as *mut __qdf_timer_t));
        qdf_timer_free((((&raw mut (*(pcfr)).lut_age_timer)) as *mut __qdf_timer_t));
        (*(pcfr)).lut_timer_init = (0 as u8);
    }
    (*(pcfr)).tx_evt_cnt = (0 as u64);
    (*(pcfr)).dbr_evt_cnt = (0 as u64);
    (*(pcfr)).release_cnt = (0 as u64);
    (*(pcfr)).total_tx_evt_cnt = (0 as u64);
    (*(pcfr)).rx_tlv_evt_cnt = (0 as u64);
    (*(pcfr)).flush_dbr_cnt = (0 as u64);
    (*(pcfr)).flush_timeout_dbr_cnt = (0 as u64);
    (*(pcfr)).invalid_dma_length_cnt = (0 as u64);
    (*(pcfr)).clear_txrx_event = (0 as u64);
    (*(pcfr)).cfr_dma_aborts = (0 as u64);
    (*(pcfr)).tx_peer_status_cfr_fail = (0 as u64);
    (*(pcfr)).tx_evt_status_cfr_fail = (0 as u64);
    (*(pcfr)).tx_dbr_cookie_lookup_fail = (0 as u64);
    qdf_mem_zero((((((&raw mut (*(pcfr)).rcc_param)) as *mut cfr_rcc_param)) as *mut core::ffi::c_void), (((608u64)) as u32));
    qdf_mem_zero((((((&raw mut (*(pcfr)).global)) as *mut [ta_ra_cfr_cfg; 16])) as *mut core::ffi::c_void), (((560 as u64)) as u32));
    (*(pcfr)).cfr_timer_enable = (0 as u8);
    status = target_if_unregister_to_dbr_enh(pdev);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register with dbr\0".as_ptr()) as *const u8), ((b"cfr_enh_deinit_pdev\0".as_ptr()) as *const u8));
    }
    status = target_if_unregister_tx_completion_enh_event_handler(psoc);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register with dbr\0".as_ptr()) as *const u8), ((b"cfr_enh_deinit_pdev\0".as_ptr()) as *const u8));
    }
    status = target_if_unregister_enh_phase_for_rcc_event_handler(psoc);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister phase delta handler\0".as_ptr()) as *const u8), ((b"cfr_enh_deinit_pdev\0".as_ptr()) as *const u8));
    }
    status = target_if_unregister_phase_delta_for_rcc_event_handler(psoc);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((106 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister phase delta handler\0".as_ptr()) as *const u8), ((b"cfr_enh_deinit_pdev\0".as_ptr()) as *const u8));
    }
    if (*(pcfr)).lut_lock_initialised {
        qdf_spinlock_destroy((((&raw mut (*(pcfr)).lut_lock)) as *mut qdf_spinlock));
        (*(pcfr)).lut_lock_initialised = ((0 as i32)) != 0;
    }
    return status;
}

