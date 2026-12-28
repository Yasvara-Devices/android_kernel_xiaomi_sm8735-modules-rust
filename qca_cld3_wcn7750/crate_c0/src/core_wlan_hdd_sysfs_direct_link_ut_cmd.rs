// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_direct_link_ut_cmd
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_direct_link_ut_cmd.c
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
    pub static mut dev_attr_direct_link_ut_cmd: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"direct_link_ut_cmd\0".as_ptr()) as *const u8);
__init.attr.mode = (((432 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(hdd_sysfs_direct_link_ut_cmd_store);
__init } };
}
use __globals::dev_attr_direct_link_ut_cmd;

// source line 27
unsafe extern "C" fn __hdd_sysfs_direct_link_ut_cmd_store(mut net_dev: *mut net_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut cmd_info: os_if_qmi_wfds_ut_cmd_info = core::mem::zeroed::<os_if_qmi_wfds_ut_cmd_info>();
    let mut buf_local: [u8; 513] = core::mem::zeroed::<[u8; 513]>();
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    '__lbl_send_request: {
        adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
        if (__hdd_validate_adapter(adapter, ((b"__hdd_sysfs_direct_link_ut_cmd_store\0".as_ptr()) as *const u8))) != 0 {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        ret = __wlan_hdd_validate_context((*(adapter)).hdd_ctx, ((b"__hdd_sysfs_direct_link_ut_cmd_store\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            return ((ret) as i64);
        }
        if (!(wlan_hdd_validate_modules_state((*(adapter)).hdd_ctx))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        ret = hdd_sysfs_validate_and_copy_buf((((&raw mut (buf_local))) as *mut u8), (513u64), buf, count);
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_direct_link_ut_cmd_store\0".as_ptr()) as *const u8));
            return ((ret) as i64);
        }
        sptr = (((&raw mut (buf_local))) as *mut u8);
        token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (cmd_info).cmd)) as *mut u32))) != 0 {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (((cmd_info).cmd) >= ((((6 as i32)) as u32))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (((((cmd_info).cmd) == ((0 as u32)))) || ((((cmd_info).cmd) == ((((2 as i32)) as u32))))) {
            break '__lbl_send_request;
        }
        token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (cmd_info).duration)) as *mut u32))) != 0 {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (cmd_info).flush_period)) as *mut u32))) != 0 {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (cmd_info).num_pkts)) as *mut u32))) != 0 {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (cmd_info).buf_size)) as *mut u32))) != 0 {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (kstrtou16(((token) as *const u8), (0 as u32), (((&raw mut (cmd_info).ether_type)) as *mut u16))) != 0 {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        qdf_mac_parse(((token) as *const u8), (((&raw mut (cmd_info).dest_mac)) as *mut qdf_mac_addr));
        if (((cmd_info).cmd) == ((((3 as i32)) as u32))) {
            token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
            if (!(!(token).is_null())) {
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            qdf_mac_parse(((token) as *const u8), (((&raw mut (cmd_info).src_mac)) as *mut qdf_mac_addr));
            token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
            if (!(!(token).is_null())) {
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            qdf_ipv4_parse(((token) as *const u8), (((&raw mut (cmd_info).dest_ip)) as *mut qdf_ipv4_addr));
            token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
            if (!(!(token).is_null())) {
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            qdf_ipv4_parse(((token) as *const u8), (((&raw mut (cmd_info).src_ip)) as *mut qdf_ipv4_addr));
            token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
            if (!(!(token).is_null())) {
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            if (kstrtou16(((token) as *const u8), (0 as u32), (((&raw mut (cmd_info).dest_port)) as *mut u16))) != 0 {
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
        } else {
            if (((cmd_info).cmd) == ((((1 as i32)) as u32))) {
                qdf_copy_macaddr((((&raw mut (cmd_info).src_mac)) as *mut qdf_mac_addr), (((((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            }
        }
    } // label: send_request
    status = os_if_qmi_wfds_send_ut_cmd_req_msg((((&raw mut (cmd_info))) as *mut os_if_qmi_wfds_ut_cmd_info));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send command %d\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_direct_link_ut_cmd_store\0".as_ptr()) as *const u8), status);
    }
    return ((count) as i64);
    0 as i64
}

// source line 138
unsafe extern "C" fn hdd_sysfs_direct_link_ut_cmd_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_sysfs_direct_link_ut_cmd_store\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __hdd_sysfs_direct_link_ut_cmd_store(net_dev, buf, count);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_sysfs_direct_link_ut_cmd_store\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_direct_link_ut_cmd_create(mut adapter: *mut hdd_adapter) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut error: i32 = 0 as i32;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is NULL!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_direct_link_ut_cmd_create\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(cfg_psoc_get_values((*(hdd_ctx)).psoc))).__CFG_ENABLE_DIRECT_LINK_UT_CMD_internal) as i32)) == ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    error = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_direct_link_ut_cmd))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create traffic_end_indication sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_direct_link_ut_cmd_create\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_direct_link_ut_destroy(mut adapter: *mut hdd_adapter) {
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is NULL!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_direct_link_ut_destroy\0".as_ptr()) as *const u8));
        return;
    }
    if (((((*(cfg_psoc_get_values((*(hdd_ctx)).psoc))).__CFG_ENABLE_DIRECT_LINK_UT_CMD_internal) as i32)) == ((0 as i32))) {
        return;
    }
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_direct_link_ut_cmd))) as *mut device_attribute)) as *const device_attribute));
}

