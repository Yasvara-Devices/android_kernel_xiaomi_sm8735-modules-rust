// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_tsf
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_tsf.c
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
    pub static mut tsf_sync_get_completion_evt: qdf_evt = unsafe { core::mem::zeroed() };
    pub static mut dev_attr_tsf: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"tsf\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(hdd_wlan_tsf_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    #[unsafe(no_mangle)]
    pub static tsf_policy: [nla_policy; 5] = unsafe { { let mut __init: [nla_policy; 5] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((3 as i32)) as u8);
__init } };
}
use __globals::tsf_sync_get_completion_evt;
use __globals::dev_attr_tsf;
pub use __globals::tsf_policy;

// source line 113
#[inline(always)]
unsafe extern "C" fn hdd_set_th_sync_status(mut adapter: *mut hdd_adapter, mut initialized: bool) {
    qdf_atomic_set((((&raw mut ((*(adapter)).tsf).tsf_sync_ready_flag)) as *mut atomic_t), (if (((initialized) as i32)) != 0 { (1 as i32) } else { (0 as i32) }));
}

// source line 120
#[inline(always)]
unsafe extern "C" fn hdd_get_th_sync_status(mut adapter: *mut hdd_adapter) -> bool {
    return ((qdf_atomic_read((((&raw mut ((*(adapter)).tsf).tsf_sync_ready_flag)) as *mut atomic_t))) != ((0 as i32)));
}

// source line 133
unsafe extern "C" fn hdd_tsf_check_conn_state(mut adapter: *mut hdd_adapter) -> u32 {
    let mut mode: u32 = 0 as u32;
    let mut ret: u32 = (0 as u32);
    mode = (*(adapter)).device_mode;
    if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(adapter)).deflink)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*((*(adapter)).deflink)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*((*(adapter)).deflink)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0))) && (((((mode) == ((((1 as i32)) as u32)))) || (((mode) == ((((3 as i32)) as u32))))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Soft AP / P2p GO not beaconing\0".as_ptr()) as *const u8), ((b"hdd_tsf_check_conn_state\0".as_ptr()) as *const u8));
        ret = (((7 as i32)) as u32);
    } else {
        if (((!(hdd_cm_is_vdev_associated((*(adapter)).deflink)))) && (((((mode) == ((0 as u32)))) || (((mode) == ((((2 as i32)) as u32))))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to cap tsf, not connect with ap\0".as_ptr()) as *const u8), ((b"hdd_tsf_check_conn_state\0".as_ptr()) as *const u8));
            ret = (((1 as i32)) as u32);
        }
    }
    return ret;
}

// source line 153
unsafe extern "C" fn hdd_tsf_is_initialized(mut adapter: *mut hdd_adapter) -> bool {
    let mut hddctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid adapter\0".as_ptr()) as *const u8), ((b"hdd_tsf_is_initialized\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    hddctx = (*(adapter)).hdd_ctx;
    if (!(!(hddctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid hdd context\0".as_ptr()) as *const u8), ((b"hdd_tsf_is_initialized\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((!((qdf_atomic_read((((&raw mut ((*(hddctx)).tsf).tsf_ready_flag)) as *mut atomic_t))) != 0))) || ((!(hdd_get_th_sync_status(adapter))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TSF is not initialized\0".as_ptr()) as *const u8), ((b"hdd_tsf_is_initialized\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 190
unsafe extern "C" fn hdd_tsf_reset_gpio(mut adapter: *mut hdd_adapter) -> i32 {
    return (0 as i32);
}

// source line 205
unsafe extern "C" fn hdd_tsf_set_gpio(mut hdd_ctx: *mut hdd_context) -> u32 {
    return (0 as u32);
}

// source line 257
unsafe extern "C" fn hdd_tsf_is_ptp_enabled(mut hdd: *mut hdd_context) -> bool {
    let mut tsf_ptp_options: u32 = 0 as u32;
    if ((!(hdd).is_null()) && ((((0 as u32)) == (ucfg_fwol_get_tsf_ptp_options((*(hdd)).psoc, (((&raw mut (tsf_ptp_options))) as *mut u32)))))) {
        return (!((!((tsf_ptp_options) != 0))));
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_tsf_is_tx_set(mut hdd: *mut hdd_context) -> bool {
    let mut tsf_ptp_options: u32 = 0 as u32;
    if ((!(hdd).is_null()) && ((((0 as u32)) == (ucfg_fwol_get_tsf_ptp_options((*(hdd)).psoc, (((&raw mut (tsf_ptp_options))) as *mut u32)))))) {
        return (((tsf_ptp_options) & ((((2 as i32)) as u32)))) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_tsf_is_rx_set(mut hdd: *mut hdd_context) -> bool {
    let mut tsf_ptp_options: u32 = 0 as u32;
    if ((!(hdd).is_null()) && ((((0 as u32)) == (ucfg_fwol_get_tsf_ptp_options((*(hdd)).psoc, (((&raw mut (tsf_ptp_options))) as *mut u32)))))) {
        return (((tsf_ptp_options) & ((((1 as i32)) as u32)))) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_tsf_is_raw_set(mut hdd: *mut hdd_context) -> bool {
    let mut tsf_ptp_options: u32 = 0 as u32;
    if ((!(hdd).is_null()) && ((((0 as u32)) == (ucfg_fwol_get_tsf_ptp_options((*(hdd)).psoc, (((&raw mut (tsf_ptp_options))) as *mut u32)))))) {
        return (((tsf_ptp_options) & ((((4 as i32)) as u32)))) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_tsf_is_dbg_fs_set(mut hdd: *mut hdd_context) -> bool {
    let mut tsf_ptp_options: u32 = 0 as u32;
    if ((!(hdd).is_null()) && ((((0 as u32)) == (ucfg_fwol_get_tsf_ptp_options((*(hdd)).psoc, (((&raw mut (tsf_ptp_options))) as *mut u32)))))) {
        return (((tsf_ptp_options) & ((((8 as i32)) as u32)))) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_tsf_is_tsf64_tx_set(mut hdd: *mut hdd_context) -> bool {
    let mut tsf_ptp_options: u32 = 0 as u32;
    if ((!(hdd).is_null()) && ((((0 as u32)) == (ucfg_fwol_get_tsf_ptp_options((*(hdd)).psoc, (((&raw mut (tsf_ptp_options))) as *mut u32)))))) {
        return (((tsf_ptp_options) & ((((16 as i32)) as u32)))) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_tsf_is_time_sync_enabled_cfg(mut hdd_ctx: *mut hdd_context) -> bool {
    let mut tsf_ptp_options: u32 = 0 as u32;
    if ((!(hdd_ctx).is_null()) && ((((0 as u32)) == (ucfg_fwol_get_tsf_ptp_options((*(hdd_ctx)).psoc, (((&raw mut (tsf_ptp_options))) as *mut u32)))))) {
        return (((tsf_ptp_options) & ((((32 as i32)) as u32)))) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 334
unsafe extern "C" fn hdd_is_tsf_sync_enabled(mut hdd: *mut hdd_context) -> bool {
    let mut is_tsf_sync_enable: bool = false;
    if ((!(hdd).is_null()) && ((((0 as u32)) == (ucfg_fwol_get_tsf_sync_enable((*(hdd)).psoc, (((&raw mut (is_tsf_sync_enable))) as *mut bool)))))) {
        return is_tsf_sync_enable;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_dynamic_tsf_sync(mut adapter: *mut hdd_adapter) {
    ((*(adapter)).tsf).enable_dynamic_tsf_sync = hdd_is_tsf_sync_enabled((*(adapter)).hdd_ctx);
}

// source line 360
#[inline(always)]
unsafe extern "C" fn hdd_get_monotonic_host_time(mut hdd_ctx: *mut hdd_context) -> u64 {
    return (if (((hdd_tsf_is_raw_set(hdd_ctx)) as i32)) != 0 { ktime_get_ns() } else { ktime_get_real_ns() });
}

// source line 493
unsafe extern "C" fn hdd_tsf_gpio_sync_work_init(mut adapter: *mut hdd_adapter) {
}

// source line 498
unsafe extern "C" fn hdd_tsf_gpio_sync_work_deinit(mut adapter: *mut hdd_adapter) {
}

// source line 503
unsafe extern "C" fn hdd_tsf_stop_ext_gpio_sync(mut adapter: *mut hdd_adapter) {
}

// source line 508
unsafe extern "C" fn hdd_tsf_start_ext_gpio_sync(mut adapter: *mut hdd_adapter) {
}

// source line 513
unsafe extern "C" fn hdd_tsf_cap_sync_send(mut adapter: *mut hdd_adapter) -> bool {
    hdd_tsf_start_ext_gpio_sync(adapter);
    return ((0 as i32)) != 0;
}

// source line 536
#[inline(always)]
unsafe extern "C" fn hdd_convert_qtime_to_us(mut time: u64) -> u64 {
    return time;
}

// source line 558
unsafe extern "C" fn hdd_capture_tsf_internal_via_wmi(mut adapter: *mut hdd_adapter, mut buf: *mut u32, mut len: i32) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut hddctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    ret = wma_cli_set_command((((*((*(adapter)).deflink)).vdev_id) as i32), (4 as i32), (((*((*(adapter)).deflink)).vdev_id) as u32), (3 as i32));
    if ((ret) != ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cap tsf fail\0".as_ptr()) as *const u8), ((b"hdd_capture_tsf_internal_via_wmi\0".as_ptr()) as *const u8));
        (*(buf).wrapping_offset(((0 as i32)) as isize)) = (((4 as i32)) as u32);
        ((*(hddctx)).tsf).cap_tsf_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
        qdf_atomic_set((((&raw mut ((*(hddctx)).tsf).cap_tsf_flag)) as *mut atomic_t), (0 as i32));
        qdf_mc_timer_stop((((&raw mut ((*(adapter)).tsf).host_capture_req_timer)) as *mut qdf_mc_timer_s));
    }
    return (0 as u32);
}

// source line 579
#[inline(always)]
unsafe extern "C" fn _hdd_capture_tsf_internal(mut adapter: *mut hdd_adapter, mut buf: *mut u32, mut len: i32) -> u32 {
    return hdd_capture_tsf_internal_via_wmi(adapter, buf, len);
}

// source line 585
#[inline(always)]
unsafe extern "C" fn wlan_hdd_tsf_reg_update_details(mut adapter: *mut hdd_adapter, mut ptsf: *mut stsf) {
}

// source line 716
unsafe extern "C" fn hdd_capture_tsf_internal(mut adapter: *mut hdd_adapter, mut buf: *mut u32, mut len: i32) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut hddctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut cap_timer: *mut qdf_mc_timer_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mc_timer_s);
    if (((!(!(adapter).is_null()))) || ((!(!(buf).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pointer\0".as_ptr()) as *const u8), ((b"hdd_capture_tsf_internal\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    if ((len) != ((1 as i32))) {
        return (((1 as i32)) as u32);
    }
    hddctx = (*(adapter)).hdd_ctx;
    if (!(!(hddctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid hdd context\0".as_ptr()) as *const u8), ((b"hdd_capture_tsf_internal\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    if (__wlan_hdd_validate_context(hddctx, ((b"hdd_capture_tsf_internal\0".as_ptr()) as *const u8))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd context validation failed\0".as_ptr()) as *const u8), ((b"hdd_capture_tsf_internal\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    if (!(hdd_tsf_is_initialized(adapter))) {
        (*(buf).wrapping_offset(((0 as i32)) as isize)) = (((8 as i32)) as u32);
        return (0 as u32);
    }
    (*(buf).wrapping_offset(((0 as i32)) as isize)) = hdd_tsf_check_conn_state(adapter);
    if (((*(buf).wrapping_offset(((0 as i32)) as isize))) != ((0 as u32))) {
        return (0 as u32);
    }
    if ((qdf_atomic_inc_return((((&raw mut ((*(hddctx)).tsf).cap_tsf_flag)) as *mut atomic_t))) > ((1 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: current in capture state\0".as_ptr()) as *const u8), ((b"hdd_capture_tsf_internal\0".as_ptr()) as *const u8));
        (*(buf).wrapping_offset(((0 as i32)) as isize)) = (((3 as i32)) as u32);
        return (0 as u32);
    }
    ((*(hddctx)).tsf).cap_tsf_context = adapter;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"+ioctl issue cap tsf cmd\0".as_ptr()) as *const u8));
    cap_timer = (((&raw mut ((*(adapter)).tsf).host_capture_req_timer)) as *mut qdf_mc_timer_s);
    qdf_mc_timer_start(cap_timer, (((500 as i32)) as u32));
    ((*(adapter)).tsf).cur_target_time = (0 as u64);
    (*(buf).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
    if hdd_tsf_cap_sync_send(adapter) {
        return (0 as u32);
    }
    ret = _hdd_capture_tsf_internal(adapter, buf, len);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"-ioctl return cap tsf cmd\0".as_ptr()) as *const u8));
    return ret;
}

// source line 778
unsafe extern "C" fn hdd_indicate_tsf_internal(mut adapter: *mut hdd_adapter, mut tsf_op_resp: *mut hdd_tsf_op_response) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut hddctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    if (((!(!(adapter).is_null()))) || ((!(!(tsf_op_resp).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pointer\0".as_ptr()) as *const u8), ((b"hdd_indicate_tsf_internal\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    hddctx = (*(adapter)).hdd_ctx;
    if (!(!(hddctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid hdd context\0".as_ptr()) as *const u8), ((b"hdd_indicate_tsf_internal\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    memset(((tsf_op_resp) as *mut core::ffi::c_void), (0 as i32), (24u64));
    if (!(hdd_tsf_is_initialized(adapter))) {
        (*(tsf_op_resp)).status = (((8 as i32)) as u32);
        return (0 as u32);
    }
    (*(tsf_op_resp)).status = hdd_tsf_check_conn_state(adapter);
    if (((*(tsf_op_resp)).status) != ((0 as u32))) {
        return (0 as u32);
    }
    if ((((*(adapter)).tsf).cur_target_time) == ((0 as u64))) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: TSF value not received\0".as_ptr()) as *const u8), ((b"hdd_indicate_tsf_internal\0".as_ptr()) as *const u8));
        (*(tsf_op_resp)).status = (((2 as i32)) as u32);
        return (0 as u32);
    }
    (*(tsf_op_resp)).status = (0 as u32);
    (*(tsf_op_resp)).time = ((*(adapter)).tsf).cur_target_time;
    (*(tsf_op_resp)).soc_time = ((*(adapter)).tsf).cur_tsf_sync_soc_time;
    if (!((qdf_atomic_read((((&raw mut ((*(hddctx)).tsf).cap_tsf_flag)) as *mut atomic_t))) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"old: status=%u, tsf_time=%llu, tsf_soc_time=%llu\0".as_ptr()) as *const u8), (*(tsf_op_resp)).status, (*(tsf_op_resp)).time, (*(tsf_op_resp)).soc_time);
        return (0 as u32);
    }
    ret = hdd_tsf_reset_gpio(adapter);
    if (((0 as i32)) != (ret)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reset tsf gpio fail\0".as_ptr()) as *const u8), ((b"hdd_indicate_tsf_internal\0".as_ptr()) as *const u8));
        (*(tsf_op_resp)).status = (((6 as i32)) as u32);
        return (0 as u32);
    }
    ((*(hddctx)).tsf).cap_tsf_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    qdf_atomic_set((((&raw mut ((*(hddctx)).tsf).cap_tsf_flag)) as *mut atomic_t), (0 as i32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"get tsf cmd,status=%u, tsf_time=%llu, tsf_soc_time=%llu\0".as_ptr()) as *const u8), (*(tsf_op_resp)).status, (*(tsf_op_resp)).time, (*(tsf_op_resp)).soc_time);
    return (0 as u32);
}

// source line 870
unsafe extern "C" fn __hdd_start_tsf_sync(mut adapter: *mut hdd_adapter) -> u32 {
    let mut ret: u32 = 0 as u32;
    if (!(hdd_get_th_sync_status(adapter))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Host Target sync has not initialized\0".as_ptr()) as *const u8), ((b"__hdd_start_tsf_sync\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    hdd_tsf_gpio_sync_work_init(adapter);
    ret = qdf_mc_timer_start((((&raw mut ((*(adapter)).tsf).host_target_sync_timer)) as *mut qdf_mc_timer_s), (((100 as i32)) as u32));
    if ((((ret) != ((0 as u32)))) && (((ret) != ((((6 as i32)) as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start timer, ret: %d\0".as_ptr()) as *const u8), ((b"__hdd_start_tsf_sync\0".as_ptr()) as *const u8), ret);
        return (((1 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 890
unsafe extern "C" fn __hdd_stop_tsf_sync(mut adapter: *mut hdd_adapter) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid hdd context\0".as_ptr()) as *const u8), ((b"__hdd_stop_tsf_sync\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    if (!(hdd_get_th_sync_status(adapter))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Host Target sync has not initialized\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    ret = qdf_mc_timer_stop((((&raw mut ((*(adapter)).tsf).host_target_sync_timer)) as *mut qdf_mc_timer_s));
    if ((ret) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to stop target timer, ret: %d\0".as_ptr()) as *const u8), ((b"__hdd_stop_tsf_sync\0".as_ptr()) as *const u8), ret);
        return (((1 as i32)) as u32);
    }
    ret = qdf_mc_timer_stop((((&raw mut ((*(adapter)).tsf).host_capture_req_timer)) as *mut qdf_mc_timer_s));
    if ((ret) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to stop capture timer, ret: %d\0".as_ptr()) as *const u8), ((b"__hdd_stop_tsf_sync\0".as_ptr()) as *const u8), ret);
        return (((1 as i32)) as u32);
    }
    hdd_tsf_stop_ext_gpio_sync(adapter);
    hdd_tsf_gpio_sync_work_deinit(adapter);
    return (0 as u32);
}

// source line 923
#[inline(always)]
unsafe extern "C" fn hdd_reset_timestamps(mut adapter: *mut hdd_adapter) {
    let mut tsf: *mut hdd_vdev_tsf = (((&raw mut (*(adapter)).tsf)) as *mut hdd_vdev_tsf);
    qdf_spin_lock_bh((((&raw mut (*(tsf)).host_target_sync_lock)) as *mut qdf_spinlock), ((b"hdd_reset_timestamps\0".as_ptr()) as *const u8));
    (*(tsf)).cur_host_time = (0 as u64);
    (*(tsf)).cur_target_time = (0 as u64);
    (*(tsf)).last_host_time = (0 as u64);
    (*(tsf)).last_target_time = (0 as u64);
    qdf_spin_unlock_bh((((&raw mut (*(tsf)).host_target_sync_lock)) as *mut qdf_spinlock));
}

// source line 953
unsafe extern "C" fn hdd_check_timestamp_status(mut last_target_time: u64, mut last_sync_time: u64, mut cur_target_time: u64, mut cur_sync_time: u64, mut force_sync: bool) -> u32 {
    let mut delta_ns: u64 = 0 as u64;
    let mut delta_target_time: u64 = 0 as u64;
    let mut delta_sync_time: u64 = 0 as u64;
    if ((((cur_target_time) == ((0 as u64)))) || (((cur_sync_time) == ((0 as u64))))) {
        return (0 as u32);
    }
    if ((((last_target_time) == ((0 as u64)))) && (((last_sync_time) == ((0 as u64))))) {
        return (((1 as i32)) as u32);
    }
    if ((((cur_target_time) <= (last_target_time))) || (((cur_sync_time) <= (last_sync_time)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid timestamps!last_target_time: %llu;last_sync_time: %llu; cur_target_time: %llu;cur_sync_time: %llu\0".as_ptr()) as *const u8), ((b"hdd_check_timestamp_status\0".as_ptr()) as *const u8), last_target_time, last_sync_time, cur_target_time, cur_sync_time);
        return (((2 as i32)) as u32);
    }
    delta_target_time = ((((cur_target_time).wrapping_sub(last_target_time))).wrapping_mul((((1000 as i64)) as u64)));
    delta_sync_time = ((cur_sync_time).wrapping_sub(last_sync_time));
    delta_ns = (if ((delta_target_time) > (delta_sync_time)) { ((delta_target_time).wrapping_sub(delta_sync_time)) } else { ((delta_sync_time).wrapping_sub(delta_target_time)) });
    __qdf_trace_noop((((51 as i32)) as u32), ((b"timestamps deviation - delta: %llu ns\0".as_ptr()) as *const u8), delta_ns);
    if (((!(force_sync))) && (((delta_ns) > ((((100000 as i64)) as u64))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Invalid timestamps - delta: %llu ns\0".as_ptr()) as *const u8), delta_ns);
        return (((2 as i32)) as u32);
    }
    return (((1 as i32)) as u32);
}

// source line 1001
#[inline(always)]
unsafe extern "C" fn hdd_tsf_is_in_cap(mut adapter: *mut hdd_adapter) -> bool {
    let mut hddctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    if (!(!(hddctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ((qdf_atomic_read((((&raw mut ((*(hddctx)).tsf).cap_tsf_flag)) as *mut atomic_t))) > ((0 as i32)));
}

// source line 1025
#[inline(always)]
unsafe extern "C" fn hdd_uint64_plus(mut x: u64, mut y: u64, mut ret: *mut u64) -> i32 {
    if (!(!(ret).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((x) > ((((!((0 as u64)))).wrapping_sub(y)))) {
        (*(ret)) = (0 as u64);
        return ((22 as i32)).wrapping_neg();
    }
    (*(ret)) = ((x).wrapping_add(y));
    return (0 as i32);
}

// source line 1039
#[inline(always)]
unsafe extern "C" fn hdd_uint64_minus(mut x: u64, mut y: u64, mut ret: *mut u64) -> i32 {
    if (!(!(ret).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((x) < (y)) {
        (*(ret)) = (0 as u64);
        return ((22 as i32)).wrapping_neg();
    }
    (*(ret)) = ((x).wrapping_sub(y));
    return (0 as i32);
}

// source line 1148
#[inline(always)]
unsafe extern "C" fn hdd_get_soctime_from_tsf64time(mut adapter: *mut hdd_adapter, mut tsf64_time: u64, mut soc_time: *mut u64) -> i32 {
    let mut tsf: *mut hdd_vdev_tsf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_vdev_tsf);
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut delta64_tsf64time: u64 = 0 as u64;
    let mut delta64_soctime: u64 = 0 as u64;
    let mut in_cap_state: bool = hdd_tsf_is_in_cap(adapter);
    tsf = (((&raw mut (*(adapter)).tsf)) as *mut hdd_vdev_tsf);
    if in_cap_state {
        qdf_spin_lock_bh((((&raw mut (*(tsf)).host_target_sync_lock)) as *mut qdf_spinlock), ((b"hdd_get_soctime_from_tsf64time\0".as_ptr()) as *const u8));
    }
    if ((tsf64_time) > ((*(tsf)).last_target_global_tsf_time)) {
        delta64_tsf64time = ((tsf64_time).wrapping_sub((*(tsf)).last_target_global_tsf_time));
        delta64_soctime = ((delta64_tsf64time).wrapping_mul((((1000 as i64)) as u64)));
        ret = hdd_uint64_plus((*(tsf)).last_tsf_sync_soc_time, delta64_soctime, soc_time);
    } else {
        delta64_tsf64time = (((*(tsf)).last_target_global_tsf_time).wrapping_sub(tsf64_time));
        delta64_soctime = ((delta64_tsf64time).wrapping_mul((((1000 as i64)) as u64)));
        ret = hdd_uint64_minus((*(tsf)).last_tsf_sync_soc_time, delta64_soctime, soc_time);
    }
    if in_cap_state {
        qdf_spin_unlock_bh((((&raw mut (*(tsf)).host_target_sync_lock)) as *mut qdf_spinlock));
    }
    return ret;
}

// source line 1206
#[inline(always)]
unsafe extern "C" fn hdd_get_tsftime_from_qtime(mut adapter: *mut hdd_adapter, mut qtime: u64, mut tsf_time: *mut u64) -> i32 {
    let mut tsf: *mut hdd_vdev_tsf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_vdev_tsf);
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut delta64_tsf64time: u64 = 0 as u64;
    let mut tsf_sync_qtime: u64 = 0 as u64;
    let mut in_cap_state: bool = hdd_tsf_is_in_cap(adapter);
    tsf = (((&raw mut (*(adapter)).tsf)) as *mut hdd_vdev_tsf);
    if in_cap_state {
        qdf_spin_lock_bh((((&raw mut (*(tsf)).host_target_sync_lock)) as *mut qdf_spinlock), ((b"hdd_get_tsftime_from_qtime\0".as_ptr()) as *const u8));
    }
    tsf_sync_qtime = (*(tsf)).last_tsf_sync_soc_time;
    tsf_sync_qtime = qdf_do_div(tsf_sync_qtime, (((1000 as i64)) as u32));
    if ((qtime) > (tsf_sync_qtime)) {
        delta64_tsf64time = ((qtime).wrapping_sub(tsf_sync_qtime));
        ret = hdd_uint64_plus((*(tsf)).last_target_time, delta64_tsf64time, tsf_time);
    } else {
        delta64_tsf64time = ((tsf_sync_qtime).wrapping_sub(qtime));
        ret = hdd_uint64_minus((*(tsf)).last_target_time, delta64_tsf64time, tsf_time);
    }
    if in_cap_state {
        qdf_spin_unlock_bh((((&raw mut (*(tsf)).host_target_sync_lock)) as *mut qdf_spinlock));
    }
    return ret;
}

// source line 1243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_tsf_time(mut adapter_ctx: *mut core::ffi::c_void, mut input_time: u64, mut tsf_time: *mut u64) -> u32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut qtime: u64 = 0 as u64;
    if core::hint::unlikely((((!(!(adapter_ctx).is_null()))) || ((!((input_time) != 0))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid param passed\0".as_ptr()) as *const u8), ((b"hdd_get_tsf_time\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    adapter = ((adapter_ctx) as *mut hdd_adapter);
    if core::hint::unlikely((((*(adapter)).magic) != ((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Magic cookie(%x) for adapter sanity verification is invalid\0".as_ptr()) as *const u8), ((b"hdd_get_tsf_time\0".as_ptr()) as *const u8), (*(adapter)).magic);
        return (((16 as i32)) as u32);
    }
    qtime = qdf_log_timestamp_to_usecs(input_time);
    hdd_get_tsftime_from_qtime(adapter, qtime, tsf_time);
    return (0 as u32);
}

// source line 1267
unsafe extern "C" fn hdd_capture_tsf_timer_expired_handler(mut arg: *mut core::ffi::c_void) {
    let mut tsf_op_resp: u32 = 0 as u32;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    if (!(!(arg).is_null())) {
        return;
    }
    adapter = ((arg) as *mut hdd_adapter);
    hdd_capture_tsf_internal(adapter, (((&raw mut (tsf_op_resp))) as *mut u32), (1 as i32));
}

// source line 1591
unsafe extern "C" fn hdd_tsf_setup_gpio_toggle(mut adapter: *mut hdd_adapter) {
}

// source line 1595
unsafe extern "C" fn hdd_tsf_regular_gpio_pulse_init(mut adapter: *mut hdd_adapter) {
}

// source line 1599
unsafe extern "C" fn hdd_tsf_regular_gpio_pulse_deinit(mut adapter: *mut hdd_adapter) {
}

// source line 1645
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_capture_req_timer_expired_handler(mut arg: *mut core::ffi::c_void) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut tsf: *mut hdd_vdev_tsf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_vdev_tsf);
    let mut capture_req_timer_status: u32 = 0 as u32;
    let mut sync_timer: *mut qdf_mc_timer_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mc_timer_s);
    let mut interval: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if (!(!(arg).is_null())) {
        return;
    }
    adapter = ((arg) as *mut hdd_adapter);
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: invalid hdd context\0".as_ptr()) as *const u8), ((b"hdd_capture_req_timer_expired_handler\0".as_ptr()) as *const u8));
        return;
    }
    tsf = (((&raw mut (*(adapter)).tsf)) as *mut hdd_vdev_tsf);
    if (!(hdd_tsf_is_initialized(adapter))) {
        qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: tsf not init\0".as_ptr()) as *const u8), ((b"hdd_capture_req_timer_expired_handler\0".as_ptr()) as *const u8));
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(tsf)).host_target_sync_lock)) as *mut qdf_spinlock), ((b"hdd_capture_req_timer_expired_handler\0".as_ptr()) as *const u8));
    (*(tsf)).cur_host_time = (0 as u64);
    (*(tsf)).cur_target_time = (0 as u64);
    qdf_spin_unlock_bh((((&raw mut (*(tsf)).host_target_sync_lock)) as *mut qdf_spinlock));
    ret = hdd_tsf_reset_gpio(adapter);
    if (((0 as i32)) != (ret)) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: reset tsf gpio fail\0".as_ptr()) as *const u8), ((b"hdd_capture_req_timer_expired_handler\0".as_ptr()) as *const u8));
    }
    ((*(hdd_ctx)).tsf).cap_tsf_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    qdf_atomic_set((((&raw mut ((*(hdd_ctx)).tsf).cap_tsf_flag)) as *mut atomic_t), (0 as i32));
    sync_timer = (((&raw mut (*(tsf)).host_target_sync_timer)) as *mut qdf_mc_timer_s);
    capture_req_timer_status = qdf_mc_timer_get_current_state(sync_timer);
    if ((capture_req_timer_status) == ((((18 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: invalid timer status\0".as_ptr()) as *const u8), ((b"hdd_capture_req_timer_expired_handler\0".as_ptr()) as *const u8));
        return;
    }
    interval = (((9000 as i64)) as i32);
    qdf_mc_timer_start(sync_timer, ((interval) as u32));
}

// source line 1697
unsafe extern "C" fn hdd_update_timestamp(mut adapter: *mut hdd_adapter) {
    let mut interval: i32 = (0 as i32);
    let mut sync_status: u32 = 0 as u32;
    let mut tsf: *mut hdd_vdev_tsf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_vdev_tsf);
    if (!(!(adapter).is_null())) {
        return;
    }
    tsf = (((&raw mut (*(adapter)).tsf)) as *mut hdd_vdev_tsf);
    qdf_spin_lock_bh((((&raw mut (*(tsf)).host_target_sync_lock)) as *mut qdf_spinlock), ((b"hdd_update_timestamp\0".as_ptr()) as *const u8));
    sync_status = hdd_check_timestamp_status((*(tsf)).last_target_time, (*(tsf)).last_tsf_sync_soc_time, (*(tsf)).cur_target_time, (*(tsf)).cur_tsf_sync_soc_time, (*(tsf)).host_target_sync_force);
    if (*(tsf)).host_target_sync_force {
        (*(tsf)).host_target_sync_force = ((0 as i32)) != 0;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"sync_status %d\0".as_ptr()) as *const u8), sync_status);
    let __kf_sw_s_1: usize = match ((sync_status) as i128) {
        2 => 0,
        1 => 1,
        0 => 2,
        _ => 3,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            if (({ let __lp = ((&raw mut (*(tsf)).continuous_error_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }) < ((3 as i32))) {
                interval = (100 as i32);
                (*(tsf)).cur_target_time = (0 as u64);
                (*(tsf)).cur_tsf_sync_soc_time = (0 as u64);
                break '__kf_sw_1;
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Reach the max continuous error count\0".as_ptr()) as *const u8));
        }
        if __kf_sw_s_1 <= 1 {
            (*(tsf)).last_target_time = (*(tsf)).cur_target_time;
            (*(tsf)).last_target_global_tsf_time = (*(tsf)).cur_target_global_tsf_time;
            (*(tsf)).last_tsf_sync_soc_time = (*(tsf)).cur_tsf_sync_soc_time;
            (*(tsf)).cur_target_time = (0 as u64);
            (*(tsf)).cur_target_global_tsf_time = (0 as u64);
            (*(tsf)).cur_tsf_sync_soc_time = (0 as u64);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"ts-pair updated: target: %llu; g_target:%llu, Qtime: %llu\0".as_ptr()) as *const u8), (*(tsf)).last_target_time, (*(tsf)).last_target_global_tsf_time, (*(tsf)).last_tsf_sync_soc_time);
            if ((*(tsf)).dynamic_tsf_sync_interval) != 0 {
                interval = (((*(tsf)).dynamic_tsf_sync_interval) as i32);
            } else {
                interval = (((3000 as i64)) as i32);
            }
            (*(tsf)).continuous_error_count = (0 as i32);
            (*(tsf)).continuous_cap_retry_count = (0 as i32);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"ts-pair updated: interval: %d\0".as_ptr()) as *const u8), interval);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 2 {
            interval = (0 as i32);
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: TS status is waiting due to one or more pair not updated\0".as_ptr()) as *const u8), ((b"hdd_update_timestamp\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(tsf)).host_target_sync_lock)) as *mut qdf_spinlock));
    hdd_tsf_setup_gpio_toggle(adapter);
    if ((interval) > ((0 as i32))) {
        qdf_mc_timer_start((((&raw mut (*(tsf)).host_target_sync_timer)) as *mut qdf_mc_timer_s), ((interval) as u32));
    }
}

// source line 1790
unsafe extern "C" fn __hdd_wlan_tsf_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut tsf_sync_qtime: u64 = 0 as u64;
    let mut host_time: u64 = 0 as u64;
    let mut reg_qtime: u64 = 0 as u64;
    let mut qtime: u64 = 0 as u64;
    let mut target_time: u64 = 0 as u64;
    let mut size: i64 = 0 as i64;
    let mut mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    if (((*(adapter)).magic) != ((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32))) {
        return ((scnprintf(buf, (4096 as u64), ((b"Invalid device\n\0".as_ptr()) as *const u8))) as i64);
    }
    if (!(hdd_get_th_sync_status(adapter))) {
        return ((scnprintf(buf, (4096 as u64), ((b"TSF sync is not initialized\n\0".as_ptr()) as *const u8))) as i64);
    }
    hdd_sta_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
    if (((!(hdd_cm_is_vdev_associated((*(adapter)).deflink)))) && ((((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32))))))) {
        return ((scnprintf(buf, (4096 as u64), ((b"NOT connected\n\0".as_ptr()) as *const u8))) as i64);
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        return ((scnprintf(buf, (4096 as u64), ((b"Invalid HDD context\n\0".as_ptr()) as *const u8))) as i64);
    }
    reg_qtime = qdf_get_log_timestamp();
    host_time = hdd_get_monotonic_host_time(hdd_ctx);
    qtime = qdf_log_timestamp_to_usecs(reg_qtime);
    { let mut __base: u32 = (((1000 as i64)) as u32);
let mut __rem: u32 = (({ let __a: u64 = host_time; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
host_time = { let __a: u64 = host_time; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    hdd_get_tsftime_from_qtime(adapter, qtime, (((&raw mut (target_time))) as *mut u64));
    tsf_sync_qtime = ((*(adapter)).tsf).last_tsf_sync_soc_time;
    { let mut __base: u32 = (((1000 as i64)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tsf_sync_qtime; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tsf_sync_qtime = { let __a: u64 = tsf_sync_qtime; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    if (((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32))))) {
        mac = (((&raw mut (((*(hdd_sta_ctx)).conn_info).bssid).bytes)) as *mut u8);
        size = ((scnprintf(buf, (4096 as u64), ((b"%s%llu %llu %pM %llu %llu %llu\n\0".as_ptr()) as *const u8), buf, ((*(adapter)).tsf).last_target_time, tsf_sync_qtime, mac, qtime, host_time, target_time)) as i64);
    } else {
        mac = (((&raw mut ((*(adapter)).mac_addr).bytes)) as *mut u8);
        size = ((scnprintf(buf, (4096 as u64), ((b"%s%llu %llu %pM %llu %llu %llu\n\0".as_ptr()) as *const u8), buf, ((*(adapter)).tsf).last_target_time, tsf_sync_qtime, mac, qtime, host_time, target_time)) as i64);
    }
    return size;
}

// source line 1854
#[inline(always)]
unsafe extern "C" fn hdd_update_tsf(mut adapter: *mut hdd_adapter, mut tsf: u64) {
    let mut tsf_op_resp: hdd_tsf_op_response = core::mem::zeroed::<hdd_tsf_op_response>();
    hdd_indicate_tsf_internal(adapter, (((&raw mut (tsf_op_resp))) as *mut hdd_tsf_op_response));
    hdd_update_timestamp(adapter);
}

// source line 2023
unsafe extern "C" fn hdd_wlan_tsf_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut net_dev: *mut net_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1536 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut net_device) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut err_size: i64 = ((__osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_wlan_tsf_show\0".as_ptr()) as *const u8))) as i64);
    if (err_size) != 0 {
        return err_size;
    }
    err_size = __hdd_wlan_tsf_show(dev, attr, buf);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_wlan_tsf_show\0".as_ptr()) as *const u8));
    return err_size;
}

// source line 2043
unsafe extern "C" fn hdd_tsf_sync_init(mut adapter: *mut hdd_adapter) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut hddctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut net_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut host_time: u64 = 0 as u64;
    let mut qtime: u64 = 0 as u64;
    let mut __base: u32 = 0 as u32;
    let mut __rem: u32 = 0 as u32;
    '__lbl_fail: {
        if (!(!(adapter).is_null())) {
            return (((1 as i32)) as u32);
        }
        hddctx = (*(adapter)).hdd_ctx;
        if (!(!(hddctx).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid hdd context\0".as_ptr()) as *const u8), ((b"hdd_tsf_sync_init\0".as_ptr()) as *const u8));
            return (((1 as i32)) as u32);
        }
        if (!((qdf_atomic_read((((&raw mut ((*(hddctx)).tsf).tsf_ready_flag)) as *mut atomic_t))) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TSF feature has NOT been initialized\0".as_ptr()) as *const u8), ((b"hdd_tsf_sync_init\0".as_ptr()) as *const u8));
            return (((1 as i32)) as u32);
        }
        if (!(((*(adapter)).tsf).enable_dynamic_tsf_sync)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"TSF sync feature not enabled\0".as_ptr()) as *const u8));
            return (((1 as i32)) as u32);
        }
        if hdd_get_th_sync_status(adapter) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Host Target sync has been initialized!!\0".as_ptr()) as *const u8), ((b"hdd_tsf_sync_init\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        qdf_spinlock_create((((&raw mut ((*(adapter)).tsf).host_target_sync_lock)) as *mut qdf_spinlock), ((b"hdd_tsf_sync_init\0".as_ptr()) as *const u8), (2074 as i32));
        hdd_reset_timestamps(adapter);
        ret = qdf_mc_timer_init((((&raw mut ((*(adapter)).tsf).host_target_sync_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(hdd_capture_tsf_timer_expired_handler), ((adapter) as *mut core::ffi::c_void));
        if ((ret) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to init target timer, ret: %d\0".as_ptr()) as *const u8), ((b"hdd_tsf_sync_init\0".as_ptr()) as *const u8), ret);
            break '__lbl_fail;
        }
        ret = qdf_mc_timer_init((((&raw mut ((*(adapter)).tsf).host_capture_req_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(hdd_capture_req_timer_expired_handler), ((adapter) as *mut core::ffi::c_void));
        if ((ret) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to init capture timer, ret: %d\0".as_ptr()) as *const u8), ((b"hdd_tsf_sync_init\0".as_ptr()) as *const u8), ret);
            qdf_mc_timer_destroy((((&raw mut ((*(adapter)).tsf).host_target_sync_timer)) as *mut qdf_mc_timer_s));
            break '__lbl_fail;
        }
        hdd_tsf_regular_gpio_pulse_init(adapter);
        net_dev = (*(adapter)).dev;
        if ((!(net_dev).is_null()) && ((((hdd_tsf_is_dbg_fs_set(hddctx)) as i32)) != 0)) {
            device_create_file((((&raw mut (*(net_dev)).dev)) as *mut device), (((((&raw mut (dev_attr_tsf))) as *mut device_attribute)) as *const device_attribute));
        }
        hdd_set_th_sync_status(adapter, ((1 as i32)) != 0);
        qtime = qdf_get_log_timestamp();
        host_time = hdd_get_monotonic_host_time(hddctx);
        qtime = qdf_log_timestamp_to_usecs(qtime);
        { let mut __base: u32 = (((1000 as i64)) as u32);
let mut __rem: u32 = (({ let __a: u64 = host_time; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
host_time = { let __a: u64 = host_time; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
        (*(adapter)).delta_qtime = ((((((qtime).wrapping_sub(host_time))).wrapping_mul((((1000 as i64)) as u64)))) as i64);
        return (0 as u32);
    } // label: fail
    hdd_set_th_sync_status(adapter, ((0 as i32)) != 0);
    return (((1 as i32)) as u32);
    0 as u32
}

// source line 2118
unsafe extern "C" fn hdd_tsf_sync_deinit(mut adapter: *mut hdd_adapter) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut hddctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut net_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    if (!(!(adapter).is_null())) {
        return (((1 as i32)) as u32);
    }
    if (!(hdd_get_th_sync_status(adapter))) {
        return (0 as u32);
    }
    hdd_set_th_sync_status(adapter, ((0 as i32)) != 0);
    hdd_tsf_regular_gpio_pulse_deinit(adapter);
    ret = qdf_mc_timer_destroy((((&raw mut ((*(adapter)).tsf).host_target_sync_timer)) as *mut qdf_mc_timer_s));
    if ((ret) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy target timer, ret: %d\0".as_ptr()) as *const u8), ((b"hdd_tsf_sync_deinit\0".as_ptr()) as *const u8), ret);
    }
    ret = qdf_mc_timer_destroy((((&raw mut ((*(adapter)).tsf).host_capture_req_timer)) as *mut qdf_mc_timer_s));
    if ((ret) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy capture timer, ret: %d\0".as_ptr()) as *const u8), ((b"hdd_tsf_sync_deinit\0".as_ptr()) as *const u8), ret);
    }
    hddctx = (*(adapter)).hdd_ctx;
    if ((((!(hddctx).is_null()) && ((qdf_atomic_read((((&raw mut ((*(hddctx)).tsf).cap_tsf_flag)) as *mut atomic_t))) != 0))) && (((((*(hddctx)).tsf).cap_tsf_context) == (adapter)))) {
        let mut reset_ret: i32 = hdd_tsf_reset_gpio(adapter);
        if (reset_ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to reset tsf gpio, ret:%d\0".as_ptr()) as *const u8), ((b"hdd_tsf_sync_deinit\0".as_ptr()) as *const u8), reset_ret);
        }
        ((*(hddctx)).tsf).cap_tsf_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
        qdf_atomic_set((((&raw mut ((*(hddctx)).tsf).cap_tsf_flag)) as *mut atomic_t), (0 as i32));
    }
    hdd_reset_timestamps(adapter);
    net_dev = (*(adapter)).dev;
    if ((!(net_dev).is_null()) && ((((hdd_tsf_is_dbg_fs_set(hddctx)) as i32)) != 0)) {
        let mut dev: *mut device = (((&raw mut (*(net_dev)).dev)) as *mut device);
        device_remove_file(dev, (((((&raw mut (dev_attr_tsf))) as *mut device_attribute)) as *const device_attribute));
    }
    return (0 as u32);
}

// source line 2167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_start_tsf_sync(mut adapter: *mut hdd_adapter) -> i32 {
    let mut ret: u32 = 0 as u32;
    if (!(!(adapter).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = hdd_tsf_sync_init(adapter);
    if ((ret) != ((0 as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (if ((__hdd_start_tsf_sync(adapter)) == ((0 as u32))) { (0 as i32) } else { ((22 as i32)).wrapping_neg() });
}

// source line 2182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_restart_tsf_sync_post_wlan_resume(mut adapter: *mut hdd_adapter) {
    let mut status: u32 = 0 as u32;
    let mut sync_timer: *mut qdf_mc_timer_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mc_timer_s);
    if (!(hdd_get_th_sync_status(adapter))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Host TSF sync is not initialized!!\0".as_ptr()) as *const u8), ((b"hdd_restart_tsf_sync_post_wlan_resume\0".as_ptr()) as *const u8));
        return;
    }
    sync_timer = (((&raw mut ((*(adapter)).tsf).host_target_sync_timer)) as *mut qdf_mc_timer_s);
    if (((((21 as i32)) as u32)) == (qdf_mc_timer_get_current_state(sync_timer))) {
        status = qdf_mc_timer_stop_sync(sync_timer);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't stop Host TSF sync running timer!!\0".as_ptr()) as *const u8), ((b"hdd_restart_tsf_sync_post_wlan_resume\0".as_ptr()) as *const u8));
            return;
        }
        ((*(adapter)).tsf).host_target_sync_force = ((1 as i32)) != 0;
        status = qdf_mc_timer_start(sync_timer, (((10 as i32)) as u32));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Host TSF sync timer restart failed\0".as_ptr()) as *const u8), ((b"hdd_restart_tsf_sync_post_wlan_resume\0".as_ptr()) as *const u8));
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Host TSF sync timer restarted post wlan resume\0".as_ptr()) as *const u8));
    }
}

// source line 2210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_stop_tsf_sync(mut adapter: *mut hdd_adapter) -> i32 {
    let mut ret: u32 = 0 as u32;
    if (!(!(adapter).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = __hdd_stop_tsf_sync(adapter);
    if ((ret) != ((0 as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = hdd_tsf_sync_deinit(adapter);
    if ((ret) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deinit tsf sync, ret: %d\0".as_ptr()) as *const u8), ((b"hdd_stop_tsf_sync\0".as_ptr()) as *const u8), ret);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2229
#[inline(always)]
unsafe extern "C" fn __hdd_capture_tsf(mut adapter: *mut hdd_adapter, mut buf: *mut u32, mut len: i32) -> i32 {
    if (((!(!(adapter).is_null()))) || ((!(!(buf).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pointer\0".as_ptr()) as *const u8), ((b"__hdd_capture_tsf\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((len) != ((1 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(buf).wrapping_offset(((0 as i32)) as isize)) = (((9 as i32)) as u32);
    return (0 as i32);
}

// source line 2254
unsafe extern "C" fn hdd_handle_tsf_dynamic_start(mut adapter: *mut hdd_adapter, mut attr: *mut nlattr) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut tsf: *mut hdd_vdev_tsf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_vdev_tsf);
    let mut dynamic_tsf_sync_interval: u32 = (0 as u32);
    if (!(!(adapter).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_handle_tsf_dynamic_start\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if !(attr).is_null() {
        dynamic_tsf_sync_interval = nla_get_u32(((attr) as *const nlattr));
    }
    tsf = (((&raw mut (*(adapter)).tsf)) as *mut hdd_vdev_tsf);
    if (*(tsf)).enable_dynamic_tsf_sync {
        if ((dynamic_tsf_sync_interval) == ((*(tsf)).dynamic_tsf_sync_interval)) {
            return ((114 as i32)).wrapping_neg();
        }
        (*(tsf)).dynamic_tsf_sync_interval = dynamic_tsf_sync_interval;
        return (0 as i32);
    }
    (*(tsf)).dynamic_tsf_sync_interval = dynamic_tsf_sync_interval;
    (*(tsf)).enable_dynamic_tsf_sync = ((1 as i32)) != 0;
    if hdd_tsf_is_time_sync_enabled_cfg(hdd_ctx) {
        pld_set_tsf_sync_period((*(hdd_ctx)).parent_dev, dynamic_tsf_sync_interval);
    }
    return hdd_start_tsf_sync(adapter);
}

// source line 2300
unsafe extern "C" fn hdd_handle_tsf_dynamic_stop(mut adapter: *mut hdd_adapter) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    if (!(!(adapter).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_handle_tsf_dynamic_stop\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(adapter)).tsf).enable_dynamic_tsf_sync)) {
        return ((114 as i32)).wrapping_neg();
    }
    ((*(adapter)).tsf).enable_dynamic_tsf_sync = ((0 as i32)) != 0;
    ((*(adapter)).tsf).dynamic_tsf_sync_interval = (0 as u32);
    if hdd_tsf_is_time_sync_enabled_cfg(hdd_ctx) {
        pld_reset_tsf_sync_period((*(hdd_ctx)).parent_dev);
    }
    return hdd_stop_tsf_sync(adapter);
}

// source line 2323
unsafe extern "C" fn __hdd_indicate_tsf(mut adapter: *mut hdd_adapter, mut tsf_op_resp: *mut hdd_tsf_op_response) -> u32 {
    if (((!(!(adapter).is_null()))) || ((!(!(tsf_op_resp).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pointer\0".as_ptr()) as *const u8), ((b"__hdd_indicate_tsf\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    memset(((tsf_op_resp) as *mut core::ffi::c_void), (0 as i32), (24u64));
    if (!(hdd_tsf_is_initialized(adapter))) {
        (*(tsf_op_resp)).status = (((8 as i32)) as u32);
        return (0 as u32);
    }
    (*(tsf_op_resp)).status = hdd_tsf_check_conn_state(adapter);
    if (((*(tsf_op_resp)).status) != ((0 as u32))) {
        return (0 as u32);
    }
    if ((((*(adapter)).tsf).last_target_time) == ((0 as u64))) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: TSF value not received\0".as_ptr()) as *const u8), ((b"__hdd_indicate_tsf\0".as_ptr()) as *const u8));
        (*(tsf_op_resp)).status = (((2 as i32)) as u32);
        return (0 as u32);
    }
    (*(tsf_op_resp)).time = ((*(adapter)).tsf).last_target_time;
    (*(tsf_op_resp)).soc_time = ((*(adapter)).tsf).last_tsf_sync_soc_time;
    return (0 as u32);
}

// source line 2401
#[inline(always)]
unsafe extern "C" fn hdd_netbuf_timestamp(mut netbuf: *mut sk_buff, mut target_time: u64) -> u32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut net_dev: *mut net_device = (*(netbuf)).dev;
    let mut hwtstamps: skb_shared_hwtstamps = core::mem::zeroed::<skb_shared_hwtstamps>();
    if (!(!(net_dev).is_null())) {
        return (((1 as i32)) as u32);
    }
    adapter = ((netdev_priv(((net_dev) as *const net_device))) as *mut hdd_adapter);
    if ((((!(adapter).is_null()) && ((((*(adapter)).magic) == ((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32)))))) && ((((hdd_get_th_sync_status(adapter)) as i32)) != 0)) {
        let mut tsf64_time: u64 = target_time;
        let mut soc_time: u64 = (0 as u64);
        let mut ret: i32 = hdd_get_soctime_from_tsf64time(adapter, tsf64_time, (((&raw mut (soc_time))) as *mut u64));
        if (!((ret) != 0)) {
            if ((soc_time) > ((((*(adapter)).delta_qtime) as u64))) {
                (hwtstamps).hwtstamp = ((((soc_time).wrapping_sub((((*(adapter)).delta_qtime) as u64)))) as i64);
                (*(skb_hwtstamps(netbuf))) = hwtstamps;
                (*(netbuf)).tstamp = ktime_set((0 as i64), (0 as u64));
                return (0 as u32);
            } else {
                return (((1 as i32)) as u32);
            }
        }
    }
    return (((1 as i32)) as u32);
}

// source line 2510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_rx_timestamp(mut netbuf: *mut sk_buff, mut target_time: u64) -> i32 {
    if ((hdd_netbuf_timestamp(netbuf, target_time)) == ((0 as u32))) {
        return (0 as i32);
    }
    (*(netbuf)).tstamp = ktime_set((0 as i64), (0 as u64));
    return ((22 as i32)).wrapping_neg();
}

// source line 2705
#[inline(always)]
unsafe extern "C" fn wlan_hdd_tsf_plus_init(mut hdd_ctx: *mut hdd_context) -> u32 {
    return (0 as u32);
}

// source line 2711
#[inline(always)]
unsafe extern "C" fn wlan_hdd_tsf_plus_deinit(mut hdd_ctx: *mut hdd_context) -> u32 {
    return (0 as u32);
}

// source line 2796
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_capture_tsf(mut adapter: *mut hdd_adapter, mut buf: *mut u32, mut len: i32) -> i32 {
    return __hdd_capture_tsf(adapter, buf, len);
}

// source line 2801
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_indicate_tsf(mut adapter: *mut hdd_adapter, mut tsf_op_resp: *mut hdd_tsf_op_response) -> i32 {
    if ((__hdd_indicate_tsf(adapter, tsf_op_resp)) == ((((1 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(tsf_op_resp)).status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as i32);
        },
        2 => '__kf_sw_1: {
            return ((115 as i32)).wrapping_neg();
        },
        1 | 7 => '__kf_sw_1: {
            return ((1 as i32)).wrapping_neg();
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 3001
unsafe extern "C" fn wlan_hdd_phc_init(mut hdd_ctx: *mut hdd_context) {
}

// source line 3005
unsafe extern "C" fn wlan_hdd_phc_deinit(mut hdd_ctx: *mut hdd_context) {
}

// source line 3018
unsafe extern "C" fn ul_jitter_log_enabled(mut hdd_ctx: *mut hdd_context) -> bool {
    return ((0 as i32)) != 0;
}

// source line 3025
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_tsf_auto_report_init(mut adapter: *mut hdd_adapter) {
    ((*(adapter)).tsf).auto_rpt_src = (0 as u64);
}

// source line 3031
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_tsf_auto_report(mut adapter: *mut hdd_adapter, mut ena: bool, mut source: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut enabled: bool = false;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut log_enabled: bool = false;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_out: {
        '__lbl_set_src: {
            ret = (0 as i32);
            log_enabled = ((0 as i32)) != 0;
            hdd_ctx = (*(adapter)).hdd_ctx;
            log_enabled = ul_jitter_log_enabled(hdd_ctx);
            enabled = (!((!((((*(adapter)).tsf).auto_rpt_src) != 0))));
            if ((((enabled) as i32)) == (((ena) as i32))) {
                __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"source %d current %d and no action is required\0".as_ptr()) as *const u8), source, ((enabled) as i32));
                break '__lbl_set_src;
            }
            ret = wma_cli_set_command((((*((*(adapter)).deflink)).vdev_id) as i32), (if (((ena) as i32)) != 0 { (11 as i32) } else { (12 as i32) }), ((ena) as u32), (3 as i32));
            if (ret) != 0 {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: source %d enable %d failed: %d\0".as_ptr()) as *const u8), ((b"hdd_set_tsf_auto_report\0".as_ptr()) as *const u8), source, ((ena) as i32), ret);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                ret = ((115 as i32)).wrapping_neg();
                break '__lbl_out;
            }
        } // label: set_src
        if ena {
            qdf_atomic_set_bit(((source) as i32), (((((&raw mut ((*(adapter)).tsf).auto_rpt_src)) as *mut u64)) as *mut u64));
        } else {
            qdf_atomic_clear_bit(((source) as i32), (((((&raw mut ((*(adapter)).tsf).auto_rpt_src)) as *mut u64)) as *mut u64));
        }
        if log_enabled {
            qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s:  enable %d, tsf autoreport status %lu\0".as_ptr()) as *const u8), ((b"hdd_set_tsf_auto_report\0".as_ptr()) as *const u8), ((ena) as i32), ((*(adapter)).tsf).auto_rpt_src);
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 3078
#[inline(always)]
unsafe extern "C" fn hdd_tsf_auto_report_enabled(mut adapter: *mut hdd_adapter) -> bool {
    return (!((!((((*(adapter)).tsf).auto_rpt_src) != 0))));
}

// source line 3091
unsafe extern "C" fn hdd_set_delta_tsf(mut adapter: *mut hdd_adapter, mut ptsf: *mut stsf) -> u32 {
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut delta_tsf: u32 = 0 as u32;
    '__lbl_exit_with_success: {
        soc = __cds_get_context((((71 as i32)) as u32), ((b"hdd_set_delta_tsf\0".as_ptr()) as *const u8));
        if (!(((*(ptsf)).mac_id_valid) != 0)) {
            __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Not TSF auto report\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if (!(hdd_tsf_auto_report_enabled(adapter))) {
            __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"adapter %u tsf_auto_report disabled\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
            break '__lbl_exit_with_success;
        }
        delta_tsf = (((*(ptsf)).tsf_low).wrapping_sub((*(ptsf)).soc_timer_low));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %u tsf_low %u qtimer_low %u delta_tsf %u\0".as_ptr()) as *const u8), (*(ptsf)).vdev_id, (*(ptsf)).tsf_low, (*(ptsf)).soc_timer_low, delta_tsf);
        cdp_set_delta_tsf(((soc) as *mut cdp_soc_t), (*((*(adapter)).deflink)).vdev_id, delta_tsf);
    } // label: exit_with_success
    return (0 as u32);
    0 as u32
}

// source line 3148
unsafe extern "C" fn hdd_set_tsf_ul_delay_report(mut adapter: *mut hdd_adapter, mut ena: bool) -> i32 {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"hdd_set_tsf_ul_delay_report\0".as_ptr()) as *const u8));
    let mut status: u32 = cdp_set_tsf_ul_delay_report(((soc) as *mut cdp_soc_t), (*((*(adapter)).deflink)).vdev_id, ena);
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set tsf report uplink delay failed\0".as_ptr()) as *const u8), ((b"hdd_set_tsf_ul_delay_report\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((1 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 3165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_uplink_delay_len(mut adapter: *mut hdd_adapter) -> u32 {
    if (((*(adapter)).device_mode) != ((0 as u32))) {
        return (0 as u32);
    }
    return ((nla_total_size((((4u64)) as i32))) as u32);
}

// source line 3173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_add_uplink_delay(mut adapter: *mut hdd_adapter, mut skb: *mut sk_buff) -> u32 {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"hdd_add_uplink_delay\0".as_ptr()) as *const u8));
    let mut status: u32 = 0 as u32;
    let mut ul_delay: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut log_enabled: bool = ((0 as i32)) != 0;
    hdd_ctx = (*(adapter)).hdd_ctx;
    log_enabled = ul_jitter_log_enabled(hdd_ctx);
    if log_enabled {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Received hdd_add_uplink_delay\0".as_ptr()) as *const u8), ((b"hdd_add_uplink_delay\0".as_ptr()) as *const u8));
    }
    if (((((*(adapter)).device_mode) != ((0 as u32)))) && ((((*(adapter)).device_mode) != ((((2 as i32)) as u32))))) {
        return (0 as u32);
    }
    if hdd_tsf_auto_report_enabled(adapter) {
        status = cdp_get_uplink_delay(((soc) as *mut cdp_soc_t), (((*((*(adapter)).deflink)).vdev_id) as u32), (((&raw mut (ul_delay))) as *mut u32));
        if (((0 as u32)) != (status)) {
            ul_delay = (0 as u32);
        }
    } else {
        if log_enabled {
            qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: tsf report not enabled for delay\0".as_ptr()) as *const u8), ((b"hdd_add_uplink_delay\0".as_ptr()) as *const u8));
        }
        ul_delay = (0 as u32);
    }
    if (nla_put_u32(skb, (50 as i32), ul_delay)) != 0 {
        return (((16 as i32)) as u32);
    }
    if log_enabled {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: uplink_delay %d\0".as_ptr()) as *const u8), ((b"hdd_add_uplink_delay\0".as_ptr()) as *const u8), ul_delay);
    }
    return (0 as u32);
}

// source line 3393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_tsf_cb(mut pcb_cxt: *mut core::ffi::c_void, mut ptsf: *mut stsf) -> i32 {
    let mut hddctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut ret: i32 = 0 as i32;
    let mut tsf_sync_soc_time: u64 = 0 as u64;
    let mut capture_req_timer_status: u32 = 0 as u32;
    let mut capture_timer: *mut qdf_mc_timer_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mc_timer_s);
    let mut tsf: *mut hdd_vdev_tsf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_vdev_tsf);
    if (((!(!(pcb_cxt).is_null()))) || ((!(!(ptsf).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is not valid\0".as_ptr()) as *const u8), ((b"hdd_get_tsf_cb\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    hddctx = ((pcb_cxt) as *mut hdd_context);
    ret = __wlan_hdd_validate_context(hddctx, ((b"hdd_get_tsf_cb\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (ret)) {
        return ((22 as i32)).wrapping_neg();
    }
    link_info = hdd_get_link_info_by_vdev(hddctx, (*(ptsf)).vdev_id);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to find adapter\0".as_ptr()) as *const u8), ((b"hdd_get_tsf_cb\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    adapter = (*(link_info)).adapter;
    if (((0 as u32)) == (hdd_set_delta_tsf(adapter, ptsf))) {
        return (0 as i32);
    }
    if (!(hdd_tsf_is_initialized(adapter))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tsf is not init, ignore tsf event\0".as_ptr()) as *const u8), ((b"hdd_get_tsf_cb\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"tsf cb handle event, device_mode is %d\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
    wlan_hdd_tsf_reg_update_details(adapter, ptsf);
    tsf = (((&raw mut (*(adapter)).tsf)) as *mut hdd_vdev_tsf);
    capture_timer = (((&raw mut (*(tsf)).host_capture_req_timer)) as *mut qdf_mc_timer_s);
    capture_req_timer_status = qdf_mc_timer_get_current_state(capture_timer);
    if ((capture_req_timer_status) == ((((18 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: invalid timer status\0".as_ptr()) as *const u8), ((b"hdd_get_tsf_cb\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mc_timer_stop(capture_timer);
    (*(tsf)).cur_target_time = (((((((*(ptsf)).tsf_high) as u64)) << (((32 as i32)) as u32))) | ((((*(ptsf)).tsf_low) as u64)));
    (*(tsf)).cur_target_global_tsf_time = (((((((*(ptsf)).global_tsf_high) as u64)) << (((32 as i32)) as u32))) | ((((*(ptsf)).global_tsf_low) as u64)));
    tsf_sync_soc_time = (((((((*(ptsf)).soc_timer_high) as u64)) << (((32 as i32)) as u32))) | ((((*(ptsf)).soc_timer_low) as u64)));
    (*(tsf)).cur_tsf_sync_soc_time = ((hdd_convert_qtime_to_us(tsf_sync_soc_time)).wrapping_mul((((1000 as i64)) as u64)));
    qdf_event_set((((&raw mut (tsf_sync_get_completion_evt))) as *mut qdf_evt));
    hdd_update_tsf(adapter, (*(tsf)).cur_target_time);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev=%u, tsf_low=%u, tsf_high=%u ptsf->soc_timer_low=%u ptsf->soc_timer_high=%u\0".as_ptr()) as *const u8), (*(ptsf)).vdev_id, (*(ptsf)).tsf_low, (*(ptsf)).tsf_high, (*(ptsf)).soc_timer_low, (*(ptsf)).soc_timer_high);
    return (0 as i32);
}

// source line 3484
unsafe extern "C" fn __wlan_hdd_cfg80211_handle_tsf_cmd(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut tb_vendor: [*mut nlattr; 5] = core::mem::zeroed::<[*mut nlattr; 5]>();
    let mut tsf_op_resp: hdd_tsf_op_response = core::mem::zeroed::<hdd_tsf_op_response>();
    let mut attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut value: u32 = 0 as u32;
    let mut status: i32 = 0 as i32;
    let mut ret: u32 = 0 as u32;
    let mut reply_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut tsf_cmd: u32 = 0 as u32;
    let mut index: u32 = 0 as u32;
    let mut enable_auto_rpt: bool = false;
    let mut source: u32 = 0 as u32;
    let mut target_tsf: u64 = 0 as u64;
    '__lbl_end: {
        dev = (*(wdev)).netdev;
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        index = (((25 as i32)) as u32);
        source = (0 as u32);
        target_tsf = (0 as u64);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
        if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_handle_tsf_cmd\0".as_ptr()) as *const u8));
            return ((1 as i32)).wrapping_neg();
        }
        status = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_handle_tsf_cmd\0".as_ptr()) as *const u8));
        if (((0 as i32)) != (status)) {
            return ((22 as i32)).wrapping_neg();
        }
        if (wlan_cfg80211_nla_parse((((&raw mut (tb_vendor))) as *mut *mut nlattr), (4 as i32), ((data) as *const nlattr), data_len, (((&raw const (tsf_policy))) as *const nla_policy))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid TSF cmd\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_handle_tsf_cmd\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!((*((((&raw mut (tb_vendor))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid TSF cmd\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_handle_tsf_cmd\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        tsf_cmd = nla_get_u32((((*((((&raw mut (tb_vendor))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
        if ((((tsf_cmd) == ((((4 as i32)) as u32)))) || (((tsf_cmd) == ((((3 as i32)) as u32))))) {
            enable_auto_rpt = ((tsf_cmd) == ((((3 as i32)) as u32)));
            status = hdd_set_tsf_auto_report(adapter, enable_auto_rpt, source);
            if (status) != 0 {
                break '__lbl_end;
            }
            hdd_set_tsf_ul_delay_report(adapter, enable_auto_rpt);
            break '__lbl_end;
        }
        ret = qdf_event_reset((((&raw mut (tsf_sync_get_completion_evt))) as *mut qdf_evt));
        if (((0 as u32)) != (ret)) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: failed to reset tsf_sync_get_completion_evt\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_handle_tsf_cmd\0".as_ptr()) as *const u8));
        }
        if ((((tsf_cmd) == ((0 as u32)))) || (((tsf_cmd) == ((((2 as i32)) as u32))))) {
            hdd_capture_tsf(adapter, (((&raw mut (value))) as *mut u32), (1 as i32));
            match ((value) as i128) {
                0 => '__kf_sw_1: {
                    status = (0 as i32);
                    break '__kf_sw_1;
                },
                3 => '__kf_sw_1: {
                    status = ((114 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                1 | 7 => '__kf_sw_1: {
                    status = ((1 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    status = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                },
            }
        } else {
            if ((tsf_cmd) == ((((5 as i32)) as u32))) {
                attr = (*((((&raw mut (tb_vendor))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize));
                status = hdd_handle_tsf_dynamic_start(adapter, attr);
            } else {
                if ((tsf_cmd) == ((((6 as i32)) as u32))) {
                    status = hdd_handle_tsf_dynamic_stop(adapter);
                } else {
                    if ((tsf_cmd) == ((((7 as i32)) as u32))) {
                        status = wlan_hdd_ll_lt_sap_get_csa_timestamp((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev, (((&raw mut (target_tsf))) as *mut u64));
                        if ((status) != ((0 as i32))) {
                            break '__lbl_end;
                        }
                        reply_skb = cfg80211_vendor_event_alloc((*(hdd_ctx)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), (((24 as u64)) as i32), ((index) as i32), (3264 as u32));
                        if (hdd_wlan_nla_put_u64(reply_skb, (2 as i32), target_tsf)) != 0 {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_handle_tsf_cmd\0".as_ptr()) as *const u8));
                            kfree_skb(reply_skb);
                            status = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        status = cfg80211_vendor_cmd_reply(reply_skb);
                        return status;
                    } else {
                        status = (0 as i32);
                    }
                }
            }
        }
        if ((status) < ((0 as i32))) {
            break '__lbl_end;
        }
        if ((tsf_cmd) == ((((2 as i32)) as u32))) {
            ret = qdf_wait_single_event((((&raw mut (tsf_sync_get_completion_evt))) as *mut qdf_evt), (((2000 as i32)) as u32));
            if (((0 as u32)) != (ret)) {
                status = ((110 as i32)).wrapping_neg();
                break '__lbl_end;
            }
        }
        if ((((tsf_cmd) == ((((1 as i32)) as u32)))) || (((tsf_cmd) == ((((2 as i32)) as u32))))) {
            status = hdd_indicate_tsf(adapter, (((&raw mut (tsf_op_resp))) as *mut hdd_tsf_op_response));
            if ((status) != ((0 as i32))) {
                break '__lbl_end;
            }
            reply_skb = cfg80211_vendor_event_alloc((*(hdd_ctx)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), (((32 as u64)) as i32), ((index) as i32), (3264 as u32));
            if (!(!(reply_skb).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_handle_tsf_cmd\0".as_ptr()) as *const u8));
                status = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if (((hdd_wlan_nla_put_u64(reply_skb, (2 as i32), (tsf_op_resp).time)) != 0) || ((hdd_wlan_nla_put_u64(reply_skb, (3 as i32), (tsf_op_resp).soc_time)) != 0)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_handle_tsf_cmd\0".as_ptr()) as *const u8));
                kfree_skb(reply_skb);
                status = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            status = cfg80211_vendor_cmd_reply(reply_skb);
        }
    } // label: end
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: TSF operation %d status: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_handle_tsf_cmd\0".as_ptr()) as *const u8), tsf_cmd, status);
    return status;
    0 as i32
}

// source line 3646
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_handle_tsf_cmd(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_handle_tsf_cmd\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_handle_tsf_cmd(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_handle_tsf_cmd\0".as_ptr()) as *const u8));
    return errno;
}

// source line 3674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_tsf_init(mut hdd_ctx: *mut hdd_context) {
    let mut status: u32 = 0 as u32;
    '__lbl_fail: {
        if (!(!(hdd_ctx).is_null())) {
            return;
        }
        if ((qdf_atomic_inc_return((((&raw mut ((*(hdd_ctx)).tsf).tsf_ready_flag)) as *mut atomic_t))) > ((1 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TSF ready flag already set\0".as_ptr()) as *const u8), ((b"wlan_hdd_tsf_init\0".as_ptr()) as *const u8));
            return;
        }
        qdf_atomic_init((((&raw mut ((*(hdd_ctx)).tsf).cap_tsf_flag)) as *mut atomic_t));
        status = qdf_event_create((((&raw mut (tsf_sync_get_completion_evt))) as *mut qdf_evt));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to create tsf_sync_get_completion_evt\0".as_ptr()) as *const u8), ((b"wlan_hdd_tsf_init\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        status = hdd_tsf_set_gpio(hdd_ctx);
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"set tsf GPIO failed, status: %d\0".as_ptr()) as *const u8), status);
            break '__lbl_fail;
        }
        if ((wlan_hdd_tsf_plus_init(hdd_ctx)) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TSF plus init  failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_tsf_init\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if hdd_tsf_is_ptp_enabled(hdd_ctx) {
            wlan_hdd_phc_init(hdd_ctx);
        }
        return;
    } // label: fail
    qdf_atomic_set((((&raw mut ((*(hdd_ctx)).tsf).tsf_ready_flag)) as *mut atomic_t), (0 as i32));
}

// source line 3715
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_tsf_deinit(mut hdd_ctx: *mut hdd_context) {
    let mut status: u32 = 0 as u32;
    if (!(!(hdd_ctx).is_null())) {
        return;
    }
    status = qdf_event_destroy((((&raw mut (tsf_sync_get_completion_evt))) as *mut qdf_evt));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to destroy tsf_sync_get_completion_evt\0".as_ptr()) as *const u8), ((b"wlan_hdd_tsf_deinit\0".as_ptr()) as *const u8));
    }
    if (!((qdf_atomic_read((((&raw mut ((*(hdd_ctx)).tsf).tsf_ready_flag)) as *mut atomic_t))) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ready flag not set\0".as_ptr()) as *const u8), ((b"wlan_hdd_tsf_deinit\0".as_ptr()) as *const u8));
        return;
    }
    if hdd_tsf_is_ptp_enabled(hdd_ctx) {
        wlan_hdd_phc_deinit(hdd_ctx);
    }
    wlan_hdd_tsf_plus_deinit(hdd_ctx);
    qdf_atomic_set((((&raw mut ((*(hdd_ctx)).tsf).tsf_ready_flag)) as *mut atomic_t), (0 as i32));
    qdf_atomic_set((((&raw mut ((*(hdd_ctx)).tsf).cap_tsf_flag)) as *mut atomic_t), (0 as i32));
}

