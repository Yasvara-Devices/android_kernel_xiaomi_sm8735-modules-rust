// ===========================================================================
// LAYER 1: Module Core Logic — cam_flash_dev
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_flash/cam_flash_dev.c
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
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cam_flash_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 99u8;
__init[0].compatible[6] = 97u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 101u8;
__init[0].compatible[9] = 114u8;
__init[0].compatible[10] = 97u8;
__init[0].compatible[11] = 45u8;
__init[0].compatible[12] = 102u8;
__init[0].compatible[13] = 108u8;
__init[0].compatible[14] = 97u8;
__init[0].compatible[15] = 115u8;
__init[0].compatible[16] = 104u8;
__init[0].data = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
__init } };
    pub static mut cam_flash_subdev_core_ops: v4l2_subdev_core_ops = unsafe { { let mut __init: v4l2_subdev_core_ops = core::mem::zeroed();
__init.ioctl = Some(cam_flash_subdev_ioctl);
__init } };
    pub static mut cam_flash_subdev_ops: v4l2_subdev_ops = unsafe { { let mut __init: v4l2_subdev_ops = core::mem::zeroed();
__init.core = (((((&raw mut (cam_flash_subdev_core_ops))) as *mut v4l2_subdev_core_ops)) as *const v4l2_subdev_core_ops);
__init } };
    pub static cam_flash_internal_ops: v4l2_subdev_internal_ops = unsafe { { let mut __init: v4l2_subdev_internal_ops = core::mem::zeroed();
__init.close = Some(cam_flash_subdev_close);
__init } };
    pub static cam_flash_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_flash_component_bind);
__init.unbind = Some(cam_flash_component_unbind);
__init } };
    pub static cam_flash_i2c_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_flash_i2c_component_bind);
__init.unbind = Some(cam_flash_i2c_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_flash_platform_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_flash_platform_probe);
__init.remove = Some(cam_flash_platform_remove);
__init.driver.name = ((b"CAM-FLASH-DRIVER\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_flash_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cam_flash_i2c_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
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
__init[0].compatible[13] = 102u8;
__init[0].compatible[14] = 108u8;
__init[0].compatible[15] = 97u8;
__init[0].compatible[16] = 115u8;
__init[0].compatible[17] = 104u8;
__init[0].data = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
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
__init[0].name[8] = 102u8;
__init[0].name[9] = 108u8;
__init[0].name[10] = 97u8;
__init[0].name[11] = 115u8;
__init[0].name[12] = 104u8;
__init[0].driver_data = (0 as u64);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_flash_i2c_driver: i2c_driver = unsafe { { let mut __init: i2c_driver = core::mem::zeroed();
__init.id_table = (((&raw const (i2c_id))) as *const i2c_device_id);
__init.probe = Some(cam_flash_i2c_driver_probe);
__init.remove = Some(cam_flash_i2c_driver_remove);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.name = ((b"cam-i2c-flash\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (cam_flash_i2c_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::cam_flash_dt_match;
use __globals::cam_flash_subdev_core_ops;
use __globals::cam_flash_subdev_ops;
use __globals::cam_flash_internal_ops;
use __globals::cam_flash_component_ops;
use __globals::cam_flash_i2c_component_ops;
pub use __globals::cam_flash_platform_driver;
use __globals::cam_flash_i2c_dt_match;
use __globals::i2c_id;
pub use __globals::cam_flash_i2c_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_camera__of__cam_flash_dt_match\n.set __mod_device_table__kmod_camera__of__cam_flash_dt_match, cam_flash_dt_match\n.type __mod_device_table__kmod_camera__of__cam_flash_dt_match, %object\n.size __mod_device_table__kmod_camera__of__cam_flash_dt_match, 400");
core::arch::global_asm!(".globl __mod_device_table__kmod_camera__of__cam_flash_i2c_dt_match\n.set __mod_device_table__kmod_camera__of__cam_flash_i2c_dt_match, cam_flash_i2c_dt_match\n.type __mod_device_table__kmod_camera__of__cam_flash_i2c_dt_match, %object\n.size __mod_device_table__kmod_camera__of__cam_flash_i2c_dt_match, 400");

// source line 16
unsafe extern "C" fn cam_flash_driver_cmd(mut fctrl: *mut cam_flash_ctrl, mut arg: *mut core::ffi::c_void, mut soc_private: *mut cam_flash_private_soc) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cmd: *mut cam_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
    let mut flash_acq_dev: cam_sensor_acquire_dev = core::mem::zeroed::<cam_sensor_acquire_dev>();
    let mut bridge_params: cam_create_dev_hdl = core::mem::zeroed::<cam_create_dev_hdl>();
    let mut flash_cap: cam_flash_query_cap_info = core::mem::zeroed::<cam_flash_query_cap_info>();
    '__lbl_release_mutex: {
        rc = (0 as i32);
        i = (0 as i32);
        cmd = ((arg) as *mut cam_control);
        if (((!(!(fctrl).is_null()))) || ((!(!(arg).is_null())))) {
            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (25 as i32), ((b"fctrl/arg is NULL with arg:%pK fctrl%pK\0".as_ptr()) as *const u8), fctrl, arg);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(cmd)).handle_type) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (31 as i32), ((b"Invalid handle type: %d\0".as_ptr()) as *const u8), (*(cmd)).handle_type);
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(fctrl)).flash_mutex)) as *mut mutex));
        match (((*(cmd)).op_code) as i128) {
            258 => '__kf_sw_1: {
                {
                    if (((*(fctrl)).flash_state) != ((0 as u32))) {
                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (44 as i32), ((b"Cannot apply Acquire dev: Prev state: %d\0".as_ptr()) as *const u8), (*(fctrl)).flash_state);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_release_mutex;
                    }
                    if ((((*(fctrl)).bridge_intf).device_hdl) != (((1 as i32)).wrapping_neg())) {
                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (50 as i32), ((b"Device is already acquired\0".as_ptr()) as *const u8));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_release_mutex;
                    }
                    rc = ((copy_from_user((((((&raw mut (flash_acq_dev))) as *mut cam_sensor_acquire_dev)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) as i32);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (59 as i32), ((b"Failed Copying from User\0".as_ptr()) as *const u8));
 };
                        break '__lbl_release_mutex;
                    }
                    (bridge_params).session_hdl = ((core::ptr::read_unaligned(((&raw mut (flash_acq_dev).session_handle)) as *const u32)) as i32);
                    (bridge_params).ops = (((((&raw mut ((*(fctrl)).bridge_intf).ops)) as *mut cam_req_mgr_kmd_ops)) as *mut core::ffi::c_void);
                    (bridge_params).v4l2_sub_dev_flag = (0 as i32);
                    (bridge_params).media_entity_flag = (0 as i32);
                    (bridge_params).r#priv = ((fctrl) as *mut core::ffi::c_void);
                    (bridge_params).dev_id = (((12 as i32)) as u64);
                    core::ptr::write_unaligned(((&raw mut (flash_acq_dev).device_handle)) as *mut u32, ((cam_create_device_hdl((((&raw mut (bridge_params))) as *mut cam_create_dev_hdl))) as u32));
                    if ((core::ptr::read_unaligned(((&raw mut (flash_acq_dev).device_handle)) as *const u32)) <= ((0 as u32))) {
                        rc = ((14 as i32)).wrapping_neg();
                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (74 as i32), ((b"Can not create device handle\0".as_ptr()) as *const u8));
 };
                        break '__lbl_release_mutex;
                    }
                    ((*(fctrl)).bridge_intf).device_hdl = ((core::ptr::read_unaligned(((&raw mut (flash_acq_dev).device_handle)) as *const u32)) as i32);
                    ((*(fctrl)).bridge_intf).session_hdl = ((core::ptr::read_unaligned(((&raw mut (flash_acq_dev).session_handle)) as *const u32)) as i32);
                    rc = ((copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (flash_acq_dev))) as *mut cam_sensor_acquire_dev)) as *const core::ffi::c_void), (24u64))) as i32);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (87 as i32), ((b"Failed Copy to User with rc = %d\0".as_ptr()) as *const u8), rc);
 };
                        rc = ((14 as i32)).wrapping_neg();
                        break '__lbl_release_mutex;
                    }
                    (*(fctrl)).flash_state = (((1 as i32)) as u32);
                    { cam_print_log((3 as i32), (12 as i32), (3 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (94 as i32), ((b"CAM_ACQUIRE_DEV for dev_hdl: 0x%x\0".as_ptr()) as *const u8), ((*(fctrl)).bridge_intf).device_hdl);
 };
                    break '__kf_sw_1;
                }
            },
            262 => '__kf_sw_1: {
                {
                    { cam_print_log((3 as i32), (12 as i32), (3 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (99 as i32), ((b"CAM_RELEASE_DEV for dev_hdl: 0x%x\0".as_ptr()) as *const u8), ((*(fctrl)).bridge_intf).device_hdl);
 };
                    if (((((*(fctrl)).flash_state) == ((0 as u32)))) || ((((*(fctrl)).flash_state) == ((((3 as i32)) as u32))))) {
                        { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (104 as i32), ((b"Wrong state for Release dev: Prev state:%d\0".as_ptr()) as *const u8), (*(fctrl)).flash_state);
 };
                    }
                    if ((((((*(fctrl)).bridge_intf).device_hdl) == (((1 as i32)).wrapping_neg()))) && ((((*(fctrl)).flash_state) == ((((1 as i32)) as u32))))) {
                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (112 as i32), ((b"Invalid Handle: Link Hdl: %d device hdl: %d\0".as_ptr()) as *const u8), ((*(fctrl)).bridge_intf).device_hdl, ((*(fctrl)).bridge_intf).link_hdl);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_release_mutex;
                    }
                    if ((((*(fctrl)).bridge_intf).link_hdl) != (((1 as i32)).wrapping_neg())) {
                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (121 as i32), ((b"Device [%d] still active on link 0x%x\0".as_ptr()) as *const u8), (*(fctrl)).flash_state, ((*(fctrl)).bridge_intf).link_hdl);
 };
                        rc = ((11 as i32)).wrapping_neg();
                        break '__lbl_release_mutex;
                    }
                    if (((((*(fctrl)).flash_state) == ((((2 as i32)) as u32)))) || ((((*(fctrl)).flash_state) == ((((3 as i32)) as u32))))) {
                        ((((*(fctrl)).func_tbl).flush_req).unwrap_unchecked())(fctrl, (0 as u32), (0 as u64));
                    }
                    if (cam_flash_release_dev(fctrl)) != 0 {
                        { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (132 as i32), ((b"Failed in destroying the device Handle\0".as_ptr()) as *const u8));
 };
                    }
                    if (((*(fctrl)).func_tbl).power_ops).is_some() {
                        if (((((*(fctrl)).func_tbl).power_ops).unwrap_unchecked())(fctrl, ((0 as i32)) != 0)) != 0 {
                            { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (136 as i32), ((b"Power Down Failed\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    (*(fctrl)).flash_state = (0 as u32);
                    break '__kf_sw_1;
                }
            },
            257 => '__kf_sw_1: {
                {
                    flash_cap = { let mut __init: cam_flash_query_cap_info = core::mem::zeroed();
__init.slot_info = (0 as u32);
__init };
                    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (145 as i32), ((b"CAM_QUERY_CAP\0".as_ptr()) as *const u8));
 };
}
 };
                    core::ptr::write_unaligned(((&raw mut (flash_cap).slot_info)) as *mut u32, ((*(fctrl)).soc_info).index);
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(fctrl)).flash_num_sources))) { break '__kf_loop_2; }
                            (*((((&raw mut (flash_cap).max_current_flash)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(soc_private)).flash_max_current)) as *mut u32)).wrapping_offset((i) as isize));
                            (*((((&raw mut (flash_cap).max_duration_flash)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(soc_private)).flash_max_duration)) as *mut u32)).wrapping_offset((i) as isize));
                        }
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(fctrl)).torch_num_sources))) { break '__kf_loop_3; }
                            (*((((&raw mut (flash_cap).max_current_torch)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(soc_private)).torch_max_current)) as *mut u32)).wrapping_offset((i) as isize));
                        }
                    }
                    if (copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (flash_cap))) as *mut cam_flash_query_cap_info)) as *const core::ffi::c_void), (28u64))) != 0 {
                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (160 as i32), ((b"Failed Copy to User\0".as_ptr()) as *const u8));
 };
                        rc = ((14 as i32)).wrapping_neg();
                        break '__lbl_release_mutex;
                    }
                    break '__kf_sw_1;
                }
            },
            259 => '__kf_sw_1: {
                {
                    { cam_print_log((3 as i32), (12 as i32), (3 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (168 as i32), ((b"CAM_START_DEV for dev_hdl: 0x%x\0".as_ptr()) as *const u8), ((*(fctrl)).bridge_intf).device_hdl);
 };
                    if (((((*(fctrl)).flash_state) == ((0 as u32)))) || ((((*(fctrl)).flash_state) == ((((3 as i32)) as u32))))) {
                        { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (173 as i32), ((b"Cannot apply Start Dev: Prev state: %d\0".as_ptr()) as *const u8), (*(fctrl)).flash_state);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_release_mutex;
                    }
                    (*(fctrl)).flash_state = (((3 as i32)) as u32);
                    break '__kf_sw_1;
                }
            },
            260 => '__kf_sw_1: {
                {
                    { cam_print_log((3 as i32), (12 as i32), (3 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (183 as i32), ((b"CAM_STOP_DEV ENTER for dev_hdl: 0x%x\0".as_ptr()) as *const u8), ((*(fctrl)).bridge_intf).device_hdl);
 };
                    if (((*(fctrl)).flash_state) != ((((3 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (12 as i32), (2 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (187 as i32), ((b"Cannot apply Stop dev: Prev state is: %d\0".as_ptr()) as *const u8), (*(fctrl)).flash_state);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_release_mutex;
                    }
                    ((((*(fctrl)).func_tbl).flush_req).unwrap_unchecked())(fctrl, (0 as u32), (0 as u64));
                    (*(fctrl)).last_flush_req = (0 as u32);
                    cam_flash_off(fctrl);
                    (*(fctrl)).flash_state = (((1 as i32)) as u32);
                    break '__kf_sw_1;
                }
            },
            261 => '__kf_sw_1: {
                {
                    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (199 as i32), ((b"CAM_CONFIG_DEV\0".as_ptr()) as *const u8));
 };
}
 };
                    rc = ((((*(fctrl)).func_tbl).parser).unwrap_unchecked())(fctrl, arg);
                    if (rc) != 0 {
                        if ((rc) == (((53 as i32)).wrapping_neg())) {
                            { cam_print_log((3 as i32), (12 as i32), (3 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (204 as i32), ((b"Failed Flash Config: rc=%d\n, it has been flushed\0".as_ptr()) as *const u8), rc);
 };
                        } else {
                            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (206 as i32), ((b"Failed Flash Config: rc=%d\n\0".as_ptr()) as *const u8), rc);
 };
                        }
                        break '__lbl_release_mutex;
                    }
                    break '__kf_sw_1;
                }
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_driver_cmd\0".as_ptr()) as *const u8), (212 as i32), ((b"Invalid Opcode: %d\0".as_ptr()) as *const u8), (*(cmd)).op_code);
 };
                rc = ((22 as i32)).wrapping_neg();
            },
        }
    } // label: release_mutex
    mutex_unlock((((&raw mut (*(fctrl)).flash_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 221
unsafe extern "C" fn cam_flash_init_default_params(mut fctrl: *mut cam_flash_ctrl) -> i32 {
    if (!(!(fctrl).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_init_default_params\0".as_ptr()) as *const u8), (226 as i32), ((b"failed: invalid params fctrl %pK\0".as_ptr()) as *const u8), fctrl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_init_default_params\0".as_ptr()) as *const u8), (231 as i32), ((b"master_type: %d\0".as_ptr()) as *const u8), ((*(fctrl)).io_master_info).master_type);
 };
}
 };
    if ((((*(fctrl)).io_master_info).master_type) == ((1 as i32))) {
        ((*(fctrl)).io_master_info).cci_client = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((40u64), (3264 as u32), ((b"cam_flash_init_default_params\0".as_ptr()) as *const u8), (235 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((40u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((40u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sensor_cci_client);
        if (!(!(((*(fctrl)).io_master_info).cci_client).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
    } else {
        if ((((*(fctrl)).io_master_info).master_type) == ((2 as i32))) {
            if (!(!(((*(fctrl)).io_master_info).qup_client).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
        } else {
            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_init_default_params\0".as_ptr()) as *const u8), (243 as i32), ((b"Invalid master / Master type Not supported\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 255
unsafe extern "C" fn cam_flash_subdev_close_internal(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut fctrl: *mut cam_flash_ctrl = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_flash_ctrl);
    if (!(!(fctrl).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_subdev_close_internal\0".as_ptr()) as *const u8), (262 as i32), ((b"Flash ctrl ptr is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(fctrl)).flash_mutex)) as *mut mutex));
    cam_flash_shutdown(fctrl);
    mutex_unlock((((&raw mut (*(fctrl)).flash_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 273
unsafe extern "C" fn cam_flash_subdev_close(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_subdev_fh) -> i32 {
    let mut crm_active: bool = cam_req_mgr_is_open();
    if crm_active {
        { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_subdev_close\0".as_ptr()) as *const u8), (279 as i32), ((b"CRM is ACTIVE, close should be from CRM\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    return cam_flash_subdev_close_internal(sd, fh);
}

// source line 286
unsafe extern "C" fn cam_flash_subdev_ioctl(mut sd: *mut v4l2_subdev, mut cmd: u32, mut arg: *mut core::ffi::c_void) -> i64 {
    let mut rc: i32 = (0 as i32);
    let mut fctrl: *mut cam_flash_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_ctrl);
    let mut soc_private: *mut cam_flash_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_private_soc);
    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_subdev_ioctl\0".as_ptr()) as *const u8), (293 as i32), ((b"Enter\0".as_ptr()) as *const u8));
 };
}
 };
    fctrl = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_flash_ctrl);
    if (!(!(fctrl).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_subdev_ioctl\0".as_ptr()) as *const u8), (297 as i32), ((b"Flash ctrl ptr is NULL\0".as_ptr()) as *const u8));
 };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    soc_private = ((((*(fctrl)).soc_info).soc_private) as *mut cam_flash_private_soc);
    match ((cmd) as i128) {
        3222820544 => '__kf_sw_1: {
            {
                rc = cam_flash_driver_cmd(fctrl, arg, soc_private);
                if (rc) != 0 {
                    if ((rc) == (((53 as i32)).wrapping_neg())) {
                        { cam_print_log((3 as i32), (12 as i32), (3 as i32), ((b"cam_flash_subdev_ioctl\0".as_ptr()) as *const u8), (309 as i32), ((b"Failed in driver cmd: %d, it has been flushed\0".as_ptr()) as *const u8), rc);
 };
                    } else {
                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_subdev_ioctl\0".as_ptr()) as *const u8), (312 as i32), ((b"Failed in driver cmd: %d\0".as_ptr()) as *const u8), rc);
 };
                    }
                }
                break '__kf_sw_1;
            }
        },
        263 => '__kf_sw_1: {
            if (!(cam_req_mgr_is_shutdown())) {
                { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_flash_subdev_ioctl\0".as_ptr()) as *const u8), (318 as i32), ((b"SD shouldn't come from user space\0".as_ptr()) as *const u8));
 };
                return (0 as i64);
            }
            rc = cam_flash_subdev_close_internal(sd, (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_subdev_fh));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_subdev_ioctl\0".as_ptr()) as *const u8), (325 as i32), ((b"Invalid ioctl cmd type\0".as_ptr()) as *const u8));
 };
            rc = ((515 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_subdev_ioctl\0".as_ptr()) as *const u8), (330 as i32), ((b"Exit\0".as_ptr()) as *const u8));
 };
}
 };
    return ((rc) as i64);
}

// source line 392
unsafe extern "C" fn cam_flash_init_subdev(mut fctrl: *mut cam_flash_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    sized_strscpy((((&raw mut (*(fctrl)).device_name)) as *mut u8), ((b"cam-flash\0".as_ptr()) as *const u8), (20 as u64));
    ((*(fctrl)).v4l2_dev_str).internal_ops = (((&raw const (cam_flash_internal_ops))) as *const v4l2_subdev_internal_ops);
    ((*(fctrl)).v4l2_dev_str).ops = (((((&raw mut (cam_flash_subdev_ops))) as *mut v4l2_subdev_ops)) as *const v4l2_subdev_ops);
    ((*(fctrl)).v4l2_dev_str).name = ((b"cam-flash-dev\0".as_ptr()) as *mut u8);
    ((*(fctrl)).v4l2_dev_str).sd_flags = (12 as u32);
    ((*(fctrl)).v4l2_dev_str).ent_function = (((65547 as i32)) as u32);
    ((*(fctrl)).v4l2_dev_str).token = ((fctrl) as *mut core::ffi::c_void);
    ((*(fctrl)).v4l2_dev_str).close_seq_prior = (((1 as i32)) as u32);
    rc = cam_register_subdev((((&raw mut (*(fctrl)).v4l2_dev_str)) as *mut cam_subdev));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_init_subdev\0".as_ptr()) as *const u8), (410 as i32), ((b"Fail to create subdev with %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 415
unsafe extern "C" fn cam_flash_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut fctrl: *mut cam_flash_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_ctrl);
    let mut of_parent: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut i3c_i2c_target: bool = false;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_free_resource: {
        '__lbl_free_cci_resource: {
            rc = (0 as i32);
            i = (0 as i32);
            fctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_ctrl);
            of_parent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
            pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
            microsec = (0 as i64);
            ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
            { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_component_bind\0".as_ptr()) as *const u8), (427 as i32), ((b"Binding flash component\0".as_ptr()) as *const u8));
 };
}
 };
            if (!(!(((*(pdev)).dev).of_node).is_null())) {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_component_bind\0".as_ptr()) as *const u8), (429 as i32), ((b"of_node NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            i3c_i2c_target = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"i3c-i2c-target\0".as_ptr()) as *const u8));
            if i3c_i2c_target {
                return (0 as i32);
            }
            fctrl = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((6488u64), (3264 as u32), ((b"cam_flash_component_bind\0".as_ptr()) as *const u8), (437 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((6488u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((6488u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_flash_ctrl);
            if (!(!(fctrl).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (*(fctrl)).pdev = pdev;
            (*(fctrl)).of_node = ((*(pdev)).dev).of_node;
            ((*(fctrl)).soc_info).pdev = pdev;
            ((*(fctrl)).soc_info).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
            ((*(fctrl)).soc_info).dev_name = (*(pdev)).name;
            platform_set_drvdata(pdev, ((fctrl) as *mut core::ffi::c_void));
            rc = cam_flash_get_dt_data(fctrl, (((&raw mut (*(fctrl)).soc_info)) as *mut cam_hw_soc_info));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_component_bind\0".as_ptr()) as *const u8), (451 as i32), ((b"cam_flash_get_dt_data failed with %d\0".as_ptr()) as *const u8), rc);
 };
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((fctrl) as *const core::ffi::c_void)); } } else { { kvfree(((fctrl) as *const core::ffi::c_void)); } });
                return ((22 as i32)).wrapping_neg();
            }
            if !(of_find_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"cci-master\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
                if (of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"cci-master\0".as_ptr()) as *const u8), (((&raw mut (*(fctrl)).cci_i2c_master)) as *mut u32))) != 0 {
                    (*(fctrl)).cci_i2c_master = (0 as u32);
                }
                { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_component_bind\0".as_ptr()) as *const u8), (465 as i32), ((b"cci-master %d\0".as_ptr()) as *const u8), (*(fctrl)).cci_i2c_master);
 };
}
 };
                ((*(fctrl)).io_master_info).master_type = (1 as i32);
                rc = cam_flash_init_default_params(fctrl);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_component_bind\0".as_ptr()) as *const u8), (472 as i32), ((b"failed: cam_flash_init_default_params rc %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
                of_parent = of_get_parent(((((*(pdev)).dev).of_node) as *const device_node));
                if ((of_property_read_u32(((of_parent) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (*(fctrl)).cci_num)) as *mut u32))) < ((0 as i32))) {
                    (*(fctrl)).cci_num = (0 as u32);
                }
                (*(((*(fctrl)).io_master_info).cci_client)).cci_device = (((*(fctrl)).cci_num) as u16);
                { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_component_bind\0".as_ptr()) as *const u8), (483 as i32), ((b"cci-index %d\0".as_ptr()) as *const u8), (*(fctrl)).cci_num, rc);
 };
}
 };
                ((*(fctrl)).i2c_data).per_frame = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((1536 as u64), (3264 as u32), ((b"cam_flash_component_bind\0".as_ptr()) as *const u8), (487 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((1536 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((1536 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut i2c_settings_array);
                if ((((*(fctrl)).i2c_data).per_frame) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))) {
                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_component_bind\0".as_ptr()) as *const u8), (489 as i32), ((b"No Memory\0".as_ptr()) as *const u8));
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_free_cci_resource;
                }
                INIT_LIST_HEAD((((&raw mut (((*(fctrl)).i2c_data).init_settings).list_head)) as *mut list_head));
                INIT_LIST_HEAD((((&raw mut (((*(fctrl)).i2c_data).config_settings).list_head)) as *mut list_head));
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
                        INIT_LIST_HEAD((((&raw mut ((*(((*(fctrl)).i2c_data).per_frame).wrapping_offset((i) as isize))).list_head)) as *mut list_head));
                    }
                }
                ((*(fctrl)).func_tbl).parser = Some(cam_flash_i2c_pkt_parser);
                ((*(fctrl)).func_tbl).apply_setting = Some(cam_flash_i2c_apply_setting);
                ((*(fctrl)).func_tbl).power_ops = Some(cam_flash_i2c_power_ops);
                ((*(fctrl)).func_tbl).flush_req = Some(cam_flash_i2c_flush_request);
            } else {
                ((*(fctrl)).func_tbl).parser = Some(cam_flash_pmic_pkt_parser);
                ((*(fctrl)).func_tbl).apply_setting = Some(cam_flash_pmic_apply_setting);
                ((*(fctrl)).func_tbl).power_ops = (Option::<unsafe extern "C" fn(*mut cam_flash_ctrl, bool) -> i32>::None);
                ((*(fctrl)).func_tbl).flush_req = Some(cam_flash_pmic_flush_request);
            }
            rc = cam_flash_init_subdev(fctrl);
            if (rc) != 0 {
                if ((((*(fctrl)).io_master_info).cci_client) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_cci_client))) {
                    break '__lbl_free_cci_resource;
                } else {
                    break '__lbl_free_resource;
                }
            }
            cam_sensor_module_add_i2c_device(((fctrl) as *mut core::ffi::c_void), (2 as i32));
            ((*(fctrl)).bridge_intf).device_hdl = ((1 as i32)).wrapping_neg();
            ((*(fctrl)).bridge_intf).link_hdl = ((1 as i32)).wrapping_neg();
            (((*(fctrl)).bridge_intf).ops).get_dev_info = Some(cam_flash_publish_dev_info);
            (((*(fctrl)).bridge_intf).ops).link_setup = Some(cam_flash_establish_link);
            (((*(fctrl)).bridge_intf).ops).apply_req = Some(cam_flash_apply_request);
            (((*(fctrl)).bridge_intf).ops).flush_req = Some(cam_flash_flush_request);
            (*(fctrl)).last_flush_req = (0 as u32);
            {
                __mutex_init((((&raw mut (*(fctrl)).flash_mutex)) as *mut mutex), ((b"&(fctrl->flash_mutex)\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            (*(fctrl)).flash_state = (0 as u32);
            { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_component_bind\0".as_ptr()) as *const u8), (533 as i32), ((b"Component bound successfully\0".as_ptr()) as *const u8));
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
        } // label: free_cci_resource
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(fctrl)).io_master_info).cci_client) as *const core::ffi::c_void)); } } else { { kvfree(((((*(fctrl)).io_master_info).cci_client) as *const core::ffi::c_void)); } });
        ((*(fctrl)).io_master_info).cci_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_cci_client);
    } // label: free_resource
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(fctrl)).i2c_data).per_frame) as *const core::ffi::c_void)); } } else { { kvfree(((((*(fctrl)).i2c_data).per_frame) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(fctrl)).soc_info).soc_private) as *const core::ffi::c_void)); } } else { { kvfree(((((*(fctrl)).soc_info).soc_private) as *const core::ffi::c_void)); } });
    cam_soc_util_release_platform_resource((((&raw mut (*(fctrl)).soc_info)) as *mut cam_hw_soc_info));
    ((*(fctrl)).i2c_data).per_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    ((*(fctrl)).soc_info).soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((fctrl) as *const core::ffi::c_void)); } } else { { kvfree(((fctrl) as *const core::ffi::c_void)); } });
    fctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_ctrl);
    return rc;
    0 as i32
}

// source line 553
unsafe extern "C" fn cam_flash_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut fctrl: *mut cam_flash_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_ctrl);
    let mut i3c_i2c_target: bool = false;
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    i3c_i2c_target = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"i3c-i2c-target\0".as_ptr()) as *const u8));
    if i3c_i2c_target {
        return;
    }
    fctrl = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut cam_flash_ctrl);
    if (!(!(fctrl).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_component_unbind\0".as_ptr()) as *const u8), (566 as i32), ((b"Flash device is NULL\0".as_ptr()) as *const u8));
 };
        return;
    }
    mutex_lock((((&raw mut (*(fctrl)).flash_mutex)) as *mut mutex));
    cam_flash_shutdown(fctrl);
    mutex_unlock((((&raw mut (*(fctrl)).flash_mutex)) as *mut mutex));
    cam_unregister_subdev((((&raw mut (*(fctrl)).v4l2_dev_str)) as *mut cam_subdev));
    cam_flash_put_source_node_data(fctrl);
    platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    v4l2_set_subdevdata((((&raw mut ((*(fctrl)).v4l2_dev_str).sd)) as *mut v4l2_subdev), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((fctrl) as *const core::ffi::c_void)); } } else { { kvfree(((fctrl) as *const core::ffi::c_void)); } });
    { cam_print_log((3 as i32), (12 as i32), (3 as i32), ((b"cam_flash_component_unbind\0".as_ptr()) as *const u8), (578 as i32), ((b"Flash Sensor component unbind\0".as_ptr()) as *const u8));
 };
}

// source line 586
unsafe extern "C" fn cam_flash_platform_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_flash_component_ops))) as *const component_ops));
}

// source line 591
unsafe extern "C" fn cam_flash_platform_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_platform_probe\0".as_ptr()) as *const u8), (595 as i32), ((b"Adding Flash Sensor component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_flash_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_platform_probe\0".as_ptr()) as *const u8), (598 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 603
unsafe extern "C" fn cam_flash_i2c_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut client: *mut i2c_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client);
    let mut fctrl: *mut cam_flash_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_ctrl);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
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
    '__lbl_free_ctrl: {
        '__lbl_free_qup: {
            '__lbl_unreg_subdev: {
                rc = (0 as i32);
                i = (0 as i32);
                client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client);
                fctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_ctrl);
                soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
                microsec = (0 as i64);
                np = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
                ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                client = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_client) };
                if ((client) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client))) {
                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_component_bind\0".as_ptr()) as *const u8), (619 as i32), ((b"Invalid Args client: %pK\0".as_ptr()) as *const u8), client);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                fctrl = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((6488u64), (3264 as u32), ((b"cam_flash_i2c_component_bind\0".as_ptr()) as *const u8), (624 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((6488u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((6488u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_flash_ctrl);
                if (!(!(fctrl).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                ((*(fctrl)).io_master_info).qup_client = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((24u64), (3264 as u32), ((b"cam_flash_i2c_component_bind\0".as_ptr()) as *const u8), (629 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((24u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_sensor_qup_client);
                if (!(!(((*(fctrl)).io_master_info).qup_client).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_free_ctrl;
                }
                ((*(client)).dev).driver_data = ((fctrl) as *mut core::ffi::c_void);
                (*(((*(fctrl)).io_master_info).qup_client)).i2c_client = client;
                (*(fctrl)).of_node = ((*(client)).dev).of_node;
                ((*(fctrl)).soc_info).dev = (((&raw mut (*(client)).dev)) as *mut device);
                ((*(fctrl)).soc_info).dev_name = (((((&raw mut (*(client)).name)) as *mut u8)) as *const u8);
                ((*(fctrl)).io_master_info).master_type = (2 as i32);
                np = of_node_get(((*(client)).dev).of_node);
                drv_name = of_node_full_name(((np) as *const device_node));
                rc = cam_flash_get_dt_data(fctrl, (((&raw mut (*(fctrl)).soc_info)) as *mut cam_hw_soc_info));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_component_bind\0".as_ptr()) as *const u8), (646 as i32), ((b"failed: cam_sensor_parse_dt rc %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_free_qup;
                }
                rc = cam_flash_init_default_params(fctrl);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_component_bind\0".as_ptr()) as *const u8), (654 as i32), ((b"failed: cam_flash_init_default_params rc %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_free_qup;
                }
                soc_info = (((&raw mut (*(fctrl)).soc_info)) as *mut cam_hw_soc_info);
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(soc_info)).num_rgltr))) { break '__kf_loop_1; }
                        (*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize)) = devm_regulator_get((*(soc_info)).dev, (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
                        if IS_ERR_OR_NULL((((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)) {
                            rc = ((__kforge_ptr_err((((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize))) as *const core::ffi::c_void))) as i32);
                            rc = (if (rc) != 0 { rc } else { ((22 as i32)).wrapping_neg() });
                            { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_component_bind\0".as_ptr()) as *const u8), (668 as i32), ((b"get failed for regulator %s %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)), rc);
 };
                            break '__lbl_free_qup;
                        }
                        { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_i2c_component_bind\0".as_ptr()) as *const u8), (672 as i32), ((b"get for regulator %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                    }
                }
                if (!(!((*(soc_info)).gpio_data).is_null())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_i2c_component_bind\0".as_ptr()) as *const u8), (676 as i32), ((b"No GPIO found\0".as_ptr()) as *const u8));
 };
}
 };
                } else {
                    if (!(((*((*(soc_info)).gpio_data)).cam_gpio_common_tbl_size) != 0)) {
                        { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_i2c_component_bind\0".as_ptr()) as *const u8), (679 as i32), ((b"No GPIO found\0".as_ptr()) as *const u8));
 };
}
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_free_qup;
                    }
                    rc = cam_sensor_util_init_gpio_pin_tbl(soc_info, (((&raw mut ((*(fctrl)).power_info).gpio_num_info)) as *mut *mut msm_camera_gpio_num_info));
                    if ((((rc) < ((0 as i32)))) || ((!(!(((*(fctrl)).power_info).gpio_num_info).is_null())))) {
                        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_component_bind\0".as_ptr()) as *const u8), (687 as i32), ((b"No/Error Flash GPIOs\0".as_ptr()) as *const u8));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_free_qup;
                    }
                }
                rc = cam_flash_init_subdev(fctrl);
                if (rc) != 0 {
                    break '__lbl_free_qup;
                }
                ((*(fctrl)).i2c_data).per_frame = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((1536 as u64), (3264 as u32), ((b"cam_flash_i2c_component_bind\0".as_ptr()) as *const u8), (699 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((1536 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((1536 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } })) as *mut i2c_settings_array);
                if ((((*(fctrl)).i2c_data).per_frame) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_unreg_subdev;
                }
                cam_sensor_module_add_i2c_device(((fctrl) as *mut core::ffi::c_void), (2 as i32));
                INIT_LIST_HEAD((((&raw mut (((*(fctrl)).i2c_data).init_settings).list_head)) as *mut list_head));
                INIT_LIST_HEAD((((&raw mut (((*(fctrl)).i2c_data).config_settings).list_head)) as *mut list_head));
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((32 as i32)))) { break '__kf_loop_2; }
                        INIT_LIST_HEAD((((&raw mut ((*(((*(fctrl)).i2c_data).per_frame).wrapping_offset((i) as isize))).list_head)) as *mut list_head));
                    }
                }
                ((*(fctrl)).func_tbl).parser = Some(cam_flash_i2c_pkt_parser);
                ((*(fctrl)).func_tbl).apply_setting = Some(cam_flash_i2c_apply_setting);
                ((*(fctrl)).func_tbl).power_ops = Some(cam_flash_i2c_power_ops);
                ((*(fctrl)).func_tbl).flush_req = Some(cam_flash_i2c_flush_request);
                ((*(fctrl)).bridge_intf).device_hdl = ((1 as i32)).wrapping_neg();
                ((*(fctrl)).bridge_intf).link_hdl = ((1 as i32)).wrapping_neg();
                (((*(fctrl)).bridge_intf).ops).get_dev_info = Some(cam_flash_publish_dev_info);
                (((*(fctrl)).bridge_intf).ops).link_setup = Some(cam_flash_establish_link);
                (((*(fctrl)).bridge_intf).ops).apply_req = Some(cam_flash_apply_request);
                (((*(fctrl)).bridge_intf).ops).flush_req = Some(cam_flash_flush_request);
                (*(fctrl)).last_flush_req = (0 as u32);
                {
                    __mutex_init((((&raw mut (*(fctrl)).flash_mutex)) as *mut mutex), ((b"&(fctrl->flash_mutex)\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                (*(fctrl)).flash_state = (0 as u32);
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
                return rc;
            } // label: unreg_subdev
            cam_unregister_subdev((((&raw mut (*(fctrl)).v4l2_dev_str)) as *mut cam_subdev));
        } // label: free_qup
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(fctrl)).io_master_info).qup_client) as *const core::ffi::c_void)); } } else { { kvfree(((((*(fctrl)).io_master_info).qup_client) as *const core::ffi::c_void)); } });
    } // label: free_ctrl
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((fctrl) as *const core::ffi::c_void)); } } else { { kvfree(((fctrl) as *const core::ffi::c_void)); } });
    fctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_ctrl);
    return rc;
    0 as i32
}

// source line 744
unsafe extern "C" fn cam_flash_i2c_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut client: *mut i2c_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client);
    let mut fctrl: *mut cam_flash_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_flash_ctrl);
    client = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_client) };
    if (!(!(client).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_component_unbind\0".as_ptr()) as *const u8), (753 as i32), ((b"Failed to get i2c client\0".as_ptr()) as *const u8));
 };
        return;
    }
    fctrl = ((i2c_get_clientdata(((client) as *const i2c_client))) as *mut cam_flash_ctrl);
    if (!(!(fctrl).is_null())) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_component_unbind\0".as_ptr()) as *const u8), (760 as i32), ((b"Flash device is NULL\0".as_ptr()) as *const u8));
 };
        return;
    }
    { cam_print_log((3 as i32), (12 as i32), (3 as i32), ((b"cam_flash_i2c_component_unbind\0".as_ptr()) as *const u8), (764 as i32), ((b"i2c driver remove invoked\0".as_ptr()) as *const u8));
 };
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(fctrl)).i2c_data).per_frame) as *const core::ffi::c_void)); } } else { { kvfree(((((*(fctrl)).i2c_data).per_frame) as *const core::ffi::c_void)); } });
    ((*(fctrl)).i2c_data).per_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(fctrl)).io_master_info).qup_client) as *const core::ffi::c_void)); } } else { { kvfree(((((*(fctrl)).io_master_info).qup_client) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((fctrl) as *const core::ffi::c_void)); } } else { { kvfree(((fctrl) as *const core::ffi::c_void)); } });
}

// source line 778
unsafe extern "C" fn cam_flash_i2c_driver_probe(mut client: *mut i2c_client) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((client) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client))) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_driver_probe\0".as_ptr()) as *const u8), (784 as i32), ((b"Invalid Args client: %pK\0".as_ptr()) as *const u8), client);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(i2c_check_functionality((*(client)).adapter, (((1 as i32)) as u32)))) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_driver_probe\0".as_ptr()) as *const u8), (790 as i32), ((b"%s :: i2c_check_functionality failed\0".as_ptr()) as *const u8), (((&raw mut (*(client)).name)) as *mut u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((4096 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (12 as i32), (4 as i32), ((b"cam_flash_i2c_driver_probe\0".as_ptr()) as *const u8), (794 as i32), ((b"Adding sensor flash component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(client)).dev)) as *mut device), (((&raw const (cam_flash_i2c_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_i2c_driver_probe\0".as_ptr()) as *const u8), (797 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 829
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_i2c_driver_remove(mut client: *mut i2c_client) {
    component_del((((&raw mut (*(client)).dev)) as *mut device), (((&raw const (cam_flash_i2c_component_ops))) as *const component_ops));
}

// source line 879
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_init_module() -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = __platform_driver_register((((&raw mut (cam_flash_platform_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_init_module\0".as_ptr()) as *const u8), (885 as i32), ((b"platform probe failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    rc = i2c_register_driver((((&raw mut (__this_module))) as *mut module), (((&raw mut (cam_flash_i2c_driver))) as *mut i2c_driver));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (12 as i32), (1 as i32), ((b"cam_flash_init_module\0".as_ptr()) as *const u8), (891 as i32), ((b"i2c_add_driver failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 896
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_flash_exit_module() {
    platform_driver_unregister((((&raw mut (cam_flash_platform_driver))) as *mut platform_driver));
    i2c_del_driver((((&raw mut (cam_flash_i2c_driver))) as *mut i2c_driver));
}

