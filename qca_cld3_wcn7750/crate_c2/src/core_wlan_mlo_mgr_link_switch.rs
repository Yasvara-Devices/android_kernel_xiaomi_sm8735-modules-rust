// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mlo_mgr_link_switch
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/src/wlan_mlo_mgr_link_switch.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 36
unsafe extern "C" fn mlo_mgr_update_link_rej_mac_addr_resp(mut vdev: *mut wlan_objmgr_vdev, mut link_rej_info: *mut wlan_mlo_link_reject_req) -> u32 {
    let mut g_mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    let mut status: u32 = (((4 as i32)) as u32);
    if (!(!(g_mlo_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: global mlo ctx NULL\0".as_ptr()) as *const u8), ((b"mlo_mgr_update_link_rej_mac_addr_resp\0".as_ptr()) as *const u8));
        return status;
    }
    status = (((*((*(g_mlo_ctx)).osif_ops)).mlo_mgr_osif_link_rej_update_mac_addr).unwrap_unchecked())((*(link_rej_info)).rej_ieee_link_id, (*(link_rej_info)).acc_ieee_link_id, (*(link_rej_info)).vdev_id);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"VDEV %d OSIF MAC addr update failed %d\0".as_ptr()) as *const u8), (((*(link_rej_info)).vdev_id) as i32), status);
        return status;
    }
    return (0 as u32);
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_update_link_status_code(mut vdev: *mut wlan_objmgr_vdev, mut link_id: u8, mut status_code: u32) {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        return;
    }
    link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev)).mlo_dev_ctx, ((link_id) as i32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link info not found for link id %d\0".as_ptr()) as *const u8), ((b"mlo_mgr_update_link_status_code\0".as_ptr()) as *const u8), ((link_id) as i32));
        return;
    }
    (*(link_info)).link_status_code = status_code;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Update status code info for link_id: %d, vdev_id:%d, link_status_code: %d\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32), (((*(link_info)).vdev_id) as i32), (*(link_info)).link_status_code);
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_update_link_info_mac_addr(mut vdev: *mut wlan_objmgr_vdev, mut ml_mac_update: *mut wlan_mlo_link_mac_update) {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut link_info_iter: u8 = 0 as u8;
    let mut link_mac_info: *mut mlo_vdev_link_mac_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_vdev_link_mac_info);
    if (((((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null()))))) || ((!(!(ml_mac_update).is_null())))) {
        return;
    }
    link_mac_info = (((((((&raw mut (*(ml_mac_update)).link_mac_info)) as *mut mlo_vdev_link_mac_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_vdev_link_mac_info);
    link_info = (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
    {
        link_info_iter = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info_iter; let __nv = (__old).wrapping_add(1); link_info_iter = __nv; __old }; }
            if !(((((link_info_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            qdf_mem_copy((((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(link_mac_info)).link_mac_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            (*(link_info)).vdev_id = (*(link_mac_info)).vdev_id;
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Update STA Link info for vdev_id %d, link_addr:%pM\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8));
            { let __old = link_mac_info; let __nv = (__old).wrapping_offset(1); link_mac_info = __nv; __old };
            { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
        }
    }
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_update_ap_link_info(mut vdev: *mut wlan_objmgr_vdev, mut link_id: u8, mut ap_link_addr: *mut u8, mut channel: wlan_channel) {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut link_info_iter: u8 = 0 as u8;
    let mut link_exist: bool = ((0 as i32)) != 0;
    if (((((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null()))))) || ((!(!(ap_link_addr).is_null())))) {
        return;
    }
    link_info = (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
    {
        link_info_iter = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info_iter; let __nv = (__old).wrapping_add(1); link_info_iter = __nv; __old }; }
            if !(((((link_info_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if qdf_is_macaddr_equal((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((((ap_link_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                link_exist = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
            { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
        }
    }
    if (!(link_exist)) {
        link_info = (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
        {
            link_info_iter = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = link_info_iter; let __nv = (__old).wrapping_add(1); link_info_iter = __nv; __old }; }
                if !(((((link_info_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_2; }
                if qdf_is_macaddr_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                    break '__kf_loop_2;
                }
                { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
            }
        }
    }
    if ((((link_info_iter) as i32)) == ((3 as i32))) {
        return;
    }
    qdf_mem_copy((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((ap_link_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((*(link_info)).link_chan_info) as *mut core::ffi::c_void), (((((&raw mut (channel))) as *mut wlan_channel)) as *const core::ffi::c_void), (((40u64)) as u32));
    (*(link_info)).link_status_flags = (0 as u64);
    (*(link_info)).link_id = link_id;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Update AP Link info for link_id: %d, freq: %d, vdev_id:%d, link_addr:%pM\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32), (((*((*(link_info)).link_chan_info)).ch_freq) as i32), (((*(link_info)).vdev_id) as i32), (((&raw mut ((*(link_info)).ap_link_addr).bytes)) as *mut u8));
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_get_ap_link_info(mut vdev: *mut wlan_objmgr_vdev, mut ap_link_addr: *mut qdf_mac_addr) -> *mut mlo_link_info {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut link_info_iter: u8 = 0 as u8;
    if (((((((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null()))))) || ((!(!(ap_link_addr).is_null()))))) || ((((qdf_is_macaddr_zero(((ap_link_addr) as *const qdf_mac_addr))) as i32)) != 0)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    }
    link_info = (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
    {
        link_info_iter = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info_iter; let __nv = (__old).wrapping_add(1); link_info_iter = __nv; __old }; }
            if !(((((link_info_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if qdf_is_macaddr_equal((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((ap_link_addr) as *const qdf_mac_addr)) {
                return link_info;
            }
            { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
}

// source line 182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_clear_ap_link_info(mut vdev: *mut wlan_objmgr_vdev, mut ap_link_addr: *mut qdf_mac_addr) {
    let mut link_info: *mut mlo_link_info = mlo_mgr_get_ap_link_info(vdev, ap_link_addr);
    if (!(!(link_info).is_null())) {
        return;
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Clear AP link info for link_id: %d, vdev_id:%d, link_addr:%pM\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32), (((*(link_info)).vdev_id) as i32), (((&raw mut ((*(link_info)).ap_link_addr).bytes)) as *mut u8));
    qdf_zero_macaddr((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr));
    qdf_mem_zero((((*(link_info)).link_chan_info) as *mut core::ffi::c_void), (((40u64)) as u32));
    (*(link_info)).link_id = (((255 as i32)) as u8);
    (*(link_info)).link_status_flags = (0 as u64);
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_update_ap_channel_info(mut vdev: *mut wlan_objmgr_vdev, mut link_id: u8, mut ap_link_addr: *mut u8, mut channel: wlan_channel) {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    if (((((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null()))))) || ((!(!(ap_link_addr).is_null())))) {
        return;
    }
    link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev)).mlo_dev_ctx, ((link_id) as i32));
    if (!(!(link_info).is_null())) {
        return;
    }
    qdf_mem_copy((((*(link_info)).link_chan_info) as *mut core::ffi::c_void), (((((&raw mut (channel))) as *mut wlan_channel)) as *const core::ffi::c_void), (((40u64)) as u32));
    __qdf_trace_noop((((143 as i32)) as u32), ((b"update AP channel info link_id: %d, vdev_id:%d, link_addr:%pM\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32), (((*(link_info)).vdev_id) as i32), (((&raw mut ((*(link_info)).ap_link_addr).bytes)) as *mut u8));
    __qdf_trace_noop((((143 as i32)) as u32), ((b"ch_freq: %d, freq1: %d, freq2: %d, phy_mode: %d, c_width:%d\0".as_ptr()) as *const u8), (((*((*(link_info)).link_chan_info)).ch_freq) as i32), (*((*(link_info)).link_chan_info)).ch_cfreq1, (*((*(link_info)).link_chan_info)).ch_cfreq2, (*((*(link_info)).link_chan_info)).ch_phymode, (*((*(link_info)).link_chan_info)).ch_width);
}

// source line 229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_update_link_info_reset(mut psoc: *mut wlan_objmgr_psoc, mut ml_dev: *mut wlan_mlo_dev_context) {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut link_info_iter: u8 = 0 as u8;
    if (!(!(ml_dev).is_null())) {
        return;
    }
    link_info = (((((((&raw mut (*((*(ml_dev)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
    {
        link_info_iter = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info_iter; let __nv = (__old).wrapping_add(1); link_info_iter = __nv; __old }; }
            if !(((((link_info_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if (((!(qdf_is_macaddr_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))))) && ((!(qdf_is_macaddr_zero((((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
                wlan_crypto_free_key_by_link_id(psoc, (((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr), (*(link_info)).link_id);
            }
            qdf_mem_zero((((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_zero((((*(link_info)).link_chan_info) as *mut core::ffi::c_void), (((40u64)) as u32));
            (*(link_info)).vdev_id = (((255 as i32)) as u8);
            (*(link_info)).link_id = (((255 as i32)) as u8);
            (*(link_info)).link_status_flags = (0 as u64);
            { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
        }
    }
}

// source line 259
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_reset_ap_link_info(mut vdev: *mut wlan_objmgr_vdev) {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut link_info_iter: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (((((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null()))))) || ((!(!((*((*(vdev)).mlo_dev_ctx)).link_ctx).is_null())))) {
        return;
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc NULL\0".as_ptr()) as *const u8), ((b"mlo_mgr_reset_ap_link_info\0".as_ptr()) as *const u8));
        return;
    }
    link_info = (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
    {
        link_info_iter = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info_iter; let __nv = (__old).wrapping_add(1); link_info_iter = __nv; __old }; }
            if !(((((link_info_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if (((!(qdf_is_macaddr_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))))) && ((!(qdf_is_macaddr_zero((((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
                wlan_crypto_free_key_by_link_id(psoc, (((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr), (*(link_info)).link_id);
            }
            qdf_mem_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
            qdf_mem_zero((((*(link_info)).link_chan_info) as *mut core::ffi::c_void), (((40u64)) as u32));
            (*(link_info)).link_id = (((255 as i32)) as u8);
            (*(link_info)).bpcc = (0 as u8);
            (*(link_info)).link_status_flags = (0 as u64);
            (*(link_info)).is_link_active = ((0 as i32)) != 0;
            { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
        }
    }
}

// source line 296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_get_ap_link(mut vdev: *mut wlan_objmgr_vdev) -> *mut mlo_link_info {
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    }
    return (((((((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
}

// source line 305
unsafe extern "C" fn mlo_mgr_alloc_link_info_wmi_chan(mut ml_dev: *mut wlan_mlo_dev_context) {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut link_info_iter: u8 = 0 as u8;
    if (!(!(ml_dev).is_null())) {
        return;
    }
    link_info = (((((((&raw mut (*((*(ml_dev)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
    {
        link_info_iter = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info_iter; let __nv = (__old).wrapping_add(1); link_info_iter = __nv; __old }; }
            if !(((((link_info_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            (*(link_info)).link_chan_info = ((__qdf_mem_malloc((40u64), ((b"mlo_mgr_alloc_link_info_wmi_chan\0".as_ptr()) as *const u8), (((317 as i32)) as u32))) as *mut wlan_channel);
            if (!(!((*(link_info)).link_chan_info).is_null())) {
                return;
            }
            { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
        }
    }
}

// source line 325
unsafe extern "C" fn mlo_mgr_free_link_info_wmi_chan(mut ml_dev: *mut wlan_mlo_dev_context) {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut link_info_iter: u8 = 0 as u8;
    if (!(!(ml_dev).is_null())) {
        return;
    }
    link_info = (((((((&raw mut (*((*(ml_dev)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
    {
        link_info_iter = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info_iter; let __nv = (__old).wrapping_add(1); link_info_iter = __nv; __old }; }
            if !(((((link_info_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if !((*(link_info)).link_chan_info).is_null() {
                __qdf_mem_free((((*(link_info)).link_chan_info) as *mut core::ffi::c_void));
            }
            { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
        }
    }
}

// source line 344
unsafe extern "C" fn mlo_mgr_update_link_vdev_id(mut vdev: *mut wlan_objmgr_vdev, mut accepted_link_id: u8, mut rejected_link_id: u8) {
    let mut accepted_link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut rejected_link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut vdev_id: u8 = 0 as u8;
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        return;
    }
    accepted_link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev)).mlo_dev_ctx, ((accepted_link_id) as i32));
    if (!(!(accepted_link_info).is_null())) {
        return;
    }
    rejected_link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev)).mlo_dev_ctx, ((rejected_link_id) as i32));
    if (!(!(rejected_link_info).is_null())) {
        return;
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Accepted vdev id %d rejected vdev id %d \0".as_ptr()) as *const u8), (((*(accepted_link_info)).vdev_id) as i32), (((*(rejected_link_info)).vdev_id) as i32));
    if (((((((*(accepted_link_info)).vdev_id) as i32)) == ((255 as i32)))) && ((((((*(rejected_link_info)).vdev_id) as i32)) != ((255 as i32))))) {
        vdev_id = (*(accepted_link_info)).vdev_id;
        (*(accepted_link_info)).vdev_id = (*(rejected_link_info)).vdev_id;
        (*(rejected_link_info)).vdev_id = vdev_id;
        (*(rejected_link_info)).link_id = (((255 as i32)) as u8);
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Updated accepted vdev id %d rejected vdev id %d \0".as_ptr()) as *const u8), (((*(accepted_link_info)).vdev_id) as i32), (((*(rejected_link_info)).vdev_id) as i32));
}

// source line 389
unsafe extern "C" fn mlo_mgr_clear_rejected_partner_info(mut vdev: *mut wlan_objmgr_vdev, mut ml_partner_info: *mut mlo_partner_info, mut rejected_ap_link_addr: *mut u8) {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut partner_info: *mut mlo_partner_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_partner_info);
    let mut i: u8 = 0 as u8;
    let mut rejected_link_count: u8 = (0 as u8);
    if (((((((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null()))))) || ((!(!((*((*(vdev)).mlo_dev_ctx)).sta_ctx).is_null()))))) || ((!(!(rejected_ap_link_addr).is_null())))) {
        return;
    }
    partner_info = (((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).sta_ctx)).ml_partner_info)) as *mut mlo_partner_info);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(partner_info)).num_partner_links) as i32)))) { break '__kf_loop_1; }
            link_info = (((((((&raw mut (*(partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))) as *mut mlo_link_info);
            if (!(!(link_info).is_null())) {
                qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link_info null\0".as_ptr()) as *const u8), ((b"mlo_mgr_clear_rejected_partner_info\0".as_ptr()) as *const u8));
                continue '__kf_loop_1;
            }
            if qdf_is_macaddr_equal(((((rejected_ap_link_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"Clear AP partner for link_id: %d, link_addr:%pM\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32), (((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8));
                mlo_mgr_clear_ap_link_info(vdev, (((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr));
                qdf_zero_macaddr((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr));
                (*(link_info)).link_id = (((255 as i32)) as u8);
                (*(link_info)).link_status_flags = (0 as u64);
                { let __old = rejected_link_count; let __nv = (__old).wrapping_add(1); rejected_link_count = __nv; __old };
            }
        }
    }
    { let __lp = ((&raw mut (*(ml_partner_info)).num_partner_links)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_sub(((((rejected_link_count) as i32)) as u8)); *__lp = __nv; __nv };
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Updated ml partner links %d\0".as_ptr()) as *const u8), (((*(ml_partner_info)).num_partner_links) as i32));
}

// source line 437
unsafe extern "C" fn mlo_mgr_get_rejected_links_info(mut vdev: *mut wlan_objmgr_vdev, mut ml_partner_info: *mut mlo_partner_info, mut rej_links: *mut wlan_rejected_links_info) {
    let mut i: u8 = 0 as u8;
    let mut link_cnt: u8 = 0 as u8;
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    if (((((((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null()))))) || ((!(!(ml_partner_info).is_null()))))) || ((!(!(rej_links).is_null())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"mlo_mgr_get_rejected_links_info\0".as_ptr()) as *const u8));
        return;
    }
    if (!(((*(ml_partner_info)).num_partner_links) != 0)) {
        return;
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    {
        { { let __v: u8 = (0 as u8); i = __v; __v }; { let __v: u8 = (0 as u8); link_cnt = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as i32)) < ((((*(ml_partner_info)).num_partner_links) as i32)))) && (((((link_cnt) as i32)) < ((((*(ml_partner_info)).num_partner_links) as i32)))))) { break '__kf_loop_1; }
            link_info = mlo_mgr_get_ap_link_by_link_id(mlo_dev_ctx, ((((*((((&raw mut (*(ml_partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_id) as i32));
            if (((!(!(link_info).is_null()))) || ((!(((*(link_info)).link_status_code) != 0)))) {
                continue '__kf_loop_1;
            }
            { let __lp = ((&raw mut (*(rej_links)).num_rej_link_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*((((&raw mut (*(rej_links)).rejected_link_ids)) as *mut u8)).wrapping_offset((link_cnt) as isize)) = (*(link_info)).link_id;
            { let __old = link_cnt; let __nv = (__old).wrapping_add(1); link_cnt = __nv; __old };
        }
    }
}

// source line 469
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_check_if_all_partner_links_rejected(mut vdev: *mut wlan_objmgr_vdev, mut resp: *mut wlan_cm_connect_resp) {
    let mut link_idx: u8 = 0 as u8;
    let mut rejected_link_cnt: u8 = (0 as u8);
    let mut ml_parnter_info: *mut mlo_partner_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_partner_info);
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    if (((!(!(vdev).is_null()))) || ((!(!(resp).is_null())))) {
        return;
    }
    if (((0 as u32)) != ((*(resp)).connect_status)) {
        return;
    }
    ml_parnter_info = (((&raw mut (*(resp)).ml_parnter_info)) as *mut mlo_partner_info);
    {
        link_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_idx; let __nv = (__old).wrapping_add(1); link_idx = __nv; __old }; }
            if !(((((link_idx) as i32)) < ((((*(ml_parnter_info)).num_partner_links) as i32)))) { break '__kf_loop_1; }
            link_info = (((((((&raw mut (*(ml_parnter_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((link_idx) as isize))) as *mut mlo_link_info);
            if ((*(link_info)).link_status_code) != 0 {
                { let __old = rejected_link_cnt; let __nv = (__old).wrapping_add(1); rejected_link_cnt = __nv; __old };
            }
        }
    }
    if ((((rejected_link_cnt) as i32)) == ((((*(ml_parnter_info)).num_partner_links) as i32))) {
        mlo_mgr_find_and_clear_rejected_links(vdev, (((15 as i32)) as u8), ml_parnter_info);
    }
}

// source line 495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_find_and_clear_rejected_links(mut vdev: *mut wlan_objmgr_vdev, mut partner_link_id: u8, mut ml_partner_info: *mut mlo_partner_info) {
    let mut rej_links: wlan_rejected_links_info = { let mut __init: wlan_rejected_links_info = core::mem::zeroed();
__init.num_rej_link_cnt = (0 as u8);
__init };
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut i: u8 = 0 as u8;
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev is null\0".as_ptr()) as *const u8), ((b"mlo_mgr_find_and_clear_rejected_links\0".as_ptr()) as *const u8));
        return;
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ml dev ctx is null\0".as_ptr()) as *const u8), ((b"mlo_mgr_find_and_clear_rejected_links\0".as_ptr()) as *const u8));
        return;
    }
    mlo_mgr_get_rejected_links_info(vdev, ml_partner_info, (((&raw mut (rej_links))) as *mut wlan_rejected_links_info));
    if (!(((rej_links).num_rej_link_cnt) != 0)) {
        return;
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Rejected link cnt %d\0".as_ptr()) as *const u8), (((rej_links).num_rej_link_cnt) as i32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((rej_links).num_rej_link_cnt) as i32)))) { break '__kf_loop_1; }
            link_info = mlo_mgr_get_ap_link_by_link_id(mlo_dev_ctx, (((*((((&raw mut (rej_links).rejected_link_ids)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
            if (!(!(link_info).is_null())) {
                continue '__kf_loop_1;
            }
            mlo_mgr_link_rejection_handler(vdev, link_info, (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info), ((0 as i32)) != 0);
        }
    }
    { let __lp = ((&raw mut (*(ml_partner_info)).num_partner_links)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_sub((((((rej_links).num_rej_link_cnt) as i32)) as u8)); *__lp = __nv; __nv };
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Updated Partner link num %d\0".as_ptr()) as *const u8), (((*(ml_partner_info)).num_partner_links) as i32));
}

// source line 538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_rejection_handler(mut vdev: *mut wlan_objmgr_vdev, mut rejected_link_info: *mut mlo_link_info, mut accepted_link_info: *mut mlo_link_info, mut is_non_standby_link: bool) {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut ap_info: reject_ap_info = core::mem::zeroed::<reject_ap_info>();
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut link_rej_req: *mut wlan_mlo_link_reject_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_reject_req);
    let mut status: u32 = 0 as u32;
    let mut ml_partner_info: *mut mlo_partner_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_partner_info);
    if (((!(!(vdev).is_null()))) || ((!(!(rejected_link_info).is_null())))) {
        return;
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (((!(!(mlo_dev_ctx).is_null()))) || ((!(!((*(mlo_dev_ctx)).sta_ctx).is_null())))) {
        return;
    }
    if (((((is_non_standby_link) as i32)) != 0) && (!(accepted_link_info).is_null())) {
        link_rej_req = (((&raw mut (*((*(mlo_dev_ctx)).link_ctx)).link_rej_req)) as *mut wlan_mlo_link_reject_req);
        (*(link_rej_req)).rej_ieee_link_id = (*(rejected_link_info)).link_id;
        (*(link_rej_req)).rej_ap_link_addr = (*(rejected_link_info)).ap_link_addr;
        (*(link_rej_req)).acc_ieee_link_id = (*(accepted_link_info)).link_id;
        (*(link_rej_req)).acc_ap_link_addr = (*(accepted_link_info)).ap_link_addr;
        (*(link_rej_req)).link_reject_update_in_progress = ((1 as i32)) != 0;
        (*(link_rej_req)).vdev_id = wlan_vdev_get_id(vdev);
        wlan_vdev_mlme_set_mlo_link_rejection_in_progress(vdev);
        wlan_vdev_mlme_send_set_mac_addr((*(accepted_link_info)).link_addr, (*(mlo_dev_ctx)).mld_addr, vdev);
        if (((((((*(accepted_link_info)).vdev_id) as i32)) == ((255 as i32)))) && ((((((*(rejected_link_info)).vdev_id) as i32)) != ((255 as i32))))) {
            mlo_mgr_update_link_vdev_id(vdev, (*(accepted_link_info)).link_id, (*(rejected_link_info)).link_id);
        }
        wlan_vdev_mlme_set_macaddr(vdev, (((&raw mut ((*(accepted_link_info)).link_addr).bytes)) as *mut u8));
        wlan_vdev_mlme_set_linkaddr(vdev, (((&raw mut ((*(accepted_link_info)).link_addr).bytes)) as *mut u8));
        status = ucfg_dp_update_link_mac_addr(vdev, (((&raw mut (*(accepted_link_info)).link_addr)) as *mut qdf_mac_addr), ((1 as i32)) != 0);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP link MAC update failed\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_rejection_handler\0".as_ptr()) as *const u8));
            return;
        }
    } else {
        pdev = wlan_vdev_get_pdev(vdev);
        ml_partner_info = (((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).sta_ctx)).ml_partner_info)) as *mut mlo_partner_info);
        qdf_mem_zero((((((&raw mut (ap_info))) as *mut reject_ap_info)) as *mut core::ffi::c_void), (((104u64)) as u32));
        (ap_info).bssid = (*(rejected_link_info)).ap_link_addr;
        (ap_info).reject_ap_type = (((2 as i32)) as u32);
        (ap_info).reject_reason = (((18 as i32)) as u32);
        (ap_info).source = (((1 as i32)) as u32);
        wlan_update_mlo_reject_ap_info(pdev, wlan_vdev_get_id(vdev), (((&raw mut (ap_info))) as *mut reject_ap_info));
        wlan_dlm_add_bssid_to_reject_list(pdev, (((&raw mut (ap_info))) as *mut reject_ap_info));
        mlo_mgr_clear_rejected_partner_info(vdev, ml_partner_info, (((&raw mut ((*(rejected_link_info)).ap_link_addr).bytes)) as *mut u8));
    }
}

// source line 603
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_get_ap_link_by_link_id(mut mlo_dev_ctx: *mut wlan_mlo_dev_context, mut link_id: i32) -> *mut mlo_link_info {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut link_info_iter: u8 = 0 as u8;
    if (((((!(!(mlo_dev_ctx).is_null()))) || (((link_id) < ((0 as i32)))))) || (((link_id) >= ((15 as i32))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    }
    link_info = (((((((&raw mut (*((*(mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
    {
        link_info_iter = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info_iter; let __nv = (__old).wrapping_add(1); link_info_iter = __nv; __old }; }
            if !(((((link_info_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if (((((*(link_info)).link_id) as i32)) == (link_id)) {
                return link_info;
            }
            { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
}

// source line 623
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_if_freq_n_inactive_links_freq_same(mut vdev: *mut wlan_objmgr_vdev, mut freq: u32) -> bool {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut link_info_iter: u8 = 0 as u8;
    let mut t2lm: [wlan_t2lm_info; 3] = { let mut __init: [wlan_t2lm_info; 3] = core::mem::zeroed();
__init };
    let mut tid_mapped_link_id: u16 = (0 as u16);
    let mut tid_mapped: u16 = (0 as u16);
    let mut status: u32 = 0 as u32;
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        return ((0 as i32)) != 0;
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_dev_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    status = wlan_get_t2lm_mapping_status(vdev, (((&raw mut (t2lm))) as *mut wlan_t2lm_info));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Unable to get t2lm_mapping\0".as_ptr()) as *const u8), ((b"mlo_mgr_if_freq_n_inactive_links_freq_same\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    status = t2lm_find_tid_mapped_link_id((((&raw mut (t2lm))) as *mut wlan_t2lm_info), (((&raw mut (tid_mapped))) as *mut u16));
    if (((0 as u32)) != (status)) {
        return ((0 as i32)) != 0;
    }
    tid_mapped_link_id = t2lm_get_tids_mapped_link_id(tid_mapped);
    link_info = (((((((&raw mut (*((*(mlo_dev_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut mlo_link_info);
    {
        link_info_iter = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info_iter; let __nv = (__old).wrapping_add(1); link_info_iter = __nv; __old }; }
            if !(((((link_info_iter) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if ((((((*(link_info)).is_link_active) as i32)) != 0) || ((((qdf_is_macaddr_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
                { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
                continue '__kf_loop_1;
            }
            if (((!(((*((((&raw mut (t2lm))) as *mut wlan_t2lm_info)).wrapping_offset(((0 as i32)) as isize))).default_link_mapping))) && ((((((*(link_info)).link_id) as i32)) != (((tid_mapped_link_id) as i32))))) {
                if (((((*((*(link_info)).link_chan_info)).ch_freq) as u32)) == (freq)) {
                    __qdf_trace_noop((((143 as i32)) as u32), ((b"Skip link_id %d chan_freq %d as tid is mapped to %d\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32), (((*((*(link_info)).link_chan_info)).ch_freq) as i32), ((tid_mapped_link_id) as i32));
                }
                { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
                continue '__kf_loop_1;
            }
            if ((((((*((*(link_info)).link_chan_info)).ch_freq) as i32)) != 0) && ((((((*((*(link_info)).link_chan_info)).ch_freq) as u32)) == (freq)))) {
                return ((1 as i32)) != 0;
            }
            { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
        }
    }
    return ((0 as i32)) != 0;
}

// source line 688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_update_csa_link_info(mut pdev: *mut wlan_objmgr_pdev, mut mlo_dev_ctx: *mut wlan_mlo_dev_context, mut csa_param: *mut csa_offload_params, mut link_id: u8) -> bool {
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut bw_val: u16 = 0 as u16;
    let mut ch_cfreq1: u32 = 0 as u32;
    let mut ch_cfreq2: u32 = 0 as u32;
    '__lbl_done: {
        if (!(!(mlo_dev_ctx).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mlo dev ctx\0".as_ptr()) as *const u8), ((b"mlo_mgr_update_csa_link_info\0".as_ptr()) as *const u8));
            break '__lbl_done;
        }
        bw_val = wlan_reg_get_bw_value((*(csa_param)).new_ch_width);
        link_info = mlo_mgr_get_ap_link_by_link_id(mlo_dev_ctx, ((link_id) as i32));
        if (!(!(link_info).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid link_info\0".as_ptr()) as *const u8), ((b"mlo_mgr_update_csa_link_info\0".as_ptr()) as *const u8));
            break '__lbl_done;
        }
        (*((*(link_info)).link_chan_info)).ch_freq = (((*(csa_param)).csa_chan_freq) as u16);
        if wlan_reg_is_6ghz_chan_freq((((*(csa_param)).csa_chan_freq) as u16)) {
            ch_cfreq1 = wlan_reg_compute_6g_center_freq_from_cfi((*(csa_param)).new_ch_freq_seg1);
            ch_cfreq2 = wlan_reg_compute_6g_center_freq_from_cfi((*(csa_param)).new_ch_freq_seg2);
        } else {
            ch_cfreq1 = wlan_reg_legacy_chan_to_freq(pdev, (*(csa_param)).new_ch_freq_seg1);
            ch_cfreq2 = wlan_reg_legacy_chan_to_freq(pdev, (*(csa_param)).new_ch_freq_seg2);
        }
        (*((*(link_info)).link_chan_info)).ch_cfreq1 = ch_cfreq1;
        (*((*(link_info)).link_chan_info)).ch_cfreq2 = ch_cfreq2;
        (*((*(link_info)).link_chan_info)).ch_phymode = wlan_eht_chan_phy_mode((*(csa_param)).csa_chan_freq, bw_val, (*(csa_param)).new_ch_width);
        __qdf_trace_noop((((143 as i32)) as u32), ((b"CSA: freq: %d, cfreq1: %d, cfreq2: %d, bw: %d, phymode:%d\0".as_ptr()) as *const u8), (((*((*(link_info)).link_chan_info)).ch_freq) as i32), ch_cfreq1, ch_cfreq2, ((bw_val) as i32), (*((*(link_info)).link_chan_info)).ch_phymode);
        return ((1 as i32)) != 0;
    } // label: done
    return ((0 as i32)) != 0;
    false
}

// source line 741
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_get_assoc_vdev(mut vdev: *mut wlan_objmgr_vdev) -> *mut wlan_objmgr_vdev {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(vdev).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    if (!(mlo_mgr_is_link_switch_on_assoc_vdev(vdev))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    vdev_id = ((*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).last_req).vdev_id;
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC NULL\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_get_assoc_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    assoc_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((90 as i32)) as u32));
    return assoc_vdev;
}

// source line 766
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_is_link_switch_in_progress(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut state: u32 = 0 as u32;
    if (((!(!(vdev).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null())))) {
        return ((0 as i32)) != 0;
    }
    state = mlo_mgr_link_switch_get_curr_state((*(vdev)).mlo_dev_ctx);
    return ((state) > ((((1 as i32)) as u32)));
}

// source line 777
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_is_link_switch_on_assoc_vdev(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    if (!(mlo_mgr_is_link_switch_in_progress(vdev))) {
        return ((0 as i32)) != 0;
    }
    return ((*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).last_req).restore_vdev_flag;
}

// source line 785
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_init_state(mut mlo_dev_ctx: *mut wlan_mlo_dev_context) {
    mlo_dev_lock_acquire(mlo_dev_ctx);
    ((*((*(mlo_dev_ctx)).link_ctx)).last_req).state = (0 as u32);
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 793
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_trans_next_state(mut mlo_dev_ctx: *mut wlan_mlo_dev_context) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut cur_state: u32 = 0 as u32;
    let mut next_state: u32 = 0 as u32;
    mlo_dev_lock_acquire(mlo_dev_ctx);
    cur_state = ((*((*(mlo_dev_ctx)).link_ctx)).last_req).state;
    match ((cur_state) as i128) {
        0 => '__kf_sw_1: {
            next_state = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            next_state = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            next_state = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            next_state = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            next_state = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            next_state = (0 as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            next_state = cur_state;
            status = (((12 as i32)) as u32);
            __qdf_trace_noop((((143 as i32)) as u32), ((b"State transition not allowed\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                }
            }
            break '__kf_sw_1;
        },
    }
    ((*((*(mlo_dev_ctx)).link_ctx)).last_req).state = next_state;
    mlo_dev_lock_release(mlo_dev_ctx);
    return status;
}

// source line 835
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_trans_abort_state(mut mlo_dev_ctx: *mut wlan_mlo_dev_context) {
    let mut next_state: u32 = (((6 as i32)) as u32);
    mlo_dev_lock_acquire(mlo_dev_ctx);
    ((*((*(mlo_dev_ctx)).link_ctx)).last_req).state = next_state;
    mlo_dev_lock_release(mlo_dev_ctx);
}

// source line 846
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_get_curr_state(mut mlo_dev_ctx: *mut wlan_mlo_dev_context) -> u32 {
    let mut state: u32 = 0 as u32;
    mlo_dev_lock_acquire(mlo_dev_ctx);
    state = ((*((*(mlo_dev_ctx)).link_ctx)).last_req).state;
    mlo_dev_lock_release(mlo_dev_ctx);
    return state;
}

// source line 859
unsafe extern "C" fn mlo_mgr_reset_roam_state_for_link_vdev(mut vdev: *mut wlan_objmgr_vdev, mut assoc_vdev: *mut wlan_objmgr_vdev) {
    let mut status: u32 = wlan_cm_roam_state_change(wlan_vdev_get_pdev(vdev), wlan_vdev_get_id(assoc_vdev), (0 as u32), (((55 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d failed to change RSO state to deinit\0".as_ptr()) as *const u8), ((b"mlo_mgr_reset_roam_state_for_link_vdev\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(assoc_vdev)) as i32));
    }
}

// source line 874
unsafe extern "C" fn mlo_mgr_restore_rso_upon_link_switch_failure(mut vdev: *mut wlan_objmgr_vdev) {
    wlan_cm_roam_state_change(wlan_vdev_get_pdev(vdev), wlan_vdev_get_id(vdev), (((2 as i32)) as u32), (((1 as i32)) as u8));
}

// source line 893
unsafe extern "C" fn mlo_mgr_link_switch_osif_notification(mut vdev: *mut wlan_objmgr_vdev, mut lswitch_req: *mut wlan_mlo_link_switch_req, mut notify_reason: u32) -> u32 {
    let mut idx: u8 = 0 as u8;
    let mut vdev_count: u16 = 0 as u16;
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut vdev_list: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed::<[*mut wlan_objmgr_vdev; 2]>();
    let mut status: u32 = (((4 as i32)) as u32);
    let mut g_mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    let mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u8, bool) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u8, bool) -> u32>::None);
    let mut is_start_notify: bool = false;
    if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
        return status;
    }
    sta_ctx = (*((*(vdev)).mlo_dev_ctx)).sta_ctx;
    if (!(!(sta_ctx).is_null())) {
        return status;
    }
    assoc_vdev = wlan_mlo_get_assoc_link_vdev(vdev);
    if (!(!(assoc_vdev).is_null())) {
        return status;
    }
    if ((notify_reason) <= ((((1 as i32)) as u32))) {
        is_start_notify = ((1 as i32)) != 0;
    } else {
        is_start_notify = ((0 as i32)) != 0;
    }
    cb = (*((*(g_mlo_ctx)).osif_ops)).mlo_mgr_osif_link_switch_notification;
    if (*(lswitch_req)).restore_vdev_flag {
        status = ((cb).unwrap_unchecked())(assoc_vdev, wlan_vdev_get_id(vdev), is_start_notify);
        if (((0 as u32)) == (status)) {
            wlan_vdev_mlme_clear_mlo_link_vdev(vdev);
            wlan_vdev_mlme_set_mlo_link_vdev(assoc_vdev);
            (*(lswitch_req)).restore_vdev_flag = ((0 as i32)) != 0;
        } else {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"OSIF deflink restore failed\0".as_ptr()) as *const u8));
        }
        mlo_mgr_reset_roam_state_for_link_vdev(vdev, assoc_vdev);
        return status;
    }
    if (((!(is_start_notify))) || (((((wlan_vdev_get_id(assoc_vdev)) as i32)) != ((((*(lswitch_req)).vdev_id) as i32))))) {
        status = ((cb).unwrap_unchecked())(assoc_vdev, (((255 as i32)) as u8), is_start_notify);
        return status;
    }
    mlo_sta_get_vdev_list(vdev, (((&raw mut (vdev_count))) as *mut u16), (((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev));
    {
        idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < (((vdev_count) as i32)))) { break '__kf_loop_1; }
            if ((((((wlan_vdev_get_id((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize)))) as i32)) != ((((*(lswitch_req)).vdev_id) as i32)))) && ((((__qdf_test_bit(((idx) as u32), (((&raw mut (*(sta_ctx)).wlan_connected_links)) as *mut u64))) as i32)) != 0)) {
                status = ((cb).unwrap_unchecked())(assoc_vdev, wlan_vdev_get_id((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize))), is_start_notify);
                if (((0 as u32)) == (status)) {
                    wlan_vdev_mlme_clear_mlo_link_vdev((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize)));
                    wlan_vdev_mlme_set_mlo_link_vdev(assoc_vdev);
                    (*(lswitch_req)).restore_vdev_flag = ((1 as i32)) != 0;
                }
                break '__kf_loop_1;
            }
            mlo_release_vdev_ref((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize)));
        }
    }
    {
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < (((vdev_count) as i32)))) { break '__kf_loop_2; }
            mlo_release_vdev_ref((*((((&raw mut (vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((idx) as isize)));
        }
    }
    return status;
}

// source line 972
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_notification(mut vdev: *mut wlan_objmgr_vdev, mut lswitch_req: *mut wlan_mlo_link_switch_req, mut notify_reason: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    match ((notify_reason) as i128) {
        0 | 1 => '__kf_sw_1: {
            if (!(mlo_check_if_all_vdev_up(vdev))) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"Not all VDEVs up\0".as_ptr()) as *const u8));
                return (((3 as i32)) as u32);
            }
            if mlo_is_chan_switch_in_progress(vdev) {
                __qdf_trace_noop((((143 as i32)) as u32), ((b"CSA is in progress on one of ML vdevs, abort link switch\0".as_ptr()) as *const u8));
                return (((3 as i32)) as u32);
            }
            if ((notify_reason) == ((0 as u32))) {
                return (0 as u32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    status = mlo_mgr_link_switch_osif_notification(vdev, lswitch_req, notify_reason);
    return status;
}

// source line 1007
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_init(mut psoc: *mut wlan_objmgr_psoc, mut ml_dev: *mut wlan_mlo_dev_context) -> u32 {
    (*(ml_dev)).link_ctx = ((__qdf_mem_malloc((376u64), ((b"mlo_mgr_link_switch_init\0".as_ptr()) as *const u8), (((1011 as i32)) as u32))) as *mut mlo_link_switch_context);
    if (!(!((*(ml_dev)).link_ctx).is_null())) {
        return (((2 as i32)) as u32);
    }
    mlo_mgr_link_switch_init_state(ml_dev);
    mlo_mgr_alloc_link_info_wmi_chan(ml_dev);
    mlo_mgr_update_link_info_reset(psoc, ml_dev);
    return (0 as u32);
}

// source line 1023
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_deinit(mut ml_dev: *mut wlan_mlo_dev_context) -> u32 {
    mlo_mgr_free_link_info_wmi_chan(ml_dev);
    __qdf_mem_free((((*(ml_dev)).link_ctx) as *mut core::ffi::c_void));
    (*(ml_dev)).link_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_switch_context);
    return (0 as u32);
}

// source line 1032
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_osif_update_connect_info(mut vdev: *mut wlan_objmgr_vdev, mut link_id: i32) {
    let mut g_mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut osif_bss_update_cb: Option<unsafe extern "C" fn(*mut qdf_mac_addr, *mut qdf_mac_addr, i32) -> u32> = (Option::<unsafe extern "C" fn(*mut qdf_mac_addr, *mut qdf_mac_addr, i32) -> u32>::None);
    if (((((((!(!(g_mlo_ctx).is_null()))) || ((!(!((*(vdev)).mlo_dev_ctx).is_null()))))) || ((!(!((*(g_mlo_ctx)).osif_ops).is_null()))))) || ((!(((*((*(g_mlo_ctx)).osif_ops)).mlo_mgr_osif_update_bss_info).is_some())))) {
        return;
    }
    link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev)).mlo_dev_ctx, link_id);
    if (!(!(link_info).is_null())) {
        return;
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Vdev %d: link id %d freq %d self MAC %pM BSSID %pM\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), link_id, (((*(link_info)).chan_freq) as i32), (((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8), (((&raw mut ((*(link_info)).ap_link_addr).bytes)) as *mut u8));
    osif_bss_update_cb = (*((*(g_mlo_ctx)).osif_ops)).mlo_mgr_osif_update_bss_info;
    ((osif_bss_update_cb).unwrap_unchecked())((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr), (((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr), link_id);
}

// source line 1058
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_disconnect_done(mut vdev: *mut wlan_objmgr_vdev, mut discon_status: u32, mut is_link_switch_resp: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cur_state: u32 = 0 as u32;
    let mut new_link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut mld_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut req: *mut wlan_mlo_link_switch_req = (((&raw mut (*((*(mlo_dev_ctx)).link_ctx)).last_req)) as *mut wlan_mlo_link_switch_req);
    if (!(is_link_switch_resp)) {
        mlo_mgr_link_switch_trans_abort_state(mlo_dev_ctx);
        return (0 as u32);
    }
    cur_state = mlo_mgr_link_switch_get_curr_state(mlo_dev_ctx);
    if (((((0 as u32)) != (discon_status))) || (((cur_state) != ((((2 as i32)) as u32))))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV %d link switch disconnect req failed\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_disconnect_done\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32));
        mlo_mgr_remove_link_switch_cmd(vdev);
        return (0 as u32);
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"VDEV %d link switch disconnect complete\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    new_link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev)).mlo_dev_ctx, (((*(req)).new_ieee_link_id) as i32));
    if (!(!(new_link_info).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: New link not found in mlo dev ctx\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_disconnect_done\0".as_ptr()) as *const u8));
        mlo_mgr_remove_link_switch_cmd(vdev);
        return (((4 as i32)) as u32);
    }
    qdf_copy_macaddr((((&raw mut (mld_addr))) as *mut qdf_mac_addr), (((((&raw mut (*(mlo_dev_ctx)).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    qdf_copy_macaddr((((&raw mut (mac_addr))) as *mut qdf_mac_addr), (((((&raw mut (*(new_link_info)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    status = mlo_mgr_link_switch_trans_next_state(mlo_dev_ctx);
    if (((0 as u32)) != (status)) {
        mlo_mgr_remove_link_switch_cmd(vdev);
        return status;
    }
    status = wlan_vdev_mlme_send_set_mac_addr(mac_addr, mld_addr, vdev);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"VDEV %d set MAC addr FW request failed\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32));
        mlo_mgr_remove_link_switch_cmd(vdev);
    }
    return status;
}

// source line 1114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_reject_set_mac_addr_resp(mut vdev: *mut wlan_objmgr_vdev, mut resp_status: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut link_rej_req: *mut wlan_mlo_link_reject_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_reject_req);
    let mut g_mlo_ctx: *mut mlo_mgr_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_mgr_context);
    '__lbl_out: {
        status = (((4 as i32)) as u32);
        g_mlo_ctx = wlan_objmgr_get_mlo_ctx();
        if (resp_status) != 0 {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV %d set MAC address response %d\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_reject_set_mac_addr_resp\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((resp_status) as i32));
            break '__lbl_out;
        }
        if (!(!(g_mlo_ctx).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: global mlo ctx NULL\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_reject_set_mac_addr_resp\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Dynamic vdev resp received\0".as_ptr()) as *const u8));
        link_rej_req = (((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).link_rej_req)) as *mut wlan_mlo_link_reject_req);
        if (*(link_rej_req)).link_reject_update_in_progress {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Dynamic vdev update done for link reject\0".as_ptr()) as *const u8));
            status = mlo_mgr_update_link_rej_mac_addr_resp(vdev, link_rej_req);
            (*(link_rej_req)).link_reject_update_in_progress = ((0 as i32)) != 0;
        }
    } // label: out
    wlan_vdev_mlme_clear_mlo_link_rejection_in_progress(vdev);
    return status;
    0 as u32
}

// source line 1145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_set_mac_addr_resp(mut vdev: *mut wlan_objmgr_vdev, mut resp_status: u8) -> u32 {
    let mut status: u32 = (((4 as i32)) as u32);
    let mut cur_state: u32 = 0 as u32;
    let mut g_mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    let mut req: *mut wlan_mlo_link_switch_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_switch_req);
    let mut new_link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    if (resp_status) != 0 {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV %d set MAC address response %d\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_set_mac_addr_resp\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((resp_status) as i32));
        mlo_mgr_remove_link_switch_cmd(vdev);
        return status;
    }
    if (!(!(g_mlo_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: global mlo ctx NULL\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_set_mac_addr_resp\0".as_ptr()) as *const u8));
        mlo_mgr_remove_link_switch_cmd(vdev);
        return status;
    }
    req = (((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).last_req)) as *mut wlan_mlo_link_switch_req);
    cur_state = mlo_mgr_link_switch_get_curr_state((*(vdev)).mlo_dev_ctx);
    if ((cur_state) != ((((3 as i32)) as u32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link switch cmd flushed, there can be MAC addr mismatch with FW\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_set_mac_addr_resp\0".as_ptr()) as *const u8));
        mlo_mgr_remove_link_switch_cmd(vdev);
        return status;
    }
    new_link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev)).mlo_dev_ctx, (((*(req)).new_ieee_link_id) as i32));
    if (!(!(new_link_info).is_null())) {
        mlo_mgr_remove_link_switch_cmd(vdev);
        return status;
    }
    wlan_vdev_mlme_set_macaddr(vdev, (((&raw mut ((*(new_link_info)).link_addr).bytes)) as *mut u8));
    wlan_vdev_mlme_set_linkaddr(vdev, (((&raw mut ((*(new_link_info)).link_addr).bytes)) as *mut u8));
    status = (((*((*(g_mlo_ctx)).osif_ops)).mlo_mgr_osif_update_mac_addr).unwrap_unchecked())((((*(req)).curr_ieee_link_id) as i32), (((*(req)).new_ieee_link_id) as i32), (*(req)).vdev_id);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"VDEV %d OSIF MAC addr update failed %d\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32), status);
        mlo_mgr_remove_link_switch_cmd(vdev);
        return status;
    }
    status = mlo_mgr_link_switch_trans_next_state((*(vdev)).mlo_dev_ctx);
    if (((0 as u32)) != (status)) {
        mlo_mgr_remove_link_switch_cmd(vdev);
        return status;
    }
    status = mlo_mgr_link_switch_start_connect(vdev);
    return status;
}

// source line 1208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_start_connect(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut conn_req: wlan_cm_connect_req = core::mem::zeroed::<wlan_cm_connect_req>();
    let mut mlo_link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut vdev_mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut req: *mut wlan_mlo_link_switch_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_switch_req);
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_out: {
        status = (((4 as i32)) as u32);
        conn_req = { let mut __init: wlan_cm_connect_req = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
        req = (((&raw mut (*((*(mlo_dev_ctx)).link_ctx)).last_req)) as *mut wlan_mlo_link_switch_req);
        assoc_vdev = wlan_mlo_get_assoc_link_vdev(vdev);
        if (!(!(assoc_vdev).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Assoc VDEV not found\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_start_connect\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        mlo_link_info = mlo_mgr_get_ap_link_by_link_id(mlo_dev_ctx, (((*(req)).new_ieee_link_id) as i32));
        if (!(!(mlo_link_info).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: New link ID not found\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_start_connect\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        vdev_mac = wlan_vdev_mlme_get_linkaddr(vdev);
        if (!(qdf_is_macaddr_equal((((((&raw mut (*(mlo_link_info)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((((vdev_mac) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MAC address not equal for the new Link ID VDEV: %pM, MLO_LINK: %pM\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_start_connect\0".as_ptr()) as *const u8), vdev_mac, (((&raw mut ((*(mlo_link_info)).link_addr).bytes)) as *mut u8));
            break '__lbl_out;
        }
        sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
        copied_conn_req_lock_acquire(sta_ctx);
        if !((*(sta_ctx)).copied_conn_req).is_null() {
            qdf_mem_copy((((((&raw mut (conn_req))) as *mut wlan_cm_connect_req)) as *mut core::ffi::c_void), (((*(sta_ctx)).copied_conn_req) as *const core::ffi::c_void), (((992u64)) as u32));
        } else {
            copied_conn_req_lock_release(sta_ctx);
            break '__lbl_out;
        }
        copied_conn_req_lock_release(sta_ctx);
        (conn_req).vdev_id = wlan_vdev_get_id(vdev);
        (conn_req).source = (((16 as i32)) as u32);
        wlan_vdev_set_link_id(vdev, (*(req)).new_ieee_link_id);
        (conn_req).chan_freq = (*(req)).new_primary_freq;
        (conn_req).link_id = (*(req)).new_ieee_link_id;
        qdf_copy_macaddr((((&raw mut (conn_req).bssid)) as *mut qdf_mac_addr), (((((&raw mut (*(mlo_link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        qdf_copy_macaddr((((&raw mut (conn_req).bssid_hint)) as *mut qdf_mac_addr), (((((&raw mut (*(mlo_link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        wlan_vdev_mlme_get_ssid(assoc_vdev, (((&raw mut ((conn_req).ssid).ssid)) as *mut u8), (((&raw mut ((conn_req).ssid).length)) as *mut u8));
        status = wlan_vdev_get_bss_peer_mld_mac(assoc_vdev, (((&raw mut (conn_req).mld_addr)) as *mut qdf_mac_addr));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Get MLD addr failed\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        ((conn_req).crypto).auth_type = (0 as u32);
        (conn_req).ml_parnter_info = (*(sta_ctx)).ml_partner_info;
        mlo_allocate_and_copy_ies((((&raw mut (conn_req))) as *mut wlan_cm_connect_req), (*(sta_ctx)).copied_conn_req);
        status = wlan_cm_start_connect(vdev, (((&raw mut (conn_req))) as *mut wlan_cm_connect_req));
        if (((0 as u32)) == (status)) {
            mlo_update_connected_links(vdev, (((1 as i32)) as u8));
        }
        wlan_cm_free_connect_req_param((((&raw mut (conn_req))) as *mut wlan_cm_connect_req));
    } // label: out
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV %d link switch connect request failed\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_start_connect\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        mlo_mgr_remove_link_switch_cmd(vdev);
    }
    return status;
    0 as u32
}

// source line 1289
unsafe extern "C" fn mlo_mgr_link_switch_connect_success_trans_state(mut vdev: *mut wlan_objmgr_vdev) {
    let mut curr_state: u32 = 0 as u32;
    mlo_dev_lock_acquire((*(vdev)).mlo_dev_ctx);
    curr_state = ((*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).last_req).state;
    ((*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).last_req).state = (((5 as i32)) as u32);
    mlo_dev_lock_release((*(vdev)).mlo_dev_ctx);
    if ((curr_state) != ((((4 as i32)) as u32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Current link switch state %d changed\0".as_ptr()) as *const u8), curr_state);
    }
}

// source line 1313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_connect_done(mut vdev: *mut wlan_objmgr_vdev, mut status: u32) {
    let mut req: *mut wlan_mlo_link_switch_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_switch_req);
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    req = (((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).last_req)) as *mut wlan_mlo_link_switch_req);
    if (((0 as u32)) == (status)) {
        mlo_mgr_link_switch_connect_success_trans_state(vdev);
    } else {
        mlo_update_connected_links(vdev, (0 as u8));
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV %d link switch connect failed\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_connect_done\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32));
    }
    mlo_mgr_remove_link_switch_cmd(vdev);
    if (((0 as u32)) != (status)) {
        assoc_vdev = wlan_mlo_get_assoc_link_vdev(vdev);
        if (!(!(assoc_vdev).is_null())) {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV(%d) assoc vdev not found\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_connect_done\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32));
            return;
        }
        mlo_mgr_restore_rso_upon_link_switch_failure(assoc_vdev);
    }
}

// source line 1341
unsafe extern "C" fn mlo_mgr_link_switch_get_notify_reason(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut curr_state: u32 = 0 as u32;
    let mut notify_reason: u32 = 0 as u32;
    curr_state = mlo_mgr_link_switch_get_curr_state((*(vdev)).mlo_dev_ctx);
    match ((curr_state) as i128) {
        0 => '__kf_sw_1: {
            notify_reason = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            notify_reason = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            notify_reason = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            notify_reason = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return notify_reason;
}

// source line 1367
unsafe extern "C" fn mlo_mgr_start_link_switch(mut vdev: *mut wlan_objmgr_vdev, mut cmd: *mut wlan_serialization_command) -> u32 {
    let mut status: u32 = (((4 as i32)) as u32);
    let mut vdev_id: u8 = 0 as u8;
    let mut old_link_id: u8 = 0 as u8;
    let mut new_link_id: u8 = 0 as u8;
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (*(vdev)).mlo_dev_ctx;
    let mut req: *mut wlan_mlo_link_switch_req = (((&raw mut (*((*(mlo_dev_ctx)).link_ctx)).last_req)) as *mut wlan_mlo_link_switch_req);
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    vdev_id = wlan_vdev_get_id(vdev);
    old_link_id = (*(req)).curr_ieee_link_id;
    new_link_id = (*(req)).new_ieee_link_id;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"VDEV %d start link switch\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    mlo_mgr_link_switch_trans_next_state(mlo_dev_ctx);
    if (!(wlan_cm_is_vdev_connected(vdev))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV %d not in connected state\0".as_ptr()) as *const u8), ((b"mlo_mgr_start_link_switch\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return status;
    }
    status = wlan_vdev_get_bss_peer_mac(vdev, (((&raw mut (bssid))) as *mut qdf_mac_addr));
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = wlan_vdev_get_bss_peer_mld_mac(vdev, (((&raw mut (*(req)).peer_mld_addr)) as *mut qdf_mac_addr));
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = mlo_mgr_link_switch_notify(vdev, req);
    if (((0 as u32)) != (status)) {
        return status;
    }
    wlan_vdev_mlme_set_mlo_link_switch_in_progress(vdev);
    status = mlo_mgr_link_switch_trans_next_state(mlo_dev_ctx);
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = wlan_cm_disconnect(vdev, (((17 as i32)) as u32), (((65516 as i32)) as u32), (((&raw mut (bssid))) as *mut qdf_mac_addr));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV %d disconnect request not handled\0".as_ptr()) as *const u8), ((b"mlo_mgr_start_link_switch\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32));
    }
    return status;
}

// source line 1415
unsafe extern "C" fn mlo_mgr_ser_link_switch_cb(mut cmd: *mut wlan_serialization_command, mut cb_reason: u32) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = (0 as u32);
    let mut req: *mut wlan_mlo_link_switch_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_switch_req);
    let mut reason: u32 = (((41 as i32)) as u32);
    if (!(!(cmd).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cmd is NULL, reason: %d\0".as_ptr()) as *const u8), ((b"mlo_mgr_ser_link_switch_cb\0".as_ptr()) as *const u8), cb_reason);
        {
            {
            }
        }
        return (((29 as i32)) as u32);
    }
    vdev = (*(cmd)).vdev;
    req = (((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).last_req)) as *mut wlan_mlo_link_switch_req);
    match ((cb_reason) as i128) {
        0 => '__kf_sw_1: {
            status = mlo_mgr_start_link_switch(vdev, cmd);
            if (((0 as u32)) != (status)) {
                mlo_mgr_link_switch_trans_abort_state((*(vdev)).mlo_dev_ctx);
                mlo_mgr_link_switch_notify(vdev, req);
                mlo_mgr_link_switch_complete(vdev);
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link switch cmd cancelled\0".as_ptr()) as *const u8), ((b"mlo_mgr_ser_link_switch_cb\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link switch active cmd timeout\0".as_ptr()) as *const u8), ((b"mlo_mgr_ser_link_switch_cb\0".as_ptr()) as *const u8));
            wlan_cm_trigger_panic_on_cmd_timeout(vdev, reason);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                {
                }
            }
            mlo_mgr_link_switch_complete(vdev);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_remove_link_switch_cmd(mut vdev: *mut wlan_objmgr_vdev) {
    let mut cmd_info: wlan_serialization_queued_cmd_info = core::mem::zeroed::<wlan_serialization_queued_cmd_info>();
    let mut cur_state: u32 = 0 as u32;
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut req: *mut wlan_mlo_link_switch_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_switch_req);
    cur_state = mlo_mgr_link_switch_get_curr_state((*(vdev)).mlo_dev_ctx);
    if ((cur_state) == ((0 as u32))) {
        return;
    }
    req = (((&raw mut (*((*((*(vdev)).mlo_dev_ctx)).link_ctx)).last_req)) as *mut wlan_mlo_link_switch_req);
    mlo_mgr_link_switch_notify(vdev, req);
    if ((((((cur_state) != ((((5 as i32)) as u32)))) && (((cur_state) >= ((((2 as i32)) as u32)))))) && ((!(wlan_cm_is_vdev_connected(vdev))))) {
        mlo_mgr_link_switch_defer_disconnect_req(vdev, (((8 as i32)) as u32), (((65517 as i32)) as u32));
    }
    mlo_handle_pending_disconnect(vdev);
    mlo_mgr_link_switch_complete(vdev);
    if (((*(req)).reason) == ((((4 as i32)) as u32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Link switch not serialized\0".as_ptr()) as *const u8));
        return;
    }
    (cmd_info).cmd_id = ((((((((((vdev_id) as i32)) << (((16 as i32)) as u32))).wrapping_add((((((*(req)).new_ieee_link_id) as i32)) << (((8 as i32)) as u32))))).wrapping_add((((*(req)).curr_ieee_link_id) as i32)))) as u32);
    (cmd_info).req_type = (((8 as i32)) as u32);
    (cmd_info).cmd_type = (((29 as i32)) as u32);
    (cmd_info).vdev = vdev;
    (cmd_info).queue_type = (((1 as i32)) as u8);
    wlan_serialization_remove_cmd((((&raw mut (cmd_info))) as *mut wlan_serialization_queued_cmd_info));
}

// source line 1504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_ser_link_switch_cmd(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_mlo_link_switch_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ser_cmd_status: u32 = 0 as u32;
    let mut cmd: wlan_serialization_command = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut link_ctx: *mut mlo_link_switch_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_switch_context);
    if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML dev ctx NULL, reject link switch\0".as_ptr()) as *const u8), ((b"mlo_mgr_ser_link_switch_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    link_ctx = (*((*(vdev)).mlo_dev_ctx)).link_ctx;
    (*(link_ctx)).last_req = (*(req));
    (cmd).cmd_type = (((29 as i32)) as u32);
    (cmd).cmd_id = ((((((((((vdev_id) as i32)) << (((16 as i32)) as u32))).wrapping_add((((((*(req)).new_ieee_link_id) as i32)) << (((8 as i32)) as u32))))).wrapping_add((((*(req)).curr_ieee_link_id) as i32)))) as u32);
    (cmd).cmd_cb = Some(mlo_mgr_ser_link_switch_cb);
    (cmd).source = (((40 as i32)) as u32);
    wlan_serialization_command::__bf_set_is_high_priority((((&raw mut (cmd))) as *mut wlan_serialization_command), (0 as u8));
    (cmd).cmd_timeout_duration = (((35000 as i32)) as u32);
    (cmd).vdev = vdev;
    wlan_serialization_command::__bf_set_is_blocking((((&raw mut (cmd))) as *mut wlan_serialization_command), (((1 as i32)) as u8));
    if (((*(req)).reason) == ((((4 as i32)) as u32))) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Do not serialize link switch\0".as_ptr()) as *const u8));
        status = mlo_mgr_start_link_switch(vdev, (((&raw mut (cmd))) as *mut wlan_serialization_command));
        if (((0 as u32)) != (status)) {
            mlo_mgr_link_switch_trans_abort_state((*(vdev)).mlo_dev_ctx);
            mlo_mgr_link_switch_notify(vdev, (((&raw mut (*(link_ctx)).last_req)) as *mut wlan_mlo_link_switch_req));
        }
        return status;
    }
    ser_cmd_status = wlan_serialization_request((((&raw mut (cmd))) as *mut wlan_serialization_command));
    match ((ser_cmd_status) as i128) {
        0 => '__kf_sw_1: {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Link switch cmd in pending queue\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Link switch cmd in active queue\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 1556
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_notify(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_mlo_link_switch_req) -> u32 {
    let mut i: i8 = 0 as i8;
    let mut status: u32 = 0 as u32;
    let mut ret_status: u32 = (0 as u32);
    let mut notify_reason: u32 = 0 as u32;
    let mut mlo_mgr_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    if (!(!(mlo_mgr_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Global mlo mgr NULL\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_notify\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    notify_reason = mlo_mgr_link_switch_get_notify_reason(vdev);
    {
        i = (0 as i8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((54 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (*(mlo_mgr_ctx)).lswitch_notifier)) as *mut wlan_mlo_link_switch_notifier)).wrapping_offset((i) as isize))).in_use)) {
                continue '__kf_loop_1;
            }
            status = ((((*((((&raw mut (*(mlo_mgr_ctx)).lswitch_notifier)) as *mut wlan_mlo_link_switch_notifier)).wrapping_offset((i) as isize))).cb).unwrap_unchecked())(vdev, req, notify_reason);
            if (((0 as u32)) == (status)) {
                continue '__kf_loop_1;
            }
            __qdf_trace_noop((((143 as i32)) as u32), ((b"Link switch notify %d failed in %d\0".as_ptr()) as *const u8), notify_reason, ((i) as i32));
            ret_status = status;
            if ((notify_reason) == ((0 as u32))) {
                break '__kf_loop_1;
            }
        }
    }
    return ret_status;
}

// source line 1590
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_validate_request(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_mlo_link_switch_req) -> u32 {
    let mut status: u32 = (((4 as i32)) as u32);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut new_link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    if (((((((*(req)).curr_ieee_link_id) as i32)) >= ((255 as i32)))) || ((((((*(req)).new_ieee_link_id) as i32)) >= ((255 as i32))))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid link params, curr link id %d, new link id %d\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_validate_request\0".as_ptr()) as *const u8), (((*(req)).curr_ieee_link_id) as i32), (((*(req)).new_ieee_link_id) as i32));
        return status;
    }
    new_link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev)).mlo_dev_ctx, (((*(req)).new_ieee_link_id) as i32));
    if (!(!(new_link_info).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: New link id %d not part of association\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_validate_request\0".as_ptr()) as *const u8), (((*(req)).new_ieee_link_id) as i32));
        return status;
    }
    if (((((*(new_link_info)).vdev_id) as i32)) != ((255 as i32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: requested link already active on other vdev:%d\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_validate_request\0".as_ptr()) as *const u8), (((*(new_link_info)).vdev_id) as i32));
        return status;
    }
    if (!(mlo_is_mld_sta(vdev))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link switch req not valid for VDEV %d\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_validate_request\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return status;
    }
    if (!(wlan_cm_is_vdev_connected(vdev))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV %d not in connected state\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_validate_request\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return status;
    }
    if mlo_mgr_is_link_switch_in_progress(vdev) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link switch already in progress\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_validate_request\0".as_ptr()) as *const u8));
        return status;
    }
    if ((((wlan_vdev_get_link_id(vdev)) as i32)) != ((((*(req)).curr_ieee_link_id) as i32))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV %d link id wrong, curr link id %d\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_validate_request\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((wlan_vdev_get_link_id(vdev)) as i32));
        return status;
    }
    if (((((*((*(new_link_info)).link_chan_info)).ch_freq) as u32)) != ((*(req)).new_primary_freq)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Host freq(%d) FW req freq(%d)\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_validate_request\0".as_ptr()) as *const u8), (((*((*(new_link_info)).link_chan_info)).ch_freq) as i32), (*(req)).new_primary_freq);
        return status;
    }
    status = mlo_mgr_link_switch_notify(vdev, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link switch rejected in pre-serialize notify\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_validate_request\0".as_ptr()) as *const u8));
        return status;
    }
    return (0 as u32);
}

// source line 1656
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_request_params(mut psoc: *mut wlan_objmgr_psoc, mut evt_params: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cnf_params: wlan_mlo_link_switch_cnf = { let mut __init: wlan_mlo_link_switch_cnf = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut req: *mut wlan_mlo_link_switch_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_switch_req);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(evt_params).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid params\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_request_params\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    req = ((evt_params) as *mut wlan_mlo_link_switch_req);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(req)).vdev_id, (((90 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid link switch VDEV %d\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_request_params\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32));
        (cnf_params).vdev_id = (((*(req)).vdev_id) as u32);
        (cnf_params).status = (((1 as i32)) as u32);
        mlo_mgr_link_switch_send_cnf_cmd(psoc, (((&raw mut (cnf_params))) as *mut wlan_mlo_link_switch_cnf));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((143 as i32)) as u32), ((b"VDEV %d, curr_link_id %d, new_link_id %d, new_freq %d, new_phymode: %d, reason %d\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32), (((*(req)).curr_ieee_link_id) as i32), (((*(req)).new_ieee_link_id) as i32), (*(req)).new_primary_freq, (*(req)).new_phymode, (*(req)).reason);
    status = mlo_mgr_link_switch_validate_request(vdev, req);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Link switch params/request invalid\0".as_ptr()) as *const u8));
        mlo_mgr_link_switch_complete(vdev);
        return (((4 as i32)) as u32);
    }
    status = mlo_mgr_ser_link_switch_cmd(vdev, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to serialize link switch command\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_request_params\0".as_ptr()) as *const u8));
        mlo_mgr_link_switch_complete(vdev);
    }
    return status;
}

// source line 1716
unsafe extern "C" fn mlo_mgr_update_policy_mgr_disabled_links_info(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut link_id: u8, mut is_link_active: bool) {
    if policy_mgr_is_hw_dbs_capable(psoc) {
        return;
    }
    if ((((link_id) as i32)) == ((255 as i32))) {
        return;
    }
    if is_link_active {
        policy_mgr_move_vdev_from_disabled_to_connection_tbl(psoc, vdev_id);
        return;
    }
    policy_mgr_move_vdev_from_connection_to_disabled_tbl(psoc, vdev_id);
}

// source line 1746
unsafe extern "C" fn mlo_mgr_update_link_state(mut psoc: *mut wlan_objmgr_psoc, mut mld_ctx: *mut wlan_mlo_dev_context, mut active_link_bitmap: u32) {
    let mut i: u8 = 0 as u8;
    let mut vdev_id: u8 = 0 as u8;
    let mut num_links: u8 = (0 as u8);
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlo_ctx: *mut mlo_mgr_context = wlan_objmgr_get_mlo_ctx();
    num_links = mlo_get_sta_num_links(mld_ctx);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            link_info = (((((((&raw mut (*((*(mld_ctx)).link_ctx)).links_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))) as *mut mlo_link_info);
            if (((((qdf_is_macaddr_zero((((((&raw mut (*(link_info)).ap_link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) || ((((qdf_is_macaddr_zero((((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            if (((((active_link_bitmap) as u64)) & ((((1 as u64)) << (((((*(link_info)).link_id) as i32)) as u32))))) != 0 {
                (*(link_info)).is_link_active = ((1 as i32)) != 0;
            } else {
                (*(link_info)).is_link_active = ((0 as i32)) != 0;
            }
            vdev_id = (*(link_info)).vdev_id;
            __qdf_trace_noop((((143 as i32)) as u32), ((b"vdev:%d is_link_active:%d num_links:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((*(link_info)).is_link_active) as i32), ((num_links) as i32));
            if ((((((((((num_links) as i32)) > ((1 as i32)))) && ((!((*(link_info)).is_link_active))))) && (!((*(mlo_ctx)).mlme_ops).is_null()))) && (((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_teardown_tdls).is_some())) {
                (((*((*(mlo_ctx)).mlme_ops)).mlo_mlme_ext_teardown_tdls).unwrap_unchecked())(psoc, vdev_id);
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((90 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                continue '__kf_loop_1;
            }
            if wlan_cm_is_vdev_connected(vdev) {
                mlo_mgr_update_policy_mgr_disabled_links_info(psoc, vdev_id, (*(link_info)).link_id, (*(link_info)).is_link_active);
            }
            wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
        }
    }
}

// source line 1803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_state_switch_info_handler(mut psoc: *mut wlan_objmgr_psoc, mut info: *mut mlo_link_switch_state_info) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut mld_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut status: u32 = (0 as u32);
    wlan_mlo_get_mlpeer_by_peer_mladdr((((&raw mut ((*((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset(((0 as i32)) as isize))).mld_addr)) as *mut qdf_mac_addr), (((&raw mut (mld_ctx))) as *mut *mut wlan_mlo_dev_context));
    if (!(!(mld_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo dev ctx for mld_mac: %pM not found\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_state_switch_info_handler\0".as_ptr()) as *const u8), (((&raw mut (((*((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset(((0 as i32)) as isize))).mld_addr).bytes)) as *mut u8));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(info)).num_params) as i32)))) { break '__kf_loop_1; }
            wlan_connectivity_mld_link_status_event(psoc, (((((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset((i) as isize))) as *mut mlo_link_switch_params));
            mlo_mgr_update_link_state(psoc, mld_ctx, ((*((((&raw mut (*(info)).link_switch_param)) as *mut mlo_link_switch_params)).wrapping_offset((i) as isize))).active_link_bitmap);
        }
    }
    return status;
}

// source line 1831
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_complete(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut state: u32 = 0 as u32;
    let mut params: wlan_mlo_link_switch_cnf = { let mut __init: wlan_mlo_link_switch_cnf = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut link_ctx: *mut mlo_link_switch_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_switch_context);
    let mut req: *mut wlan_mlo_link_switch_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_switch_req);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_dev_ctx for vdev is null vedv_id %d\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_complete\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    link_ctx = (*((*(vdev)).mlo_dev_ctx)).link_ctx;
    req = (((&raw mut (*(link_ctx)).last_req)) as *mut wlan_mlo_link_switch_req);
    state = mlo_mgr_link_switch_get_curr_state((*(vdev)).mlo_dev_ctx);
    if ((state) != ((((5 as i32)) as u32))) {
        (params).status = (((1 as i32)) as u32);
    } else {
        (params).status = (0 as u32);
    }
    (params).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    (params).reason = (((1 as i32)) as u32);
    mlo_mgr_link_switch_send_cnf_cmd(psoc, (((&raw mut (params))) as *mut wlan_mlo_link_switch_cnf));
    mlo_mgr_link_switch_init_state((*(vdev)).mlo_dev_ctx);
    wlan_vdev_mlme_clear_mlo_link_switch_in_progress(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((90 as i32)) as u32));
    return (0 as u32);
}

// source line 1869
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_send_cnf_cmd(mut psoc: *mut wlan_objmgr_psoc, mut cnf_params: *mut wlan_mlo_link_switch_cnf) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut mlo_tx_ops: *mut wlan_lmac_if_mlo_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_mlo_tx_ops);
    __qdf_trace_noop((((143 as i32)) as u32), ((b"VDEV %d link switch completed, %s\0".as_ptr()) as *const u8), (*(cnf_params)).vdev_id, (if (((*(cnf_params)).status) == ((0 as u32))) { ((b"success\0".as_ptr()) as *mut u8) } else { ((b"fail\0".as_ptr()) as *mut u8) }));
    mlo_tx_ops = (((&raw mut (*(((*(psoc)).soc_cb).tx_ops)).mlo_ops)) as *mut wlan_lmac_if_mlo_tx_ops);
    if (((!(!(mlo_tx_ops).is_null()))) || ((!(((*(mlo_tx_ops)).send_mlo_link_switch_cnf_cmd).is_some())))) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: handler is not registered\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_send_cnf_cmd\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = (((*(mlo_tx_ops)).send_mlo_link_switch_cnf_cmd).unwrap_unchecked())(psoc, cnf_params);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link switch status update to FW failed\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_send_cnf_cmd\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 1893
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlo_mgr_link_switch_defer_disconnect_req(mut vdev: *mut wlan_objmgr_vdev, mut source: u32, mut reason: u32) -> u32 {
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    if (!(mlo_mgr_is_link_switch_in_progress(vdev))) {
        qdf_trace_msg((((143 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Link switch not in progress\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_defer_disconnect_req\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    if (!(!(sta_ctx).is_null())) {
        qdf_trace_msg((((143 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta ctx null\0".as_ptr()) as *const u8), ((b"mlo_mgr_link_switch_defer_disconnect_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    mlo_mgr_link_switch_trans_abort_state(mlo_dev_ctx);
    if !((*(sta_ctx)).disconn_req).is_null() {
        __qdf_trace_noop((((143 as i32)) as u32), ((b"Pending disconnect from source %d, reason %d\0".as_ptr()) as *const u8), (*((*(sta_ctx)).disconn_req)).source, (*((*(sta_ctx)).disconn_req)).reason_code);
        return (((6 as i32)) as u32);
    }
    (*(sta_ctx)).disconn_req = ((__qdf_mem_malloc((20u64), ((b"mlo_mgr_link_switch_defer_disconnect_req\0".as_ptr()) as *const u8), (((1924 as i32)) as u32))) as *mut wlan_cm_disconnect_req);
    if (!(!((*(sta_ctx)).disconn_req).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*((*(sta_ctx)).disconn_req)).vdev_id = wlan_vdev_get_id(vdev);
    (*((*(sta_ctx)).disconn_req)).source = source;
    (*((*(sta_ctx)).disconn_req)).reason_code = reason;
    __qdf_trace_noop((((143 as i32)) as u32), ((b"Deferred disconnect source: %d, reason: %d\0".as_ptr()) as *const u8), source, reason);
    return (0 as u32);
}

