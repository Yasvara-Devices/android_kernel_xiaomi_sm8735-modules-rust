// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sysfs
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sysfs.c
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
    pub static mut wlan_kobject: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    pub static mut driver_kobject: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    pub static mut fw_kobject: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    pub static mut psoc_kobject: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    pub static mut wifi_kobject: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    pub static mut dev_attr_beacon_stats: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"beacon_stats\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(show_beacon_reception_stats);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dr_ver_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"driver_version\0".as_ptr()) as *const u8);
__init.attr.mode = (((288 as i32)) as u16);
__init.show = Some(show_driver_version);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
    pub static mut fw_ver_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"version\0".as_ptr()) as *const u8);
__init.attr.mode = (((288 as i32)) as u16);
__init.show = Some(show_fw_version);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
    pub static mut power_stats_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"power_stats\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(show_device_power_stats);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
    pub static mut max_chipset_log_size_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"max_chipset_log_size\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(hdd_sysfs_max_chipset_log_size_show);
__init.store = Some(hdd_sysfs_max_chipset_log_size_store);
__init } };
    pub static mut wakeup_logs_to_console_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"wakeup_logs_to_console\0".as_ptr()) as *const u8);
__init.attr.mode = (((144 as i32)) as u16);
__init.show = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>::None);
__init.store = Some(hdd_sysfs_wakeup_logs_to_console_store);
__init } };
    pub static mut logging_config_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"logging_config\0".as_ptr()) as *const u8);
__init.attr.mode = (((144 as i32)) as u16);
__init.show = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>::None);
__init.store = Some(hdd_sysfs_logging_config_store);
__init } };
}
use __globals::wlan_kobject;
use __globals::driver_kobject;
use __globals::fw_kobject;
use __globals::psoc_kobject;
use __globals::wifi_kobject;
use __globals::dev_attr_beacon_stats;
use __globals::dr_ver_attribute;
use __globals::fw_ver_attribute;
use __globals::power_stats_attribute;
use __globals::max_chipset_log_size_attribute;
use __globals::wakeup_logs_to_console_attribute;
use __globals::logging_config_attribute;

// source line 123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_validate_and_copy_buf(mut dest_buf: *mut u8, mut dest_buf_size: u64, mut source_buf: *const u8, mut source_buf_size: u64) -> i32 {
    if ((source_buf_size) > (((dest_buf_size).wrapping_sub((((1 as i32)) as u64))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command length is larger than %zu bytes\0".as_ptr()) as *const u8), ((b"hdd_sysfs_validate_and_copy_buf\0".as_ptr()) as *const u8), dest_buf_size);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    sized_strscpy(dest_buf, source_buf, dest_buf_size);
    if (((((*(dest_buf).wrapping_offset((((source_buf_size).wrapping_sub((((1 as i32)) as u64)))) as isize))) as i32)) == ((10 as i32))) {
        (*(dest_buf).wrapping_offset((((source_buf_size).wrapping_sub((((1 as i32)) as u64)))) as isize)) = (0 as u8);
    }
    return (0 as i32);
}

// source line 144
unsafe extern "C" fn __show_driver_version(mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"5.2.1.127I\0".as_ptr()) as *const u8))) as i64);
}

// source line 149
unsafe extern "C" fn show_driver_version(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"show_driver_version\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut length: i64 = 0 as i64;
    let mut errno: i32 = __wlan_hdd_validate_context(hdd_ctx, ((b"show_driver_version\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return ((errno) as i64);
    }
    errno = __osif_psoc_sync_op_start((*(hdd_ctx)).parent_dev, (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"show_driver_version\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return ((errno) as i64);
    }
    length = __show_driver_version(buf);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"show_driver_version\0".as_ptr()) as *const u8));
    return length;
}

// source line 173
unsafe extern "C" fn __show_fw_version(mut hdd_ctx: *mut hdd_context, mut buf: *mut u8) -> i64 {
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Rcvd req for FW version\0".as_ptr()) as *const u8));
    return ((scnprintf(buf, (4096 as u64), ((b"FW:%d.%d.%d.%d.%d.%d HW:%s Board version: %x Ref design id: %x Customer id: %x Project id: %x Board Data Rev: %x\n\0".as_ptr()) as *const u8), ((*(hdd_ctx)).fw_version_info).major_spid, ((*(hdd_ctx)).fw_version_info).minor_spid, ((*(hdd_ctx)).fw_version_info).siid, ((*(hdd_ctx)).fw_version_info).rel_id, ((*(hdd_ctx)).fw_version_info).crmid, ((*(hdd_ctx)).fw_version_info).sub_id, (((&raw mut (*(hdd_ctx)).target_hw_name)) as *mut u8), ((*(hdd_ctx)).hw_bd_info).bdf_version, ((*(hdd_ctx)).hw_bd_info).ref_design_id, ((*(hdd_ctx)).hw_bd_info).customer_id, ((*(hdd_ctx)).hw_bd_info).project_id, ((*(hdd_ctx)).hw_bd_info).board_data_rev)) as i64);
}

// source line 194
unsafe extern "C" fn show_fw_version(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"show_fw_version\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut length: i64 = 0 as i64;
    let mut errno: i32 = __wlan_hdd_validate_context(hdd_ctx, ((b"show_fw_version\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return ((errno) as i64);
    }
    errno = __osif_psoc_sync_op_start((*(hdd_ctx)).parent_dev, (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"show_fw_version\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return ((errno) as i64);
    }
    length = __show_fw_version(hdd_ctx, buf);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"show_fw_version\0".as_ptr()) as *const u8));
    return length;
}

// source line 223
unsafe extern "C" fn hdd_power_debugstats_dealloc(mut r#priv: *mut core::ffi::c_void) {
    let mut stats: *mut power_stats_priv = ((r#priv) as *mut power_stats_priv);
    __qdf_mem_free(((((*(stats)).power_stats).debug_registers) as *mut core::ffi::c_void));
    ((*(stats)).power_stats).debug_registers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
}

// source line 231
unsafe extern "C" fn hdd_power_debugstats_cb(mut response: *mut power_stats_response, mut context: *mut core::ffi::c_void) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut power_stats_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut power_stats_priv);
    let mut debug_registers: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut debug_registers_len: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"hdd_power_debugstats_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut power_stats_priv);
    (*(r#priv)).power_stats = (*(response));
    if ((*(response)).num_debug_register) != 0 {
        debug_registers_len = (((((4u64)).wrapping_mul((((*(response)).num_debug_register) as u64)))) as u32);
        debug_registers = ((__qdf_mem_malloc(((debug_registers_len) as u64), ((b"hdd_power_debugstats_cb\0".as_ptr()) as *const u8), (((256 as i32)) as u32))) as *mut u32);
        ((*(r#priv)).power_stats).debug_registers = debug_registers;
        if !(debug_registers).is_null() {
            qdf_mem_copy(((debug_registers) as *mut core::ffi::c_void), (((*(response)).debug_registers) as *const core::ffi::c_void), debug_registers_len);
        } else {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Power stats memory alloc fails!\0".as_ptr()) as *const u8), ((b"hdd_power_debugstats_cb\0".as_ptr()) as *const u8));
            ((*(r#priv)).power_stats).num_debug_register = (0 as u32);
        }
    }
    osif_request_complete(request);
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 272
unsafe extern "C" fn __show_device_power_stats(mut hdd_ctx: *mut hdd_context, mut buf: *mut u8) -> i64 {
    let mut status: u32 = 0 as u32;
    let mut chip_power_stats: *mut power_stats_response = (core::ptr::null_mut::<core::ffi::c_void>() as *mut power_stats_response);
    let mut ret_cnt: i64 = 0 as i64;
    let mut j: i32 = 0 as i32;
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut power_stats_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut power_stats_priv);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((32u64)) as u32);
__init.timeout_ms = (((800 as i32)) as u32);
__init.dealloc = Some(hdd_power_debugstats_dealloc);
__init } };
    '__lbl_cleanup: {
        ret_cnt = (0 as i64);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"__show_device_power_stats\0".as_ptr()) as *const u8));
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        cookie = osif_request_cookie(request);
        status = sme_power_debug_stats_req((*(hdd_ctx)).mac_handle, Some(hdd_power_debugstats_cb), cookie);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chip power stats request failed\0".as_ptr()) as *const u8), ((b"__show_device_power_stats\0".as_ptr()) as *const u8));
            ret_cnt = ((qdf_status_to_os_return(status)) as i64);
            break '__lbl_cleanup;
        }
        ret_cnt = ((osif_request_wait_for_response(request)) as i64);
        if (ret_cnt) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target response timed out Power stats\0".as_ptr()) as *const u8), ((b"__show_device_power_stats\0".as_ptr()) as *const u8));
            sme_reset_power_debug_stats_cb((*(hdd_ctx)).mac_handle);
            ret_cnt = ((((110 as i32)).wrapping_neg()) as i64);
            break '__lbl_cleanup;
        }
        r#priv = ((osif_request_priv(request)) as *mut power_stats_priv);
        chip_power_stats = (((&raw mut (*(r#priv)).power_stats)) as *mut power_stats_response);
        { let __old = ret_cnt; let __nv = __old.wrapping_add(((scnprintf(buf, (4096 as u64), ((b"POWER DEBUG STATS\n=================\ncumulative_sleep_time_ms: %d\ncumulative_total_on_time_ms: %d\ndeep_sleep_enter_counter: %d\nlast_deep_sleep_enter_tstamp_ms: %d\ndebug_register_fmt: %d\nnum_debug_register: %d\n\0".as_ptr()) as *const u8), (*(chip_power_stats)).cumulative_sleep_time_ms, (*(chip_power_stats)).cumulative_total_on_time_ms, (*(chip_power_stats)).deep_sleep_enter_counter, (*(chip_power_stats)).last_deep_sleep_enter_tstamp_ms, (*(chip_power_stats)).debug_register_fmt, (*(chip_power_stats)).num_debug_register)) as i64)); ret_cnt = __nv; __nv };
        {
            j = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as u32)) < ((*(chip_power_stats)).num_debug_register))) { break '__kf_loop_1; }
                if (((((4096 as u64)).wrapping_sub(((ret_cnt) as u64)))) > ((0 as u64))) {
                    { let __old = ret_cnt; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((ret_cnt) as isize), (((4096 as u64)).wrapping_sub(((ret_cnt) as u64))), ((b"debug_registers[%d]: 0x%x\n\0".as_ptr()) as *const u8), j, (*((*(chip_power_stats)).debug_registers).wrapping_offset((j) as isize)))) as i64)); ret_cnt = __nv; __nv };
                } else {
                    j = (((*(chip_power_stats)).num_debug_register) as i32);
                }
            }
        }
    } // label: cleanup
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret_cnt;
    0 as i64
}

// source line 347
unsafe extern "C" fn show_device_power_stats(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"show_device_power_stats\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut length: i64 = 0 as i64;
    let mut errno: i32 = __wlan_hdd_validate_context(hdd_ctx, ((b"show_device_power_stats\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return ((errno) as i64);
    }
    errno = __osif_psoc_sync_op_start((*(hdd_ctx)).parent_dev, (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"show_device_power_stats\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return ((errno) as i64);
    }
    length = __show_device_power_stats(hdd_ctx, buf);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"show_device_power_stats\0".as_ptr()) as *const u8));
    return length;
}

// source line 377
unsafe extern "C" fn hdd_beacon_debugstats_cb(mut response: *mut bcn_reception_stats_rsp, mut context: *mut core::ffi::c_void) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut beacon_reception_stats_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut beacon_reception_stats_priv);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"hdd_beacon_debugstats_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut beacon_reception_stats_priv);
    (*(r#priv)).beacon_stats = (*(response));
    osif_request_complete(request);
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 402
unsafe extern "C" fn __show_beacon_reception_stats(mut net_dev: *mut net_device, mut buf: *mut u8) -> i64 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut beacon_stats: *mut bcn_reception_stats_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bcn_reception_stats_rsp);
    let mut ret_val: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut beacon_reception_stats_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut beacon_reception_stats_priv);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: u32 = 0 as u32;
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((44u64)) as u32);
__init.timeout_ms = (((800 as i32)) as u32);
__init } };
    '__lbl_cleanup: {
        adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
        hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"__show_beacon_reception_stats\0".as_ptr()) as *const u8))) as *mut hdd_context);
        ret_val = __wlan_hdd_validate_context(hdd_ctx, ((b"__show_beacon_reception_stats\0".as_ptr()) as *const u8));
        if (ret_val) != 0 {
            return ((ret_val) as i64);
        }
        if (((!(!(adapter).is_null()))) || ((((*(adapter)).magic) != ((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid adapter or adapter has invalid magic\0".as_ptr()) as *const u8), ((b"__show_beacon_reception_stats\0".as_ptr()) as *const u8));
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Interface is not enabled\0".as_ptr()) as *const u8), ((b"__show_beacon_reception_stats\0".as_ptr()) as *const u8));
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (!((((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32))))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Beacon Reception Stats only supported in STA or P2P CLI modes!\0".as_ptr()) as *const u8), ((b"__show_beacon_reception_stats\0".as_ptr()) as *const u8));
            return ((((524 as i32)).wrapping_neg()) as i64);
        }
        if (!(hdd_cm_is_vdev_associated((*(adapter)).deflink))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Adapter is not in connected state\0".as_ptr()) as *const u8), ((b"__show_beacon_reception_stats\0".as_ptr()) as *const u8));
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"__show_beacon_reception_stats\0".as_ptr()) as *const u8));
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        cookie = osif_request_cookie(request);
        status = sme_beacon_debug_stats_req((*(hdd_ctx)).mac_handle, (((*((*(adapter)).deflink)).vdev_id) as u32), Some(hdd_beacon_debugstats_cb), cookie);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chip power stats request failed\0".as_ptr()) as *const u8), ((b"__show_beacon_reception_stats\0".as_ptr()) as *const u8));
            ret_val = ((22 as i32)).wrapping_neg();
            break '__lbl_cleanup;
        }
        ret_val = osif_request_wait_for_response(request);
        if (ret_val) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target response timed out Power stats\0".as_ptr()) as *const u8), ((b"__show_beacon_reception_stats\0".as_ptr()) as *const u8));
            ret_val = ((110 as i32)).wrapping_neg();
            break '__lbl_cleanup;
        }
        r#priv = ((osif_request_priv(request)) as *mut beacon_reception_stats_priv);
        beacon_stats = (((&raw mut (*(r#priv)).beacon_stats)) as *mut bcn_reception_stats_rsp);
        { let __old = ret_val; let __nv = __old.wrapping_add(scnprintf(buf, (4096 as u64), ((b"BEACON RECEPTION STATS\n=================\nvdev id: %u\nTotal Beacon Count: %u\nTotal Beacon Miss Count: %u\n\0".as_ptr()) as *const u8), (*(beacon_stats)).vdev_id, (*(beacon_stats)).total_bcn_cnt, (*(beacon_stats)).total_bmiss_cnt)); ret_val = __nv; __nv };
        { let __old = ret_val; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((ret_val) as isize), (((4096 as u64)).wrapping_sub(((ret_val) as u64))), ((b"Beacon Miss Bit map \0".as_ptr()) as *const u8))); ret_val = __nv; __nv };
        {
            j = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < ((8 as i32)))) { break '__kf_loop_1; }
                if (((((4096 as u64)).wrapping_sub(((ret_val) as u64)))) > ((0 as u64))) {
                    { let __old = ret_val; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((ret_val) as isize), (((4096 as u64)).wrapping_sub(((ret_val) as u64))), ((b"[0x%x] \0".as_ptr()) as *const u8), (*((((&raw mut (*(beacon_stats)).bmiss_bitmap)) as *mut u32)).wrapping_offset((j) as isize)))); ret_val = __nv; __nv };
                }
            }
        }
        if (((((4096 as u64)).wrapping_sub(((ret_val) as u64)))) > ((0 as u64))) {
            { let __old = ret_val; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((ret_val) as isize), (((4096 as u64)).wrapping_sub(((ret_val) as u64))), ((b"\n\0".as_ptr()) as *const u8))); ret_val = __nv; __nv };
        }
    } // label: cleanup
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ((ret_val) as i64);
    0 as i64
}

// source line 500
unsafe extern "C" fn show_beacon_reception_stats(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"show_beacon_reception_stats\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __show_beacon_reception_stats(net_dev, buf);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"show_beacon_reception_stats\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 532
unsafe extern "C" fn hdd_sysfs_create_version_interface(mut psoc: *mut wlan_objmgr_psoc) {
    let mut error: i32 = 0 as i32;
    let mut psoc_id: u32 = 0 as u32;
    let mut buf: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    '__lbl_free_fw_kobj: {
        '__lbl_free_psoc_kobj: {
            error = (0 as i32);
            if (((!(!(driver_kobject).is_null()))) || ((!(!(wlan_kobject).is_null())))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get driver kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_version_interface\0".as_ptr()) as *const u8));
                return;
            }
            error = sysfs_create_file(wlan_kobject, (((((&raw mut (dr_ver_attribute).attr)) as *mut attribute)) as *const attribute));
            if (error) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create wlan sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_version_interface\0".as_ptr()) as *const u8));
                return;
            }
            fw_kobject = kobject_create_and_add(((b"fw\0".as_ptr()) as *const u8), wlan_kobject);
            if (!(!(fw_kobject).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not allocate fw kobject\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_version_interface\0".as_ptr()) as *const u8));
                break '__lbl_free_fw_kobj;
            }
            psoc_id = wlan_psoc_get_nif_phy_version(psoc);
            scnprintf((((&raw mut (buf))) as *mut u8), (4096 as u64), ((b"%d\0".as_ptr()) as *const u8), psoc_id);
            psoc_kobject = kobject_create_and_add((((((&raw mut (buf))) as *mut u8)) as *const u8), fw_kobject);
            if (!(!(psoc_kobject).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not allocate psoc kobject\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_version_interface\0".as_ptr()) as *const u8));
                break '__lbl_free_fw_kobj;
            }
            error = sysfs_create_file(psoc_kobject, (((((&raw mut (fw_ver_attribute).attr)) as *mut attribute)) as *const attribute));
            if (error) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create fw sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_version_interface\0".as_ptr()) as *const u8));
                break '__lbl_free_psoc_kobj;
            }
            return;
        } // label: free_psoc_kobj
        kobject_put(psoc_kobject);
        psoc_kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    } // label: free_fw_kobj
    kobject_put(fw_kobject);
    fw_kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
}

// source line 581
unsafe extern "C" fn hdd_sysfs_destroy_version_interface() {
    if !(psoc_kobject).is_null() {
        kobject_put(psoc_kobject);
        psoc_kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
        kobject_put(fw_kobject);
        fw_kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    }
}

// source line 592
unsafe extern "C" fn hdd_sysfs_create_powerstats_interface() {
    let mut error: i32 = 0 as i32;
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get driver kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_powerstats_interface\0".as_ptr()) as *const u8));
        return;
    }
    error = sysfs_create_file(driver_kobject, (((((&raw mut (power_stats_attribute).attr)) as *mut attribute)) as *const attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create power_stats sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_powerstats_interface\0".as_ptr()) as *const u8));
    }
}

// source line 606
unsafe extern "C" fn hdd_sysfs_destroy_powerstats_interface() {
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get driver kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_destroy_powerstats_interface\0".as_ptr()) as *const u8));
        return;
    }
    sysfs_remove_file(driver_kobject, (((((&raw mut (power_stats_attribute).attr)) as *mut attribute)) as *const attribute));
}

// source line 626
unsafe extern "C" fn hdd_init_max_chipset_log_size(mut hdd_ctx: *mut hdd_context) {
    (*(hdd_ctx)).max_chipset_log_size = (((50 as i32)) as u16);
}

// source line 632
unsafe extern "C" fn __hdd_sysfs_max_chipset_log_size_store(mut hdd_ctx: *mut hdd_context, mut attr: *mut kobj_attribute, mut buf: *const u8, mut size: u64) -> i64 {
    let mut buf_local: [u8; 33] = core::mem::zeroed::<[u8; 33]>();
    let mut ret: i32 = 0 as i32;
    let mut value: u32 = 0 as u32;
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = hdd_sysfs_validate_and_copy_buf((((&raw mut (buf_local))) as *mut u8), (33u64), buf, size);
    if (ret) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_max_chipset_log_size_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    sptr = (((&raw mut (buf_local))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (value))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"max_chipset_log_size %d\0".as_ptr()) as *const u8), value);
    if ((((value) < ((((50 as i32)) as u32)))) || (((value) > ((((1024 as i32)) as u32))))) {
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"max_chipset_log_size range is 50 to 1024\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*(hdd_ctx)).max_chipset_log_size = ((value) as u16);
    return ((size) as i64);
}

// source line 672
unsafe extern "C" fn hdd_sysfs_max_chipset_log_size_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut size: u64) -> i64 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno_size: i64 = 0 as i64;
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_sysfs_max_chipset_log_size_store\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"hdd_sysfs_max_chipset_log_size_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_sysfs_max_chipset_log_size_store\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ((ret) as i64);
    }
    errno_size = ((__osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_sysfs_max_chipset_log_size_store\0".as_ptr()) as *const u8))) as i64);
    if (errno_size) != 0 {
        return errno_size;
    }
    errno_size = __hdd_sysfs_max_chipset_log_size_store(hdd_ctx, attr, buf, size);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_sysfs_max_chipset_log_size_store\0".as_ptr()) as *const u8));
    return errno_size;
}

// source line 706
unsafe extern "C" fn __hdd_sysfs_max_chipset_log_size_show(mut hdd_ctx: *mut hdd_context, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut ret_val: i64 = 0 as i64;
    __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"max_chipset_log_size %d\0".as_ptr()) as *const u8), (((*(hdd_ctx)).max_chipset_log_size) as i32));
    ret_val = ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*(hdd_ctx)).max_chipset_log_size) as i32))) as i64);
    return ret_val;
}

// source line 718
unsafe extern "C" fn hdd_sysfs_max_chipset_log_size_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno_size: i64 = 0 as i64;
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_sysfs_max_chipset_log_size_show\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"hdd_sysfs_max_chipset_log_size_show\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_sysfs_max_chipset_log_size_show\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ((ret) as i64);
    }
    errno_size = ((__osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_sysfs_max_chipset_log_size_show\0".as_ptr()) as *const u8))) as i64);
    if (errno_size) != 0 {
        return errno_size;
    }
    errno_size = __hdd_sysfs_max_chipset_log_size_show(hdd_ctx, attr, buf);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_sysfs_max_chipset_log_size_show\0".as_ptr()) as *const u8));
    return errno_size;
}

// source line 752
unsafe extern "C" fn hdd_sysfs_create_max_chipset_log_size_interface(mut __loc_wifi_kobject: *mut kobject, mut hdd_ctx: *mut hdd_context) {
    let mut error: i32 = 0 as i32;
    if (!(!(__loc_wifi_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get wifi kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_max_chipset_log_size_interface\0".as_ptr()) as *const u8));
        return;
    }
    if (!((*(hdd_ctx)).max_chipset_log_size_enable)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: max_chipset_log_size feature is disabled/no supp\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_max_chipset_log_size_interface\0".as_ptr()) as *const u8));
        return;
    }
    error = sysfs_create_file(__loc_wifi_kobject, (((((&raw mut (max_chipset_log_size_attribute).attr)) as *mut attribute)) as *const attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create max_chipset_log_size sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_max_chipset_log_size_interface\0".as_ptr()) as *const u8));
    } else {
        hdd_init_max_chipset_log_size(hdd_ctx);
    }
}

// source line 776
unsafe extern "C" fn hdd_sysfs_destroy_max_chipset_log_size_interface(mut __loc_wifi_kobject: *mut kobject) {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_sysfs_destroy_max_chipset_log_size_interface\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"hdd_sysfs_destroy_max_chipset_log_size_interface\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    if (!(!(__loc_wifi_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get wifi kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_destroy_max_chipset_log_size_interface\0".as_ptr()) as *const u8));
        return;
    }
    if (!((*(hdd_ctx)).max_chipset_log_size_enable)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: max_chipset_log_size feature is disabled/no supp\0".as_ptr()) as *const u8), ((b"hdd_sysfs_destroy_max_chipset_log_size_interface\0".as_ptr()) as *const u8));
        return;
    }
    sysfs_remove_file(__loc_wifi_kobject, (((((&raw mut (max_chipset_log_size_attribute).attr)) as *mut attribute)) as *const attribute));
}

// source line 812
unsafe extern "C" fn hdd_sysfs_wakeup_logs_to_console_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut buf_local: [u8; 33] = core::mem::zeroed::<[u8; 33]>();
    let mut ret: i32 = 0 as i32;
    let mut value: i32 = 0 as i32;
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ret = hdd_sysfs_validate_and_copy_buf((((&raw mut (buf_local))) as *mut u8), (33u64), buf, count);
    if (ret) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"hdd_sysfs_wakeup_logs_to_console_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    sptr = (((&raw mut (buf_local))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((((&raw mut (value))) as *mut i32)) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    wma_set_wakeup_logs_to_console((value) != 0);
    return ((count) as i64);
}

// source line 843
unsafe extern "C" fn hdd_sysfs_create_wakeup_logs_to_console() {
    let mut error: i32 = 0 as i32;
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get driver kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_wakeup_logs_to_console\0".as_ptr()) as *const u8));
        return;
    }
    error = sysfs_create_file(driver_kobject, (((((&raw mut (wakeup_logs_to_console_attribute).attr)) as *mut attribute)) as *const attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create power_stats sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_wakeup_logs_to_console\0".as_ptr()) as *const u8));
    }
}

// source line 858
unsafe extern "C" fn hdd_sysfs_destroy_wakeup_logs_to_console() {
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get driver kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_destroy_wakeup_logs_to_console\0".as_ptr()) as *const u8));
        return;
    }
    sysfs_remove_file(driver_kobject, (((((&raw mut (wakeup_logs_to_console_attribute).attr)) as *mut attribute)) as *const attribute));
}

// source line 868
unsafe extern "C" fn hdd_sysfs_create_driver_root_obj() {
    driver_kobject = kobject_create_and_add(((b"wcn7750\0".as_ptr()) as *const u8), kernel_kobj);
    if (!(!(driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not allocate driver kobject\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_driver_root_obj\0".as_ptr()) as *const u8));
        return;
    }
    wlan_kobject = kobject_create_and_add(((b"wlan\0".as_ptr()) as *const u8), driver_kobject);
    if (!(!(wlan_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not allocate wlan kobject\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_driver_root_obj\0".as_ptr()) as *const u8));
        kobject_put(driver_kobject);
        driver_kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    }
}

// source line 884
unsafe extern "C" fn hdd_sysfs_destroy_driver_root_obj() {
    if !(wlan_kobject).is_null() {
        kobject_put(wlan_kobject);
        wlan_kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    }
    if !(driver_kobject).is_null() {
        kobject_put(driver_kobject);
        driver_kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    }
}

// source line 897
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_create_wifi_root_obj() {
    if !(wifi_kobject).is_null() {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"wifi kobj already created\0".as_ptr()) as *const u8));
        return;
    }
    wifi_kobject = pld_get_wifi_kobj((core::ptr::null_mut::<core::ffi::c_void>() as *mut device));
    if !(wifi_kobject).is_null() {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"wifi_kobject created by platform\0".as_ptr()) as *const u8));
        return;
    }
    wifi_kobject = kobject_create_and_add(((b"wifi\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject));
    if (!(!(wifi_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not allocate wifi kobject\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_wifi_root_obj\0".as_ptr()) as *const u8));
    }
}

// source line 913
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_destroy_wifi_root_obj() {
    if !(pld_get_wifi_kobj((core::ptr::null_mut::<core::ffi::c_void>() as *mut device))).is_null() {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"wifi_kobject created by platform\0".as_ptr()) as *const u8));
        wifi_kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
        return;
    }
    if (!(!(wifi_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get wifi kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_destroy_wifi_root_obj\0".as_ptr()) as *const u8));
        return;
    }
    kobject_put(wifi_kobject);
    wifi_kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
}

// source line 929
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_create_wifi_feature_interface_sysfs_file() {
    hdd_sysfs_create_wifi_feature_interface(wifi_kobject);
}

// source line 934
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_destroy_wifi_feature_interface_sysfs_file() {
    hdd_sysfs_destroy_wifi_feature_interface(wifi_kobject);
}

// source line 939
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_create_rtpm_interface_sysfs_file() {
    hdd_sysfs_create_rtpm_interface(wifi_kobject);
}

// source line 944
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_destroy_rtpm_interface_sysfs_file() {
    hdd_sysfs_destroy_rtpm_interface(wifi_kobject);
}

// source line 949
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sysfs_print(mut ctx: *mut core::ffi::c_void, mut fmt: *const u8, mut __kforge_va: ...) -> i32 {
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut p_ctx: *mut hdd_sysfs_print_ctx = ((ctx) as *mut hdd_sysfs_print_ctx);
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    if !(ctx).is_null() {
        ret = vscnprintf(((*(p_ctx)).buf).wrapping_offset(((*(p_ctx)).idx) as isize), (((4096 as u64)).wrapping_sub((((*(p_ctx)).idx) as u64))), fmt, args);
        { let __lp = ((&raw mut (*(p_ctx)).idx)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(ret); *__lp = __nv; __nv };
        if (*(p_ctx)).new_line {
            { let __old = ret; let __nv = __old.wrapping_add(scnprintf(((*(p_ctx)).buf).wrapping_offset(((*(p_ctx)).idx) as isize), (((4096 as u64)).wrapping_sub((((*(p_ctx)).idx) as u64))), ((b"\n\0".as_ptr()) as *const u8))); ret = __nv; __nv };
            { let __lp = ((&raw mut (*(p_ctx)).idx)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(ret); *__lp = __nv; __nv };
        }
    }
    ();
    return ret;
}

// source line 974
unsafe extern "C" fn hdd_sysfs_create_bcn_reception_interface(mut adapter: *mut hdd_adapter) -> i32 {
    let mut error: i32 = device_create_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_beacon_stats))) as *mut device_attribute)) as *const device_attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create beacon stats sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_bcn_reception_interface\0".as_ptr()) as *const u8));
    }
    return error;
}

// source line 986
unsafe extern "C" fn hdd_sysfs_destroy_bcn_reception_interface(mut adapter: *mut hdd_adapter) {
    device_remove_file((((&raw mut (*((*(adapter)).dev)).dev)) as *mut device), (((((&raw mut (dev_attr_beacon_stats))) as *mut device_attribute)) as *const device_attribute));
}

// source line 1016
unsafe extern "C" fn __hdd_sysfs_logging_config_store(mut hdd_ctx: *mut hdd_context, mut buf: *const u8, mut count: u64) -> i64 {
    let mut buf_local: [u8; 257] = core::mem::zeroed::<[u8; 257]>();
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut apps_args: [u32; 100] = core::mem::zeroed::<[u32; 100]>();
    let mut module_id: i32 = 0 as i32;
    let mut args_num: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    ret = hdd_sysfs_validate_and_copy_buf((((&raw mut (buf_local))) as *mut u8), (257u64), buf, count);
    if (ret) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid input\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_logging_config_store\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((ret) as i64);
    }
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"logging_config: count %zu buf_local:(%s)\0".as_ptr()) as *const u8), count, (((&raw mut (buf_local))) as *mut u8));
    sptr = (((&raw mut (buf_local))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((((&raw mut (module_id))) as *mut i32)) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((module_id) < ((0 as i32)))) || (((module_id) >= ((159 as i32))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MODULE ID %d\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_logging_config_store\0".as_ptr()) as *const u8), module_id);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((((&raw mut (args_num))) as *mut i32)) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((args_num) > ((100 as i32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Too many args %d\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_logging_config_store\0".as_ptr()) as *const u8), args_num);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (args_num))) { break '__kf_loop_1; }
            token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
            if (!(!(token).is_null())) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: not enough args(%d), expected args_num:%d\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_logging_config_store\0".as_ptr()) as *const u8), i, args_num);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            if (kstrtou32(((token) as *const u8), (0 as u32), (((((((&raw mut (apps_args))) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32))) != 0 {
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
        }
    }
    match ((module_id) as i128) {
        4 => '__kf_sw_2: {
            if ((args_num) > ((7 as i32))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: arg num %d exceeds max limit %d\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_logging_config_store\0".as_ptr()) as *const u8), args_num, (7 as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            status = ucfg_coex_send_logging_config((*(hdd_ctx)).psoc, (((((((&raw mut (apps_args))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
            if ((status) != ((0 as u32))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_coex_send_logging_config returned %d\0".as_ptr()) as *const u8), ((b"__hdd_sysfs_logging_config_store\0".as_ptr()) as *const u8), status);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"module id not recognized\0".as_ptr()) as *const u8));
            break '__kf_sw_2;
        },
    }
    return ((count) as i64);
}

// source line 1107
unsafe extern "C" fn hdd_sysfs_logging_config_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_sysfs_logging_config_store\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut errno_size: i64 = 0 as i64;
    let mut ret: i32 = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_sysfs_logging_config_store\0".as_ptr()) as *const u8));
    if ((ret) != ((0 as i32))) {
        return ((ret) as i64);
    }
    if (!(wlan_hdd_validate_modules_state(hdd_ctx))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    errno_size = ((__osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_sysfs_logging_config_store\0".as_ptr()) as *const u8))) as i64);
    if (errno_size) != 0 {
        return errno_size;
    }
    errno_size = __hdd_sysfs_logging_config_store(hdd_ctx, buf, count);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_sysfs_logging_config_store\0".as_ptr()) as *const u8));
    return errno_size;
}

// source line 1146
unsafe extern "C" fn hdd_sysfs_create_logging_config_interface(mut __loc_driver_kobject: *mut kobject) {
    let mut error: i32 = 0 as i32;
    if (!(!(__loc_driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get wifi kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_logging_config_interface\0".as_ptr()) as *const u8));
        return;
    }
    error = sysfs_create_file(__loc_driver_kobject, (((((&raw mut (logging_config_attribute).attr)) as *mut attribute)) as *const attribute));
    if (error) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not create logging config sysfs file\0".as_ptr()) as *const u8), ((b"hdd_sysfs_create_logging_config_interface\0".as_ptr()) as *const u8));
    }
}

// source line 1169
unsafe extern "C" fn hdd_sysfs_destroy_logging_config_interface(mut __loc_driver_kobject: *mut kobject) {
    if (!(!(__loc_driver_kobject).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get wifi kobject!\0".as_ptr()) as *const u8), ((b"hdd_sysfs_destroy_logging_config_interface\0".as_ptr()) as *const u8));
        return;
    }
    sysfs_remove_file(__loc_driver_kobject, (((((&raw mut (logging_config_attribute).attr)) as *mut attribute)) as *const attribute));
}

// source line 1180
unsafe extern "C" fn hdd_sysfs_create_sta_adapter_root_obj(mut adapter: *mut hdd_adapter) {
    hdd_sysfs_create_bcn_reception_interface(adapter);
    hdd_sysfs_reassoc_create(adapter);
    hdd_sysfs_crash_inject_create(adapter);
    hdd_sysfs_suspend_create(adapter);
    hdd_sysfs_resume_create(adapter);
    hdd_sysfs_unit_test_target_create(adapter);
    hdd_sysfs_connect_info_interface_create(adapter);
    hdd_sysfs_dcm_create(adapter);
    hdd_sysfs_wowl_add_ptrn_create(adapter);
    hdd_sysfs_wowl_del_ptrn_create(adapter);
    hdd_sysfs_tx_stbc_create(adapter);
    hdd_sysfs_txrx_fw_st_rst_create(adapter);
    hdd_sysfs_gtx_bw_mask_create(adapter);
    hdd_sysfs_rts_cts_create(adapter);
    hdd_sysfs_stats_create(adapter);
    hdd_sysfs_txrx_fw_stats_create(adapter);
    hdd_sysfs_txrx_stats_create(adapter);
    hdd_sysfs_tdls_peers_interface_create(adapter);
    hdd_sysfs_temperature_create(adapter);
    hdd_sysfs_motion_detection_create(adapter);
    hdd_sysfs_range_ext_create(adapter);
    hdd_sysfs_dl_modes_create(adapter);
    hdd_sysfs_11be_rate_create(adapter);
    hdd_sysfs_bmiss_create(adapter);
    hdd_sysfs_dp_tx_delay_stats_create(adapter);
    hdd_sysfs_direct_link_ut_cmd_create(adapter);
    hdd_sysfs_sta_bitrates_create(adapter);
    hdd_sysfs_ipa_create(adapter);
}

// source line 1213
unsafe extern "C" fn hdd_sysfs_destroy_sta_adapter_root_obj(mut adapter: *mut hdd_adapter) {
    hdd_sysfs_ipa_destroy(adapter);
    hdd_sysfs_sta_bitrates_destroy(adapter);
    hdd_sysfs_direct_link_ut_destroy(adapter);
    hdd_sysfs_dp_tx_delay_stats_destroy(adapter);
    hdd_sysfs_bmiss_destroy(adapter);
    hdd_sysfs_11be_rate_destroy(adapter);
    hdd_sysfs_dl_modes_destroy(adapter);
    hdd_sysfs_range_ext_destroy(adapter);
    hdd_sysfs_motion_detection_destroy(adapter);
    hdd_sysfs_temperature_destroy(adapter);
    hdd_sysfs_tdls_peers_interface_destroy(adapter);
    hdd_sysfs_txrx_stats_destroy(adapter);
    hdd_sysfs_txrx_fw_stats_destroy(adapter);
    hdd_sysfs_stats_destroy(adapter);
    hdd_sysfs_rts_cts_destroy(adapter);
    hdd_sysfs_gtx_bw_mask_destroy(adapter);
    hdd_sysfs_txrx_fw_st_rst_destroy(adapter);
    hdd_sysfs_tx_stbc_destroy(adapter);
    hdd_sysfs_wowl_del_ptrn_destroy(adapter);
    hdd_sysfs_wowl_add_ptrn_destroy(adapter);
    hdd_sysfs_dcm_destroy(adapter);
    hdd_sysfs_connect_info_interface_destroy(adapter);
    hdd_sysfs_unit_test_target_destroy(adapter);
    hdd_sysfs_resume_destroy(adapter);
    hdd_sysfs_suspend_destroy(adapter);
    hdd_sysfs_crash_inject_destroy(adapter);
    hdd_sysfs_reassoc_destroy(adapter);
    hdd_sysfs_destroy_bcn_reception_interface(adapter);
}

// source line 1246
unsafe extern "C" fn hdd_sysfs_create_sap_adapter_root_obj(mut adapter: *mut hdd_adapter) {
    hdd_sysfs_channel_interface_create(adapter);
    hdd_sysfs_sta_info_interface_create(adapter);
    hdd_sysfs_crash_inject_create(adapter);
    hdd_sysfs_suspend_create(adapter);
    hdd_sysfs_resume_create(adapter);
    hdd_sysfs_unit_test_target_create(adapter);
    hdd_sysfs_modify_acl_create(adapter);
    hdd_sysfs_connect_info_interface_create(adapter);
    hdd_sysfs_tx_stbc_create(adapter);
    hdd_sysfs_txrx_fw_st_rst_create(adapter);
    hdd_sysfs_gtx_bw_mask_create(adapter);
    hdd_sysfs_dcm_create(adapter);
    hdd_sysfs_radar_create(adapter);
    hdd_sysfs_rts_cts_create(adapter);
    hdd_sysfs_stats_create(adapter);
    hdd_sysfs_he_bss_color_create(adapter);
    hdd_sysfs_txrx_fw_stats_create(adapter);
    hdd_sysfs_txrx_stats_create(adapter);
    hdd_sysfs_temperature_create(adapter);
    hdd_sysfs_range_ext_create(adapter);
    hdd_sysfs_ipa_create(adapter);
    hdd_sysfs_dl_modes_create(adapter);
    hdd_sysfs_11be_rate_create(adapter);
    hdd_sysfs_dp_tx_delay_stats_create(adapter);
    hdd_sysfs_dp_traffic_end_indication_create(adapter);
    hdd_sysfs_direct_link_ut_cmd_create(adapter);
    hdd_sysfs_dfsnol_create(adapter);
    hdd_sysfs_sap_bitrates_create(adapter);
}

// source line 1279
unsafe extern "C" fn hdd_sysfs_destroy_sap_adapter_root_obj(mut adapter: *mut hdd_adapter) {
    hdd_sysfs_sap_bitrates_destroy(adapter);
    hdd_sysfs_dfsnol_destroy(adapter);
    hdd_sysfs_direct_link_ut_destroy(adapter);
    hdd_sysfs_dp_traffic_end_indication_destroy(adapter);
    hdd_sysfs_dp_tx_delay_stats_destroy(adapter);
    hdd_sysfs_11be_rate_destroy(adapter);
    hdd_sysfs_dl_modes_destroy(adapter);
    hdd_sysfs_ipa_destroy(adapter);
    hdd_sysfs_range_ext_destroy(adapter);
    hdd_sysfs_temperature_destroy(adapter);
    hdd_sysfs_txrx_stats_destroy(adapter);
    hdd_sysfs_txrx_fw_stats_destroy(adapter);
    hdd_sysfs_he_bss_color_destroy(adapter);
    hdd_sysfs_stats_destroy(adapter);
    hdd_sysfs_rts_cts_destroy(adapter);
    hdd_sysfs_radar_destroy(adapter);
    hdd_sysfs_dcm_destroy(adapter);
    hdd_sysfs_gtx_bw_mask_destroy(adapter);
    hdd_sysfs_txrx_fw_st_rst_destroy(adapter);
    hdd_sysfs_tx_stbc_destroy(adapter);
    hdd_sysfs_connect_info_interface_destroy(adapter);
    hdd_sysfs_modify_acl_destroy(adapter);
    hdd_sysfs_unit_test_target_destroy(adapter);
    hdd_sysfs_resume_destroy(adapter);
    hdd_sysfs_suspend_destroy(adapter);
    hdd_sysfs_crash_inject_destroy(adapter);
    hdd_sysfs_sta_info_interface_destroy(adapter);
    hdd_sysfs_channel_interface_destroy(adapter);
}

// source line 1312
unsafe extern "C" fn hdd_sysfs_create_monitor_adapter_root_obj(mut adapter: *mut hdd_adapter) {
    hdd_sysfs_txrx_stats_create(adapter);
    hdd_sysfs_monitor_mode_channel_create(adapter);
}

// source line 1319
unsafe extern "C" fn hdd_sysfs_destroy_monitor_adapter_root_obj(mut adapter: *mut hdd_adapter) {
    hdd_sysfs_monitor_mode_channel_destroy(adapter);
    hdd_sysfs_txrx_stats_destroy(adapter);
}

// source line 1326
unsafe extern "C" fn hdd_sysfs_create_passthru_adapter_root_obj(mut adapter: *mut hdd_adapter) {
    hdd_sysfs_txrx_stats_create(adapter);
}

// source line 1332
unsafe extern "C" fn hdd_sysfs_destroy_passthru_adapter_root_obj(mut adapter: *mut hdd_adapter) {
    hdd_sysfs_txrx_stats_destroy(adapter);
}

// source line 1337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_create_sysfs_files(mut hdd_ctx: *mut hdd_context) {
    let mut kobj: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    kobj = pld_get_wifi_kobj((core::ptr::null_mut::<core::ffi::c_void>() as *mut device));
    hdd_sysfs_create_driver_root_obj();
    hdd_sysfs_create_version_interface((*(hdd_ctx)).psoc);
    hdd_sysfs_mem_stats_create(wlan_kobject);
    if (((0 as u32)) == (hdd_get_conparam())) {
        hdd_sysfs_create_powerstats_interface();
        hdd_sysfs_create_max_chipset_log_size_interface(wifi_kobject, hdd_ctx);
        if (!(!(kobj).is_null())) {
            hdd_sysfs_create_dump_in_progress_interface(wifi_kobject, hdd_ctx);
        }
        hdd_sysfs_fw_mode_config_create(driver_kobject);
        hdd_sysfs_scan_disable_create(driver_kobject);
        hdd_sysfs_wow_ito_create(driver_kobject);
        hdd_sysfs_wlan_dbg_create(driver_kobject);
        hdd_sysfs_scan_config_create(driver_kobject);
        hdd_sysfs_dp_trace_create(driver_kobject);
        hdd_sysfs_thermal_cfg_create(driver_kobject);
        hdd_sysfs_pktlog_create(driver_kobject);
        hdd_sysfs_pm_cinfo_create(driver_kobject);
        hdd_sysfs_pm_pcl_create(driver_kobject);
        hdd_sysfs_dp_aggregation_create(driver_kobject);
        hdd_sysfs_dp_stc_logmask_create(driver_kobject);
        hdd_sysfs_dp_swlm_create(driver_kobject);
        hdd_sysfs_create_wakeup_logs_to_console();
        hdd_sysfs_dp_txrx_stats_sysfs_create(driver_kobject);
        hdd_sysfs_get_valid_freq_for_power_create(driver_kobject);
        hdd_sysfs_dp_pkt_add_ts_create(driver_kobject);
        hdd_sysfs_runtime_pm_create(driver_kobject);
        hdd_sysfs_log_buffer_create(driver_kobject);
        hdd_sysfs_wds_mode_create(driver_kobject);
        hdd_sysfs_roam_trigger_bitmap_create(driver_kobject);
        hdd_sysfs_rf_test_mode_create(driver_kobject);
        hdd_sysfs_create_logging_config_interface(driver_kobject);
        hdd_sysfs_ipa_opt_dp_ctrl_create(driver_kobject);
        hdd_sysfs_ipa_opt_dp_ctrl_rm_create(driver_kobject);
    }
}

// source line 1382
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_destroy_sysfs_files() {
    let mut kobj: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    kobj = pld_get_wifi_kobj((core::ptr::null_mut::<core::ffi::c_void>() as *mut device));
    if (((0 as u32)) == (hdd_get_conparam())) {
        hdd_sysfs_ipa_opt_dp_ctrl_rm_destroy(driver_kobject);
        hdd_sysfs_ipa_opt_dp_ctrl_destroy(driver_kobject);
        hdd_sysfs_destroy_logging_config_interface(driver_kobject);
        hdd_sysfs_rf_test_mode_destroy(driver_kobject);
        hdd_sysfs_roam_trigger_bitmap_destroy(driver_kobject);
        hdd_sysfs_wds_mode_destroy(driver_kobject);
        hdd_sysfs_log_buffer_destroy(driver_kobject);
        hdd_sysfs_runtime_pm_destroy(driver_kobject);
        hdd_sysfs_dp_pkt_add_ts_destroy(driver_kobject);
        hdd_sysfs_get_valid_freq_for_power_destroy(driver_kobject);
        hdd_sysfs_dp_txrx_stats_sysfs_destroy(driver_kobject);
        hdd_sysfs_destroy_wakeup_logs_to_console();
        hdd_sysfs_dp_swlm_destroy(driver_kobject);
        hdd_sysfs_dp_aggregation_destroy(driver_kobject);
        hdd_sysfs_dp_stc_logmask_destroy(driver_kobject);
        hdd_sysfs_pm_pcl_destroy(driver_kobject);
        hdd_sysfs_pm_cinfo_destroy(driver_kobject);
        hdd_sysfs_pktlog_destroy(driver_kobject);
        hdd_sysfs_thermal_cfg_destroy(driver_kobject);
        hdd_sysfs_dp_trace_destroy(driver_kobject);
        hdd_sysfs_scan_config_destroy(driver_kobject);
        hdd_sysfs_wlan_dbg_destroy(driver_kobject);
        hdd_sysfs_wow_ito_destroy(driver_kobject);
        hdd_sysfs_scan_disable_destroy(driver_kobject);
        hdd_sysfs_fw_mode_config_destroy(driver_kobject);
        if (!(!(kobj).is_null())) {
            hdd_sysfs_destroy_dump_in_progress_interface(wifi_kobject);
        }
        hdd_sysfs_destroy_max_chipset_log_size_interface(wifi_kobject);
        hdd_sysfs_destroy_powerstats_interface();
    }
    hdd_sysfs_mem_stats_destroy(wlan_kobject);
    hdd_sysfs_destroy_version_interface();
    hdd_sysfs_destroy_driver_root_obj();
}

// source line 1426
unsafe extern "C" fn hdd_sysfs_create_ftm_adapter_root_obj(mut adapter: *mut hdd_adapter) {
    hdd_sysfs_unit_test_target_create(adapter);
}

// source line 1432
unsafe extern "C" fn hdd_sysfs_create_ndi_adapter_root_obj(mut adapter: *mut hdd_adapter) {
    hdd_sysfs_unit_test_target_create(adapter);
    hdd_sysfs_11be_rate_create(adapter);
    hdd_sysfs_dp_tx_delay_stats_create(adapter);
}

// source line 1440
unsafe extern "C" fn hdd_sysfs_destroy_ndi_adapter_root_obj(mut adapter: *mut hdd_adapter) {
    hdd_sysfs_dp_tx_delay_stats_destroy(adapter);
    hdd_sysfs_11be_rate_destroy(adapter);
    hdd_sysfs_unit_test_target_destroy(adapter);
}

// source line 1447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_create_adapter_sysfs_files(mut adapter: *mut hdd_adapter) {
    let mut device_mode: i32 = (((*(adapter)).device_mode) as i32);
    match ((device_mode) as i128) {
        0 | 7 | 2 => '__kf_sw_1: {
            hdd_sysfs_create_sta_adapter_root_obj(adapter);
            break '__kf_sw_1;
        },
        1 | 3 => '__kf_sw_1: {
            hdd_sysfs_create_sap_adapter_root_obj(adapter);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            hdd_sysfs_create_monitor_adapter_root_obj(adapter);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            hdd_sysfs_create_ftm_adapter_root_obj(adapter);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            hdd_sysfs_create_ndi_adapter_root_obj(adapter);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            hdd_sysfs_create_passthru_adapter_root_obj(adapter);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 1484
unsafe extern "C" fn hdd_sysfs_destroy_ftm_adapter_root_obj(mut adapter: *mut hdd_adapter) {
    hdd_sysfs_unit_test_target_destroy(adapter);
}

// source line 1489
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_destroy_adapter_sysfs_files(mut adapter: *mut hdd_adapter) {
    let mut device_mode: i32 = (((*(adapter)).device_mode) as i32);
    match ((device_mode) as i128) {
        0 | 7 | 2 => '__kf_sw_1: {
            hdd_sysfs_destroy_sta_adapter_root_obj(adapter);
            break '__kf_sw_1;
        },
        1 | 3 => '__kf_sw_1: {
            hdd_sysfs_destroy_sap_adapter_root_obj(adapter);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            hdd_sysfs_destroy_monitor_adapter_root_obj(adapter);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            hdd_sysfs_destroy_ftm_adapter_root_obj(adapter);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            hdd_sysfs_destroy_ndi_adapter_root_obj(adapter);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            hdd_sysfs_destroy_passthru_adapter_root_obj(adapter);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

