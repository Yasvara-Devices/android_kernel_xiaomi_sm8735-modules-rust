// ===========================================================================
// LAYER 1: Module Core Logic — cam_actuator_dev
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_actuator/cam_actuator_dev.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t107_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut g_i3c_actuator_data: [cam_i3c_actuator_data; 16] = [unsafe { core::mem::zeroed() }; 16];
    pub static mut cam_actuator_subdev_core_ops: v4l2_subdev_core_ops = unsafe { { let mut __init: v4l2_subdev_core_ops = core::mem::zeroed();
__init.ioctl = Some(cam_actuator_subdev_ioctl);
__init } };
    pub static mut cam_actuator_subdev_ops: v4l2_subdev_ops = unsafe { { let mut __init: v4l2_subdev_ops = core::mem::zeroed();
__init.core = (((((&raw mut (cam_actuator_subdev_core_ops))) as *mut v4l2_subdev_core_ops)) as *const v4l2_subdev_core_ops);
__init } };
    pub static cam_actuator_internal_ops: v4l2_subdev_internal_ops = unsafe { { let mut __init: v4l2_subdev_internal_ops = core::mem::zeroed();
__init.close = Some(cam_actuator_subdev_close);
__init } };
    pub static cam_actuator_i2c_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_actuator_i2c_component_bind);
__init.unbind = Some(cam_actuator_i2c_component_unbind);
__init } };
    pub static cam_actuator_platform_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_actuator_platform_component_bind);
__init.unbind = Some(cam_actuator_platform_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cam_actuator_driver_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 97u8;
__init[0].compatible[6] = 99u8;
__init[0].compatible[7] = 116u8;
__init[0].compatible[8] = 117u8;
__init[0].compatible[9] = 97u8;
__init[0].compatible[10] = 116u8;
__init[0].compatible[11] = 111u8;
__init[0].compatible[12] = 114u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_actuator_platform_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_actuator_driver_platform_probe);
__init.driver.name = ((b"qcom,actuator\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_actuator_driver_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.remove = Some(cam_actuator_platform_remove);
__init } };
    pub static i2c_id: [i2c_device_id; 2] = unsafe { { let mut __init: [i2c_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 99u8;
__init[0].name[1] = 97u8;
__init[0].name[2] = 109u8;
__init[0].name[3] = 45u8;
__init[0].name[4] = 105u8;
__init[0].name[5] = 50u8;
__init[0].name[6] = 99u8;
__init[0].name[7] = 45u8;
__init[0].name[8] = 97u8;
__init[0].name[9] = 99u8;
__init[0].name[10] = 116u8;
__init[0].name[11] = 117u8;
__init[0].name[12] = 97u8;
__init[0].name[13] = 116u8;
__init[0].name[14] = 111u8;
__init[0].name[15] = 114u8;
__init[0].driver_data = (0 as u64);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cam_actuator_i2c_driver_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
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
__init[0].compatible[10] = 50u8;
__init[0].compatible[11] = 99u8;
__init[0].compatible[12] = 45u8;
__init[0].compatible[13] = 97u8;
__init[0].compatible[14] = 99u8;
__init[0].compatible[15] = 116u8;
__init[0].compatible[16] = 117u8;
__init[0].compatible[17] = 97u8;
__init[0].compatible[18] = 116u8;
__init[0].compatible[19] = 111u8;
__init[0].compatible[20] = 114u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_actuator_i2c_driver: i2c_driver = unsafe { { let mut __init: i2c_driver = core::mem::zeroed();
__init.id_table = (((&raw const (i2c_id))) as *const i2c_device_id);
__init.probe = Some(cam_actuator_driver_i2c_probe);
__init.remove = Some(cam_actuator_driver_i2c_remove);
__init.driver.of_match_table = (((&raw const (cam_actuator_i2c_driver_dt_match))) as *const of_device_id);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.name = ((b"cam-i2c-actuator\0".as_ptr()) as *const u8);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
    pub static mut actuator_i3c_id: [i3c_device_id; 33] = [unsafe { core::mem::zeroed() }; 33];
    pub static mut cam_actuator_i3c_driver: i3c_driver = unsafe { { let mut __init: i3c_driver = core::mem::zeroed();
__init.id_table = (((((&raw mut (actuator_i3c_id))) as *mut i3c_device_id)) as *const i3c_device_id);
__init.probe = Some(cam_actuator_i3c_driver_probe);
__init.remove = Some(cam_i3c_driver_remove);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.name = ((b"i3c_camera_actuator\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (cam_actuator_driver_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::g_i3c_actuator_data;
use __globals::cam_actuator_subdev_core_ops;
use __globals::cam_actuator_subdev_ops;
use __globals::cam_actuator_internal_ops;
use __globals::cam_actuator_i2c_component_ops;
use __globals::cam_actuator_platform_component_ops;
use __globals::cam_actuator_driver_dt_match;
pub use __globals::cam_actuator_platform_driver;
use __globals::i2c_id;
use __globals::cam_actuator_i2c_driver_dt_match;
pub use __globals::cam_actuator_i2c_driver;
use __globals::actuator_i3c_id;
use __globals::cam_actuator_i3c_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_camera__of__cam_actuator_driver_dt_match\n.set __mod_device_table__kmod_camera__of__cam_actuator_driver_dt_match, cam_actuator_driver_dt_match\n.type __mod_device_table__kmod_camera__of__cam_actuator_driver_dt_match, %object\n.size __mod_device_table__kmod_camera__of__cam_actuator_driver_dt_match, 400");
core::arch::global_asm!(".globl __mod_device_table__kmod_camera__of__cam_actuator_i2c_driver_dt_match\n.set __mod_device_table__kmod_camera__of__cam_actuator_i2c_driver_dt_match, cam_actuator_i2c_driver_dt_match\n.type __mod_device_table__kmod_camera__of__cam_actuator_i2c_driver_dt_match, %object\n.size __mod_device_table__kmod_camera__of__cam_actuator_i2c_driver_dt_match, 400");

// source line 24
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_actuator_get_i3c_completion(mut index: u32) -> *mut completion {
    return (((&raw mut ((*((((&raw mut (g_i3c_actuator_data))) as *mut cam_i3c_actuator_data)).wrapping_offset((index) as isize))).probe_complete)) as *mut completion);
}

// source line 29
unsafe extern "C" fn cam_actuator_subdev_close_internal(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut a_ctrl: *mut cam_actuator_ctrl_t = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_actuator_ctrl_t);
    if (!(!(a_ctrl).is_null())) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_subdev_close_internal\0".as_ptr()) as *const u8), (36 as i32), ((b"a_ctrl ptr is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(a_ctrl)).actuator_mutex)) as *mut mutex));
    cam_actuator_shutdown(a_ctrl);
    mutex_unlock((((&raw mut (*(a_ctrl)).actuator_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 47
unsafe extern "C" fn cam_actuator_subdev_close(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut crm_active: bool = cam_req_mgr_is_open();
    if crm_active {
        { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_subdev_close\0".as_ptr()) as *const u8), (54 as i32), ((b"CRM is ACTIVE, close should be from CRM\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    return cam_actuator_subdev_close_internal(sd, fh);
}

// source line 61
unsafe extern "C" fn cam_actuator_subdev_ioctl(mut sd: *mut v4l2_subdev, mut cmd: u32, mut arg: *mut core::ffi::c_void) -> i64 {
    let mut rc: i32 = (0 as i32);
    let mut a_ctrl: *mut cam_actuator_ctrl_t = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_actuator_ctrl_t);
    match ((cmd) as i128) {
        3222820544 => '__kf_sw_1: {
            rc = cam_actuator_driver_cmd(a_ctrl, arg);
            if (rc) != 0 {
                if ((rc) == (((53 as i32)).wrapping_neg())) {
                    { cam_print_log((3 as i32), (13 as i32), (3 as i32), ((b"cam_actuator_subdev_ioctl\0".as_ptr()) as *const u8), (75 as i32), ((b"Failed for driver_cmd: %d, it has been flushed\0".as_ptr()) as *const u8), rc);
 };
                } else {
                    { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_subdev_ioctl\0".as_ptr()) as *const u8), (78 as i32), ((b"Failed for driver_cmd: %d\0".as_ptr()) as *const u8), rc);
 };
                }
            }
            break '__kf_sw_1;
        },
        263 => '__kf_sw_1: {
            if (!(cam_req_mgr_is_shutdown())) {
                { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_actuator_subdev_ioctl\0".as_ptr()) as *const u8), (83 as i32), ((b"SD shouldn't come from user space\0".as_ptr()) as *const u8));
 };
                return (0 as i64);
            }
            rc = cam_actuator_subdev_close_internal(sd, (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_subdev_fh));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_subdev_ioctl\0".as_ptr()) as *const u8), (90 as i32), ((b"Invalid ioctl cmd: %u\0".as_ptr()) as *const u8), cmd);
 };
            rc = ((515 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ((rc) as i64);
}

// source line 157
unsafe extern "C" fn cam_actuator_init_subdev(mut a_ctrl: *mut cam_actuator_ctrl_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    ((*(a_ctrl)).v4l2_dev_str).internal_ops = (((&raw const (cam_actuator_internal_ops))) as *const v4l2_subdev_internal_ops);
    ((*(a_ctrl)).v4l2_dev_str).ops = (((((&raw mut (cam_actuator_subdev_ops))) as *mut v4l2_subdev_ops)) as *const v4l2_subdev_ops);
    sized_strscpy((((&raw mut (*(a_ctrl)).device_name)) as *mut u8), ((b"cam-actuator-driver\0".as_ptr()) as *const u8), (20 as u64));
    ((*(a_ctrl)).v4l2_dev_str).name = (((&raw mut (*(a_ctrl)).device_name)) as *mut u8);
    ((*(a_ctrl)).v4l2_dev_str).sd_flags = (12 as u32);
    ((*(a_ctrl)).v4l2_dev_str).ent_function = (((65545 as i32)) as u32);
    ((*(a_ctrl)).v4l2_dev_str).token = ((a_ctrl) as *mut core::ffi::c_void);
    ((*(a_ctrl)).v4l2_dev_str).close_seq_prior = (((1 as i32)) as u32);
    rc = cam_register_subdev((((&raw mut (*(a_ctrl)).v4l2_dev_str)) as *mut cam_subdev));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_init_subdev\0".as_ptr()) as *const u8), (180 as i32), ((b"Fail with cam_register_subdev rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 185
unsafe extern "C" fn cam_actuator_i2c_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut client: *mut i2c_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client);
    let mut a_ctrl: *mut cam_actuator_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_ctrl_t);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_actuator_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_soc_private);
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut drv_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_ctrl: {
        '__lbl_free_qup: {
            '__lbl_free_soc: {
                '__lbl_unreg_subdev: {
                    rc = (0 as i32);
                    i = (0 as i32);
                    soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
                    soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_soc_private);
                    microsec = (0 as i64);
                    np = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
                    ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                    client = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_client) };
                    if (!(!(client).is_null())) {
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_component_bind\0".as_ptr()) as *const u8), (204 as i32), ((b"Failed to get i2c client\0".as_ptr()) as *const u8));
 };
                        return ((14 as i32)).wrapping_neg();
                    }
                    a_ctrl = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((4632u64), (3264 as u32), ((b"cam_actuator_i2c_component_bind\0".as_ptr()) as *const u8), (209 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((4632u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((4632u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_actuator_ctrl_t);
                    if (!(!(a_ctrl).is_null())) {
                        return ((12 as i32)).wrapping_neg();
                    }
                    ((*(a_ctrl)).io_master_info).qup_client = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((24u64), (3264 as u32), ((b"cam_actuator_i2c_component_bind\0".as_ptr()) as *const u8), (214 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_sensor_qup_client);
                    if (!(!(((*(a_ctrl)).io_master_info).qup_client).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_ctrl;
                    }
                    i2c_set_clientdata(client, ((a_ctrl) as *mut core::ffi::c_void));
                    soc_private = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((96u64), (3264 as u32), ((b"cam_actuator_i2c_component_bind\0".as_ptr()) as *const u8), (223 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((96u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((96u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } })) as *mut cam_actuator_soc_private);
                    if (!(!(soc_private).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_qup;
                    }
                    ((*(a_ctrl)).soc_info).soc_private = ((soc_private) as *mut core::ffi::c_void);
                    (*(((*(a_ctrl)).io_master_info).qup_client)).i2c_client = client;
                    soc_info = (((&raw mut (*(a_ctrl)).soc_info)) as *mut cam_hw_soc_info);
                    (*(soc_info)).dev = (((&raw mut (*(client)).dev)) as *mut device);
                    (*(soc_info)).dev_name = (((((&raw mut (*(client)).name)) as *mut u8)) as *const u8);
                    ((*(a_ctrl)).io_master_info).master_type = (2 as i32);
                    np = of_node_get(((*(client)).dev).of_node);
                    drv_name = of_node_full_name(((np) as *const device_node));
                    rc = cam_actuator_parse_dt(a_ctrl, (((&raw mut (*(client)).dev)) as *mut device));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_component_bind\0".as_ptr()) as *const u8), (241 as i32), ((b"failed: cam_sensor_parse_dt rc %d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_free_soc;
                    }
                    rc = cam_actuator_init_subdev(a_ctrl);
                    if (rc) != 0 {
                        break '__lbl_free_soc;
                    }
                    if ((((((*(soc_private)).i2c_info).slave_addr) as i32)) != ((0 as i32))) {
                        (*((*(((*(a_ctrl)).io_master_info).qup_client)).i2c_client)).addr = ((*(soc_private)).i2c_info).slave_addr;
                    }
                    ((*(a_ctrl)).i2c_data).per_frame = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((1536 as u64), (3264 as u32), ((b"cam_actuator_i2c_component_bind\0".as_ptr()) as *const u8), (255 as i32)) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = __kvmalloc_node_noprof((1536 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__5 = __kvmalloc_node_noprof((1536 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__5 } } })) as *mut i2c_settings_array);
                    if ((((*(a_ctrl)).i2c_data).per_frame) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_unreg_subdev;
                    }
                    cam_sensor_module_add_i2c_device(((a_ctrl) as *mut core::ffi::c_void), (0 as i32));
                    INIT_LIST_HEAD((((&raw mut (((*(a_ctrl)).i2c_data).init_settings).list_head)) as *mut list_head));
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
                            INIT_LIST_HEAD((((&raw mut ((*(((*(a_ctrl)).i2c_data).per_frame).wrapping_offset((i) as isize))).list_head)) as *mut list_head));
                        }
                    }
                    ((*(a_ctrl)).bridge_intf).device_hdl = ((1 as i32)).wrapping_neg();
                    ((*(a_ctrl)).bridge_intf).link_hdl = ((1 as i32)).wrapping_neg();
                    (((*(a_ctrl)).bridge_intf).ops).get_dev_info = Some(cam_actuator_publish_dev_info);
                    (((*(a_ctrl)).bridge_intf).ops).link_setup = Some(cam_actuator_establish_link);
                    (((*(a_ctrl)).bridge_intf).ops).apply_req = Some(cam_actuator_apply_request);
                    (*(a_ctrl)).last_flush_req = (0 as u32);
                    (*(a_ctrl)).cam_act_state = (0 as u32);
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
                    cam_record_bind_latency(drv_name, ((microsec) as u64));
                    of_node_put(np);
                    INIT_LIST_HEAD((((&raw mut (((*(a_ctrl)).i2c_data).parklens_settings).list_head)) as *mut list_head));
                    parklens_atomic_set((((&raw mut ((*(a_ctrl)).parklens_ctrl).parklens_opcode)) as *mut atomic_t), (0 as i32));
                    parklens_atomic_set((((&raw mut ((*(a_ctrl)).parklens_ctrl).exit_result)) as *mut atomic_t), (0 as i32));
                    parklens_atomic_set((((&raw mut ((*(a_ctrl)).parklens_ctrl).parklens_state)) as *mut atomic_t), (0 as i32));
                    ((*(a_ctrl)).parklens_ctrl).parklens_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
                    rc = cam_cci_dev_create_debugfs_entry((((&raw mut (*(a_ctrl)).device_name)) as *mut u8), ((*(a_ctrl)).soc_info).index, ((b"cam-actuator\0".as_ptr()) as *mut u8), (((&raw mut (*(a_ctrl)).io_master_info)) as *mut camera_io_master), (((2 as i32)) as u32), (((&raw mut (*(a_ctrl)).cci_debug)) as *mut *mut core::ffi::c_void));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (13 as i32), (2 as i32), ((b"cam_actuator_i2c_component_bind\0".as_ptr()) as *const u8), (300 as i32), ((b"debugfs creation failed\0".as_ptr()) as *const u8));
 };
                        rc = (0 as i32);
                    }
                    return rc;
                } // label: unreg_subdev
                cam_unregister_subdev((((&raw mut (*(a_ctrl)).v4l2_dev_str)) as *mut cam_subdev));
            } // label: free_soc
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((soc_private) as *const core::ffi::c_void)); } } else { { kvfree(((soc_private) as *const core::ffi::c_void)); } });
        } // label: free_qup
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(a_ctrl)).io_master_info).qup_client) as *const core::ffi::c_void)); } } else { { kvfree(((((*(a_ctrl)).io_master_info).qup_client) as *const core::ffi::c_void)); } });
    } // label: free_ctrl
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((a_ctrl) as *const core::ffi::c_void)); } } else { { kvfree(((a_ctrl) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 318
unsafe extern "C" fn cam_actuator_i2c_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut client: *mut i2c_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client);
    let mut a_ctrl: *mut cam_actuator_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_ctrl_t);
    client = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_client) };
    if (!(!(client).is_null())) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_component_unbind\0".as_ptr()) as *const u8), (327 as i32), ((b"Failed to get i2c client\0".as_ptr()) as *const u8));
 };
        return;
    }
    a_ctrl = ((i2c_get_clientdata(((client) as *const i2c_client))) as *mut cam_actuator_ctrl_t);
    if (!(!(a_ctrl).is_null())) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i2c_component_unbind\0".as_ptr()) as *const u8), (334 as i32), ((b"Actuator device is NULL\0".as_ptr()) as *const u8));
 };
        return;
    }
    { cam_print_log((3 as i32), (13 as i32), (3 as i32), ((b"cam_actuator_i2c_component_unbind\0".as_ptr()) as *const u8), (338 as i32), ((b"i2c remove invoked\0".as_ptr()) as *const u8));
 };
    mutex_lock((((&raw mut (*(a_ctrl)).actuator_mutex)) as *mut mutex));
    cam_actuator_shutdown(a_ctrl);
    mutex_unlock((((&raw mut (*(a_ctrl)).actuator_mutex)) as *mut mutex));
    cam_unregister_subdev((((&raw mut (*(a_ctrl)).v4l2_dev_str)) as *mut cam_subdev));
    cam_cci_dev_remove_debugfs_entry((*(a_ctrl)).cci_debug);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(a_ctrl)).i2c_data).per_frame) as *const core::ffi::c_void)); } } else { { kvfree(((((*(a_ctrl)).i2c_data).per_frame) as *const core::ffi::c_void)); } });
    ((*(a_ctrl)).i2c_data).per_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    ((*(a_ctrl)).soc_info).soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    v4l2_set_subdevdata((((&raw mut ((*(a_ctrl)).v4l2_dev_str).sd)) as *mut v4l2_subdev), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(a_ctrl)).io_master_info).qup_client) as *const core::ffi::c_void)); } } else { { kvfree(((((*(a_ctrl)).io_master_info).qup_client) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((a_ctrl) as *const core::ffi::c_void)); } } else { { kvfree(((a_ctrl) as *const core::ffi::c_void)); } });
}

// source line 362
unsafe extern "C" fn cam_actuator_driver_i2c_probe(mut client: *mut i2c_client) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((client) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client))) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_i2c_probe\0".as_ptr()) as *const u8), (368 as i32), ((b"Invalid Args client: %pK\0".as_ptr()) as *const u8), client);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(i2c_check_functionality((*(client)).adapter, (((1 as i32)) as u32)))) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_i2c_probe\0".as_ptr()) as *const u8), (374 as i32), ((b"%s :: i2c_check_functionality failed\0".as_ptr()) as *const u8), (((&raw mut (*(client)).name)) as *mut u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_driver_i2c_probe\0".as_ptr()) as *const u8), (378 as i32), ((b"Adding sensor actuator component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(client)).dev)) as *mut device), (((&raw const (cam_actuator_i2c_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_i2c_probe\0".as_ptr()) as *const u8), (381 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_actuator_driver_i2c_remove(mut client: *mut i2c_client) {
    component_del((((&raw mut (*(client)).dev)) as *mut device), (((&raw const (cam_actuator_i2c_component_ops))) as *const component_ops));
}

// source line 427
unsafe extern "C" fn cam_actuator_platform_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut i3c_i2c_target: bool = false;
    let mut a_ctrl: *mut cam_actuator_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_ctrl_t);
    let mut soc_private: *mut cam_actuator_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_soc_private);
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
    '__lbl_free_ctrl: {
        '__lbl_free_cci_client: {
            '__lbl_free_soc: {
                '__lbl_free_mem: {
                    rc = (0 as i32);
                    i = (0 as i32);
                    a_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_ctrl_t);
                    soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_soc_private);
                    pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                    microsec = (0 as i64);
                    ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                    i3c_i2c_target = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"i3c-i2c-target\0".as_ptr()) as *const u8));
                    if i3c_i2c_target {
                        return (0 as i32);
                    }
                    a_ctrl = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (4632u64), (3264 as u32))) as *mut cam_actuator_ctrl_t);
                    if (!(!(a_ctrl).is_null())) {
                        return ((12 as i32)).wrapping_neg();
                    }
                    ((*(a_ctrl)).v4l2_dev_str).pdev = pdev;
                    ((*(a_ctrl)).soc_info).pdev = pdev;
                    ((*(a_ctrl)).soc_info).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                    ((*(a_ctrl)).soc_info).dev_name = (*(pdev)).name;
                    ((*(a_ctrl)).io_master_info).master_type = (1 as i32);
                    ((*(a_ctrl)).io_master_info).cci_client = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((40u64), (3264 as u32), ((b"cam_actuator_platform_component_bind\0".as_ptr()) as *const u8), (459 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((40u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((40u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sensor_cci_client);
                    if (!(!(((*(a_ctrl)).io_master_info).cci_client).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_ctrl;
                    }
                    soc_private = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((96u64), (3264 as u32), ((b"cam_actuator_platform_component_bind\0".as_ptr()) as *const u8), (466 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((96u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((96u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_actuator_soc_private);
                    if (!(!(soc_private).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_cci_client;
                    }
                    ((*(a_ctrl)).soc_info).soc_private = ((soc_private) as *mut core::ffi::c_void);
                    ((*(soc_private)).power_info).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                    ((*(a_ctrl)).i2c_data).per_frame = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((1536 as u64), (3264 as u32), ((b"cam_actuator_platform_component_bind\0".as_ptr()) as *const u8), (476 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((1536 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((1536 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } })) as *mut i2c_settings_array);
                    if ((((*(a_ctrl)).i2c_data).per_frame) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_soc;
                    }
                    cam_sensor_module_add_i2c_device(((a_ctrl) as *mut core::ffi::c_void), (0 as i32));
                    INIT_LIST_HEAD((((&raw mut (((*(a_ctrl)).i2c_data).init_settings).list_head)) as *mut list_head));
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
                            INIT_LIST_HEAD((((&raw mut ((*(((*(a_ctrl)).i2c_data).per_frame).wrapping_offset((i) as isize))).list_head)) as *mut list_head));
                        }
                    }
                    rc = cam_actuator_parse_dt(a_ctrl, (((&raw mut (*(pdev)).dev)) as *mut device));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_platform_component_bind\0".as_ptr()) as *const u8), (491 as i32), ((b"Paring actuator dt failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_free_mem;
                    }
                    (*(pdev)).id = ((((*(a_ctrl)).soc_info).index) as i32);
                    rc = cam_actuator_init_subdev(a_ctrl);
                    if (rc) != 0 {
                        break '__lbl_free_mem;
                    }
                    ((*(a_ctrl)).bridge_intf).device_hdl = ((1 as i32)).wrapping_neg();
                    ((*(a_ctrl)).bridge_intf).link_hdl = ((1 as i32)).wrapping_neg();
                    (((*(a_ctrl)).bridge_intf).ops).get_dev_info = Some(cam_actuator_publish_dev_info);
                    (((*(a_ctrl)).bridge_intf).ops).link_setup = Some(cam_actuator_establish_link);
                    (((*(a_ctrl)).bridge_intf).ops).apply_req = Some(cam_actuator_apply_request);
                    (((*(a_ctrl)).bridge_intf).ops).flush_req = Some(cam_actuator_flush_request);
                    (*(a_ctrl)).last_flush_req = (0 as u32);
                    platform_set_drvdata(pdev, ((a_ctrl) as *mut core::ffi::c_void));
                    (*(a_ctrl)).cam_act_state = (0 as u32);
                    { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_platform_component_bind\0".as_ptr()) as *const u8), (517 as i32), ((b"Component bound successfully %d\0".as_ptr()) as *const u8), ((*(a_ctrl)).soc_info).index);
 };
}
 };
                    INIT_LIST_HEAD((((&raw mut (((*(a_ctrl)).i2c_data).parklens_settings).list_head)) as *mut list_head));
                    parklens_atomic_set((((&raw mut ((*(a_ctrl)).parklens_ctrl).parklens_opcode)) as *mut atomic_t), (0 as i32));
                    parklens_atomic_set((((&raw mut ((*(a_ctrl)).parklens_ctrl).exit_result)) as *mut atomic_t), (0 as i32));
                    parklens_atomic_set((((&raw mut ((*(a_ctrl)).parklens_ctrl).parklens_state)) as *mut atomic_t), (0 as i32));
                    ((*(a_ctrl)).parklens_ctrl).parklens_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
                    ((*((((&raw mut (g_i3c_actuator_data))) as *mut cam_i3c_actuator_data)).wrapping_offset((((*(a_ctrl)).soc_info).index) as isize))).a_ctrl = a_ctrl;
                    init_completion((((&raw mut ((*((((&raw mut (g_i3c_actuator_data))) as *mut cam_i3c_actuator_data)).wrapping_offset((((*(a_ctrl)).soc_info).index) as isize))).probe_complete)) as *mut completion));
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
                    rc = cam_cci_dev_create_debugfs_entry((((&raw mut (*(a_ctrl)).device_name)) as *mut u8), ((*(a_ctrl)).soc_info).index, ((b"cam-actuator\0".as_ptr()) as *mut u8), (((&raw mut (*(a_ctrl)).io_master_info)) as *mut camera_io_master), (*(a_ctrl)).cci_i2c_master, (((&raw mut (*(a_ctrl)).cci_debug)) as *mut *mut core::ffi::c_void));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (13 as i32), (2 as i32), ((b"cam_actuator_platform_component_bind\0".as_ptr()) as *const u8), (542 as i32), ((b"debugfs creation failed\0".as_ptr()) as *const u8));
 };
                        rc = (0 as i32);
                    }
                    return rc;
                } // label: free_mem
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(a_ctrl)).i2c_data).per_frame) as *const core::ffi::c_void)); } } else { { kvfree(((((*(a_ctrl)).i2c_data).per_frame) as *const core::ffi::c_void)); } });
            } // label: free_soc
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((soc_private) as *const core::ffi::c_void)); } } else { { kvfree(((soc_private) as *const core::ffi::c_void)); } });
        } // label: free_cci_client
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(a_ctrl)).io_master_info).cci_client) as *const core::ffi::c_void)); } } else { { kvfree(((((*(a_ctrl)).io_master_info).cci_client) as *const core::ffi::c_void)); } });
    } // label: free_ctrl
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((a_ctrl) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 560
unsafe extern "C" fn cam_actuator_platform_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut a_ctrl: *mut cam_actuator_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_ctrl_t);
    let mut i3c_i2c_target: bool = false;
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    i3c_i2c_target = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"i3c-i2c-target\0".as_ptr()) as *const u8));
    if i3c_i2c_target {
        return;
    }
    a_ctrl = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut cam_actuator_ctrl_t);
    if (!(!(a_ctrl).is_null())) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_platform_component_unbind\0".as_ptr()) as *const u8), (573 as i32), ((b"Actuator device is NULL\0".as_ptr()) as *const u8));
 };
        return;
    }
    mutex_lock((((&raw mut (*(a_ctrl)).actuator_mutex)) as *mut mutex));
    cam_actuator_shutdown(a_ctrl);
    mutex_unlock((((&raw mut (*(a_ctrl)).actuator_mutex)) as *mut mutex));
    cam_unregister_subdev((((&raw mut (*(a_ctrl)).v4l2_dev_str)) as *mut cam_subdev));
    cam_cci_dev_remove_debugfs_entry((*(a_ctrl)).cci_debug);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(a_ctrl)).io_master_info).cci_client) as *const core::ffi::c_void)); } } else { { kvfree(((((*(a_ctrl)).io_master_info).cci_client) as *const core::ffi::c_void)); } });
    ((*(a_ctrl)).io_master_info).cci_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_cci_client);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(a_ctrl)).soc_info).soc_private) as *const core::ffi::c_void)); } } else { { kvfree(((((*(a_ctrl)).soc_info).soc_private) as *const core::ffi::c_void)); } });
    ((*(a_ctrl)).soc_info).soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(a_ctrl)).i2c_data).per_frame) as *const core::ffi::c_void)); } } else { { kvfree(((((*(a_ctrl)).i2c_data).per_frame) as *const core::ffi::c_void)); } });
    ((*(a_ctrl)).i2c_data).per_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    v4l2_set_subdevdata((((&raw mut ((*(a_ctrl)).v4l2_dev_str).sd)) as *mut v4l2_subdev), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((a_ctrl) as *const core::ffi::c_void));
    { cam_print_log((3 as i32), (13 as i32), (3 as i32), ((b"cam_actuator_platform_component_unbind\0".as_ptr()) as *const u8), (594 as i32), ((b"Actuator component unbinded\0".as_ptr()) as *const u8));
 };
}

// source line 602
unsafe extern "C" fn cam_actuator_platform_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_actuator_platform_component_ops))) as *const component_ops));
}

// source line 613
unsafe extern "C" fn cam_actuator_driver_platform_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_driver_platform_probe\0".as_ptr()) as *const u8), (618 as i32), ((b"Adding sensor actuator component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_actuator_platform_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_platform_probe\0".as_ptr()) as *const u8), (621 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 664
unsafe extern "C" fn cam_actuator_i3c_driver_probe(mut client: *mut i3c_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut a_ctrl: *mut cam_actuator_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_ctrl_t);
    let mut index: u32 = 0 as u32;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (!(!(client).is_null())) {
        { cam_print_log((3 as i32), (13 as i32), (3 as i32), ((b"cam_actuator_i3c_driver_probe\0".as_ptr()) as *const u8), (672 as i32), ((b"Null Client pointer\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    dev = (((&raw mut (*(client)).dev)) as *mut device);
    { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_i3c_driver_probe\0".as_ptr()) as *const u8), (678 as i32), ((b"Probe for I3C Slave %s\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)));
 };
}
 };
    rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i3c_driver_probe\0".as_ptr()) as *const u8), (682 as i32), ((b"device %s failed to read cell-index\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)));
 };
        return rc;
    }
    if ((index) >= ((((16 as i32)) as u32))) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i3c_driver_probe\0".as_ptr()) as *const u8), (687 as i32), ((b"Invalid Cell-Index: %u for %s\0".as_ptr()) as *const u8), index, dev_name(((dev) as *const device)));
 };
        return ((22 as i32)).wrapping_neg();
    }
    a_ctrl = ((*((((&raw mut (g_i3c_actuator_data))) as *mut cam_i3c_actuator_data)).wrapping_offset((index) as isize))).a_ctrl;
    if (!(!(a_ctrl).is_null())) {
        { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_i3c_driver_probe\0".as_ptr()) as *const u8), (695 as i32), ((b"a_ctrl is null. I3C Probe before platfom driver probe for %s\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cam_sensor_utils_parse_pm_ctrl_flag((*(dev)).of_node, (((&raw mut (*(a_ctrl)).io_master_info)) as *mut camera_io_master));
    { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_actuator_i3c_driver_probe\0".as_ptr()) as *const u8), (703 as i32), ((b"master: %d (1-CCI, 2-I2C, 3-SPI, 4-I3C) pm_ctrl_client_enable: %d\0".as_ptr()) as *const u8), ((*(a_ctrl)).io_master_info).master_type, (((*(((*(a_ctrl)).io_master_info).qup_client)).pm_ctrl_client_enable) as i32));
 };
    (*(((*(a_ctrl)).io_master_info).qup_client)).i3c_client = client;
    (*(((*(a_ctrl)).io_master_info).qup_client)).i3c_wait_for_hotjoin = ((0 as i32)) != 0;
    complete_all((((&raw mut ((*((((&raw mut (g_i3c_actuator_data))) as *mut cam_i3c_actuator_data)).wrapping_offset((index) as isize))).probe_complete)) as *mut completion));
    { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_i3c_driver_probe\0".as_ptr()) as *const u8), (710 as i32), ((b"I3C Probe Finished for %s\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)));
 };
}
 };
    return rc;
}

// source line 715
unsafe extern "C" fn cam_i3c_driver_remove(mut client: *mut i3c_device) {
    let mut rc: i32 = (0 as i32);
    let mut a_ctrl: *mut cam_actuator_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_actuator_ctrl_t);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut index: u32 = 0 as u32;
    if (!(!(client).is_null())) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_i3c_driver_remove\0".as_ptr()) as *const u8), (723 as i32), ((b"I3C Driver Remove: Invalid input args\0".as_ptr()) as *const u8));
 };
        return;
    }
    dev = (((&raw mut (*(client)).dev)) as *mut device);
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_i3c_driver_remove\0".as_ptr()) as *const u8), (729 as i32), ((b"driver remove for I3C Slave %s\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)));
 };
}
 };
    rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_i3c_driver_remove\0".as_ptr()) as *const u8), (733 as i32), ((b"device %s failed to read cell-index\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)));
 };
        return;
    }
    if ((index) >= ((((16 as i32)) as u32))) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_i3c_driver_remove\0".as_ptr()) as *const u8), (738 as i32), ((b"Invalid Cell-Index: %u for %s\0".as_ptr()) as *const u8), index, dev_name(((dev) as *const device)));
 };
        return;
    }
    a_ctrl = ((*((((&raw mut (g_i3c_actuator_data))) as *mut cam_i3c_actuator_data)).wrapping_offset((index) as isize))).a_ctrl;
    if (!(!(a_ctrl).is_null())) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_i3c_driver_remove\0".as_ptr()) as *const u8), (745 as i32), ((b"a_ctrl is null. I3C Probe before platfom driver probe for %s\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)));
 };
        return;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_i3c_driver_remove\0".as_ptr()) as *const u8), (750 as i32), ((b"I3C remove invoked for %s\0".as_ptr()) as *const u8), (if !(client).is_null() { dev_name((((((&raw mut (*(client)).dev)) as *mut device)) as *const device)) } else { ((b"none\0".as_ptr()) as *const u8) }));
 };
}
 };
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(a_ctrl)).io_master_info).qup_client) as *const core::ffi::c_void)); } } else { { kvfree(((((*(a_ctrl)).io_master_info).qup_client) as *const core::ffi::c_void)); } });
    ((*(a_ctrl)).io_master_info).qup_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_qup_client);
}

// source line 809
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_actuator_driver_init() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dev: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut num_entries: i32 = 0 as i32;
    '__lbl_i2c_register_err: {
        '__lbl_i3c_register_err: {
            rc = (0 as i32);
            num_entries = (0 as i32);
            rc = __platform_driver_register((((&raw mut (cam_actuator_platform_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_init\0".as_ptr()) as *const u8), (818 as i32), ((b"platform_driver_register failed rc = %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            rc = i2c_register_driver((((&raw mut (__this_module))) as *mut module), (((&raw mut (cam_actuator_i2c_driver))) as *mut i2c_driver));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_init\0".as_ptr()) as *const u8), (824 as i32), ((b"i2c_add_driver failed rc = %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_i2c_register_err;
            }
            memset((((((&raw mut (actuator_i3c_id))) as *mut i3c_device_id)) as *mut core::ffi::c_void), (0 as i32), (528 as u64));
            dev = of_find_node_by_path(((b"/soc/qcom,cam-i3c-id-table\0".as_ptr()) as *const u8));
            if (!(!(dev).is_null())) {
                { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_driver_init\0".as_ptr()) as *const u8), (832 as i32), ((b"Couldnt Find the i3c-id-table dev node\0".as_ptr()) as *const u8));
 };
}
 };
                return (0 as i32);
            }
            rc = cam_sensor_count_elems_i3c_device_id(dev, (((&raw mut (num_entries))) as *mut i32), ((b"i3c-actuator-id-table\0".as_ptr()) as *mut u8));
            if (rc) != 0 {
                return (0 as i32);
            }
            rc = cam_sensor_fill_i3c_device_id(dev, num_entries, ((b"i3c-actuator-id-table\0".as_ptr()) as *mut u8), (((&raw mut (actuator_i3c_id))) as *mut i3c_device_id));
            if (rc) != 0 {
                break '__lbl_i3c_register_err;
            }
            rc = i3c_driver_register_with_owner((((&raw mut (cam_actuator_i3c_driver))) as *mut i3c_driver), (((&raw mut (__this_module))) as *mut module));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (13 as i32), (1 as i32), ((b"cam_actuator_driver_init\0".as_ptr()) as *const u8), (848 as i32), ((b"i3c_driver registration failed, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_i3c_register_err;
            }
            return (0 as i32);
        } // label: i3c_register_err
        i2c_del_driver((((&raw mut (cam_actuator_i2c_driver))) as *mut i2c_driver));
    } // label: i2c_register_err
    platform_driver_unregister((((&raw mut (cam_actuator_platform_driver))) as *mut platform_driver));
    return rc;
    0 as i32
}

// source line 862
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_actuator_driver_exit() {
    let mut dev: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    platform_driver_unregister((((&raw mut (cam_actuator_platform_driver))) as *mut platform_driver));
    i2c_del_driver((((&raw mut (cam_actuator_i2c_driver))) as *mut i2c_driver));
    dev = of_find_node_by_path(((b"/soc/qcom,cam-i3c-id-table\0".as_ptr()) as *const u8));
    if (!(!(dev).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((8192 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (13 as i32), (4 as i32), ((b"cam_actuator_driver_exit\0".as_ptr()) as *const u8), (871 as i32), ((b"Couldnt Find the i3c-id-table dev node\0".as_ptr()) as *const u8));
 };
}
 };
        return;
    }
    i3c_driver_unregister((((&raw mut (cam_actuator_i3c_driver))) as *mut i3c_driver));
}

