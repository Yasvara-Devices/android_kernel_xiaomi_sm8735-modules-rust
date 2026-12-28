// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_debugfs_offload
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_debugfs_offload.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 52
unsafe extern "C" fn wlan_hdd_mc_addr_list_info_debugfs(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut length: i64 = (0 as i64);
    let mut ret: i32 = 0 as i32;
    let mut i: u8 = 0 as u8;
    let mut mc_addr_list: pmo_mc_addr_list = { let mut __init: pmo_mc_addr_list = core::mem::zeroed();
__init.is_filter_applied = (0 as u8);
__init };
    let mut status: u32 = 0 as u32;
    if (!(ucfg_pmo_is_mc_addr_list_enabled((*(hdd_ctx)).psoc))) {
        ret = scnprintf(buf, ((buf_avail_len) as u64), ((b"\nMC addr ini is disabled\n\0".as_ptr()) as *const u8));
        if ((ret) > ((0 as i32))) {
            length = ((ret) as i64);
        }
        return length;
    }
    status = ucfg_pmo_get_mc_addr_list((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id, (((&raw mut (mc_addr_list))) as *mut pmo_mc_addr_list));
    if (!((((0 as u32)) == (status)))) {
        ret = scnprintf(buf, ((buf_avail_len) as u64), ((b"\nMC addr list query is failed\n\0".as_ptr()) as *const u8));
        if ((ret) > ((0 as i32))) {
            length = ((ret) as i64);
        }
        return length;
    }
    if (((((mc_addr_list).mc_cnt) as i32)) == ((0 as i32))) {
        ret = scnprintf(buf, ((buf_avail_len) as u64), ((b"\nMC addr list is empty\n\0".as_ptr()) as *const u8));
        if ((ret) > ((0 as i32))) {
            length = ((ret) as i64);
        }
        return length;
    }
    ret = scnprintf(buf, ((buf_avail_len) as u64), ((b"\nMC ADDR LIST DETAILS (mc_cnt = %u)\n\0".as_ptr()) as *const u8), (((mc_addr_list).mc_cnt) as i32));
    if ((ret) <= ((0 as i32))) {
        return length;
    }
    { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((mc_addr_list).mc_cnt) as i32)))) { break '__kf_loop_1; }
            if ((length) >= (buf_avail_len)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_mc_addr_list_info_debugfs\0".as_ptr()) as *const u8));
                return buf_avail_len;
            }
            ret = scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"%pM\n\0".as_ptr()) as *const u8), (((&raw mut ((*((((&raw mut (mc_addr_list).mc_addr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8));
            if ((ret) <= ((0 as i32))) {
                return length;
            }
            { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
        }
    }
    if ((length) >= (buf_avail_len)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_mc_addr_list_info_debugfs\0".as_ptr()) as *const u8));
        return buf_avail_len;
    }
    ret = scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"mc_filter_applied = %u\n\0".as_ptr()) as *const u8), (((mc_addr_list).is_filter_applied) as i32));
    if ((ret) <= ((0 as i32))) {
        return length;
    }
    { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
    return length;
}

// source line 134
unsafe extern "C" fn wlan_hdd_arp_offload_info_debugfs(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut length: i64 = 0 as i64;
    let mut ret_val: i32 = 0 as i32;
    let mut info: pmo_arp_offload_params = core::mem::zeroed::<pmo_arp_offload_params>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    '__lbl_len_adj: {
        length = (0 as i64);
        info = { let mut __init: pmo_arp_offload_params = core::mem::zeroed();
__init.enable = (0 as u8);
__init };
        vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((86 as i32)) as u32), ((b"wlan_hdd_arp_offload_info_debugfs\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            return (0 as i64);
        }
        status = ucfg_pmo_get_arp_offload_params(vdev, (((&raw mut (info))) as *mut pmo_arp_offload_params));
        __hdd_objmgr_put_vdev_by_user(vdev, (((86 as i32)) as u32), ((b"wlan_hdd_arp_offload_info_debugfs\0".as_ptr()) as *const u8));
        if (!((((0 as u32)) == (status)))) {
            ret_val = scnprintf(buf, ((buf_avail_len) as u64), ((b"\nARP OFFLOAD QUERY FAILED\n\0".as_ptr()) as *const u8));
            break '__lbl_len_adj;
        }
        if (!((info).is_offload_applied)) {
            ret_val = scnprintf(buf, ((buf_avail_len) as u64), ((b"\nARP OFFLOAD: DISABLED\n\0".as_ptr()) as *const u8));
        } else {
            ret_val = scnprintf(buf, ((buf_avail_len) as u64), ((b"\nARP OFFLOAD: ENABLED (%u.%u.%u.%u)\n\0".as_ptr()) as *const u8), (((*((((&raw mut (info).host_ipv4_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (info).host_ipv4_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (info).host_ipv4_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (info).host_ipv4_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32));
        }
    } // label: len_adj
    if ((ret_val) <= ((0 as i32))) {
        return length;
    }
    length = ((ret_val) as i64);
    return length;
    0 as i64
}

// source line 184
unsafe extern "C" fn ipv6_addr_string(mut buffer: *mut u8, mut ipv6_addr: *mut u8) {
    let mut a: *mut u8 = ipv6_addr;
    scnprintf(buffer, (((47 as i32)) as u64), ((b"%02x%02x::%02x%02x::%02x%02x::%02x%02x::%02x%02x::%02x%02x::%02x%02x::%02x%02x\0".as_ptr()) as *const u8), (((*(a).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(a).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(a).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(a).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(a).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(a).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(a).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(a).wrapping_offset(((7 as i32)) as isize))) as i32), (((*(a).wrapping_offset(((8 as i32)) as isize))) as i32), (((*(a).wrapping_offset(((9 as i32)) as isize))) as i32), (((*(a).wrapping_offset(((10 as i32)) as isize))) as i32), (((*(a).wrapping_offset(((11 as i32)) as isize))) as i32), (((*(a).wrapping_offset(((12 as i32)) as isize))) as i32), (((*(a).wrapping_offset(((13 as i32)) as isize))) as i32), (((*(a).wrapping_offset(((14 as i32)) as isize))) as i32), (((*(a).wrapping_offset(((15 as i32)) as isize))) as i32));
}

// source line 201
unsafe extern "C" fn hdd_ipv6_scope_str(mut scope: u32) -> *mut u8 {
    match ((scope) as i128) {
        1 => '__kf_sw_1: {
            return ((b"Node Local\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"Link Local\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"Site Local\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"Org Local\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"Global\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Invalid\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 229
unsafe extern "C" fn wlan_hdd_ns_offload_info_debugfs(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut length: i64 = (0 as i64);
    let mut ret: i32 = 0 as i32;
    let mut info: pmo_ns_offload_params = { let mut __init: pmo_ns_offload_params = core::mem::zeroed();
__init.enable = (0 as u8);
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((86 as i32)) as u32), ((b"wlan_hdd_ns_offload_info_debugfs\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return (0 as i64);
    }
    status = ucfg_pmo_get_ns_offload_params(vdev, (((&raw mut (info))) as *mut pmo_ns_offload_params));
    __hdd_objmgr_put_vdev_by_user(vdev, (((86 as i32)) as u32), ((b"wlan_hdd_ns_offload_info_debugfs\0".as_ptr()) as *const u8));
    if (!((((0 as u32)) == (status)))) {
        ret = scnprintf(buf, ((buf_avail_len) as u64), ((b"\nNS OFFLOAD QUERY FAILED\n\0".as_ptr()) as *const u8));
        if ((ret) <= ((0 as i32))) {
            return length;
        }
        { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
        return length;
    }
    ret = scnprintf(buf, ((buf_avail_len) as u64), ((b"\nNS OFFLOAD DETAILS\n\0".as_ptr()) as *const u8));
    if ((ret) <= ((0 as i32))) {
        return length;
    }
    { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
    if ((length) >= (buf_avail_len)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_ns_offload_info_debugfs\0".as_ptr()) as *const u8));
        return buf_avail_len;
    }
    if (!((info).is_offload_applied)) {
        ret = scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"NS offload is not enabled\n\0".as_ptr()) as *const u8));
        if ((ret) <= ((0 as i32))) {
            return length;
        }
        { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
        return length;
    }
    ret = scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"NS offload enabled, %u ns addresses offloaded\n\0".as_ptr()) as *const u8), (info).num_ns_offload_count);
    if ((ret) <= ((0 as i32))) {
        return length;
    }
    { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((info).num_ns_offload_count))) { break '__kf_loop_1; }
            let mut ipv6_str: [u8; 47] = core::mem::zeroed::<[u8; 47]>();
            let mut cast_string: [u8; 12] = core::mem::zeroed::<[u8; 12]>();
            let mut scope_string: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            if ((length) >= (buf_avail_len)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_ns_offload_info_debugfs\0".as_ptr()) as *const u8));
                return buf_avail_len;
            }
            ipv6_addr_string((((&raw mut (ipv6_str))) as *mut u8), (((((((&raw mut (info).target_ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut u8));
            scope_string = hdd_ipv6_scope_str((*((((&raw mut (info).scope)) as *mut u32)).wrapping_offset((i) as isize)));
            if (((((*((((&raw mut (info).target_ipv6_addr_ac_type)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((1 as i32))) {
                sized_strscpy((((&raw mut (cast_string))) as *mut u8), ((b"(ANY CAST)\0".as_ptr()) as *const u8), (((12 as i32)) as u64));
            } else {
                sized_strscpy((((&raw mut (cast_string))) as *mut u8), ((b"(UNI CAST)\0".as_ptr()) as *const u8), (((12 as i32)) as u64));
            }
            ret = scnprintf((buf).wrapping_offset((length) as isize), ((((buf_avail_len).wrapping_sub(length))) as u64), ((b"%u. %s %s and scope is: %s\n\0".as_ptr()) as *const u8), ((i).wrapping_add((((1 as i32)) as u32))), (((&raw mut (ipv6_str))) as *mut u8), (((&raw mut (cast_string))) as *mut u8), scope_string);
            if ((ret) <= ((0 as i32))) {
                return length;
            }
            { let __old = length; let __nv = __old.wrapping_add(((ret) as i64)); length = __nv; __nv };
        }
    }
    return length;
}

// source line 345
unsafe extern "C" fn wlan_hdd_apf_info_debugfs(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut length: i64 = (0 as i64);
    let mut ret_val: i32 = 0 as i32;
    let mut apf_enabled: bool = false;
    if (((*(hdd_ctx)).apf_version) > ((((2 as i32)) as u32))) {
        apf_enabled = ((*(adapter)).apf_context).apf_enabled;
    } else {
        apf_enabled = (*(hdd_ctx)).apf_enabled_v2;
    }
    ret_val = scnprintf(buf, ((buf_avail_len) as u64), ((b"\nAPF OFFLOAD DETAILS, offload_applied: %u\n\n\0".as_ptr()) as *const u8), ((apf_enabled) as i32));
    if ((ret_val) <= ((0 as i32))) {
        return length;
    }
    length = ((ret_val) as i64);
    return length;
}

// source line 378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_debugfs_update_filters_info(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut buf: *mut u8, mut buf_avail_len: i64) -> i64 {
    let mut len: i64 = 0 as i64;
    let mut ret_val: i32 = 0 as i32;
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    len = wlan_hdd_current_time_info_debugfs(buf, buf_avail_len);
    if ((len) >= (buf_avail_len)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_debugfs_update_filters_info\0".as_ptr()) as *const u8));
        return buf_avail_len;
    }
    if (((*(adapter)).device_mode) != ((0 as u32))) {
        ret_val = scnprintf((buf).wrapping_offset((len) as isize), ((((buf_avail_len).wrapping_sub(len))) as u64), ((b"Interface is not operating in STA mode\n\0".as_ptr()) as *const u8));
        if ((ret_val) <= ((0 as i32))) {
            return len;
        }
        { let __old = len; let __nv = __old.wrapping_add(((ret_val) as i64)); len = __nv; __nv };
        return len;
    }
    hdd_sta_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
    if (!(hdd_cm_is_vdev_associated((*(adapter)).deflink))) {
        ret_val = scnprintf((buf).wrapping_offset((len) as isize), ((((buf_avail_len).wrapping_sub(len))) as u64), ((b"\nSTA is not connected\n\0".as_ptr()) as *const u8));
        if ((ret_val) <= ((0 as i32))) {
            return len;
        }
        { let __old = len; let __nv = __old.wrapping_add(((ret_val) as i64)); len = __nv; __nv };
        return len;
    }
    { let __old = len; let __nv = __old.wrapping_add(wlan_hdd_mc_addr_list_info_debugfs(hdd_ctx, adapter, (buf).wrapping_offset((len) as isize), ((buf_avail_len).wrapping_sub(len)))); len = __nv; __nv };
    if ((len) >= (buf_avail_len)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_debugfs_update_filters_info\0".as_ptr()) as *const u8));
        return buf_avail_len;
    }
    { let __old = len; let __nv = __old.wrapping_add(wlan_hdd_arp_offload_info_debugfs(hdd_ctx, adapter, (buf).wrapping_offset((len) as isize), ((buf_avail_len).wrapping_sub(len)))); len = __nv; __nv };
    if ((len) >= (buf_avail_len)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_debugfs_update_filters_info\0".as_ptr()) as *const u8));
        return buf_avail_len;
    }
    { let __old = len; let __nv = __old.wrapping_add(wlan_hdd_ns_offload_info_debugfs(hdd_ctx, adapter, (buf).wrapping_offset((len) as isize), ((buf_avail_len).wrapping_sub(len)))); len = __nv; __nv };
    if ((len) >= (buf_avail_len)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No sufficient buf_avail_len\0".as_ptr()) as *const u8), ((b"wlan_hdd_debugfs_update_filters_info\0".as_ptr()) as *const u8));
        return buf_avail_len;
    }
    { let __old = len; let __nv = __old.wrapping_add(wlan_hdd_apf_info_debugfs(hdd_ctx, adapter, (buf).wrapping_offset((len) as isize), ((buf_avail_len).wrapping_sub(len)))); len = __nv; __nv };
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return len;
}

