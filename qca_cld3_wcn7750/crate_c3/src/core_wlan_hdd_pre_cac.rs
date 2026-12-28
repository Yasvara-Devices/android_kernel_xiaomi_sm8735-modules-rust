// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_pre_cac
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_pre_cac.c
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
    pub static mut pre_cac_legacy_ops: osif_pre_cac_legacy_ops = unsafe { { let mut __init: osif_pre_cac_legacy_ops = core::mem::zeroed();
__init.conditional_csa_ind_legacy_cb = Some(wlan_hdd_pre_cac_conditional_freq_switch_ind);
__init.pre_cac_complete_legacy_cb = Some(wlan_hdd_pre_cac_complete);
__init } };
}
pub use __globals::pre_cac_legacy_ops;

// source line 36
unsafe extern "C" fn wlan_hdd_pre_cac_failure(mut adapter: *mut hdd_adapter) {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_pre_cac_failure\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    wlan_hdd_stop_sap((*(adapter)).deflink);
    hdd_stop_adapter(hdd_ctx, adapter);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 61
unsafe extern "C" fn wlan_hdd_pre_cac_success(mut adapter: *mut hdd_adapter) {
    let mut ap_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut i: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut pre_cac_ch_width: u32 = 0 as u32;
    let mut chan_freq: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_pre_cac_success\0".as_ptr()) as *const u8));
        return;
    }
    pre_cac_ch_width = wlansap_get_chan_width((*((((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx))).sap_context);
    hdd_stop_adapter(hdd_ctx, adapter);
    ap_adapter = hdd_get_adapter(hdd_ctx, (((1 as i32)) as u32));
    if (!(!(ap_adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get SAP adapter, no restart on pre CAC channel\0".as_ptr()) as *const u8), ((b"wlan_hdd_pre_cac_success\0".as_ptr()) as *const u8));
        return;
    }
    ucfg_pre_cac_complete_set((*((*(ap_adapter)).deflink)).vdev, ((1 as i32)) != 0);
    wlan_hdd_set_sap_csa_reason((*(hdd_ctx)).psoc, (*((*(ap_adapter)).deflink)).vdev_id, (((4 as i32)) as u8));
    chan_freq = ucfg_pre_cac_get_freq((*((*(ap_adapter)).deflink)).vdev);
    i = hdd_softap_set_channel_change((*(ap_adapter)).deflink, ((chan_freq) as i32), (0 as u32), pre_cac_ch_width, (0 as u32), ((0 as i32)) != 0, ((0 as i32)) != 0);
    if (i) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to change channel\0".as_ptr()) as *const u8), ((b"wlan_hdd_pre_cac_success\0".as_ptr()) as *const u8));
        ucfg_pre_cac_complete_set((*((*(ap_adapter)).deflink)).vdev, ((0 as i32)) != 0);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_close_pre_cac_adapter(mut hdd_ctx: *mut hdd_context) {
    let mut pre_cac_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = 0 as i32;
    pre_cac_adapter = hdd_get_adapter_by_iface_name(hdd_ctx, ((b"precac\0".as_ptr()) as *const u8));
    if (!(!(pre_cac_adapter).is_null())) {
        return;
    }
    ucfg_pre_cac_clear_work((*(hdd_ctx)).psoc);
    errno = __osif_vdev_sync_trans_start_wait((*(pre_cac_adapter)).dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_close_pre_cac_adapter\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return;
    }
    osif_vdev_sync_unregister((*(pre_cac_adapter)).dev);
    osif_vdev_sync_wait_for_ops(vdev_sync);
    wlan_hdd_release_intf_addr(hdd_ctx, (((&raw mut ((*(pre_cac_adapter)).mac_addr).bytes)) as *mut u8));
    (*(pre_cac_adapter)).is_virtual_iface = ((1 as i32)) != 0;
    hdd_close_adapter(hdd_ctx, pre_cac_adapter, ((1 as i32)) != 0);
    osif_vdev_sync_trans_stop(vdev_sync);
    osif_vdev_sync_destroy(vdev_sync);
}

// source line 137
unsafe extern "C" fn wlan_set_def_pre_cac_chan(mut hdd_ctx: *mut hdd_context, mut pre_cac_ch_freq: u32, mut chandef: *mut cfg80211_chan_def, mut chantype: *mut u32, mut ch_width: *mut u32) -> i32 {
    let mut channel_type: u32 = 0 as u32;
    let mut ieee_chan: *mut ieee80211_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel);
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    ieee_chan = ieee80211_get_channel((*(hdd_ctx)).wiphy, ((pre_cac_ch_freq) as i32));
    if (!(!(ieee_chan).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: channel conversion failed %d\0".as_ptr()) as *const u8), ((b"wlan_set_def_pre_cac_chan\0".as_ptr()) as *const u8), pre_cac_ch_freq);
        return ((22 as i32)).wrapping_neg();
    }
    (ch_params).ch_width = (*(ch_width));
    wlan_reg_set_channel_params_for_pwrmode((*(hdd_ctx)).pdev, pre_cac_ch_freq, (0 as u32), (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
    match (((((ch_params).sec_ch_offset) as i32)) as i128) {
        3 => '__kf_sw_1: {
            channel_type = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            channel_type = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            channel_type = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    cfg80211_chandef_create(chandef, ieee_chan, channel_type);
    match (((ch_params).ch_width) as i128) {
        2 => '__kf_sw_2: {
            (*(chandef)).width = (((3 as i32)) as u32);
            break '__kf_sw_2;
        },
        4 => '__kf_sw_2: {
            (*(chandef)).width = (((4 as i32)) as u32);
            if ((ch_params).mhz_freq_seg1) != 0 {
                (*(chandef)).center_freq2 = (ch_params).mhz_freq_seg1;
            }
            break '__kf_sw_2;
        },
        3 => '__kf_sw_2: {
            (*(chandef)).width = (((5 as i32)) as u32);
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            break '__kf_sw_2;
        },
    }
    if (((((((ch_params).ch_width) == ((((2 as i32)) as u32)))) || ((((ch_params).ch_width) == ((((4 as i32)) as u32)))))) || ((((ch_params).ch_width) == ((((3 as i32)) as u32))))) {
        if ((ch_params).mhz_freq_seg0) != 0 {
            (*(chandef)).center_freq1 = (ch_params).mhz_freq_seg0;
        }
    }
    (*(chantype)) = channel_type;
    (*(ch_width)) = (ch_params).ch_width;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"pre cac ch def: chan:%d width:%d freq1:%d freq2:%d\0".as_ptr()) as *const u8), (*((*(chandef)).chan)).center_freq, (*(chandef)).width, (*(chandef)).center_freq1, (*(chandef)).center_freq2);
    return (0 as i32);
}

// source line 211
unsafe extern "C" fn __wlan_hdd_request_pre_cac(mut hdd_ctx: *mut hdd_context, mut chan_freq: u32, mut out_adapter: *mut *mut hdd_adapter) -> i32 {
    let mut mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pre_cac_chan_freq: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut ap_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut pre_cac_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut pre_cac_ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut status: u32 = 0 as u32;
    let mut wiphy: *mut wiphy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wiphy);
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut chandef: cfg80211_chan_def = core::mem::zeroed::<cfg80211_chan_def>();
    let mut channel_type: u32 = 0 as u32;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut cac_ch_width: u32 = 0 as u32;
    let mut params: hdd_adapter_create_param = core::mem::zeroed::<hdd_adapter_create_param>();
    let mut pre_cac_link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut is_rtnl_locked: bool = false;
    '__lbl_release_intf_addr_and_return_failure: {
        '__lbl_close_pre_cac_adapter: {
            '__lbl_stop_close_pre_cac_adapter: {
                '__lbl_pre_cac_adapter_created: {
                    mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    pre_cac_chan_freq = (0 as u32);
                    pre_cac_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
                    params = { let mut __init: hdd_adapter_create_param = core::mem::zeroed();
hdd_adapter_create_param::__bf_set_only_wdev_register(&raw mut __init, (0 as u32));
__init };
                    is_rtnl_locked = ((0 as i32)) != 0;
                    if (!(policy_mgr_is_hw_dbs_capable((*(hdd_ctx)).psoc))) {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"Pre CAC is not supported on non-dbs platforms\0".as_ptr()) as *const u8));
                        return ((22 as i32)).wrapping_neg();
                    }
                    if ((policy_mgr_get_connection_count((*(hdd_ctx)).psoc)) > ((((1 as i32)) as u32))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pre cac not allowed in concurrency\0".as_ptr()) as *const u8), ((b"__wlan_hdd_request_pre_cac\0".as_ptr()) as *const u8));
                        return ((22 as i32)).wrapping_neg();
                    }
                    ap_adapter = hdd_get_adapter(hdd_ctx, (((1 as i32)) as u32));
                    if (!(!(ap_adapter).is_null())) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get SAP adapter\0".as_ptr()) as *const u8), ((b"__wlan_hdd_request_pre_cac\0".as_ptr()) as *const u8));
                        return ((22 as i32)).wrapping_neg();
                    }
                    link_info = (*(ap_adapter)).deflink;
                    hdd_ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
                    if (qdf_atomic_read((((&raw mut (*(hdd_ap_ctx)).ch_switch_in_progress)) as *mut atomic_t))) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pre cac not allowed during CSA\0".as_ptr()) as *const u8), ((b"__wlan_hdd_request_pre_cac\0".as_ptr()) as *const u8));
                        return ((22 as i32)).wrapping_neg();
                    }
                    mac_handle = (*(hdd_ctx)).mac_handle;
                    if wlan_reg_is_dfs_for_freq((*(hdd_ctx)).pdev, (*(hdd_ap_ctx)).operating_chan_freq) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP is already on DFS channel:%d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_request_pre_cac\0".as_ptr()) as *const u8), (*(hdd_ap_ctx)).operating_chan_freq);
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (!(wlan_reg_is_24ghz_ch_freq((*(hdd_ap_ctx)).operating_chan_freq))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pre CAC allowed only when SAP is in 2.4GHz:%d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_request_pre_cac\0".as_ptr()) as *const u8), (*(hdd_ap_ctx)).operating_chan_freq);
                        return ((22 as i32)).wrapping_neg();
                    }
                    cac_ch_width = wlansap_get_max_bw_by_phymode((*(hdd_ap_ctx)).sap_context);
                    if ((cac_ch_width) > ((((2 as i32)) as u32))) {
                        cac_ch_width = (((2 as i32)) as u32);
                    }
                    if (chan_freq) != 0 {
                        qdf_mem_zero((((((&raw mut (chandef))) as *mut cfg80211_chan_def)) as *mut core::ffi::c_void), (((48u64)) as u32));
                        if (wlan_set_def_pre_cac_chan(hdd_ctx, chan_freq, (((&raw mut (chandef))) as *mut cfg80211_chan_def), (((&raw mut (channel_type))) as *mut u32), (((&raw mut (cac_ch_width))) as *mut u32))) != 0 {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set pre_cac channel %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_request_pre_cac\0".as_ptr()) as *const u8), chan_freq);
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"channel: %d bw: %d\0".as_ptr()) as *const u8), chan_freq, cac_ch_width);
                    ret = ucfg_pre_cac_validate_and_get_freq((*(hdd_ctx)).pdev, chan_freq, (((&raw mut (pre_cac_chan_freq))) as *mut u32), cac_ch_width);
                    if ((ret) != ((0 as i32))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't validate pre-cac channel\0".as_ptr()) as *const u8), ((b"__wlan_hdd_request_pre_cac\0".as_ptr()) as *const u8));
                        break '__lbl_release_intf_addr_and_return_failure;
                    }
                    pre_cac_adapter = hdd_get_adapter_by_iface_name(hdd_ctx, ((b"precac\0".as_ptr()) as *const u8));
                    if !(pre_cac_adapter).is_null() {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"pre cac SAP adapter is present\0".as_ptr()) as *const u8));
                        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(pre_cac_adapter)).deflink)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*((*(pre_cac_adapter)).deflink)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*((*(pre_cac_adapter)).deflink)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                            __qdf_trace_noop((((51 as i32)) as u32), ((b"pre cac is on-going\0".as_ptr()) as *const u8));
                            return (0 as i32);
                        }
                        break '__lbl_pre_cac_adapter_created;
                    }
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"starting pre cac SAP  adapter\0".as_ptr()) as *const u8));
                    mac_addr = wlan_hdd_get_intf_addr(hdd_ctx, (((1 as i32)) as u32));
                    if (!(!(mac_addr).is_null())) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't add virtual intf: Not getting valid mac addr\0".as_ptr()) as *const u8), ((b"__wlan_hdd_request_pre_cac\0".as_ptr()) as *const u8));
                        return ((22 as i32)).wrapping_neg();
                    }
                    hdd_adapter_create_param::__bf_set_is_add_virtual_iface((((&raw mut (params))) as *mut hdd_adapter_create_param), (((1 as i32)) as u32));
                    hdd_adapter_create_param::__bf_set_is_pre_cac_adapter((((&raw mut (params))) as *mut hdd_adapter_create_param), (((1 as i32)) as u32));
                    if (rtnl_trylock()) != 0 {
                        pre_cac_adapter = hdd_open_adapter(hdd_ctx, (((1 as i32)) as u8), ((b"precac\0".as_ptr()) as *const u8), mac_addr, (0 as u8), ((1 as i32)) != 0, (((&raw mut (params))) as *mut hdd_adapter_create_param));
                        rtnl_unlock();
                    }
                    if (!(!(pre_cac_adapter).is_null())) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error opening the pre cac adapter\0".as_ptr()) as *const u8), ((b"__wlan_hdd_request_pre_cac\0".as_ptr()) as *const u8));
                        break '__lbl_release_intf_addr_and_return_failure;
                    }
                } // label: pre_cac_adapter_created
                pre_cac_link_info = (*(pre_cac_adapter)).deflink;
                pre_cac_ap_ctx = (((&raw mut ((*(pre_cac_link_info)).session).ap)) as *mut hdd_ap_ctx);
                sap_clear_global_dfs_param(mac_handle, (*(pre_cac_ap_ctx)).sap_context);
                if (hdd_start_adapter(pre_cac_adapter, ((0 as i32)) != 0)) != 0 {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error starting the pre cac adapter\0".as_ptr()) as *const u8), ((b"__wlan_hdd_request_pre_cac\0".as_ptr()) as *const u8));
                    break '__lbl_close_pre_cac_adapter;
                }
                __qdf_trace_noop((((51 as i32)) as u32), ((b"preparing for start ap/bss on the pre cac adapter\0".as_ptr()) as *const u8));
                wiphy = (*(hdd_ctx)).wiphy;
                dev = (*(pre_cac_adapter)).dev;
                (*(pre_cac_ap_ctx)).beacon = ((__qdf_mem_malloc((56u64), ((b"__wlan_hdd_request_pre_cac\0".as_ptr()) as *const u8), (((370 as i32)) as u32))) as *mut hdd_beacon_data);
                if (!(!((*(pre_cac_ap_ctx)).beacon).is_null())) {
                    break '__lbl_stop_close_pre_cac_adapter;
                }
                qdf_mem_copy((((*(pre_cac_ap_ctx)).beacon) as *mut core::ffi::c_void), (((*(hdd_ap_ctx)).beacon) as *const core::ffi::c_void), (((56u64)) as u32));
                ((*(pre_cac_ap_ctx)).sap_config).authType = ((*(hdd_ap_ctx)).sap_config).authType;
                ((*(pre_cac_ap_ctx)).sap_config).ch_width_orig = ((*(hdd_ap_ctx)).sap_config).ch_width_orig;
                cac_ch_width = wlansap_get_max_bw_by_phymode((*(hdd_ap_ctx)).sap_context);
                if ((cac_ch_width) > ((((2 as i32)) as u32))) {
                    cac_ch_width = (((2 as i32)) as u32);
                }
                qdf_mem_zero((((((&raw mut (chandef))) as *mut cfg80211_chan_def)) as *mut core::ffi::c_void), (((48u64)) as u32));
                if (wlan_set_def_pre_cac_chan(hdd_ctx, pre_cac_chan_freq, (((&raw mut (chandef))) as *mut cfg80211_chan_def), (((&raw mut (channel_type))) as *mut u32), (((&raw mut (cac_ch_width))) as *mut u32))) != 0 {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error set pre_cac channel %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_request_pre_cac\0".as_ptr()) as *const u8), pre_cac_chan_freq);
                    break '__lbl_close_pre_cac_adapter;
                }
                ((*(pre_cac_ap_ctx)).sap_config).ch_width_orig = hdd_map_nl_chan_width((chandef).width);
                __qdf_trace_noop((((51 as i32)) as u32), ((b"existing ap phymode:%d pre cac ch_width:%d freq:%d\0".as_ptr()) as *const u8), ((*(hdd_ap_ctx)).sap_config).SapHw_mode, cac_ch_width, pre_cac_chan_freq);
                status = policy_mgr_update_and_wait_for_connection_update((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, pre_cac_chan_freq, (((9 as i32)) as u32));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error in moving to DBS mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_request_pre_cac\0".as_ptr()) as *const u8));
                    break '__lbl_stop_close_pre_cac_adapter;
                }
                ret = wlan_hdd_set_channel(pre_cac_link_info, wiphy, dev, (((&raw mut (chandef))) as *mut cfg80211_chan_def), channel_type);
                if ((ret) != ((0 as i32))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set channel\0".as_ptr()) as *const u8), ((b"__wlan_hdd_request_pre_cac\0".as_ptr()) as *const u8));
                    break '__lbl_stop_close_pre_cac_adapter;
                }
                status = ((wlan_hdd_cfg80211_start_bss(pre_cac_link_info, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_beacon_data), ((b"pre_cac_ssid\0".as_ptr()) as *const u8), qdf_str_len(((b"pre_cac_ssid\0".as_ptr()) as *const u8)), (0 as u32), ((0 as i32)) != 0)) as u32);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: start bss failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_request_pre_cac\0".as_ptr()) as *const u8));
                    break '__lbl_stop_close_pre_cac_adapter;
                }
                ret = ((ucfg_pre_cac_set_status((*(pre_cac_link_info)).vdev, ((1 as i32)) != 0)) as i32);
                if ((ret) != ((0 as i32))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set pre cac status\0".as_ptr()) as *const u8), ((b"__wlan_hdd_request_pre_cac\0".as_ptr()) as *const u8));
                    break '__lbl_stop_close_pre_cac_adapter;
                }
                ucfg_pre_cac_clear_work((*(hdd_ctx)).psoc);
                ucfg_pre_cac_set_freq_before_pre_cac((*(link_info)).vdev, (*(hdd_ap_ctx)).operating_chan_freq);
                ucfg_pre_cac_set_freq((*(link_info)).vdev, pre_cac_chan_freq);
                ucfg_pre_cac_adapter_set((*(pre_cac_link_info)).vdev, ((1 as i32)) != 0);
                (*(out_adapter)) = pre_cac_adapter;
                return (0 as i32);
            } // label: stop_close_pre_cac_adapter
            (*(pre_cac_adapter)).is_virtual_iface = ((1 as i32)) != 0;
            hdd_stop_adapter(hdd_ctx, pre_cac_adapter);
            __qdf_mem_free((((*(pre_cac_ap_ctx)).beacon) as *mut core::ffi::c_void));
            (*(pre_cac_ap_ctx)).beacon = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_beacon_data);
        } // label: close_pre_cac_adapter
        if (rtnl_trylock()) != 0 {
            is_rtnl_locked = ((1 as i32)) != 0;
        }
        hdd_close_adapter(hdd_ctx, pre_cac_adapter, ((1 as i32)) != 0);
        if is_rtnl_locked {
            rtnl_unlock();
        }
    } // label: release_intf_addr_and_return_failure
    if !(mac_addr).is_null() {
        wlan_hdd_release_intf_addr(hdd_ctx, mac_addr);
    }
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 483
unsafe extern "C" fn wlan_hdd_start_pre_cac_trans(mut hdd_ctx: *mut hdd_context, mut out_vdev_sync: *mut *mut osif_vdev_sync, mut is_vdev_sync_created: *mut bool) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut dbgid: u32 = (((60 as i32)) as u32);
    let mut errno: i32 = 0 as i32;
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"wlan_hdd_start_pre_cac_trans\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, dbgid); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"wlan_hdd_start_pre_cac_trans\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), dbgid) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            if (!((qdf_str_cmp((((((&raw mut (*((*(adapter)).dev)).name)) as *mut u8)) as *const u8), ((b"precac\0".as_ptr()) as *const u8))) != 0)) {
                errno = __osif_vdev_sync_trans_start((*(adapter)).dev, out_vdev_sync, ((b"wlan_hdd_start_pre_cac_trans\0".as_ptr()) as *const u8));
                hdd_adapter_dev_put_debug(adapter, dbgid);
                if !(next_adapter).is_null() {
                    hdd_adapter_dev_put_debug(next_adapter, dbgid);
                }
                return errno;
            }
            hdd_adapter_dev_put_debug(adapter, dbgid);
        }
    }
    errno = __osif_vdev_sync_create_and_trans((*(hdd_ctx)).parent_dev, out_vdev_sync, ((b"wlan_hdd_start_pre_cac_trans\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    (*(is_vdev_sync_created)) = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 515
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_request_pre_cac(mut hdd_ctx: *mut hdd_context, mut chan_freq: u32) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = 0 as i32;
    let mut is_vdev_sync_created: bool = false;
    '__lbl_destroy_sync: {
        is_vdev_sync_created = ((0 as i32)) != 0;
        errno = wlan_hdd_start_pre_cac_trans(hdd_ctx, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), (((&raw mut (is_vdev_sync_created))) as *mut bool));
        if (errno) != 0 {
            return errno;
        }
        errno = __wlan_hdd_request_pre_cac(hdd_ctx, chan_freq, (((&raw mut (adapter))) as *mut *mut hdd_adapter));
        if (errno) != 0 {
            break '__lbl_destroy_sync;
        }
        if is_vdev_sync_created {
            osif_vdev_sync_register((*(adapter)).dev, vdev_sync);
        }
        osif_vdev_sync_trans_stop(vdev_sync);
        return (0 as i32);
    } // label: destroy_sync
    osif_vdev_sync_trans_stop(vdev_sync);
    if is_vdev_sync_created {
        osif_vdev_sync_destroy(vdev_sync);
    }
    return errno;
    0 as i32
}

// source line 546
unsafe extern "C" fn wlan_hdd_pre_cac_conditional_freq_switch_ind(mut vdev: *mut wlan_objmgr_vdev, mut completed: bool) {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    let mut vdev_id: u8 = ((*(vdev)).vdev_objmgr).vdev_id;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    link_info = wlan_hdd_get_link_info_from_vdev(psoc, vdev_id);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"wlan_hdd_pre_cac_conditional_freq_switch_ind\0".as_ptr()) as *const u8));
        return;
    }
    adapter = (*(link_info)).adapter;
    if completed {
        ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
        (*(ap_ctx)).dfs_cac_block_tx = ((0 as i32)) != 0;
        ucfg_ipa_set_dfs_cac_tx((*((*(adapter)).hdd_ctx)).pdev, (*(ap_ctx)).dfs_cac_block_tx);
        ucfg_dp_set_dfs_cac_tx(vdev, (*(ap_ctx)).dfs_cac_block_tx);
        (*((*(adapter)).hdd_ctx)).dev_dfs_cac_status = (((2 as i32)) as u8);
    } else {
        (*((*(adapter)).hdd_ctx)).dev_dfs_cac_status = (0 as u8);
        hdd_son_deliver_cac_status_event(adapter, ucfg_pre_cac_get_freq(vdev), ((1 as i32)) != 0);
    }
}

// source line 578
unsafe extern "C" fn wlan_hdd_pre_cac_complete(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut status: u32) {
    let mut link_info: *mut wlan_hdd_link_info = wlan_hdd_get_link_info_from_vdev(psoc, vdev_id);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_pre_cac_complete\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    if (((0 as u32)) == (status)) {
        wlan_hdd_pre_cac_success((*(link_info)).adapter);
    } else {
        wlan_hdd_pre_cac_failure((*(link_info)).adapter);
    }
}

// source line 602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_pre_cac_register_cb() -> u32 {
    osif_pre_cac_set_legacy_cb((((&raw mut (pre_cac_legacy_ops))) as *mut osif_pre_cac_legacy_ops));
    return osif_pre_cac_register_cb();
}

// source line 609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_pre_cac_unregister_cb() {
    osif_pre_cac_reset_legacy_cb();
}

