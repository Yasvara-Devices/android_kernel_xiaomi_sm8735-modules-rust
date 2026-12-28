// ===========================================================================
// LAYER 1: Module Core Logic — cam_debug_util
// Source: qcom/opensource/camera-kernel/drivers/cam_utils/cam_debug_util.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t9_trace_cam_log_debug"]
    fn trace_cam_log_debug(fmt: *const u8, args: *mut __va_list);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut debug_mdl: u64 = 0 as u64;
    pub static __param_str_debug_mdl: [u8; 10] = [100u8, 101u8, 98u8, 117u8, 103u8, 95u8, 109u8, 100u8, 108u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_debug_mdl: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_debug_mdl))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_ullong))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (debug_mdl))) as *mut u64)) as *mut core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut debug_type: u32 = 0 as u32;
    pub static __param_str_debug_type: [u8; 11] = [100u8, 101u8, 98u8, 117u8, 103u8, 95u8, 116u8, 121u8, 112u8, 101u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_debug_type: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_debug_type))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (debug_type))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut debug_priority: u32 = 0 as u32;
    pub static __param_str_debug_priority: [u8; 15] = [100u8, 101u8, 98u8, 117u8, 103u8, 95u8, 112u8, 114u8, 105u8, 111u8, 114u8, 105u8, 116u8, 121u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_debug_priority: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_debug_priority))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (debug_priority))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut debug_drv: u32 = 0 as u32;
    pub static __param_str_debug_drv: [u8; 10] = [100u8, 101u8, 98u8, 117u8, 103u8, 95u8, 100u8, 114u8, 118u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_debug_drv: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_debug_drv))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (debug_drv))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut debug_disable_rt_clk_bw_limit: u32 = 0 as u32;
    pub static __param_str_debug_disable_rt_clk_bw_limit: [u8; 30] = [100u8, 101u8, 98u8, 117u8, 103u8, 95u8, 100u8, 105u8, 115u8, 97u8, 98u8, 108u8, 101u8, 95u8, 114u8, 116u8, 95u8, 99u8, 108u8, 107u8, 95u8, 98u8, 119u8, 95u8, 108u8, 105u8, 109u8, 105u8, 116u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_debug_disable_rt_clk_bw_limit: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_debug_disable_rt_clk_bw_limit))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (debug_disable_rt_clk_bw_limit))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut debug_bypass_drivers: u32 = 0 as u32;
    pub static __param_str_debug_bypass_drivers: [u8; 21] = [100u8, 101u8, 98u8, 117u8, 103u8, 95u8, 98u8, 121u8, 112u8, 97u8, 115u8, 115u8, 95u8, 100u8, 114u8, 105u8, 118u8, 101u8, 114u8, 115u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_debug_bypass_drivers: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_debug_bypass_drivers))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (debug_bypass_drivers))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_debug: camera_debug_settings = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut cam_debugfs_root: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static mut cam_debug_tag_name: [*const u8; 5] = unsafe { { let mut __init: [*const u8; 5] = core::mem::zeroed();
__init[0] = ((b"CAM_TRACE\0".as_ptr()) as *const u8);
__init[1] = ((b"CAM_ERR\0".as_ptr()) as *const u8);
__init[2] = ((b"CAM_WARN\0".as_ptr()) as *const u8);
__init[3] = ((b"CAM_INFO\0".as_ptr()) as *const u8);
__init[4] = ((b"CAM_DBG\0".as_ptr()) as *const u8);
__init } };
    pub static mut cam_debug_mod_name: [*const u8; 64] = unsafe { { let mut __init: [*const u8; 64] = core::mem::zeroed();
__init[0] = ((b"CAM-CDM\0".as_ptr()) as *const u8);
__init[1] = ((b"CAM-CORE\0".as_ptr()) as *const u8);
__init[4] = ((b"CAM-CRM\0".as_ptr()) as *const u8);
__init[2] = ((b"CAM-CPAS\0".as_ptr()) as *const u8);
__init[3] = ((b"CAM-ISP\0".as_ptr()) as *const u8);
__init[5] = ((b"CAM-SENSOR\0".as_ptr()) as *const u8);
__init[6] = ((b"CAM-SMMU\0".as_ptr()) as *const u8);
__init[7] = ((b"CAM-SYNC\0".as_ptr()) as *const u8);
__init[8] = ((b"CAM-ICP\0".as_ptr()) as *const u8);
__init[9] = ((b"CAM-JPEG\0".as_ptr()) as *const u8);
__init[10] = ((b"CAM-FD\0".as_ptr()) as *const u8);
__init[11] = ((b"CAM-LRME\0".as_ptr()) as *const u8);
__init[12] = ((b"CAM-FLASH\0".as_ptr()) as *const u8);
__init[13] = ((b"CAM-ACTUATOR\0".as_ptr()) as *const u8);
__init[14] = ((b"CAM-CCI\0".as_ptr()) as *const u8);
__init[15] = ((b"CAM-CSIPHY\0".as_ptr()) as *const u8);
__init[16] = ((b"CAM-EEPROM\0".as_ptr()) as *const u8);
__init[17] = ((b"CAM-UTIL\0".as_ptr()) as *const u8);
__init[19] = ((b"CAM-CTXT\0".as_ptr()) as *const u8);
__init[18] = ((b"CAM-HFI\0".as_ptr()) as *const u8);
__init[20] = ((b"CAM-OIS\0".as_ptr()) as *const u8);
__init[23] = ((b"CAM-IRQ-CTRL\0".as_ptr()) as *const u8);
__init[22] = ((b"CAM-MEM\0".as_ptr()) as *const u8);
__init[25] = ((b"CAM-PERF\0".as_ptr()) as *const u8);
__init[24] = ((b"CAM-REQ\0".as_ptr()) as *const u8);
__init[26] = ((b"CAM-CUSTOM\0".as_ptr()) as *const u8);
__init[28] = ((b"CAM-OPE\0".as_ptr()) as *const u8);
__init[27] = ((b"CAM-PRESIL\0".as_ptr()) as *const u8);
__init[21] = ((b"CAM-RES\0".as_ptr()) as *const u8);
__init[29] = ((b"CAM-IO-ACCESS\0".as_ptr()) as *const u8);
__init[30] = ((b"CAM-SFE\0".as_ptr()) as *const u8);
__init[31] = ((b"CAM-CRE\0".as_ptr()) as *const u8);
__init[32] = ((b"CAM-CORE-PRESIL\0".as_ptr()) as *const u8);
__init[33] = ((b"CAM-TPG\0".as_ptr()) as *const u8);
__init[34] = ((b"CAM-DMA-FENCE\0".as_ptr()) as *const u8);
__init[35] = ((b"CAM-SENSOR-UTIL\0".as_ptr()) as *const u8);
__init[36] = ((b"CAM_SYNX\0".as_ptr()) as *const u8);
__init[37] = ((b"CAM-VMRM\0".as_ptr()) as *const u8);
__init[38] = ((b"CAM-IO-DUMP\0".as_ptr()) as *const u8);
__init[39] = ((b"CAM-SENSOR-IO\0".as_ptr()) as *const u8);
__init[61] = ((b"MI-CAM-PARKLENS\0".as_ptr()) as *const u8);
__init[62] = ((b"MI-CAM-DEBUG\0".as_ptr()) as *const u8);
__init[63] = ((b"MI-CAM-PERF\0".as_ptr()) as *const u8);
__init } };
    pub static mut cam_hw_trigger_cnt: i32 = (5 as i32);
    pub static mut cam_hw_trigger: [u32; 5] = unsafe { { let mut __init: [u32; 5] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (0 as u32);
__init[3] = (0 as u32);
__init[4] = (((1000 as i32)) as u32);
__init } };
    pub static __param_arr_cam_hw_trigger: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((5 as u64)) as u32);
__init.num = (((((&raw mut (cam_hw_trigger_cnt))) as *mut i32)) as *mut u32);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.elemsize = (((4u64)) as u32);
__init.elem = (((((&raw mut (cam_hw_trigger))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_cam_hw_trigger: [u8; 15] = [99u8, 97u8, 109u8, 95u8, 104u8, 119u8, 95u8, 116u8, 114u8, 105u8, 103u8, 103u8, 101u8, 114u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_cam_hw_trigger: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_cam_hw_trigger))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arr(&raw mut (*__p), (((&raw const (__param_arr_cam_hw_trigger))) as *const kparam_array));
__init } };
}
pub use __globals::debug_mdl;
use __globals::__param_str_debug_mdl;
use __globals::__param_debug_mdl;
pub use __globals::debug_type;
use __globals::__param_str_debug_type;
use __globals::__param_debug_type;
pub use __globals::debug_priority;
use __globals::__param_str_debug_priority;
use __globals::__param_debug_priority;
pub use __globals::debug_drv;
use __globals::__param_str_debug_drv;
use __globals::__param_debug_drv;
pub use __globals::debug_disable_rt_clk_bw_limit;
use __globals::__param_str_debug_disable_rt_clk_bw_limit;
use __globals::__param_debug_disable_rt_clk_bw_limit;
pub use __globals::debug_bypass_drivers;
use __globals::__param_str_debug_bypass_drivers;
use __globals::__param_debug_bypass_drivers;
pub use __globals::cam_debug;
pub use __globals::cam_debugfs_root;
use __globals::cam_debug_tag_name;
use __globals::cam_debug_mod_name;
use __globals::cam_hw_trigger_cnt;
use __globals::cam_hw_trigger;
use __globals::__param_arr_cam_hw_trigger;
use __globals::__param_str_cam_hw_trigger;
use __globals::__param_cam_hw_trigger;

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_debugfs_init() {
    let mut tmp: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    if (!(cam_debugfs_available())) {
        cam_debugfs_root = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_debugfs_init\0".as_ptr()) as *const u8), (51 as i32), ((b"debugfs not available\0".as_ptr()) as *const u8));
 };
}
 };
        return;
    }
    if !(cam_debugfs_root).is_null() {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_debugfs_init\0".as_ptr()) as *const u8), (56 as i32), ((b"already created debugfs root\0".as_ptr()) as *const u8));
 };
        return;
    }
    tmp = debugfs_create_dir(((b"camera\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
    if core::hint::unlikely(((((((tmp) as *mut core::ffi::c_void)) as u64)) >= (((((4095 as i32)).wrapping_neg()) as u64)))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debugfs_init\0".as_ptr()) as *const u8), (62 as i32), ((b"failed to create debugfs root folder (rc=%d)\0".as_ptr()) as *const u8), __kforge_ptr_err(((tmp) as *const core::ffi::c_void)));
 };
        return;
    }
    cam_debugfs_root = tmp;
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_debugfs_init\0".as_ptr()) as *const u8), (67 as i32), ((b"successfully created debugfs root\0".as_ptr()) as *const u8));
 };
}
 };
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_debugfs_deinit() {
    if (!(cam_debugfs_available())) {
        return;
    }
    debugfs_remove(cam_debugfs_root);
    cam_debugfs_root = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_debugfs_create_subdir(mut name: *const u8, mut subdir: *mut *mut dentry) -> i32 {
    let mut tmp: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    if (!(!(cam_debugfs_root).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_debugfs_create_subdir\0".as_ptr()) as *const u8), (84 as i32), ((b"debugfs root not created\0".as_ptr()) as *const u8));
 };
        (*(subdir)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        return ((19 as i32)).wrapping_neg();
    }
    if (!(!(subdir).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debugfs_create_subdir\0".as_ptr()) as *const u8), (90 as i32), ((b"invalid subdir pointer %pK\0".as_ptr()) as *const u8), subdir);
 };
        return ((22 as i32)).wrapping_neg();
    }
    tmp = debugfs_create_dir(name, cam_debugfs_root);
    if core::hint::unlikely(((((((tmp) as *mut core::ffi::c_void)) as u64)) >= (((((4095 as i32)).wrapping_neg()) as u64)))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debugfs_create_subdir\0".as_ptr()) as *const u8), (97 as i32), ((b"failed to create debugfs subdir (name=%s, rc=%d)\0".as_ptr()) as *const u8), name, __kforge_ptr_err(((tmp) as *const core::ffi::c_void)));
 };
        return ((__kforge_ptr_err(((tmp) as *const core::ffi::c_void))) as i32);
    }
    (*(subdir)) = tmp;
    return (0 as i32);
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_debugfs_lookup_subdir(mut name: *const u8, mut subdir: *mut *mut dentry) -> i32 {
    if (!(!(cam_debugfs_root).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_debugfs_lookup_subdir\0".as_ptr()) as *const u8), (108 as i32), ((b"debugfs root not created\0".as_ptr()) as *const u8));
 };
        (*(subdir)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        return ((19 as i32)).wrapping_neg();
    }
    if (!(!(subdir).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debugfs_lookup_subdir\0".as_ptr()) as *const u8), (114 as i32), ((b"invalid subdir pointer %pK\0".as_ptr()) as *const u8), subdir);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(subdir)) = debugfs_lookup(name, cam_debugfs_root);
    return (if !((*(subdir))).is_null() { (0 as i32) } else { ((2 as i32)).wrapping_neg() });
}

// source line 122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_debug_get_settings() -> *const camera_debug_settings {
    return (((((&raw mut (cam_debug))) as *mut camera_debug_settings)) as *const camera_debug_settings);
}

// source line 127
unsafe extern "C" fn cam_debug_parse_cpas_settings(mut setting: *const u8, mut value: u64) -> i32 {
    if (!((strcmp(setting, ((b"camnoc_bw\0".as_ptr()) as *const u8))) != 0)) {
        ((cam_debug).cpas_settings).camnoc_bw = value;
    } else {
        if (!((strcmp(setting, ((b"mnoc_hf_0_ab_bw\0".as_ptr()) as *const u8))) != 0)) {
            ((cam_debug).cpas_settings).mnoc_hf_0_ab_bw = value;
        } else {
            if (!((strcmp(setting, ((b"mnoc_hf_0_ib_bw\0".as_ptr()) as *const u8))) != 0)) {
                ((cam_debug).cpas_settings).mnoc_hf_0_ib_bw = value;
            } else {
                if (!((strcmp(setting, ((b"mnoc_hf_1_ab_bw\0".as_ptr()) as *const u8))) != 0)) {
                    ((cam_debug).cpas_settings).mnoc_hf_1_ab_bw = value;
                } else {
                    if (!((strcmp(setting, ((b"mnoc_hf_1_ib_bw\0".as_ptr()) as *const u8))) != 0)) {
                        ((cam_debug).cpas_settings).mnoc_hf_1_ib_bw = value;
                    } else {
                        if (!((strcmp(setting, ((b"mnoc_sf_0_ab_bw\0".as_ptr()) as *const u8))) != 0)) {
                            ((cam_debug).cpas_settings).mnoc_sf_0_ab_bw = value;
                        } else {
                            if (!((strcmp(setting, ((b"mnoc_sf_0_ib_bw\0".as_ptr()) as *const u8))) != 0)) {
                                ((cam_debug).cpas_settings).mnoc_sf_0_ib_bw = value;
                            } else {
                                if (!((strcmp(setting, ((b"mnoc_sf_1_ab_bw\0".as_ptr()) as *const u8))) != 0)) {
                                    ((cam_debug).cpas_settings).mnoc_sf_1_ab_bw = value;
                                } else {
                                    if (!((strcmp(setting, ((b"mnoc_sf_1_ib_bw\0".as_ptr()) as *const u8))) != 0)) {
                                        ((cam_debug).cpas_settings).mnoc_sf_1_ib_bw = value;
                                    } else {
                                        if (!((strcmp(setting, ((b"mnoc_sf_icp_ab_bw\0".as_ptr()) as *const u8))) != 0)) {
                                            ((cam_debug).cpas_settings).mnoc_sf_icp_ab_bw = value;
                                        } else {
                                            if (!((strcmp(setting, ((b"mnoc_sf_icp_ib_bw\0".as_ptr()) as *const u8))) != 0)) {
                                                ((cam_debug).cpas_settings).mnoc_sf_icp_ib_bw = value;
                                            } else {
                                                if (!((strcmp(setting, ((b"cam_ife_0_drv_ab_high_bw\0".as_ptr()) as *const u8))) != 0)) {
                                                    ((cam_debug).cpas_settings).cam_ife_0_drv_ab_high_bw = value;
                                                } else {
                                                    if (!((strcmp(setting, ((b"cam_ife_0_drv_ib_high_bw\0".as_ptr()) as *const u8))) != 0)) {
                                                        ((cam_debug).cpas_settings).cam_ife_0_drv_ib_high_bw = value;
                                                    } else {
                                                        if (!((strcmp(setting, ((b"cam_ife_1_drv_ab_high_bw\0".as_ptr()) as *const u8))) != 0)) {
                                                            ((cam_debug).cpas_settings).cam_ife_1_drv_ab_high_bw = value;
                                                        } else {
                                                            if (!((strcmp(setting, ((b"cam_ife_1_drv_ib_high_bw\0".as_ptr()) as *const u8))) != 0)) {
                                                                ((cam_debug).cpas_settings).cam_ife_1_drv_ib_high_bw = value;
                                                            } else {
                                                                if (!((strcmp(setting, ((b"cam_ife_2_drv_ab_high_bw\0".as_ptr()) as *const u8))) != 0)) {
                                                                    ((cam_debug).cpas_settings).cam_ife_2_drv_ab_high_bw = value;
                                                                } else {
                                                                    if (!((strcmp(setting, ((b"cam_ife_2_drv_ib_high_bw\0".as_ptr()) as *const u8))) != 0)) {
                                                                        ((cam_debug).cpas_settings).cam_ife_2_drv_ib_high_bw = value;
                                                                    } else {
                                                                        if (!((strcmp(setting, ((b"cam_ife_0_drv_ab_low_bw\0".as_ptr()) as *const u8))) != 0)) {
                                                                            ((cam_debug).cpas_settings).cam_ife_0_drv_ab_low_bw = value;
                                                                        } else {
                                                                            if (!((strcmp(setting, ((b"cam_ife_0_drv_ib_low_bw\0".as_ptr()) as *const u8))) != 0)) {
                                                                                ((cam_debug).cpas_settings).cam_ife_0_drv_ib_low_bw = value;
                                                                            } else {
                                                                                if (!((strcmp(setting, ((b"cam_ife_1_drv_ab_low_bw\0".as_ptr()) as *const u8))) != 0)) {
                                                                                    ((cam_debug).cpas_settings).cam_ife_1_drv_ab_low_bw = value;
                                                                                } else {
                                                                                    if (!((strcmp(setting, ((b"cam_ife_1_drv_ib_low_bw\0".as_ptr()) as *const u8))) != 0)) {
                                                                                        ((cam_debug).cpas_settings).cam_ife_1_drv_ib_low_bw = value;
                                                                                    } else {
                                                                                        if (!((strcmp(setting, ((b"cam_ife_2_drv_ab_low_bw\0".as_ptr()) as *const u8))) != 0)) {
                                                                                            ((cam_debug).cpas_settings).cam_ife_2_drv_ab_low_bw = value;
                                                                                        } else {
                                                                                            if (!((strcmp(setting, ((b"cam_ife_2_drv_ib_low_bw\0".as_ptr()) as *const u8))) != 0)) {
                                                                                                ((cam_debug).cpas_settings).cam_ife_2_drv_ib_low_bw = value;
                                                                                            } else {
                                                                                                if (!((strcmp(setting, ((b"cam_ife_0_drv_low_set_zero\0".as_ptr()) as *const u8))) != 0)) {
                                                                                                    ((cam_debug).cpas_settings).cam_ife_0_drv_low_set_zero = value;
                                                                                                } else {
                                                                                                    if (!((strcmp(setting, ((b"cam_ife_1_drv_low_set_zero\0".as_ptr()) as *const u8))) != 0)) {
                                                                                                        ((cam_debug).cpas_settings).cam_ife_1_drv_low_set_zero = value;
                                                                                                    } else {
                                                                                                        if (!((strcmp(setting, ((b"cam_ife_2_drv_low_set_zero\0".as_ptr()) as *const u8))) != 0)) {
                                                                                                            ((cam_debug).cpas_settings).cam_ife_2_drv_low_set_zero = value;
                                                                                                        } else {
                                                                                                            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_parse_cpas_settings\0".as_ptr()) as *const u8), (182 as i32), ((b"Unsupported cpas sysfs entry\0".as_ptr()) as *const u8));
 };
                                                                                                            return ((22 as i32)).wrapping_neg();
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
                }
            }
        }
    }
    ((cam_debug).cpas_settings).is_updated = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_debug_sysfs_node_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut rc: i32 = 0 as i32;
    let mut local_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut local_buf_temp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut driver: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut setting: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut value_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut value: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        rc = (0 as i32);
        local_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        local_buf_temp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        value_str = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        { cam_print_log((3 as i32), (17 as i32), (3 as i32), ((b"cam_debug_sysfs_node_store\0".as_ptr()) as *const u8), (201 as i32), ((b"Sysfs debug attr name:[%s] buf:[%s] bytes:[%d]\0".as_ptr()) as *const u8), ((*(attr)).attr).name, buf, count);
 };
        local_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof(((buf) as *const core::ffi::c_void), ((count).wrapping_add((1u64))), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof(((buf) as *const core::ffi::c_void), ((count).wrapping_add((1u64))), (3264 as u32));
}
_res } }) as *mut u8);
        local_buf_temp = local_buf;
        driver = strsep((((&raw mut (local_buf))) as *mut *mut u8), ((b"#\0".as_ptr()) as *const u8));
        if (!(!(driver).is_null())) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_sysfs_node_store\0".as_ptr()) as *const u8), (208 as i32), ((b"Invalid input driver name buf:[%s], count:%d\0".as_ptr()) as *const u8), buf, count);
 };
            break '__lbl_error;
        }
        setting = strsep((((&raw mut (local_buf))) as *mut *mut u8), ((b"=\0".as_ptr()) as *const u8));
        if (!(!(setting).is_null())) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_sysfs_node_store\0".as_ptr()) as *const u8), (215 as i32), ((b"Invalid input setting buf:[%s], count:%d\0".as_ptr()) as *const u8), buf, count);
 };
            break '__lbl_error;
        }
        value_str = strsep((((&raw mut (local_buf))) as *mut *mut u8), ((b"=\0".as_ptr()) as *const u8));
        if (!(!(value_str).is_null())) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_sysfs_node_store\0".as_ptr()) as *const u8), (222 as i32), ((b"Invalid input value buf:[%s], count:%d\0".as_ptr()) as *const u8), buf, count);
 };
            break '__lbl_error;
        }
        rc = kstrtou64(((value_str) as *const u8), (0 as u32), (((&raw mut (value))) as *mut u64));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_sysfs_node_store\0".as_ptr()) as *const u8), (229 as i32), ((b"Error converting value:[%s], buf:[%s]\0".as_ptr()) as *const u8), value_str, buf);
 };
            break '__lbl_error;
        }
        { cam_print_log((3 as i32), (17 as i32), (3 as i32), ((b"cam_debug_sysfs_node_store\0".as_ptr()) as *const u8), (235 as i32), ((b"Processing sysfs store for driver:[%s], setting:[%s], value:[%llu]\0".as_ptr()) as *const u8), driver, setting, value);
 };
        if (!((strcmp(((driver) as *const u8), ((b"cpas\0".as_ptr()) as *const u8))) != 0)) {
            rc = cam_debug_parse_cpas_settings(((setting) as *const u8), value);
            if (rc) != 0 {
                break '__lbl_error;
            }
        } else {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_sysfs_node_store\0".as_ptr()) as *const u8), (242 as i32), ((b"Unsupported driver in camera debug node\0".as_ptr()) as *const u8));
 };
            break '__lbl_error;
        }
        kfree(((local_buf_temp) as *const core::ffi::c_void));
        return ((count) as i64);
    } // label: error
    kfree(((local_buf_temp) as *const core::ffi::c_void));
    return ((((1 as i32)).wrapping_neg()) as i64);
    0 as i64
}

// source line 254
#[inline(always)]
unsafe extern "C" fn __cam_print_to_buffer(mut buf: *mut u8, mut buf_size: u64, mut len: *mut u64, mut tag: u32, mut module_id: u32, mut fmt: *const u8, mut args: __va_list) {
    let mut buf_len: u64 = (*(len));
    { let __old = buf_len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((buf_len) as isize), (if ((buf_size) <= (buf_len)) { (0 as u64) } else { ((buf_size).wrapping_sub(buf_len)) }), ((b"\n%-8s: %s:\t\0".as_ptr()) as *const u8), (if ((tag) < ((((5 as i32)) as u32))) { (*((((&raw mut (cam_debug_tag_name))) as *mut *const u8)).wrapping_offset((tag) as isize)) } else { ((b"CAM_LOG\0".as_ptr()) as *const u8) }), (if ((module_id) < ((((64 as i32)) as u32))) { (*((((&raw mut (cam_debug_mod_name))) as *mut *const u8)).wrapping_offset((module_id) as isize)) } else { ((b"CAMERA\0".as_ptr()) as *const u8) }))) as u64)); buf_len = __nv; __nv };
    { let __old = buf_len; let __nv = __old.wrapping_add(((vscnprintf((buf).wrapping_offset((buf_len) as isize), (if ((buf_size) <= (buf_len)) { (0 as u64) } else { ((buf_size).wrapping_sub(buf_len)) }), fmt, args)) as u64)); buf_len = __nv; __nv };
    (*(len)) = buf_len;
}

// source line 266
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_print_to_buffer(mut buf: *mut u8, mut buf_size: u64, mut len: *mut u64, mut tag: u32, mut module_id: u64, mut fmt: *const u8, mut __kforge_va: ...) {
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    if (((*(len))) >= (buf_size)) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_print_to_buffer\0".as_ptr()) as *const u8), (272 as i32), ((b"Inadequate buffer size: %lu for length: %lu\0".as_ptr()) as *const u8), buf_size, len);
 };
        return;
    }
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    __cam_print_to_buffer(buf, buf_size, len, tag, ((module_id) as u32), fmt, args);
    ();
}

// source line 281
unsafe extern "C" fn __cam_print_log(mut r#type: i32, mut fmt: *const u8, mut __kforge_va: ...) {
    let mut args1: __va_list = core::mem::zeroed::<__va_list>();
    let mut args2: __va_list = core::mem::zeroed::<__va_list>();
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    core::ptr::copy_nonoverlapping(((&raw mut (args))) as *const u8, ((&raw mut (args1))) as *mut u8, core::mem::size_of::<__va_list>());
    core::ptr::copy_nonoverlapping(((&raw mut (args1))) as *const u8, ((&raw mut (args2))) as *mut u8, core::mem::size_of::<__va_list>());
    if (((((r#type) & ((1 as i32)))) != 0) && (((debug_type) != ((((1 as i32)) as u32))))) {
        vprintk(fmt, args1);
    }
    if (((((r#type) & ((2 as i32)))) != 0) && (((debug_type) != ((0 as u32))))) {
        trace_cam_log_debug(((fmt).wrapping_offset(((3u64)) as isize)).wrapping_offset((((1 as i32)) as isize).wrapping_neg()), (((&raw mut (args2))) as *mut __va_list));
    }
    ();
    ();
    ();
}

// source line 299
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_print_log(mut r#type: i32, mut module: i32, mut tag: i32, mut func: *const u8, mut line: i32, mut fmt: *const u8, mut __kforge_va: ...) {
    let mut buf: [u8; 512] = { let mut __init: [u8; 512] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    if (!((r#type) != 0)) {
        return;
    }
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    vscnprintf((((&raw mut (buf))) as *mut u8), (((512 as i32)) as u64), fmt, args);
    __cam_print_log(r#type, ((b"\x016%s: %s: %s: %d: %s \0".as_ptr()) as *const u8), (if ((tag) < ((5 as i32))) { (*((((&raw mut (cam_debug_tag_name))) as *mut *const u8)).wrapping_offset((tag) as isize)) } else { ((b"CAM_LOG\0".as_ptr()) as *const u8) }), (if ((module) < ((64 as i32))) { (*((((&raw mut (cam_debug_mod_name))) as *mut *const u8)).wrapping_offset((module) as isize)) } else { ((b"CAMERA\0".as_ptr()) as *const u8) }), func, line, (((&raw mut (buf))) as *mut u8));
    ();
}

// source line 322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_debug_hw_trigger(mut module_id: u32, mut status: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut restore_value: i32 = 0 as i32;
    '__lbl_end_free: {
        rc = (0 as i32);
        restore_value = (0 as i32);
        if (((((((!(status))) || ((((0 as u32)) == ((*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))))))) || ((((0 as u32)) == ((*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))))))) || ((!(((((*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) & (module_id))) != 0)))) {
            return rc;
        }
        rc = gpio_request_one((*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (((*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as u64), ((b"CAM_HW_TRIGGER\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_hw_trigger\0".as_ptr()) as *const u8), (335 as i32), ((b"[cam_hw_trigger] GPIO %d:%s request failed, rc = %d\0".as_ptr()) as *const u8), (*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"CAM_HW_TRIGGER\0".as_ptr()) as *mut u8), rc);
 };
            return rc;
        }
        restore_value = gpio_get_value_cansleep((*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
        if ((((restore_value) != ((0 as i32)))) && (((restore_value) != ((1 as i32))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_hw_trigger\0".as_ptr()) as *const u8), (342 as i32), ((b"[cam_hw_trigger] Failed to get GPIO %d:%s status\0".as_ptr()) as *const u8), (*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"CAM_HW_TRIGGER\0".as_ptr()) as *mut u8));
 };
            rc = ((5 as i32)).wrapping_neg();
            break '__lbl_end_free;
        }
        if ((((restore_value) as u32)) == ((*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_debug_hw_trigger\0".as_ptr()) as *const u8), (349 as i32), ((b"[cam_hw_trigger] GPIO %d:%s is already in state %d\0".as_ptr()) as *const u8), (*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((b"CAM_HW_TRIGGER\0".as_ptr()) as *mut u8), (*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
 };
            break '__lbl_end_free;
        }
        gpio_set_value_cansleep((*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (((*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i32));
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_debug_hw_trigger\0".as_ptr()) as *const u8), (356 as i32), ((b"[cam_hw_trigger] %s success, GPIO:%d value:%d\0".as_ptr()) as *const u8), (if ((module_id) < ((((64 as i32)) as u32))) { (*((((&raw mut (cam_debug_mod_name))) as *mut *const u8)).wrapping_offset((module_id) as isize)) } else { ((b"CAMERA\0".as_ptr()) as *const u8) }), (*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
        usleep_range((((*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as u64), (((((*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))).wrapping_add((((100 as i32)) as u32)))) as u64));
        gpio_set_value_cansleep((*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), restore_value);
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_debug_hw_trigger\0".as_ptr()) as *const u8), (362 as i32), ((b"[cam_hw_trigger] %s restore, GPIO:%d value:%d\0".as_ptr()) as *const u8), (if ((module_id) < ((((64 as i32)) as u32))) { (*((((&raw mut (cam_debug_mod_name))) as *mut *const u8)).wrapping_offset((module_id) as isize)) } else { ((b"CAMERA\0".as_ptr()) as *const u8) }), (*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), restore_value);
 };
}
 };
    } // label: end_free
    gpio_free((*((((&raw mut (cam_hw_trigger))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    return rc;
    0 as i32
}

