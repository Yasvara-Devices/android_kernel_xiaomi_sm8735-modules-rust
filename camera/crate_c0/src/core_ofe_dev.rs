// ===========================================================================
// LAYER 1: Module Core Logic — ofe_dev
// Source: qcom/opensource/camera-kernel/drivers/cam_icp/icp_hw/ofe_hw/ofe_dev.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t92_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut cam_ofe_hw_list: [cam_icp_hw_intf_data; 1] = [unsafe { core::mem::zeroed() }; 1];
    pub static mut cam_ofe_hw_info: cam_ofe_device_hw_info = unsafe { { let mut __init: cam_ofe_device_hw_info = core::mem::zeroed();
__init.hw_idx = (0 as u32);
__init.pwr_ctrl = (((256 as i32)) as u32);
__init.pwr_status = (((252 as i32)) as u32);
__init } };
    pub static cam_ofe_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_ofe_component_bind);
__init.unbind = Some(cam_ofe_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cam_ofe_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 99u8;
__init[0].compatible[6] = 97u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 111u8;
__init[0].compatible[10] = 102u8;
__init[0].compatible[11] = 101u8;
__init[0].data = (((((&raw mut (cam_ofe_hw_info))) as *mut cam_ofe_device_hw_info)) as *const core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_ofe_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_ofe_probe);
__init.remove = Some(cam_ofe_remove);
__init.driver.name = ((b"cam-ofe\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_ofe_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::cam_ofe_hw_list;
use __globals::cam_ofe_hw_info;
use __globals::cam_ofe_component_ops;
use __globals::cam_ofe_dt_match;
pub use __globals::cam_ofe_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_camera__of__cam_ofe_dt_match\n.set __mod_device_table__kmod_camera__of__cam_ofe_dt_match, cam_ofe_dt_match\n.type __mod_device_table__kmod_camera__of__cam_ofe_dt_match, %object\n.size __mod_device_table__kmod_camera__of__cam_ofe_dt_match, 400");

// source line 33
unsafe extern "C" fn cam_ofe_cpas_cb(mut client_handle: u32, mut userdata: *mut core::ffi::c_void, mut irq_data: *mut cam_cpas_irq_data) -> bool {
    let mut error_handled: bool = ((0 as i32)) != 0;
    if (!(!(irq_data).is_null())) {
        return error_handled;
    }
    match (((*(irq_data)).irq_type) as i128) {
        15 => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ofe_cpas_cb\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (8 as i32), (1 as i32), ((b"cam_ofe_cpas_cb\0".as_ptr()) as *const u8), (50 as i32), ((b"OFE Write UBWC Decode error type=%d status=%x thr_err=%d, fcl_err=%d, len_md_err=%d, format_err=%d\0".as_ptr()) as *const u8), (*(irq_data)).irq_type, ((((*(irq_data)).u).dec_err).decerr_status).value, ((__anon_rec_85402bf7ec62::__bf_get_thr_err((((&raw mut (((*(irq_data)).u).dec_err).decerr_status)) as *const __anon_rec_85402bf7ec62))) as i32), ((__anon_rec_85402bf7ec62::__bf_get_fcl_err((((&raw mut (((*(irq_data)).u).dec_err).decerr_status)) as *const __anon_rec_85402bf7ec62))) as i32), ((__anon_rec_85402bf7ec62::__bf_get_len_md_err((((&raw mut (((*(irq_data)).u).dec_err).decerr_status)) as *const __anon_rec_85402bf7ec62))) as i32), ((__anon_rec_85402bf7ec62::__bf_get_format_err((((&raw mut (((*(irq_data)).u).dec_err).decerr_status)) as *const __anon_rec_85402bf7ec62))) as i32));
 };
 };
            error_handled = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ofe_cpas_cb\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (8 as i32), (1 as i32), ((b"cam_ofe_cpas_cb\0".as_ptr()) as *const u8), (61 as i32), ((b"OFE Read UBWC Decode error type=%d status=%x thr_err=%d, fcl_err=%d, len_md_err=%d, format_err=%d\0".as_ptr()) as *const u8), (*(irq_data)).irq_type, ((((*(irq_data)).u).dec_err).decerr_status).value, ((__anon_rec_85402bf7ec62::__bf_get_thr_err((((&raw mut (((*(irq_data)).u).dec_err).decerr_status)) as *const __anon_rec_85402bf7ec62))) as i32), ((__anon_rec_85402bf7ec62::__bf_get_fcl_err((((&raw mut (((*(irq_data)).u).dec_err).decerr_status)) as *const __anon_rec_85402bf7ec62))) as i32), ((__anon_rec_85402bf7ec62::__bf_get_len_md_err((((&raw mut (((*(irq_data)).u).dec_err).decerr_status)) as *const __anon_rec_85402bf7ec62))) as i32), ((__anon_rec_85402bf7ec62::__bf_get_format_err((((&raw mut (((*(irq_data)).u).dec_err).decerr_status)) as *const __anon_rec_85402bf7ec62))) as i32));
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

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ofe_register_cpas(mut soc_info: *mut cam_hw_soc_info, mut core_info: *mut cam_ofe_device_core_info, mut hw_idx: u32) -> i32 {
    let mut cpas_register_params: cam_cpas_register_params = core::mem::zeroed::<cam_cpas_register_params>();
    let mut rc: i32 = 0 as i32;
    (cpas_register_params).dev = (((&raw mut (*((*(soc_info)).pdev)).dev)) as *mut device);
    memcpy((((((&raw mut (cpas_register_params).identifier)) as *mut u8)) as *mut core::ffi::c_void), ((b"ofe\0".as_ptr()) as *const core::ffi::c_void), (4u64));
    (cpas_register_params).cam_cpas_client_cb = Some(cam_ofe_cpas_cb);
    (cpas_register_params).cell_index = hw_idx;
    (cpas_register_params).userdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    rc = cam_cpas_register_client((((&raw mut (cpas_register_params))) as *mut cam_cpas_register_params));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ofe_register_cpas\0".as_ptr()) as *const u8), (85 as i32), ((b"failed: %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    (*(core_info)).cpas_handle = (cpas_register_params).client_handle;
    return rc;
}

// source line 93
unsafe extern "C" fn cam_ofe_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ofe_dev: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut ofe_dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut match_dev: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut core_info: *mut cam_ofe_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ofe_device_core_info);
    let mut hw_info: *mut cam_ofe_device_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ofe_device_hw_info);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut hw_idx: u32 = 0 as u32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut ofe_soc_priv: *mut cam_ofe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ofe_soc_private);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_free_dev_intf: {
        '__lbl_free_dev: {
            '__lbl_free_core_info: {
                '__lbl_free_soc_resources: {
                    ofe_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
                    ofe_dev_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
                    match_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
                    core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ofe_device_core_info);
                    hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ofe_device_hw_info);
                    rc = (0 as i32);
                    pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                    microsec = (0 as i64);
                    ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                    ofe_dev_intf = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((120u64), (3264 as u32), ((b"cam_ofe_component_bind\0".as_ptr()) as *const u8), (109 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_hw_intf);
                    if (!(!(ofe_dev_intf).is_null())) {
                        return ((12 as i32)).wrapping_neg();
                    }
                    of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (hw_idx))) as *mut u32));
                    (*(ofe_dev_intf)).hw_idx = hw_idx;
                    ofe_dev = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((3408u64), (3264 as u32), ((b"cam_ofe_component_bind\0".as_ptr()) as *const u8), (117 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_hw_info);
                    if (!(!(ofe_dev).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_dev_intf;
                    }
                    ((*(ofe_dev)).soc_info).pdev = pdev;
                    ((*(ofe_dev)).soc_info).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                    ((*(ofe_dev)).soc_info).dev_name = (*(pdev)).name;
                    (*(ofe_dev_intf)).hw_priv = ((ofe_dev) as *mut core::ffi::c_void);
                    ((*(ofe_dev_intf)).hw_ops).init = Some(cam_ofe_init_hw);
                    ((*(ofe_dev_intf)).hw_ops).deinit = Some(cam_ofe_deinit_hw);
                    ((*(ofe_dev_intf)).hw_ops).process_cmd = Some(cam_ofe_process_cmd);
                    (*(ofe_dev_intf)).hw_type = (((4 as i32)) as u32);
                    platform_set_drvdata(pdev, (((((((((&raw mut (cam_ofe_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset((hw_idx) as isize))) as *mut cam_icp_hw_intf_data)) as *mut core::ffi::c_void));
                    (*(ofe_dev)).core_info = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((24u64), (3264 as u32), ((b"cam_ofe_component_bind\0".as_ptr()) as *const u8), (132 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } });
                    if (!(!((*(ofe_dev)).core_info).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_dev;
                    }
                    core_info = (((*(ofe_dev)).core_info) as *mut cam_ofe_device_core_info);
                    match_dev = of_match_device((*(((*(pdev)).dev).driver)).of_match_table, (((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device));
                    if (!(!(match_dev).is_null())) {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ofe_component_bind\0".as_ptr()) as *const u8), (141 as i32), ((b"No ofe hardware info\0".as_ptr()) as *const u8));
 };
                        break '__lbl_free_core_info;
                    }
                    hw_info = (((*(match_dev)).data) as *mut cam_ofe_device_hw_info);
                    (*(core_info)).ofe_hw_info = hw_info;
                    rc = cam_ofe_init_soc_resources((((&raw mut (*(ofe_dev)).soc_info)) as *mut cam_hw_soc_info), Some(cam_ofe_irq), ((ofe_dev) as *mut core::ffi::c_void));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ofe_component_bind\0".as_ptr()) as *const u8), (150 as i32), ((b"failed to init_soc\0".as_ptr()) as *const u8));
 };
                        break '__lbl_free_core_info;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_ofe_component_bind\0".as_ptr()) as *const u8), (154 as i32), ((b"soc info : %pK\0".as_ptr()) as *const u8), (((((&raw mut (*(ofe_dev)).soc_info)) as *mut cam_hw_soc_info)) as *mut core::ffi::c_void));
 };
}
 };
                    rc = cam_ofe_register_cpas((((&raw mut (*(ofe_dev)).soc_info)) as *mut cam_hw_soc_info), core_info, (*(ofe_dev_intf)).hw_idx);
                    if (rc) != 0 {
                        break '__lbl_free_soc_resources;
                    }
                    (*(ofe_dev)).hw_state = (0 as u32);
                    ofe_soc_priv = ((((*(ofe_dev)).soc_info).soc_private) as *mut cam_ofe_soc_private);
                    ((*((((&raw mut (cam_ofe_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset((hw_idx) as isize))).pid = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(ofe_soc_priv)).num_pid) as u64)).wrapping_mul((4u64))), (3264 as u32), ((b"cam_ofe_component_bind\0".as_ptr()) as *const u8), (164 as i32)) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = __kvmalloc_node_noprof((((((*(ofe_soc_priv)).num_pid) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__5 = __kvmalloc_node_noprof((((((*(ofe_soc_priv)).num_pid) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__5 } } }) } else { { { let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__7 = _kvmalloc_array_node_noprof((((*(ofe_soc_priv)).num_pid) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__7 = _kvmalloc_array_node_noprof((((*(ofe_soc_priv)).num_pid) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__7 } } })) as *mut u32);
                    if (!(!(((*((((&raw mut (cam_ofe_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset((hw_idx) as isize))).pid).is_null())) {
                        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ofe_component_bind\0".as_ptr()) as *const u8), (166 as i32), ((b"Failed at allocating memory for ofe hw list\0".as_ptr()) as *const u8));
 };
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_soc_resources;
                    }
                    ((*((((&raw mut (cam_ofe_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset((hw_idx) as isize))).hw_intf = ofe_dev_intf;
                    ((*((((&raw mut (cam_ofe_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset((hw_idx) as isize))).num_pid = (*(ofe_soc_priv)).num_pid;
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(ofe_soc_priv)).num_pid))) { break '__kf_loop_1; }
                            (*(((*((((&raw mut (cam_ofe_hw_list))) as *mut cam_icp_hw_intf_data)).wrapping_offset((hw_idx) as isize))).pid).wrapping_offset((i) as isize)) = (*((*(ofe_soc_priv)).pid).wrapping_offset((i) as isize));
                        }
                    }
                    {
                        __mutex_init((((&raw mut (*(ofe_dev)).hw_mutex)) as *mut mutex), ((b"&ofe_dev->hw_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                    }
                    {
                        spinlock_check((((&raw mut (*(ofe_dev)).hw_lock)) as *mut spinlock));
                        (*((((&raw mut (*(ofe_dev)).hw_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                    }
                    init_completion((((&raw mut (*(ofe_dev)).hw_complete)) as *mut completion));
                    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_ofe_component_bind\0".as_ptr()) as *const u8), (180 as i32), ((b"OFE:%d component bound successfully\0".as_ptr()) as *const u8), (*(ofe_dev_intf)).hw_idx);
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
                    return rc;
                } // label: free_soc_resources
                cam_ofe_deinit_soc_resources((((&raw mut (*(ofe_dev)).soc_info)) as *mut cam_hw_soc_info));
            } // label: free_core_info
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ofe_dev)).core_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(ofe_dev)).core_info) as *const core::ffi::c_void)); } });
        } // label: free_dev
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ofe_dev) as *const core::ffi::c_void)); } } else { { kvfree(((ofe_dev) as *const core::ffi::c_void)); } });
    } // label: free_dev_intf
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ofe_dev_intf) as *const core::ffi::c_void)); } } else { { kvfree(((ofe_dev_intf) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 198
unsafe extern "C" fn cam_ofe_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut ofe_dev: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut ofe_dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut core_info: *mut cam_ofe_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ofe_device_core_info);
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut ofe_intf_data: *mut cam_icp_hw_intf_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_hw_intf_data);
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_ofe_component_unbind\0".as_ptr()) as *const u8), (207 as i32), ((b"Unbinding component: %s\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
}
 };
    ofe_intf_data = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut cam_icp_hw_intf_data);
    if (!(!(ofe_intf_data).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ofe_component_unbind\0".as_ptr()) as *const u8), (210 as i32), ((b"Error No data in pdev\0".as_ptr()) as *const u8));
 };
        return;
    }
    ofe_dev_intf = (*(ofe_intf_data)).hw_intf;
    if (!(!(ofe_dev_intf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ofe_component_unbind\0".as_ptr()) as *const u8), (216 as i32), ((b"Error No OFE dev interface\0".as_ptr()) as *const u8));
 };
        return;
    }
    ofe_dev = (((*(ofe_dev_intf)).hw_priv) as *mut cam_hw_info);
    core_info = (((*(ofe_dev)).core_info) as *mut cam_ofe_device_core_info);
    cam_cpas_unregister_client((*(core_info)).cpas_handle);
    if !((*(ofe_intf_data)).pid).is_null() {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ofe_intf_data)).pid) as *const core::ffi::c_void)); } } else { { kvfree((((*(ofe_intf_data)).pid) as *const core::ffi::c_void)); } });
    }
    cam_ofe_deinit_soc_resources((((&raw mut (*(ofe_dev)).soc_info)) as *mut cam_hw_soc_info));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(ofe_dev)).core_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(ofe_dev)).core_info) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ofe_dev) as *const core::ffi::c_void)); } } else { { kvfree(((ofe_dev) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((ofe_dev_intf) as *const core::ffi::c_void)); } } else { { kvfree(((ofe_dev_intf) as *const core::ffi::c_void)); } });
}

// source line 236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ofe_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_ofe_probe\0".as_ptr()) as *const u8), (240 as i32), ((b"Adding OFE component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_ofe_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_ofe_probe\0".as_ptr()) as *const u8), (243 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 248
unsafe extern "C" fn cam_ofe_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_ofe_component_ops))) as *const component_ops));
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ofe_init_module() -> i32 {
    return __platform_driver_register((((&raw mut (cam_ofe_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ofe_exit_module() {
    platform_driver_unregister((((&raw mut (cam_ofe_driver))) as *mut platform_driver));
}

