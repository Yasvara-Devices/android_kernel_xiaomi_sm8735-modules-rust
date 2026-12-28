// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cfg80211_wifi_pos
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wifi_pos/src/wlan_cfg80211_wifi_pos.c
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
    pub static mut wlan_extended_caps_iface: [u8; 12] = unsafe { { let mut __init: [u8; 12] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut wlan_extended_caps_iface_mask: [u8; 12] = unsafe { { let mut __init: [u8; 12] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut iftype_ext_cap: wiphy_iftype_ext_capab = unsafe { core::mem::zeroed() };
}
pub use __globals::wlan_extended_caps_iface;
pub use __globals::wlan_extended_caps_iface_mask;
pub use __globals::iftype_ext_cap;

// source line 90
unsafe extern "C" fn wlan_wifi_pos_cfg80211_set_auth_deauth_random_ta_flag(mut wiphy: *mut wiphy, mut psoc: *mut wlan_objmgr_psoc) {
}

// source line 105
unsafe extern "C" fn wlan_wifi_pos_get_rsta_11az_ranging_cap(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return ucfg_wifi_pos_get_rsta_11az_ranging_cap();
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_wifi_pos_cfg80211_set_wiphy_ext_feature(mut wiphy: *mut wiphy, mut psoc: *mut wlan_objmgr_psoc) {
    let mut enable_rsta_11az_ranging: u32 = wlan_wifi_pos_get_rsta_11az_ranging_cap(psoc);
    if (!((enable_rsta_11az_ranging) != 0)) {
        return;
    }
    if (((((enable_rsta_11az_ranging) & ((((1 as i32)) as u32)))) != 0) && ((((wlan_psoc_nif_fw_ext_cap_get(psoc, (2147483648 as u32))) as i32)) != 0)) {
        { let __lp = ((((((&raw mut (wlan_extended_caps_iface))) as *mut u8)).wrapping_offset(((11 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (wlan_extended_caps_iface_mask))) as *mut u8)).wrapping_offset(((11 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u8))); *__lp = __nv; __nv };
    }
    if (((((enable_rsta_11az_ranging) & ((((2 as i32)) as u32)))) != 0) && ((((((wlan_psoc_nif_fw_ext2_cap_get(psoc, (((1 as i32)) as u32))) as i32)) != 0) || ((((wlan_psoc_nif_fw_ext2_cap_get(psoc, (((512 as i32)) as u32))) as i32)) != 0)))) {
        { let __lp = ((((((&raw mut (wlan_extended_caps_iface))) as *mut u8)).wrapping_offset(((11 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((8 as u64)) as u8))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (wlan_extended_caps_iface_mask))) as *mut u8)).wrapping_offset(((11 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((8 as u64)) as u8))); *__lp = __nv; __nv };
    }
    wlan_wifi_pos_cfg80211_set_auth_deauth_random_ta_flag(wiphy, psoc);
    (iftype_ext_cap).iftype = (((3 as i32)) as u32);
    { { { { let __lp = ((&raw mut (iftype_ext_cap).extended_capabilities)) as *mut *const u8; let __v: *const u8 = (((((&raw mut (wlan_extended_caps_iface))) as *mut u8)) as *const u8); *__lp = __v; __v }; { let __lp = ((&raw mut (iftype_ext_cap).extended_capabilities_mask)) as *mut *const u8; let __v: *const u8 = (((((&raw mut (wlan_extended_caps_iface_mask))) as *mut u8)) as *const u8); *__lp = __v; __v } }; { let __lp = ((&raw mut (iftype_ext_cap).extended_capabilities_len)) as *mut u8; let __v: u8 = (((12 as u64)) as u8); *__lp = __v; __v } }; { let __lp = ((&raw mut (*(wiphy)).num_iftype_ext_capab)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v } };
    (*(wiphy)).iftype_ext_capab = (((((&raw mut (iftype_ext_cap))) as *mut wiphy_iftype_ext_capab)) as *const wiphy_iftype_ext_capab);
    { let __lp = ((&raw mut (*(wiphy)).num_iftype_ext_capab)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 173
unsafe extern "C" fn wlan_wifi_pos_set_feature_flags(mut feature_flags: *mut u8, mut feature: u32) {
    let mut index: u32 = 0 as u32;
    let mut bit_mask: u8 = 0 as u8;
    index = { let __a: u32 = feature; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    bit_mask = (((((1 as i32)) << (({ let __a: u32 = feature; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32))) as u8);
    { let __lp = (((feature_flags).wrapping_offset((index) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | (((((bit_mask) as i32)) as u8))); *__lp = __nv; __nv };
}

// source line 194
unsafe extern "C" fn wlan_wifi_pos_get_rsta_11az_ranging_and_sec_ltf_support(mut psoc: *mut wlan_objmgr_psoc, mut enable_rsta_11az_ranging: *mut bool, mut rsta_secure_ltf_support: *mut bool) {
    (*(enable_rsta_11az_ranging)) = (ucfg_wifi_pos_get_rsta_11az_ranging_cap()) != 0;
    (*(rsta_secure_ltf_support)) = ((((((*(enable_rsta_11az_ranging))) as i32)) != 0) && ((((wifi_pos_get_rsta_sec_ltf_cap()) as i32)) != 0));
}

// source line 224
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_wifi_pos_cfg80211_set_features(mut psoc: *mut wlan_objmgr_psoc, mut feature_flags: *mut u8) {
    let mut rsta_secure_ltf_support: bool = ((0 as i32)) != 0;
    let mut enable_rsta_11az_ranging: bool = ((0 as i32)) != 0;
    wlan_wifi_pos_get_rsta_11az_ranging_and_sec_ltf_support(psoc, (((&raw mut (enable_rsta_11az_ranging))) as *mut bool), (((&raw mut (rsta_secure_ltf_support))) as *mut bool));
    if (wlan_psoc_nif_fw_ext2_cap_get(psoc, (((4 as i32)) as u32))) != 0 {
        wlan_wifi_pos_set_feature_flags(feature_flags, (((16 as i32)) as u32));
        if rsta_secure_ltf_support {
            wlan_wifi_pos_set_feature_flags(feature_flags, (((17 as i32)) as u32));
        }
    }
    if (wlan_psoc_nif_fw_ext2_cap_get(psoc, (((2 as i32)) as u32))) != 0 {
        wlan_wifi_pos_set_feature_flags(feature_flags, (((20 as i32)) as u32));
        if rsta_secure_ltf_support {
            wlan_wifi_pos_set_feature_flags(feature_flags, (((21 as i32)) as u32));
        }
    }
}

