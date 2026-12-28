// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_assoc
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_assoc.c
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
    pub static mut ccp_wpa_oui00: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((80 as i32)) as u8);
__init[2] = (((242 as i32)) as u8);
__init[3] = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_wpa_oui01: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((80 as i32)) as u8);
__init[2] = (((242 as i32)) as u8);
__init[3] = (((1 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_wpa_oui02: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((80 as i32)) as u8);
__init[2] = (((242 as i32)) as u8);
__init[3] = (((2 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_wpa_oui03: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((80 as i32)) as u8);
__init[2] = (((242 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_wpa_oui04: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((80 as i32)) as u8);
__init[2] = (((242 as i32)) as u8);
__init[3] = (((4 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_wpa_oui05: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((80 as i32)) as u8);
__init[2] = (((242 as i32)) as u8);
__init[3] = (((5 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_wpa_oui06: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((64 as i32)) as u8);
__init[2] = (((150 as i32)) as u8);
__init[3] = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui06: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((64 as i32)) as u8);
__init[2] = (((150 as i32)) as u8);
__init[3] = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui00: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui01: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((1 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui02: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((2 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui03: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui04: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((4 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui05: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((5 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui07: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((6 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui08: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((5 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui09: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((8 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui0a: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((9 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui_0e: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((14 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui_0f: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((15 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui_10: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((16 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui_11: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((17 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui_12: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (((80 as i32)) as u8);
__init[1] = (((111 as i32)) as u8);
__init[2] = (((154 as i32)) as u8);
__init[3] = (((2 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui_0b: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((11 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui_0c: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((12 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui_0d: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((13 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui_18: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((18 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui_80: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((8 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_rsn_oui_90: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((15 as i32)) as u8);
__init[2] = (((172 as i32)) as u8);
__init[3] = (((9 as i32)) as u8);
__init } };
    pub static ccp_rsn_oui_13: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (((80 as i32)) as u8);
__init[1] = (((111 as i32)) as u8);
__init[2] = (((154 as i32)) as u8);
__init[3] = (((1 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_wapi_oui01: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((20 as i32)) as u8);
__init[2] = (((114 as i32)) as u8);
__init[3] = (((1 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut ccp_wapi_oui02: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((20 as i32)) as u8);
__init[2] = (((114 as i32)) as u8);
__init[3] = (((2 as i32)) as u8);
__init } };
    pub static beacon_filter_table: [i32; 10] = unsafe { { let mut __init: [i32; 10] = core::mem::zeroed();
__init[0] = (3 as i32);
__init[1] = (12 as i32);
__init[2] = (46 as i32);
__init[3] = (61 as i32);
__init[4] = (199 as i32);
__init[5] = (192 as i32);
__init[6] = (198 as i32);
__init[7] = (216 as i32);
__init[8] = (195 as i32);
__init[9] = (221 as i32);
__init } };
    pub static beacon_filter_extn_table: [i32; 5] = unsafe { { let mut __init: [i32; 5] = core::mem::zeroed();
__init[0] = (36 as i32);
__init[1] = (37 as i32);
__init[2] = (38 as i32);
__init[3] = (106 as i32);
__init[4] = (42 as i32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut osif_ops: osif_cm_ops = unsafe { { let mut __init: osif_cm_ops = core::mem::zeroed();
__init.connect_active_notify_cb = Some(hdd_cm_connect_active_notify);
__init.connect_complete_cb = Some(hdd_cm_connect_complete);
__init.disconnect_complete_cb = Some(hdd_cm_disconnect_complete);
__init.netif_queue_control_cb = Some(hdd_cm_netif_queue_control);
__init.napi_serialize_control_cb = Some(hdd_cm_napi_serialize_control);
__init.save_gtk_cb = Some(hdd_cm_save_gtk);
__init.roam_rt_stats_event_cb = Some(wlan_hdd_cfg80211_roam_events_callback);
__init.set_hlp_data_cb = Some(hdd_cm_set_hlp_data);
__init.vendor_handoff_params_cb = Some(hdd_cm_get_vendor_handoff_params);
__init.send_vdev_keys_cb = Some(hdd_cm_send_vdev_keys);
__init.get_scan_ie_params_cb = Some(hdd_cm_get_scan_ie_params);
__init } };
}
pub use __globals::ccp_wpa_oui00;
pub use __globals::ccp_wpa_oui01;
pub use __globals::ccp_wpa_oui02;
pub use __globals::ccp_wpa_oui03;
pub use __globals::ccp_wpa_oui04;
pub use __globals::ccp_wpa_oui05;
pub use __globals::ccp_wpa_oui06;
pub use __globals::ccp_rsn_oui06;
pub use __globals::ccp_rsn_oui00;
pub use __globals::ccp_rsn_oui01;
pub use __globals::ccp_rsn_oui02;
pub use __globals::ccp_rsn_oui03;
pub use __globals::ccp_rsn_oui04;
pub use __globals::ccp_rsn_oui05;
pub use __globals::ccp_rsn_oui07;
pub use __globals::ccp_rsn_oui08;
pub use __globals::ccp_rsn_oui09;
pub use __globals::ccp_rsn_oui0a;
pub use __globals::ccp_rsn_oui_0e;
pub use __globals::ccp_rsn_oui_0f;
pub use __globals::ccp_rsn_oui_10;
pub use __globals::ccp_rsn_oui_11;
pub use __globals::ccp_rsn_oui_12;
pub use __globals::ccp_rsn_oui_0b;
pub use __globals::ccp_rsn_oui_0c;
pub use __globals::ccp_rsn_oui_0d;
pub use __globals::ccp_rsn_oui_18;
pub use __globals::ccp_rsn_oui_80;
pub use __globals::ccp_rsn_oui_90;
use __globals::ccp_rsn_oui_13;
pub use __globals::ccp_wapi_oui01;
pub use __globals::ccp_wapi_oui02;
use __globals::beacon_filter_table;
use __globals::beacon_filter_extn_table;
pub use __globals::osif_ops;

// source line 273
#[inline(always)]
unsafe extern "C" fn wlan_hdd_sae_copy_ta_addr(mut params: *mut cfg80211_external_auth_params, mut link_info: *mut wlan_hdd_link_info) {
}

// source line 290
#[inline(always)]
unsafe extern "C" fn wlan_hdd_sae_update_mld_addr(mut params: *mut cfg80211_external_auth_params, mut link_info: *mut wlan_hdd_link_info) -> u32 {
    let mut mld_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut mld_roaming_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_end: {
        status = (0 as u32);
        if (!(!((*(link_info)).vdev).is_null())) {
            return (((4 as i32)) as u32);
        }
        vdev = (*(link_info)).vdev;
        wlan_objmgr_vdev_get_ref(vdev, (((5 as i32)) as u32));
        if (!(ucfg_cm_is_sae_auth_addr_conversion_required(vdev))) {
            break '__lbl_end;
        }
        if ucfg_cm_is_vdev_roaming(vdev) {
            mld_roaming_addr = ucfg_cm_roaming_get_peer_mld_addr(vdev);
            if (!(!(mld_roaming_addr).is_null())) {
                status = (((4 as i32)) as u32);
                break '__lbl_end;
            }
            mld_addr = (*(mld_roaming_addr));
        } else {
            status = wlan_vdev_get_bss_peer_mld_mac(vdev, (((&raw mut (mld_addr))) as *mut qdf_mac_addr));
            if (((0 as u32)) != (status)) {
                status = (((4 as i32)) as u32);
                break '__lbl_end;
            }
        }
        qdf_mem_copy((((((&raw mut (*(params)).mld_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (mld_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Sending MLD:%pM to userspace\0".as_ptr()) as *const u8), (((&raw mut (mld_addr).bytes)) as *mut u8));
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((5 as i32)) as u32));
    return status;
    0 as u32
}

// source line 353
unsafe extern "C" fn wlan_hdd_get_keymgmt_for_sae_akm(mut akm: u32) -> u32 {
    if ((akm) == ((((8 as i32)) as u32))) {
        return (((1027080 as i32)) as u32);
    } else {
        if ((akm) == ((((9 as i32)) as u32))) {
            return (((1027081 as i32)) as u32);
        } else {
            if ((akm) == ((((24 as i32)) as u32))) {
                return (((1027096 as i32)) as u32);
            } else {
                if ((akm) == ((((25 as i32)) as u32))) {
                    return (((1027097 as i32)) as u32);
                } else {
                    return (((1027080 as i32)) as u32);
                }
            }
        }
    }
    0 as u32
}

// source line 382
unsafe extern "C" fn wlan_hdd_sae_callback(mut link_info: *mut wlan_hdd_link_info, mut roam_info: *mut csr_roam_info) {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut flags: i32 = 0 as i32;
    let mut sae_info: *mut sir_sae_info = (*(roam_info)).sae_info;
    let mut params: cfg80211_external_auth_params = { let mut __init: cfg80211_external_auth_params = core::mem::zeroed();
__init.action = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_sae_callback\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    if (!(!(sae_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAE info in NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_sae_callback\0".as_ptr()) as *const u8));
        return;
    }
    flags = cds_get_gfp_flags();
    (params).key_mgmt_suite = wlan_hdd_get_keymgmt_for_sae_akm((*(sae_info)).akm);
    (params).action = (0 as u32);
    qdf_ether_addr_copy((((((&raw mut (params).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(sae_info)).peer_mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void));
    wlan_hdd_sae_copy_ta_addr((((&raw mut (params))) as *mut cfg80211_external_auth_params), link_info);
    status = wlan_hdd_sae_update_mld_addr((((&raw mut (params))) as *mut cfg80211_external_auth_params), link_info);
    if (((0 as u32)) != (status)) {
        return;
    }
    qdf_mem_copy((((((&raw mut ((params).ssid).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(sae_info)).ssid).ssId)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((*(sae_info)).ssid).length)) as *const u8)) as u32));
    ((params).ssid).ssid_len = core::ptr::read_unaligned(((&raw mut ((*(sae_info)).ssid).length)) as *const u8);
    cfg80211_external_auth_request((*(adapter)).dev, (((&raw mut (params))) as *mut cfg80211_external_auth_params), ((flags) as u32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"SAE: sent cmd\0".as_ptr()) as *const u8));
}

// source line 434
unsafe extern "C" fn hdd_start_powersave_timer_on_associated(mut link_info: *mut wlan_hdd_link_info) {
    let mut timeout: u32 = 0 as u32;
    let mut auto_bmps_timer_val: u32 = 0 as u32;
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    if (((((*(adapter)).device_mode) != ((0 as u32)))) && ((((*(adapter)).device_mode) != ((((2 as i32)) as u32))))) {
        return;
    }
    ucfg_mlme_get_auto_bmps_timer_value((*(hdd_ctx)).psoc, (((&raw mut (auto_bmps_timer_val))) as *mut u32));
    timeout = (if (((hdd_cm_is_vdev_roaming(link_info)) as i32)) != 0 { (((1000 as i32)) as u32) } else { ((auto_bmps_timer_val).wrapping_mul((((1000 as i32)) as u32))) });
    sme_ps_enable_auto_ps_timer((*(hdd_ctx)).mac_handle, (((*(link_info)).vdev_id) as u32), timeout);
}

// source line 455
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_conn_set_authenticated(mut link_info: *mut wlan_hdd_link_info, mut auth_state: u8) {
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut auth_time: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut time_buffer_size: u32 = 0 as u32;
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Authenticated state Changed from oldState:%d to State:%d\0".as_ptr()) as *const u8), ((((*(sta_ctx)).conn_info).is_authenticated) as i32), ((auth_state) as i32));
    ((*(sta_ctx)).conn_info).is_authenticated = auth_state;
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"hdd_conn_set_authenticated\0".as_ptr()) as *const u8));
    if !(vdev).is_null() {
        ucfg_dp_conn_info_set_peer_authenticate(vdev, auth_state);
        __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_conn_set_authenticated\0".as_ptr()) as *const u8));
    }
    auth_time = (((&raw mut ((*(sta_ctx)).conn_info).auth_time)) as *mut u8);
    time_buffer_size = (((24u64)) as u32);
    if (auth_state) != 0 {
        qdf_get_time_of_the_day_in_hr_min_sec_usec(auth_time, ((time_buffer_size) as i32));
    } else {
        qdf_mem_zero(((auth_time) as *mut core::ffi::c_void), time_buffer_size);
    }
    if (((((auth_state) as i32)) != 0) && ((((((((*(sta_ctx)).conn_info).ptk_installed) as i32)) != 0) || (((((*(sta_ctx)).conn_info).uc_encrypt_type) == ((0 as u32))))))) {
        hdd_start_powersave_timer_on_associated(link_info);
    }
}

// source line 489
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_conn_set_connection_state(mut adapter: *mut hdd_adapter, mut conn_state: u32) {
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
    if ((conn_state) == (((*(hdd_sta_ctx)).conn_info).conn_state)) {
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"connection state changed %d --> %d for dev %s (vdev %d)\0".as_ptr()) as *const u8), ((*(hdd_sta_ctx)).conn_info).conn_state, conn_state, (((&raw mut (*((*(adapter)).dev)).name)) as *mut u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
    ((*(hdd_sta_ctx)).conn_info).conn_state = conn_state;
}

// source line 506
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_conn_get_connected_band(mut link_info: *mut wlan_hdd_link_info) -> u32 {
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut sta_freq: u32 = (0 as u32);
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    if hdd_cm_is_vdev_associated(link_info) {
        sta_freq = ((*(sta_ctx)).conn_info).chan_freq;
    }
    if wlan_reg_is_24ghz_ch_freq(sta_freq) {
        return (((1 as i32)) as u32);
    } else {
        if (((((wlan_reg_is_5ghz_ch_freq(sta_freq)) as i32)) != 0) || ((((wlan_reg_is_6ghz_chan_freq(((sta_freq) as u16))) as i32)) != 0)) {
            return (((2 as i32)) as u32);
        } else {
            return (0 as u32);
        }
    }
    0 as u32
}

// source line 533
#[inline(always)]
unsafe extern "C" fn hdd_conn_get_connected_cipher_algo(mut link_info: *mut wlan_hdd_link_info, mut sta_ctx: *mut hdd_station_ctx, mut pConnectedCipherAlgo: *mut u32) -> bool {
    let mut connected: bool = hdd_cm_is_vdev_associated(link_info);
    if !(pConnectedCipherAlgo).is_null() {
        (*(pConnectedCipherAlgo)) = ((*(sta_ctx)).conn_info).uc_encrypt_type;
    }
    return connected;
}

// source line 547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_sta_connection_in_progress(mut hdd_ctx: *mut hdd_context) -> *mut wlan_hdd_link_info {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut dbgid: u32 = (((1 as i32)) as u32);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is NULL\0".as_ptr()) as *const u8), ((b"hdd_get_sta_connection_in_progress\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    }
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_get_sta_connection_in_progress\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, dbgid); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_get_sta_connection_in_progress\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), dbgid) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            if (((((((0 as u32)) == ((*(adapter)).device_mode))) || ((((((2 as i32)) as u32)) == ((*(adapter)).device_mode))))) || ((((((7 as i32)) as u32)) == ((*(adapter)).device_mode)))) {
                {
                    { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
                        if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_2; }
                        if (!(hdd_cm_is_connecting(link_info))) {
                            continue '__kf_loop_2;
                        }
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev_id %d: Connection is in progress\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
                        hdd_adapter_dev_put_debug(adapter, dbgid);
                        if !(next_adapter).is_null() {
                            hdd_adapter_dev_put_debug(next_adapter, dbgid);
                        }
                        return link_info;
                    }
                }
            }
            hdd_adapter_dev_put_debug(adapter, dbgid);
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
}

// source line 583
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_abort_ongoing_sta_connection(mut hdd_ctx: *mut hdd_context) {
    let mut link_info: *mut wlan_hdd_link_info = hdd_get_sta_connection_in_progress(hdd_ctx);
    if ((!(link_info).is_null()) && ((!(wlan_vdev_mlme_is_mlo_link_switch_in_progress((*(link_info)).vdev))))) {
        wlan_hdd_cm_issue_disconnect(link_info, (((1 as i32)) as u32), ((0 as i32)) != 0);
    }
}

// source line 594
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_abort_ongoing_sta_sae_connection(mut hdd_ctx: *mut hdd_context) {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut key_mgmt: i32 = 0 as i32;
    link_info = hdd_get_sta_connection_in_progress(hdd_ctx);
    if (((!(!(link_info).is_null()))) || ((((wlan_vdev_mlme_is_mlo_link_switch_in_progress((*(link_info)).vdev)) as i32)) != 0)) {
        return;
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*((*(link_info)).adapter)).deflink, (((6 as i32)) as u32), ((b"hdd_abort_ongoing_sta_sae_connection\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return;
    }
    key_mgmt = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_abort_ongoing_sta_sae_connection\0".as_ptr()) as *const u8));
    if ((key_mgmt) < ((0 as i32))) {
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Invalid key_mgmt: %d\0".as_ptr()) as *const u8), key_mgmt);
        return;
    }
    if (((((((((key_mgmt) & ((1024 as i32)))) != 0) || ((((key_mgmt) & ((2048 as i32)))) != 0))) || ((((key_mgmt) & ((134217728 as i32)))) != 0))) || ((((key_mgmt) & ((268435456 as i32)))) != 0)) {
        wlan_hdd_cm_issue_disconnect((*((*(link_info)).adapter)).deflink, (((8 as i32)) as u32), ((0 as i32)) != 0);
    }
}

// source line 627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_first_connected_sta_cli_vdev_id(mut hdd_ctx: *mut hdd_context, mut vdev_id: *mut u32, mut device_mode: u32) -> u32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut dbgid: u32 = (((61 as i32)) as u32);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is NULL\0".as_ptr()) as *const u8), ((b"hdd_get_first_connected_sta_cli_vdev_id\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_get_first_connected_sta_cli_vdev_id\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, dbgid); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_get_first_connected_sta_cli_vdev_id\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), dbgid) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            if (((*(adapter)).device_mode) == (device_mode)) {
                {
                    { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
                        if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_2; }
                        if (!(hdd_cm_is_vdev_connected(link_info))) {
                            continue '__kf_loop_2;
                        }
                        (*(vdev_id)) = (((*(link_info)).vdev_id) as u32);
                        hdd_adapter_dev_put_debug(adapter, dbgid);
                        if !(next_adapter).is_null() {
                            hdd_adapter_dev_put_debug(next_adapter, dbgid);
                        }
                        return (0 as u32);
                    }
                }
            }
            hdd_adapter_dev_put_debug(adapter, dbgid);
        }
    }
    return (((16 as i32)) as u32);
}

// source line 661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_is_any_sta_connected(mut hdd_ctx: *mut hdd_context) -> bool {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u32 = 0 as u32;
    status = hdd_get_first_connected_sta_cli_vdev_id(hdd_ctx, (((&raw mut (vdev_id))) as *mut u32), (0 as u32));
    return ((if (((0 as u32)) != (status)) { (0 as i32) } else { (1 as i32) })) != 0;
}

// source line 672
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_is_any_cli_connected(mut hdd_ctx: *mut hdd_context) -> bool {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u32 = 0 as u32;
    status = hdd_get_first_connected_sta_cli_vdev_id(hdd_ctx, (((&raw mut (vdev_id))) as *mut u32), (((2 as i32)) as u32));
    return ((if (((0 as u32)) != (status)) { (0 as i32) } else { (1 as i32) })) != 0;
}

// source line 683
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_remove_beacon_filter(mut hdd_ctx: *mut hdd_context, mut vdev_id: u8) -> i32 {
    let mut status: u32 = sme_remove_beacon_filter((*(hdd_ctx)).mac_handle, vdev_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d remove bcn filter failed %d\0".as_ptr()) as *const u8), ((b"hdd_remove_beacon_filter\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 697
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_add_beacon_filter(mut hdd_ctx: *mut hdd_context, mut vdev_id: u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ie_map: [u32; 16] = { let mut __init: [u32; 16] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((10 as u64)))) { break '__kf_loop_1; }
            __qdf_set_bit((((*((((&raw const (beacon_filter_table))) as *const i32)).wrapping_offset((i) as isize))) as u32), (((((&raw mut (ie_map))) as *mut u32)) as *mut u64));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_2; }
            __qdf_set_bit((((((*((((&raw const (beacon_filter_extn_table))) as *const i32)).wrapping_offset((i) as isize))).wrapping_add((256 as i32)))) as u32), (((((&raw mut (ie_map))) as *mut u32)) as *mut u64));
        }
    }
    status = sme_add_beacon_filter((*(hdd_ctx)).mac_handle, vdev_id, (((&raw mut (ie_map))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d set bcn filter failed %d\0".as_ptr()) as *const u8), ((b"hdd_add_beacon_filter\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 720
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_copy_ht_caps(mut hdd_ht_cap: *mut ieee80211_ht_cap, mut roam_ht_cap: *mut sDot11fIEHTCaps) {
    let mut i: u32 = 0 as u32;
    let mut temp_ht_cap: u32 = 0 as u32;
    qdf_mem_zero(((hdd_ht_cap) as *mut core::ffi::c_void), (((26u64)) as u32));
    if (sDot11fIEHTCaps::__bf_get_advCodingCap(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).cap_info)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((1 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_supportedChannelWidthSet(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).cap_info)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((2 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_ht_cap = ((((((sDot11fIEHTCaps::__bf_get_mimoPowerSave(((roam_ht_cap) as *const sDot11fIEHTCaps))) as i32)) & ((3 as i32)))) as u32);
    if (temp_ht_cap) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).cap_info)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((((temp_ht_cap) << (((2 as i32)) as u32))) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_greenField(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).cap_info)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((16 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_shortGI20MHz(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).cap_info)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((32 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_shortGI40MHz(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).cap_info)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((64 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_txSTBC(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).cap_info)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((128 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_ht_cap = ((((((sDot11fIEHTCaps::__bf_get_rxSTBC(((roam_ht_cap) as *const sDot11fIEHTCaps))) as i32)) & ((3 as i32)))) as u32);
    if (temp_ht_cap) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).cap_info)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((((temp_ht_cap) << (((8 as i32)) as u32))) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_delayedBA(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).cap_info)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((1024 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_maximalAMSDUsize(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).cap_info)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((2048 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_dsssCckMode40MHz(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).cap_info)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((4096 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_psmp(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).cap_info)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((8192 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_stbcControlFrame(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).cap_info)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((16384 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_lsigTXOPProtection(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).cap_info)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((32768 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_maxRxAMPDUFactor(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).ampdu_params_info)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((3 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_ht_cap = ((((((sDot11fIEHTCaps::__bf_get_mpduDensity(((roam_ht_cap) as *const sDot11fIEHTCaps))) as i32)) & ((7 as i32)))) as u32);
    if (temp_ht_cap) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).ampdu_params_info)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((((temp_ht_cap) << (((2 as i32)) as u32))) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_pco(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).extended_ht_cap_info)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((1 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_ht_cap = ((((((sDot11fIEHTCaps::__bf_get_transitionTime(((roam_ht_cap) as *const sDot11fIEHTCaps))) as i32)) & ((3 as i32)))) as u32);
    if (temp_ht_cap) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).extended_ht_cap_info)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((((temp_ht_cap) << (((1 as i32)) as u32))) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_ht_cap = ((((((sDot11fIEHTCaps::__bf_get_mcsFeedback(((roam_ht_cap) as *const sDot11fIEHTCaps))) as i32)) & ((3 as i32)))) as u32);
    if (temp_ht_cap) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).extended_ht_cap_info)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((((temp_ht_cap) << (((8 as i32)) as u32))) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_txBF(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).tx_BF_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((1 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_rxStaggeredSounding(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).tx_BF_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((2 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_txStaggeredSounding(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).tx_BF_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((4 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_rxZLF(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).tx_BF_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((8 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_txZLF(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).tx_BF_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((16 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_implicitTxBF(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).tx_BF_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((32 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_ht_cap = ((((((sDot11fIEHTCaps::__bf_get_calibration(((roam_ht_cap) as *const sDot11fIEHTCaps))) as i32)) & ((3 as i32)))) as u32);
    if (temp_ht_cap) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).tx_BF_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((temp_ht_cap) << (((6 as i32)) as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_explicitCSITxBF(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).tx_BF_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((256 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_explicitUncompressedSteeringMatrix(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).tx_BF_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((512 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_ht_cap = ((((((sDot11fIEHTCaps::__bf_get_explicitBFCSIFeedback(((roam_ht_cap) as *const sDot11fIEHTCaps))) as i32)) & ((7 as i32)))) as u32);
    if (temp_ht_cap) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).tx_BF_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((temp_ht_cap) << (((10 as i32)) as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_ht_cap = ((((((sDot11fIEHTCaps::__bf_get_explicitUncompressedSteeringMatrixFeedback(((roam_ht_cap) as *const sDot11fIEHTCaps))) as i32)) & ((7 as i32)))) as u32);
    if (temp_ht_cap) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).tx_BF_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((temp_ht_cap) << (((13 as i32)) as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_ht_cap = ((((((sDot11fIEHTCaps::__bf_get_explicitCompressedSteeringMatrixFeedback(((roam_ht_cap) as *const sDot11fIEHTCaps))) as i32)) & ((7 as i32)))) as u32);
    if (temp_ht_cap) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).tx_BF_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((temp_ht_cap) << (((16 as i32)) as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_ht_cap = ((((((sDot11fIEHTCaps::__bf_get_csiNumBFAntennae(((roam_ht_cap) as *const sDot11fIEHTCaps))) as i32)) & ((6 as i32)))) as u32);
    if (temp_ht_cap) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).tx_BF_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((temp_ht_cap) << (((18 as i32)) as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_ht_cap = ((((((sDot11fIEHTCaps::__bf_get_uncompressedSteeringMatrixBFAntennae(((roam_ht_cap) as *const sDot11fIEHTCaps))) as i32)) & ((6 as i32)))) as u32);
    if (temp_ht_cap) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).tx_BF_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((temp_ht_cap) << (((20 as i32)) as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_ht_cap = ((((((sDot11fIEHTCaps::__bf_get_compressedSteeringMatrixBFAntennae(((roam_ht_cap) as *const sDot11fIEHTCaps))) as i32)) & ((6 as i32)))) as u32);
    if (temp_ht_cap) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).tx_BF_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((temp_ht_cap) << (((22 as i32)) as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_antennaSelection(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).antenna_selection_info)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((1 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_explicitCSIFeedbackTx(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).antenna_selection_info)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((2 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_antennaIndicesFeedbackTx(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).antenna_selection_info)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((4 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_explicitCSIFeedback(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).antenna_selection_info)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((8 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_antennaIndicesFeedback(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).antenna_selection_info)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((16 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_rxAS(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).antenna_selection_info)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((32 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTCaps::__bf_get_txSoundingPPDUs(((roam_ht_cap) as *const sDot11fIEHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_cap)).antenna_selection_info)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((64 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((((10 as i32)) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(((&raw mut (*(hdd_ht_cap)).mcs)) as *mut ieee80211_mcs_info)).rx_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(roam_ht_cap)).supportedMCSSet)) as *mut u8)).wrapping_offset((i) as isize));
        }
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdd_ht_cap)).mcs)) as *mut ieee80211_mcs_info)).rx_highest)) as *mut u16, (((((((((((*((((&raw mut (*(roam_ht_cap)).supportedMCSSet)) as *mut u8)).wrapping_offset(((11 as i32)) as isize))) as i16)) as i32)) << (((8 as i32)) as u32))) | ((((((*((((&raw mut (*(roam_ht_cap)).supportedMCSSet)) as *mut u8)).wrapping_offset(((10 as i32)) as isize))) as i16)) as i32)))) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdd_ht_cap)).mcs)) as *mut ieee80211_mcs_info)).tx_params)) as *mut u8, (*((((&raw mut (*(roam_ht_cap)).supportedMCSSet)) as *mut u8)).wrapping_offset(((12 as i32)) as isize)));
}

// source line 905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_copy_vht_caps(mut hdd_vht_cap: *mut ieee80211_vht_cap, mut roam_vht_cap: *mut sDot11fIEVHTCaps) {
    let mut temp_vht_cap: u32 = 0 as u32;
    qdf_mem_zero(((hdd_vht_cap) as *mut core::ffi::c_void), (((12u64)) as u32));
    temp_vht_cap = ((((((sDot11fIEVHTCaps::__bf_get_maxMPDULen(((roam_vht_cap) as *const sDot11fIEVHTCaps))) as i32)) & ((3 as i32)))) as u32);
    { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (temp_vht_cap)); core::ptr::write_unaligned(__up, __nv); __nv };
    temp_vht_cap = ((((((sDot11fIEVHTCaps::__bf_get_supportedChannelWidthSet(((roam_vht_cap) as *const sDot11fIEVHTCaps))) as i32)) & ((3 as i32)))) as u32);
    if (temp_vht_cap) != 0 {
        if (((((sDot11fIEVHTCaps::__bf_get_supportedChannelWidthSet(((roam_vht_cap) as *const sDot11fIEVHTCaps))) as i32)) & ((1 as i32)))) != 0 {
            { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((temp_vht_cap) << (((4 as i32)) as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
        }
        if (((((sDot11fIEVHTCaps::__bf_get_supportedChannelWidthSet(((roam_vht_cap) as *const sDot11fIEVHTCaps))) as i32)) & ((2 as i32)))) != 0 {
            { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((temp_vht_cap) << (((8 as i32)) as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
        }
    }
    if (sDot11fIEVHTCaps::__bf_get_ldpcCodingCap(((roam_vht_cap) as *const sDot11fIEVHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((16 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEVHTCaps::__bf_get_shortGI80MHz(((roam_vht_cap) as *const sDot11fIEVHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((32 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEVHTCaps::__bf_get_shortGI160and80plus80MHz(((roam_vht_cap) as *const sDot11fIEVHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((64 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEVHTCaps::__bf_get_txSTBC(((roam_vht_cap) as *const sDot11fIEVHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((128 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_vht_cap = ((((((sDot11fIEVHTCaps::__bf_get_rxSTBC(((roam_vht_cap) as *const sDot11fIEVHTCaps))) as i32)) & ((7 as i32)))) as u32);
    if (temp_vht_cap) != 0 {
        { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((temp_vht_cap) << (((8 as i32)) as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEVHTCaps::__bf_get_suBeamFormerCap(((roam_vht_cap) as *const sDot11fIEVHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((2048 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEVHTCaps::__bf_get_suBeamformeeCap(((roam_vht_cap) as *const sDot11fIEVHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((4096 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_vht_cap = ((((((sDot11fIEVHTCaps::__bf_get_csnofBeamformerAntSup(((roam_vht_cap) as *const sDot11fIEVHTCaps))) as i32)) & ((7 as i32)))) as u32);
    if (temp_vht_cap) != 0 {
        { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((temp_vht_cap) << (((13 as i32)) as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_vht_cap = ((((((sDot11fIEVHTCaps::__bf_get_numSoundingDim(((roam_vht_cap) as *const sDot11fIEVHTCaps))) as i32)) & ((7 as i32)))) as u32);
    if (temp_vht_cap) != 0 {
        { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((temp_vht_cap) << (((16 as i32)) as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEVHTCaps::__bf_get_muBeamformerCap(((roam_vht_cap) as *const sDot11fIEVHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((524288 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEVHTCaps::__bf_get_muBeamformeeCap(((roam_vht_cap) as *const sDot11fIEVHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((1048576 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEVHTCaps::__bf_get_vhtTXOPPS(((roam_vht_cap) as *const sDot11fIEVHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((2097152 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEVHTCaps::__bf_get_htcVHTCap(((roam_vht_cap) as *const sDot11fIEVHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((4194304 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_vht_cap = ((((((sDot11fIEVHTCaps::__bf_get_maxAMPDULenExp(((roam_vht_cap) as *const sDot11fIEVHTCaps))) as i32)) & ((7 as i32)))) as u32);
    if (temp_vht_cap) != 0 {
        { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((temp_vht_cap) << (((23 as i32)) as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_vht_cap = ((((((sDot11fIEVHTCaps::__bf_get_vhtLinkAdaptCap(((roam_vht_cap) as *const sDot11fIEVHTCaps))) as i32)) & ((3 as i32)))) as u32);
    if (temp_vht_cap) != 0 {
        { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((temp_vht_cap) << (((26 as i32)) as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEVHTCaps::__bf_get_rxAntPattern(((roam_vht_cap) as *const sDot11fIEVHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((268435456 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEVHTCaps::__bf_get_txAntPattern(((roam_vht_cap) as *const sDot11fIEVHTCaps))) != 0 {
        { let __up = ((&raw mut (*(hdd_vht_cap)).vht_cap_info)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((536870912 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdd_vht_cap)).supp_mcs)) as *mut ieee80211_vht_mcs_info)).rx_mcs_map)) as *mut u16, (*(roam_vht_cap)).rxMCSMap);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdd_vht_cap)).supp_mcs)) as *mut ieee80211_vht_mcs_info)).rx_highest)) as *mut u16, sDot11fIEVHTCaps::__bf_get_rxHighSupDataRate(((roam_vht_cap) as *const sDot11fIEVHTCaps)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdd_vht_cap)).supp_mcs)) as *mut ieee80211_vht_mcs_info)).tx_mcs_map)) as *mut u16, (*(roam_vht_cap)).txMCSMap);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(hdd_vht_cap)).supp_mcs)) as *mut ieee80211_vht_mcs_info)).tx_highest)) as *mut u16, sDot11fIEVHTCaps::__bf_get_txSupDataRate(((roam_vht_cap) as *const sDot11fIEVHTCaps)));
}

// source line 1009
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_copy_ht_operation(mut hdd_sta_ctx: *mut hdd_station_ctx, mut ht_ops: *mut sDot11fIEHTInfo) {
    let mut hdd_ht_ops: *mut ieee80211_ht_operation = (((&raw mut ((*(hdd_sta_ctx)).conn_info).ht_operation)) as *mut ieee80211_ht_operation);
    let mut i: u32 = 0 as u32;
    let mut temp_ht_ops: u32 = 0 as u32;
    qdf_mem_zero(((hdd_ht_ops) as *mut core::ffi::c_void), (((22u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(hdd_ht_ops)).primary_chan)) as *mut u8, (*(ht_ops)).primaryChannel);
    temp_ht_ops = ((((((sDot11fIEHTInfo::__bf_get_secondaryChannelOffset(((ht_ops) as *const sDot11fIEHTInfo))) as i32)) & ((3 as i32)))) as u32);
    if (temp_ht_ops) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_ops)).ht_param)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((temp_ht_ops) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    } else {
        core::ptr::write_unaligned(((&raw mut (*(hdd_ht_ops)).ht_param)) as *mut u8, (0 as u8));
    }
    if (sDot11fIEHTInfo::__bf_get_recommendedTxWidthSet(((ht_ops) as *const sDot11fIEHTInfo))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_ops)).ht_param)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((4 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTInfo::__bf_get_rifsMode(((ht_ops) as *const sDot11fIEHTInfo))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_ops)).ht_param)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((8 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTInfo::__bf_get_controlledAccessOnly(((ht_ops) as *const sDot11fIEHTInfo))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_ops)).ht_param)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((16 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_ht_ops = ((((((sDot11fIEHTInfo::__bf_get_serviceIntervalGranularity(((ht_ops) as *const sDot11fIEHTInfo))) as i32)) & ((7 as i32)))) as u32);
    if (temp_ht_ops) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_ops)).ht_param)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((((temp_ht_ops) << (((5 as i32)) as u32))) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_ht_ops = ((((((sDot11fIEHTInfo::__bf_get_opMode(((ht_ops) as *const sDot11fIEHTInfo))) as i32)) & ((3 as i32)))) as u32);
    match ((temp_ht_ops) as i128) {
        1 => '__kf_sw_1: {
            { let __up = ((&raw mut (*(hdd_ht_ops)).operation_mode)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((1 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __up = ((&raw mut (*(hdd_ht_ops)).operation_mode)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((2 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            { let __up = ((&raw mut (*(hdd_ht_ops)).operation_mode)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((3 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { let __up = ((&raw mut (*(hdd_ht_ops)).operation_mode)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((0 as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
        },
    }
    if (sDot11fIEHTInfo::__bf_get_nonGFDevicesPresent(((ht_ops) as *const sDot11fIEHTInfo))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_ops)).operation_mode)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((4 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTInfo::__bf_get_transmitBurstLimit(((ht_ops) as *const sDot11fIEHTInfo))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_ops)).operation_mode)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((8 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTInfo::__bf_get_obssNonHTStaPresent(((ht_ops) as *const sDot11fIEHTInfo))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_ops)).operation_mode)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((16 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTInfo::__bf_get_chan_center_freq_seg2(((ht_ops) as *const sDot11fIEHTInfo))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_ops)).operation_mode)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((((((sDot11fIEHTInfo::__bf_get_chan_center_freq_seg2(((ht_ops) as *const sDot11fIEHTInfo))) as i32)) << (((5 as i32)) as u32))) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    temp_ht_ops = ((((((sDot11fIEHTInfo::__bf_get_basicSTBCMCS(((ht_ops) as *const sDot11fIEHTInfo))) as i32)) & ((127 as i32)))) as u32);
    if (temp_ht_ops) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_ops)).stbc_param)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((temp_ht_ops) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTInfo::__bf_get_dualCTSProtection(((ht_ops) as *const sDot11fIEHTInfo))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_ops)).stbc_param)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((128 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTInfo::__bf_get_secondaryBeacon(((ht_ops) as *const sDot11fIEHTInfo))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_ops)).stbc_param)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((256 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTInfo::__bf_get_lsigTXOPProtectionFullSupport(((ht_ops) as *const sDot11fIEHTInfo))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_ops)).stbc_param)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((512 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTInfo::__bf_get_pcoActive(((ht_ops) as *const sDot11fIEHTInfo))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_ops)).stbc_param)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((1024 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEHTInfo::__bf_get_pcoPhase(((ht_ops) as *const sDot11fIEHTInfo))) != 0 {
        { let __up = ((&raw mut (*(hdd_ht_ops)).stbc_param)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((2048 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((((16 as i32)) as u32)))) { break '__kf_loop_2; }
            (*((((&raw mut (*(hdd_ht_ops)).basic_set)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(ht_ops)).basicMCSSet)) as *mut u8)).wrapping_offset((i) as isize));
        }
    }
}

// source line 1101
unsafe extern "C" fn hdd_copy_vht_center_freq(mut ieee_ops: *mut ieee80211_vht_operation, mut roam_ops: *mut sDot11fIEVHTOperation) {
    core::ptr::write_unaligned(((&raw mut (*(ieee_ops)).center_freq_seg0_idx)) as *mut u8, (*(roam_ops)).chan_center_freq_seg0);
    core::ptr::write_unaligned(((&raw mut (*(ieee_ops)).center_freq_seg1_idx)) as *mut u8, (*(roam_ops)).chan_center_freq_seg1);
}

// source line 1116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_copy_vht_operation(mut hdd_sta_ctx: *mut hdd_station_ctx, mut vht_ops: *mut sDot11fIEVHTOperation) {
    let mut hdd_vht_ops: *mut ieee80211_vht_operation = (((&raw mut ((*(hdd_sta_ctx)).conn_info).vht_operation)) as *mut ieee80211_vht_operation);
    qdf_mem_zero(((hdd_vht_ops) as *mut core::ffi::c_void), (((5u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(hdd_vht_ops)).chan_width)) as *mut u8, (*(vht_ops)).chanWidth);
    hdd_copy_vht_center_freq(hdd_vht_ops, vht_ops);
    core::ptr::write_unaligned(((&raw mut (*(hdd_vht_ops)).basic_mcs_set)) as *mut u16, (*(vht_ops)).basicMCSSet);
}

// source line 1131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_copy_eht_operation(mut hdd_sta_ctx: *mut hdd_station_ctx, mut eht_ops: *mut sDot11fIEeht_op) {
    let mut hdd_eht_ops: *mut ieee80211_eht_operation = (((&raw mut ((*(hdd_sta_ctx)).conn_info).eht_operation)) as *mut ieee80211_eht_operation);
    let mut mcs_param: ieee80211_eht_mcs_nss_supp_20mhz_only = core::mem::zeroed::<ieee80211_eht_mcs_nss_supp_20mhz_only>();
    let mut filled: u32 = (0 as u32);
    let mut len: u32 = (0 as u32);
    qdf_mem_zero(((hdd_eht_ops) as *mut core::ffi::c_void), (((5u64)) as u32));
    if (!((sDot11fIEeht_op::__bf_get_eht_op_information_present(((eht_ops) as *const sDot11fIEeht_op))) != 0)) {
        return;
    }
    { let __old = len; let __nv = __old.wrapping_add((((3 as i32)) as u32)); len = __nv; __nv };
    { let __up = ((&raw mut (*(hdd_eht_ops)).params)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((1 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    if (sDot11fIEeht_op::__bf_get_eht_default_pe_duration(((eht_ops) as *const sDot11fIEeht_op))) != 0 {
        { let __up = ((&raw mut (*(hdd_eht_ops)).params)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((4 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEeht_op::__bf_get_group_addr_bu_indication_limit(((eht_ops) as *const sDot11fIEeht_op))) != 0 {
        { let __up = ((&raw mut (*(hdd_eht_ops)).params)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((8 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if (sDot11fIEeht_op::__bf_get_group_addr_bu_indication_exponent(((eht_ops) as *const sDot11fIEeht_op))) != 0 {
        { let __up = ((&raw mut (*(hdd_eht_ops)).params)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((48 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    (mcs_param).rx_tx_mcs7_max_nss = ((((sDot11fIEeht_op::__bf_get_basic_rx_max_nss_for_mcs_0_to_7(((eht_ops) as *const sDot11fIEeht_op))) as i32)) as u8);
    { let __lp = ((&raw mut (mcs_param).rx_tx_mcs7_max_nss)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_op::__bf_get_basic_tx_max_nss_for_mcs_0_to_7(((eht_ops) as *const sDot11fIEeht_op))) as i32)) << (((4 as i32)) as u32))) as u8))); *__lp = __nv; __nv };
    (mcs_param).rx_tx_mcs9_max_nss = ((((((sDot11fIEeht_op::__bf_get_basic_rx_max_nss_for_mcs_8_and_9(((eht_ops) as *const sDot11fIEeht_op))) as i32)) << (((8 as i32)) as u32))) as u8);
    { let __lp = ((&raw mut (mcs_param).rx_tx_mcs9_max_nss)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_op::__bf_get_basic_tx_max_nss_for_mcs_8_and_9(((eht_ops) as *const sDot11fIEeht_op))) as i32)) << (((12 as i32)) as u32))) as u8))); *__lp = __nv; __nv };
    (mcs_param).rx_tx_mcs11_max_nss = ((((((sDot11fIEeht_op::__bf_get_basic_rx_max_nss_for_mcs_10_and_11(((eht_ops) as *const sDot11fIEeht_op))) as i32)) << (((16 as i32)) as u32))) as u8);
    { let __lp = ((&raw mut (mcs_param).rx_tx_mcs11_max_nss)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_op::__bf_get_basic_tx_max_nss_for_mcs_10_and_11(((eht_ops) as *const sDot11fIEeht_op))) as i32)) << (((20 as i32)) as u32))) as u8))); *__lp = __nv; __nv };
    (mcs_param).rx_tx_mcs13_max_nss = ((((((sDot11fIEeht_op::__bf_get_basic_rx_max_nss_for_mcs_12_and_13(((eht_ops) as *const sDot11fIEeht_op))) as i32)) << (((24 as i32)) as u32))) as u8);
    { let __lp = ((&raw mut (mcs_param).rx_tx_mcs13_max_nss)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_op::__bf_get_basic_tx_max_nss_for_mcs_12_and_13(((eht_ops) as *const sDot11fIEeht_op))) as i32)) << (((28 as i32)) as u32))) as u8))); *__lp = __nv; __nv };
    core::ptr::write_unaligned(((&raw mut (*(hdd_eht_ops)).basic_mcs_nss)) as *mut ieee80211_eht_mcs_nss_supp_20mhz_only, mcs_param);
    (*((((&raw mut (*(hdd_eht_ops)).optional)) as *mut u8)).wrapping_offset(({ let __old = filled; let __nv = (__old).wrapping_add(1); filled = __nv; __old }) as isize)) = sDot11fIEeht_op::__bf_get_channel_width(((eht_ops) as *const sDot11fIEeht_op));
    (*((((&raw mut (*(hdd_eht_ops)).optional)) as *mut u8)).wrapping_offset(({ let __old = filled; let __nv = (__old).wrapping_add(1); filled = __nv; __old }) as isize)) = (*(eht_ops)).ccfs0;
    (*((((&raw mut (*(hdd_eht_ops)).optional)) as *mut u8)).wrapping_offset(({ let __old = filled; let __nv = (__old).wrapping_add(1); filled = __nv; __old }) as isize)) = (*(eht_ops)).ccfs1;
    if (sDot11fIEeht_op::__bf_get_disabled_sub_chan_bitmap_present(((eht_ops) as *const sDot11fIEeht_op))) != 0 {
        { let __up = ((&raw mut (*(hdd_eht_ops)).params)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((2 as i32)) as u8))); core::ptr::write_unaligned(__up, __nv); __nv };
        { let __old = len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); len = __nv; __nv };
        (*((((&raw mut (*(hdd_eht_ops)).optional)) as *mut u8)).wrapping_offset(({ let __old = filled; let __nv = (__old).wrapping_add(1); filled = __nv; __old }) as isize)) = (*((((((((&raw mut (*(eht_ops)).disabled_sub_chan_bitmap)) as *mut [u8; 2])).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (*(hdd_eht_ops)).optional)) as *mut u8)).wrapping_offset(({ let __old = filled; let __nv = (__old).wrapping_add(1); filled = __nv; __old }) as isize)) = (*((((((((&raw mut (*(eht_ops)).disabled_sub_chan_bitmap)) as *mut [u8; 2])).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
    }
    ((*(hdd_sta_ctx)).conn_info).eht_oper_len = (((((5u64)).wrapping_add(((len) as u64)))) as u32);
}

// source line 1296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_copy_he_operation(mut hdd_sta_ctx: *mut hdd_station_ctx, mut he_operation: *mut sDot11fIEhe_op) {
    let mut hdd_he_operation: *mut ieee80211_he_operation = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_he_operation);
    let mut he_oper_params: u32 = (0 as u32);
    let mut len: u32 = (0 as u32);
    let mut filled: u32 = (0 as u32);
    let mut he_oper_6g_params: u8 = (0 as u8);
    let mut he_oper_len: u32 = 0 as u32;
    if (!(((*(he_operation)).present) != 0)) {
        return;
    }
    if (sDot11fIEhe_op::__bf_get_vht_oper_present(((he_operation) as *const sDot11fIEhe_op))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add((((3 as i32)) as u32)); len = __nv; __nv };
    }
    if (sDot11fIEhe_op::__bf_get_co_located_bss(((he_operation) as *const sDot11fIEhe_op))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); len = __nv; __nv };
    }
    if (sDot11fIEhe_op::__bf_get_oper_info_6g_present(((he_operation) as *const sDot11fIEhe_op))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add((((5 as i32)) as u32)); len = __nv; __nv };
    }
    he_oper_len = (((((6u64)).wrapping_add(((len) as u64)))) as u32);
    hdd_he_operation = ((__qdf_mem_malloc(((he_oper_len) as u64), ((b"hdd_copy_he_operation\0".as_ptr()) as *const u8), (((1316 as i32)) as u32))) as *mut ieee80211_he_operation);
    if (!(!(hdd_he_operation).is_null())) {
        return;
    }
    { let __old = he_oper_params; let __nv = (__old | (((((sDot11fIEhe_op::__bf_get_default_pe(((he_operation) as *const sDot11fIEhe_op))) as i32)) as u32))); he_oper_params = __nv; __nv };
    { let __old = he_oper_params; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_twt_required(((he_operation) as *const sDot11fIEhe_op))) as i32)) << (((3 as i32)) as u32))) as u32))); he_oper_params = __nv; __nv };
    { let __old = he_oper_params; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_txop_rts_threshold(((he_operation) as *const sDot11fIEhe_op))) as i32)) << (((4 as i32)) as u32))) as u32))); he_oper_params = __nv; __nv };
    { let __old = he_oper_params; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_vht_oper_present(((he_operation) as *const sDot11fIEhe_op))) as i32)) << (((14 as i32)) as u32))) as u32))); he_oper_params = __nv; __nv };
    { let __old = he_oper_params; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_co_located_bss(((he_operation) as *const sDot11fIEhe_op))) as i32)) << (((15 as i32)) as u32))) as u32))); he_oper_params = __nv; __nv };
    { let __old = he_oper_params; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_er_su_disable(((he_operation) as *const sDot11fIEhe_op))) as i32)) << (((16 as i32)) as u32))) as u32))); he_oper_params = __nv; __nv };
    { let __old = he_oper_params; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_oper_info_6g_present(((he_operation) as *const sDot11fIEhe_op))) as i32)) << (((17 as i32)) as u32))) as u32))); he_oper_params = __nv; __nv };
    { let __old = he_oper_params; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_reserved2(((he_operation) as *const sDot11fIEhe_op))) as i32)) << (((18 as i32)) as u32))) as u32))); he_oper_params = __nv; __nv };
    { let __old = he_oper_params; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_bss_color(((he_operation) as *const sDot11fIEhe_op))) as i32)) << (((24 as i32)) as u32))) as u32))); he_oper_params = __nv; __nv };
    { let __old = he_oper_params; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_partial_bss_col(((he_operation) as *const sDot11fIEhe_op))) as i32)) << (((30 as i32)) as u32))) as u32))); he_oper_params = __nv; __nv };
    { let __old = he_oper_params; let __nv = (__old | (((((((sDot11fIEhe_op::__bf_get_bss_col_disabled(((he_operation) as *const sDot11fIEhe_op))) as i32)) << (((31 as i32)) as u32))) as u32))); he_oper_params = __nv; __nv };
    core::ptr::write_unaligned(((&raw mut (*(hdd_he_operation)).he_oper_params)) as *mut u32, he_oper_params);
    qdf_mem_copy((((((&raw mut (*(hdd_he_operation)).he_mcs_nss_set)) as *mut u16)) as *mut core::ffi::c_void), (((((&raw mut (*(he_operation)).basic_mcs_nss)) as *mut u8)) as *const core::ffi::c_void), (((2u64)) as u32));
    if (sDot11fIEhe_op::__bf_get_vht_oper_present(((he_operation) as *const sDot11fIEhe_op))) != 0 {
        (*((((&raw mut (*(hdd_he_operation)).optional)) as *mut u8)).wrapping_offset(({ let __old = filled; let __nv = (__old).wrapping_add(1); filled = __nv; __old }) as isize)) = (((*(he_operation)).vht_oper).info).chan_width;
        (*((((&raw mut (*(hdd_he_operation)).optional)) as *mut u8)).wrapping_offset(({ let __old = filled; let __nv = (__old).wrapping_add(1); filled = __nv; __old }) as isize)) = (((*(he_operation)).vht_oper).info).center_freq_seg0;
        (*((((&raw mut (*(hdd_he_operation)).optional)) as *mut u8)).wrapping_offset(({ let __old = filled; let __nv = (__old).wrapping_add(1); filled = __nv; __old }) as isize)) = (((*(he_operation)).vht_oper).info).center_freq_seg1;
    }
    if (sDot11fIEhe_op::__bf_get_co_located_bss(((he_operation) as *const sDot11fIEhe_op))) != 0 {
        (*((((&raw mut (*(hdd_he_operation)).optional)) as *mut u8)).wrapping_offset(({ let __old = filled; let __nv = (__old).wrapping_add(1); filled = __nv; __old }) as isize)) = (((*(he_operation)).maxbssid_ind).info).data;
    }
    if (sDot11fIEhe_op::__bf_get_oper_info_6g_present(((he_operation) as *const sDot11fIEhe_op))) != 0 {
        (*((((&raw mut (*(hdd_he_operation)).optional)) as *mut u8)).wrapping_offset(({ let __old = filled; let __nv = (__old).wrapping_add(1); filled = __nv; __old }) as isize)) = (((*(he_operation)).oper_info_6g).info).primary_ch;
        { let __old = he_oper_6g_params; let __nv = (__old | (((((__anon_rec_18587cfda5e3::__bf_get_ch_width((((&raw mut ((*(he_operation)).oper_info_6g).info)) as *const __anon_rec_18587cfda5e3))) as i32)) as u8))); he_oper_6g_params = __nv; __nv };
        { let __old = he_oper_6g_params; let __nv = (__old | (((((((__anon_rec_18587cfda5e3::__bf_get_dup_bcon((((&raw mut ((*(he_operation)).oper_info_6g).info)) as *const __anon_rec_18587cfda5e3))) as i32)) << (((2 as i32)) as u32))) as u8))); he_oper_6g_params = __nv; __nv };
        { let __old = he_oper_6g_params; let __nv = (__old | (((((((__anon_rec_18587cfda5e3::__bf_get_reserved((((&raw mut ((*(he_operation)).oper_info_6g).info)) as *const __anon_rec_18587cfda5e3))) as i32)) << (((3 as i32)) as u32))) as u8))); he_oper_6g_params = __nv; __nv };
        (*((((&raw mut (*(hdd_he_operation)).optional)) as *mut u8)).wrapping_offset(({ let __old = filled; let __nv = (__old).wrapping_add(1); filled = __nv; __old }) as isize)) = he_oper_6g_params;
        (*((((&raw mut (*(hdd_he_operation)).optional)) as *mut u8)).wrapping_offset(({ let __old = filled; let __nv = (__old).wrapping_add(1); filled = __nv; __old }) as isize)) = (((*(he_operation)).oper_info_6g).info).center_freq_seg0;
        (*((((&raw mut (*(hdd_he_operation)).optional)) as *mut u8)).wrapping_offset(({ let __old = filled; let __nv = (__old).wrapping_add(1); filled = __nv; __old }) as isize)) = (((*(he_operation)).oper_info_6g).info).center_freq_seg1;
        (*((((&raw mut (*(hdd_he_operation)).optional)) as *mut u8)).wrapping_offset((filled) as isize)) = (((*(he_operation)).oper_info_6g).info).min_rate;
    }
    if !(((*(hdd_sta_ctx)).cache_conn_info).he_operation).is_null() {
        __qdf_mem_free(((((*(hdd_sta_ctx)).cache_conn_info).he_operation) as *mut core::ffi::c_void));
        ((*(hdd_sta_ctx)).cache_conn_info).he_operation = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_he_operation);
    }
    ((*(hdd_sta_ctx)).cache_conn_info).he_oper_len = he_oper_len;
    ((*(hdd_sta_ctx)).cache_conn_info).he_operation = hdd_he_operation;
}

// source line 1395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_is_roam_sync_in_progress(mut hdd_ctx: *mut hdd_context, mut vdev_id: u8) -> bool {
    return wlan_cm_is_roam_sync_in_progress((*(hdd_ctx)).psoc, vdev_id);
}

// source line 1400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_conn_remove_connect_info(mut sta_ctx: *mut hdd_station_ctx) {
    qdf_mem_zero((((((&raw mut ((*(sta_ctx)).conn_info).bssid)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_zero((((((((((&raw mut ((*(sta_ctx)).conn_info).peer_macaddr)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
    hdd_cm_clear_conn_info_mld_addr(sta_ctx);
    ((*(sta_ctx)).conn_info).auth_type = (((1 as i32)) as u32);
    ((*(sta_ctx)).conn_info).uc_encrypt_type = (0 as u32);
    ((*(sta_ctx)).conn_info).proxy_arp_service = (0 as u8);
    qdf_mem_zero((((((&raw mut ((*(sta_ctx)).conn_info).ssid)) as *mut tagCsrSSIDInfo)) as *mut core::ffi::c_void), (((40u64)) as u32));
    ((*(sta_ctx)).conn_info).gtk_installed = ((0 as i32)) != 0;
    ((*(sta_ctx)).conn_info).ptk_installed = ((0 as i32)) != 0;
}

// source line 1426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_clear_roam_profile_ie(mut adapter: *mut hdd_adapter) {
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    ((*(adapter)).wapi_info).wapi_auth_mode = (0 as u8);
    ((*(adapter)).wapi_info).wapi_mode = ((0 as i32)) != 0;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 1439
#[inline(always)]
unsafe extern "C" fn hdd_set_unpause_queue(mut soc: *mut core::ffi::c_void, mut vdev_id: u8) {
    cdp_fc_vdev_unpause(((soc) as *mut cdp_soc_t), vdev_id, (((2 as i32)) as u32), (0 as u32));
}

// source line 1480
#[inline(always)]
unsafe extern "C" fn hdd_config_wds_repeater_mode(mut link_info: *mut wlan_hdd_link_info, mut peer_addr: *mut u8) {
}

// source line 1486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_change_peer_state(mut link_info: *mut wlan_hdd_link_info, mut peer_mac: *mut u8, mut sta_state: u32) -> u32 {
    let mut err: u32 = 0 as u32;
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"hdd_change_peer_state\0".as_ptr()) as *const u8));
    err = cdp_peer_state_update(((soc) as *mut cdp_soc_t), peer_mac, sta_state);
    if ((err) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer state update failed\0".as_ptr()) as *const u8), ((b"hdd_change_peer_state\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    if hdd_is_roam_sync_in_progress(hdd_ctx, (*(link_info)).vdev_id) {
        if (((((*(adapter)).device_mode) == ((0 as u32)))) && (((wlan_mlme_get_wds_mode((*(hdd_ctx)).psoc)) == ((((1 as i32)) as u32))))) {
            hdd_config_wds_repeater_mode(link_info, peer_mac);
        }
        hdd_son_deliver_peer_authorize_event(link_info, peer_mac);
        return (0 as u32);
    }
    if ((sta_state) == ((((3 as i32)) as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Reset scan reject params\0".as_ptr()) as *const u8));
        hdd_init_scan_reject_params(hdd_ctx);
        err = sme_set_peer_authorized(peer_mac, (((*(link_info)).vdev_id) as u32));
        if ((err) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set the peer state to authorized\0".as_ptr()) as *const u8), ((b"hdd_change_peer_state\0".as_ptr()) as *const u8));
            return (((5 as i32)) as u32);
        }
        if (((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32))))) {
            hdd_set_unpause_queue(soc, (*(link_info)).vdev_id);
        }
        if (((((*(adapter)).device_mode) == ((0 as u32)))) && (((wlan_mlme_get_wds_mode((*(hdd_ctx)).psoc)) == ((((1 as i32)) as u32))))) {
            hdd_config_wds_repeater_mode(link_info, peer_mac);
        }
        hdd_son_deliver_peer_authorize_event(link_info, peer_mac);
    }
    return (0 as u32);
}

// source line 1537
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_dp_vdev_flags(mut cbk_data: *mut core::ffi::c_void, mut vdev_id: u8, mut vdev_param: u32, mut is_link_up: bool) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"hdd_update_dp_vdev_flags\0".as_ptr()) as *const u8));
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut psoc: *mut *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut wlan_objmgr_psoc);
    let mut val: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    if (!(!(cbk_data).is_null())) {
        return status;
    }
    psoc = ((cbk_data) as *mut *mut wlan_objmgr_psoc);
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_update_dp_vdev_flags\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (!((*(hdd_ctx)).tdls_nap_active)) {
        return status;
    }
    if ((((vdev_id) as i32)) == ((255 as i32))) {
        status = (((16 as i32)) as u32);
        return status;
    }
    (val).cdp_vdev_param_tdls_flags = is_link_up;
    cdp_txrx_set_vdev_param(((soc) as *mut cdp_soc_t), vdev_id, vdev_param, val);
    return status;
}

// source line 1571
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_roam_register_sta(mut link_info: *mut wlan_hdd_link_info, mut bssid: *mut qdf_mac_addr, mut is_auth_required: bool) -> u32 {
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    let mut txrx_desc: ol_txrx_desc_type = { let mut __init: ol_txrx_desc_type = core::mem::zeroed();
__init.is_qos_enabled = (0 as u8);
__init };
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"hdd_roam_register_sta\0".as_ptr()) as *const u8));
    let mut ch_width: u32 = 0 as u32;
    let mut phymode: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    if (!((((((((((((((((*((((&raw mut (*(bssid)).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (*(bssid)).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(bssid)).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(bssid)).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(bssid)).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (*(bssid)).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32))))))) {
        qdf_mem_copy((((((&raw mut ((txrx_desc).peer_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(bssid)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    } else {
        qdf_mem_copy((((((&raw mut ((txrx_desc).peer_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(adapter)).mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
    if hdd_wmm_is_active(adapter) {
        (txrx_desc).is_qos_enabled = (((1 as i32)) as u8);
    } else {
        (txrx_desc).is_qos_enabled = (0 as u8);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"WAPI STA Registered: %d\0".as_ptr()) as *const u8), ((((*(adapter)).wapi_info).is_wapi_sta) as i32));
    if ((*(adapter)).wapi_info).is_wapi_sta {
        (txrx_desc).is_wapi_supported = (((1 as i32)) as u8);
    } else {
        (txrx_desc).is_wapi_supported = (0 as u8);
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"hdd_roam_register_sta\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    qdf_status = ucfg_dp_sta_register_txrx_ops(vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_roam_register_sta\0".as_ptr()) as *const u8));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP tx/rx ops register failed Status: %d\0".as_ptr()) as *const u8), ((b"hdd_roam_register_sta\0".as_ptr()) as *const u8), qdf_status);
        return qdf_status;
    }
    if (((*(adapter)).device_mode) == ((((11 as i32)) as u32))) {
        phymode = ucfg_mlme_get_vdev_phy_mode((*((*(adapter)).hdd_ctx)).psoc, (*(link_info)).vdev_id);
        ch_width = ucfg_mlme_get_ch_width_from_phymode(phymode);
    } else {
        ch_width = ucfg_mlme_get_peer_ch_width((*((*(adapter)).hdd_ctx)).psoc, (((&raw mut ((txrx_desc).peer_addr).bytes)) as *mut u8));
    }
    (txrx_desc).bw = hdd_convert_ch_width_to_cdp_peer_bw(ch_width);
    qdf_status = cdp_peer_register(((soc) as *mut cdp_soc_t), (0 as u8), (((&raw mut (txrx_desc))) as *mut ol_txrx_desc_type));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cdp_peer_register() failed Status: %d [0x%08X]\0".as_ptr()) as *const u8), ((b"hdd_roam_register_sta\0".as_ptr()) as *const u8), qdf_status, qdf_status);
        return qdf_status;
    }
    hdd_cm_set_peer_authenticate(link_info, (((&raw mut (txrx_desc).peer_addr)) as *mut qdf_mac_addr), is_auth_required);
    return qdf_status;
}

// source line 1684
#[inline(always)]
unsafe extern "C" fn hdd_handle_ipa_sta_mlo_conn(mut link_info: *mut wlan_hdd_link_info, mut sta_ctx: *mut hdd_station_ctx, mut mac_addr: *mut *mut u8) -> bool {
    return ((1 as i32)) != 0;
}

// source line 1704
unsafe extern "C" fn hdd_change_sta_state_authenticated(mut link_info: *mut wlan_hdd_link_info, mut roaminfo: *mut csr_roam_info) -> i32 {
    let mut mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: u32 = 0 as u32;
    let mut alt_pipe: bool = false;
    '__lbl_set_peer_auth: {
        adapter = (*(link_info)).adapter;
        sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
        mac_addr = (((&raw mut (((*(sta_ctx)).conn_info).bssid).bytes)) as *mut u8);
        if (((((((((((((ucfg_ipa_is_enabled()) as i32)) != 0) && ((!((((*(sta_ctx)).conn_info).is_authenticated) != 0))))) && ((((*(adapter)).device_mode) == ((0 as u32)))))) && (((((*(sta_ctx)).conn_info).auth_type) != ((0 as u32)))))) && (((((*(sta_ctx)).conn_info).auth_type) != ((((1 as i32)) as u32)))))) && (((((*(sta_ctx)).conn_info).auth_type) != ((((2 as i32)) as u32))))) {
            if (!(hdd_handle_ipa_sta_mlo_conn(link_info, sta_ctx, (((&raw mut (mac_addr))) as *mut *mut u8)))) {
                break '__lbl_set_peer_auth;
            }
            hdd_ctx = (*(adapter)).hdd_ctx;
            status = hdd_ipa_get_tx_pipe(hdd_ctx, link_info, (((&raw mut (alt_pipe))) as *mut bool));
            if (!((((0 as u32)) == (status)))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to get alternate pipe for vdev %d\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
                alt_pipe = ((0 as i32)) != 0;
            }
            ucfg_ipa_wlan_evt((*((*(adapter)).hdd_ctx)).pdev, (*(adapter)).dev, (((*(adapter)).device_mode) as u8), (*(link_info)).vdev_id, (((4 as i32)) as u32), ((mac_addr) as *const u8), alt_pipe);
        }
    } // label: set_peer_auth
    hdd_cm_set_peer_authenticate(link_info, (((&raw mut ((*(sta_ctx)).conn_info).bssid)) as *mut qdf_mac_addr), ((0 as i32)) != 0);
    return (0 as i32);
    0 as i32
}

// source line 1763
unsafe extern "C" fn hdd_change_peer_state_after_set_key(mut link_info: *mut wlan_hdd_link_info, mut roaminfo: *mut csr_roam_info, mut roam_result: u32) {
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut encr_type: u32 = 0 as u32;
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    hdd_sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    encr_type = ((*(hdd_sta_ctx)).conn_info).uc_encrypt_type;
    if (((((6 as i32)) as u32)) == (roam_result)) {
        ((*(hdd_sta_ctx)).conn_info).gtk_installed = ((1 as i32)) != 0;
        if sme_neighbor_roam_is11r_assoc((*((*(adapter)).hdd_ctx)).mac_handle, (*(link_info)).vdev_id) {
            ((*(hdd_sta_ctx)).conn_info).ptk_installed = ((1 as i32)) != 0;
        }
    } else {
        ((*(hdd_sta_ctx)).conn_info).ptk_installed = ((1 as i32)) != 0;
    }
    if ((((((((encr_type) == ((((3 as i32)) as u32)))) || (((encr_type) == ((((4 as i32)) as u32)))))) || (((encr_type) == ((((1 as i32)) as u32)))))) || (((encr_type) == ((((2 as i32)) as u32))))) {
        if (((((((*(hdd_sta_ctx)).conn_info).gtk_installed) as i32)) != 0) && ((((((*(hdd_sta_ctx)).conn_info).ptk_installed) as i32)) != 0)) {
            hdd_change_sta_state_authenticated(link_info, roaminfo);
        }
    } else {
        if ((*(hdd_sta_ctx)).conn_info).ptk_installed {
            hdd_change_sta_state_authenticated(link_info, roaminfo);
        }
    }
    if (((((((*(hdd_sta_ctx)).conn_info).gtk_installed) as i32)) != 0) && ((((((*(hdd_sta_ctx)).conn_info).ptk_installed) as i32)) != 0)) {
        ((*(hdd_sta_ctx)).conn_info).gtk_installed = ((0 as i32)) != 0;
        ((*(hdd_sta_ctx)).conn_info).ptk_installed = ((0 as i32)) != 0;
    }
}

// source line 1824
unsafe extern "C" fn hdd_roam_set_key_complete_handler(mut link_info: *mut wlan_hdd_link_info, mut roam_info: *mut csr_roam_info, mut roam_status: u32, mut roam_result: u32) -> u32 {
    let mut algorithm: u32 = 0 as u32;
    let mut connected: bool = false;
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (!(!(roam_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_info is NULL\0".as_ptr()) as *const u8), ((b"hdd_roam_set_key_complete_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((!(!(hdd_ctx).is_null()))) || ((!(!((*(hdd_ctx)).psoc).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx or psoc is NULL\0".as_ptr()) as *const u8), ((b"hdd_roam_set_key_complete_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Set Key completion roam_status =%d roam_result=%d %pM\0".as_ptr()) as *const u8), roam_status, roam_result, (((&raw mut ((*(roam_info)).peerMac).bytes)) as *mut u8));
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    connected = hdd_conn_get_connected_cipher_algo(link_info, sta_ctx, (((&raw mut (algorithm))) as *mut u32));
    if connected {
        hdd_change_peer_state_after_set_key(link_info, roam_info, roam_result);
    }
    policy_mgr_restart_opportunistic_timer((*(hdd_ctx)).psoc, ((0 as i32)) != 0);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 1871
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_save_peer(mut sta_ctx: *mut hdd_station_ctx, mut peer_mac_addr: *mut qdf_mac_addr) -> bool {
    let mut idx: i32 = 0 as i32;
    let mut mac_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((32 as i32)))) { break '__kf_loop_1; }
            mac_addr = (((((((&raw mut ((*(sta_ctx)).conn_info).peer_macaddr)) as *mut qdf_mac_addr)).wrapping_offset((idx) as isize))) as *mut qdf_mac_addr);
            if qdf_is_macaddr_zero(((mac_addr) as *const qdf_mac_addr)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"adding peer: %pM at idx: %d\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mac_addr)).bytes)) as *mut u8), idx);
                qdf_copy_macaddr(mac_addr, ((peer_mac_addr) as *const qdf_mac_addr));
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1890
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_delete_peer(mut sta_ctx: *mut hdd_station_ctx, mut peer_mac_addr: *mut qdf_mac_addr) {
    let mut i: i32 = 0 as i32;
    let mut mac_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            mac_addr = (((((((&raw mut ((*(sta_ctx)).conn_info).peer_macaddr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr);
            if qdf_is_macaddr_equal(((mac_addr) as *const qdf_mac_addr), ((peer_mac_addr) as *const qdf_mac_addr)) {
                qdf_zero_macaddr(mac_addr);
                return;
            }
        }
    }
}

// source line 1905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_any_valid_peer_present(mut link_info: *mut wlan_hdd_link_info) -> bool {
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut i: i32 = 0 as i32;
    let mut mac_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            mac_addr = (((((((&raw mut ((*(sta_ctx)).conn_info).peer_macaddr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr);
            if (((!(qdf_is_macaddr_zero(((mac_addr) as *const qdf_mac_addr))))) && ((!(qdf_is_macaddr_broadcast(((mac_addr) as *const qdf_mac_addr)))))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"peer: index: %u %pM\0".as_ptr()) as *const u8), i, (((&raw mut (*(mac_addr)).bytes)) as *mut u8));
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1935
unsafe extern "C" fn hdd_roam_mic_error_indication_handler(mut link_info: *mut wlan_hdd_link_info, mut roam_info: *mut csr_roam_info) {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut mic_failure_info: *mut sSirMicFailureInfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMicFailureInfo);
    if (!(hdd_cm_is_vdev_associated(link_info))) {
        return;
    }
    mic_failure_info = ((*(roam_info)).u).pMICFailureInfo;
    cfg80211_michael_mic_failure((*(adapter)).dev, (((((&raw mut (*(mic_failure_info)).taMacAddr)) as *mut u8)) as *const u8), (((if ((((*(mic_failure_info)).multicast) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32), (((*(mic_failure_info)).keyId) as i32), (((((&raw mut (*(mic_failure_info)).TSC)) as *mut u8)) as *const u8), (3264 as u32));
}

// source line 1956
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_roam_register_tdlssta(mut adapter: *mut hdd_adapter, mut peerMac: *const u8, mut qos: u8) -> u32 {
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    let mut txrx_desc: ol_txrx_desc_type = { let mut __init: ol_txrx_desc_type = core::mem::zeroed();
__init.is_qos_enabled = (0 as u8);
__init };
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"hdd_roam_register_tdlssta\0".as_ptr()) as *const u8));
    let mut ch_width: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    qdf_mem_copy((((((&raw mut ((txrx_desc).peer_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((peerMac) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (txrx_desc).is_qos_enabled = qos;
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((97 as i32)) as u32), ((b"hdd_roam_register_tdlssta\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    qdf_status = ucfg_dp_tdlsta_register_txrx_ops(vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_roam_register_tdlssta\0".as_ptr()) as *const u8));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP tx/rx ops register failed Status: %d\0".as_ptr()) as *const u8), ((b"hdd_roam_register_tdlssta\0".as_ptr()) as *const u8), qdf_status);
        return qdf_status;
    }
    ch_width = ucfg_mlme_get_peer_ch_width((*((*(adapter)).hdd_ctx)).psoc, (((&raw mut ((txrx_desc).peer_addr).bytes)) as *mut u8));
    (txrx_desc).bw = hdd_convert_ch_width_to_cdp_peer_bw(ch_width);
    qdf_status = cdp_peer_register(((soc) as *mut cdp_soc_t), (0 as u8), (((&raw mut (txrx_desc))) as *mut ol_txrx_desc_type));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cdp_peer_register() failed Status: %d [0x%08X]\0".as_ptr()) as *const u8), ((b"hdd_roam_register_tdlssta\0".as_ptr()) as *const u8), qdf_status, qdf_status);
        return qdf_status;
    }
    return qdf_status;
}

// source line 2003
unsafe extern "C" fn hdd_rx_unprot_disassoc(mut dev: *mut net_device, mut buf: *const u8, mut len: u64) {
    cfg80211_rx_unprot_mlme_mgmt(dev, buf, len);
}

// source line 2009
unsafe extern "C" fn hdd_rx_unprot_deauth(mut dev: *mut net_device, mut buf: *const u8, mut len: u64) {
    cfg80211_rx_unprot_mlme_mgmt(dev, buf, len);
}

// source line 2043
unsafe extern "C" fn hdd_indicate_unprot_mgmt_frame(mut link_info: *mut wlan_hdd_link_info, mut frame_length: u32, mut frame: *mut u8, mut frame_type: u8) {
    let mut r#type: u8 = 0 as u8;
    let mut subtype: u8 = 0 as u8;
    let mut hdd_stats: *mut hdd_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_stats);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Frame Type = %d Frame Length = %d\0".as_ptr()) as *const u8), ((frame_type) as i32), frame_length);
    if (__hdd_validate_adapter(adapter, ((b"hdd_indicate_unprot_mgmt_frame\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    if (!((frame_length) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Frame Length is Invalid ZERO\0".as_ptr()) as *const u8), ((b"hdd_indicate_unprot_mgmt_frame\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(frame).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: frame is NULL\0".as_ptr()) as *const u8), ((b"hdd_indicate_unprot_mgmt_frame\0".as_ptr()) as *const u8));
        return;
    }
    r#type = (((((((((*(frame).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((15 as i32)))) >> (((2 as i32)) as u32))) as u8);
    if ((((r#type) as i32)) != ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Unexpected frame type %d\0".as_ptr()) as *const u8), ((b"hdd_indicate_unprot_mgmt_frame\0".as_ptr()) as *const u8), ((r#type) as i32));
        return;
    }
    hdd_stats = (((&raw mut (*(link_info)).hdd_stats)) as *mut hdd_stats);
    subtype = (((((((((*(frame).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((240 as i32)))) >> (((4 as i32)) as u32))) as u8);
    match ((((subtype) as i32)) as i128) {
        10 => '__kf_sw_1: {
            hdd_rx_unprot_disassoc((*(adapter)).dev, ((frame) as *const u8), ((frame_length) as u64));
            { let __lp = ((&raw mut ((*(hdd_stats)).hdd_pmf_stats).num_unprot_disassoc_rx)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            hdd_rx_unprot_deauth((*(adapter)).dev, ((frame) as *const u8), ((frame_length) as u64));
            { let __lp = ((&raw mut ((*(hdd_stats)).hdd_pmf_stats).num_unprot_deauth_rx)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Unexpected frame subtype %d\0".as_ptr()) as *const u8), ((b"hdd_indicate_unprot_mgmt_frame\0".as_ptr()) as *const u8), ((subtype) as i32));
            break '__kf_sw_1;
        },
    }
}

// source line 2104
unsafe extern "C" fn hdd_indicate_tsm_ie(mut adapter: *mut hdd_adapter, mut tid: u8, mut state: u8, mut measInterval: u16) {
    let mut wrqu: iwreq_data = core::mem::zeroed::<iwreq_data>();
    let mut buf: [u8; 257] = core::mem::zeroed::<[u8; 257]>();
    let mut nBytes: i32 = (0 as i32);
    if (!(!(adapter).is_null())) {
        return;
    }
    memset((((((&raw mut (wrqu))) as *mut iwreq_data)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    memset((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (257u64));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"TSM Ind tid(%d) state(%d) MeasInt(%d)\0".as_ptr()) as *const u8), ((tid) as i32), ((state) as i32), ((measInterval) as i32));
    nBytes = snprintf((((&raw mut (buf))) as *mut u8), (((256 as i32)) as u64), ((b"TSMIE=%d:%d:%d\0".as_ptr()) as *const u8), ((tid) as i32), ((state) as i32), ((measInterval) as i32));
    ((wrqu).data).pointer = (((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void);
    ((wrqu).data).length = ((nBytes) as u16);
    hdd_wext_send_event((*(adapter)).dev, (((35842 as i32)) as u32), (((&raw mut (wrqu))) as *mut iwreq_data), (((((&raw mut (buf))) as *mut u8)) as *const u8));
}

// source line 2139
unsafe extern "C" fn hdd_indicate_ese_adj_ap_rep_ind(mut adapter: *mut hdd_adapter, mut roam_info: *mut csr_roam_info) {
    let mut wrqu: iwreq_data = core::mem::zeroed::<iwreq_data>();
    let mut buf: [u8; 257] = core::mem::zeroed::<[u8; 257]>();
    let mut nBytes: i32 = (0 as i32);
    if (((!(!(adapter).is_null()))) || ((!(!(roam_info).is_null())))) {
        return;
    }
    memset((((((&raw mut (wrqu))) as *mut iwreq_data)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    memset((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (257u64));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"CCXADJAPREP=%u\0".as_ptr()) as *const u8), (((*(roam_info)).tsmRoamDelay) as i32));
    nBytes = snprintf((((&raw mut (buf))) as *mut u8), (((256 as i32)) as u64), ((b"CCXADJAPREP=%u\0".as_ptr()) as *const u8), (((*(roam_info)).tsmRoamDelay) as i32));
    ((wrqu).data).pointer = (((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void);
    ((wrqu).data).length = ((nBytes) as u16);
    hdd_wext_send_event((*(adapter)).dev, (((35842 as i32)) as u32), (((&raw mut (wrqu))) as *mut iwreq_data), (((((&raw mut (buf))) as *mut u8)) as *const u8));
}

// source line 2179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_indicate_ese_bcn_report_no_results(mut adapter: *const hdd_adapter, mut measurementToken: u16, mut flag: bool, mut numBss: u8) {
    let mut wrqu: iwreq_data = core::mem::zeroed::<iwreq_data>();
    let mut buf: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut pos: *mut u8 = (((&raw mut (buf))) as *mut u8);
    let mut nBytes: i32 = (0 as i32);
    let mut freeBytes: i32 = (256 as i32);
    memset((((((&raw mut (wrqu))) as *mut iwreq_data)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    memset((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (256u64));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"CCXBCNREP=%d %d %d\0".as_ptr()) as *const u8), ((measurementToken) as i32), ((flag) as i32), ((numBss) as i32));
    nBytes = snprintf(pos, ((freeBytes) as u64), ((b"CCXBCNREP=%d %d %d\0".as_ptr()) as *const u8), ((measurementToken) as i32), ((flag) as i32), ((numBss) as i32));
    ((wrqu).data).pointer = (((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void);
    ((wrqu).data).length = ((nBytes) as u16);
    hdd_wext_send_event((*(adapter)).dev, (((35842 as i32)) as u32), (((&raw mut (wrqu))) as *mut iwreq_data), (((((&raw mut (buf))) as *mut u8)) as *const u8));
}

// source line 2215
unsafe extern "C" fn hdd_indicate_ese_bcn_report_ind(mut adapter: *const hdd_adapter, mut roam_info: *const csr_roam_info) {
    let mut wrqu: iwreq_data = core::mem::zeroed::<iwreq_data>();
    let mut buf: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut pos: *mut u8 = (((&raw mut (buf))) as *mut u8);
    let mut nBytes: i32 = (0 as i32);
    let mut freeBytes: i32 = (256 as i32);
    let mut i: u8 = (0 as u8);
    let mut len: u8 = (0 as u8);
    let mut tot_bcn_ieLen: u8 = (0 as u8);
    let mut lastSent: u8 = (0 as u8);
    let mut sendBss: u8 = (0 as u8);
    let mut bcnRepFieldSize: i32 = (((28u64)) as i32);
    let mut ieLenByte: u8 = (((1 as i32)) as u8);
    if (((!(!(adapter).is_null()))) || ((!(!(roam_info).is_null())))) {
        return;
    }
    if ((((((((*((*(roam_info)).pEseBcnReportRsp)).flag) as i32)) >> (((1 as i32)) as u32))) != 0) && ((!(((*((*(roam_info)).pEseBcnReportRsp)).numBss) != 0)))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Measurement Done but no scan results\0".as_ptr()) as *const u8));
        hdd_indicate_ese_bcn_report_no_results(adapter, (*((*(roam_info)).pEseBcnReportRsp)).measurementToken, ((*((*(roam_info)).pEseBcnReportRsp)).flag) != 0, (*((*(roam_info)).pEseBcnReportRsp)).numBss);
    } else {
        '__kf_loop_1: while ((((lastSent) as i32)) < ((((*((*(roam_info)).pEseBcnReportRsp)).numBss) as i32))) {
            memset((((((&raw mut (wrqu))) as *mut iwreq_data)) as *mut core::ffi::c_void), (0 as i32), (16u64));
            memset((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (256u64));
            tot_bcn_ieLen = (0 as u8);
            sendBss = (0 as u8);
            pos = (((&raw mut (buf))) as *mut u8);
            freeBytes = (256 as i32);
            {
                i = lastSent;
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((((*((*(roam_info)).pEseBcnReportRsp)).numBss) as i32)))) { break '__kf_loop_2; }
                    len = ((((((bcnRepFieldSize).wrapping_add(((ieLenByte) as i32)))).wrapping_add(((((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((i) as isize))).ieLen) as i32)))) as u8);
                    if ((((((len) as i32)).wrapping_add(((tot_bcn_ieLen) as i32)))) > ((238 as i32))) {
                        break '__kf_loop_2;
                    }
                    { let __old = tot_bcn_ieLen; let __nv = __old.wrapping_add(((((len) as i32)) as u8)); tot_bcn_ieLen = __nv; __nv };
                    { let __old = sendBss; let __nv = (__old).wrapping_add(1); sendBss = __nv; __old };
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"i(%d) sizeof bcnReportFields(%d) IeLength(%d) Length of Ie(%d) totLen(%d)\0".as_ptr()) as *const u8), ((i) as i32), bcnRepFieldSize, (1 as i32), ((((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((i) as isize))).ieLen) as i32), ((tot_bcn_ieLen) as i32));
                }
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Sending %d BSS Info\0".as_ptr()) as *const u8), ((sendBss) as i32));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"CCXBCNREP=%d %d %d %d\0".as_ptr()) as *const u8), (((*((*(roam_info)).pEseBcnReportRsp)).measurementToken) as i32), (((*((*(roam_info)).pEseBcnReportRsp)).flag) as i32), ((sendBss) as i32), ((tot_bcn_ieLen) as i32));
            nBytes = snprintf(pos, ((freeBytes) as u64), ((b"CCXBCNREP=%d %d %d \0".as_ptr()) as *const u8), (((*((*(roam_info)).pEseBcnReportRsp)).measurementToken) as i32), (((*((*(roam_info)).pEseBcnReportRsp)).flag) as i32), ((sendBss) as i32));
            { let __old = pos; let __nv = __old.wrapping_offset((nBytes) as isize); pos = __nv; __nv };
            { let __old = freeBytes; let __nv = __old.wrapping_sub(nBytes); freeBytes = __nv; __nv };
            qdf_mem_copy(((pos) as *mut core::ffi::c_void), (((((&raw mut (tot_bcn_ieLen))) as *mut u8)) as *const core::ffi::c_void), (((1u64)) as u32));
            { let __old = pos; let __nv = __old.wrapping_offset(((1u64)) as isize); pos = __nv; __nv };
            { let __old = freeBytes; let __nv = __old.wrapping_sub((((1u64)) as i32)); freeBytes = __nv; __nv };
            {
                i = (0 as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((sendBss) as i32)))) { break '__kf_loop_3; }
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"ChanNum(%d) Spare(%d) MeasDuration(%d) PhyType(%d) RecvSigPower(%d) ParentTSF(%u) TargetTSF[0](%u) TargetTSF[1](%u) BeaconInterval(%u) CapabilityInfo(%d) BSSID(%02X:%02X:%02X:%02X:%02X:%02X)\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).bcnReportFields).ChanNum)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).bcnReportFields).Spare)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).bcnReportFields).MeasDuration)) as *const u16)) as i32), ((core::ptr::read_unaligned(((&raw mut (((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).bcnReportFields).PhyType)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).bcnReportFields).RecvSigPower)) as *const u8)) as i32), core::ptr::read_unaligned(((&raw mut (((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).bcnReportFields).ParentTsf)) as *const u32), (*((((&raw mut (((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).bcnReportFields).TargetTsf)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).bcnReportFields).TargetTsf)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), ((core::ptr::read_unaligned(((&raw mut (((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).bcnReportFields).BcnInterval)) as *const u16)) as i32), ((core::ptr::read_unaligned(((&raw mut (((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).bcnReportFields).CapabilityInfo)) as *const u16)) as i32), (((*((((&raw mut (((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).bcnReportFields).Bssid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).bcnReportFields).Bssid)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).bcnReportFields).Bssid)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).bcnReportFields).Bssid)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).bcnReportFields).Bssid)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).bcnReportFields).Bssid)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
                    len = (((28u64)) as u8);
                    qdf_mem_copy(((pos) as *mut core::ffi::c_void), (((((((&raw mut ((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).bcnReportFields)) as *mut sBcnReportFields)) as *mut u8)) as *const core::ffi::c_void), ((len) as u32));
                    { let __old = pos; let __nv = __old.wrapping_offset((((len) as i32)) as isize); pos = __nv; __nv };
                    { let __old = freeBytes; let __nv = __old.wrapping_sub(((len) as i32)); freeBytes = __nv; __nv };
                    len = ((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).ieLen;
                    qdf_mem_copy(((pos) as *mut core::ffi::c_void), (((((&raw mut (len))) as *mut u8)) as *const core::ffi::c_void), (((1u64)) as u32));
                    { let __old = pos; let __nv = __old.wrapping_offset(((1u64)) as isize); pos = __nv; __nv };
                    { let __old = freeBytes; let __nv = __old.wrapping_sub((((1u64)) as i32)); freeBytes = __nv; __nv };
                    qdf_mem_copy(((pos) as *mut core::ffi::c_void), ((((*((((&raw mut (*((*(roam_info)).pEseBcnReportRsp)).bcnRepBssInfo)) as *mut ese_bcn_report_bss_info)).wrapping_offset((((((i) as i32)).wrapping_add(((lastSent) as i32)))) as isize))).pBuf) as *const core::ffi::c_void), ((len) as u32));
                    { let __old = pos; let __nv = __old.wrapping_offset((((len) as i32)) as isize); pos = __nv; __nv };
                    { let __old = freeBytes; let __nv = __old.wrapping_sub(((len) as i32)); freeBytes = __nv; __nv };
                }
            }
            ((wrqu).data).pointer = (((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void);
            ((wrqu).data).length = (((((256 as i32)).wrapping_sub(freeBytes))) as u16);
            hdd_wext_send_event((*(adapter)).dev, (((35842 as i32)) as u32), (((&raw mut (wrqu))) as *mut iwreq_data), (((((&raw mut (buf))) as *mut u8)) as *const u8));
            { let __old = lastSent; let __nv = __old.wrapping_add(((((sendBss) as i32)) as u8)); lastSent = __nv; __nv };
        }
    }
}

// source line 2430
unsafe extern "C" fn hdd_roam_channel_switch_handler(mut link_info: *mut wlan_hdd_link_info, mut roam_info: *mut csr_roam_info) {
    let mut chan_change: hdd_chan_change_params = { let mut __init: hdd_chan_change_params = core::mem::zeroed();
__init.chan_freq = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut connected_vdev: u8 = 0 as u8;
    let mut notify: bool = ((1 as i32)) != 0;
    let mut is_sap_go_moved_before_sta: bool = ((0 as i32)) != 0;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    mac_handle = hdd_adapter_get_mac_handle(adapter);
    if (!(!(mac_handle).is_null())) {
        return;
    }
    if (((*(adapter)).device_mode) == ((0 as u32))) {
        sme_start_roaming(mac_handle, (*(link_info)).vdev_id, (((56 as i32)) as u8), (((2 as i32)) as u32));
    }
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    if !(sta_ctx).is_null() {
        ((*(sta_ctx)).conn_info).chan_freq = ((*(roam_info)).chan_info).mhz;
        ((*(sta_ctx)).conn_info).ch_width = ((*(roam_info)).chan_info).ch_width;
    }
    (chan_change).chan_freq = ((*(roam_info)).chan_info).mhz;
    ((chan_change).chan_params).ch_width = ((*(roam_info)).chan_info).ch_width;
    ((chan_change).chan_params).sec_ch_offset = ((*(roam_info)).chan_info).sec_ch_offset;
    ((chan_change).chan_params).mhz_freq_seg0 = ((*(roam_info)).chan_info).band_center_freq1;
    ((chan_change).chan_params).mhz_freq_seg1 = ((*(roam_info)).chan_info).band_center_freq2;
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_roam_channel_switch_handler\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"hdd_roam_channel_switch_handler\0".as_ptr()) as *const u8));
        return;
    }
    if (((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32))))) {
        if (!(wlan_get_connected_vdev_by_bssid((*(hdd_ctx)).pdev, (((&raw mut (((*(sta_ctx)).conn_info).bssid).bytes)) as *mut u8), (((&raw mut (connected_vdev))) as *mut u8)))) {
            notify = ((0 as i32)) != 0;
        } else {
            if (((((((*(link_info)).vdev_id) as i32)) != (((connected_vdev) as i32)))) || ((!(ucfg_cm_is_vdev_active(vdev))))) {
                notify = ((0 as i32)) != 0;
            }
        }
    }
    if notify {
        ((*(link_info)).ch_chng_info).ch_chng_type = (((1 as i32)) as u32);
        qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut ((*(link_info)).ch_chng_info).chan_change_notify_work)) as *mut __qdf_work_t));
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BSS %pM no connected with vdev %d (%d)\0".as_ptr()) as *const u8), ((b"hdd_roam_channel_switch_handler\0".as_ptr()) as *const u8), (((&raw mut (((*(sta_ctx)).conn_info).bssid).bytes)) as *mut u8), (((*(link_info)).vdev_id) as i32), ((connected_vdev) as i32));
    }
    status = policy_mgr_set_hw_mode_on_channel_switch((*(hdd_ctx)).psoc, (*(link_info)).vdev_id);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"set hw mode change not done\0".as_ptr()) as *const u8));
    }
    is_sap_go_moved_before_sta = wlan_vdev_mlme_is_sap_go_move_before_sta(vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_roam_channel_switch_handler\0".as_ptr()) as *const u8));
    if (!(is_sap_go_moved_before_sta)) {
        policy_mgr_check_concurrent_intf_and_restart_sap((*(hdd_ctx)).psoc, (!((!(((((((*(link_info)).session).ap).sap_config).acs_cfg).acs_mode) != 0)))));
    }
    wlan_twt_concurrency_update(hdd_ctx);
    if (((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32))))) {
        vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_roam_channel_switch_handler\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            return;
        }
        status = ucfg_if_mgr_deliver_event(vdev, (((19 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut if_mgr_event_data));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to deliver CSA complete evt\0".as_ptr()) as *const u8));
        }
        __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_roam_channel_switch_handler\0".as_ptr()) as *const u8));
    }
}

// source line 2541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sme_roam_callback(mut context: *mut core::ffi::c_void, mut roam_info: *mut csr_roam_info, mut roam_status: u32, mut roam_result: u32) -> u32 {
    let mut qdf_ret_status: u32 = (0 as u32);
    let mut link_info: *mut wlan_hdd_link_info = ((context) as *mut wlan_hdd_link_info);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    if (((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32)) != ((*(adapter)).magic)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid adapter or adapter has invalid magic\0".as_ptr()) as *const u8), ((b"hdd_sme_roam_callback\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    hdd_ctx = (*(adapter)).hdd_ctx;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d status %s(%d) result %s(%d)\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), get_e_roam_cmd_status_str(roam_status), roam_status, get_e_csr_roam_result_str(roam_result), roam_result);
    {
    }
    match ((roam_status) as i128) {
        14 => '__kf_sw_1: {
            hdd_roam_mic_error_indication_handler(link_info, roam_info);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            qdf_ret_status = hdd_roam_set_key_complete_handler(link_info, roam_info, roam_status, roam_result);
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            if !(roam_info).is_null() {
                hdd_indicate_unprot_mgmt_frame(link_info, (*(roam_info)).nFrameLength, (*(roam_info)).pbFrames, (*(roam_info)).frameType);
            }
            break '__kf_sw_1;
        },
        34 => '__kf_sw_1: {
            if !(roam_info).is_null() {
                hdd_indicate_tsm_ie(adapter, ((*(roam_info)).tsm_ie).tsid, ((*(roam_info)).tsm_ie).state, ((*(roam_info)).tsm_ie).msmt_interval);
            }
            break '__kf_sw_1;
        },
        36 => '__kf_sw_1: {
            hdd_indicate_ese_adj_ap_rep_ind(adapter, roam_info);
            break '__kf_sw_1;
        },
        37 => '__kf_sw_1: {
            hdd_indicate_ese_bcn_report_ind(((adapter) as *const hdd_adapter), ((roam_info) as *const csr_roam_info));
            break '__kf_sw_1;
        },
        42 => '__kf_sw_1: {
            hdd_roam_channel_switch_handler(link_info, roam_info);
            break '__kf_sw_1;
        },
        43 => '__kf_sw_1: {
            hdd_ndp_event_handler(link_info, roam_info, roam_status, roam_result);
            break '__kf_sw_1;
        },
        49 => '__kf_sw_1: {
            if !(roam_info).is_null() {
                wlan_hdd_sae_callback(link_info, roam_info);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return qdf_ret_status;
}

// source line 2626
unsafe extern "C" fn hdd_translate_fils_rsn_to_csr_auth(mut auth_suite: *mut i8, mut auth_type: *mut u32) {
    if (!((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui_0e))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0)) {
        (*(auth_type)) = (((18 as i32)) as u32);
    } else {
        if (!((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui_0f))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0)) {
            (*(auth_type)) = (((19 as i32)) as u32);
        } else {
            if (!((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui_10))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0)) {
                (*(auth_type)) = (((20 as i32)) as u32);
            } else {
                if (!((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui_11))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0)) {
                    (*(auth_type)) = (((21 as i32)) as u32);
                }
            }
        }
    }
}

// source line 2653
unsafe extern "C" fn hdd_translate_sae_rsn_to_csr_auth(mut auth_suite: *mut i8, mut auth_type: *mut u32) {
    if ((qdf_mem_cmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui_80))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
        (*(auth_type)) = (((3 as i32)) as u32);
    } else {
        if ((qdf_mem_cmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui_90))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
            (*(auth_type)) = (((27 as i32)) as u32);
        }
    }
}

// source line 2669
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_filter_ft_info(mut frame: *const u8, mut len: u64, mut ft_info_len: *mut u32) -> *mut core::ffi::c_void {
    let mut ft_ie_len: u32 = 0 as u32;
    let mut md_ie_len: u32 = 0 as u32;
    let mut rsn_ie_len: u32 = 0 as u32;
    let mut ie_len: u32 = 0 as u32;
    let mut rsn_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut md_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ft_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ft_info: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ft_ie_len = (0 as u32);
    md_ie_len = (0 as u32);
    rsn_ie_len = (0 as u32);
    ie_len = ((((((((((len).wrapping_sub((((2 as i32)) as u64)))).wrapping_sub((((2 as i32)) as u64)))).wrapping_sub((((2 as i32)) as u64)))).wrapping_sub((24u64)))) as u32);
    rsn_ie = wlan_get_ie_ptr_from_eid((((48 as i32)) as u8), frame, ((ie_len) as i32));
    if !(rsn_ie).is_null() {
        rsn_ie_len = (((((((*(rsn_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u32);
        qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), ((rsn_ie) as *mut core::ffi::c_void), ((rsn_ie_len) as i32));
    }
    md_ie = wlan_get_ie_ptr_from_eid((((54 as i32)) as u8), frame, ((ie_len) as i32));
    if !(md_ie).is_null() {
        md_ie_len = (((((((*(md_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u32);
        qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), ((md_ie) as *mut core::ffi::c_void), ((md_ie_len) as i32));
    }
    ft_ie = wlan_get_ie_ptr_from_eid((((55 as i32)) as u8), frame, ((ie_len) as i32));
    if !(ft_ie).is_null() {
        ft_ie_len = (((((((*(ft_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u32);
    }
    (*(ft_info_len)) = ((((rsn_ie_len).wrapping_add(md_ie_len))).wrapping_add(ft_ie_len));
    ft_info = __qdf_mem_malloc((((*(ft_info_len))) as u64), ((b"hdd_filter_ft_info\0".as_ptr()) as *const u8), (((2700 as i32)) as u32));
    if (!(!(ft_info).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if (rsn_ie_len) != 0 {
        qdf_mem_copy(ft_info, ((rsn_ie) as *const core::ffi::c_void), rsn_ie_len);
    }
    if (md_ie_len) != 0 {
        qdf_mem_copy((((ft_info) as *mut u8).wrapping_offset((rsn_ie_len) as isize) as *mut core::ffi::c_void), ((md_ie) as *const core::ffi::c_void), md_ie_len);
    }
    if (ft_ie_len) != 0 {
        qdf_mem_copy(((((((ft_info) as *mut u8).wrapping_offset((rsn_ie_len) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((md_ie_len) as isize) as *mut core::ffi::c_void), ((ft_ie) as *const core::ffi::c_void), ft_ie_len);
    }
    return ft_info;
}

// source line 2719
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_translate_rsn_to_csr_auth_type(mut auth_suite: *mut u8) -> u32 {
    let mut auth_type: u32 = (((255 as i32)) as u32);
    if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui01))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
        auth_type = (((8 as i32)) as u32);
    } else {
        if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui02))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
            auth_type = (((9 as i32)) as u32);
        } else {
            if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui04))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                auth_type = (((11 as i32)) as u32);
            } else {
                if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui03))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                    auth_type = (((10 as i32)) as u32);
                } else {
                    if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui06))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                        auth_type = (((15 as i32)) as u32);
                    } else {
                        if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui07))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                            auth_type = (((16 as i32)) as u32);
                        } else {
                            if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui08))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                                auth_type = (((17 as i32)) as u32);
                            } else {
                                if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui_18))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                                    auth_type = (((23 as i32)) as u32);
                                } else {
                                    if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui_12))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                                        auth_type = (((22 as i32)) as u32);
                                    } else {
                                        if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui_0b))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                                            auth_type = (((24 as i32)) as u32);
                                        } else {
                                            if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui_0c))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                                                auth_type = (((25 as i32)) as u32);
                                            } else {
                                                if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui_0d))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                                                    auth_type = (((28 as i32)) as u32);
                                                } else {
                                                    if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw const (ccp_rsn_oui_13))) as *const u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                                                        auth_type = (((26 as i32)) as u32);
                                                    } else {
                                                        hdd_translate_fils_rsn_to_csr_auth(((auth_suite) as *mut i8), (((&raw mut (auth_type))) as *mut u32));
                                                        hdd_translate_sae_rsn_to_csr_auth(((auth_suite) as *mut i8), (((&raw mut (auth_type))) as *mut u32));
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return auth_type;
}

// source line 2772
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_translate_wpa_to_csr_auth_type(mut auth_suite: *mut u8) -> u32 {
    let mut auth_type: u32 = (((255 as i32)) as u32);
    if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_wpa_oui01))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
        auth_type = (((5 as i32)) as u32);
    } else {
        if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_wpa_oui02))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
            auth_type = (((6 as i32)) as u32);
        } else {
            if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_wpa_oui06))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                auth_type = (((14 as i32)) as u32);
            } else {
                hdd_translate_fils_rsn_to_csr_auth(((auth_suite) as *mut i8), (((&raw mut (auth_type))) as *mut u32));
            }
        }
    }
    return auth_type;
}

// source line 2801
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_translate_rsn_to_csr_encryption_type(mut cipher_suite: *mut u8) -> u32 {
    let mut cipher_type: u32 = 0 as u32;
    if ((memcmp(((cipher_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui04))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
        cipher_type = (((6 as i32)) as u32);
    } else {
        if ((memcmp(((cipher_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui09))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
            cipher_type = (((13 as i32)) as u32);
        } else {
            if ((memcmp(((cipher_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui0a))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                cipher_type = (((14 as i32)) as u32);
            } else {
                if ((memcmp(((cipher_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui02))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                    cipher_type = (((5 as i32)) as u32);
                } else {
                    if ((memcmp(((cipher_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui00))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                        cipher_type = (0 as u32);
                    } else {
                        if ((memcmp(((cipher_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui01))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                            cipher_type = (((1 as i32)) as u32);
                        } else {
                            if ((memcmp(((cipher_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_rsn_oui05))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                                cipher_type = (((2 as i32)) as u32);
                            } else {
                                cipher_type = (((255 as i32)) as u32);
                            }
                        }
                    }
                }
            }
        }
    }
    return cipher_type;
}

// source line 2833
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_translate_wpa_to_csr_encryption_type(mut cipher_suite: *mut u8) -> u32 {
    let mut cipher_type: u32 = 0 as u32;
    if ((memcmp(((cipher_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_wpa_oui04))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
        cipher_type = (((6 as i32)) as u32);
    } else {
        if ((memcmp(((cipher_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_wpa_oui02))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
            cipher_type = (((5 as i32)) as u32);
        } else {
            if ((memcmp(((cipher_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_wpa_oui00))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                cipher_type = (0 as u32);
            } else {
                if ((memcmp(((cipher_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_wpa_oui01))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                    cipher_type = (((1 as i32)) as u32);
                } else {
                    if ((memcmp(((cipher_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_wpa_oui05))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                        cipher_type = (((2 as i32)) as u32);
                    } else {
                        cipher_type = (((255 as i32)) as u32);
                    }
                }
            }
        }
    }
    return cipher_type;
}

// source line 2854
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_translate_wapi_to_csr_auth_type(mut auth_suite: *mut u8) -> u32 {
    let mut auth_type: u32 = 0 as u32;
    if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_wapi_oui01))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
        auth_type = (((12 as i32)) as u32);
    } else {
        if ((memcmp(((auth_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_wapi_oui02))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
            auth_type = (((13 as i32)) as u32);
        } else {
            auth_type = (((255 as i32)) as u32);
        }
    }
    return auth_type;
}

// source line 2869
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_translate_wapi_to_csr_encryption_type(mut cipher_suite: *mut u8) -> u32 {
    let mut cipher_type: u32 = 0 as u32;
    if ((((memcmp(((cipher_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_wapi_oui01))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32)))) || (((memcmp(((cipher_suite) as *const core::ffi::c_void), (((((&raw mut (ccp_wapi_oui02))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))))) {
        cipher_type = (((7 as i32)) as u32);
    } else {
        cipher_type = (((255 as i32)) as u32);
    }
    return cipher_type;
}

// source line 2884
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_convert_ch_width_to_cdp_peer_bw(mut ch_width: u32) -> u32 {
    match ((ch_width) as i128) {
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
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
    }
    return (((8 as i32)) as u32);
}

// source line 2911
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_is_fils_connection(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter) -> bool {
    let mut fils_info: *mut wlan_fils_connection_info = wlan_cm_get_fils_connection_info((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id);
    if !(fils_info).is_null() {
        return (*(fils_info)).is_fils_connection;
    }
    return ((0 as i32)) != 0;
}

// source line 2931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_roam_profile_init(mut link_info: *mut wlan_hdd_link_info) {
    let mut roam_profile: *mut csr_roam_profile = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_profile);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    roam_profile = hdd_roam_profile(link_info);
    qdf_mem_zero(((roam_profile) as *mut core::ffi::c_void), (((216u64)) as u32));
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    ((*(roam_profile)).SSIDs).numOfSSIDs = (0 as u32);
    ((*(roam_profile)).SSIDs).SSIDList = (((&raw mut ((*(sta_ctx)).conn_info).ssid)) as *mut tagCsrSSIDInfo);
    ((*(roam_profile)).BSSIDs).numOfBSSIDs = (0 as u32);
    ((*(roam_profile)).BSSIDs).bssid = (((&raw mut ((*(sta_ctx)).conn_info).bssid)) as *mut qdf_mac_addr);
    ((*(roam_profile)).ChannelInfo).numOfChannels = (0 as u8);
    ((*(roam_profile)).ChannelInfo).freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    (*(roam_profile)).BSSType = (0 as u32);
    (*(roam_profile)).phyMode = (((1024 as i32)) as u32);
    ((*((*(link_info)).adapter)).scan_info).scan_mode = (((1 as i32)) as u32);
    hdd_clear_roam_profile_ie((*(link_info)).adapter);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 2994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_register_cb() -> u32 {
    let mut status: u32 = 0 as u32;
    osif_cm_set_legacy_cb((((&raw mut (osif_ops))) as *mut osif_cm_ops));
    status = osif_cm_register_cb();
    if (((0 as u32)) != (status)) {
        return status;
    }
    return cm_utf_register_os_if_cb();
}

// source line 3007
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cm_unregister_cb() {
    osif_cm_reset_legacy_cb();
}

