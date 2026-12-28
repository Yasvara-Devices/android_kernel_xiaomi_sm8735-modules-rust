// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cfg80211_ftm
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/ftm/src/wlan_cfg80211_ftm.c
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
    pub static wlan_cfg80211_ftm_policy: [nla_policy; 4] = unsafe { { let mut __init: [nla_policy; 4] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((11 as i32)) as u8);
__init[2].len = (((2048 as i32)) as u16);
__init } };
}
use __globals::wlan_cfg80211_ftm_policy;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg80211_ftm_testmode_cmd: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg80211_ftm_testmode_cmd ; .previous");

// source line 41
unsafe extern "C" fn wlan_cfg80211_process_ftm_cmd(mut pdev: *mut wlan_objmgr_pdev, mut tb: *mut *mut nlattr) -> i32 {
    let mut buf_len: i32 = 0 as i32;
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    if (!(!((*(tb).wrapping_offset(((2 as i32)) as isize))).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    buf = nla_data((((*(tb).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
    buf_len = ((nla_len((((*(tb).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as i32);
    if ((buf_len) > ((2048 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    status = ucfg_wlan_ftm_testmode_cmd(pdev, ((buf) as *mut u8), ((buf_len) as u32));
    if (((0 as u32)) != (status)) {
        status = (((8 as i32)) as u32);
    }
    return qdf_status_to_os_return(status);
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_ftm_testmode_cmd(mut pdev: *mut wlan_objmgr_pdev, mut data: *mut core::ffi::c_void, mut len: u32) -> i32 {
    let mut tb: [*mut nlattr; 4] = core::mem::zeroed::<[*mut nlattr; 4]>();
    let mut err: i32 = (0 as i32);
    let mut cmd: i32 = 0 as i32;
    let mut ftm_pdev_obj: *mut wifi_ftm_pdev_priv_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((23 as i32)) as u32))) as *mut wifi_ftm_pdev_priv_obj);
    if (!(!(ftm_pdev_obj).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(ftm_pdev_obj)).cmd_type = (((2 as i32)) as u32);
    err = wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (2 as i32), ((data) as *const nlattr), ((len) as i32), (((&raw const (wlan_cfg80211_ftm_policy))) as *const nla_policy));
    if (err) != 0 {
        return err;
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    cmd = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as i32);
    match ((cmd) as i128) {
        0 => '__kf_sw_1: {
            err = wlan_cfg80211_process_ftm_cmd(pdev, (((&raw mut (tb))) as *mut *mut nlattr));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((2 as i32)).wrapping_neg();
        },
    }
    return err;
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_ftm_rx_event(mut pdev: *mut wlan_objmgr_pdev, mut data: *mut u8, mut len: u32) -> u32 {
    let mut pdev_ospriv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    '__lbl_nla_put_failure: {
        skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        if (((!(!(data).is_null()))) || ((!((len) != 0)))) {
            return (((4 as i32)) as u32);
        }
        pdev_ospriv = wlan_pdev_get_ospriv(pdev);
        if (!(!(pdev_ospriv).is_null())) {
            return (((4 as i32)) as u32);
        }
        skb = cfg80211_testmode_alloc_event_skb((*(pdev_ospriv)).wiphy, ((len) as i32), (2080 as u32));
        if (!(!(skb).is_null())) {
            return (((2 as i32)) as u32);
        }
        if (((nla_put_u32(skb, (1 as i32), (0 as u32))) != 0) || ((nla_put(skb, (2 as i32), ((len) as i32), ((data) as *const core::ffi::c_void))) != 0)) {
            break '__lbl_nla_put_failure;
        }
        cfg80211_testmode_event(skb, (2080 as u32));
        return (0 as u32);
    } // label: nla_put_failure
    qdf_nbuf_free(skb);
    return (((4 as i32)) as u32);
    0 as u32
}

