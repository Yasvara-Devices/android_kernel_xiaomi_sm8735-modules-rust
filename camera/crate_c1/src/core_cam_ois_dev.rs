// ===========================================================================
// LAYER 1: Module Core Logic — cam_ois_dev
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_ois/cam_ois_dev.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c1_t8_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut g_i3c_ois_data: [cam_i3c_ois_data; 16] = [unsafe { core::mem::zeroed() }; 16];
    pub static cam_ois_internal_ops: v4l2_subdev_internal_ops = unsafe { { let mut __init: v4l2_subdev_internal_ops = core::mem::zeroed();
__init.close = Some(cam_ois_subdev_close);
__init } };
    pub static mut cam_ois_subdev_core_ops: v4l2_subdev_core_ops = unsafe { { let mut __init: v4l2_subdev_core_ops = core::mem::zeroed();
__init.ioctl = Some(cam_ois_subdev_ioctl);
__init } };
    pub static mut cam_ois_subdev_ops: v4l2_subdev_ops = unsafe { { let mut __init: v4l2_subdev_ops = core::mem::zeroed();
__init.core = (((((&raw mut (cam_ois_subdev_core_ops))) as *mut v4l2_subdev_core_ops)) as *const v4l2_subdev_core_ops);
__init } };
    pub static cam_ois_i2c_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_ois_i2c_component_bind);
__init.unbind = Some(cam_ois_i2c_component_unbind);
__init } };
    pub static cam_ois_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_ois_component_bind);
__init.unbind = Some(cam_ois_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cam_ois_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 111u8;
__init[0].compatible[6] = 105u8;
__init[0].compatible[7] = 115u8;
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cam_ois_i2c_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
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
__init[0].compatible[13] = 111u8;
__init[0].compatible[14] = 105u8;
__init[0].compatible[15] = 115u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_ois_platform_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"qcom,ois\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_ois_dt_match))) as *const of_device_id);
__init.probe = Some(cam_ois_platform_driver_probe);
__init.remove = Some(cam_ois_platform_driver_remove);
__init } };
    pub static cam_ois_i2c_id: [i2c_device_id; 2] = unsafe { { let mut __init: [i2c_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 99u8;
__init[0].name[1] = 97u8;
__init[0].name[2] = 109u8;
__init[0].name[3] = 45u8;
__init[0].name[4] = 105u8;
__init[0].name[5] = 50u8;
__init[0].name[6] = 99u8;
__init[0].name[7] = 45u8;
__init[0].name[8] = 111u8;
__init[0].name[9] = 105u8;
__init[0].name[10] = 115u8;
__init[0].driver_data = (0 as u64);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_ois_i2c_driver: i2c_driver = unsafe { { let mut __init: i2c_driver = core::mem::zeroed();
__init.id_table = (((&raw const (cam_ois_i2c_id))) as *const i2c_device_id);
__init.probe = Some(cam_ois_i2c_driver_probe);
__init.remove = Some(cam_ois_i2c_driver_remove);
__init.driver.name = ((b"cam-i2c-ois\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_ois_i2c_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
    pub static mut ois_i3c_id: [i3c_device_id; 33] = [unsafe { core::mem::zeroed() }; 33];
    pub static mut cam_ois_i3c_driver: i3c_driver = unsafe { { let mut __init: i3c_driver = core::mem::zeroed();
__init.id_table = (((((&raw mut (ois_i3c_id))) as *mut i3c_device_id)) as *const i3c_device_id);
__init.probe = Some(cam_ois_i3c_driver_probe);
__init.remove = Some(cam_i3c_driver_remove);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.name = ((b"i3c_camera_ois\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (cam_ois_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::g_i3c_ois_data;
use __globals::cam_ois_internal_ops;
use __globals::cam_ois_subdev_core_ops;
use __globals::cam_ois_subdev_ops;
use __globals::cam_ois_i2c_component_ops;
use __globals::cam_ois_component_ops;
use __globals::cam_ois_dt_match;
use __globals::cam_ois_i2c_dt_match;
pub use __globals::cam_ois_platform_driver;
use __globals::cam_ois_i2c_id;
pub use __globals::cam_ois_i2c_driver;
use __globals::ois_i3c_id;
use __globals::cam_ois_i3c_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_camera__of__cam_ois_dt_match\n.set __mod_device_table__kmod_camera__of__cam_ois_dt_match, cam_ois_dt_match\n.type __mod_device_table__kmod_camera__of__cam_ois_dt_match, %object\n.size __mod_device_table__kmod_camera__of__cam_ois_dt_match, 400");
core::arch::global_asm!(".globl __mod_device_table__kmod_camera__of__cam_ois_i2c_dt_match\n.set __mod_device_table__kmod_camera__of__cam_ois_i2c_dt_match, cam_ois_i2c_dt_match\n.type __mod_device_table__kmod_camera__of__cam_ois_i2c_dt_match, %object\n.size __mod_device_table__kmod_camera__of__cam_ois_i2c_dt_match, 400");

// source line 24
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ois_get_i3c_completion(mut index: u32) -> *mut completion {
    return (((&raw mut ((*((((&raw mut (g_i3c_ois_data))) as *mut cam_i3c_ois_data)).wrapping_offset((index) as isize))).probe_complete)) as *mut completion);
}

// source line 29
unsafe extern "C" fn cam_ois_subdev_close_internal(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut o_ctrl: *mut cam_ois_ctrl_t = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_ois_ctrl_t);
    if (!(!(o_ctrl).is_null())) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_subdev_close_internal\0".as_ptr()) as *const u8), (36 as i32), ((b"o_ctrl ptr is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(o_ctrl)).ois_mutex)) as *mut mutex));
    cam_ois_shutdown(o_ctrl);
    mutex_unlock((((&raw mut (*(o_ctrl)).ois_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 47
unsafe extern "C" fn cam_ois_subdev_close(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut crm_active: bool = cam_req_mgr_is_open();
    if crm_active {
        { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_subdev_close\0".as_ptr()) as *const u8), (53 as i32), ((b"CRM is ACTIVE, close should be from CRM\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    return cam_ois_subdev_close_internal(sd, fh);
}

// source line 60
unsafe extern "C" fn cam_ois_subdev_ioctl(mut sd: *mut v4l2_subdev, mut cmd: u32, mut arg: *mut core::ffi::c_void) -> i64 {
    let mut rc: i32 = (0 as i32);
    let mut o_ctrl: *mut cam_ois_ctrl_t = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_ois_ctrl_t);
    match ((cmd) as i128) {
        3222820544 => '__kf_sw_1: {
            rc = cam_ois_driver_cmd(o_ctrl, arg);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_subdev_ioctl\0".as_ptr()) as *const u8), (71 as i32), ((b"Failed with driver cmd: %d\0".as_ptr()) as *const u8), rc);
 };
            }
            break '__kf_sw_1;
        },
        263 => '__kf_sw_1: {
            if (!(cam_req_mgr_is_shutdown())) {
                { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_ois_subdev_ioctl\0".as_ptr()) as *const u8), (75 as i32), ((b"SD shouldn't come from user space\0".as_ptr()) as *const u8));
 };
                return (0 as i64);
            }
            rc = cam_ois_subdev_close_internal(sd, (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_subdev_fh));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_subdev_ioctl\0".as_ptr()) as *const u8), (81 as i32), ((b"Wrong IOCTL cmd: %u\0".as_ptr()) as *const u8), cmd);
 };
            rc = ((515 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ((rc) as i64);
}

// source line 89
unsafe extern "C" fn cam_ois_update_i2c_info(mut o_ctrl: *mut cam_ois_ctrl_t, mut i2c_info: *mut cam_ois_i2c_info_t) -> i32 {
    let mut cci_client: *mut cam_sensor_cci_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_cci_client);
    if ((((*(o_ctrl)).io_master_info).master_type) == ((1 as i32))) {
        cci_client = ((*(o_ctrl)).io_master_info).cci_client;
        if (!(!(cci_client).is_null())) {
            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_update_i2c_info\0".as_ptr()) as *const u8), (98 as i32), ((b"failed: cci_client %pK\0".as_ptr()) as *const u8), cci_client);
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(cci_client)).cci_i2c_master = (*(o_ctrl)).cci_i2c_master;
        (*(cci_client)).sid = (((((((*(i2c_info)).slave_addr) as i32)) >> (((1 as i32)) as u32))) as u16);
        (*(cci_client)).retries = (((3 as i32)) as u16);
        (*(cci_client)).id_map = (0 as u16);
        (*(cci_client)).i2c_freq_mode = (((*(i2c_info)).i2c_freq_mode) as u32);
    }
    return (0 as i32);
}

// source line 170
unsafe extern "C" fn cam_ois_init_subdev_param(mut o_ctrl: *mut cam_ois_ctrl_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    ((*(o_ctrl)).v4l2_dev_str).internal_ops = (((&raw const (cam_ois_internal_ops))) as *const v4l2_subdev_internal_ops);
    ((*(o_ctrl)).v4l2_dev_str).ops = (((((&raw mut (cam_ois_subdev_ops))) as *mut v4l2_subdev_ops)) as *const v4l2_subdev_ops);
    sized_strscpy((((&raw mut (*(o_ctrl)).device_name)) as *mut u8), ((b"cam-ois\0".as_ptr()) as *const u8), (20 as u64));
    ((*(o_ctrl)).v4l2_dev_str).name = (((&raw mut (*(o_ctrl)).device_name)) as *mut u8);
    ((*(o_ctrl)).v4l2_dev_str).sd_flags = (12 as u32);
    ((*(o_ctrl)).v4l2_dev_str).ent_function = (((65549 as i32)) as u32);
    ((*(o_ctrl)).v4l2_dev_str).token = ((o_ctrl) as *mut core::ffi::c_void);
    ((*(o_ctrl)).v4l2_dev_str).close_seq_prior = (((1 as i32)) as u32);
    rc = cam_register_subdev((((&raw mut (*(o_ctrl)).v4l2_dev_str)) as *mut cam_subdev));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_init_subdev_param\0".as_ptr()) as *const u8), (187 as i32), ((b"fail to create subdev\0".as_ptr()) as *const u8));
 };
    }
    return rc;
}

// source line 192
unsafe extern "C" fn cam_ois_i2c_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut client: *mut i2c_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client);
    let mut o_ctrl: *mut cam_ois_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_ctrl_t);
    let mut soc_private: *mut cam_ois_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_soc_private);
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
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_probe_failure: {
        '__lbl_octrl_free: {
            '__lbl_free_qup: {
                '__lbl_soc_free: {
                    rc = (0 as i32);
                    i = (0 as i32);
                    client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client);
                    o_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_ctrl_t);
                    soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_soc_private);
                    microsec = (0 as i64);
                    np = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
                    ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                    client = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_client) };
                    if ((client) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client))) {
                        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_i2c_component_bind\0".as_ptr()) as *const u8), (208 as i32), ((b"Invalid Args client: %pK\0".as_ptr()) as *const u8), client);
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    o_ctrl = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((5136u64), (3264 as u32), ((b"cam_ois_i2c_component_bind\0".as_ptr()) as *const u8), (212 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((5136u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((5136u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_ois_ctrl_t);
                    if (!(!(o_ctrl).is_null())) {
                        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_i2c_component_bind\0".as_ptr()) as *const u8), (214 as i32), ((b"CAM_MEM_ZALLOC failed\0".as_ptr()) as *const u8));
 };
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_probe_failure;
                    }
                    ((*(o_ctrl)).io_master_info).qup_client = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((24u64), (3264 as u32), ((b"cam_ois_i2c_component_bind\0".as_ptr()) as *const u8), (220 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_sensor_qup_client);
                    if (!(!(((*(o_ctrl)).io_master_info).qup_client).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_octrl_free;
                    }
                    i2c_set_clientdata(client, ((o_ctrl) as *mut core::ffi::c_void));
                    ((*(o_ctrl)).soc_info).dev = (((&raw mut (*(client)).dev)) as *mut device);
                    ((*(o_ctrl)).soc_info).dev_name = (((((&raw mut (*(client)).name)) as *mut u8)) as *const u8);
                    (*(o_ctrl)).ois_device_type = (0 as u32);
                    ((*(o_ctrl)).io_master_info).master_type = (2 as i32);
                    (*(((*(o_ctrl)).io_master_info).qup_client)).i2c_client = client;
                    np = of_node_get(((*(client)).dev).of_node);
                    drv_name = of_node_full_name(((np) as *const device_node));
                    ((*(o_ctrl)).fw_store).fw_count = (0 as i32);
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                            (*((((&raw mut ((*(o_ctrl)).fw_store).fw_name)) as *mut *mut u8)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                            (*((((&raw mut ((*(o_ctrl)).fw_store).fw)) as *mut *mut firmware)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware);
                        }
                    }
                    { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_ois_i2c_component_bind\0".as_ptr()) as *const u8), (242 as i32), ((b"Component ois_i2c %s bound successfully\0".as_ptr()) as *const u8), (((&raw mut (*(client)).name)) as *mut u8));
 };
                    INIT_LIST_HEAD((((&raw mut ((*(o_ctrl)).i2c_parklens_data).list_head)) as *mut list_head));
                    parklens_atomic_set((((&raw mut ((*(o_ctrl)).parklens_ctrl).parklens_opcode)) as *mut atomic_t), (0 as i32));
                    parklens_atomic_set((((&raw mut ((*(o_ctrl)).parklens_ctrl).exit_result)) as *mut atomic_t), (0 as i32));
                    parklens_atomic_set((((&raw mut ((*(o_ctrl)).parklens_ctrl).parklens_state)) as *mut atomic_t), (0 as i32));
                    ((*(o_ctrl)).parklens_ctrl).parklens_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
                    soc_private = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((104u64), (3264 as u32), ((b"cam_ois_i2c_component_bind\0".as_ptr()) as *const u8), (255 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((104u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((104u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } })) as *mut cam_ois_soc_private);
                    if (!(!(soc_private).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_qup;
                    }
                    ((*(o_ctrl)).soc_info).soc_private = ((soc_private) as *mut core::ffi::c_void);
                    rc = cam_ois_driver_soc_init(o_ctrl);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_i2c_component_bind\0".as_ptr()) as *const u8), (264 as i32), ((b"failed: cam_sensor_parse_dt rc %d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_soc_free;
                    }
                    rc = cam_ois_init_subdev_param(o_ctrl);
                    if (rc) != 0 {
                        break '__lbl_soc_free;
                    }
                    cam_sensor_module_add_i2c_device(((o_ctrl) as *mut core::ffi::c_void), (3 as i32));
                    {
                        __mutex_init((((&raw mut (*(o_ctrl)).ois_mutex)) as *mut mutex), ((b"&(o_ctrl->ois_mutex)\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                    }
                    (*(o_ctrl)).cam_ois_state = (0 as u32);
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
                    rc = cam_cci_dev_create_debugfs_entry((((&raw mut (*(o_ctrl)).device_name)) as *mut u8), ((*(o_ctrl)).soc_info).index, ((b"cam-ois\0".as_ptr()) as *mut u8), (((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), (*(o_ctrl)).cci_i2c_master, (((&raw mut (*(o_ctrl)).cci_debug)) as *mut *mut core::ffi::c_void));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_i2c_component_bind\0".as_ptr()) as *const u8), (287 as i32), ((b"debugfs creation failed\0".as_ptr()) as *const u8));
 };
                        rc = (0 as i32);
                    }
                    return rc;
                } // label: soc_free
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((soc_private) as *const core::ffi::c_void)); } } else { { kvfree(((soc_private) as *const core::ffi::c_void)); } });
            } // label: free_qup
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(o_ctrl)).io_master_info).qup_client) as *const core::ffi::c_void)); } } else { { kvfree(((((*(o_ctrl)).io_master_info).qup_client) as *const core::ffi::c_void)); } });
        } // label: octrl_free
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((o_ctrl) as *const core::ffi::c_void)); } } else { { kvfree(((o_ctrl) as *const core::ffi::c_void)); } });
    } // label: probe_failure
    return rc;
    0 as i32
}

// source line 304
unsafe extern "C" fn cam_ois_i2c_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut i: i32 = 0 as i32;
    let mut client: *mut i2c_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client);
    let mut o_ctrl: *mut cam_ois_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_ctrl_t);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    client = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_client) };
    if (!(!(client).is_null())) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_i2c_component_unbind\0".as_ptr()) as *const u8), (315 as i32), ((b"Failed to get i2c client\0".as_ptr()) as *const u8));
 };
        return;
    }
    o_ctrl = ((i2c_get_clientdata(((client) as *const i2c_client))) as *mut cam_ois_ctrl_t);
    if (!(!(o_ctrl).is_null())) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_i2c_component_unbind\0".as_ptr()) as *const u8), (321 as i32), ((b"ois device is NULL\0".as_ptr()) as *const u8));
 };
        return;
    }
    { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_ois_i2c_component_unbind\0".as_ptr()) as *const u8), (325 as i32), ((b"i2c driver remove invoked\0".as_ptr()) as *const u8));
 };
    soc_info = (((&raw mut (*(o_ctrl)).soc_info)) as *mut cam_hw_soc_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).num_clk))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize))).is_null())) {
                { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_i2c_component_unbind\0".as_ptr()) as *const u8), (331 as i32), ((b"%s handle is NULL skip put\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                continue '__kf_loop_1;
            }
            devm_clk_put((*(soc_info)).dev, (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)));
        }
    }
    mutex_lock((((&raw mut (*(o_ctrl)).ois_mutex)) as *mut mutex));
    cam_ois_shutdown(o_ctrl);
    mutex_unlock((((&raw mut (*(o_ctrl)).ois_mutex)) as *mut mutex));
    cam_unregister_subdev((((&raw mut (*(o_ctrl)).v4l2_dev_str)) as *mut cam_subdev));
    cam_cci_dev_remove_debugfs_entry((*(o_ctrl)).cci_debug);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(o_ctrl)).soc_info).soc_private) as *const core::ffi::c_void)); } } else { { kvfree(((((*(o_ctrl)).soc_info).soc_private) as *const core::ffi::c_void)); } });
    v4l2_set_subdevdata((((&raw mut ((*(o_ctrl)).v4l2_dev_str).sd)) as *mut v4l2_subdev), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(o_ctrl)).io_master_info).qup_client) as *const core::ffi::c_void)); } } else { { kvfree(((((*(o_ctrl)).io_master_info).qup_client) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((o_ctrl) as *const core::ffi::c_void)); } } else { { kvfree(((o_ctrl) as *const core::ffi::c_void)); } });
}

// source line 357
unsafe extern "C" fn cam_ois_i2c_driver_probe(mut client: *mut i2c_client) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((client) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client))) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_i2c_driver_probe\0".as_ptr()) as *const u8), (363 as i32), ((b"Invalid Args client: %pK\0".as_ptr()) as *const u8), client);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(i2c_check_functionality((*(client)).adapter, (((1 as i32)) as u32)))) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_i2c_driver_probe\0".as_ptr()) as *const u8), (369 as i32), ((b"%s :: i2c_check_functionality failed\0".as_ptr()) as *const u8), (((&raw mut (*(client)).name)) as *mut u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_i2c_driver_probe\0".as_ptr()) as *const u8), (373 as i32), ((b"Adding sensor ois component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(client)).dev)) as *mut device), (((&raw const (cam_ois_i2c_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_i2c_driver_probe\0".as_ptr()) as *const u8), (376 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ois_i2c_driver_remove(mut client: *mut i2c_client) {
    component_del((((&raw mut (*(client)).dev)) as *mut device), (((&raw const (cam_ois_i2c_component_ops))) as *const component_ops));
}

// source line 421
unsafe extern "C" fn cam_ois_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut o_ctrl: *mut cam_ois_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_ctrl_t);
    let mut soc_private: *mut cam_ois_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_soc_private);
    let mut i3c_i2c_target: bool = false;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_free_o_ctrl: {
        '__lbl_free_cci_client: {
            '__lbl_free_soc: {
                '__lbl_unreg_subdev: {
                    rc = (0 as i32);
                    o_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_ctrl_t);
                    soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_soc_private);
                    pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                    microsec = (0 as i64);
                    i = (0 as i32);
                    ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                    i3c_i2c_target = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"i3c-i2c-target\0".as_ptr()) as *const u8));
                    if i3c_i2c_target {
                        return (0 as i32);
                    }
                    o_ctrl = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((5136u64), (3264 as u32), ((b"cam_ois_component_bind\0".as_ptr()) as *const u8), (438 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((5136u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((5136u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_ois_ctrl_t);
                    if (!(!(o_ctrl).is_null())) {
                        return ((12 as i32)).wrapping_neg();
                    }
                    ((*(o_ctrl)).soc_info).pdev = pdev;
                    (*(o_ctrl)).pdev = pdev;
                    ((*(o_ctrl)).soc_info).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                    ((*(o_ctrl)).soc_info).dev_name = (*(pdev)).name;
                    (*(o_ctrl)).ois_device_type = (((1 as i32)) as u32);
                    ((*(o_ctrl)).io_master_info).master_type = (1 as i32);
                    ((*(o_ctrl)).io_master_info).cci_client = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((40u64), (3264 as u32), ((b"cam_ois_component_bind\0".as_ptr()) as *const u8), (451 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((40u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((40u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_sensor_cci_client);
                    if (!(!(((*(o_ctrl)).io_master_info).cci_client).is_null())) {
                        break '__lbl_free_o_ctrl;
                    }
                    soc_private = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((104u64), (3264 as u32), ((b"cam_ois_component_bind\0".as_ptr()) as *const u8), (456 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((104u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((104u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } })) as *mut cam_ois_soc_private);
                    if (!(!(soc_private).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_cci_client;
                    }
                    ((*(o_ctrl)).soc_info).soc_private = ((soc_private) as *mut core::ffi::c_void);
                    ((*(soc_private)).power_info).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                    {
                        __mutex_init((((&raw mut (*(o_ctrl)).ois_mutex)) as *mut mutex), ((b"&(o_ctrl->ois_mutex)\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                    }
                    rc = cam_ois_driver_soc_init(o_ctrl);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_component_bind\0".as_ptr()) as *const u8), (466 as i32), ((b"failed: soc init rc %d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_free_soc;
                    }
                    rc = cam_ois_init_subdev_param(o_ctrl);
                    if (rc) != 0 {
                        break '__lbl_free_soc;
                    }
                    rc = cam_ois_update_i2c_info(o_ctrl, (((&raw mut (*(soc_private)).i2c_info)) as *mut cam_ois_i2c_info_t));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_component_bind\0".as_ptr()) as *const u8), (476 as i32), ((b"failed: to update i2c info rc %d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_unreg_subdev;
                    }
                    ((*(o_ctrl)).bridge_intf).device_hdl = ((1 as i32)).wrapping_neg();
                    ((*(o_ctrl)).fw_store).fw_count = (0 as i32);
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                            (*((((&raw mut ((*(o_ctrl)).fw_store).fw_name)) as *mut *mut u8)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                            (*((((&raw mut ((*(o_ctrl)).fw_store).fw)) as *mut *mut firmware)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware);
                        }
                    }
                    INIT_LIST_HEAD((((&raw mut ((*(o_ctrl)).i2c_parklens_data).list_head)) as *mut list_head));
                    parklens_atomic_set((((&raw mut ((*(o_ctrl)).parklens_ctrl).parklens_opcode)) as *mut atomic_t), (0 as i32));
                    parklens_atomic_set((((&raw mut ((*(o_ctrl)).parklens_ctrl).exit_result)) as *mut atomic_t), (0 as i32));
                    parklens_atomic_set((((&raw mut ((*(o_ctrl)).parklens_ctrl).parklens_state)) as *mut atomic_t), (0 as i32));
                    ((*(o_ctrl)).parklens_ctrl).parklens_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
                    cam_sensor_module_add_i2c_device(((o_ctrl) as *mut core::ffi::c_void), (3 as i32));
                    platform_set_drvdata(pdev, ((o_ctrl) as *mut core::ffi::c_void));
                    (*(o_ctrl)).cam_ois_state = (0 as u32);
                    ((*((((&raw mut (g_i3c_ois_data))) as *mut cam_i3c_ois_data)).wrapping_offset((((*(o_ctrl)).soc_info).index) as isize))).o_ctrl = o_ctrl;
                    init_completion((((&raw mut ((*((((&raw mut (g_i3c_ois_data))) as *mut cam_i3c_ois_data)).wrapping_offset((((*(o_ctrl)).soc_info).index) as isize))).probe_complete)) as *mut completion));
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
                    { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_ois_component_bind\0".as_ptr()) as *const u8), (509 as i32), ((b"Component %s bound successfully\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
                    rc = cam_cci_dev_create_debugfs_entry((((&raw mut (*(o_ctrl)).device_name)) as *mut u8), ((*(o_ctrl)).soc_info).index, ((b"cam-ois\0".as_ptr()) as *mut u8), (((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), (*(o_ctrl)).cci_i2c_master, (((&raw mut (*(o_ctrl)).cci_debug)) as *mut *mut core::ffi::c_void));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_component_bind\0".as_ptr()) as *const u8), (517 as i32), ((b"debugfs creation failed\0".as_ptr()) as *const u8));
 };
                        rc = (0 as i32);
                    }
                    return rc;
                } // label: unreg_subdev
                cam_unregister_subdev((((&raw mut (*(o_ctrl)).v4l2_dev_str)) as *mut cam_subdev));
            } // label: free_soc
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((soc_private) as *const core::ffi::c_void)); } } else { { kvfree(((soc_private) as *const core::ffi::c_void)); } });
        } // label: free_cci_client
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(o_ctrl)).io_master_info).cci_client) as *const core::ffi::c_void)); } } else { { kvfree(((((*(o_ctrl)).io_master_info).cci_client) as *const core::ffi::c_void)); } });
    } // label: free_o_ctrl
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((o_ctrl) as *const core::ffi::c_void)); } } else { { kvfree(((o_ctrl) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 534
unsafe extern "C" fn cam_ois_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut i: i32 = 0 as i32;
    let mut o_ctrl: *mut cam_ois_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_ctrl_t);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut i3c_i2c_target: bool = false;
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    i3c_i2c_target = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"i3c-i2c-target\0".as_ptr()) as *const u8));
    if i3c_i2c_target {
        return;
    }
    o_ctrl = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut cam_ois_ctrl_t);
    if (!(!(o_ctrl).is_null())) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_component_unbind\0".as_ptr()) as *const u8), (549 as i32), ((b"ois device is NULL\0".as_ptr()) as *const u8));
 };
        return;
    }
    { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_ois_component_unbind\0".as_ptr()) as *const u8), (553 as i32), ((b"platform driver remove invoked\0".as_ptr()) as *const u8));
 };
    soc_info = (((&raw mut (*(o_ctrl)).soc_info)) as *mut cam_hw_soc_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).num_clk))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize))).is_null())) {
                { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_component_unbind\0".as_ptr()) as *const u8), (558 as i32), ((b"%s handle is NULL skip put\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                continue '__kf_loop_1;
            }
            devm_clk_put((*(soc_info)).dev, (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)));
        }
    }
    mutex_lock((((&raw mut (*(o_ctrl)).ois_mutex)) as *mut mutex));
    cam_ois_shutdown(o_ctrl);
    mutex_unlock((((&raw mut (*(o_ctrl)).ois_mutex)) as *mut mutex));
    cam_unregister_subdev((((&raw mut (*(o_ctrl)).v4l2_dev_str)) as *mut cam_subdev));
    cam_cci_dev_remove_debugfs_entry((*(o_ctrl)).cci_debug);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(o_ctrl)).soc_info).soc_private) as *const core::ffi::c_void)); } } else { { kvfree(((((*(o_ctrl)).soc_info).soc_private) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(o_ctrl)).io_master_info).cci_client) as *const core::ffi::c_void)); } } else { { kvfree(((((*(o_ctrl)).io_master_info).cci_client) as *const core::ffi::c_void)); } });
    platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    v4l2_set_subdevdata((((&raw mut ((*(o_ctrl)).v4l2_dev_str).sd)) as *mut v4l2_subdev), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((o_ctrl) as *const core::ffi::c_void)); } } else { { kvfree(((o_ctrl) as *const core::ffi::c_void)); } });
}

// source line 584
unsafe extern "C" fn cam_ois_platform_driver_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_platform_driver_probe\0".as_ptr()) as *const u8), (589 as i32), ((b"Adding OIS Sensor component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_ois_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_platform_driver_probe\0".as_ptr()) as *const u8), (592 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 597
unsafe extern "C" fn cam_ois_platform_driver_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_ois_component_ops))) as *const component_ops));
}

// source line 643
unsafe extern "C" fn cam_ois_i3c_driver_probe(mut client: *mut i3c_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut o_ctrl: *mut cam_ois_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_ctrl_t);
    let mut index: u32 = 0 as u32;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (!(!(client).is_null())) {
        { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_ois_i3c_driver_probe\0".as_ptr()) as *const u8), (651 as i32), ((b"Null Client pointer\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    dev = (((&raw mut (*(client)).dev)) as *mut device);
    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_i3c_driver_probe\0".as_ptr()) as *const u8), (657 as i32), ((b"Probe for I3C Slave %s\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)));
 };
}
 };
    rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_i3c_driver_probe\0".as_ptr()) as *const u8), (661 as i32), ((b"device %s failed to read cell-index\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)));
 };
        return rc;
    }
    if ((index) >= ((((16 as i32)) as u32))) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_i3c_driver_probe\0".as_ptr()) as *const u8), (666 as i32), ((b"Invalid Cell-Index: %u for %s\0".as_ptr()) as *const u8), index, dev_name(((dev) as *const device)));
 };
        return ((22 as i32)).wrapping_neg();
    }
    o_ctrl = ((*((((&raw mut (g_i3c_ois_data))) as *mut cam_i3c_ois_data)).wrapping_offset((index) as isize))).o_ctrl;
    if (!(!(o_ctrl).is_null())) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_i3c_driver_probe\0".as_ptr()) as *const u8), (673 as i32), ((b"o_ctrl is null. I3C Probe before platfom driver probe for %s\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cam_sensor_utils_parse_pm_ctrl_flag((*(dev)).of_node, (((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master));
    { cam_print_log((3 as i32), (5 as i32), (3 as i32), ((b"cam_ois_i3c_driver_probe\0".as_ptr()) as *const u8), (681 as i32), ((b"master: %d (1-CCI, 2-I2C, 3-SPI, 4-I3C) pm_ctrl_client_enable: %d\0".as_ptr()) as *const u8), ((*(o_ctrl)).io_master_info).master_type, (((*(((*(o_ctrl)).io_master_info).qup_client)).pm_ctrl_client_enable) as i32));
 };
    (*(((*(o_ctrl)).io_master_info).qup_client)).i3c_client = client;
    (*(((*(o_ctrl)).io_master_info).qup_client)).i3c_wait_for_hotjoin = ((0 as i32)) != 0;
    complete_all((((&raw mut ((*((((&raw mut (g_i3c_ois_data))) as *mut cam_i3c_ois_data)).wrapping_offset((index) as isize))).probe_complete)) as *mut completion));
    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_i3c_driver_probe\0".as_ptr()) as *const u8), (688 as i32), ((b"I3C Probe Finished for %s\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)));
 };
}
 };
    return rc;
}

// source line 693
unsafe extern "C" fn cam_i3c_driver_remove(mut client: *mut i3c_device) {
    let mut rc: i32 = (0 as i32);
    let mut index: u32 = 0 as u32;
    let mut o_ctrl: *mut cam_ois_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_ctrl_t);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (!(!(client).is_null())) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_i3c_driver_remove\0".as_ptr()) as *const u8), (701 as i32), ((b"I3C Driver Remove: Invalid input args\0".as_ptr()) as *const u8));
 };
        return;
    }
    dev = (((&raw mut (*(client)).dev)) as *mut device);
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_i3c_driver_remove\0".as_ptr()) as *const u8), (707 as i32), ((b"driver remove for I3C Slave %s\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)));
 };
}
 };
    rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_i3c_driver_remove\0".as_ptr()) as *const u8), (711 as i32), ((b"device %s failed to read cell-index\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)));
 };
        return;
    }
    if ((index) >= ((((16 as i32)) as u32))) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_i3c_driver_remove\0".as_ptr()) as *const u8), (716 as i32), ((b"Invalid Cell-Index: %u for %s\0".as_ptr()) as *const u8), index, dev_name(((dev) as *const device)));
 };
        return;
    }
    o_ctrl = ((*((((&raw mut (g_i3c_ois_data))) as *mut cam_i3c_ois_data)).wrapping_offset((index) as isize))).o_ctrl;
    if (!(!(o_ctrl).is_null())) {
        { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_i3c_driver_remove\0".as_ptr()) as *const u8), (723 as i32), ((b"S_ctrl is null. I3C Probe before platfom driver probe for %s\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)));
 };
        return;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_i3c_driver_remove\0".as_ptr()) as *const u8), (728 as i32), ((b"I3C remove invoked for %s\0".as_ptr()) as *const u8), (if !(client).is_null() { dev_name((((((&raw mut (*(client)).dev)) as *mut device)) as *const device)) } else { ((b"none\0".as_ptr()) as *const u8) }));
 };
}
 };
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(o_ctrl)).io_master_info).qup_client) as *const core::ffi::c_void)); } } else { { kvfree(((((*(o_ctrl)).io_master_info).qup_client) as *const core::ffi::c_void)); } });
    ((*(o_ctrl)).io_master_info).qup_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_qup_client);
}

// source line 787
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ois_driver_init() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dev: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut num_entries: i32 = 0 as i32;
    '__lbl_i2c_register_err: {
        '__lbl_i3c_register_err: {
            rc = (0 as i32);
            num_entries = (0 as i32);
            rc = __platform_driver_register((((&raw mut (cam_ois_platform_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_driver_init\0".as_ptr()) as *const u8), (795 as i32), ((b"platform_driver_register failed rc = %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            rc = i2c_register_driver((((&raw mut (__this_module))) as *mut module), (((&raw mut (cam_ois_i2c_driver))) as *mut i2c_driver));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_driver_init\0".as_ptr()) as *const u8), (801 as i32), ((b"i2c_add_driver failed rc = %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_i2c_register_err;
            }
            memset((((((&raw mut (ois_i3c_id))) as *mut i3c_device_id)) as *mut core::ffi::c_void), (0 as i32), (528 as u64));
            dev = of_find_node_by_path(((b"/soc/qcom,cam-i3c-id-table\0".as_ptr()) as *const u8));
            if (!(!(dev).is_null())) {
                { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_driver_init\0".as_ptr()) as *const u8), (809 as i32), ((b"Couldnt Find the i3c-id-table dev node\0".as_ptr()) as *const u8));
 };
}
 };
                return (0 as i32);
            }
            rc = cam_sensor_count_elems_i3c_device_id(dev, (((&raw mut (num_entries))) as *mut i32), ((b"i3c-ois-id-table\0".as_ptr()) as *mut u8));
            if (rc) != 0 {
                return (0 as i32);
            }
            rc = cam_sensor_fill_i3c_device_id(dev, num_entries, ((b"i3c-ois-id-table\0".as_ptr()) as *mut u8), (((&raw mut (ois_i3c_id))) as *mut i3c_device_id));
            if (rc) != 0 {
                break '__lbl_i3c_register_err;
            }
            rc = i3c_driver_register_with_owner((((&raw mut (cam_ois_i3c_driver))) as *mut i3c_driver), (((&raw mut (__this_module))) as *mut module));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_driver_init\0".as_ptr()) as *const u8), (825 as i32), ((b"i3c_driver registration failed, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_i3c_register_err;
            }
            return (0 as i32);
        } // label: i3c_register_err
        i2c_del_driver((((&raw mut (cam_ois_i2c_driver))) as *mut i2c_driver));
    } // label: i2c_register_err
    platform_driver_unregister((((&raw mut (cam_ois_platform_driver))) as *mut platform_driver));
    return rc;
    0 as i32
}

// source line 839
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ois_driver_exit() {
    let mut dev: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    platform_driver_unregister((((&raw mut (cam_ois_platform_driver))) as *mut platform_driver));
    i2c_del_driver((((&raw mut (cam_ois_i2c_driver))) as *mut i2c_driver));
    dev = of_find_node_by_path(((b"/soc/qcom,cam-i3c-id-table\0".as_ptr()) as *const u8));
    if (!(!(dev).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_ois_driver_exit\0".as_ptr()) as *const u8), (848 as i32), ((b"Couldnt Find the i3c-id-table dev node\0".as_ptr()) as *const u8));
 };
}
 };
        return;
    }
    i3c_driver_unregister((((&raw mut (cam_ois_i3c_driver))) as *mut i3c_driver));
}

