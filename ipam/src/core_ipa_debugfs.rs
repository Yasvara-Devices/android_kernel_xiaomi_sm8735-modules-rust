// ===========================================================================
// LAYER 1: Module Core Logic — ipa_debugfs
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_debugfs.c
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
    pub static mut ipa_eth_clients_strings: [*const u8; 7] = unsafe { { let mut __init: [*const u8; 7] = core::mem::zeroed();
__init[0] = ((b"AQC107\0".as_ptr()) as *const u8);
__init[1] = ((b"AQC113\0".as_ptr()) as *const u8);
__init[2] = ((b"RTK8111K\0".as_ptr()) as *const u8);
__init[3] = ((b"RTK8125B\0".as_ptr()) as *const u8);
__init[4] = ((b"NTN\0".as_ptr()) as *const u8);
__init[5] = ((b"NTN3\0".as_ptr()) as *const u8);
__init[6] = ((b"EMAC\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ipa3_event_name: [*const u8; 58] = unsafe { { let mut __init: [*const u8; 58] = core::mem::zeroed();
__init[0] = ((b"WLAN_CLIENT_CONNECT\0".as_ptr()) as *const u8);
__init[1] = ((b"WLAN_CLIENT_DISCONNECT\0".as_ptr()) as *const u8);
__init[2] = ((b"WLAN_CLIENT_POWER_SAVE_MODE\0".as_ptr()) as *const u8);
__init[3] = ((b"WLAN_CLIENT_NORMAL_MODE\0".as_ptr()) as *const u8);
__init[4] = ((b"SW_ROUTING_ENABLE\0".as_ptr()) as *const u8);
__init[5] = ((b"SW_ROUTING_DISABLE\0".as_ptr()) as *const u8);
__init[6] = ((b"WLAN_AP_CONNECT\0".as_ptr()) as *const u8);
__init[7] = ((b"WLAN_AP_DISCONNECT\0".as_ptr()) as *const u8);
__init[8] = ((b"WLAN_STA_CONNECT\0".as_ptr()) as *const u8);
__init[9] = ((b"WLAN_STA_DISCONNECT\0".as_ptr()) as *const u8);
__init[10] = ((b"WLAN_CLIENT_CONNECT_EX\0".as_ptr()) as *const u8);
__init[11] = ((b"WLAN_SWITCH_TO_SCC\0".as_ptr()) as *const u8);
__init[12] = ((b"WLAN_SWITCH_TO_MCC\0".as_ptr()) as *const u8);
__init[13] = ((b"WLAN_WDI_ENABLE\0".as_ptr()) as *const u8);
__init[14] = ((b"WLAN_WDI_DISABLE\0".as_ptr()) as *const u8);
__init[15] = ((b"WAN_UPSTREAM_ROUTE_ADD\0".as_ptr()) as *const u8);
__init[16] = ((b"WAN_UPSTREAM_ROUTE_DEL\0".as_ptr()) as *const u8);
__init[17] = ((b"WAN_EMBMS_CONNECT\0".as_ptr()) as *const u8);
__init[18] = ((b"WAN_XLAT_CONNECT\0".as_ptr()) as *const u8);
__init[19] = ((b"ECM_CONNECT\0".as_ptr()) as *const u8);
__init[20] = ((b"ECM_DISCONNECT\0".as_ptr()) as *const u8);
__init[21] = ((b"IPA_TETHERING_STATS_UPDATE_STATS\0".as_ptr()) as *const u8);
__init[22] = ((b"IPA_TETHERING_STATS_UPDATE_NETWORK_STATS\0".as_ptr()) as *const u8);
__init[23] = ((b"IPA_QUOTA_REACH\0".as_ptr()) as *const u8);
__init[24] = ((b"IPA_SSR_BEFORE_SHUTDOWN\0".as_ptr()) as *const u8);
__init[25] = ((b"IPA_SSR_AFTER_POWERUP\0".as_ptr()) as *const u8);
__init[26] = ((b"ADD_VLAN_IFACE\0".as_ptr()) as *const u8);
__init[27] = ((b"DEL_VLAN_IFACE\0".as_ptr()) as *const u8);
__init[28] = ((b"ADD_L2TP_VLAN_MAPPING\0".as_ptr()) as *const u8);
__init[29] = ((b"DEL_L2TP_VLAN_MAPPING\0".as_ptr()) as *const u8);
__init[30] = ((b"IPA_PER_CLIENT_STATS_CONNECT_EVENT\0".as_ptr()) as *const u8);
__init[31] = ((b"IPA_PER_CLIENT_STATS_DISCONNECT_EVENT\0".as_ptr()) as *const u8);
__init[32] = ((b"ADD_BRIDGE_VLAN_MAPPING\0".as_ptr()) as *const u8);
__init[33] = ((b"DEL_BRIDGE_VLAN_MAPPING\0".as_ptr()) as *const u8);
__init[34] = ((b"WLAN_FWR_SSR_BEFORE_SHUTDOWN\0".as_ptr()) as *const u8);
__init[35] = ((b"IPA_GSB_CONNECT\0".as_ptr()) as *const u8);
__init[36] = ((b"IPA_GSB_DISCONNECT\0".as_ptr()) as *const u8);
__init[37] = ((b"IPA_COALESCE_ENABLE\0".as_ptr()) as *const u8);
__init[38] = ((b"IPA_COALESCE_DISABLE\0".as_ptr()) as *const u8);
__init[39] = ((b"IPA_SET_MTU\0".as_ptr()) as *const u8);
__init[40] = ((b"WIGIG_CLIENT_CONNECT\0".as_ptr()) as *const u8);
__init[41] = ((b"WIGIG_FST_SWITCH\0".as_ptr()) as *const u8);
__init[42] = ((b"IPA_PDN_DEFAULT_MODE_CONFIG\0".as_ptr()) as *const u8);
__init[43] = ((b"IPA_PDN_IP_COLLISION_MODE_CONFIG\0".as_ptr()) as *const u8);
__init[44] = ((b"IPA_PDN_IP_PASSTHROUGH_MODE_CONFIG\0".as_ptr()) as *const u8);
__init[45] = ((b"IPA_MAC_FLT_EVENT\0".as_ptr()) as *const u8);
__init[46] = ((b"IPA_SOCKV5_ADD\0".as_ptr()) as *const u8);
__init[47] = ((b"IPA_SOCKV5_DEL\0".as_ptr()) as *const u8);
__init[48] = ((b"IPA_SW_FLT_EVENT\0".as_ptr()) as *const u8);
__init[49] = ((b"IPA_PKT_THRESHOLD_EVENT\0".as_ptr()) as *const u8);
__init[50] = ((b"IPA_MOVE_NAT_TABLE\0".as_ptr()) as *const u8);
__init[51] = ((b"IPA_EoGRE_UP_EVENT\0".as_ptr()) as *const u8);
__init[52] = ((b"IPA_EoGRE_DOWN_EVENT\0".as_ptr()) as *const u8);
__init[53] = ((b"IPA_IPPT_SW_FLT_EVENT\0".as_ptr()) as *const u8);
__init[54] = ((b"IPA_MACSEC_ADD_EVENT\0".as_ptr()) as *const u8);
__init[55] = ((b"IPA_MACSEC_DEL_EVENT\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ipa3_hdr_l2_type_name: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"IPA_HDR_L2_NONE\0".as_ptr()) as *const u8);
__init[1] = ((b"IPA_HDR_L2_ETHERNET_II\0".as_ptr()) as *const u8);
__init[2] = ((b"IPA_HDR_L2_802_3\0".as_ptr()) as *const u8);
__init[3] = ((b"IPA_HDR_L2_802_1Q\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ipa3_hdr_proc_type_name: [*const u8; 13] = unsafe { { let mut __init: [*const u8; 13] = core::mem::zeroed();
__init[0] = ((b"IPA_HDR_PROC_NONE\0".as_ptr()) as *const u8);
__init[1] = ((b"IPA_HDR_PROC_ETHII_TO_ETHII\0".as_ptr()) as *const u8);
__init[2] = ((b"IPA_HDR_PROC_ETHII_TO_802_3\0".as_ptr()) as *const u8);
__init[3] = ((b"IPA_HDR_PROC_802_3_TO_ETHII\0".as_ptr()) as *const u8);
__init[4] = ((b"IPA_HDR_PROC_802_3_TO_802_3\0".as_ptr()) as *const u8);
__init[5] = ((b"IPA_HDR_PROC_L2TP_HEADER_ADD\0".as_ptr()) as *const u8);
__init[6] = ((b"IPA_HDR_PROC_L2TP_HEADER_REMOVE\0".as_ptr()) as *const u8);
__init[7] = ((b"IPA_HDR_PROC_ETHII_TO_ETHII_EX\0".as_ptr()) as *const u8);
__init[8] = ((b"IPA_HDR_PROC_L2TP_UDP_HEADER_ADD\0".as_ptr()) as *const u8);
__init[9] = ((b"IPA_HDR_PROC_L2TP_UDP_HEADER_REMOVE\0".as_ptr()) as *const u8);
__init[10] = ((b"IPA_HDR_PROC_SET_DSCP\0".as_ptr()) as *const u8);
__init[11] = ((b"IPA_HDR_PROC_EoGRE_HEADER_ADD\0".as_ptr()) as *const u8);
__init[12] = ((b"IPA_HDR_PROC_EoGRE_HEADER_REMOVE\0".as_ptr()) as *const u8);
__init } };
    pub static mut dent: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static mut dent_eth: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static mut dbg_buff: [u8; 4097] = [0 as u8; 4097];
    pub static mut active_clients_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    pub static mut ep_reg_idx: i8 = 0 as i8;
    pub static mut ipa_ipc_low_buff: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    pub static debugfs_files: [ipa3_debugfs_file; 52] = unsafe { { let mut __init: [ipa3_debugfs_file; 52] = core::mem::zeroed();
__init[0].name = ((b"gen_reg\0".as_ptr()) as *const u8);
__init[0].mode = (((292 as i32)) as u16);
__init[0].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[0].fops.read = Some(ipa3_read_gen_reg);
__init[1].name = ((b"active_clients\0".as_ptr()) as *const u8);
__init[1].mode = (((436 as i32)) as u16);
__init[1].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].fops.read = Some(ipa3_print_active_clients_log);
__init[1].fops.write = Some(ipa3_clear_active_clients_log);
__init[2].name = ((b"ep_reg\0".as_ptr()) as *const u8);
__init[2].mode = (((436 as i32)) as u16);
__init[2].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].fops.read = Some(ipa3_read_ep_reg);
__init[2].fops.write = Some(ipa3_write_ep_reg);
__init[3].name = ((b"keep_awake\0".as_ptr()) as *const u8);
__init[3].mode = (((436 as i32)) as u16);
__init[3].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].fops.read = Some(ipa3_read_keep_awake);
__init[3].fops.write = Some(ipa3_write_keep_awake);
__init[4].name = ((b"mpm_ring_size_dl\0".as_ptr()) as *const u8);
__init[4].mode = (((436 as i32)) as u16);
__init[4].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].fops.read = Some(ipa3_read_mpm_ring_size_dl);
__init[4].fops.write = Some(ipa3_write_mpm_ring_size_dl);
__init[5].name = ((b"mpm_ring_size_ul\0".as_ptr()) as *const u8);
__init[5].mode = (((436 as i32)) as u16);
__init[5].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].fops.read = Some(ipa3_read_mpm_ring_size_ul);
__init[5].fops.write = Some(ipa3_write_mpm_ring_size_ul);
__init[6].name = ((b"mpm_uc_thresh\0".as_ptr()) as *const u8);
__init[6].mode = (((436 as i32)) as u16);
__init[6].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].fops.read = Some(ipa3_read_mpm_uc_thresh);
__init[6].fops.write = Some(ipa3_write_mpm_uc_thresh);
__init[7].name = ((b"mpm_teth_aggr_size\0".as_ptr()) as *const u8);
__init[7].mode = (((436 as i32)) as u16);
__init[7].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].fops.read = Some(ipa3_read_mpm_teth_aggr_size);
__init[7].fops.write = Some(ipa3_write_mpm_teth_aggr_size);
__init[8].name = ((b"set_clk_idx\0".as_ptr()) as *const u8);
__init[8].mode = (((436 as i32)) as u16);
__init[8].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].fops.write = Some(ipa3_set_clk_index);
__init[9].name = ((b"holb\0".as_ptr()) as *const u8);
__init[9].mode = (((144 as i32)) as u16);
__init[9].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[9].fops.write = Some(ipa3_write_ep_holb);
__init[10].name = ((b"holb_monitor_client_param\0".as_ptr()) as *const u8);
__init[10].mode = (((144 as i32)) as u16);
__init[10].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[10].fops.write = Some(ipa3_write_holb_monitor_client);
__init[11].name = ((b"holb_monitor_client_add_del\0".as_ptr()) as *const u8);
__init[11].mode = (((144 as i32)) as u16);
__init[11].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[11].fops.write = Some(ipa3_write_holb_monitor_client_add_del);
__init[12].name = ((b"holb_events\0".as_ptr()) as *const u8);
__init[12].mode = (((292 as i32)) as u16);
__init[12].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[12].fops.read = Some(ipa3_read_holb_events);
__init[13].name = ((b"hdr\0".as_ptr()) as *const u8);
__init[13].mode = (((292 as i32)) as u16);
__init[13].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[13].fops.read = Some(ipa3_read_hdr);
__init[14].name = ((b"proc_ctx\0".as_ptr()) as *const u8);
__init[14].mode = (((292 as i32)) as u16);
__init[14].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[14].fops.read = Some(ipa3_read_proc_ctx);
__init[15].name = ((b"ip4_rt\0".as_ptr()) as *const u8);
__init[15].mode = (((292 as i32)) as u16);
__init[15].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[15].fops.read = Some(ipa3_read_rt);
__init[15].fops.open = Some(ipa3_open_dbg);
__init[16].name = ((b"ip4_rt_hw\0".as_ptr()) as *const u8);
__init[16].mode = (((292 as i32)) as u16);
__init[16].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[16].fops.read = Some(ipa3_read_rt_hw);
__init[16].fops.open = Some(ipa3_open_dbg);
__init[17].name = ((b"ip6_rt\0".as_ptr()) as *const u8);
__init[17].mode = (((292 as i32)) as u16);
__init[17].data = (((1 as i32)) as *mut core::ffi::c_void);
__init[17].fops.read = Some(ipa3_read_rt);
__init[17].fops.open = Some(ipa3_open_dbg);
__init[18].name = ((b"ip6_rt_hw\0".as_ptr()) as *const u8);
__init[18].mode = (((292 as i32)) as u16);
__init[18].data = (((1 as i32)) as *mut core::ffi::c_void);
__init[18].fops.read = Some(ipa3_read_rt_hw);
__init[18].fops.open = Some(ipa3_open_dbg);
__init[19].name = ((b"ip4_flt\0".as_ptr()) as *const u8);
__init[19].mode = (((292 as i32)) as u16);
__init[19].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[19].fops.read = Some(ipa3_read_flt);
__init[19].fops.open = Some(ipa3_open_dbg);
__init[20].name = ((b"ip4_flt_hw\0".as_ptr()) as *const u8);
__init[20].mode = (((292 as i32)) as u16);
__init[20].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[20].fops.read = Some(ipa3_read_flt_hw);
__init[20].fops.open = Some(ipa3_open_dbg);
__init[21].name = ((b"ip6_flt\0".as_ptr()) as *const u8);
__init[21].mode = (((292 as i32)) as u16);
__init[21].data = (((1 as i32)) as *mut core::ffi::c_void);
__init[21].fops.read = Some(ipa3_read_flt);
__init[21].fops.open = Some(ipa3_open_dbg);
__init[22].name = ((b"ip6_flt_hw\0".as_ptr()) as *const u8);
__init[22].mode = (((292 as i32)) as u16);
__init[22].data = (((1 as i32)) as *mut core::ffi::c_void);
__init[22].fops.read = Some(ipa3_read_flt_hw);
__init[22].fops.open = Some(ipa3_open_dbg);
__init[23].name = ((b"stats\0".as_ptr()) as *const u8);
__init[23].mode = (((292 as i32)) as u16);
__init[23].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[23].fops.read = Some(ipa3_read_stats);
__init[24].name = ((b"wstats\0".as_ptr()) as *const u8);
__init[24].mode = (((292 as i32)) as u16);
__init[24].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[24].fops.read = Some(ipa3_read_wstats);
__init[25].name = ((b"odlstats\0".as_ptr()) as *const u8);
__init[25].mode = (((292 as i32)) as u16);
__init[25].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[25].fops.read = Some(ipa3_read_odlstats);
__init[26].name = ((b"page_recycle_stats\0".as_ptr()) as *const u8);
__init[26].mode = (((292 as i32)) as u16);
__init[26].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[26].fops.read = Some(ipa3_read_page_recycle_stats);
__init[27].name = ((b"lan_coal_stats\0".as_ptr()) as *const u8);
__init[27].mode = (((292 as i32)) as u16);
__init[27].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[27].fops.read = Some(ipa3_read_lan_coal_stats);
__init[28].name = ((b"cache_recycle_stats\0".as_ptr()) as *const u8);
__init[28].mode = (((292 as i32)) as u16);
__init[28].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[28].fops.read = Some(ipa3_read_cache_recycle_stats);
__init[29].name = ((b"wdi\0".as_ptr()) as *const u8);
__init[29].mode = (((292 as i32)) as u16);
__init[29].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[29].fops.read = Some(ipa3_read_wdi);
__init[30].name = ((b"ntn\0".as_ptr()) as *const u8);
__init[30].mode = (((292 as i32)) as u16);
__init[30].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[30].fops.read = Some(ipa3_read_ntn);
__init[31].name = ((b"dbg_cnt\0".as_ptr()) as *const u8);
__init[31].mode = (((436 as i32)) as u16);
__init[31].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[31].fops.read = Some(ipa3_read_dbg_cnt);
__init[31].fops.write = Some(ipa3_write_dbg_cnt);
__init[32].name = ((b"msg\0".as_ptr()) as *const u8);
__init[32].mode = (((292 as i32)) as u16);
__init[32].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[32].fops.read = Some(ipa3_read_msg);
__init[33].name = ((b"ip4_nat\0".as_ptr()) as *const u8);
__init[33].mode = (((292 as i32)) as u16);
__init[33].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[33].fops.read = Some(ipa3_read_nat4);
__init[34].name = ((b"ipv6ct\0".as_ptr()) as *const u8);
__init[34].mode = (((292 as i32)) as u16);
__init[34].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[34].fops.read = Some(ipa3_read_ipv6ct);
__init[35].name = ((b"pm_stats\0".as_ptr()) as *const u8);
__init[35].mode = (((292 as i32)) as u16);
__init[35].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[35].fops.read = Some(ipa3_pm_read_stats);
__init[36].name = ((b"pm_ex_stats\0".as_ptr()) as *const u8);
__init[36].mode = (((292 as i32)) as u16);
__init[36].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[36].fops.read = Some(ipa3_pm_ex_read_stats);
__init[37].name = ((b"status_stats\0".as_ptr()) as *const u8);
__init[37].mode = (((292 as i32)) as u16);
__init[37].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[37].fops.read = Some(ipa_status_stats_read);
__init[38].name = ((b"enable_low_prio_print\0".as_ptr()) as *const u8);
__init[38].mode = (((144 as i32)) as u16);
__init[38].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[38].fops.write = Some(ipa3_enable_ipc_low);
__init[39].name = ((b"ipa_dump_regs\0".as_ptr()) as *const u8);
__init[39].mode = (((292 as i32)) as u16);
__init[39].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[39].fops.read = Some(ipa3_read_ipahal_regs);
__init[40].name = ((b"wdi_gsi_stats\0".as_ptr()) as *const u8);
__init[40].mode = (((292 as i32)) as u16);
__init[40].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[40].fops.read = Some(ipa3_read_wdi_gsi_stats);
__init[41].name = ((b"wdi3_gsi_stats\0".as_ptr()) as *const u8);
__init[41].mode = (((292 as i32)) as u16);
__init[41].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[41].fops.read = Some(ipa3_read_wdi3_gsi_stats);
__init[42].name = ((b"11ad_gsi_stats\0".as_ptr()) as *const u8);
__init[42].mode = (((292 as i32)) as u16);
__init[42].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[42].fops.read = Some(ipa3_read_11ad_gsi_stats);
__init[43].name = ((b"aqc_gsi_stats\0".as_ptr()) as *const u8);
__init[43].mode = (((292 as i32)) as u16);
__init[43].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[43].fops.read = Some(ipa3_read_aqc_gsi_stats);
__init[44].name = ((b"mhip_gsi_stats\0".as_ptr()) as *const u8);
__init[44].mode = (((292 as i32)) as u16);
__init[44].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[44].fops.read = Some(ipa3_read_mhip_gsi_stats);
__init[45].name = ((b"usb_gsi_stats\0".as_ptr()) as *const u8);
__init[45].mode = (((292 as i32)) as u16);
__init[45].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[45].fops.read = Some(ipa3_read_usb_gsi_stats);
__init[46].name = ((b"app_clk_vote_cnt\0".as_ptr()) as *const u8);
__init[46].mode = (((292 as i32)) as u16);
__init[46].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[46].fops.read = Some(ipa3_read_app_clk_vote);
__init[47].name = ((b"page_poll_threshold\0".as_ptr()) as *const u8);
__init[47].mode = (((436 as i32)) as u16);
__init[47].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[47].fops.read = Some(ipa3_read_page_poll_threshold);
__init[47].fops.write = Some(ipa3_write_page_poll_threshold);
__init[48].name = ((b"move_nat_table_to_ddr\0".as_ptr()) as *const u8);
__init[48].mode = (((144 as i32)) as u16);
__init[48].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[48].fops.write = Some(ipa3_write_nat_table_move);
__init[49].name = ((b"page_wq_reschd_time\0".as_ptr()) as *const u8);
__init[49].mode = (((436 as i32)) as u16);
__init[49].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[49].fops.read = Some(ipa3_read_page_wq_reschd_time);
__init[49].fops.write = Some(ipa3_write_page_wq_reschd_time);
__init[50].name = ((b"ipa_max_napi_sort_page_thrshld\0".as_ptr()) as *const u8);
__init[50].mode = (((436 as i32)) as u16);
__init[50].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[50].fops.read = Some(ipa3_read_ipa_max_napi_sort_page_thrshld);
__init[50].fops.write = Some(ipa3_write_ipa_max_napi_sort_page_thrshld);
__init[51].name = ((b"ipa_loopback_on_ipa\0".as_ptr()) as *const u8);
__init[51].mode = (((292 as i32)) as u16);
__init[51].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[51].fops.read = Some(ipa3_perform_loopback);
__init } };
    pub static fops_ipa_eth_status: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(ipa3_eth_read_status);
__init } };
    pub static fops_ipa_eth_stats: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(ipa3_eth_read_perf_status);
__init.open = Some(ipa3_open_dbg);
__init } };
    pub static fops_ipa_eth_client_status: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(ipa3_eth_read_err_status);
__init.open = Some(ipa3_open_dbg);
__init } };
}
use __globals::ipa_eth_clients_strings;
pub use __globals::ipa3_event_name;
pub use __globals::ipa3_hdr_l2_type_name;
pub use __globals::ipa3_hdr_proc_type_name;
use __globals::dent;
use __globals::dent_eth;
use __globals::dbg_buff;
use __globals::active_clients_buf;
use __globals::ep_reg_idx;
use __globals::ipa_ipc_low_buff;
use __globals::debugfs_files;
use __globals::fops_ipa_eth_status;
use __globals::fops_ipa_eth_stats;
use __globals::fops_ipa_eth_client_status;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_debugfs_get_root: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_debugfs_get_root ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_eth_debugfs_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_eth_debugfs_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_eth_debugfs_add_node: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_eth_debugfs_add_node ; .previous");

// source line 145
unsafe extern "C" fn ipa3_read_gen_reg(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = 0 as i32;
    let mut smem_sz: ipahal_reg_shared_mem_size = core::mem::zeroed::<ipahal_reg_shared_mem_size>();
    memset((((((&raw mut (smem_sz))) as *mut ipahal_reg_shared_mem_size)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (153 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_read_gen_reg\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    ipahal_read_reg_fields((((63 as i32)) as u32), (((((&raw mut (smem_sz))) as *mut ipahal_reg_shared_mem_size)) as *mut core::ffi::c_void));
    nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"IPA_VERSION=0x%x\nIPA_COMP_HW_VERSION=0x%x\nIPA_ROUTE=0x%x\nIPA_SHARED_MEM_RESTRICTED=0x%x\nIPA_SHARED_MEM_SIZE=0x%x\nIPA_QTIME_TIMESTAMP_CFG=0x%x\nIPA_TIMERS_PULSE_GRAN_CFG=0x%x\nIPA_TIMERS_XO_CLK_DIV_CFG=0x%x\n\0".as_ptr()) as *const u8), ipahal_read_reg((((12 as i32)) as u32)), ipahal_read_reg((((15 as i32)) as u32)), ipahal_read_reg((0 as u32)), (smem_sz).shared_mem_baddr, (smem_sz).shared_mem_sz, ipahal_read_reg((((100 as i32)) as u32)), ipahal_read_reg((((101 as i32)) as u32)), ipahal_read_reg((((102 as i32)) as u32)));
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (174 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_read_gen_reg\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 179
unsafe extern "C" fn ipa3_write_ep_holb(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut holb: ipa_ep_cfg_holb = core::mem::zeroed::<ipa_ep_cfg_holb>();
    let mut en: u32 = 0 as u32;
    let mut tmr_val: u32 = 0 as u32;
    let mut ep_idx: u32 = 0 as u32;
    let mut missing: u64 = 0 as u64;
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((count) >= ((4097u64))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    missing = copy_from_user((((((&raw mut (dbg_buff))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count);
    if (missing) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
    sptr = (((&raw mut (dbg_buff))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (ep_idx))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (en))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (tmr_val))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (holb).en = ((en) as u16);
    (holb).tmr_val = tmr_val;
    ipa3_cfg_ep_holb(ep_idx, (((((&raw mut (holb))) as *mut ipa_ep_cfg_holb)) as *const ipa_ep_cfg_holb));
    return ((count) as i64);
}

// source line 226
unsafe extern "C" fn ipa3_write_holb_monitor_client(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut holb_client: ipa_uc_holb_client_info = core::mem::zeroed::<ipa_uc_holb_client_info>();
    let mut max_stuck_cnt: u32 = 0 as u32;
    let mut gsi_ch: u16 = 0 as u16;
    let mut set_client: u8 = 0 as u8;
    let mut missing: u64 = 0 as u64;
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((count) >= ((4097u64))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    missing = copy_from_user((((((&raw mut (dbg_buff))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count);
    if (missing) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
    sptr = (((&raw mut (dbg_buff))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou16(((token) as *const u8), (0 as u32), (((&raw mut (gsi_ch))) as *mut u16))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (max_stuck_cnt))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou8(((token) as *const u8), (0 as u32), (((&raw mut (set_client))) as *mut u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (holb_client).gsi_chan_hdl = gsi_ch;
    (holb_client).debugfs_param = (set_client) != 0;
    (holb_client).max_stuck_cnt = max_stuck_cnt;
    (holb_client).action_mask = (((3 as i32)) as u32);
    (holb_client).ee = (0 as u8);
    ipa3_set_holb_client_by_ch(holb_client);
    return ((count) as i64);
}

// source line 277
unsafe extern "C" fn ipa3_write_holb_monitor_client_add_del(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut max_stuck_cnt: u32 = 0 as u32;
    let mut action_mask: u32 = 0 as u32;
    let mut gsi_ch: u16 = 0 as u16;
    let mut ee: u8 = 0 as u8;
    let mut add_client: u8 = 0 as u8;
    let mut missing: u64 = 0 as u64;
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((count) >= ((4097u64))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    missing = copy_from_user((((((&raw mut (dbg_buff))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count);
    if (missing) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
    sptr = (((&raw mut (dbg_buff))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou16(((token) as *const u8), (0 as u32), (((&raw mut (gsi_ch))) as *mut u16))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (action_mask))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (max_stuck_cnt))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou8(((token) as *const u8), (0 as u32), (((&raw mut (ee))) as *mut u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou8(((token) as *const u8), (0 as u32), (((&raw mut (add_client))) as *mut u8))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (add_client) != 0 {
        ipa3_uc_client_add_holb_monitor(gsi_ch, action_mask, max_stuck_cnt, ee);
    } else {
        ipa3_uc_client_del_holb_monitor(gsi_ch, ee);
    }
    return ((count) as i64);
}

// source line 337
unsafe extern "C" fn ipa3_write_ep_reg(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut option: i8 = 0 as i8;
    let mut ret: i32 = kstrtos8_from_user(buf, count, (0 as u32), (((&raw mut (option))) as *mut i8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if ((((option) as u32)) >= ((*(ipa3_ctx)).ipa_num_pipes)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d bad pipe specified %u\n\0".as_ptr()) as *const u8), ((b"ipa3_write_ep_reg\0".as_ptr()) as *const u8), (348 as i32), ((option) as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad pipe specified %u\n\0".as_ptr()) as *const u8), ((b"ipa3_write_ep_reg\0".as_ptr()) as *const u8), (348 as i32), ((option) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad pipe specified %u\n\0".as_ptr()) as *const u8), ((b"ipa3_write_ep_reg\0".as_ptr()) as *const u8), (348 as i32), ((option) as i32));
                    }
                }
            }
        }
        return ((count) as i64);
    }
    ep_reg_idx = option;
    return ((count) as i64);
}

// source line 362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _ipa_read_ep_reg_v3_0(mut buf: *mut u8, mut max_len: i32, mut pipe: i32) -> i32 {
    return scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"IPA_ENDP_INIT_NAT_%u=0x%x\nIPA_ENDP_INIT_HDR_%u=0x%x\nIPA_ENDP_INIT_HDR_EXT_%u=0x%x\nIPA_ENDP_INIT_MODE_%u=0x%x\nIPA_ENDP_INIT_AGGR_%u=0x%x\nIPA_ENDP_INIT_ROUTE_%u=0x%x\nIPA_ENDP_INIT_CTRL_%u=0x%x\nIPA_ENDP_INIT_HOL_EN_%u=0x%x\nIPA_ENDP_INIT_HOL_TIMER_%u=0x%x\nIPA_ENDP_INIT_DEAGGR_%u=0x%x\nIPA_ENDP_INIT_CFG_%u=0x%x\nIPA_ENDP_INIT_PROD_CFG_%u=0x%x\n\0".as_ptr()) as *const u8), pipe, ipahal_read_reg_n((((47 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((41 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((42 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((46 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((43 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((45 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((49 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((52 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((53 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((54 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((57 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((61 as i32)) as u32), ((pipe) as u32)));
}

// source line 398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _ipa_read_ep_reg_v4_0(mut buf: *mut u8, mut max_len: i32, mut pipe: i32) -> i32 {
    return scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"IPA_ENDP_INIT_NAT_%u=0x%x\nIPA_ENDP_INIT_CONN_TRACK_n%u=0x%x\nIPA_ENDP_INIT_HDR_%u=0x%x\nIPA_ENDP_INIT_HDR_EXT_%u=0x%x\nIPA_ENDP_INIT_MODE_%u=0x%x\nIPA_ENDP_INIT_AGGR_%u=0x%x\nIPA_ENDP_INIT_CTRL_%u=0x%x\nIPA_ENDP_INIT_HOL_EN_%u=0x%x\nIPA_ENDP_INIT_HOL_TIMER_%u=0x%x\nIPA_ENDP_INIT_DEAGGR_%u=0x%x\nIPA_ENDP_INIT_CFG_%u=0x%x\n\0".as_ptr()) as *const u8), pipe, ipahal_read_reg_n((((47 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((48 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((41 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((42 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((46 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((43 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((49 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((52 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((53 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((54 as i32)) as u32), ((pipe) as u32)), pipe, ipahal_read_reg_n((((57 as i32)) as u32), ((pipe) as u32)));
}

// source line 426
unsafe extern "C" fn ipa3_read_ep_reg(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut start_idx: i32 = 0 as i32;
    let mut end_idx: i32 = 0 as i32;
    let mut size: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    let mut pos: i64 = 0 as i64;
    if ((((ep_reg_idx) as i32)) < ((0 as i32))) {
        start_idx = (0 as i32);
        end_idx = (((*(ipa3_ctx)).ipa_num_pipes) as i32);
    } else {
        start_idx = ((ep_reg_idx) as i32);
        end_idx = ((start_idx).wrapping_add((1 as i32)));
    }
    pos = (*(ppos));
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (446 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_read_ep_reg\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        i = start_idx;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (end_idx))) { break '__kf_loop_1; }
            nbytes = (((*((*(ipa3_ctx)).ctrl)).ipa3_read_ep_reg).unwrap_unchecked())((((&raw mut (dbg_buff))) as *mut u8), (4096 as i32), i);
            (*(ppos)) = pos;
            ret = ((simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64))) as i32);
            if ((ret) < ((0 as i32))) {
                {
                    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
                    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *mut u8) });
                    (log_info).line = (456 as i32);
                    (log_info).r#type = (((1 as i32)) as u32);
                    (log_info).id_string = ((b"ipa3_read_ep_reg\0".as_ptr()) as *const u8);
                    ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                }
                return ((ret) as i64);
            }
            { let __old = size; let __nv = __old.wrapping_add(ret); size = __nv; __nv };
            { let __old = ubuf; let __nv = __old.wrapping_offset((nbytes) as isize); ubuf = __nv; __nv };
            { let __old = count; let __nv = __old.wrapping_sub(((nbytes) as u64)); count = __nv; __nv };
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (464 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_read_ep_reg\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    (*(ppos)) = ((pos).wrapping_add(((size) as i64)));
    return ((size) as i64);
}

// source line 470
unsafe extern "C" fn ipa3_set_clk_index(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut option: i8 = (0 as i8);
    let mut ret: i32 = 0 as i32;
    let mut bw_idx: u32 = (0 as u32);
    ret = kstrtos8_from_user(buf, count, (0 as u32), (((&raw mut (option))) as *mut i8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    match ((((option) as i32)) as i128) {
        0 => '__kf_sw_1: {
            bw_idx = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            bw_idx = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            bw_idx = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            bw_idx = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            bw_idx = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013Not support this vote (%d)\n\0".as_ptr()) as *const u8), ((option) as i32)) };
            return ((((14 as i32)).wrapping_neg()) as i64);
        },
    }
    { {
}
_printk(((b"\x016Make sure some client connected before scaling the BW\n\0".as_ptr()) as *const u8)) };
    (*(ipa3_ctx)).enable_clock_scaling = (((1 as i32)) as u32);
    if (ipa3_set_clock_plan_from_pm(((bw_idx) as i32))) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Failed to vote for bus BW (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_set_clk_index\0".as_ptr()) as *const u8), (504 as i32), bw_idx) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to vote for bus BW (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_set_clk_index\0".as_ptr()) as *const u8), (504 as i32), bw_idx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to vote for bus BW (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_set_clk_index\0".as_ptr()) as *const u8), (504 as i32), bw_idx);
                    }
                }
            }
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*(ipa3_ctx)).enable_clock_scaling = (0 as u32);
    {
        { {
}
_printk(((b"\x013ipa %s:%d Clock scaling is done sucessful\n\0".as_ptr()) as *const u8), ((b"ipa3_set_clk_index\0".as_ptr()) as *const u8), (508 as i32)) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Clock scaling is done sucessful\n\0".as_ptr()) as *const u8), ((b"ipa3_set_clk_index\0".as_ptr()) as *const u8), (508 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Clock scaling is done sucessful\n\0".as_ptr()) as *const u8), ((b"ipa3_set_clk_index\0".as_ptr()) as *const u8), (508 as i32));
                }
            }
        }
    }
    return ((count) as i64);
}

// source line 513
unsafe extern "C" fn ipa3_write_keep_awake(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut option: i8 = (0 as i8);
    let mut ret: i32 = kstrtos8_from_user(buf, count, (0 as u32), (((&raw mut (option))) as *mut i8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if ((((option) as i32)) == ((0 as i32))) {
        if (ipa_pm_remove_dummy_clients()) != 0 {
            { {
}
_printk(((b"\x013Failed to remove dummy clients\n\0".as_ptr()) as *const u8)) };
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
    } else {
        if (ipa_pm_add_dummy_clients(((((((option) as i32)).wrapping_sub((1 as i32)))) as i8))) != 0 {
            { {
}
_printk(((b"\x013Failed to add dummy clients\n\0".as_ptr()) as *const u8)) };
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
    }
    return ((count) as i64);
}

// source line 538
unsafe extern "C" fn ipa3_read_keep_awake(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = 0 as i32;
    mutex_lock((((&raw mut ((*(ipa3_ctx)).ipa3_active_clients).mutex)) as *mut mutex));
    if (atomic_read((((((&raw mut ((*(ipa3_ctx)).ipa3_active_clients).cnt)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"IPA APPS power state is ON\n\0".as_ptr()) as *const u8));
    } else {
        nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"IPA APPS power state is OFF\n\0".as_ptr()) as *const u8));
    }
    mutex_unlock((((&raw mut ((*(ipa3_ctx)).ipa3_active_clients).mutex)) as *mut mutex));
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 555
unsafe extern "C" fn ipa3_read_mpm_ring_size_dl(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"IPA_MPM_RING_SIZE_DL = %d\n\0".as_ptr()) as *const u8), (*(ipa3_ctx)).mpm_ring_size_dl);
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 567
unsafe extern "C" fn ipa3_read_mpm_ring_size_ul(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"IPA_MPM_RING_SIZE_UL = %d\n\0".as_ptr()) as *const u8), (*(ipa3_ctx)).mpm_ring_size_ul);
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 579
unsafe extern "C" fn ipa3_read_mpm_uc_thresh(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"IPA_MPM_UC_THRESH = %d\n\0".as_ptr()) as *const u8), (*(ipa3_ctx)).mpm_uc_thresh);
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 590
unsafe extern "C" fn ipa3_read_mpm_teth_aggr_size(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"IPA_MPM_TETH_AGGR_SIZE = %d\n\0".as_ptr()) as *const u8), (*(ipa3_ctx)).mpm_teth_aggr_size);
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 602
unsafe extern "C" fn ipa3_write_mpm_ring_size_dl(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut option: i8 = (0 as i8);
    let mut ret: i32 = kstrtos8_from_user(buf, count, (0 as u32), (((&raw mut (option))) as *mut i8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if ((((((option) as i32)) > ((0 as i32)))) && (((((option) as i32)) <= ((64 as i32))))) {
        (*(ipa3_ctx)).mpm_ring_size_dl = ((option) as i32);
    } else {
        { {
}
_printk(((b"\x013ipa %s:%d Invalid dl ring size =%d: range is 1 to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_mpm_ring_size_dl\0".as_ptr()) as *const u8), (617 as i32), ((option) as i32), (64 as i32)) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid dl ring size =%d: range is 1 to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_mpm_ring_size_dl\0".as_ptr()) as *const u8), (617 as i32), ((option) as i32), (64 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid dl ring size =%d: range is 1 to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_mpm_ring_size_dl\0".as_ptr()) as *const u8), (617 as i32), ((option) as i32), (64 as i32));
                }
            }
        }
    }
    return ((count) as i64);
}

// source line 621
unsafe extern "C" fn ipa3_write_mpm_ring_size_ul(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut option: i8 = (0 as i8);
    let mut ret: i32 = kstrtos8_from_user(buf, count, (0 as u32), (((&raw mut (option))) as *mut i8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if ((((((option) as i32)) > ((0 as i32)))) && (((((option) as i32)) <= ((64 as i32))))) {
        (*(ipa3_ctx)).mpm_ring_size_ul = ((option) as i32);
    } else {
        { {
}
_printk(((b"\x013ipa %s:%d Invalid ul ring size =%d: range is 1 to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_mpm_ring_size_ul\0".as_ptr()) as *const u8), (636 as i32), ((option) as i32), (64 as i32)) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid ul ring size =%d: range is 1 to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_mpm_ring_size_ul\0".as_ptr()) as *const u8), (636 as i32), ((option) as i32), (64 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid ul ring size =%d: range is 1 to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_mpm_ring_size_ul\0".as_ptr()) as *const u8), (636 as i32), ((option) as i32), (64 as i32));
                }
            }
        }
    }
    return ((count) as i64);
}

// source line 640
unsafe extern "C" fn ipa3_write_mpm_uc_thresh(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut option: i8 = (0 as i8);
    let mut ret: i32 = kstrtos8_from_user(buf, count, (0 as u32), (((&raw mut (option))) as *mut i8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if ((((((option) as i32)) > ((0 as i32)))) && (((((option) as i32)) <= ((4 as i32))))) {
        (*(ipa3_ctx)).mpm_uc_thresh = ((option) as i32);
    } else {
        { {
}
_printk(((b"\x013ipa %s:%d Invalid uc thresh =%d: range is 1 to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_mpm_uc_thresh\0".as_ptr()) as *const u8), (655 as i32), ((option) as i32), (4 as i32)) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid uc thresh =%d: range is 1 to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_mpm_uc_thresh\0".as_ptr()) as *const u8), (655 as i32), ((option) as i32), (4 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid uc thresh =%d: range is 1 to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_mpm_uc_thresh\0".as_ptr()) as *const u8), (655 as i32), ((option) as i32), (4 as i32));
                }
            }
        }
    }
    return ((count) as i64);
}

// source line 659
unsafe extern "C" fn ipa3_write_mpm_teth_aggr_size(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut option: i8 = (0 as i8);
    let mut ret: i32 = kstrtos8_from_user(buf, count, (0 as u32), (((&raw mut (option))) as *mut i8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if ((((((option) as i32)) > ((0 as i32)))) && (((((option) as i32)) <= ((24 as i32))))) {
        (*(ipa3_ctx)).mpm_teth_aggr_size = ((option) as i32);
    } else {
        { {
}
_printk(((b"\x013ipa %s:%d Invalid agg byte limit =%d: range is 1 to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_mpm_teth_aggr_size\0".as_ptr()) as *const u8), (674 as i32), ((option) as i32), (24 as i32)) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid agg byte limit =%d: range is 1 to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_mpm_teth_aggr_size\0".as_ptr()) as *const u8), (674 as i32), ((option) as i32), (24 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid agg byte limit =%d: range is 1 to %d\n\0".as_ptr()) as *const u8), ((b"ipa3_write_mpm_teth_aggr_size\0".as_ptr()) as *const u8), (674 as i32), ((option) as i32), (24 as i32));
                }
            }
        }
    }
    return ((count) as i64);
}

// source line 678
unsafe extern "C" fn ipa3_read_holb_events(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = (0 as i32);
    let mut client_idx: i32 = 0 as i32;
    let mut event_id: i32 = 0 as i32;
    let mut enable: bool = false;
    let mut num_clients: i32 = (((((*(ipa3_ctx)).uc_ctx).holb_monitor).num_holb_clients) as i32);
    let mut holb_client: *mut ipa_uc_holb_client_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_holb_client_info);
    let mut qtimer_lsb: u32 = 0 as u32;
    let mut qtimer_msb: u32 = 0 as u32;
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    {
        client_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = client_idx; let __nv = (__old).wrapping_add(1); client_idx = __nv; __old }; }
            if !(((client_idx) < (num_clients))) { break '__kf_loop_1; }
            holb_client = (((((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).client)) as *mut ipa_uc_holb_client_info)).wrapping_offset((client_idx) as isize))) as *mut ipa_uc_holb_client_info);
            event_id = (((*(holb_client)).current_idx) as i32);
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"========================\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"GSI ch %d cur event_id %d \0".as_ptr()) as *const u8), (((*(holb_client)).gsi_chan_hdl) as i32), (*(holb_client)).current_idx)); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"enable cnt %d disable cnt %d\n\0".as_ptr()) as *const u8), (*(holb_client)).enable_cnt, (*(holb_client)).disable_cnt)); nbytes = __nv; __nv };
            {
                event_id = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = event_id; let __nv = (__old).wrapping_add(1); event_id = __nv; __old }; }
                    if !(((event_id) < ((20 as i32)))) { break '__kf_loop_2; }
                    enable = ((*((((&raw mut (*(holb_client)).events)) as *mut ipa_holb_events)).wrapping_offset((event_id) as isize))).enable;
                    qtimer_lsb = ((*((((&raw mut (*(holb_client)).events)) as *mut ipa_holb_events)).wrapping_offset((event_id) as isize))).qTimerLSB;
                    qtimer_msb = ((*((((&raw mut (*(holb_client)).events)) as *mut ipa_holb_events)).wrapping_offset((event_id) as isize))).qTimerMSB;
                    { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"event id %d: %s QTimer %u %u\n\0".as_ptr()) as *const u8), event_id, (if (((enable) as i32)) != 0 { ((b"Bad Periph event\0".as_ptr()) as *mut u8) } else { ((b"Recovered Periph event\0".as_ptr()) as *mut u8) }), qtimer_lsb, qtimer_msb)); nbytes = __nv; __nv };
                }
            }
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"===============\n\0".as_ptr()) as *const u8))); nbytes = __nv; __nv };
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 733
unsafe extern "C" fn ipa3_read_hdr(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut entry: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut hdr_tbl: u32 = 0 as u32;
    let mut offset_entry: *mut ipa_hdr_offset_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hdr_offset_entry);
    let mut offset_count: u32 = 0 as u32;
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    {
        hdr_tbl = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hdr_tbl; let __nv = (__old).wrapping_add(1); hdr_tbl = __nv; __old }; }
            if !(((hdr_tbl) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((hdr_tbl) == ((0 as u32))) {
                { {
}
_printk(((b"\x013Table on local memory:\n\0".as_ptr()) as *const u8)) };
            } else {
                { {
}
_printk(((b"\x013Table on system (ddr) memory:\n\0".as_ptr()) as *const u8)) };
            }
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Used offsets: \0".as_ptr()) as *const u8));
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((6 as i32)))) { break '__kf_loop_2; }
                    offset_count = (0 as u32);
                    {
                        offset_entry = { {
}
((((((((*((((((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl) as isize))).head_offset_list)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_hdr_offset_entry) };
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut ipa_hdr_offset_entry = { {
}
(((((((((*(offset_entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_hdr_offset_entry) }; offset_entry = __v; __v }; }
                            if !((!((list_is_head((((((&raw mut (*(offset_entry)).link)) as *mut list_head)) as *const list_head), (((((((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl) as isize))).head_offset_list)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                            { let __old = offset_count; let __nv = (__old).wrapping_add(1); offset_count = __nv; __old };
                        }
                    }
                    if (offset_count) != 0 {
                        { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"%u * %u bytes, \0".as_ptr()) as *const u8), offset_count, ipa3_get_hdr_bin_size(i))); nbytes = __nv; __nv };
                    }
                }
            }
            { {
}
_printk(((b"\x013%s\0".as_ptr()) as *const u8), (((&raw mut (dbg_buff))) as *mut u8)) };
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Free offsets: \0".as_ptr()) as *const u8));
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((6 as i32)))) { break '__kf_loop_4; }
                    offset_count = (0 as u32);
                    {
                        offset_entry = { {
}
((((((((*((((((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl) as isize))).head_free_offset_list)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_hdr_offset_entry) };
                        let mut __kf_first_5: bool = true;
                        '__kf_loop_5: loop {
                            if __kf_first_5 { __kf_first_5 = false; } else { { let __v: *mut ipa_hdr_offset_entry = { {
}
(((((((((*(offset_entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_hdr_offset_entry) }; offset_entry = __v; __v }; }
                            if !((!((list_is_head((((((&raw mut (*(offset_entry)).link)) as *mut list_head)) as *const list_head), (((((((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl) as isize))).head_free_offset_list)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_5; }
                            { let __old = offset_count; let __nv = (__old).wrapping_add(1); offset_count = __nv; __old };
                        }
                    }
                    if (offset_count) != 0 {
                        { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"%u * %u bytes, \0".as_ptr()) as *const u8), offset_count, ipa3_get_hdr_bin_size(i))); nbytes = __nv; __nv };
                    }
                }
            }
            { {
}
_printk(((b"\x013%s\0".as_ptr()) as *const u8), (((&raw mut (dbg_buff))) as *mut u8)) };
            {
                entry = { {
}
((((((((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl) as isize))).head_hdr_entry_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_entry) };
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __v: *mut ipa3_hdr_entry = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_entry) }; entry = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl) as isize))).head_hdr_entry_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_6; }
                    if (((*(entry)).cookie) != ((((1468208647 as i32)) as u32))) {
                        continue '__kf_loop_6;
                    }
                    nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"name:%s len=%d ref=%d partial=%d type=%s ofst=%u \0".as_ptr()) as *const u8), (((&raw mut (*(entry)).name)) as *mut u8), (*(entry)).hdr_len, (*(entry)).ref_cnt, (((*(entry)).is_partial) as i32), (*((((&raw mut (ipa3_hdr_l2_type_name))) as *mut *const u8)).wrapping_offset(((*(entry)).r#type) as isize)), (((*((*(entry)).offset_entry)).offset) >> (((2 as i32)) as u32)));
                    {
                        i = (0 as i32);
                        let mut __kf_first_7: bool = true;
                        '__kf_loop_7: loop {
                            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(entry)).hdr_len))) { break '__kf_loop_7; }
                            scnprintf((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize)).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize), (((((((4096 as i32)).wrapping_sub(nbytes))).wrapping_sub(((i).wrapping_mul((2 as i32)))))) as u64), ((b"%02x\0".as_ptr()) as *const u8), (((*((((&raw mut (*(entry)).hdr)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                        }
                    }
                    scnprintf((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize)).wrapping_offset(((((*(entry)).hdr_len).wrapping_mul((((2 as i32)) as u32)))) as isize), (((((((((4096 as i32)).wrapping_sub(nbytes))) as u32)).wrapping_sub((((*(entry)).hdr_len).wrapping_mul((((2 as i32)) as u32)))))) as u64), ((b"\n\0".as_ptr()) as *const u8));
                    { {
}
_printk(((b"\x013%s\0".as_ptr()) as *const u8), (((&raw mut (dbg_buff))) as *mut u8)) };
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return (0 as i64);
}

// source line 814
unsafe extern "C" fn ipa3_attrib_dump(mut attrib: *mut ipa_rule_attrib, mut ip: u32) -> i32 {
    let mut addr: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut mask: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut i: i32 = 0 as i32;
    if ((((((*(attrib)).attrib_mask) as u64)) & ((134217728 as u64)))) != 0 {
        { {
}
_printk(((b"\x01cis_pure_ack \0".as_ptr()) as *const u8)) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((1 as u64)))) != 0 {
        { {
}
_printk(((b"\x01ctos:%d \0".as_ptr()) as *const u8), (((((*(attrib)).u).v4).tos) as i32)) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((65536 as u64)))) != 0 {
        { {
}
_printk(((b"\x01ctos_value:%d \0".as_ptr()) as *const u8), (((*(attrib)).tos_value) as i32)) };
        { {
}
_printk(((b"\x01ctos_mask:%d \0".as_ptr()) as *const u8), (((*(attrib)).tos_mask) as i32)) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((2 as u64)))) != 0 {
        { {
}
_printk(((b"\x01cprotocol:%d \0".as_ptr()) as *const u8), (((((*(attrib)).u).v4).protocol) as i32)) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((4 as u64)))) != 0 {
        if ((ip) == ((0 as u32))) {
            (*((((&raw mut (addr))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = __fswab32((((*(attrib)).u).v4).src_addr);
            (*((((&raw mut (mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = __fswab32((((*(attrib)).u).v4).src_addr_mask);
            { {
}
_printk(((b"\x01csrc_addr:%pI4 src_addr_mask:%pI4 \0".as_ptr()) as *const u8), ((((&raw mut (addr))) as *mut u32)).wrapping_offset(((0 as i32)) as isize), ((((&raw mut (mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) };
        } else {
            if ((ip) == ((((1 as i32)) as u32))) {
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                        (*((((&raw mut (addr))) as *mut u32)).wrapping_offset((i) as isize)) = __fswab32((*((((&raw mut (((*(attrib)).u).v6).src_addr)) as *mut u32)).wrapping_offset((i) as isize)));
                        (*((((&raw mut (mask))) as *mut u32)).wrapping_offset((i) as isize)) = __fswab32((*((((&raw mut (((*(attrib)).u).v6).src_addr_mask)) as *mut u32)).wrapping_offset((i) as isize)));
                    }
                }
                { {
}
_printk(((b"\x01csrc_addr:%pI6 src_addr_mask:%pI6 \0".as_ptr()) as *const u8), ((((&raw mut (addr))) as *mut u32)).wrapping_offset(((0 as i32)) as isize), ((((&raw mut (mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) };
            }
        }
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((8 as u64)))) != 0 {
        if ((ip) == ((0 as u32))) {
            (*((((&raw mut (addr))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = __fswab32((((*(attrib)).u).v4).dst_addr);
            (*((((&raw mut (mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = __fswab32((((*(attrib)).u).v4).dst_addr_mask);
            { {
}
_printk(((b"\x01cdst_addr:%pI4 dst_addr_mask:%pI4 \0".as_ptr()) as *const u8), ((((&raw mut (addr))) as *mut u32)).wrapping_offset(((0 as i32)) as isize), ((((&raw mut (mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) };
        } else {
            if ((ip) == ((((1 as i32)) as u32))) {
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
                        (*((((&raw mut (addr))) as *mut u32)).wrapping_offset((i) as isize)) = __fswab32((*((((&raw mut (((*(attrib)).u).v6).dst_addr)) as *mut u32)).wrapping_offset((i) as isize)));
                        (*((((&raw mut (mask))) as *mut u32)).wrapping_offset((i) as isize)) = __fswab32((*((((&raw mut (((*(attrib)).u).v6).dst_addr_mask)) as *mut u32)).wrapping_offset((i) as isize)));
                    }
                }
                { {
}
_printk(((b"\x01cdst_addr:%pI6 dst_addr_mask:%pI6 \0".as_ptr()) as *const u8), ((((&raw mut (addr))) as *mut u32)).wrapping_offset(((0 as i32)) as isize), ((((&raw mut (mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) };
            }
        }
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((16 as u64)))) != 0 {
        { {
}
_printk(((b"\x01csrc_port_range:%u %u \0".as_ptr()) as *const u8), (((*(attrib)).src_port_lo) as i32), (((*(attrib)).src_port_hi) as i32)) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((32 as u64)))) != 0 {
        { {
}
_printk(((b"\x01cdst_port_range:%u %u \0".as_ptr()) as *const u8), (((*(attrib)).dst_port_lo) as i32), (((*(attrib)).dst_port_hi) as i32)) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((64 as u64)))) != 0 {
        { {
}
_printk(((b"\x01ctype:%d \0".as_ptr()) as *const u8), (((*(attrib)).r#type) as i32)) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((128 as u64)))) != 0 {
        { {
}
_printk(((b"\x01ccode:%d \0".as_ptr()) as *const u8), (((*(attrib)).code) as i32)) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((256 as u64)))) != 0 {
        { {
}
_printk(((b"\x01cspi:%x \0".as_ptr()) as *const u8), (*(attrib)).spi) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((512 as u64)))) != 0 {
        { {
}
_printk(((b"\x01csrc_port:%u \0".as_ptr()) as *const u8), (((*(attrib)).src_port) as i32)) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((1024 as u64)))) != 0 {
        { {
}
_printk(((b"\x01cdst_port:%u \0".as_ptr()) as *const u8), (((*(attrib)).dst_port) as i32)) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((2048 as u64)))) != 0 {
        { {
}
_printk(((b"\x01ctc:%d \0".as_ptr()) as *const u8), (((((*(attrib)).u).v6).tc) as i32)) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((4096 as u64)))) != 0 {
        { {
}
_printk(((b"\x01cflow_label:%x \0".as_ptr()) as *const u8), (((*(attrib)).u).v6).flow_label) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((8192 as u64)))) != 0 {
        { {
}
_printk(((b"\x01cnext_hdr:%d \0".as_ptr()) as *const u8), (((((*(attrib)).u).v6).next_hdr) as i32)) };
    }
    if ((((((*(attrib)).ext_attrib_mask) as u64)) & ((16 as u64)))) != 0 {
        { {
}
_printk(((b"\x013next_hdr:%d \0".as_ptr()) as *const u8), (((((*(attrib)).u).v6).next_hdr) as i32)) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((16384 as u64)))) != 0 {
        { {
}
_printk(((b"\x01cmetadata:%x metadata_mask:%x \0".as_ptr()) as *const u8), (*(attrib)).meta_data, (*(attrib)).meta_data_mask) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((32768 as u64)))) != 0 {
        { {
}
_printk(((b"\x01cfrg \0".as_ptr()) as *const u8)) };
    }
    if ((((((((((*(attrib)).attrib_mask) as u64)) & ((131072 as u64)))) != 0) || (((((((*(attrib)).attrib_mask) as u64)) & ((524288 as u64)))) != 0))) || (((((((*(attrib)).attrib_mask) as u64)) & ((536870912 as u64)))) != 0)) {
        { {
}
_printk(((b"\x01csrc_mac_addr:%pM \0".as_ptr()) as *const u8), (((&raw mut (*(attrib)).src_mac_addr)) as *mut u8)) };
    }
    if ((((((((((((((*(attrib)).attrib_mask) as u64)) & ((262144 as u64)))) != 0) || (((((((*(attrib)).attrib_mask) as u64)) & ((1048576 as u64)))) != 0))) || (((((((*(attrib)).attrib_mask) as u64)) & ((4194304 as u64)))) != 0))) || (((((((*(attrib)).attrib_mask) as u64)) & ((1073741824 as u64)))) != 0))) || (((((((*(attrib)).attrib_mask) as u64)) & ((2147483648 as u64)))) != 0)) {
        { {
}
_printk(((b"\x01cdst_mac_addr:%pM \0".as_ptr()) as *const u8), (((&raw mut (*(attrib)).dst_mac_addr)) as *mut u8)) };
    }
    if ((((((*(attrib)).ext_attrib_mask) as u64)) & ((4 as u64)))) != 0 {
        { {
}
_printk(((b"\x013Payload Length:%d \0".as_ptr()) as *const u8), (((*(attrib)).payload_length) as i32)) };
    }
    if ((((((((*(attrib)).attrib_mask) as u64)) & ((2097152 as u64)))) != 0) || (((((((*(attrib)).ext_attrib_mask) as u64)) & ((2 as u64)))) != 0)) {
        { {
}
_printk(((b"\x01cether_type:%x \0".as_ptr()) as *const u8), (((*(attrib)).ether_type) as i32)) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((268435456 as u64)))) != 0 {
        { {
}
_printk(((b"\x01cvlan_id:%x \0".as_ptr()) as *const u8), (((*(attrib)).vlan_id) as i32)) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((8388608 as u64)))) != 0 {
        { {
}
_printk(((b"\x01ctcp syn \0".as_ptr()) as *const u8)) };
    }
    if ((((((((*(attrib)).attrib_mask) as u64)) & ((16777216 as u64)))) != 0) || (((((((*(attrib)).ext_attrib_mask) as u64)) & ((1 as u64)))) != 0)) {
        { {
}
_printk(((b"\x01ctcp syn l2tp \0".as_ptr()) as *const u8)) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((33554432 as u64)))) != 0 {
        { {
}
_printk(((b"\x01cl2tp inner ip type: %d \0".as_ptr()) as *const u8), (((*(attrib)).r#type) as i32)) };
    }
    if ((((((*(attrib)).attrib_mask) as u64)) & ((67108864 as u64)))) != 0 {
        (*((((&raw mut (addr))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = __fswab32((((*(attrib)).u).v4).dst_addr);
        (*((((&raw mut (mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = __fswab32((((*(attrib)).u).v4).dst_addr_mask);
        { {
}
_printk(((b"\x01cdst_addr:%pI4 dst_addr_mask:%pI4 \0".as_ptr()) as *const u8), (((&raw mut (addr))) as *mut u32), (((&raw mut (mask))) as *mut u32)) };
    }
    { {
}
_printk(((b"\x013\n\0".as_ptr()) as *const u8)) };
    return (0 as i32);
}

// source line 959
unsafe extern "C" fn ipa3_attrib_dump_eq(mut attrib: *mut ipa_ipfltri_rule_eq) -> i32 {
    let mut addr: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut mask: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    if ((*(attrib)).tos_eq_present) != 0 {
        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32))) {
            { {
}
_printk(((b"\x013pure_ack \0".as_ptr()) as *const u8)) };
        } else {
            { {
}
_printk(((b"\x013tos:%d \0".as_ptr()) as *const u8), (((*(attrib)).tos_eq) as i32)) };
        }
    }
    if ((*(attrib)).protocol_eq_present) != 0 {
        { {
}
_printk(((b"\x013protocol:%d \0".as_ptr()) as *const u8), (((*(attrib)).protocol_eq) as i32)) };
    }
    if ((*(attrib)).tc_eq_present) != 0 {
        { {
}
_printk(((b"\x013tc:%d \0".as_ptr()) as *const u8), (((*(attrib)).tc_eq) as i32)) };
    }
    if (((((*(attrib)).num_offset_meq_128) as i32)) > ((2 as i32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_attrib_dump_eq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d num_offset_meq_128  Max %d passed value %d\n\0".as_ptr()) as *const u8), ((b"ipa3_attrib_dump_eq\0".as_ptr()) as *const u8), (981 as i32), (2 as i32), (((*(attrib)).num_offset_meq_128) as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d num_offset_meq_128  Max %d passed value %d\n\0".as_ptr()) as *const u8), ((b"ipa3_attrib_dump_eq\0".as_ptr()) as *const u8), (981 as i32), (2 as i32), (((*(attrib)).num_offset_meq_128) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d num_offset_meq_128  Max %d passed value %d\n\0".as_ptr()) as *const u8), ((b"ipa3_attrib_dump_eq\0".as_ptr()) as *const u8), (981 as i32), (2 as i32), (((*(attrib)).num_offset_meq_128) as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(attrib)).num_offset_meq_128) as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((16 as i32)))) { break '__kf_loop_2; }
                    (*((((&raw mut (addr))) as *mut u8)).wrapping_offset((j) as isize)) = (*((((&raw mut ((*((((&raw mut (*(attrib)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((i) as isize))).value)) as *mut u8)).wrapping_offset((j) as isize));
                    (*((((&raw mut (mask))) as *mut u8)).wrapping_offset((j) as isize)) = (*((((&raw mut ((*((((&raw mut (*(attrib)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((i) as isize))).mask)) as *mut u8)).wrapping_offset((j) as isize));
                }
            }
            { {
}
_printk(((b"\x013(ofst_meq128: ofst:%d mask:%pI6 val:%pI6) \0".as_ptr()) as *const u8), ((((*((((&raw mut (*(attrib)).offset_meq_128)) as *mut ipa_ipfltr_mask_eq_128)).wrapping_offset((i) as isize))).offset) as i32), (((&raw mut (mask))) as *mut u8), (((&raw mut (addr))) as *mut u8)) };
        }
    }
    if (((((*(attrib)).num_offset_meq_32) as i32)) > ((2 as i32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_attrib_dump_eq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d num_offset_meq_32  Max %d passed value %d\n\0".as_ptr()) as *const u8), ((b"ipa3_attrib_dump_eq\0".as_ptr()) as *const u8), (998 as i32), (2 as i32), (((*(attrib)).num_offset_meq_32) as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d num_offset_meq_32  Max %d passed value %d\n\0".as_ptr()) as *const u8), ((b"ipa3_attrib_dump_eq\0".as_ptr()) as *const u8), (998 as i32), (2 as i32), (((*(attrib)).num_offset_meq_32) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d num_offset_meq_32  Max %d passed value %d\n\0".as_ptr()) as *const u8), ((b"ipa3_attrib_dump_eq\0".as_ptr()) as *const u8), (998 as i32), (2 as i32), (((*(attrib)).num_offset_meq_32) as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(attrib)).num_offset_meq_32) as i32)))) { break '__kf_loop_3; }
            { {
}
_printk(((b"\x013(ofst_meq32: ofst:%u mask:0x%x val:0x%x) \0".as_ptr()) as *const u8), ((((*((((&raw mut (*(attrib)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((i) as isize))).offset) as i32), ((*((((&raw mut (*(attrib)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((i) as isize))).mask, ((*((((&raw mut (*(attrib)).offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((i) as isize))).value) };
        }
    }
    if (((((*(attrib)).num_ihl_offset_meq_32) as i32)) > ((2 as i32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_attrib_dump_eq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d num_ihl_offset_meq_32  Max %d passed value %d\n\0".as_ptr()) as *const u8), ((b"ipa3_attrib_dump_eq\0".as_ptr()) as *const u8), (1011 as i32), (2 as i32), (((*(attrib)).num_ihl_offset_meq_32) as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d num_ihl_offset_meq_32  Max %d passed value %d\n\0".as_ptr()) as *const u8), ((b"ipa3_attrib_dump_eq\0".as_ptr()) as *const u8), (1011 as i32), (2 as i32), (((*(attrib)).num_ihl_offset_meq_32) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d num_ihl_offset_meq_32  Max %d passed value %d\n\0".as_ptr()) as *const u8), ((b"ipa3_attrib_dump_eq\0".as_ptr()) as *const u8), (1011 as i32), (2 as i32), (((*(attrib)).num_ihl_offset_meq_32) as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(attrib)).num_ihl_offset_meq_32) as i32)))) { break '__kf_loop_4; }
            { {
}
_printk(((b"\x013(ihl_ofst_meq32: ofts:%d mask:0x%x val:0x%x) \0".as_ptr()) as *const u8), ((((*((((&raw mut (*(attrib)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((i) as isize))).offset) as i32), ((*((((&raw mut (*(attrib)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((i) as isize))).mask, ((*((((&raw mut (*(attrib)).ihl_offset_meq_32)) as *mut ipa_ipfltr_mask_eq_32)).wrapping_offset((i) as isize))).value) };
        }
    }
    if ((*(attrib)).metadata_meq32_present) != 0 {
        { {
}
_printk(((b"\x013(metadata: ofst:%u mask:0x%x val:0x%x) \0".as_ptr()) as *const u8), ((((*(attrib)).metadata_meq32).offset) as i32), ((*(attrib)).metadata_meq32).mask, ((*(attrib)).metadata_meq32).value) };
    }
    if (((((*(attrib)).num_ihl_offset_range_16) as i32)) > ((2 as i32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_attrib_dump_eq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d num_ihl_offset_range_16  Max %d passed value %d\n\0".as_ptr()) as *const u8), ((b"ipa3_attrib_dump_eq\0".as_ptr()) as *const u8), (1033 as i32), (2 as i32), (((*(attrib)).num_ihl_offset_range_16) as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d num_ihl_offset_range_16  Max %d passed value %d\n\0".as_ptr()) as *const u8), ((b"ipa3_attrib_dump_eq\0".as_ptr()) as *const u8), (1033 as i32), (2 as i32), (((*(attrib)).num_ihl_offset_range_16) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d num_ihl_offset_range_16  Max %d passed value %d\n\0".as_ptr()) as *const u8), ((b"ipa3_attrib_dump_eq\0".as_ptr()) as *const u8), (1033 as i32), (2 as i32), (((*(attrib)).num_ihl_offset_range_16) as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(attrib)).num_ihl_offset_range_16) as i32)))) { break '__kf_loop_5; }
            { {
}
_printk(((b"\x013(ihl_ofst_range16: ofst:%u lo:%u hi:%u) \0".as_ptr()) as *const u8), ((((*((((&raw mut (*(attrib)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((i) as isize))).offset) as i32), ((((*((((&raw mut (*(attrib)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((i) as isize))).range_low) as i32), ((((*((((&raw mut (*(attrib)).ihl_offset_range_16)) as *mut ipa_ipfltr_range_eq_16)).wrapping_offset((i) as isize))).range_high) as i32)) };
        }
    }
    if ((*(attrib)).ihl_offset_eq_32_present) != 0 {
        { {
}
_printk(((b"\x013(ihl_ofst_eq32:%d val:0x%x) \0".as_ptr()) as *const u8), ((((*(attrib)).ihl_offset_eq_32).offset) as i32), ((*(attrib)).ihl_offset_eq_32).value) };
    }
    if ((*(attrib)).ihl_offset_eq_16_present) != 0 {
        { {
}
_printk(((b"\x013(ihl_ofst_eq16:%d val:0x%x) \0".as_ptr()) as *const u8), ((((*(attrib)).ihl_offset_eq_16).offset) as i32), ((((*(attrib)).ihl_offset_eq_16).value) as i32)) };
    }
    if ((*(attrib)).fl_eq_present) != 0 {
        { {
}
_printk(((b"\x013flow_label:%d \0".as_ptr()) as *const u8), (*(attrib)).fl_eq) };
    }
    if ((*(attrib)).ipv4_frag_eq_present) != 0 {
        { {
}
_printk(((b"\x013frag \0".as_ptr()) as *const u8)) };
    }
    { {
}
_printk(((b"\x013\n\0".as_ptr()) as *const u8)) };
    return (0 as i32);
}

// source line 1066
unsafe extern "C" fn ipa3_open_dbg(mut inode: *mut inode, mut file: *mut file) -> i32 {
    (*(file)).private_data = (*(inode)).i_private;
    return (0 as i32);
}

// source line 1072
unsafe extern "C" fn ipa3_read_rt(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut i: i32 = (0 as i32);
    let mut tbl: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    let mut entry: *mut ipa3_rt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_entry);
    let mut set: *mut ipa3_rt_tbl_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl_set);
    let mut ip: u32 = (((*(file)).private_data) as u32);
    let mut ofst: u32 = 0 as u32;
    let mut ofst_words: u32 = 0 as u32;
    set = (((((((&raw mut (*(ipa3_ctx)).rt_tbl_set)) as *mut ipa3_rt_tbl_set)).wrapping_offset((ip) as isize))) as *mut ipa3_rt_tbl_set);
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    { {
}
_printk(((b"\x013==== Routing Tables Start ====\n\0".as_ptr()) as *const u8)) };
    if (*((((&raw mut (*(ipa3_ctx)).rt_tbl_hash_lcl)) as *mut bool)).wrapping_offset((ip) as isize)) {
        { {
}
_printk(((b"\x013Hashable table resides on local memory\n\0".as_ptr()) as *const u8)) };
    } else {
        { {
}
_printk(((b"\x013Hashable table resides on system (ddr) memory\n\0".as_ptr()) as *const u8)) };
    }
    if (*((((&raw mut (*(ipa3_ctx)).rt_tbl_nhash_lcl)) as *mut bool)).wrapping_offset((ip) as isize)) {
        { {
}
_printk(((b"\x013Non-Hashable table resides on local memory\n\0".as_ptr()) as *const u8)) };
    } else {
        { {
}
_printk(((b"\x013Non-Hashable table resides on system (ddr) memory\n\0".as_ptr()) as *const u8)) };
    }
    {
        tbl = { {
}
((((((((*((((&raw mut (*(set)).head_rt_tbl_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa3_rt_tbl = { {
}
(((((((((*(tbl)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) }; tbl = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(tbl)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(set)).head_rt_tbl_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            i = (0 as i32);
            {
                entry = { {
}
((((((((*((((&raw mut (*(tbl)).head_rt_rule_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_entry) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut ipa3_rt_entry = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_entry) }; entry = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(tbl)).head_rt_rule_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    { {
}
_printk(((b"\x013tbl_idx:%d tbl_name:%s tbl_ref:%u \0".as_ptr()) as *const u8), (*((*(entry)).tbl)).idx, (((&raw mut (*((*(entry)).tbl)).name)) as *mut u8), (*((*(entry)).tbl)).ref_cnt) };
                    if ((!((*(entry)).proc_ctx).is_null()) && ((!(ipa3_check_idr_if_freed((((*(entry)).proc_ctx) as *mut core::ffi::c_void)))))) {
                        ofst = (*((*((*(entry)).proc_ctx)).offset_entry)).offset;
                        ofst_words = ((((ofst).wrapping_add(((*(ipa3_ctx)).hdr_proc_ctx_tbl).start_offset))) >> (((5 as i32)) as u32));
                        { {
}
_printk(((b"\x013rule_idx:%d dst:%d ep:%d S:%u \0".as_ptr()) as *const u8), i, ((*(entry)).rule).dst, ipa_get_ep_mapping(((*(entry)).rule).dst), (((!((*(ipa3_ctx)).hdr_proc_ctx_tbl_lcl))) as i32)) };
                        { {
}
_printk(((b"\x013proc_ctx[32B]:%u attrib_mask:%08x \0".as_ptr()) as *const u8), ofst_words, (((*(entry)).rule).attrib).attrib_mask) };
                    } else {
                        if !((*(entry)).hdr).is_null() {
                            ofst = (*((*((*(entry)).hdr)).offset_entry)).offset;
                        } else {
                            ofst = (0 as u32);
                        }
                        { {
}
_printk(((b"\x013rule_idx:%d dst:%d ep:%d S:%u \0".as_ptr()) as *const u8), i, ((*(entry)).rule).dst, ipa_get_ep_mapping(((*(entry)).rule).dst), (((!(((!((*(entry)).hdr).is_null()) && (((((*((*(entry)).hdr)).is_lcl) as i32)) != 0))))) as i32)) };
                        { {
}
_printk(((b"\x013hdr_ofst[words]:%u attrib_mask:%08x \0".as_ptr()) as *const u8), ((ofst) >> (((2 as i32)) as u32)), (((*(entry)).rule).attrib).attrib_mask) };
                    }
                    { {
}
_printk(((b"\x013rule_id:%u max_prio:%u prio:%u \0".as_ptr()) as *const u8), (((*(entry)).rule_id) as i32), ((((*(entry)).rule).max_prio) as i32), (((*(entry)).prio) as i32)) };
                    { {
}
_printk(((b"\x013enable_stats:%u counter_id:%u \0".as_ptr()) as *const u8), ((((*(entry)).rule).enable_stats) as i32), ((((*(entry)).rule).cnt_idx) as i32)) };
                    { {
}
_printk(((b"\x013hashable:%u retain_hdr:%u \0".as_ptr()) as *const u8), ((((*(entry)).rule).hashable) as i32), ((((*(entry)).rule).retain_hdr) as i32)) };
                    if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                        { {
}
_printk(((b"\x013close_aggr_irq_mod: %u\n\0".as_ptr()) as *const u8), ((((*(entry)).rule).close_aggr_irq_mod) as i32)) };
                    }
                    if (((*(ipa3_ctx)).ipa_hw_type) >= ((((24 as i32)) as u32))) {
                        { {
}
_printk(((b"\x013ttl_update: %u\n\0".as_ptr()) as *const u8), ((((*(entry)).rule).ttl_update) as i32)) };
                    }
                    ipa3_attrib_dump((((&raw mut ((*(entry)).rule).attrib)) as *mut ipa_rule_attrib), ip);
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                }
            }
        }
    }
    { {
}
_printk(((b"\x013==== Routing Tables End ====\n\0".as_ptr()) as *const u8)) };
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return (0 as i64);
}

// source line 1155
unsafe extern "C" fn ipa3_read_rt_hw(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut ip: u32 = 0 as u32;
    let mut tbls_num: i32 = 0 as i32;
    let mut rules_num: i32 = 0 as i32;
    let mut tbl: i32 = 0 as i32;
    let mut rl: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut rules: *mut ipahal_rt_rule_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_rt_rule_entry);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_bail: {
        ip = (((*(file)).private_data) as u32);
        res = (0 as i32);
        rules = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_rt_rule_entry);
        match ((ip) as i128) {
            0 => '__kf_sw_1: {
                tbls_num = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_rt_num_index) as i32);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                tbls_num = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_rt_num_index) as i32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d ip type error %d\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1174 as i32), ip) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ip type error %d\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1174 as i32), ip);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ip type error %d\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1174 as i32), ip);
                            }
                        }
                    }
                }
                return ((((22 as i32)).wrapping_neg()) as i64);
            },
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Tring to parse %d H/W routing tables - IP=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1178 as i32), tbls_num, ip);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Tring to parse %d H/W routing tables - IP=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1178 as i32), tbls_num, ip);
                    }
                }
            }
        }
        rules = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((28672 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((28672 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_rt_rule_entry);
        if (!(!(rules).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to allocate mem for tbl rules\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1182 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to allocate mem for tbl rules\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1182 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to allocate mem for tbl rules\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1182 as i32));
                        }
                    }
                }
            }
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1186 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        {
            tbl = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = tbl; let __nv = (__old).wrapping_add(1); tbl = __nv; __old }; }
                if !(((tbl) < (tbls_num))) { break '__kf_loop_2; }
                { {
}
_printk(((b"\x013=== Routing Table %d = Hashable Rules ===\n\0".as_ptr()) as *const u8), tbl) };
                rules_num = (128 as i32);
                res = ipa3_rt_read_tbl_from_hw(((tbl) as u32), ip, ((1 as i32)) != 0, rules, (((&raw mut (rules_num))) as *mut i32));
                if (res) != 0 {
                    { {
}
_printk(((b"\x013ERROR - Check the logs\n\0".as_ptr()) as *const u8)) };
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed reading tbl from hw\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1196 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed reading tbl from hw\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1196 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed reading tbl from hw\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1196 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_bail;
                }
                if (!((rules_num) != 0)) {
                    { {
}
_printk(((b"\x013-->No rules. Empty tbl or modem system table\n\0".as_ptr()) as *const u8)) };
                }
                {
                    rl = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = rl; let __nv = (__old).wrapping_add(1); rl = __nv; __old }; }
                        if !(((rl) < (rules_num))) { break '__kf_loop_3; }
                        { {
}
_printk(((b"\x013rule_idx:%d dst ep:%d L:%u \0".as_ptr()) as *const u8), rl, ((*(rules).wrapping_offset((rl) as isize))).dst_pipe_idx, ((((*(rules).wrapping_offset((rl) as isize))).hdr_lcl) as i32)) };
                        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                            { {
}
_printk(((b"\x013close_aggr_irq_mod: %u \0".as_ptr()) as *const u8), ((((*(rules).wrapping_offset((rl) as isize))).close_aggr_irq_mod) as i32)) };
                        }
                        if ((((*(rules).wrapping_offset((rl) as isize))).hdr_type) == ((((2 as i32)) as u32))) {
                            { {
}
_printk(((b"\x013proc_ctx:%u attrib_mask:%08x \0".as_ptr()) as *const u8), ((*(rules).wrapping_offset((rl) as isize))).hdr_ofst, (((((*(rules).wrapping_offset((rl) as isize))).eq_attrib).rule_eq_bitmap) as i32)) };
                        } else {
                            { {
}
_printk(((b"\x013hdr_ofst:%u attrib_mask:%08x \0".as_ptr()) as *const u8), ((*(rules).wrapping_offset((rl) as isize))).hdr_ofst, (((((*(rules).wrapping_offset((rl) as isize))).eq_attrib).rule_eq_bitmap) as i32)) };
                        }
                        { {
}
_printk(((b"\x013rule_id:%u cnt_id:%hhu prio:%u retain_hdr:%u\n\0".as_ptr()) as *const u8), ((*(rules).wrapping_offset((rl) as isize))).id, ((((*(rules).wrapping_offset((rl) as isize))).cnt_idx) as i32), ((*(rules).wrapping_offset((rl) as isize))).priority, ((((*(rules).wrapping_offset((rl) as isize))).retain_hdr) as i32)) };
                        res = ipa3_attrib_dump_eq((((&raw mut ((*(rules).wrapping_offset((rl) as isize))).eq_attrib)) as *mut ipa_ipfltri_rule_eq));
                        if (res) != 0 {
                            {
                                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed read attrib eq\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1224 as i32)) };
}
 };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed read attrib eq\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1224 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed read attrib eq\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1224 as i32));
                                        }
                                    }
                                }
                            }
                            break '__lbl_bail;
                        }
                    }
                }
                { {
}
_printk(((b"\x013=== Routing Table %d = Non-Hashable Rules ===\n\0".as_ptr()) as *const u8), tbl) };
                rules_num = (128 as i32);
                res = ipa3_rt_read_tbl_from_hw(((tbl) as u32), ip, ((0 as i32)) != 0, rules, (((&raw mut (rules_num))) as *mut i32));
                if (res) != 0 {
                    { {
}
_printk(((b"\x013ERROR - Check the logs\n\0".as_ptr()) as *const u8)) };
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed reading tbl from hw\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1235 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed reading tbl from hw\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1235 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed reading tbl from hw\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1235 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_bail;
                }
                if (!((rules_num) != 0)) {
                    { {
}
_printk(((b"\x013-->No rules. Empty tbl or modem system table\n\0".as_ptr()) as *const u8)) };
                }
                {
                    rl = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = rl; let __nv = (__old).wrapping_add(1); rl = __nv; __old }; }
                        if !(((rl) < (rules_num))) { break '__kf_loop_4; }
                        { {
}
_printk(((b"\x013rule_idx:%d dst ep:%d L:%u \0".as_ptr()) as *const u8), rl, ((*(rules).wrapping_offset((rl) as isize))).dst_pipe_idx, ((((*(rules).wrapping_offset((rl) as isize))).hdr_lcl) as i32)) };
                        if ((((*(rules).wrapping_offset((rl) as isize))).hdr_type) == ((((2 as i32)) as u32))) {
                            { {
}
_printk(((b"\x013proc_ctx:%u attrib_mask:%08x \0".as_ptr()) as *const u8), ((*(rules).wrapping_offset((rl) as isize))).hdr_ofst, (((((*(rules).wrapping_offset((rl) as isize))).eq_attrib).rule_eq_bitmap) as i32)) };
                        } else {
                            { {
}
_printk(((b"\x013hdr_ofst:%u attrib_mask:%08x \0".as_ptr()) as *const u8), ((*(rules).wrapping_offset((rl) as isize))).hdr_ofst, (((((*(rules).wrapping_offset((rl) as isize))).eq_attrib).rule_eq_bitmap) as i32)) };
                        }
                        { {
}
_printk(((b"\x013rule_id:%u cnt_id:%hhu prio:%u retain_hdr:%u\n\0".as_ptr()) as *const u8), ((*(rules).wrapping_offset((rl) as isize))).id, ((((*(rules).wrapping_offset((rl) as isize))).cnt_idx) as i32), ((*(rules).wrapping_offset((rl) as isize))).priority, ((((*(rules).wrapping_offset((rl) as isize))).retain_hdr) as i32)) };
                        res = ipa3_attrib_dump_eq((((&raw mut ((*(rules).wrapping_offset((rl) as isize))).eq_attrib)) as *mut ipa_ipfltri_rule_eq));
                        if (res) != 0 {
                            {
                                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed read attrib eq\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1259 as i32)) };
}
 };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed read attrib eq\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1259 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed read attrib eq\n\0".as_ptr()) as *const u8), ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8), (1259 as i32));
                                        }
                                    }
                                }
                            }
                            break '__lbl_bail;
                        }
                    }
                }
                { {
}
_printk(((b"\x013\n\0".as_ptr()) as *const u8)) };
            }
        }
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (1268 as i32);
        (log_info__2).r#type = (((1 as i32)) as u32);
        (log_info__2).id_string = ((b"ipa3_read_rt_hw\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    kfree(((rules) as *const core::ffi::c_void));
    return ((res) as i64);
    0 as i64
}

// source line 1273
unsafe extern "C" fn ipa3_read_proc_ctx(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = (0 as i32);
    let mut tbl: *mut ipa3_hdr_proc_ctx_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_tbl);
    let mut entry: *mut ipa3_hdr_proc_ctx_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
    let mut ofst_words: u32 = 0 as u32;
    tbl = (((&raw mut (*(ipa3_ctx)).hdr_proc_ctx_tbl)) as *mut ipa3_hdr_proc_ctx_tbl);
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    if (*(ipa3_ctx)).hdr_proc_ctx_tbl_lcl {
        { {
}
_printk(((b"\x016Table resides on local memory\n\0".as_ptr()) as *const u8)) };
    } else {
        { {
}
_printk(((b"\x016Table resides on system(ddr) memory\n\0".as_ptr()) as *const u8)) };
    }
    {
        entry = { {
}
((((((((*((((&raw mut (*(tbl)).head_proc_ctx_entry_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_proc_ctx_entry) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa3_hdr_proc_ctx_entry = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_proc_ctx_entry) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(tbl)).head_proc_ctx_entry_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            ofst_words = (((((*((*(entry)).offset_entry)).offset).wrapping_add(((*(ipa3_ctx)).hdr_proc_ctx_tbl).start_offset))) >> (((5 as i32)) as u32));
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"id:%u hdr_proc_type:%s proc_ctx[32B]:%u \0".as_ptr()) as *const u8), (*(entry)).id, (*((((&raw mut (ipa3_hdr_proc_type_name))) as *mut *const u8)).wrapping_offset(((*(entry)).r#type) as isize)), ofst_words)); nbytes = __nv; __nv };
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((nbytes) as isize), (((((4096 as i32)).wrapping_sub(nbytes))) as u64), ((b"hdr[words]:%u\n\0".as_ptr()) as *const u8), (((*((*((*(entry)).hdr)).offset_entry)).offset) >> (((2 as i32)) as u32)))); nbytes = __nv; __nv };
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 1310
unsafe extern "C" fn ipa3_read_flt(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut tbl: *mut ipa3_flt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_tbl);
    let mut entry: *mut ipa3_flt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_entry);
    let mut ip: u32 = 0 as u32;
    let mut rt_tbl: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    let mut rt_tbl_idx: u32 = 0 as u32;
    let mut bitmap: u32 = 0 as u32;
    let mut eq: bool = false;
    let mut res: i32 = 0 as i32;
    '__lbl_bail: {
        ip = (((*(file)).private_data) as u32);
        res = (0 as i32);
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        { {
}
_printk(((b"\x013==== Filtering Tables Start ====\n\0".as_ptr()) as *const u8)) };
        if (*((((&raw mut (*(ipa3_ctx)).flt_tbl_hash_lcl)) as *mut bool)).wrapping_offset((ip) as isize)) {
            { {
}
_printk(((b"\x013Hashable table resides on local memory\n\0".as_ptr()) as *const u8)) };
        } else {
            { {
}
_printk(((b"\x013Hashable table resides on system (ddr) memory\n\0".as_ptr()) as *const u8)) };
        }
        if (*((((&raw mut (*(ipa3_ctx)).flt_tbl_nhash_lcl)) as *mut bool)).wrapping_offset((ip) as isize)) {
            { {
}
_printk(((b"\x013Non-Hashable table resides on local memory\n\0".as_ptr()) as *const u8)) };
        } else {
            { {
}
_printk(((b"\x013Non-Hashable table resides on system (ddr) memory\n\0".as_ptr()) as *const u8)) };
        }
        {
            j = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as u32)) < ((*(ipa3_ctx)).ipa_num_pipes))) { break '__kf_loop_1; }
                if (!(ipa_is_ep_support_flt(j))) {
                    continue '__kf_loop_1;
                }
                tbl = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((j) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset((ip) as isize))) as *mut ipa3_flt_tbl);
                i = (0 as i32);
                {
                    entry = { {
}
((((((((*((((&raw mut (*(tbl)).head_flt_rule_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_flt_entry) };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut ipa3_flt_entry = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_flt_entry) }; entry = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(tbl)).head_flt_rule_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                        if (((*(entry)).cookie) != ((((1468208646 as i32)) as u32))) {
                            continue '__kf_loop_2;
                        }
                        if (((*(entry)).rule).eq_attrib_type) != 0 {
                            rt_tbl_idx = ((*(entry)).rule).rt_tbl_idx;
                            bitmap = (((((*(entry)).rule).eq_attrib).rule_eq_bitmap) as u32);
                            eq = ((1 as i32)) != 0;
                        } else {
                            rt_tbl = ((ipa3_id_find(((*(entry)).rule).rt_tbl_hdl)) as *mut ipa3_rt_tbl);
                            if ((((rt_tbl) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl)))) || ((((*(rt_tbl)).cookie) != ((((1468208645 as i32)) as u32))))) {
                                rt_tbl_idx = (((!((0 as i32)))) as u32);
                            } else {
                                rt_tbl_idx = (*(rt_tbl)).idx;
                            }
                            bitmap = (((*(entry)).rule).attrib).attrib_mask;
                            eq = ((0 as i32)) != 0;
                        }
                        { {
}
_printk(((b"\x013ep_idx:%d rule_idx:%d act:%d rt_tbl_idx:%d \0".as_ptr()) as *const u8), j, i, ((*(entry)).rule).action, rt_tbl_idx) };
                        { {
}
_printk(((b"\x013attrib_mask:%08x retain_hdr:%d eq:%d \0".as_ptr()) as *const u8), bitmap, ((((*(entry)).rule).retain_hdr) as i32), ((eq) as i32)) };
                        { {
}
_printk(((b"\x013hashable:%u rule_id:%u max_prio:%u prio:%u \0".as_ptr()) as *const u8), ((((*(entry)).rule).hashable) as i32), (((*(entry)).rule_id) as i32), ((((*(entry)).rule).max_prio) as i32), (((*(entry)).prio) as i32)) };
                        if (((*(entry)).rule).hashable) != 0 {
                            { {
}
_printk(((b"\x013hash in_sys_preffer:%d, force: %d \0".as_ptr()) as *const u8), (((*((((&raw mut (*(tbl)).in_sys)) as *mut bool)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(tbl)).force_sys)) as *mut bool)).wrapping_offset(((0 as i32)) as isize))) as i32)) };
                        } else {
                            { {
}
_printk(((b"\x013non-hash in_sys_preffer:%d, force: %d \0".as_ptr()) as *const u8), (((*((((&raw mut (*(tbl)).in_sys)) as *mut bool)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(tbl)).force_sys)) as *mut bool)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
                        }
                        { {
}
_printk(((b"\x013enable_stats:%u counter_id:%u\n\0".as_ptr()) as *const u8), ((((*(entry)).rule).enable_stats) as i32), ((((*(entry)).rule).cnt_idx) as i32)) };
                        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
                            { {
}
_printk(((b"\x013pdn index %d, set metadata %d \0".as_ptr()) as *const u8), ((((*(entry)).rule).pdn_idx) as i32), ((((*(entry)).rule).set_metadata) as i32)) };
                        }
                        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                            { {
}
_printk(((b"\x013close_aggr_irq_mod %u \0".as_ptr()) as *const u8), ((((*(entry)).rule).close_aggr_irq_mod) as i32)) };
                        }
                        if eq {
                            res = ipa3_attrib_dump_eq((((&raw mut ((*(entry)).rule).eq_attrib)) as *mut ipa_ipfltri_rule_eq));
                            if (res) != 0 {
                                {
                                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_read_flt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed read attrib eq\n\0".as_ptr()) as *const u8), ((b"ipa3_read_flt\0".as_ptr()) as *const u8), (1387 as i32)) };
}
 };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed read attrib eq\n\0".as_ptr()) as *const u8), ((b"ipa3_read_flt\0".as_ptr()) as *const u8), (1387 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed read attrib eq\n\0".as_ptr()) as *const u8), ((b"ipa3_read_flt\0".as_ptr()) as *const u8), (1387 as i32));
                                            }
                                        }
                                    }
                                }
                                break '__lbl_bail;
                            }
                        } else {
                            ipa3_attrib_dump((((&raw mut ((*(entry)).rule).attrib)) as *mut ipa_rule_attrib), ip);
                        }
                        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((24 as i32)) as u32))) {
                            { {
}
_printk(((b"\x013ttl_update %u \0".as_ptr()) as *const u8), ((((*(entry)).rule).ttl_update) as i32)) };
                        }
                    }
                }
            }
        }
    } // label: bail
    { {
}
_printk(((b"\x013==== Filtering Tables End ====\n\0".as_ptr()) as *const u8)) };
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return ((res) as i64);
    0 as i64
}

// source line 1405
unsafe extern "C" fn ipa3_read_flt_hw(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut pipe: i32 = 0 as i32;
    let mut rl: i32 = 0 as i32;
    let mut rules_num: i32 = 0 as i32;
    let mut rules: *mut ipahal_flt_rule_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_flt_rule_entry);
    let mut ip: u32 = 0 as u32;
    let mut rt_tbl_idx: u32 = 0 as u32;
    let mut bitmap: u32 = 0 as u32;
    let mut res: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_bail: {
        ip = (((*(file)).private_data) as u32);
        res = (0 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Tring to parse %d H/W filtering tables - IP=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8), (1418 as i32), (*(ipa3_ctx)).ep_flt_num, ip);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Tring to parse %d H/W filtering tables - IP=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8), (1418 as i32), (*(ipa3_ctx)).ep_flt_num, ip);
                    }
                }
            }
        }
        rules = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((49152 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((49152 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_flt_rule_entry);
        if (!(!(rules).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1424 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        if (*((((&raw mut (*(ipa3_ctx)).flt_tbl_hash_lcl)) as *mut bool)).wrapping_offset((ip) as isize)) {
            { {
}
_printk(((b"\x013Hashable table resides on local memory\n\0".as_ptr()) as *const u8)) };
        } else {
            { {
}
_printk(((b"\x013Hashable table resides on system (ddr) memory\n\0".as_ptr()) as *const u8)) };
        }
        if (*((((&raw mut (*(ipa3_ctx)).flt_tbl_nhash_lcl)) as *mut bool)).wrapping_offset((ip) as isize)) {
            { {
}
_printk(((b"\x013Non-Hashable table resides on local memory\n\0".as_ptr()) as *const u8)) };
        } else {
            { {
}
_printk(((b"\x013Non-Hashable table resides on system (ddr) memory\n\0".as_ptr()) as *const u8)) };
        }
        {
            pipe = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pipe; let __nv = (__old).wrapping_add(1); pipe = __nv; __old }; }
                if !(((((pipe) as u32)) < ((*(ipa3_ctx)).ipa_num_pipes))) { break '__kf_loop_1; }
                if (!(ipa_is_ep_support_flt(pipe))) {
                    continue '__kf_loop_1;
                }
                { {
}
_printk(((b"\x013=== Filtering Table ep:%d = Hashable Rules ===\n\0".as_ptr()) as *const u8), pipe) };
                rules_num = (128 as i32);
                res = ipa3_flt_read_tbl_from_hw(((pipe) as u32), ip, ((1 as i32)) != 0, rules, (((&raw mut (rules_num))) as *mut i32));
                if (res) != 0 {
                    { {
}
_printk(((b"\x013ERROR - Check the logs\n\0".as_ptr()) as *const u8)) };
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed reading tbl from hw\n\0".as_ptr()) as *const u8), ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8), (1446 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed reading tbl from hw\n\0".as_ptr()) as *const u8), ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8), (1446 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed reading tbl from hw\n\0".as_ptr()) as *const u8), ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8), (1446 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_bail;
                }
                if (!((rules_num) != 0)) {
                    { {
}
_printk(((b"\x013-->No rules. Empty tbl or modem sys table\n\0".as_ptr()) as *const u8)) };
                }
                {
                    rl = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = rl; let __nv = (__old).wrapping_add(1); rl = __nv; __old }; }
                        if !(((rl) < (rules_num))) { break '__kf_loop_2; }
                        rt_tbl_idx = (((*(rules).wrapping_offset((rl) as isize))).rule).rt_tbl_idx;
                        bitmap = ((((((*(rules).wrapping_offset((rl) as isize))).rule).eq_attrib).rule_eq_bitmap) as u32);
                        { {
}
_printk(((b"\x013ep_idx:%d rule_idx:%d act:%d rt_tbl_idx:%d \0".as_ptr()) as *const u8), pipe, rl, (((*(rules).wrapping_offset((rl) as isize))).rule).action, rt_tbl_idx) };
                        { {
}
_printk(((b"\x013attrib_mask:%08x retain_hdr:%d \0".as_ptr()) as *const u8), bitmap, (((((*(rules).wrapping_offset((rl) as isize))).rule).retain_hdr) as i32)) };
                        { {
}
_printk(((b"\x013rule_id:%u cnt_id:%hhu prio:%u\n\0".as_ptr()) as *const u8), ((*(rules).wrapping_offset((rl) as isize))).id, ((((*(rules).wrapping_offset((rl) as isize))).cnt_idx) as i32), ((*(rules).wrapping_offset((rl) as isize))).priority) };
                        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                            { {
}
_printk(((b"\x013close_aggr_irq_mod %u\n\0".as_ptr()) as *const u8), (((((*(rules).wrapping_offset((rl) as isize))).rule).close_aggr_irq_mod) as i32)) };
                        }
                        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
                            { {
}
_printk(((b"\x013pdn: %u, set_metadata: %u \0".as_ptr()) as *const u8), (((((*(rules).wrapping_offset((rl) as isize))).rule).pdn_idx) as i32), (((((*(rules).wrapping_offset((rl) as isize))).rule).set_metadata) as i32)) };
                        }
                        res = ipa3_attrib_dump_eq((((&raw mut (((*(rules).wrapping_offset((rl) as isize))).rule).eq_attrib)) as *mut ipa_ipfltri_rule_eq));
                        if (res) != 0 {
                            {
                                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed read attrib eq\n\0".as_ptr()) as *const u8), ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8), (1471 as i32)) };
}
 };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed read attrib eq\n\0".as_ptr()) as *const u8), ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8), (1471 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed read attrib eq\n\0".as_ptr()) as *const u8), ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8), (1471 as i32));
                                        }
                                    }
                                }
                            }
                            break '__lbl_bail;
                        }
                    }
                }
                { {
}
_printk(((b"\x013=== Filtering Table ep:%d = Non-Hashable Rules ===\n\0".as_ptr()) as *const u8), pipe) };
                rules_num = (128 as i32);
                res = ipa3_flt_read_tbl_from_hw(((pipe) as u32), ip, ((0 as i32)) != 0, rules, (((&raw mut (rules_num))) as *mut i32));
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed reading tbl from hw\n\0".as_ptr()) as *const u8), ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8), (1482 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed reading tbl from hw\n\0".as_ptr()) as *const u8), ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8), (1482 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed reading tbl from hw\n\0".as_ptr()) as *const u8), ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8), (1482 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_bail;
                }
                if (!((rules_num) != 0)) {
                    { {
}
_printk(((b"\x013-->No rules. Empty tbl or modem sys table\n\0".as_ptr()) as *const u8)) };
                }
                {
                    rl = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = rl; let __nv = (__old).wrapping_add(1); rl = __nv; __old }; }
                        if !(((rl) < (rules_num))) { break '__kf_loop_3; }
                        rt_tbl_idx = (((*(rules).wrapping_offset((rl) as isize))).rule).rt_tbl_idx;
                        bitmap = ((((((*(rules).wrapping_offset((rl) as isize))).rule).eq_attrib).rule_eq_bitmap) as u32);
                        { {
}
_printk(((b"\x013ep_idx:%d rule_idx:%d act:%d rt_tbl_idx:%d \0".as_ptr()) as *const u8), pipe, rl, (((*(rules).wrapping_offset((rl) as isize))).rule).action, rt_tbl_idx) };
                        { {
}
_printk(((b"\x013attrib_mask:%08x retain_hdr:%d \0".as_ptr()) as *const u8), bitmap, (((((*(rules).wrapping_offset((rl) as isize))).rule).retain_hdr) as i32)) };
                        { {
}
_printk(((b"\x013rule_id:%u cnt_id:%hhu prio:%u\n\0".as_ptr()) as *const u8), ((*(rules).wrapping_offset((rl) as isize))).id, ((((*(rules).wrapping_offset((rl) as isize))).cnt_idx) as i32), ((*(rules).wrapping_offset((rl) as isize))).priority) };
                        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                            { {
}
_printk(((b"\x013close_aggr_irq_mod %u\n\0".as_ptr()) as *const u8), (((((*(rules).wrapping_offset((rl) as isize))).rule).close_aggr_irq_mod) as i32)) };
                        }
                        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
                            { {
}
_printk(((b"\x013pdn: %u, set_metadata: %u \0".as_ptr()) as *const u8), (((((*(rules).wrapping_offset((rl) as isize))).rule).pdn_idx) as i32), (((((*(rules).wrapping_offset((rl) as isize))).rule).set_metadata) as i32)) };
                        }
                        res = ipa3_attrib_dump_eq((((&raw mut (((*(rules).wrapping_offset((rl) as isize))).rule).eq_attrib)) as *mut ipa_ipfltri_rule_eq));
                        if (res) != 0 {
                            {
                                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed read attrib eq\n\0".as_ptr()) as *const u8), ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8), (1506 as i32)) };
}
 };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed read attrib eq\n\0".as_ptr()) as *const u8), ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8), (1506 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed read attrib eq\n\0".as_ptr()) as *const u8), ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8), (1506 as i32));
                                        }
                                    }
                                }
                            }
                            break '__lbl_bail;
                        }
                    }
                }
                { {
}
_printk(((b"\x013\n\0".as_ptr()) as *const u8)) };
            }
        }
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    kfree(((rules) as *const core::ffi::c_void));
    {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (1516 as i32);
        (log_info__2).r#type = (((1 as i32)) as u32);
        (log_info__2).id_string = ((b"ipa3_read_flt_hw\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return ((res) as i64);
    0 as i64
}

// source line 1520
unsafe extern "C" fn ipa3_read_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut connect: u32 = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ipa3_ctx)).ipa_num_pipes))) { break '__kf_loop_1; }
            { let __old = connect; let __nv = (__old | (((((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((i) as isize))).valid) << ((i) as u32))) as u32))); connect = __nv; __nv };
        }
    }
    nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"sw_tx=%u\nhw_tx=%u\ntx_non_linear=%u\ntx_compl=%u\nwan_rx=%u\nstat_compl=%u\nlan_aggr_close=%u\nwan_aggr_close=%u\nact_clnt=%u\ncon_clnt_bmap=0x%x\nwan_rx_empty=%u\nwan_rx_empty_coal=%u\nwan_repl_rx_empty=%u\nrmnet_ll_rx_empty=%u\nrmnet_ll_repl_rx_empty=%u\nlan_rx_empty=%u\nlan_repl_rx_empty=%u\nflow_enable=%u\nflow_disable=%u\nrx_page_drop_cnt=%u\nlower_order=%llu\nrmnet_notifier_enabled=%u\nnum_buff_above_thresh_for_def_pipe_notified=%u\nnum_buff_below_thresh_for_def_pipe_notified=%u\nnum_buff_above_thresh_for_coal_pipe_notified=%u\nnum_buff_below_thresh_for_coal_pipe_notified=%u\nnum_buff_above_thresh_for_ll_pipe_notified=%u\nnum_buff_below_thresh_for_ll_pipe_notified=%u\nnum_free_page_task_scheduled=%u\npipe_setup_fail_cnt=%u\nttl_count=%u\n\0".as_ptr()) as *const u8), ((*(ipa3_ctx)).stats).tx_sw_pkts, ((*(ipa3_ctx)).stats).tx_hw_pkts, ((*(ipa3_ctx)).stats).tx_non_linear, ((*(ipa3_ctx)).stats).tx_pkts_compl, ((*(ipa3_ctx)).stats).rx_pkts, ((*(ipa3_ctx)).stats).stat_compl, ((*(ipa3_ctx)).stats).aggr_close, ((*(ipa3_ctx)).stats).wan_aggr_close, atomic_read((((((&raw mut ((*(ipa3_ctx)).ipa3_active_clients).cnt)) as *mut atomic_t)) as *const atomic_t)), connect, ((*(ipa3_ctx)).stats).wan_rx_empty, ((*(ipa3_ctx)).stats).wan_rx_empty_coal, ((*(ipa3_ctx)).stats).wan_repl_rx_empty, ((*(ipa3_ctx)).stats).rmnet_ll_rx_empty, ((*(ipa3_ctx)).stats).rmnet_ll_repl_rx_empty, ((*(ipa3_ctx)).stats).lan_rx_empty, ((*(ipa3_ctx)).stats).lan_repl_rx_empty, ((*(ipa3_ctx)).stats).flow_enable, ((*(ipa3_ctx)).stats).flow_disable, ((*(ipa3_ctx)).stats).rx_page_drop_cnt, ((*(ipa3_ctx)).stats).lower_order, (((*(ipa3_ctx)).ipa_rmnet_notifier_enabled) as i32), atomic_read((((((&raw mut ((*(ipa3_ctx)).stats).num_buff_above_thresh_for_def_pipe_notified)) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut ((*(ipa3_ctx)).stats).num_buff_below_thresh_for_def_pipe_notified)) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut ((*(ipa3_ctx)).stats).num_buff_above_thresh_for_coal_pipe_notified)) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut ((*(ipa3_ctx)).stats).num_buff_below_thresh_for_coal_pipe_notified)) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut ((*(ipa3_ctx)).stats).num_buff_above_thresh_for_ll_pipe_notified)) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut ((*(ipa3_ctx)).stats).num_buff_below_thresh_for_ll_pipe_notified)) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut ((*(ipa3_ctx)).stats).num_free_page_task_scheduled)) as *mut atomic_t)) as *const atomic_t)), ((*(ipa3_ctx)).stats).pipe_setup_fail_cnt, ((*(ipa3_ctx)).stats).ttl_cnt);
    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((15 as i32)))) { break '__kf_loop_2; }
            nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"lan_rx_excp[%u:%20s]=%u\n\0".as_ptr()) as *const u8), i, ipahal_pkt_status_exception_str(((i) as u32)), (*((((&raw mut ((*(ipa3_ctx)).stats).rx_excp_pkts)) as *mut u32)).wrapping_offset((i) as isize)));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        }
    }
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
}

// source line 1609
unsafe extern "C" fn ipa3_read_odlstats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"ODL received pkt =%u\nODL processed pkt to DIAG=%u\nODL dropped pkt =%u\nODL packet in queue  =%u\n\0".as_ptr()) as *const u8), ((*(ipa3_odl_ctx)).stats).odl_rx_pkt, ((*(ipa3_odl_ctx)).stats).odl_tx_diag_pkt, ((*(ipa3_odl_ctx)).stats).odl_drop_pkt, atomic_read((((((&raw mut ((*(ipa3_odl_ctx)).stats).numer_in_queue)) as *mut atomic_t)) as *const atomic_t)));
    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
}

// source line 1631
unsafe extern "C" fn ipa3_read_page_recycle_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut k: i32 = (0 as i32);
    nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"COAL   : Total number of packets replenished =%llu\nCOAL   : Number of page recycled packets  =%llu\nCOAL   : Number of tmp alloc packets  =%llu\nCOAL   : Number of times tasklet scheduled  =%llu\nDEF    : Total number of packets replenished =%llu\nDEF    : Number of page recycled packets =%llu\nDEF    : Number of tmp alloc packets  =%llu\nDEF    : Number of times tasklet scheduled  =%llu\nCOMMON : Number of page recycled in tasklet  =%llu\nCOMMON : Number of times free pages not found in tasklet =%llu\n\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((0 as i32)) as isize))).total_replenished, ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((0 as i32)) as isize))).page_recycled, ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((0 as i32)) as isize))).tmp_alloc, (*((((&raw mut ((*(ipa3_ctx)).stats).num_sort_tasklet_sched)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((1 as i32)) as isize))).total_replenished, ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((1 as i32)) as isize))).page_recycled, ((*((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_stats)) as *mut ipa3_page_recycle_stats)).wrapping_offset(((1 as i32)) as isize))).tmp_alloc, (*((((&raw mut ((*(ipa3_ctx)).stats).num_sort_tasklet_sched)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)), ((*(ipa3_ctx)).stats).page_recycle_cnt_in_tasklet, ((*(ipa3_ctx)).stats).num_of_times_wq_reschd);
    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
    {
        k = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
            if !(((k) < ((2 as i32)))) { break '__kf_loop_1; }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((*(ipa3_ctx)).page_poll_threshold) as i32)))) { break '__kf_loop_2; }
                    nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((4096 as i32)) as u64), ((b"COMMON  : Page replenish efficiency[%d][%d]  =%llu\n\0".as_ptr()) as *const u8), k, i, (*((((((((&raw mut ((*(ipa3_ctx)).stats).page_recycle_cnt)) as *mut [u64; 30])).wrapping_offset((k) as isize))) as *mut u64)).wrapping_offset((i) as isize)));
                    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                }
            }
        }
    }
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
}

// source line 1680
unsafe extern "C" fn ipa3_read_lan_coal_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut i: u32 = 0 as u32;
    let mut buf: [u8; 1024] = core::mem::zeroed::<[u8; 1024]>();
    (*((((&raw mut (buf))) as *mut u8))) = (0 as u8);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((17 as u64)))) { break '__kf_loop_1; }
            { let __old = nbytes; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((nbytes) as isize), (((1024u64)).wrapping_sub(((nbytes) as u64))), ((b"(%u/%llu) \0".as_ptr()) as *const u8), i, (*((((&raw mut (((*(ipa3_ctx)).stats).coal).coal_veid)) as *mut u64)).wrapping_offset((i) as isize)))); nbytes = __nv; __nv };
        }
    }
    nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"LAN COAL rx            = %llu\nLAN COAL pkts          = %llu\nLAN COAL left as is    = %llu\nLAN COAL reconstructed = %llu\nLAN COAL hdr qmap err  = %llu\nLAN COAL hdr nlo err   = %llu\nLAN COAL hdr pkt err   = %llu\nLAN COAL csum err      = %llu\nLAN COAL ip invalid    = %llu\nLAN COAL trans invalid = %llu\nLAN COAL tcp           = %llu\nLAN COAL tcp bytes     = %llu\nLAN COAL udp           = %llu\nLAN COAL udp bytes     = %llu\nLAN COAL (veid/cnt)...(veid/cnt) = %s\n\0".as_ptr()) as *const u8), (((*(ipa3_ctx)).stats).coal).coal_rx, (((*(ipa3_ctx)).stats).coal).coal_pkts, (((*(ipa3_ctx)).stats).coal).coal_left_as_is, (((*(ipa3_ctx)).stats).coal).coal_reconstructed, (((*(ipa3_ctx)).stats).coal).coal_hdr_qmap_err, (((*(ipa3_ctx)).stats).coal).coal_hdr_nlo_err, (((*(ipa3_ctx)).stats).coal).coal_hdr_pkt_err, (((*(ipa3_ctx)).stats).coal).coal_csum_err, (((*(ipa3_ctx)).stats).coal).coal_ip_invalid, (((*(ipa3_ctx)).stats).coal).coal_trans_invalid, (((*(ipa3_ctx)).stats).coal).coal_tcp, (((*(ipa3_ctx)).stats).coal).coal_tcp_bytes, (((*(ipa3_ctx)).stats).coal).coal_udp, (((*(ipa3_ctx)).stats).coal).coal_udp_bytes, (((&raw mut (buf))) as *mut u8));
    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
}

// source line 1745
unsafe extern "C" fn ipa3_read_cache_recycle_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"COAL  (cache) : Total number of pkts replenished =%llu\nCOAL  (cache) : Number of pkts alloced  =%llu\nCOAL  (cache) : Number of pkts not alloced  =%llu\nDEF   (cache) : Total number of pkts replenished =%llu\nDEF   (cache) : Number of pkts alloced  =%llu\nDEF   (cache) : Number of pkts not alloced  =%llu\nOTHER (cache) : Total number of packets replenished =%llu\nOTHER (cache) : Number of pkts alloced  =%llu\nOTHER (cache) : Number of pkts not alloced  =%llu\n\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(ipa3_ctx)).stats).cache_recycle_stats)) as *mut ipa3_cache_recycle_stats)).wrapping_offset(((0 as i32)) as isize))).tot_pkt_replenished, ((*((((&raw mut ((*(ipa3_ctx)).stats).cache_recycle_stats)) as *mut ipa3_cache_recycle_stats)).wrapping_offset(((0 as i32)) as isize))).pkt_allocd, ((*((((&raw mut ((*(ipa3_ctx)).stats).cache_recycle_stats)) as *mut ipa3_cache_recycle_stats)).wrapping_offset(((0 as i32)) as isize))).pkt_found, ((*((((&raw mut ((*(ipa3_ctx)).stats).cache_recycle_stats)) as *mut ipa3_cache_recycle_stats)).wrapping_offset(((1 as i32)) as isize))).tot_pkt_replenished, ((*((((&raw mut ((*(ipa3_ctx)).stats).cache_recycle_stats)) as *mut ipa3_cache_recycle_stats)).wrapping_offset(((1 as i32)) as isize))).pkt_allocd, ((*((((&raw mut ((*(ipa3_ctx)).stats).cache_recycle_stats)) as *mut ipa3_cache_recycle_stats)).wrapping_offset(((1 as i32)) as isize))).pkt_found, ((*((((&raw mut ((*(ipa3_ctx)).stats).cache_recycle_stats)) as *mut ipa3_cache_recycle_stats)).wrapping_offset(((2 as i32)) as isize))).tot_pkt_replenished, ((*((((&raw mut ((*(ipa3_ctx)).stats).cache_recycle_stats)) as *mut ipa3_cache_recycle_stats)).wrapping_offset(((2 as i32)) as isize))).pkt_allocd, ((*((((&raw mut ((*(ipa3_ctx)).stats).cache_recycle_stats)) as *mut ipa3_cache_recycle_stats)).wrapping_offset(((2 as i32)) as isize))).pkt_found);
    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
}

// source line 1784
unsafe extern "C" fn ipa3_read_wstats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut cnt: i32 = 0 as i32;
    let mut nbytes: i32 = 0 as i32;
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut client: u32 = 0 as u32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                cnt = (0 as i32);
                client = (((10 as i32)) as u32);
                '__kf_loop_1: loop {
                    '__kf_dw_1: {
                        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s\n\0".as_ptr()) as *const u8), ((b"Client IPA_CLIENT_WLAN1_PROD Stats:\0".as_ptr()) as *mut u8));
                        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                        ipa_ep_idx = ipa_get_ep_mapping(client);
                        if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
                            nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s\n\0".as_ptr()) as *const u8), ((b"Not up\0".as_ptr()) as *mut u8));
                            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                            break '__kf_loop_1;
                        }
                        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
                        if (((*(ep)).valid) != ((1 as i32))) {
                            nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s\n\0".as_ptr()) as *const u8), ((b"Not up\0".as_ptr()) as *mut u8));
                            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                            break '__kf_loop_1;
                        }
                        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s %10u\n\0".as_ptr()) as *const u8), ((b"Avail Fifo Desc:\0".as_ptr()) as *mut u8), atomic_read((((((&raw mut (*(ep)).avail_fifo_desc)) as *mut atomic_t)) as *const atomic_t)));
                        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s %10u\n\0".as_ptr()) as *const u8), ((b"Rx Pkts Rcvd:\0".as_ptr()) as *mut u8), ((*(ep)).wstats).rx_pkts_rcvd);
                        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s %10u\n\0".as_ptr()) as *const u8), ((b"Rx Pkts Status Rcvd:\0".as_ptr()) as *mut u8), ((*(ep)).wstats).rx_pkts_status_rcvd);
                        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s %10u\n\0".as_ptr()) as *const u8), ((b"Rx DH Rcvd:\0".as_ptr()) as *mut u8), ((*(ep)).wstats).rx_hd_rcvd);
                        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s %10u\n\0".as_ptr()) as *const u8), ((b"Rx DH Processed:\0".as_ptr()) as *mut u8), ((*(ep)).wstats).rx_hd_processed);
                        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s %10u\n\0".as_ptr()) as *const u8), ((b"Rx DH Sent Back:\0".as_ptr()) as *mut u8), ((*(ep)).wstats).rx_hd_reply);
                        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s %10u\n\0".as_ptr()) as *const u8), ((b"Rx Pkt Leak:\0".as_ptr()) as *mut u8), ((*(ep)).wstats).rx_pkt_leak);
                        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s %10u\n\n\0".as_ptr()) as *const u8), ((b"Rx DP Fail:\0".as_ptr()) as *mut u8), ((*(ep)).wstats).rx_dp_fail);
                        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                    }
                    if !(((0 as i32)) != 0) { break '__kf_loop_1; }
                }
                client = (((11 as i32)) as u32);
                nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s\n\0".as_ptr()) as *const u8), ((b"Client IPA_CLIENT_WLAN1_CONS Stats:\0".as_ptr()) as *mut u8));
                { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(((1 as i32)) != 0)) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                ipa_ep_idx = ipa_get_ep_mapping(client);
                if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
                    nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s\n\0".as_ptr()) as *const u8), ((b"Not up\0".as_ptr()) as *mut u8));
                    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
                if (((*(ep)).valid) != ((1 as i32))) {
                    nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s\n\0".as_ptr()) as *const u8), ((b"Not up\0".as_ptr()) as *mut u8));
                    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s %10u\n\0".as_ptr()) as *const u8), ((b"Tx Pkts Received:\0".as_ptr()) as *mut u8), ((*(ep)).wstats).tx_pkts_rcvd);
                { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s %10u\n\0".as_ptr()) as *const u8), ((b"Tx Pkts Sent:\0".as_ptr()) as *mut u8), ((*(ep)).wstats).tx_pkts_sent);
                { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s %10u\n\n\0".as_ptr()) as *const u8), ((b"Tx Pkts Dropped:\0".as_ptr()) as *mut u8), ((*(ep)).wstats).tx_pkts_dropped);
                { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                if !((*(ep)).sys).is_null() {
                    nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s %10u\n\n\0".as_ptr()) as *const u8), ((b"sys len:\0".as_ptr()) as *mut u8), (*((*(ep)).sys)).len);
                    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                    nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s %10u\n\n\0".as_ptr()) as *const u8), ((b"rx_pool_sz:\0".as_ptr()) as *mut u8), (*((*(ep)).sys)).rx_pool_sz);
                    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: nxt_clnt_cons
            2 => {
                match ((client) as i128) {
                    11 => '__kf_sw_2: {
                        client = (((13 as i32)) as u32);
                        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s\n\0".as_ptr()) as *const u8), ((b"Client IPA_CLIENT_WLAN2_CONS Stats:\0".as_ptr()) as *mut u8));
                        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                        __kforge_lbl = 1; continue '__kforge_sm;
                    },
                    13 => '__kf_sw_2: {
                        client = (((119 as i32)) as u32);
                        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s\n\0".as_ptr()) as *const u8), ((b"Client IPA_CLIENT_WLAN2_CONS1 Stats:\0".as_ptr()) as *mut u8));
                        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                        __kforge_lbl = 1; continue '__kforge_sm;
                    },
                    119 => '__kf_sw_2: {
                        client = (((15 as i32)) as u32);
                        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s\n\0".as_ptr()) as *const u8), ((b"Client IPA_CLIENT_WLAN3_CONS Stats:\0".as_ptr()) as *mut u8));
                        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                        __kforge_lbl = 1; continue '__kforge_sm;
                    },
                    15 => '__kf_sw_2: {
                        client = (((17 as i32)) as u32);
                        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s\n\0".as_ptr()) as *const u8), ((b"Client IPA_CLIENT_WLAN4_CONS Stats:\0".as_ptr()) as *mut u8));
                        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                        __kforge_lbl = 1; continue '__kforge_sm;
                    },
                    _ => '__kf_sw_2: {
                        break '__kf_sw_2;
                    },
                }
                __kforge_lbl = 3; continue '__kforge_sm;
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"\n%25s\n\0".as_ptr()) as *const u8), ((b"All Wlan Consumer pipes stats:\0".as_ptr()) as *mut u8));
                { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s %10u\n\0".as_ptr()) as *const u8), ((b"Tx Comm Buff Allocated:\0".as_ptr()) as *mut u8), ((*(ipa3_ctx)).wc_memb).wlan_comm_total_cnt);
                { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s %10u\n\0".as_ptr()) as *const u8), ((b"Tx Comm Buff Avail:\0".as_ptr()) as *mut u8), ((*(ipa3_ctx)).wc_memb).wlan_comm_free_cnt);
                { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%25s %10u\n\n\0".as_ptr()) as *const u8), ((b"Total Tx Pkts Freed:\0".as_ptr()) as *mut u8), ((*(ipa3_ctx)).wc_memb).total_tx_pkts_freed);
                { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i64
}

// source line 1957
unsafe extern "C" fn ipa3_read_ntn(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut stats: Ipa3HwStatsNTNInfoData_t = core::mem::zeroed::<Ipa3HwStatsNTNInfoData_t>();
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    if (!((ipa3_get_ntn_stats((((&raw mut (stats))) as *mut Ipa3HwStatsNTNInfoData_t))) != 0)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"TX%d num_pkts_psr=%u\nTX%d ringFull=%u\nTX%d ringEmpty=%u\nTX%d ringUsageHigh=%u\nTX%d ringUsageLow=%u\nTX%d RingUtilCount=%u\nTX%d bamFifoFull=%u\nTX%d bamFifoEmpty=%u\nTX%d bamFifoUsageHigh=%u\nTX%d bamFifoUsageLow=%u\nTX%d bamUtilCount=%u\nTX%d num_db=%u\nTX%d num_qmb_int_handled=%u\nTX%d ipa_pipe_number=%u\n\0".as_ptr()) as *const u8), i, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (stats).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).num_pkts_processed)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringFull)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringEmpty)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringUsageHigh)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringUsageLow)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).RingUtilCount)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoFull)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoEmpty)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageHigh)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageLow)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamUtilCount)) as *const u32), i, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (stats).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).num_db)) as *const u32), i, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (stats).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).num_qmb_int_handled)) as *const u32), i, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (stats).tx_ch_stats)) as *mut NTN3TxInfoData_t)).wrapping_offset((i) as isize))).ipa_pipe_number)) as *const u32));
                { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
                nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"RX%d num_pkts_psr=%u\nRX%d ringFull=%u\nRX%d ringEmpty=%u\nRX%d ringUsageHigh=%u\nRX%d ringUsageLow=%u\nRX%d RingUtilCount=%u\nRX%d bamFifoFull=%u\nRX%d bamFifoEmpty=%u\nRX%d bamFifoUsageHigh=%u\nRX%d bamFifoUsageLow=%u\nRX%d bamUtilCount=%u\nRX%d num_db=%u\nRX%d num_qmb_int_handled=%u\nRX%d ipa_pipe_number=%u\n\0".as_ptr()) as *const u8), i, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (stats).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).num_pkts_processed)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringFull)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringEmpty)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringUsageHigh)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).ringUsageLow)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ring_stats)) as *mut IpaHwRingStats_t)).RingUtilCount)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoFull)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoEmpty)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageHigh)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageLow)) as *const u32), i, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut (stats).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).gsi_stats)) as *mut IpaHwBamStats_t)).bamUtilCount)) as *const u32), i, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (stats).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).num_db)) as *const u32), i, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (stats).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).num_qmb_int_handled)) as *const u32), i, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (stats).rx_ch_stats)) as *mut NTN3RxInfoData_t)).wrapping_offset((i) as isize))).ipa_pipe_number)) as *const u32));
                { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            }
        }
    } else {
        nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Fail to read NTN stats\n\0".as_ptr()) as *const u8));
        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
    }
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
}

// source line 2046
unsafe extern "C" fn ipa3_read_wdi(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut stats: IpaHwStatsWDIInfoData_t = core::mem::zeroed::<IpaHwStatsWDIInfoData_t>();
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut tx_ch_ptr: *mut IpaHwStatsWDITxInfoData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwStatsWDITxInfoData_t);
    if (!((ipa_get_wdi_stats((((&raw mut (stats))) as *mut IpaHwStatsWDIInfoData_t))) != 0)) {
        tx_ch_ptr = (((&raw mut (stats).tx_ch_stats)) as *mut IpaHwStatsWDITxInfoData_t);
        nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"TX num_pkts_processed=%u\nTX copy_engine_doorbell_value=%u\nTX num_db_fired=%u\nTX ringFull=%u\nTX ringEmpty=%u\nTX ringUsageHigh=%u\nTX ringUsageLow=%u\nTX RingUtilCount=%u\nTX bamFifoFull=%u\nTX bamFifoEmpty=%u\nTX bamFifoUsageHigh=%u\nTX bamFifoUsageLow=%u\nTX bamUtilCount=%u\nTX num_db=%u\nTX num_unexpected_db=%u\nTX num_bam_int_handled=%u\nTX num_bam_int_in_non_running_state=%u\nTX num_qmb_int_handled=%u\nTX num_bam_int_handled_while_wait_for_bam=%u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(tx_ch_ptr)).num_pkts_processed)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(tx_ch_ptr)).copy_engine_doorbell_value)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(tx_ch_ptr)).num_db_fired)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(tx_ch_ptr)).tx_comp_ring_stats)) as *mut IpaHwRingStats_t)).ringFull)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(tx_ch_ptr)).tx_comp_ring_stats)) as *mut IpaHwRingStats_t)).ringEmpty)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(tx_ch_ptr)).tx_comp_ring_stats)) as *mut IpaHwRingStats_t)).ringUsageHigh)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(tx_ch_ptr)).tx_comp_ring_stats)) as *mut IpaHwRingStats_t)).ringUsageLow)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(tx_ch_ptr)).tx_comp_ring_stats)) as *mut IpaHwRingStats_t)).RingUtilCount)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(tx_ch_ptr)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoFull)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(tx_ch_ptr)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoEmpty)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(tx_ch_ptr)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageHigh)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(tx_ch_ptr)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageLow)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(tx_ch_ptr)).bam_stats)) as *mut IpaHwBamStats_t)).bamUtilCount)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(tx_ch_ptr)).num_db)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(tx_ch_ptr)).num_unexpected_db)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(tx_ch_ptr)).num_bam_int_handled)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(tx_ch_ptr)).num_bam_int_in_non_running_state)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(tx_ch_ptr)).num_qmb_int_handled)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(tx_ch_ptr)).num_bam_int_handled_while_wait_for_bam)) as *const u32));
        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"RX max_outstanding_pkts=%u\nRX num_pkts_processed=%u\nRX rx_ring_rp_value=%u\nRX ringFull=%u\nRX ringEmpty=%u\nRX ringUsageHigh=%u\nRX ringUsageLow=%u\nRX RingUtilCount=%u\nRX bamFifoFull=%u\nRX bamFifoEmpty=%u\nRX bamFifoUsageHigh=%u\nRX bamFifoUsageLow=%u\nRX bamUtilCount=%u\nRX num_bam_int_handled=%u\nRX num_db=%u\nRX num_unexpected_db=%u\nRX num_pkts_in_dis_uninit_state=%u\nRX num_ic_inj_vdev_change=%u\nRX num_ic_inj_fw_desc_change=%u\nRX num_qmb_int_handled=%u\nRX reserved1=%u\nRX reserved2=%u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).max_outstanding_pkts)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_pkts_processed)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ring_rp_value)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ind_ring_stats)) as *mut IpaHwRingStats_t)).ringFull)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ind_ring_stats)) as *mut IpaHwRingStats_t)).ringEmpty)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ind_ring_stats)) as *mut IpaHwRingStats_t)).ringUsageHigh)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ind_ring_stats)) as *mut IpaHwRingStats_t)).ringUsageLow)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).rx_ind_ring_stats)) as *mut IpaHwRingStats_t)).RingUtilCount)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoFull)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoEmpty)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageHigh)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamFifoUsageLow)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).bam_stats)) as *mut IpaHwBamStats_t)).bamUtilCount)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_bam_int_handled)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_db)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_unexpected_db)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_pkts_in_dis_uninit_state)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_ic_inj_vdev_change)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_ic_inj_fw_desc_change)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).num_qmb_int_handled)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).reserved1)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (stats).rx_ch_stats)) as *mut IpaHwStatsWDIRxInfoData_t)).reserved2)) as *const u32));
        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
    } else {
        nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Fail to read WDI stats\n\0".as_ptr()) as *const u8));
        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
    }
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
}

// source line 2151
unsafe extern "C" fn ipa3_write_dbg_cnt(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut option: u32 = (0 as u32);
    let mut dbg_cnt_ctrl: ipahal_reg_debug_cnt_ctrl = core::mem::zeroed::<ipahal_reg_debug_cnt_ctrl>();
    let mut ret: i32 = 0 as i32;
    if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d IPA_DEBUG_CNT_CTRL is not supported in IPA 4.0\n\0".as_ptr()) as *const u8), ((b"ipa3_write_dbg_cnt\0".as_ptr()) as *const u8), (2159 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA_DEBUG_CNT_CTRL is not supported in IPA 4.0\n\0".as_ptr()) as *const u8), ((b"ipa3_write_dbg_cnt\0".as_ptr()) as *const u8), (2159 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA_DEBUG_CNT_CTRL is not supported in IPA 4.0\n\0".as_ptr()) as *const u8), ((b"ipa3_write_dbg_cnt\0".as_ptr()) as *const u8), (2159 as i32));
                    }
                }
            }
        }
        return ((((1 as i32)).wrapping_neg()) as i64);
    }
    ret = kstrtou32_from_user(buf, count, (0 as u32), (((&raw mut (option))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    memset((((((&raw mut (dbg_cnt_ctrl))) as *mut ipahal_reg_debug_cnt_ctrl)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (dbg_cnt_ctrl).r#type = (((2 as i32)) as u32);
    (dbg_cnt_ctrl).product = ((1 as i32)) != 0;
    (dbg_cnt_ctrl).src_pipe = (((255 as i32)) as u8);
    (dbg_cnt_ctrl).rule_idx_pipe_rule = ((0 as i32)) != 0;
    (dbg_cnt_ctrl).rule_idx = (0 as u16);
    if ((option) == ((((1 as i32)) as u32))) {
        (dbg_cnt_ctrl).en = ((1 as i32)) != 0;
    } else {
        (dbg_cnt_ctrl).en = ((0 as i32)) != 0;
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2178 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_write_dbg_cnt\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    ipahal_write_reg_n_fields((((65 as i32)) as u32), (0 as u32), (((((&raw mut (dbg_cnt_ctrl))) as *mut ipahal_reg_debug_cnt_ctrl)) as *const core::ffi::c_void));
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2180 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_write_dbg_cnt\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return ((count) as i64);
}

// source line 2185
unsafe extern "C" fn ipa3_read_dbg_cnt(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = 0 as i32;
    let mut regval: u32 = 0 as u32;
    if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d IPA_DEBUG_CNT_REG is not supported in IPA 4.0\n\0".as_ptr()) as *const u8), ((b"ipa3_read_dbg_cnt\0".as_ptr()) as *const u8), (2192 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA_DEBUG_CNT_REG is not supported in IPA 4.0\n\0".as_ptr()) as *const u8), ((b"ipa3_read_dbg_cnt\0".as_ptr()) as *const u8), (2192 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA_DEBUG_CNT_REG is not supported in IPA 4.0\n\0".as_ptr()) as *const u8), ((b"ipa3_read_dbg_cnt\0".as_ptr()) as *const u8), (2192 as i32));
                    }
                }
            }
        }
        return ((((1 as i32)).wrapping_neg()) as i64);
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2196 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_read_dbg_cnt\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    regval = ipahal_read_reg_n((((56 as i32)) as u32), (0 as u32));
    nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"IPA_DEBUG_CNT_REG_0=0x%x\n\0".as_ptr()) as *const u8), regval);
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2201 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_read_dbg_cnt\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 2206
unsafe extern "C" fn ipa3_read_msg(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((58 as u64)))) { break '__kf_loop_1; }
            nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"msg[%u:%27s] W:%u R:%u\n\0".as_ptr()) as *const u8), i, (*((((&raw mut (ipa3_event_name))) as *mut *const u8)).wrapping_offset((i) as isize)), (*((((&raw mut ((*(ipa3_ctx)).stats).msg_w)) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut ((*(ipa3_ctx)).stats).msg_r)) as *mut u32)).wrapping_offset((i) as isize)));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        }
    }
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
}

// source line 2225
unsafe extern "C" fn ipa3_read_table(mut table_addr: *mut u8, mut table_size: u32, mut total_num_entries: *mut u32, mut rule_id: *mut u32, mut nat_type: u32) {
    let mut result: i32 = 0 as i32;
    let mut entry: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut entry_size: u64 = 0 as u64;
    let mut entry_zeroed: bool = false;
    let mut entry_valid: bool = false;
    let mut i: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut id: u32 = 0 as u32;
    let mut buff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buff_size: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_bail: {
        '__lbl_free_buf: {
            num_entries = (0 as u32);
            id = (*(rule_id));
            buff_size = (((1000 as i32)) as u64);
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_read_table\0".as_ptr()) as *const u8), (2241 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_read_table\0".as_ptr()) as *const u8), (2241 as i32));
                        }
                    }
                }
            }
            if ((table_addr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                { {
}
_printk(((b"\x013NULL NAT table\n\0".as_ptr()) as *const u8)) };
                break '__lbl_bail;
            }
            result = ipahal_nat_entry_size(nat_type, (((&raw mut (entry_size))) as *mut u64));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Failed to retrieve size of %s entry\n\0".as_ptr()) as *const u8), ((b"ipa3_read_table\0".as_ptr()) as *const u8), (2252 as i32), ipahal_nat_type_str(nat_type)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to retrieve size of %s entry\n\0".as_ptr()) as *const u8), ((b"ipa3_read_table\0".as_ptr()) as *const u8), (2252 as i32), ipahal_nat_type_str(nat_type));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to retrieve size of %s entry\n\0".as_ptr()) as *const u8), ((b"ipa3_read_table\0".as_ptr()) as *const u8), (2252 as i32), ipahal_nat_type_str(nat_type));
                            }
                        }
                    }
                }
                break '__lbl_bail;
            }
            buff = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(buff_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(buff_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (!(!(buff).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Out of memory\n\0".as_ptr()) as *const u8), ((b"ipa3_read_table\0".as_ptr()) as *const u8), (2259 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out of memory\n\0".as_ptr()) as *const u8), ((b"ipa3_read_table\0".as_ptr()) as *const u8), (2259 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out of memory\n\0".as_ptr()) as *const u8), ((b"ipa3_read_table\0".as_ptr()) as *const u8), (2259 as i32));
                            }
                        }
                    }
                }
                break '__lbl_bail;
            }
            {
                { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: *mut u8 = table_addr; entry = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __nv } }; { let __old = entry; let __nv = __old.wrapping_offset((entry_size) as isize); entry = __nv; __nv } }; }
                    if !(((i) < (table_size))) { break '__kf_loop_1; }
                    result = ipahal_nat_is_entry_zeroed(nat_type, ((entry) as *mut core::ffi::c_void), (((&raw mut (entry_zeroed))) as *mut bool));
                    if (result) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d Undefined if %s entry is zero\n\0".as_ptr()) as *const u8), ((b"ipa3_read_table\0".as_ptr()) as *const u8), (2272 as i32), ipahal_nat_type_str(nat_type)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Undefined if %s entry is zero\n\0".as_ptr()) as *const u8), ((b"ipa3_read_table\0".as_ptr()) as *const u8), (2272 as i32), ipahal_nat_type_str(nat_type));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Undefined if %s entry is zero\n\0".as_ptr()) as *const u8), ((b"ipa3_read_table\0".as_ptr()) as *const u8), (2272 as i32), ipahal_nat_type_str(nat_type));
                                    }
                                }
                            }
                        }
                        break '__lbl_free_buf;
                    }
                    if entry_zeroed {
                        continue '__kf_loop_1;
                    }
                    result = ipahal_nat_is_entry_valid(nat_type, ((entry) as *mut core::ffi::c_void), (((&raw mut (entry_valid))) as *mut bool));
                    if (result) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d Undefined if %s entry is valid\n\0".as_ptr()) as *const u8), ((b"ipa3_read_table\0".as_ptr()) as *const u8), (2284 as i32), ipahal_nat_type_str(nat_type)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Undefined if %s entry is valid\n\0".as_ptr()) as *const u8), ((b"ipa3_read_table\0".as_ptr()) as *const u8), (2284 as i32), ipahal_nat_type_str(nat_type));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Undefined if %s entry is valid\n\0".as_ptr()) as *const u8), ((b"ipa3_read_table\0".as_ptr()) as *const u8), (2284 as i32), ipahal_nat_type_str(nat_type));
                                    }
                                }
                            }
                        }
                        break '__lbl_free_buf;
                    }
                    if entry_valid {
                        { let __old = num_entries; let __nv = (__old).wrapping_add(1); num_entries = __nv; __nv };
                        { {
}
_printk(((b"\x013\tEntry_Index=%d\n\0".as_ptr()) as *const u8), id) };
                    } else {
                        { {
}
_printk(((b"\x013\tEntry_Index=%d - Invalid Entry\n\0".as_ptr()) as *const u8), id) };
                    }
                    ipahal_nat_stringify_entry(nat_type, ((entry) as *mut core::ffi::c_void), buff, buff_size);
                    { {
}
_printk(((b"\x013%s\n\0".as_ptr()) as *const u8), buff) };
                    memset(((buff) as *mut core::ffi::c_void), (0 as i32), buff_size);
                }
            }
            if (num_entries) != 0 {
                { {
}
_printk(((b"\x013\n\0".as_ptr()) as *const u8)) };
            } else {
                { {
}
_printk(((b"\x013\tEmpty\n\n\0".as_ptr()) as *const u8)) };
            }
        } // label: free_buf
        kfree(((buff) as *const core::ffi::c_void));
        (*(rule_id)) = id;
        { let __lp = (total_num_entries) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(num_entries); *__lp = __nv; __nv };
    } // label: bail
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_read_table\0".as_ptr()) as *const u8), (2313 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_read_table\0".as_ptr()) as *const u8), (2313 as i32));
                }
            }
        }
    }
}

// source line 2316
unsafe extern "C" fn ipa3_start_read_memory_device(mut dev: *mut ipa3_nat_ipv6ct_common_mem, mut nat_type: u32, mut num_ddr_ent_ptr: *mut u32, mut num_sram_ent_ptr: *mut u32) {
    let mut rule_id: u32 = (0 as u32);
    if (*(dev)).is_ipv6ct_mem {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In: v6\n\0".as_ptr()) as *const u8), ((b"ipa3_start_read_memory_device\0".as_ptr()) as *const u8), (2326 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In: v6\n\0".as_ptr()) as *const u8), ((b"ipa3_start_read_memory_device\0".as_ptr()) as *const u8), (2326 as i32));
                    }
                }
            }
        }
        { {
}
_printk(((b"\x013%s_Table_Size=%d\n\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8), (((*(dev)).table_entries).wrapping_add((((1 as i32)) as u32)))) };
        { {
}
_printk(((b"\x013%s_Expansion_Table_Size=%d\n\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8), (*(dev)).expn_table_entries) };
        { {
}
_printk(((b"\x013\n%s Base Table:\n\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8)) };
        if !((*(dev)).base_table_addr).is_null() {
            ipa3_read_table((*(dev)).base_table_addr, (((*(dev)).table_entries).wrapping_add((((1 as i32)) as u32))), num_ddr_ent_ptr, (((&raw mut (rule_id))) as *mut u32), nat_type);
        }
        { {
}
_printk(((b"\x013%s Expansion Table:\n\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8)) };
        if !((*(dev)).expansion_table_addr).is_null() {
            ipa3_read_table((*(dev)).expansion_table_addr, (*(dev)).expn_table_entries, num_ddr_ent_ptr, (((&raw mut (rule_id))) as *mut u32), nat_type);
        }
    }
    if (*(dev)).is_nat_mem {
        let mut nm_ptr: *mut ipa3_nat_mem = ((dev) as *mut ipa3_nat_mem);
        let mut mld_ptr: *mut ipa3_nat_mem_loc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem_loc_data);
        let mut num_ent_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        let mut type_ptr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In: v4\n\0".as_ptr()) as *const u8), ((b"ipa3_start_read_memory_device\0".as_ptr()) as *const u8), (2361 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In: v4\n\0".as_ptr()) as *const u8), ((b"ipa3_start_read_memory_device\0".as_ptr()) as *const u8), (2361 as i32));
                    }
                }
            }
        }
        if (((((*(nm_ptr)).active_table) == ((0 as u32)))) && (((((*(nm_ptr)).ddr_in_use) as i32)) != 0)) {
            mld_ptr = (((((((&raw mut (*(nm_ptr)).mem_loc)) as *mut ipa3_nat_mem_loc_data)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa3_nat_mem_loc_data);
            num_ent_ptr = num_ddr_ent_ptr;
            type_ptr = ((b"DDR based table\0".as_ptr()) as *const u8);
        }
        if (((((*(nm_ptr)).active_table) == ((((1 as i32)) as u32)))) && (((((*(nm_ptr)).sram_in_use) as i32)) != 0)) {
            mld_ptr = (((((((&raw mut (*(nm_ptr)).mem_loc)) as *mut ipa3_nat_mem_loc_data)).wrapping_offset(((1 as i32)) as isize))) as *mut ipa3_nat_mem_loc_data);
            num_ent_ptr = num_sram_ent_ptr;
            type_ptr = ((b"SRAM based table\0".as_ptr()) as *const u8);
        }
        if !(mld_ptr).is_null() {
            { {
}
_printk(((b"\x013(%s) %s_Table_Size=%d\n\0".as_ptr()) as *const u8), type_ptr, (((&raw mut (*(dev)).name)) as *mut u8), (((*(mld_ptr)).table_entries).wrapping_add((((1 as i32)) as u32)))) };
            { {
}
_printk(((b"\x013(%s) %s_Expansion_Table_Size=%d\n\0".as_ptr()) as *const u8), type_ptr, (((&raw mut (*(dev)).name)) as *mut u8), (*(mld_ptr)).expn_table_entries) };
            { {
}
_printk(((b"\x013\n(%s) %s_Base Table:\n\0".as_ptr()) as *const u8), type_ptr, (((&raw mut (*(dev)).name)) as *mut u8)) };
            if !((*(mld_ptr)).base_table_addr).is_null() {
                ipa3_read_table((*(mld_ptr)).base_table_addr, (((*(mld_ptr)).table_entries).wrapping_add((((1 as i32)) as u32))), num_ent_ptr, (((&raw mut (rule_id))) as *mut u32), nat_type);
            }
            { {
}
_printk(((b"\x013(%s) %s_Expansion Table:\n\0".as_ptr()) as *const u8), type_ptr, (((&raw mut (*(dev)).name)) as *mut u8)) };
            if !((*(mld_ptr)).expansion_table_addr).is_null() {
                ipa3_read_table((*(mld_ptr)).expansion_table_addr, (*(mld_ptr)).expn_table_entries, num_ent_ptr, (((&raw mut (rule_id))) as *mut u32), nat_type);
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_start_read_memory_device\0".as_ptr()) as *const u8), (2416 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_start_read_memory_device\0".as_ptr()) as *const u8), (2416 as i32));
                }
            }
        }
    }
}

// source line 2419
unsafe extern "C" fn ipa3_finish_read_memory_device(mut dev: *mut ipa3_nat_ipv6ct_common_mem, mut num_ddr_entries: u32, mut num_sram_entries: u32) {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_finish_read_memory_device\0".as_ptr()) as *const u8), (2424 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_finish_read_memory_device\0".as_ptr()) as *const u8), (2424 as i32));
                }
            }
        }
    }
    if (*(dev)).is_ipv6ct_mem {
        { {
}
_printk(((b"\x013Overall number %s entries: %u\n\n\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8), num_ddr_entries) };
    } else {
        let mut nm_ptr: *mut ipa3_nat_mem = ((dev) as *mut ipa3_nat_mem);
        if (num_ddr_entries) != 0 {
            { {
}
_printk(((b"\x013%s: Overall number of DDR entries: %u\n\n\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8), num_ddr_entries) };
        }
        if (num_sram_entries) != 0 {
            { {
}
_printk(((b"\x013%s: Overall number of SRAM entries: %u\n\n\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8), num_sram_entries) };
        }
        { {
}
_printk(((b"\x013%s: Driver focus changes to DDR(%u) to SRAM(%u)\n\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8), (*(nm_ptr)).switch2ddr_cnt, (*(nm_ptr)).switch2sram_cnt) };
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_finish_read_memory_device\0".as_ptr()) as *const u8), (2449 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_finish_read_memory_device\0".as_ptr()) as *const u8), (2449 as i32));
                }
            }
        }
    }
}

// source line 2452
unsafe extern "C" fn ipa3_read_pdn_table() {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut pdn_entry: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pdn_entry_size: u64 = 0 as u64;
    let mut entry_zeroed: bool = false;
    let mut entry_valid: bool = false;
    let mut buff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buff_size: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                buff_size = (((128 as i32)) as u64);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_read_pdn_table\0".as_ptr()) as *const u8), (2462 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_read_pdn_table\0".as_ptr()) as *const u8), (2462 as i32));
                            }
                        }
                    }
                }
                if (!(!((((*(ipa3_ctx)).nat_mem).pdn_mem).base).is_null())) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                result = ipahal_nat_entry_size((((2 as i32)) as u32), (((&raw mut (pdn_entry_size))) as *mut u64));
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Failed to retrieve size of PDN entry\0".as_ptr()) as *const u8), ((b"ipa3_read_pdn_table\0".as_ptr()) as *const u8), (2470 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to retrieve size of PDN entry\0".as_ptr()) as *const u8), ((b"ipa3_read_pdn_table\0".as_ptr()) as *const u8), (2470 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to retrieve size of PDN entry\0".as_ptr()) as *const u8), ((b"ipa3_read_pdn_table\0".as_ptr()) as *const u8), (2470 as i32));
                                }
                            }
                        }
                    }
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                buff = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(buff_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(buff_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                if (!(!(buff).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Out of memory\n\0".as_ptr()) as *const u8), ((b"ipa3_read_pdn_table\0".as_ptr()) as *const u8), (2476 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out of memory\n\0".as_ptr()) as *const u8), ((b"ipa3_read_pdn_table\0".as_ptr()) as *const u8), (2476 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out of memory\n\0".as_ptr()) as *const u8), ((b"ipa3_read_pdn_table\0".as_ptr()) as *const u8), (2476 as i32));
                                }
                            }
                        }
                    }
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                {
                    { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut u8 = (((((*(ipa3_ctx)).nat_mem).pdn_mem).base) as *mut u8); pdn_entry = __v; __v } };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; { let __old = pdn_entry; let __nv = __old.wrapping_offset((pdn_entry_size) as isize); pdn_entry = __nv; __nv } }; }
                        if !(((i) < (ipa3_get_max_pdn()))) { break '__kf_loop_1; }
                        result = ipahal_nat_is_entry_zeroed((((2 as i32)) as u32), ((pdn_entry) as *mut core::ffi::c_void), (((&raw mut (entry_zeroed))) as *mut bool));
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d ipahal_nat_is_entry_zeroed() fail\n\0".as_ptr()) as *const u8), ((b"ipa3_read_pdn_table\0".as_ptr()) as *const u8), (2489 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipahal_nat_is_entry_zeroed() fail\n\0".as_ptr()) as *const u8), ((b"ipa3_read_pdn_table\0".as_ptr()) as *const u8), (2489 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipahal_nat_is_entry_zeroed() fail\n\0".as_ptr()) as *const u8), ((b"ipa3_read_pdn_table\0".as_ptr()) as *const u8), (2489 as i32));
                                        }
                                    }
                                }
                            }
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                        if entry_zeroed {
                            continue '__kf_loop_1;
                        }
                        result = ipahal_nat_is_entry_valid((((2 as i32)) as u32), ((pdn_entry) as *mut core::ffi::c_void), (((&raw mut (entry_valid))) as *mut bool));
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d Failed to determine whether the PDN entry is valid\n\0".as_ptr()) as *const u8), ((b"ipa3_read_pdn_table\0".as_ptr()) as *const u8), (2502 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to determine whether the PDN entry is valid\n\0".as_ptr()) as *const u8), ((b"ipa3_read_pdn_table\0".as_ptr()) as *const u8), (2502 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to determine whether the PDN entry is valid\n\0".as_ptr()) as *const u8), ((b"ipa3_read_pdn_table\0".as_ptr()) as *const u8), (2502 as i32));
                                        }
                                    }
                                }
                            }
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                        ipahal_nat_stringify_entry((((2 as i32)) as u32), ((pdn_entry) as *mut core::ffi::c_void), buff, buff_size);
                        if entry_valid {
                            { {
}
_printk(((b"\x013PDN %d: %s\n\0".as_ptr()) as *const u8), i, buff) };
                        } else {
                            { {
}
_printk(((b"\x013PDN %d - Invalid: %s\n\0".as_ptr()) as *const u8), i, buff) };
                        }
                        memset(((buff) as *mut core::ffi::c_void), (0 as i32), buff_size);
                    }
                }
                { {
}
_printk(((b"\x013\n\0".as_ptr()) as *const u8)) };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: free
            1 => {
                kfree(((buff) as *const core::ffi::c_void));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            2 => {
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: bail
            3 => {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_read_pdn_table\0".as_ptr()) as *const u8), (2522 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_read_pdn_table\0".as_ptr()) as *const u8), (2522 as i32));
                            }
                        }
                    }
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 2525
unsafe extern "C" fn ipa3_read_nat4(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut dev: *mut ipa3_nat_ipv6ct_common_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_common_mem);
    let mut nm_ptr: *mut ipa3_nat_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem);
    let mut mld_ptr: *mut ipa3_nat_mem_loc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem_loc_data);
    let mut rule_id: u32 = 0 as u32;
    let mut num_ents_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_ddr_ents: u32 = 0 as u32;
    let mut num_sram_ents: u32 = 0 as u32;
    let mut num_index_ents_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_ddr_index_ents: u32 = 0 as u32;
    let mut num_sram_index_ents: u32 = 0 as u32;
    let mut type_ptr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut any_table_active: bool = false;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_ret: {
        '__lbl_bail: {
            dev = (((&raw mut ((*(ipa3_ctx)).nat_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem);
            nm_ptr = ((dev) as *mut ipa3_nat_mem);
            mld_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem_loc_data);
            rule_id = (0 as u32);
            num_ddr_ents = (0 as u32);
            num_sram_ents = (0 as u32);
            num_ddr_index_ents = (0 as u32);
            num_sram_index_ents = (0 as u32);
            any_table_active = ((((((*(nm_ptr)).ddr_in_use) as i32)) != 0) || (((((*(nm_ptr)).sram_in_use) as i32)) != 0));
            { {
}
_printk(((b"\x013==== NAT Tables Start ====\n\0".as_ptr()) as *const u8)) };
            if (!((*(dev)).is_dev_init)) {
                { {
}
_printk(((b"\x013NAT hasn't been initialized or not supported\n\0".as_ptr()) as *const u8)) };
                break '__lbl_ret;
            }
            mutex_lock((((&raw mut (*(dev)).lock)) as *mut mutex));
            if (((!((*(dev)).is_hw_init))) || ((!(any_table_active)))) {
                { {
}
_printk(((b"\x013NAT H/W and/or S/W not initialized\n\0".as_ptr()) as *const u8)) };
                break '__lbl_bail;
            }
            if (*(nm_ptr)).sram_in_use {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d SRAM based table with client 0, enable clk\n\0".as_ptr()) as *const u8), ((b"ipa3_read_nat4\0".as_ptr()) as *const u8), (2564 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d SRAM based table with client 0, enable clk\n\0".as_ptr()) as *const u8), ((b"ipa3_read_nat4\0".as_ptr()) as *const u8), (2564 as i32));
                            }
                        }
                    }
                }
                {
                    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *mut u8) });
                    (log_info).line = (2565 as i32);
                    (log_info).r#type = (((3 as i32)) as u32);
                    (log_info).id_string = ((b"SRAM\0".as_ptr()) as *const u8);
                    ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                }
            }
            if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
                ipa3_read_pdn_table();
            } else {
                { {
}
_printk(((b"\x013NAT Table IP Address=%pI4h\n\n\0".as_ptr()) as *const u8), (((&raw mut ((*(ipa3_ctx)).nat_mem).public_ip_addr)) as *mut u32)) };
            }
            ipa3_start_read_memory_device(dev, (0 as u32), (((&raw mut (num_ddr_ents))) as *mut u32), (((&raw mut (num_sram_ents))) as *mut u32));
            if (((((*(nm_ptr)).active_table) == ((0 as u32)))) && (((((*(nm_ptr)).ddr_in_use) as i32)) != 0)) {
                mld_ptr = (((((((&raw mut (*(nm_ptr)).mem_loc)) as *mut ipa3_nat_mem_loc_data)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa3_nat_mem_loc_data);
                num_ents_ptr = (((&raw mut (num_ddr_ents))) as *mut u32);
                num_index_ents_ptr = (((&raw mut (num_ddr_index_ents))) as *mut u32);
                type_ptr = ((b"DDR based table\0".as_ptr()) as *const u8);
            }
            if (((((*(nm_ptr)).active_table) == ((((1 as i32)) as u32)))) && (((((*(nm_ptr)).sram_in_use) as i32)) != 0)) {
                mld_ptr = (((((((&raw mut (*(nm_ptr)).mem_loc)) as *mut ipa3_nat_mem_loc_data)).wrapping_offset(((1 as i32)) as isize))) as *mut ipa3_nat_mem_loc_data);
                num_ents_ptr = (((&raw mut (num_sram_ents))) as *mut u32);
                num_index_ents_ptr = (((&raw mut (num_sram_index_ents))) as *mut u32);
                type_ptr = ((b"SRAM based table\0".as_ptr()) as *const u8);
            }
            if !(mld_ptr).is_null() {
                { {
}
_printk(((b"\x013(%s) ipaNatTable Index Table:\n\0".as_ptr()) as *const u8), type_ptr) };
                ipa3_read_table((*(mld_ptr)).index_table_addr, (((*(mld_ptr)).table_entries).wrapping_add((((1 as i32)) as u32))), num_index_ents_ptr, (((&raw mut (rule_id))) as *mut u32), (((1 as i32)) as u32));
                { {
}
_printk(((b"\x013(%s) ipaNatTable Expansion Index Table:\n\0".as_ptr()) as *const u8), type_ptr) };
                ipa3_read_table((*(mld_ptr)).index_table_expansion_addr, (*(mld_ptr)).expn_table_entries, num_index_ents_ptr, (((&raw mut (rule_id))) as *mut u32), (((1 as i32)) as u32));
                if (((*(num_ents_ptr))) != ((*(num_index_ents_ptr)))) {
                    { {
}
_printk(((b"\x013ipa %s:%d (%s) Base Table vs Index Table entry count differs (%u vs %u)\n\0".as_ptr()) as *const u8), ((b"ipa3_read_nat4\0".as_ptr()) as *const u8), (2622 as i32), type_ptr, (*(num_ents_ptr)), (*(num_index_ents_ptr))) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d (%s) Base Table vs Index Table entry count differs (%u vs %u)\n\0".as_ptr()) as *const u8), ((b"ipa3_read_nat4\0".as_ptr()) as *const u8), (2622 as i32), type_ptr, (*(num_ents_ptr)), (*(num_index_ents_ptr)));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d (%s) Base Table vs Index Table entry count differs (%u vs %u)\n\0".as_ptr()) as *const u8), ((b"ipa3_read_nat4\0".as_ptr()) as *const u8), (2622 as i32), type_ptr, (*(num_ents_ptr)), (*(num_index_ents_ptr)));
                            }
                        }
                    }
                }
            }
            ipa3_finish_read_memory_device(dev, num_ddr_ents, num_sram_ents);
            if (*(nm_ptr)).sram_in_use {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d SRAM based table with client 0, disable clk\n\0".as_ptr()) as *const u8), ((b"ipa3_read_nat4\0".as_ptr()) as *const u8), (2631 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d SRAM based table with client 0, disable clk\n\0".as_ptr()) as *const u8), ((b"ipa3_read_nat4\0".as_ptr()) as *const u8), (2631 as i32));
                            }
                        }
                    }
                }
                {
                    (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *mut u8) });
                    (log_info__1).line = (2632 as i32);
                    (log_info__1).r#type = (((3 as i32)) as u32);
                    (log_info__1).id_string = ((b"SRAM\0".as_ptr()) as *const u8);
                    ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
                }
            }
        } // label: bail
        { {
}
_printk(((b"\x013==== NAT Tables End ====\n\0".as_ptr()) as *const u8)) };
        mutex_unlock((((&raw mut (*(dev)).lock)) as *mut mutex));
    } // label: ret
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_read_nat4\0".as_ptr()) as *const u8), (2640 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_read_nat4\0".as_ptr()) as *const u8), (2640 as i32));
                }
            }
        }
    }
    return (0 as i64);
    0 as i64
}

// source line 2645
unsafe extern "C" fn ipa3_read_ipv6ct(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut dev: *mut ipa3_nat_ipv6ct_common_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_common_mem);
    let mut num_ddr_ents: u32 = 0 as u32;
    let mut num_sram_ents: u32 = 0 as u32;
    '__lbl_bail: {
        dev = (((&raw mut ((*(ipa3_ctx)).ipv6ct_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem);
        num_ddr_ents = { let __v: u32 = (0 as u32); num_sram_ents = __v; __v };
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_read_ipv6ct\0".as_ptr()) as *const u8), (2657 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_read_ipv6ct\0".as_ptr()) as *const u8), (2657 as i32));
                    }
                }
            }
        }
        { {
}
_printk(((b"\x013\n\0".as_ptr()) as *const u8)) };
        if (!((*(dev)).is_dev_init)) {
            { {
}
_printk(((b"\x013IPv6 Conntrack not initialized or not supported\n\0".as_ptr()) as *const u8)) };
            break '__lbl_bail;
        }
        if (!((*(dev)).is_hw_init)) {
            { {
}
_printk(((b"\x013IPv6 connection tracking H/W hasn't been initialized\n\0".as_ptr()) as *const u8)) };
            break '__lbl_bail;
        }
        mutex_lock((((&raw mut (*(dev)).lock)) as *mut mutex));
        ipa3_start_read_memory_device(dev, (((3 as i32)) as u32), (((&raw mut (num_ddr_ents))) as *mut u32), (((&raw mut (num_sram_ents))) as *mut u32));
        ipa3_finish_read_memory_device(dev, num_ddr_ents, num_sram_ents);
        mutex_unlock((((&raw mut (*(dev)).lock)) as *mut mutex));
    } // label: bail
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_read_ipv6ct\0".as_ptr()) as *const u8), (2687 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_read_ipv6ct\0".as_ptr()) as *const u8), (2687 as i32));
                }
            }
        }
    }
    return (0 as i64);
    0 as i64
}

// source line 2692
unsafe extern "C" fn ipa3_pm_read_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut result: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    '__lbl_ret: {
        cnt = (0 as i32);
        result = ipa_pm_stat((((&raw mut (dbg_buff))) as *mut u8), (4096 as i32));
        if ((result) < ((0 as i32))) {
            { let __old = cnt; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"Error in printing PM stat %d\n\0".as_ptr()) as *const u8), result)); cnt = __nv; __nv };
            break '__lbl_ret;
        }
        { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
    } // label: ret
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
    0 as i64
}

// source line 2708
unsafe extern "C" fn ipa3_pm_ex_read_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut result: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    '__lbl_ret: {
        cnt = (0 as i32);
        result = ipa_pm_exceptions_stat((((&raw mut (dbg_buff))) as *mut u8), (4096 as i32));
        if ((result) < ((0 as i32))) {
            { let __old = cnt; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"Error in printing PM stat %d\n\0".as_ptr()) as *const u8), result)); cnt = __nv; __nv };
            break '__lbl_ret;
        }
        { let __old = cnt; let __nv = __old.wrapping_add(result); cnt = __nv; __nv };
    } // label: ret
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
    0 as i64
}

// source line 2724
unsafe extern "C" fn ipa3_read_ipahal_regs(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2727 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_read_ipahal_regs\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    ipahal_print_all_regs(((1 as i32)) != 0);
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_debugfs.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2729 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_read_ipahal_regs\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return (0 as i64);
}

// source line 2734
unsafe extern "C" fn ipa3_read_wdi_gsi_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut stats: ipa_uc_dbg_ring_stats = core::mem::zeroed::<ipa_uc_dbg_ring_stats>();
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    '__lbl_done: {
        cnt = (0 as i32);
        if (((*(ipa3_ctx)).ipa_hw_type) < ((((17 as i32)) as u32))) {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"This feature only support on IPA4.5+\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            break '__lbl_done;
        }
        if (!((ipa3_get_wdi_gsi_stats((((&raw mut (stats))) as *mut ipa_uc_dbg_ring_stats))) != 0)) {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"TX ringFull=%u\nTX ringEmpty=%u\nTX ringUsageHigh=%u\nTX ringUsageLow=%u\nTX RingUtilCount=%u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringFull)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringEmpty)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringUsageHigh)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringUsageLow)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).RingUtilCount)) as *const u32));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"RX ringFull=%u\nRX ringEmpty=%u\nRX ringUsageHigh=%u\nRX ringUsageLow=%u\nRX RingUtilCount=%u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringFull)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringEmpty)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringUsageHigh)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringUsageLow)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).RingUtilCount)) as *const u32));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        } else {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Fail to read WDI GSI stats\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        }
    } // label: done
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
    0 as i64
}

// source line 2782
unsafe extern "C" fn ipa3_read_wdi3_gsi_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut stats: ipa_uc_dbg_ring_stats = core::mem::zeroed::<ipa_uc_dbg_ring_stats>();
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    '__lbl_done: {
        cnt = (0 as i32);
        if (((*(ipa3_ctx)).ipa_hw_type) < ((((17 as i32)) as u32))) {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"This feature only support on IPA4.5+\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            break '__lbl_done;
        }
        if (!((ipa3_get_wdi3_gsi_stats((((&raw mut (stats))) as *mut ipa_uc_dbg_ring_stats))) != 0)) {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"TX ringFull=%u\nTX ringEmpty=%u\nTX ringUsageHigh=%u\nTX ringUsageLow=%u\nTX RingUtilCount=%u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringFull)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringEmpty)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringUsageHigh)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringUsageLow)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).RingUtilCount)) as *const u32));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"TX1 ringFull=%u\nTX1 ringEmpty=%u\nTX1 ringUsageHigh=%u\nTX1 ringUsageLow=%u\nTX1 RingUtilCount=%u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((2 as i32)) as isize))).ringFull)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((2 as i32)) as isize))).ringEmpty)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((2 as i32)) as isize))).ringUsageHigh)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((2 as i32)) as isize))).ringUsageLow)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((2 as i32)) as isize))).RingUtilCount)) as *const u32));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"RX ringFull=%u\nRX ringEmpty=%u\nRX ringUsageHigh=%u\nRX ringUsageLow=%u\nRX RingUtilCount=%u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringFull)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringEmpty)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringUsageHigh)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringUsageLow)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).RingUtilCount)) as *const u32));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        } else {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Fail to read WDI GSI stats\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        }
    } // label: done
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
    0 as i64
}

// source line 2842
unsafe extern "C" fn ipa3_read_11ad_gsi_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    '__lbl_done: {
        cnt = (0 as i32);
        if (((*(ipa3_ctx)).ipa_hw_type) < ((((17 as i32)) as u32))) {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"This feature only support on IPA4.5+\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            break '__lbl_done;
        }
        return (0 as i64);
    } // label: done
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
    0 as i64
}

// source line 2859
unsafe extern "C" fn ipa3_read_aqc_gsi_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut stats: ipa_uc_dbg_ring_stats = core::mem::zeroed::<ipa_uc_dbg_ring_stats>();
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    '__lbl_done: {
        cnt = (0 as i32);
        if (((*(ipa3_ctx)).ipa_hw_type) < ((((17 as i32)) as u32))) {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"This feature only support on IPA4.5+\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            break '__lbl_done;
        }
        if (!((ipa3_get_aqc_gsi_stats((((&raw mut (stats))) as *mut ipa_uc_dbg_ring_stats))) != 0)) {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"TX ringFull=%u\nTX ringEmpty=%u\nTX ringUsageHigh=%u\nTX ringUsageLow=%u\nTX RingUtilCount=%u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringFull)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringEmpty)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringUsageHigh)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringUsageLow)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).RingUtilCount)) as *const u32));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"RX ringFull=%u\nRX ringEmpty=%u\nRX ringUsageHigh=%u\nRX ringUsageLow=%u\nRX RingUtilCount=%u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringFull)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringEmpty)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringUsageHigh)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringUsageLow)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).RingUtilCount)) as *const u32));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        } else {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Fail to read AQC GSI stats\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        }
    } // label: done
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
    0 as i64
}

// source line 2906
unsafe extern "C" fn ipa3_read_mhip_gsi_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut stats: ipa_uc_dbg_ring_stats = core::mem::zeroed::<ipa_uc_dbg_ring_stats>();
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    '__lbl_done: {
        cnt = (0 as i32);
        if (((*(ipa3_ctx)).ipa_hw_type) < ((((17 as i32)) as u32))) {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"This feature only support on IPA4.5+\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            break '__lbl_done;
        }
        if (!((ipa3_get_mhip_gsi_stats((((&raw mut (stats))) as *mut ipa_uc_dbg_ring_stats))) != 0)) {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"IPA_CLIENT_MHI_PRIME_TETH_CONS ringFull=%u\nIPA_CLIENT_MHI_PRIME_TETH_CONS ringEmpty=%u\nIPA_CLIENT_MHI_PRIME_TETH_CONS ringUsageHigh=%u\nIPA_CLIENT_MHI_PRIME_TETH_CONS ringUsageLow=%u\nIPA_CLIENT_MHI_PRIME_TETH_CONS RingUtilCount=%u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringFull)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringEmpty)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringUsageHigh)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringUsageLow)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).RingUtilCount)) as *const u32));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"IPA_CLIENT_MHI_PRIME_TETH_PROD ringFull=%u\nIPA_CLIENT_MHI_PRIME_TETH_PROD ringEmpty=%u\nIPA_CLIENT_MHI_PRIME_TETH_PROD ringUsageHigh=%u\nIPA_CLIENT_MHI_PRIME_TETH_PROD ringUsageLow=%u\nIPA_CLIENT_MHI_PRIME_TETH_PROD RingUtilCount=%u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringFull)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringEmpty)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringUsageHigh)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringUsageLow)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).RingUtilCount)) as *const u32));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"IPA_CLIENT_MHI_PRIME_RMNET_CONS ringFull=%u\nIPA_CLIENT_MHI_PRIME_RMNET_CONS ringEmpty=%u\nIPA_CLIENT_MHI_PRIME_RMNET_CONS ringUsageHigh=%u\nIPA_CLIENT_MHI_PRIME_RMNET_CONS ringUsageLow=%u\nIPA_CLIENT_MHI_PRIME_RMNET_CONS RingUtilCount=%u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((3 as i32)) as isize))).ringFull)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((3 as i32)) as isize))).ringEmpty)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((3 as i32)) as isize))).ringUsageHigh)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((3 as i32)) as isize))).ringUsageLow)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((3 as i32)) as isize))).RingUtilCount)) as *const u32));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"IPA_CLIENT_MHI_PRIME_RMNET_PROD ringFull=%u\nIPA_CLIENT_MHI_PRIME_RMNET_PROD ringEmpty=%u\nIPA_CLIENT_MHI_PRIME_RMNET_PROD ringUsageHigh=%u\nIPA_CLIENT_MHI_PRIME_RMNET_PROD ringUsageLow=%u\nIPA_CLIENT_MHI_PRIME_RMNET_PROD RingUtilCount=%u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((2 as i32)) as isize))).ringFull)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((2 as i32)) as isize))).ringEmpty)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((2 as i32)) as isize))).ringUsageHigh)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((2 as i32)) as isize))).ringUsageLow)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((2 as i32)) as isize))).RingUtilCount)) as *const u32));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        } else {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Fail to read WDI GSI stats\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        }
    } // label: done
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
    0 as i64
}

// source line 2978
unsafe extern "C" fn ipa3_read_usb_gsi_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut stats: ipa_uc_dbg_ring_stats = core::mem::zeroed::<ipa_uc_dbg_ring_stats>();
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    '__lbl_done: {
        cnt = (0 as i32);
        if (((*(ipa3_ctx)).ipa_hw_type) < ((((17 as i32)) as u32))) {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"This feature only support on IPA4.5+\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            break '__lbl_done;
        }
        if (!((ipa3_get_usb_gsi_stats((((&raw mut (stats))) as *mut ipa_uc_dbg_ring_stats))) != 0)) {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"TX ringFull=%u\nTX ringEmpty=%u\nTX ringUsageHigh=%u\nTX ringUsageLow=%u\nTX RingUtilCount=%u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringFull)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringEmpty)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringUsageHigh)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringUsageLow)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).RingUtilCount)) as *const u32));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"RX ringFull=%u\nRX ringEmpty=%u\nRX ringUsageHigh=%u\nRX ringUsageLow=%u\nRX RingUtilCount=%u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringFull)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringEmpty)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringUsageHigh)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringUsageLow)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).RingUtilCount)) as *const u32));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        } else {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Fail to read WDI GSI stats\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        }
    } // label: done
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
    0 as i64
}

// source line 3026
unsafe extern "C" fn ipa3_read_app_clk_vote(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut cnt: i32 = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"%u\n\0".as_ptr()) as *const u8), ((*(ipa3_ctx)).app_clock_vote).cnt);
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
}

// source line 3042
unsafe extern "C" fn ipa_dump_status(mut status: *mut ipahal_pkt_status) {
    { {
}
_printk(((b"\x013status_opcode=0x%x\n\0".as_ptr()) as *const u8), (*(status)).status_opcode) };
    { {
}
_printk(((b"\x013exception=0x%x\n\0".as_ptr()) as *const u8), (*(status)).exception) };
    { {
}
_printk(((b"\x013status_mask=0x%x\n\0".as_ptr()) as *const u8), (*(status)).status_mask) };
    { {
}
_printk(((b"\x013pkt_len=0x%x\n\0".as_ptr()) as *const u8), (*(status)).pkt_len) };
    { {
}
_printk(((b"\x013endp_src_idx=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).endp_src_idx) as i32)) };
    { {
}
_printk(((b"\x013endp_dest_idx=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).endp_dest_idx) as i32)) };
    { {
}
_printk(((b"\x013metadata=0x%x\n\0".as_ptr()) as *const u8), (*(status)).metadata) };
    { {
}
_printk(((b"\x013flt_local=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).flt_local) as i32)) };
    { {
}
_printk(((b"\x013flt_hash=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).flt_hash) as i32)) };
    { {
}
_printk(((b"\x013flt_global=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).flt_global) as i32)) };
    { {
}
_printk(((b"\x013flt_ret_hdr=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).flt_ret_hdr) as i32)) };
    { {
}
_printk(((b"\x013flt_miss=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).flt_miss) as i32)) };
    { {
}
_printk(((b"\x013flt_rule_id=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).flt_rule_id) as i32)) };
    { {
}
_printk(((b"\x013rt_local=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).rt_local) as i32)) };
    { {
}
_printk(((b"\x013rt_hash=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).rt_hash) as i32)) };
    { {
}
_printk(((b"\x013ucp=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).ucp) as i32)) };
    { {
}
_printk(((b"\x013rt_tbl_idx=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).rt_tbl_idx) as i32)) };
    { {
}
_printk(((b"\x013rt_miss=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).rt_miss) as i32)) };
    { {
}
_printk(((b"\x013rt_rule_id=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).rt_rule_id) as i32)) };
    { {
}
_printk(((b"\x013nat_hit=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).nat_hit) as i32)) };
    { {
}
_printk(((b"\x013nat_entry_idx=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).nat_entry_idx) as i32)) };
    { {
}
_printk(((b"\x013nat_type=0x%x\n\0".as_ptr()) as *const u8), (*(status)).nat_type) };
    { {
}
_printk(((b"\x013tag = 0x%llx\n\0".as_ptr()) as *const u8), (((*(status)).tag_info) & ((((281474976710655 as i64)) as u64)))) };
    { {
}
_printk(((b"\x013seq_num=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).seq_num) as i32)) };
    { {
}
_printk(((b"\x013time_of_day_ctr=0x%x\n\0".as_ptr()) as *const u8), (*(status)).time_of_day_ctr) };
    { {
}
_printk(((b"\x013hdr_local=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).hdr_local) as i32)) };
    { {
}
_printk(((b"\x013hdr_offset=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).hdr_offset) as i32)) };
    { {
}
_printk(((b"\x013frag_hit=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).frag_hit) as i32)) };
    { {
}
_printk(((b"\x013frag_rule=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).frag_rule) as i32)) };
    { {
}
_printk(((b"\x013ttl_dec=0x%x\n\0".as_ptr()) as *const u8), (((*(status)).ttl_dec) as i32)) };
}

// source line 3076
unsafe extern "C" fn ipa_status_stats_read(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut stats: *mut ipa3_status_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_status_stats);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    stats = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2888u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2888u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa3_status_stats);
    if (!(!(stats).is_null())) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ipa3_ctx)).ipa_num_pipes))) { break '__kf_loop_1; }
            if (((!(!(((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((i) as isize))).sys).is_null()))) || ((!(!((*(((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((i) as isize))).sys)).status_stat).is_null())))) {
                continue '__kf_loop_1;
            }
            memcpy(((stats) as *mut core::ffi::c_void), (((*(((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((i) as isize))).sys)).status_stat) as *const core::ffi::c_void), (2888u64));
            { {
}
_printk(((b"\x013Statuses for pipe %d\n\0".as_ptr()) as *const u8), i) };
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((30 as i32)))) { break '__kf_loop_2; }
                    { {
}
_printk(((b"\x013curr=%d\n\0".as_ptr()) as *const u8), (*(stats)).curr) };
                    ipa_dump_status((((((((&raw mut (*(stats)).status)) as *mut ipahal_pkt_status)).wrapping_offset(((*(stats)).curr) as isize))) as *mut ipahal_pkt_status));
                    { {
}
_printk(((b"\x013\n\n\n\0".as_ptr()) as *const u8)) };
                    (*(stats)).curr = { let __a: u32 = (((*(stats)).curr).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((30 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
                }
            }
        }
    }
    kfree(((stats) as *const core::ffi::c_void));
    return (0 as i64);
}

// source line 3105
unsafe extern "C" fn ipa3_print_active_clients_log(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut cnt: i32 = 0 as i32;
    let mut table_size: i32 = 0 as i32;
    if ((active_clients_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Active Clients buffer is not allocated\0".as_ptr()) as *const u8), ((b"ipa3_print_active_clients_log\0".as_ptr()) as *const u8), (3112 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Active Clients buffer is not allocated\0".as_ptr()) as *const u8), ((b"ipa3_print_active_clients_log\0".as_ptr()) as *const u8), (3112 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Active Clients buffer is not allocated\0".as_ptr()) as *const u8), ((b"ipa3_print_active_clients_log\0".as_ptr()) as *const u8), (3112 as i32));
                    }
                }
            }
        }
        return (0 as i64);
    }
    memset(((active_clients_buf) as *mut core::ffi::c_void), (0 as i32), (((15616 as i32)) as u64));
    mutex_lock((((&raw mut ((*(ipa3_ctx)).ipa3_active_clients).mutex)) as *mut mutex));
    cnt = ipa3_active_clients_log_print_buffer(active_clients_buf, (11520 as i32));
    table_size = ipa3_active_clients_log_print_table((active_clients_buf).wrapping_offset((cnt) as isize), (4096 as i32));
    mutex_unlock((((&raw mut ((*(ipa3_ctx)).ipa3_active_clients).mutex)) as *mut mutex));
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, ((active_clients_buf) as *const core::ffi::c_void), ((((cnt).wrapping_add(table_size))) as u64));
}

// source line 3127
unsafe extern "C" fn ipa3_clear_active_clients_log(mut file: *mut file, mut ubuf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    ipa3_active_clients_log_clear();
    return ((count) as i64);
}

// source line 3135
unsafe extern "C" fn ipa3_enable_ipc_low(mut file: *mut file, mut ubuf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut option: i8 = (0 as i8);
    let mut ret: i32 = kstrtos8_from_user(ubuf, count, (0 as u32), (((&raw mut (option))) as *mut i8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    if (option) != 0 {
        if (!(!(ipa_ipc_low_buff).is_null())) {
            ipa_ipc_low_buff = ipc_log_context_create((50 as i32), ((b"ipa_low\0".as_ptr()) as *const u8), (((65536 as i32)) as u32));
        }
        if ((ipa_ipc_low_buff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get logbuf_low\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_ipc_low\0".as_ptr()) as *const u8), (3153 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get logbuf_low\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_ipc_low\0".as_ptr()) as *const u8), (3153 as i32));
                    }
                }
            }
        }
        (*(ipa3_ctx)).logbuf_low = ipa_ipc_low_buff;
    } else {
        (*(ipa3_ctx)).logbuf_low = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return ((count) as i64);
}

// source line 3163
unsafe extern "C" fn ipa3_read_ipa_max_napi_sort_page_thrshld(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"page max napi without free page = %d\n\0".as_ptr()) as *const u8), (*(ipa3_ctx)).ipa_max_napi_sort_page_thrshld);
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 3174
unsafe extern "C" fn ipa3_write_ipa_max_napi_sort_page_thrshld(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut ipa_max_napi_sort_page_thrshld: u8 = (0 as u8);
    if ((count) >= ((4097u64))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    ret = kstrtou8_from_user(buf, count, (0 as u32), (((&raw mut (ipa_max_napi_sort_page_thrshld))) as *mut u8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    (*(ipa3_ctx)).ipa_max_napi_sort_page_thrshld = ((ipa_max_napi_sort_page_thrshld) as u32);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d napi cnt without prealloc pages = %d\0".as_ptr()) as *const u8), ((b"ipa3_write_ipa_max_napi_sort_page_thrshld\0".as_ptr()) as *const u8), (3189 as i32), (*(ipa3_ctx)).ipa_max_napi_sort_page_thrshld);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d napi cnt without prealloc pages = %d\0".as_ptr()) as *const u8), ((b"ipa3_write_ipa_max_napi_sort_page_thrshld\0".as_ptr()) as *const u8), (3189 as i32), (*(ipa3_ctx)).ipa_max_napi_sort_page_thrshld);
                }
            }
        }
    }
    return ((count) as i64);
}

// source line 3194
unsafe extern "C" fn ipa3_read_page_wq_reschd_time(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Page WQ reschduule time = %d\n\0".as_ptr()) as *const u8), (*(ipa3_ctx)).page_wq_reschd_time);
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 3205
unsafe extern "C" fn ipa3_write_page_wq_reschd_time(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut page_wq_reschd_time: u8 = (0 as u8);
    if ((count) >= ((4097u64))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    ret = kstrtou8_from_user(buf, count, (0 as u32), (((&raw mut (page_wq_reschd_time))) as *mut u8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    (*(ipa3_ctx)).page_wq_reschd_time = ((page_wq_reschd_time) as u32);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Updated page WQ reschedule time = %d\0".as_ptr()) as *const u8), ((b"ipa3_write_page_wq_reschd_time\0".as_ptr()) as *const u8), (3220 as i32), (*(ipa3_ctx)).page_wq_reschd_time);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Updated page WQ reschedule time = %d\0".as_ptr()) as *const u8), ((b"ipa3_write_page_wq_reschd_time\0".as_ptr()) as *const u8), (3220 as i32), (*(ipa3_ctx)).page_wq_reschd_time);
                }
            }
        }
    }
    return ((count) as i64);
}

// source line 3225
unsafe extern "C" fn ipa3_read_page_poll_threshold(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Page Poll Threshold = %d\n\0".as_ptr()) as *const u8), (((*(ipa3_ctx)).page_poll_threshold) as i32));
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 3235
unsafe extern "C" fn ipa3_write_page_poll_threshold(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut page_poll_threshold: u8 = (0 as u8);
    if ((count) >= ((4097u64))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    ret = kstrtou8_from_user(buf, count, (0 as u32), (((&raw mut (page_poll_threshold))) as *mut u8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if ((((((page_poll_threshold) as i32)) != ((0 as i32)))) && (((((page_poll_threshold) as i32)) <= ((30 as i32))))) {
        (*(ipa3_ctx)).page_poll_threshold = page_poll_threshold;
    } else {
        { {
}
_printk(((b"\x013ipa %s:%d Invalid value \n\0".as_ptr()) as *const u8), ((b"ipa3_write_page_poll_threshold\0".as_ptr()) as *const u8), (3252 as i32)) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid value \n\0".as_ptr()) as *const u8), ((b"ipa3_write_page_poll_threshold\0".as_ptr()) as *const u8), (3252 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid value \n\0".as_ptr()) as *const u8), ((b"ipa3_write_page_poll_threshold\0".as_ptr()) as *const u8), (3252 as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Updated page poll threshold = %d\0".as_ptr()) as *const u8), ((b"ipa3_write_page_poll_threshold\0".as_ptr()) as *const u8), (3254 as i32), (((*(ipa3_ctx)).page_poll_threshold) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Updated page poll threshold = %d\0".as_ptr()) as *const u8), ((b"ipa3_write_page_poll_threshold\0".as_ptr()) as *const u8), (3254 as i32), (((*(ipa3_ctx)).page_poll_threshold) as i32));
                }
            }
        }
    }
    return ((count) as i64);
}

// source line 3259
unsafe extern "C" fn ipa3_nat_move_free_cb(mut buff: *mut core::ffi::c_void, mut len: u32, mut r#type: u32) {
    kfree(((buff) as *const core::ffi::c_void));
}

// source line 3264
unsafe extern "C" fn ipa3_write_nat_table_move(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut direction: u32 = 0 as u32;
    let mut missing: u64 = 0 as u64;
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut req_data: *mut ipa_move_nat_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_move_nat_req_msg_v01);
    let mut msg_meta: ipa_msg_meta = core::mem::zeroed::<ipa_msg_meta>();
    if ((count) >= ((4097u64))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    missing = copy_from_user((((((&raw mut (dbg_buff))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count);
    if (missing) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
    sptr = (((&raw mut (dbg_buff))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (direction))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (direction) != 0 {
        { {
}
_printk(((b"\x013moving to DDR\n\0".as_ptr()) as *const u8)) };
        direction = (0 as u32);
    } else {
        { {
}
_printk(((b"\x013moving to SRAM\n\0".as_ptr()) as *const u8)) };
        direction = (((1 as i32)) as u32);
    }
    req_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_move_nat_req_msg_v01);
    if (!(!(req_data).is_null())) {
        { {
}
_printk(((b"\x013allocation failed\n\0".as_ptr()) as *const u8)) };
        return (((14 as i32)) as i64);
    }
    memset((((((&raw mut (msg_meta))) as *mut ipa_msg_meta)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (msg_meta).msg_type = (((51 as i32)) as u8);
    (msg_meta).msg_len = (((4u64)) as u16);
    (*(req_data)).nat_move_direction = direction;
    ipa3_disable_move_nat_resp();
    { {
}
_printk(((b"\x013disabled QMI\n\0".as_ptr()) as *const u8)) };
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    if (ipa_send_msg((((&raw mut (msg_meta))) as *mut ipa_msg_meta), ((req_data) as *mut core::ffi::c_void), Some(ipa3_nat_move_free_cb))) != 0 {
        { {
}
_printk(((b"\x013ipa_send_msg failed\nn\0".as_ptr()) as *const u8)) };
    }
    { {
}
_printk(((b"\x013message sent\n\0".as_ptr()) as *const u8)) };
    return ((count) as i64);
}

// source line 3419
unsafe extern "C" fn ipa3_perform_loopback(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut rt_rule: *mut ipa_ioc_add_rt_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_rt_rule);
    let mut flt_rule: *mut ipa_ioc_add_flt_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_flt_rule);
    let mut rt_lookup: ipa_ioc_get_rt_tbl = core::mem::zeroed::<ipa_ioc_get_rt_tbl>();
    let mut idx: i32 = 0 as i32;
    let mut rt4_wan_cons: u32 = 0 as u32;
    let mut rt6_wan_cons: u32 = 0 as u32;
    let mut ep_status: ipahal_reg_ep_cfg_status = core::mem::zeroed::<ipahal_reg_ep_cfg_status>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_rt: {
        '__lbl_free_flt: {
            ep_status = { let mut __init: ipahal_reg_ep_cfg_status = core::mem::zeroed();
__init.status_en = ((0 as i32)) != 0;
__init };
            {
                { {
}
_printk(((b"\x013ipa %s:%d Adding rules to perform loopback on IPA\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3430 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Adding rules to perform loopback on IPA\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3430 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Adding rules to perform loopback on IPA\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3430 as i32));
                        }
                    }
                }
            }
            (*(ipa3_ctx)).modem_cfg_emb_pipe_flt = ((0 as i32)) != 0;
            idx = ipa_get_ep_mapping((((34 as i32)) as u32));
            if ((idx) == (((1 as i32)).wrapping_neg())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to get idx\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3437 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to get idx\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3437 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to get idx\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3437 as i32));
                            }
                        }
                    }
                }
                return ((idx) as i64);
            }
            ((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((idx) as isize))).cfg).hdr).hdr_ofst_metadata = (((1 as i32)) as u32);
            ipa3_cfg_ep_hdr(((idx) as u32), (((((&raw mut (((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((idx) as isize))).cfg).hdr)) as *mut ipa_ep_cfg_hdr)) as *const ipa_ep_cfg_hdr));
            ipa3_cfg_ep_status(((idx) as u32), (((((&raw mut (ep_status))) as *mut ipahal_reg_ep_cfg_status)) as *const ipahal_reg_ep_cfg_status));
            rt_rule = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((224 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((224 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_add_rt_rule);
            if (!(!(rt_rule).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3449 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3449 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3449 as i32));
                            }
                        }
                    }
                }
                return (0 as i64);
            }
            flt_rule = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((388 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((388 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut ipa_ioc_add_flt_rule);
            if (!(!(flt_rule).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3456 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3456 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d no mem\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3456 as i32));
                            }
                        }
                    }
                }
                break '__lbl_free_rt;
            }
            (*(rt_rule)).commit = (((1 as i32)) as u8);
            (*(rt_rule)).ip = (0 as u32);
            (rt_lookup).ip = (*(rt_rule)).ip;
            sized_strscpy((((&raw mut (*(rt_rule)).rt_tbl_name)) as *mut u8), ((b"V4_RT_TO_APPS_WAN_CONS\0".as_ptr()) as *const u8), (((32 as i32)) as u64));
            sized_strscpy((((&raw mut (rt_lookup).name)) as *mut u8), (((((&raw mut (*(rt_rule)).rt_tbl_name)) as *mut u8)) as *const u8), (((32 as i32)) as u64));
            (*(rt_rule)).num_rules = (((1 as i32)) as u8);
            (((*((((&raw mut (*(rt_rule)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset(((0 as i32)) as isize))).rule).dst = (((35 as i32)) as u32);
            (((*((((&raw mut (*(rt_rule)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset(((0 as i32)) as isize))).rule).hashable = (((1 as i32)) as u8);
            (((*((((&raw mut (*(rt_rule)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset(((0 as i32)) as isize))).rule).coalesce = (((1 as i32)) as u8);
            if (((ipa_add_rt_rule(rt_rule)) != 0) || ((((*((((&raw mut (*(rt_rule)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset(((0 as i32)) as isize))).status) != 0)) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to install V4 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3473 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to install V4 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3473 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to install V4 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3473 as i32));
                            }
                        }
                    }
                }
                break '__lbl_free_flt;
            }
            if (ipa3_get_rt_tbl((((&raw mut (rt_lookup))) as *mut ipa_ioc_get_rt_tbl))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to query V4 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3477 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to query V4 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3477 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to query V4 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3477 as i32));
                            }
                        }
                    }
                }
                break '__lbl_free_flt;
            }
            rt4_wan_cons = (rt_lookup).hdl;
            memset(((rt_rule) as *mut core::ffi::c_void), (0 as i32), (44u64));
            (*(rt_rule)).commit = (((1 as i32)) as u8);
            (*(rt_rule)).ip = (((1 as i32)) as u32);
            (rt_lookup).ip = (*(rt_rule)).ip;
            sized_strscpy((((&raw mut (*(rt_rule)).rt_tbl_name)) as *mut u8), ((b"V6_RT_TO_APPS_WAN_CONS\0".as_ptr()) as *const u8), (((32 as i32)) as u64));
            sized_strscpy((((&raw mut (rt_lookup).name)) as *mut u8), (((((&raw mut (*(rt_rule)).rt_tbl_name)) as *mut u8)) as *const u8), (((32 as i32)) as u64));
            (*(rt_rule)).num_rules = (((1 as i32)) as u8);
            (((*((((&raw mut (*(rt_rule)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset(((0 as i32)) as isize))).rule).dst = (((35 as i32)) as u32);
            (((*((((&raw mut (*(rt_rule)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset(((0 as i32)) as isize))).rule).hashable = (((1 as i32)) as u8);
            (((*((((&raw mut (*(rt_rule)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset(((0 as i32)) as isize))).rule).coalesce = (((1 as i32)) as u8);
            if (((ipa_add_rt_rule(rt_rule)) != 0) || ((((*((((&raw mut (*(rt_rule)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset(((0 as i32)) as isize))).status) != 0)) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to install V6 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3496 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to install V6 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3496 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to install V6 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3496 as i32));
                            }
                        }
                    }
                }
                break '__lbl_free_flt;
            }
            if (ipa3_get_rt_tbl((((&raw mut (rt_lookup))) as *mut ipa_ioc_get_rt_tbl))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to query V6 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3500 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to query V6 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3500 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to query V6 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3500 as i32));
                            }
                        }
                    }
                }
                break '__lbl_free_flt;
            }
            rt6_wan_cons = (rt_lookup).hdl;
            memset(((flt_rule) as *mut core::ffi::c_void), (0 as i32), (16u64));
            (*(flt_rule)).commit = (((1 as i32)) as u8);
            (*(flt_rule)).ip = (0 as u32);
            (*(flt_rule)).ep = (((34 as i32)) as u32);
            (*(flt_rule)).num_rules = (((1 as i32)) as u8);
            ((*((((&raw mut (*(flt_rule)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset(((0 as i32)) as isize))).at_rear = (((1 as i32)) as u8);
            (((*((((&raw mut (*(flt_rule)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset(((0 as i32)) as isize))).rule).action = (0 as u32);
            (((*((((&raw mut (*(flt_rule)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset(((0 as i32)) as isize))).rule).rt_tbl_hdl = rt4_wan_cons;
            (((*((((&raw mut (*(flt_rule)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset(((0 as i32)) as isize))).rule).hashable = (((1 as i32)) as u8);
            if (((ipa3_add_flt_rule(flt_rule)) != 0) || ((((*((((&raw mut (*(flt_rule)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset(((0 as i32)) as isize))).status) != 0)) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to install V4 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3515 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to install V4 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3515 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to install V4 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3515 as i32));
                            }
                        }
                    }
                }
                break '__lbl_free_flt;
            }
            memset(((flt_rule) as *mut core::ffi::c_void), (0 as i32), (16u64));
            (*(flt_rule)).commit = (((1 as i32)) as u8);
            (*(flt_rule)).ip = (((1 as i32)) as u32);
            (*(flt_rule)).ep = (((34 as i32)) as u32);
            (*(flt_rule)).num_rules = (((1 as i32)) as u8);
            ((*((((&raw mut (*(flt_rule)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset(((0 as i32)) as isize))).at_rear = (((1 as i32)) as u8);
            (((*((((&raw mut (*(flt_rule)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset(((0 as i32)) as isize))).rule).action = (0 as u32);
            (((*((((&raw mut (*(flt_rule)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset(((0 as i32)) as isize))).rule).rt_tbl_hdl = rt6_wan_cons;
            (((*((((&raw mut (*(flt_rule)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset(((0 as i32)) as isize))).rule).hashable = (((1 as i32)) as u8);
            if (((ipa3_add_flt_rule(flt_rule)) != 0) || ((((*((((&raw mut (*(flt_rule)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset(((0 as i32)) as isize))).status) != 0)) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to install V6 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3529 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to install V6 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3529 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to install V6 rules\n\0".as_ptr()) as *const u8), ((b"ipa3_perform_loopback\0".as_ptr()) as *const u8), (3529 as i32));
                            }
                        }
                    }
                }
                break '__lbl_free_flt;
            }
        } // label: free_flt
        kfree(((flt_rule) as *const core::ffi::c_void));
    } // label: free_rt
    kfree(((rt_rule) as *const core::ffi::c_void));
    return (0 as i64);
    0 as i64
}

// source line 3779
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_debugfs_init() {
    let mut debugfs_files_num: u64 = 0 as u64;
    let mut i: u64 = 0 as u64;
    let mut file: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut curr: *const ipa3_debugfs_file = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa3_debugfs_file);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail: {
        debugfs_files_num = (52 as u64);
        dent = debugfs_create_dir(((b"ipa\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if __kforge_is_err(((dent) as *const core::ffi::c_void)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to create folder in debug_fs.\n\0".as_ptr()) as *const u8), ((b"ipa3_debugfs_init\0".as_ptr()) as *const u8), (3788 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create folder in debug_fs.\n\0".as_ptr()) as *const u8), ((b"ipa3_debugfs_init\0".as_ptr()) as *const u8), (3788 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create folder in debug_fs.\n\0".as_ptr()) as *const u8), ((b"ipa3_debugfs_init\0".as_ptr()) as *const u8), (3788 as i32));
                        }
                    }
                }
            }
            return;
        }
        debugfs_create_u32(((b"hw_type\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dent, (((&raw mut (*(ipa3_ctx)).ipa_hw_type)) as *mut u32));
        {
            i = (0 as u64);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < (debugfs_files_num))) { break '__kf_loop_1; }
                curr = (((((((&raw const (debugfs_files))) as *const ipa3_debugfs_file)).wrapping_offset((i) as isize))) as *const ipa3_debugfs_file);
                file = debugfs_create_file_full((*(curr)).name, (*(curr)).mode, dent, (*(curr)).data, (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (*(curr)).fops)) as *const file_operations));
                if (((!(!(file).is_null()))) || ((((__kforge_is_err(((file) as *const core::ffi::c_void))) as i32)) != 0)) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to create file for debug_fs %s\n\0".as_ptr()) as *const u8), ((b"ipa3_debugfs_init\0".as_ptr()) as *const u8), (3802 as i32), (*(curr)).name) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create file for debug_fs %s\n\0".as_ptr()) as *const u8), ((b"ipa3_debugfs_init\0".as_ptr()) as *const u8), (3802 as i32), (*(curr)).name);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create file for debug_fs %s\n\0".as_ptr()) as *const u8), ((b"ipa3_debugfs_init\0".as_ptr()) as *const u8), (3802 as i32), (*(curr)).name);
                                }
                            }
                        }
                    }
                    break '__lbl_fail;
                }
            }
        }
        active_clients_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        active_clients_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((15616 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((15616 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if ((active_clients_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            break '__lbl_fail;
        }
        debugfs_create_u32(((b"enable_clock_scaling\0".as_ptr()) as *const u8), (((436 as i32)) as u16), dent, (((&raw mut (*(ipa3_ctx)).enable_clock_scaling)) as *mut u32));
        debugfs_create_u32(((b"tx_wrapper_cache_max_size\0".as_ptr()) as *const u8), (((436 as i32)) as u16), dent, (((&raw mut (*(ipa3_ctx)).tx_wrapper_cache_max_size)) as *mut u32));
        debugfs_create_u32(((b"enable_napi_chain\0".as_ptr()) as *const u8), (((436 as i32)) as u16), dent, (((&raw mut (*(ipa3_ctx)).enable_napi_chain)) as *mut u32));
        debugfs_create_u32(((b"clock_scaling_bw_threshold_nominal_mbps\0".as_ptr()) as *const u8), (((436 as i32)) as u16), dent, (((&raw mut (*((*(ipa3_ctx)).ctrl)).clock_scaling_bw_threshold_nominal)) as *mut u32));
        debugfs_create_u32(((b"clock_scaling_bw_threshold_turbo_mbps\0".as_ptr()) as *const u8), (((436 as i32)) as u16), dent, (((&raw mut (*((*(ipa3_ctx)).ctrl)).clock_scaling_bw_threshold_turbo)) as *mut u32));
        debugfs_create_u32(((b"clk_rate\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dent, (((&raw mut (*(ipa3_ctx)).curr_ipa_clk_rate)) as *mut u32));
        ipa_debugfs_init_stats(dent);
        ipa3_wigig_init_debugfs_i(dent);
        return;
    } // label: fail
    debugfs_remove(dent);
}

// source line 3844
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_debugfs_remove() {
    if __kforge_is_err(((dent) as *const core::ffi::c_void)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Debugfs:folder was not created.\n\0".as_ptr()) as *const u8), ((b"ipa3_debugfs_remove\0".as_ptr()) as *const u8), (3847 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Debugfs:folder was not created.\n\0".as_ptr()) as *const u8), ((b"ipa3_debugfs_remove\0".as_ptr()) as *const u8), (3847 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Debugfs:folder was not created.\n\0".as_ptr()) as *const u8), ((b"ipa3_debugfs_remove\0".as_ptr()) as *const u8), (3847 as i32));
                    }
                }
            }
        }
        return;
    }
    if ((active_clients_buf) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        kfree(((active_clients_buf) as *const core::ffi::c_void));
        active_clients_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    debugfs_remove(dent);
}

// source line 3857
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_debugfs_get_root() -> *mut dentry {
    return dent;
}

// source line 3863
unsafe extern "C" fn ipa3_eth_read_status(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut r#type: i32 = 0 as i32;
    let mut eth_info: ipa3_eth_info = core::mem::zeroed::<ipa3_eth_info>();
    '__lbl_done: {
        cnt = (0 as i32);
        if (((*(ipa3_ctx)).ipa_hw_type) < ((((17 as i32)) as u32))) {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"This feature only support on IPA4.5+\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            break '__lbl_done;
        }
        nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"%15s|%10s|%10s|%30s|%10s|%10s\n\0".as_ptr()) as *const u8), ((b"protocol\0".as_ptr()) as *mut u8), ((b"instance\0".as_ptr()) as *mut u8), ((b"pipe_hdl\0".as_ptr()) as *mut u8), ((b"pipe_enum\0".as_ptr()) as *mut u8), ((b"pipe_id\0".as_ptr()) as *mut u8), ((b"ch_id\0".as_ptr()) as *mut u8));
        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((2 as i32)))) { break '__kf_loop_2; }
                        eth_info = (*((((((((&raw mut (*(ipa3_ctx)).eth_info)) as *mut [ipa3_eth_info; 2])).wrapping_offset((i) as isize))) as *mut ipa3_eth_info)).wrapping_offset((j) as isize));
                        {
                            k = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                                if !(((k) < ((((eth_info).num_ch) as i32)))) { break '__kf_loop_3; }
                                if ((*((((&raw mut (eth_info).map)) as *mut ipa_eth_client_mapping)).wrapping_offset((j) as isize))).valid {
                                    r#type = ((((*((((&raw mut (eth_info).map)) as *mut ipa_eth_client_mapping)).wrapping_offset((k) as isize))).r#type) as i32);
                                    nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%15s|%10d|%10d|%30s|%10d|%10d\n\0".as_ptr()) as *const u8), (*((((&raw mut (ipa_eth_clients_strings))) as *const *const u8)).wrapping_offset((i) as isize)), j, ((*((((&raw mut (eth_info).map)) as *mut ipa_eth_client_mapping)).wrapping_offset((k) as isize))).pipe_hdl, (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((r#type) as isize)), ((*((((&raw mut (eth_info).map)) as *mut ipa_eth_client_mapping)).wrapping_offset((k) as isize))).pipe_id, ((*((((&raw mut (eth_info).map)) as *mut ipa_eth_client_mapping)).wrapping_offset((k) as isize))).ch_id);
                                    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                                }
                            }
                        }
                    }
                }
            }
        }
    } // label: done
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
    0 as i64
}

// source line 3911
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_eth_debugfs_init() {
    let mut file: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_fail: {
        if IS_ERR_OR_NULL(((dent) as *const core::ffi::c_void)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d debugs root not created\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_init\0".as_ptr()) as *const u8), (3916 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d debugs root not created\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_init\0".as_ptr()) as *const u8), (3916 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d debugs root not created\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_init\0".as_ptr()) as *const u8), (3916 as i32));
                        }
                    }
                }
            }
            return;
        }
        dent_eth = debugfs_create_dir(((b"eth\0".as_ptr()) as *const u8), dent);
        if __kforge_is_err(((dent) as *const core::ffi::c_void)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to create folder in debug_fs.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_init\0".as_ptr()) as *const u8), (3921 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create folder in debug_fs.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_init\0".as_ptr()) as *const u8), (3921 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create folder in debug_fs.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_init\0".as_ptr()) as *const u8), (3921 as i32));
                        }
                    }
                }
            }
            return;
        }
        file = debugfs_create_file_full(((b"status\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dent_eth, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (fops_ipa_eth_status))) as *const file_operations));
        if (!(!(file).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d could not create status\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_init\0".as_ptr()) as *const u8), (3927 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d could not create status\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_init\0".as_ptr()) as *const u8), (3927 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d could not create status\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_init\0".as_ptr()) as *const u8), (3927 as i32));
                        }
                    }
                }
            }
            break '__lbl_fail;
        }
        return;
    } // label: fail
    debugfs_remove(dent_eth);
}

// source line 3937
unsafe extern "C" fn ipa3_eth_read_perf_status(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    let mut client: *mut ipa_eth_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_client);
    let mut stats: ipa_uc_dbg_ring_stats = core::mem::zeroed::<ipa_uc_dbg_ring_stats>();
    let mut tx_ep: i32 = 0 as i32;
    let mut rx_ep: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_done: {
        cnt = (0 as i32);
        if (((((*(ipa3_ctx)).ipa_hw_type) < ((((17 as i32)) as u32)))) && ((((((*(ipa3_ctx)).ipa_hw_type) != ((((15 as i32)) as u32)))) || ((((*(ipa3_ctx)).platform_type) != ((((2 as i32)) as u32))))))) {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"This feature only support on IPA4.5+\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            break '__lbl_done;
        }
        client = (((*(file)).private_data) as *mut ipa_eth_client);
        match (((*(client)).client_type) as i128) {
            0 | 1 | 4 => '__kf_sw_1: {
                if (((*(client)).client_type) == ((((4 as i32)) as u32))) {
                    ret = ipa3_get_ntn_gsi_stats((((&raw mut (stats))) as *mut ipa_uc_dbg_ring_stats));
                    tx_ep = (49 as i32);
                    rx_ep = (48 as i32);
                } else {
                    ret = ipa3_get_aqc_gsi_stats((((&raw mut (stats))) as *mut ipa_uc_dbg_ring_stats));
                    tx_ep = (103 as i32);
                    rx_ep = (102 as i32);
                }
                if (!((ret) != 0)) {
                    nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"%s_ringFull=%u\n%s_ringEmpty=%u\n%s_ringUsageHigh=%u\n%s_ringUsageLow=%u\n%s_RingUtilCount=%u\n\0".as_ptr()) as *const u8), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringFull)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringEmpty)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringUsageHigh)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).ringUsageLow)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((1 as i32)) as isize))).RingUtilCount)) as *const u32));
                    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                    nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%s_ringFull=%u\n%s_ringEmpty=%u\n%s_ringUsageHigh=%u\n%s_ringUsageLow=%u\n%s_RingUtilCount=%u\n\0".as_ptr()) as *const u8), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringFull)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringEmpty)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringUsageHigh)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).ringUsageLow)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset(((0 as i32)) as isize))).RingUtilCount)) as *const u32));
                    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                } else {
                    nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Fail to read [%s][%s] GSI stats\n\0".as_ptr()) as *const u8), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)));
                    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                }
                break '__kf_sw_1;
            },
            2 | 3 => '__kf_sw_1: {
                ret = ipa3_get_rtk_gsi_stats((((&raw mut (stats))) as *mut ipa_uc_dbg_ring_stats));
                tx_ep = (109 as i32);
                rx_ep = (108 as i32);
                if (!((ret) != 0)) {
                    nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"%s_ringFull=%u\n%s_ringEmpty=%u\n%s_ringUsageHigh=%u\n%s_ringUsageLow=%u\n%s_RingUtilCount=%u\n%s_trCount=%u\n%s_erCound=%u\n%s_totalAoSCount=%u\n%s_busytime=%llu\n\0".as_ptr()) as *const u8), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)), core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((1 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).ringFull)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)), core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((1 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).ringEmpty)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)), core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((1 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).ringUsageHigh)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)), core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((1 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).ringUsageLow)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)), core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((1 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).RingUtilCount)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((1 as i32)) as isize))).trCount)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((1 as i32)) as isize))).erCount)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((1 as i32)) as isize))).totalAosCount)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((1 as i32)) as isize))).busyTime)) as *const u64));
                    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                    nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%s_ringFull=%u\n%s_ringEmpty=%u\n%s_ringUsageHigh=%u\n%s_ringUsageLow=%u\n%s_RingUtilCount=%u\n%s_trCount=%u\n%s_erCount=%u\n%s_totalAoSCount=%u\n%s_busytime=%llu\n\0".as_ptr()) as *const u8), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((0 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).ringFull)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((0 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).ringEmpty)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((0 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).ringUsageHigh)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((0 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).ringUsageLow)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((0 as i32)) as isize))).commStats)) as *mut IpaHwRingStats_t)).RingUtilCount)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((0 as i32)) as isize))).trCount)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((0 as i32)) as isize))).erCount)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((0 as i32)) as isize))).totalAosCount)) as *const u32), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((stats).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset(((0 as i32)) as isize))).busyTime)) as *const u64));
                    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                } else {
                    nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Fail to read RTK GSI stats\n\0".as_ptr()) as *const u8));
                    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                ret = ((14 as i32)).wrapping_neg();
            },
        }
    } // label: done
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
    0 as i64
}

// source line 4142
unsafe extern "C" fn ipa3_eth_read_err_status(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    let mut client: *mut ipa_eth_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_client);
    let mut tx_ep: i32 = 0 as i32;
    let mut rx_ep: i32 = 0 as i32;
    let mut tx_stats: ipa3_eth_error_stats = core::mem::zeroed::<ipa3_eth_error_stats>();
    let mut rx_stats: ipa3_eth_error_stats = core::mem::zeroed::<ipa3_eth_error_stats>();
    let mut scratch_num: i32 = 0 as i32;
    '__lbl_done: {
        cnt = (0 as i32);
        memset((((((&raw mut (tx_stats))) as *mut ipa3_eth_error_stats)) as *mut core::ffi::c_void), (0 as i32), (12u64));
        memset((((((&raw mut (rx_stats))) as *mut ipa3_eth_error_stats)) as *mut core::ffi::c_void), (0 as i32), (12u64));
        if (((((*(ipa3_ctx)).ipa_hw_type) < ((((17 as i32)) as u32)))) && ((((((*(ipa3_ctx)).ipa_hw_type) != ((((15 as i32)) as u32)))) || ((((*(ipa3_ctx)).platform_type) != ((((2 as i32)) as u32))))))) {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"This feature only support on IPA4.5+\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            break '__lbl_done;
        }
        client = (((*(file)).private_data) as *mut ipa_eth_client);
        let __kf_sw_s_1: usize = match (((*(client)).client_type) as i128) {
            0 => 0,
            1 => 1,
            2 => 2,
            3 => 3,
            4 => 4,
            _ => 5,
        };
        '__kf_sw_1: {
            if __kf_sw_s_1 <= 1 {
                tx_ep = (103 as i32);
                rx_ep = (102 as i32);
                scratch_num = (7 as i32);
            }
            if __kf_sw_s_1 <= 3 {
                tx_ep = (109 as i32);
                rx_ep = (108 as i32);
                scratch_num = (5 as i32);
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 4 {
                tx_ep = (49 as i32);
                rx_ep = (48 as i32);
                scratch_num = (6 as i32);
            }
            if __kf_sw_s_1 <= 5 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_read_err_status\0".as_ptr()) as *const u8), (4207 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_read_err_status\0".as_ptr()) as *const u8), (4207 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_read_err_status\0".as_ptr()) as *const u8), (4207 as i32));
                            }
                        }
                    }
                }
                return (0 as i64);
            }
        }
        ipa3_eth_get_status(((tx_ep) as u32), scratch_num, (((&raw mut (tx_stats))) as *mut ipa3_eth_error_stats));
        ipa3_eth_get_status(((rx_ep) as u32), scratch_num, (((&raw mut (rx_stats))) as *mut ipa3_eth_error_stats));
        nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"%s_RP=0x%x\n%s_WP=0x%x\n%s_err:%u (scratch %d)\n\0".as_ptr()) as *const u8), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)), (tx_stats).rp, (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)), (tx_stats).wp, (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((tx_ep) as isize)), (tx_stats).err, scratch_num);
        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        nbytes = scnprintf(((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((cnt) as isize), (((((4096 as i32)).wrapping_sub(cnt))) as u64), ((b"%s_RP=0x%x\n%s_WP=0x%x\n%s_err:%u (scratch %d)\n\0".as_ptr()) as *const u8), (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), (rx_stats).rp, (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), (rx_stats).wp, (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((rx_ep) as isize)), (rx_stats).err, scratch_num);
        { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
    } // label: done
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
    0 as i64
}

// source line 4247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_eth_debugfs_add_node(mut client: *mut ipa_eth_client) {
    let mut file: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut r#type: i32 = 0 as i32;
    let mut inst_id: i32 = 0 as i32;
    let mut name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    '__lbl_fail: {
        file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        if IS_ERR_OR_NULL(((dent_eth) as *const core::ffi::c_void)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d debugs eth root not created\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_add_node\0".as_ptr()) as *const u8), (4254 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d debugs eth root not created\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_add_node\0".as_ptr()) as *const u8), (4254 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d debugs eth root not created\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_add_node\0".as_ptr()) as *const u8), (4254 as i32));
                        }
                    }
                }
            }
            return;
        }
        if ((client) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_client))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_eth_debugfs_add_node\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_add_node\0".as_ptr()) as *const u8), (4259 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_add_node\0".as_ptr()) as *const u8), (4259 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid input\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_add_node\0".as_ptr()) as *const u8), (4259 as i32));
                        }
                    }
                }
            }
            return;
        }
        r#type = (((*(client)).client_type) as i32);
        inst_id = (((*(client)).inst_id) as i32);
        if ((r#type) < ((6 as i32))) {
            snprintf((((&raw mut (name))) as *mut u8), (((32 as i32)) as u64), ((b"%s_%d_stats\0".as_ptr()) as *const u8), (*((((&raw mut (ipa_eth_clients_strings))) as *const *const u8)).wrapping_offset((r#type) as isize)), inst_id);
            file = debugfs_create_file_full((((((&raw mut (name))) as *mut u8)) as *const u8), (((292 as i32)) as u16), dent_eth, ((client) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (fops_ipa_eth_stats))) as *const file_operations));
        }
        if (!(!(file).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d could not create hw_type file\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_add_node\0".as_ptr()) as *const u8), (4272 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d could not create hw_type file\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_add_node\0".as_ptr()) as *const u8), (4272 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d could not create hw_type file\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_add_node\0".as_ptr()) as *const u8), (4272 as i32));
                        }
                    }
                }
            }
            return;
        }
        if ((r#type) < ((6 as i32))) {
            snprintf((((&raw mut (name))) as *mut u8), (((32 as i32)) as u64), ((b"%s_%d_status\0".as_ptr()) as *const u8), (*((((&raw mut (ipa_eth_clients_strings))) as *const *const u8)).wrapping_offset((r#type) as isize)), inst_id);
            file = debugfs_create_file_full((((((&raw mut (name))) as *mut u8)) as *const u8), (((292 as i32)) as u16), dent_eth, ((client) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (fops_ipa_eth_client_status))) as *const file_operations));
        }
        if (!(!(file).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d could not create hw_type file\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_add_node\0".as_ptr()) as *const u8), (4282 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d could not create hw_type file\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_add_node\0".as_ptr()) as *const u8), (4282 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d could not create hw_type file\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_debugfs_add_node\0".as_ptr()) as *const u8), (4282 as i32));
                        }
                    }
                }
            }
            break '__lbl_fail;
        }
        return;
    } // label: fail
    debugfs_remove(dent_eth);
}

