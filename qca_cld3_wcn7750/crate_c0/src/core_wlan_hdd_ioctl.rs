// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_ioctl
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_ioctl.c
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
    pub static hdd_drv_cmds: [hdd_drv_cmd; 91] = unsafe { { let mut __init: [hdd_drv_cmd; 91] = core::mem::zeroed();
__init[0].cmd = ((b"P2P_DEV_ADDR\0".as_ptr()) as *const u8);
__init[0].handler = Some(drv_cmd_p2p_dev_addr);
__init[0].args = ((0 as i32)) != 0;
__init[1].cmd = ((b"P2P_SET_NOA\0".as_ptr()) as *const u8);
__init[1].handler = Some(drv_cmd_p2p_set_noa);
__init[1].args = ((1 as i32)) != 0;
__init[2].cmd = ((b"P2P_SET_PS\0".as_ptr()) as *const u8);
__init[2].handler = Some(drv_cmd_p2p_set_ps);
__init[2].args = ((1 as i32)) != 0;
__init[3].cmd = ((b"SETBAND\0".as_ptr()) as *const u8);
__init[3].handler = Some(drv_cmd_set_band);
__init[3].args = ((1 as i32)) != 0;
__init[4].cmd = ((b"SETWMMPS\0".as_ptr()) as *const u8);
__init[4].handler = Some(drv_cmd_set_wmmps);
__init[4].args = ((1 as i32)) != 0;
__init[5].cmd = ((b"COUNTRY\0".as_ptr()) as *const u8);
__init[5].handler = Some(drv_cmd_country);
__init[5].args = ((1 as i32)) != 0;
__init[6].cmd = ((b"SETCOUNTRYREV\0".as_ptr()) as *const u8);
__init[6].handler = Some(drv_cmd_country);
__init[6].args = ((1 as i32)) != 0;
__init[7].cmd = ((b"GETCOUNTRYREV\0".as_ptr()) as *const u8);
__init[7].handler = Some(drv_cmd_get_country);
__init[7].args = ((0 as i32)) != 0;
__init[8].cmd = ((b"SETSUSPENDMODE\0".as_ptr()) as *const u8);
__init[8].handler = Some(drv_cmd_set_suspend_mode);
__init[8].args = ((1 as i32)) != 0;
__init[9].cmd = ((b"SET_AP_WPS_P2P_IE\0".as_ptr()) as *const u8);
__init[9].handler = Some(drv_cmd_dummy);
__init[9].args = ((0 as i32)) != 0;
__init[10].cmd = ((b"SETROAMTRIGGER\0".as_ptr()) as *const u8);
__init[10].handler = Some(drv_cmd_set_roam_trigger);
__init[10].args = ((1 as i32)) != 0;
__init[11].cmd = ((b"GETROAMTRIGGER\0".as_ptr()) as *const u8);
__init[11].handler = Some(drv_cmd_get_roam_trigger);
__init[11].args = ((0 as i32)) != 0;
__init[12].cmd = ((b"SETROAMSCANPERIOD\0".as_ptr()) as *const u8);
__init[12].handler = Some(drv_cmd_set_roam_scan_period);
__init[12].args = ((1 as i32)) != 0;
__init[13].cmd = ((b"GETROAMSCANPERIOD\0".as_ptr()) as *const u8);
__init[13].handler = Some(drv_cmd_get_roam_scan_period);
__init[13].args = ((0 as i32)) != 0;
__init[14].cmd = ((b"SETROAMSCANREFRESHPERIOD\0".as_ptr()) as *const u8);
__init[14].handler = Some(drv_cmd_set_roam_scan_refresh_period);
__init[14].args = ((1 as i32)) != 0;
__init[15].cmd = ((b"GETROAMSCANREFRESHPERIOD\0".as_ptr()) as *const u8);
__init[15].handler = Some(drv_cmd_get_roam_scan_refresh_period);
__init[15].args = ((0 as i32)) != 0;
__init[16].cmd = ((b"SETROAMMODE\0".as_ptr()) as *const u8);
__init[16].handler = Some(drv_cmd_set_roam_mode);
__init[16].args = ((1 as i32)) != 0;
__init[17].cmd = ((b"GETROAMMODE\0".as_ptr()) as *const u8);
__init[17].handler = Some(drv_cmd_get_roam_mode);
__init[17].args = ((0 as i32)) != 0;
__init[18].cmd = ((b"SETROAMDELTA\0".as_ptr()) as *const u8);
__init[18].handler = Some(drv_cmd_set_roam_delta);
__init[18].args = ((1 as i32)) != 0;
__init[19].cmd = ((b"GETROAMDELTA\0".as_ptr()) as *const u8);
__init[19].handler = Some(drv_cmd_get_roam_delta);
__init[19].args = ((0 as i32)) != 0;
__init[20].cmd = ((b"GETBAND\0".as_ptr()) as *const u8);
__init[20].handler = Some(drv_cmd_get_band);
__init[20].args = ((0 as i32)) != 0;
__init[21].cmd = ((b"GETCCXMODE\0".as_ptr()) as *const u8);
__init[21].handler = Some(drv_cmd_get_ccx_mode);
__init[21].args = ((0 as i32)) != 0;
__init[22].cmd = ((b"GETOKCMODE\0".as_ptr()) as *const u8);
__init[22].handler = Some(drv_cmd_get_okc_mode);
__init[22].args = ((0 as i32)) != 0;
__init[23].cmd = ((b"GETFASTROAM\0".as_ptr()) as *const u8);
__init[23].handler = Some(drv_cmd_get_fast_roam);
__init[23].args = ((0 as i32)) != 0;
__init[24].cmd = ((b"GETFASTTRANSITION\0".as_ptr()) as *const u8);
__init[24].handler = Some(drv_cmd_get_fast_transition);
__init[24].args = ((0 as i32)) != 0;
__init[25].cmd = ((b"SETROAMSCANCHANNELMINTIME\0".as_ptr()) as *const u8);
__init[25].handler = Some(drv_cmd_set_roam_scan_channel_min_time);
__init[25].args = ((1 as i32)) != 0;
__init[26].cmd = ((b"SENDACTIONFRAME\0".as_ptr()) as *const u8);
__init[26].handler = Some(drv_cmd_send_action_frame);
__init[26].args = ((1 as i32)) != 0;
__init[27].cmd = ((b"GETROAMSCANCHANNELMINTIME\0".as_ptr()) as *const u8);
__init[27].handler = Some(drv_cmd_get_roam_scan_channel_min_time);
__init[27].args = ((0 as i32)) != 0;
__init[28].cmd = ((b"SETSCANCHANNELTIME\0".as_ptr()) as *const u8);
__init[28].handler = Some(drv_cmd_set_scan_channel_time);
__init[28].args = ((1 as i32)) != 0;
__init[29].cmd = ((b"GETSCANCHANNELTIME\0".as_ptr()) as *const u8);
__init[29].handler = Some(drv_cmd_get_scan_channel_time);
__init[29].args = ((0 as i32)) != 0;
__init[30].cmd = ((b"SETSCANHOMETIME\0".as_ptr()) as *const u8);
__init[30].handler = Some(drv_cmd_set_scan_home_time);
__init[30].args = ((1 as i32)) != 0;
__init[31].cmd = ((b"GETSCANHOMETIME\0".as_ptr()) as *const u8);
__init[31].handler = Some(drv_cmd_get_scan_home_time);
__init[31].args = ((0 as i32)) != 0;
__init[32].cmd = ((b"SETROAMINTRABAND\0".as_ptr()) as *const u8);
__init[32].handler = Some(drv_cmd_set_roam_intra_band);
__init[32].args = ((1 as i32)) != 0;
__init[33].cmd = ((b"GETROAMINTRABAND\0".as_ptr()) as *const u8);
__init[33].handler = Some(drv_cmd_get_roam_intra_band);
__init[33].args = ((0 as i32)) != 0;
__init[34].cmd = ((b"SETSCANNPROBES\0".as_ptr()) as *const u8);
__init[34].handler = Some(drv_cmd_set_scan_n_probes);
__init[34].args = ((1 as i32)) != 0;
__init[35].cmd = ((b"GETSCANNPROBES\0".as_ptr()) as *const u8);
__init[35].handler = Some(drv_cmd_get_scan_n_probes);
__init[35].args = ((0 as i32)) != 0;
__init[36].cmd = ((b"SETSCANHOMEAWAYTIME\0".as_ptr()) as *const u8);
__init[36].handler = Some(drv_cmd_set_scan_home_away_time);
__init[36].args = ((1 as i32)) != 0;
__init[37].cmd = ((b"GETSCANHOMEAWAYTIME\0".as_ptr()) as *const u8);
__init[37].handler = Some(drv_cmd_get_scan_home_away_time);
__init[37].args = ((0 as i32)) != 0;
__init[38].cmd = ((b"REASSOC\0".as_ptr()) as *const u8);
__init[38].handler = Some(drv_cmd_reassoc);
__init[38].args = ((1 as i32)) != 0;
__init[39].cmd = ((b"SETWESMODE\0".as_ptr()) as *const u8);
__init[39].handler = Some(drv_cmd_set_wes_mode);
__init[39].args = ((1 as i32)) != 0;
__init[40].cmd = ((b"GETWESMODE\0".as_ptr()) as *const u8);
__init[40].handler = Some(drv_cmd_get_wes_mode);
__init[40].args = ((0 as i32)) != 0;
__init[41].cmd = ((b"SETOPPORTUNISTICRSSIDIFF\0".as_ptr()) as *const u8);
__init[41].handler = Some(drv_cmd_set_opportunistic_rssi_diff);
__init[41].args = ((1 as i32)) != 0;
__init[42].cmd = ((b"GETOPPORTUNISTICRSSIDIFF\0".as_ptr()) as *const u8);
__init[42].handler = Some(drv_cmd_get_opportunistic_rssi_diff);
__init[42].args = ((0 as i32)) != 0;
__init[43].cmd = ((b"SETROAMRESCANRSSIDIFF\0".as_ptr()) as *const u8);
__init[43].handler = Some(drv_cmd_set_roam_rescan_rssi_diff);
__init[43].args = ((1 as i32)) != 0;
__init[44].cmd = ((b"GETROAMRESCANRSSIDIFF\0".as_ptr()) as *const u8);
__init[44].handler = Some(drv_cmd_get_roam_rescan_rssi_diff);
__init[44].args = ((0 as i32)) != 0;
__init[45].cmd = ((b"SETFASTROAM\0".as_ptr()) as *const u8);
__init[45].handler = Some(drv_cmd_set_fast_roam);
__init[45].args = ((1 as i32)) != 0;
__init[46].cmd = ((b"SETFASTTRANSITION\0".as_ptr()) as *const u8);
__init[46].handler = Some(drv_cmd_set_fast_transition);
__init[46].args = ((1 as i32)) != 0;
__init[47].cmd = ((b"FASTREASSOC\0".as_ptr()) as *const u8);
__init[47].handler = Some(drv_cmd_fast_reassoc);
__init[47].args = ((1 as i32)) != 0;
__init[48].cmd = ((b"SETOKCMODE\0".as_ptr()) as *const u8);
__init[48].handler = Some(drv_cmd_set_okc_mode);
__init[48].args = ((1 as i32)) != 0;
__init[49].cmd = ((b"BTCOEXMODE\0".as_ptr()) as *const u8);
__init[49].handler = Some(drv_cmd_bt_coex_mode);
__init[49].args = ((1 as i32)) != 0;
__init[50].cmd = ((b"SCAN-ACTIVE\0".as_ptr()) as *const u8);
__init[50].handler = Some(drv_cmd_scan_active);
__init[50].args = ((0 as i32)) != 0;
__init[51].cmd = ((b"SCAN-PASSIVE\0".as_ptr()) as *const u8);
__init[51].handler = Some(drv_cmd_scan_passive);
__init[51].args = ((0 as i32)) != 0;
__init[52].cmd = ((b"CONCSETDWELLTIME\0".as_ptr()) as *const u8);
__init[52].handler = Some(drv_cmd_conc_set_dwell_time);
__init[52].args = ((1 as i32)) != 0;
__init[53].cmd = ((b"GETDWELLTIME\0".as_ptr()) as *const u8);
__init[53].handler = Some(drv_cmd_get_dwell_time);
__init[53].args = ((0 as i32)) != 0;
__init[54].cmd = ((b"SETDWELLTIME\0".as_ptr()) as *const u8);
__init[54].handler = Some(drv_cmd_set_dwell_time);
__init[54].args = ((1 as i32)) != 0;
__init[55].cmd = ((b"MIRACAST\0".as_ptr()) as *const u8);
__init[55].handler = Some(drv_cmd_miracast);
__init[55].args = ((1 as i32)) != 0;
__init[56].cmd = ((b"TPUT_DEBUG_MODE_ENABLE\0".as_ptr()) as *const u8);
__init[56].handler = Some(drv_cmd_tput_debug_mode_enable);
__init[56].args = ((0 as i32)) != 0;
__init[57].cmd = ((b"TPUT_DEBUG_MODE_DISABLE\0".as_ptr()) as *const u8);
__init[57].handler = Some(drv_cmd_tput_debug_mode_disable);
__init[57].args = ((0 as i32)) != 0;
__init[58].cmd = ((b"SETCCXROAMSCANCHANNELS\0".as_ptr()) as *const u8);
__init[58].handler = Some(drv_cmd_set_ccx_roam_scan_channels);
__init[58].args = ((1 as i32)) != 0;
__init[59].cmd = ((b"GETTSMSTATS\0".as_ptr()) as *const u8);
__init[59].handler = Some(drv_cmd_get_tsm_stats);
__init[59].args = ((1 as i32)) != 0;
__init[60].cmd = ((b"SETCCKMIE\0".as_ptr()) as *const u8);
__init[60].handler = Some(drv_cmd_set_cckm_ie);
__init[60].args = ((1 as i32)) != 0;
__init[61].cmd = ((b"CCXBEACONREQ\0".as_ptr()) as *const u8);
__init[61].handler = Some(drv_cmd_ccx_beacon_req);
__init[61].args = ((1 as i32)) != 0;
__init[62].cmd = ((b"CCXPLMREQ\0".as_ptr()) as *const u8);
__init[62].handler = Some(drv_cmd_ccx_plm_req);
__init[62].args = ((1 as i32)) != 0;
__init[63].cmd = ((b"SETCCXMODE\0".as_ptr()) as *const u8);
__init[63].handler = Some(drv_cmd_set_ccx_mode);
__init[63].args = ((1 as i32)) != 0;
__init[64].cmd = ((b"SETMCRATE\0".as_ptr()) as *const u8);
__init[64].handler = Some(drv_cmd_set_mc_rate);
__init[64].args = ((1 as i32)) != 0;
__init[65].cmd = ((b"MAXTXPOWER\0".as_ptr()) as *const u8);
__init[65].handler = Some(drv_cmd_max_tx_power);
__init[65].args = ((1 as i32)) != 0;
__init[66].cmd = ((b"SETDFSSCANMODE\0".as_ptr()) as *const u8);
__init[66].handler = Some(drv_cmd_set_dfs_scan_mode);
__init[66].args = ((1 as i32)) != 0;
__init[67].cmd = ((b"GETDFSSCANMODE\0".as_ptr()) as *const u8);
__init[67].handler = Some(drv_cmd_get_dfs_scan_mode);
__init[67].args = ((0 as i32)) != 0;
__init[68].cmd = ((b"GETLINKSTATUS\0".as_ptr()) as *const u8);
__init[68].handler = Some(drv_cmd_get_link_status);
__init[68].args = ((0 as i32)) != 0;
__init[69].cmd = ((b"TDLSSECONDARYCHANNELOFFSET\0".as_ptr()) as *const u8);
__init[69].handler = Some(drv_cmd_tdls_secondary_channel_offset);
__init[69].args = ((1 as i32)) != 0;
__init[70].cmd = ((b"TDLSOFFCHANNELMODE\0".as_ptr()) as *const u8);
__init[70].handler = Some(drv_cmd_tdls_off_channel_mode);
__init[70].args = ((1 as i32)) != 0;
__init[71].cmd = ((b"TDLSOFFCHANNEL\0".as_ptr()) as *const u8);
__init[71].handler = Some(drv_cmd_tdls_off_channel);
__init[71].args = ((1 as i32)) != 0;
__init[72].cmd = ((b"TDLSSCAN\0".as_ptr()) as *const u8);
__init[72].handler = Some(drv_cmd_tdls_scan);
__init[72].args = ((1 as i32)) != 0;
__init[73].cmd = ((b"RSSI\0".as_ptr()) as *const u8);
__init[73].handler = Some(drv_cmd_get_rssi);
__init[73].args = ((0 as i32)) != 0;
__init[74].cmd = ((b"LINKSPEED\0".as_ptr()) as *const u8);
__init[74].handler = Some(drv_cmd_get_linkspeed);
__init[74].args = ((0 as i32)) != 0;
__init[75].cmd = ((b"RXFILTER-REMOVE\0".as_ptr()) as *const u8);
__init[75].handler = Some(drv_cmd_rx_filter_remove);
__init[75].args = ((1 as i32)) != 0;
__init[76].cmd = ((b"RXFILTER-ADD\0".as_ptr()) as *const u8);
__init[76].handler = Some(drv_cmd_rx_filter_add);
__init[76].args = ((1 as i32)) != 0;
__init[77].cmd = ((b"SET_FCC_CHANNEL\0".as_ptr()) as *const u8);
__init[77].handler = Some(drv_cmd_set_fcc_channel);
__init[77].args = ((1 as i32)) != 0;
__init[78].cmd = ((b"CHANNEL_SWITCH\0".as_ptr()) as *const u8);
__init[78].handler = Some(drv_cmd_set_channel_switch);
__init[78].args = ((1 as i32)) != 0;
__init[79].cmd = ((b"SETANTENNAMODE\0".as_ptr()) as *const u8);
__init[79].handler = Some(drv_cmd_set_antenna_mode);
__init[79].args = ((1 as i32)) != 0;
__init[80].cmd = ((b"GETANTENNAMODE\0".as_ptr()) as *const u8);
__init[80].handler = Some(drv_cmd_get_antenna_mode);
__init[80].args = ((0 as i32)) != 0;
__init[81].cmd = ((b"SET_DISABLE_CHANNEL_LIST\0".as_ptr()) as *const u8);
__init[81].handler = Some(drv_cmd_set_disable_chan_list);
__init[81].args = ((1 as i32)) != 0;
__init[82].cmd = ((b"GET_DISABLE_CHANNEL_LIST\0".as_ptr()) as *const u8);
__init[82].handler = Some(drv_cmd_get_disable_chan_list);
__init[82].args = ((0 as i32)) != 0;
__init[83].cmd = ((b"GET_ANI_LEVEL\0".as_ptr()) as *const u8);
__init[83].handler = Some(drv_cmd_get_ani_level);
__init[83].args = ((0 as i32)) != 0;
__init[84].cmd = ((b"STOP\0".as_ptr()) as *const u8);
__init[84].handler = Some(drv_cmd_dummy);
__init[84].args = ((0 as i32)) != 0;
__init[85].cmd = ((b"RXFILTER-START\0".as_ptr()) as *const u8);
__init[85].handler = Some(drv_cmd_dummy);
__init[85].args = ((0 as i32)) != 0;
__init[86].cmd = ((b"RXFILTER-STOP\0".as_ptr()) as *const u8);
__init[86].handler = Some(drv_cmd_dummy);
__init[86].args = ((0 as i32)) != 0;
__init[87].cmd = ((b"BTCOEXSCAN-START\0".as_ptr()) as *const u8);
__init[87].handler = Some(drv_cmd_dummy);
__init[87].args = ((0 as i32)) != 0;
__init[88].cmd = ((b"BTCOEXSCAN-STOP\0".as_ptr()) as *const u8);
__init[88].handler = Some(drv_cmd_dummy);
__init[88].args = ((0 as i32)) != 0;
__init[89].cmd = ((b"GET_SOFTAP_LINK_SPEED\0".as_ptr()) as *const u8);
__init[89].handler = Some(drv_cmd_get_sap_go_linkspeed);
__init[89].args = ((1 as i32)) != 0;
__init[90].cmd = ((b"GET_WIFI6E_CHANNELS\0".as_ptr()) as *const u8);
__init[90].handler = Some(drv_cmd_get_wifi6e_channels);
__init[90].args = ((1 as i32)) != 0;
__init } };
}
use __globals::hdd_drv_cmds;

// source line 178
unsafe extern "C" fn drv_cmd_validate(mut command: *mut u8, mut len: i32) -> i32 {
    if (((((*(command).wrapping_offset((len) as isize))) as i32)) != ((32 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 191
unsafe extern "C" fn hdd_get_tsm_stats_cb(mut tsm_metrics: sAniTrafStrmMetrics, mut context: *mut core::ffi::c_void) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut tsm_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tsm_priv);
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"hdd_get_tsm_stats_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut tsm_priv);
    (*(r#priv)).tsm_metrics = tsm_metrics;
    osif_request_complete(request);
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 210
unsafe extern "C" fn hdd_get_tsm_stats(mut adapter: *mut hdd_adapter, mut tid: u8, mut tsm_metrics: *mut sAniTrafStrmMetrics) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut tsm_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tsm_priv);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((24u64)) as u32);
__init.timeout_ms = (((800 as i32)) as u32);
__init } };
    '__lbl_cleanup: {
        if (!(!(adapter).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is NULL\0".as_ptr()) as *const u8), ((b"hdd_get_tsm_stats\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        hdd_ctx = (*(adapter)).hdd_ctx;
        hdd_sta_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"hdd_get_tsm_stats\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        cookie = osif_request_cookie(request);
        status = sme_get_tsm_stats((*(hdd_ctx)).mac_handle, Some(hdd_get_tsm_stats_cb), ((*(hdd_sta_ctx)).conn_info).bssid, cookie, tid);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to retrieve tsm statistics\0".as_ptr()) as *const u8), ((b"hdd_get_tsm_stats\0".as_ptr()) as *const u8));
            ret = qdf_status_to_os_return(status);
            break '__lbl_cleanup;
        }
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SME timed out while retrieving tsm statistics\0".as_ptr()) as *const u8), ((b"hdd_get_tsm_stats\0".as_ptr()) as *const u8));
            break '__lbl_cleanup;
        }
        r#priv = ((osif_request_priv(request)) as *mut tsm_priv);
        (*(tsm_metrics)) = (*(r#priv)).tsm_metrics;
    } // label: cleanup
    osif_request_put(request);
    return ret;
    0 as i32
}

// source line 266
unsafe extern "C" fn hdd_get_band_helper(mut hdd_ctx: *mut hdd_context, mut ui_band: *mut i32) {
    let mut band: u32 = ((((1 as i32)).wrapping_neg()) as u32);
    ucfg_reg_get_band((*(hdd_ctx)).pdev, (((&raw mut (band))) as *mut u32));
    match ((band) as i128) {
        0 => '__kf_sw_1: {
            (*(ui_band)) = (0 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(ui_band)) = (2 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(ui_band)) = (1 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Invalid Band %d\0".as_ptr()) as *const u8), ((b"hdd_get_band_helper\0".as_ptr()) as *const u8), band);
            (*(ui_band)) = ((1 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
}

// source line 303
unsafe extern "C" fn hdd_check_and_fill_freq(mut in_chan: u32, mut freq: *mut u32, mut pdev: *mut wlan_objmgr_pdev) -> bool {
    if ((in_chan) <= ((((173 as i32)) as u32))) {
        (*(freq)) = wlan_reg_legacy_chan_to_freq(pdev, ((in_chan) as u8));
    } else {
        if (((((((wlan_reg_is_24ghz_ch_freq(in_chan)) as i32)) != 0) || ((((wlan_reg_is_5ghz_ch_freq(in_chan)) as i32)) != 0))) || ((((wlan_reg_is_6ghz_chan_freq(((in_chan) as u16))) as i32)) != 0)) {
            (*(freq)) = in_chan;
        } else {
            return ((0 as i32)) != 0;
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"channel num: %d, freq: %d\0".as_ptr()) as *const u8), in_chan, (*(freq)));
    if ((((*(freq))) != 0) && ((!(wlan_reg_is_freq_enabled(pdev, (*(freq)), (0 as i32)))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 334
unsafe extern "C" fn _hdd_parse_bssid_and_chan(mut data: *mut *const u8, mut bssid: *mut u8, mut freq: *mut u32, mut pdev: *mut wlan_objmgr_pdev) -> i32 {
    let mut in_ptr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut v: i32 = 0 as i32;
    let mut temp_int: i32 = 0 as i32;
    let mut temp_buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut mac_addr: [u8; 18] = core::mem::zeroed::<[u8; 18]>();
    '__lbl_error: {
        v = (0 as i32);
        if (((!(!(data).is_null()))) || ((!(!((*(data))).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        in_ptr = (*(data));
        in_ptr = ((strnchr(in_ptr, strlen(in_ptr), (32 as i32))) as *const u8);
        if (!(!(in_ptr).is_null())) {
            break '__lbl_error;
        } else {
            if (((32 as i32)) != ((((*(in_ptr))) as i32))) {
                break '__lbl_error;
            }
        }
        '__kf_loop_1: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
            { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
        }
        if (((0 as i32)) == ((((*(in_ptr))) as i32))) {
            break '__lbl_error;
        }
        v = sscanf(in_ptr, ((b"%17s\0".as_ptr()) as *const u8), (((&raw mut (mac_addr))) as *mut u8));
        if (!((((((1 as i32)) == (v))) && ((((hdd_is_valid_mac_address((((((&raw mut (mac_addr))) as *mut u8)) as *const u8))) as i32)) != 0)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC address or All hex inputs are not read (%d)\0".as_ptr()) as *const u8), ((b"_hdd_parse_bssid_and_chan\0".as_ptr()) as *const u8), v);
            break '__lbl_error;
        }
        (*(bssid).wrapping_offset(((0 as i32)) as isize)) = ((((((hex_to_bin((*((((&raw mut (mac_addr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)))) << (((4 as i32)) as u32))) | (hex_to_bin((*((((&raw mut (mac_addr))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)))))) as u8);
        (*(bssid).wrapping_offset(((1 as i32)) as isize)) = ((((((hex_to_bin((*((((&raw mut (mac_addr))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) << (((4 as i32)) as u32))) | (hex_to_bin((*((((&raw mut (mac_addr))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)))))) as u8);
        (*(bssid).wrapping_offset(((2 as i32)) as isize)) = ((((((hex_to_bin((*((((&raw mut (mac_addr))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)))) << (((4 as i32)) as u32))) | (hex_to_bin((*((((&raw mut (mac_addr))) as *mut u8)).wrapping_offset(((7 as i32)) as isize)))))) as u8);
        (*(bssid).wrapping_offset(((3 as i32)) as isize)) = ((((((hex_to_bin((*((((&raw mut (mac_addr))) as *mut u8)).wrapping_offset(((9 as i32)) as isize)))) << (((4 as i32)) as u32))) | (hex_to_bin((*((((&raw mut (mac_addr))) as *mut u8)).wrapping_offset(((10 as i32)) as isize)))))) as u8);
        (*(bssid).wrapping_offset(((4 as i32)) as isize)) = ((((((hex_to_bin((*((((&raw mut (mac_addr))) as *mut u8)).wrapping_offset(((12 as i32)) as isize)))) << (((4 as i32)) as u32))) | (hex_to_bin((*((((&raw mut (mac_addr))) as *mut u8)).wrapping_offset(((13 as i32)) as isize)))))) as u8);
        (*(bssid).wrapping_offset(((5 as i32)) as isize)) = ((((((hex_to_bin((*((((&raw mut (mac_addr))) as *mut u8)).wrapping_offset(((15 as i32)) as isize)))) << (((4 as i32)) as u32))) | (hex_to_bin((*((((&raw mut (mac_addr))) as *mut u8)).wrapping_offset(((16 as i32)) as isize)))))) as u8);
        in_ptr = ((strnchr(in_ptr, strlen(in_ptr), (32 as i32))) as *const u8);
        if (!(!(in_ptr).is_null())) {
            break '__lbl_error;
        }
        '__kf_loop_2: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
            { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
        }
        if (((0 as i32)) == ((((*(in_ptr))) as i32))) {
            break '__lbl_error;
        }
        v = sscanf(in_ptr, ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (temp_buf))) as *mut u8));
        if (((1 as i32)) != (v)) {
            break '__lbl_error;
        }
        v = kstrtos32((((((&raw mut (temp_buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (temp_int))) as *mut i32));
        if ((((v) < ((0 as i32)))) || (((temp_int) < ((0 as i32))))) {
            break '__lbl_error;
        } else {
            if (!(hdd_check_and_fill_freq(((temp_int) as u32), freq, pdev))) {
                break '__lbl_error;
            }
        }
        (*(data)) = in_ptr;
        return (0 as i32);
    } // label: error
    (*(data)) = in_ptr;
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 437
unsafe extern "C" fn hdd_parse_send_action_frame_v1_data(mut command: *const u8, mut bssid: *mut u8, mut freq: *mut u32, mut dwell_time: *mut u8, mut buf: *mut *mut u8, mut buf_len: *mut u8, mut pdev: *mut wlan_objmgr_pdev) -> i32 {
    let mut in_ptr: *const u8 = command;
    let mut end_ptr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut temp_int: i32 = 0 as i32;
    let mut j: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut v: i32 = (0 as i32);
    let mut temp_buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut temp_u8: u8 = (0 as u8);
    if (_hdd_parse_bssid_and_chan((((&raw mut (in_ptr))) as *mut *const u8), bssid, freq, pdev)) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    in_ptr = ((strnchr(in_ptr, strlen(in_ptr), (32 as i32))) as *const u8);
    if (!(!(in_ptr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    '__kf_loop_1: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
        { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
    }
    if (((0 as i32)) == ((((*(in_ptr))) as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    v = sscanf(in_ptr, ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (temp_buf))) as *mut u8));
    if (((1 as i32)) != (v)) {
        return ((22 as i32)).wrapping_neg();
    }
    v = kstrtos32((((((&raw mut (temp_buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (temp_int))) as *mut i32));
    if ((((v) < ((0 as i32)))) || (((temp_int) < ((0 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(dwell_time)) = ((temp_int) as u8);
    in_ptr = ((strnchr(in_ptr, strlen(in_ptr), (32 as i32))) as *const u8);
    if (!(!(in_ptr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    '__kf_loop_2: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
        { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
    }
    if (((0 as i32)) == ((((*(in_ptr))) as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    end_ptr = in_ptr;
    '__kf_loop_3: while (((0 as i32)) != ((((*(end_ptr))) as i32))) {
        { let __old = end_ptr; let __nv = (__old).wrapping_offset(1); end_ptr = __nv; __old };
    }
    (*(buf_len)) = ((((((((end_ptr) as usize as isize).wrapping_sub((in_ptr) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u8);
    if (((((*(buf_len))) as i32)) <= ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(buf)) = ((__qdf_mem_malloc((({ let __a: i32 = (((((*(buf_len))) as i32)).wrapping_add((1 as i32))); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64), ((b"hdd_parse_send_action_frame_v1_data\0".as_ptr()) as *const u8), (((510 as i32)) as u32))) as *mut u8);
    if (!(!((*(buf))).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = __old.wrapping_add((2 as i32)); j = __nv; __nv }; }
            if !(((j) < ((((*(buf_len))) as i32)))) { break '__kf_loop_4; }
            if ((((j).wrapping_add((1 as i32)))) == ((((*(buf_len))) as i32))) {
                temp_u8 = ((hex_to_bin((*(in_ptr).wrapping_offset((j) as isize)))) as u8);
            } else {
                temp_u8 = ((((((hex_to_bin((*(in_ptr).wrapping_offset((j) as isize)))) << (((4 as i32)) as u32))) | (hex_to_bin((*(in_ptr).wrapping_offset((((j).wrapping_add((1 as i32)))) as isize)))))) as u8);
            }
            (*((*(buf))).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = temp_u8;
        }
    }
    (*(buf_len)) = ((i) as u8);
    return (0 as i32);
}

// source line 551
unsafe extern "C" fn hdd_parse_reassoc_command_v1_data(mut command: *const u8, mut bssid: *mut u8, mut freq: *mut u32, mut pdev: *mut wlan_objmgr_pdev) -> i32 {
    let mut in_ptr: *const u8 = command;
    if (_hdd_parse_bssid_and_chan((((&raw mut (in_ptr))) as *mut *const u8), bssid, freq, pdev)) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 564
unsafe extern "C" fn hdd_check_and_reject_reassoc_command(mut link_info: *mut wlan_hdd_link_info, mut target_bssid: *mut qdf_mac_addr) -> i32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut connected_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_check_and_reject_reassoc_command\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_check_and_reject_reassoc_command\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wlan_vdev_get_bss_peer_mac(vdev, (((&raw mut (connected_bssid))) as *mut qdf_mac_addr));
    if ((((ucfg_cm_roam_get_roam_score_algo((*(hdd_ctx)).pdev)) == ((((1 as i32)) as u32)))) && ((((ucfg_cm_is_bssid_present_on_any_assoc_link(vdev, target_bssid)) as i32)) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev: %d reject self REASSOC cmd on connected bssid%pM\0".as_ptr()) as *const u8), (((*((*((*(link_info)).adapter)).deflink)).vdev_id) as i32), (((&raw mut (*(target_bssid)).bytes)) as *mut u8));
        ucfg_cm_roam_reject_reassoc_event((*(hdd_ctx)).pdev, vdev, (((&raw mut (connected_bssid))) as *mut qdf_mac_addr));
        __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_check_and_reject_reassoc_command\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_check_and_reject_reassoc_command\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 618
unsafe extern "C" fn hdd_parse_reassoc_v1(mut link_info: *mut wlan_hdd_link_info, mut command: *const u8) -> i32 {
    let mut freq: u32 = (0 as u32);
    let mut bssid: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut ret: i32 = 0 as i32;
    let mut target_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut status: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev((*((*((*(link_info)).adapter)).deflink)).vdev);
    ret = hdd_parse_reassoc_command_v1_data(command, (((&raw mut (bssid))) as *mut u8), (((&raw mut (freq))) as *mut u32), pdev);
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse reassoc command data\0".as_ptr()) as *const u8), ((b"hdd_parse_reassoc_v1\0".as_ptr()) as *const u8));
        return ret;
    }
    qdf_mem_copy((((((&raw mut (target_bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (bssid))) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
    ret = hdd_check_and_reject_reassoc_command(link_info, (((&raw mut (target_bssid))) as *mut qdf_mac_addr));
    if (ret) != 0 {
        return ret;
    }
    status = ucfg_wlan_cm_roam_invoke((*(hdd_ctx)).pdev, (*((*((*(link_info)).adapter)).deflink)).vdev_id, (((&raw mut (target_bssid))) as *mut qdf_mac_addr), freq, (((18 as i32)) as u32));
    return qdf_status_to_os_return(status);
}

// source line 661
unsafe extern "C" fn hdd_parse_reassoc_v2(mut link_info: *mut wlan_hdd_link_info, mut command: *const u8, mut total_len: i32) -> i32 {
    let mut params: android_wifi_reassoc_params = core::mem::zeroed::<android_wifi_reassoc_params>();
    let mut bssid: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut freq: u32 = (0 as u32);
    let mut ret: i32 = 0 as i32;
    let mut target_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut status: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev((*((*((*(link_info)).adapter)).deflink)).vdev);
    if ((((total_len) as u64)) < ((32 as u64))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid command length\0".as_ptr()) as *const u8), ((b"hdd_parse_reassoc_v2\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut (params))) as *mut android_wifi_reassoc_params)) as *mut core::ffi::c_void), (((command).wrapping_offset(((8 as i32)) as isize)) as *const core::ffi::c_void), (24u64));
    if (!(mac_pton((((((&raw mut (params).bssid)) as *mut u8)) as *const u8), (((((&raw mut (bssid))) as *mut [u8; 6])) as *mut u8)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MAC address parsing failed\0".as_ptr()) as *const u8), ((b"hdd_parse_reassoc_v2\0".as_ptr()) as *const u8));
        ret = ((22 as i32)).wrapping_neg();
    } else {
        if (!(hdd_check_and_fill_freq((((params).channel) as u32), (((&raw mut (freq))) as *mut u32), pdev))) {
            return ((22 as i32)).wrapping_neg();
        }
        qdf_mem_copy((((((&raw mut (target_bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (bssid))) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
        ret = hdd_check_and_reject_reassoc_command(link_info, (((&raw mut (target_bssid))) as *mut qdf_mac_addr));
        if (ret) != 0 {
            return ret;
        }
        status = ucfg_wlan_cm_roam_invoke((*(hdd_ctx)).pdev, (*((*((*(link_info)).adapter)).deflink)).vdev_id, (((&raw mut (target_bssid))) as *mut qdf_mac_addr), freq, (((18 as i32)) as u32));
        ret = qdf_status_to_os_return(status);
    }
    return ret;
}

// source line 726
unsafe extern "C" fn hdd_parse_reassoc(mut link_info: *mut wlan_hdd_link_info, mut command: *const u8, mut total_len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if ((total_len) < ((26 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid command, total_len = %d\0".as_ptr()) as *const u8), ((b"hdd_parse_reassoc\0".as_ptr()) as *const u8), total_len);
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(command).wrapping_offset(((25 as i32)) as isize))) != 0 {
        ret = hdd_parse_reassoc_v1(link_info, command);
    } else {
        ret = hdd_parse_reassoc_v2(link_info, command, total_len);
    }
    return ret;
}

// source line 772
unsafe extern "C" fn hdd_sendactionframe(mut adapter: *mut hdd_adapter, mut bssid: *const u8, mut freq: u32, mut dwell_time: u8, mut payload_len: i32, mut payload: *const u8) -> i32 {
    let mut chan: ieee80211_channel = core::mem::zeroed::<ieee80211_channel>();
    let mut frame_len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut frame: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hdr: *mut ieee80211_hdr_3addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_hdr_3addr);
    let mut cookie: u64 = 0 as u64;
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut vendor: *mut sSirMacVendorSpecificFrameHdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacVendorSpecificFrameHdr);
    let mut params: cfg80211_mgmt_tx_params = core::mem::zeroed::<cfg80211_mgmt_tx_params>();
    static oui: [u8; 3] = unsafe { { let mut __init: [u8; 3] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (0 as u8);
__init[2] = (((240 as i32)) as u8);
__init } };
    '__lbl_exit: {
        ret = (0 as i32);
        vendor = ((payload) as *mut sSirMacVendorSpecificFrameHdr);
        if ((((payload_len) as u64)) < ((5u64))) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Invalid payload length: %d\0".as_ptr()) as *const u8), ((b"hdd_sendactionframe\0".as_ptr()) as *const u8), payload_len);
            return ((22 as i32)).wrapping_neg();
        }
        if (((0 as u32)) != ((*(adapter)).device_mode)) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Unsupported in mode %s(%d)\0".as_ptr()) as *const u8), ((b"hdd_sendactionframe\0".as_ptr()) as *const u8), qdf_opmode_str((*(adapter)).device_mode), (*(adapter)).device_mode);
            return ((22 as i32)).wrapping_neg();
        }
        sta_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
        hdd_ctx = (*(adapter)).hdd_ctx;
        if (!(hdd_cm_is_vdev_associated((*(adapter)).deflink))) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Not associated\0".as_ptr()) as *const u8), ((b"hdd_sendactionframe\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (memcmp(((bssid) as *const core::ffi::c_void), (((((&raw mut (((*(sta_ctx)).conn_info).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: STA is not associated to this AP\0".as_ptr()) as *const u8), ((b"hdd_sendactionframe\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (chan).center_freq = freq;
        if ((((core::ptr::read_unaligned(((&raw mut (*(vendor)).category)) as *const u8)) as i32)) == ((127 as i32))) {
            if (!((qdf_mem_cmp((((((&raw mut (*(vendor)).Oui)) as *mut u8)) as *const core::ffi::c_void), (((((&raw const (oui))) as *const u8)) as *const core::ffi::c_void), (((3 as i32)) as u64))) != 0)) {
                if (freq) != 0 {
                    if ((freq) != (((*(sta_ctx)).conn_info).chan_freq)) {
                        qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: freq(%u) is different from operating freq(%u)\0".as_ptr()) as *const u8), ((b"hdd_sendactionframe\0".as_ptr()) as *const u8), freq, ((*(sta_ctx)).conn_info).chan_freq);
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit;
                    }
                    ucfg_cm_abort_roam_scan((*(hdd_ctx)).pdev, (*((*(adapter)).deflink)).vdev_id);
                } else {
                    (chan).center_freq = ((*(sta_ctx)).conn_info).chan_freq;
                }
            }
        }
        if (((chan).center_freq) == ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"Invalid freq : %d\0".as_ptr()) as *const u8), freq);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        frame_len = ((payload_len).wrapping_add((24 as i32)));
        frame = ((__qdf_mem_malloc(((frame_len) as u64), ((b"hdd_sendactionframe\0".as_ptr()) as *const u8), (((868 as i32)) as u32))) as *mut u8);
        if (!(!(frame).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        hdr = ((frame) as *mut ieee80211_hdr_3addr);
        core::ptr::write_unaligned(((&raw mut (*(hdr)).frame_control)) as *mut u16, (((208 as i32)) as u16));
        qdf_mem_copy((((((&raw mut (*(hdr)).addr1)) as *mut u8)) as *mut core::ffi::c_void), ((bssid) as *const core::ffi::c_void), (((6 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(hdr)).addr2)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(adapter)).mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (*(hdr)).addr3)) as *mut u8)) as *mut core::ffi::c_void), ((bssid) as *const core::ffi::c_void), (((6 as i32)) as u32));
        qdf_mem_copy((((hdr).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void), ((payload) as *const core::ffi::c_void), ((payload_len) as u32));
        (params).chan = (((&raw mut (chan))) as *mut ieee80211_channel);
        (params).offchan = ((0 as i32)) != 0;
        (params).wait = ((dwell_time) as u32);
        (params).buf = ((frame) as *const u8);
        (params).len = ((frame_len) as u64);
        (params).no_cck = ((1 as i32)) != 0;
        (params).dont_wait_for_ack = ((1 as i32)) != 0;
        ret = wlan_hdd_mgmt_tx((core::ptr::null_mut::<core::ffi::c_void>() as *mut wiphy), (((&raw mut (*(adapter)).wdev)) as *mut wireless_dev), (((&raw mut (params))) as *mut cfg80211_mgmt_tx_params), (((&raw mut (cookie))) as *mut u64));
        __qdf_mem_free(((frame) as *mut core::ffi::c_void));
    } // label: exit
    return ret;
    0 as i32
}

// source line 925
unsafe extern "C" fn hdd_parse_sendactionframe_v1(mut adapter: *mut hdd_adapter, mut command: *const u8) -> i32 {
    let mut freq: u32 = (0 as u32);
    let mut dwell_time: u8 = (0 as u8);
    let mut payload_len: u8 = (0 as u8);
    let mut payload: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut bssid: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut ret: i32 = 0 as i32;
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev((*((*(adapter)).deflink)).vdev);
    ret = hdd_parse_send_action_frame_v1_data(command, (((&raw mut (bssid))) as *mut u8), (((&raw mut (freq))) as *mut u32), (((&raw mut (dwell_time))) as *mut u8), (((&raw mut (payload))) as *mut *mut u8), (((&raw mut (payload_len))) as *mut u8), pdev);
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"Failed to parse send action frame data\0".as_ptr()) as *const u8));
    } else {
        ret = hdd_sendactionframe(adapter, (((((&raw mut (bssid))) as *mut u8)) as *const u8), freq, dwell_time, ((payload_len) as i32), ((payload) as *const u8));
        __qdf_mem_free(((payload) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 965
unsafe extern "C" fn hdd_parse_sendactionframe_v2(mut adapter: *mut hdd_adapter, mut command: *const u8, mut total_len: i32) -> i32 {
    let mut params: *mut android_wifi_af_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut android_wifi_af_params);
    let mut bssid: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut ret: i32 = 0 as i32;
    let mut len_wo_payload: i32 = (0 as i32);
    let mut freq: u32 = (0 as u32);
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev((*((*(adapter)).deflink)).vdev);
    { let __old = total_len; let __nv = __old.wrapping_sub((16 as i32)); total_len = __nv; __nv };
    len_wo_payload = (((32 as u64)) as i32);
    if ((total_len) <= (len_wo_payload)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid command len\0".as_ptr()) as *const u8), ((b"hdd_parse_sendactionframe_v2\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    params = (((command).wrapping_offset(((16 as i32)) as isize)) as *mut android_wifi_af_params);
    if (((((((*(params)).len) <= ((0 as i32)))) || ((((*(params)).len) > ((1040 as i32)))))) || ((((*(params)).len) > (((total_len).wrapping_sub(len_wo_payload)))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid payload length: %d\0".as_ptr()) as *const u8), ((b"hdd_parse_sendactionframe_v2\0".as_ptr()) as *const u8), (*(params)).len);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(mac_pton((((((&raw mut (*(params)).bssid)) as *mut u8)) as *const u8), (((((&raw mut (bssid))) as *mut [u8; 6])) as *mut u8)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MAC address parsing failed\0".as_ptr()) as *const u8), ((b"hdd_parse_sendactionframe_v2\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(params)).channel) < ((0 as i32)))) || ((((*(params)).channel) > ((173 as i32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid channel: %d\0".as_ptr()) as *const u8), ((b"hdd_parse_sendactionframe_v2\0".as_ptr()) as *const u8), (*(params)).channel);
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(params)).dwell_time) < ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid dwell_time: %d\0".as_ptr()) as *const u8), ((b"hdd_parse_sendactionframe_v2\0".as_ptr()) as *const u8), (*(params)).dwell_time);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(hdd_check_and_fill_freq((((*(params)).channel) as u32), (((&raw mut (freq))) as *mut u32), pdev))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid channel: %d\0".as_ptr()) as *const u8), ((b"hdd_parse_sendactionframe_v2\0".as_ptr()) as *const u8), (*(params)).channel);
        return ((22 as i32)).wrapping_neg();
    }
    ret = hdd_sendactionframe(adapter, (((((&raw mut (bssid))) as *mut u8)) as *const u8), freq, (((*(params)).dwell_time) as u8), (*(params)).len, (((((&raw mut (*(params)).data)) as *mut u8)) as *const u8));
    return ret;
}

// source line 1036
unsafe extern "C" fn hdd_parse_sendactionframe(mut adapter: *mut hdd_adapter, mut command: *const u8, mut total_len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if ((total_len) < ((34 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid command (total_len=%d)\0".as_ptr()) as *const u8), ((b"hdd_parse_sendactionframe\0".as_ptr()) as *const u8), total_len);
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(command).wrapping_offset(((33 as i32)) as isize))) != 0 {
        ret = hdd_parse_sendactionframe_v1(adapter, command);
    } else {
        ret = hdd_parse_sendactionframe_v2(adapter, command, total_len);
    }
    return ret;
}

// source line 1092
unsafe extern "C" fn hdd_parse_channellist(mut hdd_ctx: *mut hdd_context, mut command: *const u8, mut channel_freq_list: *mut u32, mut num_channels: *mut u8) -> i32 {
    let mut in_ptr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut temp_int: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut v: i32 = 0 as i32;
    let mut buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    '__lbl_cnt_mismatch: {
        in_ptr = command;
        j = (0 as i32);
        v = (0 as i32);
        in_ptr = ((strnchr(command, strlen(command), (32 as i32))) as *const u8);
        if (!(!(in_ptr).is_null())) {
            return ((22 as i32)).wrapping_neg();
        } else {
            if (((32 as i32)) != ((((*(in_ptr))) as i32))) {
                return ((22 as i32)).wrapping_neg();
            }
        }
        '__kf_loop_1: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
            { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
        }
        if (((0 as i32)) == ((((*(in_ptr))) as i32))) {
            return ((22 as i32)).wrapping_neg();
        }
        v = sscanf(in_ptr, ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
        if (((1 as i32)) != (v)) {
            return ((22 as i32)).wrapping_neg();
        }
        v = kstrtos32((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (temp_int))) as *mut i32));
        if ((((((v) < ((0 as i32)))) || (((temp_int) <= ((0 as i32)))))) || (((temp_int) > ((100 as i32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        (*(num_channels)) = ((temp_int) as u8);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Number of channels are: %d\0".as_ptr()) as *const u8), (((*(num_channels))) as i32));
        {
            j = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < ((((*(num_channels))) as i32)))) { break '__kf_loop_2; }
                in_ptr = ((strpbrk(in_ptr, ((b" \0".as_ptr()) as *const u8))) as *const u8);
                if (!(!(in_ptr).is_null())) {
                    if ((((j) != ((0 as i32)))) && ((((((*(num_channels))) as i32)) == (j)))) {
                        return (0 as i32);
                    } else {
                        break '__lbl_cnt_mismatch;
                    }
                }
                '__kf_loop_3: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
                    { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
                }
                if (((0 as i32)) == ((((*(in_ptr))) as i32))) {
                    if ((((j) != ((0 as i32)))) && ((((((*(num_channels))) as i32)) == (j)))) {
                        return (0 as i32);
                    } else {
                        break '__lbl_cnt_mismatch;
                    }
                }
                v = sscanf(in_ptr, ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
                if (((1 as i32)) != (v)) {
                    return ((22 as i32)).wrapping_neg();
                }
                v = kstrtos32((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (temp_int))) as *mut i32));
                if ((((((v) < ((0 as i32)))) || (((temp_int) <= ((0 as i32)))))) || (((temp_int) > ((173 as i32))))) {
                    return ((22 as i32)).wrapping_neg();
                }
                (*(channel_freq_list).wrapping_offset((j) as isize)) = wlan_reg_legacy_chan_to_freq((*(hdd_ctx)).pdev, ((temp_int) as u8));
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Channel %d added to preferred channel list\0".as_ptr()) as *const u8), (*(channel_freq_list).wrapping_offset((j) as isize)));
            }
        }
        return (0 as i32);
    } // label: cnt_mismatch
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Mismatch in ch cnt: %d and num of ch: %d\0".as_ptr()) as *const u8), (((*(num_channels))) as i32), j);
    (*(num_channels)) = (0 as u8);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1201
unsafe extern "C" fn hdd_parse_plm_cmd(mut command: *mut u8, mut req: *mut plm_req_params) -> u32 {
    let mut in_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut count: i32 = 0 as i32;
    let mut content: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    in_ptr = strnchr(((command) as *const u8), strlen(((command) as *const u8)), (32 as i32));
    if (!(!(in_ptr).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (((32 as i32)) != ((((*(in_ptr))) as i32))) {
        return (((16 as i32)) as u32);
    }
    '__kf_loop_1: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
        { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
    }
    ret = sscanf(((in_ptr) as *const u8), ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
    if (((1 as i32)) != (ret)) {
        return (((16 as i32)) as u32);
    }
    ret = kstrtos32((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (content))) as *mut i32));
    if ((ret) < ((0 as i32))) {
        return (((16 as i32)) as u32);
    }
    (*(req)).enable = (content) != 0;
    in_ptr = strpbrk(((in_ptr) as *const u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(in_ptr).is_null())) {
        return (((16 as i32)) as u32);
    }
    '__kf_loop_2: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
        { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
    }
    ret = sscanf(((in_ptr) as *const u8), ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
    if (((1 as i32)) != (ret)) {
        return (((16 as i32)) as u32);
    }
    ret = kstrtos32((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (content))) as *mut i32));
    if ((ret) < ((0 as i32))) {
        return (((16 as i32)) as u32);
    }
    (*(req)).diag_token = ((content) as u16);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"diag token %d\0".as_ptr()) as *const u8), (((*(req)).diag_token) as i32));
    in_ptr = strpbrk(((in_ptr) as *const u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(in_ptr).is_null())) {
        return (((16 as i32)) as u32);
    }
    '__kf_loop_3: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
        { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
    }
    ret = sscanf(((in_ptr) as *const u8), ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
    if (((1 as i32)) != (ret)) {
        return (((16 as i32)) as u32);
    }
    ret = kstrtos32((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (content))) as *mut i32));
    if ((ret) < ((0 as i32))) {
        return (((16 as i32)) as u32);
    }
    (*(req)).meas_token = ((content) as u16);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"meas token %d\0".as_ptr()) as *const u8), (((*(req)).meas_token) as i32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"PLM req %s\0".as_ptr()) as *const u8), (if ((((*(req)).enable) as i32)) != 0 { ((b"START\0".as_ptr()) as *mut u8) } else { ((b"STOP\0".as_ptr()) as *mut u8) }));
    if (*(req)).enable {
        in_ptr = strpbrk(((in_ptr) as *const u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(in_ptr).is_null())) {
            return (((16 as i32)) as u32);
        }
        '__kf_loop_4: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
            { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
        }
        ret = sscanf(((in_ptr) as *const u8), ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
        if (((1 as i32)) != (ret)) {
            return (((16 as i32)) as u32);
        }
        ret = kstrtos32((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (content))) as *mut i32));
        if ((ret) < ((0 as i32))) {
            return (((16 as i32)) as u32);
        }
        if ((content) < ((0 as i32))) {
            return (((16 as i32)) as u32);
        }
        (*(req)).num_bursts = ((content) as u16);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"num bursts %d\0".as_ptr()) as *const u8), (((*(req)).num_bursts) as i32));
        in_ptr = strpbrk(((in_ptr) as *const u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(in_ptr).is_null())) {
            return (((16 as i32)) as u32);
        }
        '__kf_loop_5: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
            { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
        }
        ret = sscanf(((in_ptr) as *const u8), ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
        if (((1 as i32)) != (ret)) {
            return (((16 as i32)) as u32);
        }
        ret = kstrtos32((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (content))) as *mut i32));
        if ((ret) < ((0 as i32))) {
            return (((16 as i32)) as u32);
        }
        if ((content) <= ((0 as i32))) {
            return (((16 as i32)) as u32);
        }
        (*(req)).burst_int = ((content) as u16);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"burst int %d\0".as_ptr()) as *const u8), (((*(req)).burst_int) as i32));
        in_ptr = strpbrk(((in_ptr) as *const u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(in_ptr).is_null())) {
            return (((16 as i32)) as u32);
        }
        '__kf_loop_6: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
            { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
        }
        ret = sscanf(((in_ptr) as *const u8), ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
        if (((1 as i32)) != (ret)) {
            return (((16 as i32)) as u32);
        }
        ret = kstrtos32((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (content))) as *mut i32));
        if ((ret) < ((0 as i32))) {
            return (((16 as i32)) as u32);
        }
        if ((content) <= ((0 as i32))) {
            return (((16 as i32)) as u32);
        }
        (*(req)).meas_duration = ((content) as u16);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"meas duration %d\0".as_ptr()) as *const u8), (((*(req)).meas_duration) as i32));
        in_ptr = strpbrk(((in_ptr) as *const u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(in_ptr).is_null())) {
            return (((16 as i32)) as u32);
        }
        '__kf_loop_7: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
            { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
        }
        ret = sscanf(((in_ptr) as *const u8), ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
        if (((1 as i32)) != (ret)) {
            return (((16 as i32)) as u32);
        }
        ret = kstrtos32((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (content))) as *mut i32));
        if ((ret) < ((0 as i32))) {
            return (((16 as i32)) as u32);
        }
        if ((content) <= ((0 as i32))) {
            return (((16 as i32)) as u32);
        }
        (*(req)).burst_len = ((content) as u8);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"burst len %d\0".as_ptr()) as *const u8), (((*(req)).burst_len) as i32));
        in_ptr = strpbrk(((in_ptr) as *const u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(in_ptr).is_null())) {
            return (((16 as i32)) as u32);
        }
        '__kf_loop_8: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
            { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
        }
        ret = sscanf(((in_ptr) as *const u8), ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
        if (((1 as i32)) != (ret)) {
            return (((16 as i32)) as u32);
        }
        ret = kstrtos32((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (content))) as *mut i32));
        if ((ret) < ((0 as i32))) {
            return (((16 as i32)) as u32);
        }
        if ((content) <= ((0 as i32))) {
            return (((16 as i32)) as u32);
        }
        (*(req)).desired_tx_pwr = ((content) as i8);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"desired tx pwr %d\0".as_ptr()) as *const u8), (((*(req)).desired_tx_pwr) as i32));
        {
            count = (0 as i32);
            let mut __kf_first_9: bool = true;
            '__kf_loop_9: loop {
                if __kf_first_9 { __kf_first_9 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((count) < ((6 as i32)))) { break '__kf_loop_9; }
                in_ptr = strpbrk(((in_ptr) as *const u8), ((b" \0".as_ptr()) as *const u8));
                if (!(!(in_ptr).is_null())) {
                    return (((16 as i32)) as u32);
                }
                '__kf_loop_10: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
                    { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
                }
                ret = sscanf(((in_ptr) as *const u8), ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
                if (((1 as i32)) != (ret)) {
                    return (((16 as i32)) as u32);
                }
                ret = kstrtos32((((((&raw mut (buf))) as *mut u8)) as *const u8), (((16 as i32)) as u32), (((&raw mut (content))) as *mut i32));
                if ((ret) < ((0 as i32))) {
                    return (((16 as i32)) as u32);
                }
                (*((((&raw mut ((*(req)).mac_addr).bytes)) as *mut u8)).wrapping_offset((count) as isize)) = ((content) as u8);
            }
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"MAC addr %pM\0".as_ptr()) as *const u8), (((&raw mut ((*(req)).mac_addr).bytes)) as *mut u8));
        in_ptr = strpbrk(((in_ptr) as *const u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(in_ptr).is_null())) {
            return (((16 as i32)) as u32);
        }
        '__kf_loop_11: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
            { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
        }
        ret = sscanf(((in_ptr) as *const u8), ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
        if (((1 as i32)) != (ret)) {
            return (((16 as i32)) as u32);
        }
        ret = kstrtos32((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (content))) as *mut i32));
        if ((ret) < ((0 as i32))) {
            return (((16 as i32)) as u32);
        }
        if ((content) < ((0 as i32))) {
            return (((16 as i32)) as u32);
        }
        content = (if ((content) < ((100 as i32))) { content } else { (100 as i32) });
        (*(req)).plm_num_ch = ((content) as u8);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"num ch: %d\0".as_ptr()) as *const u8), (((*(req)).plm_num_ch) as i32));
        {
            count = (0 as i32);
            let mut __kf_first_12: bool = true;
            '__kf_loop_12: loop {
                if __kf_first_12 { __kf_first_12 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((count) < ((((*(req)).plm_num_ch) as i32)))) { break '__kf_loop_12; }
                in_ptr = strpbrk(((in_ptr) as *const u8), ((b" \0".as_ptr()) as *const u8));
                if (!(!(in_ptr).is_null())) {
                    return (((16 as i32)) as u32);
                }
                '__kf_loop_13: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
                    { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
                }
                ret = sscanf(((in_ptr) as *const u8), ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
                if (((1 as i32)) != (ret)) {
                    return (((16 as i32)) as u32);
                }
                ret = kstrtos32((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (content))) as *mut i32));
                if ((((((ret) < ((0 as i32)))) || (((content) <= ((0 as i32)))))) || (((content) > ((173 as i32))))) {
                    return (((16 as i32)) as u32);
                }
                (*((((&raw mut (*(req)).plm_ch_freq_list)) as *mut u32)).wrapping_offset((count) as isize)) = cds_chan_to_freq(((content) as u8));
                __qdf_trace_noop((((51 as i32)) as u32), ((b" ch-freq- %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(req)).plm_ch_freq_list)) as *mut u32)).wrapping_offset((count) as isize)));
            }
        }
    }
    return (0 as u32);
}

// source line 1795
unsafe extern "C" fn hdd_parse_setmaxtxpower_command(mut command: *mut u8, mut tx_power: *mut i32) -> i32 {
    let mut in_ptr: *mut u8 = command;
    let mut temp_int: i32 = 0 as i32;
    let mut v: i32 = (0 as i32);
    (*(tx_power)) = (0 as i32);
    in_ptr = strnchr(((command) as *const u8), strlen(((command) as *const u8)), (32 as i32));
    if (!(!(in_ptr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    } else {
        if (((32 as i32)) != ((((*(in_ptr))) as i32))) {
            return ((22 as i32)).wrapping_neg();
        }
    }
    '__kf_loop_1: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
        { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
    }
    if (((0 as i32)) == ((((*(in_ptr))) as i32))) {
        return (0 as i32);
    }
    v = kstrtos32(((in_ptr) as *const u8), (((10 as i32)) as u32), (((&raw mut (temp_int))) as *mut i32));
    if ((((temp_int) < (((100 as i32)).wrapping_neg()))) || (((temp_int) > (((100 as i32)))))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(tx_power)) = temp_int;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"SETMAXTXPOWER: %d\0".as_ptr()) as *const u8), (*(tx_power)));
    return (0 as i32);
}

// source line 1831
unsafe extern "C" fn hdd_get_dwell_time_6g(mut psoc: *mut wlan_objmgr_psoc, mut command: *mut u8, mut extra: *mut u8, mut n: u8, mut len: *mut u8) -> i32 {
    let mut val: u32 = (0 as u32);
    let mut status: u32 = (((4 as i32)) as u32);
    if ((strncmp(((command) as *const u8), ((b"GETDWELLTIME 6G MAX\0".as_ptr()) as *const u8), (((19 as i32)) as u64))) == ((0 as i32))) {
        status = ucfg_scan_cfg_get_active_6g_dwelltime(psoc, (((&raw mut (val))) as *mut u32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"active 6g dwelltime:%d\0".as_ptr()) as *const u8), val);
        if (((0 as u32)) == (status)) {
            (*(len)) = ((scnprintf(extra, ((n) as u64), ((b"GETDWELLTIME 6G MAX %u\n\0".as_ptr()) as *const u8), val)) as u8);
        }
    } else {
        if ((strncmp(((command) as *const u8), ((b"GETDWELLTIME PASSIVE 6G MAX\0".as_ptr()) as *const u8), (((27 as i32)) as u64))) == ((0 as i32))) {
            status = ucfg_scan_cfg_get_passive_6g_dwelltime(psoc, (((&raw mut (val))) as *mut u32));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"passive 6g dwelltime:%d\0".as_ptr()) as *const u8), val);
            if (((0 as u32)) == (status)) {
                (*(len)) = ((scnprintf(extra, ((n) as u64), ((b"GETDWELLTIME PASSIVE 6G MAX %u\n\0".as_ptr()) as *const u8), val)) as u8);
            }
        }
    }
    return qdf_status_to_os_return(status);
}

// source line 1856
unsafe extern "C" fn hdd_set_dwell_time_6g(mut psoc: *mut wlan_objmgr_psoc, mut command: *mut u8) -> i32 {
    let mut value: *mut u8 = command;
    let mut temp: i32 = (0 as i32);
    let mut val: u32 = (0 as u32);
    let mut status: u32 = (((4 as i32)) as u32);
    if ((strncmp(((command) as *const u8), ((b"SETDWELLTIME 6G MAX\0".as_ptr()) as *const u8), (((19 as i32)) as u64))) == ((0 as i32))) {
        if (drv_cmd_validate(command, (19 as i32))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        value = (value).wrapping_offset(((20 as i32)) as isize);
        temp = kstrtou32(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (val))) as *mut u32));
        if (((temp) != 0) || ((!(((((val) >= ((0 as u32)))) && (((val) <= ((((10000 as i32)) as u32))))))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: argument passed for SETDWELLTIME 6G MAX is incorrect\0".as_ptr()) as *const u8), ((b"hdd_set_dwell_time_6g\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((14 as i32)).wrapping_neg();
        }
        status = ucfg_scan_cfg_set_active_6g_dwelltime(psoc, val);
    } else {
        if ((strncmp(((command) as *const u8), ((b"SETDWELLTIME PASSIVE 6G MAX\0".as_ptr()) as *const u8), (((27 as i32)) as u64))) == ((0 as i32))) {
            if (drv_cmd_validate(command, (27 as i32))) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            value = (value).wrapping_offset(((28 as i32)) as isize);
            temp = kstrtou32(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (val))) as *mut u32));
            if (((temp) != 0) || ((!(((((val) >= ((0 as u32)))) && (((val) <= ((((10000 as i32)) as u32))))))))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: argument passed for SETDWELLTIME PASSIVE 6G MAX is incorrect\0".as_ptr()) as *const u8), ((b"hdd_set_dwell_time_6g\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((14 as i32)).wrapping_neg();
            }
            status = ucfg_scan_cfg_set_passive_6g_dwelltime(psoc, val);
        }
    }
    return qdf_status_to_os_return(status);
}

// source line 1907
unsafe extern "C" fn hdd_get_dwell_time(mut psoc: *mut wlan_objmgr_psoc, mut command: *mut u8, mut extra: *mut u8, mut n: u8, mut len: *mut u8) -> i32 {
    let mut val: u32 = (0 as u32);
    if (((((((!(!(psoc).is_null()))) || ((!(!(command).is_null()))))) || ((!(!(extra).is_null()))))) || ((!(!(len).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: argument passed for GETDWELLTIME is incorrect\0".as_ptr()) as *const u8), ((b"hdd_get_dwell_time\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((strncmp(((command) as *const u8), ((b"GETDWELLTIME ACTIVE MAX\0".as_ptr()) as *const u8), (((23 as i32)) as u64))) == ((0 as i32))) {
        ucfg_scan_cfg_get_active_dwelltime(psoc, (((&raw mut (val))) as *mut u32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"active max dwelltime:%d\0".as_ptr()) as *const u8), val);
        (*(len)) = ((scnprintf(extra, ((n) as u64), ((b"GETDWELLTIME ACTIVE MAX %u\n\0".as_ptr()) as *const u8), val)) as u8);
        return (0 as i32);
    }
    if ((strncmp(((command) as *const u8), ((b"GETDWELLTIME PASSIVE MAX\0".as_ptr()) as *const u8), (((24 as i32)) as u64))) == ((0 as i32))) {
        ucfg_scan_cfg_get_passive_dwelltime(psoc, (((&raw mut (val))) as *mut u32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"passive dwelltime:%d\0".as_ptr()) as *const u8), val);
        (*(len)) = ((scnprintf(extra, ((n) as u64), ((b"GETDWELLTIME PASSIVE MAX %u\n\0".as_ptr()) as *const u8), val)) as u8);
        return (0 as i32);
    }
    if ((strncmp(((command) as *const u8), ((b"GETDWELLTIME 2G MAX\0".as_ptr()) as *const u8), (((19 as i32)) as u64))) == ((0 as i32))) {
        ucfg_scan_cfg_get_active_2g_dwelltime(psoc, (((&raw mut (val))) as *mut u32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"active 2g dwelltime:%d\0".as_ptr()) as *const u8), val);
        (*(len)) = ((scnprintf(extra, ((n) as u64), ((b"GETDWELLTIME 2G MAX %u\n\0".as_ptr()) as *const u8), val)) as u8);
        return (0 as i32);
    }
    if ((strncmp(((command) as *const u8), ((b"GETDWELLTIME\0".as_ptr()) as *const u8), (((12 as i32)) as u64))) == ((0 as i32))) {
        ucfg_scan_cfg_get_active_dwelltime(psoc, (((&raw mut (val))) as *mut u32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"active dwelltime:%d\0".as_ptr()) as *const u8), val);
        (*(len)) = ((scnprintf(extra, ((n) as u64), ((b"GETDWELLTIME %u\n\0".as_ptr()) as *const u8), val)) as u8);
        return (0 as i32);
    }
    return hdd_get_dwell_time_6g(psoc, command, extra, n, len);
}

// source line 1947
unsafe extern "C" fn hdd_set_dwell_time(mut psoc: *mut wlan_objmgr_psoc, mut command: *mut u8) -> i32 {
    let mut value: *mut u8 = command;
    let mut retval: i32 = (0 as i32);
    let mut temp: i32 = (0 as i32);
    let mut val: u32 = (0 as u32);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"hdd_set_dwell_time\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((strncmp(((command) as *const u8), ((b"SETDWELLTIME ACTIVE MAX\0".as_ptr()) as *const u8), (((23 as i32)) as u64))) == ((0 as i32))) {
        if (drv_cmd_validate(command, (23 as i32))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        value = (value).wrapping_offset(((24 as i32)) as isize);
        temp = kstrtou32(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (val))) as *mut u32));
        if (((temp) != 0) || ((!(((((val) >= ((0 as u32)))) && (((val) <= ((((10000 as i32)) as u32))))))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: argument passed for SETDWELLTIME ACTIVE MAX is incorrect\0".as_ptr()) as *const u8), ((b"hdd_set_dwell_time\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((14 as i32)).wrapping_neg();
        }
        ucfg_scan_cfg_set_active_dwelltime(psoc, val);
    } else {
        if ((strncmp(((command) as *const u8), ((b"SETDWELLTIME PASSIVE MAX\0".as_ptr()) as *const u8), (((24 as i32)) as u64))) == ((0 as i32))) {
            if (drv_cmd_validate(command, (24 as i32))) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            value = (value).wrapping_offset(((25 as i32)) as isize);
            temp = kstrtou32(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (val))) as *mut u32));
            if (((temp) != 0) || ((!(((((val) >= ((0 as u32)))) && (((val) <= ((((10000 as i32)) as u32))))))))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: argument passed for SETDWELLTIME PASSIVE MAX is incorrect\0".as_ptr()) as *const u8), ((b"hdd_set_dwell_time\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((14 as i32)).wrapping_neg();
            }
            ucfg_scan_cfg_set_passive_dwelltime(psoc, val);
        } else {
            if ((strncmp(((command) as *const u8), ((b"SETDWELLTIME 2G MAX\0".as_ptr()) as *const u8), (((19 as i32)) as u64))) == ((0 as i32))) {
                if (drv_cmd_validate(command, (19 as i32))) != 0 {
                    return ((22 as i32)).wrapping_neg();
                }
                value = (value).wrapping_offset(((20 as i32)) as isize);
                temp = kstrtou32(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (val))) as *mut u32));
                if (((temp) != 0) || ((!(((((val) >= ((0 as u32)))) && (((val) <= ((((10000 as i32)) as u32))))))))) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: argument passed for SETDWELLTIME 2G MAX is incorrect\0".as_ptr()) as *const u8), ((b"hdd_set_dwell_time\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    return ((14 as i32)).wrapping_neg();
                }
                ucfg_scan_cfg_set_active_2g_dwelltime(psoc, val);
            } else {
                if ((strncmp(((command) as *const u8), ((b"SETDWELLTIME\0".as_ptr()) as *const u8), (((12 as i32)) as u64))) == ((0 as i32))) {
                    if (drv_cmd_validate(command, (12 as i32))) != 0 {
                        return ((22 as i32)).wrapping_neg();
                    }
                    value = (value).wrapping_offset(((13 as i32)) as isize);
                    temp = kstrtou32(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (val))) as *mut u32));
                    if (((temp) != 0) || ((!(((((val) >= ((0 as u32)))) && (((val) <= ((((10000 as i32)) as u32))))))))) {
                        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: argument passed for SETDWELLTIME is incorrect\0".as_ptr()) as *const u8), ((b"hdd_set_dwell_time\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                        return ((14 as i32)).wrapping_neg();
                    }
                    ucfg_scan_cfg_set_active_dwelltime(psoc, val);
                } else {
                    retval = hdd_set_dwell_time_6g(psoc, command);
                }
            }
        }
    }
    return retval;
}

// source line 2027
unsafe extern "C" fn hdd_conc_set_dwell_time(mut adapter: *mut hdd_adapter, mut command: *mut u8) -> i32 {
    let mut value: *mut u8 = command;
    let mut val: i32 = (0 as i32);
    let mut temp: i32 = (0 as i32);
    let mut retval: i32 = (0 as i32);
    if ((strncmp(((command) as *const u8), ((b"CONCSETDWELLTIME ACTIVE MAX\0".as_ptr()) as *const u8), (((27 as i32)) as u64))) == ((0 as i32))) {
        if (drv_cmd_validate(command, (27 as i32))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid driver command\0".as_ptr()) as *const u8), ((b"hdd_conc_set_dwell_time\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        value = (value).wrapping_offset(((28 as i32)) as isize);
        temp = kstrtou32(((value) as *const u8), (((10 as i32)) as u32), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        if (((temp) != 0) || ((!(((((val) >= ((0 as i32)))) && (((val) <= ((10000 as i32))))))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CONC ACTIVE MAX value %d incorrect\0".as_ptr()) as *const u8), ((b"hdd_conc_set_dwell_time\0".as_ptr()) as *const u8), val);
            return ((14 as i32)).wrapping_neg();
        }
        ucfg_scan_cfg_set_conc_active_dwelltime((*((*(adapter)).hdd_ctx)).psoc, ((val) as u32));
    } else {
        if ((strncmp(((command) as *const u8), ((b"CONCSETDWELLTIME PASSIVE MAX\0".as_ptr()) as *const u8), (((28 as i32)) as u64))) == ((0 as i32))) {
            if (drv_cmd_validate(command, (28 as i32))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid driver command\0".as_ptr()) as *const u8), ((b"hdd_conc_set_dwell_time\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            value = (value).wrapping_offset(((29 as i32)) as isize);
            temp = kstrtou32(((value) as *const u8), (((10 as i32)) as u32), (((((&raw mut (val))) as *mut i32)) as *mut u32));
            if (((temp) != 0) || ((!(((((val) >= ((0 as i32)))) && (((val) <= ((10000 as i32))))))))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CONC PASSIVE MAX val %d incorrect\0".as_ptr()) as *const u8), ((b"hdd_conc_set_dwell_time\0".as_ptr()) as *const u8), val);
                return ((14 as i32)).wrapping_neg();
            }
            ucfg_scan_cfg_set_conc_passive_dwelltime((*((*(adapter)).hdd_ctx)).psoc, ((val) as u32));
        } else {
            retval = ((22 as i32)).wrapping_neg();
        }
    }
    return retval;
}

// source line 2071
unsafe extern "C" fn hdd_enable_unit_test_commands(mut adapter: *mut hdd_adapter, mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut bus_type: i32 = pld_get_bus_type((*(hdd_ctx)).parent_dev);
    let mut arg: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut status: u32 = 0 as u32;
    if ((((hdd_get_conparam()) == ((((5 as i32)) as u32)))) || (((hdd_get_conparam()) == ((((4 as i32)) as u32))))) {
        return ((1 as i32)).wrapping_neg();
    }
    if (((((*((*(adapter)).deflink)).vdev_id) as i32)) >= ((6 as i32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id\0".as_ptr()) as *const u8), ((b"hdd_enable_unit_test_commands\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    if ((bus_type) == ((0 as i32))) {
        (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((360 as i32)) as u32);
        (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u32);
        status = sme_send_unit_test_cmd((((*((*(adapter)).deflink)).vdev_id) as u32), (((72 as i32)) as u32), (((2 as i32)) as u32), (((&raw mut (arg))) as *mut u32));
        if ((status) != ((0 as u32))) {
            return qdf_status_to_os_return(status);
        }
        (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((361 as i32)) as u32);
        (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u32);
        status = sme_send_unit_test_cmd((((*((*(adapter)).deflink)).vdev_id) as u32), (((72 as i32)) as u32), (((2 as i32)) as u32), (((&raw mut (arg))) as *mut u32));
        if ((status) != ((0 as u32))) {
            return qdf_status_to_os_return(status);
        }
        (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((84 as i32)) as u32);
        (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u32);
        (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((1 as i32)) as u32);
        status = sme_send_unit_test_cmd((((*((*(adapter)).deflink)).vdev_id) as u32), (((72 as i32)) as u32), (((3 as i32)) as u32), (((&raw mut (arg))) as *mut u32));
        if ((status) != ((0 as u32))) {
            return qdf_status_to_os_return(status);
        }
        if (((*(hdd_ctx)).target_type) == ((((23 as i32)) as u32))) {
            (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((37 as i32)) as u32);
            (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((3000 as i32)) as u32);
            status = sme_send_unit_test_cmd((((*((*(adapter)).deflink)).vdev_id) as u32), (((73 as i32)) as u32), (((2 as i32)) as u32), (((&raw mut (arg))) as *mut u32));
            if ((status) != ((0 as u32))) {
                return qdf_status_to_os_return(status);
            }
        }
        if (((*(hdd_ctx)).target_type) == ((((27 as i32)) as u32))) {
            (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((44 as i32)) as u32);
            (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((3000 as i32)) as u32);
            status = sme_send_unit_test_cmd((((*((*(adapter)).deflink)).vdev_id) as u32), (((73 as i32)) as u32), (((2 as i32)) as u32), (((&raw mut (arg))) as *mut u32));
            if ((status) != ((0 as u32))) {
                return qdf_status_to_os_return(status);
            }
        }
    } else {
        if ((bus_type) == ((1 as i32))) {
            (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((7 as i32)) as u32);
            (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u32);
            status = sme_send_unit_test_cmd((((*((*(adapter)).deflink)).vdev_id) as u32), (((68 as i32)) as u32), (((2 as i32)) as u32), (((&raw mut (arg))) as *mut u32));
            if ((status) != ((0 as u32))) {
                return qdf_status_to_os_return(status);
            }
        } else {
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 2156
unsafe extern "C" fn hdd_disable_unit_test_commands(mut adapter: *mut hdd_adapter, mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut bus_type: i32 = pld_get_bus_type((*(hdd_ctx)).parent_dev);
    let mut arg: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut status: u32 = 0 as u32;
    if ((((hdd_get_conparam()) == ((((5 as i32)) as u32)))) || (((hdd_get_conparam()) == ((((4 as i32)) as u32))))) {
        return ((1 as i32)).wrapping_neg();
    }
    if (((((*((*(adapter)).deflink)).vdev_id) as i32)) >= ((6 as i32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id\0".as_ptr()) as *const u8), ((b"hdd_disable_unit_test_commands\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    if ((bus_type) == ((0 as i32))) {
        (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((360 as i32)) as u32);
        (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
        status = sme_send_unit_test_cmd((((*((*(adapter)).deflink)).vdev_id) as u32), (((72 as i32)) as u32), (((2 as i32)) as u32), (((&raw mut (arg))) as *mut u32));
        if ((status) != ((0 as u32))) {
            return qdf_status_to_os_return(status);
        }
        (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((361 as i32)) as u32);
        (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
        status = sme_send_unit_test_cmd((((*((*(adapter)).deflink)).vdev_id) as u32), (((72 as i32)) as u32), (((2 as i32)) as u32), (((&raw mut (arg))) as *mut u32));
        if ((status) != ((0 as u32))) {
            return qdf_status_to_os_return(status);
        }
        (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((44 as i32)) as u32);
        (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
        status = sme_send_unit_test_cmd((((*((*(adapter)).deflink)).vdev_id) as u32), (((73 as i32)) as u32), (((2 as i32)) as u32), (((&raw mut (arg))) as *mut u32));
        if ((status) != ((0 as u32))) {
            return qdf_status_to_os_return(status);
        }
        (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((84 as i32)) as u32);
        (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
        status = sme_send_unit_test_cmd((((*((*(adapter)).deflink)).vdev_id) as u32), (((73 as i32)) as u32), (((2 as i32)) as u32), (((&raw mut (arg))) as *mut u32));
        if ((status) != ((0 as u32))) {
            return qdf_status_to_os_return(status);
        }
    } else {
        if ((bus_type) == ((1 as i32))) {
            (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((7 as i32)) as u32);
            (*((((&raw mut (arg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
            status = sme_send_unit_test_cmd((((*((*(adapter)).deflink)).vdev_id) as u32), (((68 as i32)) as u32), (((2 as i32)) as u32), (((&raw mut (arg))) as *mut u32));
            if ((status) != ((0 as u32))) {
                return qdf_status_to_os_return(status);
            }
        } else {
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 2229
unsafe extern "C" fn hdd_get_link_status_cb(mut status: u8, mut context: *mut core::ffi::c_void) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut link_status_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut link_status_priv);
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"hdd_get_link_status_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut link_status_priv);
    (*(r#priv)).link_status = status;
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 2258
unsafe extern "C" fn wlan_hdd_get_link_status(mut adapter: *mut hdd_adapter) -> i32 {
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut link_status_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut link_status_priv);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((1u64)) as u32);
__init.timeout_ms = (((800 as i32)) as u32);
__init } };
    if (((((cds_is_driver_recovering()) as i32)) != 0) || ((((cds_is_driver_in_bad_state()) as i32)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Recovery in Progress. State: 0x%x Ignore!!!\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_link_status\0".as_ptr()) as *const u8), cds_get_driver_state());
        return (0 as i32);
    }
    if (((((0 as u32)) != ((*(adapter)).device_mode))) && ((((((2 as i32)) as u32)) != ((*(adapter)).device_mode)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Unsupported in mode %s(%d)\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_link_status\0".as_ptr()) as *const u8), qdf_opmode_str((*(adapter)).device_mode), (*(adapter)).device_mode);
        return (0 as i32);
    }
    sta_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
    if (!(hdd_cm_is_vdev_associated((*(adapter)).deflink))) {
        qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Not associated!\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_link_status\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_link_status\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    cookie = osif_request_cookie(request);
    status = sme_get_link_status((*((*(adapter)).hdd_ctx)).mac_handle, Some(hdd_get_link_status_cb), cookie, (*((*(adapter)).deflink)).vdev_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to retrieve link status\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_link_status\0".as_ptr()) as *const u8));
    } else {
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SME timed out while retrieving link status\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_link_status\0".as_ptr()) as *const u8));
        } else {
            r#priv = ((osif_request_priv(request)) as *mut link_status_priv);
            (*(adapter)).link_status = (*(r#priv)).link_status;
        }
    }
    osif_request_put(request);
    return (((*(adapter)).link_status) as i32);
}

// source line 2352
unsafe extern "C" fn hdd_parse_ese_beacon_req(mut pdev: *mut wlan_objmgr_pdev, mut command: *mut u8, mut req: *mut tagCsrEseBeaconReq) -> i32 {
    let mut in_ptr: *mut u8 = command;
    let mut input: u8 = (0 as u8);
    let mut temp_int: u32 = (0 as u32);
    let mut j: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut v: i32 = (0 as i32);
    let mut buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    in_ptr = strnchr(((command) as *const u8), strlen(((command) as *const u8)), (32 as i32));
    if (!(!(in_ptr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    } else {
        if (((32 as i32)) != ((((*(in_ptr))) as i32))) {
            return ((22 as i32)).wrapping_neg();
        }
    }
    '__kf_loop_1: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
        { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
    }
    if (((0 as i32)) == ((((*(in_ptr))) as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    v = sscanf(((in_ptr) as *const u8), ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
    if (((1 as i32)) != (v)) {
        return ((22 as i32)).wrapping_neg();
    }
    v = kstrtou8((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (input))) as *mut u8));
    if ((v) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    input = (((if ((((input) as i32)) < ((8 as i32))) { ((input) as i32) } else { (8 as i32) })) as u8);
    (*(req)).numBcnReqIe = input;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Number of Bcn Req Ie fields: %d\0".as_ptr()) as *const u8), (((*(req)).numBcnReqIe) as i32));
    {
        j = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((((*(req)).numBcnReqIe) as i32)))) { break '__kf_loop_2; }
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((4 as i32)))) { break '__kf_loop_3; }
                    in_ptr = strpbrk(((in_ptr) as *const u8), ((b" \0".as_ptr()) as *const u8));
                    if (!(!(in_ptr).is_null())) {
                        return ((22 as i32)).wrapping_neg();
                    }
                    '__kf_loop_4: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
                        { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
                    }
                    if (((0 as i32)) == ((((*(in_ptr))) as i32))) {
                        return ((22 as i32)).wrapping_neg();
                    }
                    v = sscanf(((in_ptr) as *const u8), ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
                    if (((1 as i32)) != (v)) {
                        return ((22 as i32)).wrapping_neg();
                    }
                    v = kstrtou32((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (temp_int))) as *mut u32));
                    if ((v) < ((0 as i32))) {
                        return ((22 as i32)).wrapping_neg();
                    }
                    match ((i) as i128) {
                        0 => '__kf_sw_5: {
                            if (!((temp_int) != 0)) {
                                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Measurement Token: %u\0".as_ptr()) as *const u8), ((b"hdd_parse_ese_beacon_req\0".as_ptr()) as *const u8), temp_int);
                                return ((22 as i32)).wrapping_neg();
                            }
                            ((*((((&raw mut (*(req)).bcnReq)) as *mut tagCsrEseBeaconReqParams)).wrapping_offset((j) as isize))).measurementToken = ((temp_int) as u16);
                            break '__kf_sw_5;
                        },
                        1 => '__kf_sw_5: {
                            if (((!((temp_int) != 0))) || (((temp_int) > ((((173 as i32)) as u32))))) {
                                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Channel Number: %u\0".as_ptr()) as *const u8), ((b"hdd_parse_ese_beacon_req\0".as_ptr()) as *const u8), temp_int);
                                return ((22 as i32)).wrapping_neg();
                            }
                            ((*((((&raw mut (*(req)).bcnReq)) as *mut tagCsrEseBeaconReqParams)).wrapping_offset((j) as isize))).ch_freq = wlan_reg_legacy_chan_to_freq(pdev, ((temp_int) as u8));
                            break '__kf_sw_5;
                        },
                        2 => '__kf_sw_5: {
                            if ((((temp_int) < ((0 as u32)))) || (((temp_int) > ((((2 as i32)) as u32))))) {
                                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Scan Mode: %u Expected{0|1|2}\0".as_ptr()) as *const u8), ((b"hdd_parse_ese_beacon_req\0".as_ptr()) as *const u8), temp_int);
                                return ((22 as i32)).wrapping_neg();
                            }
                            ((*((((&raw mut (*(req)).bcnReq)) as *mut tagCsrEseBeaconReqParams)).wrapping_offset((j) as isize))).scanMode = ((temp_int) as u8);
                            break '__kf_sw_5;
                        },
                        3 => '__kf_sw_5: {
                            if (((((!((temp_int) != 0))) && (((((((*((((&raw mut (*(req)).bcnReq)) as *mut tagCsrEseBeaconReqParams)).wrapping_offset((j) as isize))).scanMode) as i32)) != ((2 as i32)))))) || (((((((*((((&raw mut (*(req)).bcnReq)) as *mut tagCsrEseBeaconReqParams)).wrapping_offset((j) as isize))).scanMode) as i32)) == ((2 as i32))))) {
                                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Measurement Duration: %u\0".as_ptr()) as *const u8), ((b"hdd_parse_ese_beacon_req\0".as_ptr()) as *const u8), temp_int);
                                return ((22 as i32)).wrapping_neg();
                            }
                            ((*((((&raw mut (*(req)).bcnReq)) as *mut tagCsrEseBeaconReqParams)).wrapping_offset((j) as isize))).measurementDuration = ((temp_int) as u16);
                            break '__kf_sw_5;
                        },
                        _ => {}
                    }
                }
            }
        }
    }
    {
        j = (0 as i32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((((*(req)).numBcnReqIe) as i32)))) { break '__kf_loop_6; }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Index: %d Measurement Token: %u ch_freq: %u Scan Mode: %u Measurement Duration: %u\0".as_ptr()) as *const u8), j, ((((*((((&raw mut (*(req)).bcnReq)) as *mut tagCsrEseBeaconReqParams)).wrapping_offset((j) as isize))).measurementToken) as i32), ((*((((&raw mut (*(req)).bcnReq)) as *mut tagCsrEseBeaconReqParams)).wrapping_offset((j) as isize))).ch_freq, ((((*((((&raw mut (*(req)).bcnReq)) as *mut tagCsrEseBeaconReqParams)).wrapping_offset((j) as isize))).scanMode) as i32), ((((*((((&raw mut (*(req)).bcnReq)) as *mut tagCsrEseBeaconReqParams)).wrapping_offset((j) as isize))).measurementDuration) as i32));
        }
    }
    return (0 as i32);
}

// source line 2494
unsafe extern "C" fn hdd_parse_get_cckm_ie(mut command: *mut u8, mut cckm_ie: *mut *mut u8, mut cckm_ie_len: *mut u8) -> i32 {
    let mut in_ptr: *mut u8 = command;
    let mut end_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut j: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut temp_u8: u8 = (0 as u8);
    in_ptr = strnchr(((command) as *const u8), strlen(((command) as *const u8)), (32 as i32));
    if (!(!(in_ptr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    } else {
        if (((32 as i32)) != ((((*(in_ptr))) as i32))) {
            return ((22 as i32)).wrapping_neg();
        }
    }
    '__kf_loop_1: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
        { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
    }
    if (((0 as i32)) == ((((*(in_ptr))) as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    end_ptr = in_ptr;
    '__kf_loop_2: while (((0 as i32)) != ((((*(end_ptr))) as i32))) {
        { let __old = end_ptr; let __nv = (__old).wrapping_offset(1); end_ptr = __nv; __old };
        { let __lp = (cckm_ie_len) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    }
    if (((((*(cckm_ie_len))) as i32)) <= ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(cckm_ie)) = ((__qdf_mem_malloc((({ let __a: i32 = (((((*(cckm_ie_len))) as i32)).wrapping_add((1 as i32))); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64), ((b"hdd_parse_get_cckm_ie\0".as_ptr()) as *const u8), (((2534 as i32)) as u32))) as *mut u8);
    if (!(!((*(cckm_ie))).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = __old.wrapping_add((2 as i32)); j = __nv; __nv }; }
            if !(((j) < ((((*(cckm_ie_len))) as i32)))) { break '__kf_loop_3; }
            temp_u8 = ((((((hex_to_bin((*(in_ptr).wrapping_offset((j) as isize)))) << (((4 as i32)) as u32))) | (hex_to_bin((*(in_ptr).wrapping_offset((((j).wrapping_add((1 as i32)))) as isize)))))) as u8);
            (*((*(cckm_ie))).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = temp_u8;
        }
    }
    (*(cckm_ie_len)) = ((i) as u8);
    return (0 as i32);
}

// source line 2554
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_set_mc_rate(mut link_info: *mut wlan_hdd_link_info, mut target_rate: i32) -> i32 {
    let mut rate_update: sSirRateUpdateInd = { let mut __init: sSirRateUpdateInd = core::mem::zeroed();
__init.nss = (0 as u8);
__init };
    let mut status: u32 = 0 as u32;
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut bval: bool = ((0 as i32)) != 0;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mc_rate\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((1 as i32)) as u32)) != ((*(adapter)).device_mode))) && ((((0 as u32)) != ((*(adapter)).device_mode)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received SETMCRATE cmd in invalid mode %s(%d)\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mc_rate\0".as_ptr()) as *const u8), qdf_opmode_str((*(adapter)).device_mode), (*(adapter)).device_mode);
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SETMCRATE cmd is allowed only in STA or SOFTAP mode\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mc_rate\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = ucfg_mlme_get_vht_enable2x2((*(hdd_ctx)).psoc, (((&raw mut (bval))) as *mut bool));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get vht_enable2x2\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mc_rate\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (rate_update).nss = (((if ((((bval) as i32)) == ((0 as i32))) { (0 as i32) } else { (1 as i32) })) as u8);
    (rate_update).dev_mode = (*(adapter)).device_mode;
    (rate_update).mcastDataRate24GHz = ((target_rate) as u32);
    (rate_update).mcastDataRate24GHzTxFlag = (((1 as i32)) as u32);
    (rate_update).mcastDataRate5GHz = ((target_rate) as u32);
    (rate_update).bcastDataRate = ((1 as i32)).wrapping_neg();
    qdf_copy_macaddr((((&raw mut (rate_update).bssid)) as *mut qdf_mac_addr), (((((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"MC Target rate %d, mac = %pM, dev_mode %s(%d)\0".as_ptr()) as *const u8), (rate_update).mcastDataRate24GHz, (((&raw mut ((rate_update).bssid).bytes)) as *mut u8), qdf_opmode_str((*(adapter)).device_mode), (*(adapter)).device_mode);
    status = sme_send_rate_update_ind((*(hdd_ctx)).mac_handle, (((&raw mut (rate_update))) as *mut sSirRateUpdateInd));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SETMCRATE failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mc_rate\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2600
unsafe extern "C" fn drv_cmd_p2p_dev_addr(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut addr: *mut qdf_mac_addr = (((&raw mut (*(hdd_ctx)).p2p_device_address)) as *mut qdf_mac_addr);
    let mut user_size: u64 = { let mut __UNIQUE_ID_x__1204: u64 = (6u64);
let mut __UNIQUE_ID_y__1205: u64 = (((*(priv_data)).total_len) as u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1204) < (__UNIQUE_ID_y__1205)) { __UNIQUE_ID_x__1204 } else { __UNIQUE_ID_y__1205 }) };
    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((3 as i32)) as u16), (*(link_info)).vdev_id, (((((((((((((*(((((&raw mut (*(addr)).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((((&raw mut (*(addr)).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((((&raw mut (*(addr)).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((((&raw mut (*(addr)).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)))) as i32)))) as u32));
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (*(addr)).bytes)) as *mut u8)) as *const core::ffi::c_void), user_size)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_p2p_dev_addr\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2640
unsafe extern "C" fn drv_cmd_p2p_set_noa(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    return hdd_set_p2p_noa((*((*(link_info)).adapter)).dev, command);
}

// source line 2662
unsafe extern "C" fn drv_cmd_p2p_set_ps(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    return hdd_set_p2p_opps((*((*(link_info)).adapter)).dev, command);
}

// source line 2671
unsafe extern "C" fn drv_cmd_set_band(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut err: i32 = 0 as i32;
    let mut band: u8 = 0 as u8;
    let mut band_bitmap: u32 = 0 as u32;
    err = kstrtou8(((((command).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize)) as *const u8), (((10 as i32)) as u32), (((&raw mut (band))) as *mut u8));
    if (err) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error %d parsing userspace band parameter\0".as_ptr()) as *const u8), ((b"drv_cmd_set_band\0".as_ptr()) as *const u8), err);
        return err;
    }
    band_bitmap = hdd_reg_legacy_setband_to_reg_wifi_band_bitmap(band);
    return hdd_reg_set_band((*((*(link_info)).adapter)).dev, band_bitmap);
}

// source line 2696
unsafe extern "C" fn drv_cmd_set_wmmps(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    return hdd_wmmps_helper((*(link_info)).adapter, command);
}

// source line 2717
unsafe extern "C" fn drv_cmd_get_wifi6e_channels(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut power_type: u8 = 0 as u8;
    let mut extra: [u8; 512] = core::mem::zeroed::<[u8; 512]>();
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut copied_length: i32 = 0 as i32;
    let mut state: u32 = 0 as u32;
    let mut chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut max_buf_len: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    '__lbl_free: {
        extra = { let mut __init: [u8; 512] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        copied_length = (0 as i32);
        max_buf_len = (((if (((*(priv_data)).total_len) < ((512 as i32))) { (*(priv_data)).total_len } else { (512 as i32) })) as u64);
        if (__wlan_hdd_validate_context(hdd_ctx, ((b"drv_cmd_get_wifi6e_channels\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        ret = kstrtou8(((((command).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize)) as *const u8), (((10 as i32)) as u32), (((&raw mut (power_type))) as *mut u8));
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error %d parsing userspace 6 GHz power type parameter\0".as_ptr()) as *const u8), ((b"drv_cmd_get_wifi6e_channels\0".as_ptr()) as *const u8), ret);
            return ((22 as i32)).wrapping_neg();
        }
        match ((((power_type) as i32)) as i128) {
            0 => '__kf_sw_1: {
                power_type = (((4 as i32)) as u8);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                power_type = (((6 as i32)) as u8);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                power_type = (((5 as i32)) as u8);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: The power type : %u, is incorrect\0".as_ptr()) as *const u8), ((b"drv_cmd_get_wifi6e_channels\0".as_ptr()) as *const u8), ((power_type) as i32));
                return ((22 as i32)).wrapping_neg();
            },
        }
        chan_list = ((__qdf_mem_malloc((3672 as u64), ((b"drv_cmd_get_wifi6e_channels\0".as_ptr()) as *const u8), (((2757 as i32)) as u32))) as *mut regulatory_channel);
        if (!(!(chan_list).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        status = wlan_reg_get_pwrmode_chan_list((*(hdd_ctx)).pdev, chan_list, ((power_type) as i32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get wifi6e channel list for given power type %u\0".as_ptr()) as *const u8), ((b"drv_cmd_get_wifi6e_channels\0".as_ptr()) as *const u8), ((power_type) as i32));
            ret = qdf_status_to_os_return(status);
            break '__lbl_free;
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) < ((60 as i32)))) && (((((copied_length) as u64)) < (((max_buf_len).wrapping_sub((((1 as i32)) as u64)))))))) { break '__kf_loop_2; }
                state = ((*(chan_list).wrapping_offset((((i).wrapping_add((42 as i32)))) as isize))).state;
                if ((((state) == ((((4 as i32)) as u32)))) || (((state) == ((0 as u32))))) {
                    continue '__kf_loop_2;
                }
                { let __old = copied_length; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (extra))) as *mut u8)).wrapping_offset((copied_length) as isize), ((max_buf_len).wrapping_sub(((copied_length) as u64))), ((b"%u \0".as_ptr()) as *const u8), ((((*(chan_list).wrapping_offset((((i).wrapping_add((42 as i32)))) as isize))).chan_num) as i32))); copied_length = __nv; __nv };
            }
        }
        if ((copied_length) == ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No Channel List found for given power type %u\0".as_ptr()) as *const u8), ((b"drv_cmd_get_wifi6e_channels\0".as_ptr()) as *const u8), ((power_type) as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_free;
        }
        if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 512])) as *const core::ffi::c_void), ((((copied_length).wrapping_add((1 as i32)))) as u64))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_wifi6e_channels\0".as_ptr()) as *const u8));
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_free;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Power type = %u, Data = %s\0".as_ptr()) as *const u8), ((power_type) as i32), (((&raw mut (extra))) as *mut u8));
    } // label: free
    __qdf_mem_free(((chan_list) as *mut core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2801
#[inline(always)]
unsafe extern "C" fn __drv_cmd_country(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut __loc_country_code: *mut u8 = strnchr(((command) as *const u8), strlen(((command) as *const u8)), (32 as i32));
    if (!(!(__loc_country_code).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(__loc_country_code))) as i32)) != ((32 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    { let __old = __loc_country_code; let __nv = (__old).wrapping_offset(1); __loc_country_code = __nv; __old };
    '__kf_loop_1: while (((((((*(__loc_country_code))) as i32)) == ((32 as i32)))) && ((((((*(__loc_country_code))) as i32)) != ((0 as i32))))) {
        { let __old = __loc_country_code; let __nv = (__old).wrapping_offset(1); __loc_country_code = __nv; __old };
    }
    if (((((((*(__loc_country_code))) as i32)) == ((0 as i32)))) || ((((((*((__loc_country_code).wrapping_offset(((1 as i32)) as isize)))) as i32)) == ((0 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    return hdd_reg_set_country(hdd_ctx, __loc_country_code);
}

// source line 2832
#[inline(always)]
unsafe extern "C" fn drv_cmd_country(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"drv_cmd_country\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __drv_cmd_country(link_info, hdd_ctx, command, command_len, priv_data);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"drv_cmd_country\0".as_ptr()) as *const u8));
    return errno;
}

// source line 2862
unsafe extern "C" fn drv_cmd_get_country(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut buf: [u8; 20] = { let mut __init: [u8; 20] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut cc: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ret: i32 = (0 as i32);
    let mut len: i32 = 0 as i32;
    qdf_mem_copy((((((&raw mut (cc))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(hdd_ctx)).reg).alpha2)) as *mut u8)) as *const core::ffi::c_void), (((2 as i32)) as u32));
    (*((((&raw mut (cc))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
    len = scnprintf((((&raw mut (buf))) as *mut u8), (20u64), ((b"%s %s\0".as_ptr()) as *const u8), ((b"GETCOUNTRYREV\0".as_ptr()) as *mut u8), (((&raw mut (cc))) as *mut u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"buf = %s\0".as_ptr()) as *const u8), (((&raw mut (buf))) as *mut u8));
    len = (if (((*(priv_data)).total_len) < (((len).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((len).wrapping_add((1 as i32))) });
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_country\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 2886
unsafe extern "C" fn drv_cmd_set_roam_trigger(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rssi: i8 = 0 as i8;
    let mut lookup_threshold: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut __x: i8 = 0 as i8;
    '__lbl_exit: {
        value = command;
        rssi = (0 as i8);
        lookup_threshold = ((((76 as i32)).wrapping_neg()) as u8);
        status = (0 as u32);
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtos8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (rssi))) as *mut i8));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed Input value may be out of range[%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_roam_trigger\0".as_ptr()) as *const u8), ((100 as i32)).wrapping_neg(), ((50 as i32)).wrapping_neg());
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (!(((((((rssi) as i32)) >= (((100 as i32)).wrapping_neg()))) && (((((rssi) as i32)) <= (((50 as i32)).wrapping_neg())))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Neighbor lookup threshold value %d is out of range (Min: %d Max: %d)\0".as_ptr()) as *const u8), ((b"drv_cmd_set_roam_trigger\0".as_ptr()) as *const u8), ((lookup_threshold) as i32), ((100 as i32)).wrapping_neg(), ((50 as i32)).wrapping_neg());
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        lookup_threshold = (({ let mut __x: i8 = rssi;
(if ((((__x) as i32)) < ((0 as i32))) { (((__x) as i32)).wrapping_neg() } else { ((__x) as i32) }) }) as u8);
        qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((5 as i32)) as u16), (*(link_info)).vdev_id, ((lookup_threshold) as u32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Set Roam trigger: Neighbor lookup threshold = %d\0".as_ptr()) as *const u8), ((lookup_threshold) as i32));
        status = sme_set_neighbor_lookup_rssi_threshold((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, lookup_threshold);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set roam trigger, try again\0".as_ptr()) as *const u8), ((b"drv_cmd_set_roam_trigger\0".as_ptr()) as *const u8));
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 2949
unsafe extern "C" fn drv_cmd_get_roam_trigger(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut next_rssi_threshold: u8 = 0 as u8;
    let mut rssi: i32 = 0 as i32;
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = (0 as u8);
    let mut status: u32 = ucfg_cm_get_neighbor_lookup_rssi_threshold((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, (((&raw mut (next_rssi_threshold))) as *mut u8));
    if (((0 as u32)) != (status)) {
        return qdf_status_to_os_return(status);
    }
    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((6 as i32)) as u16), (*(link_info)).vdev_id, ((next_rssi_threshold) as u32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev_id: %u, NEXT_RSSI_THRESHOLD: %u\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), ((next_rssi_threshold) as i32));
    rssi = ((((1 as i32)).wrapping_neg()).wrapping_mul(((next_rssi_threshold) as i32)));
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), command, rssi)) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_roam_trigger\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 2988
unsafe extern "C" fn drv_cmd_set_roam_scan_period(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut roam_scan_period: u8 = 0 as u8;
    let mut empty_scan_refresh_period: u16 = 0 as u16;
    let mut flag: bool = false;
    let mut val: bool = false;
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        roam_scan_period = (0 as u8);
        flag = ((0 as i32)) != 0;
        val = ((0 as i32)) != 0;
        ucfg_mlme_get_connection_roaming_ini_present((*(hdd_ctx)).psoc, (((&raw mut (val))) as *mut bool));
        if val {
            flag = ((1 as i32)) != 0;
            empty_scan_refresh_period = (((10000 as i32)) as u16);
        } else {
            empty_scan_refresh_period = (0 as u16);
        }
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (roam_scan_period))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            if flag {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed Input value may be out of range[%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_roam_scan_period\0".as_ptr()) as *const u8), (0 as i32), (20 as i32));
            } else {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed Input value may be out of range[%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_roam_scan_period\0".as_ptr()) as *const u8), (0 as i32), (60 as i32));
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (!(ucfg_mlme_validate_scan_period((*(hdd_ctx)).psoc, ((((((roam_scan_period) as i32)).wrapping_mul((1000 as i32)))) as u32)))) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((7 as i32)) as u16), (*(link_info)).vdev_id, ((roam_scan_period) as u32));
        empty_scan_refresh_period = ((((((roam_scan_period) as i32)).wrapping_mul((1000 as i32)))) as u16);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to Set roam scan period (Empty Scan refresh period) = %d\0".as_ptr()) as *const u8), ((roam_scan_period) as i32));
        sme_update_empty_scan_refresh_period((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, empty_scan_refresh_period);
    } // label: exit
    return ret;
    0 as i32
}

// source line 3057
unsafe extern "C" fn drv_cmd_get_roam_scan_period(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut empty_scan_refresh_period: u16 = 0 as u16;
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = 0 as u8;
    let mut status: u32 = ucfg_cm_get_empty_scan_refresh_period((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, (((&raw mut (empty_scan_refresh_period))) as *mut u16));
    if (((0 as u32)) != (status)) {
        return qdf_status_to_os_return(status);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev_id: %u, empty_scan_refresh_period: %u\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), ((empty_scan_refresh_period) as i32));
    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((8 as i32)) as u16), (*(link_info)).vdev_id, ((empty_scan_refresh_period) as u32));
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), ((b"GETROAMSCANPERIOD\0".as_ptr()) as *mut u8), { let __a: i32 = ((empty_scan_refresh_period) as i32); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_roam_scan_period\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 3098
unsafe extern "C" fn drv_cmd_set_roam_scan_refresh_period(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut roam_scan_refresh_period: u8 = 0 as u8;
    let mut neighbor_scan_refresh_period: u16 = 0 as u16;
    '__lbl_exit: {
        value = command;
        roam_scan_refresh_period = (0 as u8);
        neighbor_scan_refresh_period = (((20000 as i32)) as u16);
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (roam_scan_refresh_period))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed Input value may be out of range[%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_roam_scan_refresh_period\0".as_ptr()) as *const u8), (1 as i32), (60 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (!(((((((roam_scan_refresh_period) as i32)) >= ((1000 as i32)))) && (((((roam_scan_refresh_period) as i32)) <= ((60000 as i32))))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Neighbor scan results refresh period value %d is out of range (Min: %d Max: %d)\0".as_ptr()) as *const u8), ((b"drv_cmd_set_roam_scan_refresh_period\0".as_ptr()) as *const u8), ((roam_scan_refresh_period) as i32), (1 as i32), (60 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        neighbor_scan_refresh_period = ((((((roam_scan_refresh_period) as i32)).wrapping_mul((1000 as i32)))) as u16);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to Set roam scan refresh period (Scan refresh period) = %d\0".as_ptr()) as *const u8), ((neighbor_scan_refresh_period) as i32));
        sme_set_neighbor_scan_refresh_period((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, neighbor_scan_refresh_period);
    } // label: exit
    return ret;
    0 as i32
}

// source line 3154
unsafe extern "C" fn drv_cmd_get_roam_scan_refresh_period(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut value: u16 = (0 as u16);
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = 0 as u8;
    ucfg_cm_get_neighbor_scan_refresh_period((*(hdd_ctx)).psoc, (((&raw mut (value))) as *mut u16));
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), ((b"GETROAMSCANREFRESHPERIOD\0".as_ptr()) as *mut u8), { let __a: i32 = ((value) as i32); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_roam_scan_refresh_period\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 3178
unsafe extern "C" fn drv_cmd_set_roam_mode(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut roam_mode: u8 = 0 as u8;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_exit: {
        value = command;
        roam_mode = (((1 as i32)) as u8);
        value = ((value).wrapping_offset(((11 as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (roam_mode))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed range [%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_roam_mode\0".as_ptr()) as *const u8), (0 as i32), (1 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to Set Roam Mode = %d\0".as_ptr()) as *const u8), ((roam_mode) as i32));
        if sme_roaming_in_progress((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Roaming in progress for vdev %d\0".as_ptr()) as *const u8), ((b"drv_cmd_set_roam_mode\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((11 as i32)).wrapping_neg();
        }
        if (roam_mode) != 0 {
            roam_mode = (0 as u8);
        } else {
            roam_mode = (((1 as i32)) as u8);
        }
        mac_handle = (*(hdd_ctx)).mac_handle;
        if (roam_mode) != 0 {
            ucfg_mlme_set_roam_scan_offload_enabled((*(hdd_ctx)).psoc, (roam_mode) != 0);
            sme_update_is_fast_roam_ini_feature_enabled(mac_handle, (*(link_info)).vdev_id, (roam_mode) != 0);
        } else {
            sme_update_is_fast_roam_ini_feature_enabled(mac_handle, (*(link_info)).vdev_id, (roam_mode) != 0);
            ucfg_mlme_set_roam_scan_offload_enabled((*(hdd_ctx)).psoc, (roam_mode) != 0);
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 3250
unsafe extern "C" fn hdd_enable_active_apf_mode(mut link_info: *mut wlan_hdd_link_info) {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    sme_enable_active_apf_mode_ind((*(hdd_ctx)).mac_handle, (((*(adapter)).device_mode) as u8), (((&raw mut ((*(adapter)).mac_addr).bytes)) as *mut u8), (*(link_info)).vdev_id);
}

// source line 3259
unsafe extern "C" fn hdd_disable_active_apf_mode(mut link_info: *mut wlan_hdd_link_info) {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    sme_disable_active_apf_mode_ind((*(hdd_ctx)).mac_handle, (((*(adapter)).device_mode) as u8), (((&raw mut ((*(adapter)).mac_addr).bytes)) as *mut u8), (*(link_info)).vdev_id);
}

// source line 3279
unsafe extern "C" fn drv_cmd_set_suspend_mode(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut errno: i32 = 0 as i32;
    let mut value: *mut u8 = command;
    let mut status: u32 = 0 as u32;
    let mut idle_monitor: u8 = 0 as u8;
    if (((0 as u32)) != ((*(adapter)).device_mode)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Non-STA interface\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    value = ((value).wrapping_offset(((14 as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
    errno = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (idle_monitor))) as *mut u8));
    if ((errno) < ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Range validation failed\0".as_ptr()) as *const u8), ((b"drv_cmd_set_suspend_mode\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"idle_monitor:%d, configure apf per screen state = %d\0".as_ptr()) as *const u8), ((idle_monitor) as i32), ((ucfg_pmo_is_configure_apf_per_screen_state((*(hdd_ctx)).psoc)) as i32));
    if ucfg_pmo_is_configure_apf_per_screen_state((*(hdd_ctx)).psoc) {
        if ((((idle_monitor) as i32)) == ((0 as i32))) {
            hdd_disable_active_apf_mode(link_info);
        } else {
            if ((((idle_monitor) as i32)) == ((1 as i32))) {
                hdd_enable_active_apf_mode(link_info);
            }
        }
    }
    status = ucfg_pmo_tgt_psoc_send_idle_roam_suspend_mode((*(hdd_ctx)).psoc, idle_monitor);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Send suspend mode to fw failed\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 3329
unsafe extern "C" fn drv_cmd_get_roam_mode(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut roam_mode: bool = ucfg_cm_get_is_lfr_feature_enabled((*(hdd_ctx)).psoc);
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = 0 as u8;
    if roam_mode {
        roam_mode = ((0 as i32)) != 0;
    } else {
        roam_mode = ((1 as i32)) != 0;
    }
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), command, ((roam_mode) as i32))) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_roam_mode\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 3358
unsafe extern "C" fn drv_cmd_set_roam_delta(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut roam_rssi_diff: u8 = 0 as u8;
    '__lbl_exit: {
        value = command;
        roam_rssi_diff = (((5 as i32)) as u8);
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (roam_rssi_diff))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed range [%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_roam_delta\0".as_ptr()) as *const u8), (0 as i32), (100 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (!(((((((roam_rssi_diff) as i32)) >= ((0 as i32)))) && (((((roam_rssi_diff) as i32)) <= ((100 as i32))))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Roam rssi diff value %d is out of range (Min: %d Max: %d)\0".as_ptr()) as *const u8), ((b"drv_cmd_set_roam_delta\0".as_ptr()) as *const u8), ((roam_rssi_diff) as i32), (0 as i32), (100 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to Set roam rssi diff = %d\0".as_ptr()) as *const u8), ((roam_rssi_diff) as i32));
        sme_update_roam_rssi_diff((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, roam_rssi_diff);
    } // label: exit
    return ret;
    0 as i32
}

// source line 3405
unsafe extern "C" fn drv_cmd_get_roam_delta(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut rssi_diff: u8 = 0 as u8;
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = 0 as u8;
    let mut status: u32 = ucfg_cm_get_roam_rssi_diff((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, (((&raw mut (rssi_diff))) as *mut u8));
    if (((0 as u32)) != (status)) {
        return qdf_status_to_os_return(status);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev_id: %u, rssi_diff: %u\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), ((rssi_diff) as i32));
    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((10 as i32)) as u16), (*(link_info)).vdev_id, ((rssi_diff) as u32));
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), command, ((rssi_diff) as i32))) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_roam_delta\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 3441
unsafe extern "C" fn drv_cmd_get_band(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut band: i32 = ((1 as i32)).wrapping_neg();
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = (0 as u8);
    hdd_get_band_helper(hdd_ctx, (((&raw mut (band))) as *mut i32));
    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((11 as i32)) as u16), (*(link_info)).vdev_id, ((band) as u32));
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), command, band)) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_band\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 3469
unsafe extern "C" fn is_roam_ch_from_fw_supported(mut hdd_ctx: *mut hdd_context) -> bool {
    return (*(hdd_ctx)).roam_ch_from_fw_supported;
}

// source line 3487
unsafe extern "C" fn hdd_dump_roam_scan_ch_list(mut chan_list: *mut u32, mut num_channels: u16) {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut ch_cache_str: [u8; 128] = { let mut __init: [u8; 128] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    {
        { { let __v: u8 = (0 as u8); i = __v; __v }; { let __v: u8 = (0 as u8); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_channels) as i32)))) { break '__kf_loop_1; }
            if ((((j) as u64)) < ((128u64))) {
                { let __old = j; let __nv = __old.wrapping_add(((snprintf(((((&raw mut (ch_cache_str))) as *mut u8)).wrapping_offset((((j) as i32)) as isize), (((128u64)).wrapping_sub(((j) as u64))), ((b" %d\0".as_ptr()) as *const u8), (*(chan_list).wrapping_offset((i) as isize)))) as u8)); j = __nv; __nv };
            } else {
                break '__kf_loop_1;
            }
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"No of freq:%d, freq list : %s\0".as_ptr()) as *const u8), ((num_channels) as i32), (((&raw mut (ch_cache_str))) as *mut u8));
}

// source line 3515
unsafe extern "C" fn hdd_sort_roam_scan_ch_list(mut chan_list: *mut u32, mut num_channels: u16) {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut swap: u32 = (0 as u32);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as i32)) < (((((num_channels) as i32)).wrapping_sub((1 as i32)))))) && (((((i) as i32)) < ((100 as i32)))))) { break '__kf_loop_1; }
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((((((num_channels) as i32)).wrapping_sub(((i) as i32)))).wrapping_sub((1 as i32)))))) { break '__kf_loop_2; }
                    if (((*(chan_list).wrapping_offset((j) as isize))) < ((*(chan_list).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize)))) {
                        swap = (*(chan_list).wrapping_offset((j) as isize));
                        (*(chan_list).wrapping_offset((j) as isize)) = (*(chan_list).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize));
                        (*(chan_list).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize)) = swap;
                    }
                }
            }
        }
    }
}

// source line 3532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_roam_scan_ch_cb(mut hdd_handle: *mut opaque_hdd_handle, mut roam_ch: *mut roam_scan_ch_resp, mut context: *mut core::ffi::c_void) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut roam_ch_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_ch_priv);
    let mut event: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u8 = (0 as u8);
    let mut freq: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut len: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = hdd_handle_to_context(hdd_handle);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"roam scan ch list event received : vdev_id:%d command resp: %d\0".as_ptr()) as *const u8), (((*(roam_ch)).vdev_id) as i32), (*(roam_ch)).command_resp);
    if (!(((*(roam_ch)).command_resp) != 0)) {
        if (((((*(roam_ch)).num_channels) as i32)) > ((30 as i32))) {
            (*(roam_ch)).num_channels = (((30 as i32)) as u16);
        }
        len = (((((((*(roam_ch)).num_channels) as u64)).wrapping_mul((4u64)))) as u32);
        if (!((len) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid len\0".as_ptr()) as *const u8), ((b"hdd_get_roam_scan_ch_cb\0".as_ptr()) as *const u8));
            return;
        }
        event = ((__qdf_mem_malloc(((len) as u64), ((b"hdd_get_roam_scan_ch_cb\0".as_ptr()) as *const u8), (((3564 as i32)) as u32))) as *mut u8);
        if (!(!(event).is_null())) {
            return;
        }
        freq = ((event) as *mut u32);
        hdd_sort_roam_scan_ch_list((*(roam_ch)).chan_list, (*(roam_ch)).num_channels);
        hdd_dump_roam_scan_ch_list((*(roam_ch)).chan_list, (*(roam_ch)).num_channels);
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as i32)) < ((((*(roam_ch)).num_channels) as i32)))) && (((((i) as i32)) < ((100 as i32)))))) { break '__kf_loop_1; }
                (*(freq).wrapping_offset((i) as isize)) = (*((*(roam_ch)).chan_list).wrapping_offset((i) as isize));
            }
        }
        hdd_send_roam_scan_ch_list_event(hdd_ctx, (((*(roam_ch)).vdev_id) as u8), ((len) as u16), event);
        __qdf_mem_free(((event) as *mut core::ffi::c_void));
        return;
    }
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"hdd_get_roam_scan_ch_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut roam_ch_priv);
    hdd_sort_roam_scan_ch_list((*(roam_ch)).chan_list, (*(roam_ch)).num_channels);
    hdd_dump_roam_scan_ch_list((*(roam_ch)).chan_list, (*(roam_ch)).num_channels);
    ((*(r#priv)).roam_ch).num_channels = (*(roam_ch)).num_channels;
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as i32)) < (((((*(r#priv)).roam_ch).num_channels) as i32)))) && (((((i) as i32)) < ((100 as i32)))))) { break '__kf_loop_2; }
            (*(((*(r#priv)).roam_ch).chan_list).wrapping_offset((i) as isize)) = (*((*(roam_ch)).chan_list).wrapping_offset((i) as isize));
        }
    }
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 3604
unsafe extern "C" fn hdd_get_roam_chan_from_fw(mut adapter: *mut hdd_adapter, mut chan_list: *mut u32, mut num_channels: *mut u8) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut roam_ch_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_ch_priv);
    let mut p_roam_ch: *mut roam_scan_ch_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_scan_ch_resp);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((416 as u64)) as u32);
__init.timeout_ms = (((800 as i32)) as u32);
__init } };
    '__lbl_cleanup: {
        status = (((4 as i32)) as u32);
        hdd_ctx = (*(adapter)).hdd_ctx;
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"hdd_get_roam_chan_from_fw\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        r#priv = ((osif_request_priv(request)) as *mut roam_ch_priv);
        p_roam_ch = (((&raw mut (*(r#priv)).roam_ch)) as *mut roam_scan_ch_resp);
        ((*(r#priv)).roam_ch).chan_list = (((p_roam_ch).wrapping_offset(((1 as i32)) as isize)) as *mut u32);
        cookie = osif_request_cookie(request);
        status = sme_get_roam_scan_ch((*(hdd_ctx)).mac_handle, (*((*(adapter)).deflink)).vdev_id, cookie);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to retrieve roam channels\0".as_ptr()) as *const u8), ((b"hdd_get_roam_chan_from_fw\0".as_ptr()) as *const u8));
            ret = qdf_status_to_os_return(status);
            break '__lbl_cleanup;
        }
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SME timed out while retrieving raom channels\0".as_ptr()) as *const u8), ((b"hdd_get_roam_chan_from_fw\0".as_ptr()) as *const u8));
            break '__lbl_cleanup;
        }
        r#priv = ((osif_request_priv(request)) as *mut roam_ch_priv);
        (*(num_channels)) = ((((*(r#priv)).roam_ch).num_channels) as u8);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(num_channels))) as i32)))) { break '__kf_loop_1; }
                (*(chan_list).wrapping_offset((i) as isize)) = (*(((*(r#priv)).roam_ch).chan_list).wrapping_offset((i) as isize));
            }
        }
    } // label: cleanup
    osif_request_put(request);
    return ret;
    0 as i32
}

// source line 3660
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_roam_scan_freq(mut adapter: *mut hdd_adapter, mut mac_handle: *mut opaque_mac_handle, mut chan_list: *mut u32, mut num_channels: *mut u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((((((!(!(adapter).is_null()))) || ((!(!(mac_handle).is_null()))))) || ((!(!(chan_list).is_null()))))) || ((!(!(num_channels).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get roam scan channel, invalid input\0".as_ptr()) as *const u8), ((b"hdd_get_roam_scan_freq\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    if is_roam_ch_from_fw_supported((*(adapter)).hdd_ctx) {
        ret = hdd_get_roam_chan_from_fw(adapter, chan_list, num_channels);
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get roam scan channel list from FW\0".as_ptr()) as *const u8), ((b"hdd_get_roam_scan_freq\0".as_ptr()) as *const u8));
            return ((14 as i32)).wrapping_neg();
        }
        return ret;
    }
    if ((sme_get_roam_scan_channel_list(mac_handle, chan_list, num_channels, (*((*(adapter)).deflink)).vdev_id)) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get roam scan channel list\0".as_ptr()) as *const u8), ((b"hdd_get_roam_scan_freq\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 3703
unsafe extern "C" fn printk_adapter(mut r#priv: *mut core::ffi::c_void, mut fmt: *const u8, mut __kforge_va: ...) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    ret = vprintk(fmt, args);
    { let __old = ret; let __nv = __old.wrapping_add({ {
}
_printk(((b"\n\0".as_ptr()) as *const u8)) }); ret = __nv; __nv };
    ();
    return ret;
}

// source line 3716
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ioctl_log_buffer(mut log_id: i32, mut count: u32, mut custom_print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>, mut print_ctx: *mut core::ffi::c_void) {
    let mut print: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, ...) -> i32>::None);
    if (custom_print).is_some() {
        print = custom_print;
    } else {
        print = Some(printk_adapter);
    }
    match ((log_id) as i128) {
        0 => '__kf_sw_1: {
            cds_print_htc_credit_history(count, print, print_ctx);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            wma_print_wmi_cmd_log(count, print, print_ctx);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            wma_print_wmi_cmd_tx_cmp_log(count, print, print_ctx);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            wma_print_wmi_mgmt_cmd_log(count, print, print_ctx);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            wma_print_wmi_mgmt_cmd_tx_cmp_log(count, print, print_ctx);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            wma_print_wmi_event_log(count, print, print_ctx);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            wma_print_wmi_rx_event_log(count, print, print_ctx);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            wma_print_wmi_mgmt_event_log(count, print, print_ctx);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ((print).unwrap_unchecked())(print_ctx, ((b"Invalid Log Id %d\0".as_ptr()) as *const u8), log_id);
            break '__kf_sw_1;
        },
    }
}

// source line 3768
unsafe extern "C" fn drv_cmd_get_ccx_mode(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ese_mode: bool = false;
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = 0 as u8;
    let mut pmkid_modes: pmkid_mode_bits = core::mem::zeroed::<pmkid_mode_bits>();
    '__lbl_exit: {
        ret = (0 as i32);
        ese_mode = ucfg_cm_get_is_ese_feature_enabled((*(hdd_ctx)).psoc);
        len = (0 as u8);
        hdd_get_pmkid_modes(hdd_ctx, (((&raw mut (pmkid_modes))) as *mut pmkid_mode_bits));
        if (((((((ese_mode) as i32)) != 0) && ((((((pmkid_mode_bits::__bf_get_fw_okc((((&raw mut (pmkid_modes))) as *const pmkid_mode_bits))) as i32)) != 0) || ((((pmkid_mode_bits::__bf_get_fw_pmksa_cache((((&raw mut (pmkid_modes))) as *const pmkid_mode_bits))) as i32)) != 0))))) && ((((ucfg_cm_get_is_ft_feature_enabled((*(hdd_ctx)).psoc)) as i32)) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: PMKID/ESE/11R are supported simultaneously hence this operation is not permitted!\0".as_ptr()) as *const u8), ((b"drv_cmd_get_ccx_mode\0".as_ptr()) as *const u8));
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), ((b"GETCCXMODE\0".as_ptr()) as *mut u8), ((ese_mode) as i32))) as u8);
        len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
        if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_ccx_mode\0".as_ptr()) as *const u8));
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 3806
unsafe extern "C" fn drv_cmd_get_okc_mode(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pmkid_modes: pmkid_mode_bits = core::mem::zeroed::<pmkid_mode_bits>();
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = 0 as u8;
    '__lbl_exit: {
        ret = (0 as i32);
        len = (0 as u8);
        hdd_get_pmkid_modes(hdd_ctx, (((&raw mut (pmkid_modes))) as *mut pmkid_mode_bits));
        if (((((((pmkid_mode_bits::__bf_get_fw_okc((((&raw mut (pmkid_modes))) as *const pmkid_mode_bits))) as i32)) != 0) && ((((ucfg_cm_get_is_ese_feature_enabled((*(hdd_ctx)).psoc)) as i32)) != 0))) && ((((ucfg_cm_get_is_ft_feature_enabled((*(hdd_ctx)).psoc)) as i32)) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: PMKID/ESE/11R are supported simultaneously hence this operation is not permitted!\0".as_ptr()) as *const u8), ((b"drv_cmd_get_okc_mode\0".as_ptr()) as *const u8));
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), ((b"GETOKCMODE\0".as_ptr()) as *mut u8), ((pmkid_mode_bits::__bf_get_fw_okc((((&raw mut (pmkid_modes))) as *const pmkid_mode_bits))) as i32))) as u8);
        len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
        if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_okc_mode\0".as_ptr()) as *const u8));
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 3844
unsafe extern "C" fn drv_cmd_get_fast_roam(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut lfr_mode: bool = ucfg_cm_get_is_lfr_feature_enabled((*(hdd_ctx)).psoc);
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = (0 as u8);
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), ((b"GETFASTROAM\0".as_ptr()) as *mut u8), ((lfr_mode) as i32))) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_fast_roam\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 3867
unsafe extern "C" fn drv_cmd_get_fast_transition(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ft: bool = ucfg_cm_get_is_ft_feature_enabled((*(hdd_ctx)).psoc);
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = (0 as u8);
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), ((b"GETFASTTRANSITION\0".as_ptr()) as *mut u8), ((ft) as i32))) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_fast_transition\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 3891
unsafe extern "C" fn drv_cmd_set_roam_scan_channel_min_time(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut min_time: u8 = 0 as u8;
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        min_time = (((20 as i32)) as u8);
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (min_time))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed range [%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_roam_scan_channel_min_time\0".as_ptr()) as *const u8), (10 as i32), (40 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (!(((((((min_time) as i32)) >= ((10 as i32)))) && (((((min_time) as i32)) <= ((40 as i32))))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan min channel time value %d is out of range (Min: %d Max: %d)\0".as_ptr()) as *const u8), ((b"drv_cmd_set_roam_scan_channel_min_time\0".as_ptr()) as *const u8), ((min_time) as i32), (10 as i32), (40 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((60 as i32)) as u16), (*(link_info)).vdev_id, ((min_time) as u32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to change channel min time = %d\0".as_ptr()) as *const u8), ((min_time) as i32));
        sme_set_neighbor_scan_min_chan_time((*(hdd_ctx)).mac_handle, ((min_time) as u16), (*(link_info)).vdev_id);
    } // label: exit
    return ret;
    0 as i32
}

// source line 3940
unsafe extern "C" fn drv_cmd_send_action_frame(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    return hdd_parse_sendactionframe((*(link_info)).adapter, ((command) as *const u8), (*(priv_data)).total_len);
}

// source line 3951
unsafe extern "C" fn drv_cmd_get_roam_scan_channel_min_time(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut val: u16 = 0 as u16;
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = (0 as u8);
    val = ucfg_cm_get_neighbor_scan_min_chan_time((*(hdd_ctx)).psoc, (*(link_info)).vdev_id);
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), ((b"GETROAMSCANCHANNELMINTIME\0".as_ptr()) as *mut u8), ((val) as i32))) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((61 as i32)) as u16), (*(link_info)).vdev_id, ((val) as u32));
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_roam_scan_channel_min_time\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 3980
unsafe extern "C" fn drv_cmd_set_scan_channel_time(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut max_time: u16 = 0 as u16;
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        max_time = (((40 as i32)) as u16);
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou16(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (max_time))) as *mut u16));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou16 failed range [%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_scan_channel_time\0".as_ptr()) as *const u8), (3 as i32), (300 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (!(((((((max_time) as i32)) >= ((3 as i32)))) && (((((max_time) as i32)) <= ((300 as i32))))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lfr mode value %d is out of range (Min: %d Max: %d)\0".as_ptr()) as *const u8), ((b"drv_cmd_set_scan_channel_time\0".as_ptr()) as *const u8), ((max_time) as i32), (3 as i32), (300 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to change channel max time = %d\0".as_ptr()) as *const u8), ((max_time) as i32));
        sme_set_neighbor_scan_max_chan_time((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, max_time);
    } // label: exit
    return ret;
    0 as i32
}

// source line 4027
unsafe extern "C" fn drv_cmd_get_scan_channel_time(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut val: u16 = 0 as u16;
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = (0 as u8);
    val = ucfg_cm_get_neighbor_scan_max_chan_time((*(hdd_ctx)).psoc, (*(link_info)).vdev_id);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev_id: %u, scan channel time: %u\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), ((val) as i32));
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), ((b"GETSCANCHANNELTIME\0".as_ptr()) as *mut u8), ((val) as i32))) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_scan_channel_time\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 4057
unsafe extern "C" fn drv_cmd_set_scan_home_time(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut val: u16 = 0 as u16;
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        val = (((100 as i32)) as u16);
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou16(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (val))) as *mut u16));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou16 failed range [%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_scan_home_time\0".as_ptr()) as *const u8), (3 as i32), (300 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (!(((((((val) as i32)) >= ((3 as i32)))) && (((((val) as i32)) <= ((300 as i32))))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan home time value %d is out of range (Min: %d Max: %d)\0".as_ptr()) as *const u8), ((b"drv_cmd_set_scan_home_time\0".as_ptr()) as *const u8), ((val) as i32), (3 as i32), (300 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to change scan home time = %d\0".as_ptr()) as *const u8), ((val) as i32));
        sme_set_neighbor_scan_period((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, val);
    } // label: exit
    return ret;
    0 as i32
}

// source line 4103
unsafe extern "C" fn drv_cmd_get_scan_home_time(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut val: u16 = 0 as u16;
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = (0 as u8);
    val = ucfg_cm_get_neighbor_scan_period((*(hdd_ctx)).psoc, (*(link_info)).vdev_id);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev_id: %u, scan home time: %u\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), ((val) as i32));
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), ((b"GETSCANHOMETIME\0".as_ptr()) as *mut u8), ((val) as i32))) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_scan_home_time\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 4132
unsafe extern "C" fn drv_cmd_set_roam_intra_band(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut val: u8 = 0 as u8;
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        val = (0 as u8);
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (val))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed range [%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_roam_intra_band\0".as_ptr()) as *const u8), (0 as i32), (1 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to change intra band = %d\0".as_ptr()) as *const u8), ((val) as i32));
        ucfg_mlme_set_roam_intra_band((*(hdd_ctx)).psoc, (val) != 0);
        sme_stop_roaming((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, (((48 as i32)) as u8), (((32 as i32)) as u32));
        policy_mgr_set_pcl_for_existing_combo((*(hdd_ctx)).psoc, (0 as u32), (*(link_info)).vdev_id);
        sme_start_roaming((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, (((43 as i32)) as u8), (((32 as i32)) as u32));
    } // label: exit
    return ret;
    0 as i32
}

// source line 4179
unsafe extern "C" fn drv_cmd_get_roam_intra_band(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut val: u16 = (0 as u16);
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = (0 as u8);
    ucfg_cm_get_roam_intra_band((*(hdd_ctx)).psoc, (((&raw mut (val))) as *mut u16));
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), ((b"GETROAMINTRABAND\0".as_ptr()) as *mut u8), ((val) as i32))) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_roam_intra_band\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 4203
unsafe extern "C" fn drv_cmd_set_scan_n_probes(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut nprobes: u8 = 0 as u8;
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        nprobes = (((2 as i32)) as u8);
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (nprobes))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed range [%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_scan_n_probes\0".as_ptr()) as *const u8), (1 as i32), (10 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (!(((((((nprobes) as i32)) >= ((1 as i32)))) && (((((nprobes) as i32)) <= ((10 as i32))))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NProbes value %d is out of range (Min: %d Max: %d)\0".as_ptr()) as *const u8), ((b"drv_cmd_set_scan_n_probes\0".as_ptr()) as *const u8), ((nprobes) as i32), (1 as i32), (10 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to Set nProbes = %d\0".as_ptr()) as *const u8), ((nprobes) as i32));
        sme_update_roam_scan_n_probes((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, nprobes);
    } // label: exit
    return ret;
    0 as i32
}

// source line 4249
unsafe extern "C" fn drv_cmd_get_scan_n_probes(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut val: u8 = 0 as u8;
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = (0 as u8);
    let mut status: u32 = sme_get_roam_scan_n_probes((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, (((&raw mut (val))) as *mut u8));
    if (((0 as u32)) != (status)) {
        return qdf_status_to_os_return(status);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev_id: %u, scan_n_probes: %u\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), ((val) as i32));
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), command, ((val) as i32))) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_scan_n_probes\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 4279
unsafe extern "C" fn drv_cmd_set_scan_home_away_time(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut home_away_time: u16 = 0 as u16;
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        home_away_time = (0 as u16);
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou16(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (home_away_time))) as *mut u16));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed range [%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_scan_home_away_time\0".as_ptr()) as *const u8), (0 as i32), (300 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (!(((((((home_away_time) as i32)) >= ((0 as i32)))) && (((((home_away_time) as i32)) <= ((300 as i32))))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: home_away_time value %d is out of range (min: %d max: %d)\0".as_ptr()) as *const u8), ((b"drv_cmd_set_scan_home_away_time\0".as_ptr()) as *const u8), ((home_away_time) as i32), (0 as i32), (300 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to Set scan away time = %d\0".as_ptr()) as *const u8), ((home_away_time) as i32));
        sme_update_roam_scan_home_away_time((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, home_away_time, ((1 as i32)) != 0);
    } // label: exit
    return ret;
    0 as i32
}

// source line 4328
unsafe extern "C" fn drv_cmd_get_scan_home_away_time(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut val: u16 = 0 as u16;
    let mut extra: [u8; 32] = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut len: u8 = (0 as u8);
    let mut status: u32 = ucfg_cm_get_roam_scan_home_away_time((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, (((&raw mut (val))) as *mut u16));
    if (((0 as u32)) != (status)) {
        return qdf_status_to_os_return(status);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev_id: %u, scan home away time: %u\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), ((val) as i32));
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), command, ((val) as i32))) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_scan_home_away_time\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 4360
unsafe extern "C" fn drv_cmd_reassoc(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    return hdd_parse_reassoc(link_info, ((command) as *const u8), (*(priv_data)).total_len);
}

// source line 4370
unsafe extern "C" fn drv_cmd_set_wes_mode(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut wes_mode: u8 = 0 as u8;
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        wes_mode = (0 as u8);
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (wes_mode))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed range [%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_wes_mode\0".as_ptr()) as *const u8), (0 as i32), (1 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to Set WES Mode rssi diff = %d\0".as_ptr()) as *const u8), ((wes_mode) as i32));
        sme_update_wes_mode((*(hdd_ctx)).mac_handle, (wes_mode) != 0, (*(link_info)).vdev_id);
    } // label: exit
    return ret;
    0 as i32
}

// source line 4405
unsafe extern "C" fn drv_cmd_get_wes_mode(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut wes_mode: bool = ucfg_cm_get_wes_mode((*(hdd_ctx)).psoc);
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = (0 as u8);
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), command, ((wes_mode) as i32))) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_wes_mode\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 4427
unsafe extern "C" fn drv_cmd_set_opportunistic_rssi_diff(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut diff: u8 = 0 as u8;
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        diff = (0 as u8);
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (diff))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed\0".as_ptr()) as *const u8), ((b"drv_cmd_set_opportunistic_rssi_diff\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to Set Opportunistic Threshold diff = %d\0".as_ptr()) as *const u8), ((diff) as i32));
        sme_set_roam_opportunistic_scan_threshold_diff((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, diff);
    } // label: exit
    return ret;
    0 as i32
}

// source line 4464
unsafe extern "C" fn drv_cmd_get_opportunistic_rssi_diff(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut val: i8 = (0 as i8);
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = (0 as u8);
    ucfg_cm_get_roam_opportunistic_scan_threshold_diff((*(hdd_ctx)).psoc, (((&raw mut (val))) as *mut i8));
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), command, ((val) as i32))) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_opportunistic_rssi_diff\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 4486
unsafe extern "C" fn drv_cmd_set_roam_rescan_rssi_diff(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rescan_rssi_diff: u8 = 0 as u8;
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        rescan_rssi_diff = (((5 as i32)) as u8);
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (rescan_rssi_diff))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed\0".as_ptr()) as *const u8), ((b"drv_cmd_set_roam_rescan_rssi_diff\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to Set Roam Rescan RSSI Diff = %d\0".as_ptr()) as *const u8), ((rescan_rssi_diff) as i32));
        sme_set_roam_rescan_rssi_diff((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, rescan_rssi_diff);
    } // label: exit
    return ret;
    0 as i32
}

// source line 4521
unsafe extern "C" fn drv_cmd_get_roam_rescan_rssi_diff(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut val: u8 = (0 as u8);
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = (0 as u8);
    ucfg_cm_get_roam_rescan_rssi_diff((*(hdd_ctx)).psoc, (((&raw mut (val))) as *mut u8));
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), command, ((val) as i32))) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_roam_rescan_rssi_diff\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 4542
unsafe extern "C" fn drv_cmd_set_fast_roam(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut lfr_mode: u8 = 0 as u8;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        lfr_mode = (((1 as i32)) as u8);
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (lfr_mode))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed range [%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_fast_roam\0".as_ptr()) as *const u8), (0 as i32), (1 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to change lfr mode = %d\0".as_ptr()) as *const u8), ((lfr_mode) as i32));
        if sme_roaming_in_progress((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Roaming in progress for vdev %d\0".as_ptr()) as *const u8), ((b"drv_cmd_set_fast_roam\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((11 as i32)).wrapping_neg();
        }
        ucfg_mlme_set_lfr_enabled((*(hdd_ctx)).psoc, (lfr_mode) != 0);
        sme_update_is_fast_roam_ini_feature_enabled((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, (lfr_mode) != 0);
    } // label: exit
    return ret;
    0 as i32
}

// source line 4588
unsafe extern "C" fn drv_cmd_set_fast_transition(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ft: u8 = 0 as u8;
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        ft = (((1 as i32)) as u8);
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (ft))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed range [%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_fast_transition\0".as_ptr()) as *const u8), (0 as i32), (1 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to change ft mode = %d\0".as_ptr()) as *const u8), ((ft) as i32));
        ucfg_mlme_set_fast_transition_enabled((*(hdd_ctx)).psoc, (ft) != 0);
    } // label: exit
    return ret;
    0 as i32
}

// source line 4647
unsafe extern "C" fn drv_cmd_fast_reassoc(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut freq: u32 = 0 as u32;
    let mut bssid: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut target_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        freq = (0 as u32);
        adapter = (*(link_info)).adapter;
        if (((0 as u32)) != ((*(adapter)).device_mode)) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Unsupported in mode %s(%d)\0".as_ptr()) as *const u8), ((b"drv_cmd_fast_reassoc\0".as_ptr()) as *const u8), qdf_opmode_str((*(adapter)).device_mode), (*(adapter)).device_mode);
            return ((22 as i32)).wrapping_neg();
        }
        hdd_ctx = (*(adapter)).hdd_ctx;
        if (!(hdd_cm_is_vdev_associated(link_info))) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Not associated!\0".as_ptr()) as *const u8), ((b"drv_cmd_fast_reassoc\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        ret = hdd_parse_reassoc_command_v1_data(((value) as *const u8), (((&raw mut (bssid))) as *mut u8), (((&raw mut (freq))) as *mut u32), (*(hdd_ctx)).pdev);
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse reassoc command data\0".as_ptr()) as *const u8), ((b"drv_cmd_fast_reassoc\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        qdf_mem_copy((((((&raw mut (target_bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (bssid))) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
        ucfg_wlan_cm_roam_invoke((*(hdd_ctx)).pdev, (*(link_info)).vdev_id, (((&raw mut (target_bssid))) as *mut qdf_mac_addr), freq, (((1 as i32)) as u32));
    } // label: exit
    return ret;
    0 as i32
}

// source line 4691
unsafe extern "C" fn drv_cmd_set_okc_mode(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut okc_mode: u32 = 0 as u32;
    let mut pmkid_modes: pmkid_mode_bits = core::mem::zeroed::<pmkid_mode_bits>();
    let mut cur_pmkid_modes: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        hdd_get_pmkid_modes(hdd_ctx, (((&raw mut (pmkid_modes))) as *mut pmkid_mode_bits));
        if (((((((ucfg_cm_get_is_ese_feature_enabled((*(hdd_ctx)).psoc)) as i32)) != 0) && ((((pmkid_mode_bits::__bf_get_fw_okc((((&raw mut (pmkid_modes))) as *const pmkid_mode_bits))) as i32)) != 0))) && ((((ucfg_cm_get_is_ft_feature_enabled((*(hdd_ctx)).psoc)) as i32)) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: PMKID/ESE/11R are supported simultaneously hence this operation is not permitted!\0".as_ptr()) as *const u8), ((b"drv_cmd_set_okc_mode\0".as_ptr()) as *const u8));
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        status = ucfg_mlme_get_pmkid_modes((*(hdd_ctx)).psoc, (((&raw mut (cur_pmkid_modes))) as *mut u32));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get pmkid modes failed\0".as_ptr()) as *const u8), ((b"drv_cmd_set_okc_mode\0".as_ptr()) as *const u8));
        }
        okc_mode = ((cur_pmkid_modes) & ((((1 as i32)) as u32)));
        ret = kstrtou32(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (okc_mode))) as *mut u32));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: value out of range [0 - 1]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_okc_mode\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if ((((okc_mode) < ((0 as u32)))) || (((okc_mode) > ((((1 as i32)) as u32))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Okc mode value %d is out of range (Min: 0 Max: 1)\0".as_ptr()) as *const u8), ((b"drv_cmd_set_okc_mode\0".as_ptr()) as *const u8), okc_mode);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to change okc mode = %d\0".as_ptr()) as *const u8), okc_mode);
        if (okc_mode) != 0 {
            { let __old = cur_pmkid_modes; let __nv = (__old | ((((1 as i32)) as u32))); cur_pmkid_modes = __nv; __nv };
        } else {
            { let __old = cur_pmkid_modes; let __nv = (__old & ((((!((1 as i32)))) as u32))); cur_pmkid_modes = __nv; __nv };
        }
        status = ucfg_mlme_set_pmkid_modes((*(hdd_ctx)).psoc, cur_pmkid_modes);
        if ((status) != ((0 as u32))) {
            ret = ((1 as i32)).wrapping_neg();
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set pmkid modes failed\0".as_ptr()) as *const u8), ((b"drv_cmd_set_okc_mode\0".as_ptr()) as *const u8));
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 4763
unsafe extern "C" fn drv_cmd_bt_coex_mode(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut coex_mode: *mut u8 = (command).wrapping_offset(((11 as i32)) as isize);
    if (((49 as i32)) == ((((*(coex_mode))) as i32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"BTCOEXMODE %d\0".as_ptr()) as *const u8), (((*(coex_mode))) as i32));
        (*(hdd_ctx)).bt_coex_mode_set = ((1 as i32)) != 0;
        ret = wlan_hdd_scan_abort(link_info);
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to abort existing scan status: %d\0".as_ptr()) as *const u8), ((b"drv_cmd_bt_coex_mode\0".as_ptr()) as *const u8), ret);
        }
    } else {
        if (((50 as i32)) == ((((*(coex_mode))) as i32))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"BTCOEXMODE %d\0".as_ptr()) as *const u8), (((*(coex_mode))) as i32));
            (*(hdd_ctx)).bt_coex_mode_set = ((0 as i32)) != 0;
        }
    }
    return ret;
}

// source line 4789
unsafe extern "C" fn drv_cmd_scan_active(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    (*(hdd_ctx)).ioctl_scan_mode = (((1 as i32)) as u32);
    return (0 as i32);
}

// source line 4799
unsafe extern "C" fn drv_cmd_scan_passive(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    (*(hdd_ctx)).ioctl_scan_mode = (0 as u32);
    return (0 as i32);
}

// source line 4809
unsafe extern "C" fn drv_cmd_get_dwell_time(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = 0 as u8;
    '__lbl_exit: {
        ret = (0 as i32);
        len = (0 as u8);
        memset((((((&raw mut (extra))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (32u64));
        ret = hdd_get_dwell_time((*(hdd_ctx)).psoc, command, (((&raw mut (extra))) as *mut u8), (((32u64)) as u8), (((&raw mut (len))) as *mut u8));
        len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
        if ((((ret) != ((0 as i32)))) || ((copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_dwell_time\0".as_ptr()) as *const u8));
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        ret = ((len) as i32);
    } // label: exit
    return ret;
    0 as i32
}

// source line 4833
unsafe extern "C" fn drv_cmd_set_dwell_time(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    return hdd_set_dwell_time((*(hdd_ctx)).psoc, command);
}

// source line 4842
unsafe extern "C" fn drv_cmd_conc_set_dwell_time(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    return hdd_conc_set_dwell_time((*(link_info)).adapter, command);
}

// source line 4851
unsafe extern "C" fn drv_cmd_miracast(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret_status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut filter_type: u8 = 0 as u8;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_exit: {
        ret = (0 as i32);
        filter_type = (0 as u8);
        if (__wlan_hdd_validate_context(hdd_ctx, ((b"drv_cmd_miracast\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        value = (command).wrapping_offset(((9 as i32)) as isize);
        ret = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (filter_type))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed range\0".as_ptr()) as *const u8), ((b"drv_cmd_miracast\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"filter_type %d\0".as_ptr()) as *const u8), ((filter_type) as i32));
        match ((((filter_type) as i32)) as i128) {
            0 | 1 | 2 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            128 | 129 => '__kf_sw_1: {
                {
                    wma_cli_set_command((((*(link_info)).vdev_id) as i32), (53 as i32), (((if ((((filter_type) as i32)) == ((128 as i32))) { (0 as i32) } else { (1 as i32) })) as u32), (2 as i32));
                    return (0 as i32);
                }
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: accepted Values: 0-Disabled, 1-Source, 2-Sink, 128,129\0".as_ptr()) as *const u8), ((b"drv_cmd_miracast\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            },
        }
        (*(hdd_ctx)).miracast_value = filter_type;
        ucfg_mlme_set_vdev_traffic_low_latency((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, ((((filter_type) as i32)) != ((0 as i32))));
        ret_status = sme_set_miracast((*(hdd_ctx)).mac_handle, filter_type);
        if (((0 as u32)) != (ret_status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set miracast\0".as_ptr()) as *const u8), ((b"drv_cmd_miracast\0".as_ptr()) as *const u8));
            return ((16 as i32)).wrapping_neg();
        }
        ret_status = ucfg_scan_set_miracast((*(hdd_ctx)).psoc, ((if (((filter_type) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) != 0);
        if (((0 as u32)) != (ret_status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set miracastn scan\0".as_ptr()) as *const u8), ((b"drv_cmd_miracast\0".as_ptr()) as *const u8));
            return ((16 as i32)).wrapping_neg();
        }
        if policy_mgr_is_mcc_in_24G((*(hdd_ctx)).psoc) {
            return wlan_hdd_set_mas((*(link_info)).adapter, filter_type);
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 4927
unsafe extern "C" fn drv_cmd_tput_debug_mode_enable(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    return hdd_enable_unit_test_commands((*(link_info)).adapter, hdd_ctx);
}

// source line 4936
unsafe extern "C" fn drv_cmd_tput_debug_mode_disable(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    return hdd_disable_unit_test_commands((*(link_info)).adapter, hdd_ctx);
}

// source line 4947
unsafe extern "C" fn drv_cmd_set_ccx_roam_scan_channels(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut channel_freq_list: [u32; 100] = core::mem::zeroed::<[u32; 100]>();
    let mut num_channels: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        channel_freq_list = { let mut __init: [u32; 100] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
        num_channels = (0 as u8);
        if (!(!(hdd_ctx).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid hdd ctx\0".as_ptr()) as *const u8), ((b"drv_cmd_set_ccx_roam_scan_channels\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        ret = hdd_parse_channellist(hdd_ctx, ((value) as *const u8), (((&raw mut (channel_freq_list))) as *mut u32), (((&raw mut (num_channels))) as *mut u8));
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse channel list information\0".as_ptr()) as *const u8), ((b"drv_cmd_set_ccx_roam_scan_channels\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        if ((((num_channels) as i32)) > ((100 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: number of channels (%d) supported exceeded max (%d)\0".as_ptr()) as *const u8), ((b"drv_cmd_set_ccx_roam_scan_channels\0".as_ptr()) as *const u8), ((num_channels) as i32), (100 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        mac_handle = (*(hdd_ctx)).mac_handle;
        if (!(sme_validate_channel_list(mac_handle, (((&raw mut (channel_freq_list))) as *mut u32), num_channels))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: List contains invalid channel(s)\0".as_ptr()) as *const u8), ((b"drv_cmd_set_ccx_roam_scan_channels\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        status = ucfg_cm_set_ese_roam_scan_channel_list((*(hdd_ctx)).pdev, (*(link_info)).vdev_id, (((&raw mut (channel_freq_list))) as *mut u32), num_channels);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update channel list information\0".as_ptr()) as *const u8), ((b"drv_cmd_set_ccx_roam_scan_channels\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 5000
unsafe extern "C" fn drv_cmd_get_tsm_stats(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut extra: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut len: i32 = 0 as i32;
    let mut tid: u8 = 0 as u8;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut tsm_metrics: sAniTrafStrmMetrics = core::mem::zeroed::<sAniTrafStrmMetrics>();
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        extra = { let mut __init: [u8; 128] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        len = (0 as i32);
        tid = (0 as u8);
        adapter = (*(link_info)).adapter;
        tsm_metrics = { let mut __init: sAniTrafStrmMetrics = core::mem::zeroed();
__init.UplinkPktQueueDly = (0 as u16);
__init };
        if (((((0 as u32)) != ((*(adapter)).device_mode))) && ((((((2 as i32)) as u32)) != ((*(adapter)).device_mode)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Unsupported in mode %s(%d)\0".as_ptr()) as *const u8), ((b"drv_cmd_get_tsm_stats\0".as_ptr()) as *const u8), qdf_opmode_str((*(adapter)).device_mode), (*(adapter)).device_mode);
            return ((22 as i32)).wrapping_neg();
        }
        sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
        if (!(hdd_cm_is_vdev_associated(link_info))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not associated!\0".as_ptr()) as *const u8), ((b"drv_cmd_get_tsm_stats\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (tid))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed range [%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_get_tsm_stats\0".as_ptr()) as *const u8), (0 as i32), (15 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if ((((((tid) as i32)) < ((0 as i32)))) || (((((tid) as i32)) > ((15 as i32))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tid value %d is out of range (Min: %d Max: %d)\0".as_ptr()) as *const u8), ((b"drv_cmd_get_tsm_stats\0".as_ptr()) as *const u8), ((tid) as i32), (0 as i32), (15 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to get tsm stats tid = %d\0".as_ptr()) as *const u8), ((tid) as i32));
        ret = hdd_get_tsm_stats(adapter, tid, (((&raw mut (tsm_metrics))) as *mut sAniTrafStrmMetrics));
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get tsm stats\0".as_ptr()) as *const u8), ((b"drv_cmd_get_tsm_stats\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"UplinkPktQueueDly(%d) UplinkPktQueueDlyHist[0](%d) UplinkPktQueueDlyHist[1](%d) UplinkPktQueueDlyHist[2](%d) UplinkPktQueueDlyHist[3](%d) UplinkPktTxDly(%u) UplinkPktLoss(%d) UplinkPktCount(%d) RoamingCount(%d) RoamingDly(%d)\0".as_ptr()) as *const u8), (((tsm_metrics).UplinkPktQueueDly) as i32), (((*((((&raw mut (tsm_metrics).UplinkPktQueueDlyHist)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (tsm_metrics).UplinkPktQueueDlyHist)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (tsm_metrics).UplinkPktQueueDlyHist)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (tsm_metrics).UplinkPktQueueDlyHist)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32), (tsm_metrics).UplinkPktTxDly, (((tsm_metrics).UplinkPktLoss) as i32), (((tsm_metrics).UplinkPktCount) as i32), (((tsm_metrics).RoamingCount) as i32), (((tsm_metrics).RoamingDly) as i32));
        len = scnprintf((((&raw mut (extra))) as *mut u8), (128u64), ((b"%s %d %d:%d:%d:%d %u %d %d %d %d\0".as_ptr()) as *const u8), command, (((tsm_metrics).UplinkPktQueueDly) as i32), (((*((((&raw mut (tsm_metrics).UplinkPktQueueDlyHist)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (tsm_metrics).UplinkPktQueueDlyHist)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (tsm_metrics).UplinkPktQueueDlyHist)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (tsm_metrics).UplinkPktQueueDlyHist)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32), (tsm_metrics).UplinkPktTxDly, (((tsm_metrics).UplinkPktLoss) as i32), (((tsm_metrics).UplinkPktCount) as i32), (((tsm_metrics).RoamingCount) as i32), (((tsm_metrics).RoamingDly) as i32));
        len = (if (((*(priv_data)).total_len) < (((len).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((len).wrapping_add((1 as i32))) });
        if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 128])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_tsm_stats\0".as_ptr()) as *const u8));
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 5104
unsafe extern "C" fn drv_cmd_set_cckm_ie(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cckm_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cckm_ie_len: u8 = 0 as u8;
    '__lbl_exit: {
        value = command;
        cckm_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        cckm_ie_len = (0 as u8);
        ret = hdd_parse_get_cckm_ie(value, (((&raw mut (cckm_ie))) as *mut *mut u8), (((&raw mut (cckm_ie_len))) as *mut u8));
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse cckm ie data\0".as_ptr()) as *const u8), ((b"drv_cmd_set_cckm_ie\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        if ((((cckm_ie_len) as i32)) > ((138 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CCKM Ie input length is more than max[%d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_cckm_ie\0".as_ptr()) as *const u8), (138 as i32));
            if !(cckm_ie).is_null() {
                __qdf_mem_free(((cckm_ie) as *mut core::ffi::c_void));
                cckm_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        ucfg_cm_set_cckm_ie((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, ((cckm_ie) as *const u8), cckm_ie_len);
        if !(cckm_ie).is_null() {
            __qdf_mem_free(((cckm_ie) as *mut core::ffi::c_void));
            cckm_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 5143
unsafe extern "C" fn drv_cmd_ccx_beacon_req(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut req: tagCsrEseBeaconReq = core::mem::zeroed::<tagCsrEseBeaconReq>();
    let mut status: u32 = 0 as u32;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    '__lbl_exit: {
        value = command;
        req = { let mut __init: tagCsrEseBeaconReq = core::mem::zeroed();
__init.numBcnReqIe = (0 as u8);
__init };
        status = (0 as u32);
        adapter = (*(link_info)).adapter;
        if (((0 as u32)) != ((*(adapter)).device_mode)) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Unsupported in mode %s(%d)\0".as_ptr()) as *const u8), ((b"drv_cmd_ccx_beacon_req\0".as_ptr()) as *const u8), qdf_opmode_str((*(adapter)).device_mode), (*(adapter)).device_mode);
            return ((22 as i32)).wrapping_neg();
        }
        ret = hdd_parse_ese_beacon_req((*(hdd_ctx)).pdev, value, (((&raw mut (req))) as *mut tagCsrEseBeaconReq));
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse ese beacon req\0".as_ptr()) as *const u8), ((b"drv_cmd_ccx_beacon_req\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        if (!(hdd_cm_is_vdev_associated(link_info))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Not associated\0".as_ptr()) as *const u8));
            if (!(((req).numBcnReqIe) != 0)) {
                return ((22 as i32)).wrapping_neg();
            }
            hdd_indicate_ese_bcn_report_no_results(((adapter) as *const hdd_adapter), ((*((((&raw mut (req).bcnReq)) as *mut tagCsrEseBeaconReqParams)).wrapping_offset(((0 as i32)) as isize))).measurementToken, ((2 as i32)) != 0, (0 as u8));
            break '__lbl_exit;
        }
        status = sme_set_ese_beacon_request((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, (((((&raw mut (req))) as *mut tagCsrEseBeaconReq)) as *const tagCsrEseBeaconReq));
        if (((((1 as i32)) as u32)) == (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_set_ese_beacon_request failed (%d), a request already in progress\0".as_ptr()) as *const u8), ((b"drv_cmd_ccx_beacon_req\0".as_ptr()) as *const u8), status);
            ret = ((16 as i32)).wrapping_neg();
            break '__lbl_exit;
        } else {
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_set_ese_beacon_request failed (%d)\0".as_ptr()) as *const u8), ((b"drv_cmd_ccx_beacon_req\0".as_ptr()) as *const u8), status);
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 5213
unsafe extern "C" fn drv_cmd_ccx_plm_req(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut req: *mut plm_req_params = ((__qdf_mem_malloc((424u64), ((b"drv_cmd_ccx_plm_req\0".as_ptr()) as *const u8), (((5222 as i32)) as u32))) as *mut plm_req_params);
    if (!(!(req).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    status = hdd_parse_plm_cmd(command, req);
    if (((0 as u32)) == (status)) {
        (*(req)).vdev_id = (*(link_info)).vdev_id;
        status = sme_set_plm_request((*(hdd_ctx)).mac_handle, req);
    }
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return qdf_status_to_os_return(status);
}

// source line 5248
unsafe extern "C" fn drv_cmd_set_ccx_mode(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ese_mode: u8 = 0 as u8;
    let mut pmkid_modes: pmkid_mode_bits = core::mem::zeroed::<pmkid_mode_bits>();
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        ese_mode = (0 as u8);
        hdd_get_pmkid_modes(hdd_ctx, (((&raw mut (pmkid_modes))) as *mut pmkid_mode_bits));
        mac_handle = (*(hdd_ctx)).mac_handle;
        if (((((((ucfg_cm_get_is_ese_feature_enabled((*(hdd_ctx)).psoc)) as i32)) != 0) && ((((pmkid_mode_bits::__bf_get_fw_okc((((&raw mut (pmkid_modes))) as *const pmkid_mode_bits))) as i32)) != 0))) && ((((ucfg_cm_get_is_ft_feature_enabled((*(hdd_ctx)).psoc)) as i32)) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: OKC/ESE/11R are supported simultaneously hence this operation is not permitted!\0".as_ptr()) as *const u8), ((b"drv_cmd_set_ccx_mode\0".as_ptr()) as *const u8));
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (ese_mode))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed range [%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_ccx_mode\0".as_ptr()) as *const u8), (0 as i32), (1 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to change ese mode = %d\0".as_ptr()) as *const u8), ((ese_mode) as i32));
        sme_update_is_ese_feature_enabled(mac_handle, (*(link_info)).vdev_id, (ese_mode) != 0);
    } // label: exit
    return ret;
    0 as i32
}

// source line 5302
unsafe extern "C" fn drv_cmd_set_mc_rate(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut value: *mut u8 = command;
    let mut target_rate: u32 = (0 as u32);
    value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
    ret = kstrtouint(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (target_rate))) as *mut u32));
    ret = wlan_hdd_set_mc_rate(link_info, ((target_rate) as i32));
    return ret;
}

// source line 5323
unsafe extern "C" fn drv_cmd_max_tx_power(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tx_power: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut selfmac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut dbgid: u32 = 0 as u32;
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    '__lbl_exit: {
        value = command;
        bssid = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (((255 as i32)) as u8);
__init.bytes[1] = (((255 as i32)) as u8);
__init.bytes[2] = (((255 as i32)) as u8);
__init.bytes[3] = (((255 as i32)) as u8);
__init.bytes[4] = (((255 as i32)) as u8);
__init.bytes[5] = (((255 as i32)) as u8);
__init };
        selfmac = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (((255 as i32)) as u8);
__init.bytes[1] = (((255 as i32)) as u8);
__init.bytes[2] = (((255 as i32)) as u8);
__init.bytes[3] = (((255 as i32)) as u8);
__init.bytes[4] = (((255 as i32)) as u8);
__init.bytes[5] = (((255 as i32)) as u8);
__init };
        adapter = (*(link_info)).adapter;
        next_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
        dbgid = (((7 as i32)) as u32);
        ret = hdd_parse_setmaxtxpower_command(value, (((&raw mut (tx_power))) as *mut i32));
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAXTXPOWER command\0".as_ptr()) as *const u8), ((b"drv_cmd_max_tx_power\0".as_ptr()) as *const u8));
            return ret;
        }
        {
            { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"drv_cmd_max_tx_power\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, dbgid); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"drv_cmd_max_tx_power\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), dbgid) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
                if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
                if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32))))) {
                    qdf_copy_macaddr((((&raw mut (bssid))) as *mut qdf_mac_addr), (((((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                } else {
                    sta_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
                    if hdd_cm_is_vdev_associated((*(adapter)).deflink) {
                        qdf_copy_macaddr((((&raw mut (bssid))) as *mut qdf_mac_addr), (((((&raw mut ((*(sta_ctx)).conn_info).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                    }
                }
                qdf_copy_macaddr((((&raw mut (selfmac))) as *mut qdf_mac_addr), (((((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Device mode %d max tx power %d selfMac: %pM bssId: %pM\0".as_ptr()) as *const u8), (*(adapter)).device_mode, tx_power, (((&raw mut (selfmac).bytes)) as *mut u8), (((&raw mut (bssid).bytes)) as *mut u8));
                status = sme_set_max_tx_power((*(hdd_ctx)).mac_handle, bssid, selfmac, ((tx_power) as i8));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set max tx power failed\0".as_ptr()) as *const u8), ((b"drv_cmd_max_tx_power\0".as_ptr()) as *const u8));
                    ret = ((22 as i32)).wrapping_neg();
                    hdd_adapter_dev_put_debug(adapter, dbgid);
                    if !(next_adapter).is_null() {
                        hdd_adapter_dev_put_debug(next_adapter, dbgid);
                    }
                    break '__lbl_exit;
                }
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Set max tx power success\0".as_ptr()) as *const u8));
                hdd_adapter_dev_put_debug(adapter, dbgid);
            }
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 5387
unsafe extern "C" fn drv_cmd_set_dfs_scan_mode(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dfs_scan_mode: u8 = 0 as u8;
    '__lbl_exit: {
        ret = (0 as i32);
        value = command;
        dfs_scan_mode = (((1 as i32)) as u8);
        value = ((value).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize);
        ret = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (dfs_scan_mode))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed range [%d - %d]\0".as_ptr()) as *const u8), ((b"drv_cmd_set_dfs_scan_mode\0".as_ptr()) as *const u8), (0 as i32), (2 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (!(((((((dfs_scan_mode) as i32)) >= ((0 as i32)))) && (((((dfs_scan_mode) as i32)) <= ((2 as i32))))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dfs_scan_mode value %d is out of range (Min: %d Max: %d)\0".as_ptr()) as *const u8), ((b"drv_cmd_set_dfs_scan_mode\0".as_ptr()) as *const u8), ((dfs_scan_mode) as i32), (0 as i32), (2 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to Set DFS Scan Mode = %d\0".as_ptr()) as *const u8), ((dfs_scan_mode) as i32));
        ret = wlan_hdd_enable_dfs_chan_scan(hdd_ctx, ((((dfs_scan_mode) as i32)) != ((0 as i32))));
        if ((ret) < ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: disable/enable DFS channel request was denied\0".as_ptr()) as *const u8), ((b"drv_cmd_set_dfs_scan_mode\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        sme_update_dfs_scan_mode((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, dfs_scan_mode);
    } // label: exit
    return ret;
    0 as i32
}

// source line 5443
unsafe extern "C" fn drv_cmd_get_dfs_scan_mode(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut dfs_scan_mode: u8 = sme_get_dfs_scan_mode((*(hdd_ctx)).mac_handle);
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = (0 as u8);
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), command, ((dfs_scan_mode) as i32))) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_dfs_scan_mode\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 5464
unsafe extern "C" fn drv_cmd_get_link_status(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut value: i32 = wlan_hdd_get_link_status((*(link_info)).adapter);
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), command, value)) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_link_status\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 5563
unsafe extern "C" fn drv_cmd_tdls_secondary_channel_offset(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = command;
    let mut set_value: i32 = 0 as i32;
    { let __old = value; let __nv = __old.wrapping_offset((((command_len) as i32)) as isize); value = __nv; __nv };
    ret = sscanf(((value) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (set_value))) as *mut i32));
    if ((ret) != ((1 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Tdls offchannel offset:%d\0".as_ptr()) as *const u8), set_value);
    ret = hdd_set_tdls_secoffchanneloffset(hdd_ctx, (*(link_info)).adapter, set_value);
    return ret;
}

// source line 5599
unsafe extern "C" fn drv_cmd_tdls_off_channel_mode(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = command;
    let mut set_value: i32 = 0 as i32;
    { let __old = value; let __nv = __old.wrapping_offset((((command_len) as i32)) as isize); value = __nv; __nv };
    ret = sscanf(((value) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (set_value))) as *mut i32));
    if ((ret) != ((1 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Tdls offchannel mode:%d\0".as_ptr()) as *const u8), set_value);
    ret = hdd_set_tdls_offchannelmode(hdd_ctx, (*(link_info)).adapter, set_value);
    return ret;
}

// source line 5636
unsafe extern "C" fn drv_cmd_tdls_off_channel(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = command;
    let mut channel: i32 = 0 as i32;
    let mut reg_state: u32 = 0 as u32;
    let mut ch_freq: u32 = 0 as u32;
    { let __old = value; let __nv = __old.wrapping_offset((((command_len) as i32)) as isize); value = __nv; __nv };
    ret = sscanf(((value) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (channel))) as *mut i32));
    if ((ret) != ((1 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    ch_freq = wlan_reg_legacy_chan_to_freq((*(hdd_ctx)).pdev, ((channel) as u8));
    reg_state = wlan_reg_get_channel_state_for_pwrmode((*(hdd_ctx)).pdev, ch_freq, (0 as i32));
    if ((((((reg_state) == ((((2 as i32)) as u32)))) || (((reg_state) == ((0 as u32)))))) || (((reg_state) == ((((4 as i32)) as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg state of the  channel %d is %d and not supported\0".as_ptr()) as *const u8), ((b"drv_cmd_tdls_off_channel\0".as_ptr()) as *const u8), channel, reg_state);
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Tdls offchannel num: %d\0".as_ptr()) as *const u8), channel);
    ret = hdd_set_tdls_offchannel(hdd_ctx, (*(link_info)).adapter, channel);
    return ret;
}

// source line 5687
unsafe extern "C" fn drv_cmd_tdls_scan(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut value: *mut u8 = command;
    let mut set_value: i32 = 0 as i32;
    { let __old = value; let __nv = __old.wrapping_offset((((command_len) as i32)) as isize); value = __nv; __nv };
    ret = sscanf(((value) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (set_value))) as *mut i32));
    if ((ret) != ((1 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Tdls scan type val: %d\0".as_ptr()) as *const u8), set_value);
    ret = hdd_set_tdls_scan_type(hdd_ctx, set_value);
    return ret;
}

// source line 5711
unsafe extern "C" fn drv_cmd_get_rssi(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut rssi: i8 = (0 as i8);
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = (0 as u8);
    wlan_hdd_get_rssi(link_info, (((&raw mut (rssi))) as *mut i8));
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), command, ((rssi) as i32))) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_rssi\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 5746
unsafe extern "C" fn drv_cmd_get_sap_go_linkspeed(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut link_speed: u32 = (0 as u32);
    let mut extra: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut len: u8 = (0 as u8);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    if (((((*(adapter)).device_mode) == ((((3 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((1 as i32)) as u32))))) {
        ret = wlan_hdd_get_sap_go_peer_linkspeed(link_info, (((&raw mut (link_speed))) as *mut u32), command, command_len);
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link Speed is not allowed in Device mode %s(%d)\0".as_ptr()) as *const u8), ((b"drv_cmd_get_sap_go_linkspeed\0".as_ptr()) as *const u8), qdf_opmode_str((*(adapter)).device_mode), (*(adapter)).device_mode);
        ret = ((524 as i32)).wrapping_neg();
    }
    if (((0 as i32)) != (ret)) {
        return ret;
    }
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (64u64), ((b"%s %d\n\0".as_ptr()) as *const u8), ((b"SOFT-AP LINKSPEED\0".as_ptr()) as *mut u8), link_speed)) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 64])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_sap_go_linkspeed\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 5785
unsafe extern "C" fn drv_cmd_get_linkspeed(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut link_speed: u32 = (0 as u32);
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = (0 as u8);
    ret = wlan_hdd_get_link_speed(link_info, (((&raw mut (link_speed))) as *mut u32));
    if (((0 as i32)) != (ret)) {
        return ret;
    }
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), command, link_speed)) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_linkspeed\0".as_ptr()) as *const u8));
        ret = ((14 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 5824
unsafe extern "C" fn hdd_set_rx_filter(mut adapter: *mut hdd_adapter, mut action: bool, mut pattern: u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut filter: *mut sSirRcvFltMcAddrList = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirRcvFltMcAddrList);
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_set_rx_filter\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (ret)) {
        return ret;
    }
    mac_handle = (*(hdd_ctx)).mac_handle;
    if (!(!(mac_handle).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MAC Handle is NULL\0".as_ptr()) as *const u8), ((b"hdd_set_rx_filter\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(ucfg_pmo_is_mc_addr_list_enabled((*(hdd_ctx)).psoc))) {
        qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: mc addr ini is disabled\0".as_ptr()) as *const u8), ((b"hdd_set_rx_filter\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(action)) {
        (*(adapter)).addr_filter_pattern = pattern;
    } else {
        (*(adapter)).addr_filter_pattern = (0 as u8);
    }
    if (((((((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32)))))) && ((((((*(adapter)).mc_addr_list).mc_cnt) as i32)) != 0))) && ((((hdd_cm_is_vdev_associated((*(adapter)).deflink)) as i32)) != 0)) {
        filter = ((__qdf_mem_malloc((1460u64), ((b"hdd_set_rx_filter\0".as_ptr()) as *const u8), (((5864 as i32)) as u32))) as *mut sSirRcvFltMcAddrList);
        if (!(!(filter).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(filter)).action = ((action) as u8);
        {
            { { let __v: u8 = (0 as u8); i = __v; __v }; { let __v: u8 = (0 as u8); j = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((((*(adapter)).mc_addr_list).mc_cnt) as i32)))) { break '__kf_loop_1; }
                if (!((memcmp((((((((((&raw mut ((*(adapter)).mc_addr_list).addr)) as *mut [u8; 6])).wrapping_offset((i) as isize))) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (pattern))) as *mut u8)) as *const core::ffi::c_void), (((1 as i32)) as u64))) != 0)) {
                    memcpy((((((&raw mut ((*((((&raw mut (*(filter)).multicastAddr)) as *mut qdf_mac_addr)).wrapping_offset((j) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut ((*(adapter)).mc_addr_list).addr)) as *mut [u8; 6])).wrapping_offset((i) as isize))) as *mut u8)) as *const core::ffi::c_void), (6u64));
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"%s RX filter : addr =%pM\0".as_ptr()) as *const u8), (if (((action) as i32)) != 0 { ((b"setting\0".as_ptr()) as *mut u8) } else { ((b"clearing\0".as_ptr()) as *mut u8) }), (((&raw mut ((*((((&raw mut (*(filter)).multicastAddr)) as *mut qdf_mac_addr)).wrapping_offset((j) as isize))).bytes)) as *mut u8));
                    { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                }
                if ((((j) as i32)) == ((240 as i32))) {
                    break '__kf_loop_1;
                }
            }
        }
        (*(filter)).ulMulticastAddrCnt = ((j) as u32);
        sme_8023_multicast_list(mac_handle, (*((*(adapter)).deflink)).vdev_id, filter);
        __qdf_mem_free(((filter) as *mut core::ffi::c_void));
    } else {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"mode %d mc_cnt %d\0".as_ptr()) as *const u8), (*(adapter)).device_mode, ((((*(adapter)).mc_addr_list).mc_cnt) as i32));
    }
    return (0 as i32);
}

// source line 5924
unsafe extern "C" fn hdd_driver_rxfilter_command_handler(mut command: *mut u8, mut adapter: *mut hdd_adapter, mut action: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut r#type: u8 = 0 as u8;
    value = command;
    if (!(action)) {
        value = (command).wrapping_offset(((16 as i32)) as isize);
    } else {
        value = (command).wrapping_offset(((13 as i32)) as isize);
    }
    ret = kstrtou8(((value) as *const u8), (((10 as i32)) as u32), (((&raw mut (r#type))) as *mut u8));
    if ((ret) < ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: kstrtou8 failed invalid input value\0".as_ptr()) as *const u8), ((b"hdd_driver_rxfilter_command_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    match ((((r#type) as i32)) as i128) {
        2 => '__kf_sw_1: {
            ret = hdd_set_rx_filter(adapter, action, (((1 as i32)) as u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Unsupported RXFILTER type %d\0".as_ptr()) as *const u8), ((r#type) as i32));
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 5965
unsafe extern "C" fn drv_cmd_rx_filter_remove(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    return hdd_driver_rxfilter_command_handler(command, (*(link_info)).adapter, ((0 as i32)) != 0);
}

// source line 5982
unsafe extern "C" fn drv_cmd_rx_filter_add(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    return hdd_driver_rxfilter_command_handler(command, (*(link_info)).adapter, ((1 as i32)) != 0);
}

// source line 6002
unsafe extern "C" fn hdd_parse_setantennamode_command(mut value: *const u8) -> i32 {
    let mut in_ptr: *const u8 = value;
    let mut tmp: i32 = 0 as i32;
    let mut v: i32 = 0 as i32;
    let mut arg1: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    in_ptr = ((strnchr(value, strlen(value), (32 as i32))) as *const u8);
    if (!(!(in_ptr).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No argument after the command\0".as_ptr()) as *const u8), ((b"hdd_parse_setantennamode_command\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((32 as i32)) != ((((*(in_ptr))) as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No space after the command\0".as_ptr()) as *const u8), ((b"hdd_parse_setantennamode_command\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    '__kf_loop_1: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
        { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
    }
    if (((0 as i32)) == ((((*(in_ptr))) as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No argument followed by spaces\0".as_ptr()) as *const u8), ((b"hdd_parse_setantennamode_command\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    v = sscanf(in_ptr, ((b"%31s \0".as_ptr()) as *const u8), (((&raw mut (arg1))) as *mut u8));
    if (((1 as i32)) != (v)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: argument retrieval from cmd string failed\0".as_ptr()) as *const u8), ((b"hdd_parse_setantennamode_command\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    v = kstrtos32((((((&raw mut (arg1))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (tmp))) as *mut i32));
    if ((v) < ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: argument string to int conversion failed\0".as_ptr()) as *const u8), ((b"hdd_parse_setantennamode_command\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return tmp;
}

// source line 6055
unsafe extern "C" fn hdd_is_supported_chain_mask_2x2(mut hdd_ctx: *mut hdd_context) -> bool {
    let mut status: u32 = 0 as u32;
    let mut bval: bool = ((0 as i32)) != 0;
    status = ucfg_mlme_get_vht_enable2x2((*(hdd_ctx)).psoc, (((&raw mut (bval))) as *mut bool));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get vht_enable2x2\0".as_ptr()) as *const u8), ((b"hdd_is_supported_chain_mask_2x2\0".as_ptr()) as *const u8));
    }
    return ((if ((((bval) as i32)) == ((1 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 6080
unsafe extern "C" fn hdd_is_supported_chain_mask_1x1(mut hdd_ctx: *mut hdd_context) -> bool {
    let mut status: u32 = 0 as u32;
    let mut bval: bool = ((0 as i32)) != 0;
    status = ucfg_mlme_get_vht_enable2x2((*(hdd_ctx)).psoc, (((&raw mut (bval))) as *mut bool));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get vht_enable2x2\0".as_ptr()) as *const u8), ((b"hdd_is_supported_chain_mask_1x1\0".as_ptr()) as *const u8));
    }
    return ((if (!(bval)) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 6098
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_smps_antenna_mode(mut hdd_ctx: *mut hdd_context, mut mode: i32) -> u32 {
    let mut mac_handle: *mut opaque_mac_handle = (*(hdd_ctx)).mac_handle;
    (*(hdd_ctx)).current_antenna_mode = ((mode) as u32);
    sme_update_user_configured_nss(mac_handle, (((*(hdd_ctx)).current_antenna_mode) as u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Successfully switched to mode: %d x %d\0".as_ptr()) as *const u8), (*(hdd_ctx)).current_antenna_mode, (*(hdd_ctx)).current_antenna_mode);
    return (0 as u32);
}

// source line 6128
unsafe extern "C" fn wlan_hdd_soc_set_antenna_mode_cb(mut status: u32, mut context: *mut core::ffi::c_void) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Status: %d\0".as_ptr()) as *const u8), status);
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: obsolete request\0".as_ptr()) as *const u8), ((b"wlan_hdd_soc_set_antenna_mode_cb\0".as_ptr()) as *const u8));
        return;
    }
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 6146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_antenna_mode(mut link_info: *mut wlan_hdd_link_info, mut mode: i32) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut params: sir_antenna_mode_param = core::mem::zeroed::<sir_antenna_mode_param>();
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    static request_params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (0 as u32);
__init.timeout_ms = (((10000 as i32)) as u32);
__init } };
    '__lbl_exit: {
        '__lbl_request_put: {
            adapter = (*(link_info)).adapter;
            hdd_ctx = (*(adapter)).hdd_ctx;
            ret = (0 as i32);
            request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
            if (((0 as u32)) == (wlan_is_tdls_session_present((*(link_info)).vdev))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"TDLS session exists\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
            match ((mode) as i128) {
                1 => '__kf_sw_1: {
                    (params).num_rx_chains = (((1 as i32)) as u32);
                    (params).num_tx_chains = (((1 as i32)) as u32);
                    break '__kf_sw_1;
                },
                2 => '__kf_sw_1: {
                    (params).num_rx_chains = (((2 as i32)) as u32);
                    (params).num_tx_chains = (((2 as i32)) as u32);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unsupported antenna mode\0".as_ptr()) as *const u8), ((b"hdd_set_antenna_mode\0".as_ptr()) as *const u8));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                },
            }
            if (*(hdd_ctx)).dynamic_nss_chains_support {
                return hdd_set_dynamic_antenna_mode(link_info, (((params).num_rx_chains) as u8), (((params).num_tx_chains) as u8));
            }
            if (((((2 as i32)) == (mode))) && ((!(hdd_is_supported_chain_mask_2x2(hdd_ctx))))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: System does not support 2x2 mode\0".as_ptr()) as *const u8), ((b"hdd_set_antenna_mode\0".as_ptr()) as *const u8));
                ret = ((1 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
            if (((((1 as i32)) == (mode))) && ((((hdd_is_supported_chain_mask_1x1(hdd_ctx)) as i32)) != 0)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: System only supports 1x1 mode\0".as_ptr()) as *const u8), ((b"hdd_set_antenna_mode\0".as_ptr()) as *const u8));
                break '__lbl_exit;
            }
            if (((((0 as u32)) == ((*(adapter)).device_mode))) && ((((policy_mgr_is_sta_active_connection_exists((*(hdd_ctx)).psoc)) as i32)) != 0)) {
                ret = wlan_hdd_tdls_antenna_switch(link_info, ((mode) as u32));
                if (((0 as i32)) != (ret)) {
                    break '__lbl_exit;
                }
            }
            request = osif_request_alloc((((&raw const (request_params))) as *const osif_request_params));
            if (!(!(request).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request Allocation Failure\0".as_ptr()) as *const u8), ((b"hdd_set_antenna_mode\0".as_ptr()) as *const u8));
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
            (params).set_antenna_mode_ctx = osif_request_cookie(request);
            (params).set_antenna_mode_resp = ((wlan_hdd_soc_set_antenna_mode_cb as *const ()) as *mut core::ffi::c_void);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Set antenna mode rx chains: %d tx chains: %d\0".as_ptr()) as *const u8), (params).num_rx_chains, (params).num_tx_chains);
            status = sme_soc_set_antenna_mode((*(hdd_ctx)).mac_handle, (((&raw mut (params))) as *mut sir_antenna_mode_param));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set antenna mode failed status : %d\0".as_ptr()) as *const u8), ((b"hdd_set_antenna_mode\0".as_ptr()) as *const u8), status);
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_request_put;
            }
            ret = osif_request_wait_for_response(request);
            if (ret) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send set antenna mode timed out\0".as_ptr()) as *const u8), ((b"hdd_set_antenna_mode\0".as_ptr()) as *const u8));
                break '__lbl_request_put;
            }
            status = hdd_update_smps_antenna_mode(hdd_ctx, mode);
            if (((0 as u32)) != (status)) {
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_request_put;
            }
            ret = (0 as i32);
        } // label: request_put
        osif_request_put(request);
    } // label: exit
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Set antenna status: %d current mode: %d\0".as_ptr()) as *const u8), ret, (*(hdd_ctx)).current_antenna_mode);
    return ret;
    0 as i32
}

// source line 6257
unsafe extern "C" fn drv_cmd_set_antenna_mode(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut mode: i32 = 0 as i32;
    let mut value: *mut u8 = command;
    mode = hdd_parse_setantennamode_command(((value) as *const u8));
    if ((mode) < ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SETANTENNA command\0".as_ptr()) as *const u8), ((b"drv_cmd_set_antenna_mode\0".as_ptr()) as *const u8));
        return mode;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Processing antenna mode switch to: %d\0".as_ptr()) as *const u8), mode);
    return hdd_set_antenna_mode(link_info, mode);
}

// source line 6288
unsafe extern "C" fn hdd_get_dynamic_antenna_mode(mut antenna_mode: *mut u32, mut dynamic_nss_chains_support: bool, mut vdev: *mut wlan_objmgr_vdev) {
    let mut nss_chains_dynamic_cfg: *mut wlan_mlme_nss_chains = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_nss_chains);
    if (!(dynamic_nss_chains_support)) {
        return;
    }
    nss_chains_dynamic_cfg = ucfg_mlme_get_dynamic_vdev_config(vdev);
    if (!(!(nss_chains_dynamic_cfg).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nss chain dynamic config NULL\0".as_ptr()) as *const u8), ((b"hdd_get_dynamic_antenna_mode\0".as_ptr()) as *const u8));
        return;
    }
    (*(antenna_mode)) = (*((((&raw mut (*(nss_chains_dynamic_cfg)).num_rx_chains)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
}

// source line 6321
#[inline(always)]
unsafe extern "C" fn drv_cmd_get_antenna_mode(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut antenna_mode: u32 = (0 as u32);
    let mut extra: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u8 = (0 as u8);
    let mut vdev: *mut wlan_objmgr_vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"drv_cmd_get_antenna_mode\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"drv_cmd_get_antenna_mode\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    antenna_mode = (*(hdd_ctx)).current_antenna_mode;
    hdd_get_dynamic_antenna_mode((((&raw mut (antenna_mode))) as *mut u32), (*(hdd_ctx)).dynamic_nss_chains_support, vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"drv_cmd_get_antenna_mode\0".as_ptr()) as *const u8));
    len = ((scnprintf((((&raw mut (extra))) as *mut u8), (32u64), ((b"%s %d\0".as_ptr()) as *const u8), command, antenna_mode)) as u8);
    len = (((if (((*(priv_data)).total_len) < (((((len) as i32)).wrapping_add((1 as i32))))) { (*(priv_data)).total_len } else { ((((len) as i32)).wrapping_add((1 as i32))) })) as u8);
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 32])) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_antenna_mode\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Get antenna mode: %d\0".as_ptr()) as *const u8), antenna_mode);
    return (0 as i32);
}

// source line 6359
unsafe extern "C" fn drv_cmd_dummy(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    __qdf_trace_noop((((51 as i32)) as u32), ((b"%s: Ignoring driver command \"%s\"\0".as_ptr()) as *const u8), (((&raw mut (*((*((*(link_info)).adapter)).dev)).name)) as *mut u8), command);
    return (0 as i32);
}

// source line 6373
unsafe extern "C" fn drv_cmd_invalid(mut adapter: *mut hdd_adapter, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((59 as i32)) as u16), (*((*(adapter)).deflink)).vdev_id, (0 as u32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"%s: Unsupported driver command \"%s\"\0".as_ptr()) as *const u8), (((&raw mut (*((*(adapter)).dev)).name)) as *mut u8), command);
    return ((524 as i32)).wrapping_neg();
}

// source line 6396
unsafe extern "C" fn hdd_apply_fcc_constraint(mut hdd_ctx: *mut hdd_context, mut fcc_constraint: bool) -> i32 {
    let mut status: u32 = ucfg_reg_set_fcc_constraint((*(hdd_ctx)).pdev, fcc_constraint);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update tx power for channels 12/13\0".as_ptr()) as *const u8), ((b"hdd_apply_fcc_constraint\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    status = wlan_reg_recompute_current_chan_list((*(hdd_ctx)).psoc, (*(hdd_ctx)).pdev);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update tx power for channels 12/13\0".as_ptr()) as *const u8), ((b"hdd_apply_fcc_constraint\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    return (0 as i32);
}

// source line 6430
unsafe extern "C" fn hdd_apply_fcc_constraint_update_band(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut fcc_constraint: bool, mut dis_6g_keep_sta_cli_conn: bool, mut band_bitmap: u32) -> i32 {
    let mut status: u32 = ucfg_reg_set_fcc_constraint((*(hdd_ctx)).pdev, fcc_constraint);
    if (status) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update tx power for channels 12/13\0".as_ptr()) as *const u8), ((b"hdd_apply_fcc_constraint_update_band\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    status = ucfg_reg_set_keep_6ghz_sta_cli_connection((*(hdd_ctx)).pdev, dis_6g_keep_sta_cli_conn);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update keep sta cli connection\0".as_ptr()) as *const u8), ((b"hdd_apply_fcc_constraint_update_band\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    return hdd_reg_set_band((*((*(link_info)).adapter)).dev, band_bitmap);
}

// source line 6465
unsafe extern "C" fn drv_cmd_set_fcc_channel(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut status_6G: u32 = (0 as u32);
    let mut input_value: i8 = 0 as i8;
    let mut err: i32 = 0 as i32;
    let mut band_bitmap: u32 = (0 as u32);
    let mut curr_band_bitmap: u32 = 0 as u32;
    let mut rf_test_mode: bool = false;
    let mut fcc_constraint: bool = false;
    let mut dis_6g_keep_sta_cli_conn: bool = false;
    let mut modify_band: bool = ((0 as i32)) != 0;
    err = kstrtos8(((((command).wrapping_offset((((command_len) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize)) as *const u8), (((10 as i32)) as u32), (((&raw mut (input_value))) as *mut i8));
    if (err) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error %d parsing userspace fcc parameter\0".as_ptr()) as *const u8), ((b"drv_cmd_set_fcc_channel\0".as_ptr()) as *const u8), err);
        return err;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"input_value = %d\0".as_ptr()) as *const u8), ((input_value) as i32));
    match ((((input_value) as i32)) as i128) {
        -1 => '__kf_sw_1: {
            fcc_constraint = ((0 as i32)) != 0;
            dis_6g_keep_sta_cli_conn = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            fcc_constraint = ((1 as i32)) != 0;
            dis_6g_keep_sta_cli_conn = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            fcc_constraint = ((1 as i32)) != 0;
            dis_6g_keep_sta_cli_conn = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            fcc_constraint = ((0 as i32)) != 0;
            dis_6g_keep_sta_cli_conn = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalie input value\0".as_ptr()) as *const u8), ((b"drv_cmd_set_fcc_channel\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        },
    }
    status = ucfg_mlme_is_rf_test_mode_enabled((*(hdd_ctx)).psoc, (((&raw mut (rf_test_mode))) as *mut bool));
    if (!((((0 as u32)) == (status_6G)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get rf test mode failed\0".as_ptr()) as *const u8), ((b"drv_cmd_set_fcc_channel\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    if (!(rf_test_mode)) {
        status = ucfg_reg_get_band((*(hdd_ctx)).pdev, (((&raw mut (curr_band_bitmap))) as *mut u32));
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get band\0".as_ptr()) as *const u8), ((b"drv_cmd_set_fcc_channel\0".as_ptr()) as *const u8));
            return qdf_status_to_os_return(status);
        }
        if dis_6g_keep_sta_cli_conn {
            { let __old = band_bitmap; let __nv = (__old | ((((3 as u64)) as u32))); band_bitmap = __nv; __nv };
        } else {
            if wlan_reg_is_6ghz_supported((*(hdd_ctx)).psoc) {
                band_bitmap = (((7 as u64)) as u32);
            } else {
                band_bitmap = curr_band_bitmap;
            }
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Current band bitmap = %d, set band bitmap = %d\0".as_ptr()) as *const u8), curr_band_bitmap, band_bitmap);
        if ((band_bitmap) != (curr_band_bitmap)) {
            modify_band = ((1 as i32)) != 0;
        }
        if ((((((ucfg_reg_is_fcc_constraint_set((*(hdd_ctx)).pdev)) as i32)) == (((fcc_constraint) as i32)))) && (((((ucfg_reg_get_keep_6ghz_sta_cli_connection((*(hdd_ctx)).pdev)) as i32)) == (((dis_6g_keep_sta_cli_conn) as i32))))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Same FCC constraint and band bitmap value\0".as_ptr()) as *const u8));
            return (0 as i32);
        } else {
            if modify_band {
                return hdd_apply_fcc_constraint_update_band(link_info, hdd_ctx, fcc_constraint, dis_6g_keep_sta_cli_conn, band_bitmap);
            }
        }
    } else {
        if ((((ucfg_reg_is_fcc_constraint_set((*(hdd_ctx)).pdev)) as i32)) == (((fcc_constraint) as i32))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Same FCC constraint value\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
    }
    return hdd_apply_fcc_constraint(hdd_ctx, fcc_constraint);
}

// source line 6590
unsafe extern "C" fn hdd_parse_set_channel_switch_command(mut value: *mut u8, mut chan_number: *mut u32, mut chan_bw: *mut u32) -> i32 {
    let mut in_ptr: *const u8 = ((value) as *const u8);
    let mut ret: i32 = 0 as i32;
    in_ptr = ((strnchr(((value) as *const u8), strlen(((value) as *const u8)), (32 as i32))) as *const u8);
    if (!(!(in_ptr).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No argument after the command\0".as_ptr()) as *const u8), ((b"hdd_parse_set_channel_switch_command\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((32 as i32)) != ((((*(in_ptr))) as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No space after the command \0".as_ptr()) as *const u8), ((b"hdd_parse_set_channel_switch_command\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    '__kf_loop_1: while (((((32 as i32)) == ((((*(in_ptr))) as i32)))) && ((((0 as i32)) != ((((*(in_ptr))) as i32))))) {
        { let __old = in_ptr; let __nv = (__old).wrapping_offset(1); in_ptr = __nv; __old };
    }
    if (((0 as i32)) == ((((*(in_ptr))) as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No argument followed by spaces\0".as_ptr()) as *const u8), ((b"hdd_parse_set_channel_switch_command\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = sscanf(in_ptr, ((b"%u %u\0".as_ptr()) as *const u8), chan_number, chan_bw);
    if ((ret) != ((2 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Arguments retrieval from cmd string failed\0".as_ptr()) as *const u8), ((b"hdd_parse_set_channel_switch_command\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 6644
unsafe extern "C" fn drv_cmd_set_channel_switch(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut status: i32 = 0 as i32;
    let mut chan_number: u32 = (0 as u32);
    let mut chan_bw: u32 = (0 as u32);
    let mut value: *mut u8 = command;
    let mut width: u32 = 0 as u32;
    if (((((*(adapter)).device_mode) != ((((3 as i32)) as u32)))) && ((((*(adapter)).device_mode) != ((((1 as i32)) as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: IOCTL CHANNEL_SWITCH not supported for mode %d\0".as_ptr()) as *const u8), ((b"drv_cmd_set_channel_switch\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
        return ((22 as i32)).wrapping_neg();
    }
    if (!((qdf_atomic_test_bit((1 as i32), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *mut u64))) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP not started\0".as_ptr()) as *const u8), ((b"drv_cmd_set_channel_switch\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = hdd_parse_set_channel_switch_command(value, (((&raw mut (chan_number))) as *mut u32), (((&raw mut (chan_bw))) as *mut u32));
    if (status) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid CHANNEL_SWITCH command\0".as_ptr()) as *const u8), ((b"drv_cmd_set_channel_switch\0".as_ptr()) as *const u8));
        return status;
    }
    if ((((((((chan_bw) != ((((20 as i32)) as u32)))) && (((chan_bw) != ((((40 as i32)) as u32)))))) && (((chan_bw) != ((((80 as i32)) as u32)))))) && (((chan_bw) != ((((160 as i32)) as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BW %d is not allowed for CHANNEL_SWITCH\0".as_ptr()) as *const u8), ((b"drv_cmd_set_channel_switch\0".as_ptr()) as *const u8), chan_bw);
        return ((22 as i32)).wrapping_neg();
    }
    if ((chan_bw) == ((((160 as i32)) as u32))) {
        width = (((3 as i32)) as u32);
    } else {
        if ((chan_bw) == ((((80 as i32)) as u32))) {
            width = (((2 as i32)) as u32);
        } else {
            if ((chan_bw) == ((((40 as i32)) as u32))) {
                width = (((1 as i32)) as u32);
            } else {
                width = (0 as u32);
            }
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"CH:%d BW:%d\0".as_ptr()) as *const u8), chan_number, chan_bw);
    wlan_hdd_set_sap_csa_reason((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, (((2 as i32)) as u8));
    if ((chan_number) <= (((wlan_reg_max_5ghz_ch_num()) as u32))) {
        chan_number = wlan_reg_legacy_chan_to_freq((*(hdd_ctx)).pdev, ((chan_number) as u8));
    }
    status = hdd_softap_set_channel_change(link_info, ((chan_number) as i32), (0 as u32), width, (0 as u32), ((0 as i32)) != 0, ((1 as i32)) != 0);
    if (status) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set channel change fail\0".as_ptr()) as *const u8), ((b"drv_cmd_set_channel_switch\0".as_ptr()) as *const u8));
        return status;
    }
    return (0 as i32);
}

// source line 6709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_free_cache_channels(mut hdd_ctx: *mut hdd_context) {
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (!(!((*(hdd_ctx)).original_channels).is_null())) {
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(hdd_ctx)).cache_channel_lock)) as *mut qdf_lock_s));
    (*((*(hdd_ctx)).original_channels)).num_channels = (0 as u32);
    if !((*((*(hdd_ctx)).original_channels)).channel_info).is_null() {
        __qdf_mem_free((((*((*(hdd_ctx)).original_channels)).channel_info) as *mut core::ffi::c_void));
        (*((*(hdd_ctx)).original_channels)).channel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_cache_channel_info);
    }
    __qdf_mem_free((((*(hdd_ctx)).original_channels) as *mut core::ffi::c_void));
    (*(hdd_ctx)).original_channels = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_cache_channels);
    qdf_mutex_release((((&raw mut (*(hdd_ctx)).cache_channel_lock)) as *mut qdf_lock_s));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 6738
unsafe extern "C" fn hdd_alloc_chan_cache(mut hdd_ctx: *mut hdd_context, mut num_chan: i32) -> i32 {
    (*(hdd_ctx)).original_channels = ((__qdf_mem_malloc((16u64), ((b"hdd_alloc_chan_cache\0".as_ptr()) as *const u8), (((6741 as i32)) as u32))) as *mut hdd_cache_channels);
    if (!(!((*(hdd_ctx)).original_channels).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*((*(hdd_ctx)).original_channels)).num_channels = ((num_chan) as u32);
    (*((*(hdd_ctx)).original_channels)).channel_info = ((__qdf_mem_malloc(((((num_chan) as u64)).wrapping_mul((12u64))), ((b"hdd_alloc_chan_cache\0".as_ptr()) as *const u8), (((6748 as i32)) as u32))) as *mut hdd_cache_channel_info);
    if (!(!((*((*(hdd_ctx)).original_channels)).channel_info).is_null())) {
        (*((*(hdd_ctx)).original_channels)).num_channels = (0 as u32);
        __qdf_mem_free((((*(hdd_ctx)).original_channels) as *mut core::ffi::c_void));
        (*(hdd_ctx)).original_channels = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_cache_channels);
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 6767
unsafe extern "C" fn check_disable_channels(mut hdd_ctx: *mut hdd_context, mut operating_freq: u32) -> bool {
    let mut num_channels: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    if (((((!(!(hdd_ctx).is_null()))) || ((!(!((*(hdd_ctx)).original_channels).is_null()))))) || ((!(!((*((*(hdd_ctx)).original_channels)).channel_info).is_null())))) {
        return ((0 as i32)) != 0;
    }
    qdf_mutex_acquire((((&raw mut (*(hdd_ctx)).cache_channel_lock)) as *mut qdf_lock_s));
    num_channels = (*((*(hdd_ctx)).original_channels)).num_channels;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_channels))) { break '__kf_loop_1; }
            if ((operating_freq) == (((*((*((*(hdd_ctx)).original_channels)).channel_info).wrapping_offset((i) as isize))).freq)) {
                qdf_mutex_release((((&raw mut (*(hdd_ctx)).cache_channel_lock)) as *mut qdf_lock_s));
                return ((1 as i32)) != 0;
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(hdd_ctx)).cache_channel_lock)) as *mut qdf_lock_s));
    return ((0 as i32)) != 0;
}

// source line 6801
unsafe extern "C" fn disconnect_sta_and_restart_sap(mut hdd_ctx: *mut hdd_context, mut reason: u32) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut status: u32 = 0 as u32;
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut ch_list: [u32; 102] = core::mem::zeroed::<[u32; 102]>();
    let mut ch_count: u32 = 0 as u32;
    let mut is_valid_chan_present: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
                ch_count = (0 as u32);
                is_valid_chan_present = ((1 as i32)) != 0;
                if (!(!(hdd_ctx).is_null())) {
                    return;
                }
                hdd_check_and_disconnect_sta_on_invalid_channel(hdd_ctx, reason);
                status = policy_mgr_get_valid_chans((*(hdd_ctx)).psoc, (((&raw mut (ch_list))) as *mut u32), (((&raw mut (ch_count))) as *mut u32));
                if (((((0 as u32)) != (status))) || ((!((ch_count) != 0)))) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"No valid channels present, stop the SAPs\0".as_ptr()) as *const u8));
                    is_valid_chan_present = ((0 as i32)) != 0;
                }
                status = hdd_get_front_adapter(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(((!(adapter).is_null()) && (((status) == ((0 as u32))))))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if (((__hdd_validate_adapter(adapter, ((b"disconnect_sta_and_restart_sap\0".as_ptr()) as *const u8))) != 0) || ((((*(adapter)).device_mode) != ((((1 as i32)) as u32))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                ap_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx);
                if (!(is_valid_chan_present)) {
                    wlan_hdd_stop_sap((*(adapter)).deflink);
                } else {
                    if check_disable_channels(hdd_ctx, (*(ap_ctx)).operating_chan_freq) {
                        policy_mgr_check_sap_restart((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id);
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next_adapter
            2 => {
                status = hdd_get_next_adapter(hdd_ctx, adapter, (((&raw mut (next))) as *mut *mut hdd_adapter));
                adapter = next;
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 6855
unsafe extern "C" fn hdd_check_chan_and_fill_freq(mut pdev: *mut wlan_objmgr_pdev, mut in_chan: *mut u32, mut freq: *mut u32) -> bool {
    if (((((((*(in_chan))) >= ((0 as u32)))) && ((((*(in_chan))) < ((((15 as i32)) as u32)))))) || ((((((*(in_chan))) >= ((((36 as i32)) as u32)))) && ((((*(in_chan))) <= ((((184 as i32)) as u32))))))) {
        (*(freq)) = wlan_reg_legacy_chan_to_freq(pdev, (((*(in_chan))) as u8));
    } else {
        if (((((((wlan_reg_is_24ghz_ch_freq((*(in_chan)))) as i32)) != 0) || ((((wlan_reg_is_5ghz_ch_freq((*(in_chan)))) as i32)) != 0))) || ((((wlan_reg_is_6ghz_chan_freq((((*(in_chan))) as u16))) as i32)) != 0)) {
            (*(freq)) = (*(in_chan));
            (*(in_chan)) = ((wlan_reg_freq_to_chan(pdev, (*(in_chan)))) as u32);
        } else {
            return ((0 as i32)) != 0;
        }
    }
    return ((1 as i32)) != 0;
}

// source line 6892
unsafe extern "C" fn hdd_parse_disable_chan_cmd(mut adapter: *mut hdd_adapter, mut ptr: *mut u8) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut param: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut j: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut temp_int: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut num_channels: i32 = 0 as i32;
    let mut chan_freq_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut is_command_repeated: bool = false;
    let mut freq: u32 = 0 as u32;
    '__lbl_parse_failed: {
        '__lbl_mem_alloc_failed: {
            hdd_ctx = (*(adapter)).hdd_ctx;
            ret = (0 as i32);
            chan_freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            is_command_repeated = ((0 as i32)) != 0;
            freq = (0 as u32);
            if (!(!(hdd_ctx).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD Context is NULL\0".as_ptr()) as *const u8), ((b"hdd_parse_disable_chan_cmd\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            param = strnchr(((ptr) as *const u8), strlen(((ptr) as *const u8)), (32 as i32));
            if (!(!(param).is_null())) {
                return ((22 as i32)).wrapping_neg();
            } else {
                if (((32 as i32)) != ((((*(param))) as i32))) {
                    return ((22 as i32)).wrapping_neg();
                }
            }
            { let __old = param; let __nv = (__old).wrapping_offset(1); param = __nv; __old };
            '__kf_loop_1: while (((((32 as i32)) == ((((*(param))) as i32)))) && ((((0 as i32)) != ((((*(param))) as i32))))) {
                { let __old = param; let __nv = (__old).wrapping_offset(1); param = __nv; __old };
            }
            if (((0 as i32)) == ((((*(param))) as i32))) {
                return ((22 as i32)).wrapping_neg();
            }
            if ((sscanf(((param) as *const u8), ((b"%d \0".as_ptr()) as *const u8), (((&raw mut (temp_int))) as *mut i32))) != ((1 as i32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cannot get number of channels from input\0".as_ptr()) as *const u8), ((b"hdd_parse_disable_chan_cmd\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if ((((temp_int) < ((0 as i32)))) || (((temp_int) > ((102 as i32))))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Number of channel received\0".as_ptr()) as *const u8), ((b"hdd_parse_disable_chan_cmd\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Number of channel to disable are: %d\0".as_ptr()) as *const u8), temp_int);
            if (!((temp_int) != 0)) {
                wlan_hdd_restore_channels(hdd_ctx);
                return (0 as i32);
            }
            qdf_mutex_acquire((((&raw mut (*(hdd_ctx)).cache_channel_lock)) as *mut qdf_lock_s));
            if (!(!((*(hdd_ctx)).original_channels).is_null())) {
                if (hdd_alloc_chan_cache(hdd_ctx, temp_int)) != 0 {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_mem_alloc_failed;
                }
            } else {
                if (((*((*(hdd_ctx)).original_channels)).num_channels) != (((temp_int) as u32))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Number of channels\0".as_ptr()) as *const u8), ((b"hdd_parse_disable_chan_cmd\0".as_ptr()) as *const u8));
                    ret = ((22 as i32)).wrapping_neg();
                    is_command_repeated = ((1 as i32)) != 0;
                    break '__lbl_parse_failed;
                } else {
                    is_command_repeated = ((1 as i32)) != 0;
                }
            }
            num_channels = temp_int;
            chan_freq_list = ((__qdf_mem_malloc(((((num_channels) as u64)).wrapping_mul((4u64))), ((b"hdd_parse_disable_chan_cmd\0".as_ptr()) as *const u8), (((6964 as i32)) as u32))) as *mut u32);
            if (!(!(chan_freq_list).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (num_channels))) { break '__kf_loop_2; }
                    param = strpbrk(((param) as *const u8), ((b" \0".as_ptr()) as *const u8));
                    if (!(!(param).is_null())) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid No of channel provided in the list\0".as_ptr()) as *const u8), ((b"hdd_parse_disable_chan_cmd\0".as_ptr()) as *const u8));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_parse_failed;
                    }
                    { let __old = param; let __nv = (__old).wrapping_offset(1); param = __nv; __old };
                    '__kf_loop_3: while (((((32 as i32)) == ((((*(param))) as i32)))) && ((((0 as i32)) != ((((*(param))) as i32))))) {
                        { let __old = param; let __nv = (__old).wrapping_offset(1); param = __nv; __old };
                    }
                    if (((0 as i32)) == ((((*(param))) as i32))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No channel is provided in the list\0".as_ptr()) as *const u8), ((b"hdd_parse_disable_chan_cmd\0".as_ptr()) as *const u8));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_parse_failed;
                    }
                    if ((sscanf(((param) as *const u8), ((b"%d \0".as_ptr()) as *const u8), (((&raw mut (temp_int))) as *mut i32))) != ((1 as i32))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cannot read channel number\0".as_ptr()) as *const u8), ((b"hdd_parse_disable_chan_cmd\0".as_ptr()) as *const u8));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_parse_failed;
                    }
                    if (!(hdd_check_chan_and_fill_freq((*(hdd_ctx)).pdev, (((((&raw mut (temp_int))) as *mut i32)) as *mut u32), (((&raw mut (freq))) as *mut u32)))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid channel number received\0".as_ptr()) as *const u8), ((b"hdd_parse_disable_chan_cmd\0".as_ptr()) as *const u8));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_parse_failed;
                    }
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"channel[%d] = %d Frequency[%d] = %d\0".as_ptr()) as *const u8), j, temp_int, j, freq);
                    (*(chan_freq_list).wrapping_offset((j) as isize)) = freq;
                }
            }
            param = strpbrk(((param) as *const u8), ((b" \0".as_ptr()) as *const u8));
            if !(param).is_null() {
                '__kf_loop_4: while (((((32 as i32)) == ((((*(param))) as i32)))) && ((((0 as i32)) != ((((*(param))) as i32))))) {
                    { let __old = param; let __nv = (__old).wrapping_offset(1); param = __nv; __old };
                }
                if (((0 as i32)) != ((((*(param))) as i32))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid argument received\0".as_ptr()) as *const u8), ((b"hdd_parse_disable_chan_cmd\0".as_ptr()) as *const u8));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_parse_failed;
                }
            }
            if (!(is_command_repeated)) {
                {
                    j = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (num_channels))) { break '__kf_loop_5; }
                        ((*((*((*(hdd_ctx)).original_channels)).channel_info).wrapping_offset((j) as isize))).freq = (*(chan_freq_list).wrapping_offset((j) as isize));
                    }
                }
                ucfg_reg_cache_channel_freq_state((*(hdd_ctx)).pdev, chan_freq_list, ((num_channels) as u32));
            } else {
                {
                    i = (0 as i32);
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (num_channels))) { break '__kf_loop_6; }
                        {
                            j = (0 as i32);
                            let mut __kf_first_7: bool = true;
                            '__kf_loop_7: loop {
                                if __kf_first_7 { __kf_first_7 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((j) < (num_channels))) { break '__kf_loop_7; }
                                if ((((*((*((*(hdd_ctx)).original_channels)).channel_info).wrapping_offset((i) as isize))).freq) == ((*(chan_freq_list).wrapping_offset((j) as isize)))) {
                                    break '__kf_loop_7;
                                }
                            }
                        }
                        if ((j) == (num_channels)) {
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_parse_failed;
                        }
                    }
                }
                ret = (0 as i32);
            }
        } // label: mem_alloc_failed
        if !(chan_freq_list).is_null() {
            __qdf_mem_free(((chan_freq_list) as *mut core::ffi::c_void));
        }
        qdf_mutex_release((((&raw mut (*(hdd_ctx)).cache_channel_lock)) as *mut qdf_lock_s));
        if (((!(is_command_repeated))) && (!((*(hdd_ctx)).original_channels).is_null())) {
            ret = wlan_hdd_disable_channels(hdd_ctx);
            if (ret) != 0 {
                return ret;
            }
            disconnect_sta_and_restart_sap(hdd_ctx, (((65527 as i32)) as u32));
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
        return ret;
    } // label: parse_failed
    if (!(is_command_repeated)) {
        wlan_hdd_free_cache_channels(hdd_ctx);
    }
    if !(chan_freq_list).is_null() {
        __qdf_mem_free(((chan_freq_list) as *mut core::ffi::c_void));
    }
    qdf_mutex_release((((&raw mut (*(hdd_ctx)).cache_channel_lock)) as *mut qdf_lock_s));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
    0 as i32
}

// source line 7083
unsafe extern "C" fn drv_cmd_set_disable_chan_list(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    return hdd_parse_disable_chan_cmd((*(link_info)).adapter, command);
}

// source line 7100
unsafe extern "C" fn hdd_get_disable_ch_list(mut hdd_ctx: *mut hdd_context, mut buf: *mut u8, mut buf_len: u32) -> i32 {
    let mut ch_list: *mut hdd_cache_channel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_cache_channel_info);
    let mut i: u8 = 0 as u8;
    let mut num_ch: u8 = 0 as u8;
    let mut len: i32 = (0 as i32);
    qdf_mutex_acquire((((&raw mut (*(hdd_ctx)).cache_channel_lock)) as *mut qdf_lock_s));
    if ((((!((*(hdd_ctx)).original_channels).is_null()) && (((*((*(hdd_ctx)).original_channels)).num_channels) != 0))) && (!((*((*(hdd_ctx)).original_channels)).channel_info).is_null())) {
        num_ch = (((*((*(hdd_ctx)).original_channels)).num_channels) as u8);
        len = scnprintf(buf, ((buf_len) as u64), ((b"%s %hhu\0".as_ptr()) as *const u8), ((b"GET_DISABLE_CHANNEL_LIST\0".as_ptr()) as *mut u8), ((num_ch) as i32));
        ch_list = (*((*(hdd_ctx)).original_channels)).channel_info;
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as i32)) < (((num_ch) as i32)))) && (((((len) as u32)) < (((buf_len).wrapping_sub((((1 as i32)) as u32)))))))) { break '__kf_loop_1; }
                { let __old = len; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((len) as isize), ((((buf_len).wrapping_sub(((len) as u32)))) as u64), ((b" %d\0".as_ptr()) as *const u8), ((wlan_reg_freq_to_chan((*(hdd_ctx)).pdev, ((*(ch_list).wrapping_offset((i) as isize))).freq)) as i32))); len = __nv; __nv };
            }
        }
    }
    qdf_mutex_release((((&raw mut (*(hdd_ctx)).cache_channel_lock)) as *mut qdf_lock_s));
    return len;
}

// source line 7128
unsafe extern "C" fn drv_cmd_get_disable_chan_list(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut extra: [u8; 512] = { let mut __init: [u8; 512] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut max_len: i32 = 0 as i32;
    let mut copied_length: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to get disable Channels list\0".as_ptr()) as *const u8));
    max_len = (((if (((((*(priv_data)).total_len) as u64)) < ((512u64))) { (((*(priv_data)).total_len) as u64) } else { (512u64) })) as i32);
    copied_length = hdd_get_disable_ch_list(hdd_ctx, (((&raw mut (extra))) as *mut u8), ((max_len) as u32));
    if ((copied_length) == ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: disable channel list is not yet programmed\0".as_ptr()) as *const u8), ((b"drv_cmd_get_disable_chan_list\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), (((((&raw mut (extra))) as *mut [u8; 512])) as *const core::ffi::c_void), ((((copied_length).wrapping_add((1 as i32)))) as u64))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_disable_chan_list\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"data:%s\0".as_ptr()) as *const u8), (((&raw mut (extra))) as *mut u8));
    return (0 as i32);
}

// source line 7179
unsafe extern "C" fn drv_cmd_get_ani_level(mut link_info: *mut wlan_hdd_link_info, mut hdd_ctx: *mut hdd_context, mut command: *mut u8, mut command_len: u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut extra: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut copied_length: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut temp_int: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut param: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut num_freqs: u8 = 0 as u8;
    let mut num_recv_channels: u8 = 0 as u8;
    let mut parsed_freqs: [u32; 20] = core::mem::zeroed::<[u32; 20]>();
    let mut ani: [wmi_host_ani_level_event; 20] = core::mem::zeroed::<[wmi_host_ani_level_event; 20]>();
    let mut user_size: u64 = 0 as u64;
    '__lbl_parse_failed: {
        '__lbl_free: {
            adapter = (*(link_info)).adapter;
            copied_length = (0 as i32);
            ret = (0 as i32);
            user_size = (((*(priv_data)).total_len) as u64);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Received Command to get ANI level\0".as_ptr()) as *const u8));
            param = strnchr(((command) as *const u8), strlen(((command) as *const u8)), (32 as i32));
            if (!(!(param).is_null())) {
                return ((22 as i32)).wrapping_neg();
            } else {
                if (((32 as i32)) != ((((*(param))) as i32))) {
                    return ((22 as i32)).wrapping_neg();
                }
            }
            { let __old = param; let __nv = (__old).wrapping_offset(1); param = __nv; __old };
            '__kf_loop_1: while (((((32 as i32)) == ((((*(param))) as i32)))) && ((((0 as i32)) != ((((*(param))) as i32))))) {
                { let __old = param; let __nv = (__old).wrapping_offset(1); param = __nv; __old };
            }
            if (((0 as i32)) == ((((*(param))) as i32))) {
                return ((22 as i32)).wrapping_neg();
            }
            if ((sscanf(((param) as *const u8), ((b"%d \0".as_ptr()) as *const u8), (((&raw mut (temp_int))) as *mut i32))) != ((1 as i32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cannot get number of freq from input\0".as_ptr()) as *const u8), ((b"drv_cmd_get_ani_level\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if ((((temp_int) < ((0 as i32)))) || (((temp_int) > ((20 as i32))))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Number of channel received\0".as_ptr()) as *const u8), ((b"drv_cmd_get_ani_level\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Number of freq to fetch ANI level are: %d\0".as_ptr()) as *const u8), temp_int);
            if (!((temp_int) != 0)) {
                return (0 as i32);
            }
            num_freqs = ((temp_int) as u8);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (((num_freqs) as i32)))) { break '__kf_loop_2; }
                    param = strpbrk(((param) as *const u8), ((b" \0".as_ptr()) as *const u8));
                    if (!(!(param).is_null())) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid No of freq provided in the list\0".as_ptr()) as *const u8), ((b"drv_cmd_get_ani_level\0".as_ptr()) as *const u8));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_parse_failed;
                    }
                    { let __old = param; let __nv = (__old).wrapping_offset(1); param = __nv; __old };
                    '__kf_loop_3: while (((((32 as i32)) == ((((*(param))) as i32)))) && ((((0 as i32)) != ((((*(param))) as i32))))) {
                        { let __old = param; let __nv = (__old).wrapping_offset(1); param = __nv; __old };
                    }
                    if (((0 as i32)) == ((((*(param))) as i32))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No freq is provided in the list\0".as_ptr()) as *const u8), ((b"drv_cmd_get_ani_level\0".as_ptr()) as *const u8));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_parse_failed;
                    }
                    if ((sscanf(((param) as *const u8), ((b"%d \0".as_ptr()) as *const u8), (((&raw mut (temp_int))) as *mut i32))) != ((1 as i32))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cannot read freq number\0".as_ptr()) as *const u8), ((b"drv_cmd_get_ani_level\0".as_ptr()) as *const u8));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_parse_failed;
                    }
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"channel_freq[%d] = %d\0".as_ptr()) as *const u8), j, temp_int);
                    (*((((&raw mut (parsed_freqs))) as *mut u32)).wrapping_offset((j) as isize)) = ((temp_int) as u32);
                }
            }
            param = strpbrk(((param) as *const u8), ((b" \0".as_ptr()) as *const u8));
            if !(param).is_null() {
                '__kf_loop_4: while (((((32 as i32)) == ((((*(param))) as i32)))) && ((((0 as i32)) != ((((*(param))) as i32))))) {
                    { let __old = param; let __nv = (__old).wrapping_offset(1); param = __nv; __old };
                }
                if (((0 as i32)) != ((((*(param))) as i32))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid argument received\0".as_ptr()) as *const u8), ((b"drv_cmd_get_ani_level\0".as_ptr()) as *const u8));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_parse_failed;
                }
            }
            qdf_mem_zero((((((&raw mut (ani))) as *mut wmi_host_ani_level_event)) as *mut core::ffi::c_void), (((160u64)) as u32));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"num_freq: %d\0".as_ptr()) as *const u8), ((num_freqs) as i32));
            if (((0 as u32)) != (wlan_hdd_get_ani_level(adapter, (((&raw mut (ani))) as *mut wmi_host_ani_level_event), (((&raw mut (parsed_freqs))) as *mut u32), num_freqs))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to retrieve ani level\0".as_ptr()) as *const u8), ((b"drv_cmd_get_ani_level\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            extra = ((__qdf_mem_malloc(user_size, ((b"drv_cmd_get_ani_level\0".as_ptr()) as *const u8), (((7289 as i32)) as u32))) as *mut u8);
            if (!(!(extra).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_parse_failed;
            }
            {
                num_recv_channels = (0 as u8);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = num_recv_channels; let __nv = (__old).wrapping_add(1); num_recv_channels = __nv; __old }; }
                    if !(((((((num_recv_channels) as i32)) < (((num_freqs) as i32)))) && ((((*((((&raw mut (ani))) as *mut wmi_host_ani_level_event)).wrapping_offset((num_recv_channels) as isize))).chan_freq) != 0))) { break '__kf_loop_5; }
                }
            }
            {
                j = (0 as i32);
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (((num_recv_channels) as i32)))) { break '__kf_loop_6; }
                    if ((((*((((&raw mut (ani))) as *mut wmi_host_ani_level_event)).wrapping_offset((j) as isize))).ani_level) > ((((9 as i32)) as u32))) {
                        continue '__kf_loop_6;
                    }
                    { let __old = copied_length; let __nv = __old.wrapping_add(scnprintf((extra).wrapping_offset((copied_length) as isize), ((user_size).wrapping_sub(((copied_length) as u64))), ((b"%d:%d\n\0".as_ptr()) as *const u8), ((*((((&raw mut (ani))) as *mut wmi_host_ani_level_event)).wrapping_offset((j) as isize))).chan_freq, ((*((((&raw mut (ani))) as *mut wmi_host_ani_level_event)).wrapping_offset((j) as isize))).ani_level)); copied_length = __nv; __nv };
                }
            }
            if ((copied_length) == ((0 as i32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ANI level not fetched\0".as_ptr()) as *const u8), ((b"drv_cmd_get_ani_level\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_free;
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"data: %s\0".as_ptr()) as *const u8), extra);
            if (copy_to_user((((*(priv_data)).buf) as *mut core::ffi::c_void), ((extra) as *const core::ffi::c_void), ((((copied_length).wrapping_add((1 as i32)))) as u64))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to copy data to user buffer\0".as_ptr()) as *const u8), ((b"drv_cmd_get_ani_level\0".as_ptr()) as *const u8));
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_free;
            }
        } // label: free
        __qdf_mem_free(((extra) as *mut core::ffi::c_void));
    } // label: parse_failed
    return ret;
    0 as i32
}

// source line 7541
unsafe extern "C" fn hdd_drv_cmd_process(mut link_info: *mut wlan_hdd_link_info, mut cmd: *mut u8, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut i: i32 = 0 as i32;
    let mut cmd_num_total: i32 = (((91 as u64)) as i32);
    let mut cmd_i: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut handler: Option<unsafe extern "C" fn(*mut wlan_hdd_link_info, *mut hdd_context, *mut u8, u8, *mut hdd_priv_data) -> i32> = (Option::<unsafe extern "C" fn(*mut wlan_hdd_link_info, *mut hdd_context, *mut u8, u8, *mut hdd_priv_data) -> i32>::None);
    let mut len: i32 = (0 as i32);
    let mut cmd_len: i32 = (0 as i32);
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut args: bool = false;
    if (((!(!(cmd).is_null()))) || ((!(!(priv_data).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: at least 1 param is NULL\0".as_ptr()) as *const u8), ((b"hdd_drv_cmd_process\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ptr = strchrnul(((cmd) as *const u8), (32 as i32));
    cmd_len = ((((((((ptr) as usize as isize).wrapping_sub((cmd) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as i32);
    hdd_ctx = (*(adapter)).hdd_ctx;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (cmd_num_total))) { break '__kf_loop_1; }
            cmd_i = ((((*((((&raw const (hdd_drv_cmds))) as *const hdd_drv_cmd)).wrapping_offset((i) as isize))).cmd) as *mut u8);
            handler = ((*((((&raw const (hdd_drv_cmds))) as *const hdd_drv_cmd)).wrapping_offset((i) as isize))).handler;
            len = ((strlen(((cmd_i) as *const u8))) as i32);
            args = ((*((((&raw const (hdd_drv_cmds))) as *const hdd_drv_cmd)).wrapping_offset((i) as isize))).args;
            if (!((handler).is_some())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no. %d handler is NULL\0".as_ptr()) as *const u8), ((b"hdd_drv_cmd_process\0".as_ptr()) as *const u8), i);
                return ((22 as i32)).wrapping_neg();
            }
            if ((((len) == (cmd_len))) && (((strncasecmp(((cmd) as *const u8), ((cmd_i) as *const u8), ((len) as u64))) == ((0 as i32))))) {
                if (((((args) as i32)) != 0) && ((drv_cmd_validate(cmd, len)) != 0)) {
                    return ((22 as i32)).wrapping_neg();
                }
                return ((handler).unwrap_unchecked())(link_info, hdd_ctx, cmd, ((len) as u8), priv_data);
            }
        }
    }
    return drv_cmd_invalid(adapter, hdd_ctx, cmd, ((len) as u8), priv_data);
}

// source line 7599
unsafe extern "C" fn hdd_driver_command(mut link_info: *mut wlan_hdd_link_info, mut priv_data: *mut hdd_priv_data) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut command: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    '__lbl_exit: {
        adapter = (*(link_info)).adapter;
        command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ret = (0 as i32);
        hdd_ctx = (*(adapter)).hdd_ctx;
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"hdd_driver_command\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        ret = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_driver_command\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            return ret;
        }
        if (((*(hdd_ctx)).driver_status) == ((((2 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Driver module is closed; command can not be processed\0".as_ptr()) as *const u8), ((b"hdd_driver_command\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(priv_data)).total_len) <= ((0 as i32)))) || ((((*(priv_data)).total_len) > ((8192 as i32))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Invalid priv_data.total_len: %d!!!\0".as_ptr()) as *const u8), ((b"hdd_driver_command\0".as_ptr()) as *const u8), (*(priv_data)).total_len);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        command = ((__qdf_mem_malloc((((((*(priv_data)).total_len).wrapping_add((1 as i32)))) as u64), ((b"hdd_driver_command\0".as_ptr()) as *const u8), (((7637 as i32)) as u32))) as *mut u8);
        if (!(!(command).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (copy_from_user(((command) as *mut core::ffi::c_void), (((*(priv_data)).buf) as *const core::ffi::c_void), (((*(priv_data)).total_len) as u64))) != 0 {
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*(command).wrapping_offset(((*(priv_data)).total_len) as isize)) = (0 as u8);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"%s: %s\0".as_ptr()) as *const u8), (((&raw mut (*((*(adapter)).dev)).name)) as *mut u8), command);
        ret = hdd_drv_cmd_process(link_info, command, priv_data);
    } // label: exit
    if !(command).is_null() {
        __qdf_mem_free(((command) as *mut core::ffi::c_void));
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
    0 as i32
}

// source line 7690
#[inline(always)]
unsafe extern "C" fn hdd_driver_compat_ioctl(mut link_info: *mut wlan_hdd_link_info, mut data: *mut core::ffi::c_void) -> i32 {
    return (0 as i32);
}

// source line 7698
unsafe extern "C" fn hdd_driver_ioctl(mut link_info: *mut wlan_hdd_link_info, mut data: *mut core::ffi::c_void) -> i32 {
    let mut priv_data: hdd_priv_data = core::mem::zeroed::<hdd_priv_data>();
    let mut ret: i32 = (0 as i32);
    if (copy_from_user((((((&raw mut (priv_data))) as *mut hdd_priv_data)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), (16u64))) != 0 {
        ret = ((14 as i32)).wrapping_neg();
    } else {
        ret = hdd_driver_command(link_info, (((&raw mut (priv_data))) as *mut hdd_priv_data));
    }
    return ret;
}

// source line 7734
unsafe extern "C" fn __hdd_ioctl(mut dev: *mut net_device, mut data: *mut core::ffi::c_void, mut cmd: i32) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
        if ((dev) != ((*(adapter)).dev)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD adapter/dev inconsistency\0".as_ptr()) as *const u8), ((b"__hdd_ioctl\0".as_ptr()) as *const u8));
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (!(!(data).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid data cmd: %d\0".as_ptr()) as *const u8), ((b"__hdd_ioctl\0".as_ptr()) as *const u8), cmd);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
            if (((35325 as i32)) == (cmd)) {
                ret = wlan_hdd_qcmbr_unified_ioctl(adapter, data);
                break '__lbl_exit;
            }
        }
        hdd_ctx = (*(adapter)).hdd_ctx;
        ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_ioctl\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            break '__lbl_exit;
        }
        match ((cmd) as i128) {
            35313 => '__kf_sw_1: {
                if in_compat_syscall() {
                    ret = hdd_driver_compat_ioctl((*(adapter)).deflink, data);
                } else {
                    ret = hdd_driver_ioctl((*(adapter)).deflink, data);
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: unknown ioctl %d\0".as_ptr()) as *const u8), ((b"__hdd_ioctl\0".as_ptr()) as *const u8), cmd);
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
        }
    } // label: exit
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
    0 as i32
}

// source line 7784
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ioctl(mut net_dev: *mut net_device, mut ifr: *mut ifreq, mut cmd: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_ioctl\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __hdd_ioctl(net_dev, ((*(ifr)).ifr_ifru).ifru_data, cmd);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_ioctl\0".as_ptr()) as *const u8));
    return errno;
}

// source line 7800
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_dev_private_ioctl(mut dev: *mut net_device, mut ifr: *mut ifreq, mut data: *mut core::ffi::c_void, mut cmd: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start(dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_dev_private_ioctl\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __hdd_ioctl(dev, data, cmd);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_dev_private_ioctl\0".as_ptr()) as *const u8));
    return errno;
}

