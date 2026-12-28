// ===========================================================================
// LAYER 1: Module Core Logic — cam_cpas_hw
// Source: qcom/opensource/camera-kernel/drivers/cam_cpas/cam_cpas_hw.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t26_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut cam_min_camnoc_ib_bw: u32 = 0 as u32;
    pub static __param_str_cam_min_camnoc_ib_bw: [u8; 21] = [99u8, 97u8, 109u8, 95u8, 109u8, 105u8, 110u8, 95u8, 99u8, 97u8, 109u8, 110u8, 111u8, 99u8, 95u8, 105u8, 98u8, 95u8, 98u8, 119u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_cam_min_camnoc_ib_bw: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_cam_min_camnoc_ib_bw))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (cam_min_camnoc_ib_bw))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static mut cam_subparts_info_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"subparts_info\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(cam_cpas_sysfs_get_subparts_info);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
    pub static mut kobj_cam_cpas_hw_type: kobj_type = unsafe { { let mut __init: kobj_type = core::mem::zeroed();
__init.release = Some(cam_cpas_hw_kobj_release);
__init.sysfs_ops = (((&raw const (kobj_sysfs_ops))) as *const sysfs_ops);
__init } };
}
use __globals::cam_min_camnoc_ib_bw;
use __globals::__param_str_cam_min_camnoc_ib_bw;
use __globals::__param_cam_min_camnoc_ib_bw;
use __globals::cam_subparts_info_attribute;
use __globals::kobj_cam_cpas_hw_type;

// source line 38
unsafe extern "C" fn cam_cpas_process_drv_bw_overrides(mut bus_client: *mut cam_cpas_bus_client, mut high_ab: *mut u64, mut high_ib: *mut u64, mut low_ab: *mut u64, mut low_ib: *mut u64, mut cpas_settings: *const cam_cpas_debug_settings) {
    let mut curr_ab_high: u64 = (*(high_ab));
    let mut curr_ib_high: u64 = (*(high_ib));
    let mut curr_ab_low: u64 = (*(low_ab));
    let mut curr_ib_low: u64 = (*(low_ib));
    let mut name_len: u64 = strlen(((*(bus_client)).common_data).name);
    if (!(!(cpas_settings).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_process_drv_bw_overrides\0".as_ptr()) as *const u8), (49 as i32), ((b"Invalid cpas debug settings\0".as_ptr()) as *const u8));
 };
        return;
    }
    if !(strnstr(((*(bus_client)).common_data).name, ((b"cam_ife_0_drv\0".as_ptr()) as *const u8), name_len)).is_null() {
        if ((*(cpas_settings)).cam_ife_0_drv_ab_high_bw) != 0 {
            (*(high_ab)) = (*(cpas_settings)).cam_ife_0_drv_ab_high_bw;
        }
        if ((*(cpas_settings)).cam_ife_0_drv_ib_high_bw) != 0 {
            (*(high_ib)) = (*(cpas_settings)).cam_ife_0_drv_ib_high_bw;
        }
        if ((*(cpas_settings)).cam_ife_0_drv_ab_low_bw) != 0 {
            (*(low_ab)) = (*(cpas_settings)).cam_ife_0_drv_ab_low_bw;
        }
        if ((*(cpas_settings)).cam_ife_0_drv_ib_low_bw) != 0 {
            (*(low_ib)) = (*(cpas_settings)).cam_ife_0_drv_ib_low_bw;
        }
        if ((*(cpas_settings)).cam_ife_0_drv_low_set_zero) != 0 {
            (*(low_ab)) = (0 as u64);
            (*(low_ib)) = (0 as u64);
        }
    } else {
        if !(strnstr(((*(bus_client)).common_data).name, ((b"cam_ife_1_drv\0".as_ptr()) as *const u8), name_len)).is_null() {
            if ((*(cpas_settings)).cam_ife_1_drv_ab_high_bw) != 0 {
                (*(high_ab)) = (*(cpas_settings)).cam_ife_1_drv_ab_high_bw;
            }
            if ((*(cpas_settings)).cam_ife_1_drv_ib_high_bw) != 0 {
                (*(high_ib)) = (*(cpas_settings)).cam_ife_1_drv_ib_high_bw;
            }
            if ((*(cpas_settings)).cam_ife_1_drv_ab_low_bw) != 0 {
                (*(low_ab)) = (*(cpas_settings)).cam_ife_1_drv_ab_low_bw;
            }
            if ((*(cpas_settings)).cam_ife_1_drv_ib_low_bw) != 0 {
                (*(low_ib)) = (*(cpas_settings)).cam_ife_1_drv_ib_low_bw;
            }
            if ((*(cpas_settings)).cam_ife_1_drv_low_set_zero) != 0 {
                (*(low_ab)) = (0 as u64);
                (*(low_ib)) = (0 as u64);
            }
        } else {
            if !(strnstr(((*(bus_client)).common_data).name, ((b"cam_ife_2_drv\0".as_ptr()) as *const u8), name_len)).is_null() {
                if ((*(cpas_settings)).cam_ife_2_drv_ab_high_bw) != 0 {
                    (*(high_ab)) = (*(cpas_settings)).cam_ife_2_drv_ab_high_bw;
                }
                if ((*(cpas_settings)).cam_ife_2_drv_ib_high_bw) != 0 {
                    (*(high_ib)) = (*(cpas_settings)).cam_ife_2_drv_ib_high_bw;
                }
                if ((*(cpas_settings)).cam_ife_2_drv_ab_low_bw) != 0 {
                    (*(low_ab)) = (*(cpas_settings)).cam_ife_2_drv_ab_low_bw;
                }
                if ((*(cpas_settings)).cam_ife_2_drv_ib_low_bw) != 0 {
                    (*(low_ib)) = (*(cpas_settings)).cam_ife_2_drv_ib_low_bw;
                }
                if ((*(cpas_settings)).cam_ife_2_drv_low_set_zero) != 0 {
                    (*(low_ab)) = (0 as u64);
                    (*(low_ib)) = (0 as u64);
                }
            } else {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_process_drv_bw_overrides\0".as_ptr()) as *const u8), (97 as i32), ((b"unknown mnoc port: %s, bw override failed\0".as_ptr()) as *const u8), ((*(bus_client)).common_data).name);
 };
                return;
            }
        }
    }
    { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_process_drv_bw_overrides\0".as_ptr()) as *const u8), (104 as i32), ((b"Overriding mnoc bw for: %s with [AB IB] high: [%llu %llu], low: [%llu %llu], curr high: [%llu %llu], curr low: [%llu %llu]\0".as_ptr()) as *const u8), ((*(bus_client)).common_data).name, (*(high_ab)), (*(high_ib)), (*(low_ab)), (*(low_ib)), curr_ab_high, curr_ib_high, curr_ab_low, curr_ib_low);
 };
}

// source line 107
unsafe extern "C" fn cam_cpas_process_bw_overrides(mut bus_client: *mut cam_cpas_bus_client, mut ab: *mut u64, mut ib: *mut u64, mut cpas_settings: *const cam_cpas_debug_settings) {
    let mut curr_ab: u64 = (*(ab));
    let mut curr_ib: u64 = (*(ib));
    let mut name_len: u64 = strlen(((*(bus_client)).common_data).name);
    if (!(!(cpas_settings).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_process_bw_overrides\0".as_ptr()) as *const u8), (116 as i32), ((b"Invalid cpas debug settings\0".as_ptr()) as *const u8));
 };
        return;
    }
    if !(strnstr(((*(bus_client)).common_data).name, ((b"cam_hf_0\0".as_ptr()) as *const u8), name_len)).is_null() {
        if ((*(cpas_settings)).mnoc_hf_0_ab_bw) != 0 {
            (*(ab)) = (*(cpas_settings)).mnoc_hf_0_ab_bw;
        }
        if ((*(cpas_settings)).mnoc_hf_0_ib_bw) != 0 {
            (*(ib)) = (*(cpas_settings)).mnoc_hf_0_ib_bw;
        }
    } else {
        if !(strnstr(((*(bus_client)).common_data).name, ((b"cam_hf_1\0".as_ptr()) as *const u8), name_len)).is_null() {
            if ((*(cpas_settings)).mnoc_hf_1_ab_bw) != 0 {
                (*(ab)) = (*(cpas_settings)).mnoc_hf_1_ab_bw;
            }
            if ((*(cpas_settings)).mnoc_hf_1_ib_bw) != 0 {
                (*(ib)) = (*(cpas_settings)).mnoc_hf_1_ib_bw;
            }
        } else {
            if !(strnstr(((*(bus_client)).common_data).name, ((b"cam_sf_0\0".as_ptr()) as *const u8), name_len)).is_null() {
                if ((*(cpas_settings)).mnoc_sf_0_ab_bw) != 0 {
                    (*(ab)) = (*(cpas_settings)).mnoc_sf_0_ab_bw;
                }
                if ((*(cpas_settings)).mnoc_sf_0_ib_bw) != 0 {
                    (*(ib)) = (*(cpas_settings)).mnoc_sf_0_ib_bw;
                }
            } else {
                if !(strnstr(((*(bus_client)).common_data).name, ((b"cam_sf_1\0".as_ptr()) as *const u8), name_len)).is_null() {
                    if ((*(cpas_settings)).mnoc_sf_1_ab_bw) != 0 {
                        (*(ab)) = (*(cpas_settings)).mnoc_sf_1_ab_bw;
                    }
                    if ((*(cpas_settings)).mnoc_sf_1_ib_bw) != 0 {
                        (*(ib)) = (*(cpas_settings)).mnoc_sf_1_ib_bw;
                    }
                } else {
                    if !(strnstr(((*(bus_client)).common_data).name, ((b"cam_sf_icp\0".as_ptr()) as *const u8), name_len)).is_null() {
                        if ((*(cpas_settings)).mnoc_sf_icp_ab_bw) != 0 {
                            (*(ab)) = (*(cpas_settings)).mnoc_sf_icp_ab_bw;
                        }
                        if ((*(cpas_settings)).mnoc_sf_icp_ib_bw) != 0 {
                            (*(ib)) = (*(cpas_settings)).mnoc_sf_icp_ib_bw;
                        }
                    } else {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_process_bw_overrides\0".as_ptr()) as *const u8), (151 as i32), ((b"unknown mnoc port: %s, bw override failed\0".as_ptr()) as *const u8), ((*(bus_client)).common_data).name);
 };
                        return;
                    }
                }
            }
        }
    }
    { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_process_bw_overrides\0".as_ptr()) as *const u8), (157 as i32), ((b"Overriding mnoc bw for: %s with ab: %llu, ib: %llu, curr_ab: %llu, curr_ib: %llu\0".as_ptr()) as *const u8), ((*(bus_client)).common_data).name, (*(ab)), (*(ib)), curr_ab, curr_ib);
 };
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_util_reg_read(mut cpas_hw: *mut cam_hw_info, mut reg_base: u32, mut reg_info: *mut cam_cpas_reg) -> i32 {
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    let mut value: u32 = 0 as u32;
    let mut reg_base_index: i32 = 0 as i32;
    if (!((*(reg_info)).enable)) {
        return (0 as i32);
    }
    reg_base_index = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset((reg_base) as isize));
    if ((reg_base_index) == (((1 as i32)).wrapping_neg())) {
        return ((22 as i32)).wrapping_neg();
    }
    value = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_base_index) as isize))).mem_base) as *mut u8).wrapping_offset(((*(reg_info)).offset) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_util_reg_read\0".as_ptr()) as *const u8), (179 as i32), ((b"Base[%d] Offset[0x%08x] Value[0x%08x]\0".as_ptr()) as *const u8), reg_base, (*(reg_info)).offset, value);
 };
    return (0 as i32);
}

// source line 184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_util_reg_update(mut cpas_hw: *mut cam_hw_info, mut reg_base: u32, mut reg_info: *mut cam_cpas_reg) -> i32 {
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    let mut value: u32 = 0 as u32;
    let mut reg_base_index: i32 = 0 as i32;
    if (((((*(reg_info)).enable) as i32)) == ((0 as i32))) {
        return (0 as i32);
    }
    reg_base_index = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset((reg_base) as isize));
    if ((reg_base_index) == (((1 as i32)).wrapping_neg())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (*(reg_info)).masked_value {
        value = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_base_index) as isize))).mem_base) as *mut u8).wrapping_offset(((*(reg_info)).offset) as isize) as *mut core::ffi::c_void));
        value = ((value) & ((!((*(reg_info)).mask))));
        value = ((value) | ((((*(reg_info)).value) << (((*(reg_info)).shift) as u32))));
    } else {
        value = (*(reg_info)).value;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_util_reg_update\0".as_ptr()) as *const u8), (210 as i32), ((b"Base[%d]:[0x%08x] Offset[0x%08x] Value[0x%08x]\0".as_ptr()) as *const u8), reg_base, ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_base_index) as isize))).mem_base, (*(reg_info)).offset, value);
 };
}
 };
    cam_io_w_mb(value, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_base_index) as isize))).mem_base) as *mut u8).wrapping_offset(((*(reg_info)).offset) as isize) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 218
unsafe extern "C" fn cam_cpas_util_vote_bus_client_level(mut bus_client: *mut cam_cpas_bus_client, mut level: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        if (!((*(bus_client)).valid)) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_vote_bus_client_level\0".as_ptr()) as *const u8), (224 as i32), ((b"bus client not valid\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((level) >= ((((9 as i32)) as u32))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_vote_bus_client_level\0".as_ptr()) as *const u8), (233 as i32), ((b"Invalid votelevel=%d,usecases=%d,Bus client=[%s]\0".as_ptr()) as *const u8), level, ((*(bus_client)).common_data).num_usecases, ((*(bus_client)).common_data).name);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((level) == ((*(bus_client)).curr_vote_level)) {
            break '__lbl_end;
        }
        rc = cam_soc_bus_client_update_request((*(bus_client)).soc_bus_client, level);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_vote_bus_client_level\0".as_ptr()) as *const u8), (244 as i32), ((b"Client: %s update request failed rc: %d\0".as_ptr()) as *const u8), ((*(bus_client)).common_data).name, rc);
 };
            break '__lbl_end;
        }
        (*(bus_client)).curr_vote_level = level;
    } // label: end
    return rc;
    0 as i32
}

// source line 253
#[inline(always)]
unsafe extern "C" fn cam_cpas_util_validate_rt_bw(mut soc_private: *mut cam_cpas_private_soc, mut cpas_core: *mut cam_cpas, mut bus_client: *mut cam_cpas_bus_client, mut curr_vote: *mut cam_cpas_axi_bw_info) {
    let mut i: i32 = 0 as i32;
    let mut total_rt_ab_bw: u64 = (0 as u64);
    let mut total_rt_ib_bw: u64 = (0 as u64);
    let mut __loc_cam_debug: *const camera_debug_settings = (core::ptr::null_mut::<core::ffi::c_void>() as *const camera_debug_settings);
    let mut curr_axi_port: *mut cam_cpas_axi_port = { {
}
(((((((bus_client) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cpas_axi_port) };
    __loc_cam_debug = cam_debug_get_settings();
    if (((((((!((*(curr_axi_port)).is_rt))) || ((!(((*(soc_private)).cam_max_rt_axi_bw) != 0))))) || ((debug_disable_rt_clk_bw_limit) != 0))) || (((!(__loc_cam_debug).is_null()) && ((((((*(__loc_cam_debug)).cpas_settings).is_updated) as i32)) != 0)))) {
        return;
    }
    if (((*(curr_vote)).vote_type) == ((0 as u32))) {
        total_rt_ab_bw = core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64);
        total_rt_ib_bw = core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64);
    } else {
        total_rt_ab_bw = (((*(curr_vote)).drv_vote).high).ab;
        total_rt_ib_bw = (((*(curr_vote)).drv_vote).high).ib;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_1; }
            if (((!(((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).is_rt))) || ((((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client).soc_bus_client) == ((*(bus_client)).soc_bus_client)))) {
                continue '__kf_loop_1;
            }
            if (((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw).vote_type) == ((0 as u32))) {
                { let __old = total_rt_ab_bw; let __nv = __old.wrapping_add(core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64)); total_rt_ab_bw = __nv; __nv };
                { let __old = total_rt_ib_bw; let __nv = __old.wrapping_add(core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64)); total_rt_ib_bw = __nv; __nv };
            } else {
                { let __old = total_rt_ab_bw; let __nv = __old.wrapping_add((((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw).drv_vote).high).ab); total_rt_ab_bw = __nv; __nv };
                { let __old = total_rt_ib_bw; let __nv = __old.wrapping_add((((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw).drv_vote).high).ib); total_rt_ib_bw = __nv; __nv };
            }
        }
    }
    if ((((total_rt_ab_bw) > ((*(soc_private)).cam_max_rt_axi_bw))) || (((total_rt_ib_bw) > ((*(soc_private)).cam_max_rt_axi_bw)))) {
        { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpas_util_validate_rt_bw\0".as_ptr()) as *const u8), (296 as i32), ((b"Requested RT BW[AB IB]: [%llu %llu] exceeds max supported value: %llu curr client: %s\0".as_ptr()) as *const u8), total_rt_ab_bw, total_rt_ib_bw, (*(soc_private)).cam_max_rt_axi_bw, ((*(bus_client)).common_data).name);
 };
    }
}

// source line 300
unsafe extern "C" fn cam_cpas_util_vote_drv_bus_client_bw(mut soc_private: *mut cam_cpas_private_soc, mut cpas_core: *mut cam_cpas, mut bus_client: *mut cam_cpas_bus_client, mut curr_vote: *mut cam_cpas_axi_bw_info, mut applied_vote: *mut cam_cpas_axi_bw_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut __loc_cam_debug: *const camera_debug_settings = (core::ptr::null_mut::<core::ffi::c_void>() as *const camera_debug_settings);
    '__lbl_end: {
        '__lbl_unlock_client: {
            rc = (0 as i32);
            __loc_cam_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *const camera_debug_settings);
            if (!((*(bus_client)).valid)) {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_vote_drv_bus_client_bw\0".as_ptr()) as *const u8), (309 as i32), ((b"bus client: %s not valid\0".as_ptr()) as *const u8), ((*(bus_client)).common_data).name);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            mutex_lock((((&raw mut (*(bus_client)).lock)) as *mut mutex));
            if (((((((*(curr_vote)).drv_vote).high).ab) > ((0 as u64)))) && ((((((*(curr_vote)).drv_vote).high).ab) < ((((2097152 as i32)) as u64))))) {
                (((*(curr_vote)).drv_vote).high).ab = (((2097152 as i32)) as u64);
            }
            if (((((((*(curr_vote)).drv_vote).high).ib) > ((0 as u64)))) && ((((((*(curr_vote)).drv_vote).high).ib) < ((((2097152 as i32)) as u64))))) {
                (((*(curr_vote)).drv_vote).high).ib = (((2097152 as i32)) as u64);
            }
            if (((((((*(curr_vote)).drv_vote).low).ab) > ((0 as u64)))) && ((((((*(curr_vote)).drv_vote).low).ab) < ((((2097152 as i32)) as u64))))) {
                (((*(curr_vote)).drv_vote).low).ab = (((2097152 as i32)) as u64);
            }
            if (((((((*(curr_vote)).drv_vote).low).ib) > ((0 as u64)))) && ((((((*(curr_vote)).drv_vote).low).ib) < ((((2097152 as i32)) as u64))))) {
                (((*(curr_vote)).drv_vote).low).ib = (((2097152 as i32)) as u64);
            }
            __loc_cam_debug = cam_debug_get_settings();
            if ((((((((((((((*(curr_vote)).drv_vote).high).ab) != 0) || (((((*(curr_vote)).drv_vote).high).ib) != 0))) || (((((*(curr_vote)).drv_vote).low).ab) != 0))) || (((((*(curr_vote)).drv_vote).low).ib) != 0))) && (!(__loc_cam_debug).is_null()))) && ((((((*(__loc_cam_debug)).cpas_settings).is_updated) as i32)) != 0)) {
                cam_cpas_process_drv_bw_overrides(bus_client, (((&raw mut (((*(curr_vote)).drv_vote).high).ab)) as *mut u64), (((&raw mut (((*(curr_vote)).drv_vote).high).ib)) as *mut u64), (((&raw mut (((*(curr_vote)).drv_vote).low).ab)) as *mut u64), (((&raw mut (((*(curr_vote)).drv_vote).low).ib)) as *mut u64), (((&raw const (*(__loc_cam_debug)).cpas_settings)) as *const cam_cpas_debug_settings));
            }
            if (debug_drv) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_util_vote_drv_bus_client_bw\0".as_ptr()) as *const u8), (344 as i32), ((b"Bus_client: %s, DRV vote high=[%llu %llu] low=[%llu %llu]\0".as_ptr()) as *const u8), ((*(bus_client)).common_data).name, (((*(curr_vote)).drv_vote).high).ab, (((*(curr_vote)).drv_vote).high).ib, (((*(curr_vote)).drv_vote).low).ab, (((*(curr_vote)).drv_vote).low).ib);
 };
            }
            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_util_vote_drv_bus_client_bw\0".as_ptr()) as *const u8), (349 as i32), ((b"Bus_client: %s, DRV vote high=[%llu %llu] low=[%llu %llu]\0".as_ptr()) as *const u8), ((*(bus_client)).common_data).name, (((*(curr_vote)).drv_vote).high).ab, (((*(curr_vote)).drv_vote).high).ib, (((*(curr_vote)).drv_vote).low).ab, (((*(curr_vote)).drv_vote).low).ib);
 };
}
 };
            cam_cpas_util_validate_rt_bw(soc_private, cpas_core, bus_client, curr_vote);
            rc = cam_soc_bus_client_update_bw((*(bus_client)).soc_bus_client, (((*(curr_vote)).drv_vote).high).ab, (((*(curr_vote)).drv_vote).high).ib, (((1 as i32)) as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_vote_drv_bus_client_bw\0".as_ptr()) as *const u8), (358 as i32), ((b"Update bw failed, Bus path: %s ab[%llu] ib[%llu]\0".as_ptr()) as *const u8), cam_soc_bus_path_data_to_str((((1 as i32)) as u32)), (((*(curr_vote)).drv_vote).high).ab, (((*(curr_vote)).drv_vote).high).ib);
 };
                break '__lbl_unlock_client;
            }
            rc = cam_soc_bus_client_update_bw((*(bus_client)).soc_bus_client, (((*(curr_vote)).drv_vote).low).ab, (((*(curr_vote)).drv_vote).low).ib, (((2 as i32)) as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_vote_drv_bus_client_bw\0".as_ptr()) as *const u8), (367 as i32), ((b"Update bw failed, Bus path: %s ab[%llu] ib[%llu]\0".as_ptr()) as *const u8), cam_soc_bus_path_data_to_str((((2 as i32)) as u32)), (((*(curr_vote)).drv_vote).low).ab, (((*(curr_vote)).drv_vote).low).ib);
 };
                break '__lbl_unlock_client;
            }
            if !(applied_vote).is_null() {
                memcpy(((applied_vote) as *mut core::ffi::c_void), ((curr_vote) as *const core::ffi::c_void), (56u64));
            }
        } // label: unlock_client
        mutex_unlock((((&raw mut (*(bus_client)).lock)) as *mut mutex));
    } // label: end
    return rc;
    0 as i32
}

// source line 380
unsafe extern "C" fn cam_cpas_util_vote_hlos_bus_client_bw(mut soc_private: *mut cam_cpas_private_soc, mut cpas_core: *mut cam_cpas, mut bus_client: *mut cam_cpas_bus_client, mut is_camnoc_bw: bool, mut curr_vote: *mut cam_cpas_axi_bw_info, mut applied_vote: *mut cam_cpas_axi_bw_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut min_camnoc_ib_bw: u64 = 0 as u64;
    let mut __loc_cam_debug: *const camera_debug_settings = (core::ptr::null_mut::<core::ffi::c_void>() as *const camera_debug_settings);
    '__lbl_end: {
        '__lbl_unlock_client: {
            rc = (0 as i32);
            min_camnoc_ib_bw = (3000000000 as u64);
            __loc_cam_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *const camera_debug_settings);
            if (!((*(bus_client)).valid)) {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_vote_hlos_bus_client_bw\0".as_ptr()) as *const u8), (391 as i32), ((b"bus client: %s not valid\0".as_ptr()) as *const u8), ((*(bus_client)).common_data).name);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if ((cam_min_camnoc_ib_bw) > ((0 as u32))) {
                min_camnoc_ib_bw = ((((cam_min_camnoc_ib_bw) as u64)).wrapping_mul((((1000000 as i64)) as u64)));
            }
            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_util_vote_hlos_bus_client_bw\0".as_ptr()) as *const u8), (402 as i32), ((b"Bus_client: %s, cam_min_camnoc_ib_bw = %d, min_camnoc_ib_bw=%llu\0".as_ptr()) as *const u8), ((*(bus_client)).common_data).name, cam_min_camnoc_ib_bw, min_camnoc_ib_bw);
 };
}
 };
            mutex_lock((((&raw mut (*(bus_client)).lock)) as *mut mutex));
            if is_camnoc_bw {
                if ((((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64)) > ((0 as u64)))) && (((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64)) < ((((2097152 as i32)) as u64))))) {
                    core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *mut u64, (((2097152 as i32)) as u64));
                }
                if ((((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64)) > ((0 as u64)))) && (((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64)) < (min_camnoc_ib_bw)))) {
                    core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *mut u64, min_camnoc_ib_bw);
                }
            } else {
                if ((((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64)) > ((0 as u64)))) && (((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64)) < ((((2097152 as i32)) as u64))))) {
                    core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *mut u64, (((2097152 as i32)) as u64));
                }
                if ((((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64)) > ((0 as u64)))) && (((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64)) < ((((2097152 as i32)) as u64))))) {
                    core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *mut u64, (((2097152 as i32)) as u64));
                }
            }
            __loc_cam_debug = cam_debug_get_settings();
            if (((((((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64)) != 0) || ((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64)) != 0))) && (!(__loc_cam_debug).is_null()))) && ((((((*(__loc_cam_debug)).cpas_settings).is_updated) as i32)) != 0)) {
                cam_cpas_process_bw_overrides(bus_client, (((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *mut u64), (((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *mut u64), (((&raw const (*(__loc_cam_debug)).cpas_settings)) as *const cam_cpas_debug_settings));
            }
            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_util_vote_hlos_bus_client_bw\0".as_ptr()) as *const u8), (431 as i32), ((b"Bus_client: %s, HLOS vote [%llu %llu] is_camnoc_bw: %s\0".as_ptr()) as *const u8), ((*(bus_client)).common_data).name, core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64), (if (((is_camnoc_bw) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
            cam_cpas_util_validate_rt_bw(soc_private, cpas_core, bus_client, curr_vote);
            rc = cam_soc_bus_client_update_bw((*(bus_client)).soc_bus_client, core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64), (0 as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_vote_hlos_bus_client_bw\0".as_ptr()) as *const u8), (440 as i32), ((b"Update bw failed, Bus path %s ab[%llu] ib[%llu]\0".as_ptr()) as *const u8), cam_soc_bus_path_data_to_str((0 as u32)), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote(((curr_vote) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64));
 };
                break '__lbl_unlock_client;
            }
            if !(applied_vote).is_null() {
                memcpy(((applied_vote) as *mut core::ffi::c_void), ((curr_vote) as *const core::ffi::c_void), (56u64));
            }
        } // label: unlock_client
        mutex_unlock((((&raw mut (*(bus_client)).lock)) as *mut mutex));
    } // label: end
    return rc;
    0 as i32
}

// source line 454
unsafe extern "C" fn cam_cpas_util_register_bus_client(mut soc_info: *mut cam_hw_soc_info, mut dev_node: *mut device_node, mut bus_client: *mut cam_cpas_bus_client) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut soc_private: *mut cam_cpas_private_soc = (((*(soc_info)).soc_private) as *mut cam_cpas_private_soc);
    rc = cam_soc_bus_client_register((*(soc_info)).pdev, dev_node, (((&raw mut (*(bus_client)).soc_bus_client)) as *mut *mut core::ffi::c_void), (((&raw mut (*(bus_client)).common_data)) as *mut cam_soc_bus_client_common_data), (*(soc_private)).use_cam_icc_path_str);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_register_bus_client\0".as_ptr()) as *const u8), (467 as i32), ((b"Bus client: %s registertion failed ,rc: %d\0".as_ptr()) as *const u8), ((*(bus_client)).common_data).name, rc);
 };
        return rc;
    }
    (*(bus_client)).curr_vote_level = (0 as u32);
    (*(bus_client)).valid = ((1 as i32)) != 0;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(bus_client)).lock)) as *mut mutex), ((b"&bus_client->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    return (0 as i32);
}

// source line 478
unsafe extern "C" fn cam_cpas_util_unregister_bus_client(mut bus_client: *mut cam_cpas_bus_client) -> i32 {
    if (!((*(bus_client)).valid)) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_unregister_bus_client\0".as_ptr()) as *const u8), (482 as i32), ((b"bus client not valid\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cam_soc_bus_client_unregister((((&raw mut (*(bus_client)).soc_bus_client)) as *mut *mut core::ffi::c_void));
    (*(bus_client)).curr_vote_level = (0 as u32);
    (*(bus_client)).valid = ((0 as i32)) != 0;
    mutex_destroy((((&raw mut (*(bus_client)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 494
unsafe extern "C" fn cam_cpas_util_axi_cleanup(mut cpas_core: *mut cam_cpas, mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut i: i32 = (0 as i32);
    if (((*(cpas_core)).num_axi_ports) > ((((6 as i32)) as u32))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_axi_cleanup\0".as_ptr()) as *const u8), (501 as i32), ((b"Invalid num_axi_ports: %d\0".as_ptr()) as *const u8), (*(cpas_core)).num_axi_ports);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(cpas_core)).num_camnoc_axi_ports) > ((((6 as i32)) as u32))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_axi_cleanup\0".as_ptr()) as *const u8), (507 as i32), ((b"Invalid num_camnoc_axi_ports: %d\0".as_ptr()) as *const u8), (*(cpas_core)).num_camnoc_axi_ports);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_1; }
            cam_cpas_util_unregister_bus_client((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client)) as *mut cam_cpas_bus_client));
            of_node_put(((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).axi_port_node);
            ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).axi_port_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cpas_core)).num_camnoc_axi_ports))) { break '__kf_loop_2; }
            cam_cpas_util_unregister_bus_client((((&raw mut ((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client)) as *mut cam_cpas_bus_client));
            of_node_put(((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).axi_port_node);
            ((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).axi_port_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        }
    }
    return (0 as i32);
}

// source line 528
unsafe extern "C" fn cam_cpas_util_axi_setup(mut cpas_core: *mut cam_cpas, mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut axi_port_mnoc_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut axi_port_camnoc_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    '__lbl_bus_register_fail: {
        i = (0 as i32);
        rc = (0 as i32);
        axi_port_mnoc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        axi_port_camnoc_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        if (((*(cpas_core)).num_axi_ports) > ((((6 as i32)) as u32))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_axi_setup\0".as_ptr()) as *const u8), (537 as i32), ((b"Invalid num_axi_ports: %d\0".as_ptr()) as *const u8), (*(cpas_core)).num_axi_ports);
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_1; }
                axi_port_mnoc_node = ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).axi_port_node;
                rc = cam_cpas_util_register_bus_client(soc_info, axi_port_mnoc_node, (((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client)) as *mut cam_cpas_bus_client));
                if (rc) != 0 {
                    break '__lbl_bus_register_fail;
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cpas_core)).num_camnoc_axi_ports))) { break '__kf_loop_2; }
                axi_port_camnoc_node = ((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).axi_port_node;
                rc = cam_cpas_util_register_bus_client(soc_info, axi_port_camnoc_node, (((&raw mut ((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client)) as *mut cam_cpas_bus_client));
                if (rc) != 0 {
                    break '__lbl_bus_register_fail;
                }
            }
        }
        return (0 as i32);
    } // label: bus_register_fail
    of_node_put(((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).axi_port_node);
    return rc;
    0 as i32
}

// source line 564
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_util_vote_default_ahb_axi(mut cpas_hw: *mut cam_hw_info, mut enable: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut ab_bw: u64 = 0 as u64;
    let mut ib_bw: u64 = 0 as u64;
    '__lbl_remove_ahb_vote: {
        i = (0 as i32);
        cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
        rc = cam_cpas_util_vote_bus_client_level((((&raw mut (*(cpas_core)).ahb_bus_client)) as *mut cam_cpas_bus_client), (((if ((enable) == ((1 as i32))) { (2 as i32) } else { (0 as i32) })) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_vote_default_ahb_axi\0".as_ptr()) as *const u8), (575 as i32), ((b"Failed in AHB vote, enable=%d, rc=%d\0".as_ptr()) as *const u8), enable, rc);
 };
            return rc;
        }
        if (enable) != 0 {
            ab_bw = (((1024 as i32)) as u64);
            ib_bw = (((1024 as i32)) as u64);
        } else {
            ab_bw = (0 as u64);
            ib_bw = (0 as u64);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_1; }
                if ((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client).common_data).is_drv_port {
                    continue '__kf_loop_1;
                }
                core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *mut u64, ab_bw);
                core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *mut u64, ib_bw);
                rc = cam_cpas_util_vote_hlos_bus_client_bw(((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc), cpas_core, (((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client)) as *mut cam_cpas_bus_client), ((0 as i32)) != 0, (((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).curr_bw)) as *mut cam_cpas_axi_bw_info), (((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw)) as *mut cam_cpas_axi_bw_info));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_vote_default_ahb_axi\0".as_ptr()) as *const u8), (599 as i32), ((b"Failed in mnoc vote, enable=%d, rc=%d\0".as_ptr()) as *const u8), enable, rc);
 };
                    break '__lbl_remove_ahb_vote;
                }
            }
        }
        return (0 as i32);
    } // label: remove_ahb_vote
    cam_cpas_util_vote_bus_client_level((((&raw mut (*(cpas_core)).ahb_bus_client)) as *mut cam_cpas_bus_client), (0 as u32));
    return rc;
    0 as i32
}

// source line 611
unsafe extern "C" fn cam_cpas_hw_reg_write(mut cpas_hw: *mut cam_hw_info, mut client_handle: u32, mut reg_base: u32, mut offset: u32, mut mb: bool, mut value: u32) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut cpas_client: *mut cam_cpas_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_client);
    let mut reg_base_index: i32 = 0 as i32;
    let mut client_indx: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock_client: {
        soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
        cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
        cpas_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_client);
        reg_base_index = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset((reg_base) as isize));
        client_indx = client_handle;
        rc = (0 as i32);
        if ((((reg_base_index) < ((0 as i32)))) || (((((reg_base_index) as u32)) >= ((*(soc_info)).num_reg_map)))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_reg_write\0".as_ptr()) as *const u8), (625 as i32), ((b"Invalid reg_base=%d, reg_base_index=%d, num_map=%d\0".as_ptr()) as *const u8), reg_base, reg_base_index, (*(soc_info)).num_reg_map);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32))))))) {
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
        cpas_client = (*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize));
        if (!(((((((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32)))))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).registered) as i32)) != 0))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).started) as i32)) != 0)))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_reg_write\0".as_ptr()) as *const u8), (638 as i32), ((b"client=[%d][%s][%d] has not started\0".as_ptr()) as *const u8), client_indx, (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8), ((*(cpas_client)).data).cell_index);
 };
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_unlock_client;
        }
        if mb {
            cam_io_w_mb(value, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_base_index) as isize))).mem_base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void));
        } else {
            cam_io_w(value, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_base_index) as isize))).mem_base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void));
        }
    } // label: unlock_client
    mutex_unlock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
    return rc;
    0 as i32
}

// source line 655
unsafe extern "C" fn cam_cpas_hw_set_addr_trans(mut cpas_hw: *mut cam_hw_info, mut cmd_addr_trans: *mut cam_cpas_hw_addr_trans_data) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut client_handle: u32 = 0 as u32;
    let mut addr_trans_data: *mut cam_cpas_addr_trans_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_addr_trans_data);
    let mut client_indx: u32 = 0 as u32;
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut reg_base_index: i32 = 0 as i32;
    let mut camnoc_info_idx: i32 = 0 as i32;
    let mut __loc_camnoc_info: *mut cam_camnoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_camnoc_info);
    let mut addr_trans_info: *mut cam_camnoc_addr_trans_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_camnoc_addr_trans_info);
    let mut cpas_client: *mut cam_cpas_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_client);
    let mut client_info: *mut cam_camnoc_addr_trans_client_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_camnoc_addr_trans_client_info);
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut client_name: [u8; 131] = core::mem::zeroed::<[u8; 131]>();
    let mut cam_noc_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut found: bool = false;
    '__lbl_unlock_client: {
        soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
        client_handle = (*(cmd_addr_trans)).client_handle;
        addr_trans_data = (*(cmd_addr_trans)).addr_trans_data;
        client_indx = client_handle;
        cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
        reg_base_index = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((6 as i32)) as isize));
        camnoc_info_idx = (((*((((&raw mut (*(cpas_core)).camnoc_info_idx)) as *mut i8)).wrapping_offset(((2 as i32)) as isize))) as i32);
        soc_private = (((*(soc_info)).soc_private) as *mut cam_cpas_private_soc);
        rc = (0 as i32);
        found = ((0 as i32)) != 0;
        if ((camnoc_info_idx) < ((0 as i32))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_set_addr_trans\0".as_ptr()) as *const u8), (677 as i32), ((b"Setting address translator is only supported after CPAS v980\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        __loc_camnoc_info = (((*((((&raw mut (*(cpas_core)).camnoc_info)) as *mut *mut core::ffi::c_void)).wrapping_offset((camnoc_info_idx) as isize))) as *mut cam_camnoc_info);
        if (!(!(__loc_camnoc_info).is_null())) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_set_addr_trans\0".as_ptr()) as *const u8), (683 as i32), ((b"Invalid cam noc info\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        addr_trans_info = (*(__loc_camnoc_info)).addr_trans_info;
        if (!(!(addr_trans_info).is_null())) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_set_addr_trans\0".as_ptr()) as *const u8), (690 as i32), ((b"Invalid address translator information, camnoc name: %s\0".as_ptr()) as *const u8), (*(__loc_camnoc_info)).camnoc_name);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32))))))) {
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
        cpas_client = (*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize));
        if (!(((((((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32)))))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).registered) as i32)) != 0))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).started) as i32)) != 0)))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_set_addr_trans\0".as_ptr()) as *const u8), (703 as i32), ((b"client=[%d][%s][%d] has not started\0".as_ptr()) as *const u8), client_indx, (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8), ((*(cpas_client)).data).cell_index);
 };
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_unlock_client;
        }
        if (*(soc_private)).client_id_based {
            snprintf((((&raw mut (client_name))) as *mut u8), (131u64), ((b"%s%d\0".as_ptr()) as *const u8), (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8), ((*(cpas_client)).data).cell_index);
        } else {
            snprintf((((&raw mut (client_name))) as *mut u8), (131u64), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8));
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(addr_trans_info)).num_supported_clients) as i32)))) { break '__kf_loop_1; }
                client_info = (((((*(addr_trans_info)).addr_trans_client_info).wrapping_offset((i) as isize))) as *mut cam_camnoc_addr_trans_client_info);
                if (!(!(strnstr((((((&raw mut (client_name))) as *mut u8)) as *const u8), (*(client_info)).client_name, strlen((((((&raw mut (client_name))) as *mut u8)) as *const u8)))).is_null())) {
                    continue '__kf_loop_1;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_set_addr_trans\0".as_ptr()) as *const u8), (722 as i32), ((b"Found corresponding client %s that supports address translate\0".as_ptr()) as *const u8), (((&raw mut (client_name))) as *mut u8));
 };
}
 };
                cam_noc_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_base_index) as isize))).mem_base;
                if (*(addr_trans_data)).enable {
                    cam_io_w_mb((((1 as i32)) as u32), (((cam_noc_base) as *mut u8).wrapping_offset(((*(client_info)).reg_enable) as isize) as *mut core::ffi::c_void));
                    cam_io_w_mb((*(addr_trans_data)).val_offset0, (((cam_noc_base) as *mut u8).wrapping_offset(((*(client_info)).reg_offset0) as isize) as *mut core::ffi::c_void));
                    cam_io_w_mb((*(addr_trans_data)).val_base1, (((cam_noc_base) as *mut u8).wrapping_offset(((*(client_info)).reg_base1) as isize) as *mut core::ffi::c_void));
                    cam_io_w_mb((*(addr_trans_data)).val_offset1, (((cam_noc_base) as *mut u8).wrapping_offset(((*(client_info)).reg_offset1) as isize) as *mut core::ffi::c_void));
                    cam_io_w_mb((*(addr_trans_data)).val_base2, (((cam_noc_base) as *mut u8).wrapping_offset(((*(client_info)).reg_base2) as isize) as *mut core::ffi::c_void));
                    cam_io_w_mb((*(addr_trans_data)).val_offset2, (((cam_noc_base) as *mut u8).wrapping_offset(((*(client_info)).reg_offset2) as isize) as *mut core::ffi::c_void));
                    cam_io_w_mb((*(addr_trans_data)).val_base3, (((cam_noc_base) as *mut u8).wrapping_offset(((*(client_info)).reg_base3) as isize) as *mut core::ffi::c_void));
                    cam_io_w_mb((*(addr_trans_data)).val_offset3, (((cam_noc_base) as *mut u8).wrapping_offset(((*(client_info)).reg_offset3) as isize) as *mut core::ffi::c_void));
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_set_addr_trans\0".as_ptr()) as *const u8), (746 as i32), ((b"Enabled address translator for %s\0".as_ptr()) as *const u8), (((&raw mut (client_name))) as *mut u8));
 };
}
 };
                } else {
                    cam_io_w_mb((0 as u32), (((cam_noc_base) as *mut u8).wrapping_offset(((*(client_info)).reg_enable) as isize) as *mut core::ffi::c_void));
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_set_addr_trans\0".as_ptr()) as *const u8), (750 as i32), ((b"Disabled address translator for %s\0".as_ptr()) as *const u8), (((&raw mut (client_name))) as *mut u8));
 };
}
 };
                }
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
        if (!(found)) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_set_addr_trans\0".as_ptr()) as *const u8), (758 as i32), ((b"No address translator support for this client: %s\0".as_ptr()) as *const u8), (((&raw mut (client_name))) as *mut u8));
 };
            rc = ((22 as i32)).wrapping_neg();
        }
    } // label: unlock_client
    mutex_unlock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
    return rc;
    0 as i32
}

// source line 768
unsafe extern "C" fn cam_cpas_hw_reg_read(mut cpas_hw: *mut cam_hw_info, mut client_handle: u32, mut reg_base: u32, mut offset: u32, mut mb: bool, mut value: *mut u32) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut cpas_client: *mut cam_cpas_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_client);
    let mut reg_base_index: i32 = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset((reg_base) as isize));
    let mut reg_value: u32 = 0 as u32;
    let mut client_indx: u32 = client_handle;
    let mut rc: i32 = (0 as i32);
    if (!(!(value).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((reg_base_index) < ((0 as i32)))) || (((((reg_base_index) as u32)) >= ((*(soc_info)).num_reg_map)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_reg_read\0".as_ptr()) as *const u8), (786 as i32), ((b"Invalid reg_base=%d, reg_base_index=%d, num_map=%d\0".as_ptr()) as *const u8), reg_base, reg_base_index, (*(soc_info)).num_reg_map);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32))))))) {
        return ((22 as i32)).wrapping_neg();
    }
    cpas_client = (*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize));
    if (!(((((((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32)))))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).registered) as i32)) != 0))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).started) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_reg_read\0".as_ptr()) as *const u8), (798 as i32), ((b"client=[%d][%s][%d] has not started\0".as_ptr()) as *const u8), client_indx, (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8), ((*(cpas_client)).data).cell_index);
 };
        return ((1 as i32)).wrapping_neg();
    }
    if mb {
        reg_value = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_base_index) as isize))).mem_base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void));
    } else {
        reg_value = cam_io_r((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_base_index) as isize))).mem_base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void));
    }
    (*(value)) = reg_value;
    return rc;
}

// source line 814
unsafe extern "C" fn cam_cpas_hw_dump_camnoc_buff_fill_info(mut cpas_hw: *mut cam_hw_info, mut client_handle: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut camnoc_idx: i32 = 0 as i32;
    let mut val: u32 = (0 as u32);
    let mut client_idx: u32 = client_handle;
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut __loc_camnoc_info: *mut cam_camnoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_camnoc_info);
    let mut log_buf: [u8; 512] = core::mem::zeroed::<[u8; 512]>();
    let mut len: u64 = 0 as u64;
    if (!(((((client_idx) >= ((0 as u32)))) && (((client_idx) < ((((43 as i32)) as u32))))))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_dump_camnoc_buff_fill_info\0".as_ptr()) as *const u8), (826 as i32), ((b"Invalid client idx: %u\0".as_ptr()) as *const u8), client_idx);
 };
        return ((1 as i32)).wrapping_neg();
    }
    {
        camnoc_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = camnoc_idx; let __nv = (__old).wrapping_add(1); camnoc_idx = __nv; __old }; }
            if !(((camnoc_idx) < ((((*(cpas_core)).num_valid_camnoc) as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (log_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
            len = (0 as u64);
            __loc_camnoc_info = (((*((((&raw mut (*(cpas_core)).camnoc_info)) as *mut *mut core::ffi::c_void)).wrapping_offset((camnoc_idx) as isize))) as *mut cam_camnoc_info);
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(__loc_camnoc_info)).specific_size))) { break '__kf_loop_2; }
                    if (((!(((*((*(__loc_camnoc_info)).specific).wrapping_offset((i) as isize))).enable))) || ((!((((*((*(__loc_camnoc_info)).specific).wrapping_offset((i) as isize))).maxwr_low).enable)))) {
                        continue '__kf_loop_2;
                    }
                    rc = cam_cpas_hw_reg_read(cpas_hw, client_handle, (*(__loc_camnoc_info)).reg_base, (((*((*(__loc_camnoc_info)).specific).wrapping_offset((i) as isize))).maxwr_low).offset, ((1 as i32)) != 0, (((&raw mut (val))) as *mut u32));
                    if (rc) != 0 {
                        break '__kf_loop_2;
                    }
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((512 as i32)) as u64)).wrapping_sub(len)), ((b" %s:[%d %d]\0".as_ptr()) as *const u8), ((*((*(__loc_camnoc_info)).specific).wrapping_offset((i) as isize))).port_name, ((val) & ((((2047 as i32)) as u32))), ((((val) & ((((8323072 as i32)) as u32)))) >> (((16 as i32)) as u32)))) as u64)); len = __nv; __nv };
                }
            }
            { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_hw_dump_camnoc_buff_fill_info\0".as_ptr()) as *const u8), (853 as i32), ((b"%s Fill level [Queued Pending] %s\0".as_ptr()) as *const u8), (*(__loc_camnoc_info)).camnoc_name, (((&raw mut (log_buf))) as *mut u8));
 };
        }
    }
    return rc;
}

// source line 859
unsafe extern "C" fn cam_cpas_print_smart_qos_priority(mut cpas_hw: *mut cam_hw_info) {
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_cpas_private_soc = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    let mut __loc_camnoc_info: *mut cam_camnoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_camnoc_info);
    let mut niu_node: *mut cam_cpas_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_tree_node);
    let mut i: u8 = 0 as u8;
    let mut reg_indx: i32 = 0 as i32;
    let mut log_buf: [u8; 512] = { let mut __init: [u8; 512] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut len: u64 = (0 as u64);
    let mut val_low: u32 = (0 as u32);
    let mut val_high: u32 = (0 as u32);
    __loc_camnoc_info = (((*((((&raw mut (*(cpas_core)).camnoc_info)) as *mut *mut core::ffi::c_void)).wrapping_offset(((*(cpas_core)).camnoc_rt_idx) as isize))) as *mut cam_camnoc_info);
    reg_indx = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((*(__loc_camnoc_info)).reg_base) as isize));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*((*(soc_private)).smart_qos_info)).num_rt_wr_nius) as i32)))) { break '__kf_loop_1; }
            niu_node = (*((((&raw mut (*((*(soc_private)).smart_qos_info)).rt_wr_niu_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize));
            val_high = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_indx) as isize))).mem_base) as *mut u8).wrapping_offset(((*(niu_node)).pri_lut_high_offset) as isize) as *mut core::ffi::c_void));
            val_low = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_indx) as isize))).mem_base) as *mut u8).wrapping_offset(((*(niu_node)).pri_lut_low_offset) as isize) as *mut core::ffi::c_void));
            { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((512 as i32)) as u64)).wrapping_sub(len)), ((b" [%s:high 0x%x low 0x%x]\0".as_ptr()) as *const u8), (*(niu_node)).node_name, val_high, val_low)) as u64)); len = __nv; __nv };
        }
    }
    { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_print_smart_qos_priority\0".as_ptr()) as *const u8), (892 as i32), ((b"%s SmartQoS [Node Pri_lut] %s\0".as_ptr()) as *const u8), (*(__loc_camnoc_info)).camnoc_name, (((&raw mut (log_buf))) as *mut u8));
 };
}

// source line 895
unsafe extern "C" fn cam_cpas_is_new_rt_bw_lower(mut cpas_hw: *const cam_hw_info) -> bool {
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut i: i32 = 0 as i32;
    let mut temp_axi_port: *mut cam_cpas_axi_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_axi_port);
    let mut applied_total: u64 = (0 as u64);
    let mut new_total: u64 = (0 as u64);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_1; }
            temp_axi_port = (((((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))) as *mut cam_cpas_axi_port);
            if (!((*(temp_axi_port)).is_rt)) {
                continue '__kf_loop_1;
            }
            if (((*(temp_axi_port)).bus_client).common_data).is_drv_port {
                { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_is_new_rt_bw_lower\0".as_ptr()) as *const u8), (915 as i32), ((b"Port %s DRV ab applied [%llu %llu] new [%llu %llu]\0".as_ptr()) as *const u8), (*(temp_axi_port)).axi_port_name, ((((*(temp_axi_port)).applied_bw).drv_vote).high).ab, ((((*(temp_axi_port)).applied_bw).drv_vote).low).ab, ((((*(temp_axi_port)).curr_bw).drv_vote).high).ab, ((((*(temp_axi_port)).curr_bw).drv_vote).low).ab);
 };
}
 };
                { let __old = applied_total; let __nv = __old.wrapping_add(((((*(temp_axi_port)).applied_bw).drv_vote).high).ab); applied_total = __nv; __nv };
                { let __old = new_total; let __nv = __old.wrapping_add(((((*(temp_axi_port)).curr_bw).drv_vote).high).ab); new_total = __nv; __nv };
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_is_new_rt_bw_lower\0".as_ptr()) as *const u8), (923 as i32), ((b"Port %s HLOS ab applied %llu new %llu\0".as_ptr()) as *const u8), (*(temp_axi_port)).axi_port_name, core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (*(temp_axi_port)).applied_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (*(temp_axi_port)).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64));
 };
}
 };
                { let __old = applied_total; let __nv = __old.wrapping_add(core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (*(temp_axi_port)).applied_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64)); applied_total = __nv; __nv };
                { let __old = new_total; let __nv = __old.wrapping_add(core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (*(temp_axi_port)).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64)); new_total = __nv; __nv };
            }
        }
    }
    return ((if ((new_total) < (applied_total)) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 933
unsafe extern "C" fn cam_cpas_reset_niu_priorities(mut cpas_hw: *mut cam_hw_info) {
    let mut soc_private: *mut cam_cpas_private_soc = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*((*(soc_private)).smart_qos_info)).num_rt_wr_nius) as i32)))) { break '__kf_loop_1; }
            (*((*((((&raw mut (*((*(soc_private)).smart_qos_info)).rt_wr_niu_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize)))).applied_priority_low = (0 as u32);
            (*((*((((&raw mut (*((*(soc_private)).smart_qos_info)).rt_wr_niu_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize)))).applied_priority_high = (0 as u32);
        }
    }
}

// source line 946
unsafe extern "C" fn cam_cpas_calculate_smart_qos(mut cpas_hw: *mut cam_hw_info) -> bool {
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut soc_private: *mut cam_cpas_private_soc = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    let mut niu_node: *mut cam_cpas_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_tree_node);
    let mut i: u8 = 0 as u8;
    let mut needs_update: bool = ((0 as i32)) != 0;
    let mut bw_per_kb: u64 = 0 as u64;
    let mut total_camnoc_bw: u64 = 0 as u64;
    let mut max_bw_per_kb: u64 = (0 as u64);
    let mut remainder: u64 = 0 as u64;
    let mut ramp_val: u64 = 0 as u64;
    let mut total_bw_per_kb: u64 = (0 as u64);
    let mut total_bw_ramp_val: u64 = (0 as u64);
    let mut pos: i8 = 0 as i8;
    let mut priority: u64 = 0 as u64;
    let mut val: u8 = 0 as u8;
    let mut clamp_threshold: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*((*(soc_private)).smart_qos_info)).num_rt_wr_nius) as i32)))) { break '__kf_loop_1; }
            niu_node = (*((((&raw mut (*((*(soc_private)).smart_qos_info)).rt_wr_niu_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize));
            bw_per_kb = core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(niu_node)).bw_info).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64);
            if (*(soc_private)).enable_cam_clk_drv {
                { let __old = bw_per_kb; let __nv = __old.wrapping_add(((((((((((((((*((*(niu_node)).bw_info).wrapping_offset(((1 as i32)) as isize))).drv_vote).high).camnoc).wrapping_add(((((*((*(niu_node)).bw_info).wrapping_offset(((1 as i32)) as isize))).drv_vote).low).camnoc))).wrapping_add(((((*((*(niu_node)).bw_info).wrapping_offset(((2 as i32)) as isize))).drv_vote).high).camnoc))).wrapping_add(((((*((*(niu_node)).bw_info).wrapping_offset(((2 as i32)) as isize))).drv_vote).low).camnoc))).wrapping_add(((((*((*(niu_node)).bw_info).wrapping_offset(((3 as i32)) as isize))).drv_vote).high).camnoc))).wrapping_add(((((*((*(niu_node)).bw_info).wrapping_offset(((3 as i32)) as isize))).drv_vote).low).camnoc))); bw_per_kb = __nv; __nv };
            }
            total_camnoc_bw = bw_per_kb;
            remainder = (({ let mut __base: u32 = (*(niu_node)).niu_size;
let mut __rem: u32 = (({ let __a: u64 = bw_per_kb; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
bw_per_kb = { let __a: u64 = bw_per_kb; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
            { let __old = total_bw_per_kb; let __nv = __old.wrapping_add(bw_per_kb); total_bw_per_kb = __nv; __nv };
            if ((max_bw_per_kb) < (bw_per_kb)) {
                max_bw_per_kb = bw_per_kb;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_calculate_smart_qos\0".as_ptr()) as *const u8), (984 as i32), ((b"NIU[%d][%s]camnoc_bw %llu, niu_size %u, init_bw_per_kb %lld, remainder %lld, max_bw_per_kb %lld, total_bw_per_kb %lld\0".as_ptr()) as *const u8), ((i) as i32), (*(niu_node)).node_name, total_camnoc_bw, (*(niu_node)).niu_size, bw_per_kb, remainder, max_bw_per_kb, total_bw_per_kb);
 };
}
 };
        }
    }
    if (!((max_bw_per_kb) != 0)) {
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_calculate_smart_qos\0".as_ptr()) as *const u8), (988 as i32), ((b"No valid bw on NIU nodes\0".as_ptr()) as *const u8));
 };
}
 };
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*((*(soc_private)).smart_qos_info)).num_rt_wr_nius) as i32)))) { break '__kf_loop_2; }
            niu_node = (*((((&raw mut (*((*(soc_private)).smart_qos_info)).rt_wr_niu_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize));
            bw_per_kb = core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(niu_node)).bw_info).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64);
            if (*(soc_private)).enable_cam_clk_drv {
                { let __old = bw_per_kb; let __nv = __old.wrapping_add(((((((((((((((*((*(niu_node)).bw_info).wrapping_offset(((1 as i32)) as isize))).drv_vote).high).camnoc).wrapping_add(((((*((*(niu_node)).bw_info).wrapping_offset(((1 as i32)) as isize))).drv_vote).low).camnoc))).wrapping_add(((((*((*(niu_node)).bw_info).wrapping_offset(((2 as i32)) as isize))).drv_vote).high).camnoc))).wrapping_add(((((*((*(niu_node)).bw_info).wrapping_offset(((2 as i32)) as isize))).drv_vote).low).camnoc))).wrapping_add(((((*((*(niu_node)).bw_info).wrapping_offset(((3 as i32)) as isize))).drv_vote).high).camnoc))).wrapping_add(((((*((*(niu_node)).bw_info).wrapping_offset(((3 as i32)) as isize))).drv_vote).low).camnoc))); bw_per_kb = __nv; __nv };
            }
            { let mut __base: u32 = (*(niu_node)).niu_size;
let mut __rem: u32 = (({ let __a: u64 = bw_per_kb; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
bw_per_kb = { let __a: u64 = bw_per_kb; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
            if ((((bw_per_kb).wrapping_mul((((100 as i32)) as u64)))) > (((total_bw_per_kb).wrapping_mul((((*((*(soc_private)).smart_qos_info)).highstress_indicator_th) as u64))))) {
                clamp_threshold = (*((*(soc_private)).smart_qos_info)).moststressed_clamp_th;
                { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_calculate_smart_qos\0".as_ptr()) as *const u8), (1012 as i32), ((b"Current niu clamp_threshold=%d\0".as_ptr()) as *const u8), ((clamp_threshold) as i32));
 };
}
 };
            } else {
                ramp_val = (((((*((*(soc_private)).smart_qos_info)).bw_ratio_scale_factor) as u64)).wrapping_mul(bw_per_kb));
                ramp_val = ((ramp_val).wrapping_mul((((((((*((*(soc_private)).smart_qos_info)).leaststressed_clamp_th) as i32)).wrapping_sub((((*((*(soc_private)).smart_qos_info)).moststressed_clamp_th) as i32)))) as u64)));
                total_bw_ramp_val = { let __a: u64 = ((total_bw_per_kb).wrapping_mul((((((((*((*(soc_private)).smart_qos_info)).highstress_indicator_th) as i32)).wrapping_sub((((*((*(soc_private)).smart_qos_info)).lowstress_indicator_th) as i32)))) as u64))); let __b: u64 = (((100 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_calculate_smart_qos\0".as_ptr()) as *const u8), (1031 as i32), ((b"ramp_val=%lld, total_bw_ramp_val=%lld\0".as_ptr()) as *const u8), ramp_val, total_bw_ramp_val);
 };
}
 };
                remainder = (({ let mut __base: u32 = ((total_bw_ramp_val) as u32);
let mut __rem: u32 = (({ let __a: u64 = ramp_val; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
ramp_val = { let __a: u64 = ramp_val; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
                if ((((remainder).wrapping_mul((((2 as i32)) as u64)))) >= (total_bw_ramp_val)) {
                    { let __old = ramp_val; let __nv = __old.wrapping_add((((1 as i32)) as u64)); ramp_val = __nv; __nv };
                }
                val = ((ramp_val) as u8);
                clamp_threshold = (((((((*((*(soc_private)).smart_qos_info)).leaststressed_clamp_th) as i32)).wrapping_sub(((val) as i32)))) as u8);
                { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_calculate_smart_qos\0".as_ptr()) as *const u8), (1043 as i32), ((b"Current niu clamp_threshold=%d, val=%d\0".as_ptr()) as *const u8), ((clamp_threshold) as i32), ((val) as i32));
 };
}
 };
            }
            priority = (0 as u64);
            {
                pos = (((15 as i32)) as i8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = pos; let __nv = (__old).wrapping_sub(1); pos = __nv; __old }; }
                    if !(((((pos) as i32)) >= (((clamp_threshold) as i32)))) { break '__kf_loop_3; }
                    val = (*((*(soc_private)).smart_qos_info)).rt_wr_priority_clamp;
                    priority = ((priority) << (((4 as i32)) as u32));
                    { let __old = priority; let __nv = (__old | (((val) as u64))); priority = __nv; __nv };
                    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_calculate_smart_qos\0".as_ptr()) as *const u8), (1053 as i32), ((b"pos=%d, val=0x%x, priority=0x%llx\0".as_ptr()) as *const u8), ((pos) as i32), ((val) as i32), priority);
 };
}
 };
                }
            }
            {
                pos = ((((((clamp_threshold) as i32)).wrapping_sub((1 as i32)))) as i8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = pos; let __nv = (__old).wrapping_sub(1); pos = __nv; __old }; }
                    if !(((((pos) as i32)) >= ((0 as i32)))) { break '__kf_loop_4; }
                    if ((((pos) as i32)) == ((0 as i32))) {
                        val = (*((*(soc_private)).smart_qos_info)).rt_wr_priority_min;
                    } else {
                        ramp_val = ((((pos) as u64)).wrapping_mul(bw_per_kb));
                        ramp_val = { let __a: u64 = ((ramp_val).wrapping_mul((((*((*(soc_private)).smart_qos_info)).rt_wr_slope_factor) as u64))); let __b: u64 = (((100 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                        remainder = (({ let mut __base: u32 = ((max_bw_per_kb) as u32);
let mut __rem: u32 = (({ let __a: u64 = ramp_val; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
ramp_val = { let __a: u64 = ramp_val; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
                        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_calculate_smart_qos\0".as_ptr()) as *const u8), (1074 as i32), ((b"pos=%d, bw_per_kb=%lld, pos*bw_per_kb=%lld, ramp_val=%lld, remainder=%lld, max_bw_per_kb=%lld\0".as_ptr()) as *const u8), ((pos) as i32), bw_per_kb, ((((pos) as u64)).wrapping_mul(bw_per_kb)), ramp_val, remainder, max_bw_per_kb);
 };
}
 };
                        if ((((remainder).wrapping_mul((((2 as i32)) as u64)))) >= (max_bw_per_kb)) {
                            { let __old = ramp_val; let __nv = __old.wrapping_add((((1 as i32)) as u64)); ramp_val = __nv; __nv };
                        }
                        val = ((ramp_val) as u8);
                        { let __old = val; let __nv = __old.wrapping_add((((((*((*(soc_private)).smart_qos_info)).rt_wr_priority_min) as i32)) as u8)); val = __nv; __nv };
                        val = (({ let mut __UNIQUE_ID_x__976: u8 = val;
let mut __UNIQUE_ID_y__977: u8 = (*((*(soc_private)).smart_qos_info)).rt_wr_priority_max;
{
    {
    }
}
(if ((((__UNIQUE_ID_x__976) as i32)) < (((__UNIQUE_ID_y__977) as i32))) { ((__UNIQUE_ID_x__976) as i32) } else { ((__UNIQUE_ID_y__977) as i32) }) }) as u8);
                    }
                    priority = ((priority) << (((4 as i32)) as u32));
                    { let __old = priority; let __nv = (__old | (((val) as u64))); priority = __nv; __nv };
                    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_calculate_smart_qos\0".as_ptr()) as *const u8), (1088 as i32), ((b"pos=%d, val=0x%x, priority=0x%llx\0".as_ptr()) as *const u8), ((pos) as i32), ((val) as i32), priority);
 };
}
 };
                }
            }
            (*(niu_node)).curr_priority_low = ((((priority) & ((((4294967295 as u32)) as u64)))) as u32);
            (*(niu_node)).curr_priority_high = ((((((priority) >> (((32 as i32)) as u32))) & ((((4294967295 as u32)) as u64)))) as u32);
            if (((((*(niu_node)).curr_priority_low) != ((*(niu_node)).applied_priority_low))) || ((((*(niu_node)).curr_priority_high) != ((*(niu_node)).applied_priority_high)))) {
                needs_update = ((1 as i32)) != 0;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_calculate_smart_qos\0".as_ptr()) as *const u8), (1103 as i32), ((b"Node[%d][%s]Priority applied high 0x%x low 0x%x, new high 0x%x low 0x%x, needs_update %d\0".as_ptr()) as *const u8), ((i) as i32), (*(niu_node)).node_name, (*(niu_node)).applied_priority_high, (*(niu_node)).applied_priority_low, (*(niu_node)).curr_priority_high, (*(niu_node)).curr_priority_low, ((needs_update) as i32));
 };
}
 };
        }
    }
    if ((((((*(cpas_core)).smart_qos_dump) as i32)) != 0) && ((((needs_update) as i32)) != 0)) {
        let mut total_camnoc: u64 = 0 as u64;
        {
            i = (0 as u8);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*((*(soc_private)).smart_qos_info)).num_rt_wr_nius) as i32)))) { break '__kf_loop_5; }
                niu_node = (*((((&raw mut (*((*(soc_private)).smart_qos_info)).rt_wr_niu_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize));
                total_camnoc = core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(niu_node)).bw_info).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64);
                if (*(soc_private)).enable_cam_clk_drv {
                    { let __old = total_camnoc; let __nv = __old.wrapping_add(((((((((((((((*((*(niu_node)).bw_info).wrapping_offset(((1 as i32)) as isize))).drv_vote).high).camnoc).wrapping_add(((((*((*(niu_node)).bw_info).wrapping_offset(((1 as i32)) as isize))).drv_vote).low).camnoc))).wrapping_add(((((*((*(niu_node)).bw_info).wrapping_offset(((2 as i32)) as isize))).drv_vote).high).camnoc))).wrapping_add(((((*((*(niu_node)).bw_info).wrapping_offset(((2 as i32)) as isize))).drv_vote).low).camnoc))).wrapping_add(((((*((*(niu_node)).bw_info).wrapping_offset(((3 as i32)) as isize))).drv_vote).high).camnoc))).wrapping_add(((((*((*(niu_node)).bw_info).wrapping_offset(((3 as i32)) as isize))).drv_vote).low).camnoc))); total_camnoc = __nv; __nv };
                }
                { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_calculate_smart_qos\0".as_ptr()) as *const u8), (1127 as i32), ((b"Node[%d][%s] camnoc_bw=%lld, niu_size=%d, offset high 0x%x, low 0x%x, Priority new high 0x%x low 0x%x, applied high 0x%x low 0x%x\0".as_ptr()) as *const u8), ((i) as i32), (*(niu_node)).node_name, total_camnoc, (*(niu_node)).niu_size, (*(niu_node)).pri_lut_high_offset, (*(niu_node)).pri_lut_low_offset, (*(niu_node)).curr_priority_high, (*(niu_node)).curr_priority_low, (*(niu_node)).applied_priority_high, (*(niu_node)).applied_priority_low);
 };
            }
        }
    }
    return needs_update;
}

// source line 1134
unsafe extern "C" fn cam_cpas_apply_smart_qos(mut cpas_hw: *mut cam_hw_info) -> i32 {
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_cpas_private_soc = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    let mut niu_node: *mut cam_cpas_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_tree_node);
    let mut __loc_camnoc_info: *mut cam_camnoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_camnoc_info);
    let mut i: u8 = 0 as u8;
    let mut reg_indx: i32 = 0 as i32;
    let mut cam_qos_cnt: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut reg_base_mask: u32 = 0 as u32;
    let mut scm_buf: [qcom_scm_camera_qos; 20] = { let mut __init: [qcom_scm_camera_qos; 20] = core::mem::zeroed();
__init };
    if (*(cpas_core)).smart_qos_dump {
        { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_apply_smart_qos\0".as_ptr()) as *const u8), (1149 as i32), ((b"Printing SmartQoS values before update\0".as_ptr()) as *const u8));
 };
        cam_cpas_print_smart_qos_priority(cpas_hw);
    }
    __loc_camnoc_info = (((*((((&raw mut (*(cpas_core)).camnoc_info)) as *mut *mut core::ffi::c_void)).wrapping_offset(((*(cpas_core)).camnoc_rt_idx) as isize))) as *mut cam_camnoc_info);
    reg_indx = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((*(__loc_camnoc_info)).reg_base) as isize));
    match (((*(__loc_camnoc_info)).reg_base) as i128) {
        1 => '__kf_sw_1: {
            reg_base_mask = (((1073741824 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            reg_base_mask = (((268435456 as i32)) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            reg_base_mask = (((536870912 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_apply_smart_qos\0".as_ptr()) as *const u8), (1169 as i32), ((b"Reg base %d is not supported in updating smart QoS\0".as_ptr()) as *const u8), (*(__loc_camnoc_info)).reg_base);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*((*(soc_private)).smart_qos_info)).num_rt_wr_nius) as i32)))) { break '__kf_loop_2; }
            niu_node = (*((((&raw mut (*((*(soc_private)).smart_qos_info)).rt_wr_niu_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize));
            if (((*(niu_node)).curr_priority_high) != ((*(niu_node)).applied_priority_high)) {
                if (!((*(soc_private)).enable_secure_qos_update)) {
                    cam_io_w_mb((*(niu_node)).curr_priority_high, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_indx) as isize))).mem_base) as *mut u8).wrapping_offset(((*(niu_node)).pri_lut_high_offset) as isize) as *mut core::ffi::c_void));
                } else {
                    ((*((((&raw mut (scm_buf))) as *mut qcom_scm_camera_qos)).wrapping_offset((cam_qos_cnt) as isize))).offset = (((*(niu_node)).pri_lut_high_offset) | (reg_base_mask));
                    ((*((((&raw mut (scm_buf))) as *mut qcom_scm_camera_qos)).wrapping_offset((cam_qos_cnt) as isize))).val = (*(niu_node)).curr_priority_high;
                    { let __old = cam_qos_cnt; let __nv = (__old).wrapping_add(1); cam_qos_cnt = __nv; __old };
                }
                (*(niu_node)).applied_priority_high = (*(niu_node)).curr_priority_high;
            }
            if (((*(niu_node)).curr_priority_low) != ((*(niu_node)).applied_priority_low)) {
                if (!((*(soc_private)).enable_secure_qos_update)) {
                    cam_io_w_mb((*(niu_node)).curr_priority_low, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_indx) as isize))).mem_base) as *mut u8).wrapping_offset(((*(niu_node)).pri_lut_low_offset) as isize) as *mut core::ffi::c_void));
                } else {
                    ((*((((&raw mut (scm_buf))) as *mut qcom_scm_camera_qos)).wrapping_offset((cam_qos_cnt) as isize))).offset = (((*(niu_node)).pri_lut_low_offset) | (reg_base_mask));
                    ((*((((&raw mut (scm_buf))) as *mut qcom_scm_camera_qos)).wrapping_offset((cam_qos_cnt) as isize))).val = (*(niu_node)).curr_priority_low;
                    { let __old = cam_qos_cnt; let __nv = (__old).wrapping_add(1); cam_qos_cnt = __nv; __old };
                }
                (*(niu_node)).applied_priority_low = (*(niu_node)).curr_priority_low;
            }
        }
    }
    if ((((((*(soc_private)).enable_secure_qos_update) as i32)) != 0) && ((cam_qos_cnt) != 0)) {
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_apply_smart_qos\0".as_ptr()) as *const u8), (1208 as i32), ((b"Updating secure camera smartQoS count: %d\0".as_ptr()) as *const u8), cam_qos_cnt);
 };
}
 };
        ret = cam_update_camnoc_qos_settings((((1 as i32)) as u32), ((cam_qos_cnt) as u32), (((&raw mut (scm_buf))) as *mut qcom_scm_camera_qos));
        if (ret) != 0 {
            { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_cpas_apply_smart_qos\0".as_ptr()) as *const u8), (1212 as i32), ((b"Secure camera smartQoS update failed: %d\0".as_ptr()) as *const u8), ret);
 };
            return ret;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_apply_smart_qos\0".as_ptr()) as *const u8), (1215 as i32), ((b"Updated secure camera smartQoS\0".as_ptr()) as *const u8));
 };
}
 };
    }
    if (*(cpas_core)).smart_qos_dump {
        { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_apply_smart_qos\0".as_ptr()) as *const u8), (1219 as i32), ((b"Printing SmartQoS values after update\0".as_ptr()) as *const u8));
 };
        cam_cpas_print_smart_qos_priority(cpas_hw);
    }
    return (0 as i32);
}

// source line 1226
unsafe extern "C" fn cam_cpas_util_camnoc_drv_idx_to_cesta_hw_client_idx(mut camnoc_drv_idx: i32) -> i32 {
    let mut hw_client: i32 = ((1 as i32)).wrapping_neg();
    match ((camnoc_drv_idx) as i128) {
        0 => '__kf_sw_1: {
            hw_client = ((1 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            hw_client = (0 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            hw_client = (1 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            hw_client = (2 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpas_util_camnoc_drv_idx_to_cesta_hw_client_idx\0".as_ptr()) as *const u8), (1244 as i32), ((b"Invalid drv idx %d\0".as_ptr()) as *const u8), camnoc_drv_idx);
 };
            break '__kf_sw_1;
        },
    }
    return hw_client;
}

// source line 1251
#[inline(always)]
unsafe extern "C" fn cam_cpas_util_validate_rt_camnoc_clk_rate(mut cpas_core: *mut cam_cpas, mut soc_info: *mut cam_hw_soc_info, mut rt_clk_rates: cam_soc_util_clk_rates, mut cesta_idx: i32) {
    let mut i: i32 = 0 as i32;
    let mut rt_hlos_clk_rate: u64 = (0 as u64);
    let mut total_hw_client_rate: u64 = (0 as u64);
    let mut __loc_cam_debug: *const camera_debug_settings = (core::ptr::null_mut::<core::ffi::c_void>() as *const camera_debug_settings);
    if (((!(!(cpas_core).is_null()))) || ((!(!(soc_info).is_null())))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_validate_rt_camnoc_clk_rate\0".as_ptr()) as *const u8), (1261 as i32), ((b"Invalid params for validating rt camnoc clock rate\0".as_ptr()) as *const u8));
 };
        return;
    }
    __loc_cam_debug = cam_debug_get_settings();
    if (((debug_disable_rt_clk_bw_limit) != 0) || (((!(__loc_cam_debug).is_null()) && ((((*(__loc_cam_debug)).cpas_settings).camnoc_bw) != 0)))) {
        return;
    }
    if ((cesta_idx) == (((1 as i32)).wrapping_neg())) {
        rt_hlos_clk_rate = (rt_clk_rates).sw_client;
    } else {
        rt_hlos_clk_rate = (*(cpas_core)).applied_hlos_rt_camnoc_axi_rate;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if ((((cesta_idx) != (((1 as i32)).wrapping_neg()))) && (((cesta_idx) == (i)))) {
                { let __old = total_hw_client_rate; let __nv = __old.wrapping_add(((*((((&raw mut (rt_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset((i) as isize))).high); total_hw_client_rate = __nv; __nv };
            } else {
                { let __old = total_hw_client_rate; let __nv = __old.wrapping_add(((*((((&raw mut ((*(cpas_core)).applied_camnoc_axi_rate).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset((i) as isize))).high); total_hw_client_rate = __nv; __nv };
            }
        }
    }
    if ((((rt_hlos_clk_rate).wrapping_add(total_hw_client_rate))) > ((((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset(((*(soc_info)).highest_clk_level) as isize))) as *mut i32)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize))) as u64))) {
        { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpas_util_validate_rt_camnoc_clk_rate\0".as_ptr()) as *const u8), (1288 as i32), ((b"Requested clk rate[SW HW Total]: [%lld %lld %lld] exceeds max supported value: %d\0".as_ptr()) as *const u8), rt_hlos_clk_rate, total_hw_client_rate, ((rt_hlos_clk_rate).wrapping_add(total_hw_client_rate)), (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset(((*(soc_info)).highest_clk_level) as isize))) as *mut i32)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize)));
 };
    }
}

// source line 1292
unsafe extern "C" fn cam_cpas_util_set_camnoc_axi_drv_clk_rate(mut soc_info: *mut cam_hw_soc_info, mut soc_private: *mut cam_cpas_private_soc, mut cpas_core: *mut cam_cpas, mut cesta_drv_idx: i32) -> i32 {
    let mut tree_node: *mut cam_cpas_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_tree_node);
    let mut req_drv_high_camnoc_bw: u64 = (0 as u64);
    let mut intermediate_drv_high_result: u64 = (0 as u64);
    let mut req_drv_low_camnoc_bw: u64 = (0 as u64);
    let mut intermediate_drv_low_result: u64 = (0 as u64);
    let mut drv_high_clk_rate: i64 = (0 as i64);
    let mut drv_low_clk_rate: i64 = (0 as i64);
    let mut rt_clk_rates: cam_soc_util_clk_rates = { let mut __init: cam_soc_util_clk_rates = core::mem::zeroed();
__init.sw_client = (0 as u64);
__init };
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (!((*(soc_private)).enable_cam_clk_drv)) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_set_camnoc_axi_drv_clk_rate\0".as_ptr()) as *const u8), (1303 as i32), ((b"Clk DRV not enabled, can't set clk rates through cesta APIs\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((63 as i32)))) { break '__kf_loop_1; }
            tree_node = (*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize));
            if (((!(!(tree_node).is_null()))) || ((!((*(tree_node)).camnoc_max_needed)))) {
                continue '__kf_loop_1;
            }
            if ((req_drv_high_camnoc_bw) < (((((((*((*(tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).high).camnoc).wrapping_mul((((*(tree_node)).bus_width_factor) as u64))))) {
                req_drv_high_camnoc_bw = ((((((*((*(tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).high).camnoc).wrapping_mul((((*(tree_node)).bus_width_factor) as u64)));
            }
            if ((req_drv_low_camnoc_bw) < (((((((*((*(tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).low).camnoc).wrapping_mul((((*(tree_node)).bus_width_factor) as u64))))) {
                req_drv_low_camnoc_bw = ((((((*((*(tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).low).camnoc).wrapping_mul((((*(tree_node)).bus_width_factor) as u64)));
            }
        }
    }
    intermediate_drv_high_result = ((req_drv_high_camnoc_bw).wrapping_mul((((*(soc_private)).camnoc_axi_clk_bw_margin) as u64)));
    intermediate_drv_low_result = ((req_drv_low_camnoc_bw).wrapping_mul((((*(soc_private)).camnoc_axi_clk_bw_margin) as u64)));
    { let mut __base: u32 = (((100 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = intermediate_drv_high_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
intermediate_drv_high_result = { let __a: u64 = intermediate_drv_high_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    { let mut __base: u32 = (((100 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = intermediate_drv_low_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
intermediate_drv_low_result = { let __a: u64 = intermediate_drv_low_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    { let __old = req_drv_high_camnoc_bw; let __nv = __old.wrapping_add(intermediate_drv_high_result); req_drv_high_camnoc_bw = __nv; __nv };
    { let __old = req_drv_low_camnoc_bw; let __nv = __old.wrapping_add(intermediate_drv_low_result); req_drv_low_camnoc_bw = __nv; __nv };
    { let __old = req_drv_high_camnoc_bw; let __nv = __old.wrapping_add(req_drv_low_camnoc_bw); req_drv_high_camnoc_bw = __nv; __nv };
    intermediate_drv_high_result = req_drv_high_camnoc_bw;
    intermediate_drv_low_result = req_drv_low_camnoc_bw;
    { let mut __base: u32 = (*(soc_private)).camnoc_bus_width;
let mut __rem: u32 = (({ let __a: u64 = intermediate_drv_high_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
intermediate_drv_high_result = { let __a: u64 = intermediate_drv_high_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    { let mut __base: u32 = (*(soc_private)).camnoc_bus_width;
let mut __rem: u32 = (({ let __a: u64 = intermediate_drv_low_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
intermediate_drv_low_result = { let __a: u64 = intermediate_drv_low_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    drv_high_clk_rate = ((intermediate_drv_high_result) as i64);
    drv_low_clk_rate = ((intermediate_drv_low_result) as i64);
    if ((*(cpas_core)).streamon_clients) != 0 {
        let mut hw_client_idx: i32 = cam_cpas_util_camnoc_drv_idx_to_cesta_hw_client_idx(cesta_drv_idx);
        if ((hw_client_idx) == (((1 as i32)).wrapping_neg())) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_set_camnoc_axi_drv_clk_rate\0".as_ptr()) as *const u8), (1360 as i32), ((b"Invalid hw client idx %d, cesta_drv_idx %d\0".as_ptr()) as *const u8), hw_client_idx, cesta_drv_idx);
 };
            return rc;
        }
        if (debug_drv) != 0 {
            { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_util_set_camnoc_axi_drv_clk_rate\0".as_ptr()) as *const u8), (1368 as i32), ((b"Setting camnoc axi cesta clk rate[BW Clk] : High [%llu %lld] Low [%llu %lld] cesta/hw_client_idx:[%d][%d]\0".as_ptr()) as *const u8), req_drv_high_camnoc_bw, drv_high_clk_rate, req_drv_low_camnoc_bw, drv_low_clk_rate, cesta_drv_idx, hw_client_idx);
 };
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_util_set_camnoc_axi_drv_clk_rate\0".as_ptr()) as *const u8), (1373 as i32), ((b"Setting camnoc axi cesta clk rate[BW Clk] : High [%llu %lld] Low [%llu %lld] cesta/hw_client_idx:[%d][%d]\0".as_ptr()) as *const u8), req_drv_high_camnoc_bw, drv_high_clk_rate, req_drv_low_camnoc_bw, drv_low_clk_rate, cesta_drv_idx, hw_client_idx);
 };
}
 };
        }
        ((*((((&raw mut (rt_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset((hw_client_idx) as isize))).high = ((drv_high_clk_rate) as u64);
        cam_cpas_util_validate_rt_camnoc_clk_rate(cpas_core, soc_info, rt_clk_rates, hw_client_idx);
        rc = cam_soc_util_set_src_clk_rate(soc_info, hw_client_idx, ((drv_high_clk_rate) as u64), ((drv_low_clk_rate) as u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_set_camnoc_axi_drv_clk_rate\0".as_ptr()) as *const u8), (1385 as i32), ((b"Failed in setting camnoc cesta clk rates[high low]:[%ld %ld] client_idx:%d rc:%d\0".as_ptr()) as *const u8), drv_high_clk_rate, drv_low_clk_rate, hw_client_idx, rc);
 };
            return rc;
        }
        ((*((((&raw mut ((*(cpas_core)).applied_camnoc_axi_rate).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset((hw_client_idx) as isize))).high = ((drv_high_clk_rate) as u64);
        ((*((((&raw mut ((*(cpas_core)).applied_camnoc_axi_rate).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset((hw_client_idx) as isize))).low = ((drv_low_clk_rate) as u64);
        if (debug_drv) != 0 {
            { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_util_set_camnoc_axi_drv_clk_rate\0".as_ptr()) as *const u8), (1396 as i32), ((b"Triggering channel switch for cesta client %d\0".as_ptr()) as *const u8), hw_client_idx);
 };
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_util_set_camnoc_axi_drv_clk_rate\0".as_ptr()) as *const u8), (1399 as i32), ((b"Triggering channel switch for cesta client %d\0".as_ptr()) as *const u8), hw_client_idx);
 };
}
 };
        }
        rc = cam_soc_util_cesta_channel_switch(((hw_client_idx) as u32), ((b"cpas_update\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_set_camnoc_axi_drv_clk_rate\0".as_ptr()) as *const u8), (1404 as i32), ((b"Failed to apply power states for cesta client:%d rc:%d\0".as_ptr()) as *const u8), hw_client_idx, rc);
 };
            return rc;
        }
    }
    return rc;
}

// source line 1412
unsafe extern "C" fn cam_cpas_util_set_max_camnoc_axi_clk_rate(mut cpas_core: *mut cam_cpas, mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut highest_level: i32 = (0 as i32);
    let mut applied_rate: i64 = (0 as i64);
    let mut __loc_cam_debug: *const camera_debug_settings = (core::ptr::null_mut::<core::ffi::c_void>() as *const camera_debug_settings);
    let mut soc_private: *mut cam_cpas_private_soc = (((*(soc_info)).soc_private) as *mut cam_cpas_private_soc);
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_util_set_max_camnoc_axi_clk_rate\0".as_ptr()) as *const u8), (1422 as i32), ((b"Finding max of hlos axi floor lvl: %d and hlos axi lvl: %d\0".as_ptr()) as *const u8), (*(cpas_core)).hlos_axi_floor_lvl, (*(cpas_core)).hlos_axi_bw_calc_lvl);
 };
}
 };
    highest_level = (({ let mut __UNIQUE_ID_x__979: u32 = (*(cpas_core)).hlos_axi_floor_lvl;
let mut __UNIQUE_ID_y__980: u32 = (*(cpas_core)).hlos_axi_bw_calc_lvl;
{
    {
    }
}
(if ((__UNIQUE_ID_x__979) > (__UNIQUE_ID_y__980)) { __UNIQUE_ID_x__979 } else { __UNIQUE_ID_y__980 }) }) as i32);
    rc = cam_soc_util_get_valid_clk_rate(soc_info, ((highest_level) as u32), (((&raw mut (applied_rate))) as *mut i64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_set_max_camnoc_axi_clk_rate\0".as_ptr()) as *const u8), (1428 as i32), ((b"Failed in getting valid clk rate to apply rc: %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    __loc_cam_debug = cam_debug_get_settings();
    if ((!(__loc_cam_debug).is_null()) && ((((*(__loc_cam_debug)).cpas_settings).camnoc_bw) != 0)) {
        let mut intermediate_hlos_result: u64 = (0 as u64);
        intermediate_hlos_result = ((*(__loc_cam_debug)).cpas_settings).camnoc_bw;
        { let mut __base: u32 = (*(soc_private)).camnoc_bus_width;
let mut __rem: u32 = (({ let __a: u64 = intermediate_hlos_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
intermediate_hlos_result = { let __a: u64 = intermediate_hlos_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
        applied_rate = ((intermediate_hlos_result) as i64);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_util_set_max_camnoc_axi_clk_rate\0".as_ptr()) as *const u8), (1442 as i32), ((b"Highest valid lvl: %d, applying corresponding rate %lld\0".as_ptr()) as *const u8), highest_level, applied_rate);
 };
}
 };
    rc = cam_soc_util_set_src_clk_rate(soc_info, ((1 as i32)).wrapping_neg(), ((applied_rate) as u64), (0 as u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_set_max_camnoc_axi_clk_rate\0".as_ptr()) as *const u8), (1448 as i32), ((b"Failed in setting camnoc axi clk applied rate:[%lld] rc:%d\0".as_ptr()) as *const u8), applied_rate, rc);
 };
        return rc;
    }
    ((*(cpas_core)).applied_camnoc_axi_rate).sw_client = ((applied_rate) as u64);
    return rc;
}

// source line 1457
unsafe extern "C" fn cam_cpas_util_set_camnoc_axi_hlos_clk_rate(mut soc_info: *mut cam_hw_soc_info, mut soc_private: *mut cam_cpas_private_soc, mut cpas_core: *mut cam_cpas) -> i32 {
    let mut tree_node: *mut cam_cpas_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_tree_node);
    let mut req_hlos_camnoc_bw: u64 = (0 as u64);
    let mut req_rt_hlos_camnoc_bw: u64 = (0 as u64);
    let mut intermediate_hlos_result: u64 = (0 as u64);
    let mut intermediate_rt_hlos_result: u64 = (0 as u64);
    let mut hlos_clk_rate: i64 = (0 as i64);
    let mut rt_hlos_clk_rate: i64 = (0 as i64);
    let mut rt_clk_rates: cam_soc_util_clk_rates = { let mut __init: cam_soc_util_clk_rates = core::mem::zeroed();
__init.sw_client = (0 as u64);
__init };
    let mut clk_lvl: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut __loc_cam_debug: *const camera_debug_settings = (core::ptr::null_mut::<core::ffi::c_void>() as *const camera_debug_settings);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((63 as i32)))) { break '__kf_loop_1; }
            tree_node = (*((((&raw mut (*(soc_private)).tree_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize));
            if (((!(!(tree_node).is_null()))) || ((!((*(tree_node)).camnoc_max_needed)))) {
                continue '__kf_loop_1;
            }
            if ((req_hlos_camnoc_bw) < (((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(tree_node)).bw_info).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64)).wrapping_mul((((*(tree_node)).bus_width_factor) as u64))))) {
                req_hlos_camnoc_bw = ((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(tree_node)).bw_info).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64)).wrapping_mul((((*(tree_node)).bus_width_factor) as u64)));
            }
            if ((((((*(tree_node)).is_rt_node) as i32)) != 0) && (((req_rt_hlos_camnoc_bw) < (((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(tree_node)).bw_info).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64)).wrapping_mul((((*(tree_node)).bus_width_factor) as u64))))))) {
                req_rt_hlos_camnoc_bw = ((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(tree_node)).bw_info).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64)).wrapping_mul((((*(tree_node)).bus_width_factor) as u64)));
            }
        }
    }
    intermediate_hlos_result = ((req_hlos_camnoc_bw).wrapping_mul((((*(soc_private)).camnoc_axi_clk_bw_margin) as u64)));
    { let mut __base: u32 = (((100 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = intermediate_hlos_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
intermediate_hlos_result = { let __a: u64 = intermediate_hlos_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    { let __old = req_hlos_camnoc_bw; let __nv = __old.wrapping_add(intermediate_hlos_result); req_hlos_camnoc_bw = __nv; __nv };
    intermediate_rt_hlos_result = ((req_rt_hlos_camnoc_bw).wrapping_mul((((*(soc_private)).camnoc_axi_clk_bw_margin) as u64)));
    { let mut __base: u32 = (((100 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = intermediate_rt_hlos_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
intermediate_rt_hlos_result = { let __a: u64 = intermediate_rt_hlos_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    { let __old = req_rt_hlos_camnoc_bw; let __nv = __old.wrapping_add(intermediate_rt_hlos_result); req_rt_hlos_camnoc_bw = __nv; __nv };
    if ((((*(cpas_core)).streamon_clients) != 0) && (((req_hlos_camnoc_bw) == ((0 as u64))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_util_set_camnoc_axi_hlos_clk_rate\0".as_ptr()) as *const u8), (1502 as i32), ((b"Set min vote if streamon_clients is non-zero : streamon_clients=%d\0".as_ptr()) as *const u8), (*(cpas_core)).streamon_clients);
 };
}
 };
        req_hlos_camnoc_bw = (((1024 as i32)) as u64);
    }
    if ((((req_hlos_camnoc_bw) > ((0 as u64)))) && (((req_hlos_camnoc_bw) < ((*(soc_private)).camnoc_axi_min_ib_bw)))) {
        req_hlos_camnoc_bw = (*(soc_private)).camnoc_axi_min_ib_bw;
    }
    __loc_cam_debug = cam_debug_get_settings();
    if ((!(__loc_cam_debug).is_null()) && ((((*(__loc_cam_debug)).cpas_settings).camnoc_bw) != 0)) {
        if ((((*(__loc_cam_debug)).cpas_settings).camnoc_bw) < ((((*(soc_private)).camnoc_bus_width) as u64))) {
            req_hlos_camnoc_bw = (((*(soc_private)).camnoc_bus_width) as u64);
        } else {
            req_hlos_camnoc_bw = ((*(__loc_cam_debug)).cpas_settings).camnoc_bw;
        }
        { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_util_set_camnoc_axi_hlos_clk_rate\0".as_ptr()) as *const u8), (1517 as i32), ((b"Overriding camnoc bw: %llu\0".as_ptr()) as *const u8), req_hlos_camnoc_bw);
 };
    }
    intermediate_hlos_result = req_hlos_camnoc_bw;
    { let mut __base: u32 = (*(soc_private)).camnoc_bus_width;
let mut __rem: u32 = (({ let __a: u64 = intermediate_hlos_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
intermediate_hlos_result = { let __a: u64 = intermediate_hlos_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    hlos_clk_rate = ((intermediate_hlos_result) as i64);
    intermediate_rt_hlos_result = req_rt_hlos_camnoc_bw;
    { let mut __base: u32 = (*(soc_private)).camnoc_bus_width;
let mut __rem: u32 = (({ let __a: u64 = intermediate_rt_hlos_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
intermediate_rt_hlos_result = { let __a: u64 = intermediate_rt_hlos_result; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    rt_hlos_clk_rate = ((intermediate_rt_hlos_result) as i64);
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_util_set_camnoc_axi_hlos_clk_rate\0".as_ptr()) as *const u8), (1529 as i32), ((b"Setting camnoc axi HLOS clk rate[BW Clk RT_only_Clk] : [%llu %lld %lld]\0".as_ptr()) as *const u8), req_hlos_camnoc_bw, hlos_clk_rate, rt_hlos_clk_rate);
 };
}
 };
    (rt_clk_rates).sw_client = ((rt_hlos_clk_rate) as u64);
    cam_cpas_util_validate_rt_camnoc_clk_rate(cpas_core, soc_info, rt_clk_rates, ((1 as i32)).wrapping_neg());
    rc = cam_soc_util_get_clk_level(soc_info, hlos_clk_rate, (*(soc_info)).src_clk_idx, (((&raw mut (clk_lvl))) as *mut i32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_set_camnoc_axi_hlos_clk_rate\0".as_ptr()) as *const u8), (1538 as i32), ((b"failed to get clk lvl: %d, src clk idx: %d, hlos clk rate %lld\0".as_ptr()) as *const u8), rc, (*(soc_info)).src_clk_idx, hlos_clk_rate);
 };
        return rc;
    }
    (*(cpas_core)).hlos_axi_bw_calc_lvl = ((clk_lvl) as u32);
    if ((*(cpas_core)).streamon_clients) != 0 {
        if cam_vmrm_proxy_clk_rgl_voting_enable() {
            rc = cam_vmrm_set_clk_rate_level((*(soc_info)).hw_id, ((1 as i32)).wrapping_neg(), (*(cpas_core)).hlos_axi_floor_lvl, (0 as u32), ((0 as i32)) != 0, ((hlos_clk_rate) as u64));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_set_camnoc_axi_hlos_clk_rate\0".as_ptr()) as *const u8), (1558 as i32), ((b"Failed in setting camnoc axi clk applied rate:[%lld] rc:%d\0".as_ptr()) as *const u8), hlos_clk_rate, rc);
 };
                return rc;
            }
            ((*(cpas_core)).applied_camnoc_axi_rate).sw_client = ((hlos_clk_rate) as u64);
        } else {
            rc = cam_cpas_util_set_max_camnoc_axi_clk_rate(cpas_core, soc_info);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_set_camnoc_axi_hlos_clk_rate\0".as_ptr()) as *const u8), (1571 as i32), ((b"Failed in setting camnoc axi clk [BW Clk]:[%llu %lld] rc:%d\0".as_ptr()) as *const u8), req_hlos_camnoc_bw, hlos_clk_rate, rc);
 };
                return rc;
            }
        }
        (*(cpas_core)).applied_hlos_rt_camnoc_axi_rate = ((rt_hlos_clk_rate) as u64);
    }
    return rc;
}

// source line 1582
unsafe extern "C" fn cam_cpas_util_set_camnoc_axi_clk_rate(mut cpas_hw: *mut cam_hw_info, mut cesta_drv_idx: i32) -> i32 {
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
        cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
        soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
        rc = (0 as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_util_set_camnoc_axi_clk_rate\0".as_ptr()) as *const u8), (1591 as i32), ((b"control_camnoc_axi_clk=%d\0".as_ptr()) as *const u8), (((*(soc_private)).control_camnoc_axi_clk) as i32));
 };
}
 };
        if ((cesta_drv_idx) == ((0 as i32))) {
            rc = cam_cpas_util_set_camnoc_axi_hlos_clk_rate(soc_info, soc_private, cpas_core);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_set_camnoc_axi_clk_rate\0".as_ptr()) as *const u8), (1598 as i32), ((b"Failed in setting hlos clk rate rc: %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_end;
            }
        } else {
            rc = cam_cpas_util_set_camnoc_axi_drv_clk_rate(soc_info, soc_private, cpas_core, cesta_drv_idx);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_set_camnoc_axi_clk_rate\0".as_ptr()) as *const u8), (1607 as i32), ((b"Failed in setting drv clk rate drv_idx:%d rc: %d\0".as_ptr()) as *const u8), cesta_drv_idx, rc);
 };
                break '__lbl_end;
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 1616
unsafe extern "C" fn cam_cpas_util_translate_client_paths(mut axi_vote: *mut cam_axi_vote) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut path_data_type: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if (!(!(axi_vote).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(axi_vote)).num_paths))) { break '__kf_loop_1; }
            path_data_type = (((&raw mut ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type)) as *mut u32);
            if (((*(path_data_type))) >= ((((256 as i32)) as u32))) {
                (*(path_data_type)) = (((((32 as i32)) as u32)).wrapping_add({ let __a: u32 = (*(path_data_type)); let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }));
            } else {
                { let __lp = (path_data_type) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; *__lp = __nv; __nv };
            }
            if (((*(path_data_type))) >= ((((42 as i32)) as u32))) {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_translate_client_paths\0".as_ptr()) as *const u8), (1636 as i32), ((b"index Invalid: %d\0".as_ptr()) as *const u8), (*(path_data_type)));
 };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 1644
unsafe extern "C" fn cam_cpas_axi_util_find_consolidate_path(mut cpas_client: *mut cam_cpas_client, mut axi_path: *mut cam_cpas_axi_per_path_bw_vote, mut path_found: *mut bool) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut cons_entry_found: bool = false;
    let mut transac_type: u32 = 0 as u32;
    let mut path_data_type: u32 = 0 as u32;
    let mut sum_tree_node: *mut cam_cpas_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_tree_node);
    let mut cons_axi_path: *mut cam_cpas_axi_consolidate_per_path_bw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_axi_consolidate_per_path_bw_vote);
    let mut con_axi_vote: *mut cam_axi_consolidate_vote = (((&raw mut (*(cpas_client)).cons_axi_vote)) as *mut cam_axi_consolidate_vote);
    path_data_type = (*(axi_path)).path_data_type;
    transac_type = (*(axi_path)).transac_type;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((42 as i32)))) { break '__kf_loop_1; }
            sum_tree_node = (*((((((((&raw mut (*(cpas_client)).tree_node)) as *mut [*mut cam_cpas_tree_node; 2])).wrapping_offset((i) as isize))) as *mut *mut cam_cpas_tree_node)).wrapping_offset((transac_type) as isize));
            if (!(!(sum_tree_node).is_null())) {
                continue '__kf_loop_1;
            }
            if (*((((&raw mut (*(sum_tree_node)).constituent_paths)) as *mut bool)).wrapping_offset((path_data_type) as isize)) {
                (*(path_found)) = ((1 as i32)) != 0;
                cons_entry_found = ((0 as i32)) != 0;
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(con_axi_vote)).num_paths))) { break '__kf_loop_2; }
                        if ((((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((j) as isize))).path_data_type) == (((i) as u32)))) && (((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((j) as isize))).transac_type) == (transac_type)))) {
                            cons_axi_path = (((((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((j) as isize))) as *mut cam_cpas_axi_consolidate_per_path_bw_vote);
                            cons_entry_found = ((1 as i32)) != 0;
                            if (((*(axi_path)).vote_level) == ((((1 as i32)) as u32))) {
                                { let __lp = ((&raw mut (((*(cons_axi_path)).drv_vote).high).camnoc)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(axi_path)).camnoc_bw); *__lp = __nv; __nv };
                                { let __lp = ((&raw mut (((*(cons_axi_path)).drv_vote).high).ab)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(axi_path)).mnoc_ab_bw); *__lp = __nv; __nv };
                                { let __lp = ((&raw mut (((*(cons_axi_path)).drv_vote).high).ib)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(axi_path)).mnoc_ib_bw); *__lp = __nv; __nv };
                            } else {
                                { let __lp = ((&raw mut (((*(cons_axi_path)).drv_vote).low).camnoc)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(axi_path)).camnoc_bw); *__lp = __nv; __nv };
                                { let __lp = ((&raw mut (((*(cons_axi_path)).drv_vote).low).ab)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(axi_path)).mnoc_ab_bw); *__lp = __nv; __nv };
                                { let __lp = ((&raw mut (((*(cons_axi_path)).drv_vote).low).ib)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(axi_path)).mnoc_ib_bw); *__lp = __nv; __nv };
                            }
                            break '__kf_loop_2;
                        }
                    }
                }
                if (!(cons_entry_found)) {
                    cons_axi_path = (((((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset(((*(con_axi_vote)).num_paths) as isize))) as *mut cam_cpas_axi_consolidate_per_path_bw_vote);
                    (*(cons_axi_path)).path_data_type = ((i) as u32);
                    (*(cons_axi_path)).transac_type = transac_type;
                    if (((*(axi_path)).vote_level) == ((((1 as i32)) as u32))) {
                        (((*(cons_axi_path)).drv_vote).high).camnoc = (*(axi_path)).camnoc_bw;
                        (((*(cons_axi_path)).drv_vote).high).ab = (*(axi_path)).mnoc_ab_bw;
                        (((*(cons_axi_path)).drv_vote).high).ib = (*(axi_path)).mnoc_ib_bw;
                    } else {
                        (((*(cons_axi_path)).drv_vote).low).camnoc = (*(axi_path)).camnoc_bw;
                        (((*(cons_axi_path)).drv_vote).low).ab = (*(axi_path)).mnoc_ab_bw;
                        (((*(cons_axi_path)).drv_vote).low).ib = (*(axi_path)).mnoc_ib_bw;
                    }
                    { let __lp = ((&raw mut (*(con_axi_vote)).num_paths)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
                break '__kf_loop_1;
            }
        }
    }
}

// source line 1718
unsafe extern "C" fn cam_cpas_axi_consolidate_path_votes(mut cpas_client: *mut cam_cpas_client, mut axi_vote: *mut cam_axi_vote) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut path_found: bool = ((0 as i32)) != 0;
    let mut transac_type: u32 = 0 as u32;
    let mut path_data_type: u32 = 0 as u32;
    let mut curr_tree_node: *mut cam_cpas_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_tree_node);
    let mut cons_axi_path: *mut cam_cpas_axi_consolidate_per_path_bw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_axi_consolidate_per_path_bw_vote);
    let mut con_axi_vote: *mut cam_axi_consolidate_vote = (((&raw mut (*(cpas_client)).cons_axi_vote)) as *mut cam_axi_consolidate_vote);
    memset(((con_axi_vote) as *mut core::ffi::c_void), (0 as i32), (848u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(axi_vote)).num_paths))) { break '__kf_loop_1; }
            path_found = ((0 as i32)) != 0;
            path_data_type = ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type;
            transac_type = ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type;
            if ((((path_data_type) >= ((((42 as i32)) as u32)))) || (((transac_type) >= ((((2 as i32)) as u32))))) {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_axi_consolidate_path_votes\0".as_ptr()) as *const u8), (1739 as i32), ((b"Invalid path or transac type: %d %d\0".as_ptr()) as *const u8), path_data_type, transac_type);
 };
                return ((22 as i32)).wrapping_neg();
            }
            cons_axi_path = (((((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset(((*(con_axi_vote)).num_paths) as isize))) as *mut cam_cpas_axi_consolidate_per_path_bw_vote);
            curr_tree_node = (*((((((((&raw mut (*(cpas_client)).tree_node)) as *mut [*mut cam_cpas_tree_node; 2])).wrapping_offset((path_data_type) as isize))) as *mut *mut cam_cpas_tree_node)).wrapping_offset((transac_type) as isize));
            if !(curr_tree_node).is_null() {
                (*(cons_axi_path)).transac_type = ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type;
                (*(cons_axi_path)).path_data_type = ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type;
                if ((((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).vote_level) == ((((1 as i32)) as u32))) {
                    (((*(cons_axi_path)).drv_vote).high).camnoc = ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw;
                    (((*(cons_axi_path)).drv_vote).high).ab = ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw;
                    (((*(cons_axi_path)).drv_vote).high).ib = ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw;
                } else {
                    (((*(cons_axi_path)).drv_vote).low).camnoc = ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw;
                    (((*(cons_axi_path)).drv_vote).low).ab = ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw;
                    (((*(cons_axi_path)).drv_vote).low).ib = ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw;
                }
                { let __lp = ((&raw mut (*(con_axi_vote)).num_paths)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                continue '__kf_loop_1;
            }
            cam_cpas_axi_util_find_consolidate_path(cpas_client, (((((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))) as *mut cam_cpas_axi_per_path_bw_vote), (((&raw mut (path_found))) as *mut bool));
            if (!(path_found)) {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_axi_consolidate_path_votes\0".as_ptr()) as *const u8), (1770 as i32), ((b"Client [%s][%d] i=%d num_paths=%d Consolidated path not found for path=%d, transac=%d\0".as_ptr()) as *const u8), (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8), ((*(cpas_client)).data).cell_index, i, (*(axi_vote)).num_paths, path_data_type, transac_type);
 };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return rc;
}

// source line 1778
unsafe extern "C" fn cam_cpas_update_axi_vote_bw(mut cpas_hw: *mut cam_hw_info, mut cpas_tree_node: *mut cam_cpas_tree_node, mut ddr_drv_idx: i32, mut cesta_drv_idx: i32, mut mnoc_axi_port_updated: *mut bool, mut camnoc_axi_port_updated: *mut bool) -> i32 {
    let mut axi_port_idx: i32 = ((1 as i32)).wrapping_neg();
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut soc_private: *mut cam_cpas_private_soc = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    if (((debug_bypass_drivers) & ((((16 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_cpas_update_axi_vote_bw\0".as_ptr()) as *const u8), (1791 as i32), ((b"Bypass update axi vote bw\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    axi_port_idx = (*((*(cpas_tree_node)).axi_port_idx_arr).wrapping_offset((ddr_drv_idx) as isize));
    if ((((axi_port_idx) < ((0 as i32)))) || (((axi_port_idx) >= ((6 as i32))))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_update_axi_vote_bw\0".as_ptr()) as *const u8), (1799 as i32), ((b"Invalid axi_port_idx: %d drv_idx: %d\0".as_ptr()) as *const u8), axi_port_idx, ddr_drv_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((axi_port_idx) as isize))).curr_bw)) as *mut cam_cpas_axi_bw_info)) as *mut core::ffi::c_void), (((((((*(cpas_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info)) as *const core::ffi::c_void), (56u64));
    if ((ddr_drv_idx) > ((0 as i32))) {
        { let __lp = ((&raw mut (((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((axi_port_idx) as isize))).curr_bw).drv_vote).high).ab)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((axi_port_idx) as isize))).curr_bw).drv_vote).low).ab); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((axi_port_idx) as isize))).curr_bw).drv_vote).high).ib)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((axi_port_idx) as isize))).curr_bw).drv_vote).low).ib); *__lp = __nv; __nv };
    }
    (*(mnoc_axi_port_updated).wrapping_offset((axi_port_idx) as isize)) = ((1 as i32)) != 0;
    if (*(soc_private)).control_camnoc_axi_clk {
        return (0 as i32);
    }
    if ((cesta_drv_idx) > ((0 as i32))) {
        core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset(((*((*(cpas_tree_node)).axi_port_idx_arr).wrapping_offset(((0 as i32)) as isize))) as isize))).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *mut u64, ((((((*((*(cpas_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).high).camnoc).wrapping_add(((((*((*(cpas_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).low).camnoc)));
    } else {
        core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset(((*((*(cpas_tree_node)).axi_port_idx_arr).wrapping_offset(((0 as i32)) as isize))) as isize))).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *mut u64, core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(cpas_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64));
    }
    (*(camnoc_axi_port_updated).wrapping_offset(((*(cpas_tree_node)).camnoc_axi_port_idx) as isize)) = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 1833
unsafe extern "C" fn cam_cpas_camnoc_set_bw_vote(mut cpas_hw: *mut cam_hw_info, mut camnoc_axi_port_updated: *mut bool) -> i32 {
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut camnoc_axi_port: *mut cam_cpas_axi_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_axi_port);
    let mut camnoc_bw: u64 = 0 as u64;
    if (((*(cpas_core)).num_camnoc_axi_ports) > ((((6 as i32)) as u32))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_camnoc_set_bw_vote\0".as_ptr()) as *const u8), (1848 as i32), ((b"Invalid num_camnoc_axi_ports: %d\0".as_ptr()) as *const u8), (*(cpas_core)).num_camnoc_axi_ports);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cpas_core)).num_camnoc_axi_ports))) { break '__kf_loop_1; }
            if (*(camnoc_axi_port_updated).wrapping_offset((i) as isize)) {
                camnoc_axi_port = (((((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))) as *mut cam_cpas_axi_port);
            } else {
                continue '__kf_loop_1;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_camnoc_set_bw_vote\0".as_ptr()) as *const u8), (1860 as i32), ((b"Port[%s] : camnoc_bw=%lld\0".as_ptr()) as *const u8), (*(camnoc_axi_port)).axi_port_name, core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (*(camnoc_axi_port)).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64));
 };
}
 };
            if (core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (*(camnoc_axi_port)).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64)) != 0 {
                camnoc_bw = core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (*(camnoc_axi_port)).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64);
            } else {
                if ((*(camnoc_axi_port)).additional_bw) != 0 {
                    camnoc_bw = (*(camnoc_axi_port)).additional_bw;
                } else {
                    if ((*(cpas_core)).streamon_clients) != 0 {
                        camnoc_bw = (((1024 as i32)) as u64);
                    } else {
                        camnoc_bw = (0 as u64);
                    }
                }
            }
            core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (*(camnoc_axi_port)).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *mut u64, camnoc_bw);
            rc = cam_cpas_util_vote_hlos_bus_client_bw(((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc), cpas_core, (((&raw mut (*(camnoc_axi_port)).bus_client)) as *mut cam_cpas_bus_client), ((1 as i32)) != 0, (((&raw mut (*(camnoc_axi_port)).curr_bw)) as *mut cam_cpas_axi_bw_info), (((&raw mut (*(camnoc_axi_port)).applied_bw)) as *mut cam_cpas_axi_bw_info));
            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_camnoc_set_bw_vote\0".as_ptr()) as *const u8), (1877 as i32), ((b"camnoc vote camnoc_bw[%llu] rc=%d %s\0".as_ptr()) as *const u8), camnoc_bw, rc, (*(camnoc_axi_port)).axi_port_name);
 };
}
 };
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_camnoc_set_bw_vote\0".as_ptr()) as *const u8), (1881 as i32), ((b"Failed in camnoc vote camnoc_bw[%llu] rc=%d\0".as_ptr()) as *const u8), camnoc_bw, rc);
 };
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 1888
unsafe extern "C" fn cam_cpas_util_apply_client_axi_vote(mut cpas_hw: *mut cam_hw_info, mut cpas_client: *mut cam_cpas_client, mut axi_vote: *mut cam_axi_vote, mut apply_type: u32) -> i32 {
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut con_axi_vote: *mut cam_axi_consolidate_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_consolidate_vote);
    let mut mnoc_axi_port: *mut cam_cpas_axi_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_axi_port);
    let mut curr_tree_node: *mut cam_cpas_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_tree_node);
    let mut par_tree_node: *mut cam_cpas_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_tree_node);
    let mut transac_type: u32 = 0 as u32;
    let mut path_data_type: u32 = 0 as u32;
    let mut mnoc_axi_port_updated: [bool; 6] = core::mem::zeroed::<[bool; 6]>();
    let mut camnoc_axi_port_updated: [bool; 6] = core::mem::zeroed::<[bool; 6]>();
    let mut curr_mnoc_old: cam_cpas_axi_bw_info = core::mem::zeroed::<cam_cpas_axi_bw_info>();
    let mut par_mnoc_old: cam_cpas_axi_bw_info = core::mem::zeroed::<cam_cpas_axi_bw_info>();
    let mut curr_camnoc_old: cam_cpas_axi_bw_info = core::mem::zeroed::<cam_cpas_axi_bw_info>();
    let mut par_camnoc_old: cam_cpas_axi_bw_info = core::mem::zeroed::<cam_cpas_axi_bw_info>();
    let mut curr_port_bw: cam_cpas_axi_bw_info = core::mem::zeroed::<cam_cpas_axi_bw_info>();
    let mut applied_port_bw: cam_cpas_axi_bw_info = core::mem::zeroed::<cam_cpas_axi_bw_info>();
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ddr_drv_idx: i32 = 0 as i32;
    let mut merge_type_factor: i32 = 0 as i32;
    let mut apply_smart_qos: bool = false;
    let mut rt_bw_updated: bool = false;
    let mut camnoc_unchanged: bool = false;
    let mut cesta_drv_idx: i32 = 0 as i32;
    let mut first_ddr_drv_idx: i32 = 0 as i32;
    let mut first_cesta_drv_idx: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
                soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
                con_axi_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_consolidate_vote);
                mnoc_axi_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_axi_port);
                curr_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_tree_node);
                par_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_tree_node);
                mnoc_axi_port_updated = { let mut __init: [bool; 6] = core::mem::zeroed();
__init[0] = ((0 as i32)) != 0;
__init };
                camnoc_axi_port_updated = { let mut __init: [bool; 6] = core::mem::zeroed();
__init[0] = ((0 as i32)) != 0;
__init };
                curr_mnoc_old = { let mut __init: cam_cpas_axi_bw_info = core::mem::zeroed();
__init.vote_type = (0 as u32);
__init };
                par_mnoc_old = { let mut __init: cam_cpas_axi_bw_info = core::mem::zeroed();
__init.vote_type = (0 as u32);
__init };
                curr_camnoc_old = { let mut __init: cam_cpas_axi_bw_info = core::mem::zeroed();
__init.vote_type = (0 as u32);
__init };
                par_camnoc_old = { let mut __init: cam_cpas_axi_bw_info = core::mem::zeroed();
__init.vote_type = (0 as u32);
__init };
                curr_port_bw = { let mut __init: cam_cpas_axi_bw_info = core::mem::zeroed();
__init.vote_type = (0 as u32);
__init };
                applied_port_bw = { let mut __init: cam_cpas_axi_bw_info = core::mem::zeroed();
__init.vote_type = (0 as u32);
__init };
                rc = (0 as i32);
                i = (0 as i32);
                merge_type_factor = (1 as i32);
                apply_smart_qos = ((0 as i32)) != 0;
                rt_bw_updated = ((0 as i32)) != 0;
                cesta_drv_idx = (0 as i32);
                first_ddr_drv_idx = ((1 as i32)).wrapping_neg();
                first_cesta_drv_idx = ((1 as i32)).wrapping_neg();
                mutex_lock((((&raw mut (*(cpas_core)).tree_lock)) as *mut mutex));
                if (!((*(cpas_client)).tree_node_valid)) {
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_1; }
                            if ((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client).common_data).is_drv_port {
                                continue '__kf_loop_1;
                            }
                            if (((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ab_bw) != 0 {
                                { let __lp = ((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).additional_bw)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1024 as i32)) as u64)); *__lp = __nv; __nv };
                            } else {
                                { let __lp = ((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).additional_bw)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub((((1024 as i32)) as u64)); *__lp = __nv; __nv };
                            }
                            (*((((&raw mut (mnoc_axi_port_updated))) as *mut bool)).wrapping_offset((i) as isize)) = ((1 as i32)) != 0;
                        }
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(cpas_core)).num_camnoc_axi_ports))) { break '__kf_loop_2; }
                            if (((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).camnoc_bw) != 0 {
                                { let __lp = ((&raw mut ((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).additional_bw)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((1024 as i32)) as u64)); *__lp = __nv; __nv };
                            } else {
                                { let __lp = ((&raw mut ((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).additional_bw)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub((((1024 as i32)) as u64)); *__lp = __nv; __nv };
                            }
                            (*((((&raw mut (camnoc_axi_port_updated))) as *mut bool)).wrapping_offset((i) as isize)) = ((1 as i32)) != 0;
                        }
                    }
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                rc = cam_cpas_axi_consolidate_path_votes(cpas_client, axi_vote);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (1956 as i32), ((b"Failed in bw consolidation, Client [%s][%d]\0".as_ptr()) as *const u8), (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8), ((*(cpas_client)).data).cell_index);
 };
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                con_axi_vote = (((&raw mut (*(cpas_client)).cons_axi_vote)) as *mut cam_axi_consolidate_vote);
                cam_cpas_dump_cons_axi_vote_info(((cpas_client) as *const cam_cpas_client), ((b"Consolidated Vote\0".as_ptr()) as *const u8), con_axi_vote);
                cam_cpas_dump_full_tree_state(cpas_hw, ((b"BeforeClientVoteUpdate\0".as_ptr()) as *const u8));
                i = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((((i) as u32)) < ((*(con_axi_vote)).num_paths)))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                camnoc_unchanged = ((0 as i32)) != 0;
                path_data_type = ((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).path_data_type;
                transac_type = ((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).transac_type;
                curr_tree_node = (*((((((((&raw mut (*(cpas_client)).tree_node)) as *mut [*mut cam_cpas_tree_node; 2])).wrapping_offset((path_data_type) as isize))) as *mut *mut cam_cpas_tree_node)).wrapping_offset((transac_type) as isize));
                ddr_drv_idx = (*(curr_tree_node)).drv_voting_idx;
                cesta_drv_idx = (*(curr_tree_node)).drv_voting_idx;
                if (((!((*(soc_private)).enable_cam_ddr_drv))) || (((((*(cpas_core)).force_hlos_drv) as i32)) != 0)) {
                    ddr_drv_idx = (0 as i32);
                    cesta_drv_idx = (0 as i32);
                } else {
                    if (((!((*(soc_private)).enable_cam_clk_drv))) || (((((*(cpas_core)).force_cesta_sw_client) as i32)) != 0)) {
                        cesta_drv_idx = (0 as i32);
                    }
                }
                if ((((((((ddr_drv_idx) < ((0 as i32)))) || (((ddr_drv_idx) > ((3 as i32)))))) || (((cesta_drv_idx) < ((0 as i32)))))) || (((cesta_drv_idx) > ((3 as i32))))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (1984 as i32), ((b"Invalid drv idx : ddr_drv_idx=%d, cesta_drv_idx=%d\0".as_ptr()) as *const u8), ddr_drv_idx, cesta_drv_idx);
 };
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                if ((i) == ((0 as i32))) {
                    first_ddr_drv_idx = ddr_drv_idx;
                    first_cesta_drv_idx = cesta_drv_idx;
                } else {
                    if ((((first_ddr_drv_idx) != (ddr_drv_idx))) || (((first_cesta_drv_idx) != (cesta_drv_idx)))) {
                        { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (1998 as i32), ((b"DRV indices different : DDR: %d, %d, CESTA %d %d\0".as_ptr()) as *const u8), first_ddr_drv_idx, ddr_drv_idx, first_cesta_drv_idx, cesta_drv_idx);
 };
                    }
                }
                memcpy((((((&raw mut (curr_camnoc_old))) as *mut cam_cpas_axi_bw_info)) as *mut core::ffi::c_void), (((((((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info)) as *const core::ffi::c_void), (56u64));
                memcpy((((((&raw mut (curr_mnoc_old))) as *mut cam_cpas_axi_bw_info)) as *mut core::ffi::c_void), (((((((*(curr_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info)) as *const core::ffi::c_void), (56u64));
                cam_cpas_dump_tree_vote_info(cpas_hw, ((curr_tree_node) as *const cam_cpas_tree_node), ((b"Level0 before update\0".as_ptr()) as *const u8), ddr_drv_idx, cesta_drv_idx);
                if ((cesta_drv_idx) > ((0 as i32))) {
                    if ((((((apply_type) != ((((2 as i32)) as u32)))) && (((((((*((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).high).camnoc) == (((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).high).camnoc))))) && (((((((*((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).low).camnoc) == (((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).low).camnoc)))) {
                        camnoc_unchanged = ((1 as i32)) != 0;
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    ((((*((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).high).camnoc = ((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).high).camnoc;
                    ((((*((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).low).camnoc = ((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).low).camnoc;
                } else {
                    if ((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64)) == (((((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).high).camnoc).wrapping_add(((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).low).camnoc)))) {
                        camnoc_unchanged = ((1 as i32)) != 0;
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *mut u64, ((((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).high).camnoc).wrapping_add(((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).low).camnoc)));
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: update_l0_mnoc
            2 => {
                if ((cesta_drv_idx) > ((0 as i32))) {
                    if ((((((((((((apply_type) != ((((2 as i32)) as u32)))) && ((((camnoc_unchanged) as i32)) != 0))) && (((((((*((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).high).ab) == (((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).high).ab))))) && (((((((*((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).low).ab) == (((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).low).ab))))) && (((((((*((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).high).ib) == (((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).high).ib))))) && (((((((*((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).low).ib) == (((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).low).ib)))) {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                    ((((*((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).high).ab = ((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).high).ab;
                    ((((*((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).low).ab = ((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).low).ab;
                    ((((*((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).high).ib = ((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).high).ib;
                    ((((*((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).low).ib = ((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).low).ib;
                } else {
                    if (((((((camnoc_unchanged) as i32)) != 0) && (((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64)) == (((((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).high).ab).wrapping_add(((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).low).ab))))))) && (((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64)) == (((((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).high).ib).wrapping_add(((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).low).ib)))))) {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                    core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *mut u64, ((((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).high).ab).wrapping_add(((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).low).ab)));
                    core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *mut u64, ((((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).high).ib).wrapping_add(((((*((((&raw mut (*(con_axi_vote)).axi_path)) as *mut cam_cpas_axi_consolidate_per_path_bw_vote)).wrapping_offset((i) as isize))).drv_vote).low).ib)));
                }
                cam_cpas_dump_tree_vote_info(cpas_hw, ((curr_tree_node) as *const cam_cpas_tree_node), ((b"Level0 after update\0".as_ptr()) as *const u8), ddr_drv_idx, cesta_drv_idx);
                '__kf_loop_3: while !((*(curr_tree_node)).parent_node).is_null() {
                    par_tree_node = (*(curr_tree_node)).parent_node;
                    memcpy((((((&raw mut (par_camnoc_old))) as *mut cam_cpas_axi_bw_info)) as *mut core::ffi::c_void), (((((((*(par_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info)) as *const core::ffi::c_void), (56u64));
                    memcpy((((((&raw mut (par_mnoc_old))) as *mut cam_cpas_axi_bw_info)) as *mut core::ffi::c_void), (((((((*(par_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info)) as *const core::ffi::c_void), (56u64));
                    cam_cpas_dump_tree_vote_info(cpas_hw, ((par_tree_node) as *const cam_cpas_tree_node), ((b"Parent before update\0".as_ptr()) as *const u8), ddr_drv_idx, cesta_drv_idx);
                    if (((*(par_tree_node)).merge_type) == ((0 as u32))) {
                        merge_type_factor = (1 as i32);
                    } else {
                        if (((*(par_tree_node)).merge_type) == ((((1 as i32)) as u32))) {
                            merge_type_factor = (2 as i32);
                        } else {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2096 as i32), ((b"Invalid Merge type\0".as_ptr()) as *const u8));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            __kforge_lbl = 6; continue '__kforge_sm;
                        }
                    }
                    if ((cesta_drv_idx) > ((0 as i32))) {
                        { let __lp = ((&raw mut ((((*((*(par_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).high).camnoc)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub({ let __a: u64 = (((curr_camnoc_old).drv_vote).high).camnoc; let __b: u64 = ((merge_type_factor) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((((*((*(par_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).low).camnoc)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub({ let __a: u64 = (((curr_camnoc_old).drv_vote).low).camnoc; let __b: u64 = ((merge_type_factor) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((((*((*(par_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).high).camnoc)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add({ let __a: u64 = ((((*((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).high).camnoc; let __b: u64 = ((merge_type_factor) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((((*((*(par_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).low).camnoc)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add({ let __a: u64 = ((((*((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))).drv_vote).low).camnoc; let __b: u64 = ((merge_type_factor) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }); *__lp = __nv; __nv };
                    } else {
                        { let __up = ((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(par_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *mut u64; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_sub({ let __a: u64 = core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (curr_camnoc_old))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64); let __b: u64 = ((merge_type_factor) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }); core::ptr::write_unaligned(__up, __nv); __nv };
                        { let __up = ((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(par_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *mut u64; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_add({ let __a: u64 = core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(curr_tree_node)).bw_info).wrapping_offset((cesta_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).camnoc)) as *const u64); let __b: u64 = ((merge_type_factor) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }); core::ptr::write_unaligned(__up, __nv); __nv };
                    }
                    if ((ddr_drv_idx) > ((0 as i32))) {
                        { let __lp = ((&raw mut ((((*((*(par_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))).drv_vote).high).ab)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub((((curr_mnoc_old).drv_vote).high).ab); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((((*((*(par_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))).drv_vote).high).ib)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub((((curr_mnoc_old).drv_vote).high).ib); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((((*((*(par_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))).drv_vote).low).ab)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub((((curr_mnoc_old).drv_vote).low).ab); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((((*((*(par_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))).drv_vote).low).ib)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub((((curr_mnoc_old).drv_vote).low).ib); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((((*((*(par_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))).drv_vote).high).ab)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((*(curr_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))).drv_vote).high).ab); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((((*((*(par_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))).drv_vote).high).ib)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((*(curr_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))).drv_vote).high).ib); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((((*((*(par_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))).drv_vote).low).ab)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((*(curr_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))).drv_vote).low).ab); *__lp = __nv; __nv };
                        { let __lp = ((&raw mut ((((*((*(par_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))).drv_vote).low).ib)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((*((*(curr_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))).drv_vote).low).ib); *__lp = __nv; __nv };
                    } else {
                        { let __up = ((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(par_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *mut u64; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_sub(core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (curr_mnoc_old))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64)); core::ptr::write_unaligned(__up, __nv); __nv };
                        { let __up = ((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(par_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *mut u64; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_sub(core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (curr_mnoc_old))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64)); core::ptr::write_unaligned(__up, __nv); __nv };
                        { let __up = ((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(par_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *mut u64; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_add(core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(curr_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64)); core::ptr::write_unaligned(__up, __nv); __nv };
                        { let __up = ((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(par_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *mut u64; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_add(core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((((*(curr_tree_node)).bw_info).wrapping_offset((ddr_drv_idx) as isize))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64)); core::ptr::write_unaligned(__up, __nv); __nv };
                    }
                    cam_cpas_dump_tree_vote_info(cpas_hw, ((par_tree_node) as *const cam_cpas_tree_node), ((b"Parent after update\0".as_ptr()) as *const u8), ddr_drv_idx, cesta_drv_idx);
                    if (!(!((*(par_tree_node)).parent_node).is_null())) {
                        rc = cam_cpas_update_axi_vote_bw(cpas_hw, par_tree_node, ddr_drv_idx, cesta_drv_idx, (((&raw mut (mnoc_axi_port_updated))) as *mut bool), (((&raw mut (camnoc_axi_port_updated))) as *mut bool));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2168 as i32), ((b"Update Vote failed\0".as_ptr()) as *const u8));
 };
                            __kforge_lbl = 6; continue '__kforge_sm;
                        }
                    }
                    curr_tree_node = par_tree_node;
                    memcpy((((((&raw mut (curr_camnoc_old))) as *mut cam_cpas_axi_bw_info)) as *mut core::ffi::c_void), (((((&raw mut (par_camnoc_old))) as *mut cam_cpas_axi_bw_info)) as *const core::ffi::c_void), (56u64));
                    memcpy((((((&raw mut (curr_mnoc_old))) as *mut cam_cpas_axi_bw_info)) as *mut core::ffi::c_void), (((((&raw mut (par_mnoc_old))) as *mut cam_cpas_axi_bw_info)) as *const core::ffi::c_void), (56u64));
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                cam_cpas_dump_full_tree_state(cpas_hw, ((b"AfterClientVoteUpdate\0".as_ptr()) as *const u8));
                if (!(!(par_tree_node).is_null())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2183 as i32), ((b"No change in BW for all paths\0".as_ptr()) as *const u8));
 };
}
 };
                    rc = (0 as i32);
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                if (*(soc_private)).enable_smart_qos {
                    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2190 as i32), ((b"Start QoS update for client[%s][%d]\0".as_ptr()) as *const u8), (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8), ((*(cpas_client)).data).cell_index);
 };
}
 };
                    {
                        i = (0 as i32);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_4; }
                            if ((((((*((((&raw mut (mnoc_axi_port_updated))) as *mut bool)).wrapping_offset((i) as isize))) as i32)) != 0) && ((((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).is_rt) as i32)) != 0)) {
                                rt_bw_updated = ((1 as i32)) != 0;
                                break '__kf_loop_4;
                            }
                        }
                    }
                    if rt_bw_updated {
                        apply_smart_qos = cam_cpas_calculate_smart_qos(cpas_hw);
                        if (((((apply_smart_qos) as i32)) != 0) && ((((cam_cpas_is_new_rt_bw_lower(((cpas_hw) as *const cam_hw_info))) as i32)) != 0)) {
                            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2206 as i32), ((b"Apply Smart QoS first\0".as_ptr()) as *const u8));
 };
}
 };
                            rc = cam_cpas_apply_smart_qos(cpas_hw);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2210 as i32), ((b"Failed in Smart QoS rc=%d\0".as_ptr()) as *const u8), rc);
 };
                                __kforge_lbl = 6; continue '__kforge_sm;
                            }
                            apply_smart_qos = ((0 as i32)) != 0;
                        }
                    }
                }
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: vote_start_clients
            5 => {
                {
                    i = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_5; }
                        if (*((((&raw mut (mnoc_axi_port_updated))) as *mut bool)).wrapping_offset((i) as isize)) {
                            mnoc_axi_port = (((((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))) as *mut cam_cpas_axi_port);
                        } else {
                            continue '__kf_loop_5;
                        }
                        memcpy((((((&raw mut (curr_port_bw))) as *mut cam_cpas_axi_bw_info)) as *mut core::ffi::c_void), (((((&raw mut (*(mnoc_axi_port)).curr_bw)) as *mut cam_cpas_axi_bw_info)) as *const core::ffi::c_void), (56u64));
                        if (((*(mnoc_axi_port)).bus_client).common_data).is_drv_port {
                            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2236 as i32), ((b"Port[%s] :DRV high [%lld %lld] low [%lld %lld] streamon_clients=%d\0".as_ptr()) as *const u8), (*(mnoc_axi_port)).axi_port_name, ((((*(mnoc_axi_port)).curr_bw).drv_vote).high).ab, ((((*(mnoc_axi_port)).curr_bw).drv_vote).high).ib, ((((*(mnoc_axi_port)).curr_bw).drv_vote).low).ab, ((((*(mnoc_axi_port)).curr_bw).drv_vote).low).ib, (*(cpas_core)).streamon_clients);
 };
}
 };
                            if (!((*(mnoc_axi_port)).ib_bw_voting_needed)) {
                                (((curr_port_bw).drv_vote).high).ib = (0 as u64);
                                (((curr_port_bw).drv_vote).low).ib = (0 as u64);
                            }
                            rc = cam_cpas_util_vote_drv_bus_client_bw(soc_private, cpas_core, (((&raw mut (*(mnoc_axi_port)).bus_client)) as *mut cam_cpas_bus_client), (((&raw mut (curr_port_bw))) as *mut cam_cpas_axi_bw_info), (((&raw mut (applied_port_bw))) as *mut cam_cpas_axi_bw_info));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2249 as i32), ((b"Failed in mnoc vote for %s rc=%d\0".as_ptr()) as *const u8), (*(mnoc_axi_port)).axi_port_name, rc);
 };
                                __kforge_lbl = 6; continue '__kforge_sm;
                            }
                            if ((((apply_type) == ((((1 as i32)) as u32)))) && ((!((*(mnoc_axi_port)).is_drv_started)))) {
                                rc = cam_cpas_start_drv_for_dev((*(mnoc_axi_port)).cam_rsc_dev);
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2259 as i32), ((b"Port[%s] failed in DRV start rc:%d\0".as_ptr()) as *const u8), (*(mnoc_axi_port)).axi_port_name, rc);
 };
                                    __kforge_lbl = 6; continue '__kforge_sm;
                                }
                                if (debug_drv) != 0 {
                                    { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2266 as i32), ((b"Started rsc dev %s mnoc port:%s\0".as_ptr()) as *const u8), dev_name((*(mnoc_axi_port)).cam_rsc_dev), (*(mnoc_axi_port)).axi_port_name);
 };
                                }
                                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2270 as i32), ((b"Started rsc dev %s mnoc port:%s\0".as_ptr()) as *const u8), dev_name((*(mnoc_axi_port)).cam_rsc_dev), (*(mnoc_axi_port)).axi_port_name);
 };
}
 };
                                (*(mnoc_axi_port)).is_drv_started = ((1 as i32)) != 0;
                            } else {
                                if ((((((((((((apply_type) == ((((2 as i32)) as u32)))) && (((((*(mnoc_axi_port)).is_drv_started) as i32)) != 0))) && ((((((applied_port_bw).drv_vote).high).ab) == ((0 as u64)))))) && ((((((applied_port_bw).drv_vote).high).ib) == ((0 as u64)))))) && ((((((applied_port_bw).drv_vote).low).ab) == ((0 as u64)))))) && ((((((applied_port_bw).drv_vote).low).ib) == ((0 as u64))))) {
                                    rc = cam_cpas_stop_drv_for_dev((*(mnoc_axi_port)).cam_rsc_dev);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2281 as i32), ((b"Port[%s] failed in DRV stop rc:%d\0".as_ptr()) as *const u8), (*(mnoc_axi_port)).axi_port_name, rc);
 };
                                        __kforge_lbl = 6; continue '__kforge_sm;
                                    }
                                    if (debug_drv) != 0 {
                                        { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2288 as i32), ((b"Stopped rsc dev %s mnoc port:%s\0".as_ptr()) as *const u8), dev_name((*(mnoc_axi_port)).cam_rsc_dev), (*(mnoc_axi_port)).axi_port_name);
 };
                                    }
                                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2292 as i32), ((b"Stopped rsc dev %s mnoc port:%s\0".as_ptr()) as *const u8), dev_name((*(mnoc_axi_port)).cam_rsc_dev), (*(mnoc_axi_port)).axi_port_name);
 };
}
 };
                                    (*(mnoc_axi_port)).is_drv_started = ((0 as i32)) != 0;
                                } else {
                                    if (*(mnoc_axi_port)).is_drv_started {
                                        rc = cam_cpas_drv_channel_switch_for_dev((*(mnoc_axi_port)).cam_rsc_dev);
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2301 as i32), ((b"Port[%s] failed in channel switch rc:%d\0".as_ptr()) as *const u8), (*(mnoc_axi_port)).axi_port_name, rc);
 };
                                            __kforge_lbl = 6; continue '__kforge_sm;
                                        }
                                        if (debug_drv) != 0 {
                                            { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2309 as i32), ((b"Channel switch for rsc dev %s mnoc port:%s\0".as_ptr()) as *const u8), dev_name((*(mnoc_axi_port)).cam_rsc_dev), (*(mnoc_axi_port)).axi_port_name);
 };
                                        }
                                        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2314 as i32), ((b"Channel switch for rsc dev %s mnoc port:%s\0".as_ptr()) as *const u8), dev_name((*(mnoc_axi_port)).cam_rsc_dev), (*(mnoc_axi_port)).axi_port_name);
 };
}
 };
                                    }
                                }
                            }
                        } else {
                            { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2323 as i32), ((b"Port[%s] :HLOS ab=%lld ib=%lld additional=%lld, streamon_clients=%d\0".as_ptr()) as *const u8), (*(mnoc_axi_port)).axi_port_name, core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (*(mnoc_axi_port)).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (*(mnoc_axi_port)).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64), (*(mnoc_axi_port)).additional_bw, (*(cpas_core)).streamon_clients);
 };
}
 };
                            if (!((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (*(mnoc_axi_port)).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64)) != 0)) {
                                if ((*(mnoc_axi_port)).additional_bw) != 0 {
                                    core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (curr_port_bw))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *mut u64, (*(mnoc_axi_port)).additional_bw);
                                } else {
                                    if ((*(cpas_core)).streamon_clients) != 0 {
                                        core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (curr_port_bw))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *mut u64, (((1024 as i32)) as u64));
                                    } else {
                                        core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (curr_port_bw))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *mut u64, (0 as u64));
                                    }
                                }
                            }
                            if (!((*(mnoc_axi_port)).ib_bw_voting_needed)) {
                                core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (curr_port_bw))) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *mut u64, (0 as u64));
                            }
                            rc = cam_cpas_util_vote_hlos_bus_client_bw(soc_private, cpas_core, (((&raw mut (*(mnoc_axi_port)).bus_client)) as *mut cam_cpas_bus_client), ((0 as i32)) != 0, (((&raw mut (curr_port_bw))) as *mut cam_cpas_axi_bw_info), (((&raw mut (applied_port_bw))) as *mut cam_cpas_axi_bw_info));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2341 as i32), ((b"Failed in mnoc vote for %s rc=%d\0".as_ptr()) as *const u8), (*(mnoc_axi_port)).axi_port_name, rc);
 };
                                __kforge_lbl = 6; continue '__kforge_sm;
                            }
                        }
                        memcpy((((((&raw mut (*(mnoc_axi_port)).applied_bw)) as *mut cam_cpas_axi_bw_info)) as *mut core::ffi::c_void), (((((&raw mut (applied_port_bw))) as *mut cam_cpas_axi_bw_info)) as *const core::ffi::c_void), (56u64));
                    }
                }
                if (*(soc_private)).control_camnoc_axi_clk {
                    rc = cam_cpas_util_set_camnoc_axi_clk_rate(cpas_hw, cesta_drv_idx);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2353 as i32), ((b"Failed in setting axi clk rate rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 6; continue '__kforge_sm;
                    }
                } else {
                    rc = cam_cpas_camnoc_set_bw_vote(cpas_hw, (((&raw mut (camnoc_axi_port_updated))) as *mut bool));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2359 as i32), ((b"Failed in setting camnoc bw vote rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 6; continue '__kforge_sm;
                    }
                }
                if ((((((*(soc_private)).enable_smart_qos) as i32)) != 0) && ((((apply_smart_qos) as i32)) != 0)) {
                    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2365 as i32), ((b"Apply Smart QoS after bw votes\0".as_ptr()) as *const u8));
 };
}
 };
                    rc = cam_cpas_apply_smart_qos(cpas_hw);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_apply_client_axi_vote\0".as_ptr()) as *const u8), (2369 as i32), ((b"Failed in Smart QoS rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 6; continue '__kforge_sm;
                    }
                }
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: unlock_tree
            6 => {
                mutex_unlock((((&raw mut (*(cpas_core)).tree_lock)) as *mut mutex));
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 2379
unsafe extern "C" fn cam_cpas_util_apply_default_axi_vote(mut cpas_hw: *mut cam_hw_info, mut enable: bool) -> i32 {
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut axi_port: *mut cam_cpas_axi_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_axi_port);
    let mut mnoc_ab_bw: u64 = 0 as u64;
    let mut mnoc_ib_bw: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_unlock_tree: {
        cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
        axi_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_axi_port);
        mnoc_ab_bw = (0 as u64);
        mnoc_ib_bw = (0 as u64);
        rc = (0 as i32);
        i = (0 as i32);
        mutex_lock((((&raw mut (*(cpas_core)).tree_lock)) as *mut mutex));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_1; }
                if (((!(((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client).common_data).is_drv_port))) && ((((!((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64)) != 0))) || ((!((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64)) != 0)))))) {
                    axi_port = (((((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))) as *mut cam_cpas_axi_port);
                } else {
                    continue '__kf_loop_1;
                }
                if enable {
                    mnoc_ib_bw = (((1024 as i32)) as u64);
                } else {
                    mnoc_ib_bw = (0 as u64);
                }
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_util_apply_default_axi_vote\0".as_ptr()) as *const u8), (2402 as i32), ((b"Port=[%s] :ab[%llu] ib[%llu]\0".as_ptr()) as *const u8), (*(axi_port)).axi_port_name, mnoc_ab_bw, mnoc_ib_bw);
 };
}
 };
                core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (*(axi_port)).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *mut u64, mnoc_ab_bw);
                core::ptr::write_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (*(axi_port)).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *mut u64, mnoc_ib_bw);
                rc = cam_cpas_util_vote_hlos_bus_client_bw(((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc), cpas_core, (((&raw mut (*(axi_port)).bus_client)) as *mut cam_cpas_bus_client), ((0 as i32)) != 0, (((&raw mut (*(axi_port)).curr_bw)) as *mut cam_cpas_axi_bw_info), (((&raw mut (*(axi_port)).applied_bw)) as *mut cam_cpas_axi_bw_info));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_apply_default_axi_vote\0".as_ptr()) as *const u8), (2410 as i32), ((b"Failed in mnoc vote ab[%llu] ib[%llu] rc=%d\0".as_ptr()) as *const u8), mnoc_ab_bw, mnoc_ib_bw, rc);
 };
                    break '__lbl_unlock_tree;
                }
            }
        }
    } // label: unlock_tree
    mutex_unlock((((&raw mut (*(cpas_core)).tree_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2420
unsafe extern "C" fn cam_cpas_hw_update_axi_vote(mut cpas_hw: *mut cam_hw_info, mut client_handle: u32, mut client_axi_vote: *mut cam_axi_vote) -> i32 {
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut cpas_client: *mut cam_cpas_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_client);
    let mut axi_vote: *mut cam_axi_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
    let mut client_indx: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_unlock_client: {
        cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
        cpas_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_client);
        axi_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
        client_indx = client_handle;
        rc = (0 as i32);
        if (!(!(client_axi_vote).is_null())) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_update_axi_vote\0".as_ptr()) as *const u8), (2431 as i32), ((b"Invalid arg, client_handle=%d\0".as_ptr()) as *const u8), client_handle);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32))))))) {
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
        mutex_lock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
        axi_vote = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof(((client_axi_vote) as *const core::ffi::c_void), (608u64), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof(((client_axi_vote) as *const core::ffi::c_void), (608u64), (3264 as u32));
}
_res } }) as *mut cam_axi_vote);
        if (!(!(axi_vote).is_null())) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_update_axi_vote\0".as_ptr()) as *const u8), (2444 as i32), ((b"Out of memory\0".as_ptr()) as *const u8));
 };
            mutex_unlock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
            mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
            return ((12 as i32)).wrapping_neg();
        }
        cam_cpas_dump_axi_vote_info((((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize))) as *const cam_cpas_client), ((b"Incoming Vote\0".as_ptr()) as *const u8), axi_vote);
        cpas_client = (*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize));
        if (!(((((((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32)))))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).registered) as i32)) != 0))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).started) as i32)) != 0)))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_update_axi_vote\0".as_ptr()) as *const u8), (2458 as i32), ((b"client=[%d][%s][%d] has not started\0".as_ptr()) as *const u8), client_indx, (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8), ((*(cpas_client)).data).cell_index);
 };
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_unlock_client;
        }
        rc = cam_cpas_util_translate_client_paths(axi_vote);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_update_axi_vote\0".as_ptr()) as *const u8), (2466 as i32), ((b"Unable to translate per path votes rc: %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_unlock_client;
        }
        cam_cpas_dump_axi_vote_info((((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize))) as *const cam_cpas_client), ((b"Translated Vote\0".as_ptr()) as *const u8), axi_vote);
        rc = cam_cpas_util_apply_client_axi_vote(cpas_hw, (*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)), axi_vote, (((3 as i32)) as u32));
        cam_cpas_update_monitor_array(cpas_hw, ((b"CPAS AXI post-update\0".as_ptr()) as *const u8), ((client_indx) as i32));
    } // label: unlock_client
    cam_free_clear(((((axi_vote) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    axi_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_axi_vote);
    mutex_unlock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2487
unsafe extern "C" fn cam_cpas_hw_update_axi_floor_lvl(mut cpas_hw: *mut cam_hw_info, mut client_handle: u32, mut floor_lvl: u32, mut locked: bool) -> i32 {
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut client_indx: u32 = 0 as u32;
    let mut cpas_client: *mut cam_cpas_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_client);
    let mut required_level: u32 = 0 as u32;
    let mut highest_level: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
        client_indx = client_handle;
        cpas_client = (*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize));
        required_level = floor_lvl;
        rc = (0 as i32);
        if (!(locked)) {
            mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
            mutex_lock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
        }
        if (((*(cpas_client)).axi_level) == (required_level)) {
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_update_axi_floor_lvl\0".as_ptr()) as *const u8), (2507 as i32), ((b"CPAS client: %s curr lvl: %d required lvl: %d\0".as_ptr()) as *const u8), (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8), (*(cpas_client)).axi_level, required_level);
 };
}
 };
        (*(cpas_client)).axi_level = required_level;
        highest_level = required_level;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cpas_core)).num_clients))) { break '__kf_loop_1; }
                if ((!((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((i) as isize))).is_null()) && (((highest_level) < ((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((i) as isize)))).axi_level)))) {
                    highest_level = (*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((i) as isize)))).axi_level;
                }
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_update_axi_floor_lvl\0".as_ptr()) as *const u8), (2518 as i32), ((b"Required highest_level[%d]\0".as_ptr()) as *const u8), highest_level);
 };
}
 };
        (*(cpas_core)).hlos_axi_floor_lvl = highest_level;
        rc = cam_cpas_util_set_max_camnoc_axi_clk_rate(cpas_core, (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_update_axi_floor_lvl\0".as_ptr()) as *const u8), (2525 as i32), ((b"Failed in scaling clock rate level %d for AXI\0".as_ptr()) as *const u8), highest_level);
 };
        }
    } // label: end
    if (!(locked)) {
        mutex_unlock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
        mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    }
    return rc;
    0 as i32
}

// source line 2536
unsafe extern "C" fn cam_cpas_util_get_ahb_level(mut cpas_hw: *mut cam_hw_info, mut dev: *mut device, mut freq: u64, mut req_level: *mut u32) -> i32 {
    let mut soc_private: *mut cam_cpas_private_soc = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    let mut opp: *mut dev_pm_opp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_pm_opp);
    let mut corner: u32 = 0 as u32;
    let mut level: u32 = (((2 as i32)) as u32);
    let mut corner_freq: u64 = freq;
    let mut i: i32 = 0 as i32;
    if (((!(!(dev).is_null()))) || ((!(!(req_level).is_null())))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_get_ahb_level\0".as_ptr()) as *const u8), (2548 as i32), ((b"Invalid params %pK, %pK\0".as_ptr()) as *const u8), dev, req_level);
 };
        return ((22 as i32)).wrapping_neg();
    }
    opp = dev_pm_opp_find_freq_ceil(dev, (((&raw mut (corner_freq))) as *mut u64));
    if __kforge_is_err(((opp) as *const core::ffi::c_void)) {
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_util_get_ahb_level\0".as_ptr()) as *const u8), (2555 as i32), ((b"OPP Ceil not available for freq :%ld, %pK\0".as_ptr()) as *const u8), corner_freq, opp);
 };
}
 };
        (*(req_level)) = (((8 as i32)) as u32);
        return (0 as i32);
    }
    corner = ((dev_pm_opp_get_voltage(opp)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_private)).num_vdd_ahb_mapping))) { break '__kf_loop_1; }
            if ((corner) == (((*((((&raw mut (*(soc_private)).vdd_ahb)) as *mut cam_cpas_vdd_ahb_mapping)).wrapping_offset((i) as isize))).vdd_corner)) {
                level = ((*((((&raw mut (*(soc_private)).vdd_ahb)) as *mut cam_cpas_vdd_ahb_mapping)).wrapping_offset((i) as isize))).ahb_level;
            }
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_util_get_ahb_level\0".as_ptr()) as *const u8), (2568 as i32), ((b"From OPP table : freq=[%ld][%ld], corner=%d, level=%d\0".as_ptr()) as *const u8), freq, corner_freq, corner, level);
 };
}
 };
    (*(req_level)) = level;
    return (0 as i32);
}

// source line 2575
unsafe extern "C" fn cam_cpas_util_apply_client_ahb_vote(mut cpas_hw: *mut cam_hw_info, mut cpas_client: *mut cam_cpas_client, mut ahb_vote: *mut cam_ahb_vote, mut applied_level: *mut u32) -> i32 {
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut ahb_bus_client: *mut cam_cpas_bus_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_bus_client);
    let mut required_level: u32 = 0 as u32;
    let mut highest_level: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock_bus_client: {
        cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
        ahb_bus_client = (((&raw mut (*(cpas_core)).ahb_bus_client)) as *mut cam_cpas_bus_client);
        rc = (0 as i32);
        if (!((*(ahb_bus_client)).valid)) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_apply_client_ahb_vote\0".as_ptr()) as *const u8), (2586 as i32), ((b"AHB Bus client not valid\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(ahb_vote)).r#type) == ((((1 as i32)) as u32))) {
            rc = cam_cpas_util_get_ahb_level(cpas_hw, ((*(cpas_client)).data).dev, ((*(ahb_vote)).vote).freq, (((&raw mut (required_level))) as *mut u32));
            if (rc) != 0 {
                return rc;
            }
        } else {
            required_level = ((*(ahb_vote)).vote).level;
        }
        if (((*(cpas_client)).ahb_level) == (required_level)) {
            return (0 as i32);
        }
        mutex_lock((((&raw mut (*(ahb_bus_client)).lock)) as *mut mutex));
        (*(cpas_client)).ahb_level = required_level;
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_util_apply_client_ahb_vote\0".as_ptr()) as *const u8), (2607 as i32), ((b"Client[%s] required level[%d], curr_level[%d]\0".as_ptr()) as *const u8), ((*(ahb_bus_client)).common_data).name, required_level, (*(ahb_bus_client)).curr_vote_level);
 };
}
 };
        if ((required_level) == ((*(ahb_bus_client)).curr_vote_level)) {
            break '__lbl_unlock_bus_client;
        }
        highest_level = required_level;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cpas_core)).num_clients))) { break '__kf_loop_1; }
                if ((!((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((i) as isize))).is_null()) && (((highest_level) < ((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((i) as isize)))).ahb_level)))) {
                    highest_level = (*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((i) as isize)))).ahb_level;
                }
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_util_apply_client_ahb_vote\0".as_ptr()) as *const u8), (2619 as i32), ((b"Required highest_level[%d]\0".as_ptr()) as *const u8), highest_level);
 };
}
 };
        if (!((*(cpas_core)).ahb_bus_scaling_disable)) {
            rc = cam_cpas_util_vote_bus_client_level(ahb_bus_client, highest_level);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_apply_client_ahb_vote\0".as_ptr()) as *const u8), (2626 as i32), ((b"Failed in ahb vote, level=%d, rc=%d\0".as_ptr()) as *const u8), highest_level, rc);
 };
                break '__lbl_unlock_bus_client;
            }
        }
        if ((*(cpas_core)).streamon_clients) != 0 {
            rc = cam_soc_util_set_clk_rate_level((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)).wrapping_neg(), highest_level, (0 as u32), ((1 as i32)) != 0);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_apply_client_ahb_vote\0".as_ptr()) as *const u8), (2637 as i32), ((b"Failed in scaling clock rate level %d for AHB\0".as_ptr()) as *const u8), highest_level);
 };
                break '__lbl_unlock_bus_client;
            }
        }
        if !(applied_level).is_null() {
            (*(applied_level)) = highest_level;
        }
    } // label: unlock_bus_client
    mutex_unlock((((&raw mut (*(ahb_bus_client)).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2650
unsafe extern "C" fn cam_cpas_hw_update_ahb_vote(mut cpas_hw: *mut cam_hw_info, mut client_handle: u32, mut client_ahb_vote: *mut cam_ahb_vote) -> i32 {
    let mut ahb_vote: cam_ahb_vote = core::mem::zeroed::<cam_ahb_vote>();
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut cpas_client: *mut cam_cpas_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_client);
    let mut client_indx: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock_client: {
        cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
        cpas_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_client);
        client_indx = client_handle;
        rc = (0 as i32);
        if (!(!(client_ahb_vote).is_null())) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_update_ahb_vote\0".as_ptr()) as *const u8), (2660 as i32), ((b"Invalid input arg\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        ahb_vote = (*(client_ahb_vote));
        if ((((ahb_vote).vote).level) == ((0 as u32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_update_ahb_vote\0".as_ptr()) as *const u8), (2668 as i32), ((b"0 ahb vote from client %d\0".as_ptr()) as *const u8), client_handle);
 };
}
 };
            (ahb_vote).r#type = (0 as u32);
            ((ahb_vote).vote).level = (((2 as i32)) as u32);
        }
        if (!(((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32))))))) {
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
        mutex_lock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
        cpas_client = (*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize));
        if (!(((((((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32)))))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).registered) as i32)) != 0))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).started) as i32)) != 0)))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_update_ahb_vote\0".as_ptr()) as *const u8), (2683 as i32), ((b"client=[%d][%s][%d] has not started\0".as_ptr()) as *const u8), client_indx, (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8), ((*(cpas_client)).data).cell_index);
 };
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_unlock_client;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_cpas_hw_update_ahb_vote\0".as_ptr()) as *const u8), (2693 as i32), ((b"client=[%d][%s][%d] : type[%d], level[%d], freq[%ld], applied[%d]\0".as_ptr()) as *const u8), client_indx, (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8), ((*(cpas_client)).data).cell_index, (ahb_vote).r#type, ((ahb_vote).vote).level, ((ahb_vote).vote).freq, (*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).ahb_level);
 };
}
 };
        rc = cam_cpas_util_apply_client_ahb_vote(cpas_hw, (*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)), (((&raw mut (ahb_vote))) as *mut cam_ahb_vote), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    } // label: unlock_client
    mutex_unlock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2704
unsafe extern "C" fn cam_cpas_util_create_vote_all_paths(mut cpas_client: *mut cam_cpas_client, mut axi_vote: *mut cam_axi_vote, mut is_start_vote: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut camnoc_bw: u64 = 0 as u64;
    let mut mnoc_ab_bw: u64 = 0 as u64;
    let mut mnoc_ib_bw: u64 = 0 as u64;
    let mut axi_path: *mut cam_cpas_axi_per_path_bw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_axi_per_path_bw_vote);
    if (((!(!(cpas_client).is_null()))) || ((!(!(axi_vote).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    camnoc_bw = ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).camnoc_bw;
    mnoc_ab_bw = ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ab_bw;
    mnoc_ib_bw = ((*((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ib_bw;
    (*(axi_vote)).num_paths = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((42 as i32)))) { break '__kf_loop_2; }
                    if !((*((((((((&raw mut (*(cpas_client)).tree_node)) as *mut [*mut cam_cpas_tree_node; 2])).wrapping_offset((j) as isize))) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize))).is_null() {
                        axi_path = (((((((&raw mut (*(axi_vote)).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((*(axi_vote)).num_paths) as isize))) as *mut cam_cpas_axi_per_path_bw_vote);
                        (*(axi_path)).path_data_type = ((j) as u32);
                        (*(axi_path)).transac_type = ((i) as u32);
                        (*(axi_path)).camnoc_bw = camnoc_bw;
                        (*(axi_path)).mnoc_ab_bw = mnoc_ab_bw;
                        (*(axi_path)).mnoc_ib_bw = mnoc_ib_bw;
                        if (((*((*((((((((&raw mut (*(cpas_client)).tree_node)) as *mut [*mut cam_cpas_tree_node; 2])).wrapping_offset((j) as isize))) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize)))).drv_voting_idx) > ((0 as i32))) {
                            (*(axi_path)).vote_level = (((2 as i32)) as u32);
                        }
                        { let __lp = ((&raw mut (*(axi_vote)).num_paths)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        if is_start_vote {
                            return (0 as i32);
                        }
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2746
unsafe extern "C" fn cam_cpas_hw_start(mut hw_priv: *mut core::ffi::c_void, mut start_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut client_indx: u32 = 0 as u32;
    let mut cmd_hw_start: *mut cam_cpas_hw_cmd_start = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_cmd_start);
    let mut cpas_client: *mut cam_cpas_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_client);
    let mut ahb_vote: *mut cam_ahb_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ahb_vote);
    let mut remove_ahb: cam_ahb_vote = core::mem::zeroed::<cam_ahb_vote>();
    let mut axi_vote: cam_axi_vote = core::mem::zeroed::<cam_axi_vote>();
    let mut applied_level: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut err_val: i32 = 0 as i32;
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut invalid_start: bool = false;
    let mut count: i32 = 0 as i32;
    '__lbl_error: {
        '__lbl_remove_ahb_vote: {
            axi_vote = { let mut __init: cam_axi_vote = core::mem::zeroed();
__init.num_paths = (0 as u32);
__init };
            applied_level = (((2 as i32)) as u32);
            i = (0 as i32);
            err_val = (0 as i32);
            soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
            invalid_start = ((1 as i32)) != 0;
            if (((!(!(hw_priv).is_null()))) || ((!(!(start_args).is_null())))) {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2765 as i32), ((b"Invalid arguments %pK %pK\0".as_ptr()) as *const u8), hw_priv, start_args);
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (((24u64)) != (((arg_size) as u64))) {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2771 as i32), ((b"HW_CAPS size mismatch %zd %d\0".as_ptr()) as *const u8), (24u64), arg_size);
 };
                return ((22 as i32)).wrapping_neg();
            }
            cpas_hw = ((hw_priv) as *mut cam_hw_info);
            cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
            soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
            cmd_hw_start = ((start_args) as *mut cam_cpas_hw_cmd_start);
            client_indx = (*(cmd_hw_start)).client_handle;
            ahb_vote = (*(cmd_hw_start)).ahb_vote;
            if (((!(!(ahb_vote).is_null()))) || ((!(!((*(cmd_hw_start)).axi_vote).is_null())))) {
                return ((22 as i32)).wrapping_neg();
            }
            if ((((*(ahb_vote)).vote).level) == ((0 as u32))) {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2788 as i32), ((b"Invalid vote ahb[%d]\0".as_ptr()) as *const u8), ((*(ahb_vote)).vote).level);
 };
                return ((22 as i32)).wrapping_neg();
            }
            memcpy((((((&raw mut (axi_vote))) as *mut cam_axi_vote)) as *mut core::ffi::c_void), (((*(cmd_hw_start)).axi_vote) as *const core::ffi::c_void), (608u64));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((axi_vote).num_paths))) { break '__kf_loop_1; }
                    if ((((((((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).camnoc_bw) != ((0 as u64)))) || (((((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ab_bw) != ((0 as u64)))))) || (((((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset((i) as isize))).mnoc_ib_bw) != ((0 as u64))))) {
                        invalid_start = ((0 as i32)) != 0;
                        break '__kf_loop_1;
                    }
                }
            }
            if invalid_start {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2803 as i32), ((b"Zero start vote\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (!(((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32))))))) {
                return ((22 as i32)).wrapping_neg();
            }
            mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
            mutex_lock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
            cpas_client = (*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize));
            if (!(((((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32)))))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).registered) as i32)) != 0)))) {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2816 as i32), ((b"client=[%d] is not registered\0".as_ptr()) as *const u8), client_indx);
 };
                rc = ((1 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            if ((((((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32)))))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).registered) as i32)) != 0))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).started) as i32)) != 0)) {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2824 as i32), ((b"client=[%d][%s][%d] is in start state\0".as_ptr()) as *const u8), client_indx, (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8), ((*(cpas_client)).data).cell_index);
 };
                rc = ((1 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2833 as i32), ((b"AHB :client=[%d][%s][%d] type[%d], level[%d], applied[%d]\0".as_ptr()) as *const u8), client_indx, (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8), ((*(cpas_client)).data).cell_index, (*(ahb_vote)).r#type, ((*(ahb_vote)).vote).level, (*(cpas_client)).ahb_level);
 };
}
 };
            rc = cam_cpas_util_apply_client_ahb_vote(cpas_hw, cpas_client, ahb_vote, (((&raw mut (applied_level))) as *mut u32));
            if (rc) != 0 {
                break '__lbl_error;
            }
            cam_cpas_dump_axi_vote_info(((cpas_client) as *const cam_cpas_client), ((b"CPAS Start Vote\0".as_ptr()) as *const u8), (((&raw mut (axi_vote))) as *mut cam_axi_vote));
            if ((((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type) == ((((512 as i32)) as u32))) {
                rc = cam_cpas_util_create_vote_all_paths(cpas_client, (((&raw mut (axi_vote))) as *mut cam_axi_vote), ((1 as i32)) != 0);
            } else {
                rc = cam_cpas_util_translate_client_paths((((&raw mut (axi_vote))) as *mut cam_axi_vote));
            }
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2853 as i32), ((b"Unable to create or translate paths rc: %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_remove_ahb_vote;
            }
            cam_cpas_dump_axi_vote_info(((cpas_client) as *const cam_cpas_client), ((b"CPAS Start Translated Vote\0".as_ptr()) as *const u8), (((&raw mut (axi_vote))) as *mut cam_axi_vote));
            if (((*(cpas_core)).streamon_clients) == ((0 as u32))) {
                if (*(cpas_core)).force_hlos_drv {
                    (*(soc_private)).enable_cam_ddr_drv = ((0 as i32)) != 0;
                    (*(soc_private)).enable_cam_clk_drv = ((0 as i32)) != 0;
                }
                if (*(cpas_core)).force_cesta_sw_client {
                    (*(soc_private)).enable_cam_clk_drv = ((0 as i32)) != 0;
                }
                if (debug_drv) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2871 as i32), ((b"DRV enable[DDR CLK]:[%s %s]\0".as_ptr()) as *const u8), (if ((((*(soc_private)).enable_cam_ddr_drv) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if ((((*(soc_private)).enable_cam_clk_drv) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
                }
                rc = cam_cpas_util_apply_default_axi_vote(cpas_hw, ((1 as i32)) != 0);
                if (rc) != 0 {
                    break '__lbl_remove_ahb_vote;
                }
                atomic_set((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t), (1 as i32));
                count = cam_soc_util_regulators_enabled((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info));
                if ((count) > ((0 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2881 as i32), ((b"Regulators already enabled %d\0".as_ptr()) as *const u8), count);
 };
}
 };
                }
                rc = cam_cpas_soc_enable_resources((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), applied_level);
                if (rc) != 0 {
                    atomic_set((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t), (0 as i32));
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2887 as i32), ((b"enable_resorce failed, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_remove_ahb_vote;
                }
                if (((*(cpas_core)).internal_ops).handle_reset_res_control).is_some() {
                    rc = ((((*(cpas_core)).internal_ops).handle_reset_res_control).unwrap_unchecked())(cpas_hw);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2894 as i32), ((b"failed in reset resource control rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    }
                }
                if (((*(cpas_core)).internal_ops).qchannel_handshake).is_some() {
                    rc = ((((*(cpas_core)).internal_ops).qchannel_handshake).unwrap_unchecked())(cpas_hw, ((1 as i32)) != 0, ((0 as i32)) != 0);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2902 as i32), ((b"failed in qchannel_handshake rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        rc = ((((*(cpas_core)).internal_ops).qchannel_handshake).unwrap_unchecked())(cpas_hw, ((1 as i32)) != 0, ((1 as i32)) != 0);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2910 as i32), ((b"failed in qchannel_handshake, hw blocks may not work rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        }
                    }
                }
                if (((*(cpas_core)).internal_ops).power_on).is_some() {
                    rc = ((((*(cpas_core)).internal_ops).power_on).unwrap_unchecked())(cpas_hw);
                    if (rc) != 0 {
                        atomic_set((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t), (0 as i32));
                        cam_cpas_soc_disable_resources((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)) != 0, ((1 as i32)) != 0);
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2924 as i32), ((b"failed in power_on settings rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_remove_ahb_vote;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2929 as i32), ((b"soc_access_count=%d\n\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t)) as *const atomic_t)));
 };
}
 };
                if (*(soc_private)).enable_smart_qos {
                    cam_cpas_reset_niu_priorities(cpas_hw);
                }
                cam_smmu_reset_cb_page_fault_cnt();
                (*(cpas_hw)).hw_state = (((1 as i32)) as u32);
            }
            rc = cam_cpas_util_apply_client_axi_vote(cpas_hw, cpas_client, (((&raw mut (axi_vote))) as *mut cam_axi_vote), (((1 as i32)) as u32));
            if (rc) != 0 {
                break '__lbl_remove_ahb_vote;
            }
            (*(cpas_client)).started = ((1 as i32)) != 0;
            { let __lp = ((&raw mut (*(cpas_core)).streamon_clients)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((debug_drv) != 0) && ((((*(cpas_core)).streamon_clients) == ((((1 as i32)) as u32))))) {
                cam_cpas_log_vote(cpas_hw, ((0 as i32)) != 0);
                cam_cpas_dump_full_tree_state(cpas_hw, ((b"StartFirstClient\0".as_ptr()) as *const u8));
            }
            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2957 as i32), ((b"client=[%d][%s][%d] streamon_clients=%d\0".as_ptr()) as *const u8), client_indx, (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8), ((*(cpas_client)).data).cell_index, (*(cpas_core)).streamon_clients);
 };
}
 };
            mutex_unlock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
            mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
            return rc;
        } // label: remove_ahb_vote
        (remove_ahb).r#type = (0 as u32);
        ((remove_ahb).vote).level = (0 as u32);
        err_val = cam_cpas_util_apply_client_ahb_vote(cpas_hw, cpas_client, (((&raw mut (remove_ahb))) as *mut cam_ahb_vote), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
        if (err_val) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_start\0".as_ptr()) as *const u8), (2969 as i32), ((b"Removing AHB vote failed, rc=%d\0".as_ptr()) as *const u8), err_val);
 };
        }
    } // label: error
    mutex_unlock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2977
unsafe extern "C" fn _check_soc_access_count(mut cpas_core: *mut cam_cpas) -> i32 {
    return (if ((atomic_read((((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32))) { (0 as i32) } else { (1 as i32) });
}

// source line 2982
unsafe extern "C" fn cam_cpas_util_validate_stop_bw(mut soc_private: *mut cam_cpas_private_soc, mut cpas_core: *mut cam_cpas) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_1; }
            if ((((((*(soc_private)).enable_cam_ddr_drv) as i32)) != 0) && ((((((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client).common_data).is_drv_port) as i32)) != 0)) {
                if ((((((((((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw).drv_vote).high).ab) != 0) || (((((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw).drv_vote).high).ib) != 0))) || (((((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw).drv_vote).low).ab) != 0))) || (((((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw).drv_vote).low).ib) != 0)) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_validate_stop_bw\0".as_ptr()) as *const u8), (3001 as i32), ((b"port:%s Non zero DRV applied BW high[%llu %llu] low[%llu %llu]\0".as_ptr()) as *const u8), ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).axi_port_name, (((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw).drv_vote).high).ab, (((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw).drv_vote).high).ib, (((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw).drv_vote).low).ab, (((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw).drv_vote).low).ib);
 };
                    return ((22 as i32)).wrapping_neg();
                }
            } else {
                if ((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client).common_data).is_drv_port {
                    continue '__kf_loop_1;
                }
                if (((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64)) != 0) || ((core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64)) != 0)) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_validate_stop_bw\0".as_ptr()) as *const u8), (3014 as i32), ((b"port:%s Non zero HLOS applied BW [%llu %llu]\0".as_ptr()) as *const u8), ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).axi_port_name, core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64));
 };
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    return (0 as i32);
}

// source line 3023
unsafe extern "C" fn cam_cpas_hw_stop(mut hw_priv: *mut core::ffi::c_void, mut stop_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut client_indx: u32 = 0 as u32;
    let mut cmd_hw_stop: *mut cam_cpas_hw_cmd_stop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_cmd_stop);
    let mut cpas_client: *mut cam_cpas_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_client);
    let mut ahb_vote: cam_ahb_vote = core::mem::zeroed::<cam_ahb_vote>();
    let mut axi_vote: cam_axi_vote = core::mem::zeroed::<cam_axi_vote>();
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut rc: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut result: i64 = 0 as i64;
    let mut retry_camnoc_idle: i32 = 0 as i32;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                axi_vote = { let mut __init: cam_axi_vote = core::mem::zeroed();
__init.num_paths = (0 as u32);
__init };
                soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
                rc = (0 as i32);
                retry_camnoc_idle = (0 as i32);
                if (((!(!(hw_priv).is_null()))) || ((!(!(stop_args).is_null())))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3040 as i32), ((b"Invalid arguments %pK %pK\0".as_ptr()) as *const u8), hw_priv, stop_args);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (((4u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3046 as i32), ((b"HW_CAPS size mismatch %zd %d\0".as_ptr()) as *const u8), (4u64), arg_size);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                cpas_hw = ((hw_priv) as *mut cam_hw_info);
                cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
                soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
                cmd_hw_stop = ((stop_args) as *mut cam_cpas_hw_cmd_stop);
                client_indx = (*(cmd_hw_stop)).client_handle;
                if (!(((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32))))))) {
                    return ((22 as i32)).wrapping_neg();
                }
                mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
                mutex_lock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
                cpas_client = (*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize));
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3066 as i32), ((b"Client=[%d][%s][%d] streamon_clients=%d\0".as_ptr()) as *const u8), client_indx, (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8), ((*(cpas_client)).data).cell_index, (*(cpas_core)).streamon_clients);
 };
}
 };
                if (!(((((((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32)))))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).registered) as i32)) != 0))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).started) as i32)) != 0)))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3071 as i32), ((b"Client=[%d][%s][%d] is not started\0".as_ptr()) as *const u8), client_indx, (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8), ((*(cpas_client)).data).cell_index);
 };
                    rc = ((1 as i32)).wrapping_neg();
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                rc = cam_cpas_util_create_vote_all_paths(cpas_client, (((&raw mut (axi_vote))) as *mut cam_axi_vote), ((0 as i32)) != 0);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3078 as i32), ((b"Unable to create per path votes rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                cam_cpas_dump_axi_vote_info(((cpas_client) as *const cam_cpas_client), ((b"CPAS Stop Vote\0".as_ptr()) as *const u8), (((&raw mut (axi_vote))) as *mut cam_axi_vote));
                rc = cam_cpas_util_apply_client_axi_vote(cpas_hw, cpas_client, (((&raw mut (axi_vote))) as *mut cam_axi_vote), (((2 as i32)) as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3087 as i32), ((b"Failed in apply client axi vote rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                rc = cam_cpas_hw_update_axi_floor_lvl(cpas_hw, (*(cmd_hw_stop)).client_handle, (0 as u32), ((1 as i32)) != 0);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3094 as i32), ((b"Failed in update AXI floor lvl rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                (*(cpas_client)).started = ((0 as i32)) != 0;
                if (((debug_drv) != 0) && ((((*(cpas_core)).streamon_clients) == ((((1 as i32)) as u32))))) {
                    cam_cpas_log_vote(cpas_hw, ((0 as i32)) != 0);
                    cam_cpas_dump_full_tree_state(cpas_hw, ((b"StopLastClient\0".as_ptr()) as *const u8));
                }
                { let __lp = ((&raw mut (*(cpas_core)).streamon_clients)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                if (((*(cpas_core)).streamon_clients) == ((0 as u32))) {
                    if (((*(cpas_core)).internal_ops).power_off).is_some() {
                        rc = ((((*(cpas_core)).internal_ops).power_off).unwrap_unchecked())(cpas_hw);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3112 as i32), ((b"failed in power_off settings rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        }
                    }
                    if (((*(cpas_core)).internal_ops).qchannel_handshake).is_some() {
                        rc = ((((*(cpas_core)).internal_ops).qchannel_handshake).unwrap_unchecked())(cpas_hw, ((0 as i32)) != 0, ((0 as i32)) != 0);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3120 as i32), ((b"failed in qchannel_handshake rc=%d\0".as_ptr()) as *const u8), rc);
 };
                            retry_camnoc_idle = (1 as i32);
                        }
                    }
                    rc = cam_cpas_soc_disable_irq((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3128 as i32), ((b"disable_irq failed, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    atomic_dec((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t));
                    result = { let mut __ret: i64 = (((300 as i32)) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (_check_soc_access_count(cpas_core)) != 0;
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (((300 as i32)) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(cpas_core)).soc_access_count_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__2: bool = (_check_soc_access_count(cpas_core)) != 0;
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (_check_soc_access_count(cpas_core)) != 0;
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(cpas_core)).soc_access_count_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret };
                    if ((result) == ((0 as i64))) {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3138 as i32), ((b"Wait failed: soc_access_count=%d\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t)) as *const atomic_t)));
 };
                    }
                    if (((((*(cpas_core)).internal_ops).qchannel_handshake).is_some()) && ((retry_camnoc_idle) != 0)) {
                        rc = ((((*(cpas_core)).internal_ops).qchannel_handshake).unwrap_unchecked())(cpas_hw, ((0 as i32)) != 0, ((1 as i32)) != 0);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3146 as i32), ((b"failed in qchannel_handshake rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        }
                    }
                    rc = cam_cpas_soc_disable_resources((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)) != 0, ((0 as i32)) != 0);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3154 as i32), ((b"disable_resorce failed, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3158 as i32), ((b"Disabled all the resources: soc_access_count=%d\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t)) as *const atomic_t)));
 };
}
 };
                    count = cam_soc_util_regulators_enabled((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info));
                    if ((count) > ((0 as i32))) {
                        { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3165 as i32), ((b"Client=[%d][%s][%d] qchannel shut down while top gdsc is still on %d\0".as_ptr()) as *const u8), client_indx, (((&raw mut ((*(cpas_client)).data).identifier)) as *mut u8), ((*(cpas_client)).data).cell_index, count);
 };
                    }
                    rc = cam_cpas_util_apply_default_axi_vote(cpas_hw, ((0 as i32)) != 0);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3169 as i32), ((b"Failed in power off default vote rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    }
                    rc = cam_cpas_util_validate_stop_bw(soc_private, cpas_core);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3173 as i32), ((b"Invalid applied bw at stop rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_stop\0".as_ptr()) as *const u8), (3176 as i32), ((b"hlos axi floor lvl: %d, hlos axi clk lvl: %d\0".as_ptr()) as *const u8), (*(cpas_core)).hlos_axi_floor_lvl, (*(cpas_core)).hlos_axi_bw_calc_lvl);
 };
}
 };
                    (*(cpas_hw)).hw_state = (0 as u32);
                }
                (ahb_vote).r#type = (0 as u32);
                ((ahb_vote).vote).level = (0 as u32);
                rc = cam_cpas_util_apply_client_ahb_vote(cpas_hw, cpas_client, (((&raw mut (ahb_vote))) as *mut cam_ahb_vote), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
                if (rc) != 0 {
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: done
            1 => {
                mutex_unlock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
                mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 3194
unsafe extern "C" fn cam_cpas_hw_init(mut hw_priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut rc: i32 = (0 as i32);
    if (((!(!(hw_priv).is_null()))) || ((!(!(init_hw_args).is_null())))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_init\0".as_ptr()) as *const u8), (3203 as i32), ((b"Invalid arguments %pK %pK\0".as_ptr()) as *const u8), hw_priv, init_hw_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((308u64)) != (((arg_size) as u64))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_init\0".as_ptr()) as *const u8), (3209 as i32), ((b"INIT HW size mismatch %zd %d\0".as_ptr()) as *const u8), (308u64), arg_size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cpas_hw = ((hw_priv) as *mut cam_hw_info);
    cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    if (((*(cpas_core)).internal_ops).init_hw_version).is_some() {
        rc = ((((*(cpas_core)).internal_ops).init_hw_version).unwrap_unchecked())(cpas_hw, ((init_hw_args) as *mut cam_cpas_hw_caps));
    }
    return rc;
}

// source line 3224
unsafe extern "C" fn cam_cpas_hw_register_client(mut cpas_hw: *mut cam_hw_info, mut register_params: *mut cam_cpas_register_params) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut client_name: [u8; 131] = core::mem::zeroed::<[u8; 131]>();
    let mut client_indx: i32 = ((1 as i32)).wrapping_neg();
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut soc_private: *mut cam_cpas_private_soc = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    if (((!(!(register_params).is_null()))) || (((strlen((((((&raw mut (*(register_params)).identifier)) as *mut u8)) as *const u8))) < ((((1 as i32)) as u64))))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_register_client\0".as_ptr()) as *const u8), (3236 as i32), ((b"Invalid cpas client identifier\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_register_client\0".as_ptr()) as *const u8), (3241 as i32), ((b"Register params : identifier=%s, cell_index=%d\0".as_ptr()) as *const u8), (((&raw mut (*(register_params)).identifier)) as *mut u8), (*(register_params)).cell_index);
 };
}
 };
    if (*(soc_private)).client_id_based {
        snprintf((((&raw mut (client_name))) as *mut u8), (131u64), ((b"%s%d\0".as_ptr()) as *const u8), (((&raw mut (*(register_params)).identifier)) as *mut u8), (*(register_params)).cell_index);
    } else {
        snprintf((((&raw mut (client_name))) as *mut u8), (131u64), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (*(register_params)).identifier)) as *mut u8));
    }
    mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    rc = cam_common_util_get_string_index((((&raw mut (*(soc_private)).client_name)) as *mut *const u8), (*(soc_private)).num_clients, (((((&raw mut (client_name))) as *mut u8)) as *const u8), (((((&raw mut (client_indx))) as *mut i32)) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_register_client\0".as_ptr()) as *const u8), (3257 as i32), ((b"Client %s is not found in CPAS client list rc=%d\0".as_ptr()) as *const u8), (((&raw mut (client_name))) as *mut u8), rc);
 };
        mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
        return ((19 as i32)).wrapping_neg();
    }
    mutex_lock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
    if (((((rc) != 0) || ((!(((((client_indx) >= ((0 as i32)))) && (((client_indx) < ((43 as i32)))))))))) || (((((((client_indx) >= ((0 as i32)))) && (((client_indx) < ((43 as i32)))))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).registered) as i32)) != 0)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_register_client\0".as_ptr()) as *const u8), (3272 as i32), ((b"Inval client %s %d : %d %d %pK %d\0".as_ptr()) as *const u8), (((&raw mut (*(register_params)).identifier)) as *mut u8), (*(register_params)).cell_index, ((((((client_indx) >= ((0 as i32)))) && (((client_indx) < ((43 as i32)))))) as i32), ((((((((client_indx) >= ((0 as i32)))) && (((client_indx) < ((43 as i32)))))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).registered) as i32)) != 0))) as i32), (*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)), rc);
 };
        mutex_unlock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
        mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
        return ((1 as i32)).wrapping_neg();
    }
    (*(register_params)).client_handle = ((client_indx) as u32);
    memcpy((((((&raw mut (*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).data)) as *mut cam_cpas_register_params)) as *mut core::ffi::c_void), ((register_params) as *const core::ffi::c_void), (168u64));
    { let __lp = ((&raw mut (*(cpas_core)).registered_clients)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).registered = ((1 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_register_client\0".as_ptr()) as *const u8), (3289 as i32), ((b"client=[%d][%s][%d], registered_clients=%d\0".as_ptr()) as *const u8), client_indx, (((&raw mut ((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).data).identifier)) as *mut u8), ((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).data).cell_index, (*(cpas_core)).registered_clients);
 };
}
 };
    mutex_unlock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 3297
unsafe extern "C" fn cam_cpas_hw_unregister_client(mut cpas_hw: *mut cam_hw_info, mut client_handle: u32) -> i32 {
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut client_indx: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_done: {
        cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
        client_indx = client_handle;
        rc = (0 as i32);
        if (!(((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32))))))) {
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
        mutex_lock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
        if (!(((((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32)))))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).registered) as i32)) != 0)))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_unregister_client\0".as_ptr()) as *const u8), (3314 as i32), ((b"Client=[%d][%s][%d] not registered\0".as_ptr()) as *const u8), client_indx, (((&raw mut ((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).data).identifier)) as *mut u8), ((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).data).cell_index);
 };
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        if ((((((((client_indx) >= ((0 as u32)))) && (((client_indx) < ((((43 as i32)) as u32)))))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).registered) as i32)) != 0))) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).started) as i32)) != 0)) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_unregister_client\0".as_ptr()) as *const u8), (3323 as i32), ((b"Client=[%d][%s][%d] is not stopped\0".as_ptr()) as *const u8), client_indx, (((&raw mut ((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).data).identifier)) as *mut u8), ((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).data).cell_index);
 };
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_unregister_client\0".as_ptr()) as *const u8), (3333 as i32), ((b"client=[%d][%s][%d], registered_clients=%d\0".as_ptr()) as *const u8), client_indx, (((&raw mut ((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).data).identifier)) as *mut u8), ((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).data).cell_index, (*(cpas_core)).registered_clients);
 };
}
 };
        (*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).registered = ((0 as i32)) != 0;
        { let __lp = ((&raw mut (*(cpas_core)).registered_clients)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    } // label: done
    mutex_unlock((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((client_indx) as isize))) as *mut mutex));
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 3343
unsafe extern "C" fn cam_cpas_hw_get_hw_info(mut hw_priv: *mut core::ffi::c_void, mut get_hw_cap_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut hw_caps: *mut cam_cpas_hw_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_caps);
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    if (((!(!(hw_priv).is_null()))) || ((!(!(get_hw_cap_args).is_null())))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_get_hw_info\0".as_ptr()) as *const u8), (3353 as i32), ((b"Invalid arguments %pK %pK\0".as_ptr()) as *const u8), hw_priv, get_hw_cap_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((308u64)) != (((arg_size) as u64))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_get_hw_info\0".as_ptr()) as *const u8), (3359 as i32), ((b"HW_CAPS size mismatch %zd %d\0".as_ptr()) as *const u8), (308u64), arg_size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cpas_hw = ((hw_priv) as *mut cam_hw_info);
    cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    hw_caps = ((get_hw_cap_args) as *mut cam_cpas_hw_caps);
    (*(hw_caps)) = (*(cpas_core)).hw_caps;
    soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    (*(hw_caps)).fuse_info = (*(soc_private)).fuse_info;
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_get_hw_info\0".as_ptr()) as *const u8), (3373 as i32), ((b"fuse info->num_fuses %d\0".as_ptr()) as *const u8), ((*(hw_caps)).fuse_info).num_fuses);
 };
}
 };
    return (0 as i32);
}

// source line 3378
unsafe extern "C" fn cam_cpas_log_vote(mut cpas_hw: *mut cam_hw_info, mut ddr_only: bool) -> i32 {
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut i: u32 = 0 as u32;
    let mut vcd_idx: u32 = 0 as u32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut cesta_info: *mut cam_cpas_cesta_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_cesta_info);
    let mut reg_base_index: i32 = 0 as i32;
    let mut rpmh_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut offset_fe: u32 = 0 as u32;
    let mut offset_be: u32 = 0 as u32;
    let mut fe_val: u32 = 0 as u32;
    let mut be_val: u32 = 0 as u32;
    let mut rpmh_info: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ddr_bcm_index: u32 = 0 as u32;
    let mut mnoc_bcm_index: u32 = 0 as u32;
    let mut reg_base_index__1: i32 = 0 as i32;
    let mut cesta_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut vcd_base_inc: u32 = 0 as u32;
    let mut num_vcds: u32 = 0 as u32;
    let mut vcd_curr_lvl_base: u32 = 0 as u32;
    let mut cesta_vcd_curr_perfol_offset: u32 = 0 as u32;
    let mut cesta_vcd_curr_perfol_val: u32 = 0 as u32;
    '__lbl_skip_vcd_dump: {
        cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
        soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
        soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
        cesta_info = (((*(cpas_core)).cesta_info) as *mut cam_cpas_cesta_info);
        if (((((((*(cpas_core)).streamon_clients) > ((0 as u32)))) && (((((*(soc_private)).enable_smart_qos) as i32)) != 0))) && ((!(ddr_only)))) {
            cam_cpas_print_smart_qos_priority(cpas_hw);
        }
        if (((((*(cpas_core)).streamon_clients) > ((0 as u32)))) && ((((*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((3 as i32)) as isize))) != (((1 as i32)).wrapping_neg())))) {
            reg_base_index = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((3 as i32)) as isize));
            rpmh_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_base_index) as isize))).mem_base;
            rpmh_info = (((((((&raw mut (*(soc_private)).rpmh_info)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
            ddr_bcm_index = (*((((&raw mut (*(soc_private)).rpmh_info)) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
            mnoc_bcm_index = (*((((&raw mut (*(soc_private)).rpmh_info)) as *mut u32)).wrapping_offset(((4 as i32)) as isize));
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(rpmh_info).wrapping_offset(((0 as i32)) as isize))))) { break '__kf_loop_1; }
                    if (((((!((*(cpas_core)).full_state_dump))) && (((i) != (ddr_bcm_index))))) && (((i) != (mnoc_bcm_index)))) {
                        continue '__kf_loop_1;
                    }
                    offset_fe = (((*(rpmh_info).wrapping_offset(((1 as i32)) as isize))).wrapping_add(((i).wrapping_mul((((4 as i32)) as u32)))));
                    offset_be = (((*(rpmh_info).wrapping_offset(((2 as i32)) as isize))).wrapping_add(((i).wrapping_mul((((4 as i32)) as u32)))));
                    fe_val = cam_io_r_mb((((rpmh_base) as *mut u8).wrapping_offset((offset_fe) as isize) as *mut core::ffi::c_void));
                    be_val = cam_io_r_mb((((rpmh_base) as *mut u8).wrapping_offset((offset_be) as isize) as *mut core::ffi::c_void));
                    { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_log_vote\0".as_ptr()) as *const u8), (3431 as i32), ((b"i=%d, FE[offset=0x%x, value=0x%x] BE[offset=0x%x, value=0x%x]\0".as_ptr()) as *const u8), i, offset_fe, fe_val, offset_be, be_val);
 };
                }
            }
        }
        if (((((*(cpas_core)).streamon_clients) > ((0 as u32)))) && ((((*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((4 as i32)) as isize))) != (((1 as i32)).wrapping_neg())))) {
            reg_base_index__1 = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((4 as i32)) as isize));
            cesta_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_base_index__1) as isize))).mem_base;
            vcd_base_inc = ((*((*(cesta_info)).cesta_reg_info)).vcd_currol).vcd_base_inc;
            num_vcds = (((*(cesta_info)).num_vcds) as u32);
            vcd_curr_lvl_base = ((*((*(cesta_info)).cesta_reg_info)).vcd_currol).reg_offset;
            if (!(atomic_inc_not_zero((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t)))) {
                break '__lbl_skip_vcd_dump;
            }
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_vcds))) { break '__kf_loop_2; }
                    vcd_idx = ((((*((*(cesta_info)).vcd_info).wrapping_offset((i) as isize))).index) as u32);
                    cesta_vcd_curr_perfol_offset = ((vcd_curr_lvl_base).wrapping_add(((vcd_base_inc).wrapping_mul(vcd_idx))));
                    cesta_vcd_curr_perfol_val = cam_io_r_mb((((cesta_base) as *mut u8).wrapping_offset((cesta_vcd_curr_perfol_offset) as isize) as *mut core::ffi::c_void));
                    { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_log_vote\0".as_ptr()) as *const u8), (3464 as i32), ((b"i=%d, VCD[index=%d, type=%d, name=%s] [offset=0x%x, value=0x%x]\0".as_ptr()) as *const u8), i, ((((*((*(cesta_info)).vcd_info).wrapping_offset((i) as isize))).index) as i32), ((*((*(cesta_info)).vcd_info).wrapping_offset((i) as isize))).r#type, ((*((*(cesta_info)).vcd_info).wrapping_offset((i) as isize))).clk, cesta_vcd_curr_perfol_offset, cesta_vcd_curr_perfol_val);
 };
                }
            }
            atomic_dec((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t));
            __wake_up((((&raw mut (*(cpas_core)).soc_access_count_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    } // label: skip_vcd_dump
    if ddr_only {
        return (0 as i32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_3; }
            if ((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client).common_data).is_drv_port {
                { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_log_vote\0".as_ptr()) as *const u8), (3487 as i32), ((b"[%s] DRV applied: high [%llu %llu] low[%llu %llu] new: high [%llu %llu] low [%llu %llu]\0".as_ptr()) as *const u8), ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).axi_port_name, (((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw).drv_vote).high).ab, (((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw).drv_vote).high).ib, (((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw).drv_vote).low).ab, (((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw).drv_vote).low).ib, (((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).curr_bw).drv_vote).high).ab, (((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).curr_bw).drv_vote).high).ib, (((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).curr_bw).drv_vote).low).ab, (((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).curr_bw).drv_vote).low).ib);
 };
            } else {
                { cam_print_log((3 as i32), (25 as i32), (3 as i32), ((b"cam_cpas_log_vote\0".as_ptr()) as *const u8), (3494 as i32), ((b"Port %s HLOS applied [%llu %llu] new [%llu %llu]\0".as_ptr()) as *const u8), ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).axi_port_name, core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64));
 };
            }
        }
    }
    if (*(soc_private)).control_camnoc_axi_clk {
        { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_log_vote\0".as_ptr()) as *const u8), (3500 as i32), ((b"applied camnoc axi clk sw_client[%lld]\0".as_ptr()) as *const u8), ((*(cpas_core)).applied_camnoc_axi_rate).sw_client);
 };
        if (*(soc_private)).enable_cam_clk_drv {
            { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_log_vote\0".as_ptr()) as *const u8), (3510 as i32), ((b"applied camnoc axi clk hw_client[high low] cesta_idx0:[%lld %lld] cesta_idx1:[%lld %lld] cesta_idx2:[%lld %lld]\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(cpas_core)).applied_camnoc_axi_rate).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((0 as i32)) as isize))).high, ((*((((&raw mut ((*(cpas_core)).applied_camnoc_axi_rate).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((0 as i32)) as isize))).low, ((*((((&raw mut ((*(cpas_core)).applied_camnoc_axi_rate).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((1 as i32)) as isize))).high, ((*((((&raw mut ((*(cpas_core)).applied_camnoc_axi_rate).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((1 as i32)) as isize))).low, ((*((((&raw mut ((*(cpas_core)).applied_camnoc_axi_rate).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((2 as i32)) as isize))).high, ((*((((&raw mut ((*(cpas_core)).applied_camnoc_axi_rate).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((2 as i32)) as isize))).low);
 };
        }
    } else {
        {
            i = (0 as u32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(cpas_core)).num_camnoc_axi_ports))) { break '__kf_loop_4; }
                { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_log_vote\0".as_ptr()) as *const u8), (3520 as i32), ((b"[%s] ab_bw[%lld] ib_bw[%lld] additional_bw[%lld] applied_ab[%lld] applied_ib[%lld]\0".as_ptr()) as *const u8), ((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).axi_port_name, core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).curr_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64), ((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).additional_bw, core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(cpas_core)).camnoc_axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64));
 };
            }
        }
    }
    { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_log_vote\0".as_ptr()) as *const u8), (3525 as i32), ((b"ahb client curr vote level[%d]\0".as_ptr()) as *const u8), ((*(cpas_core)).ahb_bus_client).curr_vote_level);
 };
    if (!((*(cpas_core)).full_state_dump)) {
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_log_vote\0".as_ptr()) as *const u8), (3528 as i32), ((b"CPAS full state dump not enabled\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    cam_cpas_dump_full_tree_state(cpas_hw, ((b"state_dump_on_error\0".as_ptr()) as *const u8));
    cam_cpas_dump_monitor_array(cpas_hw);
    if (((*(cpas_core)).internal_ops).print_poweron_settings).is_some() {
        ((((*(cpas_core)).internal_ops).print_poweron_settings).unwrap_unchecked())(cpas_hw);
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_log_vote\0".as_ptr()) as *const u8), (3540 as i32), ((b"No ops for print_poweron_settings\0".as_ptr()) as *const u8));
 };
}
 };
    }
    return (0 as i32);
    0 as i32
}

// source line 3545
unsafe extern "C" fn cam_cpas_update_monitor_array(mut cpas_hw: *mut cam_hw_info, mut identifier_string: *const u8, mut identifier_value: i32) {
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut __loc_camnoc_info: *mut cam_camnoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_camnoc_info);
    let mut cesta_info: *mut cam_cpas_cesta_info = (((*(cpas_core)).cesta_info) as *mut cam_cpas_cesta_info);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_cpas_private_soc = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    let mut entry: *mut cam_cpas_monitor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_monitor);
    let mut iterator: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = (0 as i32);
    let mut vcd_idx: i32 = 0 as i32;
    let mut camnoc_reg_idx: i32 = 0 as i32;
    let mut val: u32 = (0 as u32);
    let mut camnoc_idx: u32 = 0 as u32;
    div_u64_rem(((atomic64_add_return((((1 as i32)) as i64), (((&raw mut (*(cpas_core)).monitor_head)) as *mut atomic64_t))) as u64), (((100 as i32)) as u32), (((((&raw mut (iterator))) as *mut i32)) as *mut u32));
    entry = (((((((&raw mut (*(cpas_core)).monitor_entries)) as *mut cam_cpas_monitor)).wrapping_offset((iterator) as isize))) as *mut cam_cpas_monitor);
    (*(entry)).cpas_hw = cpas_hw;
    ktime_get_real_ts64((((&raw mut (*(entry)).timestamp)) as *mut timespec64));
    sized_strscpy((((&raw mut (*(entry)).identifier_string)) as *mut u8), identifier_string, (128 as u64));
    (*(entry)).identifier_value = identifier_value;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((i) as isize))).axi_port_name = ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).axi_port_name;
            memcpy((((((&raw mut ((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((i) as isize))).curr_bw)) as *mut cam_cpas_axi_bw_info)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).curr_bw)) as *mut cam_cpas_axi_bw_info)) as *const core::ffi::c_void), (56u64));
            ((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((i) as isize))).camnoc_bw = (0 as u64);
            memcpy((((((&raw mut ((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((i) as isize))).applied_bw)) as *mut cam_cpas_axi_bw_info)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw)) as *mut cam_cpas_axi_bw_info)) as *const core::ffi::c_void), (56u64));
            ((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((i) as isize))).is_drv_started = ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).is_drv_started;
        }
    }
    memcpy((((((&raw mut (*(entry)).applied_camnoc_clk)) as *mut cam_soc_util_clk_rates)) as *mut core::ffi::c_void), (((((&raw mut (*(cpas_core)).applied_camnoc_axi_rate)) as *mut cam_soc_util_clk_rates)) as *const core::ffi::c_void), (56u64));
    (*(entry)).applied_ahb_level = ((*(cpas_core)).ahb_bus_client).curr_vote_level;
    if (((((((*(cpas_core)).streamon_clients) > ((0 as u32)))) && ((((*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((3 as i32)) as isize))) != (((1 as i32)).wrapping_neg()))))) && (((*((((&raw mut (*(soc_private)).rpmh_info)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0)) {
        let mut reg_base_index: i32 = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((3 as i32)) as isize));
        let mut rpmh_base: *mut core::ffi::c_void = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_base_index) as isize))).mem_base;
        let mut fe_ddr_offset: u32 = (((*((((&raw mut (*(soc_private)).rpmh_info)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_add((((((4 as i32)) as u32)).wrapping_mul((*((((&raw mut (*(soc_private)).rpmh_info)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))))));
        let mut fe_mnoc_offset: u32 = (((*((((&raw mut (*(soc_private)).rpmh_info)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_add((((((4 as i32)) as u32)).wrapping_mul((*((((&raw mut (*(soc_private)).rpmh_info)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))))));
        let mut be_ddr_offset: u32 = (((*((((&raw mut (*(soc_private)).rpmh_info)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))).wrapping_add((((((4 as i32)) as u32)).wrapping_mul((*((((&raw mut (*(soc_private)).rpmh_info)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))))));
        let mut be_mnoc_offset: u32 = (((*((((&raw mut (*(soc_private)).rpmh_info)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))).wrapping_add((((((4 as i32)) as u32)).wrapping_mul((*((((&raw mut (*(soc_private)).rpmh_info)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))))));
        let mut be_shub_offset: u32 = (((*((((&raw mut (*(soc_private)).rpmh_info)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))).wrapping_add((((4 as i32)) as u32)));
        (*(entry)).fe_ddr = cam_io_r_mb((((rpmh_base) as *mut u8).wrapping_offset((fe_ddr_offset) as isize) as *mut core::ffi::c_void));
        (*(entry)).fe_mnoc = cam_io_r_mb((((rpmh_base) as *mut u8).wrapping_offset((fe_mnoc_offset) as isize) as *mut core::ffi::c_void));
        (*(entry)).be_ddr = cam_io_r_mb((((rpmh_base) as *mut u8).wrapping_offset((be_ddr_offset) as isize) as *mut core::ffi::c_void));
        (*(entry)).be_mnoc = cam_io_r_mb((((rpmh_base) as *mut u8).wrapping_offset((be_mnoc_offset) as isize) as *mut core::ffi::c_void));
        (*(entry)).be_shub = cam_io_r_mb((((rpmh_base) as *mut u8).wrapping_offset((be_shub_offset) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_update_monitor_array\0".as_ptr()) as *const u8), (3621 as i32), ((b"fe_ddr=0x%x, fe_mnoc=0x%x, be_ddr=0x%x, be_mnoc=0x%x\0".as_ptr()) as *const u8), (*(entry)).fe_ddr, (*(entry)).fe_mnoc, (*(entry)).be_ddr, (*(entry)).be_mnoc);
 };
}
 };
    }
    if (((((*(cpas_core)).streamon_clients) > ((0 as u32)))) && ((((*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((4 as i32)) as isize))) != (((1 as i32)).wrapping_neg())))) {
        let mut reg_base_index: i32 = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((4 as i32)) as isize));
        let mut cesta_base: *mut core::ffi::c_void = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_base_index) as isize))).mem_base;
        let mut vcd_base_inc: u32 = ((*((*(cesta_info)).cesta_reg_info)).vcd_currol).vcd_base_inc;
        let mut num_vcds: u32 = (((*(cesta_info)).num_vcds) as u32);
        let mut vcd_curr_lvl_base: u32 = ((*((*(cesta_info)).cesta_reg_info)).vcd_currol).reg_offset;
        let mut cesta_vcd_curr_perfol_offset: u32 = 0 as u32;
        let mut cesta_vcd_curr_perfol_val: u32 = 0 as u32;
        if atomic_inc_not_zero((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t)) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (num_vcds))) { break '__kf_loop_2; }
                    vcd_idx = ((((*((*(cesta_info)).vcd_info).wrapping_offset((i) as isize))).index) as i32);
                    cesta_vcd_curr_perfol_offset = ((vcd_curr_lvl_base).wrapping_add(((vcd_base_inc).wrapping_mul(((vcd_idx) as u32)))));
                    cesta_vcd_curr_perfol_val = cam_io_r_mb((((cesta_base) as *mut u8).wrapping_offset((cesta_vcd_curr_perfol_offset) as isize) as *mut core::ffi::c_void));
                    ((*((((&raw mut ((*(entry)).vcd_reg_debug_info).vcd_curr_lvl_debug_info)) as *mut cam_cpas_cesta_vcd_curr_lvl_debug_info)).wrapping_offset((i) as isize))).index = ((*((*(cesta_info)).vcd_info).wrapping_offset((i) as isize))).index;
                    ((*((((&raw mut ((*(entry)).vcd_reg_debug_info).vcd_curr_lvl_debug_info)) as *mut cam_cpas_cesta_vcd_curr_lvl_debug_info)).wrapping_offset((i) as isize))).reg_value = cesta_vcd_curr_perfol_val;
                }
            }
            atomic_dec((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t));
            __wake_up((((&raw mut (*(cpas_core)).soc_access_count_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
    }
    {
        camnoc_idx = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = camnoc_idx; let __nv = (__old).wrapping_add(1); camnoc_idx = __nv; __old }; }
            if !(((camnoc_idx) < ((((*(cpas_core)).num_valid_camnoc) as u32)))) { break '__kf_loop_3; }
            __loc_camnoc_info = (((*((((&raw mut (*(cpas_core)).camnoc_info)) as *mut *mut core::ffi::c_void)).wrapping_offset((camnoc_idx) as isize))) as *mut cam_camnoc_info);
            camnoc_reg_idx = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((*(__loc_camnoc_info)).reg_base) as isize));
            {
                { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(__loc_camnoc_info)).specific_size))) { break '__kf_loop_4; }
                    if (((!(((*((*(__loc_camnoc_info)).specific).wrapping_offset((i) as isize))).enable))) || ((!((((*((*(__loc_camnoc_info)).specific).wrapping_offset((i) as isize))).maxwr_low).enable)))) {
                        continue '__kf_loop_4;
                    }
                    if ((j) >= ((6 as i32))) {
                        { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpas_update_monitor_array\0".as_ptr()) as *const u8), (3667 as i32), ((b"CPAS monitor reg info buffer full, max : %d\0".as_ptr()) as *const u8), j);
 };
                        break '__kf_loop_4;
                    }
                    (*((((((((&raw mut (*(entry)).camnoc_port_name)) as *mut [*const u8; 6])).wrapping_offset((camnoc_idx) as isize))) as *mut *const u8)).wrapping_offset((j) as isize)) = ((*((*(__loc_camnoc_info)).specific).wrapping_offset((i) as isize))).port_name;
                    val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((camnoc_reg_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((((*((*(__loc_camnoc_info)).specific).wrapping_offset((i) as isize))).maxwr_low).offset) as isize) as *mut core::ffi::c_void));
                    (*((((((((&raw mut (*(entry)).camnoc_fill_level)) as *mut [u32; 6])).wrapping_offset((camnoc_idx) as isize))) as *mut u32)).wrapping_offset((j) as isize)) = val;
                    { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                }
            }
            (*((((&raw mut (*(entry)).num_camnoc_lvl_regs)) as *mut u32)).wrapping_offset((camnoc_idx) as isize)) = ((j) as u32);
        }
    }
    if (*(soc_private)).enable_smart_qos {
        __loc_camnoc_info = (((*((((&raw mut (*(cpas_core)).camnoc_info)) as *mut *mut core::ffi::c_void)).wrapping_offset(((*(cpas_core)).camnoc_rt_idx) as isize))) as *mut cam_camnoc_info);
        camnoc_reg_idx = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((*(__loc_camnoc_info)).reg_base) as isize));
        {
            i = (0 as i32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*((*(soc_private)).smart_qos_info)).num_rt_wr_nius) as i32)))) { break '__kf_loop_5; }
                let mut niu_node: *mut cam_cpas_tree_node = (*((((&raw mut (*((*(soc_private)).smart_qos_info)).rt_wr_niu_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize));
                (*((((&raw mut (*(entry)).rt_wr_niu_pri_lut_high)) as *mut u32)).wrapping_offset((i) as isize)) = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((camnoc_reg_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((*(niu_node)).pri_lut_high_offset) as isize) as *mut core::ffi::c_void));
                (*((((&raw mut (*(entry)).rt_wr_niu_pri_lut_low)) as *mut u32)).wrapping_offset((i) as isize)) = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((camnoc_reg_idx) as isize))).mem_base) as *mut u8).wrapping_offset(((*(niu_node)).pri_lut_low_offset) as isize) as *mut core::ffi::c_void));
            }
        }
    }
}

// source line 3702
unsafe extern "C" fn cam_cpas_dump_monitor_array(mut cpas_hw: *mut cam_hw_info) {
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut soc_private: *mut cam_cpas_private_soc = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    let mut i: i32 = (0 as i32);
    let mut k: i32 = (0 as i32);
    let mut state_head: i64 = (0 as i64);
    let mut index: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut oldest_entry: u32 = 0 as u32;
    let mut camnoc_idx: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut ms: u64 = 0 as u64;
    let mut hrs: u64 = 0 as u64;
    let mut min: u64 = 0 as u64;
    let mut sec: u64 = 0 as u64;
    let mut entry: *mut cam_cpas_monitor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_monitor);
    let mut curr_timestamp: timespec64 = core::mem::zeroed::<timespec64>();
    let mut log_buf: [u8; 512] = core::mem::zeroed::<[u8; 512]>();
    let mut len: u64 = 0 as u64;
    let mut vcd_index: u8 = 0 as u8;
    let mut cesta_info: *mut cam_cpas_cesta_info = (((*(cpas_core)).cesta_info) as *mut cam_cpas_cesta_info);
    let mut __loc_camnoc_info: *mut cam_camnoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_camnoc_info);
    if (!((*(cpas_core)).full_state_dump)) {
        return;
    }
    state_head = atomic64_read((((((&raw mut (*(cpas_core)).monitor_head)) as *mut atomic64_t)) as *const atomic64_t));
    if ((state_head) == (((((1 as i32)).wrapping_neg()) as i64))) {
        { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpas_dump_monitor_array\0".as_ptr()) as *const u8), (3726 as i32), ((b"No valid entries in cpas monitor array\0".as_ptr()) as *const u8));
 };
        return;
    } else {
        if ((state_head) < ((((100 as i32)) as i64))) {
            num_entries = ((state_head) as u32);
            oldest_entry = (0 as u32);
        } else {
            num_entries = (((100 as i32)) as u32);
            div_u64_rem(((((state_head).wrapping_add((((1 as i32)) as i64)))) as u64), (((100 as i32)) as u32), (((&raw mut (oldest_entry))) as *mut u32));
        }
    }
    ktime_get_real_ts64((((&raw mut (curr_timestamp))) as *mut timespec64));
    { let mut tmp: u64 = (((curr_timestamp).tv_sec) as u64);
ms = (({ let __a: i64 = (curr_timestamp).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); hrs = __v; __v } };
    { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_dump_monitor_array\0".as_ptr()) as *const u8), (3742 as i32), ((b"**** %llu:%llu:%llu.%llu : ======== Dumping monitor information ===========\0".as_ptr()) as *const u8), hrs, min, sec, ms);
 };
    index = oldest_entry;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_entries))) { break '__kf_loop_1; }
            entry = (((((((&raw mut (*(cpas_core)).monitor_entries)) as *mut cam_cpas_monitor)).wrapping_offset((index) as isize))) as *mut cam_cpas_monitor);
            { let mut tmp: u64 = ((((*(entry)).timestamp).tv_sec) as u64);
ms = (({ let __a: i64 = ((*(entry)).timestamp).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); hrs = __v; __v } };
            (*((((&raw mut (log_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
            { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_dump_monitor_array\0".as_ptr()) as *const u8), (3763 as i32), ((b"**** %llu:%llu:%llu.%llu : Index[%d] Identifier[%s][%d] camnoc=sw : %ld, hw clients [%ld %ld][%ld %ld][%ld %ld], ahb=%d\0".as_ptr()) as *const u8), hrs, min, sec, ms, index, (((&raw mut (*(entry)).identifier_string)) as *mut u8), (*(entry)).identifier_value, ((*(entry)).applied_camnoc_clk).sw_client, ((*((((&raw mut ((*(entry)).applied_camnoc_clk).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((0 as i32)) as isize))).high, ((*((((&raw mut ((*(entry)).applied_camnoc_clk).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((0 as i32)) as isize))).low, ((*((((&raw mut ((*(entry)).applied_camnoc_clk).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((1 as i32)) as isize))).high, ((*((((&raw mut ((*(entry)).applied_camnoc_clk).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((1 as i32)) as isize))).low, ((*((((&raw mut ((*(entry)).applied_camnoc_clk).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((2 as i32)) as isize))).high, ((*((((&raw mut ((*(entry)).applied_camnoc_clk).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((2 as i32)) as isize))).low, (*(entry)).applied_ahb_level);
 };
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_2; }
                    if (((((((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((j) as isize))).applied_bw).vote_type) == ((((1 as i32)) as u32)))) && ((!((*(cpas_core)).force_hlos_drv)))) {
                        { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_dump_monitor_array\0".as_ptr()) as *const u8), (3775 as i32), ((b"BW [%s] : DRV started:%s high=[%lld %lld], low=[%lld %lld]\0".as_ptr()) as *const u8), ((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((j) as isize))).axi_port_name, (if (((((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((j) as isize))).is_drv_started) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (((((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((j) as isize))).applied_bw).drv_vote).high).ab, (((((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((j) as isize))).applied_bw).drv_vote).high).ib, (((((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((j) as isize))).applied_bw).drv_vote).low).ab, (((((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((j) as isize))).applied_bw).drv_vote).low).ib);
 };
                    } else {
                        { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_dump_monitor_array\0".as_ptr()) as *const u8), (3786 as i32), ((b"BW [%s] : HLOS ab=%lld, ib=%lld, DRV high_ab=%lld, high_ib=%lld, low_ab=%lld, low_ib=%lld\0".as_ptr()) as *const u8), ((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((j) as isize))).axi_port_name, core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((j) as isize))).applied_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64), core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut ((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((j) as isize))).applied_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64), (((((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((j) as isize))).applied_bw).drv_vote).high).ab, (((((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((j) as isize))).applied_bw).drv_vote).high).ib, (((((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((j) as isize))).applied_bw).drv_vote).low).ab, (((((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((j) as isize))).applied_bw).drv_vote).low).ib);
 };
                    }
                }
            }
            if (((*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((3 as i32)) as isize))) != (((1 as i32)).wrapping_neg())) {
                { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_dump_monitor_array\0".as_ptr()) as *const u8), (3793 as i32), ((b"fe_ddr=0x%x, fe_mnoc=0x%x, be_ddr=0x%x, be_mnoc=0x%x, be_shub=0x%x\0".as_ptr()) as *const u8), (*(entry)).fe_ddr, (*(entry)).fe_mnoc, (*(entry)).be_ddr, (*(entry)).be_mnoc, (*(entry)).be_shub);
 };
            }
            if (((*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((4 as i32)) as isize))) != (((1 as i32)).wrapping_neg())) {
                let mut vcd_base_inc: u32 = ((*((*(cesta_info)).cesta_reg_info)).vcd_currol).vcd_base_inc;
                let mut vcd_curr_lvl_base: u32 = ((*((*(cesta_info)).cesta_reg_info)).vcd_currol).reg_offset;
                let mut reg_offset: u32 = 0 as u32;
                let mut num_vcds: u32 = (((*(cesta_info)).num_vcds) as u32);
                {
                    k = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                        if !(((((k) as u32)) < (num_vcds))) { break '__kf_loop_3; }
                        vcd_index = ((*((((&raw mut ((*(entry)).vcd_reg_debug_info).vcd_curr_lvl_debug_info)) as *mut cam_cpas_cesta_vcd_curr_lvl_debug_info)).wrapping_offset((k) as isize))).index;
                        reg_offset = ((vcd_curr_lvl_base).wrapping_add(((vcd_base_inc).wrapping_mul(((vcd_index) as u32)))));
                        { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_dump_monitor_array\0".as_ptr()) as *const u8), (3815 as i32), ((b"VCD[index=%d, type=%d, name=%s] [offset=0x%x, value=0x%x]\0".as_ptr()) as *const u8), ((vcd_index) as i32), ((*((*(cesta_info)).vcd_info).wrapping_offset((k) as isize))).r#type, ((*((*(cesta_info)).vcd_info).wrapping_offset((k) as isize))).clk, reg_offset, ((*((((&raw mut ((*(entry)).vcd_reg_debug_info).vcd_curr_lvl_debug_info)) as *mut cam_cpas_cesta_vcd_curr_lvl_debug_info)).wrapping_offset((k) as isize))).reg_value);
 };
                    }
                }
            }
            {
                camnoc_idx = (0 as u32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = camnoc_idx; let __nv = (__old).wrapping_add(1); camnoc_idx = __nv; __old }; }
                    if !(((camnoc_idx) < ((((*(cpas_core)).num_valid_camnoc) as u32)))) { break '__kf_loop_4; }
                    __loc_camnoc_info = (((*((((&raw mut (*(cpas_core)).camnoc_info)) as *mut *mut core::ffi::c_void)).wrapping_offset((camnoc_idx) as isize))) as *mut cam_camnoc_info);
                    (*((((&raw mut (log_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                    len = (0 as u64);
                    {
                        j = (0 as u32);
                        let mut __kf_first_5: bool = true;
                        '__kf_loop_5: loop {
                            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < ((*((((&raw mut (*(entry)).num_camnoc_lvl_regs)) as *mut u32)).wrapping_offset((camnoc_idx) as isize))))) { break '__kf_loop_5; }
                            { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((512 as i32)) as u64)).wrapping_sub(len)), ((b" %s:[%d %d]\0".as_ptr()) as *const u8), (*((((((((&raw mut (*(entry)).camnoc_port_name)) as *mut [*const u8; 6])).wrapping_offset((camnoc_idx) as isize))) as *mut *const u8)).wrapping_offset((j) as isize)), (((*((((((((&raw mut (*(entry)).camnoc_fill_level)) as *mut [u32; 6])).wrapping_offset((camnoc_idx) as isize))) as *mut u32)).wrapping_offset((j) as isize))) & ((((2047 as i32)) as u32))), (((((*((((((((&raw mut (*(entry)).camnoc_fill_level)) as *mut [u32; 6])).wrapping_offset((camnoc_idx) as isize))) as *mut u32)).wrapping_offset((j) as isize))) & ((((8323072 as i32)) as u32)))) >> (((16 as i32)) as u32)))) as u64)); len = __nv; __nv };
                        }
                    }
                    { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_dump_monitor_array\0".as_ptr()) as *const u8), (3835 as i32), ((b"%s REG[Queued Pending] %s\0".as_ptr()) as *const u8), (*(__loc_camnoc_info)).camnoc_name, (((&raw mut (log_buf))) as *mut u8));
 };
                }
            }
            if (*(soc_private)).enable_smart_qos {
                len = (0 as u64);
                {
                    j = (0 as u32);
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((((*((*(soc_private)).smart_qos_info)).num_rt_wr_nius) as u32)))) { break '__kf_loop_6; }
                        let mut niu_node: *mut cam_cpas_tree_node = (*((((&raw mut (*((*(soc_private)).smart_qos_info)).rt_wr_niu_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((j) as isize));
                        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_buf))) as *mut u8)).wrapping_offset((len) as isize), (((((512 as i32)) as u64)).wrapping_sub(len)), ((b" [%s: high 0x%x low 0x%x]\0".as_ptr()) as *const u8), (*(niu_node)).node_name, (*((((&raw mut (*(entry)).rt_wr_niu_pri_lut_high)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*(entry)).rt_wr_niu_pri_lut_low)) as *mut u32)).wrapping_offset((j) as isize)))) as u64)); len = __nv; __nv };
                    }
                }
                { cam_print_log((3 as i32), (2 as i32), (3 as i32), ((b"cam_cpas_dump_monitor_array\0".as_ptr()) as *const u8), (3850 as i32), ((b"SmartQoS [Node: Pri_lut] %s\0".as_ptr()) as *const u8), (((&raw mut (log_buf))) as *mut u8));
 };
            }
            index = { let __a: u32 = ((index).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        }
    }
}

// source line 3857
unsafe extern "C" fn cam_cpas_user_dump_state_monitor_array_info(mut dump_struct: *mut core::ffi::c_void, mut addr_ptr: *mut u8) -> *mut core::ffi::c_void {
    let mut addr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut hdr: *mut cam_common_hw_dump_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_common_hw_dump_header);
    let mut monitor: *mut cam_cpas_monitor = ((dump_struct) as *mut cam_cpas_monitor);
    let mut axi_info: *mut cam_cpas_axi_port_debug_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_axi_port_debug_info);
    let mut vcd_reg_debug_info: *mut cam_cpas_cesta_vcd_reg_debug_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_cesta_vcd_reg_debug_info);
    let mut cpas_hw: *mut cam_hw_info = (*(monitor)).cpas_hw;
    let mut soc_private: *mut cam_cpas_private_soc = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut niu_node: *mut cam_cpas_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_tree_node);
    let mut dst: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut num_vcds: u32 = (((9 as i32)) as u32);
    let mut camnoc_idx: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    addr = ((addr_ptr) as *mut u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = ((((*(monitor)).timestamp).tv_sec) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (({ let __a: i64 = ((*(monitor)).timestamp).tv_nsec; let __b: i64 = (1000 as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(monitor)).identifier_value) as u64);
    { { { { { { { { let __lp = ({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old }) as *mut u64; let __v: u64 = ((*(monitor)).applied_camnoc_clk).sw_client; *__lp = __v; __v }; { let __lp = ({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old }) as *mut u64; let __v: u64 = ((*((((&raw mut ((*(monitor)).applied_camnoc_clk).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((0 as i32)) as isize))).high; *__lp = __v; __v } }; { let __lp = ({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old }) as *mut u64; let __v: u64 = ((*((((&raw mut ((*(monitor)).applied_camnoc_clk).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((0 as i32)) as isize))).low; *__lp = __v; __v } }; { let __lp = ({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old }) as *mut u64; let __v: u64 = ((*((((&raw mut ((*(monitor)).applied_camnoc_clk).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((1 as i32)) as isize))).high; *__lp = __v; __v } }; { let __lp = ({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old }) as *mut u64; let __v: u64 = ((*((((&raw mut ((*(monitor)).applied_camnoc_clk).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((1 as i32)) as isize))).low; *__lp = __v; __v } }; { let __lp = ({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old }) as *mut u64; let __v: u64 = ((*((((&raw mut ((*(monitor)).applied_camnoc_clk).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((2 as i32)) as isize))).high; *__lp = __v; __v } }; { let __lp = ({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old }) as *mut u64; let __v: u64 = ((*((((&raw mut ((*(monitor)).applied_camnoc_clk).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((2 as i32)) as isize))).low; *__lp = __v; __v } }; { let __lp = ({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old }) as *mut u64; let __v: u64 = (((*(monitor)).applied_ahb_level) as u64); *__lp = __v; __v } };
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(cpas_core)).num_valid_camnoc) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*((*(soc_private)).smart_qos_info)).num_rt_wr_nius) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = ((num_vcds) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(cpas_core)).num_axi_ports) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(monitor)).fe_ddr) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(monitor)).be_ddr) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(monitor)).fe_mnoc) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(monitor)).be_mnoc) as u64);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*(monitor)).be_shub) as u64);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_1; }
            axi_info = (((((((&raw mut (*(monitor)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((i) as isize))) as *mut cam_cpas_axi_port_debug_info);
            dst = ((addr) as *mut u8);
            hdr = ((dst) as *mut cam_common_hw_dump_header);
            if ((((*(axi_info)).applied_bw).vote_type) == ((((1 as i32)) as u32))) {
                scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"%s.%s.%s:\0".as_ptr()) as *const u8), (*(axi_info)).axi_port_name, ((b"DRV\0".as_ptr()) as *mut u8), (if ((((*(axi_info)).is_drv_started) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
                addr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u64);
                (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = ((((*(axi_info)).applied_bw).drv_vote).high).ab;
                (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = ((((*(axi_info)).applied_bw).drv_vote).high).ib;
                (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = ((((*(axi_info)).applied_bw).drv_vote).low).ab;
                (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = ((((*(axi_info)).applied_bw).drv_vote).low).ib;
            } else {
                scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"%s.%s.%s:\0".as_ptr()) as *const u8), (*(axi_info)).axi_port_name, ((b"HLOS\0".as_ptr()) as *mut u8), (if ((((*(axi_info)).is_drv_started) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
                addr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u64);
                (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (*(axi_info)).applied_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ab)) as *const u64);
                (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = core::ptr::read_unaligned(((&raw mut (*((cam_cpas_axi_bw_info::__fld_ptr_hlos_vote((((&raw mut (*(axi_info)).applied_bw)) as *mut cam_cpas_axi_bw_info))) as *mut cam_cpas_bw_vote)).ib)) as *const u64);
            }
        }
    }
    {
        camnoc_idx = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = camnoc_idx; let __nv = (__old).wrapping_add(1); camnoc_idx = __nv; __old }; }
            if !(((camnoc_idx) < ((((*(cpas_core)).num_valid_camnoc) as u32)))) { break '__kf_loop_2; }
            (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*((((&raw mut (*(monitor)).num_camnoc_lvl_regs)) as *mut u32)).wrapping_offset((camnoc_idx) as isize))) as u64);
            {
                i = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*((((&raw mut (*(monitor)).num_camnoc_lvl_regs)) as *mut u32)).wrapping_offset((camnoc_idx) as isize))))) { break '__kf_loop_3; }
                    dst = ((addr) as *mut u8);
                    hdr = ((dst) as *mut cam_common_hw_dump_header);
                    scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"%s:[%d %d].\0".as_ptr()) as *const u8), (*((((((((&raw mut (*(monitor)).camnoc_port_name)) as *mut [*const u8; 6])).wrapping_offset((camnoc_idx) as isize))) as *mut *const u8)).wrapping_offset((i) as isize)), (((*((((((((&raw mut (*(monitor)).camnoc_fill_level)) as *mut [u32; 6])).wrapping_offset((camnoc_idx) as isize))) as *mut u32)).wrapping_offset((i) as isize))) & ((((2047 as i32)) as u32))), (((((*((((((((&raw mut (*(monitor)).camnoc_fill_level)) as *mut [u32; 6])).wrapping_offset((camnoc_idx) as isize))) as *mut u32)).wrapping_offset((i) as isize))) & ((((8323072 as i32)) as u32)))) >> (((16 as i32)) as u32)));
                    addr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u64);
                }
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*((*(soc_private)).smart_qos_info)).num_rt_wr_nius) as u32)))) { break '__kf_loop_4; }
            niu_node = (*((((&raw mut (*((*(soc_private)).smart_qos_info)).rt_wr_niu_node)) as *mut *mut cam_cpas_tree_node)).wrapping_offset((i) as isize));
            dst = ((addr) as *mut u8);
            hdr = ((dst) as *mut cam_common_hw_dump_header);
            scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"%s:\0".as_ptr()) as *const u8), (*(niu_node)).node_name);
            addr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u64);
            (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*((((&raw mut (*(monitor)).rt_wr_niu_pri_lut_high)) as *mut u32)).wrapping_offset((i) as isize))) as u64);
            (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = (((*((((&raw mut (*(monitor)).rt_wr_niu_pri_lut_low)) as *mut u32)).wrapping_offset((i) as isize))) as u64);
        }
    }
    vcd_reg_debug_info = (((&raw mut (*(monitor)).vcd_reg_debug_info)) as *mut cam_cpas_cesta_vcd_reg_debug_info);
    {
        i = (0 as u32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_vcds))) { break '__kf_loop_5; }
            (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = ((((*((((&raw mut (*(vcd_reg_debug_info)).vcd_curr_lvl_debug_info)) as *mut cam_cpas_cesta_vcd_curr_lvl_debug_info)).wrapping_offset((i) as isize))).index) as u64);
            (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = ((((*((((&raw mut (*(vcd_reg_debug_info)).vcd_curr_lvl_debug_info)) as *mut cam_cpas_cesta_vcd_curr_lvl_debug_info)).wrapping_offset((i) as isize))).reg_value) as u64);
        }
    }
    return ((addr) as *mut core::ffi::c_void);
}

// source line 3963
unsafe extern "C" fn cam_cpas_dump_state_monitor_array_info(mut cpas_hw: *mut cam_hw_info, mut dump_info: *mut cam_req_mgr_dump_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut dump_args: cam_common_hw_dump_args = core::mem::zeroed::<cam_common_hw_dump_args>();
    let mut buf_len: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut min_len: u32 = (0 as u32);
    let mut camnoc_idx: u32 = 0 as u32;
    let mut cpu_addr: u64 = 0 as u64;
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut state_head: i64 = (0 as i64);
    let mut index: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut oldest_entry: u32 = 0 as u32;
    let mut soc_private: *mut cam_cpas_private_soc = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    let mut entry: *mut cam_cpas_monitor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_monitor);
    let mut monitor_idx: u32 = 0 as u32;
    state_head = atomic64_read((((((&raw mut (*(cpas_core)).monitor_head)) as *mut atomic64_t)) as *const atomic64_t));
    if ((state_head) == (((((1 as i32)).wrapping_neg()) as i64))) {
        { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpas_dump_state_monitor_array_info\0".as_ptr()) as *const u8), (3984 as i32), ((b"No valid entries in cpas monitor array\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    } else {
        if ((state_head) < ((((100 as i32)) as i64))) {
            num_entries = ((state_head) as u32);
            oldest_entry = (0 as u32);
        } else {
            num_entries = (((100 as i32)) as u32);
            div_u64_rem(((((state_head).wrapping_add((((1 as i32)) as i64)))) as u64), (((100 as i32)) as u32), (((&raw mut (oldest_entry))) as *mut u32));
        }
    }
    monitor_idx = { let __v: u32 = oldest_entry; index = __v; __v };
    rc = cam_mem_get_cpu_buf((((*(dump_info)).buf_handle) as i32), (((&raw mut (cpu_addr))) as *mut u64), (((&raw mut (buf_len))) as *mut u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_dump_state_monitor_array_info\0".as_ptr()) as *const u8), (4000 as i32), ((b"Invalid handle %u rc %d\0".as_ptr()) as *const u8), (*(dump_info)).buf_handle, rc);
 };
        return rc;
    }
    if ((buf_len) <= ((*(dump_info)).offset)) {
        { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpas_dump_state_monitor_array_info\0".as_ptr()) as *const u8), (4006 as i32), ((b"Dump buffer overshoot len %zu offset %zu\0".as_ptr()) as *const u8), buf_len, (*(dump_info)).offset);
 };
        cam_mem_put_cpu_buf((((*(dump_info)).buf_handle) as i32));
        return ((28 as i32)).wrapping_neg();
    }
    remain_len = ((buf_len).wrapping_sub((*(dump_info)).offset));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_entries))) { break '__kf_loop_1; }
            { let __old = min_len; let __nv = __old.wrapping_add((((304 as u64)) as u32)); min_len = __nv; __nv };
            entry = (((((((&raw mut (*(cpas_core)).monitor_entries)) as *mut cam_cpas_monitor)).wrapping_offset((monitor_idx) as isize))) as *mut cam_cpas_monitor);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_2; }
                    if (((((*((((&raw mut (*(entry)).axi_info)) as *mut cam_cpas_axi_port_debug_info)).wrapping_offset((j) as isize))).applied_bw).vote_type) == ((((1 as i32)) as u32))) {
                        { let __old = min_len; let __nv = __old.wrapping_add((((176 as u64)) as u32)); min_len = __nv; __nv };
                    } else {
                        { let __old = min_len; let __nv = __old.wrapping_add((((160 as u64)) as u32)); min_len = __nv; __nv };
                    }
                }
            }
            {
                camnoc_idx = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = camnoc_idx; let __nv = (__old).wrapping_add(1); camnoc_idx = __nv; __old }; }
                    if !(((camnoc_idx) < ((((*(cpas_core)).num_valid_camnoc) as u32)))) { break '__kf_loop_3; }
                    { let __old = min_len; let __nv = __old.wrapping_add((((8u64)) as u32)); min_len = __nv; __nv };
                    {
                        j = (0 as i32);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as u32)) < ((*((((&raw mut (*(entry)).num_camnoc_lvl_regs)) as *mut u32)).wrapping_offset((camnoc_idx) as isize))))) { break '__kf_loop_4; }
                            { let __old = min_len; let __nv = __old.wrapping_add((((144u64)) as u32)); min_len = __nv; __nv };
                        }
                    }
                }
            }
            {
                j = (0 as i32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((*((*(soc_private)).smart_qos_info)).num_rt_wr_nius) as i32)))) { break '__kf_loop_5; }
                    { let __old = min_len; let __nv = __old.wrapping_add((((160 as u64)) as u32)); min_len = __nv; __nv };
                }
            }
            {
                j = (0 as i32);
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((9 as i32)))) { break '__kf_loop_6; }
                    { let __old = min_len; let __nv = __old.wrapping_add((((16 as u64)) as u32)); min_len = __nv; __nv };
                }
            }
            monitor_idx = { let __a: u32 = ((monitor_idx).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        }
    }
    if ((remain_len) < (((min_len) as u64))) {
        { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpas_dump_state_monitor_array_info\0".as_ptr()) as *const u8), (4045 as i32), ((b"Dump buffer exhaust remain %zu min %u\0".as_ptr()) as *const u8), remain_len, min_len);
 };
        cam_mem_put_cpu_buf((((*(dump_info)).buf_handle) as i32));
        return ((28 as i32)).wrapping_neg();
    }
    (dump_args).req_id = (*(dump_info)).req_id;
    (dump_args).cpu_addr = cpu_addr;
    (dump_args).buf_len = buf_len;
    (dump_args).offset = (*(dump_info)).offset;
    (dump_args).ctxt_to_hw_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        i = (0 as i32);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_entries))) { break '__kf_loop_7; }
            rc = cam_common_user_dump_helper((((((&raw mut (dump_args))) as *mut cam_common_hw_dump_args)) as *mut core::ffi::c_void), Some(cam_cpas_user_dump_state_monitor_array_info), (((((((((&raw mut (*(cpas_core)).monitor_entries)) as *mut cam_cpas_monitor)).wrapping_offset((index) as isize))) as *mut cam_cpas_monitor)) as *mut core::ffi::c_void), (8u64), ((b"CPAS_MONITOR.%d.%s:\0".as_ptr()) as *const u8), index, (((&raw mut ((*((((&raw mut (*(cpas_core)).monitor_entries)) as *mut cam_cpas_monitor)).wrapping_offset((index) as isize))).identifier_string)) as *mut [u8; 128]));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_dump_state_monitor_array_info\0".as_ptr()) as *const u8), (4062 as i32), ((b"Dump state info failed, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                cam_mem_put_cpu_buf((((*(dump_info)).buf_handle) as i32));
                return rc;
            }
            index = { let __a: u32 = ((index).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        }
    }
    (*(dump_info)).offset = (dump_args).offset;
    cam_mem_put_cpu_buf((((*(dump_info)).buf_handle) as i32));
    return rc;
}

// source line 4076
unsafe extern "C" fn cam_cpas_log_event(mut cpas_hw: *mut cam_hw_info, mut identifier_string: *const u8, mut identifier_value: i32) -> i32 {
    cam_cpas_update_monitor_array(cpas_hw, identifier_string, identifier_value);
    return (0 as i32);
}

// source line 4085
unsafe extern "C" fn cam_cpas_select_qos(mut cpas_hw: *mut cam_hw_info, mut selection_mask: u32) -> i32 {
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut rc: i32 = 0 as i32;
    '__lbl_done: {
        cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
        rc = (0 as i32);
        mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
        if (((*(cpas_hw)).hw_state) == ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_select_qos\0".as_ptr()) as *const u8), (4095 as i32), ((b"Hw already in power up state, can't change QoS settings\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        if (((*(cpas_core)).internal_ops).setup_qos_settings).is_some() {
            rc = ((((*(cpas_core)).internal_ops).setup_qos_settings).unwrap_unchecked())(cpas_hw, selection_mask);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_select_qos\0".as_ptr()) as *const u8), (4104 as i32), ((b"Failed in changing QoS %d\0".as_ptr()) as *const u8), rc);
 };
            }
        } else {
            { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpas_select_qos\0".as_ptr()) as *const u8), (4106 as i32), ((b"No ops for qos_settings\0".as_ptr()) as *const u8));
 };
        }
    } // label: done
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4114
unsafe extern "C" fn cam_cpas_hw_enable_tpg_mux_sel(mut cpas_hw: *mut cam_hw_info, mut tpg_mux: u32) -> i32 {
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut rc: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    if (((*(cpas_core)).internal_ops).set_tpg_mux_sel).is_some() {
        rc = ((((*(cpas_core)).internal_ops).set_tpg_mux_sel).unwrap_unchecked())(cpas_hw, tpg_mux);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_enable_tpg_mux_sel\0".as_ptr()) as *const u8), (4128 as i32), ((b"failed in tpg mux selection rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_enable_tpg_mux_sel\0".as_ptr()) as *const u8), (4132 as i32), ((b"CPAS tpg mux sel not enabled\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    return rc;
}

// source line 4140
unsafe extern "C" fn cam_cpas_activate_cache(mut cpas_hw: *mut cam_hw_info, mut cache_info: *mut cam_sys_cache_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
        { let __lp = ((&raw mut (*(cache_info)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (((*(cache_info)).ref_cnt) > ((((1 as i32)) as u32))) {
            mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_activate_cache\0".as_ptr()) as *const u8), (4151 as i32), ((b"Cache: %s has already been activated cnt: %d\0".as_ptr()) as *const u8), (*(cache_info)).name, (*(cache_info)).ref_cnt);
 };
}
 };
            return rc;
        }
        rc = llcc_slice_activate((*(cache_info)).slic_desc);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_activate_cache\0".as_ptr()) as *const u8), (4158 as i32), ((b"Failed to activate cache:%s\0".as_ptr()) as *const u8), (*(cache_info)).name);
 };
            break '__lbl_end;
        }
        mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_activate_cache\0".as_ptr()) as *const u8), (4163 as i32), ((b"Activated cache:%s\0".as_ptr()) as *const u8), (*(cache_info)).name);
 };
}
 };
        return rc;
    } // label: end
    { let __lp = ((&raw mut (*(cache_info)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4172
unsafe extern "C" fn cam_cpas_deactivate_cache(mut cpas_hw: *mut cam_hw_info, mut cache_info: *mut cam_sys_cache_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    if (!(((*(cache_info)).ref_cnt) != 0)) {
        mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_deactivate_cache\0".as_ptr()) as *const u8), (4181 as i32), ((b"Unbalanced deactivate\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(cache_info)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if ((*(cache_info)).ref_cnt) != 0 {
        mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_deactivate_cache\0".as_ptr()) as *const u8), (4189 as i32), ((b"activate cnt for: %s non-zero: %d\0".as_ptr()) as *const u8), (*(cache_info)).name, (*(cache_info)).ref_cnt);
 };
}
 };
        return rc;
    }
    rc = llcc_slice_deactivate((*(cache_info)).slic_desc);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_deactivate_cache\0".as_ptr()) as *const u8), (4196 as i32), ((b"Failed to deactivate cache:%s\0".as_ptr()) as *const u8), (*(cache_info)).name);
 };
    }
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_deactivate_cache\0".as_ptr()) as *const u8), (4199 as i32), ((b"De-activated cache:%s\0".as_ptr()) as *const u8), (*(cache_info)).name);
 };
}
 };
    return rc;
}

// source line 4204
unsafe extern "C" fn cam_cpas_configure_staling_cache(mut cpas_hw: *mut cam_hw_info, mut cache_info: *mut cam_sys_cache_info, mut sys_cache_info: *mut cam_sys_cache_local_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut staling_params: llcc_staling_mode_params = core::mem::zeroed::<llcc_staling_mode_params>();
    mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    match (((*(sys_cache_info)).mode) as i128) {
        1 => '__kf_sw_1: {
            {
                (staling_params).staling_mode = (0 as u32);
                break '__kf_sw_1;
            }
        },
        2 => '__kf_sw_1: {
            {
                (staling_params).staling_mode = (((1 as i32)) as u32);
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_configure_staling_cache\0".as_ptr()) as *const u8), (4224 as i32), ((b"CPAS LLCC sys cache mode is not valid =%d\0".as_ptr()) as *const u8), (*(sys_cache_info)).mode);
 };
            break '__kf_sw_1;
        },
    }
    match (((*(sys_cache_info)).op_type) as i128) {
        1 => '__kf_sw_2: {
            {
                ((staling_params).notify_params).op = (0 as u32);
                break '__kf_sw_2;
            }
        },
        2 => '__kf_sw_2: {
            {
                ((staling_params).notify_params).op = (((1 as i32)) as u32);
                break '__kf_sw_2;
            }
        },
        _ => '__kf_sw_2: {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_configure_staling_cache\0".as_ptr()) as *const u8), (4241 as i32), ((b"CPAS LLCC sys cache op_type is not valid =%d\0".as_ptr()) as *const u8), (*(sys_cache_info)).op_type);
 };
            break '__kf_sw_2;
        },
    }
    ((staling_params).notify_params).staling_distance = (((*(sys_cache_info)).staling_distance) as u8);
    rc = llcc_configure_staling_mode((*(cache_info)).slic_desc, (((&raw mut (staling_params))) as *mut llcc_staling_mode_params));
    if (!((rc) != 0)) {
        (*(cache_info)).staling_distance = (*(sys_cache_info)).staling_distance;
        (*(cache_info)).mode = (((*(sys_cache_info)).mode) as i32);
        (*(cache_info)).op_type = (((*(sys_cache_info)).op_type) as i32);
    } else {
        if ((rc) == (((95 as i32)).wrapping_neg())) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_configure_staling_cache\0".as_ptr()) as *const u8), (4254 as i32), ((b"llcc staling feature is not supported cache:%s\0".as_ptr()) as *const u8), (*(cache_info)).name);
 };
        } else {
            if (rc) != 0 {
                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_configure_staling_cache\0".as_ptr()) as *const u8), (4257 as i32), ((b"Failed to enable llcc notif cache:%s\0".as_ptr()) as *const u8), (*(cache_info)).name);
 };
            }
        }
    }
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_configure_staling_cache\0".as_ptr()) as *const u8), (4264 as i32), ((b"llcc notif cache scid = %d, name:%s staling_distance %d cache mode :%d cache op_type :%d\0".as_ptr()) as *const u8), (*(cache_info)).scid, (*(cache_info)).name, (*(cache_info)).staling_distance, (*(cache_info)).mode, (*(cache_info)).op_type);
 };
}
 };
    return rc;
}

// source line 4268
unsafe extern "C" fn cam_cpas_notif_stalling_inc_cache(mut cpas_hw: *mut cam_hw_info, mut cache_info: *mut cam_sys_cache_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    rc = llcc_notif_staling_inc_counter((*(cache_info)).slic_desc);
    if ((rc) == (((95 as i32)).wrapping_neg())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_notif_stalling_inc_cache\0".as_ptr()) as *const u8), (4278 as i32), ((b"llcc notif stalling inc not supported: %s\0".as_ptr()) as *const u8), (*(cache_info)).name);
 };
    } else {
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_notif_stalling_inc_cache\0".as_ptr()) as *const u8), (4281 as i32), ((b"Failed to llcc staling frame trigger:%s\0".as_ptr()) as *const u8), (*(cache_info)).name);
 };
        }
    }
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_notif_stalling_inc_cache\0".as_ptr()) as *const u8), (4285 as i32), ((b"llcc staling frame triggered cache:%s\0".as_ptr()) as *const u8), (*(cache_info)).name);
 };
}
 };
    return rc;
}

// source line 4290
#[inline(always)]
unsafe extern "C" fn cam_cpas_validate_cache_type(mut num_caches: u32, mut r#type: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!((num_caches) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((r#type) as i128) {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 => '__kf_sw_1: {
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 4320
unsafe extern "C" fn cam_cpas_get_slice_id(mut cpas_hw: *mut cam_hw_info, mut r#type: u32) -> i32 {
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut num_caches: u32 = 0 as u32;
    let mut scid: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_end: {
        soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
        num_caches = (*(soc_private)).num_caches;
        scid = ((1 as i32)).wrapping_neg();
        if (cam_cpas_validate_cache_type(num_caches, r#type)) != 0 {
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_caches))) { break '__kf_loop_1; }
                if ((r#type) == (((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).r#type)) {
                    scid = ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).scid;
                    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_get_slice_id\0".as_ptr()) as *const u8), (4336 as i32), ((b"Cache:%s type:%d scid:%d\0".as_ptr()) as *const u8), ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).name, r#type, scid);
 };
}
 };
                    break '__kf_loop_1;
                }
            }
        }
    } // label: end
    return scid;
    0 as i32
}

// source line 4344
unsafe extern "C" fn cam_cpas_activate_cache_slice(mut cpas_hw: *mut cam_hw_info, mut r#type: u32) -> i32 {
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut num_caches: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_end: {
        soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
        num_caches = (*(soc_private)).num_caches;
        rc = (0 as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_activate_cache_slice\0".as_ptr()) as *const u8), (4353 as i32), ((b"Activate type: %d\0".as_ptr()) as *const u8), r#type);
 };
}
 };
        if (cam_cpas_validate_cache_type(num_caches, r#type)) != 0 {
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_caches))) { break '__kf_loop_1; }
                if ((r#type) == (((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).r#type)) {
                    rc = cam_cpas_activate_cache(cpas_hw, (((((*(soc_private)).llcc_info).wrapping_offset((i) as isize))) as *mut cam_sys_cache_info));
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 4367
unsafe extern "C" fn cam_cpas_deactivate_cache_slice(mut cpas_hw: *mut cam_hw_info, mut r#type: u32) -> i32 {
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut num_caches: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_end: {
        soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
        num_caches = (*(soc_private)).num_caches;
        rc = (0 as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_deactivate_cache_slice\0".as_ptr()) as *const u8), (4376 as i32), ((b"De-activate type: %d\0".as_ptr()) as *const u8), r#type);
 };
}
 };
        if (cam_cpas_validate_cache_type(num_caches, r#type)) != 0 {
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_caches))) { break '__kf_loop_1; }
                if ((r#type) == (((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).r#type)) {
                    rc = cam_cpas_deactivate_cache(cpas_hw, (((((*(soc_private)).llcc_info).wrapping_offset((i) as isize))) as *mut cam_sys_cache_info));
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 4391
unsafe extern "C" fn cam_cpas_is_configuration_allowed(mut cpas_hw: *mut cam_hw_info, mut cache_info: *mut cam_sys_cache_info, mut sys_cache_info: *mut cam_sys_cache_local_info) -> bool {
    let mut allow: bool = ((1 as i32)) != 0;
    mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    if (((((((*(cache_info)).ref_cnt) > ((0 as u32)))) && ((((((*(cache_info)).mode) as u32)) != ((*(sys_cache_info)).mode))))) && ((((((*(cache_info)).op_type) as u32)) != ((*(sys_cache_info)).op_type)))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_is_configuration_allowed\0".as_ptr()) as *const u8), (4406 as i32), ((b"Can not be configured in middle of usage, ref_cnt = %d old param: scid %d  mode: %d op_type: %d new param: scid %d mode: %d op_type: %d\0".as_ptr()) as *const u8), (*(cache_info)).ref_cnt, (*(sys_cache_info)).r#type, (*(sys_cache_info)).mode, (*(sys_cache_info)).op_type, (*(cache_info)).r#type, (*(cache_info)).mode, (*(cache_info)).op_type);
 };
        allow = ((0 as i32)) != 0;
    } else {
        if (((((((((((*(cache_info)).ref_cnt) > ((0 as u32)))) && ((((((*(cache_info)).mode) as u32)) == ((*(sys_cache_info)).mode))))) && ((((((*(cache_info)).op_type) as u32)) == ((*(sys_cache_info)).op_type))))) && (((*(cache_info)).concur) != 0))) || ((((*(cache_info)).ref_cnt) == ((0 as u32))))) {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_cpas_is_configuration_allowed\0".as_ptr()) as *const u8), (4415 as i32), ((b"scid_id: %d ref_cnt: %d mode: %d op_type: %d\0".as_ptr()) as *const u8), (*(cache_info)).r#type, (*(cache_info)).ref_cnt, (*(cache_info)).mode, (*(cache_info)).op_type);
 };
}
 };
            allow = ((1 as i32)) != 0;
        }
    }
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    return allow;
}

// source line 4424
unsafe extern "C" fn cam_cpas_configure_staling_cache_slice(mut cpas_hw: *mut cam_hw_info, mut sys_cache_info: cam_sys_cache_local_info) -> i32 {
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut num_caches: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut allow: bool = false;
    '__lbl_end: {
        soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
        num_caches = (*(soc_private)).num_caches;
        rc = (0 as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_configure_staling_cache_slice\0".as_ptr()) as *const u8), (4434 as i32), ((b"configuring cache type: %d\0".as_ptr()) as *const u8), (sys_cache_info).r#type);
 };
}
 };
        if (cam_cpas_validate_cache_type(num_caches, (sys_cache_info).r#type)) != 0 {
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_caches))) { break '__kf_loop_1; }
                if (((sys_cache_info).r#type) == (((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).r#type)) {
                    allow = cam_cpas_is_configuration_allowed(cpas_hw, (((((*(soc_private)).llcc_info).wrapping_offset((i) as isize))) as *mut cam_sys_cache_info), (((&raw mut (sys_cache_info))) as *mut cam_sys_cache_local_info));
                    if allow {
                        rc = cam_cpas_configure_staling_cache(cpas_hw, (((((*(soc_private)).llcc_info).wrapping_offset((i) as isize))) as *mut cam_sys_cache_info), (((&raw mut (sys_cache_info))) as *mut cam_sys_cache_local_info));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_configure_staling_cache_slice\0".as_ptr()) as *const u8), (4447 as i32), ((b"cache type %d config failed, rc: %d\0".as_ptr()) as *const u8), ((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).r#type, rc);
 };
                        }
                    }
                    break '__kf_loop_1;
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 4458
unsafe extern "C" fn cam_cpas_notif_stalling_inc_cache_slice(mut cpas_hw: *mut cam_hw_info, mut r#type: u32) -> i32 {
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut num_caches: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_end: {
        soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
        num_caches = (*(soc_private)).num_caches;
        rc = (0 as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_notif_stalling_inc_cache_slice\0".as_ptr()) as *const u8), (4467 as i32), ((b"notification cache type: %d\0".as_ptr()) as *const u8), r#type);
 };
}
 };
        if (cam_cpas_validate_cache_type(num_caches, r#type)) != 0 {
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_caches))) { break '__kf_loop_1; }
                if ((r#type) == (((*((*(soc_private)).llcc_info).wrapping_offset((i) as isize))).r#type)) {
                    rc = cam_cpas_notif_stalling_inc_cache(cpas_hw, (((((*(soc_private)).llcc_info).wrapping_offset((i) as isize))) as *mut cam_sys_cache_info));
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 4497
unsafe extern "C" fn cam_cpas_hw_csid_input_core_info_update(mut cpas_hw: *mut cam_hw_info, mut csid_idx: i32, mut sfe_idx: i32, mut set_port: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut client_name: [u8; 131] = core::mem::zeroed::<[u8; 131]>();
    let mut client_indx: i32 = ((1 as i32)).wrapping_neg();
    let mut soc_private: *mut cam_cpas_private_soc = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut tree_node: *mut cam_cpas_tree_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_tree_node);
    if (((!((*(soc_private)).enable_cam_ddr_drv))) || (((((*(cpas_core)).force_hlos_drv) as i32)) != 0)) {
        return (0 as i32);
    }
    if ((((csid_idx) < ((0 as i32)))) || (((sfe_idx) < ((0 as i32))))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_csid_input_core_info_update\0".as_ptr()) as *const u8), (4513 as i32), ((b"Invalid core info csid:%d sfe:%d\0".as_ptr()) as *const u8), csid_idx, sfe_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    snprintf((((&raw mut (client_name))) as *mut u8), (131u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"sfe\0".as_ptr()) as *mut u8), sfe_idx);
    rc = cam_common_util_get_string_index((((&raw mut (*(soc_private)).client_name)) as *mut *const u8), (*(soc_private)).num_clients, (((((&raw mut (client_name))) as *mut u8)) as *const u8), (((((&raw mut (client_indx))) as *mut i32)) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_csid_input_core_info_update\0".as_ptr()) as *const u8), (4522 as i32), ((b"Failed in getting correct client index\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).is_drv_dyn)) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((42 as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_2; }
                    tree_node = (*((((((((&raw mut (*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((client_indx) as isize)))).tree_node)) as *mut [*mut cam_cpas_tree_node; 2])).wrapping_offset((i) as isize))) as *mut *mut cam_cpas_tree_node)).wrapping_offset((j) as isize));
                    if (!(!(tree_node).is_null())) {
                        continue '__kf_loop_2;
                    }
                    if set_port {
                        (*(tree_node)).drv_voting_idx = (((1 as i32)).wrapping_add(csid_idx));
                    } else {
                        (*(tree_node)).drv_voting_idx = (32 as i32);
                    }
                }
            }
        }
    }
    return rc;
}

// source line 4545
unsafe extern "C" fn cam_cpas_hw_enable_domain_id_clks(mut cpas_hw: *mut cam_hw_info, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut domain_id_clks: *mut cam_cpas_domain_id_support_clks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_domain_id_support_clks);
    '__lbl_clean_up: {
        rc = (0 as i32);
        soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
        domain_id_clks = (*(soc_private)).domain_id_clks;
        if (!(((*(soc_private)).domain_id_info).domain_id_supported)) {
            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_enable_domain_id_clks\0".as_ptr()) as *const u8), (4555 as i32), ((b"Domain-id not supported on target\0".as_ptr()) as *const u8));
 };
}
 };
            return ((22 as i32)).wrapping_neg();
        }
        if enable {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(domain_id_clks)).number_clks))) { break '__kf_loop_1; }
                    rc = cam_soc_util_clk_enable((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, (*((((&raw mut (*(domain_id_clks)).clk_idx)) as *mut i32)).wrapping_offset((i) as isize)), (0 as i32));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_enable_domain_id_clks\0".as_ptr()) as *const u8), (4565 as i32), ((b"Domain-id clk %s enable failed, rc: %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(domain_id_clks)).clk_names)) as *mut *const u8)).wrapping_offset((i) as isize)), i);
 };
                        break '__lbl_clean_up;
                    }
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_enable_domain_id_clks\0".as_ptr()) as *const u8), (4569 as i32), ((b"Domain-id clks enable success\0".as_ptr()) as *const u8));
 };
}
 };
        } else {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(domain_id_clks)).number_clks))) { break '__kf_loop_2; }
                    rc = cam_soc_util_clk_disable((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, (*((((&raw mut (*(domain_id_clks)).clk_idx)) as *mut i32)).wrapping_offset((i) as isize)));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpas_hw_enable_domain_id_clks\0".as_ptr()) as *const u8), (4576 as i32), ((b"Domain-id clk %s disable failed, rc: %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(domain_id_clks)).clk_names)) as *mut *const u8)).wrapping_offset((i) as isize)), rc);
 };
                    }
                }
            }
            if (!((rc) != 0)) {
                { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_enable_domain_id_clks\0".as_ptr()) as *const u8), (4579 as i32), ((b"Domain-id clks disable success\0".as_ptr()) as *const u8));
 };
}
 };
            }
        }
        return rc;
    } // label: clean_up
    {
        { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_3; }
            cam_soc_util_clk_disable((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, (*((((&raw mut (*(domain_id_clks)).clk_idx)) as *mut i32)).wrapping_offset((i) as isize)));
        }
    }
    return rc;
    0 as i32
}

// source line 4592
unsafe extern "C" fn cam_cpas_hw_csid_process_resume(mut cpas_hw: *mut cam_hw_info, mut csid_idx: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    '__lbl_end: {
        rc = (0 as i32);
        soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
        cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
        if (!((*(soc_private)).enable_cam_ddr_drv)) {
            return (0 as i32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cpas_core)).num_axi_ports))) { break '__kf_loop_1; }
                if (((((!(((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client).common_data).is_drv_port))) || ((!(((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).is_drv_started))))) || (((((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).drv_idx) != ((((((1 as i32)) as u32)).wrapping_add(csid_idx)))))) {
                    continue '__kf_loop_1;
                }
                rc = cam_cpas_util_vote_drv_bus_client_bw(soc_private, cpas_core, (((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).bus_client)) as *mut cam_cpas_bus_client), (((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw)) as *mut cam_cpas_axi_bw_info), (((&raw mut ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).applied_bw)) as *mut cam_cpas_axi_bw_info));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_csid_process_resume\0".as_ptr()) as *const u8), (4614 as i32), ((b"Failed in BW update on resume rc:%d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_end;
                }
                rc = cam_cpas_drv_channel_switch_for_dev(((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).cam_rsc_dev);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_csid_process_resume\0".as_ptr()) as *const u8), (4623 as i32), ((b"Port[%s] failed in channel switch during resume rc:%d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(cpas_core)).axi_port)) as *mut cam_cpas_axi_port)).wrapping_offset((i) as isize))).axi_port_name, rc);
 };
                    break '__lbl_end;
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 4632
unsafe extern "C" fn cam_cpas_hw_process_cmd(mut hw_priv: *mut core::ffi::c_void, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((((!(!(hw_priv).is_null()))) || ((!(!(cmd_args).is_null()))))) || (((cmd_type) >= ((((22 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4640 as i32), ((b"Invalid arguments %pK %pK %d\0".as_ptr()) as *const u8), hw_priv, cmd_args, cmd_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        0 => '__kf_sw_1: {
            {
                let mut register_params: *mut cam_cpas_register_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_register_params);
                if (((168u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4650 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                register_params = ((cmd_args) as *mut cam_cpas_register_params);
                rc = cam_cpas_hw_register_client(((hw_priv) as *mut cam_hw_info), register_params);
                break '__kf_sw_1;
            }
        },
        1 => '__kf_sw_1: {
            {
                let mut client_handle: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                if (((4u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4663 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                client_handle = ((cmd_args) as *mut u32);
                rc = cam_cpas_hw_unregister_client(((hw_priv) as *mut cam_hw_info), (*(client_handle)));
                break '__kf_sw_1;
            }
        },
        2 => '__kf_sw_1: {
            {
                let mut cmd_addr_trans: *mut cam_cpas_hw_addr_trans_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_addr_trans_data);
                if (((16u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4676 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                cmd_addr_trans = ((cmd_args) as *mut cam_cpas_hw_addr_trans_data);
                rc = cam_cpas_hw_set_addr_trans(((hw_priv) as *mut cam_hw_info), cmd_addr_trans);
                break '__kf_sw_1;
            }
        },
        3 => '__kf_sw_1: {
            {
                let mut reg_write: *mut cam_cpas_hw_cmd_reg_read_write = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_cmd_reg_read_write);
                if (((20u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4690 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                reg_write = ((cmd_args) as *mut cam_cpas_hw_cmd_reg_read_write);
                rc = cam_cpas_hw_reg_write(((hw_priv) as *mut cam_hw_info), (*(reg_write)).client_handle, (*(reg_write)).reg_base, (*(reg_write)).offset, (*(reg_write)).mb, (*(reg_write)).value);
                break '__kf_sw_1;
            }
        },
        4 => '__kf_sw_1: {
            {
                let mut reg_read: *mut cam_cpas_hw_cmd_reg_read_write = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_cmd_reg_read_write);
                if (((20u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4707 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                reg_read = ((cmd_args) as *mut cam_cpas_hw_cmd_reg_read_write);
                rc = cam_cpas_hw_reg_read(((hw_priv) as *mut cam_hw_info), (*(reg_read)).client_handle, (*(reg_read)).reg_base, (*(reg_read)).offset, (*(reg_read)).mb, (((&raw mut (*(reg_read)).value)) as *mut u32));
                break '__kf_sw_1;
            }
        },
        5 => '__kf_sw_1: {
            {
                let mut cmd_ahb_vote: *mut cam_cpas_hw_cmd_ahb_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_cmd_ahb_vote);
                if (((16u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4724 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                cmd_ahb_vote = ((cmd_args) as *mut cam_cpas_hw_cmd_ahb_vote);
                rc = cam_cpas_hw_update_ahb_vote(((hw_priv) as *mut cam_hw_info), (*(cmd_ahb_vote)).client_handle, (*(cmd_ahb_vote)).ahb_vote);
                break '__kf_sw_1;
            }
        },
        6 => '__kf_sw_1: {
            {
                let mut cmd_axi_vote: *mut cam_cpas_hw_cmd_axi_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_cmd_axi_vote);
                if (((16u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4738 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                cmd_axi_vote = ((cmd_args) as *mut cam_cpas_hw_cmd_axi_vote);
                rc = cam_cpas_hw_update_axi_vote(((hw_priv) as *mut cam_hw_info), (*(cmd_axi_vote)).client_handle, (*(cmd_axi_vote)).axi_vote);
                break '__kf_sw_1;
            }
        },
        7 => '__kf_sw_1: {
            {
                let mut floor_lvl_info: *mut cam_cpas_hw_axi_floor_lvl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_axi_floor_lvl);
                if (((8u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4752 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                floor_lvl_info = ((cmd_args) as *mut cam_cpas_hw_axi_floor_lvl);
                rc = cam_cpas_hw_update_axi_floor_lvl(((hw_priv) as *mut cam_hw_info), (*(floor_lvl_info)).client_handle, (*(floor_lvl_info)).floor_lvl, ((0 as i32)) != 0);
                break '__kf_sw_1;
            }
        },
        8 => '__kf_sw_1: {
            {
                let mut ddr_only: *mut bool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool);
                if (((1u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4767 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                ddr_only = ((cmd_args) as *mut bool);
                rc = cam_cpas_log_vote(((hw_priv) as *mut cam_hw_info), (*(ddr_only)));
                break '__kf_sw_1;
            }
        },
        10 => '__kf_sw_1: {
            {
                let mut event: *mut cam_cpas_hw_cmd_notify_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_cmd_notify_event);
                if (((16u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4781 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                event = ((cmd_args) as *mut cam_cpas_hw_cmd_notify_event);
                rc = cam_cpas_log_event(((hw_priv) as *mut cam_hw_info), (*(event)).identifier_string, (*(event)).identifier_value);
                break '__kf_sw_1;
            }
        },
        9 => '__kf_sw_1: {
            {
                let mut selection_mask: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                if (((4u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4797 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                selection_mask = ((cmd_args) as *mut u32);
                rc = cam_cpas_select_qos(((hw_priv) as *mut cam_hw_info), (*(selection_mask)));
                break '__kf_sw_1;
            }
        },
        11 => '__kf_sw_1: {
            {
                let mut r#type: u32 = 0 as u32;
                if (((4u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4810 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                r#type = (*(((cmd_args) as *mut u32)));
                rc = cam_cpas_get_slice_id(((hw_priv) as *mut cam_hw_info), r#type);
            }
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            {
                let mut r#type: u32 = 0 as u32;
                if (((4u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4822 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                r#type = (*(((cmd_args) as *mut u32)));
                rc = cam_cpas_activate_cache_slice(((hw_priv) as *mut cam_hw_info), r#type);
            }
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            {
                let mut r#type: u32 = 0 as u32;
                if (((4u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4834 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                r#type = (*(((cmd_args) as *mut u32)));
                rc = cam_cpas_deactivate_cache_slice(((hw_priv) as *mut cam_hw_info), r#type);
            }
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            {
                let mut sys_cache_info: cam_sys_cache_local_info = core::mem::zeroed::<cam_sys_cache_local_info>();
                if (((16u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4846 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                sys_cache_info = (*(((cmd_args) as *mut cam_sys_cache_local_info)));
                rc = cam_cpas_configure_staling_cache_slice(((hw_priv) as *mut cam_hw_info), sys_cache_info);
            }
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            {
                let mut r#type: u32 = 0 as u32;
                if (((4u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4859 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                r#type = (*(((cmd_args) as *mut u32)));
                rc = cam_cpas_notif_stalling_inc_cache_slice(((hw_priv) as *mut cam_hw_info), r#type);
            }
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            {
                let mut client_handle: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                if (((4u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4871 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                client_handle = ((cmd_args) as *mut u32);
                rc = cam_cpas_hw_dump_camnoc_buff_fill_info(((hw_priv) as *mut cam_hw_info), (*(client_handle)));
                break '__kf_sw_1;
            }
        },
        17 => '__kf_sw_1: {
            {
                let mut core_info_update: *mut cam_cpas_hw_cmd_csid_input_core_info_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_hw_cmd_csid_input_core_info_update);
                if (((12u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4884 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                core_info_update = ((cmd_args) as *mut cam_cpas_hw_cmd_csid_input_core_info_update);
                rc = cam_cpas_hw_csid_input_core_info_update(((hw_priv) as *mut cam_hw_info), (*(core_info_update)).csid_idx, (*(core_info_update)).sfe_idx, (*(core_info_update)).set_port);
                break '__kf_sw_1;
            }
        },
        18 => '__kf_sw_1: {
            {
                let mut csid_idx: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                if (((4u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4898 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                csid_idx = ((cmd_args) as *mut u32);
                rc = cam_cpas_hw_csid_process_resume(((hw_priv) as *mut cam_hw_info), (*(csid_idx)));
                break '__kf_sw_1;
            }
        },
        20 => '__kf_sw_1: {
            {
                let mut tpg_mux_sel: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                if (((4u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4911 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                tpg_mux_sel = ((cmd_args) as *mut u32);
                rc = cam_cpas_hw_enable_tpg_mux_sel(((hw_priv) as *mut cam_hw_info), (*(tpg_mux_sel)));
                break '__kf_sw_1;
            }
        },
        19 => '__kf_sw_1: {
            {
                let mut enable: *mut bool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool);
                if (((1u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4925 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                enable = ((cmd_args) as *mut bool);
                rc = cam_cpas_hw_enable_domain_id_clks(((hw_priv) as *mut cam_hw_info), (*(enable)));
                break '__kf_sw_1;
            }
        },
        21 => '__kf_sw_1: {
            {
                let mut info: *mut cam_req_mgr_dump_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_dump_info);
                if (((32u64)) != (((arg_size) as u64))) {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4938 as i32), ((b"cmd_type %d, size mismatch %d\0".as_ptr()) as *const u8), cmd_type, arg_size);
 };
                    break '__kf_sw_1;
                }
                info = ((cmd_args) as *mut cam_req_mgr_dump_info);
                rc = cam_cpas_dump_state_monitor_array_info(((hw_priv) as *mut cam_hw_info), info);
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_process_cmd\0".as_ptr()) as *const u8), (4947 as i32), ((b"CPAS HW command not valid =%d\0".as_ptr()) as *const u8), cmd_type);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 4954
unsafe extern "C" fn cam_cpas_util_client_setup(mut cpas_hw: *mut cam_hw_info) -> i32 {
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((43 as i32)))) { break '__kf_loop_1; }
            {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                __mutex_init((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((i) as isize))) as *mut mutex), ((b"&cpas_core->client_mutex[i]\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
        }
    }
    return (0 as i32);
}

// source line 4966
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_util_client_cleanup(mut cpas_hw: *mut cam_hw_info) -> i32 {
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((43 as i32)))) { break '__kf_loop_1; }
            if ((!((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((i) as isize))).is_null()) && (((((*((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((i) as isize)))).registered) as i32)) != 0)) {
                cam_cpas_hw_unregister_client(cpas_hw, ((i) as u32));
            }
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } });
            (*((((&raw mut (*(cpas_core)).cpas_client)) as *mut *mut cam_cpas_client)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_client);
            mutex_destroy((((((((&raw mut (*(cpas_core)).client_mutex)) as *mut mutex)).wrapping_offset((i) as isize))) as *mut mutex));
        }
    }
    return (0 as i32);
}

// source line 4984
unsafe extern "C" fn cam_cpas_util_get_internal_ops(mut pdev: *mut platform_device, mut hw_intf: *mut cam_hw_intf, mut internal_ops: *mut cam_cpas_internal_ops) -> i32 {
    let mut of_node: *mut device_node = ((*(pdev)).dev).of_node;
    let mut rc: i32 = 0 as i32;
    let mut compat_str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    rc = of_property_read_string_index(((of_node) as *const device_node), ((b"arch-compat\0".as_ptr()) as *const u8), (0 as i32), (((&raw mut (compat_str))) as *mut *const u8));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_get_internal_ops\0".as_ptr()) as *const u8), (4994 as i32), ((b"failed to get arch-compat rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if !(strnstr(compat_str, ((b"camss_top\0".as_ptr()) as *const u8), strlen(compat_str))).is_null() {
        (*(hw_intf)).hw_type = (((1 as i32)) as u32);
        rc = cam_camsstop_get_internal_ops(internal_ops);
    } else {
        if !(strnstr(compat_str, ((b"cpas_top\0".as_ptr()) as *const u8), strlen(compat_str))).is_null() {
            (*(hw_intf)).hw_type = (0 as u32);
            rc = cam_cpastop_get_internal_ops(internal_ops);
        } else {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_get_internal_ops\0".as_ptr()) as *const u8), (5005 as i32), ((b"arch-compat %s not supported\0".as_ptr()) as *const u8), compat_str);
 };
            rc = ((22 as i32)).wrapping_neg();
        }
    }
    return rc;
}

// source line 5012
unsafe extern "C" fn cam_cpas_util_create_debugfs(mut cpas_core: *mut cam_cpas) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dbgfileptr: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_end: {
        rc = (0 as i32);
        dbgfileptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        if (!(cam_debugfs_available())) {
            return (0 as i32);
        }
        rc = cam_debugfs_create_subdir(((b"cpas\0".as_ptr()) as *const u8), (((&raw mut (dbgfileptr))) as *mut *mut dentry));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_util_create_debugfs\0".as_ptr()) as *const u8), (5022 as i32), ((b"DebugFS could not create directory!\0".as_ptr()) as *const u8));
 };
            rc = ((2 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(cpas_core)).dentry = dbgfileptr;
        debugfs_create_bool(((b"ahb_bus_scaling_disable\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(cpas_core)).dentry, (((&raw mut (*(cpas_core)).ahb_bus_scaling_disable)) as *mut bool));
        debugfs_create_bool(((b"full_state_dump\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(cpas_core)).dentry, (((&raw mut (*(cpas_core)).full_state_dump)) as *mut bool));
        debugfs_create_bool(((b"smart_qos_dump\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(cpas_core)).dentry, (((&raw mut (*(cpas_core)).smart_qos_dump)) as *mut bool));
        debugfs_create_bool(((b"force_hlos_drv\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(cpas_core)).dentry, (((&raw mut (*(cpas_core)).force_hlos_drv)) as *mut bool));
        debugfs_create_bool(((b"force_cesta_sw_client\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(cpas_core)).dentry, (((&raw mut (*(cpas_core)).force_cesta_sw_client)) as *mut bool));
        debugfs_create_bool(((b"force_core_secure\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(cpas_core)).dentry, (((&raw mut (*(cpas_core)).force_core_secure)) as *mut bool));
    } // label: end
    return rc;
    0 as i32
}

// source line 5051
unsafe extern "C" fn cam_cpas_kobj_to_cpas_hw(mut kobj: *mut kobject) -> *mut cam_hw_info {
    return (*({ {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cpas_kobj_map) })).cpas_hw;
}

// source line 5056
unsafe extern "C" fn cam_cpas_sysfs_get_subparts_info(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut len: i32 = (0 as i32);
    let mut cpas_hw: *mut cam_hw_info = cam_cpas_kobj_to_cpas_hw(kobj);
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut sysfs_info: *mut cam_cpas_sysfs_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_sysfs_info);
    mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    sysfs_info = (((&raw mut (*(soc_private)).sysfs_info)) as *mut cam_cpas_sysfs_info);
    { let __old = len; let __nv = __old.wrapping_add(scnprintf(buf, (4096 as u64), ((b"num_ifes: 0x%x, 0x%x\nnum_ife_lites: 0x%x, 0x%x\nnum_sfes: 0x%x, 0x%x\nnum_custom: 0x%x, 0x%x\n\0".as_ptr()) as *const u8), (*((((&raw mut (*(sysfs_info)).num_ifes)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(sysfs_info)).num_ifes)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(sysfs_info)).num_ife_lites)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(sysfs_info)).num_ife_lites)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(sysfs_info)).num_sfes)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(sysfs_info)).num_sfes)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(sysfs_info)).num_custom)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(sysfs_info)).num_custom)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))); len = __nv; __nv };
    if ((((len) as u64)) >= ((4096 as u64))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_sysfs_get_subparts_info\0".as_ptr()) as *const u8), (5087 as i32), ((b"camera subparts info sysfs string is truncated, len: %d\0".as_ptr()) as *const u8), len);
 };
        mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
        return ((((75 as i32)).wrapping_neg()) as i64);
    }
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    return ((len) as i64);
}

// source line 5099
unsafe extern "C" fn cam_cpas_hw_kobj_release(mut kobj: *mut kobject) {
    { if core::hint::unlikely((((((debug_mdl) & ((4 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (2 as i32), (4 as i32), ((b"cam_cpas_hw_kobj_release\0".as_ptr()) as *const u8), (5101 as i32), ((b"Release kobj\0".as_ptr()) as *const u8));
 };
}
 };
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((({ {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cpas_kobj_map) }) as *const core::ffi::c_void)); } } else { { kvfree((({ {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cpas_kobj_map) }) as *const core::ffi::c_void)); } });
}

// source line 5110
unsafe extern "C" fn cam_cpas_remove_sysfs(mut cpas_hw: *mut cam_hw_info) {
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
    sysfs_remove_file(((*(soc_private)).sysfs_info).kobj, (((((&raw mut (cam_subparts_info_attribute).attr)) as *mut attribute)) as *const attribute));
    kobject_put(((*(soc_private)).sysfs_info).kobj);
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
}

// source line 5122
unsafe extern "C" fn cam_cpas_create_sysfs(mut cpas_hw: *mut cam_hw_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut kobj_camera: *mut cam_cpas_kobj_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_kobj_map);
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        rc = (0 as i32);
        kobj_camera = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_kobj_map);
        soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
        mutex_lock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
        soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
        kobj_camera = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((72u64), (3264 as u32), ((b"cam_cpas_create_sysfs\0".as_ptr()) as *const u8), (5131 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((72u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((72u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_cpas_kobj_map);
        if (!(!(kobj_camera).is_null())) {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_create_sysfs\0".as_ptr()) as *const u8), (5133 as i32), ((b"failed to allocate memory for kobj_camera\0".as_ptr()) as *const u8));
 };
            mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
            return ((12 as i32)).wrapping_neg();
        }
        kobject_init((((&raw mut (*(kobj_camera)).base_kobj)) as *mut kobject), (((((&raw mut (kobj_cam_cpas_hw_type))) as *mut kobj_type)) as *const kobj_type));
        (*(kobj_camera)).cpas_hw = cpas_hw;
        ((*(soc_private)).sysfs_info).kobj = (((&raw mut (*(kobj_camera)).base_kobj)) as *mut kobject);
        rc = kobject_add((((&raw mut (*(kobj_camera)).base_kobj)) as *mut kobject), kernel_kobj, ((b"%s\0".as_ptr()) as *const u8), ((b"camera\0".as_ptr()) as *mut u8));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_create_sysfs\0".as_ptr()) as *const u8), (5144 as i32), ((b"failed to add camera entry in sysfs\0".as_ptr()) as *const u8));
 };
            break '__lbl_end;
        }
        rc = sysfs_create_file((((&raw mut (*(kobj_camera)).base_kobj)) as *mut kobject), (((((&raw mut (cam_subparts_info_attribute).attr)) as *mut attribute)) as *const attribute));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_create_sysfs\0".as_ptr()) as *const u8), (5151 as i32), ((b"failed to create subparts_info file, rc: %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_end;
        }
        mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
        return (0 as i32);
    } // label: end
    kobject_put((((&raw mut (*(kobj_camera)).base_kobj)) as *mut kobject));
    mutex_unlock((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 5163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_hw_probe(mut pdev: *mut platform_device, mut hw_intf: *mut *mut cam_hw_intf) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut cpas_hw_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    let mut soc_private: *mut cam_cpas_private_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_private_soc);
    let mut internal_ops: *mut cam_cpas_internal_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas_internal_ops);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _wq: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__7: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_release_mem: {
        '__lbl_release_workq: {
            '__lbl_sysfs_fail: {
                '__lbl_deinit_platform_res: {
                    '__lbl_client_cleanup: {
                        '__lbl_ahb_cleanup: {
                            '__lbl_axi_cleanup: {
                                '__lbl_remove_default_vote: {
                                    '__lbl_disable_soc_res: {
                                        rc = (0 as i32);
                                        cpas_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
                                        cpas_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
                                        cpas_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
                                        cpas_hw_intf = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((120u64), (3264 as u32), ((b"cam_cpas_hw_probe\0".as_ptr()) as *const u8), (5174 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_hw_intf);
                                        if (!(!(cpas_hw_intf).is_null())) {
                                            return ((12 as i32)).wrapping_neg();
                                        }
                                        cpas_hw = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((3408u64), (3264 as u32), ((b"cam_cpas_hw_probe\0".as_ptr()) as *const u8), (5178 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_hw_info);
                                        if (!(!(cpas_hw).is_null())) {
                                            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cpas_hw_intf) as *const core::ffi::c_void)); } } else { { kvfree(((cpas_hw_intf) as *const core::ffi::c_void)); } });
                                            return ((12 as i32)).wrapping_neg();
                                        }
                                        cpas_core = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((150880u64), (3264 as u32), ((b"cam_cpas_hw_probe\0".as_ptr()) as *const u8), (5184 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((150880u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((150880u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } })) as *mut cam_cpas);
                                        if (!(!(cpas_core).is_null())) {
                                            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cpas_hw) as *const core::ffi::c_void)); } } else { { kvfree(((cpas_hw) as *const core::ffi::c_void)); } });
                                            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cpas_hw_intf) as *const core::ffi::c_void)); } } else { { kvfree(((cpas_hw_intf) as *const core::ffi::c_void)); } });
                                            return ((12 as i32)).wrapping_neg();
                                        }
                                        {
                                            i = (0 as i32);
                                            let mut __kf_first_1: bool = true;
                                            '__kf_loop_1: loop {
                                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                                if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                                                (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset((i) as isize)) = ((1 as i32)).wrapping_neg();
                                            }
                                        }
                                        (*(cpas_hw_intf)).hw_priv = ((cpas_hw) as *mut core::ffi::c_void);
                                        (*(cpas_hw)).core_info = ((cpas_core) as *mut core::ffi::c_void);
                                        (*(cpas_hw)).hw_state = (0 as u32);
                                        ((*(cpas_hw)).soc_info).pdev = pdev;
                                        ((*(cpas_hw)).soc_info).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                                        ((*(cpas_hw)).soc_info).dev_name = (*(pdev)).name;
                                        (*(cpas_hw)).open_count = (0 as u32);
                                        (*(cpas_core)).ahb_bus_scaling_disable = ((0 as i32)) != 0;
                                        (*(cpas_core)).full_state_dump = ((0 as i32)) != 0;
                                        (*(cpas_core)).smart_qos_dump = ((0 as i32)) != 0;
                                        (*(cpas_core)).force_core_secure = ((0 as i32)) != 0;
                                        atomic64_set((((&raw mut (*(cpas_core)).monitor_head)) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
                                        {
                                            __mutex_init((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex), ((b"&cpas_hw->hw_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                                        }
                                        {
                                            spinlock_check((((&raw mut (*(cpas_hw)).hw_lock)) as *mut spinlock));
                                            (*((((&raw mut (*(cpas_hw)).hw_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                                        }
                                        init_completion((((&raw mut (*(cpas_hw)).hw_complete)) as *mut completion));
                                        ((*(cpas_hw_intf)).hw_ops).get_hw_caps = Some(cam_cpas_hw_get_hw_info);
                                        ((*(cpas_hw_intf)).hw_ops).init = Some(cam_cpas_hw_init);
                                        ((*(cpas_hw_intf)).hw_ops).deinit = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32) -> i32>::None);
                                        ((*(cpas_hw_intf)).hw_ops).reset = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32) -> i32>::None);
                                        ((*(cpas_hw_intf)).hw_ops).reserve = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32) -> i32>::None);
                                        ((*(cpas_hw_intf)).hw_ops).release = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32) -> i32>::None);
                                        ((*(cpas_hw_intf)).hw_ops).start = Some(cam_cpas_hw_start);
                                        ((*(cpas_hw_intf)).hw_ops).stop = Some(cam_cpas_hw_stop);
                                        ((*(cpas_hw_intf)).hw_ops).read = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32) -> i32>::None);
                                        ((*(cpas_hw_intf)).hw_ops).write = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u32) -> i32>::None);
                                        ((*(cpas_hw_intf)).hw_ops).process_cmd = Some(cam_cpas_hw_process_cmd);
                                        (*(cpas_core)).work_queue = { { let mut _res__5: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = alloc_workqueue_noprof(((b"cam-cpas\0".as_ptr()) as *const u8), (((10 as i32)) as u32), (5 as i32));
    {
    }
} else {
    _res__5 = alloc_workqueue_noprof(((b"cam-cpas\0".as_ptr()) as *const u8), (((10 as i32)) as u32), (5 as i32));
}
_res__5 } };
                                        if (!(!((*(cpas_core)).work_queue).is_null())) {
                                            rc = ((12 as i32)).wrapping_neg();
                                            break '__lbl_release_mem;
                                        }
                                        internal_ops = (((&raw mut (*(cpas_core)).internal_ops)) as *mut cam_cpas_internal_ops);
                                        rc = cam_cpas_util_get_internal_ops(pdev, cpas_hw_intf, internal_ops);
                                        if (rc) != 0 {
                                            break '__lbl_release_workq;
                                        }
                                        rc = cam_cpas_soc_init_resources((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), (*(internal_ops)).handle_irq, cpas_hw);
                                        if (rc) != 0 {
                                            break '__lbl_release_workq;
                                        }
                                        soc_private = ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc);
                                        rc = cam_cpas_create_sysfs(cpas_hw);
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_probe\0".as_ptr()) as *const u8), (5247 as i32), ((b"Failed to create sysfs entries, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                            break '__lbl_sysfs_fail;
                                        }
                                        (*(cpas_core)).num_clients = (*(soc_private)).num_clients;
                                        atomic_set((((&raw mut (*(cpas_core)).soc_access_count)) as *mut atomic_t), (0 as i32));
                                        {
                                            __init_waitqueue_head((((&raw mut (*(cpas_core)).soc_access_count_wq)) as *mut wait_queue_head), ((b"&cpas_core->soc_access_count_wq\0".as_ptr()) as *const u8), (((&raw mut (__key__7))) as *mut lock_class_key));
                                        }
                                        if ((*(internal_ops)).setup_regbase).is_some() {
                                            rc = (((*(internal_ops)).setup_regbase).unwrap_unchecked())((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), (((&raw mut (*(cpas_core)).regbase_index)) as *mut i32), (8 as i32));
                                            if (rc) != 0 {
                                                break '__lbl_deinit_platform_res;
                                            }
                                        }
                                        rc = cam_cpas_util_client_setup(cpas_hw);
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_probe\0".as_ptr()) as *const u8), (5264 as i32), ((b"failed in client setup, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                                            break '__lbl_deinit_platform_res;
                                        }
                                        rc = cam_cpas_util_register_bus_client((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), ((*(((*(cpas_hw)).soc_info).pdev)).dev).of_node, (((&raw mut (*(cpas_core)).ahb_bus_client)) as *mut cam_cpas_bus_client));
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_probe\0".as_ptr()) as *const u8), (5272 as i32), ((b"failed in ahb setup, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                                            break '__lbl_client_cleanup;
                                        }
                                        rc = cam_cpas_util_axi_setup(cpas_core, (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info));
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_probe\0".as_ptr()) as *const u8), (5278 as i32), ((b"failed in axi setup, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                                            break '__lbl_ahb_cleanup;
                                        }
                                        if (!(cam_vmrm_no_register_read_on_bind())) {
                                            rc = cam_cpas_util_vote_default_ahb_axi(cpas_hw, (1 as i32));
                                            if (rc) != 0 {
                                                break '__lbl_axi_cleanup;
                                            }
                                            rc = cam_cpas_soc_enable_resources((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), ((*(cpas_hw)).soc_info).lowest_clk_level);
                                            if (rc) != 0 {
                                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_probe\0".as_ptr()) as *const u8), (5291 as i32), ((b"failed in soc_enable_resources, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                                                break '__lbl_remove_default_vote;
                                            }
                                        }
                                        if ((*(internal_ops)).get_hw_info).is_some() {
                                            rc = (((*(internal_ops)).get_hw_info).unwrap_unchecked())(cpas_hw, (((&raw mut (*(cpas_core)).hw_caps)) as *mut cam_cpas_hw_caps));
                                            if (rc) != 0 {
                                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_probe\0".as_ptr()) as *const u8), (5299 as i32), ((b"failed in get_hw_info, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                                                break '__lbl_disable_soc_res;
                                            }
                                        } else {
                                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_probe\0".as_ptr()) as *const u8), (5303 as i32), ((b"Invalid get_hw_info\0".as_ptr()) as *const u8));
 };
                                            break '__lbl_disable_soc_res;
                                        }
                                        rc = cam_cpas_hw_init((*(cpas_hw_intf)).hw_priv, (((((&raw mut (*(cpas_core)).hw_caps)) as *mut cam_cpas_hw_caps)) as *mut core::ffi::c_void), (((308u64)) as u32));
                                        if (rc) != 0 {
                                            break '__lbl_disable_soc_res;
                                        }
                                        rc = cam_get_subpart_info((((&raw mut (*(soc_private)).part_info)) as *mut u32), (((1 as i32)) as u32));
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_probe\0".as_ptr()) as *const u8), (5316 as i32), ((b"Failed to get subpart_info, rc = %d\0".as_ptr()) as *const u8), rc);
 };
                                            break '__lbl_disable_soc_res;
                                        }
                                        if (!(cam_vmrm_no_register_read_on_bind())) {
                                            rc = cam_cpas_soc_disable_resources((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)) != 0, ((1 as i32)) != 0);
                                            if (rc) != 0 {
                                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_probe\0".as_ptr()) as *const u8), (5328 as i32), ((b"failed in soc_disable_resources, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                                                break '__lbl_remove_default_vote;
                                            }
                                            rc = cam_cpas_util_vote_default_ahb_axi(cpas_hw, (0 as i32));
                                            if (rc) != 0 {
                                                break '__lbl_axi_cleanup;
                                            }
                                        }
                                        rc = cam_cpas_util_create_debugfs(cpas_core);
                                        if core::hint::unlikely((rc) != 0) {
                                            { cam_print_log((3 as i32), (2 as i32), (2 as i32), ((b"cam_cpas_hw_probe\0".as_ptr()) as *const u8), (5339 as i32), ((b"failed to create cpas debugfs rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                        }
                                        (*(hw_intf)) = cpas_hw_intf;
                                        return (0 as i32);
                                    } // label: disable_soc_res
                                    if (!(cam_vmrm_no_register_read_on_bind())) {
                                        cam_cpas_soc_disable_resources((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)) != 0, ((1 as i32)) != 0);
                                    }
                                } // label: remove_default_vote
                                if (!(cam_vmrm_no_register_read_on_bind())) {
                                    cam_cpas_util_vote_default_ahb_axi(cpas_hw, (0 as i32));
                                }
                            } // label: axi_cleanup
                            cam_cpas_util_axi_cleanup(cpas_core, (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info));
                        } // label: ahb_cleanup
                        cam_cpas_util_unregister_bus_client((((&raw mut (*(cpas_core)).ahb_bus_client)) as *mut cam_cpas_bus_client));
                    } // label: client_cleanup
                    cam_cpas_util_client_cleanup(cpas_hw);
                    cam_cpas_node_tree_cleanup(cpas_core, ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc));
                } // label: deinit_platform_res
                cam_cpas_remove_sysfs(cpas_hw);
            } // label: sysfs_fail
            cam_cpas_soc_deinit_resources((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info));
        } // label: release_workq
        { let mut _wq: *mut workqueue_struct = (*(cpas_core)).work_queue;
__flush_workqueue(_wq);
 };
        destroy_workqueue((*(cpas_core)).work_queue);
    } // label: release_mem
    mutex_destroy((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cpas_core) as *const core::ffi::c_void)); } } else { { kvfree(((cpas_core) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cpas_hw) as *const core::ffi::c_void)); } } else { { kvfree(((cpas_hw) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cpas_hw_intf) as *const core::ffi::c_void)); } } else { { kvfree(((cpas_hw_intf) as *const core::ffi::c_void)); } });
    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_probe\0".as_ptr()) as *const u8), (5369 as i32), ((b"failed in hw probe\0".as_ptr()) as *const u8));
 };
    return rc;
    0 as i32
}

// source line 5373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_hw_remove(mut cpas_hw_intf: *mut cam_hw_intf) -> i32 {
    let mut cpas_hw: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut cpas_core: *mut cam_cpas = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cpas);
    if (!(!(cpas_hw_intf).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_remove\0".as_ptr()) as *const u8), (5379 as i32), ((b"cpas interface not initialized\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cpas_hw = (((*(cpas_hw_intf)).hw_priv) as *mut cam_hw_info);
    cpas_core = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    if (((*(cpas_hw)).hw_state) == ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_hw_remove\0".as_ptr()) as *const u8), (5387 as i32), ((b"cpas hw is in power up state\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cam_cpas_remove_sysfs(cpas_hw);
    cam_cpas_util_axi_cleanup(cpas_core, (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info));
    cam_cpas_node_tree_cleanup(cpas_core, ((((*(cpas_hw)).soc_info).soc_private) as *mut cam_cpas_private_soc));
    cam_cpas_util_unregister_bus_client((((&raw mut (*(cpas_core)).ahb_bus_client)) as *mut cam_cpas_bus_client));
    cam_cpas_util_client_cleanup(cpas_hw);
    cam_cpas_soc_deinit_resources((((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info));
    (*(cpas_core)).dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    { let mut _wq: *mut workqueue_struct = (*(cpas_core)).work_queue;
__flush_workqueue(_wq);
 };
    destroy_workqueue((*(cpas_core)).work_queue);
    mutex_destroy((((&raw mut (*(cpas_hw)).hw_mutex)) as *mut mutex));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cpas_core) as *const core::ffi::c_void)); } } else { { kvfree(((cpas_core) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cpas_hw) as *const core::ffi::c_void)); } } else { { kvfree(((cpas_hw) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((cpas_hw_intf) as *const core::ffi::c_void)); } } else { { kvfree(((cpas_hw_intf) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

