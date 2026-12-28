// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_power
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_power.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wlan_suspend_resume_event(mut state: u8) {
    let mut suspend_state: host_event_suspend = core::mem::zeroed::<host_event_suspend>();
    qdf_mem_zero((((((&raw mut (suspend_state))) as *mut host_event_suspend)) as *mut core::ffi::c_void), (((1u64)) as u32));
    (suspend_state).state = state;
    {
        host_diag_event_report_payload((((2743 as i32)) as u16), (((1u64)) as u16), (((((&raw mut (suspend_state))) as *mut host_event_suspend)) as *mut core::ffi::c_void));
    }
}

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wlan_offload_event(mut r#type: u8, mut state: u8) {
    let mut host_offload: host_event_offload_req = core::mem::zeroed::<host_event_offload_req>();
    qdf_mem_zero((((((&raw mut (host_offload))) as *mut host_event_offload_req)) as *mut core::ffi::c_void), (((2u64)) as u32));
    (host_offload).offload_type = r#type;
    (host_offload).state = state;
    {
        host_diag_event_report_payload((((2744 as i32)) as u16), (((2u64)) as u16), (((((&raw mut (host_offload))) as *mut host_event_offload_req)) as *mut core::ffi::c_void));
    }
}

// source line 187
unsafe extern "C" fn hdd_enable_gtk_offload(mut vdev: *mut wlan_objmgr_vdev) {
    let mut status: u32 = ucfg_pmo_enable_gtk_offload_in_fwr(vdev);
    if ((status) != ((0 as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to enable gtk offload\0".as_ptr()) as *const u8));
    }
}

// source line 206
unsafe extern "C" fn hdd_send_igmp_offload_params(mut adapter: *mut hdd_adapter, mut vdev: *mut wlan_objmgr_vdev, mut enable: bool) -> u32 {
    let mut in_dev: *mut in_device = (*((*(adapter)).dev)).ip_ptr;
    let mut ip_list: *mut ip_mc_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ip_mc_list);
    let mut igmp_req: *mut pmo_igmp_offload_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_igmp_offload_req);
    let mut count: i32 = (0 as i32);
    let mut status: u32 = 0 as u32;
    if (!(!(in_dev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: in_dev is NULL\0".as_ptr()) as *const u8), ((b"hdd_send_igmp_offload_params\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ip_list = (*(in_dev)).mc_list;
    if (!(!(ip_list).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"ip list empty\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    igmp_req = ((__qdf_mem_malloc((56u64), ((b"hdd_send_igmp_offload_params\0".as_ptr()) as *const u8), (((226 as i32)) as u32))) as *mut pmo_igmp_offload_req);
    if (!(!(igmp_req).is_null())) {
        return (((16 as i32)) as u32);
    }
    '__kf_loop_1: while ((((((!(ip_list).is_null()) && (((*(ip_list)).multiaddr) != 0))) && ((((enable) as i32)) != 0))) && (((count) < ((10 as i32))))) {
        if (((((16777440 as i32)) as u32)) != ((*(ip_list)).multiaddr)) {
            (*((((&raw mut (*(igmp_req)).grp_ip_address)) as *mut u32)).wrapping_offset((count) as isize)) = (*(ip_list)).multiaddr;
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        }
        ip_list = (*(ip_list)).next;
    }
    (*(igmp_req)).enable = enable;
    (*(igmp_req)).num_grp_ip_address = ((count) as u32);
    status = ucfg_pmo_enable_igmp_offload(vdev, igmp_req);
    if ((status) != ((0 as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to configure igmp offload\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((igmp_req) as *mut core::ffi::c_void));
    return status;
}

// source line 259
unsafe extern "C" fn hdd_enable_igmp_offload(mut adapter: *mut hdd_adapter, mut vdev: *mut wlan_objmgr_vdev) {
    let mut status: u32 = hdd_send_igmp_offload_params(adapter, vdev, ((1 as i32)) != 0);
    if ((status) != ((0 as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to enable igmp offload\0".as_ptr()) as *const u8));
    }
}

// source line 278
unsafe extern "C" fn hdd_disable_igmp_offload(mut adapter: *mut hdd_adapter, mut vdev: *mut wlan_objmgr_vdev) {
    let mut status: u32 = hdd_send_igmp_offload_params(adapter, vdev, ((0 as i32)) != 0);
    if ((status) != ((0 as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to disable igmp offload\0".as_ptr()) as *const u8));
    }
}

// source line 313
unsafe extern "C" fn hdd_disable_gtk_offload(mut adapter: *mut hdd_adapter, mut vdev: *mut wlan_objmgr_vdev) {
    let mut gtk_rsp_request: pmo_gtk_rsp_req = core::mem::zeroed::<pmo_gtk_rsp_req>();
    let mut status: u32 = 0 as u32;
    (gtk_rsp_request).callback = Some(wlan_hdd_cfg80211_update_replay_counter_cb);
    (gtk_rsp_request).callback_context = ((adapter) as *mut core::ffi::c_void);
    status = ucfg_pmo_get_gtk_rsp(vdev, (((&raw mut (gtk_rsp_request))) as *mut pmo_gtk_rsp_req));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send get gtk rsp status:%d\0".as_ptr()) as *const u8), ((b"hdd_disable_gtk_offload\0".as_ptr()) as *const u8), status);
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"send get_gtk_rsp successful\0".as_ptr()) as *const u8));
    status = ucfg_pmo_disable_gtk_offload_in_fwr(vdev);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Failed to disable gtk offload\0".as_ptr()) as *const u8), ((b"hdd_disable_gtk_offload\0".as_ptr()) as *const u8));
    }
}

// source line 349
unsafe extern "C" fn __wlan_hdd_ipv6_changed(mut net_dev: *mut net_device, mut event: u64) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut errno: i32 = 0 as i32;
    '__lbl_exit: {
        adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(net_dev)).name)) as *mut u8));
        errno = __hdd_validate_adapter(adapter, ((b"__wlan_hdd_ipv6_changed\0".as_ptr()) as *const u8));
        if (((errno) != 0) || ((((*(adapter)).dev) != (net_dev)))) {
            break '__lbl_exit;
        }
        hdd_ctx = (*(adapter)).hdd_ctx;
        errno = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_ipv6_changed\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            break '__lbl_exit;
        }
        if ((((event) == ((((1 as i32)) as u64)))) && ((((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32))))))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"invoking sme_dhcp_done_ind\0".as_ptr()) as *const u8));
            sme_dhcp_done_ind((*(hdd_ctx)).mac_handle, (*((*(adapter)).deflink)).vdev_id);
            schedule_work((((&raw mut (*(adapter)).ipv6_notifier_work)) as *mut work_struct));
        }
    } // label: exit
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 383
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_ipv6_changed(mut nb: *mut notifier_block, mut data: u64, mut context: *mut core::ffi::c_void) -> i32 {
    let mut ifa: *mut inet6_ifaddr = ((context) as *mut inet6_ifaddr);
    let mut net_dev: *mut net_device = (*((*(ifa)).idev)).dev;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    if (__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_ipv6_changed\0".as_ptr()) as *const u8))) != 0 {
        return (0 as i32);
    }
    __wlan_hdd_ipv6_changed(net_dev, data);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_ipv6_changed\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 412
unsafe extern "C" fn hdd_fill_ipv6_uc_addr(mut idev: *mut inet6_dev, mut ipv6_uc_addr: *mut [u8; 16], mut ipv6addr_type: *mut u8, mut scope_array: *mut u32, mut count: *mut u32) -> i32 {
    let mut ifa: *mut inet6_ifaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut inet6_ifaddr);
    let mut p: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut scope: u32 = 0 as u32;
    _raw_read_lock_bh((((&raw mut (*(idev)).lock)) as *mut rwlock));
    {
        p = (*((((&raw mut (*(idev)).addr_list)) as *mut list_head))).next;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut list_head = (*(p)).next; p = __v; __v }; }
            if !((!((list_is_head(((p) as *const list_head), (((((&raw mut (*(idev)).addr_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(count))) >= ((((16 as i32)) as u32))) {
                _raw_read_unlock_bh((((&raw mut (*(idev)).lock)) as *mut rwlock));
                return ((22 as i32)).wrapping_neg();
            }
            ifa = { {
}
(((((((p) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((200 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut inet6_ifaddr) };
            if ((((*(ifa)).flags) & ((((8 as i32)) as u32)))) != 0 {
                continue '__kf_loop_1;
            }
            scope = ((ipv6_addr_src_scope((((((&raw mut (*(ifa)).addr)) as *mut in6_addr)) as *const in6_addr))) as u32);
            match ((scope) as i128) {
                14 | 2 => '__kf_sw_2: {
                    qdf_mem_copy(((((((ipv6_uc_addr).wrapping_offset(((*(count))) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*(ifa)).addr).in6_u).u6_addr8)) as *mut [u8; 16])) as *const core::ffi::c_void), (((16u64)) as u32));
                    (*(ipv6addr_type).wrapping_offset(((*(count))) as isize)) = (0 as u8);
                    (*(scope_array).wrapping_offset(((*(count))) as isize)) = ucfg_pmo_ns_addr_scope(scope);
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Index %d scope = %s UC-Address: %pI6\0".as_ptr()) as *const u8), (*(count)), (if ((scope) == ((((2 as i32)) as u32))) { ((b"LINK LOCAL\0".as_ptr()) as *mut u8) } else { ((b"GLOBAL\0".as_ptr()) as *mut u8) }), ((((ipv6_uc_addr).wrapping_offset(((*(count))) as isize))) as *mut u8));
                    { let __lp = (count) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: The Scope %d is not supported\0".as_ptr()) as *const u8), ((b"hdd_fill_ipv6_uc_addr\0".as_ptr()) as *const u8), scope);
                },
            }
        }
    }
    _raw_read_unlock_bh((((&raw mut (*(idev)).lock)) as *mut rwlock));
    return (0 as i32);
}

// source line 465
unsafe extern "C" fn hdd_fill_ipv6_ac_addr(mut idev: *mut inet6_dev, mut ipv6_ac_addr: *mut [u8; 16], mut ipv6addr_type: *mut u8, mut scope_array: *mut u32, mut count: *mut u32) -> i32 {
    let mut ifaca: *mut ifacaddr6 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ifacaddr6);
    let mut scope: u32 = 0 as u32;
    _raw_read_lock_bh((((&raw mut (*(idev)).lock)) as *mut rwlock));
    {
        ifaca = (*(idev)).ac_list;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ifacaddr6 = (*(ifaca)).aca_next; ifaca = __v; __v }; }
            if !(!(ifaca).is_null()) { break '__kf_loop_1; }
            if (((*(count))) >= ((((16 as i32)) as u32))) {
                _raw_read_unlock_bh((((&raw mut (*(idev)).lock)) as *mut rwlock));
                return ((22 as i32)).wrapping_neg();
            }
            scope = ((ipv6_addr_src_scope((((((&raw mut (*(ifaca)).aca_addr)) as *mut in6_addr)) as *const in6_addr))) as u32);
            match ((scope) as i128) {
                14 | 2 => '__kf_sw_2: {
                    qdf_mem_copy(((((((ipv6_ac_addr).wrapping_offset(((*(count))) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(ifaca)).aca_addr)) as *mut in6_addr)) as *const core::ffi::c_void), (((16u64)) as u32));
                    (*(ipv6addr_type).wrapping_offset(((*(count))) as isize)) = (((1 as i32)) as u8);
                    (*(scope_array).wrapping_offset(((*(count))) as isize)) = ucfg_pmo_ns_addr_scope(scope);
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Index %d scope = %s AC-Address: %pI6\0".as_ptr()) as *const u8), (*(count)), (if ((scope) == ((((2 as i32)) as u32))) { ((b"LINK LOCAL\0".as_ptr()) as *mut u8) } else { ((b"GLOBAL\0".as_ptr()) as *mut u8) }), ((((ipv6_ac_addr).wrapping_offset(((*(count))) as isize))) as *mut u8));
                    { let __lp = (count) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: The Scope %d is not supported\0".as_ptr()) as *const u8), ((b"hdd_fill_ipv6_ac_addr\0".as_ptr()) as *const u8), scope);
                },
            }
        }
    }
    _raw_read_unlock_bh((((&raw mut (*(idev)).lock)) as *mut rwlock));
    return (0 as i32);
}

// source line 503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_enable_ns_offload(mut adapter: *mut hdd_adapter, mut vdev: *mut wlan_objmgr_vdev, mut trigger: u32) {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut in6_dev: *mut inet6_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut inet6_dev);
    let mut ns_req: *mut pmo_ns_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_ns_req);
    let mut status: u32 = 0 as u32;
    let mut errno: i32 = 0 as i32;
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_out: {
        '__lbl_free_req: {
            '__lbl_skip_cache_ns: {
                hdd_ctx = (*(adapter)).hdd_ctx;
                psoc = (*(hdd_ctx)).psoc;
                __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
                if (!(!(psoc).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"hdd_enable_ns_offload\0".as_ptr()) as *const u8));
                    break '__lbl_out;
                }
                in6_dev = __in6_dev_get((((*(adapter)).dev) as *const net_device));
                if (!(!(in6_dev).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: IPv6 dev does not exist. Failed to request NSOffload\0".as_ptr()) as *const u8), ((b"hdd_enable_ns_offload\0".as_ptr()) as *const u8));
                    break '__lbl_out;
                }
                ns_req = ((__qdf_mem_malloc((360u64), ((b"hdd_enable_ns_offload\0".as_ptr()) as *const u8), (((528 as i32)) as u32))) as *mut pmo_ns_req);
                if (!(!(ns_req).is_null())) {
                    break '__lbl_out;
                }
                vdev_id = wlan_vdev_get_id(vdev);
                (*(ns_req)).psoc = psoc;
                (*(ns_req)).vdev_id = vdev_id;
                (*(ns_req)).trigger = trigger;
                (*(ns_req)).count = (0 as u32);
                status = ucfg_pmo_ns_offload_check(psoc, trigger, vdev_id);
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"NS offload is not required\0".as_ptr()) as *const u8));
                    break '__lbl_free_req;
                }
                ucfg_pmo_set_ns_offload_enable_dynamic(vdev, trigger, ((1 as i32)) != 0);
                if (!(ucfg_pmo_get_ns_offload_enable_dynamic(vdev))) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"NS offload is dynamically disabled\0".as_ptr()) as *const u8));
                    break '__lbl_free_req;
                }
                if ucfg_pmo_get_arp_ns_offload_dynamic_disable(vdev) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Dynamic arp ns offload disabled\0".as_ptr()) as *const u8));
                    ucfg_pmo_flush_ns_offload_req(vdev);
                    break '__lbl_skip_cache_ns;
                }
                errno = hdd_fill_ipv6_uc_addr(in6_dev, (((&raw mut (*(ns_req)).ipv6_addr)) as *mut [u8; 16]), (((&raw mut (*(ns_req)).ipv6_addr_type)) as *mut u8), (((&raw mut (*(ns_req)).scope)) as *mut u32), (((&raw mut (*(ns_req)).count)) as *mut u32));
                if (errno) != 0 {
                    hdd_disable_ns_offload(adapter, vdev, trigger);
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Max supported addresses: disabling NS offload\0".as_ptr()) as *const u8));
                    break '__lbl_free_req;
                }
                errno = hdd_fill_ipv6_ac_addr(in6_dev, (((&raw mut (*(ns_req)).ipv6_addr)) as *mut [u8; 16]), (((&raw mut (*(ns_req)).ipv6_addr_type)) as *mut u8), (((&raw mut (*(ns_req)).scope)) as *mut u32), (((&raw mut (*(ns_req)).count)) as *mut u32));
                if (errno) != 0 {
                    hdd_disable_ns_offload(adapter, vdev, trigger);
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Max supported addresses: disabling NS offload\0".as_ptr()) as *const u8));
                    break '__lbl_free_req;
                }
                status = ucfg_pmo_cache_ns_offload_req(ns_req);
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to cache ns request; status:%d\0".as_ptr()) as *const u8), status);
                    break '__lbl_free_req;
                }
            } // label: skip_cache_ns
            status = ucfg_pmo_enable_ns_offload_in_fwr(vdev, trigger);
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to enable ns offload; status:%d\0".as_ptr()) as *const u8), status);
                break '__lbl_free_req;
            }
            hdd_wlan_offload_event((((2 as i32)) as u8), (((1 as i32)) as u8));
        } // label: free_req
        __qdf_mem_free(((ns_req) as *mut core::ffi::c_void));
    } // label: out
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_disable_ns_offload(mut adapter: *mut hdd_adapter, mut vdev: *mut wlan_objmgr_vdev, mut trigger: u32) {
    let mut status: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    '__lbl_out: {
        hdd_ctx = (*(adapter)).hdd_ctx;
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        status = ucfg_pmo_ns_offload_check((*(hdd_ctx)).psoc, trigger, wlan_vdev_get_id(vdev));
        if ((status) != ((0 as u32))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Flushing of NS offload not required\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        status = ucfg_pmo_flush_ns_offload_req(vdev);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to flush NS Offload\0".as_ptr()) as *const u8), ((b"hdd_disable_ns_offload\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        if (!(ucfg_pmo_get_ns_offload_enable_dynamic(vdev))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"NS offload is already dynamically disabled\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        ucfg_pmo_set_ns_offload_enable_dynamic(vdev, trigger, ((0 as i32)) != 0);
        status = ucfg_pmo_disable_ns_offload_in_fwr(vdev, trigger);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to disable NS Offload\0".as_ptr()) as *const u8), ((b"hdd_disable_ns_offload\0".as_ptr()) as *const u8));
        } else {
            hdd_wlan_offload_event((((2 as i32)) as u8), (0 as u8));
        }
    } // label: out
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 643
unsafe extern "C" fn hdd_send_mlo_ps_to_fw(mut adapter: *mut hdd_adapter) {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    if (!(!(adapter).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null hdd_adapter pointer\0".as_ptr()) as *const u8), ((b"hdd_send_mlo_ps_to_fw\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    mac_handle = hdd_adapter_get_mac_handle(adapter);
    if (!(!(mac_handle).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null mac_handle pointer\0".as_ptr()) as *const u8), ((b"hdd_send_mlo_ps_to_fw\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    {
        { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
            if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_1; }
            sme_ps_update(mac_handle, (((*(link_info)).vdev_id) as u32));
        }
    }
}

// source line 697
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_send_ps_config_to_fw(mut adapter: *mut hdd_adapter) {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut is_mlo_vdev: bool = false;
    if (__hdd_validate_adapter(adapter, ((b"hdd_send_ps_config_to_fw\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    is_mlo_vdev = wlan_vdev_mlme_is_mlo_vdev((*((*(adapter)).deflink)).vdev);
    if (!(is_mlo_vdev)) {
        sme_ps_update((*(hdd_ctx)).mac_handle, (((*((*(adapter)).deflink)).vdev_id) as u32));
        return;
    }
    hdd_send_mlo_ps_to_fw(adapter);
}

// source line 728
unsafe extern "C" fn __hdd_ipv6_notifier_work_queue(mut adapter: *mut hdd_adapter) {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut errno: i32 = 0 as i32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_exit: {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        errno = __hdd_validate_adapter(adapter, ((b"__hdd_ipv6_notifier_work_queue\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            break '__lbl_exit;
        }
        hdd_ctx = (*(adapter)).hdd_ctx;
        errno = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_ipv6_notifier_work_queue\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            break '__lbl_exit;
        }
        vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((6 as i32)) as u32), ((b"__hdd_ipv6_notifier_work_queue\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            break '__lbl_exit;
        }
        hdd_enable_ns_offload(adapter, vdev, (((5 as i32)) as u32));
        hdd_enable_icmp_offload(adapter, vdev, (((5 as i32)) as u32));
        hdd_send_ps_config_to_fw(adapter);
        __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"__hdd_ipv6_notifier_work_queue\0".as_ptr()) as *const u8));
    } // label: exit
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 758
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ipv6_notifier_work_queue(mut work: *mut work_struct) {
    let mut adapter: *mut hdd_adapter = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_adapter) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    if (__osif_vdev_sync_op_start((*(adapter)).dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_ipv6_notifier_work_queue\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    __hdd_ipv6_notifier_work_queue(adapter);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_ipv6_notifier_work_queue\0".as_ptr()) as *const u8));
}

// source line 773
unsafe extern "C" fn hdd_enable_hw_filter(mut vdev: *mut wlan_objmgr_vdev) {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    status = ucfg_pmo_enable_hw_filter_in_fwr(vdev);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Failed to enable hardware filter\0".as_ptr()) as *const u8), ((b"hdd_enable_hw_filter\0".as_ptr()) as *const u8));
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 786
unsafe extern "C" fn hdd_disable_hw_filter(mut vdev: *mut wlan_objmgr_vdev) {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    status = ucfg_pmo_disable_hw_filter_in_fwr(vdev);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Failed to disable hardware filter\0".as_ptr()) as *const u8), ((b"hdd_disable_hw_filter\0".as_ptr()) as *const u8));
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 799
unsafe extern "C" fn hdd_enable_action_frame_patterns(mut vdev: *mut wlan_objmgr_vdev) {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    status = ucfg_pmo_enable_action_frame_patterns(vdev, (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Failed to enable action frame patterns\0".as_ptr()) as *const u8), ((b"hdd_enable_action_frame_patterns\0".as_ptr()) as *const u8));
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 813
unsafe extern "C" fn hdd_disable_action_frame_patterns(mut vdev: *mut wlan_objmgr_vdev) {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    status = ucfg_pmo_disable_action_frame_patterns(vdev);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Failed to disable action frame patterns\0".as_ptr()) as *const u8), ((b"hdd_disable_action_frame_patterns\0".as_ptr()) as *const u8));
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 826
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_enable_host_offloads(mut adapter: *mut hdd_adapter, mut trigger: u32) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_out: {
        '__lbl_put_vdev: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((86 as i32)) as u32), ((b"hdd_enable_host_offloads\0".as_ptr()) as *const u8));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_enable_host_offloads\0".as_ptr()) as *const u8));
                break '__lbl_out;
            }
            if (!(ucfg_pmo_is_vdev_supports_offload(vdev))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"offload is not supported on vdev opmode %d\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
                break '__lbl_put_vdev;
            }
            if (!(ucfg_pmo_is_vdev_connected(vdev))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"offload is not supported on disconnected vdevs\0".as_ptr()) as *const u8));
                break '__lbl_put_vdev;
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"enable offloads\0".as_ptr()) as *const u8));
            hdd_enable_arp_offload(adapter, vdev, trigger);
            hdd_enable_ns_offload(adapter, vdev, trigger);
            hdd_enable_mc_addr_filtering(adapter, trigger);
            if (((*(adapter)).device_mode) == ((0 as u32))) {
                hdd_enable_igmp_offload(adapter, vdev);
            }
            if (((*(adapter)).device_mode) != ((((11 as i32)) as u32))) {
                hdd_enable_hw_filter(vdev);
            }
            hdd_enable_action_frame_patterns(vdev);
        } // label: put_vdev
        __hdd_objmgr_put_vdev_by_user(vdev, (((86 as i32)) as u32), ((b"hdd_enable_host_offloads\0".as_ptr()) as *const u8));
    } // label: out
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 868
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_disable_host_offloads(mut adapter: *mut hdd_adapter, mut trigger: u32) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_out: {
        '__lbl_put_vdev: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((86 as i32)) as u32), ((b"hdd_disable_host_offloads\0".as_ptr()) as *const u8));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_disable_host_offloads\0".as_ptr()) as *const u8));
                break '__lbl_out;
            }
            if (!(ucfg_pmo_is_vdev_supports_offload(vdev))) {
                qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: offload is not supported on this vdev opmode: %d\0".as_ptr()) as *const u8), ((b"hdd_disable_host_offloads\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
                break '__lbl_put_vdev;
            }
            if (!(ucfg_pmo_is_vdev_connected(vdev))) {
                qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev is not connected\0".as_ptr()) as *const u8), ((b"hdd_disable_host_offloads\0".as_ptr()) as *const u8));
                break '__lbl_put_vdev;
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"disable offloads\0".as_ptr()) as *const u8));
            hdd_disable_gtk_offload(adapter, vdev);
            hdd_disable_arp_offload(adapter, vdev, trigger);
            hdd_disable_ns_offload(adapter, vdev, trigger);
            hdd_disable_mc_addr_filtering(adapter, trigger);
            if (((*(adapter)).device_mode) == ((0 as u32))) {
                hdd_disable_igmp_offload(adapter, vdev);
            }
            if (((*(adapter)).device_mode) != ((((11 as i32)) as u32))) {
                hdd_disable_hw_filter(vdev);
            }
            hdd_disable_action_frame_patterns(vdev);
        } // label: put_vdev
        __hdd_objmgr_put_vdev_by_user(vdev, (((86 as i32)) as u32), ((b"hdd_disable_host_offloads\0".as_ptr()) as *const u8));
    } // label: out
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 917
unsafe extern "C" fn hdd_lookup_ifaddr(mut adapter: *mut hdd_adapter) -> *mut in_ifaddr {
    let mut ifa: *mut in_ifaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut in_ifaddr);
    let mut in_dev: *mut in_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut in_device);
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is null\0".as_ptr()) as *const u8), ((b"hdd_lookup_ifaddr\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut in_ifaddr);
    }
    in_dev = __in_dev_get_rtnl((((*(adapter)).dev) as *const net_device));
    if (!(!(in_dev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get in_device\0".as_ptr()) as *const u8), ((b"hdd_lookup_ifaddr\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut in_ifaddr);
    }
    {
        ifa = (*(in_dev)).ifa_list;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut in_ifaddr = (*(ifa)).ifa_next; ifa = __v; __v }; }
            if !(!(ifa).is_null()) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut (*((*(adapter)).dev)).name)) as *mut u8)) as *const u8), (((((&raw mut (*(ifa)).ifa_label)) as *mut u8)) as *const u8))) != 0)) {
                return ifa;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut in_ifaddr);
}

// source line 949
unsafe extern "C" fn hdd_populate_ipv4_addr(mut adapter: *mut hdd_adapter, mut ipv4_addr: *mut u8) -> i32 {
    let mut ifa: *mut in_ifaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut in_ifaddr);
    let mut i: i32 = 0 as i32;
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is null\0".as_ptr()) as *const u8), ((b"hdd_populate_ipv4_addr\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(ipv4_addr).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ipv4_addr is null\0".as_ptr()) as *const u8), ((b"hdd_populate_ipv4_addr\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ifa = hdd_lookup_ifaddr(adapter);
    if (((!(!(ifa).is_null()))) || ((!(((*(ifa)).ifa_local) != 0)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ipv4 address not found\0".as_ptr()) as *const u8), ((b"hdd_populate_ipv4_addr\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            (*(ipv4_addr).wrapping_offset((i) as isize)) = (((((((*(ifa)).ifa_local) >> ((((i).wrapping_mul((8 as i32)))) as u32))) & ((((255 as i32)) as u32)))) as u8);
        }
    }
    return (0 as i32);
}

// source line 978
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_grat_arp_keepalive(mut adapter: *mut hdd_adapter) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut exit_code: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut req: keep_alive_req = { let mut __init: keep_alive_req = core::mem::zeroed();
__init.packetType = (((2 as i32)) as u8);
__init.dest_macaddr.bytes[0] = (((255 as i32)) as u8);
__init.dest_macaddr.bytes[1] = (((255 as i32)) as u8);
__init.dest_macaddr.bytes[2] = (((255 as i32)) as u8);
__init.dest_macaddr.bytes[3] = (((255 as i32)) as u8);
__init.dest_macaddr.bytes[4] = (((255 as i32)) as u8);
__init.dest_macaddr.bytes[5] = (((255 as i32)) as u8);
__init };
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is null\0".as_ptr()) as *const u8), ((b"hdd_set_grat_arp_keepalive\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is null\0".as_ptr()) as *const u8), ((b"hdd_set_grat_arp_keepalive\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    sta_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
    if (!(!(sta_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta_ctx is null\0".as_ptr()) as *const u8), ((b"hdd_set_grat_arp_keepalive\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    exit_code = hdd_populate_ipv4_addr(adapter, (((&raw mut (req).hostIpv4Addr)) as *mut u8));
    if (exit_code) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to populate ipv4 address\0".as_ptr()) as *const u8), ((b"hdd_set_grat_arp_keepalive\0".as_ptr()) as *const u8));
        return exit_code;
    }
    qdf_mem_copy((((((&raw mut (req).destIpv4Addr)) as *mut [u8; 4])) as *mut core::ffi::c_void), (((((&raw mut (req).hostIpv4Addr)) as *mut [u8; 4])) as *const core::ffi::c_void), (((4u64)) as u32));
    qdf_copy_macaddr((((&raw mut (req).bssid)) as *mut qdf_mac_addr), (((((&raw mut ((*(sta_ctx)).conn_info).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    ucfg_mlme_get_sta_keep_alive_period((*(hdd_ctx)).psoc, (((&raw mut (req).timePeriod)) as *mut u32));
    (req).sessionId = (*((*(adapter)).deflink)).vdev_id;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Setting gratuitous ARP keepalive; ipv4_addr:%u.%u.%u.%u\0".as_ptr()) as *const u8), (((*((((&raw mut (req).hostIpv4Addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (req).hostIpv4Addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (req).hostIpv4Addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (req).hostIpv4Addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32));
    status = sme_set_keep_alive((*(hdd_ctx)).mac_handle, (req).sessionId, (((&raw mut (req))) as *mut keep_alive_req));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set keepalive\0".as_ptr()) as *const u8), ((b"hdd_set_grat_arp_keepalive\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    return (0 as i32);
}

// source line 1045
unsafe extern "C" fn __hdd_ipv4_notifier_work_queue(mut adapter: *mut hdd_adapter) {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut errno: i32 = 0 as i32;
    let mut ifa: *mut in_ifaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut in_ifaddr);
    let mut val: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_exit: {
        '__lbl_vdev_ref: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            errno = __hdd_validate_adapter(adapter, ((b"__hdd_ipv4_notifier_work_queue\0".as_ptr()) as *const u8));
            if (errno) != 0 {
                break '__lbl_exit;
            }
            hdd_ctx = (*(adapter)).hdd_ctx;
            errno = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_ipv4_notifier_work_queue\0".as_ptr()) as *const u8));
            if (errno) != 0 {
                break '__lbl_exit;
            }
            vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((6 as i32)) as u32), ((b"__hdd_ipv4_notifier_work_queue\0".as_ptr()) as *const u8));
            if (!(!(vdev).is_null())) {
                break '__lbl_exit;
            }
            hdd_enable_arp_offload(adapter, vdev, (((4 as i32)) as u32));
            hdd_enable_icmp_offload(adapter, vdev, (((4 as i32)) as u32));
            status = ucfg_mlme_get_sta_keepalive_method((*(hdd_ctx)).psoc, (((&raw mut (val))) as *mut u32));
            if (((0 as u32)) != (status)) {
                break '__lbl_vdev_ref;
            }
            if ((val) == ((((2 as i32)) as u32))) {
                hdd_set_grat_arp_keepalive(adapter);
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"FILS Roaming support: %d\0".as_ptr()) as *const u8), (((*(hdd_ctx)).is_fils_roaming_supported) as i32));
            ifa = hdd_lookup_ifaddr(adapter);
            if ((!(ifa).is_null()) && (((((*(hdd_ctx)).is_fils_roaming_supported) as i32)) != 0)) {
                sme_send_hlp_ie_info((*(hdd_ctx)).mac_handle, wlan_vdev_get_id(vdev), (*(ifa)).ifa_local);
            }
            hdd_send_ps_config_to_fw(adapter);
        } // label: vdev_ref
        __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"__hdd_ipv4_notifier_work_queue\0".as_ptr()) as *const u8));
    } // label: exit
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 1095
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ipv4_notifier_work_queue(mut work: *mut work_struct) {
    let mut adapter: *mut hdd_adapter = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_adapter) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    if (__osif_vdev_sync_op_start((*(adapter)).dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_ipv4_notifier_work_queue\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    __hdd_ipv4_notifier_work_queue(adapter);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_ipv4_notifier_work_queue\0".as_ptr()) as *const u8));
}

// source line 1119
unsafe extern "C" fn __wlan_hdd_ipv4_changed(mut net_dev: *mut net_device) {
    let mut ifa: *mut in_ifaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut in_ifaddr);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut errno: i32 = 0 as i32;
    '__lbl_exit: {
        adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(net_dev)).name)) as *mut u8));
        errno = __hdd_validate_adapter(adapter, ((b"__wlan_hdd_ipv4_changed\0".as_ptr()) as *const u8));
        if (((errno) != 0) || ((((*(adapter)).dev) != (net_dev)))) {
            break '__lbl_exit;
        }
        hdd_ctx = (*(adapter)).hdd_ctx;
        errno = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_ipv4_changed\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            break '__lbl_exit;
        }
        if (((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32))))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"invoking sme_dhcp_done_ind\0".as_ptr()) as *const u8));
            sme_dhcp_done_ind((*(hdd_ctx)).mac_handle, (*((*(adapter)).deflink)).vdev_id);
            if (!(ucfg_pmo_is_arp_offload_enabled((*(hdd_ctx)).psoc))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Offload not enabled\0".as_ptr()) as *const u8));
                break '__lbl_exit;
            }
            ifa = hdd_lookup_ifaddr(adapter);
            if ((!(ifa).is_null()) && (((*(ifa)).ifa_local) != 0)) {
                schedule_work((((&raw mut (*(adapter)).ipv4_notifier_work)) as *mut work_struct));
            }
        }
    } // label: exit
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 1157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_ipv4_changed(mut nb: *mut notifier_block, mut data: u64, mut context: *mut core::ffi::c_void) -> i32 {
    let mut ifa: *mut in_ifaddr = ((context) as *mut in_ifaddr);
    let mut net_dev: *mut net_device = (*((*(ifa)).ifa_dev)).dev;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    if (__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_ipv4_changed\0".as_ptr()) as *const u8))) != 0 {
        return (0 as i32);
    }
    __wlan_hdd_ipv4_changed(net_dev);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_ipv4_changed\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1180
unsafe extern "C" fn wlan_hdd_is_cpu_cxpc_allowed(mut hdd_ctx: *mut hdd_context, mut vote: u64) -> bool {
    if ((vote) >= ((*((*(hdd_ctx)).config)).cpu_cxpc_threshold)) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 1189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_pm_qos_notify(mut nb: *mut notifier_block, mut curr_val: u64, mut context: *mut core::ffi::c_void) -> i32 {
    let mut hdd_ctx: *mut hdd_context = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1176 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_context) };
    let mut hif_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut is_any_sta_connected: bool = ((0 as i32)) != 0;
    if (((*(hdd_ctx)).driver_status) != ((((1 as i32)) as u32))) {
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Driver Module closed; skipping pm qos notify\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    hif_ctx = __cds_get_context((((61 as i32)) as u32), ((b"wlan_hdd_pm_qos_notify\0".as_ptr()) as *const u8));
    if (!(!(hif_ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    is_any_sta_connected = (((((hdd_is_any_sta_connected(hdd_ctx)) as i32)) != 0) || ((((hdd_is_any_cli_connected(hdd_ctx)) as i32)) != 0));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"PM QOS update: runtime_pm_prevented %d Current value: %ld, is_any_sta_connected %d\0".as_ptr()) as *const u8), (((*(hdd_ctx)).runtime_pm_prevented) as i32), curr_val, ((is_any_sta_connected) as i32));
    qdf_spin_lock_irqsave((((&raw mut (*(hdd_ctx)).pm_qos_lock)) as *mut qdf_spinlock), ((b"wlan_hdd_pm_qos_notify\0".as_ptr()) as *const u8));
    if (((((!((*(hdd_ctx)).runtime_pm_prevented))) && ((((is_any_sta_connected) as i32)) != 0))) && ((!(wlan_hdd_is_cpu_cxpc_allowed(hdd_ctx, curr_val))))) {
        hif_rtpm_get((((3 as i32)) as u8), (((8 as i32)) as u32));
        (*(hdd_ctx)).runtime_pm_prevented = ((1 as i32)) != 0;
    } else {
        if ((((((*(hdd_ctx)).runtime_pm_prevented) as i32)) != 0) && ((((wlan_hdd_is_cpu_cxpc_allowed(hdd_ctx, curr_val)) as i32)) != 0)) {
            hif_rtpm_put((((6 as i32)) as u8), (((8 as i32)) as u32));
            (*(hdd_ctx)).runtime_pm_prevented = ((0 as i32)) != 0;
        }
    }
    qdf_spin_unlock_irqrestore((((&raw mut (*(hdd_ctx)).pm_qos_lock)) as *mut qdf_spinlock));
    return (0 as i32);
}

// source line 1234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_is_cpu_pm_qos_in_progress(mut hdd_ctx: *mut hdd_context) -> bool {
    let mut curr_val_ns: i64 = 0 as i64;
    let mut curr_val_us: i64 = 0 as i64;
    let mut max_cpu_num: i32 = 0 as i32;
    if (((!(hdd_is_any_sta_connected(hdd_ctx)))) && ((!(hdd_is_any_cli_connected(hdd_ctx))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"No active wifi connections. Ignore PM QOS vote\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    max_cpu_num = ((((nr_cpu_ids).wrapping_sub((((1 as i32)) as u32)))) as i32);
    curr_val_ns = cpuidle_governor_latency_req(((max_cpu_num) as u32));
    curr_val_us = { let __a: i64 = curr_val_ns; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    __qdf_trace_noop((((51 as i32)) as u32), ((b"PM QoS current value: %lld\0".as_ptr()) as *const u8), curr_val_us);
    if (!(wlan_hdd_is_cpu_cxpc_allowed(hdd_ctx, ((curr_val_us) as u64)))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 1270
unsafe extern "C" fn hdd_get_ipv4_local_interface(mut adapter: *mut hdd_adapter) -> *mut in_ifaddr {
    let mut ifap: *mut *mut in_ifaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut in_ifaddr);
    let mut ifa: *mut in_ifaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut in_ifaddr);
    let mut in_dev: *mut in_device = __in_dev_get_rtnl((((*(adapter)).dev) as *const net_device));
    if !(in_dev).is_null() {
        {
            ifap = (((&raw mut (*(in_dev)).ifa_list)) as *mut *mut in_ifaddr);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut *mut in_ifaddr = (((&raw mut (*(ifa)).ifa_next)) as *mut *mut in_ifaddr); ifap = __v; __v }; }
                if !((({ let __v: *mut in_ifaddr = (*(ifap)); ifa = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut in_ifaddr)))) { break '__kf_loop_1; }
                if (!((strcmp((((((&raw mut (*((*(adapter)).dev)).name)) as *mut u8)) as *const u8), (((((&raw mut (*(ifa)).ifa_label)) as *mut u8)) as *const u8))) != 0)) {
                    return ifa;
                }
            }
        }
    }
    ifa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut in_ifaddr);
    return ifa;
}

// source line 1292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_enable_arp_offload(mut adapter: *mut hdd_adapter, mut vdev: *mut wlan_objmgr_vdev, mut trigger: u32) {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut arp_req: *mut pmo_arp_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_arp_req);
    let mut ifa: *mut in_ifaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut in_ifaddr);
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_free_req: {
        '__lbl_skip_cache_arp: {
            hdd_ctx = (*(adapter)).hdd_ctx;
            psoc = (*(hdd_ctx)).psoc;
            __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            arp_req = ((__qdf_mem_malloc((24u64), ((b"hdd_enable_arp_offload\0".as_ptr()) as *const u8), (((1305 as i32)) as u32))) as *mut pmo_arp_req);
            if (!(!(arp_req).is_null())) {
                return;
            }
            vdev_id = wlan_vdev_get_id(vdev);
            (*(arp_req)).psoc = psoc;
            (*(arp_req)).vdev_id = vdev_id;
            (*(arp_req)).trigger = trigger;
            status = ucfg_pmo_check_arp_offload(psoc, trigger, vdev_id);
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"ARP offload not required\0".as_ptr()) as *const u8));
                break '__lbl_free_req;
            }
            if ucfg_pmo_get_arp_ns_offload_dynamic_disable(vdev) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Dynamic arp ns offload disabled\0".as_ptr()) as *const u8));
                ucfg_pmo_flush_arp_offload_req(vdev);
                break '__lbl_skip_cache_arp;
            }
            ifa = hdd_get_ipv4_local_interface(adapter);
            if (((!(!(ifa).is_null()))) || ((!(((*(ifa)).ifa_local) != 0)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: IP Address is not assigned\0".as_ptr()) as *const u8), ((b"hdd_enable_arp_offload\0".as_ptr()) as *const u8));
                status = (((28 as i32)) as u32);
                break '__lbl_free_req;
            }
            (*(arp_req)).ipv4_addr = (*(ifa)).ifa_local;
            status = ucfg_pmo_cache_arp_offload_req(arp_req);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to cache arp offload req; status:%d\0".as_ptr()) as *const u8), ((b"hdd_enable_arp_offload\0".as_ptr()) as *const u8), status);
                break '__lbl_free_req;
            }
        } // label: skip_cache_arp
        status = ucfg_pmo_enable_arp_offload_in_fwr(vdev, trigger);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed arp offload config in fw; status:%d\0".as_ptr()) as *const u8), ((b"hdd_enable_arp_offload\0".as_ptr()) as *const u8), status);
            break '__lbl_free_req;
        }
        hdd_wlan_offload_event((0 as u8), (((1 as i32)) as u8));
    } // label: free_req
    __qdf_mem_free(((arp_req) as *mut core::ffi::c_void));
}

// source line 1365
unsafe extern "C" fn hdd_fill_ipv4_addr(mut adapter: *mut hdd_adapter, mut pmo_icmp_req: *mut pmo_icmp_offload) -> i32 {
    let mut ifa: *mut in_ifaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut in_ifaddr);
    let mut ipv4_addr_array: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut i: i32 = 0 as i32;
    ifa = hdd_get_ipv4_local_interface(adapter);
    if (((!(!(ifa).is_null()))) || ((!(((*(ifa)).ifa_local) != 0)))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"IP Address is not assigned\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (ipv4_addr_array))) as *mut u8)).wrapping_offset((i) as isize)) = (((((((*(ifa)).ifa_local) >> ((((i).wrapping_mul((8 as i32)))) as u32))) & ((((255 as i32)) as u32)))) as u8);
        }
    }
    qdf_mem_copy((((((&raw mut (*(pmo_icmp_req)).ipv4_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (ipv4_addr_array))) as *mut [u8; 4])) as *const core::ffi::c_void), (((4 as i32)) as u32));
    return (0 as i32);
}

// source line 1397
unsafe extern "C" fn hdd_fill_ipv6_addr(mut adapter: *mut hdd_adapter, mut pmo_icmp_req: *mut pmo_icmp_offload) -> i32 {
    let mut in6_dev: *mut inet6_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut inet6_dev);
    let mut ns_req: *mut pmo_ns_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_ns_req);
    let mut i: i32 = 0 as i32;
    let mut errno: i32 = 0 as i32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_free_req: {
        in6_dev = __in6_dev_get((((*(adapter)).dev) as *const net_device));
        if (!(!(in6_dev).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: IPv6 dev does not exist\0".as_ptr()) as *const u8), ((b"hdd_fill_ipv6_addr\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((22 as i32)).wrapping_neg();
        }
        ns_req = ((__qdf_mem_malloc((360u64), ((b"hdd_fill_ipv6_addr\0".as_ptr()) as *const u8), (((1410 as i32)) as u32))) as *mut pmo_ns_req);
        if (!(!(ns_req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(ns_req)).count = (0 as u32);
        errno = hdd_fill_ipv6_uc_addr(in6_dev, (((&raw mut (*(ns_req)).ipv6_addr)) as *mut [u8; 16]), (((&raw mut (*(ns_req)).ipv6_addr_type)) as *mut u8), (((&raw mut (*(ns_req)).scope)) as *mut u32), (((&raw mut (*(ns_req)).count)) as *mut u32));
        if (errno) != 0 {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Reached Max IPv6 supported address %d\0".as_ptr()) as *const u8), (*(ns_req)).count);
            break '__lbl_free_req;
        }
        errno = hdd_fill_ipv6_ac_addr(in6_dev, (((&raw mut (*(ns_req)).ipv6_addr)) as *mut [u8; 16]), (((&raw mut (*(ns_req)).ipv6_addr_type)) as *mut u8), (((&raw mut (*(ns_req)).scope)) as *mut u32), (((&raw mut (*(ns_req)).count)) as *mut u32));
        if (errno) != 0 {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Reached Max IPv6 supported address %d\0".as_ptr()) as *const u8), (*(ns_req)).count);
            break '__lbl_free_req;
        }
        (*(pmo_icmp_req)).ipv6_count = (((*(ns_req)).count) as u8);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(pmo_icmp_req)).ipv6_count) as i32)))) { break '__kf_loop_1; }
                qdf_mem_copy((((((((((&raw mut (*(pmo_icmp_req)).ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut [u8; 16])) as *mut core::ffi::c_void), (((((((((&raw mut (*(ns_req)).ipv6_addr)) as *mut [u8; 16])).wrapping_offset((i) as isize))) as *mut [u8; 16])) as *const core::ffi::c_void), (((16 as i32)) as u32));
            }
        }
    } // label: free_req
    __qdf_mem_free(((ns_req) as *mut core::ffi::c_void));
    return errno;
    0 as i32
}

// source line 1445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_enable_icmp_offload(mut adapter: *mut hdd_adapter, mut vdev: *mut wlan_objmgr_vdev, mut trigger: u32) {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pmo_icmp_req: *mut pmo_icmp_offload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_icmp_offload);
    let mut is_icmp_enable: bool = false;
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_free_req: {
        hdd_ctx = (*(adapter)).hdd_ctx;
        psoc = (*(hdd_ctx)).psoc;
        is_icmp_enable = ucfg_pmo_is_icmp_offload_enabled(psoc);
        if (!(is_icmp_enable)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"ICMP Offload not enabled\0".as_ptr()) as *const u8));
            return;
        }
        pmo_icmp_req = ((__qdf_mem_malloc((272u64), ((b"hdd_enable_icmp_offload\0".as_ptr()) as *const u8), (((1462 as i32)) as u32))) as *mut pmo_icmp_offload);
        if (!(!(pmo_icmp_req).is_null())) {
            return;
        }
        vdev_id = wlan_vdev_get_id(vdev);
        status = ucfg_pmo_check_icmp_offload(psoc, vdev_id);
        if (((0 as u32)) != (status)) {
            break '__lbl_free_req;
        }
        (*(pmo_icmp_req)).vdev_id = vdev_id;
        (*(pmo_icmp_req)).enable = is_icmp_enable;
        (*(pmo_icmp_req)).trigger = trigger;
        match ((trigger) as i128) {
            4 => '__kf_sw_1: {
                if (hdd_fill_ipv4_addr(adapter, pmo_icmp_req)) != 0 {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Unable to populate IPv4 Address\0".as_ptr()) as *const u8));
                    break '__lbl_free_req;
                }
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                if (hdd_fill_ipv6_addr(adapter, pmo_icmp_req)) != 0 {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Unable to populate IPv6 Address\0".as_ptr()) as *const u8));
                    break '__lbl_free_req;
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                }
                break '__lbl_free_req;
            },
        }
        status = ucfg_pmo_config_icmp_offload(psoc, pmo_icmp_req);
        if (((0 as u32)) != (status)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: icmp offload config in fw failed: %d\0".as_ptr()) as *const u8), ((b"hdd_enable_icmp_offload\0".as_ptr()) as *const u8), status);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        }
    } // label: free_req
    __qdf_mem_free(((pmo_icmp_req) as *mut core::ffi::c_void));
}

// source line 1502
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_disable_arp_offload(mut adapter: *mut hdd_adapter, mut vdev: *mut wlan_objmgr_vdev, mut trigger: u32) {
    let mut status: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    status = ucfg_pmo_check_arp_offload((*(hdd_ctx)).psoc, trigger, wlan_vdev_get_id(vdev));
    if ((status) != ((0 as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Flushing of ARP offload not required\0".as_ptr()) as *const u8));
        return;
    }
    status = ucfg_pmo_flush_arp_offload_req(vdev);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to flush arp Offload\0".as_ptr()) as *const u8), ((b"hdd_disable_arp_offload\0".as_ptr()) as *const u8));
        return;
    }
    status = ucfg_pmo_disable_arp_offload_in_fwr(vdev, trigger);
    if ((status) == ((0 as u32))) {
        hdd_wlan_offload_event((0 as u8), (0 as u8));
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: fail to disable arp offload\0".as_ptr()) as *const u8), ((b"hdd_disable_arp_offload\0".as_ptr()) as *const u8));
    }
}

// source line 1532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_enable_mc_addr_filtering(mut adapter: *mut hdd_adapter, mut trigger: u32) {
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut status: u32 = 0 as u32;
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_enable_mc_addr_filtering\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    if (!(hdd_cm_is_vdev_associated((*(adapter)).deflink))) {
        return;
    }
    status = ucfg_pmo_enable_mc_addr_filtering_in_fwr((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id, trigger);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"failed to enable mc list; status:%d\0".as_ptr()) as *const u8), status);
    }
}

// source line 1553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_disable_mc_addr_filtering(mut adapter: *mut hdd_adapter, mut trigger: u32) {
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut status: u32 = 0 as u32;
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_disable_mc_addr_filtering\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    status = ucfg_pmo_disable_mc_addr_filtering_in_fwr((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id, trigger);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to disable mc list; status:%d\0".as_ptr()) as *const u8), ((b"hdd_disable_mc_addr_filtering\0".as_ptr()) as *const u8), status);
    }
}

// source line 1570
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cache_mc_addr_list(mut mc_list_config: *mut pmo_mc_addr_list_params) -> i32 {
    let mut status: u32 = ucfg_pmo_cache_mc_addr_list(mc_list_config);
    return qdf_status_to_os_return(status);
}

// source line 1579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_disable_and_flush_mc_addr_list(mut adapter: *mut hdd_adapter, mut trigger: u32) {
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut status: u32 = ucfg_pmo_disable_mc_addr_filtering_in_fwr((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id, trigger);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"failed to disable mc list; status:%d\0".as_ptr()) as *const u8), status);
    }
    status = ucfg_pmo_flush_mc_addr_list((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"failed to flush mc list; status:%d\0".as_ptr()) as *const u8), status);
    }
}

// source line 1605
unsafe extern "C" fn hdd_suspend_wlan() -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: u32 = 0 as u32;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: WLAN being suspended by OS\0".as_ptr()) as *const u8), ((b"hdd_suspend_wlan\0".as_ptr()) as *const u8));
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_suspend_wlan\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((cds_is_driver_recovering()) as i32)) != 0) || ((((cds_is_driver_in_bad_state()) as i32)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Recovery in Progress. State: 0x%x Ignore suspend!!!\0".as_ptr()) as *const u8), ((b"hdd_suspend_wlan\0".as_ptr()) as *const u8), cds_get_driver_state());
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_suspend_wlan\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, (((50 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((50 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_suspend_wlan\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), (((50 as i32)) as u32)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((50 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            {
                { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
                    if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_2; }
                    if (((((__wlan_hdd_validate_vdev_id((*(link_info)).vdev_id, ((b"hdd_suspend_wlan\0".as_ptr()) as *const u8))) != 0) || ((!(!((*(link_info)).vdev).is_null()))))) || ((!(ucfg_pmo_is_vdev_connected((*(link_info)).vdev))))) {
                        continue '__kf_loop_2;
                    }
                    if (((*(adapter)).device_mode) == ((0 as u32))) {
                        status = ((hdd_enable_default_pkt_filters(hdd_ctx, (*(link_info)).vdev_id)) as u32);
                    }
                    hdd_enable_gtk_offload((*(link_info)).vdev);
                }
            }
            hdd_enable_host_offloads(adapter, (0 as u32));
            hdd_adapter_dev_put_debug(adapter, (((50 as i32)) as u32));
        }
    }
    status = ucfg_pmo_psoc_user_space_suspend_req((*(hdd_ctx)).psoc, (0 as u32));
    if ((status) != ((0 as u32))) {
        return ((11 as i32)).wrapping_neg();
    }
    (*(hdd_ctx)).hdd_wlan_suspended = ((1 as i32)) != 0;
    ucfg_dp_suspend_wlan((*(hdd_ctx)).psoc);
    hdd_configure_sar_sleep_index(hdd_ctx);
    hdd_wlan_suspend_resume_event((0 as u8));
    return (0 as i32);
}

// source line 1665
unsafe extern "C" fn hdd_resume_wlan() -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut status: u32 = 0 as u32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: WLAN being resumed by OS\0".as_ptr()) as *const u8), ((b"hdd_resume_wlan\0".as_ptr()) as *const u8));
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_resume_wlan\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((cds_is_driver_recovering()) as i32)) != 0) || ((((cds_is_driver_in_bad_state()) as i32)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Recovery in Progress. State: 0x%x Ignore resume!!!\0".as_ptr()) as *const u8), ((b"hdd_resume_wlan\0".as_ptr()) as *const u8), cds_get_driver_state());
        return ((22 as i32)).wrapping_neg();
    }
    (*(hdd_ctx)).hdd_wlan_suspended = ((0 as i32)) != 0;
    hdd_wlan_suspend_resume_event((((2 as i32)) as u8));
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_resume_wlan\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, (((51 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((51 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_resume_wlan\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), (((51 as i32)) as u32)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((51 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            {
                { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
                    if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_2; }
                    if (__wlan_hdd_validate_vdev_id((*(link_info)).vdev_id, ((b"hdd_resume_wlan\0".as_ptr()) as *const u8))) != 0 {
                        continue '__kf_loop_2;
                    }
                    hdd_disable_host_offloads(adapter, (((1 as i32)) as u32));
                    if (((*(adapter)).device_mode) == ((0 as u32))) {
                        status = ((hdd_disable_default_pkt_filters(hdd_ctx, (*(link_info)).vdev_id)) as u32);
                    }
                    hdd_restart_tsf_sync_post_wlan_resume(adapter);
                }
            }
            hdd_adapter_dev_put_debug(adapter, (((51 as i32)) as u32));
        }
    }
    ucfg_ipa_resume((*(hdd_ctx)).pdev);
    ucfg_dp_resume_wlan((*(hdd_ctx)).psoc);
    status = ucfg_pmo_psoc_user_space_resume_req((*(hdd_ctx)).psoc, (0 as u32));
    if (((0 as u32)) != (status)) {
        return qdf_status_to_os_return(status);
    }
    hdd_configure_sar_resume_index(hdd_ctx);
    return (0 as i32);
}

// source line 1724
unsafe extern "C" fn hdd_pause_ns(mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Pause NS\0".as_ptr()) as *const u8));
    if (((((cds_is_driver_recovering()) as i32)) != 0) || ((((cds_is_driver_in_bad_state()) as i32)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Recovery in Progress. State: 0x%x Ignore suspend!!!\0".as_ptr()) as *const u8), ((b"hdd_pause_ns\0".as_ptr()) as *const u8), cds_get_driver_state());
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_pause_ns\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, (((50 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((50 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_pause_ns\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), (((50 as i32)) as u32)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((50 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"hdd_pause_ns\0".as_ptr()) as *const u8))) != 0 {
                hdd_adapter_dev_put_debug(adapter, (((50 as i32)) as u32));
                continue '__kf_loop_1;
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d Disabling queues for dev mode %s\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32), qdf_opmode_str((*(adapter)).device_mode));
            wlan_hdd_netif_queue_control(adapter, (((1 as i32)) as u32), (((1 as i32)) as u32));
            hdd_adapter_dev_put_debug(adapter, (((50 as i32)) as u32));
        }
    }
    return (0 as i32);
}

// source line 1764
unsafe extern "C" fn hdd_unpause_ns(mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Unpause NS\0".as_ptr()) as *const u8));
    if (((((cds_is_driver_recovering()) as i32)) != 0) || ((((cds_is_driver_in_bad_state()) as i32)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Recovery in Progress. State: 0x%x Ignore resume!!!\0".as_ptr()) as *const u8), ((b"hdd_unpause_ns\0".as_ptr()) as *const u8), cds_get_driver_state());
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_unpause_ns\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, (((51 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((51 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_unpause_ns\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), (((51 as i32)) as u32)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((51 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"hdd_unpause_ns\0".as_ptr()) as *const u8))) != 0 {
                hdd_adapter_dev_put_debug(adapter, (((51 as i32)) as u32));
                continue '__kf_loop_1;
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Enabling queues for dev mode %s\0".as_ptr()) as *const u8), qdf_opmode_str((*(adapter)).device_mode));
            wlan_hdd_netif_queue_control(adapter, (((3 as i32)) as u32), (((1 as i32)) as u32));
            hdd_adapter_dev_put_debug(adapter, (((51 as i32)) as u32));
        }
    }
    return (0 as i32);
}

// source line 1797
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_svc_fw_shutdown_ind(mut dev: *mut device) {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_svc_fw_shutdown_ind\0".as_ptr()) as *const u8))) as *mut hdd_context);
    (if !(hdd_ctx).is_null() { { wlan_hdd_send_svc_nlink_msg((*(hdd_ctx)).radio_index, (270 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as i32)); } } else { { (0 as i32); } });
}

// source line 1819
unsafe extern "C" fn wlan_hdd_set_twt_responder(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter) {
    let mut twt_responder: bool = ((((*((*(adapter)).deflink)).session).ap).sap_config).cfg80211_twt_responder;
    wlan_hdd_configure_twt_responder(hdd_ctx, twt_responder, (*((*(adapter)).deflink)).vdev_id);
}

// source line 1842
unsafe extern "C" fn hdd_restore_ignore_cac(mut hdd_ctx: *mut hdd_context) {
    let mut status: u32 = 0 as u32;
    let mut ignore_cac: bool = false;
    status = ucfg_mlme_get_dfs_ignore_cac((*(hdd_ctx)).psoc, (((&raw mut (ignore_cac))) as *mut bool));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get ignore cac flag\0".as_ptr()) as *const u8), ((b"hdd_restore_ignore_cac\0".as_ptr()) as *const u8));
    }
    wlansap_set_dfs_ignore_cac((*(hdd_ctx)).mac_handle, ((ignore_cac) as u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"ignore_cac=%d\0".as_ptr()) as *const u8), ((ignore_cac) as i32));
}

// source line 1862
unsafe extern "C" fn hdd_apctx_set_ap_suspend(mut hdd_ctx: *mut hdd_context, mut link_info: *mut wlan_hdd_link_info) {
    let mut ap_ctx: *mut hdd_ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
    let mut mld_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut param: vdev_suspend_param = { let mut __init: vdev_suspend_param = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    if ((!(ap_ctx).is_null()) && ((qdf_atomic_read((((&raw mut (*(ap_ctx)).is_ap_suspend)) as *mut atomic_t))) != 0)) {
        mld_addr = hdd_get_mld_mac_addr_from_vdev((*(link_info)).vdev);
        if !(mld_addr).is_null() {
            qdf_mem_copy((((((&raw mut (param).mac_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((mld_addr) as *const core::ffi::c_void), (((4u64)) as u32));
        }
        (param).vdev_id = (*(link_info)).vdev_id;
        (param).suspend = (((1 as i32)) as u8);
        ucfg_mlme_set_sap_suspend_resume((*(hdd_ctx)).psoc, (((&raw mut (param))) as *mut vdev_suspend_param));
        qdf_atomic_set((((&raw mut (*((*(link_info)).vdev)).is_ap_suspend)) as *mut atomic_t), (1 as i32));
    }
}

// source line 1887
unsafe extern "C" fn hdd_ssr_restart_sap(mut hdd_ctx: *mut hdd_context) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut ignore_cac_updated: bool = false;
    let mut restart_due_to_cac_pending: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                next_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
                ignore_cac_updated = ((0 as i32)) != 0;
                restart_due_to_cac_pending = ((0 as i32)) != 0;
                __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
                { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_ssr_restart_sap\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, (((52 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((52 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!((!((!(!(adapter).is_null())))))) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if (((*(adapter)).device_mode) != ((((1 as i32)) as u32))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: restart_post_cac_links
            2 => {
                restart_due_to_cac_pending = ((0 as i32)) != 0;
                {
                    { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
                        if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_1; }
                        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                            continue '__kf_loop_1;
                        }
                        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                            continue '__kf_loop_1;
                        }
                        if (!(ignore_cac_updated)) {
                            hdd_restore_ignore_cac(hdd_ctx);
                            ignore_cac_updated = ((1 as i32)) != 0;
                        }
                        if hdd_ssr_restart_sap_cac_link(adapter, link_info) {
                            restart_due_to_cac_pending = ((1 as i32)) != 0;
                            continue '__kf_loop_1;
                        }
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"Restart prev SAP session(vdev %d), event_flags 0x%lx, link_flags 0x%lx(%s)\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (*(adapter)).event_flags, (*(link_info)).link_flags, (((&raw mut (*((*(adapter)).dev)).name)) as *mut u8));
                        wlan_hdd_set_twt_responder(hdd_ctx, adapter);
                        wlan_hdd_start_sap(link_info, ((1 as i32)) != 0);
                        hdd_apctx_set_ap_suspend(hdd_ctx, link_info);
                    }
                }
                if restart_due_to_cac_pending {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: next_adapter
            3 => {
                hdd_adapter_dev_put_debug(adapter, (((52 as i32)) as u32));
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            4 => {
                { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_ssr_restart_sap\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), (((52 as i32)) as u32)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((52 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            5 => {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1937
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wlan_shutdown() -> u32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"hdd_wlan_shutdown\0".as_ptr()) as *const u8));
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: WLAN driver shutting down!\0".as_ptr()) as *const u8), ((b"hdd_wlan_shutdown\0".as_ptr()) as *const u8));
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_wlan_shutdown\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    if ucfg_ipa_is_enabled() {
        ucfg_ipa_uc_force_pipe_shutdown((*(hdd_ctx)).pdev);
        if (((pld_is_fw_rejuvenate((*(hdd_ctx)).parent_dev)) != 0) || ((pld_is_pdr((*(hdd_ctx)).parent_dev)) != 0)) {
            ucfg_ipa_fw_rejuvenate_send_msg((*(hdd_ctx)).pdev);
        }
    }
    hdd_set_connection_in_progress(((0 as i32)) != 0);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Invoking packetdump deregistration API\0".as_ptr()) as *const u8));
    wlan_deregister_txrx_packetdump((0 as u8));
    if (*(hdd_ctx)).is_scheduler_suspended {
        scheduler_resume();
        (*(hdd_ctx)).is_scheduler_suspended = ((0 as i32)) != 0;
        (*(hdd_ctx)).is_wiphy_suspended = ((0 as i32)) != 0;
        (*(hdd_ctx)).hdd_wlan_suspended = ((0 as i32)) != 0;
        ucfg_pmo_resume_all_components((*(hdd_ctx)).psoc, (0 as u32));
    }
    wlan_hdd_wondertap_unregister_ops((*(hdd_ctx)).parent_dev, ((1 as i32)) != 0);
    wlan_hdd_rx_thread_resume(hdd_ctx);
    if ((ucfg_pkt_capture_get_mode((*(hdd_ctx)).psoc)) != ((0 as u32))) {
        adapter = hdd_get_adapter(hdd_ctx, (((6 as i32)) as u32));
        if !(adapter).is_null() {
            vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((86 as i32)) as u32), ((b"hdd_wlan_shutdown\0".as_ptr()) as *const u8));
            if !(vdev).is_null() {
                ucfg_pkt_capture_resume_mon_thread(vdev);
                __hdd_objmgr_put_vdev_by_user(vdev, (((86 as i32)) as u32), ((b"hdd_wlan_shutdown\0".as_ptr()) as *const u8));
            } else {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_wlan_shutdown\0".as_ptr()) as *const u8));
            }
        }
    }
    hdd_reset_all_adapters(hdd_ctx);
    ucfg_ipa_uc_ssr_cleanup((*(hdd_ctx)).pdev);
    if !(soc).is_null() {
        cdp_flush_cache_rx_queue(((soc) as *mut cdp_soc_t));
    }
    hdd_wlan_stop_modules(hdd_ctx, ((0 as i32)) != 0);
    hdd_lpass_notify_stop(hdd_ctx);
    qdf_set_smmu_fault_state(((0 as i32)) != 0);
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: WLAN driver shutdown complete\0".as_ptr()) as *const u8), ((b"hdd_wlan_shutdown\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 2021
unsafe extern "C" fn hdd_wlan_ssr_reinit_event() {
    let mut ssr_reinit: host_event_wlan_ssr_reinit = core::mem::zeroed::<host_event_wlan_ssr_reinit>();
    qdf_mem_zero((((((&raw mut (ssr_reinit))) as *mut host_event_wlan_ssr_reinit)) as *mut core::ffi::c_void), (((4u64)) as u32));
    (ssr_reinit).status = (0 as u32);
    {
        host_diag_event_report_payload((((2876 as i32)) as u16), (((4u64)) as u16), (((((&raw mut (ssr_reinit))) as *mut host_event_wlan_ssr_reinit)) as *mut core::ffi::c_void));
    }
}

// source line 2046
unsafe extern "C" fn hdd_restore_dbam_config(mut hdd_ctx: *mut hdd_context) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut dbgid: u32 = (((25 as i32)) as u32);
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_restore_dbam_config\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, dbgid); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_restore_dbam_config\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), dbgid) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            if (((((hdd_is_interface_up(adapter)) as i32)) != 0) && (((((*(adapter)).is_dbam_configured) as i32)) != 0)) {
                hdd_send_dbam_config(adapter, (*(hdd_ctx)).dbam_mode);
            }
            hdd_adapter_dev_put_debug(adapter, dbgid);
        }
    }
}

// source line 2071
unsafe extern "C" fn hdd_restore_dual_sta_config(mut hdd_ctx: *mut hdd_context) {
    let mut status: u32 = 0 as u32;
    let mut sta_policy: *mut hdd_dual_sta_policy = (((&raw mut (*(hdd_ctx)).dual_sta_policy)) as *mut hdd_dual_sta_policy);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Restore dual sta config: Primary vdev_id:%d, sta policy:%d\0".as_ptr()) as *const u8), (((*(sta_policy)).primary_vdev_id) as i32), (((*(sta_policy)).dual_sta_policy) as i32));
    status = ucfg_mlme_set_primary_interface((*(hdd_ctx)).psoc, (*(sta_policy)).primary_vdev_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not set primary interface, %d\0".as_ptr()) as *const u8), ((b"hdd_restore_dual_sta_config\0".as_ptr()) as *const u8), status);
    }
    status = ucfg_mlme_set_dual_sta_policy((*(hdd_ctx)).psoc, (*(sta_policy)).dual_sta_policy);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set mlme dual sta config\0".as_ptr()) as *const u8), ((b"hdd_restore_dual_sta_config\0".as_ptr()) as *const u8));
    }
}

// source line 2104
unsafe extern "C" fn hdd_send_default_scan_ies(mut hdd_ctx: *mut hdd_context) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_send_default_scan_ies\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, (((53 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((53 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_send_default_scan_ies\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), (((53 as i32)) as u32)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((53 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            if (((((((hdd_is_interface_up(adapter)) as i32)) != 0) && ((((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((7 as i32)) as u32)))))))) && (!(((*(adapter)).scan_info).default_scan_ies).is_null())) {
                sme_set_default_scan_ie((*(hdd_ctx)).mac_handle, (((*((*(adapter)).deflink)).vdev_id) as u16), ((*(adapter)).scan_info).default_scan_ies, ((*(adapter)).scan_info).default_scan_ies_len);
            }
            hdd_adapter_dev_put_debug(adapter, (((53 as i32)) as u32));
        }
    }
}

// source line 2132
unsafe extern "C" fn hdd_restore_sar_config(mut hdd_ctx: *mut hdd_context) {
    let mut status: u32 = 0 as u32;
    if (!(!((*(hdd_ctx)).sar_cmd_params).is_null())) {
        return;
    }
    status = sme_set_sar_power_limits((*(hdd_ctx)).mac_handle, (*(hdd_ctx)).sar_cmd_params);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to configured SAR after SSR\0".as_ptr()) as *const u8), ((b"hdd_restore_sar_config\0".as_ptr()) as *const u8));
    }
}

// source line 2145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_handle_cached_commands() {
    let mut net_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut vdev_sync_arr: *mut osif_vdev_sync = osif_get_vdev_sync_arr();
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut i: i32 = 0 as i32;
    let mut cmd_id: u8 = 0 as u8;
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_handle_cached_commands\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            vdev_sync = (vdev_sync_arr).wrapping_offset((i) as isize);
            if (((!(!(vdev_sync).is_null()))) || ((!((*(vdev_sync)).in_use)))) {
                continue '__kf_loop_1;
            }
            cmd_id = osif_vdev_get_cached_cmd(vdev_sync);
            net_dev = (*(vdev_sync)).net_dev;
            if !(net_dev).is_null() {
                adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
                if (!(!(adapter).is_null())) {
                    continue '__kf_loop_1;
                }
            } else {
                continue '__kf_loop_1;
            }
            match ((((cmd_id) as i32)) as i128) {
                0 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Handling cached interface down command for %s\0".as_ptr()) as *const u8), (((&raw mut (*((*(adapter)).dev)).name)) as *mut u8));
                    if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32))))) {
                        hdd_hostapd_stop_no_trans(net_dev);
                    } else {
                        hdd_stop_no_trans(net_dev);
                    }
                    osif_vdev_cache_command(vdev_sync, (0 as u8));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
        }
    }
}

// source line 2197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wlan_re_init() -> u32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut ret: i32 = 0 as i32;
    let mut bug_on_reinit_failure: bool = false;
    let mut value: bool = false;
    '__lbl_err_ctx_null: {
        '__lbl_err_re_init: {
            hdd_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
            bug_on_reinit_failure = ((0 as i32)) != 0;
            hdd_prevent_suspend((((1 as i32)) as u32));
            hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_wlan_re_init\0".as_ptr()) as *const u8))) as *mut hdd_context);
            if (!(!(hdd_ctx).is_null())) {
                break '__lbl_err_ctx_null;
            }
            bug_on_reinit_failure = (*((*(hdd_ctx)).config)).bug_on_reinit_failure;
            adapter = hdd_get_first_valid_adapter(hdd_ctx);
            if (!(!(adapter).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get adapter\0".as_ptr()) as *const u8), ((b"hdd_wlan_re_init\0".as_ptr()) as *const u8));
            }
            ret = hdd_wlan_start_modules(hdd_ctx, ((1 as i32)) != 0);
            if (ret) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start wlan after error\0".as_ptr()) as *const u8), ((b"hdd_wlan_re_init\0".as_ptr()) as *const u8));
                break '__lbl_err_re_init;
            }
            hdd_update_hw_sw_info(hdd_ctx);
            wlan_hdd_send_svc_nlink_msg((*(hdd_ctx)).radio_index, (256 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as i32));
            hdd_start_all_adapters(hdd_ctx, ((0 as i32)) != 0);
            hdd_init_scan_reject_params(hdd_ctx);
            (*(hdd_ctx)).bt_coex_mode_set = ((0 as i32)) != 0;
            hdd_allow_suspend((((1 as i32)) as u32));
            sme_set_chip_pwr_save_fail_cb((*(hdd_ctx)).mac_handle, Some(hdd_chip_pwr_save_fail_detected_cb));
            hdd_restore_thermal_mitigation_config(hdd_ctx);
            hdd_restore_ddr_bw_mitigation_config(hdd_ctx);
            hdd_restore_sar_config(hdd_ctx);
            hdd_send_default_scan_ies(hdd_ctx);
            hdd_restore_dual_sta_config(hdd_ctx);
            hdd_restore_dbam_config(hdd_ctx);
            qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: WLAN host driver reinitiation completed!\0".as_ptr()) as *const u8), ((b"hdd_wlan_re_init\0".as_ptr()) as *const u8));
            ucfg_mlme_get_sap_internal_restart((*(hdd_ctx)).psoc, (((&raw mut (value))) as *mut bool));
            if value {
                hdd_ssr_restart_sap(hdd_ctx);
            }
            hdd_wlan_ssr_reinit_event();
            if (*(hdd_ctx)).is_wiphy_suspended {
                (*(hdd_ctx)).is_wiphy_suspended = ((0 as i32)) != 0;
            }
            if (*(hdd_ctx)).hdd_wlan_suspended {
                (*(hdd_ctx)).hdd_wlan_suspended = ((0 as i32)) != 0;
            }
            return (0 as u32);
        } // label: err_re_init
        qdf_dp_trace_deinit();
    } // label: err_ctx_null
    hdd_allow_suspend((((1 as i32)) as u32));
    if bug_on_reinit_failure {
        {
        }
    }
    return ((((1 as i32)).wrapping_neg()) as u32);
    0 as u32
}

// source line 2274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_set_powersave(mut link_info: *mut wlan_hdd_link_info, mut allow_power_save: bool, mut timeout: u32) -> i32 {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: u32 = 0 as u32;
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd context is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_powersave\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_vdev_id((*(link_info)).vdev_id, ((b"wlan_hdd_set_powersave\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    status = sme_ps_set_powersave((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, allow_power_save, timeout, (*(sta_ctx)).ap_supports_immediate_power_save);
    if (((!(allow_power_save))) && ((((*(adapter)).device_mode) == ((0 as u32))))) {
        hdd_twt_del_dialog_in_ps_disable(hdd_ctx, (((&raw mut ((*(sta_ctx)).conn_info).bssid)) as *mut qdf_mac_addr), (*(link_info)).vdev_id);
    }
    return qdf_status_to_os_return(status);
}

// source line 2328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_lpc_set_bmps(mut adapter: *mut hdd_adapter, mut allow_power_save: bool, mut timeout: u32) {
    wlan_hdd_set_powersave((*(adapter)).deflink, allow_power_save, timeout);
}

// source line 2335
unsafe extern "C" fn wlan_hdd_print_suspend_fail_stats(mut hdd_ctx: *mut hdd_context) {
    let mut stats: *mut suspend_resume_stats = (((&raw mut (*(hdd_ctx)).suspend_resume_stats)) as *mut suspend_resume_stats);
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ipa:%d, radar:%d, roam:%d, scan:%d, initial_wakeup:%d\0".as_ptr()) as *const u8), ((b"wlan_hdd_print_suspend_fail_stats\0".as_ptr()) as *const u8), (*((((&raw mut (*(stats)).suspend_fail)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(stats)).suspend_fail)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(stats)).suspend_fail)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(stats)).suspend_fail)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(stats)).suspend_fail)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
}

// source line 2347
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_inc_suspend_stats(mut hdd_ctx: *mut hdd_context, mut reason: u32) {
    wlan_hdd_print_suspend_fail_stats(hdd_ctx);
    { let __lp = ((((((&raw mut ((*(hdd_ctx)).suspend_resume_stats).suspend_fail)) as *mut u32)).wrapping_offset((reason) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    wlan_hdd_print_suspend_fail_stats(hdd_ctx);
}

// source line 2378
unsafe extern "C" fn __wlan_hdd_cfg80211_resume_wlan(mut wiphy: *mut wiphy) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: u32 = 0 as u32;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut exit_code: i32 = 0 as i32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_exit_with_code: {
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        status = (0 as u32);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if cds_is_driver_recovering() {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Driver is recovering; Skipping resume\0".as_ptr()) as *const u8));
            exit_code = (0 as i32);
            break '__lbl_exit_with_code;
        }
        if (((((((5 as i32)) as u32)) == (hdd_get_conparam()))) || ((((((4 as i32)) as u32)) == (hdd_get_conparam())))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in mode %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_resume_wlan\0".as_ptr()) as *const u8), hdd_get_conparam());
            exit_code = ((22 as i32)).wrapping_neg();
            break '__lbl_exit_with_code;
        }
        if ((ucfg_pmo_get_suspend_mode((*(hdd_ctx)).psoc)) == ((0 as u32))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Suspend is not supported\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_resume_wlan\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(hdd_ctx)).driver_status) != ((((1 as i32)) as u32))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Driver is not enabled; Skipping resume\0".as_ptr()) as *const u8));
            exit_code = (0 as i32);
            break '__lbl_exit_with_code;
        }
        status = ((hdd_resume_wlan()) as u32);
        if ((status) != ((0 as u32))) {
            exit_code = (0 as i32);
            break '__lbl_exit_with_code;
        }
        if (*(hdd_ctx)).is_scheduler_suspended {
            scheduler_resume();
            (*(hdd_ctx)).is_scheduler_suspended = ((0 as i32)) != 0;
        }
        status = ucfg_pmo_resume_all_components((*(hdd_ctx)).psoc, (0 as u32));
        hdd_unpause_ns(hdd_ctx);
        if ((status) != ((0 as u32))) {
            exit_code = (0 as i32);
            break '__lbl_exit_with_code;
        }
        if ucfg_dp_is_rx_common_thread_enabled((*(hdd_ctx)).psoc) {
            wlan_hdd_rx_thread_resume(hdd_ctx);
        }
        if ((ucfg_pkt_capture_get_mode((*(hdd_ctx)).psoc)) != ((0 as u32))) {
            adapter = hdd_get_adapter(hdd_ctx, (((6 as i32)) as u32));
            if !(adapter).is_null() {
                vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((86 as i32)) as u32), ((b"__wlan_hdd_cfg80211_resume_wlan\0".as_ptr()) as *const u8));
                if !(vdev).is_null() {
                    ucfg_pkt_capture_resume_mon_thread(vdev);
                    __hdd_objmgr_put_vdev_by_user(vdev, (((86 as i32)) as u32), ((b"__wlan_hdd_cfg80211_resume_wlan\0".as_ptr()) as *const u8));
                } else {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_resume_wlan\0".as_ptr()) as *const u8));
                }
            }
        }
        ucfg_pmo_notify_system_resume((*(hdd_ctx)).psoc);
        wlan_hdd_resume_pmo_twt(hdd_ctx);
        qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((65 as i32)) as u16), (((255 as i32)) as u8), (((*(hdd_ctx)).is_wiphy_suspended) as u32));
        (*(hdd_ctx)).is_wiphy_suspended = ((0 as i32)) != 0;
        { let __lp = ((&raw mut ((*(hdd_ctx)).suspend_resume_stats).resumes)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        exit_code = (0 as i32);
    } // label: exit_with_code
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return exit_code;
    0 as i32
}

// source line 2471
unsafe extern "C" fn _wlan_hdd_cfg80211_resume_wlan(mut wiphy: *mut wiphy) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut suspend_lock: *mut qdf_runtime_lock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_runtime_lock);
    let mut errno: i32 = 0 as i32;
    if (!(!(hdd_ctx).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd context is null\0".as_ptr()) as *const u8), ((b"_wlan_hdd_cfg80211_resume_wlan\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*(hdd_ctx)).driver_status) != ((((1 as i32)) as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Driver Modules not Enabled \0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if cds_is_driver_recovering() {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Recovery in progress\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    errno = __wlan_hdd_validate_context(hdd_ctx, ((b"_wlan_hdd_cfg80211_resume_wlan\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    suspend_lock = (((&raw mut ((*(hdd_ctx)).runtime_context).system_suspend)) as *mut qdf_runtime_lock);
    errno = ((qdf_runtime_pm_allow_suspend(suspend_lock)) as i32);
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_resume_wlan(wiphy);
    if (((!(hdd_is_any_interface_open(hdd_ctx)))) && ((((*(hdd_ctx)).driver_status) == ((((1 as i32)) as u32))))) {
        hdd_psoc_idle_timer_start(hdd_ctx);
    }
    return errno;
}

// source line 2524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_resume_wlan(mut wiphy: *mut wiphy) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_resume_wlan\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = _wlan_hdd_cfg80211_resume_wlan(wiphy);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_resume_wlan\0".as_ptr()) as *const u8));
    return errno;
}

// source line 2540
unsafe extern "C" fn hdd_suspend_cb() {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_suspend_cb\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return;
    }
    complete((((&raw mut (*(hdd_ctx)).mc_sus_event_var)) as *mut completion));
}

// source line 2560
unsafe extern "C" fn __wlan_hdd_cfg80211_suspend_wlan(mut wiphy: *mut wiphy, mut wow: *mut cfg80211_wowlan) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mode: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut dbgid: u32 = 0 as u32;
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut hapd_state: *mut hdd_hostapd_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_hostapd_state);
    let mut params: csr_del_sta_params = core::mem::zeroed::<csr_del_sta_params>();
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __ticks__8: u64 = 0 as u64;
    let mut rate_limited__9: bool = false;
    '__lbl_resume_all_components: {
        '__lbl_resume_tx: {
            '__lbl_resume_ol_rx: {
                '__lbl_resume_dp_thread: {
                    hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
                    next_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
                    dbgid = (((54 as i32)) as u32);
                    params = { let mut __init: csr_del_sta_params = core::mem::zeroed();
__init.peerMacAddr.bytes[0] = (((255 as i32)) as u8);
__init.peerMacAddr.bytes[1] = (((255 as i32)) as u8);
__init.peerMacAddr.bytes[2] = (((255 as i32)) as u8);
__init.peerMacAddr.bytes[3] = (((255 as i32)) as u8);
__init.peerMacAddr.bytes[4] = (((255 as i32)) as u8);
__init.peerMacAddr.bytes[5] = (((255 as i32)) as u8);
__init.reason_code = (((3 as i32)) as u16);
__init.subtype = (((12 as i32)) as u8);
__init };
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
                    if (((((((5 as i32)) as u32)) == (hdd_get_conparam()))) || ((((((4 as i32)) as u32)) == (hdd_get_conparam())))) {
                        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in mode %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8), hdd_get_conparam());
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                        return ((22 as i32)).wrapping_neg();
                    }
                    rc = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
                    if (((0 as i32)) != (rc)) {
                        if (pld_is_low_power_mode((*(hdd_ctx)).parent_dev)) != 0 {
                            __qdf_trace_noop((((51 as i32)) as u32), ((b"low power mode (Deep Sleep/Hibernate)\0".as_ptr()) as *const u8));
                        } else {
                            return rc;
                        }
                    }
                    if (((*(hdd_ctx)).driver_status) != ((((1 as i32)) as u32))) {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"Driver Modules not Enabled \0".as_ptr()) as *const u8));
                        return (0 as i32);
                    }
                    mode = ucfg_pmo_get_suspend_mode((*(hdd_ctx)).psoc);
                    if ((mode) == ((0 as u32))) {
                        { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Suspend is not supported\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                        return ((22 as i32)).wrapping_neg();
                    } else {
                        if ((mode) == ((((3 as i32)) as u32))) {
                            { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: shutdown suspend should complete in prepare\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                    mac_handle = (*(hdd_ctx)).mac_handle;
                    {
                        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, dbgid); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), dbgid) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
                            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
                            {
                                { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
                                let mut __kf_first_2: bool = true;
                                '__kf_loop_2: loop {
                                    if __kf_first_2 { __kf_first_2 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
                                    if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_2; }
                                    if (__wlan_hdd_validate_vdev_id((*(link_info)).vdev_id, ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8))) != 0 {
                                        continue '__kf_loop_2;
                                    }
                                    if (((((1 as i32)) as u32)) == ((*(adapter)).device_mode)) {
                                        hapd_state = (((&raw mut (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).hostapd_state)) as *mut hdd_hostapd_state);
                                        ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
                                        if (((((((1 as i32)) as u32)) == ((*(hapd_state)).bss_state))) && ((((1 as i32)) == ((((*(ap_ctx)).dfs_cac_block_tx) as i32))))) {
                                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RADAR detection in progress, do not allow suspend\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
                                            wlan_hdd_inc_suspend_stats(hdd_ctx, (((1 as i32)) as u32));
                                            hdd_adapter_dev_put_debug(adapter, dbgid);
                                            if !(next_adapter).is_null() {
                                                hdd_adapter_dev_put_debug(next_adapter, dbgid);
                                            }
                                            return ((11 as i32)).wrapping_neg();
                                        } else {
                                            if (!(ucfg_pmo_get_enable_sap_suspend((*(hdd_ctx)).psoc))) {
                                                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP does not support suspend!!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
                                                hdd_adapter_dev_put_debug(adapter, dbgid);
                                                if !(next_adapter).is_null() {
                                                    hdd_adapter_dev_put_debug(next_adapter, dbgid);
                                                }
                                                return ((95 as i32)).wrapping_neg();
                                            } else {
                                                if ucfg_pmo_get_disconnect_sap_tdls_in_wow((*(hdd_ctx)).psoc) {
                                                    hdd_softap_deauth_all_sta(adapter, (((&raw mut (params))) as *mut csr_del_sta_params));
                                                }
                                            }
                                        }
                                    } else {
                                        if (((((3 as i32)) as u32)) == ((*(adapter)).device_mode)) {
                                            hapd_state = (((&raw mut (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).hostapd_state)) as *mut hdd_hostapd_state);
                                            if (!(ucfg_pmo_get_enable_sap_suspend((*(hdd_ctx)).psoc))) {
                                                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: GO does not support suspend!!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
                                                hdd_adapter_dev_put_debug(adapter, dbgid);
                                                if !(next_adapter).is_null() {
                                                    hdd_adapter_dev_put_debug(next_adapter, dbgid);
                                                }
                                                return ((95 as i32)).wrapping_neg();
                                            } else {
                                                if ucfg_pmo_get_disconnect_sap_tdls_in_wow((*(hdd_ctx)).psoc) {
                                                    hdd_softap_deauth_all_sta(adapter, (((&raw mut (params))) as *mut csr_del_sta_params));
                                                }
                                            }
                                        } else {
                                            if (((((((15 as i32)) as u32)) == ((*(adapter)).device_mode))) && ((((ucfg_pmo_get_disconnect_sap_tdls_in_wow((*(hdd_ctx)).psoc)) as i32)) != 0)) {
                                                vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((17 as i32)) as u32), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
                                                if !(vdev).is_null() {
                                                    ucfg_tdls_teardown_links_sync((*(hdd_ctx)).psoc, vdev);
                                                    __hdd_objmgr_put_vdev_by_user(vdev, (((17 as i32)) as u32), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            hdd_adapter_dev_put_debug(adapter, dbgid);
                        }
                    }
                    ucfg_p2p_cleanup_tx_by_psoc((*(hdd_ctx)).psoc);
                    ucfg_p2p_cleanup_roc_by_psoc((*(hdd_ctx)).psoc);
                    if hdd_is_connection_in_progress((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)) {
                        { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Connection is in progress, rejecting suspend\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    {
                        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, dbgid); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), dbgid) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
                            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_3; }
                            {
                                { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
                                let mut __kf_first_4: bool = true;
                                '__kf_loop_4: loop {
                                    if __kf_first_4 { __kf_first_4 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
                                    if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_4; }
                                    if (__wlan_hdd_validate_vdev_id((*(link_info)).vdev_id, ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8))) != 0 {
                                        continue '__kf_loop_4;
                                    }
                                    sme_ps_timer_flush_sync(mac_handle, (*(link_info)).vdev_id);
                                }
                            }
                            hdd_adapter_dev_put_debug(adapter, dbgid);
                        }
                    }
                    hdd_pause_ns(hdd_ctx);
                    if (ucfg_pmo_suspend_all_components((*(hdd_ctx)).psoc, (0 as u32))) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Some components not ready to suspend!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
                        return ((11 as i32)).wrapping_neg();
                    }
                    wlan_hdd_suspend_pmo_twt(hdd_ctx);
                    if (ucfg_ipa_suspend((*(hdd_ctx)).pdev)) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: IPA not ready to suspend!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
                        wlan_hdd_inc_suspend_stats(hdd_ctx, (0 as u32));
                        break '__lbl_resume_all_components;
                    }
                    scheduler_register_hdd_suspend_callback(Some(hdd_suspend_cb));
                    scheduler_set_event_mask((((2 as i32)) as u32));
                    scheduler_wake_up_controller_thread();
                    rc = ((wait_for_completion_timeout((((&raw mut (*(hdd_ctx)).mc_sus_event_var)) as *mut completion), msecs_to_jiffies((((1200 as i32)) as u32)))) as i32);
                    if (!((rc) != 0)) {
                        scheduler_clear_event_mask((((2 as i32)) as u32));
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to stop mc thread\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
                        break '__lbl_resume_tx;
                    }
                    (*(hdd_ctx)).is_scheduler_suspended = ((1 as i32)) != 0;
                    if ucfg_dp_is_rx_common_thread_enabled((*(hdd_ctx)).psoc) {
                        if (wlan_hdd_rx_thread_suspend(hdd_ctx)) != 0 {
                            break '__lbl_resume_ol_rx;
                        }
                    }
                    if ((ucfg_pkt_capture_get_mode((*(hdd_ctx)).psoc)) != ((0 as u32))) {
                        adapter = hdd_get_adapter(hdd_ctx, (((6 as i32)) as u32));
                        if !(adapter).is_null() {
                            vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((86 as i32)) as u32), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
                            if (!(!(vdev).is_null())) {
                                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
                                break '__lbl_resume_dp_thread;
                            }
                            if (ucfg_pkt_capture_suspend_mon_thread(vdev)) != 0 {
                                __hdd_objmgr_put_vdev_by_user(vdev, (((86 as i32)) as u32), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
                                break '__lbl_resume_dp_thread;
                            }
                            __hdd_objmgr_put_vdev_by_user(vdev, (((86 as i32)) as u32), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
                        }
                    }
                    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((66 as i32)) as u16), (((255 as i32)) as u8), (((*(hdd_ctx)).is_wiphy_suspended) as u32));
                    if ((hdd_suspend_wlan()) < ((0 as i32))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to suspend WLAN\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
                        break '__lbl_resume_dp_thread;
                    }
                    (*(hdd_ctx)).is_wiphy_suspended = ((1 as i32)) != 0;
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
                    return (0 as i32);
                } // label: resume_dp_thread
                if ((ucfg_pkt_capture_get_mode((*(hdd_ctx)).psoc)) != ((0 as u32))) {
                    adapter = hdd_get_adapter(hdd_ctx, (((6 as i32)) as u32));
                    if !(adapter).is_null() {
                        vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((86 as i32)) as u32), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
                        if !(vdev).is_null() {
                            ucfg_pkt_capture_resume_mon_thread(vdev);
                            __hdd_objmgr_put_vdev_by_user(vdev, (((86 as i32)) as u32), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
                        } else {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
                        }
                    }
                }
            } // label: resume_ol_rx
            wlan_hdd_rx_thread_resume(hdd_ctx);
            scheduler_resume();
            (*(hdd_ctx)).is_scheduler_suspended = ((0 as i32)) != 0;
        } // label: resume_tx
        hdd_resume_wlan();
    } // label: resume_all_components
    ucfg_pmo_resume_all_components((*(hdd_ctx)).psoc, (0 as u32));
    hdd_unpause_ns(hdd_ctx);
    return ((62 as i32)).wrapping_neg();
    0 as i32
}

// source line 2823
unsafe extern "C" fn _wlan_hdd_cfg80211_suspend_wlan(mut wiphy: *mut wiphy, mut wow: *mut cfg80211_wowlan) -> i32 {
    let mut hif_ctx: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut suspend_lock: *mut qdf_runtime_lock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_runtime_lock);
    let mut errno: i32 = 0 as i32;
    if (!(!(hdd_ctx).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd context is null\0".as_ptr()) as *const u8), ((b"_wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((19 as i32)).wrapping_neg();
    }
    if (((*(hdd_ctx)).driver_status) != ((((1 as i32)) as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Driver Modules not Enabled \0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    errno = __wlan_hdd_validate_context(hdd_ctx, ((b"_wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (errno)) {
        if (pld_is_low_power_mode((*(hdd_ctx)).parent_dev)) != 0 {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"low power mode (Deep Sleep/Hibernate)\0".as_ptr()) as *const u8));
        } else {
            return errno;
        }
    }
    hif_ctx = __cds_get_context((((61 as i32)) as u32), ((b"_wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
    if (!(!(hif_ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    suspend_lock = (((&raw mut ((*(hdd_ctx)).runtime_context).system_suspend)) as *mut qdf_runtime_lock);
    errno = ((qdf_runtime_pm_prevent_suspend_sync(suspend_lock)) as i32);
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_suspend_wlan(wiphy, wow);
    if (errno) != 0 {
        qdf_runtime_pm_allow_suspend(suspend_lock);
        return errno;
    }
    return errno;
}

// source line 2868
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_suspend_wlan(mut wiphy: *mut wiphy, mut wow: *mut cfg80211_wowlan) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    errno = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (errno)) {
        if (pld_is_low_power_mode((*(hdd_ctx)).parent_dev)) != 0 {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"low power mode (Deep Sleep/Hibernate)\0".as_ptr()) as *const u8));
        } else {
            return errno;
        }
    }
    hdd_psoc_idle_timer_stop(hdd_ctx);
    errno = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = _wlan_hdd_cfg80211_suspend_wlan(wiphy, wow);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_suspend_wlan\0".as_ptr()) as *const u8));
    return errno;
}

// source line 2911
unsafe extern "C" fn hdd_stop_dhcp_ind(mut link_info: *mut wlan_hdd_link_info, mut mac: *mut u8) {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"DHCP stop indicated through power save\0".as_ptr()) as *const u8));
    sme_dhcp_stop_ind((*(hdd_ctx)).mac_handle, (((*(adapter)).device_mode) as u8), mac, (*(link_info)).vdev_id);
    hdd_allow_suspend((((18 as i32)) as u32));
    qdf_runtime_pm_allow_suspend((((&raw mut ((*(hdd_ctx)).runtime_context).connect)) as *mut qdf_runtime_lock));
}

// source line 2935
unsafe extern "C" fn hdd_start_dhcp_ind(mut link_info: *mut wlan_hdd_link_info, mut mac: *mut u8) {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"DHCP start indicated through power save\0".as_ptr()) as *const u8));
    qdf_runtime_pm_prevent_suspend((((&raw mut ((*(hdd_ctx)).runtime_context).connect)) as *mut qdf_runtime_lock));
    hdd_prevent_suspend_timeout((((1000 as i32)) as u32), (((18 as i32)) as u32));
    sme_dhcp_start_ind((*(hdd_ctx)).mac_handle, (((*(adapter)).device_mode) as u8), mac, (*(link_info)).vdev_id);
}

// source line 2948
unsafe extern "C" fn wlan_hdd_set_ps(mut link_info: *mut wlan_hdd_link_info, mut mac: *mut u8, mut allow_power_save: bool, mut timeout: i32) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    status = wlan_hdd_set_powersave(link_info, allow_power_save, ((timeout) as u32));
    if (!(hdd_cm_is_vdev_associated(link_info))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev[%d] mode %d disconnected ignore dhcp protection\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (*(adapter)).device_mode);
        return status;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev[%d] mode %d enable dhcp protection\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (*(adapter)).device_mode);
    (if (((allow_power_save) as i32)) != 0 { { hdd_stop_dhcp_ind(link_info, mac); } } else { { hdd_start_dhcp_ind(link_info, mac); } });
    return status;
}

// source line 2972
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_set_mlo_ps(mut adapter: *mut hdd_adapter, mut allow_power_save: bool, mut timeout: i32, mut link_id: i32) -> i32 {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut status: i32 = ((22 as i32)).wrapping_neg();
    {
        { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
            if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_1; }
            if ((((link_id) >= ((0 as i32)))) && (((((wlan_vdev_get_link_id((*(link_info)).vdev)) as i32)) != (link_id)))) {
                continue '__kf_loop_1;
            }
            status = wlan_hdd_set_ps(link_info, (((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8), allow_power_save, timeout);
            if (status) != 0 {
                break '__kf_loop_1;
            }
        }
    }
    return status;
}

// source line 3037
unsafe extern "C" fn __wlan_hdd_cfg80211_set_power_mgmt(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut allow_power_save: bool, mut timeout: i32) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: i32 = 0 as i32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    '__lbl_exit: {
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        link_info = (*(adapter)).deflink;
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if ((timeout) < ((0 as i32))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"User space timeout: %d; Enter full power or power save: %d\0".as_ptr()) as *const u8), timeout, ((allow_power_save) as i32));
            timeout = (0 as i32);
        }
        if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_power_mgmt\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (__wlan_hdd_validate_vdev_id((*(link_info)).vdev_id, ((b"__wlan_hdd_cfg80211_set_power_mgmt\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((51 as i32)) as u16), (*(link_info)).vdev_id, ((timeout) as u32));
        hdd_ctx = (*(adapter)).hdd_ctx;
        status = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_set_power_mgmt\0".as_ptr()) as *const u8));
        if (((0 as i32)) != (status)) {
            return status;
        }
        if wlan_hdd_is_lpc_powersave_disabled(hdd_ctx) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"LPC has disabled power save\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(hdd_ctx)).driver_status) != ((((1 as i32)) as u32))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Driver Module not enabled return success\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
        flush_work((((&raw mut (*(adapter)).ipv4_notifier_work)) as *mut work_struct));
        hdd_adapter_flush_ipv6_notifier_work(adapter);
        if wlan_hdd_is_mlo_connection((*(adapter)).deflink) {
            status = wlan_hdd_set_mlo_ps(adapter, allow_power_save, timeout, ((1 as i32)).wrapping_neg());
            break '__lbl_exit;
        }
        status = wlan_hdd_set_ps(link_info, (((&raw mut ((*(adapter)).mac_addr).bytes)) as *mut u8), allow_power_save, timeout);
    } // label: exit
    if (!((status) != 0)) {
        (*(adapter)).allow_power_save = allow_power_save;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as i32
}

// source line 3108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_set_power_mgmt(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut allow_power_save: bool, mut timeout: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start(dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_set_power_mgmt\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_set_power_mgmt(wiphy, dev, allow_power_save, timeout);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_set_power_mgmt\0".as_ptr()) as *const u8));
    return errno;
}

// source line 3137
unsafe extern "C" fn __wlan_hdd_cfg80211_set_txpower(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut r#type: u32, mut mbm: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut bssid: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (((255 as i32)) as u8);
__init.bytes[1] = (((255 as i32)) as u8);
__init.bytes[2] = (((255 as i32)) as u8);
__init.bytes[3] = (((255 as i32)) as u8);
__init.bytes[4] = (((255 as i32)) as u8);
__init.bytes[5] = (((255 as i32)) as u8);
__init };
    let mut selfmac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: u32 = 0 as u32;
    let mut errno: i32 = 0 as i32;
    let mut dbm: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if ((mbm) < ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx power < 0, not supported\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_txpower\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(wdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wdev is null, set tx power failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_txpower\0".as_ptr()) as *const u8));
        return ((5 as i32)).wrapping_neg();
    }
    adapter = ((netdev_priv((((*(wdev)).netdev) as *const net_device))) as *mut hdd_adapter);
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_txpower\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((36 as i32)) as u16), (((255 as i32)) as u8), r#type);
    errno = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_set_txpower\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"__wlan_hdd_cfg80211_set_txpower\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32))))) {
        qdf_copy_macaddr((((&raw mut (bssid))) as *mut qdf_mac_addr), (((((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    } else {
        let mut sta_ctx: *mut hdd_station_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
        if hdd_cm_is_vdev_associated((*(adapter)).deflink) {
            qdf_copy_macaddr((((&raw mut (bssid))) as *mut qdf_mac_addr), (((((&raw mut ((*(sta_ctx)).conn_info).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        }
    }
    qdf_copy_macaddr((((&raw mut (selfmac))) as *mut qdf_mac_addr), (((((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    mac_handle = (*(hdd_ctx)).mac_handle;
    dbm = { let __a: i32 = mbm; let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    if (!((dbm) != 0)) {
        dbm = mbm;
    }
    status = ucfg_mlme_set_current_tx_power_level((*(hdd_ctx)).psoc, ((dbm) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_cfg_set_int failed for tx power %d, %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_txpower\0".as_ptr()) as *const u8), dbm, status);
        return ((5 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Set tx power level %d dbm\0".as_ptr()) as *const u8), dbm);
    match ((r#type) as i128) {
        0 | 1 => '__kf_sw_1: {
            status = sme_set_max_tx_power(mac_handle, bssid, selfmac, ((dbm) as i8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Setting maximum tx power failed, %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_txpower\0".as_ptr()) as *const u8), status);
                return ((5 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            status = sme_set_tx_power(mac_handle, (*((*(adapter)).deflink)).vdev_id, bssid, (*(adapter)).device_mode, dbm);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Setting tx power failed, %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_txpower\0".as_ptr()) as *const u8), status);
                return ((5 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid power setting type %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_txpower\0".as_ptr()) as *const u8), r#type);
            return ((5 as i32)).wrapping_neg();
        },
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 3245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_set_txpower(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut radio_idx: i32, mut r#type: u32, mut mbm: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_set_txpower\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_set_txpower(wiphy, wdev, r#type, mbm);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_set_txpower\0".as_ptr()) as *const u8));
    return errno;
}

// source line 3274
unsafe extern "C" fn wlan_hdd_tx_power_request_needed(mut adapter: *mut hdd_adapter) -> u32 {
    let mut tx_pwr_cached_duration: u32 = ((qdf_system_ticks_to_msecs(qdf_system_ticks())).wrapping_sub(((*(adapter)).tx_power).tx_pwr_cached_timestamp));
    if ((tx_pwr_cached_duration) <= ((((350 as i32)) as u32))) {
        return (((6 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 3288
unsafe extern "C" fn wlan_hdd_get_tx_power(mut adapter: *mut hdd_adapter, mut dbm: *mut i32) -> i32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ret: i32 = 0 as i32;
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((86 as i32)) as u32), ((b"wlan_hdd_get_tx_power\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_tx_power\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = wlan_cfg80211_mc_cp_stats_get_tx_power(vdev, dbm);
    __hdd_objmgr_put_vdev_by_user(vdev, (((86 as i32)) as u32), ((b"wlan_hdd_get_tx_power\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"power: %d\0".as_ptr()) as *const u8), (*(dbm)));
    return ret;
}

// source line 3307
unsafe extern "C" fn hdd_get_ani_level_cb(mut ani: *mut wmi_host_ani_level_event, mut num: u8, mut context: *mut core::ffi::c_void) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut ani_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ani_priv);
    let mut min_recv_freqs: u8 = 0 as u8;
    '__lbl_complete: {
        min_recv_freqs = (((if ((((num) as i32)) < ((20 as i32))) { ((num) as i32) } else { (20 as i32) })) as u8);
        request = osif_request_get(context);
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"hdd_get_ani_level_cb\0".as_ptr()) as *const u8));
            return;
        }
        r#priv = ((osif_request_priv(request)) as *mut ani_priv);
        (*(r#priv)).ani = ((__qdf_mem_malloc(((((min_recv_freqs) as u64)).wrapping_mul((8u64))), ((b"hdd_get_ani_level_cb\0".as_ptr()) as *const u8), (((3323 as i32)) as u32))) as *mut wmi_host_ani_level_event);
        if (!(!((*(r#priv)).ani).is_null())) {
            break '__lbl_complete;
        }
        (*(r#priv)).num_freq = ((min_recv_freqs) as u32);
        qdf_mem_copy((((*(r#priv)).ani) as *mut core::ffi::c_void), ((ani) as *const core::ffi::c_void), ((((((min_recv_freqs) as u64)).wrapping_mul((8u64)))) as u32));
    } // label: complete
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 3342
unsafe extern "C" fn wlan_hdd_get_ani_level_dealloc(mut r#priv: *mut core::ffi::c_void) {
    let mut ani: *mut ani_priv = ((r#priv) as *mut ani_priv);
    if !((*(ani)).ani).is_null() {
        __qdf_mem_free((((*(ani)).ani) as *mut core::ffi::c_void));
    }
}

// source line 3350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_get_ani_level(mut adapter: *mut hdd_adapter, mut ani: *mut wmi_host_ani_level_event, mut parsed_freqs: *mut u32, mut num_freqs: u8) -> u32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut ani_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ani_priv);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((16u64)) as u32);
__init.timeout_ms = (((1000 as i32)) as u32);
__init.dealloc = Some(wlan_hdd_get_ani_level_dealloc);
__init } };
    '__lbl_complete: {
        hdd_ctx = (*(adapter)).hdd_ctx;
        if (!(!(hdd_ctx).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid HDD context\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_ani_level\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_ani_level\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        cookie = osif_request_cookie(request);
        status = sme_get_ani_level((*(hdd_ctx)).mac_handle, parsed_freqs, num_freqs, Some(hdd_get_ani_level_cb), cookie);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to retrieve ani level\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_ani_level\0".as_ptr()) as *const u8));
            break '__lbl_complete;
        } else {
            ret = osif_request_wait_for_response(request);
            if (ret) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SME timed out while retrieving ANI level\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_ani_level\0".as_ptr()) as *const u8));
                status = (((15 as i32)) as u32);
                break '__lbl_complete;
            }
        }
        r#priv = ((osif_request_priv(request)) as *mut ani_priv);
        qdf_mem_copy(((ani) as *mut core::ffi::c_void), (((*(r#priv)).ani) as *const core::ffi::c_void), (((((8u64)).wrapping_mul((((*(r#priv)).num_freq) as u64)))) as u32));
    } // label: complete
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 3421
unsafe extern "C" fn __wlan_hdd_cfg80211_get_txpower(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut dbm: *mut i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ndev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut __ticks: u64 = 0 as u64;
    static mut is_rate_limited: bool = false;
    static mut __last_ticks: u64 = 0 as u64;
    static mut __first_time: bool = ((1 as i32)) != 0;
    '__lbl_end: {
        '__lbl_deliver_son: {
            hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
            ndev = (*(wdev)).netdev;
            adapter = ((netdev_priv(((ndev) as *const net_device))) as *mut hdd_adapter);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(ndev)).name)) as *mut u8));
            if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_txpower\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            (*(dbm)) = (0 as i32);
            ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_get_txpower\0".as_ptr()) as *const u8));
            if (ret) != 0 {
                return ret;
            }
            ret = __wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"__wlan_hdd_cfg80211_get_txpower\0".as_ptr()) as *const u8));
            if (ret) != 0 {
                return ret;
            }
            match (((*(adapter)).device_mode) as i128) {
                0 | 2 => '__kf_sw_1: {
                    if hdd_cm_is_vdev_roaming((*(adapter)).deflink) {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"Roaming is in progress, rej this req\0".as_ptr()) as *const u8));
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (!(hdd_cm_is_vdev_associated((*(adapter)).deflink))) {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"Not associated\0".as_ptr()) as *const u8));
                        return (0 as i32);
                    }
                    break '__kf_sw_1;
                },
                1 | 3 => '__kf_sw_1: {
                    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(adapter)).deflink)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*((*(adapter)).deflink)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*((*(adapter)).deflink)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"SAP is not started yet\0".as_ptr()) as *const u8));
                        return (0 as i32);
                    }
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Current interface is not supported for get tx_power\0".as_ptr()) as *const u8));
                    return (0 as i32);
                },
            }
            {
                __ticks = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
                is_rate_limited = ((0 as i32)) != 0;
                if (((!(__first_time))) && ((!(((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((((((*((*(hdd_ctx)).config)).nb_commands_interval) as i32)).wrapping_mul((300 as i32)))) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))))))) {
                    is_rate_limited = ((1 as i32)) != 0;
                } else {
                    __last_ticks = __ticks;
                    __first_time = ((0 as i32)) != 0;
                }
            }
            vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((86 as i32)) as u32), ((b"__wlan_hdd_cfg80211_get_txpower\0".as_ptr()) as *const u8));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_txpower\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (((((*(hdd_ctx)).driver_status) != ((((1 as i32)) as u32)))) || ((((is_rate_limited) as i32)) != 0)) {
                ucfg_mc_cp_stats_get_tx_power(vdev, dbm);
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Modules not enabled/rate limited, cached tx power = %d\0".as_ptr()) as *const u8), (*(dbm)));
                break '__lbl_deliver_son;
            }
            status = wlan_hdd_tx_power_request_needed(adapter);
            if ((status) == ((((6 as i32)) as u32))) {
                (*(dbm)) = ((*(adapter)).tx_power).tx_pwr;
                __qdf_trace_noop((((51 as i32)) as u32), ((b"cached tx_power: %d\0".as_ptr()) as *const u8), (*(dbm)));
                ret = (0 as i32);
                break '__lbl_end;
            }
            qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((37 as i32)) as u16), (*((*(adapter)).deflink)).vdev_id, (*(adapter)).device_mode);
            ret = wlan_hdd_get_tx_power(adapter, dbm);
        } // label: deliver_son
        if (((*(adapter)).device_mode) == ((((1 as i32)) as u32))) {
            wlan_son_deliver_tx_power(vdev, (*(dbm)));
        }
    } // label: end
    __hdd_objmgr_put_vdev_by_user(vdev, (((86 as i32)) as u32), ((b"__wlan_hdd_cfg80211_get_txpower\0".as_ptr()) as *const u8));
    return ret;
    0 as i32
}

// source line 3519
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_get_txpower(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut radio_idx: i32, mut link_id: u32, mut dbm: *mut i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_get_txpower\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_get_txpower(wiphy, wdev, dbm);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_get_txpower\0".as_ptr()) as *const u8));
    return errno;
}

// source line 3556
unsafe extern "C" fn hdd_convert_opm_mode(mut opm_mode: u32) -> u32 {
    match ((opm_mode) as i128) {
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
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid opm_mode: %d\0".as_ptr()) as *const u8), ((b"hdd_convert_opm_mode\0".as_ptr()) as *const u8), opm_mode);
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 3573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_power_config(mut hddctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut opm_mode: *mut u32) -> i32 {
    let mut status: u32 = 0 as u32;
    if (((((*(adapter)).device_mode) != ((0 as u32)))) && ((((*(adapter)).device_mode) != ((((2 as i32)) as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Advanced power save only allowed in STA/P2P-Client modes:%d\0".as_ptr()) as *const u8), ((b"hdd_set_power_config\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(opm_mode))) > ((((3 as i32)) as u32)))) || ((((*(opm_mode))) < ((0 as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid power value: %d\0".as_ptr()) as *const u8), ((b"hdd_set_power_config\0".as_ptr()) as *const u8), (*(opm_mode)));
        return ((22 as i32)).wrapping_neg();
    }
    if (ucfg_pmo_get_max_ps_poll((*(hddctx)).psoc)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Disable advanced power save since max ps poll is enabled\0".as_ptr()) as *const u8), ((b"hdd_set_power_config\0".as_ptr()) as *const u8));
        (*(opm_mode)) = (0 as u32);
    }
    status = wma_set_power_config((*((*(adapter)).deflink)).vdev_id, hdd_convert_opm_mode((*(opm_mode))));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to configure power: %d\0".as_ptr()) as *const u8), ((b"hdd_set_power_config\0".as_ptr()) as *const u8), status);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 3607
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_power_config_params(mut hddctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut ps_ito: u16, mut ps_opm_level: u8, mut spec_wake: u16) -> i32 {
    let mut status: u32 = wma_set_power_config_opm_level((*((*(adapter)).deflink)).vdev_id, ps_opm_level);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to configure opm level: %d\0".as_ptr()) as *const u8), ((b"hdd_set_power_config_params\0".as_ptr()) as *const u8), status);
        return ((22 as i32)).wrapping_neg();
    }
    status = wma_set_power_config_ito((*((*(adapter)).deflink)).vdev_id, ps_ito);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to configure power ito: %d\0".as_ptr()) as *const u8), ((b"hdd_set_power_config_params\0".as_ptr()) as *const u8), status);
        return ((22 as i32)).wrapping_neg();
    }
    status = wma_set_power_config_spec_wake((*((*(adapter)).deflink)).vdev_id, spec_wake);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to configure power spec wake: %d\0".as_ptr()) as *const u8), ((b"hdd_set_power_config_params\0".as_ptr()) as *const u8), status);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

