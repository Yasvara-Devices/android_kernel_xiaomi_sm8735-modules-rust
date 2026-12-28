// ===========================================================================
// LAYER 1: Module Core Logic — target_if_spectral_netlink
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/target_if/spectral/target_if_spectral_netlink.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 305
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_spectral_create_samp_msg(mut spectral: *mut target_if_spectral, mut params: *mut target_if_samp_msg_params) {
    let mut spec_samp_msg: *mut spectral_samp_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_samp_msg);
    let mut bin_pwr_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cp: *mut spectral_classifier_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_classifier_params);
    let mut pcp: *mut spectral_classifier_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_classifier_params);
    let mut p_sops: *mut target_if_spectral_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_if_spectral_ops);
    let mut binptr_32: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut binptr_16: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut pwr_16: u16 = 0 as u16;
    let mut idx: i32 = (0 as i32);
    let mut samp_data: *mut spectral_samp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_samp_data);
    static mut samp_msg_index: i32 = 0 as i32;
    let mut pwr_count: u64 = (0 as u64);
    let mut pwr_count_sec80: u64 = (0 as u64);
    let mut pwr_count_5mhz: u64 = (0 as u64);
    let mut msg_type: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    let mut swar: *mut spectral_fft_bin_len_adj_swar = (((&raw mut (*(spectral)).len_adj_swar)) as *mut spectral_fft_bin_len_adj_swar);
    ret = target_if_get_spectral_msg_type((*(params)).smode, (((&raw mut (msg_type))) as *mut u32));
    if (((0 as u32)) != (ret)) {
        return;
    }
    if is_primaryseg_rx_inprog(spectral, (*(params)).smode) {
        spec_samp_msg = ((((((*(spectral)).spectral_buf_cb).get_sbuff).unwrap_unchecked())((*(spectral)).pdev_obj, msg_type, (0 as u32))) as *mut spectral_samp_msg);
        if (!(!(spec_samp_msg).is_null())) {
            return;
        }
        samp_data = (((&raw mut (*(spec_samp_msg)).samp_data)) as *mut spectral_samp_data);
        p_sops = (((&raw mut (*(spectral)).spectral_ops)) as *mut target_if_spectral_ops);
        bin_pwr_data = (*(params)).bin_pwr_data;
        core::ptr::write_unaligned(((&raw mut (*(spec_samp_msg)).signature)) as *mut u32, (3735928559 as u32));
        core::ptr::write_unaligned(((&raw mut (*(spec_samp_msg)).freq)) as *mut u16, (*(params)).freq);
        core::ptr::write_unaligned(((&raw mut (*(spec_samp_msg)).agile_freq1)) as *mut u16, (*(params)).agile_freq1);
        core::ptr::write_unaligned(((&raw mut (*(spec_samp_msg)).agile_freq2)) as *mut u16, (*(params)).agile_freq2);
        core::ptr::write_unaligned(((&raw mut (*(spec_samp_msg)).freq_loading)) as *mut u16, (*(params)).freq_loading);
        core::ptr::write_unaligned(((&raw mut (*(spec_samp_msg)).vhtop_ch_freq_seg1)) as *mut u16, (*(params)).vhtop_ch_freq_seg1);
        core::ptr::write_unaligned(((&raw mut (*(spec_samp_msg)).vhtop_ch_freq_seg2)) as *mut u16, (*(params)).vhtop_ch_freq_seg2);
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_mode)) as *mut u32, (*(params)).smode);
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_data_len)) as *mut i16, (((*(params)).datalen) as i16));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_rssi)) as *mut i16, (((*(params)).rssi) as i16));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).ch_width)) as *mut u32, (*((((&raw mut (*(spectral)).ch_width)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).agile_ch_width)) as *mut u32, (*((((&raw mut (*(spectral)).ch_width)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_agc_total_gain)) as *mut u8, (*(params)).agc_total_gain);
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_gainchange)) as *mut u8, (*(params)).gainchange);
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_pri80ind)) as *mut u8, (*(params)).pri80ind);
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).last_raw_timestamp)) as *mut u32, (*(params)).last_raw_timestamp);
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).timestamp_war_offset)) as *mut u32, (*(params)).timestamp_war_offset);
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).raw_timestamp)) as *mut u32, (*(params)).raw_timestamp);
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).reset_delay)) as *mut u32, (*(params)).reset_delay);
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).target_reset_count)) as *mut u32, (*(params)).target_reset_count);
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_combined_rssi)) as *mut i8, (((((*(params)).rssi) as u8)) as i8));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_upper_rssi)) as *mut i8, (*(params)).upper_rssi);
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_lower_rssi)) as *mut i8, (*(params)).lower_rssi);
        qdf_mem_copy((((((&raw mut (*(samp_data)).spectral_chain_ctl_rssi)) as *mut i8)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).chain_ctl_rssi)) as *mut i8)) as *const core::ffi::c_void), (((3u64)) as u32));
        qdf_mem_copy((((((&raw mut (*(samp_data)).spectral_chain_ext_rssi)) as *mut i8)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).chain_ext_rssi)) as *mut i8)) as *const core::ffi::c_void), (((3u64)) as u32));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_bwinfo)) as *mut i16, (((*(params)).bwinfo) as i16));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_tstamp)) as *mut i32, (((*(params)).tstamp) as i32));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_max_index)) as *mut i16, (((*(params)).max_index) as i16));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_lower_max_index)) as *mut i16, (((*(params)).max_lower_index) as i16));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_upper_max_index)) as *mut i16, (((*(params)).max_upper_index) as i16));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_nb_lower)) as *mut u8, (((*(params)).nb_lower) as u8));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_nb_upper)) as *mut u8, (((*(params)).nb_upper) as u8));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_last_tstamp)) as *mut i32, (((*(params)).last_tstamp) as i32));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_max_mag)) as *mut i16, (((*(params)).max_mag) as i16));
        pwr_count = { let mut __UNIQUE_ID_x__1180: u64 = (((*(params)).pwr_count) as u64);
let mut __UNIQUE_ID_y__1181: u64 = (1024u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1180) < (__UNIQUE_ID_y__1181)) { __UNIQUE_ID_x__1180 } else { __UNIQUE_ID_y__1181 }) };
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).bin_pwr_count)) as *mut u16, ((pwr_count) as u16));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).lb_edge_extrabins)) as *mut u8, (((*(spectral)).lb_edge_extrabins) as u8));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).rb_edge_extrabins)) as *mut u8, (((*(spectral)).rb_edge_extrabins) as u8));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_combined_rssi)) as *mut i8, (*(params)).rssi);
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_max_scale)) as *mut u8, (*(params)).max_exp);
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).noise_floor)) as *mut i16, (*(params)).noise_floor);
        cp = (((&raw mut (*(samp_data)).classifier_params)) as *mut spectral_classifier_params);
        pcp = (((&raw mut (*(params)).classifier_params)) as *mut spectral_classifier_params);
        qdf_mem_copy(((cp) as *mut core::ffi::c_void), ((pcp) as *const core::ffi::c_void), (((20u64)) as u32));
        if (((*(swar)).fftbin_size_war) == ((((2 as i32)) as u32))) {
            binptr_32 = ((bin_pwr_data) as *mut u32);
            {
                idx = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                    if !(((((idx) as u64)) < (pwr_count))) { break '__kf_loop_1; }
                    pwr_16 = (*((({ let __old = binptr_32; let __nv = (__old).wrapping_offset(1); binptr_32 = __nv; __old }) as *mut u16)));
                    if core::hint::unlikely(((((pwr_16) as i32)) > ((255 as i32)))) {
                        pwr_16 = (((255 as i32)) as u16);
                    }
                    (*((((&raw mut (*(samp_data)).bin_pwr)) as *mut u8)).wrapping_offset((idx) as isize)) = ((pwr_16) as u8);
                }
            }
        } else {
            if (((*(swar)).fftbin_size_war) == ((((1 as i32)) as u32))) {
                binptr_16 = ((bin_pwr_data) as *mut u16);
                {
                    idx = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                        if !(((((idx) as u64)) < (pwr_count))) { break '__kf_loop_2; }
                        pwr_16 = (*({ let __old = binptr_16; let __nv = (__old).wrapping_offset(1); binptr_16 = __nv; __old }));
                        if core::hint::unlikely(((((pwr_16) as i32)) > ((255 as i32)))) {
                            pwr_16 = (((255 as i32)) as u16);
                        }
                        (*((((&raw mut (*(samp_data)).bin_pwr)) as *mut u8)).wrapping_offset((idx) as isize)) = ((pwr_16) as u8);
                    }
                }
            } else {
                qdf_mem_copy((((((((((&raw mut (*(samp_data)).bin_pwr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((bin_pwr_data) as *const core::ffi::c_void), ((pwr_count) as u32));
            }
        }
        (((*(p_sops)).get_mac_address).unwrap_unchecked())(((spectral) as *mut core::ffi::c_void), (((&raw mut (*(spec_samp_msg)).macaddr)) as *mut u8));
    }
    if is_secondaryseg_rx_inprog(spectral, (*(params)).smode) {
        spec_samp_msg = ((((((*(spectral)).spectral_buf_cb).get_sbuff).unwrap_unchecked())((*(spectral)).pdev_obj, msg_type, (((1 as i32)) as u32))) as *mut spectral_samp_msg);
        if (!(!(spec_samp_msg).is_null())) {
            qdf_trace_msg((((86 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Spectral SAMP message is NULL\0".as_ptr()) as *const u8), ((b"target_if_spectral_create_samp_msg\0".as_ptr()) as *const u8));
            return;
        }
        samp_data = (((&raw mut (*(spec_samp_msg)).samp_data)) as *mut spectral_samp_data);
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_rssi_sec80)) as *mut i16, (((*(params)).rssi_sec80) as i16));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).noise_floor_sec80)) as *mut i16, (*(params)).noise_floor_sec80);
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(spec_samp_msg)).samp_data)) as *mut spectral_samp_data)).spectral_agc_total_gain_sec80)) as *mut u8, (*(params)).agc_total_gain_sec80);
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(spec_samp_msg)).samp_data)) as *mut spectral_samp_data)).spectral_gainchange_sec80)) as *mut u8, (*(params)).gainchange_sec80);
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(spec_samp_msg)).samp_data)) as *mut spectral_samp_data)).spectral_pri80ind_sec80)) as *mut u8, (*(params)).pri80ind_sec80);
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_data_len_sec80)) as *mut i16, (((*(params)).datalen_sec80) as i16));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_max_index_sec80)) as *mut i16, (((*(params)).max_index_sec80) as i16));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).spectral_max_mag_sec80)) as *mut i16, (((*(params)).max_mag_sec80) as i16));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).raw_timestamp_sec80)) as *mut u32, (*(params)).raw_timestamp_sec80);
        pwr_count_sec80 = { let mut __UNIQUE_ID_x__1183: u64 = (((*(params)).pwr_count_sec80) as u64);
let mut __UNIQUE_ID_y__1184: u64 = (520u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1183) < (__UNIQUE_ID_y__1184)) { __UNIQUE_ID_x__1183 } else { __UNIQUE_ID_y__1184 }) };
        pwr_count_5mhz = { let mut __UNIQUE_ID_x__1186: u64 = (((*(params)).pwr_count_5mhz) as u64);
let mut __UNIQUE_ID_y__1187: u64 = (32u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1186) < (__UNIQUE_ID_y__1187)) { __UNIQUE_ID_x__1186 } else { __UNIQUE_ID_y__1187 }) };
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).bin_pwr_count_sec80)) as *mut u16, ((pwr_count_sec80) as u16));
        core::ptr::write_unaligned(((&raw mut (*(samp_data)).bin_pwr_count_5mhz)) as *mut u16, ((pwr_count_5mhz) as u16));
        bin_pwr_data = (*(params)).bin_pwr_data_sec80;
        if (((*(swar)).fftbin_size_war) == ((((2 as i32)) as u32))) {
            binptr_32 = ((bin_pwr_data) as *mut u32);
            {
                idx = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                    if !(((((idx) as u64)) < (pwr_count_sec80))) { break '__kf_loop_3; }
                    pwr_16 = (*((({ let __old = binptr_32; let __nv = (__old).wrapping_offset(1); binptr_32 = __nv; __old }) as *mut u16)));
                    if core::hint::unlikely(((((pwr_16) as i32)) > ((255 as i32)))) {
                        pwr_16 = (((255 as i32)) as u16);
                    }
                    (*((((&raw mut (*(samp_data)).bin_pwr_sec80)) as *mut u8)).wrapping_offset((idx) as isize)) = ((pwr_16) as u8);
                }
            }
        } else {
            if (((*(swar)).fftbin_size_war) == ((((1 as i32)) as u32))) {
                binptr_16 = ((bin_pwr_data) as *mut u16);
                {
                    idx = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                        if !(((((idx) as u64)) < (pwr_count_sec80))) { break '__kf_loop_4; }
                        pwr_16 = (*({ let __old = binptr_16; let __nv = (__old).wrapping_offset(1); binptr_16 = __nv; __old }));
                        if core::hint::unlikely(((((pwr_16) as i32)) > ((255 as i32)))) {
                            pwr_16 = (((255 as i32)) as u16);
                        }
                        (*((((&raw mut (*(samp_data)).bin_pwr_sec80)) as *mut u8)).wrapping_offset((idx) as isize)) = ((pwr_16) as u8);
                    }
                }
                binptr_16 = (((*(params)).bin_pwr_data_5mhz) as *mut u16);
                {
                    idx = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                        if !(((((idx) as u64)) < (pwr_count_5mhz))) { break '__kf_loop_5; }
                        pwr_16 = (*({ let __old = binptr_16; let __nv = (__old).wrapping_offset(1); binptr_16 = __nv; __old }));
                        if core::hint::unlikely(((((pwr_16) as i32)) > ((255 as i32)))) {
                            pwr_16 = (((255 as i32)) as u16);
                        }
                        (*((((&raw mut (*(samp_data)).bin_pwr_5mhz)) as *mut u8)).wrapping_offset((idx) as isize)) = ((pwr_16) as u8);
                    }
                }
            } else {
                qdf_mem_copy((((((((((&raw mut (*(samp_data)).bin_pwr_sec80)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((*(params)).bin_pwr_data_sec80) as *const core::ffi::c_void), ((pwr_count_sec80) as u32));
            }
        }
    }
    if (((!(is_ch_width_160_or_80p80((*((((&raw mut (*(spectral)).ch_width)) as *mut u32)).wrapping_offset(((*(params)).smode) as isize)))))) || ((((is_secondaryseg_rx_inprog(spectral, (*(params)).smode)) as i32)) != 0)) {
        if (((((*(spectral)).send_phy_data).unwrap_unchecked())((*(spectral)).pdev_obj, msg_type)) == ((0 as i32))) {
            { let __lp = ((&raw mut (*(spectral)).spectral_sent_msg)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        { let __old = samp_msg_index; let __nv = (__old).wrapping_add(1); samp_msg_index = __nv; __old };
    }
    if (((((((*(spectral)).spectral_gen) == ((((2 as i32)) as u32)))) && ((((is_ch_width_160_or_80p80((*((((&raw mut (*(spectral)).ch_width)) as *mut u32)).wrapping_offset(((*(params)).smode) as isize)))) as i32)) != 0))) && (((((*((((&raw mut ((*(spectral)).rparams).fragmentation_160)) as *mut bool)).wrapping_offset(((*(params)).smode) as isize))) as i32)) != 0)) {
        target_if_160mhz_delivery_state_change(spectral, (*(params)).smode, (((255 as i32)) as u8));
    }
}

