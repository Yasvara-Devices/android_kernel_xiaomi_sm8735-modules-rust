// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_channel
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_channel.c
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
    pub static mut dev_attr_channel: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"channel\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(show_channel_number);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
}
use __globals::dev_attr_channel;

// source line 28
unsafe extern "C" fn __show_channel_number(mut net_dev: *mut net_device, mut buf: *mut u8) -> i64 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut chan_num: i32 = 0 as i32;
    let mut ret_val: i32 = 0 as i32;
    '__lbl_exit: {
        adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
        chan_num = (0 as i32);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(net_dev)).name)) as *mut u8));
        ret_val = __hdd_validate_adapter(adapter, ((b"__show_channel_number\0".as_ptr()) as *const u8));
        if (((0 as i32)) != (ret_val)) {
            break '__lbl_exit;
        }
        if (((*(adapter)).device_mode) != ((((1 as i32)) as u32))) {
            break '__lbl_exit;
        }
        hdd_ctx = (*(adapter)).hdd_ctx;
        ret_val = __wlan_hdd_validate_context(hdd_ctx, ((b"__show_channel_number\0".as_ptr()) as *const u8));
        if (((0 as i32)) != (ret_val)) {
            break '__lbl_exit;
        }
        ap_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(adapter)).deflink)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*((*(adapter)).deflink)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*((*(adapter)).deflink)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            chan_num = ((wlan_reg_freq_to_chan((*(hdd_ctx)).pdev, (*(ap_ctx)).operating_chan_freq)) as i32);
            ret_val = scnprintf(buf, (4096 as u64), ((b"%s    getchannel:%d\n\0".as_ptr()) as *const u8), (((&raw mut (*(net_dev)).name)) as *mut u8), chan_num);
        }
    } // label: exit
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ((ret_val) as i64);
    0 as i64
}

// source line 63
unsafe extern "C" fn show_channel_number(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"show_channel_number\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __show_channel_number(net_dev, buf);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"show_channel_number\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_channel_interface_create(mut adapter: *mut hdd_adapter) {
    let mut error: i32 = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_channel))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not create channel sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_channel_interface_create\0".as_ptr()) as *const u8));
    }
}

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_channel_interface_destroy(mut adapter: *mut hdd_adapter) {
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_channel))) as *mut device_attribute)) as *const device_attribute));
}

