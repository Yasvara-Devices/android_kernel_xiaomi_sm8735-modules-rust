// ===========================================================================
// LAYER 1: Module Core Logic — cam_ois_core
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_ois/cam_ois_core.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c1_t9_trace_cam_i2c_write_log_event"]
    fn trace_cam_i2c_write_log_event(flag_name: *const u8, device_name: *const u8, req_id: u64, j: i32, w_r_status: *const u8, reg_addr: u32, reg_data: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static pflash_ois: [flash_ois_function; 1] = unsafe { { let mut __init: [flash_ois_function; 1] = core::mem::zeroed();
__init[0].flag = (((1 as i32)) as u8);
__init[0].mi_ois_pkt_download = Some(sem1217s_ois_fw_download);
__init } };
    pub static mut ois_firmware: [ois_firmware_info; 5] = unsafe { { let mut __init: [ois_firmware_info; 5] = core::mem::zeroed();
__init } };
    pub static cam_ois_fw_ops: kernel_param_ops = unsafe { { let mut __init: kernel_param_ops = core::mem::zeroed();
__init.set = Some(cam_ois_fw_set);
__init.get = Some(cam_ois_fw_get);
__init } };
    pub static __param_str_cam_ois_fw: [u8; 11] = [99u8, 97u8, 109u8, 95u8, 111u8, 105u8, 115u8, 95u8, 102u8, 119u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_cam_ois_fw: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_cam_ois_fw))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (cam_ois_fw_ops))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
}
pub use __globals::pflash_ois;
use __globals::ois_firmware;
use __globals::cam_ois_fw_ops;
use __globals::__param_str_cam_ois_fw;
use __globals::__param_cam_ois_fw;

// source line 32
#[inline(always)]
unsafe extern "C" fn swap_high_byte_and_low_byte(mut src: *mut u8, mut size_bytes: u8) -> u64 {
    let mut ret_value: u64 = (0 as u64);
    let mut cycle: u8 = (0 as u8);
    {
        cycle = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cycle; let __nv = (__old).wrapping_add(1); cycle = __nv; __old }; }
            if !(((((cycle) as i32)) < (((size_bytes) as i32)))) { break '__kf_loop_1; }
            ret_value = ((((ret_value) << (((8 as i32)) as u32))) | ((((((((*((src).wrapping_offset((((cycle) as i32)) as isize)))) as i32)) & ((255 as i32)))) as u64)));
        }
    }
    return ret_value;
}

// source line 44
#[inline(always)]
unsafe extern "C" fn swap_high_word_and_low_word(mut src: *mut u16, mut size_words: u8) -> u64 {
    let mut ret_value: u64 = (0 as u64);
    let mut cycle: u8 = (0 as u8);
    {
        cycle = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cycle; let __nv = (__old).wrapping_add(1); cycle = __nv; __old }; }
            if !(((((cycle) as i32)) < (((size_words) as i32)))) { break '__kf_loop_1; }
            ret_value = ((((ret_value) << (((16 as i32)) as u32))) | ((((((((*((src).wrapping_offset((((cycle) as i32)) as isize)))) as i32)) & ((65535 as i32)))) as u64)));
        }
    }
    return ret_value;
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ois_construct_default_power_setting(mut power_info: *mut cam_sensor_power_ctrl_t) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_power_settings: {
        rc = (0 as i32);
        (*(power_info)).power_setting_size = (((1 as i32)) as u16);
        (*(power_info)).power_setting = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((112u64), (3264 as u32), ((b"cam_ois_construct_default_power_setting\0".as_ptr()) as *const u8), (65 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sensor_power_setting);
        if (!(!((*(power_info)).power_setting).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        ((*((*(power_info)).power_setting).wrapping_offset(((0 as i32)) as isize))).seq_type = (((4 as i32)) as u32);
        ((*((*(power_info)).power_setting).wrapping_offset(((0 as i32)) as isize))).seq_val = (((3 as i32)) as u16);
        ((*((*(power_info)).power_setting).wrapping_offset(((0 as i32)) as isize))).config_val = (((1 as i32)) as i64);
        ((*((*(power_info)).power_setting).wrapping_offset(((0 as i32)) as isize))).delay = (((2 as i32)) as u16);
        (*(power_info)).power_down_setting_size = (((1 as i32)) as u16);
        (*(power_info)).power_down_setting = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((112u64), (3264 as u32), ((b"cam_ois_construct_default_power_setting\0".as_ptr()) as *const u8), (77 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_sensor_power_setting);
        if (!(!((*(power_info)).power_down_setting).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_free_power_settings;
        }
        ((*((*(power_info)).power_down_setting).wrapping_offset(((0 as i32)) as isize))).seq_type = (((4 as i32)) as u32);
        ((*((*(power_info)).power_down_setting).wrapping_offset(((0 as i32)) as isize))).seq_val = (((3 as i32)) as u16);
        ((*((*(power_info)).power_down_setting).wrapping_offset(((0 as i32)) as isize))).config_val = (0 as i64);
        return rc;
    } // label: free_power_settings
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_setting) as *const core::ffi::c_void)); } });
    (*(power_info)).power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    (*(power_info)).power_setting_size = (0 as u16);
    return rc;
    0 as i32
}

// source line 104
unsafe extern "C" fn cam_ois_get_dev_handle(mut o_ctrl: *mut cam_ois_ctrl_t, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut ois_acq_dev: cam_sensor_acquire_dev = core::mem::zeroed::<cam_sensor_acquire_dev>();
    let mut bridge_params: cam_create_dev_hdl = core::mem::zeroed::<cam_create_dev_hdl>();
    let mut cmd: *mut cam_control = ((arg) as *mut cam_control);
    if ((((*(o_ctrl)).bridge_intf).device_hdl) != (((1 as i32)).wrapping_neg())) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_get_dev_handle\0".as_ptr()) as *const u8), (112 as i32), ((b"Device is already acquired\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (ois_acq_dev))) as *mut cam_sensor_acquire_dev)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    (bridge_params).session_hdl = ((core::ptr::read_unaligned(((&raw mut (ois_acq_dev).session_handle)) as *const u32)) as i32);
    (bridge_params).ops = (((((&raw mut ((*(o_ctrl)).bridge_intf).ops)) as *mut cam_req_mgr_kmd_ops)) as *mut core::ffi::c_void);
    (bridge_params).v4l2_sub_dev_flag = (0 as i32);
    (bridge_params).media_entity_flag = (0 as i32);
    (bridge_params).r#priv = ((o_ctrl) as *mut core::ffi::c_void);
    (bridge_params).dev_id = (((20 as i32)) as u64);
    core::ptr::write_unaligned(((&raw mut (ois_acq_dev).device_handle)) as *mut u32, ((cam_create_device_hdl((((&raw mut (bridge_params))) as *mut cam_create_dev_hdl))) as u32));
    if ((core::ptr::read_unaligned(((&raw mut (ois_acq_dev).device_handle)) as *const u32)) <= ((0 as u32))) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_get_dev_handle\0".as_ptr()) as *const u8), (129 as i32), ((b"Can not create device handle\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    ((*(o_ctrl)).bridge_intf).device_hdl = ((core::ptr::read_unaligned(((&raw mut (ois_acq_dev).device_handle)) as *const u32)) as i32);
    ((*(o_ctrl)).bridge_intf).session_hdl = ((core::ptr::read_unaligned(((&raw mut (ois_acq_dev).session_handle)) as *const u32)) as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_get_dev_handle\0".as_ptr()) as *const u8), (135 as i32), ((b"Device Handle: %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (ois_acq_dev).device_handle)) as *const u32));
 };
}
 };
    if (copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (ois_acq_dev))) as *mut cam_sensor_acquire_dev)) as *const core::ffi::c_void), (24u64))) != 0 {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_get_dev_handle\0".as_ptr()) as *const u8), (138 as i32), ((b"ACQUIRE_DEV: copy to user failed\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 144
unsafe extern "C" fn cam_ois_power_up(mut o_ctrl: *mut cam_ois_ctrl_t) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_ois_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_soc_private);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    let mut i3c_probe_completion: *mut completion = (core::ptr::null_mut::<core::ffi::c_void>() as *mut completion);
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    '__lbl_cci_failure: {
        rc = (0 as i32);
        soc_info = (((&raw mut (*(o_ctrl)).soc_info)) as *mut cam_hw_soc_info);
        i3c_probe_completion = (core::ptr::null_mut::<core::ffi::c_void>() as *mut completion);
        microsec = (0 as i64);
        ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
        { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_ois_power_up\0".as_ptr()) as *const u8), (156 as i32), ((b"%s start power_up\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8));
 };
}
 };
        soc_private = ((((*(o_ctrl)).soc_info).soc_private) as *mut cam_ois_soc_private);
        power_info = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
        if (((((*(power_info)).power_setting) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting)))) && ((((*(power_info)).power_down_setting) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting))))) {
            { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_ois_power_up\0".as_ptr()) as *const u8), (165 as i32), ((b"Using default power settings\0".as_ptr()) as *const u8));
 };
            rc = cam_ois_construct_default_power_setting(power_info);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_power_up\0".as_ptr()) as *const u8), (169 as i32), ((b"Construct default ois power setting failed.\0".as_ptr()) as *const u8));
 };
                return rc;
            }
        }
        rc = msm_camera_fill_vreg_params(soc_info, (*(power_info)).power_setting, (*(power_info)).power_setting_size);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_power_up\0".as_ptr()) as *const u8), (181 as i32), ((b"failed to fill vreg params for power up rc:%d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        rc = msm_camera_fill_vreg_params(soc_info, (*(power_info)).power_down_setting, (*(power_info)).power_down_setting_size);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_power_up\0".as_ptr()) as *const u8), (192 as i32), ((b"failed to fill vreg params for power down rc:%d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        (*(power_info)).dev = (*(soc_info)).dev;
        if ((((*(o_ctrl)).io_master_info).master_type) == ((4 as i32))) {
            i3c_probe_completion = cam_ois_get_i3c_completion(((*(o_ctrl)).soc_info).index);
        }
        rc = cam_sensor_core_power_up(power_info, soc_info, i3c_probe_completion);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_power_up\0".as_ptr()) as *const u8), (203 as i32), ((b"failed in ois power up rc %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        rc = camera_io_init((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_power_up\0".as_ptr()) as *const u8), (209 as i32), ((b"cci_init failed: rc: %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_cci_failure;
        }
        ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
        { microsec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
        { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_ois_power_up\0".as_ptr()) as *const u8), (217 as i32), ((b"%s end power_up, occupy time is: %ld ms\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8), { let __a: i64 = microsec; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
 };
        return rc;
    } // label: cci_failure
    if (cam_sensor_util_power_down(power_info, soc_info)) != 0 {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_power_up\0".as_ptr()) as *const u8), (223 as i32), ((b"Power Down failed\0".as_ptr()) as *const u8));
 };
    }
    return rc;
    0 as i32
}

// source line 234
unsafe extern "C" fn cam_ois_power_down(mut o_ctrl: *mut cam_ois_ctrl_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(o_ctrl)).soc_info)) as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_ois_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_soc_private);
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = (0 as i64);
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
    { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_ois_power_down\0".as_ptr()) as *const u8), (246 as i32), ((b"%s start power_down\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8));
 };
}
 };
    if (!(!(o_ctrl).is_null())) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_power_down\0".as_ptr()) as *const u8), (250 as i32), ((b"failed: o_ctrl %pK\0".as_ptr()) as *const u8), o_ctrl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_private = ((((*(o_ctrl)).soc_info).soc_private) as *mut cam_ois_soc_private);
    power_info = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
    soc_info = (((&raw mut (*(o_ctrl)).soc_info)) as *mut cam_hw_soc_info);
    if (!(!(power_info).is_null())) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_power_down\0".as_ptr()) as *const u8), (260 as i32), ((b"failed: power_info %pK\0".as_ptr()) as *const u8), power_info);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_sensor_util_power_down(power_info, soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_power_down\0".as_ptr()) as *const u8), (266 as i32), ((b"power down the core is failed:%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    camera_io_release((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master));
    (*(o_ctrl)).cam_ois_state = (((1 as i32)) as u32);
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { microsec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_ois_power_down\0".as_ptr()) as *const u8), (276 as i32), ((b"%s end power_down, occupy time is: %ld ms\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8), { let __a: i64 = microsec; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
 };
    return rc;
}

// source line 282
unsafe extern "C" fn cam_ois_update_time(mut i2c_set: *mut i2c_settings_array, mut endianness: u32) -> i32 {
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut rc: i32 = (0 as i32);
    let mut size: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut qtime_ns: u64 = (0 as u64);
    if ((i2c_set) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_update_time\0".as_ptr()) as *const u8), (292 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_sensor_util_get_current_qtimer_ns((((&raw mut (qtime_ns))) as *mut u64));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_update_time\0".as_ptr()) as *const u8), (300 as i32), ((b"Failed to get current qtimer value: %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    if ((endianness) == ((0 as u32))) {
        qtime_ns = swap_high_word_and_low_word((((((&raw mut (qtime_ns))) as *mut u64)) as *mut u16), (((4 as u64)) as u8));
    }
    {
        i2c_list = { {
}
((((((((*((((&raw mut (*(i2c_set)).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut i2c_settings_list = { {
}
(((((((((*(i2c_list)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_list = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(i2c_list)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(i2c_set)).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(i2c_list)).op_code) == ((((2 as i32)) as u32))) {
                size = ((*(i2c_list)).i2c_settings).size;
                if ((((size).wrapping_mul(((*(i2c_list)).i2c_settings).data_type))) != ((((8 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_update_time\0".as_ptr()) as *const u8), (314 as i32), ((b"Invalid write time settings\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                match ((((*(i2c_list)).i2c_settings).data_type) as i128) {
                    1 => '__kf_sw_2: {
                        {
                            i = (0 as u32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < (size))) { break '__kf_loop_3; }
                                { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_update_time\0".as_ptr()) as *const u8), (321 as i32), ((b"time: reg_data[%d]: 0x%x\0".as_ptr()) as *const u8), i, ((qtime_ns) & ((((255 as i32)) as u64))));
 };
}
 };
                                ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_data = ((((qtime_ns) & ((((255 as i32)) as u64)))) as u32);
                                { let __old = qtime_ns; let __nv = (__old >> (((8 as i32)) as u32)); qtime_ns = __nv; __nv };
                            }
                        }
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        {
                            i = (0 as u32);
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < (size))) { break '__kf_loop_4; }
                                let mut data: u16 = ((((qtime_ns) & ((((65535 as i32)) as u64)))) as u16);
                                ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_data = ((data) as u32);
                                { let __old = qtime_ns; let __nv = (__old >> (((16 as i32)) as u32)); qtime_ns = __nv; __nv };
                                { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_update_time\0".as_ptr()) as *const u8), (337 as i32), ((b"time: reg_data[%d]: 0x%x\0".as_ptr()) as *const u8), i, ((data) as i32));
 };
}
 };
                            }
                        }
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_update_time\0".as_ptr()) as *const u8), (342 as i32), ((b"Unsupported reg data type\0".as_ptr()) as *const u8));
 };
                        return ((22 as i32)).wrapping_neg();
                    },
                }
            }
        }
    }
    return rc;
}

// source line 351
unsafe extern "C" fn cam_ois_apply_settings(mut o_ctrl: *mut cam_ois_ctrl_t, mut i2c_set: *mut i2c_settings_array) -> i32 {
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut rc: i32 = (0 as i32);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut j: i32 = (0 as i32);
    if ((((o_ctrl) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_ctrl_t)))) || (((i2c_set) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))))) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_apply_settings\0".as_ptr()) as *const u8), (360 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(i2c_set)).is_settings_valid) != ((1 as i32))) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_apply_settings\0".as_ptr()) as *const u8), (365 as i32), ((b" Invalid settings\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i2c_list = { {
}
((((((((*((((&raw mut (*(i2c_set)).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut i2c_settings_list = { {
}
(((((((((*(i2c_list)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) }; i2c_list = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(i2c_list)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(i2c_set)).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            match (((*(i2c_list)).op_code) as i128) {
                0 | 1 | 2 => '__kf_sw_2: {
                    {
                        {
                            j = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as u32)) < (((*(i2c_list)).i2c_settings).size))) { break '__kf_loop_3; }
                                trace_cam_i2c_write_log_event(((b"[OISSETTINGS]\0".as_ptr()) as *const u8), (((((&raw mut (*(o_ctrl)).ois_name)) as *mut u8)) as *const u8), (((*(i2c_set)).request_id) as u64), j, ((b"WRITE\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
                            }
                        }
                        break '__kf_sw_2;
                    }
                },
                3 | 4 => '__kf_sw_2: {
                    {
                        {
                            j = (0 as i32);
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as u32)) < (((*(i2c_list)).i2c_settings).size))) { break '__kf_loop_4; }
                                trace_cam_i2c_write_log_event(((b"[OISSETTINGS]\0".as_ptr()) as *const u8), (((((&raw mut (*(o_ctrl)).ois_name)) as *mut u8)) as *const u8), (((*(i2c_set)).request_id) as u64), j, ((b"READ\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
                            }
                        }
                        break '__kf_sw_2;
                    }
                },
                5 => '__kf_sw_2: {
                    {
                        {
                            j = (0 as i32);
                            let mut __kf_first_5: bool = true;
                            '__kf_loop_5: loop {
                                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as u32)) < (((*(i2c_list)).i2c_settings).size))) { break '__kf_loop_5; }
                                trace_cam_i2c_write_log_event(((b"[OISSETTINGS]\0".as_ptr()) as *const u8), (((((&raw mut (*(o_ctrl)).ois_name)) as *mut u8)) as *const u8), (((*(i2c_set)).request_id) as u64), j, ((b"POLL\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((j) as isize))).reg_data);
                            }
                        }
                        break '__kf_sw_2;
                    }
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            if (((*(i2c_list)).op_code) == ((0 as u32))) {
                rc = camera_io_dev_write((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_apply_settings\0".as_ptr()) as *const u8), (408 as i32), ((b"Failed in Applying i2c wrt settings\0".as_ptr()) as *const u8));
 };
                    return rc;
                }
            } else {
                if (((*(i2c_list)).op_code) == ((((2 as i32)) as u32))) {
                    rc = camera_io_dev_write_continuous((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting), (((2 as i32)) as u8));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_apply_settings\0".as_ptr()) as *const u8), (419 as i32), ((b"Failed to seq write I2C settings: %d\0".as_ptr()) as *const u8), rc);
 };
                        return rc;
                    }
                } else {
                    if (((*(i2c_list)).op_code) == ((((5 as i32)) as u32))) {
                        size = ((*(i2c_list)).i2c_settings).size;
                        {
                            i = (0 as u32);
                            let mut __kf_first_6: bool = true;
                            '__kf_loop_6: loop {
                                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < (size))) { break '__kf_loop_6; }
                                rc = camera_io_dev_poll((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_addr, ((((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_data) as u16), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).data_mask, ((*(i2c_list)).i2c_settings).addr_type, ((*(i2c_list)).i2c_settings).data_type, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).delay);
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_apply_settings\0".as_ptr()) as *const u8), (435 as i32), ((b"i2c poll apply setting Fail\0".as_ptr()) as *const u8));
 };
                                    return rc;
                                } else {
                                    if ((rc) == ((1 as i32))) {
                                        rc = (0 as i32);
                                        { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_ois_apply_settings\0".as_ptr()) as *const u8), (439 as i32), ((b"i2c poll mismatch\0".as_ptr()) as *const u8));
 };
                                    } else {
                                        if ((rc) == ((0 as i32))) {
                                            if ((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).fw_addr)) as *const u32)) == (((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_addr)) {
                                                ois_fw_version_set(((((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_data) as u64), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return rc;
}

// source line 454
unsafe extern "C" fn cam_ois_slaveInfo_pkt_parser(mut o_ctrl: *mut cam_ois_ctrl_t, mut cmd_buf: *mut u32, mut len: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ois_info: *mut cam_cmd_ois_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_ois_info);
    let mut i: i32 = (0 as i32);
    if (((((!(!(o_ctrl).is_null()))) || ((!(!(cmd_buf).is_null()))))) || (((len) < ((102u64))))) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_slaveInfo_pkt_parser\0".as_ptr()) as *const u8), (462 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ois_info = ((cmd_buf) as *mut cam_cmd_ois_info);
    if ((((*(o_ctrl)).io_master_info).master_type) == ((1 as i32))) {
        (*(((*(o_ctrl)).io_master_info).cci_client)).i2c_freq_mode = ((core::ptr::read_unaligned(((&raw mut (*(ois_info)).i2c_freq_mode)) as *const u8)) as u32);
        (*(((*(o_ctrl)).io_master_info).cci_client)).sid = ((((core::ptr::read_unaligned(((&raw mut (*(ois_info)).slave_addr)) as *const u32)) >> (((1 as i32)) as u32))) as u16);
        (*(o_ctrl)).ois_fw_flag = core::ptr::read_unaligned(((&raw mut (*(ois_info)).ois_fw_flag)) as *const u8);
        (*(o_ctrl)).is_ois_calib = core::ptr::read_unaligned(((&raw mut (*(ois_info)).is_ois_calib)) as *const u8);
        memcpy((((((&raw mut (*(o_ctrl)).ois_name)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(ois_info)).ois_name)) as *mut u8)) as *const core::ffi::c_void), (((64 as i32)) as u64));
        (*((((&raw mut (*(o_ctrl)).ois_name)) as *mut u8)).wrapping_offset(((63 as i32)) as isize)) = (0 as u8);
        (*(((*(o_ctrl)).io_master_info).cci_client)).retries = (((3 as i32)) as u16);
        (*(((*(o_ctrl)).io_master_info).cci_client)).id_map = (0 as u16);
        memcpy((((((&raw mut (*(o_ctrl)).opcode)) as *mut cam_ois_opcode)) as *mut core::ffi::c_void), (((((&raw mut (*(ois_info)).opcode)) as *mut cam_ois_opcode)) as *const core::ffi::c_void), (30u64));
        { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_slaveInfo_pkt_parser\0".as_ptr()) as *const u8), (481 as i32), ((b"Slave addr: 0x%x Freq Mode: %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(ois_info)).slave_addr)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*(ois_info)).i2c_freq_mode)) as *const u8)) as i32));
 };
}
 };
    } else {
        if ((((*(o_ctrl)).io_master_info).master_type) == ((2 as i32))) {
            if (!(!(((*(o_ctrl)).io_master_info).qup_client).is_null())) {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_slaveInfo_pkt_parser\0".as_ptr()) as *const u8), (484 as i32), ((b"io_master_info.qup_client is NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            (*((*(((*(o_ctrl)).io_master_info).qup_client)).i2c_client)).addr = ((core::ptr::read_unaligned(((&raw mut (*(ois_info)).slave_addr)) as *const u32)) as u16);
            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_slaveInfo_pkt_parser\0".as_ptr()) as *const u8), (489 as i32), ((b"Slave addr: 0x%x\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(ois_info)).slave_addr)) as *const u32));
 };
}
 };
        } else {
            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_slaveInfo_pkt_parser\0".as_ptr()) as *const u8), (492 as i32), ((b"Invalid Master type : %d\0".as_ptr()) as *const u8), ((*(o_ctrl)).io_master_info).master_type);
 };
            rc = ((22 as i32)).wrapping_neg();
        }
    }
    if (((((1 as i32)) == (((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).fw_mem_store)) as *const bool)) as i32)))) && ((((0 as i32)) == (((*(o_ctrl)).fw_store).fw_count)))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut ((*(o_ctrl)).fw_store).fw_name)) as *mut *mut u8)).wrapping_offset((i) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((64 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((64 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                if (!(!((*((((&raw mut ((*(o_ctrl)).fw_store).fw_name)) as *mut *mut u8)).wrapping_offset((i) as isize))).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
            }
        }
        { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_ois_slaveInfo_pkt_parser\0".as_ptr()) as *const u8), (502 as i32), ((b"o_ctrl->ois_name %s kzalloc name\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8));
 };
    }
    return rc;
}

// source line 509
unsafe extern "C" fn cam_fw_mem_find(mut o_ctrl: *mut cam_ois_ctrl_t, mut fw_name: *const u8) -> *const firmware {
    let mut rc: i32 = (0 as i32);
    let mut index: u32 = 0 as u32;
    let mut string: *mut *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
    if (((*(o_ctrl)).fw_store).fw_count) != 0 {
        string = (((((&raw mut ((*(o_ctrl)).fw_store).fw_name)) as *mut *mut u8)) as *mut *const u8);
        rc = cam_common_util_get_string_index(string, ((((*(o_ctrl)).fw_store).fw_count) as u32), fw_name, (((&raw mut (index))) as *mut u32));
        if ((((rc) == ((0 as i32)))) && (((index) < ((((4 as i32)) as u32))))) {
            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_fw_mem_find\0".as_ptr()) as *const u8), (521 as i32), ((b"find fw %s %p\0".as_ptr()) as *const u8), fw_name, (*((((&raw mut ((*(o_ctrl)).fw_store).fw)) as *mut *mut firmware)).wrapping_offset((index) as isize)));
 };
}
 };
            return (((*((((&raw mut ((*(o_ctrl)).fw_store).fw)) as *mut *mut firmware)).wrapping_offset((index) as isize))) as *const firmware);
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
}

// source line 529
unsafe extern "C" fn cam_fw_mem_store(mut o_ctrl: *mut cam_ois_ctrl_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut fw_num: i32 = (0 as i32);
    let mut fw_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut fw_name_exten: [[u8; 64]; 4] = { let mut __init: [[u8; 64]; 4] = core::mem::zeroed();
__init[0][0] = 37u8;
__init[0][1] = 115u8;
__init[0][2] = 46u8;
__init[0][3] = 99u8;
__init[0][4] = 111u8;
__init[0][5] = 101u8;
__init[0][6] = 102u8;
__init[0][7] = 102u8;
__init[1][0] = 37u8;
__init[1][1] = 115u8;
__init[1][2] = 46u8;
__init[1][3] = 112u8;
__init[1][4] = 114u8;
__init[1][5] = 111u8;
__init[1][6] = 103u8;
__init[2][0] = 37u8;
__init[2][1] = 115u8;
__init[2][2] = 46u8;
__init[2][3] = 109u8;
__init[2][4] = 101u8;
__init[2][5] = 109u8;
__init[3][0] = 37u8;
__init[3][1] = 115u8;
__init[3][2] = 46u8;
__init[3][3] = 112u8;
__init[3][4] = 104u8;
__init[3][5] = 101u8;
__init[3][6] = 114u8;
__init };
    let mut dev: *mut device = (((&raw mut (*((*(o_ctrl)).pdev)).dev)) as *mut device);
    if (!(!(o_ctrl).is_null())) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_fw_mem_store\0".as_ptr()) as *const u8), (537 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(o_ctrl)).fw_store).fw_count) != 0)) {
        { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_fw_mem_store\0".as_ptr()) as *const u8), (542 as i32), ((b"begin store fw_index, MAX_FW_COUNT %d , so store it\0".as_ptr()) as *const u8), (4 as i32));
 };
        {
            { { let __v: i32 = (0 as i32); fw_num = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = fw_num; let __nv = (__old).wrapping_add(1); fw_num = __nv; __old }; { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old } }; }
                if !(((fw_num) < ((4 as i32)))) { break '__kf_loop_1; }
                snprintf((*((((&raw mut ((*(o_ctrl)).fw_store).fw_name)) as *mut *mut u8)).wrapping_offset((j) as isize)), (((64 as i32)) as u64), (((((((&raw mut (fw_name_exten))) as *mut [u8; 64])).wrapping_offset((fw_num) as isize))) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8));
                fw_name = (((*((((&raw mut ((*(o_ctrl)).fw_store).fw_name)) as *mut *mut u8)).wrapping_offset((j) as isize))) as *const u8);
                rc = request_firmware((((((((((&raw mut ((*(o_ctrl)).fw_store).fw)) as *mut *mut firmware)).wrapping_offset((j) as isize))) as *mut *mut firmware)) as *mut *const firmware), fw_name, dev);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_fw_mem_store\0".as_ptr()) as *const u8), (550 as i32), ((b"Failed to locate %s\0".as_ptr()) as *const u8), (((((((&raw mut (fw_name_exten))) as *mut [u8; 64])).wrapping_offset((fw_num) as isize))) as *const u8));
 };
                    (*((((&raw mut ((*(o_ctrl)).fw_store).fw)) as *mut *mut firmware)).wrapping_offset((j) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware);
                    { let __old = j; let __nv = (__old).wrapping_sub(1); j = __nv; __old };
                } else {
                    { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_fw_mem_store\0".as_ptr()) as *const u8), (554 as i32), ((b"o_ctrl->ois_name %s fw_name %s store\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8), fw_name);
 };
                }
            }
        }
        ((*(o_ctrl)).fw_store).fw_count = j;
    } else {
        {
            fw_num = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = fw_num; let __nv = (__old).wrapping_add(1); fw_num = __nv; __old }; }
                if !(((fw_num) < (((*(o_ctrl)).fw_store).fw_count))) { break '__kf_loop_2; }
                if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware)) != ((*((((&raw mut ((*(o_ctrl)).fw_store).fw)) as *mut *mut firmware)).wrapping_offset((fw_num) as isize)))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_fw_mem_store\0".as_ptr()) as *const u8), (561 as i32), ((b"fw_num %d fw_name %s size %d\0".as_ptr()) as *const u8), fw_num, (*((((&raw mut ((*(o_ctrl)).fw_store).fw_name)) as *mut *mut u8)).wrapping_offset((fw_num) as isize)), (*((*((((&raw mut ((*(o_ctrl)).fw_store).fw)) as *mut *mut firmware)).wrapping_offset((fw_num) as isize)))).size);
 };
}
 };
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_fw_mem_store\0".as_ptr()) as *const u8), (563 as i32), ((b"fw_num %d fw_name %s  is NULL\0".as_ptr()) as *const u8), fw_num, (*((((&raw mut ((*(o_ctrl)).fw_store).fw_name)) as *mut *mut u8)).wrapping_offset((fw_num) as isize)));
 };
}
 };
                }
            }
        }
    }
    return rc;
}

// source line 570
unsafe extern "C" fn cam_ois_parse_fw_setting(mut cmd_buf: *mut u8, mut size: u32, mut reg_settings: *mut i2c_settings_array) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut byte_cnt: u32 = 0 as u32;
    let mut cmm_hdr: *mut common_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut common_header);
    let mut op_code: u16 = 0 as u16;
    let mut j: u32 = 0 as u32;
    let mut list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut payload_count: u32 = 0 as u32;
    let mut tot_size: u64 = 0 as u64;
    let mut cmd_length_in_bytes: u32 = 0 as u32;
    let mut cam_cmd_i2c_random_wr: *mut cam_cmd_i2c_random_wr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_random_wr);
    let mut cmd_length_in_bytes__1: u32 = 0 as u32;
    let mut cam_cmd_i2c_continuous_wr: *mut cam_cmd_i2c_continuous_wr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_continuous_wr);
    let mut cmd_length_in_bytes__2: u16 = 0 as u16;
    let mut i2c_random_rd: *mut cam_cmd_i2c_random_rd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_random_rd);
    let mut cmd_length_in_bytes__3: u16 = 0 as u16;
    let mut i2c_continuous_rd: *mut cam_cmd_i2c_continuous_rd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_i2c_continuous_rd);
    '__lbl_end: {
        rc = (0 as i32);
        byte_cnt = (0 as u32);
        j = (0 as u32);
        list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        payload_count = (0 as u32);
        tot_size = (0 as u64);
        '__kf_loop_1: while ((byte_cnt) < (size)) {
            if ((((((size).wrapping_sub(byte_cnt))) as u64)) < ((8u64))) {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (584 as i32), ((b"Not enough buffer\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            cmm_hdr = ((cmd_buf) as *mut common_header);
            op_code = (((*(cmm_hdr)).fifth_byte) as u16);
            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (591 as i32), ((b"Command Type:%d, Op code:%d\0".as_ptr()) as *const u8), (((*(cmm_hdr)).cmd_type) as i32), ((op_code) as i32));
 };
}
 };
            match (((((*(cmm_hdr)).cmd_type) as i32)) as i128) {
                5 => '__kf_sw_2: {
                    {
                        cmd_length_in_bytes = (0 as u32);
                        cam_cmd_i2c_random_wr = ((cmd_buf) as *mut cam_cmd_i2c_random_wr);
                        payload_count = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_random_wr)).header)) as *mut i2c_rdwr_header)).count)) as *const u32);
                        if ((((((size).wrapping_sub(byte_cnt))) as u64)) < ((16u64))) {
                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (604 as i32), ((b"Not enough buffer provided,size %d,byte_cnt %d\0".as_ptr()) as *const u8), size, byte_cnt);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        tot_size = (((8u64)).wrapping_add((((8u64)).wrapping_mul(((payload_count) as u64)))));
                        if ((tot_size) > (((((size).wrapping_sub(byte_cnt))) as u64))) {
                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (615 as i32), ((b"Not enough buffer provided %d, %d, %d\0".as_ptr()) as *const u8), tot_size, size, byte_cnt);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        rc = cam_sensor_handle_random_write(cam_cmd_i2c_random_wr, reg_settings, (((&raw mut (cmd_length_in_bytes))) as *mut u32), (((((&raw mut (j))) as *mut u32)) as *mut i32), (((&raw mut (list))) as *mut *mut list_head), payload_count);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (626 as i32), ((b"Failed in random write %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_end;
                        }
                        { let __old = byte_cnt; let __nv = __old.wrapping_add((((16u64)) as u32)); byte_cnt = __nv; __nv };
                        { let __old = cmd_buf; let __nv = __old.wrapping_offset(((16u64)) as isize); cmd_buf = __nv; __nv };
                        break '__kf_sw_2;
                    }
                },
                7 => '__kf_sw_2: {
                    {
                        cmd_length_in_bytes__1 = (0 as u32);
                        cam_cmd_i2c_continuous_wr = ((cmd_buf) as *mut cam_cmd_i2c_continuous_wr);
                        payload_count = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cam_cmd_i2c_continuous_wr)).header)) as *mut i2c_rdwr_header)).count)) as *const u32);
                        if ((((((size).wrapping_sub(byte_cnt))) as u64)) < ((20u64))) {
                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (644 as i32), ((b"Not enough buffer provided,size %d,byte_cnt %d\0".as_ptr()) as *const u8), size, byte_cnt);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        tot_size = (((12 as u64)).wrapping_add((((8u64)).wrapping_mul(((payload_count) as u64)))));
                        if ((tot_size) > (((((size).wrapping_sub(byte_cnt))) as u64))) {
                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (656 as i32), ((b"Not enough buffer provided %d, %d, %d\0".as_ptr()) as *const u8), tot_size, size, byte_cnt);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        rc = cam_sensor_handle_continuous_write(cam_cmd_i2c_continuous_wr, reg_settings, (((&raw mut (cmd_length_in_bytes__1))) as *mut u32), (((((&raw mut (j))) as *mut u32)) as *mut i32), (((&raw mut (list))) as *mut *mut list_head), payload_count);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (666 as i32), ((b"Failed in continuous write %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_end;
                        }
                        { let __old = byte_cnt; let __nv = __old.wrapping_add((((20u64)) as u32)); byte_cnt = __nv; __nv };
                        { let __old = cmd_buf; let __nv = __old.wrapping_offset(((20u64)) as isize); cmd_buf = __nv; __nv };
                        break '__kf_sw_2;
                    }
                },
                9 => '__kf_sw_2: {
                    {
                        if ((((((op_code) as i32)) == ((2 as i32)))) || (((((op_code) as i32)) == ((3 as i32))))) {
                            if ((((((size).wrapping_sub(byte_cnt))) as u64)) < ((8u64))) {
                                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (682 as i32), ((b"Not enough buffer provided,size %d,byte_cnt %d\0".as_ptr()) as *const u8), size, byte_cnt);
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            rc = cam_sensor_handle_delay((((((&raw mut (cmd_buf))) as *mut *mut u8)) as *mut *mut u32), op_code, reg_settings, j, (((&raw mut (byte_cnt))) as *mut u32), list);
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (694 as i32), ((b"delay hdl failed: %d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_end;
                            }
                        } else {
                            if ((((op_code) as i32)) == ((1 as i32))) {
                                if ((((((size).wrapping_sub(byte_cnt))) as u64)) < ((20u64))) {
                                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (702 as i32), ((b"Not enough buffer provided,size %d,byte_cnt %d\0".as_ptr()) as *const u8), size, byte_cnt);
 };
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_end;
                                }
                                rc = cam_sensor_handle_poll((((((&raw mut (cmd_buf))) as *mut *mut u8)) as *mut *mut u32), reg_settings, (((&raw mut (byte_cnt))) as *mut u32), (((((&raw mut (j))) as *mut u32)) as *mut i32), (((&raw mut (list))) as *mut *mut list_head));
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (712 as i32), ((b"parsing POLL fail: %d\0".as_ptr()) as *const u8), rc);
 };
                                    break '__lbl_end;
                                }
                            } else {
                                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (718 as i32), ((b"Wrong Wait Command: %d\0".as_ptr()) as *const u8), ((op_code) as i32));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                        }
                        break '__kf_sw_2;
                    }
                },
                6 => '__kf_sw_2: {
                    {
                        cmd_length_in_bytes__2 = (0 as u16);
                        i2c_random_rd = ((cmd_buf) as *mut cam_cmd_i2c_random_rd);
                        payload_count = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(i2c_random_rd)).header)) as *mut i2c_rdwr_header)).count)) as *const u32);
                        if ((((((size).wrapping_sub(byte_cnt))) as u64)) < ((16u64))) {
                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (732 as i32), ((b"Not enough buffer provided,size %d,byte_cnt %d\0".as_ptr()) as *const u8), size, byte_cnt);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        tot_size = (((8u64)).wrapping_add((((8u64)).wrapping_mul(((payload_count) as u64)))));
                        if ((tot_size) > (((((size).wrapping_sub(byte_cnt))) as u64))) {
                            { cam_print_log((3 as i32), (35 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (743 as i32), ((b"Not enough buffer provided %d, %d, %d\0".as_ptr()) as *const u8), tot_size, size, byte_cnt);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        rc = cam_sensor_handle_random_read(i2c_random_rd, reg_settings, (((&raw mut (cmd_length_in_bytes__2))) as *mut u16), (((((&raw mut (j))) as *mut u32)) as *mut i32), (((&raw mut (list))) as *mut *mut list_head), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg), payload_count);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (754 as i32), ((b"Failed in random read %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_end;
                        }
                        { let __old = byte_cnt; let __nv = __old.wrapping_add((((16u64)) as u32)); byte_cnt = __nv; __nv };
                        { let __old = cmd_buf; let __nv = __old.wrapping_offset(((16u64)) as isize); cmd_buf = __nv; __nv };
                        break '__kf_sw_2;
                    }
                },
                8 => '__kf_sw_2: {
                    {
                        cmd_length_in_bytes__3 = (0 as u16);
                        i2c_continuous_rd = ((cmd_buf) as *mut cam_cmd_i2c_continuous_rd);
                        if ((((((size).wrapping_sub(byte_cnt))) as u64)) < ((12u64))) {
                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (772 as i32), ((b"Not enough buffer provided,size %d,byte_cnt %d\0".as_ptr()) as *const u8), size, byte_cnt);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        rc = cam_sensor_handle_continuous_read(i2c_continuous_rd, reg_settings, (((&raw mut (cmd_length_in_bytes__3))) as *mut u16), (((((&raw mut (j))) as *mut u32)) as *mut i32), (((&raw mut (list))) as *mut *mut list_head), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg));
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (784 as i32), ((b"Failed in continuous read %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_end;
                        }
                        { let __old = byte_cnt; let __nv = __old.wrapping_add((((12u64)) as u32)); byte_cnt = __nv; __nv };
                        { let __old = cmd_buf; let __nv = __old.wrapping_offset(((12u64)) as isize); cmd_buf = __nv; __nv };
                        break '__kf_sw_2;
                    }
                },
                _ => '__kf_sw_2: {
                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_parse_fw_setting\0".as_ptr()) as *const u8), (795 as i32), ((b"Invalid Command Type:%d\0".as_ptr()) as *const u8), (((*(cmm_hdr)).cmd_type) as i32));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                },
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 805
unsafe extern "C" fn cam_ois_fw_info_pkt_parser(mut o_ctrl: *mut cam_ois_ctrl_t, mut cmd_buf: *mut u32, mut len: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ois_fw_info: *mut cam_cmd_ois_fw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_ois_fw_info);
    let mut pSettingData: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut size: u32 = (0 as u32);
    let mut version_size: u32 = (0 as u32);
    let mut reg_settings: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    let mut count: u8 = (0 as u8);
    let mut idx: u32 = 0 as u32;
    let mut ois_fw_count: u8 = (0 as u8);
    if (((((!(!(o_ctrl).is_null()))) || ((!(!(cmd_buf).is_null()))))) || (((len) < ((224u64))))) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_fw_info_pkt_parser\0".as_ptr()) as *const u8), (820 as i32), ((b"Invalid Args,o_ctrl %p,cmd_buf %p,len %d\0".as_ptr()) as *const u8), o_ctrl, cmd_buf, len);
 };
        return ((22 as i32)).wrapping_neg();
    }
    ois_fw_info = ((cmd_buf) as *mut cam_cmd_ois_fw_info);
    ois_fw_count = core::ptr::read_unaligned(((&raw mut (*(ois_fw_info)).fw_count)) as *const u8);
    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_fw_info_pkt_parser\0".as_ptr()) as *const u8), (827 as i32), ((b"endianness %d, fw_count %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(ois_fw_info)).endianness)) as *const u8)) as i32), ((ois_fw_count) as i32));
 };
}
 };
    if ((((ois_fw_count) as i32)) <= ((2 as i32))) {
        memcpy((((((&raw mut (*(o_ctrl)).fw_info)) as *mut cam_cmd_ois_fw_info)) as *mut core::ffi::c_void), ((ois_fw_info) as *const core::ffi::c_void), (224u64));
        core::ptr::write_unaligned(((&raw mut ((*(o_ctrl)).fw_info).fw_count)) as *mut u8, ois_fw_count);
        pSettingData = (((cmd_buf) as *mut u8)).wrapping_offset(((224u64)) as isize);
        if ((((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).fw_info).param_mask)) as *const u32)) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
            version_size = (*((((&raw mut ((*(o_ctrl)).fw_info).params)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_fw_info_pkt_parser\0".as_ptr()) as *const u8), (835 as i32), ((b"versionSize: %d\0".as_ptr()) as *const u8), version_size);
 };
}
 };
        }
        if ((((version_size) != ((0 as u32)))) && (((((*(o_ctrl)).i2c_fw_version_data).is_settings_valid) == ((0 as i32))))) {
            reg_settings = (((&raw mut (*(o_ctrl)).i2c_fw_version_data)) as *mut i2c_settings_array);
            (*(reg_settings)).is_settings_valid = (1 as i32);
            rc = cam_ois_parse_fw_setting(pSettingData, version_size, reg_settings);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_fw_info_pkt_parser\0".as_ptr()) as *const u8), (843 as i32), ((b"Failed to parse fw version settings\0".as_ptr()) as *const u8));
 };
                return rc;
            }
            { let __old = pSettingData; let __nv = __old.wrapping_offset((version_size) as isize); pSettingData = __nv; __nv };
        }
        {
            count = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((((count) as i32)) < (((((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).fw_info).fw_count)) as *const u8)) as i32)).wrapping_mul((2 as i32)))))) { break '__kf_loop_1; }
                idx = (({ let __a: i32 = ((count) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                if ((((((count) as i32)) & ((1 as i32)))) == ((0 as i32))) {
                    size = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((*(o_ctrl)).fw_info).fw_param)) as *mut cam_cmd_ois_fw_param)).wrapping_offset((idx) as isize))).fw_init_size)) as *const u32);
                    reg_settings = (((((((&raw mut (*(o_ctrl)).i2c_fw_init_data)) as *mut i2c_settings_array)).wrapping_offset((idx) as isize))) as *mut i2c_settings_array);
                    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_fw_info_pkt_parser\0".as_ptr()) as *const u8), (856 as i32), ((b"init size %d\0".as_ptr()) as *const u8), size);
 };
}
 };
                } else {
                    if ((((((count) as i32)) & ((1 as i32)))) == ((1 as i32))) {
                        size = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((*(o_ctrl)).fw_info).fw_param)) as *mut cam_cmd_ois_fw_param)).wrapping_offset((idx) as isize))).fw_finalize_size)) as *const u32);
                        reg_settings = (((((((&raw mut (*(o_ctrl)).i2c_fw_finalize_data)) as *mut i2c_settings_array)).wrapping_offset((idx) as isize))) as *mut i2c_settings_array);
                        { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_fw_info_pkt_parser\0".as_ptr()) as *const u8), (861 as i32), ((b"finalize size %d\0".as_ptr()) as *const u8), size);
 };
}
 };
                    } else {
                        size = (0 as u32);
                        { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_fw_info_pkt_parser\0".as_ptr()) as *const u8), (864 as i32), ((b"Unsupported case\0".as_ptr()) as *const u8));
 };
}
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                }
                if ((size) != ((0 as u32))) {
                    (*(reg_settings)).is_settings_valid = (1 as i32);
                    rc = cam_ois_parse_fw_setting(pSettingData, size, reg_settings);
                }
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_fw_info_pkt_parser\0".as_ptr()) as *const u8), (874 as i32), ((b"Failed to parse fw setting\0".as_ptr()) as *const u8));
 };
                    return rc;
                }
                { let __old = pSettingData; let __nv = __old.wrapping_offset((size) as isize); pSettingData = __nv; __nv };
            }
        }
    } else {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_fw_info_pkt_parser\0".as_ptr()) as *const u8), (881 as i32), ((b"Exceed max fw count\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 889
unsafe extern "C" fn cam_ois_fw_download_chip(mut o_ctrl: *mut cam_ois_ctrl_t, mut fw_name: *const u8, mut fw_addr: u32) -> i32 {
    let mut total_bytes: u16 = (0 as u16);
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut fw_size: u32 = 0 as u32;
    let mut fw: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut rc: i32 = (0 as i32);
    let mut cnt: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut dev: *mut device = (((&raw mut (*((*(o_ctrl)).pdev)).dev)) as *mut device);
    let mut i2c_reg_setting: cam_sensor_i2c_reg_setting = core::mem::zeroed::<cam_sensor_i2c_reg_setting>();
    let mut vaddr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut is_need_reload: bool = ((0 as i32)) != 0;
    if (((1 as i32)) == (((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).fw_mem_store)) as *const bool)) as i32))) {
        fw = cam_fw_mem_find(o_ctrl, fw_name);
        if (((core::ptr::null_mut::<core::ffi::c_void>() as *const firmware)) == (fw)) {
            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_fw_download_chip\0".as_ptr()) as *const u8), (907 as i32), ((b"Failed to find %s\0".as_ptr()) as *const u8), fw_name);
 };
}
 };
            rc = request_firmware((((&raw mut (fw))) as *mut *const firmware), fw_name, dev);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_fw_download_chip\0".as_ptr()) as *const u8), (911 as i32), ((b"Failed to locate %s\0".as_ptr()) as *const u8), fw_name);
 };
                return rc;
            }
            is_need_reload = ((1 as i32)) != 0;
        }
    } else {
        rc = request_firmware((((&raw mut (fw))) as *mut *const firmware), fw_name, dev);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_fw_download_chip\0".as_ptr()) as *const u8), (921 as i32), ((b"Failed to locate %s\0".as_ptr()) as *const u8), fw_name);
 };
            return rc;
        }
    }
    total_bytes = (((*(fw)).size) as u16);
    (i2c_reg_setting).addr_type = ((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).fw_addr_type)) as *const u8)) as u32);
    (i2c_reg_setting).data_type = (((1 as i32)) as u32);
    (i2c_reg_setting).size = ((total_bytes) as u32);
    (i2c_reg_setting).delay = (0 as u16);
    fw_size = (((((16u64)).wrapping_mul(((total_bytes) as u64)))) as u32);
    vaddr = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof(((fw_size) as u64));
    {
    }
} else {
    _res = vmalloc_noprof(((fw_size) as u64));
}
_res } };
    if (!(!(vaddr).is_null())) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_fw_download_chip\0".as_ptr()) as *const u8), (935 as i32), ((b"Failed in allocating i2c_array: fw_size: %u\0".as_ptr()) as *const u8), fw_size);
 };
        if (((((0 as i32)) == (((is_need_reload) as i32)))) && ((((1 as i32)) == (((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).fw_mem_store)) as *const bool)) as i32))))) {
            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_fw_download_chip\0".as_ptr()) as *const u8), (937 as i32), ((b"FW no need release\0".as_ptr()) as *const u8));
 };
}
 };
        } else {
            release_firmware(fw);
        }
        return ((12 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_fw_download_chip\0".as_ptr()) as *const u8), (945 as i32), ((b"FW %s size:%d.\0".as_ptr()) as *const u8), fw_name, ((total_bytes) as i32));
 };
}
 };
    (i2c_reg_setting).reg_setting = ((vaddr) as *mut cam_sensor_i2c_reg_array);
    {
        { { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut u8 = (((*(fw)).data) as *mut u8); ptr = __v; __v } }; { let __v: i32 = (0 as i32); j = __v; __v } };
        '__kf_loop_1: while ((i) < (((total_bytes) as i32))) {
            {
                cnt = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; { let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old } }; { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old } }; }
                    if !(((((cnt) < ((256 as i32)))) && (((i) < (((total_bytes) as i32)))))) { break '__kf_loop_2; }
                    ((*((i2c_reg_setting).reg_setting).wrapping_offset((cnt) as isize))).reg_addr = ((fw_addr).wrapping_add(((((j).wrapping_mul((256 as i32)))) as u32)));
                    ((*((i2c_reg_setting).reg_setting).wrapping_offset((cnt) as isize))).reg_data = (((*(ptr))) as u32);
                    ((*((i2c_reg_setting).reg_setting).wrapping_offset((cnt) as isize))).delay = (0 as u32);
                    ((*((i2c_reg_setting).reg_setting).wrapping_offset((cnt) as isize))).data_mask = (0 as u32);
                }
            }
            (i2c_reg_setting).size = ((cnt) as u32);
            if (core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).is_addr_increase)) as *const u8)) != 0 {
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            }
            rc = camera_io_dev_write_continuous((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), (((&raw mut (i2c_reg_setting))) as *mut cam_sensor_i2c_reg_setting), (((1 as i32)) as u8));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_fw_download_chip\0".as_ptr()) as *const u8), (969 as i32), ((b"OIS FW(prog) size(%d) download failed. %d\0".as_ptr()) as *const u8), ((total_bytes) as i32), rc);
 };
            }
        }
    }
    vfree(((vaddr) as *const core::ffi::c_void));
    vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (((((0 as i32)) == (((is_need_reload) as i32)))) && ((((1 as i32)) == (((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).fw_mem_store)) as *const bool)) as i32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_fw_download_chip\0".as_ptr()) as *const u8), (976 as i32), ((b"FW is_need_reload is false not release\0".as_ptr()) as *const u8));
 };
}
 };
    } else {
        release_firmware(fw);
    }
    return rc;
}

// source line 985
unsafe extern "C" fn cam_ois_fw_download(mut o_ctrl: *mut cam_ois_ctrl_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut fw_name: [*const u8; 4] = { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init };
    let mut name_prog: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut name_coeff: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut name_mem: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut name_pher: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut write_addr: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    if (!(!(o_ctrl).is_null())) {
        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_fw_download\0".as_ptr()) as *const u8), (996 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    snprintf((((&raw mut (name_coeff))) as *mut u8), (((64 as i32)) as u64), ((b"%s.coeff\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8));
    snprintf((((&raw mut (name_prog))) as *mut u8), (((64 as i32)) as u64), ((b"%s.prog\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8));
    snprintf((((&raw mut (name_mem))) as *mut u8), (((64 as i32)) as u64), ((b"%s.mem\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8));
    snprintf((((&raw mut (name_pher))) as *mut u8), (((64 as i32)) as u64), ((b"%s.pher\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8));
    (*((((&raw mut (fw_name))) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)) = (((((&raw mut (name_prog))) as *mut u8)) as *const u8);
    (*((((&raw mut (fw_name))) as *mut *const u8)).wrapping_offset(((1 as i32)) as isize)) = (((((&raw mut (name_coeff))) as *mut u8)) as *const u8);
    (*((((&raw mut (fw_name))) as *mut *const u8)).wrapping_offset(((2 as i32)) as isize)) = (((((&raw mut (name_mem))) as *mut u8)) as *const u8);
    (*((((&raw mut (fw_name))) as *mut *const u8)).wrapping_offset(((3 as i32)) as isize)) = (((((&raw mut (name_pher))) as *mut u8)) as *const u8);
    (*((((&raw mut (write_addr))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).prog)) as *const u32);
    (*((((&raw mut (write_addr))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).coeff)) as *const u32);
    (*((((&raw mut (write_addr))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).memory)) as *const u32);
    (*((((&raw mut (write_addr))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).pheripheral)) as *const u32);
    { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_ois_fw_download\0".as_ptr()) as *const u8), (1019 as i32), ((b"%s FW down Bebin\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8));
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if (((((65535 as i32)) as u32)) == ((*((((&raw mut (write_addr))) as *mut u32)).wrapping_offset((i) as isize)))) {
                { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_fw_download\0".as_ptr()) as *const u8), (1024 as i32), ((b"OIS FW(%s) addr:0x%x ,skip it\0".as_ptr()) as *const u8), (*((((&raw mut (fw_name))) as *mut *const u8)).wrapping_offset((i) as isize)), (*((((&raw mut (write_addr))) as *mut u32)).wrapping_offset((i) as isize)));
 };
}
 };
                continue '__kf_loop_1;
            }
            rc = cam_ois_fw_download_chip(o_ctrl, (*((((&raw mut (fw_name))) as *mut *const u8)).wrapping_offset((i) as isize)), (*((((&raw mut (write_addr))) as *mut u32)).wrapping_offset((i) as isize)));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_fw_download\0".as_ptr()) as *const u8), (1031 as i32), ((b"OIS FW(%s) download failed rc: %d\0".as_ptr()) as *const u8), (*((((&raw mut (fw_name))) as *mut *const u8)).wrapping_offset((i) as isize)), rc);
 };
                break '__kf_loop_1;
            }
        }
    }
    { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_ois_fw_download\0".as_ptr()) as *const u8), (1036 as i32), ((b"%s FW down End,rc=%d\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8), rc);
 };
    return rc;
}

// source line 1040
unsafe extern "C" fn write_ois_fw(mut fw_data: *mut u8, mut endianness: u32, mut fw_param: *mut cam_cmd_ois_fw_param, mut io_master_info: camera_io_master, mut i2c_operation: u8) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut setting: cam_sensor_i2c_reg_setting = core::mem::zeroed::<cam_sensor_i2c_reg_setting>();
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cnt: i32 = 0 as i32;
    let mut wcnt: i32 = 0 as i32;
    let mut vaddr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut data_type: u16 = 0 as u16;
    let mut len_per_write: u16 = 0 as u16;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_End: {
        rc = (0 as i32);
        ptr = fw_data;
        cnt = (0 as i32);
        wcnt = (0 as i32);
        vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        data_type = ((core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_data_type)) as *const u8)) as u16);
        len_per_write = (({ let __a: u32 = core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_len_per_write)) as *const u32); let __b: u32 = ((core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_data_type)) as *const u8)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
        vaddr = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof((((16u64)).wrapping_mul(((len_per_write) as u64))));
    {
    }
} else {
    _res = vmalloc_noprof((((16u64)).wrapping_mul(((len_per_write) as u64))));
}
_res } };
        if (!(!(vaddr).is_null())) {
            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"write_ois_fw\0".as_ptr()) as *const u8), (1057 as i32), ((b"Failed in allocating i2c_array: size: %u\0".as_ptr()) as *const u8), (((16u64)).wrapping_mul(((len_per_write) as u64))));
 };
            return ((12 as i32)).wrapping_neg();
        }
        (setting).reg_setting = ((vaddr) as *mut cam_sensor_i2c_reg_array);
        (setting).addr_type = ((core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_addr_type)) as *const u8)) as u32);
        (setting).data_type = ((core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_data_type)) as *const u8)) as u32);
        (setting).size = ((len_per_write) as u32);
        (setting).delay = ((core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_delayUs)) as *const u32)) as u16);
        {
            wcnt = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = wcnt; let __nv = __old.wrapping_add(((len_per_write) as i32)); wcnt = __nv; __nv }; }
                if !(((((wcnt) as u32)) < ({ let __a: u32 = core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_size)) as *const u32); let __b: u32 = ((data_type) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
                {
                    cnt = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; { let __old = ptr; let __nv = __old.wrapping_offset((((data_type) as i32)) as isize); ptr = __nv; __nv } }; }
                        if !(((cnt) < (((len_per_write) as i32)))) { break '__kf_loop_2; }
                        ((*((setting).reg_setting).wrapping_offset((cnt) as isize))).reg_addr = ((((core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_reg_addr)) as *const u32)).wrapping_add(((wcnt) as u32)))).wrapping_add(((cnt) as u32)));
                        if ((endianness) == ((0 as u32))) {
                            ((*((setting).reg_setting).wrapping_offset((cnt) as isize))).reg_data = ((swap_high_byte_and_low_byte(ptr, ((data_type) as u8))) as u32);
                        } else {
                            if ((endianness) == ((((1 as i32)) as u32))) {
                                match ((((data_type) as i32)) as i128) {
                                    1 => '__kf_sw_3: {
                                        ((*((setting).reg_setting).wrapping_offset((cnt) as isize))).reg_data = (((*(ptr))) as u32);
                                        break '__kf_sw_3;
                                    },
                                    2 => '__kf_sw_3: {
                                        ((*((setting).reg_setting).wrapping_offset((cnt) as isize))).reg_data = (((*(((ptr) as *mut u16)))) as u32);
                                        break '__kf_sw_3;
                                    },
                                    _ => '__kf_sw_3: {
                                        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"write_ois_fw\0".as_ptr()) as *const u8), (1086 as i32), ((b"Unsupported data type\0".as_ptr()) as *const u8));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__lbl_End;
                                    },
                                }
                            }
                        }
                        ((*((setting).reg_setting).wrapping_offset((cnt) as isize))).delay = core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_delayUs)) as *const u32);
                        ((*((setting).reg_setting).wrapping_offset((cnt) as isize))).data_mask = (0 as u32);
                    }
                }
                if ((((i2c_operation) as i32)) == ((0 as i32))) {
                    rc = camera_io_dev_write((((&raw mut (io_master_info))) as *mut camera_io_master), (((&raw mut (setting))) as *mut cam_sensor_i2c_reg_setting));
                } else {
                    if ((((((i2c_operation) as i32)) == ((1 as i32)))) || (((((i2c_operation) as i32)) == ((2 as i32))))) {
                        rc = camera_io_dev_write_continuous((((&raw mut (io_master_info))) as *mut camera_io_master), (((&raw mut (setting))) as *mut cam_sensor_i2c_reg_setting), i2c_operation);
                    }
                }
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"write_ois_fw\0".as_ptr()) as *const u8), (1107 as i32), ((b"Failed in Applying i2c wrt settings\0".as_ptr()) as *const u8));
 };
                    break '__kf_loop_1;
                }
            }
        }
    } // label: End
    vfree(((vaddr) as *const core::ffi::c_void));
    vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return rc;
    0 as i32
}

// source line 1119
unsafe extern "C" fn cam_ois_fw_download_v2(mut o_ctrl: *mut cam_ois_ctrl_t) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut fw_param: *mut cam_cmd_ois_fw_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_ois_fw_param);
    let mut fw_size: u32 = 0 as u32;
    let mut len_per_write: u16 = 0 as u16;
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut fw: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut count: u8 = 0 as u8;
    let mut cont_wr_flag: u8 = 0 as u8;
    '__lbl_release_firmware: {
        rc = (0 as i32);
        fw_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_ois_fw_param);
        len_per_write = (0 as u16);
        ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        fw = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
        count = (0 as u8);
        cont_wr_flag = (0 as u8);
        if (!(!(o_ctrl).is_null())) {
            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1132 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((((*(o_ctrl)).i2c_fw_version_data).is_settings_valid) == ((1 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1137 as i32), ((b"check version to decide FW download\0".as_ptr()) as *const u8));
 };
}
 };
            rc = cam_ois_apply_settings(o_ctrl, (((&raw mut (*(o_ctrl)).i2c_fw_version_data)) as *mut i2c_settings_array));
            if ((((rc) == (((11 as i32)).wrapping_neg()))) && (((((*(o_ctrl)).io_master_info).master_type) == ((1 as i32))))) {
                { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1142 as i32), ((b"CCI HW is resetting: Reapplying FW init settings\0".as_ptr()) as *const u8));
 };
                usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
                rc = cam_ois_apply_settings(o_ctrl, (((&raw mut (*(o_ctrl)).i2c_fw_version_data)) as *mut i2c_settings_array));
            }
            if ((delete_request((((&raw mut (*(o_ctrl)).i2c_fw_version_data)) as *mut i2c_settings_array))) < ((0 as i32))) {
                { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1150 as i32), ((b"Fail deleting i2c_fw_version_data: rc: %d\0".as_ptr()) as *const u8), rc);
 };
            }
            if ((rc) == ((0 as i32))) {
                { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1154 as i32), ((b"OIS FW version matched, skipping FW download\0".as_ptr()) as *const u8));
 };
                return rc;
            } else {
                if ((rc) == ((1 as i32))) {
                    { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1157 as i32), ((b"OIS FW version not matched, load FW\0".as_ptr()) as *const u8));
 };
                } else {
                    { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1159 as i32), ((b"OIS FW version check failed,rc=%d\0".as_ptr()) as *const u8), rc);
 };
                }
            }
        }
        {
            count = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((((count) as i32)) < (((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).fw_info).fw_count)) as *const u8)) as i32)))) { break '__kf_loop_1; }
                fw_param = (((((((&raw mut ((*(o_ctrl)).fw_info).fw_param)) as *mut cam_cmd_ois_fw_param)).wrapping_offset((count) as isize))) as *mut cam_cmd_ois_fw_param);
                fw_size = core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_size)) as *const u32);
                len_per_write = (({ let __a: u32 = core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_len_per_write)) as *const u32); let __b: u32 = ((core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_data_type)) as *const u8)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
                { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1169 as i32), ((b"count: %d, fw_size: %d, data_type: %d, len_per_write: %d\0".as_ptr()) as *const u8), ((count) as i32), fw_size, ((core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_data_type)) as *const u8)) as i32), ((len_per_write) as i32));
 };
}
 };
                dev = (((&raw mut (*((*(o_ctrl)).pdev)).dev)) as *mut device);
                rc = request_firmware((((&raw mut (fw))) as *mut *const firmware), (((((&raw mut (*(fw_param)).fw_name)) as *mut u8)) as *const u8), dev);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1175 as i32), ((b"Failed to locate %s\0".as_ptr()) as *const u8), (((&raw mut (*(fw_param)).fw_name)) as *mut u8));
 };
                    return rc;
                }
                if (((((((0 as i32)) == (rc))) && ((((core::ptr::null_mut::<core::ffi::c_void>() as *const firmware)) != (fw))))) && (((((fw_size) as u64)) <= ((((*(fw)).size).wrapping_sub(((core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_start_pos)) as *const u32)) as u64))))))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1183 as i32), ((b"fw init\0".as_ptr()) as *const u8));
 };
}
 };
                    if ((((*((((&raw mut (*(o_ctrl)).i2c_fw_init_data)) as *mut i2c_settings_array)).wrapping_offset((count) as isize))).is_settings_valid) == ((1 as i32))) {
                        rc = cam_ois_apply_settings(o_ctrl, (((((((&raw mut (*(o_ctrl)).i2c_fw_init_data)) as *mut i2c_settings_array)).wrapping_offset((count) as isize))) as *mut i2c_settings_array));
                        if ((((rc) == (((11 as i32)).wrapping_neg()))) && (((((*(o_ctrl)).io_master_info).master_type) == ((1 as i32))))) {
                            { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1190 as i32), ((b"CCI HW is resetting: Reapplying FW init settings\0".as_ptr()) as *const u8));
 };
                            usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
                            rc = cam_ois_apply_settings(o_ctrl, (((((((&raw mut (*(o_ctrl)).i2c_fw_init_data)) as *mut i2c_settings_array)).wrapping_offset((count) as isize))) as *mut i2c_settings_array));
                        }
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1198 as i32), ((b"Cannot apply FW init settings %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_release_firmware;
                        } else {
                            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1201 as i32), ((b"OIS FW init settings success\0".as_ptr()) as *const u8));
 };
}
 };
                        }
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1206 as i32), ((b"send fw, operation %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_operation)) as *const u8)) as i32));
 };
}
 };
                    ptr = ((((*(fw)).data).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_start_pos)) as *const u32)) as isize)) as *mut u8);
                    if ((((core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_operation)) as *const u8)) as i32)) == ((1 as i32))) {
                        cont_wr_flag = (0 as u8);
                    } else {
                        if ((((core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_operation)) as *const u8)) as i32)) == ((3 as i32))) {
                            cont_wr_flag = (((1 as i32)) as u8);
                        } else {
                            if ((((core::ptr::read_unaligned(((&raw mut (*(fw_param)).fw_operation)) as *const u8)) as i32)) == ((5 as i32))) {
                                cont_wr_flag = (((2 as i32)) as u8);
                            }
                        }
                    }
                    write_ois_fw(ptr, ((((((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).fw_info).endianness)) as *const u8)) as i32)) & ((15 as i32)))) as u32), fw_param, (*(o_ctrl)).io_master_info, cont_wr_flag);
                    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1220 as i32), ((b"fw finalize\0".as_ptr()) as *const u8));
 };
}
 };
                    if ((((*((((&raw mut (*(o_ctrl)).i2c_fw_finalize_data)) as *mut i2c_settings_array)).wrapping_offset((count) as isize))).is_settings_valid) == ((1 as i32))) {
                        rc = cam_ois_apply_settings(o_ctrl, (((((((&raw mut (*(o_ctrl)).i2c_fw_finalize_data)) as *mut i2c_settings_array)).wrapping_offset((count) as isize))) as *mut i2c_settings_array));
                        if ((((rc) == (((11 as i32)).wrapping_neg()))) && (((((*(o_ctrl)).io_master_info).master_type) == ((1 as i32))))) {
                            { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1227 as i32), ((b"CCI HW is resetting: Reapplying FW finalize settings\0".as_ptr()) as *const u8));
 };
                            usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
                            rc = cam_ois_apply_settings(o_ctrl, (((((((&raw mut (*(o_ctrl)).i2c_fw_finalize_data)) as *mut i2c_settings_array)).wrapping_offset((count) as isize))) as *mut i2c_settings_array));
                        }
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1235 as i32), ((b"Cannot apply FW finalize settings %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_release_firmware;
                        } else {
                            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_fw_download_v2\0".as_ptr()) as *const u8), (1238 as i32), ((b"OIS FW finalize settings success\0".as_ptr()) as *const u8));
 };
}
 };
                        }
                    }
                }
                if ((fw) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const firmware))) {
                    release_firmware(fw);
                    fw = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
                }
            }
        }
    } // label: release_firmware
    if ((fw) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const firmware))) {
        release_firmware(fw);
        fw = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    }
    return rc;
    0 as i32
}

// source line 1265
unsafe extern "C" fn cam_ois_pkt_parse(mut o_ctrl: *mut cam_ois_ctrl_t, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut total_cmd_buf_in_bytes: u32 = 0 as u32;
    let mut cmm_hdr: *mut common_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut common_header);
    let mut generic_ptr: u64 = 0 as u64;
    let mut ioctl_ctrl: *mut cam_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
    let mut dev_config: cam_config_dev_cmd = core::mem::zeroed::<cam_config_dev_cmd>();
    let mut i2c_reg_settings: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut generic_pkt_addr: u64 = 0 as u64;
    let mut pkt_len: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut csl_packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut csl_packet_u: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut len_of_buff: u64 = 0 as u64;
    let mut offset: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cmd_buf: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut soc_private: *mut cam_ois_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_soc_private);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut ps: *const flash_ois_function = (core::ptr::null_mut::<core::ffi::c_void>() as *const flash_ois_function);
    let mut j: i32 = 0 as i32;
    let mut parklens_power_down: bool = false;
    let mut parklens_state: i32 = 0 as i32;
    let mut qtime_ns: u64 = 0 as u64;
    let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    let mut i2c_read_settings: i2c_settings_array = core::mem::zeroed::<i2c_settings_array>();
    let mut ois_endianness: u8 = 0 as u8;
    let mut exit_result: i32 = 0 as i32;
    '__lbl_put_ref: {
        '__lbl_end: {
            '__lbl_pwr_dwn: {
                rc = (0 as i32);
                i = (0 as i32);
                total_cmd_buf_in_bytes = (0 as u32);
                cmm_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut common_header);
                ioctl_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
                i2c_reg_settings = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
                cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
                remain_len = (0 as u64);
                csl_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
                csl_packet_u = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
                len_of_buff = (0 as u64);
                offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                soc_private = ((((*(o_ctrl)).soc_info).soc_private) as *mut cam_ois_soc_private);
                power_info = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
                microsec = (0 as i64);
                ps = (((&raw const (pflash_ois))) as *const flash_ois_function);
                j = (0 as i32);
                parklens_power_down = ((1 as i32)) != 0;
                parklens_state = (0 as i32);
                ioctl_ctrl = ((arg) as *mut cam_control);
                if (copy_from_user((((((&raw mut (dev_config))) as *mut cam_config_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(ioctl_ctrl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) != 0 {
                    return ((14 as i32)).wrapping_neg();
                }
                rc = cam_mem_get_cpu_buf((((dev_config).packet_handle) as i32), (((&raw mut (generic_pkt_addr))) as *mut u64), (((&raw mut (pkt_len))) as *mut u64));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1302 as i32), ((b"error in converting command Handle Error: %d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
                remain_len = pkt_len;
                if (((((64u64)) > (pkt_len))) || ((((dev_config).offset) >= (((pkt_len).wrapping_sub((64u64))))))) {
                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1312 as i32), ((b"Inval cam_packet strut size: %zu, len_of_buff: %zu\0".as_ptr()) as *const u8), (64u64), pkt_len);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_put_ref;
                }
                { let __old = remain_len; let __nv = __old.wrapping_sub((dev_config).offset); remain_len = __nv; __nv };
                csl_packet_u = ((((generic_pkt_addr).wrapping_add((((((dev_config).offset) as u32)) as u64)))) as *mut cam_packet);
                rc = cam_packet_util_copy_pkt_to_kmd(csl_packet_u, (((&raw mut (csl_packet))) as *mut *mut cam_packet), remain_len);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1322 as i32), ((b"Copying packet to KMD failed\0".as_ptr()) as *const u8));
 };
                    break '__lbl_put_ref;
                }
                match ((((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32)))) as i128) {
                    0 => '__kf_sw_1: {
                        { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1329 as i32), ((b"CAM_OIS_PACKET_OPCODE_INIT,num_cmd_buf %d\0".as_ptr()) as *const u8), (*(csl_packet)).num_cmd_buf);
 };
}
 };
                        offset = ((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32);
                        { let __old = offset; let __nv = __old.wrapping_offset(({ let __a: u64 = (((*(csl_packet)).cmd_buf_offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); offset = __nv; __nv };
                        cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
                        {
                            i = (0 as i32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u32)) < ((*(csl_packet)).num_cmd_buf))) { break '__kf_loop_2; }
                                rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1339 as i32), ((b"Invalid cmd desc\0".as_ptr()) as *const u8));
 };
                                    break '__lbl_end;
                                }
                                total_cmd_buf_in_bytes = ((*(cmd_desc).wrapping_offset((i) as isize))).length;
                                if (!((total_cmd_buf_in_bytes) != 0)) {
                                    continue '__kf_loop_2;
                                }
                                rc = cam_mem_get_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle, (((&raw mut (generic_ptr))) as *mut u64), (((&raw mut (len_of_buff))) as *mut u64));
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1351 as i32), ((b"Failed to get cpu buf : 0x%x\0".as_ptr()) as *const u8), ((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
 };
                                    break '__lbl_end;
                                }
                                cmd_buf = ((generic_ptr) as *mut u32);
                                if (!(!(cmd_buf).is_null())) {
                                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1356 as i32), ((b"invalid cmd buf\0".as_ptr()) as *const u8));
 };
                                    rc = ((22 as i32)).wrapping_neg();
                                    cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                                    break '__lbl_end;
                                }
                                if ((((len_of_buff) < ((8u64)))) || (((((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)) > (((len_of_buff).wrapping_sub((8u64))))))) {
                                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1366 as i32), ((b"Invalid length for sensor cmd\0".as_ptr()) as *const u8));
 };
                                    rc = ((22 as i32)).wrapping_neg();
                                    cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                                    break '__lbl_end;
                                }
                                remain_len = ((len_of_buff).wrapping_sub(((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64)));
                                { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u64 = ((((*(cmd_desc).wrapping_offset((i) as isize))).offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                                cmm_hdr = ((cmd_buf) as *mut common_header);
                                { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1376 as i32), ((b"cmm_hdr->cmd_type: %d\0".as_ptr()) as *const u8), (((*(cmm_hdr)).cmd_type) as i32));
 };
}
 };
                                match (((((*(cmm_hdr)).cmd_type) as i32)) as i128) {
                                    4 => '__kf_sw_3: {
                                        rc = cam_ois_slaveInfo_pkt_parser(o_ctrl, cmd_buf, remain_len);
                                        if ((rc) < ((0 as i32))) {
                                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1383 as i32), ((b"Failed in parsing slave info\0".as_ptr()) as *const u8));
 };
                                            break '__kf_sw_3;
                                        }
                                        break '__kf_sw_3;
                                    },
                                    2 | 3 => '__kf_sw_3: {
                                        { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1390 as i32), ((b"Received power settings buffer\0".as_ptr()) as *const u8));
 };
}
 };
                                        if (((0 as i32)) != (parklens_atomic_read((((&raw mut ((*(o_ctrl)).parklens_ctrl).parklens_state)) as *mut atomic_t)))) {
                                            ois_parklens_thread_stop(o_ctrl, (((3 as i32)) as u32));
                                            parklens_power_down = ois_parklens_power_down(o_ctrl);
                                            if ((((parklens_power_down) as i32)) == ((0 as i32))) {
                                                { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1398 as i32), ((b"[OISParklensLog] May be need reset OIS\0".as_ptr()) as *const u8));
 };
                                            }
                                            ois_deinit_parklens_info(o_ctrl);
                                            { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1402 as i32), ((b"[OISParklensLog] stop parklens thread, powerdown:%d\0".as_ptr()) as *const u8), ((parklens_power_down) as i32));
 };
}
 };
                                        } else {
                                            { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1405 as i32), ((b"[OISParklensLog] parklens thread is invalid, powerdown:%d\0".as_ptr()) as *const u8), ((parklens_power_down) as i32));
 };
}
 };
                                        }
                                        if ((((parklens_power_down) as i32)) == ((1 as i32))) {
                                            { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1409 as i32), ((b"[OISParklensLog] need power up again\0".as_ptr()) as *const u8));
 };
}
 };
                                            rc = cam_sensor_update_power_settings(((cmd_buf) as *mut core::ffi::c_void), total_cmd_buf_in_bytes, power_info, remain_len);
                                            { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1414 as i32), ((b"[OISParklensLog] power up again successed\0".as_ptr()) as *const u8));
 };
}
 };
                                            if (rc) != 0 {
                                                { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1417 as i32), ((b"[OISParklensLog] Failed:parse power settings: %d\0".as_ptr()) as *const u8), rc);
 };
                                                return rc;
                                            }
                                        } else {
                                            { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1421 as i32), ((b"[OISParklensLog] no need repower up again\0".as_ptr()) as *const u8));
 };
                                        }
                                        break '__kf_sw_3;
                                    },
                                    17 => '__kf_sw_3: {
                                        { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1428 as i32), ((b"Received fwInfo buffer,total_cmd_buf_in_bytes: %d\0".as_ptr()) as *const u8), total_cmd_buf_in_bytes);
 };
}
 };
                                        rc = cam_ois_fw_info_pkt_parser(o_ctrl, cmd_buf, ((total_cmd_buf_in_bytes) as u64));
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1433 as i32), ((b"Failed: parse fw info settings\0".as_ptr()) as *const u8));
 };
                                            break '__kf_sw_3;
                                        }
                                        break '__kf_sw_3;
                                    },
                                    _ => '__kf_sw_3: {
                                        if ((((*(o_ctrl)).i2c_init_data).is_settings_valid) == ((0 as i32))) {
                                            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1440 as i32), ((b"Received init/config settings\0".as_ptr()) as *const u8));
 };
}
 };
                                            i2c_reg_settings = (((&raw mut (*(o_ctrl)).i2c_init_data)) as *mut i2c_settings_array);
                                            (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                                            (*(i2c_reg_settings)).request_id = (0 as i64);
                                            rc = cam_sensor_i2c_command_parser((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, ((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg));
                                            if ((rc) < ((0 as i32))) {
                                                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1451 as i32), ((b"init parsing failed: %d\0".as_ptr()) as *const u8), rc);
 };
                                                break '__kf_sw_3;
                                            }
                                        } else {
                                            if (((((((*(o_ctrl)).is_ois_calib) as i32)) != ((0 as i32)))) && (((((*(o_ctrl)).i2c_calib_data).is_settings_valid) == ((0 as i32))))) {
                                                { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1458 as i32), ((b"Received calib settings\0".as_ptr()) as *const u8));
 };
}
 };
                                                i2c_reg_settings = (((&raw mut (*(o_ctrl)).i2c_calib_data)) as *mut i2c_settings_array);
                                                (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                                                (*(i2c_reg_settings)).request_id = (0 as i64);
                                                rc = cam_sensor_i2c_command_parser((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, ((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg));
                                                if ((rc) < ((0 as i32))) {
                                                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1468 as i32), ((b"Calib parsing failed: %d\0".as_ptr()) as *const u8), rc);
 };
                                                    break '__kf_sw_3;
                                                }
                                            } else {
                                                if ((((*(o_ctrl)).i2c_fwinit_data).is_settings_valid) == ((0 as i32))) {
                                                    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1472 as i32), ((b"received fwinit settings\0".as_ptr()) as *const u8));
 };
}
 };
                                                    i2c_reg_settings = (((&raw mut (*(o_ctrl)).i2c_fwinit_data)) as *mut i2c_settings_array);
                                                    (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                                                    (*(i2c_reg_settings)).request_id = (0 as i64);
                                                    rc = cam_sensor_i2c_command_parser((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, ((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg));
                                                    if ((rc) < ((0 as i32))) {
                                                        { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1483 as i32), ((b"fw init parsing failed: %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
                                                        break '__kf_sw_3;
                                                    }
                                                } else {
                                                    if ((((*(o_ctrl)).i2c_postinit_data).is_settings_valid) == ((0 as i32))) {
                                                        { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1488 as i32), ((b"received postinit settings\0".as_ptr()) as *const u8));
 };
}
 };
                                                        i2c_reg_settings = (((&raw mut (*(o_ctrl)).i2c_postinit_data)) as *mut i2c_settings_array);
                                                        (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                                                        (*(i2c_reg_settings)).request_id = (0 as i64);
                                                        rc = cam_sensor_i2c_command_parser((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, ((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg));
                                                        if ((rc) < ((0 as i32))) {
                                                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1499 as i32), ((b"post init parsing failed: %d\0".as_ptr()) as *const u8), rc);
 };
                                                            return rc;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        break '__kf_sw_3;
                                    },
                                }
                                cam_mem_put_cpu_buf(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
                                if ((rc) < ((0 as i32))) {
                                    break '__lbl_end;
                                }
                            }
                        }
                        if (((*(o_ctrl)).cam_ois_state) != ((((2 as i32)) as u32))) {
                            if ((((parklens_power_down) as i32)) == ((1 as i32))) {
                                { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1514 as i32), ((b"[OISParklensLog] OIS Power up start\0".as_ptr()) as *const u8));
 };
}
 };
                                rc = cam_ois_power_up(o_ctrl);
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1517 as i32), ((b" OIS Power up failed\0".as_ptr()) as *const u8));
 };
                                    break '__lbl_end;
                                }
                            }
                        }
                        { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1525 as i32), ((b"ois_fw_flag: %d, customized_ois_flag %d\0".as_ptr()) as *const u8), (((*(o_ctrl)).ois_fw_flag) as i32), ((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).customized_ois_flag)) as *const u8)) as i32));
 };
}
 };
                        if (core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).customized_ois_flag)) as *const u8)) != 0 {
                            {
                                j = (0 as i32);
                                let mut __kf_first_4: bool = true;
                                '__kf_loop_4: loop {
                                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                    if !(((((j) as u64)) < ((1 as u64)))) { break '__kf_loop_4; }
                                    if ((((((*(ps).wrapping_offset((j) as isize))).flag) as i32)) == (((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).customized_ois_flag)) as *const u8)) as i32))) {
                                        rc = ((((*(ps).wrapping_offset((j) as isize))).mi_ois_pkt_download).unwrap_unchecked())(o_ctrl);
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1532 as i32), ((b"Failed OIS Customer Pkt Download\0".as_ptr()) as *const u8));
 };
                                            break '__lbl_pwr_dwn;
                                        }
                                        (*(o_ctrl)).cam_ois_state = (((2 as i32)) as u32);
                                        rc = delete_request((((&raw mut (*(o_ctrl)).i2c_fwinit_data)) as *mut i2c_settings_array));
                                        if ((rc) < ((0 as i32))) {
                                            { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1540 as i32), ((b"Fail deleting fwinit data: rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                            rc = (0 as i32);
                                        }
                                        { cam_print_log((3 as i32), (20 as i32), (3 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1544 as i32), ((b"%s use flash_ois_function %d\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8), j);
 };
                                        break '__kf_loop_4;
                                    }
                                }
                            }
                        } else {
                            if ((*(o_ctrl)).ois_fw_flag) != 0 {
                                { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1551 as i32), ((b"fw_count: %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).fw_info).fw_count)) as *const u8)) as i32));
 };
}
 };
                                if ((((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).fw_info).fw_count)) as *const u8)) as i32)) != ((0 as i32))) {
                                    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
                                    { if core::hint::unlikely((((((debug_mdl) & ((9223372036854775808 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (63 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1555 as i32), ((b"%s start firmware download\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8));
 };
}
 };
                                    rc = cam_ois_fw_download_v2(o_ctrl);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1559 as i32), ((b"Failed OIS FW Download v2\0".as_ptr()) as *const u8));
 };
                                        break '__lbl_pwr_dwn;
                                    }
                                    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
                                    { microsec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
                                    { if core::hint::unlikely((((((debug_mdl) & ((9223372036854775808 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (63 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1566 as i32), ((b"%s end firmware download, occupy time is: %ld ms\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8), { let __a: i64 = microsec; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
 };
                                } else {
                                    if ((((*(o_ctrl)).i2c_fwinit_data).is_settings_valid) == ((1 as i32))) {
                                        rc = cam_ois_apply_settings(o_ctrl, (((&raw mut (*(o_ctrl)).i2c_fwinit_data)) as *mut i2c_settings_array));
                                        if ((((rc) == (((11 as i32)).wrapping_neg()))) && (((((*(o_ctrl)).io_master_info).master_type) == ((1 as i32))))) {
                                            { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1576 as i32), ((b"Reapplying fwinit settings\0".as_ptr()) as *const u8));
 };
                                            usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
                                            rc = cam_ois_apply_settings(o_ctrl, (((&raw mut (*(o_ctrl)).i2c_fwinit_data)) as *mut i2c_settings_array));
                                        }
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1584 as i32), ((b"Cannot apply fwinit data %d\0".as_ptr()) as *const u8), rc);
 };
                                            break '__lbl_pwr_dwn;
                                        } else {
                                            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1587 as i32), ((b"OIS fwinit settings success\0".as_ptr()) as *const u8));
 };
}
 };
                                        }
                                        ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
                                        { if core::hint::unlikely((((((debug_mdl) & ((9223372036854775808 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (63 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1591 as i32), ((b"%s start firmware download\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8));
 };
}
 };
                                        rc = cam_ois_fw_download(o_ctrl);
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1595 as i32), ((b"Failed OIS FW Download\0".as_ptr()) as *const u8));
 };
                                            break '__lbl_pwr_dwn;
                                        }
                                        ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
                                        { microsec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
                                        { if core::hint::unlikely((((((debug_mdl) & ((9223372036854775808 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (63 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1602 as i32), ((b"%s end firmware download, occupy time is: %ld ms\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8), { let __a: i64 = microsec; let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b });
 };
}
 };
                                    }
                                }
                            }
                            if ((((*(o_ctrl)).i2c_init_data).is_settings_valid) == ((1 as i32))) {
                                rc = cam_ois_apply_settings(o_ctrl, (((&raw mut (*(o_ctrl)).i2c_init_data)) as *mut i2c_settings_array));
                                if ((((rc) == (((11 as i32)).wrapping_neg()))) && (((((*(o_ctrl)).io_master_info).master_type) == ((1 as i32))))) {
                                    { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1613 as i32), ((b"CCI HW is restting: Reapplying INIT settings\0".as_ptr()) as *const u8));
 };
                                    usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
                                    rc = cam_ois_apply_settings(o_ctrl, (((&raw mut (*(o_ctrl)).i2c_init_data)) as *mut i2c_settings_array));
                                }
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1622 as i32), ((b"Cannot apply Init settings: rc = %d\0".as_ptr()) as *const u8), rc);
 };
                                    break '__lbl_pwr_dwn;
                                } else {
                                    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1625 as i32), ((b"apply Init settings success\0".as_ptr()) as *const u8));
 };
}
 };
                                }
                            }
                            if ((*(o_ctrl)).is_ois_calib) != 0 {
                                rc = cam_ois_apply_settings(o_ctrl, (((&raw mut (*(o_ctrl)).i2c_calib_data)) as *mut i2c_settings_array));
                                if ((((rc) == (((11 as i32)).wrapping_neg()))) && (((((*(o_ctrl)).io_master_info).master_type) == ((1 as i32))))) {
                                    { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1635 as i32), ((b"CCI HW is restting: Reapplying calib settings\0".as_ptr()) as *const u8));
 };
                                    usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
                                    rc = cam_ois_apply_settings(o_ctrl, (((&raw mut (*(o_ctrl)).i2c_calib_data)) as *mut i2c_settings_array));
                                }
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1641 as i32), ((b"Cannot apply calib data\0".as_ptr()) as *const u8));
 };
                                    break '__lbl_pwr_dwn;
                                } else {
                                    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1644 as i32), ((b"apply calib data settings success\0".as_ptr()) as *const u8));
 };
}
 };
                                }
                            }
                            (*(o_ctrl)).cam_ois_state = (((2 as i32)) as u32);
                            rc = delete_request((((&raw mut (*(o_ctrl)).i2c_fwinit_data)) as *mut i2c_settings_array));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1653 as i32), ((b"Fail deleting fwinit data: rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                rc = (0 as i32);
                            }
                            {
                                i = (0 as i32);
                                let mut __kf_first_5: bool = true;
                                '__kf_loop_5: loop {
                                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((2 as i32)))) { break '__kf_loop_5; }
                                    if ((((*((((&raw mut (*(o_ctrl)).i2c_fw_init_data)) as *mut i2c_settings_array)).wrapping_offset((i) as isize))).is_settings_valid) == ((1 as i32))) {
                                        rc = delete_request((((((((&raw mut (*(o_ctrl)).i2c_fw_init_data)) as *mut i2c_settings_array)).wrapping_offset((i) as isize))) as *mut i2c_settings_array));
                                        if ((rc) < ((0 as i32))) {
                                            { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1662 as i32), ((b"Fail deleting i2c_fw_init_data: rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                            rc = (0 as i32);
                                        }
                                    }
                                    if ((((*((((&raw mut (*(o_ctrl)).i2c_fw_finalize_data)) as *mut i2c_settings_array)).wrapping_offset((i) as isize))).is_settings_valid) == ((1 as i32))) {
                                        rc = delete_request((((((((&raw mut (*(o_ctrl)).i2c_fw_finalize_data)) as *mut i2c_settings_array)).wrapping_offset((i) as isize))) as *mut i2c_settings_array));
                                        if ((rc) < ((0 as i32))) {
                                            { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1670 as i32), ((b"Fail deleting i2c_fw_finalize_data: rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                            rc = (0 as i32);
                                        }
                                    }
                                }
                            }
                            if ((((*(o_ctrl)).i2c_postinit_data).is_settings_valid) == ((1 as i32))) {
                                rc = cam_ois_apply_settings(o_ctrl, (((&raw mut (*(o_ctrl)).i2c_postinit_data)) as *mut i2c_settings_array));
                                if ((((rc) == (((11 as i32)).wrapping_neg()))) && (((((*(o_ctrl)).io_master_info).master_type) == ((1 as i32))))) {
                                    { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1683 as i32), ((b"CCI HW is restting: Reapplying postinit settings\0".as_ptr()) as *const u8));
 };
                                    usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
                                    rc = cam_ois_apply_settings(o_ctrl, (((&raw mut (*(o_ctrl)).i2c_postinit_data)) as *mut i2c_settings_array));
                                }
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1691 as i32), ((b"Cannot apply postinit data %d\0".as_ptr()) as *const u8), rc);
 };
                                    break '__lbl_pwr_dwn;
                                } else {
                                    { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1694 as i32), ((b"OIS postinit settings success\0".as_ptr()) as *const u8));
 };
}
 };
                                }
                            }
                            rc = delete_request((((&raw mut (*(o_ctrl)).i2c_postinit_data)) as *mut i2c_settings_array));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1701 as i32), ((b"Fail deleting postinit data: rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                rc = (0 as i32);
                            }
                        }
                        rc = delete_request((((&raw mut (*(o_ctrl)).i2c_init_data)) as *mut i2c_settings_array));
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1710 as i32), ((b"Fail deleting Init data: rc: %d\0".as_ptr()) as *const u8), rc);
 };
                        }
                        rc = delete_request((((&raw mut (*(o_ctrl)).i2c_calib_data)) as *mut i2c_settings_array));
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1715 as i32), ((b"Fail deleting Calibration data: rc: %d\0".as_ptr()) as *const u8), rc);
 };
                            rc = (0 as i32);
                        }
                        break '__kf_sw_1;
                    },
                    1 => '__kf_sw_1: {
                        { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1720 as i32), ((b"CAM_OIS_PACKET_OPCODE_OIS_CONTROL\0".as_ptr()) as *const u8));
 };
}
 };
                        if (((*(o_ctrl)).cam_ois_state) < ((((2 as i32)) as u32))) {
                            rc = ((22 as i32)).wrapping_neg();
                            { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1725 as i32), ((b"Not in right state to control OIS: %d\0".as_ptr()) as *const u8), (*(o_ctrl)).cam_ois_state);
 };
                            break '__lbl_end;
                        }
                        offset = ((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32);
                        { let __old = offset; let __nv = __old.wrapping_offset(({ let __a: u64 = (((*(csl_packet)).cmd_buf_offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); offset = __nv; __nv };
                        cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
                        i2c_reg_settings = (((&raw mut (*(o_ctrl)).i2c_mode_data)) as *mut i2c_settings_array);
                        (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                        (*(i2c_reg_settings)).request_id = (0 as i64);
                        rc = cam_sensor_i2c_command_parser((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, cmd_desc, (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg));
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1738 as i32), ((b"OIS pkt parsing failed: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_end;
                        }
                        rc = cam_ois_apply_settings(o_ctrl, i2c_reg_settings);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1744 as i32), ((b"Cannot apply mode settings\0".as_ptr()) as *const u8));
 };
                            break '__lbl_end;
                        }
                        rc = delete_request(i2c_reg_settings);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1751 as i32), ((b"Fail deleting Mode data: rc: %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_end;
                        }
                        break '__kf_sw_1;
                    },
                    2 => '__kf_sw_1: {
                        {
                            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1760 as i32), ((b"CAM_OIS_PACKET_OPCODE_READ\0".as_ptr()) as *const u8));
 };
}
 };
                            if (((*(o_ctrl)).cam_ois_state) < ((((2 as i32)) as u32))) {
                                rc = ((22 as i32)).wrapping_neg();
                                { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1766 as i32), ((b"Not in right state to read OIS: %d\0".as_ptr()) as *const u8), (*(o_ctrl)).cam_ois_state);
 };
                                break '__lbl_end;
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1770 as i32), ((b"number of I/O configs: %d:\0".as_ptr()) as *const u8), (*(csl_packet)).num_io_configs);
 };
}
 };
                            if (((*(csl_packet)).num_io_configs) == ((0 as u32))) {
                                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1772 as i32), ((b"No I/O configs to process\0".as_ptr()) as *const u8));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            INIT_LIST_HEAD((((&raw mut (i2c_read_settings).list_head)) as *mut list_head));
                            io_cfg = (((((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*(csl_packet)).io_configs_offset) as isize)) as *mut cam_buf_io_cfg);
                            if ((io_cfg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg))) {
                                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1785 as i32), ((b"I/O config is invalid(NULL)\0".as_ptr()) as *const u8));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            offset = ((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32);
                            { let __old = offset; let __nv = __old.wrapping_offset(({ let __a: u64 = (((*(csl_packet)).cmd_buf_offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); offset = __nv; __nv };
                            cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
                            (i2c_read_settings).is_settings_valid = (1 as i32);
                            (i2c_read_settings).request_id = (0 as i64);
                            rc = cam_sensor_i2c_command_parser((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), (((&raw mut (i2c_read_settings))) as *mut i2c_settings_array), cmd_desc, (1 as i32), ((((io_cfg).wrapping_offset(((0 as i32)) as isize))) as *mut cam_buf_io_cfg));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1799 as i32), ((b"OIS read pkt parsing failed: %d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_end;
                            }
                            mutex_lock((((&raw mut (*(o_ctrl)).read_buf_lock)) as *mut mutex));
                            rc = cam_sensor_util_add_read_buf_to_list((((&raw mut (*(o_ctrl)).read_buf_list)) as *mut list_head), (*((((&raw mut (*(io_cfg)).mem_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1807 as i32), ((b"Add read buf to list failed rc:%d\0".as_ptr()) as *const u8), rc);
 };
                                mutex_unlock((((&raw mut (*(o_ctrl)).read_buf_lock)) as *mut mutex));
                                break '__lbl_end;
                            }
                            mutex_unlock((((&raw mut (*(o_ctrl)).read_buf_lock)) as *mut mutex));
                            rc = cam_sensor_util_get_current_qtimer_ns((((&raw mut (qtime_ns))) as *mut u64));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1815 as i32), ((b"failed to get qtimer rc:%d\0".as_ptr()) as *const u8));
 };
                                break '__lbl_end;
                            }
                            rc = cam_sensor_i2c_read_and_write_data((((&raw mut (i2c_read_settings))) as *mut i2c_settings_array), (((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1829 as i32), ((b"cannot read data rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                delete_request((((&raw mut (i2c_read_settings))) as *mut i2c_settings_array));
                                break '__lbl_end;
                            }
                            if (((*(csl_packet)).num_io_configs) > ((((1 as i32)) as u32))) {
                                rc = cam_sensor_util_write_qtimer_to_io_buffer(qtime_ns, ((((io_cfg).wrapping_offset(((1 as i32)) as isize))) as *mut cam_buf_io_cfg));
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1839 as i32), ((b"write qtimer failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                    delete_request((((&raw mut (i2c_read_settings))) as *mut i2c_settings_array));
                                    break '__lbl_end;
                                }
                            }
                            rc = delete_request((((&raw mut (i2c_read_settings))) as *mut i2c_settings_array));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1848 as i32), ((b"Failed in deleting the read settings\0".as_ptr()) as *const u8));
 };
                                break '__lbl_end;
                            }
                            break '__kf_sw_1;
                        }
                    },
                    3 => '__kf_sw_1: {
                        {
                            { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1855 as i32), ((b"CAM_OIS_PACKET_OPCODE_WRITE_TIME\0".as_ptr()) as *const u8));
 };
}
 };
                            if (((*(o_ctrl)).cam_ois_state) < ((((2 as i32)) as u32))) {
                                rc = ((22 as i32)).wrapping_neg();
                                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1860 as i32), ((b"Not in right state to write time to OIS: %d\0".as_ptr()) as *const u8), (*(o_ctrl)).cam_ois_state);
 };
                                break '__lbl_end;
                            }
                            offset = ((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32);
                            { let __old = offset; let __nv = __old.wrapping_offset(({ let __a: u64 = (((*(csl_packet)).cmd_buf_offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); offset = __nv; __nv };
                            cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
                            i2c_reg_settings = (((&raw mut (*(o_ctrl)).i2c_time_data)) as *mut i2c_settings_array);
                            (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                            (*(i2c_reg_settings)).request_id = (0 as i64);
                            rc = cam_sensor_i2c_command_parser((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, cmd_desc, (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1873 as i32), ((b"OIS pkt parsing failed: %d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_end;
                            }
                            if ((((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).fw_info).fw_count)) as *const u8)) as i32)) > ((0 as i32))) {
                                ois_endianness = ((((((((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).fw_info).endianness)) as *const u8)) as i32)) & ((240 as i32)))) >> (((4 as i32)) as u32))) as u8);
                                rc = cam_ois_update_time(i2c_reg_settings, ((ois_endianness) as u32));
                            } else {
                                rc = cam_ois_update_time(i2c_reg_settings, (((1 as i32)) as u32));
                            }
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1884 as i32), ((b"Cannot update time\0".as_ptr()) as *const u8));
 };
                                break '__lbl_end;
                            }
                            rc = cam_ois_apply_settings(o_ctrl, i2c_reg_settings);
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1890 as i32), ((b"Cannot apply mode settings\0".as_ptr()) as *const u8));
 };
                                break '__lbl_end;
                            }
                            rc = delete_request(i2c_reg_settings);
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1897 as i32), ((b"Fail deleting Mode data: rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_end;
                            }
                            break '__kf_sw_1;
                        }
                    },
                    4 => '__kf_sw_1: {
                        {
                            exit_result = parklens_atomic_read((((&raw mut ((*(o_ctrl)).parklens_ctrl).exit_result)) as *mut atomic_t));
                            parklens_state = parklens_atomic_read((((&raw mut ((*(o_ctrl)).parklens_ctrl).parklens_state)) as *mut atomic_t));
                            { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1909 as i32), ((b"[OISParklensLog] Received parklens buffer parklens_state %d\0".as_ptr()) as *const u8), parklens_state);
 };
                            if ((((parklens_state) != ((0 as i32)))) || ((((*(o_ctrl)).cam_ois_state) < ((((2 as i32)) as u32))))) {
                                rc = ((22 as i32)).wrapping_neg();
                                { cam_print_log((3 as i32), (61 as i32), (2 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1916 as i32), ((b"[OISParklensLog] Not in right state to do parklens: %d/%d, exit result %d release power control right\0".as_ptr()) as *const u8), (*(o_ctrl)).cam_ois_state, parklens_state, exit_result);
 };
                                ois_parklens_thread_stop(o_ctrl, (((2 as i32)) as u32));
                                ois_deinit_parklens_info(o_ctrl);
                                return rc;
                            }
                            i2c_reg_settings = (((&raw mut (*(o_ctrl)).i2c_parklens_data)) as *mut i2c_settings_array);
                            (*(i2c_reg_settings)).request_id = (0 as i64);
                            (*(i2c_reg_settings)).is_settings_valid = (1 as i32);
                            offset = (((((&raw mut (*(csl_packet)).payload)) as *mut [u64; 1])) as *mut u32);
                            { let __old = offset; let __nv = __old.wrapping_offset(({ let __a: u64 = (((*(csl_packet)).cmd_buf_offset) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); offset = __nv; __nv };
                            cmd_desc = ((offset) as *mut cam_cmd_buf_desc);
                            rc = cam_sensor_i2c_command_parser((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), i2c_reg_settings, cmd_desc, (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1937 as i32), ((b"[OISParklensLog] Failed:parse parklens settings: %d\0".as_ptr()) as *const u8), rc);
 };
                                delete_request(i2c_reg_settings);
                                return rc;
                            }
                            ois_parklens_thread_trigger(o_ctrl);
                            break '__kf_sw_1;
                        }
                    },
                    _ => '__kf_sw_1: {
                        { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_pkt_parse\0".as_ptr()) as *const u8), (1948 as i32), ((b"Invalid Opcode: %d\0".as_ptr()) as *const u8), ((((*(csl_packet)).header).op_code) & ((((16777215 as i32)) as u32))));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    },
                }
                if (!((rc) != 0)) {
                    break '__lbl_end;
                }
            } // label: pwr_dwn
            cam_ois_power_down(o_ctrl);
        } // label: end
        cam_common_mem_free(((csl_packet) as *mut core::ffi::c_void));
    } // label: put_ref
    cam_mem_put_cpu_buf((((dev_config).packet_handle) as i32));
    return rc;
    0 as i32
}

// source line 1965
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ois_shutdown(mut o_ctrl: *mut cam_ois_ctrl_t) {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut soc_private: *mut cam_ois_soc_private = ((((*(o_ctrl)).soc_info).soc_private) as *mut cam_ois_soc_private);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
    if (((0 as i32)) != (parklens_atomic_read((((&raw mut ((*(o_ctrl)).parklens_ctrl).parklens_state)) as *mut atomic_t)))) {
        ois_parklens_thread_stop(o_ctrl, (((2 as i32)) as u32));
        { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_ois_shutdown\0".as_ptr()) as *const u8), (1977 as i32), ((b"[OISParklensLog] exit parklens with powerdown in shutdown\0".as_ptr()) as *const u8));
 };
    } else {
        { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_ois_shutdown\0".as_ptr()) as *const u8), (1980 as i32), ((b"[OISParklensLog] parklens is invalid in shutdown\0".as_ptr()) as *const u8));
 };
    }
    if (((*(o_ctrl)).cam_ois_state) == ((0 as u32))) {
        return;
    }
    if (((*(o_ctrl)).cam_ois_state) >= ((((2 as i32)) as u32))) {
        if (((0 as i32)) == (((ois_parklens_power_down(o_ctrl)) as i32))) {
            rc = cam_ois_power_down(o_ctrl);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_shutdown\0".as_ptr()) as *const u8), (1992 as i32), ((b"OIS Power down failed\0".as_ptr()) as *const u8));
 };
            }
            { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_ois_shutdown\0".as_ptr()) as *const u8), (1993 as i32), ((b"[OISParklensLog] parklens isn't powerdown\0".as_ptr()) as *const u8));
 };
        } else {
            { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_ois_shutdown\0".as_ptr()) as *const u8), (1995 as i32), ((b"[OISParklensLog] parklens has been powerdown\0".as_ptr()) as *const u8));
 };
        }
    } else {
        { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_ois_shutdown\0".as_ptr()) as *const u8), (2000 as i32), ((b"[OISParklensLog] shut down but not in CONFIG, parklens powerdown: %d\0".as_ptr()) as *const u8), ((ois_parklens_power_down(o_ctrl)) as i32));
 };
    }
    if (((*(o_ctrl)).cam_ois_state) >= ((((1 as i32)) as u32))) {
        rc = cam_destroy_device_hdl(((*(o_ctrl)).bridge_intf).device_hdl);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_shutdown\0".as_ptr()) as *const u8), (2007 as i32), ((b"destroying the device hdl\0".as_ptr()) as *const u8));
 };
        }
        ((*(o_ctrl)).bridge_intf).device_hdl = ((1 as i32)).wrapping_neg();
        ((*(o_ctrl)).bridge_intf).link_hdl = ((1 as i32)).wrapping_neg();
        ((*(o_ctrl)).bridge_intf).session_hdl = ((1 as i32)).wrapping_neg();
    }
    if ((((*(o_ctrl)).i2c_fwinit_data).is_settings_valid) == ((1 as i32))) {
        delete_request((((&raw mut (*(o_ctrl)).i2c_fwinit_data)) as *mut i2c_settings_array));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(o_ctrl)).i2c_fw_init_data)) as *mut i2c_settings_array)).wrapping_offset((i) as isize))).is_settings_valid) == ((1 as i32))) {
                rc = delete_request((((((((&raw mut (*(o_ctrl)).i2c_fw_init_data)) as *mut i2c_settings_array)).wrapping_offset((i) as isize))) as *mut i2c_settings_array));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_shutdown\0".as_ptr()) as *const u8), (2021 as i32), ((b"Fail deleting i2c_fw_init_data: rc: %d\0".as_ptr()) as *const u8), rc);
 };
                }
            }
            if ((((*((((&raw mut (*(o_ctrl)).i2c_fw_finalize_data)) as *mut i2c_settings_array)).wrapping_offset((i) as isize))).is_settings_valid) == ((1 as i32))) {
                rc = delete_request((((((((&raw mut (*(o_ctrl)).i2c_fw_finalize_data)) as *mut i2c_settings_array)).wrapping_offset((i) as isize))) as *mut i2c_settings_array));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_shutdown\0".as_ptr()) as *const u8), (2027 as i32), ((b"Fail deleting i2c_fw_finalize_data: rc: %d\0".as_ptr()) as *const u8), rc);
 };
                }
            }
        }
    }
    if ((((*(o_ctrl)).i2c_fw_version_data).is_settings_valid) == ((1 as i32))) {
        rc = delete_request((((&raw mut (*(o_ctrl)).i2c_fw_version_data)) as *mut i2c_settings_array));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_shutdown\0".as_ptr()) as *const u8), (2035 as i32), ((b"Fail deleting i2c_fw_version_data: rc: %d\0".as_ptr()) as *const u8), rc);
 };
        }
    }
    if ((((*(o_ctrl)).i2c_mode_data).is_settings_valid) == ((1 as i32))) {
        delete_request((((&raw mut (*(o_ctrl)).i2c_mode_data)) as *mut i2c_settings_array));
    }
    if ((((*(o_ctrl)).i2c_calib_data).is_settings_valid) == ((1 as i32))) {
        delete_request((((&raw mut (*(o_ctrl)).i2c_calib_data)) as *mut i2c_settings_array));
    }
    if ((((*(o_ctrl)).i2c_init_data).is_settings_valid) == ((1 as i32))) {
        delete_request((((&raw mut (*(o_ctrl)).i2c_init_data)) as *mut i2c_settings_array));
    }
    if ((((*(o_ctrl)).i2c_postinit_data).is_settings_valid) == ((1 as i32))) {
        delete_request((((&raw mut (*(o_ctrl)).i2c_postinit_data)) as *mut i2c_settings_array));
    }
    if (((0 as i32)) != (parklens_atomic_read((((&raw mut ((*(o_ctrl)).parklens_ctrl).parklens_state)) as *mut atomic_t)))) {
        ois_deinit_parklens_info(o_ctrl);
        { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_ois_shutdown\0".as_ptr()) as *const u8), (2054 as i32), ((b"[OISParklensLog] parklens is not valid, deinit parklens info\0".as_ptr()) as *const u8));
 };
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_setting) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } });
    (*(power_info)).power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    (*(power_info)).power_down_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
    (*(power_info)).power_down_setting_size = (0 as u16);
    (*(power_info)).power_setting_size = (0 as u16);
    (*(o_ctrl)).cam_ois_state = (0 as u32);
}

// source line 2075
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ois_driver_cmd(mut o_ctrl: *mut cam_ois_ctrl_t, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ois_cap: cam_ois_query_cap_t = core::mem::zeroed::<cam_ois_query_cap_t>();
    let mut cmd: *mut cam_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
    let mut soc_private: *mut cam_ois_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_soc_private);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    let mut parklens_power_down: bool = false;
    '__lbl_release_mutex: {
        rc = (0 as i32);
        i = (0 as i32);
        ois_cap = { let mut __init: cam_ois_query_cap_t = core::mem::zeroed();
__init.slot_info = (0 as u32);
__init };
        cmd = ((arg) as *mut cam_control);
        soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_soc_private);
        power_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
        parklens_power_down = ((1 as i32)) != 0;
        if (((!(!(o_ctrl).is_null()))) || ((!(!(cmd).is_null())))) {
            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2085 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(cmd)).handle_type) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2091 as i32), ((b"Invalid handle type: %d\0".as_ptr()) as *const u8), (*(cmd)).handle_type);
 };
            return ((22 as i32)).wrapping_neg();
        }
        soc_private = ((((*(o_ctrl)).soc_info).soc_private) as *mut cam_ois_soc_private);
        power_info = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
        mutex_lock((((&raw mut (*(o_ctrl)).ois_mutex)) as *mut mutex));
        match (((*(cmd)).op_code) as i128) {
            257 => '__kf_sw_1: {
                core::ptr::write_unaligned(((&raw mut (ois_cap).slot_info)) as *mut u32, ((*(o_ctrl)).soc_info).index);
                if (copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (ois_cap))) as *mut cam_ois_query_cap_t)) as *const core::ffi::c_void), (6u64))) != 0 {
                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2107 as i32), ((b"Failed Copy to User\0".as_ptr()) as *const u8));
 };
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_release_mutex;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2111 as i32), ((b"ois_cap: ID: %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (ois_cap).slot_info)) as *const u32));
 };
}
 };
                break '__kf_sw_1;
            },
            258 => '__kf_sw_1: {
                rc = cam_ois_get_dev_handle(o_ctrl, arg);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2116 as i32), ((b"Failed to acquire dev\0".as_ptr()) as *const u8));
 };
                    break '__lbl_release_mutex;
                }
                (*(o_ctrl)).cam_ois_state = (((1 as i32)) as u32);
                break '__kf_sw_1;
            },
            259 => '__kf_sw_1: {
                if (((*(o_ctrl)).cam_ois_state) != ((((2 as i32)) as u32))) {
                    rc = ((22 as i32)).wrapping_neg();
                    { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2127 as i32), ((b"Not in right state for start : %d\0".as_ptr()) as *const u8), (*(o_ctrl)).cam_ois_state);
 };
                    break '__lbl_release_mutex;
                }
                (*(o_ctrl)).cam_ois_state = (((3 as i32)) as u32);
                break '__kf_sw_1;
            },
            261 => '__kf_sw_1: {
                rc = cam_ois_pkt_parse(o_ctrl, arg);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2135 as i32), ((b"Failed in ois pkt Parsing\0".as_ptr()) as *const u8));
 };
                    break '__lbl_release_mutex;
                }
                break '__kf_sw_1;
            },
            262 => '__kf_sw_1: {
                if (((*(o_ctrl)).cam_ois_state) == ((((3 as i32)) as u32))) {
                    rc = ((22 as i32)).wrapping_neg();
                    { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2143 as i32), ((b"Cant release ois: in start state\0".as_ptr()) as *const u8));
 };
                    break '__lbl_release_mutex;
                }
                parklens_power_down = ois_parklens_power_down(o_ctrl);
                { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2151 as i32), ((b"[OISParklensLog] CAM_RELEASE_DEV is_parklens_power_down status %d/%d\0".as_ptr()) as *const u8), ((parklens_power_down) as i32), (*(o_ctrl)).cam_ois_state);
 };
                if (((*(o_ctrl)).cam_ois_state) == ((((2 as i32)) as u32))) {
                    if ((((parklens_power_down) as i32)) == ((0 as i32))) {
                        { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2154 as i32), ((b"cam_ois_power_down\0".as_ptr()) as *const u8));
 };
}
 };
                        rc = cam_ois_power_down(o_ctrl);
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2157 as i32), ((b"OIS Power down failed\0".as_ptr()) as *const u8));
 };
                            break '__lbl_release_mutex;
                        }
                    }
                }
                if ((((*(o_ctrl)).bridge_intf).device_hdl) == (((1 as i32)).wrapping_neg())) {
                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2167 as i32), ((b"link hdl: %d device hdl: %d\0".as_ptr()) as *const u8), ((*(o_ctrl)).bridge_intf).device_hdl, ((*(o_ctrl)).bridge_intf).link_hdl);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_release_mutex;
                }
                rc = cam_destroy_device_hdl(((*(o_ctrl)).bridge_intf).device_hdl);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2173 as i32), ((b"destroying the device hdl\0".as_ptr()) as *const u8));
 };
                }
                ((*(o_ctrl)).bridge_intf).device_hdl = ((1 as i32)).wrapping_neg();
                ((*(o_ctrl)).bridge_intf).link_hdl = ((1 as i32)).wrapping_neg();
                ((*(o_ctrl)).bridge_intf).session_hdl = ((1 as i32)).wrapping_neg();
                (*(o_ctrl)).cam_ois_state = (0 as u32);
                if ((((parklens_power_down) as i32)) == ((0 as i32))) {
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_setting) as *const core::ffi::c_void)); } });
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } } else { { kvfree((((*(power_info)).power_down_setting) as *const core::ffi::c_void)); } });
                    (*(power_info)).power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
                    (*(power_info)).power_down_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
                    (*(power_info)).power_down_setting_size = (0 as u16);
                    (*(power_info)).power_setting_size = (0 as u16);
                }
                if ((((*(o_ctrl)).i2c_mode_data).is_settings_valid) == ((1 as i32))) {
                    delete_request((((&raw mut (*(o_ctrl)).i2c_mode_data)) as *mut i2c_settings_array));
                }
                if ((((*(o_ctrl)).i2c_calib_data).is_settings_valid) == ((1 as i32))) {
                    delete_request((((&raw mut (*(o_ctrl)).i2c_calib_data)) as *mut i2c_settings_array));
                }
                if ((((*(o_ctrl)).i2c_init_data).is_settings_valid) == ((1 as i32))) {
                    delete_request((((&raw mut (*(o_ctrl)).i2c_init_data)) as *mut i2c_settings_array));
                }
                if ((((*(o_ctrl)).i2c_fwinit_data).is_settings_valid) == ((1 as i32))) {
                    delete_request((((&raw mut (*(o_ctrl)).i2c_fwinit_data)) as *mut i2c_settings_array));
                }
                if ((((*(o_ctrl)).i2c_postinit_data).is_settings_valid) == ((1 as i32))) {
                    delete_request((((&raw mut (*(o_ctrl)).i2c_postinit_data)) as *mut i2c_settings_array));
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
                        if ((((*((((&raw mut (*(o_ctrl)).i2c_fw_init_data)) as *mut i2c_settings_array)).wrapping_offset((i) as isize))).is_settings_valid) == ((1 as i32))) {
                            rc = delete_request((((((((&raw mut (*(o_ctrl)).i2c_fw_init_data)) as *mut i2c_settings_array)).wrapping_offset((i) as isize))) as *mut i2c_settings_array));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2212 as i32), ((b"Fail deleting i2c_fw_init_data: rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                rc = (0 as i32);
                            }
                        }
                        if ((((*((((&raw mut (*(o_ctrl)).i2c_fw_finalize_data)) as *mut i2c_settings_array)).wrapping_offset((i) as isize))).is_settings_valid) == ((1 as i32))) {
                            rc = delete_request((((((((&raw mut (*(o_ctrl)).i2c_fw_finalize_data)) as *mut i2c_settings_array)).wrapping_offset((i) as isize))) as *mut i2c_settings_array));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2220 as i32), ((b"Fail deleting i2c_fw_finalize_data: rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                rc = (0 as i32);
                            }
                        }
                    }
                }
                if (((1 as i32)) == (((core::ptr::read_unaligned(((&raw mut ((*(o_ctrl)).opcode).fw_mem_store)) as *const bool)) as i32))) {
                    cam_fw_mem_store(o_ctrl);
                }
                break '__kf_sw_1;
            },
            260 => '__kf_sw_1: {
                if (((*(o_ctrl)).cam_ois_state) != ((((3 as i32)) as u32))) {
                    rc = ((22 as i32)).wrapping_neg();
                    { cam_print_log((3 as i32), (20 as i32), (2 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2238 as i32), ((b"Not in right state for stop : %d\0".as_ptr()) as *const u8), (*(o_ctrl)).cam_ois_state);
 };
                    break '__lbl_release_mutex;
                }
                (*(o_ctrl)).cam_ois_state = (((2 as i32)) as u32);
                break '__kf_sw_1;
            },
            264 => '__kf_sw_1: {
                { if core::hint::unlikely((((((debug_mdl) & ((1048576 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (20 as i32), (4 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2244 as i32), ((b"Flush recveived\0".as_ptr()) as *const u8));
 };
}
 };
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (20 as i32), (1 as i32), ((b"cam_ois_driver_cmd\0".as_ptr()) as *const u8), (2247 as i32), ((b"invalid opcode: %d\0".as_ptr()) as *const u8), (*(cmd)).op_code);
 };
                break '__lbl_release_mutex;
            },
        }
    } // label: release_mutex
    mutex_lock((((&raw mut (*(o_ctrl)).read_buf_lock)) as *mut mutex));
    cam_sensor_util_release_read_buf((((&raw mut (*(o_ctrl)).read_buf_list)) as *mut list_head));
    mutex_unlock((((&raw mut (*(o_ctrl)).read_buf_lock)) as *mut mutex));
    mutex_unlock((((&raw mut (*(o_ctrl)).ois_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2259
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ois_fw_version_set(mut fw_version: u64, mut name: *mut u8) {
    let mut rc: bool = ((0 as i32)) != 0;
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            if (((((0 as i32)) == (((((*((((&raw mut (ois_firmware))) as *mut ois_firmware_info)).wrapping_offset((i) as isize))).is_valid) as i32)))) || ((((0 as i32)) == (strcmp((((((&raw mut ((*((((&raw mut (ois_firmware))) as *mut ois_firmware_info)).wrapping_offset((i) as isize))).name)) as *mut u8)) as *const u8), ((name) as *const u8)))))) {
                strcpy((((&raw mut ((*((((&raw mut (ois_firmware))) as *mut ois_firmware_info)).wrapping_offset((i) as isize))).name)) as *mut u8), ((name) as *const u8));
                ((*((((&raw mut (ois_firmware))) as *mut ois_firmware_info)).wrapping_offset((i) as isize))).fw_version = fw_version;
                ((*((((&raw mut (ois_firmware))) as *mut ois_firmware_info)).wrapping_offset((i) as isize))).is_valid = ((1 as i32)) != 0;
                rc = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    { cam_print_log((3 as i32), (62 as i32), (3 as i32), ((b"ois_fw_version_set\0".as_ptr()) as *const u8), (2278 as i32), ((b"index:%d cach version:%s, name:%s version:0x%llx\0".as_ptr()) as *const u8), i, (if ((((rc) as i32)) == ((1 as i32))) { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), name, fw_version);
 };
}

// source line 2281
unsafe extern "C" fn cam_ois_fw_set(mut kmessage: *const u8, mut kp: *const kernel_param) -> i32 {
    return (0 as i32);
}

// source line 2287
unsafe extern "C" fn cam_ois_fw_get(mut buffer: *mut u8, mut kp: *const kernel_param) -> i32 {
    let mut buff_max_size: u16 = (((2048 as i32)) as u16);
    let mut ret: u16 = (0 as u16);
    let mut i: u16 = 0 as u16;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((((*((((&raw mut (ois_firmware))) as *mut ois_firmware_info)).wrapping_offset((i) as isize))).is_valid) as i32)) == ((1 as i32)))) && (((((i) as i32)) < ((5 as i32)))))) { break '__kf_loop_1; }
            { let __old = ret; let __nv = __old.wrapping_add(((scnprintf((buffer).wrapping_offset((((ret) as i32)) as isize), ((buff_max_size) as u64), ((b"%s : 0x%llx\n\0".as_ptr()) as *const u8), (((&raw mut ((*((((&raw mut (ois_firmware))) as *mut ois_firmware_info)).wrapping_offset((i) as isize))).name)) as *mut u8), ((*((((&raw mut (ois_firmware))) as *mut ois_firmware_info)).wrapping_offset((i) as isize))).fw_version)) as u16)); ret = __nv; __nv };
        }
    }
    return ((ret) as i32);
}

// source line 2310
unsafe extern "C" fn cam_ois_i2c_modes_util(mut io_master_info: *mut camera_io_master, mut i2c_list: *mut i2c_settings_list) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    if (((*(i2c_list)).op_code) == ((0 as u32))) {
        rc = camera_io_dev_write(io_master_info, (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting));
        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"cam_ois_i2c_modes_util\0".as_ptr()) as *const u8), (2324 as i32), ((b"[OISParklensLog] write addr: %x  data: %x delay %d\0".as_ptr()) as *const u8), (*(((*(i2c_list)).i2c_settings).reg_setting)).reg_addr, (*(((*(i2c_list)).i2c_settings).reg_setting)).reg_data, ((((*(i2c_list)).i2c_settings).delay) as i32));
 };
}
 };
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"cam_ois_i2c_modes_util\0".as_ptr()) as *const u8), (2327 as i32), ((b"[OISParklensLog] Failed in Applying i2c wrt settings\0".as_ptr()) as *const u8));
 };
            return rc;
        }
    } else {
        if (((*(i2c_list)).op_code) == ((((2 as i32)) as u32))) {
            rc = camera_io_dev_write_continuous(io_master_info, (((&raw mut (*(i2c_list)).i2c_settings)) as *mut cam_sensor_i2c_reg_setting), (((2 as i32)) as u8));
            { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"cam_ois_i2c_modes_util\0".as_ptr()) as *const u8), (2339 as i32), ((b"[OISParklensLog] write continuous addr: %x  data: %x delay %d\0".as_ptr()) as *const u8), (*(((*(i2c_list)).i2c_settings).reg_setting)).reg_addr, (*(((*(i2c_list)).i2c_settings).reg_setting)).reg_data, ((((*(i2c_list)).i2c_settings).delay) as i32));
 };
}
 };
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"cam_ois_i2c_modes_util\0".as_ptr()) as *const u8), (2343 as i32), ((b"[OISParklensLog] Failed to seq write I2C settings: %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
        } else {
            if (((*(i2c_list)).op_code) == ((((5 as i32)) as u32))) {
                size = ((*(i2c_list)).i2c_settings).size;
                {
                    i = (0 as u32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (size))) { break '__kf_loop_1; }
                        rc = camera_io_dev_poll(io_master_info, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_addr, ((((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_data) as u16), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).data_mask, ((*(i2c_list)).i2c_settings).addr_type, ((*(i2c_list)).i2c_settings).data_type, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).delay);
                        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"cam_ois_i2c_modes_util\0".as_ptr()) as *const u8), (2361 as i32), ((b"[OISParklensLog] poll  addr: %x  data: %x delay %d\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_data, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).delay);
 };
}
 };
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"cam_ois_i2c_modes_util\0".as_ptr()) as *const u8), (2364 as i32), ((b"[OISParklensLog] i2c poll apply setting Fail\0".as_ptr()) as *const u8));
 };
                            return rc;
                        }
                    }
                }
            }
        }
    }
    return rc;
}

// source line 2372
unsafe extern "C" fn ois_parklens_thread_func(mut arg: *mut core::ffi::c_void) -> i32 {
    let mut parklens_ctrl: *mut cam_ois_parklens_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_parklens_ctrl_t);
    let mut soc_private: *mut cam_ois_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_soc_private);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
    let mut o_ctrl: *mut cam_ois_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_ctrl_t);
    let mut i2c_set: *mut i2c_settings_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
    let mut i2c_list: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut i2c_list_last: *mut i2c_settings_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
    let mut ois_parklens_time_with_ms: i32 = 0 as i32;
    let mut delaytimes: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut parklens_opcode: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_exit_without_powerdown: {
        '__lbl_exit_with_powerdown: {
            parklens_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_parklens_ctrl_t);
            soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_soc_private);
            power_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_ctrl_t);
            o_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_ctrl_t);
            i2c_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array);
            i2c_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
            i2c_list_last = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list);
            ois_parklens_time_with_ms = (100 as i32);
            delaytimes = (0 as i32);
            i = (0 as i32);
            parklens_opcode = (0 as i32);
            rc = (0 as i32);
            if (!(!(arg).is_null())) {
                rc = ((22 as i32)).wrapping_neg();
                parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (1 as i32));
                { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2388 as i32), ((b"[OISParklensLog] ois_parklens_thread_func arg is NULL\0".as_ptr()) as *const u8));
 };
            } else {
                o_ctrl = ((arg) as *mut cam_ois_ctrl_t);
                parklens_ctrl = (((&raw mut (*(o_ctrl)).parklens_ctrl)) as *mut cam_ois_parklens_ctrl_t);
                soc_private = ((((*(o_ctrl)).soc_info).soc_private) as *mut cam_ois_soc_private);
                i2c_set = (((&raw mut (*(o_ctrl)).i2c_parklens_data)) as *mut i2c_settings_array);
                power_info = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
            }
            parklens_event_set((((&raw mut (*(parklens_ctrl)).start_event)) as *mut parklens_event));
            if ((rc) < ((0 as i32))) {
                break '__lbl_exit_without_powerdown;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2401 as i32), ((b"[OISParklensLog] parklens thread start up\0".as_ptr()) as *const u8));
 };
}
 };
            '__kf_loop_1: while ((ois_parklens_time_with_ms) > ((0 as i32))) {
                parklens_opcode = parklens_atomic_read((((&raw mut (*(parklens_ctrl)).parklens_opcode)) as *mut atomic_t));
                if ((parklens_opcode) >= ((2 as i32))) {
                    if ((parklens_opcode) == ((3 as i32))) {
                        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2407 as i32), ((b"[OISParklensLog] exit parklens thread no need power off\0".as_ptr()) as *const u8));
 };
}
 };
                        parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (2 as i32));
                        break '__lbl_exit_without_powerdown;
                    } else {
                        if ((parklens_opcode) == ((2 as i32))) {
                            { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2413 as i32), ((b"[OISParklensLog] exit parklens thread no need power off\0".as_ptr()) as *const u8));
 };
}
 };
                            parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (3 as i32));
                            break '__lbl_exit_with_powerdown;
                        } else {
                            { cam_print_log((3 as i32), (61 as i32), (2 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2419 as i32), ((b"[OISParklensLog] Invalid opcode for parklens %d\0".as_ptr()) as *const u8), parklens_opcode);
 };
                            continue '__kf_loop_1;
                        }
                    }
                }
                if ((i2c_set) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_array))) {
                    { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2425 as i32), ((b"[OISParklensLog] parklens Invalid parklens settings\0".as_ptr()) as *const u8));
 };
                    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (4 as i32));
                    break '__lbl_exit_with_powerdown;
                } else {
                    if (((*(i2c_set)).is_settings_valid) != ((1 as i32))) {
                        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2431 as i32), ((b"[OISParklensLog] parklens settings is not valid\0".as_ptr()) as *const u8));
 };
                        parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (4 as i32));
                        break '__lbl_exit_with_powerdown;
                    } else {
                        if (!((delaytimes) != 0)) {
                            i2c_list_last = i2c_list;
                            if ((i2c_list) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list))) {
                                i2c_list = { {
}
((((((((*((((&raw mut (*(i2c_set)).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
                            } else {
                                i2c_list = { {
}
(((((((((*(i2c_list)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_settings_list) };
                            }
                            if ((((i2c_list_last) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_settings_list)))) && ((list_is_head((((((&raw mut (*(i2c_list)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(i2c_set)).list_head)) as *mut list_head)) as *const list_head))) != 0)) {
                                { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2446 as i32), ((b"[OISParklensLog] parklens settings execute done\0".as_ptr()) as *const u8));
 };
}
 };
                                parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (3 as i32));
                                break '__lbl_exit_with_powerdown;
                            } else {
                                delaytimes = ((((*(i2c_list)).i2c_settings).delay) as i32);
                                ((*(i2c_list)).i2c_settings).delay = (0 as u16);
                                {
                                    i = (0 as i32);
                                    let mut __kf_first_2: bool = true;
                                    '__kf_loop_2: loop {
                                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                        if !(((((i) as u32)) < (((*(i2c_list)).i2c_settings).size))) { break '__kf_loop_2; }
                                        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2459 as i32), ((b"[OISParklensLog] Address 0x%x data 0x%x delay time %d ms\0".as_ptr()) as *const u8), ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_addr, ((*(((*(i2c_list)).i2c_settings).reg_setting).wrapping_offset((i) as isize))).reg_data, delaytimes);
 };
}
 };
                                    }
                                }
                                rc = cam_ois_i2c_modes_util((((&raw mut (*(o_ctrl)).io_master_info)) as *mut camera_io_master), i2c_list);
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2466 as i32), ((b"[OISParklensLog] parklens step failed, %d\0".as_ptr()) as *const u8), rc);
 };
                                    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (5 as i32));
                                    break '__lbl_exit_with_powerdown;
                                } else {
                                    { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2474 as i32), ((b"[OISParklensLog] ois_parklens_thread_func arg time(ms)/state %d/%d\0".as_ptr()) as *const u8), delaytimes, (*(parklens_ctrl)).parklens_state);
 };
}
 };
                                }
                            }
                        } else {
                            { let __old = delaytimes; let __nv = (__old).wrapping_sub(1); delaytimes = __nv; __nv };
                            usleep_range((((990 as i32)) as u64), (((1010 as i32)) as u64));
                            { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2482 as i32), ((b"[OISParklensLog] delay time %d ms\0".as_ptr()) as *const u8), delaytimes);
 };
}
 };
                        }
                    }
                }
                { let __old = ois_parklens_time_with_ms; let __nv = (__old).wrapping_sub(1); ois_parklens_time_with_ms = __nv; __old };
                if (((0 as i32)) == (ois_parklens_time_with_ms)) {
                    { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2487 as i32), ((b"[OISParklensLog] ois parklens time exceed! power down\0".as_ptr()) as *const u8));
 };
                    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (3 as i32));
                }
            }
        } // label: exit_with_powerdown
        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2495 as i32), ((b"[OISParklensLog] parklens thread exit with power down\0".as_ptr()) as *const u8));
 };
}
 };
        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2498 as i32), ((b"[OISParklensLog] parklens thread remaining time(ms)/result %d/%d\0".as_ptr()) as *const u8), ois_parklens_time_with_ms, parklens_atomic_read((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t)));
 };
}
 };
        lock_power_sync_mutex(((*(o_ctrl)).io_master_info).cci_client, (((*(o_ctrl)).cci_i2c_master) as i32));
        rc = cam_ois_power_down(o_ctrl);
        unlock_power_sync_mutex(((*(o_ctrl)).io_master_info).cci_client, (((*(o_ctrl)).cci_i2c_master) as i32));
        if ((rc) < ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2503 as i32), ((b"[OISParklensLog] parklens power down failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
            parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (6 as i32));
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2509 as i32), ((b"[OISParklensLog] parklens thread  power down success\0".as_ptr()) as *const u8));
 };
}
 };
        }
        kfree((((*(power_info)).power_setting) as *const core::ffi::c_void));
        kfree((((*(power_info)).power_down_setting) as *const core::ffi::c_void));
        (*(power_info)).power_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
        (*(power_info)).power_down_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_power_setting);
        (*(power_info)).power_setting_size = (0 as u16);
        (*(power_info)).power_down_setting_size = (0 as u16);
    } // label: exit_without_powerdown
    if ((parklens_atomic_read((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t))) <= ((2 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2521 as i32), ((b"[OISParklensLog] parklens thread exit without power down\0".as_ptr()) as *const u8));
 };
}
 };
        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2524 as i32), ((b"[OISParklensLog] parklens thread exit time(ms)/result %d/%d\0".as_ptr()) as *const u8), ois_parklens_time_with_ms, parklens_atomic_read((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t)));
 };
}
 };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2527 as i32), ((b"[OISParklensLog] parklens thread delete request\0".as_ptr()) as *const u8));
 };
}
 };
    rc = delete_request((((&raw mut (*(o_ctrl)).i2c_parklens_data)) as *mut i2c_settings_array));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"ois_parklens_thread_func\0".as_ptr()) as *const u8), (2530 as i32), ((b"[OISParklensLog] delete parklens request failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    parklens_event_set((((&raw mut (*(parklens_ctrl)).shutdown_event)) as *mut parklens_event));
    parklens_exit_thread(((1 as i32)) != 0);
    return (0 as i32);
    0 as i32
}

// source line 2540
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_ois_parklens_info(mut o_ctrl: *mut cam_ois_ctrl_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut parklens_ctrl: *mut cam_ois_parklens_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_parklens_ctrl_t);
    if (!(!(o_ctrl).is_null())) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"init_ois_parklens_info\0".as_ptr()) as *const u8), (2546 as i32), ((b"[OISParklensLog] failed: o_ctrl %pK\0".as_ptr()) as *const u8), o_ctrl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    parklens_ctrl = (((&raw mut (*(o_ctrl)).parklens_ctrl)) as *mut cam_ois_parklens_ctrl_t);
    { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"init_ois_parklens_info\0".as_ptr()) as *const u8), (2552 as i32), ((b"[OISParklensLog] init parklens: %s %s\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).device_name)) as *mut u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8));
 };
}
 };
    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_opcode)) as *mut atomic_t), (0 as i32));
    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (0 as i32));
    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t), (0 as i32));
    rc = parklens_event_create((((&raw mut (*(parklens_ctrl)).start_event)) as *mut parklens_event));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"init_ois_parklens_info\0".as_ptr()) as *const u8), (2564 as i32), ((b"[OISParklensLog] failed to create start event for parklens\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    rc = parklens_event_create((((&raw mut (*(parklens_ctrl)).shutdown_event)) as *mut parklens_event));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"init_ois_parklens_info\0".as_ptr()) as *const u8), (2572 as i32), ((b"[OISParklensLog] failed to create shutdown event for parklens\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    (*(parklens_ctrl)).parklens_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t), (1 as i32));
    return (0 as i32);
}

// source line 2582
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ois_deinit_parklens_info(mut o_ctrl: *mut cam_ois_ctrl_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut parklens_ctrl: *mut cam_ois_parklens_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_parklens_ctrl_t);
    if (!(!(o_ctrl).is_null())) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"ois_deinit_parklens_info\0".as_ptr()) as *const u8), (2588 as i32), ((b"[OISParklensLog] failed: o_ctrl %pK\0".as_ptr()) as *const u8), o_ctrl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_deinit_parklens_info\0".as_ptr()) as *const u8), (2592 as i32), ((b"[OISParklensLog] deinit parklens: %s\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).device_name)) as *mut u8));
 };
}
 };
    parklens_ctrl = (((&raw mut (*(o_ctrl)).parklens_ctrl)) as *mut cam_ois_parklens_ctrl_t);
    if (((1 as i32)) != (parklens_atomic_read((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t)))) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"ois_deinit_parklens_info\0".as_ptr()) as *const u8), (2598 as i32), ((b"[OISParklensLog] deinit parklens in wrong state\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = parklens_event_destroy((((&raw mut (*(parklens_ctrl)).start_event)) as *mut parklens_event));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"ois_deinit_parklens_info\0".as_ptr()) as *const u8), (2605 as i32), ((b"[OISParklensLog] failed to destroy start event for parklens\0".as_ptr()) as *const u8));
 };
    }
    rc = parklens_event_destroy((((&raw mut (*(parklens_ctrl)).shutdown_event)) as *mut parklens_event));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"ois_deinit_parklens_info\0".as_ptr()) as *const u8), (2610 as i32), ((b"[OISParklensLog] failed to destroy shutdown event for parklens\0".as_ptr()) as *const u8));
 };
    }
    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_opcode)) as *mut atomic_t), (0 as i32));
    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (0 as i32));
    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t), (0 as i32));
    return (0 as i32);
}

// source line 2622
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ois_parklens_power_down(mut o_ctrl: *mut cam_ois_ctrl_t) -> bool {
    let mut is_power_down: bool = ((0 as i32)) != 0;
    let mut parklens_state: i32 = (0 as i32);
    let mut parklens_ctrl: *mut cam_ois_parklens_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_parklens_ctrl_t);
    if (!(!(o_ctrl).is_null())) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"ois_parklens_power_down\0".as_ptr()) as *const u8), (2629 as i32), ((b"[OISParklensLog] failed: o_ctrl %pK\0".as_ptr()) as *const u8), o_ctrl);
 };
        return ((0 as i32)) != 0;
    }
    parklens_ctrl = (((&raw mut (*(o_ctrl)).parklens_ctrl)) as *mut cam_ois_parklens_ctrl_t);
    parklens_state = parklens_atomic_read((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t));
    match ((parklens_state) as i128) {
        2 => '__kf_sw_1: {
            {
                { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_power_down\0".as_ptr()) as *const u8), (2638 as i32), ((b"[OISParklensLog] parklens is running, no need powerdown\0".as_ptr()) as *const u8));
 };
}
 };
                is_power_down = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                if ((parklens_atomic_read((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t))) <= ((2 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_power_down\0".as_ptr()) as *const u8), (2645 as i32), ((b"[OISParklensLog] parklens stop without power down\0".as_ptr()) as *const u8));
 };
}
 };
                    is_power_down = ((0 as i32)) != 0;
                } else {
                    is_power_down = ((1 as i32)) != 0;
                }
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            {
                { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_power_down\0".as_ptr()) as *const u8), (2654 as i32), ((b"[OISParklensLog] parklens is not created, power down\0".as_ptr()) as *const u8));
 };
}
 };
                is_power_down = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"ois_parklens_power_down\0".as_ptr()) as *const u8), (2660 as i32), ((b"[OISParklensLog] Invalid parklens_state %d\0".as_ptr()) as *const u8), parklens_state);
 };
        },
    }
    return is_power_down;
}

// source line 2666
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ois_parklens_thread_trigger(mut o_ctrl: *mut cam_ois_ctrl_t) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut parklens_ctrl: *mut cam_ois_parklens_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_parklens_ctrl_t);
    '__lbl_deinit_parklens: {
        '__lbl_clear_thread: {
            rc = (0 as i32);
            if (!(!(o_ctrl).is_null())) {
                { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"ois_parklens_thread_trigger\0".as_ptr()) as *const u8), (2672 as i32), ((b"[OISParklensLog] failed: o_ctrl %pK\0".as_ptr()) as *const u8), o_ctrl);
 };
                return ((22 as i32)).wrapping_neg();
            }
            rc = init_ois_parklens_info(o_ctrl);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"ois_parklens_thread_trigger\0".as_ptr()) as *const u8), (2678 as i32), ((b"[OISParklensLog] failed to init parklens info %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            parklens_ctrl = (((&raw mut (*(o_ctrl)).parklens_ctrl)) as *mut cam_ois_parklens_ctrl_t);
            parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_opcode)) as *mut atomic_t), (0 as i32));
            parklens_atomic_set((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t), (0 as i32));
            parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t), (1 as i32));
            (*(parklens_ctrl)).parklens_thread = parklens_thread_run(Some(ois_parklens_thread_func), ((o_ctrl) as *mut core::ffi::c_void), ((b"parklens-thread\0".as_ptr()) as *mut u8));
            if (!(!((*(parklens_ctrl)).parklens_thread).is_null())) {
                { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"ois_parklens_thread_trigger\0".as_ptr()) as *const u8), (2697 as i32), ((b"[OISParklensLog] parklens_thread create failed\0".as_ptr()) as *const u8));
 };
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_deinit_parklens;
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_trigger\0".as_ptr()) as *const u8), (2701 as i32), ((b"[OISParklensLog] %s trigger parklens thread\0".as_ptr()) as *const u8), (((&raw mut (*(o_ctrl)).ois_name)) as *mut u8));
 };
}
 };
                parklens_wait_single_event((((&raw mut (*(parklens_ctrl)).start_event)) as *mut parklens_event), (0 as u32));
                rc = parklens_atomic_read((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t));
                if ((rc) > ((0 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_trigger\0".as_ptr()) as *const u8), (2706 as i32), ((b"[OISParklensLog] parklens thread execute failed %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
                    break '__lbl_clear_thread;
                } else {
                    parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t), (2 as i32));
                }
            }
            return rc;
        } // label: clear_thread
        parklens_wait_single_event((((&raw mut (*(parklens_ctrl)).shutdown_event)) as *mut parklens_event), (0 as u32));
        rc = parklens_atomic_read((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t));
        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_trigger\0".as_ptr()) as *const u8), (2718 as i32), ((b"[OISParklensLog] parklens thread exit: %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
        parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t), (1 as i32));
        (*(parklens_ctrl)).parklens_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
        return rc;
    } // label: deinit_parklens
    ois_deinit_parklens_info(o_ctrl);
    return rc;
    0 as i32
}

// source line 2731
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ois_parklens_thread_stop(mut o_ctrl: *mut cam_ois_ctrl_t, mut opcode: u32) -> i32 {
    let mut exit_result: i32 = (0 as i32);
    let mut parklens_state: i32 = (0 as i32);
    let mut parklens_ctrl: *mut cam_ois_parklens_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ois_parklens_ctrl_t);
    if (!(!(o_ctrl).is_null())) {
        { cam_print_log((3 as i32), (61 as i32), (1 as i32), ((b"ois_parklens_thread_stop\0".as_ptr()) as *const u8), (2740 as i32), ((b"[OISParklensLog] failed: o_ctrl %pK\0".as_ptr()) as *const u8), o_ctrl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    parklens_ctrl = (((&raw mut (*(o_ctrl)).parklens_ctrl)) as *mut cam_ois_parklens_ctrl_t);
    parklens_state = parklens_atomic_read((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t));
    exit_result = parklens_atomic_read((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t));
    if ((parklens_state) != ((2 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_stop\0".as_ptr()) as *const u8), (2750 as i32), ((b"[OISParklensLog] parklens thread is in other state: %d\0".as_ptr()) as *const u8), parklens_state);
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    } else {
        if ((exit_result) != ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_stop\0".as_ptr()) as *const u8), (2754 as i32), ((b"[OISParklensLog] parklens thread is already end: %d\0".as_ptr()) as *const u8), exit_result);
 };
}
 };
        } else {
            if ((((opcode) == ((((2 as i32)) as u32)))) || (((opcode) == ((((3 as i32)) as u32))))) {
                parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_opcode)) as *mut atomic_t), ((opcode) as i32));
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_stop\0".as_ptr()) as *const u8), (2760 as i32), ((b"[OISParklensLog] Invalid stop opcode, stop parklens with power down\0".as_ptr()) as *const u8));
 };
}
 };
                parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_opcode)) as *mut atomic_t), (2 as i32));
            }
            { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_stop\0".as_ptr()) as *const u8), (2764 as i32), ((b"[OISParklensLog] wake up parklens thread to stop it\0".as_ptr()) as *const u8));
 };
}
 };
        }
        parklens_wait_single_event((((&raw mut (*(parklens_ctrl)).shutdown_event)) as *mut parklens_event), (0 as u32));
        parklens_atomic_set((((&raw mut (*(parklens_ctrl)).parklens_state)) as *mut atomic_t), (1 as i32));
        (*(parklens_ctrl)).parklens_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
        exit_result = parklens_atomic_read((((&raw mut (*(parklens_ctrl)).exit_result)) as *mut atomic_t));
        if (exit_result) != 0 {
            { cam_print_log((3 as i32), (61 as i32), (3 as i32), ((b"ois_parklens_thread_stop\0".as_ptr()) as *const u8), (2774 as i32), ((b"[OISParklensLog] parklens thread exit status: %d\0".as_ptr()) as *const u8), exit_result);
 };
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((2305843009213693952 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (61 as i32), (4 as i32), ((b"ois_parklens_thread_stop\0".as_ptr()) as *const u8), (2776 as i32), ((b"[OISParklensLog] parklens thread exit failed ! ! !\0".as_ptr()) as *const u8));
 };
}
 };
        }
    }
    return exit_result;
}

