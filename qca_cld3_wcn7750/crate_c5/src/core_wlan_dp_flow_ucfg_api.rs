// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_flow_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/src/wlan_dp_flow_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 22
#[inline(always)]
unsafe extern "C" fn ucfg_dp_update_sawf_metadata(mut dp_intf: *mut wlan_dp_intf, mut nbuf: *mut sk_buff) {
    wlan_dp_sawfish_update_metadata(dp_intf, nbuf);
    return;
}

// source line 47
#[inline(always)]
unsafe extern "C" fn ucfg_dp_update_lapb_metadata(mut dp_intf: *mut wlan_dp_intf, mut nbuf: *mut sk_buff) {
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_fim_update_metadata(mut nbuf: *mut sk_buff, mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    if core::hint::unlikely((!(!(vdev).is_null()))) {
        return;
    }
    dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_fim_update_metadata\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    if core::hint::unlikely((!(!(dp_intf).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP interface not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_fim_update_metadata\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    ucfg_dp_update_sawf_metadata(dp_intf, nbuf);
    ucfg_dp_update_lapb_metadata(dp_intf, nbuf);
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_fim_display_hash_table(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_fim_display_hash_table\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    if core::hint::unlikely((!(!(dp_intf).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP interface not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_fim_display_hash_table\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_fim_display_hash_table(dp_intf);
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_fim_display_stats(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_fim_display_stats\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    if core::hint::unlikely((!(!(dp_intf).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP interface not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_fim_display_stats\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_fim_display_stats(dp_intf);
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_fim_clear_stats(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_fim_clear_stats\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    if core::hint::unlikely((!(!(dp_intf).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP interface not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_fim_clear_stats\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_fim_clear_stats(dp_intf);
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_fim_clear_hash_table(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_fim_clear_hash_table\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    if core::hint::unlikely((!(!(dp_intf).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP interface not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_fim_clear_hash_table\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_fim_clear_hash_table(dp_intf);
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_fpm_check_tid_override_tagged(mut nbuf: *mut sk_buff) -> bool {
    return fpm_check_tid_override_tagged(nbuf);
}

// source line 174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fpm_policy_get_ctx_by_vdev(mut vdev: *mut wlan_objmgr_vdev) -> *mut fpm_table {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_fpm_policy_get_ctx_by_vdev\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut fpm_table);
    }
    dp_intf = (*(dp_link)).dp_intf;
    if core::hint::unlikely((!(!(dp_intf).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP interface not found\0".as_ptr()) as *const u8), ((b"ucfg_fpm_policy_get_ctx_by_vdev\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut fpm_table);
    }
    return (*(dp_intf)).fpm_ctx;
}

// source line 195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fpm_policy_update(mut fpm: *mut fpm_table, mut policy: *mut dp_policy) -> u32 {
    return fpm_policy_update(fpm, policy);
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fpm_policy_add(mut fpm: *mut fpm_table, mut policy: *mut dp_policy) -> u32 {
    return fpm_policy_add(fpm, policy);
}

// source line 206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fpm_policy_rem(mut fpm: *mut fpm_table, mut policy_id: u64) -> u32 {
    return fpm_policy_rem(fpm, policy_id);
}

// source line 212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_fpm_policy_get(mut fpm: *mut fpm_table, mut policies: *mut dp_policy, mut max_count: u8) -> u8 {
    return fpm_policy_get(fpm, policies, max_count);
}

// source line 218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_dp_fpm_display_policy(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    if core::hint::unlikely((!(!(dp_link).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_fpm_display_policy\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    if core::hint::unlikely((!(!(dp_intf).is_null()))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP interface not found\0".as_ptr()) as *const u8), ((b"ucfg_dp_fpm_display_policy\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    dp_fpm_display_policy(dp_intf);
}

