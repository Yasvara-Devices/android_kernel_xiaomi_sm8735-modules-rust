// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs_sta_info
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs_sta_info.c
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
    pub static mut dev_attr_sta_info: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"sta_info\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(show_sta_info);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
}
use __globals::dev_attr_sta_info;

// source line 28
unsafe extern "C" fn __show_sta_info(mut net_dev: *mut net_device, mut buf: *mut u8) -> i64 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut sta: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut tmp: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut ret_val: i32 = 0 as i32;
    '__lbl_exit: {
        adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
        tmp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(net_dev)).name)) as *mut u8));
        ret_val = __hdd_validate_adapter(adapter, ((b"__show_sta_info\0".as_ptr()) as *const u8));
        if (((0 as i32)) != (ret_val)) {
            break '__lbl_exit;
        }
        if (((*(adapter)).device_mode) != ((((1 as i32)) as u32))) {
            break '__lbl_exit;
        }
        hdd_ctx = (*(adapter)).hdd_ctx;
        ret_val = __wlan_hdd_validate_context(hdd_ctx, ((b"__show_sta_info\0".as_ptr()) as *const u8));
        if (((0 as i32)) != (ret_val)) {
            break '__lbl_exit;
        }
        ret_val = scnprintf(buf, (4096 as u64), ((b"%s    get_sta_info:\nstaAddress\n\0".as_ptr()) as *const u8), (((&raw mut (*(net_dev)).name)) as *mut u8));
        {
            { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"__show_sta_info\0".as_ptr()) as *const u8)); hdd_get_front_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta))) as *mut *mut hdd_station_info)) }; (if !(sta).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta, ((0 as i32)) != 0, (((29 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((29 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"__show_sta_info\0".as_ptr()) as *const u8)); { let __v: *mut hdd_station_info = tmp; sta = __v; __v } }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((29 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) }; }
                if !(!(sta).is_null()) { break '__kf_loop_1; }
                if (((((((((((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32))))) {
                    hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((29 as i32)) as u32));
                    continue '__kf_loop_1;
                }
                { let __old = ret_val; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((ret_val) as isize), (((4096 as u64)).wrapping_sub(((ret_val) as u64))), ((b"%pM ecsa=%d\n\0".as_ptr()) as *const u8), (((&raw mut ((*(sta)).sta_mac).bytes)) as *mut u8), (((*(sta)).ecsa_capable) as i32))); ret_val = __nv; __nv };
                hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((29 as i32)) as u32));
            }
        }
    } // label: exit
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ((ret_val) as i64);
    0 as i64
}

// source line 74
unsafe extern "C" fn show_sta_info(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"show_sta_info\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __show_sta_info(net_dev, buf);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"show_sta_info\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_sta_info_interface_create(mut adapter: *mut hdd_adapter) {
    let mut error: i32 = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_sta_info))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not create sta_info sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_sta_info_interface_create\0".as_ptr()) as *const u8));
    }
}

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_sta_info_interface_destroy(mut adapter: *mut hdd_adapter) {
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_sta_info))) as *mut device_attribute)) as *const device_attribute));
}

