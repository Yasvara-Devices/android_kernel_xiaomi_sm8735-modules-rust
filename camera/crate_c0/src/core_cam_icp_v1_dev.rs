// ===========================================================================
// LAYER 1: Module Core Logic — cam_icp_v1_dev
// Source: qcom/opensource/camera-kernel/drivers/cam_icp/icp_hw/icp_proc/icp_v1_hw/cam_icp_v1_dev.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t82_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut max_icp_v1_hw_idx: i32 = ((1 as i32)).wrapping_neg();
    pub static cam_icp_v1_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_icp_v1_component_bind);
__init.unbind = Some(cam_icp_v1_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cam_icp_v1_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 99u8;
__init[0].compatible[6] = 97u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 105u8;
__init[0].compatible[10] = 99u8;
__init[0].compatible[11] = 112u8;
__init[0].compatible[12] = 95u8;
__init[0].compatible[13] = 118u8;
__init[0].compatible[14] = 49u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_icp_v1_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_icp_v1_probe);
__init.remove = Some(cam_icp_v1_remove);
__init.driver.name = ((b"cam-icp_v1\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_icp_v1_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::max_icp_v1_hw_idx;
use __globals::cam_icp_v1_component_ops;
use __globals::cam_icp_v1_dt_match;
pub use __globals::cam_icp_v1_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_camera__of__cam_icp_v1_dt_match\n.set __mod_device_table__kmod_camera__of__cam_icp_v1_dt_match, cam_icp_v1_dt_match\n.type __mod_device_table__kmod_camera__of__cam_icp_v1_dt_match, %object\n.size __mod_device_table__kmod_camera__of__cam_icp_v1_dt_match, 400");

// source line 27
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v1_get_device_num() -> u32 {
    return ((((max_icp_v1_hw_idx).wrapping_add((1 as i32)))) as u32);
}

// source line 32
unsafe extern "C" fn cam_icp_v1_cpas_cb(mut client_handle: u32, mut userdata: *mut core::ffi::c_void, mut irq_data: *mut cam_cpas_irq_data) -> bool {
    let mut error_handled: bool = ((0 as i32)) != 0;
    if (!(!(irq_data).is_null())) {
        return error_handled;
    }
    match (((*(irq_data)).irq_type) as i128) {
        13 => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_icp_v1_cpas_cb\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (8 as i32), (1 as i32), ((b"cam_icp_v1_cpas_cb\0".as_ptr()) as *const u8), (49 as i32), ((b"IPE/BPS UBWC Decode error type=%d status=%x thr_err=%d, fcl_err=%d, len_md_err=%d, format_err=%d\0".as_ptr()) as *const u8), (*(irq_data)).irq_type, ((((*(irq_data)).u).dec_err).decerr_status).value, ((__anon_rec_85402bf7ec62::__bf_get_thr_err((((&raw mut (((*(irq_data)).u).dec_err).decerr_status)) as *const __anon_rec_85402bf7ec62))) as i32), ((__anon_rec_85402bf7ec62::__bf_get_fcl_err((((&raw mut (((*(irq_data)).u).dec_err).decerr_status)) as *const __anon_rec_85402bf7ec62))) as i32), ((__anon_rec_85402bf7ec62::__bf_get_len_md_err((((&raw mut (((*(irq_data)).u).dec_err).decerr_status)) as *const __anon_rec_85402bf7ec62))) as i32), ((__anon_rec_85402bf7ec62::__bf_get_format_err((((&raw mut (((*(irq_data)).u).dec_err).decerr_status)) as *const __anon_rec_85402bf7ec62))) as i32));
 };
 };
            error_handled = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_icp_v1_cpas_cb\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (8 as i32), (1 as i32), ((b"cam_icp_v1_cpas_cb\0".as_ptr()) as *const u8), (56 as i32), ((b"IPE/BPS UBWC Encode error type=%d status=%x\0".as_ptr()) as *const u8), (*(irq_data)).irq_type, ((((*(irq_data)).u).enc_err).encerr_status).value);
 };
 };
            error_handled = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return error_handled;
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v1_register_cpas(mut soc_info: *mut cam_hw_soc_info, mut core_info: *mut cam_icp_v1_device_core_info, mut hw_idx: u32) -> i32 {
    let mut cpas_register_params: cam_cpas_register_params = core::mem::zeroed::<cam_cpas_register_params>();
    let mut rc: i32 = 0 as i32;
    (cpas_register_params).dev = (((&raw mut (*((*(soc_info)).pdev)).dev)) as *mut device);
    memcpy((((((&raw mut (cpas_register_params).identifier)) as *mut u8)) as *mut core::ffi::c_void), ((b"icp\0".as_ptr()) as *const core::ffi::c_void), (4u64));
    (cpas_register_params).cam_cpas_client_cb = Some(cam_icp_v1_cpas_cb);
    (cpas_register_params).cell_index = hw_idx;
    (cpas_register_params).userdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    rc = cam_cpas_register_client((((&raw mut (cpas_register_params))) as *mut cam_cpas_register_params));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_register_cpas\0".as_ptr()) as *const u8), (80 as i32), ((b"failed: %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    (*(core_info)).cpas_handle = (cpas_register_params).client_handle;
    return rc;
}

// source line 88
#[inline(always)]
unsafe extern "C" fn cam_icp_v1_soc_info_deinit(mut soc_info: *mut cam_hw_soc_info) {
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(soc_info)).soc_private) as *const core::ffi::c_void)); } } else { { kvfree((((*(soc_info)).soc_private) as *const core::ffi::c_void)); } });
}

// source line 93
unsafe extern "C" fn cam_icp_v1_soc_info_init(mut soc_info: *mut cam_hw_soc_info, mut pdev: *mut platform_device) -> i32 {
    let mut icp_soc_info: *mut cam_icp_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_soc_info);
    icp_soc_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((88u64), (3264 as u32), ((b"cam_icp_v1_soc_info_init\0".as_ptr()) as *const u8), (98 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((88u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((88u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_icp_soc_info);
    if (!(!(icp_soc_info).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(soc_info)).pdev = pdev;
    (*(soc_info)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
    (*(soc_info)).dev_name = (*(pdev)).name;
    (*(soc_info)).soc_private = ((icp_soc_info) as *mut core::ffi::c_void);
    (*(icp_soc_info)).dev_type = (0 as u32);
    return (0 as i32);
}

// source line 112
unsafe extern "C" fn cam_icp_v1_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut icp_v1_dev: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut icp_v1_dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut match_dev: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut core_info: *mut cam_icp_v1_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v1_device_core_info);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_icp_v1_dev_alloc_failure: {
        '__lbl_core_info_alloc_failure: {
            '__lbl_match_err: {
                '__lbl_init_soc_failure: {
                    '__lbl_cpas_reg_failed: {
                        rc = (0 as i32);
                        icp_v1_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
                        icp_v1_dev_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
                        match_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
                        core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v1_device_core_info);
                        pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                        microsec = (0 as i64);
                        ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                        icp_v1_dev_intf = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((120u64), (3264 as u32), ((b"cam_icp_v1_component_bind\0".as_ptr()) as *const u8), (125 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_hw_intf);
                        if (!(!(icp_v1_dev_intf).is_null())) {
                            return ((12 as i32)).wrapping_neg();
                        }
                        of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (*(icp_v1_dev_intf)).hw_idx)) as *mut u32));
                        icp_v1_dev = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((3408u64), (3264 as u32), ((b"cam_icp_v1_component_bind\0".as_ptr()) as *const u8), (132 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_hw_info);
                        if (!(!(icp_v1_dev).is_null())) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_icp_v1_dev_alloc_failure;
                        }
                        (*(icp_v1_dev_intf)).hw_priv = ((icp_v1_dev) as *mut core::ffi::c_void);
                        ((*(icp_v1_dev_intf)).hw_ops).init = Some(cam_icp_v1_init_hw);
                        ((*(icp_v1_dev_intf)).hw_ops).deinit = Some(cam_icp_v1_deinit_hw);
                        ((*(icp_v1_dev_intf)).hw_ops).process_cmd = Some(cam_icp_v1_process_cmd);
                        (*(icp_v1_dev_intf)).hw_type = (0 as u32);
                        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_v1_component_bind\0".as_ptr()) as *const u8), (146 as i32), ((b"type %d index %d\0".as_ptr()) as *const u8), (*(icp_v1_dev_intf)).hw_type, (*(icp_v1_dev_intf)).hw_idx);
 };
}
 };
                        platform_set_drvdata(pdev, ((icp_v1_dev_intf) as *mut core::ffi::c_void));
                        core_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((72u64), (3264 as u32), ((b"cam_icp_v1_component_bind\0".as_ptr()) as *const u8), (151 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((72u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((72u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } })) as *mut cam_icp_v1_device_core_info);
                        if (!(!(core_info).is_null())) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_core_info_alloc_failure;
                        }
                        (*(icp_v1_dev)).core_info = ((core_info) as *mut core::ffi::c_void);
                        match_dev = of_match_device((*(((*(pdev)).dev).driver)).of_match_table, (((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device));
                        if (!(!(match_dev).is_null())) {
                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_component_bind\0".as_ptr()) as *const u8), (161 as i32), ((b"No icp_v1 hardware info\0".as_ptr()) as *const u8));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_match_err;
                        }
                        rc = cam_icp_v1_soc_info_init((((&raw mut (*(icp_v1_dev)).soc_info)) as *mut cam_hw_soc_info), pdev);
                        if (rc) != 0 {
                            break '__lbl_init_soc_failure;
                        }
                        rc = cam_icp_soc_resources_init((((&raw mut (*(icp_v1_dev)).soc_info)) as *mut cam_hw_soc_info), Some(cam_icp_v1_irq), ((icp_v1_dev) as *mut core::ffi::c_void));
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_component_bind\0".as_ptr()) as *const u8), (173 as i32), ((b"failed to init_soc\0".as_ptr()) as *const u8));
 };
                            break '__lbl_init_soc_failure;
                        }
                        rc = cam_icp_v1_register_cpas((((&raw mut (*(icp_v1_dev)).soc_info)) as *mut cam_hw_soc_info), core_info, (*(icp_v1_dev_intf)).hw_idx);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_component_bind\0".as_ptr()) as *const u8), (180 as i32), ((b"icp_v1 cpas registration failed\0".as_ptr()) as *const u8));
 };
                            break '__lbl_cpas_reg_failed;
                        }
                        (*(core_info)).hfi_handle = (2 as i32);
                        (*(icp_v1_dev)).hw_state = (0 as u32);
                        {
                            __mutex_init((((&raw mut (*(icp_v1_dev)).hw_mutex)) as *mut mutex), ((b"&icp_v1_dev->hw_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                        }
                        {
                            spinlock_check((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock));
                            (*((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                        }
                        init_completion((((&raw mut (*(icp_v1_dev)).hw_complete)) as *mut completion));
                        if (((((*(icp_v1_dev_intf)).hw_idx) as i32)) > (max_icp_v1_hw_idx)) {
                            max_icp_v1_hw_idx = (((*(icp_v1_dev_intf)).hw_idx) as i32);
                        }
                        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_v1_component_bind\0".as_ptr()) as *const u8), (193 as i32), ((b"ICP_V1:%u component bound successfully\0".as_ptr()) as *const u8), (*(icp_v1_dev_intf)).hw_idx);
 };
}
 };
                        ktime_get_real_ts64((((&raw mut (ts_end))) as *mut timespec64));
                        { microsec = (0 as i64);
if (((ts_end).tv_nsec) >= ((ts_start).tv_nsec)) {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_sub((ts_start).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts_start).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
                        cam_record_bind_latency((*(pdev)).name, ((microsec) as u64));
                        return (0 as i32);
                    } // label: cpas_reg_failed
                    cam_icp_soc_resources_deinit((((&raw mut (*(icp_v1_dev)).soc_info)) as *mut cam_hw_soc_info));
                } // label: init_soc_failure
                cam_icp_v1_soc_info_deinit((((&raw mut (*(icp_v1_dev)).soc_info)) as *mut cam_hw_soc_info));
            } // label: match_err
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((core_info) as *const core::ffi::c_void)); } } else { { kvfree(((core_info) as *const core::ffi::c_void)); } });
        } // label: core_info_alloc_failure
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((icp_v1_dev) as *const core::ffi::c_void)); } } else { { kvfree(((icp_v1_dev) as *const core::ffi::c_void)); } });
    } // label: icp_v1_dev_alloc_failure
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((icp_v1_dev_intf) as *const core::ffi::c_void)); } } else { { kvfree(((icp_v1_dev_intf) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 214
unsafe extern "C" fn cam_icp_v1_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut icp_v1_dev: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut icp_v1_dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut core_info: *mut cam_icp_v1_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v1_device_core_info);
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    icp_v1_dev_intf = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut cam_hw_intf);
    if (!(!(icp_v1_dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_component_unbind\0".as_ptr()) as *const u8), (225 as i32), ((b"Error No data in pdev\0".as_ptr()) as *const u8));
 };
        return;
    }
    icp_v1_dev = (((*(icp_v1_dev_intf)).hw_priv) as *mut cam_hw_info);
    core_info = (((*(icp_v1_dev)).core_info) as *mut cam_icp_v1_device_core_info);
    cam_cpas_unregister_client((*(core_info)).cpas_handle);
    cam_icp_soc_resources_deinit((((&raw mut (*(icp_v1_dev)).soc_info)) as *mut cam_hw_soc_info));
    cam_icp_v1_soc_info_deinit((((&raw mut (*(icp_v1_dev)).soc_info)) as *mut cam_hw_soc_info));
    max_icp_v1_hw_idx = ((1 as i32)).wrapping_neg();
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(icp_v1_dev)).core_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(icp_v1_dev)).core_info) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((icp_v1_dev) as *const core::ffi::c_void)); } } else { { kvfree(((icp_v1_dev) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((icp_v1_dev_intf) as *const core::ffi::c_void)); } } else { { kvfree(((icp_v1_dev_intf) as *const core::ffi::c_void)); } });
}

// source line 248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v1_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_v1_probe\0".as_ptr()) as *const u8), (252 as i32), ((b"Adding ICP_V1 component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_icp_v1_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_probe\0".as_ptr()) as *const u8), (255 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 260
unsafe extern "C" fn cam_icp_v1_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_icp_v1_component_ops))) as *const component_ops));
}

// source line 282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v1_init_module() -> i32 {
    return __platform_driver_register((((&raw mut (cam_icp_v1_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v1_exit_module() {
    platform_driver_unregister((((&raw mut (cam_icp_v1_driver))) as *mut platform_driver));
}

