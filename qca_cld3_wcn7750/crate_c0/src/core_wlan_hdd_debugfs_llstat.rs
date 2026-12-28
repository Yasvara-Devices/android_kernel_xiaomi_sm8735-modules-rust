// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_debugfs_llstat
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_debugfs_llstat.c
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
    pub static mut ll_stats: ll_stats_buf = unsafe { core::mem::zeroed() };
    pub static mut llstats_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static fops_ll_stats_debugfs: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(wlan_hdd_read_ll_stats_debugfs);
__init.open = Some(wlan_hdd_open_ll_stats_debugfs);
__init.release = Some(wlan_hdd_release_ll_stats_debugfs);
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.llseek = Some(default_llseek);
__init } };
}
use __globals::ll_stats;
use __globals::llstats_mutex;
use __globals::fops_ll_stats_debugfs;

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_debugfs_process_iface_stats(mut link_info: *mut wlan_hdd_link_info, mut data: *mut core::ffi::c_void, mut num_peers: u32) {
    let mut iface_stat: *mut wifi_interface_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_interface_stats);
    let mut iface_info: *mut wifi_interface_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_interface_info);
    let mut link_stats: *mut wmi_iface_link_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_iface_link_stats);
    let mut ac_stats: *mut wmi_wmm_ac_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_wmm_ac_stats);
    let mut offload_stats: *mut wmi_iface_offload_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_iface_offload_stats);
    let mut powersave_stats: *mut wmi_iface_powersave_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_iface_powersave_stats);
    let mut average_tsf_offset: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut len: i64 = (0 as i64);
    let mut buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    mutex_lock((((&raw mut (llstats_mutex))) as *mut mutex));
    if (!(!((ll_stats).result).is_null())) {
        mutex_unlock((((&raw mut (llstats_mutex))) as *mut mutex));
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LL statistics buffer is NULL\0".as_ptr()) as *const u8), ((b"hdd_debugfs_process_iface_stats\0".as_ptr()) as *const u8));
        return;
    }
    iface_stat = ((data) as *mut wifi_interface_stats);
    buffer = (ll_stats).result;
    { let __old = buffer; let __nv = __old.wrapping_offset(((ll_stats).len) as isize); buffer = __nv; __nv };
    len = ((scnprintf(buffer, (((((((32768 as i32)) as i64)).wrapping_sub((ll_stats).len))) as u64), ((b"\n\n===LL_STATS_IFACE: num_peers: %d===\0".as_ptr()) as *const u8), num_peers)) as i64);
    if (!(hdd_get_interface_info(link_info, (((&raw mut (*(iface_stat)).info)) as *mut wifi_interface_info)))) {
        mutex_unlock((((&raw mut (llstats_mutex))) as *mut mutex));
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_get_interface_info get fail\0".as_ptr()) as *const u8), ((b"hdd_debugfs_process_iface_stats\0".as_ptr()) as *const u8));
        return;
    }
    iface_info = (((&raw mut (*(iface_stat)).info)) as *mut wifi_interface_info);
    { let __old = buffer; let __nv = __old.wrapping_offset((len) as isize); buffer = __nv; __nv };
    { let __lp = ((&raw mut (ll_stats).len)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
    len = ((scnprintf(buffer, (((((((32768 as i32)) as i64)).wrapping_sub((ll_stats).len))) as u64), ((b"\nmode: %u, MAC_ADDR: %pM, state: %u, roaming: %u, capabilities: %u, SSID: %s, BSSID_MAC: %pM, ap_country_str: %s, country_str: %s\0".as_ptr()) as *const u8), (((*(iface_info)).mode) as i32), (((((((&raw mut ((*(iface_info)).macAddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((*(iface_info)).state) as i32), (*(iface_info)).roaming, (*(iface_info)).capabilities, (((&raw mut (*(iface_info)).ssid)) as *mut u8), (((((((&raw mut ((*(iface_info)).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((&raw mut (*(iface_info)).apCountryStr)) as *mut u8), (((&raw mut (*(iface_info)).countryStr)) as *mut u8))) as i64);
    link_stats = (((&raw mut (*(iface_stat)).link_stats)) as *mut wmi_iface_link_stats);
    average_tsf_offset = (((*(link_stats)).avg_bcn_spread_offset_high) as u64);
    average_tsf_offset = ((((average_tsf_offset) << (((32 as i32)) as u32))) | ((((*(link_stats)).avg_bcn_spread_offset_low) as u64)));
    { let __old = buffer; let __nv = __old.wrapping_offset((len) as isize); buffer = __nv; __nv };
    { let __lp = ((&raw mut (ll_stats).len)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
    len = ((scnprintf(buffer, (((((((32768 as i32)) as i64)).wrapping_sub((ll_stats).len))) as u64), ((b"\nbeacon_rx: %u, mgmt_rx: %u, mgmt_action_rx: %u, mgmt_action_tx: %u, rssi_mgmt: %d, rssi_data: %d, rssi_ack: %d, is_leaky_ap: %u, avg_rx_frms_leaked: %u, rx_leak_window: %u, average_tsf_offset: %llu, Tx RTS success count: %u, Tx RTS fail count: %u, Tx ppdu success count: %u, Tx ppdu fail count: %u, Connected duration: %u, Disconnected duration: %u, RTT ranging duration: %u, RTT responder duration: %u, Num tx probes: %u, Num beacon miss: %u, nf_cal %d\n\nNumber of AC: %d\0".as_ptr()) as *const u8), (*(link_stats)).beacon_rx, (*(link_stats)).mgmt_rx, (*(link_stats)).mgmt_action_rx, (*(link_stats)).mgmt_action_tx, (*(link_stats)).rssi_mgmt, (*(link_stats)).rssi_data, (*(link_stats)).rssi_ack, (*(link_stats)).is_leaky_ap, (*(link_stats)).avg_rx_frms_leaked, (*(link_stats)).rx_leak_window, average_tsf_offset, (*(link_stats)).tx_rts_succ_cnt, (*(link_stats)).tx_rts_fail_cnt, (*(link_stats)).tx_ppdu_succ_cnt, (*(link_stats)).tx_ppdu_fail_cnt, (*(link_stats)).connected_duration, (*(link_stats)).disconnected_duration, (*(link_stats)).rtt_ranging_duration, (*(link_stats)).rtt_responder_duration, (*(link_stats)).num_probes_tx, (*(link_stats)).num_beacon_miss, (*(link_stats)).nf_cal_val, (*(link_stats)).num_ac)) as i64);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(link_stats)).num_ac))) { break '__kf_loop_1; }
            ac_stats = (((((((&raw mut (*(iface_stat)).ac_stats)) as *mut wmi_wmm_ac_stats)).wrapping_offset((i) as isize))) as *mut wmi_wmm_ac_stats);
            { let __old = buffer; let __nv = __old.wrapping_offset((len) as isize); buffer = __nv; __nv };
            { let __lp = ((&raw mut (ll_stats).len)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
            len = ((scnprintf(buffer, (((((((32768 as i32)) as i64)).wrapping_sub((ll_stats).len))) as u64), ((b"\nac_type: %d, tx_mpdu: %u, rx_mpdu: %u, tx_mcast: %u, rx_mcast: %u, tx_ampdu: %u, rx_ampdu: %u, mpdu_lost: %u, retries: %u, retries_short: %u, retries_long: %u, contention_time: min-%u max-%u avg-%u, contention num samples: %u, tx_pending_msdu: %u\0".as_ptr()) as *const u8), (*(ac_stats)).ac_type, (*(ac_stats)).tx_mpdu, (*(ac_stats)).rx_mpdu, (*(ac_stats)).tx_mcast, (*(ac_stats)).rx_mcast, (*(ac_stats)).tx_ampdu, (*(ac_stats)).rx_ampdu, (*(ac_stats)).mpdu_lost, (*(ac_stats)).retries, (*(ac_stats)).retries_short, (*(ac_stats)).retries_long, (*(ac_stats)).contention_time_min, (*(ac_stats)).contention_time_max, (*(ac_stats)).contention_time_avg, (*(ac_stats)).contention_num_samples, (*(ac_stats)).tx_pending_msdu)) as i64);
        }
    }
    { let __old = buffer; let __nv = __old.wrapping_offset((len) as isize); buffer = __nv; __nv };
    { let __lp = ((&raw mut (ll_stats).len)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
    len = ((scnprintf(buffer, (((((((32768 as i32)) as i64)).wrapping_sub((ll_stats).len))) as u64), ((b"\n\nNumber of offload stats: %d\0".as_ptr()) as *const u8), (*(iface_stat)).num_offload_stats)) as i64);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(iface_stat)).num_offload_stats))) { break '__kf_loop_2; }
            offload_stats = (((((((&raw mut (*(iface_stat)).offload_stats)) as *mut wmi_iface_offload_stats)).wrapping_offset((i) as isize))) as *mut wmi_iface_offload_stats);
            { let __old = buffer; let __nv = __old.wrapping_offset((len) as isize); buffer = __nv; __nv };
            { let __lp = ((&raw mut (ll_stats).len)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
            len = ((scnprintf(buffer, (((((((32768 as i32)) as i64)).wrapping_sub((ll_stats).len))) as u64), ((b"\ntype: %d, rx_count: %u, drp_count: %u, fwd_count: %u\0".as_ptr()) as *const u8), (*(offload_stats)).r#type, (*(offload_stats)).rx_count, (*(offload_stats)).drp_count, (*(offload_stats)).fwd_count)) as i64);
        }
    }
    powersave_stats = (((&raw mut (*(iface_stat)).powersave_stats)) as *mut wmi_iface_powersave_stats);
    { let __old = buffer; let __nv = __old.wrapping_offset((len) as isize); buffer = __nv; __nv };
    { let __lp = ((&raw mut (ll_stats).len)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
    len = ((scnprintf(buffer, (((((((32768 as i32)) as i64)).wrapping_sub((ll_stats).len))) as u64), ((b"\ntot_tim_bcn: %u tot_err_tim_bcn: %u\0".as_ptr()) as *const u8), (*(powersave_stats)).tot_tim_bcn, (*(powersave_stats)).tot_err_tim_bcn)) as i64);
    { let __lp = ((&raw mut (ll_stats).len)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
    mutex_unlock((((&raw mut (llstats_mutex))) as *mut mutex));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_debugfs_process_peer_stats(mut adapter: *mut hdd_adapter, mut data: *mut core::ffi::c_void) {
    let mut peer_stat: *mut wifi_peer_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_peer_stat);
    let mut peer_info: *mut wifi_peer_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_peer_info);
    let mut rate_stat: *mut wifi_rate_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_rate_stat);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut num_rate: i32 = 0 as i32;
    let mut len: i64 = (0 as i64);
    let mut buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    mutex_lock((((&raw mut (llstats_mutex))) as *mut mutex));
    if (!(!((ll_stats).result).is_null())) {
        mutex_unlock((((&raw mut (llstats_mutex))) as *mut mutex));
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LL statistics buffer is NULL\0".as_ptr()) as *const u8), ((b"hdd_debugfs_process_peer_stats\0".as_ptr()) as *const u8));
        return;
    }
    peer_stat = ((data) as *mut wifi_peer_stat);
    buffer = (ll_stats).result;
    { let __old = buffer; let __nv = __old.wrapping_offset(((ll_stats).len) as isize); buffer = __nv; __nv };
    len = ((scnprintf(buffer, (((((((32768 as i32)) as i64)).wrapping_sub((ll_stats).len))) as u64), ((b"\n\n===LL_STATS_PEER_ALL : num_peers %u===\0".as_ptr()) as *const u8), (*(peer_stat)).num_peers)) as i64);
    peer_info = (((&raw mut (*(peer_stat)).peer_info)) as *mut wifi_peer_info);
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) <= ((*(peer_stat)).num_peers))) { break '__kf_loop_1; }
            { let __old = buffer; let __nv = __old.wrapping_offset((len) as isize); buffer = __nv; __nv };
            { let __lp = ((&raw mut (ll_stats).len)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
            len = ((scnprintf(buffer, (((((((32768 as i32)) as i64)).wrapping_sub((ll_stats).len))) as u64), ((b"\nType: %d, peer_mac: %pM, capabilities: %u\nnum_rates: %d\0".as_ptr()) as *const u8), wmi_to_sir_peer_type((*(peer_info)).r#type), (((((((&raw mut ((*(peer_info)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (*(peer_info)).capabilities, (*(peer_info)).num_rate)) as i64);
            num_rate = (((*(peer_info)).num_rate) as i32);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (num_rate))) { break '__kf_loop_2; }
                    rate_stat = (((((((&raw mut (*(peer_info)).rate_stats)) as *mut wifi_rate_stat)).wrapping_offset((j) as isize))) as *mut wifi_rate_stat);
                    { let __old = buffer; let __nv = __old.wrapping_offset((len) as isize); buffer = __nv; __nv };
                    { let __lp = ((&raw mut (ll_stats).len)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
                    len = ((scnprintf(buffer, (((((((32768 as i32)) as i64)).wrapping_sub((ll_stats).len))) as u64), ((b"\npreamble: %0x, nss: %0x, bw: %0x, mcs: %0x, bitrate: %0x, txmpdu: %u, rxmpdu: %u, mpdu_lost: %u, retries: %u, retries_short: %u, retries_long: %u\0".as_ptr()) as *const u8), ((wifi_rate_info::__bf_get_preamble((((&raw mut (*(rate_stat)).rate)) as *const wifi_rate_info))) as i32), ((wifi_rate_info::__bf_get_nss((((&raw mut (*(rate_stat)).rate)) as *const wifi_rate_info))) as i32), ((wifi_rate_info::__bf_get_bw((((&raw mut (*(rate_stat)).rate)) as *const wifi_rate_info))) as i32), ((wifi_rate_info::__bf_get_rate_or_mcs_index((((&raw mut (*(rate_stat)).rate)) as *const wifi_rate_info))) as i32), ((*(rate_stat)).rate).bitrate, (*(rate_stat)).tx_mpdu, (*(rate_stat)).rx_mpdu, (*(rate_stat)).mpdu_lost, (*(rate_stat)).retries, (*(rate_stat)).retries_short, (*(rate_stat)).retries_long)) as i64);
                }
            }
            peer_info = (((((((((&raw mut (*(peer_stat)).peer_info)) as *mut wifi_peer_info)) as *mut u8)).wrapping_offset((((((i) as u64)).wrapping_mul((20u64)))) as isize)).wrapping_offset((((((num_rate) as u64)).wrapping_mul((32u64)))) as isize)) as *mut wifi_peer_info);
        }
    }
    { let __lp = ((&raw mut (ll_stats).len)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
    mutex_unlock((((&raw mut (llstats_mutex))) as *mut mutex));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_debugfs_process_radio_stats(mut adapter: *mut hdd_adapter, mut more_data: u32, mut data: *mut core::ffi::c_void, mut num_radio: u32) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut len: i64 = (0 as i64);
    let mut buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut radio_stat: *mut wifi_radio_stats = ((data) as *mut wifi_radio_stats);
    let mut chan_stat: *mut wifi_channel_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_channel_stats);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    mutex_lock((((&raw mut (llstats_mutex))) as *mut mutex));
    if (!(!((ll_stats).result).is_null())) {
        mutex_unlock((((&raw mut (llstats_mutex))) as *mut mutex));
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LL statistics buffer is NULL\0".as_ptr()) as *const u8), ((b"hdd_debugfs_process_radio_stats\0".as_ptr()) as *const u8));
        return;
    }
    buffer = (ll_stats).result;
    { let __old = buffer; let __nv = __old.wrapping_offset(((ll_stats).len) as isize); buffer = __nv; __nv };
    len = ((scnprintf(buffer, (((((((32768 as i32)) as i64)).wrapping_sub((ll_stats).len))) as u64), ((b"\n\n===LL_STATS_RADIO: number of radios: %u===\0".as_ptr()) as *const u8), num_radio)) as i64);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_radio))) { break '__kf_loop_1; }
            { let __old = buffer; let __nv = __old.wrapping_offset((len) as isize); buffer = __nv; __nv };
            { let __lp = ((&raw mut (ll_stats).len)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
            len = ((scnprintf(buffer, (((((((32768 as i32)) as i64)).wrapping_sub((ll_stats).len))) as u64), ((b"\nRadio: %u on_time: %u, tx_time: %u, rx_time: %u, on_time_scan: %u, on_time_nbd: %u, on_time_gscan: %u, on_time_roam_scan: %u, on_time_pno_scan: %u  on_time_hs20: %u, on_time_host_scan: %u, on_time_lpi_scan: %u\ntotal_num_tx_pwr_levels: %u\n\0".as_ptr()) as *const u8), (*(radio_stat)).radio, (*(radio_stat)).on_time, (*(radio_stat)).tx_time, (*(radio_stat)).rx_time, (*(radio_stat)).on_time_scan, (*(radio_stat)).on_time_nbd, (*(radio_stat)).on_time_gscan, (*(radio_stat)).on_time_roam_scan, (*(radio_stat)).on_time_pno_scan, (*(radio_stat)).on_time_hs20, (*(radio_stat)).on_time_host_scan, (*(radio_stat)).on_time_lpi_scan, (*(radio_stat)).total_num_tx_power_levels)) as i64);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(radio_stat)).total_num_tx_power_levels))) { break '__kf_loop_2; }
                    { let __old = buffer; let __nv = __old.wrapping_offset((len) as isize); buffer = __nv; __nv };
                    { let __lp = ((&raw mut (ll_stats).len)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
                    len = ((scnprintf(buffer, (((((((32768 as i32)) as i64)).wrapping_sub((ll_stats).len))) as u64), ((b"%d \0".as_ptr()) as *const u8), (*((*(radio_stat)).tx_time_per_power_level).wrapping_offset((j) as isize)))) as i64);
                }
            }
            { let __old = buffer; let __nv = __old.wrapping_offset((len) as isize); buffer = __nv; __nv };
            { let __lp = ((&raw mut (ll_stats).len)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
            len = ((scnprintf(buffer, (((((((32768 as i32)) as i64)).wrapping_sub((ll_stats).len))) as u64), ((b"\nNum channels: %d\0".as_ptr()) as *const u8), (*(radio_stat)).num_channels)) as i64);
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(radio_stat)).num_channels))) { break '__kf_loop_3; }
                    chan_stat = ((((((*(radio_stat)).channels) as *mut u8)).wrapping_offset((((((j) as u64)).wrapping_mul((32u64)))) as isize)) as *mut wifi_channel_stats);
                    { let __old = buffer; let __nv = __old.wrapping_offset((len) as isize); buffer = __nv; __nv };
                    { let __lp = ((&raw mut (ll_stats).len)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
                    len = ((scnprintf(buffer, (((((((32768 as i32)) as i64)).wrapping_sub((ll_stats).len))) as u64), ((b"\nChan width: %u, center_freq: %u, center_freq0: %u, center_freq1: %u, on_time: %u, cca_busy_time: %u\0".as_ptr()) as *const u8), ((*(chan_stat)).channel).width, ((*(chan_stat)).channel).center_freq, ((*(chan_stat)).channel).center_freq0, ((*(chan_stat)).channel).center_freq1, (*(chan_stat)).on_time, (*(chan_stat)).cca_busy_time)) as i64);
                    if ((!((*(adapter)).hdd_ctx).is_null()) && (((((*((*(adapter)).hdd_ctx)).ll_stats_per_chan_rx_tx_time) as i32)) != 0)) {
                        { let __old = buffer; let __nv = __old.wrapping_offset((len) as isize); buffer = __nv; __nv };
                        { let __lp = ((&raw mut (ll_stats).len)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
                        len = ((scnprintf(buffer, (((((((32768 as i32)) as i64)).wrapping_sub((ll_stats).len))) as u64), ((b", tx_time: %u, rx_time: %u\0".as_ptr()) as *const u8), (*(chan_stat)).tx_time, (*(chan_stat)).rx_time)) as i64);
                    }
                }
            }
            { let __old = radio_stat; let __nv = (__old).wrapping_offset(1); radio_stat = __nv; __old };
        }
    }
    { let __lp = ((&raw mut (ll_stats).len)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
    mutex_unlock((((&raw mut (llstats_mutex))) as *mut mutex));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 331
#[inline(always)]
unsafe extern "C" fn wlan_hdd_llstats_free_buf() {
    mutex_lock((((&raw mut (llstats_mutex))) as *mut mutex));
    __qdf_mem_free((((ll_stats).result) as *mut core::ffi::c_void));
    (ll_stats).result = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (ll_stats).len = (0 as i64);
    mutex_unlock((((&raw mut (llstats_mutex))) as *mut mutex));
}

// source line 340
unsafe extern "C" fn wlan_hdd_llstats_alloc_buf() -> i32 {
    mutex_lock((((&raw mut (llstats_mutex))) as *mut mutex));
    if !((ll_stats).result).is_null() {
        mutex_unlock((((&raw mut (llstats_mutex))) as *mut mutex));
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Buffer is already allocated\0".as_ptr()) as *const u8), ((b"wlan_hdd_llstats_alloc_buf\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    (ll_stats).len = (0 as i64);
    (ll_stats).result = ((__qdf_mem_malloc((((32768 as i32)) as u64), ((b"wlan_hdd_llstats_alloc_buf\0".as_ptr()) as *const u8), (((349 as i32)) as u32))) as *mut u8);
    if (!(!((ll_stats).result).is_null())) {
        mutex_unlock((((&raw mut (llstats_mutex))) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (llstats_mutex))) as *mut mutex));
    return (0 as i32);
}

// source line 369
unsafe extern "C" fn hdd_debugfs_stats_update(mut buf: *mut u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut ret_cnt: i64 = 0 as i64;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    mutex_lock((((&raw mut (llstats_mutex))) as *mut mutex));
    if (!(!((ll_stats).result).is_null())) {
        mutex_unlock((((&raw mut (llstats_mutex))) as *mut mutex));
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Trying to read from NULL buffer\0".as_ptr()) as *const u8), ((b"hdd_debugfs_stats_update\0".as_ptr()) as *const u8));
        return (0 as i64);
    }
    ret_cnt = simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, pos, (((ll_stats).result) as *const core::ffi::c_void), (((ll_stats).len) as u64));
    mutex_unlock((((&raw mut (llstats_mutex))) as *mut mutex));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"LL stats read req: count: %zu, pos: %lld\0".as_ptr()) as *const u8), count, (*(pos)));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret_cnt;
}

// source line 400
unsafe extern "C" fn __wlan_hdd_read_ll_stats_debugfs(mut net_dev: *mut net_device, mut buf: *mut u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i64 = 0 as i64;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (((*(adapter)).magic) != ((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid adapter or adapter has invalid magic\0".as_ptr()) as *const u8), ((b"__wlan_hdd_read_ll_stats_debugfs\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = ((__wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_read_ll_stats_debugfs\0".as_ptr()) as *const u8))) as i64);
    if (ret) != 0 {
        return ret;
    }
    ret = hdd_debugfs_stats_update(buf, count, pos);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"%zu characters written into debugfs\0".as_ptr()) as *const u8), ret);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
}

// source line 438
unsafe extern "C" fn wlan_hdd_read_ll_stats_debugfs(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut net_dev: *mut net_device = (((*(file_inode(((file) as *const file)))).i_private) as *mut net_device);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_read_ll_stats_debugfs\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __wlan_hdd_read_ll_stats_debugfs(net_dev, buf, count, pos);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_read_ll_stats_debugfs\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 463
unsafe extern "C" fn __wlan_hdd_open_ll_stats_debugfs(mut net_dev: *mut net_device) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut errno: i32 = 0 as i32;
    '__lbl_free_buf: {
        adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
        errno = __hdd_validate_adapter(adapter, ((b"__wlan_hdd_open_ll_stats_debugfs\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            return errno;
        }
        hdd_ctx = (*(adapter)).hdd_ctx;
        errno = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_open_ll_stats_debugfs\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            return errno;
        }
        errno = wlan_hdd_llstats_alloc_buf();
        if (errno) != 0 {
            return errno;
        }
        errno = wlan_hdd_ll_stats_get((*(adapter)).deflink, (((4294967295 as u64)) as u32), (((7 as i32)) as u32));
        if (errno) != 0 {
            break '__lbl_free_buf;
        }
        return (0 as i32);
    } // label: free_buf
    wlan_hdd_llstats_free_buf();
    return errno;
    0 as i32
}

// source line 503
unsafe extern "C" fn wlan_hdd_open_ll_stats_debugfs(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut net_dev: *mut net_device = (((*(inode)).i_private) as *mut net_device);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_open_ll_stats_debugfs\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_open_ll_stats_debugfs(net_dev);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_open_ll_stats_debugfs\0".as_ptr()) as *const u8));
    return errno;
}

// source line 529
unsafe extern "C" fn wlan_hdd_release_ll_stats_debugfs(mut inode: *mut inode, mut file: *mut file) -> i32 {
    wlan_hdd_llstats_free_buf();
    return (0 as i32);
}

// source line 555
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_create_ll_stats_file(mut adapter: *mut hdd_adapter) -> i32 {
    if (!(!(debugfs_create_file_full(((b"ll_stats\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (*(adapter)).debugfs_phy, (((*(adapter)).dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (fops_ll_stats_debugfs))) as *const file_operations))).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

