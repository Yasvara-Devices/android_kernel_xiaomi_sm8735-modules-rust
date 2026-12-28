// ===========================================================================
// LAYER 1: Module Core Logic — cam_vfe_top_ver3
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/vfe_hw/vfe_top/cam_vfe_top_ver3.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 34
unsafe extern "C" fn cam_vfe_top_ver3_get_path_port_map(mut top_priv: *mut cam_vfe_top_ver3_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut arg: *mut cam_isp_hw_path_port_map = ((cmd_args) as *mut cam_isp_hw_path_port_map);
    let mut hw_info: *mut cam_vfe_top_ver3_hw_info = ((*(top_priv)).common_data).hw_info;
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_info)).num_path_port_map))) { break '__kf_loop_1; }
            (*((((((((&raw mut (*(arg)).entry)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((((((&raw mut (*(hw_info)).path_port_map)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            (*((((((((&raw mut (*(arg)).entry)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((((((&raw mut (*(hw_info)).path_port_map)) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        }
    }
    (*(arg)).num_entries = (*(hw_info)).num_path_port_map;
    return (0 as i32);
}

// source line 50
unsafe extern "C" fn cam_vfe_top_ver3_mux_get_base(mut top_priv: *mut cam_vfe_top_ver3_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut size: u32 = (0 as u32);
    let mut mem_base: u32 = (0 as u32);
    let mut cdm_args: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    if ((((arg_size) as u64)) != ((56u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_mux_get_base\0".as_ptr()) as *const u8), (59 as i32), ((b"Error, Invalid cmd size\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((!(!(cdm_args).is_null()))) || ((!(!((*(cdm_args)).res).is_null()))))) || ((!(!(top_priv).is_null()))))) || ((!(!(((*(top_priv)).top_common).soc_info).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_mux_get_base\0".as_ptr()) as *const u8), (65 as i32), ((b"Error, Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (((*((*(cdm_args)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_mux_get_base\0".as_ptr()) as *const u8), (73 as i32), ((b"Invalid CDM ops\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    size = (((*(cdm_util_ops)).cdm_required_size_changebase).unwrap_unchecked())();
    if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(cdm_args)).cmd).size)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_mux_get_base\0".as_ptr()) as *const u8), (81 as i32), ((b"buf size:%d is not sufficient, expected: %d\0".as_ptr()) as *const u8), ((*(cdm_args)).cmd).size, size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mem_base = (if (((!(!(((*(top_priv)).top_common).soc_info).is_null()))) || ((((0 as u32)) >= ((*(((*(top_priv)).top_common).soc_info)).num_reg_map)))) { ((((1 as i32)).wrapping_neg()) as u32) } else { ((*((((&raw mut (*(((*(top_priv)).top_common).soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_cam_base });
    if ((mem_base) == (((((1 as i32)).wrapping_neg()) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_mux_get_base\0".as_ptr()) as *const u8), (89 as i32), ((b"failed to get mem_base, index: %d num_reg_map: %u\0".as_ptr()) as *const u8), (0 as i32), (*(((*(top_priv)).top_common).soc_info)).num_reg_map);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver3_mux_get_base\0".as_ptr()) as *const u8), (93 as i32), ((b"core %d mem_base 0x%x\0".as_ptr()) as *const u8), (*(((*(top_priv)).top_common).soc_info)).index, mem_base);
 };
}
 };
    (((*(cdm_util_ops)).cdm_write_changebase).unwrap_unchecked())(((*(cdm_args)).cmd).cmd_buf_addr, mem_base);
    ((*(cdm_args)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    return (0 as i32);
}

// source line 102
unsafe extern "C" fn cam_vfe_top_fs_update(mut top_priv: *mut cam_vfe_top_ver3_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut cmd_update: *mut cam_vfe_fe_update_args = ((cmd_args) as *mut cam_vfe_fe_update_args);
    if ((*((*(cmd_update)).node_res)).process_cmd).is_some() {
        return (((*((*(cmd_update)).node_res)).process_cmd).unwrap_unchecked())((*(cmd_update)).node_res, (((22 as i32)) as u32), cmd_args, arg_size);
    }
    return (0 as i32);
}

// source line 115
unsafe extern "C" fn cam_vfe_top_ver3_dump_info(mut top_priv: *mut cam_vfe_top_ver3_priv, mut cmd_type: u32) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = ((*(top_priv)).top_common).soc_info;
    if (!(!(soc_info).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_dump_info\0".as_ptr()) as *const u8), (121 as i32), ((b"Null soc_info\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        57 => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_vfe_top_ver3_dump_info\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_vfe_top_ver3_dump_info\0".as_ptr()) as *const u8), (128 as i32), ((b"VFE%d src_clk_rate:%luHz\0".as_ptr()) as *const u8), (*(soc_info)).index, ((*(soc_info)).applied_src_clk_rates).sw_client);
 };
 };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_dump_info\0".as_ptr()) as *const u8), (131 as i32), ((b"cmd_type: %u not supported\0".as_ptr()) as *const u8), cmd_type);
 };
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 139
unsafe extern "C" fn cam_vfe_top_ver3_blanking_update(mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut blanking_config: *mut cam_isp_blanking_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_blanking_config);
    let mut node_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    blanking_config = ((cmd_args) as *mut cam_isp_blanking_config);
    node_res = (*(blanking_config)).node_res;
    if (!(!(node_res).is_null())) {
        { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_vfe_top_ver3_blanking_update\0".as_ptr()) as *const u8), (150 as i32), ((b"Invalid input res %pK\0".as_ptr()) as *const u8), node_res);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(node_res)).process_cmd).is_some())) {
        { cam_print_log((3 as i32), (25 as i32), (1 as i32), ((b"cam_vfe_top_ver3_blanking_update\0".as_ptr()) as *const u8), (156 as i32), ((b"Invalid input res process_cmd %pK\0".as_ptr()) as *const u8), (*(node_res)).process_cmd);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (((*(node_res)).process_cmd).unwrap_unchecked())(node_res, cmd_type, cmd_args, arg_size);
}

// source line 164
unsafe extern "C" fn cam_vfe_core_config_control(mut top_priv: *mut cam_vfe_top_ver3_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut core_config: *mut cam_vfe_core_config_args = ((cmd_args) as *mut cam_vfe_core_config_args);
    if ((*((*(core_config)).node_res)).process_cmd).is_some() {
        return (((*((*(core_config)).node_res)).process_cmd).unwrap_unchecked())((*(core_config)).node_res, (((25 as i32)) as u32), cmd_args, arg_size);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 177
unsafe extern "C" fn cam_vfe_top_ver3_mux_get_reg_update(mut top_priv: *mut cam_vfe_top_ver3_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut cmd_update: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    if ((*((*(cmd_update)).res)).process_cmd).is_some() {
        return (((*((*(cmd_update)).res)).process_cmd).unwrap_unchecked())((*(cmd_update)).res, (((3 as i32)) as u32), cmd_args, arg_size);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 190
unsafe extern "C" fn cam_vfe_top_wait_comp_event(mut top_priv: *mut cam_vfe_top_ver3_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut size: u32 = (0 as u32);
    let mut cdm_args: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    if ((((arg_size) as u64)) != ((56u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_wait_comp_event\0".as_ptr()) as *const u8), (199 as i32), ((b"Error, Invalid arg size = %d expected = %d\0".as_ptr()) as *const u8), arg_size, (56u64));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((!(!(cdm_args).is_null()))) || ((!(!((*(cdm_args)).res).is_null()))))) || ((!(!(top_priv).is_null()))))) || ((!(!(((*(top_priv)).top_common).soc_info).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_wait_comp_event\0".as_ptr()) as *const u8), (205 as i32), ((b"Error, Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (((*((*(cdm_args)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_wait_comp_event\0".as_ptr()) as *const u8), (213 as i32), ((b"Invalid CDM ops\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    size = (((*(cdm_util_ops)).cdm_required_size_comp_wait).unwrap_unchecked())();
    if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(cdm_args)).cmd).size)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_wait_comp_event\0".as_ptr()) as *const u8), (221 as i32), ((b"buf size:%d is not sufficient, expected: %d\0".as_ptr()) as *const u8), ((*(cdm_args)).cmd).size, size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (((*(cdm_util_ops)).cdm_write_wait_comp_event).unwrap_unchecked())(((*(cdm_args)).cmd).cmd_buf_addr, (0 as u32), (((2 as i32)) as u32));
    ((*(cdm_args)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    return (0 as i32);
}

// source line 232
unsafe extern "C" fn cam_vfe_top_add_wait_trigger(mut top_priv: *mut cam_vfe_top_ver3_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut size: u32 = (0 as u32);
    let mut reg_val_pair: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut cdm_args: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut reg_common: *mut cam_vfe_top_ver3_reg_offset_common = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver3_reg_offset_common);
    let mut set_cdm_trigger_event: u32 = 0 as u32;
    if ((((arg_size) as u64)) != ((56u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_add_wait_trigger\0".as_ptr()) as *const u8), (244 as i32), ((b"Error, Invalid arg size = %d expected = %d\0".as_ptr()) as *const u8), arg_size, (56u64));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((!(!(cdm_args).is_null()))) || ((!(!((*(cdm_args)).res).is_null()))))) || ((!(!(top_priv).is_null()))))) || ((!(!(((*(top_priv)).top_common).soc_info).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_add_wait_trigger\0".as_ptr()) as *const u8), (250 as i32), ((b"Error, Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (((*((*(cdm_args)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_add_wait_trigger\0".as_ptr()) as *const u8), (258 as i32), ((b"Invalid CDM ops\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())((((1 as i32)) as u32));
    if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(cdm_args)).cmd).size)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_add_wait_trigger\0".as_ptr()) as *const u8), (266 as i32), ((b"buf size:%d is not sufficient, expected: %d\0".as_ptr()) as *const u8), ((*(cdm_args)).cmd).size, size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(cdm_args)).trigger_cdm_en) as i32)) == ((1 as i32))) {
        set_cdm_trigger_event = (((1 as i32)) as u32);
    } else {
        set_cdm_trigger_event = (0 as u32);
    }
    reg_common = ((*(top_priv)).common_data).common_reg;
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(reg_common)).trigger_cdm_events;
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = set_cdm_trigger_event;
    (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(cdm_args)).cmd).cmd_buf_addr, (((1 as i32)) as u32), (((&raw mut (reg_val_pair))) as *mut u32));
    ((*(cdm_args)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    return (0 as i32);
}

// source line 286
unsafe extern "C" fn cam_vfe_top_ver3_get_data(mut top_priv: *mut cam_vfe_top_ver3_priv, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut res: *mut cam_isp_resource_node = ((cmd_args) as *mut cam_isp_resource_node);
    if ((*(res)).process_cmd).is_some() {
        return (((*(res)).process_cmd).unwrap_unchecked())(res, (((20 as i32)) as u32), cmd_args, arg_size);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 299
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver3_get_hw_caps(mut device_priv: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut vfe_cap_info: *mut cam_vfe_hw_get_hw_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_get_hw_cap);
    let mut vfe_top_prv: *mut cam_vfe_top_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver3_priv);
    let mut vfe_soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    if (((!(!(device_priv).is_null()))) || ((!(!(args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_get_hw_caps\0".as_ptr()) as *const u8), (309 as i32), ((b"Invalid arguments device_priv:%p, args:%p\0".as_ptr()) as *const u8), device_priv, args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    vfe_cap_info = ((args) as *mut cam_vfe_hw_get_hw_cap);
    vfe_top_prv = ((device_priv) as *mut cam_vfe_top_ver3_priv);
    if (!(!(((*(vfe_top_prv)).top_common).soc_info).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_get_hw_caps\0".as_ptr()) as *const u8), (317 as i32), ((b"soc_info is null\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    vfe_soc_private = (((*(((*(vfe_top_prv)).top_common).soc_info)).soc_private) as *mut cam_vfe_soc_private);
    (*(vfe_cap_info)).is_lite = ((if ((((*(vfe_soc_private)).is_ife_lite) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    (*(vfe_cap_info)).incr = ((((*(vfe_top_prv)).top_common).hw_version) & ((((65535 as i32)) as u32)));
    (*(vfe_cap_info)).minor = ((((((*(vfe_top_prv)).top_common).hw_version) >> (((16 as i32)) as u32))) & ((((4095 as i32)) as u32)));
    (*(vfe_cap_info)).major = ((((((*(vfe_top_prv)).top_common).hw_version) >> (((28 as i32)) as u32))) & ((((15 as i32)) as u32)));
    return (0 as i32);
}

// source line 335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver3_init_hw(mut device_priv: *mut core::ffi::c_void, mut init_hw_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut top_priv: *mut cam_vfe_top_ver3_priv = ((device_priv) as *mut cam_vfe_top_ver3_priv);
    let mut common_data: cam_vfe_top_ver3_common_data = (*(top_priv)).common_data;
    ((*(top_priv)).top_common).applied_clk_rate = (0 as u64);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver3_init_hw\0".as_ptr()) as *const u8), (347 as i32), ((b"Enabling clock gating at IFE top\0".as_ptr()) as *const u8));
 };
}
 };
    cam_soc_util_w_mb(((*(top_priv)).top_common).soc_info, (0 as u32), (*((common_data).common_reg)).core_cgc_ovd_0, (0 as u32));
    cam_soc_util_w_mb(((*(top_priv)).top_common).soc_info, (0 as u32), (*((common_data).common_reg)).core_cgc_ovd_1, (0 as u32));
    cam_soc_util_w_mb(((*(top_priv)).top_common).soc_info, (0 as u32), (*((common_data).common_reg)).ahb_cgc_ovd, (0 as u32));
    cam_soc_util_w_mb(((*(top_priv)).top_common).soc_info, (0 as u32), (*((common_data).common_reg)).noc_cgc_ovd, (0 as u32));
    ((*(top_priv)).top_common).hw_version = cam_io_r_mb((((((*((((&raw mut (*(((*(top_priv)).top_common).soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((common_data).common_reg)).hw_version) as isize) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver3_reset(mut device_priv: *mut core::ffi::c_void, mut reset_core_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut top_priv: *mut cam_vfe_top_ver3_priv = ((device_priv) as *mut cam_vfe_top_ver3_priv);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut reg_common: *mut cam_vfe_top_ver3_reg_offset_common = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver3_reg_offset_common);
    let mut reset_reg_args: *mut u32 = ((reset_core_args) as *mut u32);
    let mut reset_reg_val: u32 = 0 as u32;
    if (((!(!(top_priv).is_null()))) || ((!(!(reset_reg_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_reset\0".as_ptr()) as *const u8), (379 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = ((*(top_priv)).top_common).soc_info;
    reg_common = ((*(top_priv)).common_data).common_reg;
    soc_private = (((*(soc_info)).soc_private) as *mut cam_vfe_soc_private);
    if (!(!(soc_private).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_reset\0".as_ptr()) as *const u8), (388 as i32), ((b"Invalid soc_private\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(reset_reg_args))) as i128) {
        0 => '__kf_sw_1: {
            if (!((*(soc_private)).is_ife_lite)) {
                reset_reg_val = (((1 as i32)) as u32);
            } else {
                reset_reg_val = (((2 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            if (!((*(soc_private)).is_ife_lite)) {
                reset_reg_val = (((65536 as i32)) as u32);
            } else {
                reset_reg_val = (((1 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver3_reset\0".as_ptr()) as *const u8), (407 as i32), ((b"reset reg value: 0x%x\0".as_ptr()) as *const u8), reset_reg_val);
 };
}
 };
    if (!((*(soc_private)).is_ife_lite)) {
        cam_io_w_mb((((1 as i32)) as u32), ((((if (((!(!(soc_info).is_null()))) || ((((0 as u32)) >= ((*(soc_info)).num_reg_map)))) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base })) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void));
    } else {
        cam_io_w_mb((((131072 as i32)) as u32), ((((if (((!(!(soc_info).is_null()))) || ((((0 as u32)) >= ((*(soc_info)).num_reg_map)))) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base })) as *mut u8).wrapping_offset(((40 as i32)) as isize) as *mut core::ffi::c_void));
    }
    cam_io_w_mb(reset_reg_val, ((((if (((!(!(soc_info).is_null()))) || ((((0 as u32)) >= ((*(soc_info)).num_reg_map)))) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base })) as *mut u8).wrapping_offset(((*(reg_common)).global_reset_cmd) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver3_reset\0".as_ptr()) as *const u8), (424 as i32), ((b"Reset HW exit\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver3_reserve(mut device_priv: *mut core::ffi::c_void, mut reserve_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut top_priv: *mut cam_vfe_top_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver3_priv);
    let mut args: *mut cam_vfe_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_acquire_args);
    let mut acquire_args: *mut cam_vfe_hw_vfe_in_acquire_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_hw_vfe_in_acquire_args);
    let mut i: u32 = 0 as u32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((!(!(device_priv).is_null()))) || ((!(!(reserve_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_reserve\0".as_ptr()) as *const u8), (438 as i32), ((b"Error, Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    top_priv = ((device_priv) as *mut cam_vfe_top_ver3_priv);
    args = ((reserve_args) as *mut cam_vfe_acquire_args);
    acquire_args = ((cam_vfe_acquire_args::__fld_ptr_vfe_in(((args) as *mut cam_vfe_acquire_args))) as *mut cam_vfe_hw_vfe_in_acquire_args);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver3_reserve\0".as_ptr()) as *const u8), (446 as i32), ((b"res id %d\0".as_ptr()) as *const u8), (*(acquire_args)).res_id);
 };
}
 };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*(top_priv)).top_common).num_mux))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id) == ((*(acquire_args)).res_id))) && (((((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_state) == ((((1 as i32)) as u32))))) {
                if (((*(acquire_args)).res_id) == ((0 as u32))) {
                    rc = cam_vfe_camif_ver3_acquire_resource((((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node), ((args) as *mut core::ffi::c_void));
                    if (rc) != 0 {
                        break '__kf_loop_1;
                    }
                }
                if (((((*(acquire_args)).res_id) >= ((((3 as i32)) as u32)))) && ((((*(acquire_args)).res_id) < ((((10 as i32)) as u32))))) {
                    rc = cam_vfe_camif_lite_ver3_acquire_resource((((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node), ((args) as *mut core::ffi::c_void));
                    if (rc) != 0 {
                        break '__kf_loop_1;
                    }
                }
                if (((*(acquire_args)).res_id) == ((((2 as i32)) as u32))) {
                    rc = cam_vfe_fe_ver1_acquire_resource((((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node), ((args) as *mut core::ffi::c_void));
                    if (rc) != 0 {
                        break '__kf_loop_1;
                    }
                }
                ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).cdm_ops = (*(acquire_args)).cdm_ops;
                ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).tasklet_info = (*(args)).tasklet;
                ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_state = (((2 as i32)) as u32);
                (*(acquire_args)).rsrc_node = (((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node);
                rc = (0 as i32);
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver3_reserve\0".as_ptr()) as *const u8), (493 as i32), ((b"VFE[%u] Res [id:%d name:%s] reserved\0".as_ptr()) as *const u8), (*(((*(top_priv)).common_data).hw_intf)).hw_idx, (*(acquire_args)).res_id, (((&raw mut ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_name)) as *mut u8));
 };
}
 };
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 502
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver3_release(mut device_priv: *mut core::ffi::c_void, mut release_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut mux_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    if (((!(!(device_priv).is_null()))) || ((!(!(release_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_release\0".as_ptr()) as *const u8), (508 as i32), ((b"Error, Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mux_res = ((release_args) as *mut cam_isp_resource_node);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver3_release\0".as_ptr()) as *const u8), (515 as i32), ((b"%s Resource in state %d\0".as_ptr()) as *const u8), (((&raw mut (*(mux_res)).res_name)) as *mut u8), (*(mux_res)).res_state);
 };
}
 };
    if (((*(mux_res)).res_state) < ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_release\0".as_ptr()) as *const u8), (518 as i32), ((b"Error, Resource in Invalid res_state :%d\0".as_ptr()) as *const u8), (*(mux_res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(mux_res)).res_state = (((1 as i32)) as u32);
    return (0 as i32);
}

// source line 526
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver3_start(mut device_priv: *mut core::ffi::c_void, mut start_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut top_priv: *mut cam_vfe_top_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver3_priv);
    let mut mux_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut rc: i32 = (0 as i32);
    if (((!(!(device_priv).is_null()))) || ((!(!(start_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_start\0".as_ptr()) as *const u8), (537 as i32), ((b"Error, Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    top_priv = ((device_priv) as *mut cam_vfe_top_ver3_priv);
    soc_info = ((*(top_priv)).top_common).soc_info;
    soc_private = (((*(soc_info)).soc_private) as *mut cam_vfe_soc_private);
    if (!(!(soc_private).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_start\0".as_ptr()) as *const u8), (545 as i32), ((b"Error soc_private NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    mux_res = ((start_args) as *mut cam_isp_resource_node);
    hw_info = (((*((*(mux_res)).hw_intf)).hw_priv) as *mut cam_hw_info);
    if (((*(hw_info)).hw_state) == ((((1 as i32)) as u32))) {
        rc = cam_vfe_top_apply_clock_start_stop((((&raw mut (*(top_priv)).top_common)) as *mut cam_vfe_top_priv_common));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_start\0".as_ptr()) as *const u8), (557 as i32), ((b"VFE:%d Failed in applying start clock rc:%d\0".as_ptr()) as *const u8), ((*(hw_info)).soc_info).index, rc);
 };
            return rc;
        }
        rc = cam_vfe_top_apply_bw_start_stop((((&raw mut (*(top_priv)).top_common)) as *mut cam_vfe_top_priv_common));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_start\0".as_ptr()) as *const u8), (565 as i32), ((b"VFE:%d Failed in applying start bw rc:%d\0".as_ptr()) as *const u8), ((*(hw_info)).soc_info).index, rc);
 };
            return rc;
        }
        if ((*(mux_res)).start).is_some() {
            rc = (((*(mux_res)).start).unwrap_unchecked())(mux_res);
        } else {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_start\0".as_ptr()) as *const u8), (573 as i32), ((b"Invalid res id:%d\0".as_ptr()) as *const u8), (*(mux_res)).res_id);
 };
            rc = ((22 as i32)).wrapping_neg();
        }
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_start\0".as_ptr()) as *const u8), (577 as i32), ((b"VFE HW not powered up\0".as_ptr()) as *const u8));
 };
        rc = ((1 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver3_stop(mut device_priv: *mut core::ffi::c_void, mut stop_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut top_priv: *mut cam_vfe_top_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver3_priv);
    let mut mux_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (((!(!(device_priv).is_null()))) || ((!(!(stop_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_stop\0".as_ptr()) as *const u8), (594 as i32), ((b"Error, Invalid input arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    top_priv = ((device_priv) as *mut cam_vfe_top_ver3_priv);
    mux_res = ((stop_args) as *mut cam_isp_resource_node);
    soc_info = ((*(top_priv)).top_common).soc_info;
    soc_private = (((*(soc_info)).soc_private) as *mut cam_vfe_soc_private);
    if (((*(mux_res)).res_id) < ((((10 as i32)) as u32))) {
        rc = (((*(mux_res)).stop).unwrap_unchecked())(mux_res);
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_stop\0".as_ptr()) as *const u8), (606 as i32), ((b"Invalid res id:%d\0".as_ptr()) as *const u8), (*(mux_res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((rc) != 0)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*(top_priv)).top_common).num_mux))) { break '__kf_loop_1; }
                if ((((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id) == ((*(mux_res)).res_id)) {
                    (*((((&raw mut ((*(top_priv)).top_common).req_clk_rate)) as *mut u64)).wrapping_offset((i) as isize)) = (0 as u64);
                    memset((((((((((&raw mut ((*(top_priv)).top_common).req_axi_vote)) as *mut cam_axi_vote)).wrapping_offset((i) as isize))) as *mut cam_axi_vote)) as *mut core::ffi::c_void), (0 as i32), (608u64));
                    (*((((&raw mut ((*(top_priv)).top_common).axi_vote_control)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
                    break '__kf_loop_1;
                }
            }
        }
    }
    (*(soc_private)).ife_clk_src = (0 as u64);
    return rc;
}

// source line 629
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver3_read(mut device_priv: *mut core::ffi::c_void, mut read_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver3_write(mut device_priv: *mut core::ffi::c_void, mut write_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    return ((1 as i32)).wrapping_neg();
}

// source line 641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver3_process_cmd(mut device_priv: *mut core::ffi::c_void, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut top_priv: *mut cam_vfe_top_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver3_priv);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_vfe_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_soc_private);
    if (((!(!(device_priv).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_process_cmd\0".as_ptr()) as *const u8), (650 as i32), ((b"Error, Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    top_priv = ((device_priv) as *mut cam_vfe_top_ver3_priv);
    soc_info = ((*(top_priv)).top_common).soc_info;
    soc_private = (((*(soc_info)).soc_private) as *mut cam_vfe_soc_private);
    if (!(!(soc_private).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_process_cmd\0".as_ptr()) as *const u8), (658 as i32), ((b"Error soc_private NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        0 => '__kf_sw_1: {
            rc = cam_vfe_top_ver3_mux_get_base(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            rc = cam_vfe_top_ver3_mux_get_reg_update(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            rc = cam_vfe_top_ver3_get_data(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            rc = cam_vfe_top_clock_update((((&raw mut (*(top_priv)).top_common)) as *mut cam_vfe_top_priv_common), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        57 => '__kf_sw_1: {
            rc = cam_vfe_top_ver3_dump_info(top_priv, cmd_type);
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            rc = cam_vfe_top_fs_update(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            rc = cam_vfe_top_bw_update(soc_private, (((&raw mut (*(top_priv)).top_common)) as *mut cam_vfe_top_priv_common), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            rc = cam_vfe_top_bw_update_v2(soc_private, (((&raw mut (*(top_priv)).top_common)) as *mut cam_vfe_top_priv_common), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            rc = cam_vfe_top_bw_control(soc_private, (((&raw mut (*(top_priv)).top_common)) as *mut cam_vfe_top_priv_common), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            rc = cam_vfe_core_config_control(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            rc = cam_vfe_top_wait_comp_event(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        29 => '__kf_sw_1: {
            rc = cam_vfe_top_add_wait_trigger(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        39 => '__kf_sw_1: {
            rc = cam_vfe_top_ver3_blanking_update(cmd_type, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        59 => '__kf_sw_1: {
            rc = cam_vfe_top_ver3_get_path_port_map(top_priv, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        65 => '__kf_sw_1: {
            rc = cam_vfe_top_apply_clk_bw_update((((&raw mut (*(top_priv)).top_common)) as *mut cam_vfe_top_priv_common), cmd_args, arg_size);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_process_cmd\0".as_ptr()) as *const u8), (720 as i32), ((b"Error, Invalid cmd:%d\0".as_ptr()) as *const u8), cmd_type);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 727
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver3_init(mut soc_info: *mut cam_hw_soc_info, mut hw_intf: *mut cam_hw_intf, mut top_hw_info: *mut core::ffi::c_void, mut vfe_irq_controller: *mut core::ffi::c_void, mut vfe_top_ptr: *mut *mut cam_vfe_top) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut top_priv: *mut cam_vfe_top_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver3_priv);
    let mut ver3_hw_info: *mut cam_vfe_top_ver3_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver3_hw_info);
    let mut vfe_top: *mut cam_vfe_top = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_free_vfe_top: {
            '__lbl_free_top_priv: {
                '__lbl_deinit_resources: {
                    rc = (0 as i32);
                    top_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver3_priv);
                    ver3_hw_info = ((top_hw_info) as *mut cam_vfe_top_ver3_hw_info);
                    vfe_top = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((112u64), (3264 as u32), ((b"cam_vfe_top_ver3_init\0".as_ptr()) as *const u8), (739 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_vfe_top);
                    if (!(!(vfe_top).is_null())) {
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver3_init\0".as_ptr()) as *const u8), (741 as i32), ((b"Error, Failed to alloc for vfe_top\0".as_ptr()) as *const u8));
 };
}
 };
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    top_priv = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((10456u64), (3264 as u32), ((b"cam_vfe_top_ver3_init\0".as_ptr()) as *const u8), (747 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((10456u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((10456u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_vfe_top_ver3_priv);
                    if (!(!(top_priv).is_null())) {
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_vfe_top_ver3_init\0".as_ptr()) as *const u8), (749 as i32), ((b"Error, Failed to alloc for vfe_top_priv\0".as_ptr()) as *const u8));
 };
}
 };
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_free_vfe_top;
                    }
                    (*(vfe_top)).top_priv = ((top_priv) as *mut core::ffi::c_void);
                    ((*(top_priv)).top_common).applied_clk_rate = (0 as u64);
                    if (((*(ver3_hw_info)).num_mux) > ((((7 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_init\0".as_ptr()) as *const u8), (758 as i32), ((b"Invalid number of input rsrc: %d, max: %d\0".as_ptr()) as *const u8), (*(ver3_hw_info)).num_mux, (7 as i32));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_free_top_priv;
                    }
                    ((*(top_priv)).top_common).num_mux = (*(ver3_hw_info)).num_mux;
                    ((*(top_priv)).common_data).hw_info = ((top_hw_info) as *mut cam_vfe_top_ver3_hw_info);
                    {
                        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((((i) as u32)) < (((*(top_priv)).top_common).num_mux))) && (((j) < ((4 as i32)))))) { break '__kf_loop_1; }
                            ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_type = (((4 as i32)) as u32);
                            ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).hw_intf = hw_intf;
                            ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_state = (((1 as i32)) as u32);
                            (*((((&raw mut ((*(top_priv)).top_common).req_clk_rate)) as *mut u64)).wrapping_offset((i) as isize)) = (0 as u64);
                            if (((*((((&raw mut (*(ver3_hw_info)).mux_type)) as *mut u32)).wrapping_offset((i) as isize))) == ((((48 as i32)) as u32))) {
                                ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id = (0 as u32);
                                rc = cam_vfe_camif_ver3_init(hw_intf, soc_info, (((((&raw mut (*(ver3_hw_info)).camif_hw_info)) as *mut cam_vfe_camif_ver3_hw_info)) as *mut core::ffi::c_void), (((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node), vfe_irq_controller);
                                scnprintf((((&raw mut ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"CAMIF\0".as_ptr()) as *const u8));
                                if (rc) != 0 {
                                    break '__lbl_deinit_resources;
                                }
                            } else {
                                if (((*((((&raw mut (*(ver3_hw_info)).mux_type)) as *mut u32)).wrapping_offset((i) as isize))) == ((((65536 as i32)) as u32))) {
                                    ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id = (((8 as i32)) as u32);
                                    rc = cam_vfe_camif_lite_ver3_init(hw_intf, soc_info, (((((&raw mut (*(ver3_hw_info)).pdlib_hw_info)) as *mut cam_vfe_camif_lite_ver3_hw_info)) as *mut core::ffi::c_void), (((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node), vfe_irq_controller);
                                    scnprintf((((&raw mut ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"PDLIB\0".as_ptr()) as *const u8));
                                    if (rc) != 0 {
                                        break '__lbl_deinit_resources;
                                    }
                                } else {
                                    if (((*((((&raw mut (*(ver3_hw_info)).mux_type)) as *mut u32)).wrapping_offset((i) as isize))) == ((((8192 as i32)) as u32))) {
                                        ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id = (((2 as i32)) as u32);
                                        rc = cam_vfe_fe_ver1_init(hw_intf, soc_info, (((((&raw mut (*(ver3_hw_info)).fe_hw_info)) as *mut cam_vfe_fe_ver1_hw_info)) as *mut core::ffi::c_void), (((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                                        scnprintf((((&raw mut ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"IN_RD\0".as_ptr()) as *const u8));
                                        if (rc) != 0 {
                                            break '__lbl_deinit_resources;
                                        }
                                    } else {
                                        if (((*((((&raw mut (*(ver3_hw_info)).mux_type)) as *mut u32)).wrapping_offset((i) as isize))) == ((((4096 as i32)) as u32))) {
                                            ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id = (((((3 as i32)).wrapping_add(j))) as u32);
                                            scnprintf((((&raw mut ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"RDI_%d\0".as_ptr()) as *const u8), j);
                                            rc = cam_vfe_camif_lite_ver3_init(hw_intf, soc_info, (((*((((&raw mut (*(ver3_hw_info)).rdi_hw_info)) as *mut *mut cam_vfe_camif_lite_ver3_hw_info)).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize))) as *mut core::ffi::c_void), (((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node), vfe_irq_controller);
                                            if (rc) != 0 {
                                                break '__lbl_deinit_resources;
                                            }
                                        } else {
                                            if (((*((((&raw mut (*(ver3_hw_info)).mux_type)) as *mut u32)).wrapping_offset((i) as isize))) == ((((256 as i32)) as u32))) {
                                                ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id = (((9 as i32)) as u32);
                                                rc = cam_vfe_camif_lite_ver3_init(hw_intf, soc_info, (((((&raw mut (*(ver3_hw_info)).lcr_hw_info)) as *mut cam_vfe_camif_lite_ver3_hw_info)) as *mut core::ffi::c_void), (((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node), vfe_irq_controller);
                                                scnprintf((((&raw mut ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"LCR\0".as_ptr()) as *const u8));
                                                if (rc) != 0 {
                                                    break '__lbl_deinit_resources;
                                                }
                                            } else {
                                                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_vfe_top_ver3_init\0".as_ptr()) as *const u8), (845 as i32), ((b"Invalid mux type: %u\0".as_ptr()) as *const u8), (*((((&raw mut (*(ver3_hw_info)).mux_type)) as *mut u32)).wrapping_offset((i) as isize)));
 };
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    ((*(vfe_top)).hw_ops).get_hw_caps = Some(cam_vfe_top_ver3_get_hw_caps);
                    ((*(vfe_top)).hw_ops).init = Some(cam_vfe_top_ver3_init_hw);
                    ((*(vfe_top)).hw_ops).reset = Some(cam_vfe_top_ver3_reset);
                    ((*(vfe_top)).hw_ops).reserve = Some(cam_vfe_top_ver3_reserve);
                    ((*(vfe_top)).hw_ops).release = Some(cam_vfe_top_ver3_release);
                    ((*(vfe_top)).hw_ops).start = Some(cam_vfe_top_ver3_start);
                    ((*(vfe_top)).hw_ops).stop = Some(cam_vfe_top_ver3_stop);
                    ((*(vfe_top)).hw_ops).read = Some(cam_vfe_top_ver3_read);
                    ((*(vfe_top)).hw_ops).write = Some(cam_vfe_top_ver3_write);
                    ((*(vfe_top)).hw_ops).process_cmd = Some(cam_vfe_top_ver3_process_cmd);
                    (*(vfe_top_ptr)) = vfe_top;
                    ((*(top_priv)).top_common).soc_info = soc_info;
                    ((*(top_priv)).common_data).hw_intf = hw_intf;
                    ((*(top_priv)).top_common).hw_idx = (*(hw_intf)).hw_idx;
                    ((*(top_priv)).common_data).common_reg = (*(ver3_hw_info)).common_reg;
                    return rc;
                } // label: deinit_resources
                {
                    { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                        if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                        if (((*((((&raw mut (*(ver3_hw_info)).mux_type)) as *mut u32)).wrapping_offset((i) as isize))) == ((((48 as i32)) as u32))) {
                            if (cam_vfe_camif_ver3_deinit((((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node))) != 0 {
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_init\0".as_ptr()) as *const u8), (873 as i32), ((b"Camif Deinit failed\0".as_ptr()) as *const u8));
 };
                            }
                        } else {
                            if (((*((((&raw mut (*(ver3_hw_info)).mux_type)) as *mut u32)).wrapping_offset((i) as isize))) == ((((8192 as i32)) as u32))) {
                                if (cam_vfe_fe_ver1_deinit((((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node))) != 0 {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_init\0".as_ptr()) as *const u8), (877 as i32), ((b"Camif fe Deinit failed\0".as_ptr()) as *const u8));
 };
                                }
                            } else {
                                if (cam_vfe_camif_lite_ver3_deinit((((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node))) != 0 {
                                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_init\0".as_ptr()) as *const u8), (884 as i32), ((b"Camif lite res id %d Deinit failed\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id);
 };
                                }
                            }
                        }
                        ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_state = (0 as u32);
                    }
                }
            } // label: free_top_priv
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(vfe_top)).top_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(vfe_top)).top_priv) as *const core::ffi::c_void)); } });
        } // label: free_vfe_top
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((vfe_top) as *const core::ffi::c_void)); } } else { { kvfree(((vfe_top) as *const core::ffi::c_void)); } });
    } // label: end
    return rc;
    0 as i32
}

// source line 898
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_vfe_top_ver3_deinit(mut vfe_top_ptr: *mut *mut cam_vfe_top) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut top_priv: *mut cam_vfe_top_ver3_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver3_priv);
    let mut vfe_top: *mut cam_vfe_top = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top);
    '__lbl_free_vfe_top: {
        rc = (0 as i32);
        top_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top_ver3_priv);
        if (!(!(vfe_top_ptr).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_deinit\0".as_ptr()) as *const u8), (905 as i32), ((b"Error, Invalid input\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        vfe_top = (*(vfe_top_ptr));
        if (!(!(vfe_top).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_deinit\0".as_ptr()) as *const u8), (911 as i32), ((b"Error, vfe_top NULL\0".as_ptr()) as *const u8));
 };
            return ((19 as i32)).wrapping_neg();
        }
        top_priv = (((*(vfe_top)).top_priv) as *mut cam_vfe_top_ver3_priv);
        if (!(!(top_priv).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_deinit\0".as_ptr()) as *const u8), (917 as i32), ((b"Error, vfe_top_priv NULL\0".as_ptr()) as *const u8));
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_free_vfe_top;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*(top_priv)).top_common).num_mux))) { break '__kf_loop_1; }
                ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_state = (0 as u32);
                if ((((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_type) == ((((48 as i32)) as u32))) {
                    rc = cam_vfe_camif_ver3_deinit((((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_deinit\0".as_ptr()) as *const u8), (931 as i32), ((b"Camif deinit failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    }
                } else {
                    if ((((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_type) == ((((8192 as i32)) as u32))) {
                        rc = cam_vfe_fe_ver1_deinit((((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_deinit\0".as_ptr()) as *const u8), (938 as i32), ((b"Camif deinit failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        }
                    } else {
                        rc = cam_vfe_camif_lite_ver3_deinit((((((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_vfe_top_ver3_deinit\0".as_ptr()) as *const u8), (946 as i32), ((b"Camif lite res id %d Deinit failed\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(top_priv)).top_common).mux_rsrc)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))).res_id);
 };
                        }
                    }
                }
            }
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(vfe_top)).top_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(vfe_top)).top_priv) as *const core::ffi::c_void)); } });
    } // label: free_vfe_top
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((vfe_top) as *const core::ffi::c_void)); } } else { { kvfree(((vfe_top) as *const core::ffi::c_void)); } });
    (*(vfe_top_ptr)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_vfe_top);
    return rc;
    0 as i32
}

