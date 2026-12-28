// ===========================================================================
// LAYER 1: Module Core Logic — cam_camsstop_hw
// Source: qcom/opensource/camera-kernel/drivers/cam_cpas/camss_top/cam_camsstop_hw.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 11
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_camsstop_get_hw_info(mut cpas_hw: *mut cam_hw_info, mut hw_caps: *mut cam_cpas_hw_caps) -> i32 {
    let mut cpas_core: *mut cam_cpas = (((*(cpas_hw)).core_info) as *mut cam_cpas);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cpas_hw)).soc_info)) as *mut cam_hw_soc_info);
    let mut reg_indx: i32 = (*((((&raw mut (*(cpas_core)).regbase_index)) as *mut i32)).wrapping_offset(((2 as i32)) as isize));
    let mut reg_value: u32 = 0 as u32;
    if ((reg_indx) == (((1 as i32)).wrapping_neg())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(hw_caps)).camera_family = (((1 as i32)) as u32);
    reg_value = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((reg_indx) as isize))).mem_base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void));
    ((*(hw_caps)).camera_version).major = ((((reg_value) & ((4026531840 as u32)))) >> (((28 as i32)) as u32));
    ((*(hw_caps)).camera_version).minor = ((((reg_value) & ((((268369920 as i32)) as u32)))) >> (((16 as i32)) as u32));
    ((*(hw_caps)).camera_version).incr = ((reg_value) & ((((65535 as i32)) as u32)));
    { if core::hint::unlikely((((((debug_mdl) & ((1024 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (10 as i32), (4 as i32), ((b"cam_camsstop_get_hw_info\0".as_ptr()) as *const u8), (34 as i32), ((b"Family %d, version %d.%d.%d\0".as_ptr()) as *const u8), (*(hw_caps)).camera_family, ((*(hw_caps)).camera_version).major, ((*(hw_caps)).camera_version).minor, ((*(hw_caps)).camera_version).incr);
 };
}
 };
    return (0 as i32);
}

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_camsstop_setup_regbase_indices(mut soc_info: *mut cam_hw_soc_info, mut regbase_index: *mut i32, mut num_reg_map: i32) -> i32 {
    let mut index: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    if ((num_reg_map) > ((8 as i32))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_camsstop_setup_regbase_indices\0".as_ptr()) as *const u8), (46 as i32), ((b"invalid num_reg_map=%d\0".as_ptr()) as *const u8), num_reg_map);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(soc_info)).num_mem_block) > ((((8 as i32)) as u32))) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_camsstop_setup_regbase_indices\0".as_ptr()) as *const u8), (52 as i32), ((b"invalid num_mem_block=%d\0".as_ptr()) as *const u8), (*(soc_info)).num_mem_block);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_common_util_get_string_index((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8), (*(soc_info)).num_mem_block, ((b"cam_camss\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
    if ((((rc) == ((0 as i32)))) && (((index) < (((num_reg_map) as u32))))) {
        (*(regbase_index).wrapping_offset(((2 as i32)) as isize)) = ((index) as i32);
    } else {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_camsstop_setup_regbase_indices\0".as_ptr()) as *const u8), (61 as i32), ((b"regbase not found for CAM_CPAS_REG_CAMSS\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 68
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_camsstop_get_internal_ops(mut internal_ops: *mut cam_cpas_internal_ops) -> i32 {
    if (!(!(internal_ops).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_camsstop_get_internal_ops\0".as_ptr()) as *const u8), (71 as i32), ((b"invalid NULL param\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(internal_ops)).get_hw_info = Some(cam_camsstop_get_hw_info);
    (*(internal_ops)).init_hw_version = (Option::<unsafe extern "C" fn(*mut cam_hw_info, *mut cam_cpas_hw_caps) -> i32>::None);
    (*(internal_ops)).handle_irq = (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None);
    (*(internal_ops)).setup_regbase = Some(cam_camsstop_setup_regbase_indices);
    (*(internal_ops)).power_on = (Option::<unsafe extern "C" fn(*mut cam_hw_info) -> i32>::None);
    (*(internal_ops)).power_off = (Option::<unsafe extern "C" fn(*mut cam_hw_info) -> i32>::None);
    (*(internal_ops)).setup_qos_settings = (Option::<unsafe extern "C" fn(*mut cam_hw_info, u32) -> i32>::None);
    (*(internal_ops)).print_poweron_settings = (Option::<unsafe extern "C" fn(*mut cam_hw_info) -> i32>::None);
    (*(internal_ops)).qchannel_handshake = (Option::<unsafe extern "C" fn(*mut cam_hw_info, bool, bool) -> i32>::None);
    (*(internal_ops)).set_tpg_mux_sel = (Option::<unsafe extern "C" fn(*mut cam_hw_info, u32) -> i32>::None);
    (*(internal_ops)).handle_reset_res_control = (Option::<unsafe extern "C" fn(*mut cam_hw_info) -> i32>::None);
    return (0 as i32);
}

