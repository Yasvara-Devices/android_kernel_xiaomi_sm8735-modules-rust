// ===========================================================================
// LAYER 1: Module Core Logic — wlan_ftm_ucfg_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/ftm/dispatcher/src/wlan_ftm_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wlan_ftm_testmode_cmd(mut pdev: *mut wlan_objmgr_pdev, mut data: *mut u8, mut len: u32) -> u32 {
    let mut ftm_pdev_obj: *mut wifi_ftm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_ftm_pdev_priv_obj);
    let mut pdev_id: u8 = 0 as u8;
    ftm_pdev_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((23 as i32)) as u32))) as *mut wifi_ftm_pdev_priv_obj);
    if (!(!(ftm_pdev_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    (*(ftm_pdev_obj)).length = (0 as u64);
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    return wlan_ftm_cmd_send(pdev, data, len, pdev_id);
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_ftm_process_utf_event(mut pdev: *mut wlan_objmgr_pdev, mut event_buf: *mut u8, mut len: u32) -> u32 {
    let mut ftm_pdev_obj: *mut wifi_ftm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_ftm_pdev_priv_obj);
    let mut utf_datalen: u32 = 0 as u32;
    let mut utf_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut seghdr_info: ftm_seg_hdr_info = core::mem::zeroed::<ftm_seg_hdr_info>();
    let mut total_segments: u8 = 0 as u8;
    let mut current_seq: u8 = 0 as u8;
    ftm_pdev_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((23 as i32)) as u32))) as *mut wifi_ftm_pdev_priv_obj);
    if (!(!(ftm_pdev_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    utf_data = event_buf;
    seghdr_info = (*(((event_buf) as *mut ftm_seg_hdr_info)));
    (*(ftm_pdev_obj)).current_seq = (((((seghdr_info).segment_info) & ((((15 as i32)) as u32)))) as u8);
    current_seq = (((((seghdr_info).segment_info) & ((((15 as i32)) as u32)))) as u8);
    total_segments = (((((((seghdr_info).segment_info) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u8);
    utf_datalen = ((((((len) as u64)).wrapping_sub((16u64)))) as u32);
    if ((((current_seq) as i32)) == ((0 as i32))) {
        (*(ftm_pdev_obj)).expected_seq = (0 as u8);
        (*(ftm_pdev_obj)).offset = (0 as u64);
    } else {
        if (((((*(ftm_pdev_obj)).expected_seq) as i32)) != (((current_seq) as i32))) {
        }
    }
    if ((((len) > ((((2048 as i32)) as u32)))) || ((((*(ftm_pdev_obj)).offset) > ((((((((2048 as i32)) as u32)).wrapping_sub(utf_datalen))) as u64))))) {
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy((((((((*(ftm_pdev_obj)).data).wrapping_offset(((*(ftm_pdev_obj)).offset) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((((((utf_data).wrapping_offset(((16u64)) as isize))) as *mut u8)) as *const core::ffi::c_void), utf_datalen);
    (*(ftm_pdev_obj)).offset = (((*(ftm_pdev_obj)).offset).wrapping_add(((utf_datalen) as u64)));
    { let __lp = ((&raw mut (*(ftm_pdev_obj)).expected_seq)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((((*(ftm_pdev_obj)).expected_seq) as i32)) == (((total_segments) as i32))) {
        if (((*(ftm_pdev_obj)).offset) != ((((seghdr_info).len) as u64))) {
        }
        (*(ftm_pdev_obj)).length = (*(ftm_pdev_obj)).offset;
        if (((*(ftm_pdev_obj)).cmd_type) == ((((2 as i32)) as u32))) {
            if ((wlan_cfg80211_ftm_rx_event(pdev, (*(ftm_pdev_obj)).data, (((*(ftm_pdev_obj)).length) as u32))) != ((0 as u32))) {
                return (((16 as i32)) as u32);
            }
            (*(ftm_pdev_obj)).cmd_type = (((3 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_wlan_ftm_testmode_rsp(mut pdev: *mut wlan_objmgr_pdev, mut data: *mut u8) -> u32 {
    let mut ftm_pdev_obj: *mut wifi_ftm_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_ftm_pdev_priv_obj);
    let mut len: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    ftm_pdev_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((23 as i32)) as u32))) as *mut wifi_ftm_pdev_priv_obj);
    if (!(!(ftm_pdev_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    if ((*(ftm_pdev_obj)).length) != 0 {
        len = ((data) as *mut u32);
        (*(len)) = (((*(ftm_pdev_obj)).length) as u32);
        qdf_mem_copy((((data).wrapping_offset(((4 as i32)) as isize)) as *mut core::ffi::c_void), (((*(ftm_pdev_obj)).data) as *const core::ffi::c_void), (((*(ftm_pdev_obj)).length) as u32));
        (*(ftm_pdev_obj)).length = (0 as u64);
        return (0 as u32);
    }
    return (((16 as i32)) as u32);
}

