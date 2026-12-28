// ===========================================================================
// LAYER 1: Module Core Logic — cam_ife_csid_hw_ver2
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/ife_csid_hw/cam_ife_csid_hw_ver2.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t45_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut cam_ife_csid_ver2_top_reg_name: [*mut u8; 2] = unsafe { { let mut __init: [*mut u8; 2] = core::mem::zeroed();
__init[0] = ((b"top\0".as_ptr()) as *mut u8);
__init[1] = ((b"top2\0".as_ptr()) as *mut u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_ife_csid_ver2_rx_reg_name: [*mut u8; 2] = unsafe { { let mut __init: [*mut u8; 2] = core::mem::zeroed();
__init[0] = ((b"rx\0".as_ptr()) as *mut u8);
__init[1] = ((b"rx2\0".as_ptr()) as *mut u8);
__init } };
    pub static mut ife_mqs_node1_cnt: i32 = (20 as i32);
    pub static mut ife_mqs_node1: [i64; 20] = unsafe { { let mut __init: [i64; 20] = core::mem::zeroed();
__init[0] = (0 as i64);
__init } };
    pub static __param_arr_ife_mqs_node1: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((20 as u64)) as u32);
__init.num = (((((&raw mut (ife_mqs_node1_cnt))) as *mut i32)) as *mut u32);
__init.ops = (((&raw const (param_ops_long))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (ife_mqs_node1))) as *mut i64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_ife_mqs_node1: [u8; 14] = [105u8, 102u8, 101u8, 95u8, 109u8, 113u8, 115u8, 95u8, 110u8, 111u8, 100u8, 101u8, 49u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_ife_mqs_node1: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_ife_mqs_node1))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arr(&raw mut (*__p), (((&raw const (__param_arr_ife_mqs_node1))) as *const kparam_array));
__init } };
    pub static mut record_crc_time_cnt: i32 = (20 as i32);
    pub static mut record_crc_time: [i64; 20] = unsafe { { let mut __init: [i64; 20] = core::mem::zeroed();
__init[0] = (0 as i64);
__init } };
    pub static __param_arr_record_crc_time: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((20 as u64)) as u32);
__init.num = (((((&raw mut (record_crc_time_cnt))) as *mut i32)) as *mut u32);
__init.ops = (((&raw const (param_ops_long))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (record_crc_time))) as *mut i64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_record_crc_time: [u8; 16] = [114u8, 101u8, 99u8, 111u8, 114u8, 100u8, 95u8, 99u8, 114u8, 99u8, 95u8, 116u8, 105u8, 109u8, 101u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_record_crc_time: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_record_crc_time))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arr(&raw mut (*__p), (((&raw const (__param_arr_record_crc_time))) as *const kparam_array));
__init } };
}
pub use __globals::cam_ife_csid_ver2_top_reg_name;
pub use __globals::cam_ife_csid_ver2_rx_reg_name;
use __globals::ife_mqs_node1_cnt;
use __globals::ife_mqs_node1;
use __globals::__param_arr_ife_mqs_node1;
use __globals::__param_str_ife_mqs_node1;
use __globals::__param_ife_mqs_node1;
use __globals::record_crc_time_cnt;
use __globals::record_crc_time;
use __globals::__param_arr_record_crc_time;
use __globals::__param_str_record_crc_time;
use __globals::__param_record_crc_time;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_ife_csid_hw_ver2_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_ife_csid_hw_ver2_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_ife_csid_hw_ver2_deinit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_ife_csid_hw_ver2_deinit ; .previous");

// source line 89
unsafe extern "C" fn count_ife_error(mut index: u32) {
    let mut timestamp: timespec64 = core::mem::zeroed::<timespec64>();
    let mut phy_id: u32 = (0 as u32);
    if ((((index) < (((ife_mqs_node1_cnt) as u32)))) && (((index) >= ((0 as u32))))) {
        phy_id = index;
        ktime_get_real_ts64((((&raw mut (timestamp))) as *mut timespec64));
        (*((((&raw mut (ife_mqs_node1))) as *mut i64)).wrapping_offset((phy_id) as isize)) = (timestamp).tv_sec;
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"count_ife_error\0".as_ptr()) as *const u8), (99 as i32), ((b"set ife error node1: phy_id: %d, timestamp: sec: %ld, nsec: %ld\0".as_ptr()) as *const u8), phy_id, (timestamp).tv_sec, (timestamp).tv_nsec);
 };
    }
}

// source line 109
unsafe extern "C" fn record_crc_error(mut index: u32) {
    let mut timestamp: timespec64 = core::mem::zeroed::<timespec64>();
    let mut phy_id: u32 = (0 as u32);
    if ((((index) < (((record_crc_time_cnt) as u32)))) && (((index) >= ((0 as u32))))) {
        phy_id = index;
        ktime_get_real_ts64((((&raw mut (timestamp))) as *mut timespec64));
        (*((((&raw mut (record_crc_time))) as *mut i64)).wrapping_offset((phy_id) as isize)) = (timestamp).tv_sec;
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"record_crc_error\0".as_ptr()) as *const u8), (119 as i32), ((b"set crc error for phy_id: %d, timestamp: sec: %ld, nsec: %ld\0".as_ptr()) as *const u8), phy_id, (timestamp).tv_sec, (timestamp).tv_nsec);
 };
    }
}

// source line 139
unsafe extern "C" fn cam_ife_csid_ver2_reset_csid_params(mut csid_hw: *mut cam_ife_csid_ver2_hw) {
    memset((((((&raw mut (*(csid_hw)).rx_cfg)) as *mut cam_ife_csid_ver2_rx_cfg)) as *mut core::ffi::c_void), (0 as i32), (60u64));
    memset((((((&raw mut (*(csid_hw)).top_cfg)) as *mut cam_ife_csid_ver2_top_cfg)) as *mut core::ffi::c_void), (0 as i32), (20u64));
    memset((((((&raw mut (*(csid_hw)).debug_info)) as *mut cam_ife_csid_ver2_debug_info)) as *mut core::ffi::c_void), (0 as i32), (48u64));
    memset((((((&raw mut (*(csid_hw)).counters)) as *mut cam_ife_csid_hw_counters)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    ((*(csid_hw)).flags).pf_err_detected = ((0 as i32)) != 0;
    (*(csid_hw)).standby_asserted = ((0 as i32)) != 0;
    (*(csid_hw)).token = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 150
unsafe extern "C" fn cam_ife_csid_ver2_cpas_cb(mut handle: u32, mut user_data: *mut core::ffi::c_void, mut irq_data: *mut cam_cpas_irq_data) -> bool {
    let mut handled: bool = ((0 as i32)) != 0;
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = ((user_data) as *mut cam_ife_csid_ver2_hw);
    if (((!(!(csid_hw).is_null()))) || ((!(!(irq_data).is_null())))) {
        return ((0 as i32)) != 0;
    }
    match (((*(irq_data)).irq_type) as i128) {
        0 => '__kf_sw_1: {
            if ((((__anon_rec_39dffec8ea8a::__bf_get_err_code((((&raw mut (((*(irq_data)).u).slave_err).errlog0_low)) as *const __anon_rec_39dffec8ea8a))) as i32)) == ((1 as i32))) {
                ((*(csid_hw)).flags).pf_err_detected = ((1 as i32)) != 0;
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_cpas_cb\0".as_ptr()) as *const u8), (164 as i32), ((b"CPAS address decode error rxved for CSID[%u]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
            }
            handled = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return handled;
}

// source line 175
unsafe extern "C" fn cam_ife_csid_ver2_decode_format_validate_on_err(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut vc: *mut u32, mut dt_arr: *mut u32, mut decode_fmt_arr: *mut u32, mut num_dt: i32) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut payload_fmt: bool = ((0 as i32)) != 0;
    let mut vc_match: bool = false;
    let mut decode_fmt: u32 = 0 as u32;
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
    decode_fmt = (*((*(csid_reg)).cmn_reg)).decode_format_payload_only;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_dt))) { break '__kf_loop_1; }
            { let __old = payload_fmt; let __nv = (__old | (((decode_fmt) == ((*(decode_fmt_arr).wrapping_offset((i) as isize)))))); payload_fmt = __nv; __nv };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((((payload_fmt) as i32)) != 0) && (((i) < (num_dt))))) { break '__kf_loop_2; }
            if (((*(decode_fmt_arr).wrapping_offset((i) as isize))) != (decode_fmt)) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_decode_format_validate_on_err\0".as_ptr()) as *const u8), (193 as i32), ((b"CSID:%u decode_fmt_%d mismatch: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, i, (*(decode_fmt_arr).wrapping_offset((i) as isize)));
 };
            }
        }
    }
    vc_match = (((*(vc).wrapping_offset(((0 as i32)) as isize))) == ((*(vc).wrapping_offset(((1 as i32)) as isize))));
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((((vc_match) as i32)) != 0) && (((i) < (num_dt))))) { break '__kf_loop_3; }
            {
                j = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (i))) { break '__kf_loop_4; }
                    if (((((*(dt_arr).wrapping_offset((i) as isize))) == ((*(dt_arr).wrapping_offset((j) as isize))))) && ((((*(decode_fmt_arr).wrapping_offset((i) as isize))) != ((*(decode_fmt_arr).wrapping_offset((j) as isize)))))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_decode_format_validate_on_err\0".as_ptr()) as *const u8), (203 as i32), ((b"CSID:%u Wrong multi VC-DT configuration\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_decode_format_validate_on_err\0".as_ptr()) as *const u8), (210 as i32), ((b"CSID:%u fmt %d fmt1 %d vc %d vc1 %d dt%d %d dt%d %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(decode_fmt_arr).wrapping_offset((i) as isize)), (*(decode_fmt_arr).wrapping_offset((j) as isize)), (*(vc).wrapping_offset(((0 as i32)) as isize)), (*(vc).wrapping_offset(((1 as i32)) as isize)), i, (*(dt_arr).wrapping_offset((i) as isize)), j, (*(dt_arr).wrapping_offset((j) as isize)));
 };
                    }
                }
            }
        }
    }
}

// source line 216
unsafe extern "C" fn cam_ife_csid_ver2_decode_format_validate(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut res: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut cid_data: *mut cam_ife_csid_cid_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_cid_data);
    let mut payload_fmt: bool = false;
    '__lbl_err: {
        rc = (0 as i32);
        csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
        path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
        cid_data = (((((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset(((*(path_cfg)).cid) as isize))) as *mut cam_ife_csid_cid_data);
        payload_fmt = ((0 as i32)) != 0;
        if (!(((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((1 as i32)) as isize))).valid)) {
            return rc;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                if (!(((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((i) as isize))).valid)) {
                    break '__kf_loop_1;
                }
                if ((((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset((i) as isize))).decode_fmt) == ((*((*(csid_reg)).cmn_reg)).decode_format_payload_only)) {
                    payload_fmt = ((1 as i32)) != 0;
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !((((((payload_fmt) as i32)) != 0) && (((i) < ((4 as i32)))))) { break '__kf_loop_2; }
                if ((((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset((i) as isize))).decode_fmt) != ((*((*(csid_reg)).cmn_reg)).decode_format_payload_only)) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_decode_format_validate\0".as_ptr()) as *const u8), (248 as i32), ((b"CSID:%u payload decode_fmt_%d mismatch: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, i, ((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset((i) as isize))).decode_fmt);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_3; }
                if (!(((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((i) as isize))).valid)) {
                    break '__kf_loop_3;
                }
                {
                    j = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (i))) { break '__kf_loop_4; }
                        if ((((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((1 as i32)) as isize))).vc) == (((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).vc))) && (((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((i) as isize))).dt) == (((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((j) as isize))).dt)))) {
                            if ((((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset((i) as isize))).decode_fmt) != (((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset((j) as isize))).decode_fmt)) {
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_decode_format_validate\0".as_ptr()) as *const u8), (265 as i32), ((b"CSID:%u Wrong multi VC-DT configuration\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_decode_format_validate\0".as_ptr()) as *const u8), (275 as i32), ((b"CSID:%u fmt %d fmt1 %d vc %d vc1 %d dt%d %d dt%d %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset((i) as isize))).decode_fmt, ((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset((j) as isize))).decode_fmt, ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).vc, ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((1 as i32)) as isize))).vc, i, ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((i) as isize))).dt, j, ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((j) as isize))).dt);
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_err;
                            }
                        }
                    }
                }
            }
        }
        return rc;
    } // label: err
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_decode_format_validate\0".as_ptr()) as *const u8), (286 as i32), ((b"Invalid decode fmt cfg CSID[%u] res [id %d name %s] rc %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8), rc);
 };
    return rc;
    0 as i32
}

// source line 290
unsafe extern "C" fn cam_ife_csid_ver2_disable_sof_retime(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut res: *mut cam_isp_resource_node) -> bool {
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
    if (!(((((((*(path_reg)).capabilities) as u64)) & ((8 as u64)))) != 0)) {
        return ((0 as i32)) != 0;
    }
    if (*(path_reg)).disable_sof_retime_default {
        return ((1 as i32)) != 0;
    }
    if ((((((*(path_cfg)).sfe_shdr) as i32)) != 0) || (((((*(path_cfg)).lcr_en) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    if (((((((*(csid_hw)).flags).rdi_lcr_en) as i32)) != 0) && ((((*(res)).res_id) == ((((6 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 315
unsafe extern "C" fn __cam_ife_csid_ver2_get_time_stamp(mut mem_base: *mut core::ffi::c_void, mut timestamp0_addr: u32, mut timestamp1_addr: u32, mut ts_comb_vcdt_en: bool, mut ts_comb_vcdt_mask: u32) -> u64 {
    let mut timestamp_val: u64 = 0 as u64;
    let mut time_hi: u64 = 0 as u64;
    let mut time_lo: u64 = 0 as u64;
    let mut mask: u64 = 0 as u64;
    time_hi = ((cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset((timestamp1_addr) as isize) as *mut core::ffi::c_void))) as u64);
    time_lo = ((cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset((timestamp0_addr) as isize) as *mut core::ffi::c_void))) as u64);
    mask = ((ts_comb_vcdt_mask) as u64);
    if ts_comb_vcdt_en {
        { let __old = time_lo; let __nv = (__old & ((!(mask)))); time_lo = __nv; __nv };
    }
    timestamp_val = ((((time_hi) << (((32 as i32)) as u32))) | (time_lo));
    return mul_u64_u32_div(timestamp_val, (((10000 as i32)) as u32), (((192 as i32)) as u32));
}

// source line 334
unsafe extern "C" fn cam_ife_csid_ver2_print_camif_timestamps(mut csid_hw: *mut cam_ife_csid_ver2_hw) {
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut found: bool = ((0 as i32)) != 0;
    let mut i: i32 = 0 as i32;
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((12 as i32)))) { break '__kf_loop_1; }
            res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node);
            path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
            if (((!(!(path_cfg).is_null()))) || ((!(((*(path_cfg)).irq_handle) != 0)))) {
                continue '__kf_loop_1;
            }
            match (((*(res)).res_id) as i128) {
                0 | 1 | 2 | 3 | 4 => '__kf_sw_2: {
                    if ((((((*(path_cfg)).handle_camif_irq) as i32)) != 0) && (((((*(res)).is_rdi_primary_res) as i32)) != 0)) {
                        found = ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                5 | 10 | 11 => '__kf_sw_2: {
                    if (*(path_cfg)).handle_camif_irq {
                        found = ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            if found {
                break '__kf_loop_1;
            }
        }
    }
    if (((((found) as i32)) != 0) && (!(path_cfg).is_null())) {
        path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_print_camif_timestamps\0".as_ptr()) as *const u8), (384 as i32), ((b"CSID[%u] %s SOF[%lld:%lld] EPOCH[%lld:%lld] EOF[%lld:%lld]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), ((*(path_cfg)).sof_ts).tv_sec, ((*(path_cfg)).sof_ts).tv_nsec, ((*(path_cfg)).epoch_ts).tv_sec, ((*(path_cfg)).epoch_ts).tv_nsec, ((*(path_cfg)).eof_ts).tv_sec, ((*(path_cfg)).eof_ts).tv_nsec);
 };
        if (!(!(path_reg).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_print_camif_timestamps\0".as_ptr()) as *const u8), (388 as i32), ((b"CSID:%d no path registers for res :%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
            return;
        }
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_print_camif_timestamps\0".as_ptr()) as *const u8), (417 as i32), ((b"qtimer current [SOF: %lld EOF: %lld] prev [SOF: %lld EOF: %lld]\0".as_ptr()) as *const u8), __cam_ife_csid_ver2_get_time_stamp(((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base, (*(path_reg)).timestamp_curr0_sof_addr, (*(path_reg)).timestamp_curr1_sof_addr, (*(path_cfg)).ts_comb_vcdt_en, (*((*(csid_reg)).cmn_reg)).ts_comb_vcdt_mask), __cam_ife_csid_ver2_get_time_stamp(((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base, (*(path_reg)).timestamp_curr0_eof_addr, (*(path_reg)).timestamp_curr1_eof_addr, (*(path_cfg)).ts_comb_vcdt_en, (*((*(csid_reg)).cmn_reg)).ts_comb_vcdt_mask), __cam_ife_csid_ver2_get_time_stamp(((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base, (*(path_reg)).timestamp_perv0_sof_addr, (*(path_reg)).timestamp_perv1_sof_addr, (*(path_cfg)).ts_comb_vcdt_en, (*((*(csid_reg)).cmn_reg)).ts_comb_vcdt_mask), __cam_ife_csid_ver2_get_time_stamp(((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base, (*(path_reg)).timestamp_perv0_eof_addr, (*(path_reg)).timestamp_perv1_eof_addr, (*(path_cfg)).ts_comb_vcdt_en, (*((*(csid_reg)).cmn_reg)).ts_comb_vcdt_mask));
 };
    }
}

// source line 421
unsafe extern "C" fn cam_ife_csid_ver2_update_event_ts(mut dst_ts: *mut timespec64, mut src_ts: *mut timespec64) {
    (*(dst_ts)).tv_sec = (*(src_ts)).tv_sec;
    (*(dst_ts)).tv_nsec = (*(src_ts)).tv_nsec;
}

// source line 428
unsafe extern "C" fn cam_ife_csid_ver2_send_cdr_sweep_csi2_rx_vals(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut csid_reg: *mut cam_ife_csid_ver2_reg_info, mut csi2_rx_val: u32) {
    let mut csid_cdr_sweep_info: cam_subdev_msg_cdr_sweep_info = core::mem::zeroed::<cam_subdev_msg_cdr_sweep_info>();
    let mut csi2_reg: *const cam_ife_csid_ver2_csi2_rx_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_csi2_rx_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if core::hint::unlikely((((!(!(csid_hw).is_null()))) || ((!(!(csid_reg).is_null()))))) {
        return;
    }
    if (!(((*(csid_hw)).debug_info).cdr_sweep_debug_enabled)) {
        return;
    }
    csi2_reg = (*(csid_reg)).csi2_reg;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    (csid_cdr_sweep_info).phy_idx = ((((*(csid_hw)).rx_cfg).phy_sel).wrapping_sub((((1 as i32)) as u32)));
    (csid_cdr_sweep_info).csi2_rx_total_crc_err = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*(csi2_reg)).total_crc_err_addr) as isize) as *mut core::ffi::c_void));
    (csid_cdr_sweep_info).csi2_rx_total_pkts_rcvd = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*(csi2_reg)).total_pkts_rcvd_addr) as isize) as *mut core::ffi::c_void));
    (csid_cdr_sweep_info).csi2_rx_status = (if (csi2_rx_val) != 0 { csi2_rx_val } else { cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*((((&raw const (*(csi2_reg)).irq_status_addr)) as *const u32)).wrapping_offset(((0 as i32)) as isize))) as isize) as *mut core::ffi::c_void)) });
    (csid_cdr_sweep_info).lane_cfg = ((*(csid_hw)).rx_cfg).lane_cfg;
    (csid_cdr_sweep_info).epd_enabled = (((*(csid_hw)).rx_cfg).epd_supported) != 0;
    (csid_cdr_sweep_info).csi2_err_seen = ((csi2_rx_val) != ((0 as u32)));
    cam_subdev_notify_message((((65544 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (csid_cdr_sweep_info))) as *mut cam_subdev_msg_cdr_sweep_info)) as *mut core::ffi::c_void));
}

// source line 464
unsafe extern "C" fn cam_ife_csid_ver2_set_debug(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut debug_args: *mut cam_ife_csid_debug_cfg_args) -> i32 {
    let mut bit_pos: i32 = (0 as i32);
    let mut val: u32 = 0 as u32;
    let mut debug_val: u32 = 0 as u32;
    let mut i: i32 = (0 as i32);
    let mut dbg_bit_pos: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut evt_bitmap: *const u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u64);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    memset((((((&raw mut (*(csid_hw)).debug_info)) as *mut cam_ife_csid_ver2_debug_info)) as *mut core::ffi::c_void), (0 as i32), (48u64));
    ((*(csid_hw)).debug_info).debug_val = (((*(debug_args)).csid_debug) as u32);
    ((*(csid_hw)).debug_info).test_bus_val = (*(debug_args)).csid_testbus_debug;
    ((*(csid_hw)).debug_info).set_domain_id_enabled = (*(debug_args)).set_domain_id_enabled;
    ((*(csid_hw)).debug_info).domain_id_value = (*(debug_args)).domain_id_value;
    ((*(csid_hw)).debug_info).cdr_sweep_debug_enabled = (*(debug_args)).enable_cdr_sweep_debug;
    evt_bitmap = (((&raw const (*((*(csid_reg)).rx_debug_mask)).evt_bitmap)) as *const u64);
    dbg_bit_pos = (((&raw const (*((*(csid_reg)).rx_debug_mask)).bit_pos)) as *const u8);
    ((*(csid_hw)).debug_info).rst_capture_strobes = (((*(debug_args)).csid_rx_capture_debug) & ((((15 as i32)) as u32)));
    ((*(csid_hw)).debug_info).rx_capture_vc = (((((*(debug_args)).csid_rx_capture_debug) >> (((4 as i32)) as u32))) & ((((255 as i32)) as u32)));
    ((*(csid_hw)).debug_info).rx_capture_dt = (((((*(debug_args)).csid_rx_capture_debug) >> (((12 as i32)) as u32))) & ((((255 as i32)) as u32)));
    ((*(csid_hw)).debug_info).rx_capture_debug_set = (*(debug_args)).rx_capture_debug_set;
    debug_val = ((*(csid_hw)).debug_info).debug_val;
    '__kf_loop_1: while (debug_val) != 0 {
        if (!((((debug_val) & ((((1 as i32)) as u32)))) != 0)) {
            { let __old = debug_val; let __nv = (__old >> (((1 as i32)) as u32)); debug_val = __nv; __nv };
            { let __old = bit_pos; let __nv = (__old).wrapping_add(1); bit_pos = __nv; __old };
            continue '__kf_loop_1;
        }
        val = (((((1 as u64)) << ((bit_pos) as u32))) as u32);
        match ((val) as i128) {
            1 => '__kf_sw_2: {
                { let __lp = ((&raw mut ((*(csid_hw)).debug_info).path_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4096 as u64)) as u32))); *__lp = __nv; __nv };
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                { let __lp = ((&raw mut ((*(csid_hw)).debug_info).path_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as u64)) as u32))); *__lp = __nv; __nv };
                break '__kf_sw_2;
            },
            4 => '__kf_sw_2: {
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(csid_reg)).num_rx_regs))) { break '__kf_loop_3; }
                        if ((((*(evt_bitmap).wrapping_offset((i) as isize))) & ((16 as u64)))) != 0 {
                            { let __lp = ((((((&raw mut ((*(csid_hw)).debug_info).rx_mask)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((4 as i32)) as isize))) as i32)) as u32))) | ((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((5 as i32)) as isize))) as i32)) as u32))))) | ((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((6 as i32)) as isize))) as i32)) as u32))))) | ((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((7 as i32)) as isize))) as i32)) as u32))))) as u32))); *__lp = __nv; __nv };
                        }
                    }
                }
                break '__kf_sw_2;
            },
            8 => '__kf_sw_2: {
                {
                    i = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(csid_reg)).num_rx_regs))) { break '__kf_loop_4; }
                        if ((((*(evt_bitmap).wrapping_offset((i) as isize))) & ((1 as u64)))) != 0 {
                            { let __lp = ((((((&raw mut ((*(csid_hw)).debug_info).rx_mask)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((0 as i32)) as isize))) as i32)) as u32))) | ((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((1 as i32)) as isize))) as i32)) as u32))))) | ((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((2 as i32)) as isize))) as i32)) as u32))))) | ((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((3 as i32)) as isize))) as i32)) as u32))))) as u32))); *__lp = __nv; __nv };
                        }
                    }
                }
                break '__kf_sw_2;
            },
            16 => '__kf_sw_2: {
                {
                    i = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(csid_reg)).num_rx_regs))) { break '__kf_loop_5; }
                        if ((((*(evt_bitmap).wrapping_offset((i) as isize))) & ((512 as u64)))) != 0 {
                            { let __lp = ((((((&raw mut ((*(csid_hw)).debug_info).rx_mask)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((9 as i32)) as isize))) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                        }
                    }
                }
                break '__kf_sw_2;
            },
            32 => '__kf_sw_2: {
                {
                    i = (0 as i32);
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(csid_reg)).num_rx_regs))) { break '__kf_loop_6; }
                        if ((((*(evt_bitmap).wrapping_offset((i) as isize))) & ((256 as u64)))) != 0 {
                            { let __lp = ((((((&raw mut ((*(csid_hw)).debug_info).rx_mask)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((8 as i32)) as isize))) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                        }
                    }
                }
                break '__kf_sw_2;
            },
            64 => '__kf_sw_2: {
                {
                    i = (0 as i32);
                    let mut __kf_first_7: bool = true;
                    '__kf_loop_7: loop {
                        if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(csid_reg)).num_rx_regs))) { break '__kf_loop_7; }
                        if ((((*(evt_bitmap).wrapping_offset((i) as isize))) & ((1024 as u64)))) != 0 {
                            { let __lp = ((((((&raw mut ((*(csid_hw)).debug_info).rx_mask)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((10 as i32)) as isize))) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                        }
                    }
                }
                break '__kf_sw_2;
            },
            512 => '__kf_sw_2: {
                {
                    i = (0 as i32);
                    let mut __kf_first_8: bool = true;
                    '__kf_loop_8: loop {
                        if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(csid_reg)).num_rx_regs))) { break '__kf_loop_8; }
                        if ((((*(evt_bitmap).wrapping_offset((i) as isize))) & ((4194304 as u64)))) != 0 {
                            { let __lp = ((((((&raw mut ((*(csid_hw)).debug_info).rx_mask)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((22 as i32)) as isize))) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                        }
                    }
                }
                break '__kf_sw_2;
            },
            1024 => '__kf_sw_2: {
                evt_bitmap = (((&raw const (*((*(csid_reg)).top_debug_mask)).evt_bitmap)) as *const u64);
                dbg_bit_pos = (((&raw const (*((*(csid_reg)).top_debug_mask)).bit_pos)) as *const u8);
                {
                    i = (0 as i32);
                    let mut __kf_first_9: bool = true;
                    '__kf_loop_9: loop {
                        if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(csid_reg)).num_top_regs))) { break '__kf_loop_9; }
                        if ((((*(evt_bitmap).wrapping_offset((i) as isize))) & ((1 as u64)))) != 0 {
                            { let __lp = ((((((&raw mut ((*(csid_hw)).debug_info).top_mask)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((0 as i32)) as isize))) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                        }
                    }
                }
                break '__kf_sw_2;
            },
            2048 => '__kf_sw_2: {
                evt_bitmap = (((&raw const (*((*(csid_reg)).top_debug_mask)).evt_bitmap)) as *const u64);
                dbg_bit_pos = (((&raw const (*((*(csid_reg)).top_debug_mask)).bit_pos)) as *const u8);
                {
                    i = (0 as i32);
                    let mut __kf_first_10: bool = true;
                    '__kf_loop_10: loop {
                        if __kf_first_10 { __kf_first_10 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(csid_reg)).num_top_regs))) { break '__kf_loop_10; }
                        if ((((*(evt_bitmap).wrapping_offset((i) as isize))) & ((2 as u64)))) != 0 {
                            { let __lp = ((((((&raw mut ((*(csid_hw)).debug_info).top_mask)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((1 as i32)) as isize))) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                        }
                    }
                }
                break '__kf_sw_2;
            },
            4096 => '__kf_sw_2: {
                evt_bitmap = (((&raw const (*((*(csid_reg)).top_debug_mask)).evt_bitmap)) as *const u64);
                dbg_bit_pos = (((&raw const (*((*(csid_reg)).top_debug_mask)).bit_pos)) as *const u8);
                {
                    i = (0 as i32);
                    let mut __kf_first_11: bool = true;
                    '__kf_loop_11: loop {
                        if __kf_first_11 { __kf_first_11 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(csid_reg)).num_top_regs))) { break '__kf_loop_11; }
                        if ((((*(evt_bitmap).wrapping_offset((i) as isize))) & ((4 as u64)))) != 0 {
                            { let __lp = ((((((&raw mut ((*(csid_hw)).debug_info).top_mask)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((2 as i32)) as isize))) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                        }
                    }
                }
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                break '__kf_sw_2;
            },
        }
        { let __old = debug_val; let __nv = (__old >> (((1 as i32)) as u32)); debug_val = __nv; __nv };
        { let __old = bit_pos; let __nv = (__old).wrapping_add(1); bit_pos = __nv; __old };
    }
    return (0 as i32);
}

// source line 622
unsafe extern "C" fn cam_ife_csid_ver2_sof_irq_debug(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut data_idx: i32 = (0 as i32);
    let mut sof_irq_enable: bool = ((0 as i32)) != 0;
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut irq_mask: u32 = (0 as u32);
    if (((*(((cmd_args) as *mut u32)))) == ((((1 as i32)) as u32))) {
        sof_irq_enable = ((1 as i32)) != 0;
    }
    if (((*((*(csid_hw)).hw_info)).hw_state) == ((0 as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_sof_irq_debug\0".as_ptr()) as *const u8), (642 as i32), ((b"CSID:%u powered down unable to %s sof irq\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (if (((sof_irq_enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }));
 };
        return (0 as i32);
    }
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((12 as i32)))) { break '__kf_loop_1; }
            res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node);
            path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
            if (((!(!(path_cfg).is_null()))) || ((!(((*(path_cfg)).irq_handle) != 0)))) {
                continue '__kf_loop_1;
            }
            irq_mask = (((4096 as u64)) as u32);
            cam_irq_controller_update_irq((*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((*(res)).res_id) as isize)), (*(path_cfg)).irq_handle, sof_irq_enable, (((&raw mut (irq_mask))) as *mut u32));
        }
    }
    if sof_irq_enable {
        { let __lp = ((&raw mut ((*(csid_hw)).debug_info).path_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4096 as u64)) as u32))); *__lp = __nv; __nv };
        ((*(csid_hw)).flags).sof_irq_triggered = ((1 as i32)) != 0;
    } else {
        { let __lp = ((&raw mut ((*(csid_hw)).debug_info).path_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4096 as u64)))) as u32))); *__lp = __nv; __nv };
        ((*(csid_hw)).flags).sof_irq_triggered = ((0 as i32)) != 0;
    }
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_sof_irq_debug\0".as_ptr()) as *const u8), (678 as i32), ((b"SOF freeze: CSID:%u SOF irq %s, Notify CSIPHY: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (if (((sof_irq_enable) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }), ((((*(csid_hw)).rx_cfg).phy_sel).wrapping_sub((((1 as i32)) as u32))));
 };
    data_idx = ((((((*(csid_hw)).rx_cfg).phy_sel).wrapping_sub((*((*(csid_reg)).cmn_reg)).phy_sel_base_idx))) as i32);
    if sof_irq_enable {
        if ((data_idx) < ((0 as i32))) {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_sof_irq_debug\0".as_ptr()) as *const u8), (684 as i32), ((b"CSID:%u Can't notify csiphy, incorrect phy selected=%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, data_idx);
 };
        } else {
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_sof_irq_debug\0".as_ptr()) as *const u8), (687 as i32), ((b"CSID:%u Notify CSIPHY: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, data_idx);
 };
            cam_subdev_notify_message((((65544 as i32)) as u32), (((1 as i32)) as u32), (((((&raw mut (data_idx))) as *mut i32)) as *mut core::ffi::c_void));
        }
    }
    return (0 as i32);
}

// source line 696
unsafe extern "C" fn cam_ife_csid_ver2_get_evt_payload(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut evt_payload: *mut *mut cam_ife_csid_ver2_evt_payload, mut payload_list: *mut list_head, mut lock: *mut spinlock) -> i32 {
    spin_lock(lock);
    if (list_empty(((payload_list) as *const list_head))) != 0 {
        (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
        spin_unlock(lock);
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_get_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_get_evt_payload\0".as_ptr()) as *const u8), (709 as i32), ((b"No free payload core %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(evt_payload)) = { {
}
((((((((*(payload_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ife_csid_ver2_evt_payload) };
    list_del_init((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head));
    spin_unlock(lock);
    return (0 as i32);
}

// source line 721
unsafe extern "C" fn cam_ife_csid_ver2_put_evt_payload(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut evt_payload: *mut *mut cam_ife_csid_ver2_evt_payload, mut payload_list: *mut list_head, mut lock: *mut spinlock) -> i32 {
    let mut flags: u64 = 0 as u64;
    if (((*(evt_payload))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_put_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_put_evt_payload\0".as_ptr()) as *const u8), (731 as i32), ((b"Invalid payload core %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
 };
        return ((22 as i32)).wrapping_neg();
    }
    { memset((((*(evt_payload))) as *mut core::ffi::c_void), (0 as i32), (56u64)) };
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check(lock));
        }
        {
        }
        {
        }
    }
    list_add_tail((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head), payload_list);
    (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    spin_unlock_irqrestore(lock, flags);
    return (0 as i32);
}

// source line 744
unsafe extern "C" fn cam_ife_csid_ver2_top_info_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut evt_payload: *mut cam_ife_csid_ver2_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    csid_hw = (((*(th_payload)).handler_priv) as *mut cam_ife_csid_ver2_hw);
    rc = cam_ife_csid_ver2_get_evt_payload(csid_hw, (((&raw mut (evt_payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).path_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_top_info_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_top_info_irq_top_half\0".as_ptr()) as *const u8), (760 as i32), ((b"CSID:%u get payload failed, TOP info status: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
 };
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_top_info_irq_top_half\0".as_ptr()) as *const u8), (765 as i32), ((b"CSID:%u TOP info status: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    (*(evt_payload)).irq_reg_val = (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize));
    ktime_get_boottime_ts64((((&raw mut (*(evt_payload)).timestamp)) as *mut timespec64));
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 774
unsafe extern "C" fn cam_ife_csid_ver2_top2_info_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    return cam_ife_csid_ver2_top_info_irq_top_half(evt_id, th_payload);
}

// source line 782
unsafe extern "C" fn cam_ife_csid_ver2_top_err_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut evt_payload: *mut cam_ife_csid_ver2_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    csid_hw = (((*(th_payload)).handler_priv) as *mut cam_ife_csid_ver2_hw);
    rc = cam_ife_csid_ver2_get_evt_payload(csid_hw, (((&raw mut (evt_payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).path_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_top_err_irq_top_half\0".as_ptr()) as *const u8), (797 as i32), ((b"CSID:%u TOP status: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_top_err_irq_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_top_err_irq_top_half\0".as_ptr()) as *const u8), (801 as i32), ((b"CSID:%u TOP status: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
 };
        return rc;
    }
    (*(evt_payload)).irq_reg_val = (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize));
    ktime_get_boottime_ts64((((&raw mut (*(evt_payload)).timestamp)) as *mut timespec64));
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 812
unsafe extern "C" fn cam_ife_csid_ver2_handle_buf_done_irq(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut rc: i32 = (0 as i32);
    csid_hw = (((*(th_payload)).handler_priv) as *mut cam_ife_csid_ver2_hw);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_handle_buf_done_irq\0".as_ptr()) as *const u8), (821 as i32), ((b"CSID:%u Enter\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
    rc = ((cam_irq_controller_handle_irq(((evt_id) as i32), (*(csid_hw)).buf_done_irq_controller, (0 as i32))) as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_handle_buf_done_irq\0".as_ptr()) as *const u8), (824 as i32), ((b"CSID:%u Exit (rc=%d)\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
}
 };
    return (if ((rc) == ((1 as i32))) { (0 as i32) } else { ((22 as i32)).wrapping_neg() });
}

// source line 829
unsafe extern "C" fn cam_ife_csid_ver2_handle_top2_irq(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (((*(th_payload)).handler_priv) as *mut cam_ife_csid_ver2_hw);
    let mut rc: i32 = (0 as i32);
    rc = ((cam_irq_controller_handle_irq(((evt_id) as i32), (*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)), (0 as i32))) as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_handle_top2_irq\0".as_ptr()) as *const u8), (839 as i32), ((b"CSID:%d Exit (rc=%d)\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
}
 };
    return (if ((rc) == ((1 as i32))) { (0 as i32) } else { ((22 as i32)).wrapping_neg() });
}

// source line 844
unsafe extern "C" fn cam_ife_csid_ver2_handle_rx_irq(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut rc: i32 = (0 as i32);
    csid_hw = (((*(th_payload)).handler_priv) as *mut cam_ife_csid_ver2_hw);
    rc = ((cam_irq_controller_handle_irq(((evt_id) as i32), (*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (0 as i32))) as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_handle_rx_irq\0".as_ptr()) as *const u8), (856 as i32), ((b"CSID:%d Exit (rc=%d)\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
}
 };
    return (if ((rc) == ((1 as i32))) { (0 as i32) } else { ((22 as i32)).wrapping_neg() });
}

// source line 861
unsafe extern "C" fn cam_ife_csid_ver2_handle_rx2_irq(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut rc: i32 = (0 as i32);
    csid_hw = (((*(th_payload)).handler_priv) as *mut cam_ife_csid_ver2_hw);
    rc = ((cam_irq_controller_handle_irq(((evt_id) as i32), (*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)), (0 as i32))) as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_handle_rx2_irq\0".as_ptr()) as *const u8), (873 as i32), ((b"CSID:%d Exit (rc=%d)\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
}
 };
    return (if ((rc) == ((1 as i32))) { (0 as i32) } else { ((22 as i32)).wrapping_neg() });
}

// source line 878
unsafe extern "C" fn cam_ife_csid_ver2_handle_path_irq(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut res: *mut cam_isp_resource_node = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (((*((((*((*(res)).hw_intf)).hw_priv) as *mut cam_hw_info))).core_info) as *mut cam_ife_csid_ver2_hw);
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_handle_path_irq\0".as_ptr()) as *const u8), (886 as i32), ((b"CSID:%u %s Enter\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}
 };
    rc = ((cam_irq_controller_handle_irq(((evt_id) as i32), (*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((*(res)).res_id) as isize)), (0 as i32))) as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_handle_path_irq\0".as_ptr()) as *const u8), (889 as i32), ((b"CSID:%u %s Exit (rc=%d)\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), rc);
 };
}
 };
    return (if ((rc) == ((1 as i32))) { (0 as i32) } else { ((22 as i32)).wrapping_neg() });
}

// source line 894
unsafe extern "C" fn cam_ife_csid_ver2_path_err_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut evt_payload: *mut cam_ife_csid_ver2_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut irq_reg_tag: *mut *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    res = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    if (!(!(res).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_path_err_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_path_err_top_half\0".as_ptr()) as *const u8), (909 as i32), ((b"No private returned\0".as_ptr()) as *const u8));
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    hw_info = (((*((*(res)).hw_intf)).hw_priv) as *mut cam_hw_info);
    csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    rc = cam_ife_csid_ver2_get_evt_payload(csid_hw, (((&raw mut (evt_payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).path_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock));
    irq_reg_tag = cam_ife_csid_get_irq_reg_tag_ptr();
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_path_err_top_half\0".as_ptr()) as *const u8), (925 as i32), ((b"CSID:%u %s status: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(irq_reg_tag).wrapping_offset(((*(path_cfg)).irq_reg_idx) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_path_err_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_path_err_top_half\0".as_ptr()) as *const u8), (931 as i32), ((b"CSID:%u %s status: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(irq_reg_tag).wrapping_offset(((*(path_cfg)).irq_reg_idx) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
 };
        return rc;
    }
    (*(evt_payload)).irq_reg_val = (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize));
    ktime_get_boottime_ts64((((&raw mut (*(path_cfg)).error_ts)) as *mut timespec64));
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 943
unsafe extern "C" fn cam_ife_csid_ver2_path_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut evt_payload: *mut cam_ife_csid_ver2_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut irq_reg_tag: *mut *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    res = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    if (!(!(res).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_path_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_path_top_half\0".as_ptr()) as *const u8), (961 as i32), ((b"No private returned\0".as_ptr()) as *const u8));
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    hw_info = (((*((*(res)).hw_intf)).hw_priv) as *mut cam_hw_info);
    csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    rc = cam_ife_csid_ver2_get_evt_payload(csid_hw, (((&raw mut (evt_payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).path_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock));
    irq_reg_tag = cam_ife_csid_get_irq_reg_tag_ptr();
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_path_top_half\0".as_ptr()) as *const u8), (982 as i32), ((b"CSID:%u %s status: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (if ((((*(th_payload)).is_comp_irq) as i32)) != 0 { ((b"COMP_IRQ\0".as_ptr()) as *mut u8) } else { (((*(irq_reg_tag).wrapping_offset(((*(path_cfg)).irq_reg_idx) as isize))) as *mut u8) }), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_path_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_path_top_half\0".as_ptr()) as *const u8), (988 as i32), ((b"CSID:%u %s status: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(irq_reg_tag).wrapping_offset(((*(path_cfg)).irq_reg_idx) as isize)), (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
 };
        return rc;
    }
    (*(evt_payload)).irq_reg_val = (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize));
    if ((((((((*(evt_payload)).irq_reg_val) & ((*(path_reg)).sof_irq_mask))) != 0) || (((((((((*(path_reg)).capabilities) as u64)) & ((128 as u64)))) != 0) && (((((*(evt_payload)).irq_reg_val) & ((*((*(csid_reg)).ipp_mc_reg)).comp_sof_mask))) != 0))))) && (((((*(path_cfg)).handle_camif_irq) as i32)) != 0)) {
        (*(evt_payload)).sof_ts_reg_val = ((cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).timestamp_curr1_sof_addr) as isize) as *mut core::ffi::c_void))) as u64);
        (*(evt_payload)).sof_ts_reg_val = (((((*(evt_payload)).sof_ts_reg_val) << (((32 as i32)) as u32))) | (((cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).timestamp_curr0_sof_addr) as isize) as *mut core::ffi::c_void))) as u64)));
    }
    ktime_get_boottime_ts64((((&raw mut (*(evt_payload)).timestamp)) as *mut timespec64));
    (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 1011
unsafe extern "C" fn cam_ife_csid_ver2_mc_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut evt_payload: *mut cam_ife_csid_ver2_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    let mut res: *mut cam_isp_resource_node = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    if (!(!(res).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_mc_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_mc_top_half\0".as_ptr()) as *const u8), (1022 as i32), ((b"No private returned\0".as_ptr()) as *const u8));
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    (*(th_payload)).is_comp_irq = ((1 as i32)) != 0;
    rc = cam_ife_csid_ver2_path_top_half(evt_id, th_payload);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_mc_top_half\0".as_ptr()) as *const u8), (1030 as i32), ((b"Multi context top half fail\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    evt_payload = (((*(th_payload)).evt_payload_priv) as *mut cam_ife_csid_ver2_evt_payload);
    (*(evt_payload)).is_mc = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 1040
#[inline(always)]
unsafe extern "C" fn cam_ife_csid_ver2_reset_discard_frame_cfg(mut res: *mut cam_isp_resource_node, mut csid_hw: *mut cam_ife_csid_ver2_hw, mut path_cfg: *mut cam_ife_csid_ver2_path_cfg) {
    let mut rc: i32 = 0 as i32;
    (*(path_cfg)).discard_init_frames = ((0 as i32)) != 0;
    (*(path_cfg)).skip_discard_frame_cfg = ((0 as i32)) != 0;
    (*(path_cfg)).num_frames_discard = (0 as u32);
    (*(path_cfg)).sof_cnt = (0 as u32);
    atomic_dec((((&raw mut (*(csid_hw)).discard_frame_per_path)) as *mut atomic_t));
    if (((*(path_cfg)).discard_irq_handle) > ((0 as u32))) {
        rc = cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((*(res)).res_id) as isize)), (*(path_cfg)).discard_irq_handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_reset_discard_frame_cfg\0".as_ptr()) as *const u8), (1064 as i32), ((b"CSID[%u] Failed to unsubscribe input SOF for res: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
        }
        (*(path_cfg)).discard_irq_handle = (0 as u32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_reset_discard_frame_cfg\0".as_ptr()) as *const u8), (1071 as i32), ((b"CSID[%u] Reset discard frame config for res: %s discard_ref_cnt: %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), atomic_read((((((&raw mut (*(csid_hw)).discard_frame_per_path)) as *mut atomic_t)) as *const atomic_t)));
 };
}
 };
}

// source line 1074
unsafe extern "C" fn cam_ife_csid_ver2_discard_sof_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    res = (((*(th_payload)).handler_priv) as *mut cam_isp_resource_node);
    if (!(!(res).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_discard_sof_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_discard_sof_top_half\0".as_ptr()) as *const u8), (1086 as i32), ((b"No private returned\0".as_ptr()) as *const u8));
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    hw_info = (((*((*(res)).hw_intf)).hw_priv) as *mut cam_hw_info);
    csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_discard_sof_top_half\0".as_ptr()) as *const u8), (1097 as i32), ((b"CSID: %u status: 0x%x for res: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(th_payload)).evt_status_arr).wrapping_offset(((*(path_cfg)).irq_reg_idx) as isize)), (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}
 };
    (*(th_payload)).evt_payload_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 1105
unsafe extern "C" fn cam_ife_csid_ver2_discard_sof_pix_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = 0 as u32;
    '__lbl_end: {
        csid_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
        csid_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
        path_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
        if (!(!(handler_priv).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_discard_sof_pix_bottom_half\0".as_ptr()) as *const u8), (1120 as i32), ((b"Invalid handler_priv\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        res = ((handler_priv) as *mut cam_isp_resource_node);
        hw_info = (((*((*(res)).hw_intf)).hw_priv) as *mut cam_hw_info);
        csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
        csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
        path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
        soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
        base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
        path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
        { let __lp = ((&raw mut (*(path_cfg)).sof_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_discard_sof_pix_bottom_half\0".as_ptr()) as *const u8), (1139 as i32), ((b"CSID[%u] Discard frame on %s path, num SOFs: %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), (*(path_cfg)).sof_cnt);
 };
}
 };
        spin_lock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
        if (((*((*(csid_hw)).hw_info)).hw_state) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_discard_sof_pix_bottom_half\0".as_ptr()) as *const u8), (1144 as i32), ((b"CSID[%u] powered down state\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
            break '__lbl_end;
        }
        if (((*(path_cfg)).sof_cnt) == ((*(path_cfg)).num_frames_discard)) {
            if (((((*(path_cfg)).sync_mode) == ((((1 as i32)) as u32)))) || ((((*(path_cfg)).sync_mode) == ((0 as u32))))) {
                val = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*(path_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
                { let __old = val; let __nv = (__old | ((*(path_reg)).resume_frame_boundary)); val = __nv; __nv };
                cam_io_w_mb(val, (((base) as *mut u8).wrapping_offset(((*(path_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_discard_sof_pix_bottom_half\0".as_ptr()) as *const u8), (1159 as i32), ((b"CSID[%u] start cmd programmed for %s sof_cnt %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), (*(path_cfg)).sof_cnt);
 };
}
 };
            }
            cam_ife_csid_ver2_reset_discard_frame_cfg(res, csid_hw, path_cfg);
        }
    } // label: end
    spin_unlock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
    return (0 as i32);
    0 as i32
}

// source line 1168
unsafe extern "C" fn cam_ife_csid_ver2_discard_sof_rdi_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = 0 as u32;
    '__lbl_end: {
        csid_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
        csid_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
        path_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
        if (!(!(handler_priv).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_discard_sof_rdi_bottom_half\0".as_ptr()) as *const u8), (1183 as i32), ((b"Invalid handler_priv\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        res = ((handler_priv) as *mut cam_isp_resource_node);
        hw_info = (((*((*(res)).hw_intf)).hw_priv) as *mut cam_hw_info);
        csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
        csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
        path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
        soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
        base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
        path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
        { let __lp = ((&raw mut (*(path_cfg)).sof_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_discard_sof_rdi_bottom_half\0".as_ptr()) as *const u8), (1200 as i32), ((b"CSID[%u] Discard frame on %s path, num SOFs: %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), (*(path_cfg)).sof_cnt);
 };
}
 };
        spin_lock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
        if (((*((*(csid_hw)).hw_info)).hw_state) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_discard_sof_rdi_bottom_half\0".as_ptr()) as *const u8), (1205 as i32), ((b"CSID[%u] powered down state\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
            break '__lbl_end;
        }
        if (((*(path_cfg)).sof_cnt) == ((*(path_cfg)).num_frames_discard)) {
            val = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*(path_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
            { let __old = val; let __nv = (__old | ((*(path_reg)).resume_frame_boundary)); val = __nv; __nv };
            cam_io_w_mb(val, (((base) as *mut u8).wrapping_offset(((*(path_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_discard_sof_rdi_bottom_half\0".as_ptr()) as *const u8), (1217 as i32), ((b"CSID[%u] start cmd programmed for %s sof_cnt %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), (*(path_cfg)).sof_cnt);
 };
}
 };
            cam_ife_csid_ver2_reset_discard_frame_cfg(res, csid_hw, path_cfg);
        }
    } // label: end
    spin_unlock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
    return (0 as i32);
    0 as i32
}

// source line 1226
unsafe extern "C" fn cam_ife_csid_ver2_stop_csi2_in_err(mut csid_hw: *mut cam_ife_csid_ver2_hw) -> i32 {
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut rx_idx: i32 = 0 as i32;
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_stop_csi2_in_err\0".as_ptr()) as *const u8), (1236 as i32), ((b"CSID:%u Stop csi2 rx\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
    if (((*(csid_hw)).rx_cfg).top_irq_handle) != 0 {
        cam_irq_controller_disable_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), ((*(csid_hw)).rx_cfg).top_irq_handle);
    }
    if (((((*(csid_reg)).num_rx_regs) > ((((1 as i32)) as u32)))) && ((((*(csid_hw)).rx_cfg).rx2_irq_handle) != 0)) {
        cam_irq_controller_disable_irq((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), ((*(csid_hw)).rx_cfg).rx2_irq_handle);
    }
    {
        rx_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rx_idx; let __nv = (__old).wrapping_add(1); rx_idx = __nv; __old }; }
            if !(((((rx_idx) as u32)) < ((*(csid_reg)).num_rx_regs))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut ((*(csid_hw)).rx_cfg).err_irq_handle)) as *mut u32)).wrapping_offset((rx_idx) as isize))) != 0)) {
                continue '__kf_loop_1;
            }
            cam_irq_controller_disable_irq((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((rx_idx) as isize)), (*((((&raw mut ((*(csid_hw)).rx_cfg).err_irq_handle)) as *mut u32)).wrapping_offset((rx_idx) as isize)));
        }
    }
    {
        rx_idx = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = rx_idx; let __nv = (__old).wrapping_add(1); rx_idx = __nv; __old }; }
            if !(((((rx_idx) as u32)) < ((*(csid_reg)).num_rx_regs))) { break '__kf_loop_2; }
            if (!(((*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset((rx_idx) as isize))) != 0)) {
                continue '__kf_loop_2;
            }
            cam_irq_controller_disable_irq((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((rx_idx) as isize)), (*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset((rx_idx) as isize)));
        }
    }
    return (0 as i32);
}

// source line 1270
#[inline(always)]
unsafe extern "C" fn cam_ife_csid_ver2_maskout_rx_irqs(mut csid_hw: *mut cam_ife_csid_ver2_hw) {
    let mut rc: i32 = 0 as i32;
    let mut rx_idx: i32 = 0 as i32;
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
    {
        rx_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rx_idx; let __nv = (__old).wrapping_add(1); rx_idx = __nv; __old }; }
            if !(((((rx_idx) as u32)) < ((*(csid_reg)).num_rx_regs))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut ((*(csid_hw)).rx_cfg).err_irq_handle)) as *mut u32)).wrapping_offset((rx_idx) as isize))) != 0)) {
                continue '__kf_loop_1;
            }
            rc = cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((rx_idx) as isize)), (*((((&raw mut ((*(csid_hw)).rx_cfg).err_irq_handle)) as *mut u32)).wrapping_offset((rx_idx) as isize)));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_maskout_rx_irqs\0".as_ptr()) as *const u8), (1290 as i32), ((b"Failed to unsubscribe rx err[%d] irq for CSID:%u rc:%d\0".as_ptr()) as *const u8), rx_idx, (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
            }
            (*((((&raw mut ((*(csid_hw)).rx_cfg).err_irq_handle)) as *mut u32)).wrapping_offset((rx_idx) as isize)) = (0 as u32);
        }
    }
    {
        rx_idx = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = rx_idx; let __nv = (__old).wrapping_add(1); rx_idx = __nv; __old }; }
            if !(((((rx_idx) as u32)) < ((*(csid_reg)).num_rx_regs))) { break '__kf_loop_2; }
            if (!(((*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset((rx_idx) as isize))) != 0)) {
                continue '__kf_loop_2;
            }
            rc = cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((rx_idx) as isize)), (*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset((rx_idx) as isize)));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_maskout_rx_irqs\0".as_ptr()) as *const u8), (1304 as i32), ((b"Failed to unsubscribe rx info[%d] irq for CSID:%u rc:%d\0".as_ptr()) as *const u8), rx_idx, (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
            }
            (*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset((rx_idx) as isize)) = (0 as u32);
        }
    }
    if (((((*(csid_reg)).num_rx_regs) > ((((1 as i32)) as u32)))) && ((((*(csid_hw)).rx_cfg).rx2_irq_handle) != 0)) {
        rc = cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), ((*(csid_hw)).rx_cfg).rx2_irq_handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_maskout_rx_irqs\0".as_ptr()) as *const u8), (1316 as i32), ((b"Failed to unsubscribe rx2 irq evt in rx for CSID:%u rc:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
        }
        ((*(csid_hw)).rx_cfg).rx2_irq_handle = (0 as u32);
        rc = cam_irq_controller_unregister_dependent((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_maskout_rx_irqs\0".as_ptr()) as *const u8), (1325 as i32), ((b"Failed to unregister rx2 dependent with rx CSID:%u rc: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
        }
    }
    if (((*(csid_hw)).rx_cfg).top_irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), ((*(csid_hw)).rx_cfg).top_irq_handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_maskout_rx_irqs\0".as_ptr()) as *const u8), (1336 as i32), ((b"Failed to unsubscribe rx irq in top for CSID:%u rc:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
        }
        ((*(csid_hw)).rx_cfg).top_irq_handle = (0 as u32);
        rc = cam_irq_controller_unregister_dependent((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_maskout_rx_irqs\0".as_ptr()) as *const u8), (1345 as i32), ((b"Failed to unregister rx dependent with top CSID:%u rc: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
        }
    }
}

// source line 1349
#[inline(always)]
unsafe extern "C" fn cam_ife_csid_ver2_disable_rx_evts(mut csid_hw: *mut cam_ife_csid_ver2_hw) {
    let mut rc: i32 = 0 as i32;
    let mut rx_idx: i32 = 0 as i32;
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
    {
        rx_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = rx_idx; let __nv = (__old).wrapping_add(1); rx_idx = __nv; __old }; }
            if !(((((rx_idx) as u32)) < ((*(csid_reg)).num_rx_regs))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut ((*(csid_hw)).rx_cfg).err_irq_handle)) as *mut u32)).wrapping_offset((rx_idx) as isize))) != 0)) {
                continue '__kf_loop_1;
            }
            rc = cam_irq_controller_unsubscribe_irq_evt((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((rx_idx) as isize)), (*((((&raw mut ((*(csid_hw)).rx_cfg).err_irq_handle)) as *mut u32)).wrapping_offset((rx_idx) as isize)));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_disable_rx_evts\0".as_ptr()) as *const u8), (1369 as i32), ((b"Failed to unsubscribe rx err[%d] irq evt for CSID:%u rc:%d\0".as_ptr()) as *const u8), rx_idx, (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
            }
            (*((((&raw mut ((*(csid_hw)).rx_cfg).err_irq_handle)) as *mut u32)).wrapping_offset((rx_idx) as isize)) = (0 as u32);
        }
    }
    {
        rx_idx = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = rx_idx; let __nv = (__old).wrapping_add(1); rx_idx = __nv; __old }; }
            if !(((((rx_idx) as u32)) < ((*(csid_reg)).num_rx_regs))) { break '__kf_loop_2; }
            if (!(((*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset((rx_idx) as isize))) != 0)) {
                continue '__kf_loop_2;
            }
            rc = cam_irq_controller_unsubscribe_irq_evt((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((rx_idx) as isize)), (*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset((rx_idx) as isize)));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_disable_rx_evts\0".as_ptr()) as *const u8), (1384 as i32), ((b"Failed to unsubscribe rx err[%d] irq evt for CSID:%u rc:%d\0".as_ptr()) as *const u8), rx_idx, (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
            }
            (*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset((rx_idx) as isize)) = (0 as u32);
        }
    }
    if (((((*(csid_reg)).num_rx_regs) > ((((1 as i32)) as u32)))) && ((((*(csid_hw)).rx_cfg).rx2_irq_handle) != 0)) {
        rc = cam_irq_controller_unsubscribe_irq_evt((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), ((*(csid_hw)).rx_cfg).rx2_irq_handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_disable_rx_evts\0".as_ptr()) as *const u8), (1396 as i32), ((b"Failed to unsubscribe rx2 irq evt in rx for CSID:%u rc:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
        }
        ((*(csid_hw)).rx_cfg).rx2_irq_handle = (0 as u32);
        cam_irq_controller_unregister_dependent((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)));
    }
    if (((*(csid_hw)).rx_cfg).top_irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq_evt((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), ((*(csid_hw)).rx_cfg).top_irq_handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_disable_rx_evts\0".as_ptr()) as *const u8), (1411 as i32), ((b"Failed to unsubscribe rx irq evt in top for CSID:%u rc:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
        }
        ((*(csid_hw)).rx_cfg).top_irq_handle = (0 as u32);
        cam_irq_controller_unregister_dependent((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)));
    }
}

// source line 1421
unsafe extern "C" fn cam_ife_csid_ver2_disable_csi2(mut maskout_irqs: bool, mut csid_hw: *mut cam_ife_csid_ver2_hw) -> i32 {
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_disable_csi2\0".as_ptr()) as *const u8), (1426 as i32), ((b"CSID:%u Disable csi2 rx\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
    if (!(((*(csid_hw)).flags).rx_enabled)) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_disable_csi2\0".as_ptr()) as *const u8), (1430 as i32), ((b"CSID:%u Rx already disabled\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
        return (0 as i32);
    }
    if maskout_irqs {
        cam_ife_csid_ver2_maskout_rx_irqs(csid_hw);
    } else {
        cam_ife_csid_ver2_disable_rx_evts(csid_hw);
    }
    ((*(csid_hw)).flags).rx_enabled = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 1444
unsafe extern "C" fn cam_ife_csid_ver2_top2_err_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut evt_payload: *mut cam_ife_csid_ver2_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    csid_hw = (((*(th_payload)).handler_priv) as *mut cam_ife_csid_ver2_hw);
    if (!(!(csid_hw).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_top2_err_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_top2_err_top_half\0".as_ptr()) as *const u8), (1454 as i32), ((b"No private returned\0".as_ptr()) as *const u8));
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    rc = cam_ife_csid_ver2_get_evt_payload(csid_hw, (((&raw mut (evt_payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).path_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_top2_err_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_top2_err_top_half\0".as_ptr()) as *const u8), (1463 as i32), ((b"CSID:%d TOP2 status: 0x%X\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
 };
    } else {
        (*(evt_payload)).irq_reg_val = (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize));
        ktime_get_boottime_ts64((((&raw mut (*(evt_payload)).timestamp)) as *mut timespec64));
        (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    }
    return rc;
}

// source line 1472
#[inline(always)]
unsafe extern "C" fn cam_ife_csid_ver2_rx_err_process_top_half(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut evt_status_arr: *mut u32, mut rx_idx: u32, mut status: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut csi2_reg: *const cam_ife_csid_ver2_csi2_rx_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_csi2_rx_reg_info);
    let mut discard_frame_count: i32 = 0 as i32;
    let mut evt_bitmap: *const u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u64);
    let mut bit_pos: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    csi2_reg = (*(csid_reg)).csi2_reg;
    evt_bitmap = (((&raw const (*((*(csid_reg)).rx_debug_mask)).evt_bitmap)) as *const u64);
    bit_pos = (((&raw const (*((*(csid_reg)).rx_debug_mask)).bit_pos)) as *const u8);
    discard_frame_count = atomic_read((((((&raw mut (*(csid_hw)).discard_frame_per_path)) as *mut atomic_t)) as *const atomic_t));
    if (discard_frame_count) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_rx_err_process_top_half\0".as_ptr()) as *const u8), (1495 as i32), ((b"ignoring rx error (error:0x%x, remaining frames:%d)\0".as_ptr()) as *const u8), (*(evt_status_arr).wrapping_offset(((0 as i32)) as isize)), discard_frame_count);
 };
}
 };
        return ((19 as i32)).wrapping_neg();
    }
    if ((*(csid_hw)).flags).fatal_err_detected {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_rx_err_process_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_rx_err_process_top_half\0".as_ptr()) as *const u8), (1502 as i32), ((b"CSID[%u] already handling fatal error\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    (*(status)) = (*(evt_status_arr).wrapping_offset(((0 as i32)) as isize));
    if (((*(csid_hw)).rx_cfg).epd_supported) != 0 {
        if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((2048 as u64)))) != 0) && (((((((*(status))) as u64)) & ((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((11 as i32)) as isize))) as i32)) as u32))))) != 0)) {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_rx_err_process_top_half\0".as_ptr()) as *const u8), (1512 as i32), ((b"CSID[%u] Rcvd Only ERROR_EOT for EPD sensor\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
            return ((19 as i32)).wrapping_neg();
        }
        { let __lp = (status) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((11 as i32)) as isize))) as i32)) as u32))))) as u32))); *__lp = __nv; __nv };
    }
    if ((((*(status))) & ((*((((&raw const (*(csi2_reg)).fatal_err_mask)) as *const u32)).wrapping_offset((rx_idx) as isize))))) != 0 {
        ((*(csid_hw)).flags).fatal_err_detected = ((1 as i32)) != 0;
        cam_ife_csid_ver2_stop_csi2_in_err(csid_hw);
        return rc;
    }
    if ((((*(status))) & ((*((((&raw const (*(csi2_reg)).part_fatal_err_mask)) as *const u32)).wrapping_offset((rx_idx) as isize))))) != 0 {
        if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((4096 as u64)))) != 0) && (((((((*(status))) as u64)) & ((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((12 as i32)) as isize))) as i32)) as u32))))) != 0)) {
            { let __lp = ((&raw mut ((*(csid_hw)).counters).error_irq_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_rx_err_process_top_half\0".as_ptr()) as *const u8), (1531 as i32), ((b"CSID[%u] Recoverable Error Count:%u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*(csid_hw)).counters).error_irq_count);
 };
}
 };
        }
        if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((524288 as u64)))) != 0) && (((((((*(status))) as u64)) & ((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((19 as i32)) as isize))) as i32)) as u32))))) != 0)) {
            count_mipi_error((*(csid_hw)).res_type);
            { let __lp = ((&raw mut ((*(csid_hw)).counters).crc_error_irq_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if ((((*(csid_hw)).counters).crc_error_irq_count) > ((*(csid_hw)).crc_error_threshold)) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_rx_err_process_top_half\0".as_ptr()) as *const u8), (1543 as i32), ((b"CSID[%u] Recoverable CRC Error Count: %u, CRC Error threshold: %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*(csid_hw)).counters).crc_error_irq_count, (*(csid_hw)).crc_error_threshold);
 };
}
 };
            }
            if (((cam_csiphy_xm_data).crc_force_full_recovery) == ((((1 as i32)) as u32))) {
                (*(csid_hw)).crc_error_threshold = (0 as u32);
                ((*(csid_hw)).counters).crc_error_irq_count = (((*(csid_hw)).crc_error_threshold).wrapping_add((((1 as i32)) as u32)));
                (cam_csiphy_xm_data).crc_occurred = (((1 as i32)) as u32);
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_process_top_half\0".as_ptr()) as *const u8), (1551 as i32), ((b"PHY_CRC_ERROR: Long pkt payload CRC mismatch %d\0".as_ptr()) as *const u8), (*(status)));
 };
            }
        }
        if ((((((*(csid_hw)).counters).error_irq_count) > ((((100 as i32)) as u32)))) || (((((*(csid_hw)).counters).crc_error_irq_count) > ((*(csid_hw)).crc_error_threshold)))) {
            ((*(csid_hw)).flags).fatal_err_detected = ((1 as i32)) != 0;
            cam_ife_csid_ver2_stop_csi2_in_err(csid_hw);
        }
    }
    return rc;
}

// source line 1566
unsafe extern "C" fn cam_ife_csid_ver2_rx_err_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut status: u32 = (0 as u32);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut evt_payload: *mut cam_ife_csid_ver2_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    csid_hw = (((*(th_payload)).handler_priv) as *mut cam_ife_csid_ver2_hw);
    if (!(!(csid_hw).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_rx_err_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_top_half\0".as_ptr()) as *const u8), (1577 as i32), ((b"No private returned\0".as_ptr()) as *const u8));
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    rc = cam_ife_csid_ver2_rx_err_process_top_half(csid_hw, (*(th_payload)).evt_status_arr, (0 as u32), (((&raw mut (status))) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_top_half\0".as_ptr()) as *const u8), (1584 as i32), ((b"CSID:%d rx_idx:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (0 as i32));
 };
        return rc;
    }
    rc = cam_ife_csid_ver2_get_evt_payload(csid_hw, (((&raw mut (evt_payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).rx_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).rx_payload_lock)) as *mut spinlock));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_rx_err_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_rx_err_top_half\0".as_ptr()) as *const u8), (1594 as i32), ((b"CSID:%u status: 0x%X\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
 };
    } else {
        (*(evt_payload)).irq_reg_val = status;
        ktime_get_boottime_ts64((((&raw mut (*(evt_payload)).timestamp)) as *mut timespec64));
        (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    }
    return rc;
}

// source line 1603
unsafe extern "C" fn cam_ife_csid_ver2_rx2_err_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut status: u32 = (0 as u32);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut evt_payload: *mut cam_ife_csid_ver2_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    csid_hw = (((*(th_payload)).handler_priv) as *mut cam_ife_csid_ver2_hw);
    if (!(!(csid_hw).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_rx2_err_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx2_err_top_half\0".as_ptr()) as *const u8), (1614 as i32), ((b"No private returned\0".as_ptr()) as *const u8));
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    rc = cam_ife_csid_ver2_rx_err_process_top_half(csid_hw, (*(th_payload)).evt_status_arr, (((1 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx2_err_top_half\0".as_ptr()) as *const u8), (1622 as i32), ((b"CSID:%d rx_idx:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (1 as i32));
 };
        return rc;
    }
    rc = cam_ife_csid_ver2_get_evt_payload(csid_hw, (((&raw mut (evt_payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).rx_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).rx_payload_lock)) as *mut spinlock));
    if (rc) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_rx2_err_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_rx2_err_top_half\0".as_ptr()) as *const u8), (1632 as i32), ((b"CSID:%d status: 0x%X\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
 };
    } else {
        (*(evt_payload)).irq_reg_val = status;
        ktime_get_boottime_ts64((((&raw mut (*(evt_payload)).timestamp)) as *mut timespec64));
        (*(th_payload)).evt_payload_priv = ((evt_payload) as *mut core::ffi::c_void);
    }
    return rc;
}

// source line 1641
unsafe extern "C" fn __cam_ife_csid_ver2_parse_short_pkt_type(mut data_type: u32) -> *const u8 {
    match ((data_type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"Frame Start Code\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"Frame End Code\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"Line Start Code\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"Line End Code\0".as_ptr()) as *const u8);
        },
        4 | 5 | 6 | 7 => '__kf_sw_1: {
            return ((b"Reserved\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Invalid\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 1662
unsafe extern "C" fn cam_ife_csid_ver2_handle_rx_debug_event(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut rx_idx: u32, mut bit_pos: u32, mut rst_strobe_val: *mut u32) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut csi2_reg: *const cam_ife_csid_ver2_csi2_rx_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_csi2_rx_reg_info);
    let mut mask: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut val2: u32 = 0 as u32;
    let mut dbg_bit_pos: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut evt_bitmap: *const u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u64);
    let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    csi2_reg = (*(csid_reg)).csi2_reg;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    mask = (((((1 as u64)) << ((bit_pos) as u32))) as u32);
    dbg_bit_pos = (((&raw const (*((*(csid_reg)).rx_debug_mask)).bit_pos)) as *const u8);
    evt_bitmap = (((&raw const (*((*(csid_reg)).rx_debug_mask)).evt_bitmap)) as *const u64);
    ktime_get_boottime_ts64((((&raw mut (ts))) as *mut timespec64));
    if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((256 as u64)))) != 0) && (((((mask) as u64)) == ((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((8 as i32)) as isize))) as i32)) as u32)))))) {
        val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_long_pkt_0_addr) as isize) as *mut core::ffi::c_void));
        val2 = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_long_pkt_1_addr) as isize) as *mut core::ffi::c_void));
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_handle_rx_debug_event\0".as_ptr()) as *const u8), (1693 as i32), ((b"CSID[%u] LONG_PKT_CAPTURED occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (ts).tv_sec, (ts).tv_nsec);
 };
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_handle_rx_debug_event\0".as_ptr()) as *const u8), (1695 as i32), ((b"The header of the first long pkt matching the configured vc-dt has been captured\0".as_ptr()) as *const u8));
 };
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_handle_rx_debug_event\0".as_ptr()) as *const u8), (1700 as i32), ((b"Virtual Channel: %u, Data Type: %u, Word Count: %u, Error Correction Code: %u\0".as_ptr()) as *const u8), ((((val) & ((*(csi2_reg)).vc_mask))) >> (((*(csi2_reg)).vc_shift) as u32)), ((((val) & ((*(csi2_reg)).dt_mask))) >> (((*(csi2_reg)).dt_shift) as u32)), ((((val) & ((*(csi2_reg)).wc_mask))) >> (((*(csi2_reg)).wc_shift) as u32)), val2);
 };
        { let __lp = (rst_strobe_val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((*(csi2_reg)).long_pkt_strobe_rst_shift) as u32))) as u32))); *__lp = __nv; __nv };
    } else {
        if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((512 as u64)))) != 0) && (((((mask) as u64)) == ((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((9 as i32)) as isize))) as i32)) as u32)))))) {
            val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_short_pkt_0_addr) as isize) as *mut core::ffi::c_void));
            val2 = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_short_pkt_1_addr) as isize) as *mut core::ffi::c_void));
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_handle_rx_debug_event\0".as_ptr()) as *const u8), (1711 as i32), ((b"CSID[%u] SHORT_PKT_CAPTURED occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (ts).tv_sec, (ts).tv_nsec);
 };
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_handle_rx_debug_event\0".as_ptr()) as *const u8), (1713 as i32), ((b"The header of the first short pkt matching the configured vc-dt has been captured\0".as_ptr()) as *const u8));
 };
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_handle_rx_debug_event\0".as_ptr()) as *const u8), (1719 as i32), ((b"Virtual Channel: %u, Data Type: %s, Frame Line Count: %u, Error Correction Code: %u\0".as_ptr()) as *const u8), ((((val) & ((*(csi2_reg)).vc_mask))) >> (((*(csi2_reg)).vc_shift) as u32)), __cam_ife_csid_ver2_parse_short_pkt_type(((((val) & ((*(csi2_reg)).dt_mask))) >> (((*(csi2_reg)).dt_shift) as u32))), ((((val) & ((*(csi2_reg)).wc_mask))) >> (((*(csi2_reg)).wc_shift) as u32)), val2);
 };
            { let __lp = (rst_strobe_val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((*(csi2_reg)).short_pkt_strobe_rst_shift) as u32))) as u32))); *__lp = __nv; __nv };
        } else {
            if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((1024 as u64)))) != 0) && (((((mask) as u64)) == ((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((10 as i32)) as isize))) as i32)) as u32)))))) {
                val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_cphy_pkt_hdr_addr) as isize) as *mut core::ffi::c_void));
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_handle_rx_debug_event\0".as_ptr()) as *const u8), (1728 as i32), ((b"CSID[%u] CPHY_PKT_HDR_CAPTURED occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (ts).tv_sec, (ts).tv_nsec);
 };
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_handle_rx_debug_event\0".as_ptr()) as *const u8), (1730 as i32), ((b"The header of the first cphy pkt matching the configured vc-dt has been captured\0".as_ptr()) as *const u8));
 };
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_handle_rx_debug_event\0".as_ptr()) as *const u8), (1735 as i32), ((b"Virtual Channel: %u, Data Type: %u, Word Count: %u\0".as_ptr()) as *const u8), ((((val) & ((*(csi2_reg)).vc_mask))) >> (((*(csi2_reg)).vc_shift) as u32)), ((((val) & ((*(csi2_reg)).dt_mask))) >> (((*(csi2_reg)).dt_shift) as u32)), ((((val) & ((*(csi2_reg)).wc_mask))) >> (((*(csi2_reg)).wc_shift) as u32)));
 };
                { let __lp = (rst_strobe_val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((*(csi2_reg)).cphy_pkt_strobe_rst_shift) as u32))) as u32))); *__lp = __nv; __nv };
            } else {
                if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((4194304 as u64)))) != 0) && (((((mask) as u64)) == ((((1 as u64)) << (((((*(dbg_bit_pos).wrapping_offset(((22 as i32)) as isize))) as i32)) as u32)))))) {
                    val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).cap_unmap_long_pkt_hdr_0_addr) as isize) as *mut core::ffi::c_void));
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_handle_rx_debug_event\0".as_ptr()) as *const u8), (1746 as i32), ((b"CSID[%u] UNMAPPED_VC_DT occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (ts).tv_sec, (ts).tv_nsec);
 };
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_handle_rx_debug_event\0".as_ptr()) as *const u8), (1748 as i32), ((b"Sensor: A long packet has a VC_DT combination that is not configured for IPP or RDIs\0".as_ptr()) as *const u8));
 };
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_handle_rx_debug_event\0".as_ptr()) as *const u8), (1753 as i32), ((b"Virtual Channel: %u, Data Type: %u, Word Count: %u\0".as_ptr()) as *const u8), ((((val) & ((*(csi2_reg)).vc_mask))) >> (((*(csi2_reg)).vc_shift) as u32)), ((((val) & ((*(csi2_reg)).dt_mask))) >> (((*(csi2_reg)).dt_shift) as u32)), ((((val) & ((*(csi2_reg)).wc_mask))) >> (((*(csi2_reg)).wc_shift) as u32)));
 };
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_handle_rx_debug_event\0".as_ptr()) as *const u8), (1755 as i32), ((b"SW Programming: Populate or Disable the VC DT in sensor driver XML\0".as_ptr()) as *const u8));
 };
                    { let __lp = ((&raw mut ((*(csid_hw)).counters).error_irq_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_handle_rx_debug_event\0".as_ptr()) as *const u8), (1761 as i32), ((b"CSID[%u] Recoverable Error Count:%u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*(csid_hw)).counters).error_irq_count);
 };
}
 };
                    { let __lp = (rst_strobe_val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((*(csi2_reg)).unmapped_pkt_strobe_rst_shift) as u32))) as u32))); *__lp = __nv; __nv };
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_handle_rx_debug_event\0".as_ptr()) as *const u8), (1769 as i32), ((b"CSID[%u] RX_IRQ: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*((((((((*(csid_reg)).rx_irq_desc) as *mut [cam_ife_csid_irq_desc; 32])).wrapping_offset((rx_idx) as isize))) as *const cam_ife_csid_irq_desc)).wrapping_offset((bit_pos) as isize))).desc);
 };
}
 };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1775
unsafe extern "C" fn cam_ife_csid_ver2_rx2_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut csi2_reg: *const cam_ife_csid_ver2_csi2_rx_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_csi2_rx_reg_info);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut irq_status: u32 = 0 as u32;
    let mut rst_strobe_val: u32 = (0 as u32);
    let mut bit_pos: u32 = (0 as u32);
    let mut bit_set: u32 = (0 as u32);
    csid_hw = (((*(th_payload)).handler_priv) as *mut cam_ife_csid_ver2_hw);
    if (!(!(csid_hw).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_rx2_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx2_top_half\0".as_ptr()) as *const u8), (1789 as i32), ((b"No private returned\0".as_ptr()) as *const u8));
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    irq_status = (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize));
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    csi2_reg = (*(csid_reg)).csi2_reg;
    '__kf_loop_1: while (irq_status) != 0 {
        bit_set = ((irq_status) & ((((1 as i32)) as u32)));
        if (((bit_set) != 0) && (((((((1 as u64)) << ((bit_pos) as u32))) & ((((*((((&raw mut ((*(csid_hw)).debug_info).rx_mask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u64)))) != 0)) {
            cam_ife_csid_ver2_handle_rx_debug_event(csid_hw, (((1 as i32)) as u32), bit_pos, (((&raw mut (rst_strobe_val))) as *mut u32));
        }
        { let __old = bit_pos; let __nv = (__old).wrapping_add(1); bit_pos = __nv; __old };
        { let __old = irq_status; let __nv = (__old >> (((1 as i32)) as u32)); irq_status = __nv; __nv };
    }
    if (((rst_strobe_val) != 0) && ((((*(csid_hw)).debug_info).rst_capture_strobes) != 0)) {
        let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
        cam_io_w_mb(rst_strobe_val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).rst_strobes_addr) as isize) as *mut core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 1819
unsafe extern "C" fn cam_ife_csid_ver2_rx_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut csi2_reg: *const cam_ife_csid_ver2_csi2_rx_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_csi2_rx_reg_info);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut irq_status: u32 = 0 as u32;
    let mut rst_strobe_val: u32 = (0 as u32);
    let mut bit_pos: u32 = (0 as u32);
    let mut bit_set: u32 = (0 as u32);
    csid_hw = (((*(th_payload)).handler_priv) as *mut cam_ife_csid_ver2_hw);
    if (!(!(csid_hw).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_rx_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_top_half\0".as_ptr()) as *const u8), (1833 as i32), ((b"No private returned\0".as_ptr()) as *const u8));
 };
 };
        return ((19 as i32)).wrapping_neg();
    }
    irq_status = (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize));
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    csi2_reg = (*(csid_reg)).csi2_reg;
    '__kf_loop_1: while (irq_status) != 0 {
        bit_set = ((irq_status) & ((((1 as i32)) as u32)));
        if (((bit_set) != 0) && (((((((1 as u64)) << ((bit_pos) as u32))) & ((((*((((&raw mut ((*(csid_hw)).debug_info).rx_mask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)))) != 0)) {
            cam_ife_csid_ver2_handle_rx_debug_event(csid_hw, (0 as u32), bit_pos, (((&raw mut (rst_strobe_val))) as *mut u32));
        }
        { let __old = bit_pos; let __nv = (__old).wrapping_add(1); bit_pos = __nv; __old };
        { let __old = irq_status; let __nv = (__old >> (((1 as i32)) as u32)); irq_status = __nv; __nv };
    }
    if (((rst_strobe_val) != 0) && ((((*(csid_hw)).debug_info).rst_capture_strobes) != 0)) {
        let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
        cam_io_w_mb(rst_strobe_val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).rst_strobes_addr) as isize) as *mut core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 1863
#[inline(always)]
unsafe extern "C" fn cam_ife_csid_ver2_input_core_to_hw_idx(mut core_sel: i32) -> u32 {
    match ((core_sel) as i128) {
        2 => '__kf_sw_1: {
            return (0 as u32);
        },
        3 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((65535 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 1877
unsafe extern "C" fn cam_ife_csid_ver2_read_debug_err_vectors(mut csid_hw: *mut cam_ife_csid_ver2_hw) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut timestamp: u64 = 0 as u64;
    let mut temp: u32 = 0 as u32;
    let mut debug_vec_error_reg: [u32; 3] = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut log_buf: [u8; 1024] = { let mut __init: [u8; 1024] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut len: u64 = (0 as u64);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    if (!(((((((*((*(csid_reg)).cmn_reg)).capabilities) as u64)) & ((256 as u64)))) != 0)) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            cam_io_w_mb(((((i) << (((1 as i32)) as u32))) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).debug_err_vec_cfg) as isize) as *mut core::ffi::c_void));
            timestamp = __cam_ife_csid_ver2_get_time_stamp(((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base, (*((*(csid_reg)).cmn_reg)).debug_err_vec_ts_lb, (*((*(csid_reg)).cmn_reg)).debug_err_vec_ts_mb, ((0 as i32)) != 0, (0 as u32));
            if (!((timestamp) != 0)) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_read_debug_err_vectors\0".as_ptr()) as *const u8), (1907 as i32), ((b"Debug IRQ vectors already read, skip\0".as_ptr()) as *const u8));
 };
}
 };
                return;
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((3 as i32)))) { break '__kf_loop_2; }
                    if (((*((((&raw const (*((*(csid_reg)).cmn_reg)).debug_err_vec_irq)) as *const u32)).wrapping_offset((j) as isize))) == ((0 as u32))) {
                        break '__kf_loop_2;
                    }
                    temp = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*((*(csid_reg)).cmn_reg)).debug_err_vec_irq)) as *const u32)).wrapping_offset((j) as isize))) as isize) as *mut core::ffi::c_void));
                    { let __old = temp; let __nv = (__old ^ ((*((((&raw mut (debug_vec_error_reg))) as *mut u32)).wrapping_offset((j) as isize)))); temp = __nv; __nv };
                    { let __lp = ((((((&raw mut (debug_vec_error_reg))) as *mut u32)).wrapping_offset((j) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (temp)); *__lp = __nv; __nv };
                    k = (0 as i32);
                    '__kf_loop_3: while (temp) != 0 {
                        if (((temp) & ((((1 as i32)) as u32)))) != 0 {
                            cam_print_to_buffer((((&raw mut (log_buf))) as *mut u8), (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((3 as i32)) as u32), (((3 as i32)) as u64), ((b"%s \0".as_ptr()) as *const u8), (*((((((((*(csid_reg)).debug_vec_desc) as *mut [*const u8; 32])).wrapping_offset((j) as isize))) as *mut *const u8)).wrapping_offset((k) as isize)));
                        }
                        { let __old = temp; let __nv = (__old >> (((1 as i32)) as u32)); temp = __nv; __nv };
                        { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old };
                    }
                }
            }
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_read_debug_err_vectors\0".as_ptr()) as *const u8), (1931 as i32), ((b"Error(s) that occurred in time order %d at timestamp %lld: %s\0".as_ptr()) as *const u8), i, timestamp, (((&raw mut (log_buf))) as *mut u8));
 };
            memset((((((&raw mut (log_buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (1024 as u64));
        }
    }
    cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).debug_err_vec_cfg) as isize) as *mut core::ffi::c_void));
}

// source line 1939
unsafe extern "C" fn cam_ife_csid_ver2_handle_event_err(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut irq_status: u32, mut err_type: u32, mut is_secondary: bool, mut res: *mut cam_isp_resource_node) -> i32 {
    let mut err_evt_info: cam_isp_hw_error_event_info = core::mem::zeroed::<cam_isp_hw_error_event_info>();
    let mut evt: cam_isp_hw_event_info = { let mut __init: cam_isp_hw_event_info = core::mem::zeroed();
__init.res_type = (0 as u32);
__init };
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    if (!(((*(csid_hw)).event_cb).is_some())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_handle_event_err\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_handle_event_err\0".as_ptr()) as *const u8), (1952 as i32), ((b"CSID[%u] event cb not registered\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
 };
        return (0 as i32);
    }
    if ((*(csid_hw)).flags).pf_err_detected {
        return (0 as i32);
    }
    (evt).hw_idx = (*((*(csid_hw)).hw_intf)).hw_idx;
    (evt).reg_val = irq_status;
    (evt).hw_type = (0 as u32);
    (evt).is_secondary_evt = is_secondary;
    (err_evt_info).err_type = err_type;
    (evt).event_data = (((((&raw mut (err_evt_info))) as *mut cam_isp_hw_error_event_info)) as *mut core::ffi::c_void);
    if (!(is_secondary)) {
        if !(res).is_null() {
            cam_ife_csid_ver2_print_debug_reg_status(csid_hw, res);
            path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
            (evt).res_id = (*(res)).res_id;
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_handle_event_err\0".as_ptr()) as *const u8), (1979 as i32), ((b"csid[%u] Res:%s Err 0x%x status 0x%x time_stamp: %lld:%09lld\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), err_type, irq_status, ((*(path_cfg)).error_ts).tv_sec, ((*(path_cfg)).error_ts).tv_nsec);
 };
        } else {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_handle_event_err\0".as_ptr()) as *const u8), (1983 as i32), ((b"csid[%u] Rx Err: 0x%x status 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, err_type, irq_status);
 };
        }
    }
    (evt).in_core_idx = cam_ife_csid_ver2_input_core_to_hw_idx(((((*(csid_hw)).top_cfg).input_core_type) as i32));
    cam_ife_csid_ver2_print_hbi_vbi(csid_hw);
    cam_ife_csid_ver2_print_camif_timestamps(csid_hw);
    cam_ife_csid_ver2_read_debug_err_vectors(csid_hw);
    (((*(csid_hw)).event_cb).unwrap_unchecked())((*(csid_hw)).token, (0 as u32), (((((&raw mut (evt))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 2001
unsafe extern "C" fn cam_ife_csid_ver2_rx_err_process_bottom_half(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut payload: *mut cam_ife_csid_ver2_evt_payload, mut rx_idx: u32) -> i32 {
    let mut csi2_reg: *const cam_ife_csid_ver2_csi2_rx_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_csi2_rx_reg_info);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut irq_status: u32 = 0 as u32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut log_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rx_irq_status: u32 = 0 as u32;
    let mut data_idx: i32 = 0 as i32;
    let mut total_crc: u32 = 0 as u32;
    let mut long_pkt_ftr_val: u32 = 0 as u32;
    let mut event_type: u32 = 0 as u32;
    let mut len: u64 = 0 as u64;
    let mut i: u64 = 0 as u64;
    let mut val: u32 = 0 as u32;
    let mut evt_bitmap: *const u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u64);
    let mut bit_pos: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut irq_reg_val: u32 = 0 as u32;
    let mut phy_idx: i32 = 0 as i32;
    let mut p: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut phy_index: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    let mut lane_overflow: bool = false;
    let mut lane_sot_lost: bool = false;
    let mut lane_eot_lost: bool = false;
    let mut tmp_buf: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    let mut tmp_len: i32 = 0 as i32;
    '__lbl_unlock: {
        csi2_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_csi2_rx_reg_info);
        csid_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
        irq_status = (0 as u32);
        soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
        log_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        rx_irq_status = (0 as u32);
        data_idx = (0 as i32);
        event_type = (0 as u32);
        len = (0 as u64);
        val = (0 as u32);
        evt_bitmap = (core::ptr::null_mut::<core::ffi::c_void>() as *const u64);
        bit_pos = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        irq_reg_val = (*(payload)).irq_reg_val;
        phy_idx = (0 as i32);
        p = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        phy_index = (0 as u8);
        ret = (0 as i32);
        soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
        csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
        csi2_reg = (*(csid_reg)).csi2_reg;
        evt_bitmap = (((&raw const (*((*(csid_reg)).rx_debug_mask)).evt_bitmap)) as *const u64);
        bit_pos = (((&raw const (*((*(csid_reg)).rx_debug_mask)).bit_pos)) as *const u8);
        irq_status = ((irq_reg_val) & ((*((((&raw const (*(csi2_reg)).fatal_err_mask)) as *const u32)).wrapping_offset((rx_idx) as isize))));
        phy_idx = ((((((*(csid_hw)).rx_cfg).phy_sel).wrapping_sub((*((*(csid_reg)).cmn_reg)).phy_sel_base_idx))) as i32);
        log_buf = (((&raw mut (*(csid_hw)).log_buf)) as *mut u8);
        (*(log_buf).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        if (!(((*(csid_hw)).flags).device_enabled)) {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8), (2048 as i32), ((b"CSID[%u] bottom-half after stop [0x%x]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, irq_status);
 };
}
 };
            return (0 as i32);
        }
        spin_lock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
        if (((*((*(csid_hw)).hw_info)).hw_state) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8), (2055 as i32), ((b"CSID[%u] powered down state\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
            break '__lbl_unlock;
        }
        if (irq_status) != 0 {
            lane_overflow = ((0 as i32)) != 0;
            lane_sot_lost = ((0 as i32)) != 0;
            lane_eot_lost = ((0 as i32)) != 0;
            tmp_len = (0 as i32);
            {
                i = (0 as u64);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((4 as i32)) as u64)))) { break '__kf_loop_1; }
                    if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((((32768 as u64)) << ((i) as u32))))) != 0) && ((((((irq_status) as u64)) & ((((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((15 as i32)) as isize))) as i32)) as u32))) << ((i) as u32))))) != 0)) {
                        { let __old = tmp_len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (tmp_buf))) as *mut u8)).wrapping_offset((tmp_len) as isize), (((((10 as i32)).wrapping_sub(tmp_len))) as u64), ((b" %zu\0".as_ptr()) as *const u8), i)); tmp_len = __nv; __nv };
                        lane_overflow = ((1 as i32)) != 0;
                    }
                }
            }
            if lane_overflow {
                { let __old = event_type; let __nv = (__old | ((((512 as i32)) as u32))); event_type = __nv; __nv };
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"DLn_FIFO_OVERFLOW, Lanes:%s, occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), (((&raw mut (tmp_buf))) as *mut u8), ((*(payload)).timestamp).tv_sec, ((*(payload)).timestamp).tv_nsec);
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"System: Data has been lost when transferring from PHY to CSID\0".as_ptr()) as *const u8));
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Debug: Check PHY clock, CSID clock and possible skew among the data lanes\0".as_ptr()) as *const u8));
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"DPHY: Enable skew calibration for datarate > 1.5Gbps/lane\0".as_ptr()) as *const u8));
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"CPHY: Perform CDR tuning\0".as_ptr()) as *const u8));
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Current CSID clock rate: %lluHz\0".as_ptr()) as *const u8), (*(csid_hw)).clk_rate);
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8), (2092 as i32), ((b"CSID[%u] Fatal Errors: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, log_buf);
 };
                count_ife_error(((phy_idx) as u32));
                count_mipi_error((*(csid_hw)).res_type);
            }
            tmp_len = (0 as i32);
            len = (0 as u64);
            {
                i = (0 as u64);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((4 as i32)) as u64)))) { break '__kf_loop_2; }
                    if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((((4294967296 as u64)) << ((i) as u32))))) != 0) && ((((((irq_status) as u64)) & ((((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((32 as i32)) as isize))) as i32)) as u32))) << ((i) as u32))))) != 0)) {
                        { let __old = tmp_len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (tmp_buf))) as *mut u8)).wrapping_offset((tmp_len) as isize), (((((10 as i32)).wrapping_sub(tmp_len))) as u64), ((b" %zu\0".as_ptr()) as *const u8), i)); tmp_len = __nv; __nv };
                        lane_sot_lost = ((1 as i32)) != 0;
                    }
                }
            }
            if lane_sot_lost {
                { let __old = event_type; let __nv = (__old | ((((524288 as i32)) as u32))); event_type = __nv; __nv };
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"DLn_SOT_LOST, Lanes:%s, occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), (((&raw mut (tmp_buf))) as *mut u8), ((*(payload)).timestamp).tv_sec, ((*(payload)).timestamp).tv_nsec);
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Sensor: Timing signals are missed received in the CPHY packet\0".as_ptr()) as *const u8));
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Debug: Check PHY/sensor config\0".as_ptr()) as *const u8));
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8), (2120 as i32), ((b"CSID[%u] Fatal Errors: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, log_buf);
 };
                count_mipi_error((*(csid_hw)).res_type);
            }
            tmp_len = (0 as i32);
            len = (0 as u64);
            {
                i = (0 as u64);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((4 as i32)) as u64)))) { break '__kf_loop_3; }
                    if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((((268435456 as u64)) << ((i) as u32))))) != 0) && ((((((irq_status) as u64)) & ((((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((28 as i32)) as isize))) as i32)) as u32))) << ((i) as u32))))) != 0)) {
                        { let __old = tmp_len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (tmp_buf))) as *mut u8)).wrapping_offset((tmp_len) as isize), (((((10 as i32)).wrapping_sub(tmp_len))) as u64), ((b" %zu\0".as_ptr()) as *const u8), i)); tmp_len = __nv; __nv };
                        lane_eot_lost = ((1 as i32)) != 0;
                    }
                }
            }
            if lane_eot_lost {
                { let __old = event_type; let __nv = (__old | ((((32768 as i32)) as u32))); event_type = __nv; __nv };
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"DLn_EOT_LOST, Lanes:%s, occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), (((&raw mut (tmp_buf))) as *mut u8), ((*(payload)).timestamp).tv_sec, ((*(payload)).timestamp).tv_nsec);
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Sensor: Timing signals are missed received in the CPHY packet\0".as_ptr()) as *const u8));
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Debug: Check PHY/sensor config\0".as_ptr()) as *const u8));
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8), (2147 as i32), ((b"CSID[%u] Fatal Errors: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, log_buf);
 };
                count_ife_error(((phy_idx) as u32));
                count_mipi_error((*(csid_hw)).res_type);
            }
            len = (0 as u64);
            if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((8192 as u64)))) != 0) && ((((((irq_status) as u64)) & ((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((13 as i32)) as isize))) as i32)) as u32))))) != 0)) {
                { let __old = event_type; let __nv = (__old | ((((1024 as i32)) as u32))); event_type = __nv; __nv };
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"CPHY_PACKET_HEADER_CRC occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), ((*(payload)).timestamp).tv_sec, ((*(payload)).timestamp).tv_nsec);
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Sensor: All CPHY packet headers received are corrupted\0".as_ptr()) as *const u8));
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Debug: Check sensor data rate in output pixel clock in XML for proper PHY configuration\0".as_ptr()) as *const u8));
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8), (2165 as i32), ((b"CSID[%u] Fatal Errors: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, log_buf);
 };
                count_ife_error(((phy_idx) as u32));
                count_mipi_error((*(csid_hw)).res_type);
            }
            len = (0 as u64);
            if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((8388608 as u64)))) != 0) && ((((((irq_status) as u64)) & ((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((23 as i32)) as isize))) as i32)) as u32))))) != 0)) {
                { let __old = event_type; let __nv = (__old | ((((2048 as i32)) as u32))); event_type = __nv; __nv };
                val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_long_pkt_0_addr) as isize) as *mut core::ffi::c_void));
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"STREAM_UNDERFLOW occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), ((*(payload)).timestamp).tv_sec, ((*(payload)).timestamp).tv_nsec);
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Sensor: Long packet payload size is less than payload header size, resulting a corrupted frame\0".as_ptr()) as *const u8));
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Debug: Perform PHY Tuning/Check sensor limitations\0".as_ptr()) as *const u8));
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Word Count: %u\0".as_ptr()) as *const u8), ((val) & ((((65535 as i32)) as u32))));
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8), (2188 as i32), ((b"CSID[%u] Fatal Errors: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, log_buf);
 };
                count_ife_error(((phy_idx) as u32));
                count_mipi_error((*(csid_hw)).res_type);
            }
            len = (0 as u64);
            if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((1048576 as u64)))) != 0) && ((((((irq_status) as u64)) & ((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((20 as i32)) as isize))) as i32)) as u32))))) != 0)) {
                { let __old = event_type; let __nv = (__old | ((((1024 as i32)) as u32))); event_type = __nv; __nv };
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"DPHY_PACKET_HEADER_ECC_DETECTED occurred on [%llu: %09llu]\0".as_ptr()) as *const u8), ((*(payload)).timestamp).tv_sec, ((*(payload)).timestamp).tv_nsec);
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Sensor: A short or long packet is corrupted and cannot be recovered\0".as_ptr()) as *const u8));
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Debug: Check sensor datarate in output pixel clock in XML for proper PHY configuration\0".as_ptr()) as *const u8));
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Error Correction Code: 0x%x\0".as_ptr()) as *const u8), cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_long_pkt_1_addr) as isize) as *mut core::ffi::c_void)));
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8), (2210 as i32), ((b"CSID[%u] Fatal Errors: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, log_buf);
 };
                count_ife_error(((phy_idx) as u32));
                count_mipi_error((*(csid_hw)).res_type);
            }
            len = (0 as u64);
            if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((16777216 as u64)))) != 0) && ((((((irq_status) as u64)) & ((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((24 as i32)) as isize))) as i32)) as u32))))) != 0)) {
                { let __old = event_type; let __nv = (__old | ((((8192 as i32)) as u32))); event_type = __nv; __nv };
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"UNBOUNDED_FRAME: Frame started with EOF or No EOF\0".as_ptr()) as *const u8));
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8), (2223 as i32), ((b"CSID[%u] Fatal Errors: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, log_buf);
 };
                count_mipi_error((*(csid_hw)).res_type);
            }
            len = (0 as u64);
            if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((2048 as u64)))) != 0) && ((((((irq_status) as u64)) & ((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((11 as i32)) as isize))) as i32)) as u32))))) != 0)) {
                { let __old = event_type; let __nv = (__old | ((((32768 as i32)) as u32))); event_type = __nv; __nv };
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"CPHY_EOT_RECEPTION: No EOT on lane/s, is_EPD: %c, PHY_Type: %s(%u)\0".as_ptr()) as *const u8), (if (((((((*(csid_hw)).rx_cfg).epd_supported) as u64)) & ((16 as u64)))) != 0 { (89 as i32) } else { (78 as i32) }), (if (((*(csid_hw)).rx_cfg).lane_type) != 0 { ((b"cphy\0".as_ptr()) as *mut u8) } else { ((b"dphy\0".as_ptr()) as *mut u8) }), ((*(csid_hw)).rx_cfg).lane_type);
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8), (2238 as i32), ((b"CSID[%u] Fatal Errors: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, log_buf);
 };
                count_mipi_error((*(csid_hw)).res_type);
            }
            len = (0 as u64);
            if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((524288 as u64)))) != 0) && ((((((irq_status) as u64)) & ((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((19 as i32)) as isize))) as i32)) as u32))))) != 0)) {
                { let __old = event_type; let __nv = (__old | ((((65536 as i32)) as u32))); event_type = __nv; __nv };
                long_pkt_ftr_val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_long_pkt_ftr_addr) as isize) as *mut core::ffi::c_void));
                total_crc = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).total_crc_err_addr) as isize) as *mut core::ffi::c_void));
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"LONG_PACKET_PAYLOAD_CRC occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), ((*(payload)).timestamp).tv_sec, ((*(payload)).timestamp).tv_nsec);
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Sensor: The calculated CRC of a long packet does not match the transmitted (expected) CRC, possible corruption\0".as_ptr()) as *const u8));
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Debug: First frame CRC: Check sensor data rate / settle count in XML for proper PHY configuration; Streaming state: Check sensor constraints for exposure control else perform PHY CDR-EQ Tuning\0".as_ptr()) as *const u8));
                count_ife_error(((phy_idx) as u32));
                if ((((*(csid_hw)).rx_cfg).lane_type) == ((((1 as i32)) as u32))) {
                    val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_cphy_pkt_hdr_addr) as isize) as *mut core::ffi::c_void));
                    cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Total CRC Errors: %u, Virtual Channel: %u, Data Type: %u, Word Count: %u\0".as_ptr()) as *const u8), total_crc, ((val) >> (((22 as i32)) as u32)), ((((val) >> (((16 as i32)) as u32))) & ((((63 as i32)) as u32))), ((val) & ((((65535 as i32)) as u32))));
                } else {
                    cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Total CRC Errors: %u\0".as_ptr()) as *const u8), total_crc);
                }
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8), (2278 as i32), ((b"CSID[%u] Fatal Errors: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, log_buf);
 };
                count_ife_error(((phy_idx) as u32));
                record_crc_error(((phy_idx) as u32));
                count_mipi_error((*(csid_hw)).res_type);
                p = (*((*((*(soc_info)).dev)).of_node)).name;
                { let __old = p; let __nv = __old.wrapping_offset((((strlen((*((*((*(soc_info)).dev)).of_node)).name)).wrapping_sub((((1 as i32)) as u64)))) as isize); p = __nv; __nv };
                if !(p).is_null() {
                    ret = kstrtou8(p, (0 as u32), (((&raw mut (phy_index))) as *mut u8));
                    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8), (2290 as i32), ((b"PHY_CRC_ERROR phy_index[%d], ret %d\0".as_ptr()) as *const u8), ((phy_index) as i32), ret);
 };
                    { let __lp = ((((((&raw mut (*(soc_info)).phy_cfg_current_index)) as *mut u8)).wrapping_offset((phy_index) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    if (((((*((((&raw mut (*(soc_info)).phy_cfg_current_index)) as *mut u8)).wrapping_offset((phy_index) as isize))) as i32)) >= ((15 as i32))) {
                        (*((((&raw mut (*(soc_info)).phy_cfg_current_index)) as *mut u8)).wrapping_offset((phy_index) as isize)) = (((15 as i32)) as u8);
                    }
                    {
                        { let __old = xm_mipi_kmd_setting; let __nv = (__old & ((!((((((15 as i32)) as u64)) << ((((((phy_index) as i32)) << (((2 as i32)) as u32))) as u32)))))); xm_mipi_kmd_setting = __nv; __nv };
                        { let __old = xm_mipi_kmd_setting; let __nv = (__old | ((((((1 as i32)) as u64)) << ((((((phy_index) as i32)).wrapping_add((56 as i32)))) as u32)))); xm_mipi_kmd_setting = __nv; __nv };
                        { let __old = xm_mipi_kmd_setting; let __nv = (__old | ((((((((*((((&raw mut (*(soc_info)).phy_cfg_current_index)) as *mut u8)).wrapping_offset((phy_index) as isize))) as u64)) & ((((15 as i32)) as u64)))) << ((((((phy_index) as i32)) << (((2 as i32)) as u32))) as u32)))); xm_mipi_kmd_setting = __nv; __nv };
                    }
                }
            }
            { let __old = rx_irq_status; let __nv = (__old | (irq_status)); rx_irq_status = __nv; __nv };
            ((*(csid_hw)).flags).fatal_err_detected = ((1 as i32)) != 0;
            cam_ife_csid_ver2_send_cdr_sweep_csi2_rx_vals(csid_hw, csid_reg, irq_reg_val);
        }
        irq_status = ((irq_reg_val) & ((*((((&raw const (*(csi2_reg)).part_fatal_err_mask)) as *const u32)).wrapping_offset((rx_idx) as isize))));
        if (irq_status) != 0 {
            len = (0 as u64);
            if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((4096 as u64)))) != 0) && ((((((irq_status) as u64)) & ((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((12 as i32)) as isize))) as i32)) as u32))))) != 0)) {
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"CPHY_SOT_RECEPTION: Less SOTs on lane/s\0".as_ptr()) as *const u8));
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8), (2317 as i32), ((b"CSID[%u] Partly fatal errors: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, log_buf);
 };
                count_ife_error(((phy_idx) as u32));
                count_mipi_error((*(csid_hw)).res_type);
            }
            len = (0 as u64);
            if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((524288 as u64)))) != 0) && ((((((irq_status) as u64)) & ((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((19 as i32)) as isize))) as i32)) as u32))))) != 0)) {
                { let __old = event_type; let __nv = (__old | ((((65536 as i32)) as u32))); event_type = __nv; __nv };
                count_ife_error(((phy_idx) as u32));
                record_crc_error(((phy_idx) as u32));
                if ((((*(csid_hw)).counters).crc_error_irq_count) > ((*(csid_hw)).crc_error_threshold)) {
                    long_pkt_ftr_val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_long_pkt_ftr_addr) as isize) as *mut core::ffi::c_void));
                    total_crc = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).total_crc_err_addr) as isize) as *mut core::ffi::c_void));
                    cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"LONG_PACKET_PAYLOAD_CRC occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), ((*(payload)).timestamp).tv_sec, ((*(payload)).timestamp).tv_nsec);
                    cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Sensor: The calculated CRC of a long packet does not match the transmitted (expected) CRC, possible corruption\0".as_ptr()) as *const u8));
                    cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Debug: First frame CRC: Check sensor data rate / settle count in XML for proper PHY configuration; Streaming state: Check sensor constraints for exposure control else perform PHY CDR-EQ Tuning\0".as_ptr()) as *const u8));
                    if ((((*(csid_hw)).rx_cfg).lane_type) == ((((1 as i32)) as u32))) {
                        val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_cphy_pkt_hdr_addr) as isize) as *mut core::ffi::c_void));
                        cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Total CRC Errors: %u, Virtual Channel: %u, Data Type: %u, Word Count: %u\0".as_ptr()) as *const u8), total_crc, ((val) >> (((22 as i32)) as u32)), ((((val) >> (((16 as i32)) as u32))) & ((((63 as i32)) as u32))), ((val) & ((((65535 as i32)) as u32))));
                    } else {
                        cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Total CRC Errors: %u\0".as_ptr()) as *const u8), total_crc);
                    }
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8), (2360 as i32), ((b"CSID[%u] Partly fatal errors: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, log_buf);
 };
                }
            }
            count_mipi_error((*(csid_hw)).res_type);
            { let __old = rx_irq_status; let __nv = (__old | (irq_status)); rx_irq_status = __nv; __nv };
            cam_ife_csid_ver2_send_cdr_sweep_csi2_rx_vals(csid_hw, csid_reg, irq_reg_val);
        }
        irq_status = ((irq_reg_val) & ((*((((&raw const (*(csi2_reg)).non_fatal_err_mask)) as *const u32)).wrapping_offset((rx_idx) as isize))));
        if (irq_status) != 0 {
            len = (0 as u64);
            if ((((((*(evt_bitmap).wrapping_offset((rx_idx) as isize))) & ((2097152 as u64)))) != 0) && ((((((irq_status) as u64)) & ((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((21 as i32)) as isize))) as i32)) as u32))))) != 0)) {
                val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_long_pkt_0_addr) as isize) as *mut core::ffi::c_void));
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"MMAPPED_VC_DT occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), ((*(payload)).timestamp).tv_sec, ((*(payload)).timestamp).tv_nsec);
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"SW: A long packet has a VC_DT combination that is configured for more than one IPP or RDIs\0".as_ptr()) as *const u8));
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Virtual Channel: %u, Data Type: %u\0".as_ptr()) as *const u8), ((val) >> (((22 as i32)) as u32)), ((((val) >> (((16 as i32)) as u32))) & ((((63 as i32)) as u32))));
                count_mipi_error((*(csid_hw)).res_type);
            }
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8), (2391 as i32), ((b"CSID[%u] Non-fatal-errors: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, log_buf);
 };
        }
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8), (2396 as i32), ((b"CSID[%u] Rx Status 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, irq_reg_val);
 };
 };
        data_idx = ((((((*(csid_hw)).rx_cfg).phy_sel).wrapping_sub((*((*(csid_reg)).cmn_reg)).phy_sel_base_idx))) as i32);
        if (((!(((*(csid_hw)).flags).reset_awaited))) && ((((((*(csid_hw)).flags).fatal_err_detected) as i32)) != 0)) {
            if (!((event_type) != 0)) {
                { let __old = event_type; let __nv = (__old | ((((32 as i32)) as u32))); event_type = __nv; __nv };
            }
            if ((data_idx) < ((0 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_rx_err_process_bottom_half\0".as_ptr()) as *const u8), (2405 as i32), ((b"Can't notify csiphy, incorrect phy selected=%d\0".as_ptr()) as *const u8), data_idx);
 };
            } else {
                cam_subdev_notify_message((((65544 as i32)) as u32), (((2 as i32)) as u32), (((((&raw mut (data_idx))) as *mut i32)) as *mut core::ffi::c_void));
            }
            cam_ife_csid_ver2_handle_event_err(csid_hw, rx_irq_status, event_type, ((0 as i32)) != 0, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node));
            ((*(csid_hw)).flags).reset_awaited = ((1 as i32)) != 0;
        }
    } // label: unlock
    spin_unlock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
    return (0 as i32);
    0 as i32
}

// source line 2420
unsafe extern "C" fn cam_ife_csid_ver2_rx_err_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut payload: *mut cam_ife_csid_ver2_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut rc: i32 = (0 as i32);
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx_err_bottom_half\0".as_ptr()) as *const u8), (2429 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    payload = ((evt_payload_priv) as *mut cam_ife_csid_ver2_evt_payload);
    csid_hw = ((handler_priv) as *mut cam_ife_csid_ver2_hw);
    rc = cam_ife_csid_ver2_rx_err_process_bottom_half(csid_hw, payload, (0 as u32));
    cam_ife_csid_ver2_put_evt_payload(csid_hw, (((&raw mut (payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).rx_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).rx_payload_lock)) as *mut spinlock));
    return (0 as i32);
}

// source line 2446
unsafe extern "C" fn cam_ife_csid_ver2_rx2_err_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut payload: *mut cam_ife_csid_ver2_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut rc: i32 = (0 as i32);
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rx2_err_bottom_half\0".as_ptr()) as *const u8), (2455 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    payload = ((evt_payload_priv) as *mut cam_ife_csid_ver2_evt_payload);
    csid_hw = ((handler_priv) as *mut cam_ife_csid_ver2_hw);
    rc = cam_ife_csid_ver2_rx_err_process_bottom_half(csid_hw, payload, (((1 as i32)) as u32));
    cam_ife_csid_ver2_put_evt_payload(csid_hw, (((&raw mut (payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).rx_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).rx_payload_lock)) as *mut spinlock));
    return rc;
}

// source line 2471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_hw_ver2_rdi_line_buffer_conflict_handler(mut csid: *mut core::ffi::c_void) {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = ((csid) as *mut cam_ife_csid_ver2_hw);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut i: u32 = (0 as u32);
    let mut rdi_cfg: u32 = (0 as u32);
    let mut log_buf: *mut u8 = (((&raw mut (*(csid_hw)).log_buf)) as *mut u8);
    let mut len: u64 = (0 as u64);
    memset(((log_buf) as *mut core::ffi::c_void), (0 as i32), (1024 as u64));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset((i) as isize));
            if (!(((((((*(path_reg)).capabilities) as u64)) & ((4 as u64)))) != 0)) {
                continue '__kf_loop_1;
            }
            rdi_cfg = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*(path_reg)).cfg1_addr) as isize) as *mut core::ffi::c_void));
            if (((rdi_cfg) & ((*(path_reg)).pix_store_en_shift_val))) != 0 {
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"LINE BUFFER ENABLED for RDI%d\0".as_ptr()) as *const u8), i);
            }
        }
    }
    if (len) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver2_rdi_line_buffer_conflict_handler\0".as_ptr()) as *const u8), (2502 as i32), ((b"CSID[%u] %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, log_buf);
 };
    }
}

// source line 2506
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_hw_ver2_drv_err_handler(mut csid: *mut core::ffi::c_void) {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = ((csid) as *mut cam_ife_csid_ver2_hw);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    let mut cfg0_val: u32 = (0 as u32);
    let mut cfg1_val: u32 = (0 as u32);
    let mut cfg2_val: u32 = (0 as u32);
    let mut debug_drv_0_val: u32 = (0 as u32);
    let mut debug_drv_1_val: u32 = (0 as u32);
    cfg0_val = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).drv_cfg0_addr) as isize) as *mut core::ffi::c_void));
    cfg1_val = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).drv_cfg1_addr) as isize) as *mut core::ffi::c_void));
    cfg2_val = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).drv_cfg2_addr) as isize) as *mut core::ffi::c_void));
    debug_drv_0_val = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).debug_drv_0_addr) as isize) as *mut core::ffi::c_void));
    debug_drv_1_val = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).debug_drv_1_addr) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_hw_ver2_drv_err_handler\0".as_ptr()) as *const u8), (2524 as i32), ((b"CSID[%u] DRV cfg0:0x%x cfg1:0x%x cfg2:0x%x qtimer_val [start:end] [0x%x : 0x%x]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, cfg0_val, cfg1_val, cfg2_val, debug_drv_0_val, debug_drv_1_val);
 };
}

// source line 2527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_hw_ver2_mup_mismatch_handler(mut csid: *mut core::ffi::c_void, mut resource: *mut core::ffi::c_void) {
    let mut i: i32 = 0 as i32;
    let mut idx: u32 = (0 as u32);
    let mut current_ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = ((csid) as *mut cam_ife_csid_ver2_hw);
    let mut res: *mut cam_isp_resource_node = ((resource) as *mut cam_isp_resource_node);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    let mut cid_data: *mut cam_ife_csid_cid_data = (((((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset(((*(path_cfg)).cid) as isize))) as *mut cam_ife_csid_cid_data);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_hw_ver2_mup_mismatch_handler\0".as_ptr()) as *const u8), (2543 as i32), ((b"CSID[%u] Last MUP value 0x%x programmed for res [id: %d name: %s]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*(csid_hw)).rx_cfg).mup, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
    if ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((1 as i32)) as isize))).valid {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                if (!(((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((i) as isize))).valid)) {
                    break '__kf_loop_1;
                }
                { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_hw_ver2_mup_mismatch_handler\0".as_ptr()) as *const u8), (2555 as i32), ((b"CSID[%u] Virtual channel %d: %u, DT 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, i, ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((i) as isize))).vc, ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((i) as isize))).dt);
 };
            }
        }
        if (*(path_cfg)).ts_comb_vcdt_en {
            ktime_get_boottime_ts64((((&raw mut (current_ts))) as *mut timespec64));
            idx = ((cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).timestamp_curr0_sof_addr) as isize) as *mut core::ffi::c_void))) & ((*((*(csid_reg)).cmn_reg)).ts_comb_vcdt_mask));
            if ((idx) < ((((4 as i32)) as u32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver2_mup_mismatch_handler\0".as_ptr()) as *const u8), (2570 as i32), ((b"CSID[%d] Received frame on VC: %d [id: %d name: %s] timestamp: [%llu:%09llu]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, idx, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8), (current_ts).tv_sec, (current_ts).tv_nsec);
 };
}
 };
            } else {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver2_mup_mismatch_handler\0".as_ptr()) as *const u8), (2575 as i32), ((b"CSID[%d] Get invalid virtual channel index: %d on [id: %d name: %s] timestamp: [%llu:%09llu]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, idx, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8), (current_ts).tv_sec, (current_ts).tv_nsec);
 };
            }
        }
    } else {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver2_mup_mismatch_handler\0".as_ptr()) as *const u8), (2580 as i32), ((b"CSID[%u] Multi-VCDT is not enabled, virtual channel 0: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).vc);
 };
    }
}

// source line 2584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver2_print_illegal_programming_irq_status(mut csid: *mut core::ffi::c_void, mut resource: *mut core::ffi::c_void) {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = ((csid) as *mut cam_ife_csid_ver2_hw);
    let mut res: *mut cam_isp_resource_node = ((resource) as *mut cam_isp_resource_node);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut cid_data: *mut cam_ife_csid_cid_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_cid_data);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut vcdt_cfg0: u32 = (0 as u32);
    let mut vcdt_cfg1: u32 = (0 as u32);
    let mut cfg0: u32 = (0 as u32);
    let mut cfg1: u32 = (0 as u32);
    let mut decode_fmt: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut vc: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut dt: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut i: i32 = 0 as i32;
    let mut len: u64 = (0 as u64);
    let mut log_buf: [u8; 100] = { let mut __init: [u8; 100] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    if (((!(!(path_cfg).is_null()))) || ((((*(path_cfg)).cid) >= ((((4 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_print_illegal_programming_irq_status\0".as_ptr()) as *const u8), (2606 as i32), ((b"CSID:%u Invalid params: path_cfg: %pK, num_cids: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, path_cfg, (if !(path_cfg).is_null() { (*(path_cfg)).cid } else { ((((1 as i32)).wrapping_neg()) as u32) }));
 };
        return;
    }
    cid_data = (((((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset(((*(path_cfg)).cid) as isize))) as *mut cam_ife_csid_cid_data);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
    cfg0 = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    cfg1 = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*(path_reg)).cfg1_addr) as isize) as *mut core::ffi::c_void));
    vcdt_cfg0 = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*(path_reg)).multi_vcdt_cfg0_addr) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_print_illegal_programming_irq_status\0".as_ptr()) as *const u8), (2621 as i32), ((b"cfg0 = %x cfg1 = %x vcdt_cfg0 = %x vcrop %x early eof %d\0".as_ptr()) as *const u8), cfg0, cfg1, vcdt_cfg0, cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*(path_reg)).vcrop_addr) as isize) as *mut core::ffi::c_void)), ((((cfg1) as u64)) & ((((1 as u64)) << (((*(path_reg)).early_eof_en_shift_val) as u32)))));
 };
    if ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((1 as i32)) as isize))).valid {
        (*((((&raw mut (decode_fmt))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((cfg0) >> (((*((*(csid_reg)).cmn_reg)).decode_format_shift_val) as u32))) & ((*((*(csid_reg)).cmn_reg)).decode_format_mask));
        (*((((&raw mut (decode_fmt))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((((vcdt_cfg0) >> (((*((*(csid_reg)).cmn_reg)).decode_format1_shift_val) as u32))) & ((*((*(csid_reg)).cmn_reg)).decode_format_mask));
        (*((((&raw mut (vc))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((cfg0) >> (((*((*(csid_reg)).cmn_reg)).vc_shift_val) as u32))) & ((*((*(csid_reg)).cmn_reg)).vc_mask));
        (*((((&raw mut (dt))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((cfg0) >> (((*((*(csid_reg)).cmn_reg)).dt_shift_val) as u32))) & ((*((*(csid_reg)).cmn_reg)).dt_mask));
        (*((((&raw mut (vc))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((((vcdt_cfg0) >> (((*((*(csid_reg)).cmn_reg)).multi_vcdt_vc1_shift_val) as u32))) & ((*((*(csid_reg)).cmn_reg)).vc_mask));
        (*((((&raw mut (dt))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((((vcdt_cfg0) >> (((*((*(csid_reg)).cmn_reg)).multi_vcdt_dt1_shift_val) as u32))) & ((*((*(csid_reg)).cmn_reg)).dt_mask));
        if ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((2 as i32)) as isize))).valid {
            vcdt_cfg1 = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*(path_reg)).multi_vcdt_cfg1_addr) as isize) as *mut core::ffi::c_void));
            (*((((&raw mut (dt))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = ((((vcdt_cfg1) >> (((*((*(csid_reg)).cmn_reg)).multi_vcdt_dt2_shift_val) as u32))) & ((*((*(csid_reg)).cmn_reg)).dt_mask));
            (*((((&raw mut (dt))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = ((((vcdt_cfg1) >> (((*((*(csid_reg)).cmn_reg)).multi_vcdt_dt3_shift_val) as u32))) & ((*((*(csid_reg)).cmn_reg)).dt_mask));
            (*((((&raw mut (decode_fmt))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = ((((vcdt_cfg1) >> (((*((*(csid_reg)).cmn_reg)).decode_format2_shift_val) as u32))) & ((*((*(csid_reg)).cmn_reg)).decode_format_mask));
            (*((((&raw mut (decode_fmt))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = ((((vcdt_cfg1) >> (((*((*(csid_reg)).cmn_reg)).decode_format3_shift_val) as u32))) & ((*((*(csid_reg)).cmn_reg)).decode_format_mask));
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                if (!(((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((i) as isize))).valid)) {
                    break '__kf_loop_1;
                }
                if ((i) < ((2 as i32))) {
                    cam_print_to_buffer((((&raw mut (log_buf))) as *mut u8), (((100 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((3 as i32)) as u32), (((3 as i32)) as u64), ((b"VC%d: 0x%x \0".as_ptr()) as *const u8), i, (*((((&raw mut (vc))) as *mut u32)).wrapping_offset((i) as isize)));
                }
                cam_print_to_buffer((((&raw mut (log_buf))) as *mut u8), (((100 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((3 as i32)) as u32), (((3 as i32)) as u64), ((b"DT%d: 0x%x, decode_fmt: 0x%x\0".as_ptr()) as *const u8), i, (*((((&raw mut (dt))) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (decode_fmt))) as *mut u32)).wrapping_offset((i) as isize)));
            }
        }
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_print_illegal_programming_irq_status\0".as_ptr()) as *const u8), (2664 as i32), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (log_buf))) as *mut u8));
 };
        cam_ife_csid_ver2_decode_format_validate_on_err(csid_hw, (((&raw mut (vc))) as *mut u32), (((&raw mut (dt))) as *mut u32), (((&raw mut (decode_fmt))) as *mut u32), (((*(cid_data)).num_vc_dt) as i32));
    }
    if (((!((((((((*(csid_hw)).debug_info).debug_val) as u64)) & ((256 as u64)))) != 0))) && (((*((*(csid_reg)).cmn_reg)).early_eof_supported) != 0)) {
        if (((((((cfg1) as u64)) & ((((1 as u64)) << (((*(path_reg)).early_eof_en_shift_val) as u32))))) != 0) && ((!((((((cfg1) as u64)) & ((((1 as u64)) << (((*(path_reg)).crop_v_en_shift_val) as u32))))) != 0)))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_print_illegal_programming_irq_status\0".as_ptr()) as *const u8), (2679 as i32), ((b"CSID:%u Early EOF %d enabled without VCROP %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((cfg1) & ((*(path_reg)).early_eof_en_shift_val)), ((cfg1) & ((*(path_reg)).crop_v_en_shift_val)));
 };
        }
    }
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_print_illegal_programming_irq_status\0".as_ptr()) as *const u8), (2685 as i32), ((b"CSID:%u Illegal Programming for res [id: %d name: %s]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}

// source line 2688
unsafe extern "C" fn cam_ife_csid_ver2_print_debug_reg_status(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut res: *mut cam_isp_resource_node) {
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut val0: u32 = 0 as u32;
    let mut val1: u32 = 0 as u32;
    let mut val2: u32 = 0 as u32;
    let mut val3: u32 = (0 as u32);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    path_reg = (*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
    val0 = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).debug_camif_0_addr) as isize) as *mut core::ffi::c_void));
    val1 = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).debug_camif_1_addr) as isize) as *mut core::ffi::c_void));
    val2 = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).debug_halt_status_addr) as isize) as *mut core::ffi::c_void));
    if ((*(csid_hw)).debug_info).test_bus_enabled {
        val3 = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).test_bus_debug) as isize) as *mut core::ffi::c_void));
    }
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_print_debug_reg_status\0".as_ptr()) as *const u8), (2722 as i32), ((b"CSID:%u debug_camif_0: 0x%x debug_camif_1: 0x%x halt_status: 0x%x test_bus: %s test_bus_val: 0x%x for res: %s \0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val0, val1, val2, (if (((((*(csid_hw)).debug_info).test_bus_enabled) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), val3, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}

// source line 2725
unsafe extern "C" fn cam_ife_csid_ver2_parse_path_irq_status(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut res: *mut cam_isp_resource_node, mut index: u32, mut err_mask: u32, mut irq_status: u32, mut evt_payload: *mut cam_ife_csid_ver2_evt_payload) -> i32 {
    let mut irq_reg_tag: *mut *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut bit_pos: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    let mut err_type: u32 = (0 as u32);
    let mut sof_irq_debug_en: u32 = (0 as u32);
    let mut len: u64 = 0 as u64;
    let mut log_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
    log_buf = (((&raw mut (*(csid_hw)).log_buf)) as *mut u8);
    irq_reg_tag = cam_ife_csid_get_irq_reg_tag_ptr();
    status = ((irq_status) & (err_mask));
    '__kf_loop_1: while (status) != 0 {
        if ((bit_pos) >= ((*(csid_reg)).num_path_err_irqs)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_parse_path_irq_status\0".as_ptr()) as *const u8), (2752 as i32), ((b"Invalid bit position: %u for path reg\0".as_ptr()) as *const u8), bit_pos);
 };
            break '__kf_loop_1;
        }
        len = (0 as u64);
        if ((((((*((*(csid_reg)).path_irq_desc).wrapping_offset((bit_pos) as isize))).bitmask) != ((0 as u32)))) && ((((status) & ((((1 as i32)) as u32)))) != 0)) {
            cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"CSID[%u] %s occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*((*(csid_reg)).path_irq_desc).wrapping_offset((bit_pos) as isize))).irq_name, ((*(path_cfg)).error_ts).tv_sec, ((*(path_cfg)).error_ts).tv_nsec);
            if !(((*((*(csid_reg)).path_irq_desc).wrapping_offset((bit_pos) as isize))).desc).is_null() {
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), ((*((*(csid_reg)).path_irq_desc).wrapping_offset((bit_pos) as isize))).desc);
            }
            if !(((*((*(csid_reg)).path_irq_desc).wrapping_offset((bit_pos) as isize))).debug).is_null() {
                cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Debug: %s\0".as_ptr()) as *const u8), ((*((*(csid_reg)).path_irq_desc).wrapping_offset((bit_pos) as isize))).debug);
            }
            if (((*((*(csid_reg)).path_irq_desc).wrapping_offset((bit_pos) as isize))).err_type) != 0 {
                if ((((*((*(csid_reg)).path_irq_desc).wrapping_offset((bit_pos) as isize))).err_type) == ((((32 as i32)) as u32))) {
                    cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"1. MUP programmed without RUP\0".as_ptr()) as *const u8));
                    cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"2. Early EOF enabled with vCrop disabled\0".as_ptr()) as *const u8));
                    cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"3. Mismatch in the decode formats configured for multi vc-dt\0".as_ptr()) as *const u8));
                }
                { let __old = err_type; let __nv = (__old | (((*((*(csid_reg)).path_irq_desc).wrapping_offset((bit_pos) as isize))).err_type)); err_type = __nv; __nv };
            }
            if (((*((*(csid_reg)).path_irq_desc).wrapping_offset((bit_pos) as isize))).err_handler).is_some() {
                ((((*((*(csid_reg)).path_irq_desc).wrapping_offset((bit_pos) as isize))).err_handler).unwrap_unchecked())(((csid_hw) as *mut core::ffi::c_void), ((res) as *mut core::ffi::c_void));
            }
        }
        if (len) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_parse_path_irq_status\0".as_ptr()) as *const u8), (2792 as i32), ((b"CSID[%u] %s status: 0x%x Errors:%s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(irq_reg_tag).wrapping_offset((index) as isize)), irq_status, log_buf);
 };
        }
        { let __old = bit_pos; let __nv = (__old).wrapping_add(1); bit_pos = __nv; __old };
        { let __old = status; let __nv = (__old >> (((1 as i32)) as u32)); status = __nv; __nv };
    }
    status = ((irq_status) & (((*(csid_hw)).debug_info).path_mask));
    bit_pos = (0 as u32);
    '__kf_loop_2: while (status) != 0 {
        if ((bit_pos) >= ((*(csid_reg)).num_path_err_irqs)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_parse_path_irq_status\0".as_ptr()) as *const u8), (2802 as i32), ((b"Invalid bit position: %u for path reg\0".as_ptr()) as *const u8), bit_pos);
 };
            break '__kf_loop_2;
        }
        if ((((((*((*(csid_reg)).path_irq_desc).wrapping_offset((bit_pos) as isize))).bitmask) != ((0 as u32)))) && ((((status) & ((((1 as i32)) as u32)))) != 0)) {
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_parse_path_irq_status\0".as_ptr()) as *const u8), (2811 as i32), ((b"CSID[%u] IRQ %s %s timestamp: [%lld:%09lld]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(irq_reg_tag).wrapping_offset((index) as isize)), ((*((*(csid_reg)).path_irq_desc).wrapping_offset((bit_pos) as isize))).irq_name, ((*(evt_payload)).timestamp).tv_sec, ((*(evt_payload)).timestamp).tv_nsec);
 };
        }
        { let __old = bit_pos; let __nv = (__old).wrapping_add(1); bit_pos = __nv; __old };
        { let __old = status; let __nv = (__old >> (((1 as i32)) as u32)); status = __nv; __nv };
    }
    if ((*(csid_hw)).flags).sof_irq_triggered {
        if (((((irq_status) as u64)) & ((4096 as u64)))) != 0 {
            { let __lp = ((&raw mut ((*(csid_hw)).counters).irq_debug_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        if ((((*(csid_hw)).counters).irq_debug_cnt) >= ((((12 as i32)) as u32))) {
            cam_ife_csid_ver2_sof_irq_debug(csid_hw, (((((&raw mut (sof_irq_debug_en))) as *mut u32)) as *mut core::ffi::c_void));
            ((*(csid_hw)).counters).irq_debug_cnt = (0 as u32);
        }
    }
    return ((err_type) as i32);
}

// source line 2832
unsafe extern "C" fn cam_ife_csid_ver2_top_err_process_bottom_half(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut payload: *mut cam_ife_csid_ver2_evt_payload, mut top_idx: u32) {
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut irq_status: u32 = 0 as u32;
    let mut event_type: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut irq_reg_val: u32 = (*(payload)).irq_reg_val;
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    irq_status = ((irq_reg_val) & ((*((((&raw const (*((*(csid_reg)).cmn_reg)).top_err_irq_mask)) as *const u32)).wrapping_offset((top_idx) as isize))));
    if (!((irq_status) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_top_err_process_bottom_half\0".as_ptr()) as *const u8), (2849 as i32), ((b"CSID:%u Unexpected Scenario top_idx:%u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, top_idx);
 };
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(csid_reg)).num_top_err_irqs).wrapping_offset((top_idx) as isize))))) { break '__kf_loop_1; }
            if (!(!((*(csid_reg)).top_irq_desc).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_top_err_process_bottom_half\0".as_ptr()) as *const u8), (2856 as i32), ((b"CSID:%u Unexpected Scenario top irq descriptor empty\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                break '__kf_loop_1;
            }
            if (((((*((((((((*(csid_reg)).top_irq_desc) as *mut [cam_ife_csid_top_irq_desc; 32])).wrapping_offset((top_idx) as isize))) as *const cam_ife_csid_top_irq_desc)).wrapping_offset((i) as isize))).bitmask) & (irq_status))) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_top_err_process_bottom_half\0".as_ptr()) as *const u8), (2864 as i32), ((b"CSID[%u] %s occurred at [%llu: %09llu]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*((((((((*(csid_reg)).top_irq_desc) as *mut [cam_ife_csid_top_irq_desc; 32])).wrapping_offset((top_idx) as isize))) as *const cam_ife_csid_top_irq_desc)).wrapping_offset((i) as isize))).err_name, ((*(payload)).timestamp).tv_sec, ((*(payload)).timestamp).tv_nsec);
 };
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_top_err_process_bottom_half\0".as_ptr()) as *const u8), (2865 as i32), ((b"%s\0".as_ptr()) as *const u8), ((*((((((((*(csid_reg)).top_irq_desc) as *mut [cam_ife_csid_top_irq_desc; 32])).wrapping_offset((top_idx) as isize))) as *const cam_ife_csid_top_irq_desc)).wrapping_offset((i) as isize))).desc);
 };
                if !(((*((((((((*(csid_reg)).top_irq_desc) as *mut [cam_ife_csid_top_irq_desc; 32])).wrapping_offset((top_idx) as isize))) as *const cam_ife_csid_top_irq_desc)).wrapping_offset((i) as isize))).debug).is_null() {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_top_err_process_bottom_half\0".as_ptr()) as *const u8), (2868 as i32), ((b"Debug: %s\0".as_ptr()) as *const u8), ((*((((((((*(csid_reg)).top_irq_desc) as *mut [cam_ife_csid_top_irq_desc; 32])).wrapping_offset((top_idx) as isize))) as *const cam_ife_csid_top_irq_desc)).wrapping_offset((i) as isize))).debug);
 };
                }
                if (((*((((((((*(csid_reg)).top_irq_desc) as *mut [cam_ife_csid_top_irq_desc; 32])).wrapping_offset((top_idx) as isize))) as *const cam_ife_csid_top_irq_desc)).wrapping_offset((i) as isize))).err_handler).is_some() {
                    ((((*((((((((*(csid_reg)).top_irq_desc) as *mut [cam_ife_csid_top_irq_desc; 32])).wrapping_offset((top_idx) as isize))) as *const cam_ife_csid_top_irq_desc)).wrapping_offset((i) as isize))).err_handler).unwrap_unchecked())(((csid_hw) as *mut core::ffi::c_void));
                }
                { let __old = event_type; let __nv = (__old | (((*((((((((*(csid_reg)).top_irq_desc) as *mut [cam_ife_csid_top_irq_desc; 32])).wrapping_offset((top_idx) as isize))) as *const cam_ife_csid_top_irq_desc)).wrapping_offset((i) as isize))).err_type)); event_type = __nv; __nv };
            }
        }
    }
    if (event_type) != 0 {
        cam_ife_csid_ver2_handle_event_err(csid_hw, irq_status, event_type, ((0 as i32)) != 0, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node));
    }
}

// source line 2883
unsafe extern "C" fn cam_ife_csid_ver2_top2_err_irq_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut payload: *mut cam_ife_csid_ver2_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_top2_err_irq_bottom_half\0".as_ptr()) as *const u8), (2892 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    payload = ((evt_payload_priv) as *mut cam_ife_csid_ver2_evt_payload);
    csid_hw = ((handler_priv) as *mut cam_ife_csid_ver2_hw);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    if (!(!((*(csid_reg)).num_top_err_irqs).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (100 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_top2_err_irq_bottom_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_top2_err_irq_bottom_half\0".as_ptr()) as *const u8), (2902 as i32), ((b"CSID:%u Unexpected Scenario no top error irqs\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
 };
        cam_ife_csid_ver2_put_evt_payload(csid_hw, (((&raw mut (payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).path_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock));
        return (0 as i32);
    }
    cam_ife_csid_ver2_top_err_process_bottom_half(csid_hw, payload, (((1 as i32)) as u32));
    cam_ife_csid_ver2_put_evt_payload(csid_hw, (((&raw mut (payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).path_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock));
    return (0 as i32);
}

// source line 2918
unsafe extern "C" fn cam_ife_csid_ver2_process_top_info(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut irq_reg_val: u32, mut top_idx: u32, mut timestamp: timespec64) -> i32 {
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut irq_status: u32 = 0 as u32;
    let mut evt_bitmap: *const u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u64);
    let mut bit_pos: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    evt_bitmap = (((&raw const (*((*(csid_reg)).top_debug_mask)).evt_bitmap)) as *const u64);
    bit_pos = (((&raw const (*((*(csid_reg)).top_debug_mask)).bit_pos)) as *const u8);
    irq_status = ((irq_reg_val) & ((*((((&raw mut ((*(csid_hw)).debug_info).top_mask)) as *mut u32)).wrapping_offset((top_idx) as isize))));
    if (!((irq_status) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_process_top_info\0".as_ptr()) as *const u8), (2937 as i32), ((b"CSID:%u Unexpected Scenario top_idx:%u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, top_idx);
 };
        return (0 as i32);
    }
    if ((((((*(evt_bitmap).wrapping_offset((top_idx) as isize))) & ((1 as u64)))) != 0) && ((((((irq_status) as u64)) & ((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((0 as i32)) as isize))) as i32)) as u32))))) != 0)) {
        cam_cpas_log_votes(((1 as i32)) != 0);
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_process_top_info\0".as_ptr()) as *const u8), (2946 as i32), ((b"CSID:%d INFO_VOTE_UP timestamp:(%lld.%09lld)\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (timestamp).tv_sec, (timestamp).tv_nsec);
 };
    }
    if ((((((*(evt_bitmap).wrapping_offset((top_idx) as isize))) & ((2 as u64)))) != 0) && ((((((irq_status) as u64)) & ((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((1 as i32)) as isize))) as i32)) as u32))))) != 0)) {
        cam_cpas_log_votes(((1 as i32)) != 0);
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_process_top_info\0".as_ptr()) as *const u8), (2954 as i32), ((b"CSID:%d INFO_VOTE_DN timestamp:(%lld.%09lld)\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (timestamp).tv_sec, (timestamp).tv_nsec);
 };
    }
    if ((((((*(evt_bitmap).wrapping_offset((top_idx) as isize))) & ((4 as u64)))) != 0) && ((((((irq_status) as u64)) & ((((1 as u64)) << (((((*(bit_pos).wrapping_offset(((2 as i32)) as isize))) as i32)) as u32))))) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_process_top_info\0".as_ptr()) as *const u8), (2961 as i32), ((b"CSID:%d ERR_NO_VOTE_DN timestamp:(%lld.%09lld)\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (timestamp).tv_sec, (timestamp).tv_nsec);
 };
        cam_ife_csid_hw_ver2_drv_err_handler(((csid_hw) as *mut core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 2968
unsafe extern "C" fn cam_ife_csid_ver2_top2_info_irq_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut payload: *mut cam_ife_csid_ver2_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_top2_info_irq_bottom_half\0".as_ptr()) as *const u8), (2976 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    payload = ((evt_payload_priv) as *mut cam_ife_csid_ver2_evt_payload);
    csid_hw = ((handler_priv) as *mut cam_ife_csid_ver2_hw);
    cam_ife_csid_ver2_process_top_info(csid_hw, (*(payload)).irq_reg_val, (((1 as i32)) as u32), (*(payload)).timestamp);
    cam_ife_csid_ver2_put_evt_payload(csid_hw, (((&raw mut (payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).path_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock));
    return (0 as i32);
}

// source line 2993
unsafe extern "C" fn cam_ife_csid_ver2_top_info_irq_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut payload: *mut cam_ife_csid_ver2_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_top_info_irq_bottom_half\0".as_ptr()) as *const u8), (3001 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    payload = ((evt_payload_priv) as *mut cam_ife_csid_ver2_evt_payload);
    csid_hw = ((handler_priv) as *mut cam_ife_csid_ver2_hw);
    cam_ife_csid_ver2_process_top_info(csid_hw, (*(payload)).irq_reg_val, (0 as u32), (*(payload)).timestamp);
    cam_ife_csid_ver2_put_evt_payload(csid_hw, (((&raw mut (payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).path_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock));
    return (0 as i32);
}

// source line 3018
unsafe extern "C" fn cam_ife_csid_ver2_top_err_irq_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut payload: *mut cam_ife_csid_ver2_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_top_err_irq_bottom_half\0".as_ptr()) as *const u8), (3027 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    payload = ((evt_payload_priv) as *mut cam_ife_csid_ver2_evt_payload);
    csid_hw = ((handler_priv) as *mut cam_ife_csid_ver2_hw);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    if (!(!((*(csid_reg)).num_top_err_irqs).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (100 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_top_err_irq_bottom_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_top_err_irq_bottom_half\0".as_ptr()) as *const u8), (3038 as i32), ((b"CSID:%u Unexpected Scenario no top error irqs\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
 };
        cam_ife_csid_ver2_put_evt_payload(csid_hw, (((&raw mut (payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).path_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock));
        return (0 as i32);
    }
    cam_ife_csid_ver2_top_err_process_bottom_half(csid_hw, payload, (0 as u32));
    cam_ife_csid_ver2_put_evt_payload(csid_hw, (((&raw mut (payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).path_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock));
    return (0 as i32);
}

// source line 3054
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver2_print_format_measure_info(mut csid: *mut core::ffi::c_void, mut resource: *mut core::ffi::c_void) {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = ((csid) as *mut cam_ife_csid_ver2_hw);
    let mut res: *mut cam_isp_resource_node = ((resource) as *mut cam_isp_resource_node);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    let mut expected_frame: u32 = (0 as u32);
    let mut actual_frame: u32 = (0 as u32);
    let mut format_measure_cfg0: u32 = (0 as u32);
    let mut data_idx: i32 = (0 as i32);
    actual_frame = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure0_addr) as isize) as *mut core::ffi::c_void));
    expected_frame = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg1_addr) as isize) as *mut core::ffi::c_void));
    format_measure_cfg0 = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg0_addr) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_print_format_measure_info\0".as_ptr()) as *const u8), (3072 as i32), ((b"CSID[%u] res [id: %d name: %s] format_measure_cfg0: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8), format_measure_cfg0);
 };
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_print_format_measure_info\0".as_ptr()) as *const u8), (3083 as i32), ((b"CSID[%u] Frame Size Error Expected[h: %u w: %u] Actual[h: %u w: %u]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((((expected_frame) >> (((*((*(csid_reg)).cmn_reg)).format_measure_height_shift_val) as u32))) & ((*((*(csid_reg)).cmn_reg)).format_measure_height_mask_val)), ((expected_frame) & ((*((*(csid_reg)).cmn_reg)).format_measure_width_mask_val)), ((((actual_frame) >> (((*((*(csid_reg)).cmn_reg)).format_measure_height_shift_val) as u32))) & ((*((*(csid_reg)).cmn_reg)).format_measure_height_mask_val)), ((actual_frame) & ((*((*(csid_reg)).cmn_reg)).format_measure_width_mask_val)));
 };
    cam_ife_csid_ver2_print_hbi_vbi(csid_hw);
    data_idx = ((((((*(csid_hw)).rx_cfg).phy_sel).wrapping_sub((*((*(csid_reg)).cmn_reg)).phy_sel_base_idx))) as i32);
    if ((data_idx) < ((0 as i32))) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_print_format_measure_info\0".as_ptr()) as *const u8), (3091 as i32), ((b"Can't notify csiphy, incorrect phy selected=%d\0".as_ptr()) as *const u8), data_idx);
 };
    } else {
        cam_subdev_notify_message((((65544 as i32)) as u32), (((2 as i32)) as u32), (((((&raw mut (data_idx))) as *mut i32)) as *mut core::ffi::c_void));
    }
}

// source line 3098
unsafe extern "C" fn cam_ife_csid_ver2_ipp_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut payload: *mut cam_ife_csid_ver2_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut evt_info: cam_isp_hw_event_info = core::mem::zeroed::<cam_isp_hw_event_info>();
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut sof_and_boot_time: cam_isp_sof_ts_data = core::mem::zeroed::<cam_isp_sof_ts_data>();
    let mut csid_stop: cam_csid_hw_stop_args = core::mem::zeroed::<cam_csid_hw_stop_args>();
    let mut irq_reg_tag: *mut *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
    let mut irq_status_ipp: u32 = 0 as u32;
    let mut err_mask: u32 = 0 as u32;
    let mut err_type: u32 = 0 as u32;
    let mut sof_irq_mask: u32 = 0 as u32;
    let mut eof_irq_mask: u32 = 0 as u32;
    let mut epoch0_irq_mask: u32 = 0 as u32;
    let mut rup_irq_mask: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut out_of_sync_fatal: bool = false;
    '__lbl_end: {
        '__lbl_unlock: {
            csid_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
            err_type = (0 as u32);
            sof_irq_mask = (0 as u32);
            eof_irq_mask = (0 as u32);
            epoch0_irq_mask = (0 as u32);
            rup_irq_mask = (0 as u32);
            rc = (0 as i32);
            out_of_sync_fatal = ((0 as i32)) != 0;
            if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_ipp_bottom_half\0".as_ptr()) as *const u8), (3126 as i32), ((b"Invalid params. evt_payload_priv: %s, handler_priv: %s\0".as_ptr()) as *const u8), (if !(evt_payload_priv).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(handler_priv).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
                return ((22 as i32)).wrapping_neg();
            }
            payload = ((evt_payload_priv) as *mut cam_ife_csid_ver2_evt_payload);
            res = ((handler_priv) as *mut cam_isp_resource_node);
            hw_info = (((*((*(res)).hw_intf)).hw_priv) as *mut cam_hw_info);
            csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
            csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
            path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
            irq_reg_tag = cam_ife_csid_get_irq_reg_tag_ptr();
            if (((!(!(path_cfg).is_null()))) || ((((*(path_cfg)).irq_reg_idx) >= ((((16 as i32)) as u32))))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_ipp_bottom_half\0".as_ptr()) as *const u8), (3141 as i32), ((b"CSID[%u] Invalid params: path_cfg: %pK, irq_reg_idx: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, path_cfg, (if !(path_cfg).is_null() { (*(path_cfg)).irq_reg_idx } else { ((((1 as i32)).wrapping_neg()) as u32) }));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            irq_status_ipp = (*(payload)).irq_reg_val;
            (sof_and_boot_time).boot_time = (*(payload)).timestamp;
            (sof_and_boot_time).sof_ts = (*(payload)).sof_ts_reg_val;
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_ipp_bottom_half\0".as_ptr()) as *const u8), (3152 as i32), ((b"CSID[%u] %s status:0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (if ((((*(payload)).is_mc) as i32)) != 0 { ((b"COMP_IRQ\0".as_ptr()) as *mut u8) } else { (((*(irq_reg_tag).wrapping_offset(((*(path_cfg)).irq_reg_idx) as isize))) as *mut u8) }), irq_status_ipp);
 };
}
 };
            if (!(((*(csid_hw)).flags).device_enabled)) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_ipp_bottom_half\0".as_ptr()) as *const u8), (3156 as i32), ((b"CSID[%u] bottom-half after stop [0x%x]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, irq_status_ipp);
 };
}
 };
                break '__lbl_end;
            }
            (evt_info).hw_type = (0 as u32);
            (evt_info).hw_idx = (*((*(csid_hw)).hw_intf)).hw_idx;
            (evt_info).res_type = (((3 as i32)) as u32);
            (evt_info).reg_val = irq_status_ipp;
            (evt_info).event_data = (((((&raw mut (sof_and_boot_time))) as *mut cam_isp_sof_ts_data)) as *mut core::ffi::c_void);
            if (!(((*(csid_hw)).event_cb).is_some())) {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver2_ipp_bottom_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_ipp_bottom_half\0".as_ptr()) as *const u8), (3168 as i32), ((b"CSID[%u] event cb not registered\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
 };
                break '__lbl_end;
            }
            path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
            if (*(payload)).is_mc {
                sof_irq_mask = (*((*(csid_reg)).ipp_mc_reg)).comp_sof_mask;
                eof_irq_mask = (*((*(csid_reg)).ipp_mc_reg)).comp_eof_mask;
                rup_irq_mask = (*((*(csid_reg)).ipp_mc_reg)).comp_rup_mask;
                epoch0_irq_mask = (*((*(csid_reg)).ipp_mc_reg)).comp_epoch0_mask;
                (evt_info).res_id = (((5 as i32)) as u32);
            } else {
                sof_irq_mask = (*(path_reg)).sof_irq_mask;
                eof_irq_mask = (*(path_reg)).eof_irq_mask;
                rup_irq_mask = (*(path_reg)).rup_irq_mask;
                epoch0_irq_mask = (*(path_reg)).epoch0_irq_mask;
                (evt_info).res_id = (*(res)).res_id;
            }
            if (((irq_status_ipp) & (eof_irq_mask))) != 0 {
                cam_ife_csid_ver2_update_event_ts((((&raw mut (*(path_cfg)).eof_ts)) as *mut timespec64), (((&raw mut (*(payload)).timestamp)) as *mut timespec64));
                (((*(csid_hw)).event_cb).unwrap_unchecked())((*(csid_hw)).token, (((4 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
            }
            if (((irq_status_ipp) & (sof_irq_mask))) != 0 {
                cam_ife_csid_ver2_update_event_ts((((&raw mut (*(path_cfg)).sof_ts)) as *mut timespec64), (((&raw mut (*(payload)).timestamp)) as *mut timespec64));
                (((*(csid_hw)).event_cb).unwrap_unchecked())((*(csid_hw)).token, (((1 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
            }
            if (((irq_status_ipp) & (rup_irq_mask))) != 0 {
                (((*(csid_hw)).event_cb).unwrap_unchecked())((*(csid_hw)).token, (((2 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
            }
            if (((irq_status_ipp) & (epoch0_irq_mask))) != 0 {
                if (((!(((*(csid_hw)).flags).last_exp_valid))) || ((((((((*(csid_hw)).flags).last_exp_valid) as i32)) != 0) && (((((*(path_cfg)).allow_epoch_cb) as i32)) != 0)))) {
                    cam_ife_csid_ver2_update_event_ts((((&raw mut (*(path_cfg)).epoch_ts)) as *mut timespec64), (((&raw mut (*(payload)).timestamp)) as *mut timespec64));
                    (((*(csid_hw)).event_cb).unwrap_unchecked())((*(csid_hw)).token, (((3 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
                }
            }
            if (*(payload)).is_mc {
                (*(payload)).is_mc = ((0 as i32)) != 0;
                break '__lbl_end;
            }
            if (((((irq_status_ipp) as u64)) & ((268435456 as u64)))) != 0 {
                atomic_inc((((&raw mut (*(path_cfg)).switch_out_of_sync_cnt)) as *mut atomic_t));
                if ((atomic_read((((((&raw mut (*(path_cfg)).switch_out_of_sync_cnt)) as *mut atomic_t)) as *const atomic_t))) >= ((6 as i32))) {
                    out_of_sync_fatal = ((1 as i32)) != 0;
                }
            }
            err_mask = (((*(path_reg)).fatal_err_mask) | ((*(path_reg)).non_fatal_err_mask));
            spin_lock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
            if (((*((*(csid_hw)).hw_info)).hw_state) != ((((1 as i32)) as u32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_ipp_bottom_half\0".as_ptr()) as *const u8), (3227 as i32), ((b"CSID[%u] powered down state\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                break '__lbl_unlock;
            }
            err_type = ((cam_ife_csid_ver2_parse_path_irq_status(csid_hw, res, (*(path_cfg)).irq_reg_idx, err_mask, irq_status_ipp, payload)) as u32);
            if (((err_type) != 0) || ((((out_of_sync_fatal) as i32)) != 0)) {
                if out_of_sync_fatal {
                    err_type = (((16384 as i32)) as u32);
                }
                if (((irq_status_ipp) & ((*(path_reg)).fatal_err_mask))) != 0 {
                    (csid_stop).num_res = (((1 as i32)) as u32);
                    (csid_stop).node_res = (((&raw mut (res))) as *mut *mut cam_isp_resource_node);
                    cam_ife_csid_ver2_maskout_all_irqs(csid_hw, (((&raw mut (csid_stop))) as *mut cam_csid_hw_stop_args));
                }
                cam_ife_csid_ver2_handle_event_err(csid_hw, irq_status_ipp, err_type, ((0 as i32)) != 0, res);
            }
        } // label: unlock
        spin_unlock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
    } // label: end
    cam_ife_csid_ver2_put_evt_payload(csid_hw, (((&raw mut (payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).path_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 3259
unsafe extern "C" fn cam_ife_csid_ver2_ppp_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut payload: *mut cam_ife_csid_ver2_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut csid_stop: cam_csid_hw_stop_args = core::mem::zeroed::<cam_csid_hw_stop_args>();
    let mut irq_status_ppp: u32 = 0 as u32;
    let mut err_mask: u32 = 0 as u32;
    let mut err_type: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        '__lbl_unlock: {
            path_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
            csid_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
            err_type = (0 as u32);
            rc = (0 as i32);
            if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_ppp_bottom_half\0".as_ptr()) as *const u8), (3279 as i32), ((b"Invalid params. evt_payload_priv: %s, handler_priv: %s\0".as_ptr()) as *const u8), (if !(evt_payload_priv).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(handler_priv).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
                return ((22 as i32)).wrapping_neg();
            }
            payload = ((evt_payload_priv) as *mut cam_ife_csid_ver2_evt_payload);
            res = ((handler_priv) as *mut cam_isp_resource_node);
            hw_info = (((*((*(res)).hw_intf)).hw_priv) as *mut cam_hw_info);
            csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
            path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
            if (((!(!(path_cfg).is_null()))) || ((((*(path_cfg)).irq_reg_idx) >= ((((16 as i32)) as u32))))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_ppp_bottom_half\0".as_ptr()) as *const u8), (3292 as i32), ((b"CSID:%u Invalid params: path_cfg: %pK, irq_reg_idx: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, path_cfg, (if !(path_cfg).is_null() { (*(path_cfg)).irq_reg_idx } else { ((((1 as i32)).wrapping_neg()) as u32) }));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            irq_status_ppp = (*(payload)).irq_reg_val;
            csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
            path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
            err_mask = (((*(path_reg)).fatal_err_mask) | ((*(path_reg)).non_fatal_err_mask));
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_ppp_bottom_half\0".as_ptr()) as *const u8), (3306 as i32), ((b"CSID[%u] PPP status:0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, irq_status_ppp);
 };
}
 };
            if (!(((*(csid_hw)).flags).device_enabled)) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_ppp_bottom_half\0".as_ptr()) as *const u8), (3310 as i32), ((b"CSID[%u] bottom-half after stop [0x%x]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, irq_status_ppp);
 };
}
 };
                break '__lbl_end;
            }
            spin_lock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
            if (((*((*(csid_hw)).hw_info)).hw_state) != ((((1 as i32)) as u32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_ppp_bottom_half\0".as_ptr()) as *const u8), (3317 as i32), ((b"CSID[%u] powered down state\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                break '__lbl_unlock;
            }
            err_type = ((cam_ife_csid_ver2_parse_path_irq_status(csid_hw, res, (((8 as i32)) as u32), err_mask, irq_status_ppp, payload)) as u32);
            if (err_type) != 0 {
                if (((irq_status_ppp) & ((*(path_reg)).fatal_err_mask))) != 0 {
                    (csid_stop).num_res = (((1 as i32)) as u32);
                    (csid_stop).node_res = (((&raw mut (res))) as *mut *mut cam_isp_resource_node);
                    cam_ife_csid_ver2_maskout_all_irqs(csid_hw, (((&raw mut (csid_stop))) as *mut cam_csid_hw_stop_args));
                }
                cam_ife_csid_ver2_handle_event_err(csid_hw, irq_status_ppp, err_type, ((0 as i32)) != 0, res);
            }
        } // label: unlock
        spin_unlock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
    } // label: end
    cam_ife_csid_ver2_put_evt_payload(csid_hw, (((&raw mut (payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).path_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 3349
unsafe extern "C" fn cam_ife_csid_ver2_rdi_bottom_half(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut payload: *mut cam_ife_csid_ver2_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_evt_payload);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut rdi_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut csid_stop: cam_csid_hw_stop_args = core::mem::zeroed::<cam_csid_hw_stop_args>();
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut irq_status_rdi: u32 = 0 as u32;
    let mut err_mask: u32 = 0 as u32;
    let mut err_type: u32 = 0 as u32;
    let mut evt_info: cam_isp_hw_event_info = core::mem::zeroed::<cam_isp_hw_event_info>();
    let mut sof_and_boot_time: cam_isp_sof_ts_data = core::mem::zeroed::<cam_isp_sof_ts_data>();
    let mut rc: i32 = 0 as i32;
    let mut is_secondary: bool = false;
    let mut do_notify: bool = false;
    '__lbl_end: {
        csid_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
        err_type = (0 as u32);
        rc = (0 as i32);
        if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rdi_bottom_half\0".as_ptr()) as *const u8), (3371 as i32), ((b"Invalid params. evt_payload_priv: %s, handler_priv: %s\0".as_ptr()) as *const u8), (if !(evt_payload_priv).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(handler_priv).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
            return ((22 as i32)).wrapping_neg();
        }
        payload = ((evt_payload_priv) as *mut cam_ife_csid_ver2_evt_payload);
        res = ((handler_priv) as *mut cam_isp_resource_node);
        hw_info = (((*((*(res)).hw_intf)).hw_priv) as *mut cam_hw_info);
        csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
        path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
        if (((!(!(path_cfg).is_null()))) || ((((*(path_cfg)).irq_reg_idx) >= ((((16 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rdi_bottom_half\0".as_ptr()) as *const u8), (3384 as i32), ((b"CSID:%u Invalid params: path_cfg: %pK, irq_reg_idx: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, path_cfg, (if !(path_cfg).is_null() { (*(path_cfg)).irq_reg_idx } else { ((((1 as i32)).wrapping_neg()) as u32) }));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (sof_and_boot_time).boot_time = (*(payload)).timestamp;
        (sof_and_boot_time).sof_ts = (*(payload)).sof_ts_reg_val;
        (evt_info).hw_idx = (*((*(csid_hw)).hw_intf)).hw_idx;
        (evt_info).res_type = (((3 as i32)) as u32);
        (evt_info).event_data = (((((&raw mut (sof_and_boot_time))) as *mut cam_isp_sof_ts_data)) as *mut core::ffi::c_void);
        csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
        irq_status_rdi = (*(payload)).irq_reg_val;
        rdi_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
        if (!(!(rdi_reg).is_null())) {
            break '__lbl_end;
        }
        if (!(((*(csid_hw)).flags).device_enabled)) {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_rdi_bottom_half\0".as_ptr()) as *const u8), (3407 as i32), ((b"CSID:%u bottom-half after stop [0x%x]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, irq_status_rdi);
 };
}
 };
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_rdi_bottom_half\0".as_ptr()) as *const u8), (3413 as i32), ((b"CSID[%u] RDI:%d status:0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, irq_status_rdi);
 };
}
 };
        err_mask = (((*(rdi_reg)).non_fatal_err_mask) | ((*(rdi_reg)).fatal_err_mask));
        spin_lock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
        if (((*((*(csid_hw)).hw_info)).hw_state) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rdi_bottom_half\0".as_ptr()) as *const u8), (3420 as i32), ((b"CSID[%u] powered down state\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
            spin_unlock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
            break '__lbl_end;
        }
        err_type = ((cam_ife_csid_ver2_parse_path_irq_status(csid_hw, res, (*(path_cfg)).irq_reg_idx, err_mask, irq_status_rdi, payload)) as u32);
        spin_unlock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
        if (err_type) != 0 {
            if (((irq_status_rdi) & ((*(rdi_reg)).fatal_err_mask))) != 0 {
                (csid_stop).num_res = (((1 as i32)) as u32);
                (csid_stop).node_res = (((&raw mut (res))) as *mut *mut cam_isp_resource_node);
                cam_ife_csid_ver2_maskout_all_irqs(csid_hw, (((&raw mut (csid_stop))) as *mut cam_csid_hw_stop_args));
            }
            cam_ife_csid_ver2_handle_event_err(csid_hw, irq_status_rdi, err_type, ((0 as i32)) != 0, res);
            break '__lbl_end;
        }
        if (!(((*(csid_hw)).event_cb).is_some())) {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_rdi_bottom_half\0".as_ptr()) as *const u8), (3445 as i32), ((b"CSID[%u] no cb registered\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
            break '__lbl_end;
        }
        (evt_info).res_id = (*(res)).res_id;
        (evt_info).reg_val = irq_status_rdi;
        (evt_info).hw_type = (0 as u32);
        if (((((irq_status_rdi) as u64)) & ((268435456 as u64)))) != 0 {
            is_secondary = ((1 as i32)) != 0;
            do_notify = ((0 as i32)) != 0;
            if (((((((*(path_cfg)).sec_evt_config).en_secondary_evt) as i32)) != 0) && ((((((*(path_cfg)).sec_evt_config).evt_type) & ((((4 as i32)) as u32)))) != 0)) {
                do_notify = ((1 as i32)) != 0;
            }
            if (*(res)).is_rdi_primary_res {
                atomic_inc((((&raw mut (*(path_cfg)).switch_out_of_sync_cnt)) as *mut atomic_t));
                if ((atomic_read((((((&raw mut (*(path_cfg)).switch_out_of_sync_cnt)) as *mut atomic_t)) as *const atomic_t))) >= ((6 as i32))) {
                    do_notify = ((1 as i32)) != 0;
                    is_secondary = ((0 as i32)) != 0;
                }
            }
            if do_notify {
                cam_ife_csid_ver2_handle_event_err(csid_hw, irq_status_rdi, (((16384 as i32)) as u32), is_secondary, res);
            }
        }
        if (((irq_status_rdi) & ((*(rdi_reg)).eof_irq_mask))) != 0 {
            cam_ife_csid_ver2_update_event_ts((((&raw mut (*(path_cfg)).eof_ts)) as *mut timespec64), (((&raw mut (*(payload)).timestamp)) as *mut timespec64));
            (((*(csid_hw)).event_cb).unwrap_unchecked())((*(csid_hw)).token, (((4 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        if (((irq_status_rdi) & ((*(rdi_reg)).sof_irq_mask))) != 0 {
            if (((((((*(path_cfg)).sec_evt_config).en_secondary_evt) as i32)) != 0) && ((((((*(path_cfg)).sec_evt_config).evt_type) & ((((1 as i32)) as u32)))) != 0)) {
                (evt_info).is_secondary_evt = ((1 as i32)) != 0;
            }
            cam_ife_csid_ver2_update_event_ts((((&raw mut (*(path_cfg)).sof_ts)) as *mut timespec64), (((&raw mut (*(payload)).timestamp)) as *mut timespec64));
            (((*(csid_hw)).event_cb).unwrap_unchecked())((*(csid_hw)).token, (((1 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        if (((irq_status_rdi) & ((*(rdi_reg)).rup_irq_mask))) != 0 {
            (((*(csid_hw)).event_cb).unwrap_unchecked())((*(csid_hw)).token, (((2 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
        }
        if (((irq_status_rdi) & ((*(rdi_reg)).epoch0_irq_mask))) != 0 {
            if (((((((*(path_cfg)).sec_evt_config).en_secondary_evt) as i32)) != 0) && ((((((*(path_cfg)).sec_evt_config).evt_type) & ((((2 as i32)) as u32)))) != 0)) {
                (evt_info).is_secondary_evt = ((1 as i32)) != 0;
            }
            if (((!(((*(csid_hw)).flags).last_exp_valid))) || ((((((((*(csid_hw)).flags).last_exp_valid) as i32)) != 0) && (((((*(path_cfg)).allow_epoch_cb) as i32)) != 0)))) {
                cam_ife_csid_ver2_update_event_ts((((&raw mut (*(path_cfg)).epoch_ts)) as *mut timespec64), (((&raw mut (*(payload)).timestamp)) as *mut timespec64));
                (((*(csid_hw)).event_cb).unwrap_unchecked())((*(csid_hw)).token, (((3 as i32)) as u32), (((((&raw mut (evt_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
            }
        }
    } // label: end
    cam_ife_csid_ver2_put_evt_payload(csid_hw, (((&raw mut (payload))) as *mut *mut cam_ife_csid_ver2_evt_payload), (((&raw mut (*(csid_hw)).path_free_payload_list)) as *mut list_head), (((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 3515
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver2_get_hw_caps(mut hw_priv: *mut core::ffi::c_void, mut get_hw_cap_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hw_caps: *mut cam_ife_csid_hw_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_hw_caps);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_private: *mut cam_csid_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_soc_private);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    if (((!(!(hw_priv).is_null()))) || ((!(!(get_hw_cap_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_get_hw_caps\0".as_ptr()) as *const u8), (3526 as i32), ((b"CSID: Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    hw_info = ((hw_priv) as *mut cam_hw_info);
    csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
    hw_caps = ((get_hw_cap_args) as *mut cam_ife_csid_hw_caps);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    soc_private = ((((*((*(csid_hw)).hw_info)).soc_info).soc_private) as *mut cam_csid_soc_private);
    (*(hw_caps)).num_rdis = (*((*(csid_reg)).cmn_reg)).num_rdis;
    (*(hw_caps)).num_pix = (*((*(csid_reg)).cmn_reg)).num_pix;
    (*(hw_caps)).num_ppp = (*((*(csid_reg)).cmn_reg)).num_ppp;
    (*(hw_caps)).major_version = (*((*(csid_reg)).cmn_reg)).major_version;
    (*(hw_caps)).minor_version = (*((*(csid_reg)).cmn_reg)).minor_version;
    (*(hw_caps)).version_incr = (*((*(csid_reg)).cmn_reg)).version_incr;
    (*(hw_caps)).global_reset_en = ((*((*(csid_reg)).cmn_reg)).global_reset) != 0;
    (*(hw_caps)).aup_rup_en = ((*((*(csid_reg)).cmn_reg)).aup_rup_supported) != 0;
    (*(hw_caps)).only_master_rup = ((*((*(csid_reg)).cmn_reg)).only_master_rup) != 0;
    (*(hw_caps)).is_lite = (*(soc_private)).is_ife_csid_lite;
    (*(hw_caps)).sfe_ipp_input_rdi_res = (*((*(csid_reg)).cmn_reg)).sfe_ipp_input_rdi_res;
    (*(hw_caps)).camif_irq_support = (*((*(csid_reg)).cmn_reg)).camif_irq_support;
    (*(hw_caps)).is_ife_sfe_mapped = (*(csid_reg)).is_ife_sfe_mapped;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_get_hw_caps\0".as_ptr()) as *const u8), (3557 as i32), ((b"CSID:%u num-rdis:%d, num-pix:%d, major:%d minor:%d ver:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(hw_caps)).num_rdis, (*(hw_caps)).num_pix, (*(hw_caps)).major_version, (*(hw_caps)).minor_version, (*(hw_caps)).version_incr);
 };
}
 };
    return rc;
}

// source line 3562
unsafe extern "C" fn cam_ife_csid_ver2_dump_imp_regs(mut csid_hw: *mut cam_ife_csid_ver2_hw) {
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut top_irq_val: [i32; 4] = { let mut __init: [i32; 4] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    let mut reset_cfg: i32 = (0 as i32);
    let mut dual_csid_cfg: i32 = (0 as i32);
    let mut clk_lvl: u32 = 0 as u32;
    let mut hw_idx: u32 = 0 as u32;
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    hw_idx = (*((*(csid_hw)).hw_intf)).hw_idx;
    (*((((&raw mut (top_irq_val))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = ((cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*((*(csid_reg)).cmn_reg)).top_irq_status_addr)) as *const u32)).wrapping_offset(((0 as i32)) as isize))) as isize) as *mut core::ffi::c_void))) as i32);
    (*((((&raw mut (top_irq_val))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = ((cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*((*(csid_reg)).cmn_reg)).top_irq_mask_addr)) as *const u32)).wrapping_offset(((0 as i32)) as isize))) as isize) as *mut core::ffi::c_void))) as i32);
    (*((((&raw mut (top_irq_val))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) = ((cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*((*(csid_reg)).cmn_reg)).top_irq_clear_addr)) as *const u32)).wrapping_offset(((0 as i32)) as isize))) as isize) as *mut core::ffi::c_void))) as i32);
    (*((((&raw mut (top_irq_val))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) = ((cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*((*(csid_reg)).cmn_reg)).top_irq_set_addr)) as *const u32)).wrapping_offset(((0 as i32)) as isize))) as isize) as *mut core::ffi::c_void))) as i32);
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_dump_imp_regs\0".as_ptr()) as *const u8), (3592 as i32), ((b"CSID[%d] csid top status 0x%x, mask 0x%x, clr 0x%x, set 0x%x\0".as_ptr()) as *const u8), hw_idx, (*((((&raw mut (top_irq_val))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (top_irq_val))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (top_irq_val))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (top_irq_val))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)));
 };
    reset_cfg = ((cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).reset_cfg_addr) as isize) as *mut core::ffi::c_void))) as i32);
    if !((*(csid_reg)).top_reg).is_null() {
        dual_csid_cfg = ((cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*((*(csid_reg)).top_reg)).dual_csid_cfg0_addr)) as *const u32)).wrapping_offset((hw_idx) as isize))) as isize) as *mut core::ffi::c_void))) as i32);
    }
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_dump_imp_regs\0".as_ptr()) as *const u8), (3603 as i32), ((b"CSID[%d] csid reset_cfg 0x%x, dual_csid_cfg 0x%x, is_dual_en %d\0".as_ptr()) as *const u8), hw_idx, reset_cfg, dual_csid_cfg, ((((*(csid_hw)).top_cfg).dual_en) as i32));
 };
    cam_soc_util_get_clk_level(soc_info, (((*(csid_hw)).clk_rate) as i64), (*(soc_info)).src_clk_idx, (((((&raw mut (clk_lvl))) as *mut u32)) as *mut i32));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_dump_imp_regs\0".as_ptr()) as *const u8), (3614 as i32), ((b"CSID[%d] clk lvl %u received clk_rate %u applied clk_rate sw_client:%lu hw_client:[%lu %lu]\0".as_ptr()) as *const u8), hw_idx, clk_lvl, (*(csid_hw)).clk_rate, ((*(soc_info)).applied_src_clk_rates).sw_client, ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset((hw_idx) as isize))).high, ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset((hw_idx) as isize))).low);
 };
}

// source line 3617
unsafe extern "C" fn cam_ife_csid_ver2_wait_for_reset(mut csid_hw: *mut cam_ife_csid_ver2_hw) -> i32 {
    let mut rem_jiffies: u64 = (0 as u64);
    let mut rc: i32 = (0 as i32);
    rem_jiffies = cam_common_wait_for_completion_timeout((((&raw mut (*((*(csid_hw)).hw_info)).hw_complete)) as *mut completion), msecs_to_jiffies((((100 as i32)) as u32)));
    if ((rem_jiffies) == ((0 as u64))) {
        rc = ((110 as i32)).wrapping_neg();
        if ((*(csid_hw)).debug_info).test_bus_enabled {
            let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
            let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_wait_for_reset\0".as_ptr()) as *const u8), (3639 as i32), ((b"CSID[%u], sync-mode[%d] test_bus: 0x%x reset timed out\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(csid_hw)).sync_mode, cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).test_bus_debug) as isize) as *mut core::ffi::c_void)));
 };
        } else {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_wait_for_reset\0".as_ptr()) as *const u8), (3642 as i32), ((b"CSID[%u], sync-mode[%d] reset timed out\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(csid_hw)).sync_mode);
 };
        }
        cam_ife_csid_ver2_dump_imp_regs(csid_hw);
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_wait_for_reset\0".as_ptr()) as *const u8), (3649 as i32), ((b"CSID[%u], sync-mode[%d] reset success\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(csid_hw)).sync_mode);
 };
}
 };
    }
    return rc;
}

// source line 3654
unsafe extern "C" fn cam_ife_csid_ver2_reset_irq_top_half(mut evt_id: u32, mut th_payload: *mut cam_irq_th_payload) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (((*(th_payload)).handler_priv) as *mut cam_ife_csid_ver2_hw);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_reset_irq_top_half\0".as_ptr()) as *const u8), (3662 as i32), ((b"CSID[%u] TOP_IRQ_STATUS_0 = 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(th_payload)).evt_status_arr).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    complete((((&raw mut (*((*(csid_hw)).hw_info)).hw_complete)) as *mut completion));
    return (0 as i32);
}

// source line 3669
unsafe extern "C" fn cam_ife_csid_ver2_internal_reset(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut rst_cmd: u32, mut rst_location: u32, mut rst_mode: u32) -> i32 {
    let mut val: u32 = 0 as u32;
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csi2_reg: *const cam_ife_csid_ver2_csi2_rx_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_csi2_rx_reg_info);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = 0 as i32;
    '__lbl_wait_only: {
        val = (0 as u32);
        rc = (0 as i32);
        csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
        csi2_reg = (*(csid_reg)).csi2_reg;
        soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
        mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
        if (((*((*(csid_hw)).hw_info)).hw_state) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_internal_reset\0".as_ptr()) as *const u8), (3689 as i32), ((b"CSID[%u] powered down state\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((rst_cmd) == ((((1 as i32)) as u32))) {
            cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).cfg1_addr) as isize) as *mut core::ffi::c_void));
        }
        if (((*(csid_hw)).sync_mode) == ((((2 as i32)) as u32))) {
            break '__lbl_wait_only;
        }
        reinit_completion((((&raw mut (*((*(csid_hw)).hw_info)).hw_complete)) as *mut completion));
        if ((rst_location) == ((0 as u32))) {
            { let __old = val; let __nv = (__old | ((((*((*(csid_reg)).cmn_reg)).rst_loc_path_only_val) << (((*((*(csid_reg)).cmn_reg)).rst_location_shift_val) as u32)))); val = __nv; __nv };
        } else {
            if ((rst_location) == ((((1 as i32)) as u32))) {
                { let __old = val; let __nv = (__old | ((((*((*(csid_reg)).cmn_reg)).rst_loc_complete_csid_val) << (((*((*(csid_reg)).cmn_reg)).rst_location_shift_val) as u32)))); val = __nv; __nv };
            }
        }
        if ((rst_mode) == ((0 as u32))) {
            { let __old = val; let __nv = (__old | ((((*((*(csid_reg)).cmn_reg)).rst_mode_frame_boundary_val) << (((*((*(csid_reg)).cmn_reg)).rst_mode_shift_val) as u32)))); val = __nv; __nv };
        } else {
            if ((rst_mode) == ((((2 as i32)) as u32))) {
                { let __old = val; let __nv = (__old | ((((*((*(csid_reg)).cmn_reg)).rst_mode_immediate_val) << (((*((*(csid_reg)).cmn_reg)).rst_mode_shift_val) as u32)))); val = __nv; __nv };
            }
        }
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).reset_cfg_addr) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_internal_reset\0".as_ptr()) as *const u8), (3722 as i32), ((b"CSID[%u] reset_cfg: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val);
 };
}
 };
        val = (0 as u32);
        if ((rst_cmd) == ((0 as u32))) {
            val = (*((*(csid_reg)).cmn_reg)).rst_cmd_irq_ctrl_only_val;
        } else {
            if ((rst_cmd) == ((((2 as i32)) as u32))) {
                val = (*((*(csid_reg)).cmn_reg)).rst_cmd_hw_reset_complete_val;
            } else {
                if ((rst_cmd) == ((((1 as i32)) as u32))) {
                    val = (*((*(csid_reg)).cmn_reg)).rst_cmd_sw_reset_complete_val;
                }
            }
        }
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).reset_cmd_addr) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_internal_reset\0".as_ptr()) as *const u8), (3735 as i32), ((b"CSID[%u] reset_cmd: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val);
 };
}
 };
        if ((rst_cmd) == ((0 as u32))) {
            return (0 as i32);
        }
    } // label: wait_only
    rc = cam_ife_csid_ver2_wait_for_reset(csid_hw);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_internal_reset\0".as_ptr()) as *const u8), (3748 as i32), ((b"CSID[%u] Reset failed mode %d cmd %d loc %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rst_mode, rst_cmd, rst_location);
 };
    }
    reinit_completion((((&raw mut (*((*(csid_hw)).hw_info)).hw_complete)) as *mut completion));
    return rc;
    0 as i32
}

// source line 3753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver2_reset(mut hw_priv: *mut core::ffi::c_void, mut reset_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut reset: *mut cam_csid_reset_cfg_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_reset_cfg_args);
    let mut rc: i32 = (0 as i32);
    hw_info = ((hw_priv) as *mut cam_hw_info);
    csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
    reset = ((reset_args) as *mut cam_csid_reset_cfg_args);
    mutex_lock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    match (((*(reset)).reset_type) as i128) {
        0 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_internal_reset(csid_hw, (((1 as i32)) as u32), (((1 as i32)) as u32), (((2 as i32)) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_internal_reset(csid_hw, (((2 as i32)) as u32), (0 as u32), (((2 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_internal_reset(csid_hw, (((2 as i32)) as u32), (((1 as i32)) as u32), (((2 as i32)) as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_internal_reset(csid_hw, (0 as u32), (((1 as i32)) as u32), (((2 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_reset\0".as_ptr()) as *const u8), (3803 as i32), ((b"CSID[%u] reset type: %s failed\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, cam_ife_csid_reset_type_to_string((*(reset)).reset_type));
 };
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_reset\0".as_ptr()) as *const u8), (3807 as i32), ((b"CSID[%u] reset type: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, cam_ife_csid_reset_type_to_string((*(reset)).reset_type));
 };
}
 };
    }
    mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    return rc;
}

// source line 3813
#[inline(always)]
unsafe extern "C" fn cam_ife_csid_ver2_maskout_path_irqs(mut res_id: i32, mut csid_hw: *mut cam_ife_csid_ver2_hw, mut path_cfg: *mut cam_ife_csid_ver2_path_cfg) {
    let mut rc: i32 = 0 as i32;
    if ((*(path_cfg)).err_irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((res_id) as isize)), (*(path_cfg)).err_irq_handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_maskout_path_irqs\0".as_ptr()) as *const u8), (3827 as i32), ((b"Failed to unsubscribe path err irq CSID:%u rc: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
        }
        (*(path_cfg)).err_irq_handle = (0 as u32);
    }
    if ((*(path_cfg)).irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((res_id) as isize)), (*(path_cfg)).irq_handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_maskout_path_irqs\0".as_ptr()) as *const u8), (3839 as i32), ((b"Failed to unsubscribe path info irq CSID:%u rc: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
        }
        (*(path_cfg)).irq_handle = (0 as u32);
    }
    if ((*(path_cfg)).discard_irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((res_id) as isize)), (*(path_cfg)).discard_irq_handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_maskout_path_irqs\0".as_ptr()) as *const u8), (3851 as i32), ((b"Failed to unsubscribe path discard irq CSID:%u rc: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
        }
        (*(path_cfg)).discard_irq_handle = (0 as u32);
    }
    if ((*(path_cfg)).top_irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (*(path_cfg)).top_irq_handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_maskout_path_irqs\0".as_ptr()) as *const u8), (3863 as i32), ((b"Failed to unsubscribe path irq in top CSID:%u rc: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
        }
        (*(path_cfg)).top_irq_handle = (0 as u32);
        rc = cam_irq_controller_unregister_dependent((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((res_id) as isize)));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_maskout_path_irqs\0".as_ptr()) as *const u8), (3873 as i32), ((b"Failed to unregister path dependent with top CSID:%u rc: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
        }
    }
}

// source line 3877
#[inline(always)]
unsafe extern "C" fn cam_ife_csid_ver2_disable_path_irqs_evts(mut res_id: i32, mut csid_hw: *mut cam_ife_csid_ver2_hw, mut path_cfg: *mut cam_ife_csid_ver2_path_cfg) {
    let mut rc: i32 = 0 as i32;
    if ((*(path_cfg)).err_irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq_evt((*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((res_id) as isize)), (*(path_cfg)).err_irq_handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_disable_path_irqs_evts\0".as_ptr()) as *const u8), (3891 as i32), ((b"Failed to unsubscribe path err irq evt CSID:%u rc: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
        }
        (*(path_cfg)).err_irq_handle = (0 as u32);
    }
    if ((*(path_cfg)).irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq_evt((*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((res_id) as isize)), (*(path_cfg)).irq_handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_disable_path_irqs_evts\0".as_ptr()) as *const u8), (3903 as i32), ((b"Failed to unsubscribe path info irq evt CSID:%u rc: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
        }
        (*(path_cfg)).irq_handle = (0 as u32);
    }
    if ((*(path_cfg)).discard_irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq_evt((*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((res_id) as isize)), (*(path_cfg)).discard_irq_handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_disable_path_irqs_evts\0".as_ptr()) as *const u8), (3915 as i32), ((b"Failed to unsubscribe path discard irq evt CSID:%u rc: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
        }
        (*(path_cfg)).discard_irq_handle = (0 as u32);
    }
    if ((*(path_cfg)).top_irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq_evt((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (*(path_cfg)).top_irq_handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_disable_path_irqs_evts\0".as_ptr()) as *const u8), (3927 as i32), ((b"Failed to unsubscribe path irq in top evt CSID:%u rc: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
        }
        (*(path_cfg)).top_irq_handle = (0 as u32);
        rc = cam_irq_controller_unregister_dependent((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((res_id) as isize)));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_disable_path_irqs_evts\0".as_ptr()) as *const u8), (3937 as i32), ((b"Failed to unregister path dependent with top CSID:%u rc: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
        }
    }
}

// source line 3941
unsafe extern "C" fn cam_ife_csid_ver2_disable_path(mut maskout_irqs: bool, mut csid_hw: *mut cam_ife_csid_ver2_hw, mut res: *mut cam_isp_resource_node) -> i32 {
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut rc: i32 = (0 as i32);
    if (((*(res)).res_state) != ((((4 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_disable_path\0".as_ptr()) as *const u8), (3953 as i32), ((b"CSID:%u path res type:%d res_id:%d Invalid state:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id, (*(res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(res)).res_id) >= ((((12 as i32)) as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_disable_path\0".as_ptr()) as *const u8), (3959 as i32), ((b"CSID:%u Invalid res id%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    if maskout_irqs {
        cam_ife_csid_ver2_maskout_path_irqs((((*(res)).res_id) as i32), csid_hw, path_cfg);
    } else {
        cam_ife_csid_ver2_disable_path_irqs_evts((((*(res)).res_id) as i32), csid_hw, path_cfg);
    }
    (*(path_cfg)).discard_init_frames = ((0 as i32)) != 0;
    (*(path_cfg)).skip_discard_frame_cfg = ((0 as i32)) != 0;
    (*(path_cfg)).num_frames_discard = (0 as u32);
    (*(path_cfg)).sof_cnt = (0 as u32);
    (*(path_cfg)).allow_epoch_cb = ((0 as i32)) != 0;
    atomic_set((((&raw mut (*(path_cfg)).switch_out_of_sync_cnt)) as *mut atomic_t), (0 as i32));
    return rc;
}

// source line 3982
unsafe extern "C" fn cam_ife_csid_hw_ver2_need_unpack_mipi(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut reserve: *mut cam_csid_hw_reserve_resource_args, mut path_reg: *const cam_ife_csid_ver2_path_reg_info, mut format: u32) -> bool {
    let mut need_unpack: bool = ((0 as i32)) != 0;
    match ((format) as i128) {
        3 | 4 | 5 | 14 | 15 | 16 | 17 => '__kf_sw_1: {
            need_unpack = ((((((*(path_reg)).capabilities) as u64)) & ((2 as u64)))) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            need_unpack = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver2_need_unpack_mipi\0".as_ptr()) as *const u8), (4013 as i32), ((b"CSID[%u], RDI_%u format %u need_unpack %u sfe_shdr %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, format, ((need_unpack) as i32), (((*(reserve)).sfe_inline_shdr) as i32));
 };
}
 };
    return need_unpack;
}

// source line 4018
unsafe extern "C" fn cam_ife_csid_hw_ver2_prepare_config_path_data(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut path_cfg: *mut cam_ife_csid_ver2_path_cfg, mut reserve: *mut cam_csid_hw_reserve_resource_args, mut cid: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut cid_data: *mut cam_ife_csid_cid_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_cid_data);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    '__lbl_end: {
        csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
        cid_data = (((((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset((cid) as isize))) as *mut cam_ife_csid_cid_data);
        res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((*(reserve)).res_id) as isize))) as *mut cam_isp_resource_node);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*((*(reserve)).in_port)).num_valid_vc_dt))) { break '__kf_loop_1; }
                (*((((&raw mut (*(path_cfg)).in_format)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*((*(reserve)).in_port)).format)) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
        (*(path_cfg)).cid = cid;
        (*(path_cfg)).sync_mode = (*(reserve)).sync_mode;
        (*(path_cfg)).height = (*((*(reserve)).in_port)).height;
        (*(path_cfg)).start_line = (*((*(reserve)).in_port)).line_start;
        (*(path_cfg)).end_line = (*((*(reserve)).in_port)).line_stop;
        (*(path_cfg)).crop_enable = (*(reserve)).crop_enable;
        (*(path_cfg)).drop_enable = (*(reserve)).drop_enable;
        (*(path_cfg)).horizontal_bin = (*((*(reserve)).in_port)).horizontal_bin;
        (*(path_cfg)).vertical_bin = (*((*(reserve)).in_port)).vertical_bin;
        (*(path_cfg)).qcfa_bin = (*((*(reserve)).in_port)).qcfa_bin;
        (*(path_cfg)).num_bytes_out = (*((*(reserve)).in_port)).num_bytes_out;
        ((*(path_cfg)).sec_evt_config).en_secondary_evt = ((*(reserve)).sec_evt_config).en_secondary_evt;
        ((*(path_cfg)).sec_evt_config).evt_type = ((*(reserve)).sec_evt_config).evt_type;
        path_reg = (*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
        if !((*(reserve)).out_port).is_null() {
            (*(path_cfg)).out_format = (*((*(reserve)).out_port)).format;
        } else {
            (*(path_cfg)).out_format = (*(path_reg)).default_out_format;
        }
        if (((*(reserve)).sync_mode) == ((((1 as i32)) as u32))) {
            (*(path_cfg)).start_pixel = (*((*(reserve)).in_port)).left_start;
            (*(path_cfg)).end_pixel = (*((*(reserve)).in_port)).left_stop;
            (*(path_cfg)).width = (*((*(reserve)).in_port)).left_width;
            if (((((*(reserve)).res_id) >= ((0 as u32)))) && ((((*(reserve)).res_id) <= ((((4 as i32)) as u32))))) {
                (*(path_cfg)).end_pixel = (*((*(reserve)).in_port)).right_stop;
                (*(path_cfg)).width = (((((*(path_cfg)).end_pixel).wrapping_sub((*(path_cfg)).start_pixel))).wrapping_add((((1 as i32)) as u32)));
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver2_prepare_config_path_data\0".as_ptr()) as *const u8), (4069 as i32), ((b"CSID:%u res:%d master:startpixel 0x%x endpixel:0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (*(path_cfg)).start_pixel, (*(path_cfg)).end_pixel);
 };
}
 };
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver2_prepare_config_path_data\0".as_ptr()) as *const u8), (4073 as i32), ((b"CSID:%u res:%d master:line start:0x%x line end:0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (*(path_cfg)).start_line, (*(path_cfg)).end_line);
 };
}
 };
        } else {
            if (((*(reserve)).sync_mode) == ((((2 as i32)) as u32))) {
                (*(path_cfg)).start_pixel = (*((*(reserve)).in_port)).right_start;
                (*(path_cfg)).end_pixel = (*((*(reserve)).in_port)).right_stop;
                (*(path_cfg)).width = (*((*(reserve)).in_port)).right_width;
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver2_prepare_config_path_data\0".as_ptr()) as *const u8), (4082 as i32), ((b"CSID:%u res:%d slave:start:0x%x end:0x%x width 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (*(path_cfg)).start_pixel, (*(path_cfg)).end_pixel, (*(path_cfg)).width);
 };
}
 };
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver2_prepare_config_path_data\0".as_ptr()) as *const u8), (4086 as i32), ((b"CSID:%u res:%d slave:line start:0x%x line end:0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (*(path_cfg)).start_line, (*(path_cfg)).end_line);
 };
}
 };
            } else {
                (*(path_cfg)).width = (*((*(reserve)).in_port)).left_width;
                (*(path_cfg)).start_pixel = (*((*(reserve)).in_port)).left_start;
                (*(path_cfg)).end_pixel = (*((*(reserve)).in_port)).left_stop;
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver2_prepare_config_path_data\0".as_ptr()) as *const u8), (4098 as i32), ((b"CSID:%u res:%d left width %d start: %d stop:%d start line :%d end line %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (*((*(reserve)).in_port)).left_width, (*((*(reserve)).in_port)).left_start, (*((*(reserve)).in_port)).left_stop, (*(path_cfg)).start_line, (*(path_cfg)).end_line);
 };
}
 };
            }
        }
        match (((*(reserve)).res_id) as i128) {
            0 | 1 | 2 | 3 | 4 => '__kf_sw_2: {
                if (!(((((((*((*(csid_reg)).cmn_reg)).capabilities) as u64)) & ((32 as u64)))) != 0)) {
                    (*(path_cfg)).csid_out_unpack_msb = cam_ife_csid_hw_ver2_need_unpack_mipi(csid_hw, reserve, path_reg, (*(path_cfg)).out_format);
                    (*(reserve)).use_wm_pack = (*(path_cfg)).csid_out_unpack_msb;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((4 as i32)))) { break '__kf_loop_3; }
                        if ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((i) as isize))).valid {
                            rc = cam_ife_csid_get_format_rdi((*((((&raw mut (*(path_cfg)).in_format)) as *mut u32)).wrapping_offset((i) as isize)), (*(path_cfg)).out_format, (((((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset((i) as isize))) as *mut cam_ife_csid_path_format), ((*(path_reg)).mipi_pack_supported) != 0, (*(path_cfg)).csid_out_unpack_msb);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver2_prepare_config_path_data\0".as_ptr()) as *const u8), (4137 as i32), ((b"Invalid format cfg at idx: %d for res_id: 0x%x, in_fmt: 0x%x, out_fmt: 0x%x, mipi_pack_supported: %s, csid_unpack_msb: %s\0".as_ptr()) as *const u8), i, (*(res)).res_id, (*((((&raw mut (*(path_cfg)).in_format)) as *mut u32)).wrapping_offset((i) as isize)), (*(path_cfg)).out_format, (if ((*(path_reg)).mipi_pack_supported) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if ((((*(path_cfg)).csid_out_unpack_msb) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
                                break '__lbl_end;
                            }
                        }
                    }
                }
                break '__kf_sw_2;
            },
            5 | 10 | 11 | 6 => '__kf_sw_2: {
                {
                    i = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((4 as i32)))) { break '__kf_loop_4; }
                        if ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((i) as isize))).valid {
                            rc = cam_ife_csid_get_format_ipp_ppp((*((((&raw mut (*(path_cfg)).in_format)) as *mut u32)).wrapping_offset((i) as isize)), (((((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset((i) as isize))) as *mut cam_ife_csid_path_format));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver2_prepare_config_path_data\0".as_ptr()) as *const u8), (4156 as i32), ((b"Invalid format cfg at idx: %d for res_id: 0x%x, in_fmt: 0x%x\0".as_ptr()) as *const u8), i, (*(res)).res_id, (*((((&raw mut (*(path_cfg)).in_format)) as *mut u32)).wrapping_offset((i) as isize)));
 };
                                break '__lbl_end;
                            }
                        }
                    }
                }
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                rc = ((22 as i32)).wrapping_neg();
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver2_prepare_config_path_data\0".as_ptr()) as *const u8), (4166 as i32), ((b"CSID[%u] Invalid Res id %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id);
 };
                break '__lbl_end;
            },
        }
        rc = cam_ife_csid_ver2_decode_format_validate(csid_hw, res);
        if (rc) != 0 {
            break '__lbl_end;
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 4178
unsafe extern "C" fn cam_ife_csid_hw_ver2_prepare_config_rx(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut reserve: *mut cam_csid_hw_reserve_resource_args) -> i32 {
    if (((*(csid_hw)).counters).csi2_reserve_cnt) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver2_prepare_config_rx\0".as_ptr()) as *const u8), (4191 as i32), ((b"CSID %d Rx already reserved cnt %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*(csid_hw)).counters).csi2_reserve_cnt);
 };
}
 };
        { let __lp = ((&raw mut ((*(csid_hw)).counters).csi2_reserve_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as i32);
    }
    ((*(csid_hw)).rx_cfg).lane_cfg = (*((*(reserve)).in_port)).lane_cfg;
    ((*(csid_hw)).rx_cfg).lane_type = (*((*(reserve)).in_port)).lane_type;
    ((*(csid_hw)).rx_cfg).lane_num = (*((*(reserve)).in_port)).lane_num;
    (*(csid_hw)).res_type = (*((*(reserve)).in_port)).res_type;
    ((*(csid_hw)).rx_cfg).dynamic_sensor_switch_en = (*((*(reserve)).in_port)).dynamic_sensor_switch_en;
    if (*((*(reserve)).in_port)).epd_supported {
        ((*(csid_hw)).rx_cfg).epd_supported = (((1 as i32)) as u32);
    }
    match (((*((*(reserve)).in_port)).res_type) as i128) {
        16384 => '__kf_sw_1: {
            ((*(csid_hw)).rx_cfg).phy_sel = (0 as u32);
            ((*(csid_hw)).rx_cfg).tpg_mux_sel = (0 as u32);
            break '__kf_sw_1;
        },
        16392 => '__kf_sw_1: {
            ((*(csid_hw)).rx_cfg).tpg_mux_sel = (((1 as i32)) as u32);
            ((*(csid_hw)).rx_cfg).tpg_num_sel = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        16393 => '__kf_sw_1: {
            ((*(csid_hw)).rx_cfg).tpg_mux_sel = (((1 as i32)) as u32);
            ((*(csid_hw)).rx_cfg).tpg_num_sel = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        16394 => '__kf_sw_1: {
            ((*(csid_hw)).rx_cfg).tpg_mux_sel = (((1 as i32)) as u32);
            ((*(csid_hw)).rx_cfg).tpg_num_sel = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ((*(csid_hw)).rx_cfg).tpg_mux_sel = (0 as u32);
            ((*(csid_hw)).rx_cfg).phy_sel = (((*((*(reserve)).in_port)).res_type) & ((((255 as i32)) as u32)));
            break '__kf_sw_1;
        },
    }
    { let __lp = ((&raw mut ((*(csid_hw)).counters).csi2_reserve_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver2_prepare_config_rx\0".as_ptr()) as *const u8), (4238 as i32), ((b"CSID:%u Rx lane param: cfg:%u type:%u num:%u res:%u rx reserve count: %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(reserve)).in_port)).lane_cfg, (*((*(reserve)).in_port)).lane_type, (*((*(reserve)).in_port)).lane_num, (*((*(reserve)).in_port)).res_type, ((*(csid_hw)).counters).csi2_reserve_cnt);
 };
}
 };
    return (0 as i32);
}

// source line 4244
unsafe extern "C" fn cam_ife_csid_ver2_prepare_camif_config(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut reserve: *mut cam_csid_hw_reserve_resource_args, mut path_cfg: *mut cam_ife_csid_ver2_path_cfg) -> i32 {
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    match (((*(reserve)).res_id) as i128) {
        5 | 10 | 11 | 0 | 1 | 2 | 3 | 4 => '__kf_sw_1: {
            (*(path_cfg)).epoch_cfg = { let __a: u32 = (((((*(path_cfg)).end_line).wrapping_sub((*(path_cfg)).start_line))).wrapping_mul((*((*(csid_reg)).cmn_reg)).epoch_factor)); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            if (((*(path_cfg)).epoch_cfg) > ((*(path_cfg)).end_line)) {
                (*(path_cfg)).epoch_cfg = (*(path_cfg)).end_line;
            }
            if ((((*(path_cfg)).horizontal_bin) != 0) || (((*(path_cfg)).qcfa_bin) != 0)) {
                { let __lp = ((&raw mut (*(path_cfg)).epoch_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old >> (((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_prepare_camif_config\0".as_ptr()) as *const u8), (4274 as i32), ((b"CSID[%u] res_id: %u epoch factor: 0x%x factor %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (*(path_cfg)).epoch_cfg, (*((*(csid_reg)).cmn_reg)).epoch_factor);
 };
}
 };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_prepare_camif_config\0".as_ptr()) as *const u8), (4278 as i32), ((b"CSID[%u] No CAMIF epoch update for res: %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id);
 };
}
 };
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 4285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_hw_ver2_prepare_hw_cfg(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut path_cfg: *mut cam_ife_csid_ver2_path_cfg, mut reserve: *mut cam_csid_hw_reserve_resource_args, mut cid: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        rc = cam_ife_csid_hw_ver2_prepare_config_rx(csid_hw, reserve);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver2_prepare_hw_cfg\0".as_ptr()) as *const u8), (4296 as i32), ((b"CSID[%u] rx config failed\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
            return rc;
        }
        rc = cam_ife_csid_hw_ver2_prepare_config_path_data(csid_hw, path_cfg, reserve, cid);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver2_prepare_hw_cfg\0".as_ptr()) as *const u8), (4304 as i32), ((b"CSID[%u] path data config failed\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
            break '__lbl_end;
        }
        rc = cam_ife_csid_ver2_prepare_camif_config(csid_hw, reserve, path_cfg);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver2_prepare_hw_cfg\0".as_ptr()) as *const u8), (4311 as i32), ((b"CSID[%u] camif config failed\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 4317
unsafe extern "C" fn cam_ife_csid_ver2_in_port_validate(mut reserve: *mut cam_csid_hw_reserve_resource_args, mut csid_hw: *mut cam_ife_csid_ver2_hw) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err: {
        rc = (0 as i32);
        if (!((*(reserve)).is_offline)) {
            rc = cam_ife_csid_check_in_port_args(reserve, (*((*(csid_hw)).hw_intf)).hw_idx);
            if (rc) != 0 {
                break '__lbl_err;
            }
        }
        if (((*(csid_hw)).counters).csi2_reserve_cnt) != 0 {
            if (((*(csid_hw)).token) != ((*(reserve)).cb_priv)) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_in_port_validate\0".as_ptr()) as *const u8), (4337 as i32), ((b"CSID[%u] different Context for res %d rx reserve count: %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, ((*(csid_hw)).counters).csi2_reserve_cnt);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            if (((*(csid_hw)).res_type) != ((*((*(reserve)).in_port)).res_type)) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_in_port_validate\0".as_ptr()) as *const u8), (4347 as i32), ((b"CSID[%u] Invalid res[%d] in_res_type[%d]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(csid_hw)).res_type, (*((*(reserve)).in_port)).res_type);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            if ((((((((*(csid_hw)).rx_cfg).lane_cfg) != ((*((*(reserve)).in_port)).lane_cfg))) || (((((*(csid_hw)).rx_cfg).lane_type) != ((*((*(reserve)).in_port)).lane_type))))) || (((((*(csid_hw)).rx_cfg).lane_num) != ((*((*(reserve)).in_port)).lane_num)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_in_port_validate\0".as_ptr()) as *const u8), (4366 as i32), ((b"CSID[%u] lane: num[%d %d] type[%d %d] cfg[%d %d]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*(csid_hw)).rx_cfg).lane_num, (*((*(reserve)).in_port)).lane_num, ((*(csid_hw)).rx_cfg).lane_type, (*((*(reserve)).in_port)).lane_type, ((*(csid_hw)).rx_cfg).lane_cfg, (*((*(reserve)).in_port)).lane_cfg);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err;
            }
        }
        return rc;
    } // label: err
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_in_port_validate\0".as_ptr()) as *const u8), (4375 as i32), ((b"Invalid args CSID[%u] rc %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
    return rc;
    0 as i32
}

// source line 4379
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver2_reserve(mut hw_priv: *mut core::ffi::c_void, mut reserve_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut reserve: *mut cam_csid_hw_reserve_resource_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_hw_reserve_resource_args);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut cid: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_release: {
        res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
        rc = (0 as i32);
        reserve = ((reserve_args) as *mut cam_csid_hw_reserve_resource_args);
        hw_info = ((hw_priv) as *mut cam_hw_info);
        csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
        csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
        res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((*(reserve)).res_id) as isize))) as *mut cam_isp_resource_node);
        if (((*(res)).res_state) != ((((1 as i32)) as u32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_reserve\0".as_ptr()) as *const u8), (4408 as i32), ((b"CSID %d Res_id %d state %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (*(res)).res_state);
 };
}
 };
            return ((16 as i32)).wrapping_neg();
        }
        rc = cam_ife_csid_ver2_in_port_validate(reserve, csid_hw);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_reserve\0".as_ptr()) as *const u8), (4415 as i32), ((b"CSID %d Res_id %d port validation failed\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id);
 };
            return rc;
        }
        path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
        if (!(!(path_cfg).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_reserve\0".as_ptr()) as *const u8), (4424 as i32), ((b"CSID %d Unallocated Res_id %d state %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (*(res)).res_state);
 };
            return ((22 as i32)).wrapping_neg();
        }
        rc = cam_ife_csid_cid_reserve((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data), (((&raw mut (cid))) as *mut u32), (*((*(csid_hw)).hw_intf)).hw_idx, reserve);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_reserve\0".as_ptr()) as *const u8), (4434 as i32), ((b"CSID %d Res_id %d state %d invalid cid %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (*(res)).res_state, cid);
 };
            return rc;
        }
        if (!((*(reserve)).is_offline)) {
            rc = cam_ife_csid_hw_ver2_prepare_hw_cfg(csid_hw, path_cfg, reserve, cid);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_reserve\0".as_ptr()) as *const u8), (4444 as i32), ((b"CSID[%u] res %d hw_cfg fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id);
 };
                break '__lbl_release;
            }
        }
        rc = cam_vmrm_soc_acquire_resources(((*((*(csid_hw)).hw_info)).soc_info).hw_id);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_reserve\0".as_ptr()) as *const u8), (4453 as i32), ((b"CSID[%u] acquire ownership failed\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
            break '__lbl_release;
        }
        (*(reserve)).node_res = res;
        (*(res)).res_state = (((2 as i32)) as u32);
        (*(csid_hw)).event_cb = (*(reserve)).event_cb;
        (*(csid_hw)).tasklet = (*(reserve)).tasklet;
        (*(csid_hw)).token = (*(reserve)).cb_priv;
        (*(reserve)).buf_done_controller = (*(csid_hw)).buf_done_irq_controller;
        (*(reserve)).mc_comp_buf_done_controller = (*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize));
        (*(res)).cdm_ops = (*(reserve)).cdm_ops;
        ((*(csid_hw)).flags).sfe_en = (*(reserve)).sfe_en;
        (*(path_cfg)).sfe_shdr = (*(reserve)).sfe_inline_shdr;
        (*(path_cfg)).handle_camif_irq = (*(reserve)).handle_camif_irq;
        (*(path_cfg)).is_aeb_en = (*((*(reserve)).in_port)).aeb_mode;
        ((*(csid_hw)).flags).offline_mode = (*(reserve)).is_offline;
        (*(reserve)).need_top_cfg = ((*(csid_reg)).need_top_cfg) != 0;
        (*(reserve)).dynamic_drv_supported = (*(csid_reg)).dynamic_drv_supported;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_reserve\0".as_ptr()) as *const u8), (4476 as i32), ((b"CSID[%u] Resource[id: %d name:%s] state %d cid %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8), (*(res)).res_state, cid);
 };
}
 };
        return rc;
    } // label: release
    cam_ife_csid_cid_release((((((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset((cid) as isize))) as *mut cam_ife_csid_cid_data), (*((*(csid_hw)).hw_intf)).hw_idx, (*(path_cfg)).cid);
    cam_ife_csid_ver2_reset_csid_params(csid_hw);
    return rc;
    0 as i32
}

// source line 4486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver2_release(mut hw_priv: *mut core::ffi::c_void, mut release_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
        rc = (0 as i32);
        if (((((!(!(hw_priv).is_null()))) || ((!(!(release_args).is_null()))))) || (((((arg_size) as u64)) != ((152u64))))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_release\0".as_ptr()) as *const u8), (4497 as i32), ((b"CSID: Invalid args\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        hw_info = ((hw_priv) as *mut cam_hw_info);
        csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
        res = ((release_args) as *mut cam_isp_resource_node);
        if (((*(res)).res_type) != ((((3 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_release\0".as_ptr()) as *const u8), (4508 as i32), ((b"CSID:%u Invalid res type:%d res id%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
        if (((((*(res)).res_type) == ((((3 as i32)) as u32)))) && ((((*(res)).res_id) >= ((((12 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_release\0".as_ptr()) as *const u8), (4518 as i32), ((b"CSID:%u Invalid res type:%d res id%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((((*(res)).res_state) <= ((((1 as i32)) as u32)))) || ((((*(res)).res_state) >= ((((4 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_release\0".as_ptr()) as *const u8), (4529 as i32), ((b"CSID:%u res type:%d Res %d in state %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id, (*(res)).res_state);
 };
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_release\0".as_ptr()) as *const u8), (4535 as i32), ((b"CSID:%u res type :%d Resource [id:%d name:%s] rx reserve count: %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8), ((*(csid_hw)).counters).csi2_reserve_cnt);
 };
}
 };
        path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
        if (((*(path_cfg)).cid) >= ((((4 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_release\0".as_ptr()) as *const u8), (4541 as i32), ((b"CSID:%d Invalid cid:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(path_cfg)).cid);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        cam_ife_csid_cid_release((((((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset(((*(path_cfg)).cid) as isize))) as *mut cam_ife_csid_cid_data), (*((*(csid_hw)).hw_intf)).hw_idx, (*(path_cfg)).cid);
        memset(((path_cfg) as *mut core::ffi::c_void), (0 as i32), (280u64));
        (*(csid_hw)).sync_mode = (0 as u32);
        if (((*(csid_hw)).counters).csi2_reserve_cnt) != 0 {
            { let __lp = ((&raw mut ((*(csid_hw)).counters).csi2_reserve_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
        if (!((((*(csid_hw)).counters).csi2_reserve_cnt) != 0)) {
            cam_ife_csid_ver2_reset_csid_params(csid_hw);
        }
        (*(res)).res_state = (((1 as i32)) as u32);
        rc = cam_vmrm_soc_release_resources(((*((*(csid_hw)).hw_info)).soc_info).hw_id);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_release\0".as_ptr()) as *const u8), (4565 as i32), ((b"CSID[%u] vmrm soc release resources failed\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        }
    } // label: end
    mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4573
unsafe extern "C" fn cam_ife_csid_hw_ver2_use_master_slave_cfg(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut res_id: u32) -> bool {
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut ret: bool = ((0 as i32)) != 0;
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut ppp_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset((res_id) as isize));
    res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset((res_id) as isize))) as *mut cam_isp_resource_node);
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    match ((res_id) as i128) {
        0 => '__kf_sw_1: {
            if ((((((((*(path_cfg)).is_aeb_en) as i32)) != 0) || (((((*(path_cfg)).sfe_shdr) as i32)) != 0))) || ((((((*(csid_hw)).flags).rdi_lcr_en) as i32)) != 0)) {
                ret = ((1 as i32)) != 0;
            }
            if (*(path_reg)).use_master_slave_default {
                ppp_res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((6 as i32)) as isize))) as *mut cam_isp_resource_node);
                ret = ((if (((*(ppp_res)).res_state) > ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
            }
            break '__kf_sw_1;
        },
        1 | 2 | 3 => '__kf_sw_1: {
            if ((((((*(path_cfg)).is_aeb_en) as i32)) != 0) || (((((*(path_cfg)).sfe_shdr) as i32)) != 0)) {
                ret = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if (((((((*(csid_hw)).flags).rdi_lcr_en) as i32)) != 0) || (((((*(path_reg)).use_master_slave_default) as i32)) != 0)) {
                ret = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver2_use_master_slave_cfg\0".as_ptr()) as *const u8), (4615 as i32), ((b"CSID[%u] %s use master slave cfg %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), (if (((ret) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
    return ret;
}

// source line 4619
unsafe extern "C" fn cam_ife_csid_ver2_res_master_slave_cfg(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut res_id: u32) {
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut val: u32 = 0 as u32;
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut res: *mut cam_isp_resource_node = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset((res_id) as isize))) as *mut cam_isp_resource_node);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    let mut cid_data: *mut cam_ife_csid_cid_data = (((((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset(((*(path_cfg)).cid) as isize))) as *mut cam_ife_csid_cid_data);
    if (!(cam_ife_csid_hw_ver2_use_master_slave_cfg(csid_hw, res_id))) {
        return;
    }
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).shdr_master_slave_cfg_addr) as isize) as *mut core::ffi::c_void));
    match ((res_id) as i128) {
        0 => '__kf_sw_1: {
            { let __old = val; let __nv = (__old | ((((((1 as u64)) << (((*((*(csid_reg)).cmn_reg)).shdr_master_rdi0_shift) as u32))) as u32))); val = __nv; __nv };
            if (((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).vc) != 0) && (((*((*(csid_reg)).cmn_reg)).rx_mode_id_cfg1_addr) != 0)) {
                cam_io_w_mb(((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).vc, (((mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).rx_mode_id_cfg1_addr) as isize) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_res_master_slave_cfg\0".as_ptr()) as *const u8), (4647 as i32), ((b"CSID %d res:%s CSI2_RX_MODE_ID_CFG1:0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).vc);
 };
}
 };
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __old = val; let __nv = (__old | ((((((1 as u64)) << (((*((*(csid_reg)).cmn_reg)).shdr_slave_rdi1_shift) as u32))) as u32))); val = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __old = val; let __nv = (__old | ((((((1 as u64)) << (((*((*(csid_reg)).cmn_reg)).shdr_slave_rdi2_shift) as u32))) as u32))); val = __nv; __nv };
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            { let __old = val; let __nv = (__old | ((((((1 as u64)) << (((*((*(csid_reg)).cmn_reg)).shdr_slave_ppp_shift) as u32))) as u32))); val = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    { let __old = val; let __nv = (__old | ((((((1 as u64)) << (((*((*(csid_reg)).cmn_reg)).shdr_master_slave_en_shift) as u32))) as u32))); val = __nv; __nv };
    cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).shdr_master_slave_cfg_addr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_res_master_slave_cfg\0".as_ptr()) as *const u8), (4668 as i32), ((b"CSID %d res:%s master slave cfg 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), val);
 };
}
 };
}

// source line 4671
unsafe extern "C" fn cam_ife_csid_ver2_init_config_rdi_path(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut res: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut cmn_reg: *const cam_ife_csid_ver2_common_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_common_reg_info);
    let mut val: u32 = 0 as u32;
    let mut cfg0: u32 = (0 as u32);
    let mut cfg1: u32 = (0 as u32);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut cid_data: *mut cam_ife_csid_cid_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_cid_data);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
    if (!(!((*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize))).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_init_config_rdi_path\0".as_ptr()) as *const u8), (4691 as i32), ((b"CSID:%u RDI:%d is not supported on HW\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cmn_reg = (*(csid_reg)).cmn_reg;
    path_reg = (*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    cid_data = (((((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset(((*(path_cfg)).cid) as isize))) as *mut cam_ife_csid_cid_data);
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    if ((*(csid_hw)).flags).offline_mode {
        val = (((((1 as i32)) << (((*(path_reg)).offline_mode_en_shift_val) as u32))) as u32);
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(cmn_reg)).path_en_shift_val) as u32))) as u32))); val = __nv; __nv };
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_init_config_rdi_path\0".as_ptr()) as *const u8), (4708 as i32), ((b"CSID:%u enabling res:%s cfg0: 0x%x for offline\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), val);
 };
}
 };
        return (0 as i32);
    }
    cfg0 = ((((((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).vc) << (((*(cmn_reg)).vc_shift_val) as u32))) | (((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).dt) << (((*(cmn_reg)).dt_shift_val) as u32))))) | (((((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset(((0 as i32)) as isize))).decode_fmt) << (((*(cmn_reg)).decode_format_shift_val) as u32))));
    if (!((*((*(csid_reg)).cmn_reg)).direct_cid_config)) {
        { let __old = cfg0; let __nv = (__old | ((((*(path_cfg)).cid) << (((*(cmn_reg)).dt_id_shift_val) as u32)))); cfg0 = __nv; __nv };
    }
    if ((*((*(csid_reg)).cmn_reg)).vfr_supported) != 0 {
        { let __old = cfg0; let __nv = (__old | ((((((((*(path_cfg)).vfr_en) as i32)) << (((*(cmn_reg)).vfr_en_shift_val) as u32))) as u32))); cfg0 = __nv; __nv };
    }
    if ((*((*(csid_reg)).cmn_reg)).frame_id_dec_supported) != 0 {
        { let __old = cfg0; let __nv = (__old | ((((((((*(path_cfg)).frame_id_dec_en) as i32)) << (((*(cmn_reg)).frame_id_decode_en_shift_val) as u32))) as u32))); cfg0 = __nv; __nv };
    }
    if (*(cmn_reg)).timestamp_enabled_in_cfg0 {
        { let __old = cfg0; let __nv = (__old | ((((((((1 as i32)) << (((*(path_reg)).timestamp_en_shift_val) as u32))) as u32)) | ((((*(cmn_reg)).timestamp_strobe_val) << (((*(cmn_reg)).timestamp_stb_sel_shift_val) as u32)))))); cfg0 = __nv; __nv };
    }
    if cam_ife_csid_ver2_disable_sof_retime(csid_hw, res) {
        { let __old = cfg0; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).sof_retiming_dis_shift) as u32))) as u32))); cfg0 = __nv; __nv };
    }
    cam_io_w_mb(cfg0, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_init_config_rdi_path\0".as_ptr()) as *const u8), (4749 as i32), ((b"CSID[%u] res:%s cfg0: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), cfg0);
 };
}
 };
    (*(path_cfg)).ts_comb_vcdt_en = ((0 as i32)) != 0;
    if ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((1 as i32)) as isize))).valid {
        val = ((((((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((1 as i32)) as isize))).vc) << (((*(cmn_reg)).multi_vcdt_vc1_shift_val) as u32))) | (((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((1 as i32)) as isize))).dt) << (((*(cmn_reg)).multi_vcdt_dt1_shift_val) as u32))))) | ((((((1 as i32)) << (((*(cmn_reg)).multi_vcdt_en_shift_val) as u32))) as u32)));
        if (*(cmn_reg)).ts_comb_vcdt_en {
            { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(cmn_reg)).multi_vcdt_ts_combo_en_shift_val) as u32))) as u32))); val = __nv; __nv };
            (*(path_cfg)).ts_comb_vcdt_en = ((1 as i32)) != 0;
        }
        if (*(cmn_reg)).decode_format1_supported {
            { let __old = val; let __nv = (__old | (((((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset(((1 as i32)) as isize))).decode_fmt) << (((*(cmn_reg)).decode_format1_shift_val) as u32)))); val = __nv; __nv };
        }
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).multi_vcdt_cfg0_addr) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_init_config_rdi_path\0".as_ptr()) as *const u8), (4772 as i32), ((b"CSID:%u res:%s multi_vcdt_cfg0: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), val);
 };
}
 };
    }
    if ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((2 as i32)) as isize))).valid {
        val = ((((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((2 as i32)) as isize))).dt) << (((*(cmn_reg)).multi_vcdt_dt2_shift_val) as u32))) | (((((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset(((2 as i32)) as isize))).decode_fmt) << (((*(cmn_reg)).decode_format2_shift_val) as u32))));
        if ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((3 as i32)) as isize))).valid {
            { let __old = val; let __nv = (__old | (((((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((3 as i32)) as isize))).dt) << (((*(cmn_reg)).multi_vcdt_dt3_shift_val) as u32))) | (((((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset(((3 as i32)) as isize))).decode_fmt) << (((*(cmn_reg)).decode_format3_shift_val) as u32)))))); val = __nv; __nv };
        }
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).multi_vcdt_cfg1_addr) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_init_config_rdi_path\0".as_ptr()) as *const u8), (4792 as i32), ((b"CSID:%u res:%s multi_vcdt_cfg1: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), val);
 };
}
 };
    }
    if (!(((((((*((*(csid_reg)).cmn_reg)).capabilities) as u64)) & ((32 as u64)))) != 0)) {
        cfg1 = (((((((((*(path_cfg)).crop_enable) as i32)) << (((*(path_reg)).crop_h_en_shift_val) as u32))) | ((((((*(path_cfg)).crop_enable) as i32)) << (((*(path_reg)).crop_v_en_shift_val) as u32))))) as u32);
        if ((*(cmn_reg)).drop_supported) != 0 {
            { let __old = cfg1; let __nv = (__old | ((((((((((*(path_cfg)).drop_enable) as i32)) << (((*(path_reg)).drop_v_en_shift_val) as u32))) | ((((((*(path_cfg)).drop_enable) as i32)) << (((*(path_reg)).drop_h_en_shift_val) as u32))))) as u32))); cfg1 = __nv; __nv };
        }
        if ((*(path_reg)).mipi_pack_supported) != 0 {
            { let __old = cfg1; let __nv = (__old | (((((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset(((0 as i32)) as isize))).packing_fmt) << (((*(path_reg)).packing_fmt_shift_val) as u32)))); cfg1 = __nv; __nv };
        }
        { let __old = cfg1; let __nv = (__old | (((((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset(((0 as i32)) as isize))).plain_fmt) << (((*(path_reg)).plain_fmt_shift_val) as u32)))); cfg1 = __nv; __nv };
        if ((((((*(path_cfg)).csid_out_unpack_msb) as i32)) != 0) && ((((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset(((0 as i32)) as isize))).plain_fmt) != 0)) {
            { let __old = cfg1; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).plain_alignment_shift_val) as u32))) as u32))); cfg1 = __nv; __nv };
        }
        if (((((((*(csid_hw)).debug_info).debug_val) as u64)) & ((128 as u64)))) != 0 {
            { let __old = cfg1; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).format_measure_en_shift_val) as u32))) as u32))); cfg1 = __nv; __nv };
        }
        if (!((*(cmn_reg)).timestamp_enabled_in_cfg0)) {
            { let __old = cfg1; let __nv = (__old | ((((((((1 as i32)) << (((*(path_reg)).timestamp_en_shift_val) as u32))) as u32)) | ((((*(cmn_reg)).timestamp_strobe_val) << (((*(cmn_reg)).timestamp_stb_sel_shift_val) as u32)))))); cfg1 = __nv; __nv };
        }
        if ((((((((*(path_reg)).capabilities) as u64)) & ((4 as u64)))) != 0) && ((((*(res)).res_id) == ((0 as u32))))) {
            { let __old = cfg1; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).pix_store_en_shift_val) as u32))) as u32))); cfg1 = __nv; __nv };
        }
        cam_io_w_mb(cfg1, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg1_addr) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_init_config_rdi_path\0".as_ptr()) as *const u8), (4843 as i32), ((b"CSID:%u res:%s cfg1: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), cfg1);
 };
}
 };
    }
    { let __old = cfg0; let __nv = (__old | ((((((1 as i32)) << (((*(cmn_reg)).path_en_shift_val) as u32))) as u32))); cfg0 = __nv; __nv };
    cam_io_w_mb(cfg0, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_init_config_rdi_path\0".as_ptr()) as *const u8), (4850 as i32), ((b"CSID[%u] enabling path: %s cfg0: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), cfg0);
 };
}
 };
    if ((*(path_reg)).overflow_ctrl_en) != 0 {
        val = (((*(path_reg)).overflow_ctrl_en) | ((*(path_reg)).overflow_ctrl_mode_val));
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).err_recovery_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    cam_ife_csid_ver2_res_master_slave_cfg(csid_hw, (*(res)).res_id);
    if (((((((*(csid_hw)).debug_info).debug_val) as u64)) & ((128 as u64)))) != 0 {
        val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg0_addr) as isize) as *mut core::ffi::c_void));
        { let __old = val; let __nv = (__old | ((*(cmn_reg)).measure_en_hbi_vbi_cnt_mask)); val = __nv; __nv };
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    return rc;
}

// source line 4873
unsafe extern "C" fn cam_ife_csid_ver2_init_config_pxl_path(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut res: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut cmn_reg: *const cam_ife_csid_ver2_common_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_common_reg_info);
    let mut val: u32 = (0 as u32);
    let mut cfg0: u32 = (0 as u32);
    let mut cfg1: u32 = (0 as u32);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut cid_data: *mut cam_ife_csid_cid_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_cid_data);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
    path_reg = (*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
    if (!(!(path_reg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_init_config_pxl_path\0".as_ptr()) as *const u8), (4896 as i32), ((b"CSID:%u path res reg not found, type:%d res_id:%d res state %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id, (*(res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cmn_reg = (*(csid_reg)).cmn_reg;
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    cid_data = (((((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset(((*(path_cfg)).cid) as isize))) as *mut cam_ife_csid_cid_data);
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    { let __old = cfg0; let __nv = (__old | (((((((((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).vc) << (((*(cmn_reg)).vc_shift_val) as u32))) | (((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).dt) << (((*(cmn_reg)).dt_shift_val) as u32))))) | ((((*(path_cfg)).cid) << (((*(cmn_reg)).dt_id_shift_val) as u32))))) | (((((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset(((0 as i32)) as isize))).decode_fmt) << (((*(cmn_reg)).decode_format_shift_val) as u32)))))); cfg0 = __nv; __nv };
    if ((*((*(csid_reg)).cmn_reg)).vfr_supported) != 0 {
        { let __old = cfg0; let __nv = (__old | ((((((((*(path_cfg)).vfr_en) as i32)) << (((*(cmn_reg)).vfr_en_shift_val) as u32))) as u32))); cfg0 = __nv; __nv };
    }
    if ((*((*(csid_reg)).cmn_reg)).frame_id_dec_supported) != 0 {
        { let __old = cfg0; let __nv = (__old | ((((((((*(path_cfg)).frame_id_dec_en) as i32)) << (((*(cmn_reg)).frame_id_decode_en_shift_val) as u32))) as u32))); cfg0 = __nv; __nv };
    }
    if (*(cmn_reg)).timestamp_enabled_in_cfg0 {
        { let __old = cfg0; let __nv = (__old | ((((((((1 as i32)) << (((*(path_reg)).timestamp_en_shift_val) as u32))) as u32)) | ((((*(cmn_reg)).timestamp_strobe_val) << (((*(cmn_reg)).timestamp_stb_sel_shift_val) as u32)))))); cfg0 = __nv; __nv };
    }
    if cam_ife_csid_ver2_disable_sof_retime(csid_hw, res) {
        { let __old = cfg0; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).sof_retiming_dis_shift) as u32))) as u32))); cfg0 = __nv; __nv };
    }
    cam_io_w_mb(cfg0, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_init_config_pxl_path\0".as_ptr()) as *const u8), (4939 as i32), ((b"CSID[%u] res:%s cfg0: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), cfg0);
 };
}
 };
    (*(path_cfg)).ts_comb_vcdt_en = ((0 as i32)) != 0;
    if ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((1 as i32)) as isize))).valid {
        val = ((((((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((1 as i32)) as isize))).vc) << (((*(cmn_reg)).multi_vcdt_vc1_shift_val) as u32))) | (((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((1 as i32)) as isize))).dt) << (((*(cmn_reg)).multi_vcdt_dt1_shift_val) as u32))))) | ((((((1 as i32)) << (((*(cmn_reg)).multi_vcdt_en_shift_val) as u32))) as u32)));
        if (*(cmn_reg)).ts_comb_vcdt_en {
            { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(cmn_reg)).multi_vcdt_ts_combo_en_shift_val) as u32))) as u32))); val = __nv; __nv };
            (*(path_cfg)).ts_comb_vcdt_en = ((1 as i32)) != 0;
        }
        if (*(cmn_reg)).decode_format1_supported {
            { let __old = val; let __nv = (__old | (((((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset(((1 as i32)) as isize))).decode_fmt) << (((*(cmn_reg)).decode_format1_shift_val) as u32)))); val = __nv; __nv };
        }
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).multi_vcdt_cfg0_addr) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_init_config_pxl_path\0".as_ptr()) as *const u8), (4962 as i32), ((b"CSID:%u res:%s multi_vcdt_cfg0: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), val);
 };
}
 };
    }
    if ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((2 as i32)) as isize))).valid {
        val = ((((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((2 as i32)) as isize))).dt) << (((*(cmn_reg)).multi_vcdt_dt2_shift_val) as u32))) | (((((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset(((2 as i32)) as isize))).decode_fmt) << (((*(cmn_reg)).decode_format2_shift_val) as u32))));
        if ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((3 as i32)) as isize))).valid {
            { let __old = val; let __nv = (__old | (((((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((3 as i32)) as isize))).dt) << (((*(cmn_reg)).multi_vcdt_dt3_shift_val) as u32))) | (((((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset(((3 as i32)) as isize))).decode_fmt) << (((*(cmn_reg)).decode_format3_shift_val) as u32)))))); val = __nv; __nv };
        }
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).multi_vcdt_cfg1_addr) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_init_config_pxl_path\0".as_ptr()) as *const u8), (4982 as i32), ((b"CSID:%u res:%s multi_vcdt_cfg1: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), val);
 };
}
 };
    }
    if (!(((((((*((*(csid_reg)).cmn_reg)).capabilities) as u64)) & ((32 as u64)))) != 0)) {
        if ((*(csid_hw)).flags).binning_enabled {
            if ((((((*(path_reg)).binning_supported) as u64)) & ((1 as u64)))) != 0 {
                { let __old = cfg1; let __nv = (__old | ((((*(path_cfg)).horizontal_bin) << (((*(path_reg)).bin_h_en_shift_val) as u32)))); cfg1 = __nv; __nv };
            }
            if ((((((*(path_reg)).binning_supported) as u64)) & ((4 as u64)))) != 0 {
                { let __old = cfg1; let __nv = (__old | ((((*(path_cfg)).vertical_bin) << (((*(path_reg)).bin_v_en_shift_val) as u32)))); cfg1 = __nv; __nv };
            }
            if ((((((*(path_reg)).binning_supported) as u64)) & ((2 as u64)))) != 0 {
                { let __old = cfg1; let __nv = (__old | ((((*(path_cfg)).qcfa_bin) << (((*(path_reg)).bin_qcfa_en_shift_val) as u32)))); cfg1 = __nv; __nv };
            }
            if ((((((*(path_cfg)).qcfa_bin) != 0) || (((*(path_cfg)).vertical_bin) != 0))) || (((*(path_cfg)).horizontal_bin) != 0)) {
                { let __old = cfg1; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).bin_en_shift_val) as u32))) as u32))); cfg1 = __nv; __nv };
            }
        }
        { let __old = cfg1; let __nv = (__old | ((((((((((*(path_cfg)).crop_enable) as i32)) << (((*(path_reg)).crop_h_en_shift_val) as u32))) | ((((((*(path_cfg)).crop_enable) as i32)) << (((*(path_reg)).crop_v_en_shift_val) as u32))))) as u32))); cfg1 = __nv; __nv };
        if ((*(cmn_reg)).drop_supported) != 0 {
            { let __old = cfg1; let __nv = (__old | ((((((((((*(path_cfg)).drop_enable) as i32)) << (((*(path_reg)).drop_v_en_shift_val) as u32))) | ((((((*(path_cfg)).drop_enable) as i32)) << (((*(path_reg)).drop_h_en_shift_val) as u32))))) as u32))); cfg1 = __nv; __nv };
        }
        { let __old = cfg1; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).pix_store_en_shift_val) as u32))) as u32))); cfg1 = __nv; __nv };
        if (((((((!((((((((*(csid_hw)).debug_info).debug_val) as u64)) & ((256 as u64)))) != 0))) && (((*(cmn_reg)).early_eof_supported) != 0))) && (((((*(path_cfg)).crop_enable) as i32)) != 0))) && ((!((((((((*(csid_hw)).flags).rdi_lcr_en) as i32)) != 0) && ((((*(res)).res_id) == ((((6 as i32)) as u32))))))))) {
            { let __old = cfg1; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).early_eof_en_shift_val) as u32))) as u32))); cfg1 = __nv; __nv };
        }
        if (((((((*(csid_hw)).debug_info).debug_val) as u64)) & ((128 as u64)))) != 0 {
            { let __old = cfg1; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).format_measure_en_shift_val) as u32))) as u32))); cfg1 = __nv; __nv };
        }
        if (!((*(cmn_reg)).timestamp_enabled_in_cfg0)) {
            { let __old = cfg1; let __nv = (__old | ((((((((1 as i32)) << (((*(path_reg)).timestamp_en_shift_val) as u32))) as u32)) | ((((*(cmn_reg)).timestamp_strobe_val) << (((*(cmn_reg)).timestamp_stb_sel_shift_val) as u32)))))); cfg1 = __nv; __nv };
        }
        cam_io_w_mb(cfg1, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg1_addr) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_init_config_pxl_path\0".as_ptr()) as *const u8), (5045 as i32), ((b"CSID[%u] res:%s cfg1: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), cfg1);
 };
}
 };
    }
    { let __old = cfg0; let __nv = (__old | ((((((1 as i32)) << (((*(cmn_reg)).path_en_shift_val) as u32))) as u32))); cfg0 = __nv; __nv };
    cam_io_w_mb(cfg0, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_init_config_pxl_path\0".as_ptr()) as *const u8), (5052 as i32), ((b"CSID[%u] enabling path: %s cfg0: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), cfg0);
 };
}
 };
    if ((*(path_reg)).overflow_ctrl_en) != 0 {
        val = (((*(path_reg)).overflow_ctrl_en) | ((*(path_reg)).overflow_ctrl_mode_val));
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).err_recovery_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    if (((((((*(csid_hw)).debug_info).debug_val) as u64)) & ((128 as u64)))) != 0 {
        val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg0_addr) as isize) as *mut core::ffi::c_void));
        { let __old = val; let __nv = (__old | ((*((*(csid_reg)).cmn_reg)).measure_en_hbi_vbi_cnt_mask)); val = __nv; __nv };
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    cam_ife_csid_ver2_res_master_slave_cfg(csid_hw, (*(res)).res_id);
    (*(res)).res_state = (((3 as i32)) as u32);
    return rc;
}

// source line 5076
#[inline(always)]
unsafe extern "C" fn cam_ife_csid_ver2_get_path_bh(mut res_id: i32) -> Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32> {
    match ((res_id) as i128) {
        0 | 1 | 2 | 3 | 4 => '__kf_sw_1: {
            return Some(cam_ife_csid_ver2_rdi_bottom_half);
        },
        5 | 10 | 11 => '__kf_sw_1: {
            return Some(cam_ife_csid_ver2_ipp_bottom_half);
        },
        6 => '__kf_sw_1: {
            return Some(cam_ife_csid_ver2_ppp_bottom_half);
        },
        _ => '__kf_sw_1: {
            return (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None);
        },
    }
    (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None)
}

// source line 5096
#[inline(always)]
unsafe extern "C" fn cam_ife_csid_ver2_subscribe_sof_for_discard(mut path_cfg: *mut cam_ife_csid_ver2_path_cfg, mut csid_hw: *mut cam_ife_csid_ver2_hw, mut res: *mut cam_isp_resource_node, mut top_half_handler: Option<unsafe extern "C" fn(u32, *mut cam_irq_th_payload) -> i32>, mut bottom_half_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut irq_mask: u32 = (0 as u32);
    irq_mask = (((4096 as u64)) as u32);
    (*(path_cfg)).discard_irq_handle = ((cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((*(res)).res_id) as isize)), (0 as u32), (((&raw mut (irq_mask))) as *mut u32), ((res) as *mut core::ffi::c_void), top_half_handler, bottom_half_handler, (*(csid_hw)).tasklet, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32))) as u32);
    if (((*(path_cfg)).discard_irq_handle) < ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_subscribe_sof_for_discard\0".as_ptr()) as *const u8), (5121 as i32), ((b"CSID[%u] Subscribing input SOF failed for discarding %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_subscribe_sof_for_discard\0".as_ptr()) as *const u8), (5127 as i32), ((b"CSID[%u] Subscribing input SOF for discard done res: %s rc: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), rc);
 };
}
 };
    return rc;
}

// source line 5131
unsafe extern "C" fn cam_ife_csid_ver2_mc_irq_subscribe(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut res: *mut cam_isp_resource_node, mut top_index: u32) -> i32 {
    let mut tmp_mask: u32 = 0 as u32;
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    if (((*(csid_hw)).top_mc_irq_handle) >= ((1 as i32))) {
        return (0 as i32);
    }
    tmp_mask = (((*((*(csid_reg)).ipp_mc_reg)).comp_eof_mask) | ((*((*(csid_reg)).ipp_mc_reg)).comp_epoch0_mask));
    (*(csid_hw)).top_mc_irq_handle = cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((top_index) as isize)), (0 as u32), (((&raw mut (tmp_mask))) as *mut u32), ((res) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_mc_top_half), cam_ife_csid_ver2_get_path_bh((((*(res)).res_id) as i32)), (*(csid_hw)).tasklet, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
    if (((*(csid_hw)).top_mc_irq_handle) < ((1 as i32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_mc_irq_subscribe\0".as_ptr()) as *const u8), (5156 as i32), ((b"csid[%d] MC subscribe top irq fail %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 5164
unsafe extern "C" fn cam_ife_csid_ver2_path_irq_subscribe(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut res: *mut cam_isp_resource_node, mut dbg_frm_irq_mask: u32, mut err_irq_mask: u32) -> i32 {
    let mut num_register: u32 = 0 as u32;
    let mut top_irq_mask: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut top_index: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_unsub_mc: {
            '__lbl_unsub_top: {
                '__lbl_unreg_path: {
                    '__lbl_unsub_path: {
                        num_register = (0 as u32);
                        top_irq_mask = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                        path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
                        csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
                        top_index = ((1 as i32)).wrapping_neg();
                        {
                            i = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u32)) < ((*(csid_reg)).num_top_regs))) { break '__kf_loop_1; }
                                if ((*((((&raw const (*((*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize)))).top_irq_mask)) as *const u32)).wrapping_offset((i) as isize))) != 0 {
                                    top_index = i;
                                    break '__kf_loop_1;
                                }
                            }
                        }
                        if ((((top_index) < ((0 as i32)))) || (((top_index) >= ((2 as i32))))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_path_irq_subscribe\0".as_ptr()) as *const u8), (5185 as i32), ((b"csid[%d] %s Invalid top index %s index %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), top_index);
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        num_register = ((*((*(csid_reg)).top_irq_reg_info).wrapping_offset((top_index) as isize))).num_registers;
                        top_irq_mask = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof((((4u64)).wrapping_mul(((num_register) as u64))));
    {
    }
} else {
    _res = vmalloc_noprof((((4u64)).wrapping_mul(((num_register) as u64))));
}
_res } }) as *mut u32);
                        if (!(!(top_irq_mask).is_null())) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_path_irq_subscribe\0".as_ptr()) as *const u8), (5192 as i32), ((b"csid top_irq_mask allocation failed\0".as_ptr()) as *const u8));
 };
                            return ((12 as i32)).wrapping_neg();
                        }
                        (*(top_irq_mask).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw const (*((*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize)))).top_irq_mask)) as *const u32)).wrapping_offset((top_index) as isize));
                        if (((((*(res)).res_id) == ((((5 as i32)) as u32)))) && (((((((*((*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize)))).capabilities) as u64)) & ((128 as u64)))) != 0)) {
                            rc = cam_ife_csid_ver2_mc_irq_subscribe(csid_hw, res, ((top_index) as u32));
                            if (((rc) != 0) || ((((*(csid_hw)).top_mc_irq_handle) < ((1 as i32))))) {
                                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_path_irq_subscribe\0".as_ptr()) as *const u8), (5204 as i32), ((b"CSID[%u] Failed to subscribe MC top irq\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                                break '__lbl_end;
                            }
                        }
                        (*(path_cfg)).top_irq_handle = ((cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((top_index) as isize)), (0 as u32), top_irq_mask, ((res) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_handle_path_irq), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_bh_api), (0 as u32))) as u32);
                        if (((*(path_cfg)).top_irq_handle) < ((((1 as i32)) as u32))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_path_irq_subscribe\0".as_ptr()) as *const u8), (5219 as i32), ((b"CSID[%u] subscribe top irq fail %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_unsub_mc;
                        }
                        rc = cam_irq_controller_register_dependent((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((top_index) as isize)), (*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((*(res)).res_id) as isize)), top_irq_mask);
                        if (rc) != 0 {
                            break '__lbl_unsub_top;
                        }
                        (*(path_cfg)).irq_handle = ((cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((*(res)).res_id) as isize)), (((1 as i32)) as u32), (((&raw mut (dbg_frm_irq_mask))) as *mut u32), ((res) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_path_top_half), cam_ife_csid_ver2_get_path_bh((((*(res)).res_id) as i32)), (*(csid_hw)).tasklet, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32))) as u32);
                        if (((*(path_cfg)).irq_handle) < ((((1 as i32)) as u32))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_path_irq_subscribe\0".as_ptr()) as *const u8), (5243 as i32), ((b"CSID[%u] subscribe path irq fail %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_unreg_path;
                        }
                        (*(path_cfg)).err_irq_handle = ((cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((*(res)).res_id) as isize)), (0 as u32), (((&raw mut (err_irq_mask))) as *mut u32), ((res) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_path_err_top_half), cam_ife_csid_ver2_get_path_bh((((*(res)).res_id) as i32)), (*(csid_hw)).tasklet, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32))) as u32);
                        if (((*(path_cfg)).err_irq_handle) < ((((1 as i32)) as u32))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_path_irq_subscribe\0".as_ptr()) as *const u8), (5261 as i32), ((b"CSID[%u] subscribe error irq fail %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_unsub_path;
                        }
                        vfree(((top_irq_mask) as *const core::ffi::c_void));
                        return (0 as i32);
                    } // label: unsub_path
                    cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((*(res)).res_id) as isize)), (*(path_cfg)).irq_handle);
                    (*(path_cfg)).irq_handle = (0 as u32);
                } // label: unreg_path
                cam_irq_controller_unregister_dependent((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((top_index) as isize)), (*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((*(res)).res_id) as isize)));
            } // label: unsub_top
            cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((top_index) as isize)), (*(path_cfg)).top_irq_handle);
            (*(path_cfg)).top_irq_handle = (0 as u32);
        } // label: unsub_mc
        cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((top_index) as isize)), (((*(csid_hw)).top_mc_irq_handle) as u32));
        (*(csid_hw)).top_mc_irq_handle = (0 as i32);
    } // label: end
    vfree(((top_irq_mask) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 5288
unsafe extern "C" fn cam_ife_csid_ver2_path_rup_aup(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut res: *mut cam_isp_resource_node, mut rup_aup_mask: *mut cam_ife_csid_ver2_rup_aup_mask) {
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
    if ((((((*((*(csid_reg)).cmn_reg)).capabilities) as u64)) & ((16 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(rup_aup_mask)).rup_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(path_reg)).rup_mask)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(rup_aup_mask)).aup_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(path_reg)).aup_mask)); *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut (*(rup_aup_mask)).rup_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(path_reg)).rup_aup_mask)); *__lp = __nv; __nv };
    }
}

// source line 5309
unsafe extern "C" fn cam_ife_csid_ver2_program_rdi_path(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut res: *mut cam_isp_resource_node, mut rup_aup_mask: *mut cam_ife_csid_ver2_rup_aup_mask) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dbg_frm_irq_mask: u32 = (0 as u32);
    let mut err_irq_mask: u32 = (0 as u32);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    rc = cam_ife_csid_ver2_init_config_rdi_path(csid_hw, res);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_program_rdi_path\0".as_ptr()) as *const u8), (5330 as i32), ((b"CSID:%u %s path res type:%d res_id:%d %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id, (*(res)).res_state);
 };
        return rc;
    }
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
    if (!(!(path_reg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_program_rdi_path\0".as_ptr()) as *const u8), (5342 as i32), ((b"CSID:%u RDI:%d is not supported on HW\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    if (*(res)).is_rdi_primary_res {
        (*(csid_hw)).crc_error_threshold = { let __a: u32 = (*(path_cfg)).height; let __b: u32 = (((65535 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    if (*(res)).is_rdi_primary_res {
        if (((((cam_csiphy_xm_data).crc_threshold_divisor) >= ((((1 as i32)) as u32)))) && ((((cam_csiphy_xm_data).crc_threshold_divisor) <= ((((65535 as i32)) as u32))))) {
            (*(csid_hw)).crc_error_threshold = { let __a: u32 = (*(path_cfg)).height; let __b: u32 = (cam_csiphy_xm_data).crc_threshold_divisor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_program_rdi_path\0".as_ptr()) as *const u8), (5359 as i32), ((b"CSID:%u override crc error threshold: %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(csid_hw)).crc_error_threshold);
 };
        }
    }
    if (((!(((*(csid_hw)).flags).offline_mode))) && ((!(((((((*((*(csid_reg)).cmn_reg)).capabilities) as u64)) & ((64 as u64)))) != 0)))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_program_rdi_path\0".as_ptr()) as *const u8), (5367 as i32), ((b"CSID:%u Rdi res: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
}
 };
        cam_io_w_mb((((*(path_cfg)).epoch_cfg) << (((*(path_reg)).epoch0_shift_val) as u32)), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).epoch_irq_cfg_addr) as isize) as *mut core::ffi::c_void));
    }
    dbg_frm_irq_mask = ((*(csid_hw)).debug_info).path_mask;
    if (*(res)).is_rdi_primary_res {
        { let __old = dbg_frm_irq_mask; let __nv = (__old | ((*(path_reg)).rup_irq_mask)); dbg_frm_irq_mask = __nv; __nv };
        if (*(path_cfg)).handle_camif_irq {
            { let __old = dbg_frm_irq_mask; let __nv = (__old | ((((((*(path_reg)).sof_irq_mask) | ((*(path_reg)).eof_irq_mask))) | ((*(path_reg)).epoch0_irq_mask)))); dbg_frm_irq_mask = __nv; __nv };
        }
    }
    if ((*(path_cfg)).sec_evt_config).en_secondary_evt {
        if (((((*(path_cfg)).sec_evt_config).evt_type) & ((((1 as i32)) as u32)))) != 0 {
            { let __old = dbg_frm_irq_mask; let __nv = (__old | ((*(path_reg)).sof_irq_mask)); dbg_frm_irq_mask = __nv; __nv };
        }
        if (((((*(path_cfg)).sec_evt_config).evt_type) & ((((2 as i32)) as u32)))) != 0 {
            { let __old = dbg_frm_irq_mask; let __nv = (__old | ((*(path_reg)).epoch0_irq_mask)); dbg_frm_irq_mask = __nv; __nv };
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_program_rdi_path\0".as_ptr()) as *const u8), (5393 as i32), ((b"CSID:%u Enable camif: %d evt irq for res: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*(path_cfg)).sec_evt_config).evt_type, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}
 };
    }
    if ((((((((((*((*(csid_reg)).cmn_reg)).capabilities) as u64)) & ((128 as u64)))) != 0) && (((((*(path_cfg)).is_aeb_en) as i32)) != 0))) && ((((*(res)).res_id) > ((0 as u32))))) {
        { let __old = dbg_frm_irq_mask; let __nv = (__old | ((*(path_reg)).epoch0_irq_mask)); dbg_frm_irq_mask = __nv; __nv };
    }
    (*(res)).res_state = (((4 as i32)) as u32);
    (*(path_cfg)).irq_reg_idx = ((cam_ife_csid_convert_res_to_irq_reg((*(res)).res_id)) as u32);
    if (*(path_cfg)).discard_init_frames {
        rc = cam_ife_csid_ver2_subscribe_sof_for_discard(path_cfg, csid_hw, res, Some(cam_ife_csid_ver2_discard_sof_top_half), Some(cam_ife_csid_ver2_discard_sof_rdi_bottom_half));
        if (rc) != 0 {
            return rc;
        }
    }
    err_irq_mask = (((*(path_reg)).fatal_err_mask) | ((*(path_reg)).non_fatal_err_mask));
    rc = cam_ife_csid_ver2_path_irq_subscribe(csid_hw, res, dbg_frm_irq_mask, err_irq_mask);
    if (rc) != 0 {
        return rc;
    }
    cam_ife_csid_ver2_path_rup_aup(csid_hw, res, rup_aup_mask);
    return rc;
}

// source line 5420
unsafe extern "C" fn cam_ife_csid_ver2_program_ipp_path(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut res: *mut cam_isp_resource_node, mut rup_aup_mask: *mut cam_ife_csid_ver2_rup_aup_mask) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut start_mode_val: u32 = (0 as u32);
    let mut err_irq_mask: u32 = (0 as u32);
    let mut dbg_frm_irq_mask: u32 = (0 as u32);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    rc = cam_ife_csid_ver2_init_config_pxl_path(csid_hw, res);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_program_ipp_path\0".as_ptr()) as *const u8), (5439 as i32), ((b"CSID:%u %s path res type:%d res_id:%d %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id, (*(res)).res_state);
 };
        return rc;
    }
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
    path_reg = (*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
    if (!(!(path_reg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_program_ipp_path\0".as_ptr()) as *const u8), (5450 as i32), ((b"CSID:%u IPP is not supported on HW\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    if (((*(res)).res_id) == ((((5 as i32)) as u32))) {
        (*(csid_hw)).crc_error_threshold = { let __a: u32 = (*(path_cfg)).height; let __b: u32 = (((65535 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    if (((*(res)).res_id) == ((((5 as i32)) as u32))) {
        if (((((cam_csiphy_xm_data).crc_threshold_divisor) >= ((((1 as i32)) as u32)))) && ((((cam_csiphy_xm_data).crc_threshold_divisor) <= ((((65535 as i32)) as u32))))) {
            (*(csid_hw)).crc_error_threshold = { let __a: u32 = (*(path_cfg)).height; let __b: u32 = (cam_csiphy_xm_data).crc_threshold_divisor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_program_ipp_path\0".as_ptr()) as *const u8), (5467 as i32), ((b"CSID:%u override crc error threshold: %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(csid_hw)).crc_error_threshold);
 };
        }
    }
    if (!(((((((*((*(csid_reg)).cmn_reg)).capabilities) as u64)) & ((64 as u64)))) != 0)) {
        cam_io_w_mb((((*(path_cfg)).epoch_cfg) << (((*(path_reg)).epoch0_shift_val) as u32)), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).epoch_irq_cfg_addr) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_program_ipp_path\0".as_ptr()) as *const u8), (5477 as i32), ((b"CSID[%u] epoch_cfg 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(path_cfg)).epoch_cfg);
 };
}
 };
    }
    (*(path_cfg)).irq_reg_idx = ((cam_ife_csid_convert_res_to_irq_reg((*(res)).res_id)) as u32);
    dbg_frm_irq_mask = ((*(csid_hw)).debug_info).path_mask;
    if (((!(((((((*((*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize)))).capabilities) as u64)) & ((128 as u64)))) != 0))) && ((((((*(path_cfg)).sync_mode) == ((0 as u32)))) || ((((*(path_cfg)).sync_mode) == ((((1 as i32)) as u32))))))) {
        { let __old = dbg_frm_irq_mask; let __nv = (__old | ((*(path_reg)).rup_irq_mask)); dbg_frm_irq_mask = __nv; __nv };
        if (*(path_cfg)).handle_camif_irq {
            { let __old = dbg_frm_irq_mask; let __nv = (__old | ((((((*(path_reg)).sof_irq_mask) | ((*(path_reg)).epoch0_irq_mask))) | ((*(path_reg)).eof_irq_mask)))); dbg_frm_irq_mask = __nv; __nv };
        }
    }
    if (((((*(res)).res_id) == ((((5 as i32)) as u32)))) && (((((((*((*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize)))).capabilities) as u64)) & ((128 as u64)))) != 0)) {
        { let __old = dbg_frm_irq_mask; let __nv = (__old | ((*(path_reg)).rup_irq_mask)); dbg_frm_irq_mask = __nv; __nv };
        if (*(path_cfg)).handle_camif_irq {
            { let __old = dbg_frm_irq_mask; let __nv = (__old | ((*(path_reg)).sof_irq_mask)); dbg_frm_irq_mask = __nv; __nv };
        }
    }
    err_irq_mask = (((*(path_reg)).fatal_err_mask) | ((*(path_reg)).non_fatal_err_mask));
    if (*(path_cfg)).discard_init_frames {
        rc = cam_ife_csid_ver2_subscribe_sof_for_discard(path_cfg, csid_hw, res, Some(cam_ife_csid_ver2_discard_sof_top_half), Some(cam_ife_csid_ver2_discard_sof_pix_bottom_half));
        if (rc) != 0 {
            return rc;
        }
    }
    rc = cam_ife_csid_ver2_path_irq_subscribe(csid_hw, res, dbg_frm_irq_mask, err_irq_mask);
    if (rc) != 0 {
        return rc;
    }
    start_mode_val = (((*(path_reg)).start_master_sel_val) << (((*(path_reg)).start_master_sel_shift) as u32));
    if (((*(path_cfg)).sync_mode) == ((((1 as i32)) as u32))) {
        { let __old = start_mode_val; let __nv = (__old | ((((*(path_reg)).start_mode_master) << (((*(path_reg)).start_mode_shift) as u32)))); start_mode_val = __nv; __nv };
    } else {
        if (((*(path_cfg)).sync_mode) == ((((2 as i32)) as u32))) {
            { let __old = start_mode_val; let __nv = (__old | ((((*(path_reg)).start_mode_slave) << (((*(path_reg)).start_mode_shift) as u32)))); start_mode_val = __nv; __nv };
        } else {
            start_mode_val = (0 as u32);
        }
    }
    cam_io_w_mb(start_mode_val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_program_ipp_path\0".as_ptr()) as *const u8), (5531 as i32), ((b"CSID:%u Pix res: %d ctrl val: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, start_mode_val);
 };
}
 };
    if (((((*(path_cfg)).sync_mode) == ((((1 as i32)) as u32)))) || ((((*(path_cfg)).sync_mode) == ((0 as u32))))) {
        cam_ife_csid_ver2_path_rup_aup(csid_hw, res, rup_aup_mask);
    }
    (*(res)).res_state = (((4 as i32)) as u32);
    return rc;
}

// source line 5542
unsafe extern "C" fn cam_ife_csid_ver2_enable_path(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut res: *mut cam_isp_resource_node) -> i32 {
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut val: u32 = 0 as u32;
    let mut ctrl_addr: u32 = 0 as u32;
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        path_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
        val = (0 as u32);
        ctrl_addr = (0 as u32);
        csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
        path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
        soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
        mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
        if (*(path_cfg)).discard_init_frames {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_enable_path\0".as_ptr()) as *const u8), (5562 as i32), ((b"CSID[%u] skip start cmd for res: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
}
 };
            break '__lbl_end;
        }
        path_reg = (*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
        val = (*(path_reg)).resume_frame_boundary;
        ctrl_addr = (*(path_reg)).ctrl_addr;
        match (((*(res)).res_id) as i128) {
            5 | 10 | 11 | 6 => '__kf_sw_1: {
                if (((*(path_cfg)).sync_mode) == ((((2 as i32)) as u32))) {
                    return (0 as i32);
                }
                break '__kf_sw_1;
            },
            0 | 1 | 2 | 3 | 4 => '__kf_sw_1: {
                if ((*(csid_hw)).flags).offline_mode {
                    return (0 as i32);
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                return ((22 as i32)).wrapping_neg();
            },
        }
        if (((((((*(csid_hw)).flags).rdi_lcr_en) as i32)) != 0) && ((!(((*(csid_hw)).top_cfg).dual_en)))) {
            { let __old = val; let __nv = (__old | ((((*(path_reg)).start_mode_global) << (((*(path_reg)).start_mode_shift) as u32)))); val = __nv; __nv };
        } else {
            { let __old = val; let __nv = (__old | (cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset((ctrl_addr) as isize) as *mut core::ffi::c_void)))); val = __nv; __nv };
        }
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset((ctrl_addr) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_enable_path\0".as_ptr()) as *const u8), (5600 as i32), ((b"CSID[%u] start cmd: 0x%x programmed for res: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}
 };
    } // label: end
    (*(res)).res_state = (((4 as i32)) as u32);
    return (0 as i32);
    0 as i32
}

// source line 5607
unsafe extern "C" fn cam_ife_csid_ver2_program_ppp_path(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut res: *mut cam_isp_resource_node, mut rup_aup_mask: *mut cam_ife_csid_ver2_rup_aup_mask) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut val: u32 = (0 as u32);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut irq_mask: u32 = (0 as u32);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
    path_reg = (*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
    if (!(!(path_reg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_program_ppp_path\0".as_ptr()) as *const u8), (5628 as i32), ((b"CSID:%u PPP is not supported on HW\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    if (((((((*(csid_hw)).flags).rdi_lcr_en) as i32)) != 0) && (((((*(path_reg)).crop_drop_enable) as i32)) != 0)) {
        (*(path_cfg)).drop_enable = ((1 as i32)) != 0;
        (*(path_cfg)).crop_enable = ((1 as i32)) != 0;
    }
    rc = cam_ife_csid_ver2_init_config_pxl_path(csid_hw, res);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_program_ppp_path\0".as_ptr()) as *const u8), (5648 as i32), ((b"CSID:%u %s path res type:%d res_id:%d %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id, (*(res)).res_state);
 };
        return rc;
    }
    (*(path_cfg)).irq_reg_idx = ((cam_ife_csid_convert_res_to_irq_reg((*(res)).res_id)) as u32);
    if (((*(path_cfg)).sync_mode) == ((0 as u32))) {
        val = (0 as u32);
    } else {
        val = (((*(path_reg)).start_mode_slave) << (((*(path_reg)).start_mode_shift) as u32));
        if (((*(csid_hw)).sync_mode) == ((((1 as i32)) as u32))) {
            { let __old = val; let __nv = (__old | ((((*(path_reg)).start_master_sel_val) << (((*(path_reg)).start_master_sel_shift) as u32)))); val = __nv; __nv };
        }
    }
    cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_program_ppp_path\0".as_ptr()) as *const u8), (5674 as i32), ((b"CSID:%u Pix res: %d ctrl val: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, val);
 };
}
 };
    if (((((*(path_cfg)).sync_mode) == ((((1 as i32)) as u32)))) || ((((*(path_cfg)).sync_mode) == ((0 as u32))))) {
        cam_ife_csid_ver2_path_rup_aup(csid_hw, res, rup_aup_mask);
    }
    val = ((*(csid_hw)).debug_info).path_mask;
    if (*(path_cfg)).discard_init_frames {
        rc = cam_ife_csid_ver2_subscribe_sof_for_discard(path_cfg, csid_hw, res, Some(cam_ife_csid_ver2_discard_sof_top_half), Some(cam_ife_csid_ver2_discard_sof_pix_bottom_half));
        if (rc) != 0 {
            return rc;
        }
    }
    irq_mask = (((*(path_reg)).fatal_err_mask) | ((*(path_reg)).non_fatal_err_mask));
    rc = cam_ife_csid_ver2_path_irq_subscribe(csid_hw, res, val, irq_mask);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 5699
unsafe extern "C" fn cam_ife_csid_ver2_rx_capture_config(mut csid_hw: *mut cam_ife_csid_ver2_hw) -> i32 {
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut rx_cfg: *mut cam_ife_csid_ver2_rx_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_rx_cfg);
    let mut vc: u32 = 0 as u32;
    let mut dt: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut val: u32 = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset((i) as isize))).cid_cnt) != 0 {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == ((((4 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_rx_capture_config\0".as_ptr()) as *const u8), (5714 as i32), ((b"CSID[%u] no valid cid\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return (0 as i32);
    }
    rx_cfg = (((&raw mut (*(csid_hw)).rx_cfg)) as *mut cam_ife_csid_ver2_rx_cfg);
    if ((*(csid_hw)).debug_info).rx_capture_debug_set {
        vc = ((*(csid_hw)).debug_info).rx_capture_vc;
        dt = ((*(csid_hw)).debug_info).rx_capture_dt;
    } else {
        vc = ((*((((&raw mut ((*((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset((i) as isize))).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).vc;
        dt = ((*((((&raw mut ((*((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset((i) as isize))).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).dt;
    }
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    if (((((((*(csid_hw)).debug_info).debug_val) as u64)) & ((16 as u64)))) != 0 {
        val = (((((((1 as i32)) << (((*((*(csid_reg)).csi2_reg)).capture_short_pkt_en_shift) as u32))) as u32)) | (((vc) << (((*((*(csid_reg)).csi2_reg)).capture_short_pkt_vc_shift) as u32))));
    }
    { let __old = val; let __nv = (__old | ((((((((((1 as i32)) << (((*((*(csid_reg)).csi2_reg)).capture_long_pkt_en_shift) as u32))) as u32)) | (((dt) << (((*((*(csid_reg)).csi2_reg)).capture_long_pkt_dt_shift) as u32))))) | (((vc) << (((*((*(csid_reg)).csi2_reg)).capture_long_pkt_vc_shift) as u32)))))); val = __nv; __nv };
    if (((*(rx_cfg)).lane_type) == ((((1 as i32)) as u32))) {
        { let __old = val; let __nv = (__old | ((((((((((1 as i32)) << (((*((*(csid_reg)).csi2_reg)).capture_cphy_pkt_en_shift) as u32))) as u32)) | (((dt) << (((*((*(csid_reg)).csi2_reg)).capture_cphy_pkt_dt_shift) as u32))))) | (((vc) << (((*((*(csid_reg)).csi2_reg)).capture_cphy_pkt_vc_shift) as u32)))))); val = __nv; __nv };
    }
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).csi2_reg)).capture_ctrl_addr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_rx_capture_config\0".as_ptr()) as *const u8), (5749 as i32), ((b"CSID[%u] rx capture_ctrl: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val);
 };
}
 };
    return (0 as i32);
}

// source line 5754
unsafe extern "C" fn cam_ife_csid_ver2_top2_irq_subscribe(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut irq_mask: u32, mut err_irq_mask: u32) -> i32 {
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut top_top2_irq_mask: u32 = 0 as u32;
    let mut top_info_irq_mask: u32 = 0 as u32;
    let mut top_err_irq_mask: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_unsub_top: {
        '__lbl_unreg_top2: {
            '__lbl_unsub_top2_err: {
                csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
                top_top2_irq_mask = irq_mask;
                top_info_irq_mask = (0 as u32);
                top_err_irq_mask = (0 as u32);
                (*(csid_hw)).top_top2_irq_handle = cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (0 as u32), (((&raw mut (top_top2_irq_mask))) as *mut u32), ((csid_hw) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_handle_top2_irq), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_bh_api), (0 as u32));
                if (((*(csid_hw)).top_top2_irq_handle) < ((1 as i32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_top2_irq_subscribe\0".as_ptr()) as *const u8), (5772 as i32), ((b"CSID[%d] Top2 Subscribe Top Irq fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    return rc;
                }
                rc = cam_irq_controller_register_dependent((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)), (((&raw mut (top_top2_irq_mask))) as *mut u32));
                if (rc) != 0 {
                    break '__lbl_unsub_top;
                }
                top_err_irq_mask = (*((((&raw const (*((*(csid_reg)).cmn_reg)).top_err_irq_mask)) as *const u32)).wrapping_offset(((1 as i32)) as isize));
                (*((((&raw mut (*(csid_hw)).top_err_irq_handle)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)), (0 as u32), (((&raw mut (top_err_irq_mask))) as *mut u32), ((csid_hw) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_top2_err_top_half), Some(cam_ife_csid_ver2_top2_err_irq_bottom_half), (*(csid_hw)).tasklet, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
                if (((*((((&raw mut (*(csid_hw)).top_err_irq_handle)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) < ((1 as i32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_top2_irq_subscribe\0".as_ptr()) as *const u8), (5801 as i32), ((b"CSID[%d] top2 err irq register fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_unreg_top2;
                }
                if ((*((((&raw mut ((*(csid_hw)).debug_info).top_mask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) != 0 {
                    top_info_irq_mask = (*((((&raw mut ((*(csid_hw)).debug_info).top_mask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                    (*((((&raw mut (*(csid_hw)).top_info_irq_handle)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)), (((1 as i32)) as u32), (((&raw mut (top_info_irq_mask))) as *mut u32), ((csid_hw) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_top2_info_irq_top_half), Some(cam_ife_csid_ver2_top2_info_irq_bottom_half), (*(csid_hw)).tasklet, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
                    if (((*((((&raw mut (*(csid_hw)).top_info_irq_handle)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) < ((1 as i32))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_top2_irq_subscribe\0".as_ptr()) as *const u8), (5823 as i32), ((b"CSID[%d] Subscribe Top2 Info Irq fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_unsub_top2_err;
                    }
                }
                return (0 as i32);
            } // label: unsub_top2_err
            if ((*((((&raw mut (*(csid_hw)).top_err_irq_handle)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) != 0 {
                cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)), (((*((((&raw mut (*(csid_hw)).top_err_irq_handle)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as u32));
            }
            (*((((&raw mut (*(csid_hw)).top_err_irq_handle)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (0 as i32);
        } // label: unreg_top2
        cam_irq_controller_unregister_dependent((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)));
    } // label: unsub_top
    cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (((*(csid_hw)).top_top2_irq_handle) as u32));
    (*(csid_hw)).top_top2_irq_handle = (0 as i32);
    return rc;
    0 as i32
}

// source line 5848
unsafe extern "C" fn cam_ife_csid_ver2_csi2_rx2_irq_subscribe(mut csid_hw: *mut cam_ife_csid_ver2_hw) -> i32 {
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut irq_mask: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut rx_rx2_irq_mask: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_unsub_rx2: {
        '__lbl_unreg_rx2: {
            '__lbl_unsub_rx2_info: {
                csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
                val = (0 as u32);
                rx_rx2_irq_mask = (*((*(csid_reg)).csi2_reg)).rx_rx2_irq_mask;
                rc = (0 as i32);
                ((*(csid_hw)).rx_cfg).rx2_irq_handle = ((cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (0 as u32), (((&raw mut (rx_rx2_irq_mask))) as *mut u32), ((csid_hw) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_handle_rx2_irq), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_bh_api), (0 as u32))) as u32);
                if ((((*(csid_hw)).rx_cfg).rx2_irq_handle) < ((((1 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_csi2_rx2_irq_subscribe\0".as_ptr()) as *const u8), (5871 as i32), ((b"CSID[%d] RX2 err irq register fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    return rc;
                }
                rc = cam_irq_controller_register_dependent((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)), (((&raw mut (rx_rx2_irq_mask))) as *mut u32));
                if (rc) != 0 {
                    break '__lbl_unsub_rx2;
                }
                irq_mask = (*((((&raw mut ((*(csid_hw)).debug_info).rx_mask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                if (irq_mask) != 0 {
                    (*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)), (((4 as i32)) as u32), (((&raw mut (irq_mask))) as *mut u32), ((csid_hw) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_rx2_top_half), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_bh_api), (0 as u32))) as u32);
                    if (((*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) < ((((1 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_csi2_rx2_irq_subscribe\0".as_ptr()) as *const u8), (5901 as i32), ((b"CSID[%d] RX debug irq register fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_unreg_rx2;
                    }
                }
                val = (((((*((((&raw const (*((*(csid_reg)).csi2_reg)).fatal_err_mask)) as *const u32)).wrapping_offset(((1 as i32)) as isize))) | ((*((((&raw const (*((*(csid_reg)).csi2_reg)).part_fatal_err_mask)) as *const u32)).wrapping_offset(((1 as i32)) as isize))))) | ((*((((&raw const (*((*(csid_reg)).csi2_reg)).non_fatal_err_mask)) as *const u32)).wrapping_offset(((1 as i32)) as isize))));
                (*((((&raw mut ((*(csid_hw)).rx_cfg).err_irq_handle)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)), (0 as u32), (((&raw mut (val))) as *mut u32), ((csid_hw) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_rx2_err_top_half), Some(cam_ife_csid_ver2_rx2_err_bottom_half), (*(csid_hw)).tasklet, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32))) as u32);
                if (((*((((&raw mut ((*(csid_hw)).rx_cfg).err_irq_handle)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) < ((((1 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_csi2_rx2_irq_subscribe\0".as_ptr()) as *const u8), (5926 as i32), ((b"CSID[%d] RX2 err irq register fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_unsub_rx2_info;
                }
                return (0 as i32);
            } // label: unsub_rx2_info
            if ((*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) != 0 {
                cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
            }
            (*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
        } // label: unreg_rx2
        cam_irq_controller_unregister_dependent((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)));
    } // label: unsub_rx2
    cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), ((*(csid_hw)).rx_cfg).rx2_irq_handle);
    ((*(csid_hw)).rx_cfg).rx2_irq_handle = (0 as u32);
    return rc;
    0 as i32
}

// source line 5951
unsafe extern "C" fn cam_ife_csid_ver2_csi2_irq_subscribe(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut irq_mask: u32, mut err_irq_mask: u32) -> i32 {
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut num_register: u32 = 0 as u32;
    let mut top_irq_mask: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut top_index: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        '__lbl_unsub_top: {
            '__lbl_unreg_rx: {
                '__lbl_unsub_rx: {
                    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
                    num_register = (0 as u32);
                    top_irq_mask = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                    top_index = ((1 as i32)).wrapping_neg();
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(csid_reg)).num_top_regs))) { break '__kf_loop_1; }
                            if ((*((((&raw const (*((*(csid_reg)).csi2_reg)).top_irq_mask)) as *const u32)).wrapping_offset((i) as isize))) != 0 {
                                top_index = i;
                                break '__kf_loop_1;
                            }
                        }
                    }
                    if ((top_index) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_csi2_irq_subscribe\0".as_ptr()) as *const u8), (5969 as i32), ((b"CSID[%d] RX Subscribe Top Irq fail due to invalid mask\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        return rc;
                    }
                    num_register = ((*((*(csid_reg)).top_irq_reg_info).wrapping_offset((top_index) as isize))).num_registers;
                    top_irq_mask = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof((((4u64)).wrapping_mul(((num_register) as u64))));
    {
    }
} else {
    _res = vmalloc_noprof((((4u64)).wrapping_mul(((num_register) as u64))));
}
_res } }) as *mut u32);
                    if (!(!(top_irq_mask).is_null())) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_csi2_irq_subscribe\0".as_ptr()) as *const u8), (5977 as i32), ((b"csid top_irq_mask allocation failed\0".as_ptr()) as *const u8));
 };
                        return ((12 as i32)).wrapping_neg();
                    }
                    (*(top_irq_mask).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw const (*((*(csid_reg)).csi2_reg)).top_irq_mask)) as *const u32)).wrapping_offset((top_index) as isize));
                    ((*(csid_hw)).rx_cfg).top_irq_handle = ((cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((top_index) as isize)), (0 as u32), top_irq_mask, ((csid_hw) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_handle_rx_irq), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_bh_api), (0 as u32))) as u32);
                    if ((((*(csid_hw)).rx_cfg).top_irq_handle) < ((((1 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_csi2_irq_subscribe\0".as_ptr()) as *const u8), (5993 as i32), ((b"CSID[%u] RX Subscribe Top Irq fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    rc = cam_irq_controller_register_dependent((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((top_index) as isize)), (*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), top_irq_mask);
                    if (rc) != 0 {
                        break '__lbl_unsub_top;
                    }
                    if (irq_mask) != 0 {
                        (*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (((4 as i32)) as u32), (((&raw mut (irq_mask))) as *mut u32), ((csid_hw) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_rx_top_half), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_bh_api), (0 as u32))) as u32);
                        if (((*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) < ((((1 as i32)) as u32))) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_csi2_irq_subscribe\0".as_ptr()) as *const u8), (6021 as i32), ((b"CSID[%d] RX debug irq register fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_unreg_rx;
                        }
                    }
                    (*((((&raw mut ((*(csid_hw)).rx_cfg).err_irq_handle)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (0 as u32), (((&raw mut (err_irq_mask))) as *mut u32), ((csid_hw) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_rx_err_top_half), Some(cam_ife_csid_ver2_rx_err_bottom_half), (*(csid_hw)).tasklet, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32))) as u32);
                    if (((*((((&raw mut ((*(csid_hw)).rx_cfg).err_irq_handle)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) < ((((1 as i32)) as u32))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_csi2_irq_subscribe\0".as_ptr()) as *const u8), (6042 as i32), ((b"CSID[%d] RX err irq register fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_unsub_rx;
                    }
                    if (((*(csid_reg)).num_rx_regs) > ((((1 as i32)) as u32))) {
                        rc = cam_ife_csid_ver2_csi2_rx2_irq_subscribe(csid_hw);
                        if ((rc) < ((0 as i32))) {
                            break '__lbl_unsub_rx;
                        }
                    }
                    vfree(((top_irq_mask) as *const core::ffi::c_void));
                    return (0 as i32);
                } // label: unsub_rx
                if ((*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
                    cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                }
                (*((((&raw mut ((*(csid_hw)).rx_cfg).irq_handle)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
            } // label: unreg_rx
            cam_irq_controller_unregister_dependent((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((top_index) as isize)), (*((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)));
        } // label: unsub_top
        cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((top_index) as isize)), ((*(csid_hw)).rx_cfg).top_irq_handle);
        ((*(csid_hw)).rx_cfg).top_irq_handle = (0 as u32);
    } // label: err
    vfree(((top_irq_mask) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 6073
unsafe extern "C" fn cam_ife_csid_ver2_enable_csi2(mut csid_hw: *mut cam_ife_csid_ver2_hw) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut csi2_reg: *const cam_ife_csid_ver2_csi2_rx_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_csi2_rx_reg_info);
    let mut val: u32 = (0 as u32);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rx_cfg: *mut cam_ife_csid_ver2_rx_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_rx_cfg);
    let mut vc_full_width: i32 = 0 as i32;
    if ((*(csid_hw)).flags).rx_enabled {
        return (0 as i32);
    }
    if ((*(csid_hw)).flags).offline_mode {
        return (0 as i32);
    }
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
    csi2_reg = (*(csid_reg)).csi2_reg;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    rx_cfg = (((&raw mut (*(csid_hw)).rx_cfg)) as *mut cam_ife_csid_ver2_rx_cfg);
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    { let __old = val; let __nv = (__old | ((((((((*(rx_cfg)).lane_cfg) << (((*(csi2_reg)).lane_cfg_shift) as u32))) | ((((((*(rx_cfg)).lane_num).wrapping_sub((((1 as i32)) as u32)))) << (((*(csi2_reg)).lane_num_shift) as u32))))) | ((((*(rx_cfg)).lane_type) << (((*(csi2_reg)).phy_type_shift) as u32)))))); val = __nv; __nv };
    if ((*(rx_cfg)).tpg_mux_sel) != 0 {
        { let __old = val; let __nv = (__old | ((((((*(rx_cfg)).tpg_num_sel) << (((*(csi2_reg)).tpg_num_sel_shift) as u32))) | ((((*(rx_cfg)).tpg_mux_sel) << (((*(csi2_reg)).tpg_mux_en_shift) as u32)))))); val = __nv; __nv };
    } else {
        { let __old = val; let __nv = (__old | ((((*(rx_cfg)).phy_sel) << (((*(csi2_reg)).phy_num_shift) as u32)))); val = __nv; __nv };
    }
    cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_enable_csi2\0".as_ptr()) as *const u8), (6112 as i32), ((b"CSID[%u] rx_cfg0: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val);
 };
}
 };
    val = (((((1 as i32)) << (((*(csi2_reg)).misr_enable_shift_val) as u32))) as u32);
    { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(csi2_reg)).ecc_correction_shift_en) as u32))) as u32))); val = __nv; __nv };
    { let __old = val; let __nv = (__old | ((((*(rx_cfg)).epd_supported) << (((*(csi2_reg)).epd_mode_shift_en) as u32)))); val = __nv; __nv };
    if (*(rx_cfg)).dynamic_sensor_switch_en {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(csi2_reg)).dyn_sensor_switch_shift_en) as u32))) as u32))); val = __nv; __nv };
        if (*(csi2_reg)).rup_aup_latch_supported {
            { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(csi2_reg)).rup_aup_latch_shift) as u32))) as u32))); val = __nv; __nv };
        }
    }
    vc_full_width = cam_ife_csid_is_vc_full_width((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data));
    if ((vc_full_width) == ((1 as i32))) {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(csi2_reg)).vc_mode_shift_val) as u32))) as u32))); val = __nv; __nv };
    } else {
        if ((vc_full_width) < ((0 as i32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_enable_csi2\0".as_ptr()) as *const u8), (6130 as i32), ((b"CSID[%u] Error VC DT\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).cfg1_addr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_enable_csi2\0".as_ptr()) as *const u8), (6136 as i32), ((b"CSID[%u] rx_cfg1: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val);
 };
}
 };
    val = (((((*((((&raw const (*(csi2_reg)).fatal_err_mask)) as *const u32)).wrapping_offset(((0 as i32)) as isize))) | ((*((((&raw const (*(csi2_reg)).part_fatal_err_mask)) as *const u32)).wrapping_offset(((0 as i32)) as isize))))) | ((*((((&raw const (*(csi2_reg)).non_fatal_err_mask)) as *const u32)).wrapping_offset(((0 as i32)) as isize))));
    if (((((*(csid_hw)).rx_cfg).epd_supported) != 0) && (((((*(csid_hw)).rx_cfg).lane_type) == ((0 as u32))))) {
        { let __old = val; let __nv = (__old & ((((!((((1 as u64)) << (((((*((((&raw const (*((*(csid_reg)).rx_debug_mask)).bit_pos)) as *const u8)).wrapping_offset(((11 as i32)) as isize))) as i32)) as u32))))) as u32))); val = __nv; __nv };
    }
    rc = cam_ife_csid_ver2_csi2_irq_subscribe(csid_hw, (*((((&raw mut ((*(csid_hw)).debug_info).rx_mask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), val);
    if (rc) != 0 {
        return rc;
    }
    ((*(csid_hw)).flags).rx_enabled = ((1 as i32)) != 0;
    cam_ife_csid_ver2_rx_capture_config(csid_hw);
    return rc;
}

// source line 6158
unsafe extern "C" fn cam_ife_csid_ver2_program_top(mut csid_hw: *mut cam_ife_csid_ver2_hw) -> i32 {
    let mut top_reg: *const cam_ife_csid_ver2_top_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_top_reg_info);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut val: u32 = 0 as u32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut input_core_sel: i32 = 0 as i32;
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    if (!(((*(csid_reg)).need_top_cfg) != 0)) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_program_top\0".as_ptr()) as *const u8), (6172 as i32), ((b"CSID %d top not supported\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
        return (0 as i32);
    }
    top_reg = (*(csid_reg)).top_reg;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    input_core_sel = (*((((((((&raw mut (*(csid_reg)).input_core_sel)) as *mut [i32; 8])).wrapping_offset(((*((*(csid_hw)).hw_intf)).hw_idx) as isize))) as *const i32)).wrapping_offset((((*(csid_hw)).top_cfg).input_core_type) as isize));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_program_top\0".as_ptr()) as *const u8), (6184 as i32), ((b"CSID[%u] input_core_sel %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, input_core_sel);
 };
}
 };
    if ((input_core_sel) == (((1 as i32)).wrapping_neg())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_program_top\0".as_ptr()) as *const u8), (6189 as i32), ((b"CSID[%u] invalid top input_core_type %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*(csid_hw)).top_cfg).input_core_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    val = ((((input_core_sel) as u32)) << (((*(top_reg)).input_core_type_shift_val) as u32));
    if (((((((*(csid_hw)).top_cfg).offline_sfe_en) as i32)) != 0) || (((((((*(top_reg)).sfe_pipeline_bypassed) as i32)) != 0) && ((((((*(csid_hw)).top_cfg).sfe_fs) as i32)) != 0)))) {
        { let __old = val; let __nv = (__old | ((((((1 as u64)) << (((*(top_reg)).sfe_offline_en_shift_val) as u32))) as u32))); val = __nv; __nv };
    }
    { let __old = val; let __nv = (__old | (((((((((*(csid_hw)).top_cfg).out_ife_en) as i32)) << (((*(top_reg)).out_ife_en_shift_val) as u32))) as u32))); val = __nv; __nv };
    { let __old = val; let __nv = (__old | (((*(csid_hw)).top_cfg).rdi_lcr)); val = __nv; __nv };
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*(top_reg)).io_path_cfg0_addr)) as *const u32)).wrapping_offset(((*((*(csid_hw)).hw_intf)).hw_idx) as isize))) as isize) as *mut core::ffi::c_void));
    if (((*(csid_hw)).sync_mode) == ((0 as u32))) {
        return (0 as i32);
    }
    val = ((((*(csid_hw)).top_cfg).dual_sync_core_sel) << (((*(top_reg)).dual_sync_sel_shift_val) as u32));
    { let __old = val; let __nv = (__old | (((((((((*(csid_hw)).top_cfg).dual_en) as i32)) << (((*(top_reg)).dual_en_shift_val) as u32))) as u32))); val = __nv; __nv };
    { let __old = val; let __nv = (__old | (((((*(csid_hw)).top_cfg).master_slave_sel) << (((*(top_reg)).master_slave_sel_shift_val) as u32)))); val = __nv; __nv };
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*(top_reg)).dual_csid_cfg0_addr)) as *const u32)).wrapping_offset(((*((*(csid_hw)).hw_intf)).hw_idx) as isize))) as isize) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 6227
unsafe extern "C" fn cam_ife_csid_ver2_set_cesta_clk_rate(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut force_channel_switch: bool, mut identifier: *const u8) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    let mut channel_switch: bool = force_channel_switch;
    let mut lowest_clk_lvl: u32 = (*(soc_info)).lowest_clk_level;
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_set_cesta_clk_rate\0".as_ptr()) as *const u8), (6236 as i32), ((b"CSID:%d clk_rate=%llu, channel_switch=%d, identifier=%s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(csid_hw)).clk_rate, ((channel_switch) as i32), identifier);
 };
}
 };
    if ((*(csid_hw)).clk_rate) != 0 {
        rc = cam_soc_util_set_src_clk_rate(soc_info, (((*((*(csid_hw)).hw_intf)).hw_idx) as i32), (*(csid_hw)).clk_rate, (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((lowest_clk_lvl) as isize))) as *mut i32)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize))) as u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_set_cesta_clk_rate\0".as_ptr()) as *const u8), (6247 as i32), ((b"Failed in setting cesta clk rates[high low]:[%ld %ld] client_idx:%d rc:%d\0".as_ptr()) as *const u8), (*(csid_hw)).clk_rate, (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((lowest_clk_lvl) as isize))) as *mut i32)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize)), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
            return rc;
        }
        channel_switch = ((1 as i32)) != 0;
    }
    if channel_switch {
        rc = cam_soc_util_cesta_channel_switch((*((*(csid_hw)).hw_intf)).hw_idx, identifier);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_ife_csid_ver2_set_cesta_clk_rate\0".as_ptr()) as *const u8), (6258 as i32), ((b"Failed to apply power states for cesta client:%d rc:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
            return rc;
        }
    }
    return rc;
}

// source line 6266
unsafe extern "C" fn cam_ife_csid_ver2_enable_core(mut csid_hw: *mut cam_ife_csid_ver2_hw) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut clk_lvl: u32 = 0 as u32;
    let mut soc_private: *mut cam_csid_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_soc_private);
    let mut irq_mask: u32 = 0 as u32;
    '__lbl_err: {
        '__lbl_disable_res: {
            rc = (0 as i32);
            irq_mask = (0 as u32);
            csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
            soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
            soc_private = (((*(soc_info)).soc_private) as *mut cam_csid_soc_private);
            if (((*((*(csid_hw)).hw_info)).open_count) == ((!((0 as u32))))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_enable_core\0".as_ptr()) as *const u8), (6282 as i32), ((b"CSID:%u Open count reached max\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                return ((22 as i32)).wrapping_neg();
            }
            { let __lp = ((&raw mut (*((*(csid_hw)).hw_info)).open_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((*((*(csid_hw)).hw_info)).open_count) > ((((1 as i32)) as u32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_enable_core\0".as_ptr()) as *const u8), (6291 as i32), ((b"CSID[%u] hw has already been enabled\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
                return rc;
            }
            rc = cam_soc_util_get_clk_level(soc_info, (((*(csid_hw)).clk_rate) as i64), (*(soc_info)).src_clk_idx, (((((&raw mut (clk_lvl))) as *mut u32)) as *mut i32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_enable_core\0".as_ptr()) as *const u8), (6300 as i32), ((b"CSID[%u] get clk level fail rate %u\0".as_ptr()) as *const u8), (*(csid_hw)).clk_rate);
 };
            }
            if (*(soc_private)).is_ife_csid_lite {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_enable_core\0".as_ptr()) as *const u8), (6307 as i32), ((b"CSID[%u] clk lvl %u received clk_rate %u applied clk_rate :%lu\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, clk_lvl, (*(csid_hw)).clk_rate, ((*(soc_info)).applied_src_clk_rates).sw_client);
 };
}
 };
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_enable_core\0".as_ptr()) as *const u8), (6314 as i32), ((b"CSID[%d] clk lvl %u received clk_rate %u applied clk_rate sw_client:%lu hw_client:[%lu %lu]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, clk_lvl, (*(csid_hw)).clk_rate, ((*(soc_info)).applied_src_clk_rates).sw_client, ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((*((*(csid_hw)).hw_intf)).hw_idx) as isize))).high, ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((*((*(csid_hw)).hw_intf)).hw_idx) as isize))).low);
 };
}
 };
            }
            rc = cam_ife_csid_enable_soc_resources(soc_info, clk_lvl);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_enable_core\0".as_ptr()) as *const u8), (6318 as i32), ((b"CSID[%d] Enable soc failed\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                break '__lbl_err;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_enable_core\0".as_ptr()) as *const u8), (6323 as i32), ((b"csid %d is_clk_drv_en %d is_drv_config_en %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((*(soc_info)).is_clk_drv_en) as i32), (((*(csid_hw)).is_drv_config_en) as i32));
 };
}
 };
            if ((((((*(soc_info)).is_clk_drv_en) as i32)) != 0) && (((((*(csid_hw)).is_drv_config_en) as i32)) != 0)) {
                rc = cam_ife_csid_ver2_set_cesta_clk_rate(csid_hw, ((0 as i32)) != 0, ((b"csid_init\0".as_ptr()) as *const u8));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_enable_core\0".as_ptr()) as *const u8), (6334 as i32), ((b"Failed in setting cesta clk rates, client_idx:%d rc:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
                    return rc;
                }
            }
            irq_mask = (*((((&raw const (*((*(csid_reg)).cmn_reg)).top_reset_irq_mask)) as *const u32)).wrapping_offset(((0 as i32)) as isize));
            (*(csid_hw)).reset_irq_handle = cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (0 as u32), (((&raw mut (irq_mask))) as *mut u32), ((csid_hw) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_reset_irq_top_half), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_bh_api), (0 as u32));
            if (((*(csid_hw)).reset_irq_handle) < ((1 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_enable_core\0".as_ptr()) as *const u8), (6354 as i32), ((b"CSID[%u] reset irq subscribe fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                break '__lbl_disable_res;
            }
            reinit_completion((((&raw mut (*((*(csid_hw)).hw_info)).hw_complete)) as *mut completion));
            cam_ife_csid_ver2_program_top(csid_hw);
            (*((*(csid_hw)).hw_info)).hw_state = (((1 as i32)) as u32);
            return rc;
        } // label: disable_res
        cam_ife_csid_disable_soc_resources(soc_info);
    } // label: err
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_enable_core\0".as_ptr()) as *const u8), (6369 as i32), ((b"CSID[%u] init hw fail rc %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
    { let __lp = ((&raw mut (*((*(csid_hw)).hw_info)).open_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    return rc;
    0 as i32
}

// source line 6374
unsafe extern "C" fn cam_ife_csid_ver2_enable_hw(mut csid_hw: *mut cam_ife_csid_ver2_hw) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut val: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut num_register: u32 = 0 as u32;
    let mut top_err_irq_mask: u32 = 0 as u32;
    let mut buf_done_irq_mask: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut top_info_irq_mask: u32 = 0 as u32;
    let mut value: u32 = 0 as u32;
    let mut index: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_buf_done_mask: {
        '__lbl_unsubscribe_buf_done: {
            '__lbl_unsubscribe_top_err: {
                csid_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
                path_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
                num_register = (0 as u32);
                top_err_irq_mask = (0 as u32);
                buf_done_irq_mask = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                top_info_irq_mask = (0 as u32);
                value = (0 as u32);
                index = (0 as u32);
                if ((*(csid_hw)).flags).device_enabled {
                    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_enable_hw\0".as_ptr()) as *const u8), (6392 as i32), ((b"CSID[%u] hw has already been enabled\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
                    return (0 as i32);
                }
                csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
                soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
                mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(csid_reg)).num_top_regs))) { break '__kf_loop_1; }
                        cam_io_w_mb((((1 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*((*(csid_reg)).cmn_reg)).top_irq_clear_addr)) as *const u32)).wrapping_offset((i) as isize))) as isize) as *mut core::ffi::c_void));
                    }
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(csid_reg)).num_rx_regs))) { break '__kf_loop_2; }
                        cam_io_w_mb((*((*(csid_reg)).csi2_reg)).irq_mask_all, (((mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*((*(csid_reg)).csi2_reg)).irq_clear_addr)) as *const u32)).wrapping_offset((i) as isize))) as isize) as *mut core::ffi::c_void));
                    }
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*((*(csid_reg)).cmn_reg)).num_pix))) { break '__kf_loop_3; }
                        match ((i) as i128) {
                            0 => '__kf_sw_4: {
                                path_reg = (*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((5 as i32)) as isize));
                                break '__kf_sw_4;
                            },
                            1 => '__kf_sw_4: {
                                path_reg = (*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((10 as i32)) as isize));
                                break '__kf_sw_4;
                            },
                            2 => '__kf_sw_4: {
                                path_reg = (*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((11 as i32)) as isize));
                                break '__kf_sw_4;
                            },
                            _ => '__kf_sw_4: {
                                path_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
                                break '__kf_sw_4;
                            },
                        }
                        if (!(!(path_reg).is_null())) {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_enable_hw\0".as_ptr()) as *const u8), (6426 as i32), ((b"Unsupported num_pix:%d\0".as_ptr()) as *const u8), i);
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        cam_io_w_mb((*((*(csid_reg)).cmn_reg)).ipp_irq_mask_all, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_clear_addr) as isize) as *mut core::ffi::c_void));
                    }
                }
                if (((*(csid_reg)).num_rx_regs) > ((((1 as i32)) as u32))) {
                    cam_io_w_mb((((1 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*((*(csid_reg)).cmn_reg)).top_irq_clear_addr)) as *const u32)).wrapping_offset(((1 as i32)) as isize))) as isize) as *mut core::ffi::c_void));
                    cam_io_w_mb((*((*(csid_reg)).csi2_reg)).irq_mask_all, (((mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*((*(csid_reg)).csi2_reg)).irq_clear_addr)) as *const u32)).wrapping_offset(((1 as i32)) as isize))) as isize) as *mut core::ffi::c_void));
                }
                path_reg = (*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((6 as i32)) as isize));
                if ((*((*(csid_reg)).cmn_reg)).num_ppp) != 0 {
                    cam_io_w_mb((*((*(csid_reg)).cmn_reg)).ppp_irq_mask_all, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_clear_addr) as isize) as *mut core::ffi::c_void));
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*((*(csid_reg)).cmn_reg)).num_rdis))) { break '__kf_loop_5; }
                        path_reg = (*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((((0 as i32)).wrapping_add(i))) as isize));
                        cam_io_w_mb((*((*(csid_reg)).cmn_reg)).rdi_irq_mask_all, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_clear_addr) as isize) as *mut core::ffi::c_void));
                    }
                }
                cam_io_w_mb((((1 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).irq_cmd_addr) as isize) as *mut core::ffi::c_void));
                val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).hw_version_addr) as isize) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_enable_hw\0".as_ptr()) as *const u8), (6465 as i32), ((b"Set CSID:%u force set enabled: %d domain id value: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((((*(csid_hw)).debug_info).set_domain_id_enabled) as i32), ((*(csid_hw)).debug_info).domain_id_value);
 };
}
 };
                if ((*(csid_hw)).debug_info).set_domain_id_enabled {
                    value = (((134744072 as i32)) as u32);
                    if (((*(csid_hw)).debug_info).domain_id_value) != 0 {
                        value = ((*(csid_hw)).debug_info).domain_id_value;
                    }
                    rc = cam_common_util_get_string_index((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8), (*(soc_info)).num_mem_block, ((b"csid_sec\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
                    if ((((rc) == ((0 as i32)))) && (((index) < ((((3 as i32)) as u32))))) {
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_enable_hw\0".as_ptr()) as *const u8), (6478 as i32), ((b"regbase found for CSID SEC, rc: %d, index: %d\0".as_ptr()) as *const u8), rc, index);
 };
}
 };
                        cam_io_w_mb(value, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((index) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).path_domain_id_cfg0) as isize) as *mut core::ffi::c_void));
                        cam_io_w_mb(value, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((index) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).path_domain_id_cfg1) as isize) as *mut core::ffi::c_void));
                        if ((*((*(csid_reg)).cmn_reg)).path_domain_id_cfg2) != 0 {
                            cam_io_w_mb(value, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((index) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).path_domain_id_cfg2) as isize) as *mut core::ffi::c_void));
                        }
                        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_enable_hw\0".as_ptr()) as *const u8), (6494 as i32), ((b"Set CSID:%u domain id value: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, value);
 };
}
 };
                    } else {
                        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_enable_hw\0".as_ptr()) as *const u8), (6497 as i32), ((b"regbase not found for CSID SEC, rc: %d, index: %d\0".as_ptr()) as *const u8), rc, index);
 };
                    }
                }
                num_register = ((*((*(csid_reg)).top_irq_reg_info).wrapping_offset(((0 as i32)) as isize))).num_registers;
                buf_done_irq_mask = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof((((4u64)).wrapping_mul(((num_register) as u64))));
    {
    }
} else {
    _res = vmalloc_noprof((((4u64)).wrapping_mul(((num_register) as u64))));
}
_res } }) as *mut u32);
                if (!(!(buf_done_irq_mask).is_null())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_enable_hw\0".as_ptr()) as *const u8), (6504 as i32), ((b"csid buf_done_irq_mask allocation failed\0".as_ptr()) as *const u8));
 };
                    return ((12 as i32)).wrapping_neg();
                }
                (*(buf_done_irq_mask).wrapping_offset(((0 as i32)) as isize)) = (*((*(csid_reg)).cmn_reg)).top_buf_done_irq_mask;
                if !((*(csid_reg)).ipp_mc_reg).is_null() {
                    { let __lp = (((buf_done_irq_mask).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*((*(csid_reg)).ipp_mc_reg)).comp_subgrp0_mask) | ((*((*(csid_reg)).ipp_mc_reg)).comp_subgrp2_mask)))); *__lp = __nv; __nv };
                }
                (*(csid_hw)).buf_done_irq_handle = cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (((4 as i32)) as u32), buf_done_irq_mask, ((csid_hw) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_handle_buf_done_irq), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_irq_bh_api), (0 as u32));
                if (((*(csid_hw)).buf_done_irq_handle) < ((1 as i32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_enable_hw\0".as_ptr()) as *const u8), (6525 as i32), ((b"CSID[%u] buf done irq subscribe fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_buf_done_mask;
                }
                if (((*(csid_reg)).num_top_regs) > ((((1 as i32)) as u32))) {
                    cam_ife_csid_ver2_top2_irq_subscribe(csid_hw, (*((*(csid_reg)).cmn_reg)).top_top2_irq_mask, (*((((&raw const (*((*(csid_reg)).cmn_reg)).top_err_irq_mask)) as *const u32)).wrapping_offset(((1 as i32)) as isize)));
                }
                top_err_irq_mask = (*((((&raw const (*((*(csid_reg)).cmn_reg)).top_err_irq_mask)) as *const u32)).wrapping_offset(((0 as i32)) as isize));
                (*((((&raw mut (*(csid_hw)).top_err_irq_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (0 as u32), (((&raw mut (top_err_irq_mask))) as *mut u32), ((csid_hw) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_top_err_irq_top_half), Some(cam_ife_csid_ver2_top_err_irq_bottom_half), (*(csid_hw)).tasklet, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
                if (((*((((&raw mut (*(csid_hw)).top_err_irq_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) < ((1 as i32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_enable_hw\0".as_ptr()) as *const u8), (6549 as i32), ((b"csid[%u] top error irq subscribe fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_unsubscribe_buf_done;
                }
                rc = cam_irq_controller_register_dependent((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (*(csid_hw)).buf_done_irq_controller, buf_done_irq_mask);
                if (rc) != 0 {
                    cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (((*(csid_hw)).buf_done_irq_handle) as u32));
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_unsubscribe_top_err;
                }
                if ((*((((&raw mut ((*(csid_hw)).debug_info).top_mask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
                    top_info_irq_mask = (*((((&raw mut ((*(csid_hw)).debug_info).top_mask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                    (*((((&raw mut (*(csid_hw)).top_info_irq_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = cam_irq_controller_subscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (((1 as i32)) as u32), (((&raw mut (top_info_irq_mask))) as *mut u32), ((csid_hw) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_top_info_irq_top_half), Some(cam_ife_csid_ver2_top_info_irq_bottom_half), (*(csid_hw)).tasklet, (((&raw mut (tasklet_bh_api))) as *mut cam_irq_bh_api), (0 as u32));
                    if (((*((((&raw mut (*(csid_hw)).top_info_irq_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) < ((1 as i32))) {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_enable_hw\0".as_ptr()) as *const u8), (6583 as i32), ((b"CSID[%u] Subscribe Top Info Irq fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_unsubscribe_top_err;
                    }
                }
                ((*(csid_hw)).flags).device_enabled = ((1 as i32)) != 0;
                ((*(csid_hw)).flags).fatal_err_detected = ((0 as i32)) != 0;
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_enable_hw\0".as_ptr()) as *const u8), (6592 as i32), ((b"CSID:%u CSID HW version: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val);
 };
}
 };
                vfree(((buf_done_irq_mask) as *const core::ffi::c_void));
                return (0 as i32);
            } // label: unsubscribe_top_err
            cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (((*((((&raw mut (*(csid_hw)).top_err_irq_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as u32));
            (*((((&raw mut (*(csid_hw)).top_err_irq_handle)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (0 as i32);
        } // label: unsubscribe_buf_done
        cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (((*(csid_hw)).buf_done_irq_handle) as u32));
        (*(csid_hw)).buf_done_irq_handle = (0 as i32);
    } // label: free_buf_done_mask
    vfree(((buf_done_irq_mask) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 6613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver2_init_hw(mut hw_priv: *mut core::ffi::c_void, mut init_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut rc: i32 = 0 as i32;
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    '__lbl_end: {
        csid_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
        rc = (0 as i32);
        if (((((!(!(hw_priv).is_null()))) || ((!(!(init_args).is_null()))))) || (((((arg_size) as u64)) != ((152u64))))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_init_hw\0".as_ptr()) as *const u8), (6623 as i32), ((b"CSID: Invalid args\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        hw_info = ((hw_priv) as *mut cam_hw_info);
        csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
        mutex_lock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
        rc = cam_ife_csid_ver2_enable_core(csid_hw);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_init_hw\0".as_ptr()) as *const u8), (6636 as i32), ((b"CSID[%u] init hw fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
            break '__lbl_end;
        }
        res = ((init_args) as *mut cam_isp_resource_node);
        (*(res)).res_state = (((3 as i32)) as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_init_hw\0".as_ptr()) as *const u8), (6644 as i32), ((b"CSID[%u] init hw\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
    } // label: end
    mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 6650
unsafe extern "C" fn cam_ife_csid_ver2_disable_core(mut csid_hw: *mut cam_ife_csid_ver2_hw) -> i32 {
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut top_reg: *const cam_ife_csid_ver2_top_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_top_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_csid_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_soc_private);
    let mut rc: i32 = (0 as i32);
    if (!(((*((*(csid_hw)).hw_info)).open_count) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_disable_core\0".as_ptr()) as *const u8), (6661 as i32), ((b"CSID[%u] Unbalanced disable_hw\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return rc;
    }
    { let __lp = ((&raw mut (*((*(csid_hw)).hw_info)).open_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if ((*((*(csid_hw)).hw_info)).open_count) != 0 {
        return rc;
    }
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    soc_private = (((*(soc_info)).soc_private) as *mut cam_csid_soc_private);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
    top_reg = (*(csid_reg)).top_reg;
    cam_ife_csid_ver2_disable_csi2(((1 as i32)) != 0, csid_hw);
    cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*((*(csid_reg)).cmn_reg)).top_irq_mask_addr)) as *const u32)).wrapping_offset(((0 as i32)) as isize))) as isize) as *mut core::ffi::c_void));
    if ((*(csid_hw)).reset_irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (((*(csid_hw)).reset_irq_handle) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_disable_core\0".as_ptr()) as *const u8), (6690 as i32), ((b"CSID:%d Failed to unsubscribe reset irq\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        }
        (*(csid_hw)).reset_irq_handle = (0 as i32);
    }
    if ((!(top_reg).is_null()) && ((!((*(soc_private)).is_ife_csid_lite)))) {
        cam_io_w_mb((*(top_reg)).io_path_cfg_rst_val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*(top_reg)).io_path_cfg0_addr)) as *const u32)).wrapping_offset(((*((*(csid_hw)).hw_intf)).hw_idx) as isize))) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((*(top_reg)).dual_cfg_rst_val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*(top_reg)).dual_csid_cfg0_addr)) as *const u32)).wrapping_offset(((*((*(csid_hw)).hw_intf)).hw_idx) as isize))) as isize) as *mut core::ffi::c_void));
    }
    spin_lock_bh((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
    ((*(csid_hw)).flags).device_enabled = ((0 as i32)) != 0;
    (*((*(csid_hw)).hw_info)).hw_state = (0 as u32);
    ((*(csid_hw)).flags).rdi_lcr_en = ((0 as i32)) != 0;
    spin_unlock_bh((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
    rc = cam_ife_csid_disable_soc_resources(soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_disable_core\0".as_ptr()) as *const u8), (6720 as i32), ((b"CSID:%u Disable CSID SOC failed\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
    }
    ((*(csid_hw)).counters).error_irq_count = (0 as u32);
    ((*(csid_hw)).counters).crc_error_irq_count = (0 as u32);
    return rc;
}

// source line 6727
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver2_deinit_hw(mut hw_priv: *mut core::ffi::c_void, mut deinit_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut rc: i32 = 0 as i32;
    '__lbl_disable_hw: {
        csid_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
        rc = (0 as i32);
        if (((((!(!(hw_priv).is_null()))) || ((!(!(deinit_args).is_null()))))) || (((((arg_size) as u64)) != ((152u64))))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_deinit_hw\0".as_ptr()) as *const u8), (6737 as i32), ((b"CSID:Invalid arguments\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        hw_info = ((hw_priv) as *mut cam_hw_info);
        csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
        res = ((deinit_args) as *mut cam_isp_resource_node);
        if (((*((*(csid_hw)).hw_info)).hw_state) == ((0 as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_deinit_hw\0".as_ptr()) as *const u8), (6747 as i32), ((b"CSID:%u already powered down\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(res)).res_type) != ((((3 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_deinit_hw\0".as_ptr()) as *const u8), (6754 as i32), ((b"CSID:%u Invalid Res type %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(res)).res_state) == ((((2 as i32)) as u32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_deinit_hw\0".as_ptr()) as *const u8), (6761 as i32), ((b"CSID:%u Res:%d already in De-init state\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
}
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
        if (((*(res)).res_state) == ((((3 as i32)) as u32))) {
            break '__lbl_disable_hw;
        }
        match (((*(res)).res_id) as i128) {
            5 | 10 | 11 | 6 | 0 | 1 | 2 | 3 | 4 => '__kf_sw_1: {
                rc = cam_ife_csid_ver2_disable_path(((1 as i32)) != 0, csid_hw, res);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_deinit_hw\0".as_ptr()) as *const u8), (6784 as i32), ((b"CSID:%u Invalid res type%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type);
 };
                break '__kf_sw_1;
            },
        }
    } // label: disable_hw
    (*(res)).res_state = (((2 as i32)) as u32);
    cam_ife_csid_ver2_disable_core(csid_hw);
    mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_deinit_hw\0".as_ptr()) as *const u8), (6793 as i32), ((b"De-Init CSID %d Path: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
}
 };
    return rc;
    0 as i32
}

// source line 6798
unsafe extern "C" fn cam_ife_csid_ver2_testbus_config(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut val: u32) {
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).test_bus_ctrl) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_testbus_config\0".as_ptr()) as *const u8), (6807 as i32), ((b"CSID [%u] test_bus_ctrl: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val);
 };
}
 };
}

// source line 6810
unsafe extern "C" fn cam_ife_csid_ver2_send_secure_info(mut start_args: *mut cam_csid_hw_start_args, mut csid_hw: *mut cam_ife_csid_ver2_hw) {
    let mut secure_info: cam_ife_csid_secure_info = core::mem::zeroed::<cam_ife_csid_secure_info>();
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut phy_sel: i32 = (0 as i32);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    (secure_info).lane_cfg = ((*(csid_hw)).rx_cfg).lane_cfg;
    (secure_info).cdm_hw_idx_mask = (((((1 as u64)) << (((*(start_args)).cdm_hw_idx) as u32))) as u32);
    (secure_info).vc_mask = (0 as u64);
    (secure_info).csid_hw_idx_mask = (((((1 as u64)) << (((*((*(csid_hw)).hw_intf)).hw_idx) as u32))) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_send_secure_info\0".as_ptr()) as *const u8), (6829 as i32), ((b"PHY secure info for CSID[%u], lane_cfg: 0x%x, ife: 0x%x, cdm: 0x%x, vc_mask: 0x%llx\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (secure_info).lane_cfg, (secure_info).csid_hw_idx_mask, (secure_info).cdm_hw_idx_mask, (secure_info).vc_mask);
 };
}
 };
    phy_sel = ((((((*(csid_hw)).rx_cfg).phy_sel).wrapping_sub((*((*(csid_reg)).cmn_reg)).phy_sel_base_idx))) as i32);
    if ((phy_sel) < ((0 as i32))) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_send_secure_info\0".as_ptr()) as *const u8), (6835 as i32), ((b"Can't notify csiphy, incorrect phy selected=%d\0".as_ptr()) as *const u8), phy_sel);
 };
    } else {
        (secure_info).phy_sel = ((phy_sel) as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_send_secure_info\0".as_ptr()) as *const u8), (6838 as i32), ((b"Notify CSIPHY: %d\0".as_ptr()) as *const u8), phy_sel);
 };
}
 };
        cam_subdev_notify_message((((65544 as i32)) as u32), (((3 as i32)) as u32), (((((&raw mut (secure_info))) as *mut cam_ife_csid_secure_info)) as *mut core::ffi::c_void));
    }
}

// source line 6845
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver2_start(mut hw_priv: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut start_args: *mut cam_csid_hw_start_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_hw_start_args);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut rup_aup_mask: cam_ife_csid_ver2_rup_aup_mask = core::mem::zeroed::<cam_ife_csid_ver2_rup_aup_mask>();
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut delay_rdi0_enable: bool = false;
    let mut conn_csid_info: cam_subdev_msg_phy_conn_csid_info = core::mem::zeroed::<cam_subdev_msg_phy_conn_csid_info>();
    let mut drv_info: cam_subdev_msg_phy_drv_info = core::mem::zeroed::<cam_subdev_msg_phy_drv_info>();
    let mut halt_resume_info: cam_subdev_msg_phy_halt_resume_info = core::mem::zeroed::<cam_subdev_msg_phy_halt_resume_info>();
    let mut cesta_enabled: bool = false;
    let mut csid_clc_membase: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut soc_private: *mut cam_csid_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_soc_private);
    '__lbl_end: {
        csid_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
        rup_aup_mask = { let mut __init: cam_ife_csid_ver2_rup_aup_mask = core::mem::zeroed();
__init.rup_mask = (0 as u32);
__init };
        rc = (0 as i32);
        delay_rdi0_enable = ((0 as i32)) != 0;
        halt_resume_info = { let mut __init: cam_subdev_msg_phy_halt_resume_info = core::mem::zeroed();
__init.phy_idx = (0 as u32);
__init };
        cesta_enabled = ((0 as i32)) != 0;
        csid_clc_membase = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        if (((!(!(hw_priv).is_null()))) || ((!(!(args).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_start\0".as_ptr()) as *const u8), (6864 as i32), ((b"CSID Invalid params\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        hw_info = ((hw_priv) as *mut cam_hw_info);
        csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
        soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
        csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
        start_args = ((args) as *mut cam_csid_hw_start_args);
        csid_clc_membase = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
        if (((*((*(csid_hw)).hw_info)).hw_state) == ((0 as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_start\0".as_ptr()) as *const u8), (6878 as i32), ((b"CSID:%u already powered down\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
        ((*(csid_hw)).flags).sof_irq_triggered = ((0 as i32)) != 0;
        ((*(csid_hw)).counters).irq_debug_cnt = (0 as u32);
        (*(csid_hw)).is_drv_config_en = (*(start_args)).is_drv_config_en;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_start\0".as_ptr()) as *const u8), (6891 as i32), ((b"csid %d is_drv_config_en %d start_only %d is_internal_start %d, clk_rate=%lld\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((*(csid_hw)).is_drv_config_en) as i32), (((*(start_args)).start_only) as i32), (((*(start_args)).is_internal_start) as i32), (*(csid_hw)).clk_rate);
 };
}
 };
        if (*(start_args)).start_only {
            rc = cam_cpas_csid_process_resume((*((*(csid_hw)).hw_intf)).hw_idx);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_start\0".as_ptr()) as *const u8), (6897 as i32), ((b"CSID:%u Failed to process resume rc: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
                break '__lbl_end;
            }
        }
        if ((((((*(soc_info)).is_clk_drv_en) as i32)) != 0) && (((((*(csid_hw)).is_drv_config_en) as i32)) != 0)) {
            rc = cam_ife_csid_ver2_set_cesta_clk_rate(csid_hw, ((1 as i32)) != 0, ((b"csid_start\0".as_ptr()) as *const u8));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_start\0".as_ptr()) as *const u8), (6914 as i32), ((b"Failed in setting cesta clk rates, client_idx:%d rc:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
                break '__lbl_end;
            }
            (halt_resume_info).do_drv_ops = ((1 as i32)) != 0;
        }
        if (halt_resume_info).do_drv_ops {
            if (((*(csid_hw)).sync_mode) != ((((2 as i32)) as u32))) {
                (halt_resume_info).phy_idx = ((((*(csid_hw)).rx_cfg).phy_sel).wrapping_sub((((1 as i32)) as u32)));
                (halt_resume_info).lane_cfg = ((*(csid_hw)).rx_cfg).lane_cfg;
                (halt_resume_info).csid_state = (((2 as i32)) as u32);
                cam_subdev_notify_message((((65544 as i32)) as u32), (((6 as i32)) as u32), (((((&raw mut (halt_resume_info))) as *mut cam_subdev_msg_phy_halt_resume_info)) as *mut core::ffi::c_void));
            }
        }
        rc = cam_ife_csid_ver2_enable_hw(csid_hw);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(start_args)).num_res))) { break '__kf_loop_1; }
                res = (*((*(start_args)).node_res).wrapping_offset((i) as isize));
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_start\0".as_ptr()) as *const u8), (6938 as i32), ((b"CSID:%u res_type :%d res[id:%d name:%s]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}
 };
                if (((*(res)).res_id) >= ((((12 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_start\0".as_ptr()) as *const u8), (6943 as i32), ((b"CSID:%u Invalid res tpe:%d res id:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                match (((*(res)).res_id) as i128) {
                    5 | 10 | 11 => '__kf_sw_2: {
                        rc = cam_ife_csid_ver2_program_ipp_path(csid_hw, res, (((&raw mut (rup_aup_mask))) as *mut cam_ife_csid_ver2_rup_aup_mask));
                        if (rc) != 0 {
                            break '__lbl_end;
                        }
                        break '__kf_sw_2;
                    },
                    6 => '__kf_sw_2: {
                        rc = cam_ife_csid_ver2_program_ppp_path(csid_hw, res, (((&raw mut (rup_aup_mask))) as *mut cam_ife_csid_ver2_rup_aup_mask));
                        if (rc) != 0 {
                            break '__lbl_end;
                        }
                        break '__kf_sw_2;
                    },
                    0 | 1 | 2 | 3 | 4 => '__kf_sw_2: {
                        rc = cam_ife_csid_ver2_program_rdi_path(csid_hw, res, (((&raw mut (rup_aup_mask))) as *mut cam_ife_csid_ver2_rup_aup_mask));
                        if (rc) != 0 {
                            break '__lbl_end;
                        }
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_start\0".as_ptr()) as *const u8), (6975 as i32), ((b"CSID:%u Invalid res type %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type);
 };
                        break '__kf_sw_2;
                    },
                }
            }
        }
        if (((((((*(csid_hw)).sync_mode) != ((((2 as i32)) as u32)))) && (((((*(start_args)).is_secure) as i32)) != 0))) && ((((((*(csid_hw)).flags).domain_id_security) as i32)) != 0)) {
            cam_ife_csid_ver2_send_secure_info(start_args, csid_hw);
        }
        if ((((((*((*(csid_reg)).cmn_reg)).capabilities) as u64)) & ((16 as u64)))) != 0 {
            { let __lp = ((&raw mut (rup_aup_mask).rup_aup_set_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(csid_hw)).rx_cfg).mup) << (((*((*(csid_reg)).cmn_reg)).mup_shift_val) as u32))) as u64)) | ((((1 as u64)) << (((*((*(csid_reg)).cmn_reg)).rup_aup_set_shift_val) as u32))))) as u32))); *__lp = __nv; __nv };
        } else {
            { let __lp = ((&raw mut (rup_aup_mask).rup_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((*(csid_hw)).rx_cfg).mup) << (((*((*(csid_reg)).cmn_reg)).mup_shift_val) as u32)))); *__lp = __nv; __nv };
        }
        if (!((*(start_args)).is_internal_start)) {
            if ((((((*((*(csid_reg)).cmn_reg)).capabilities) as u64)) & ((16 as u64)))) != 0 {
                cam_io_w_mb((rup_aup_mask).rup_mask, (((csid_clc_membase) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).rup_cmd_addr) as isize) as *mut core::ffi::c_void));
                cam_io_w_mb((rup_aup_mask).aup_mask, (((csid_clc_membase) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).aup_cmd_addr) as isize) as *mut core::ffi::c_void));
                cam_io_w_mb((rup_aup_mask).rup_aup_set_mask, (((csid_clc_membase) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).rup_aup_cmd_addr) as isize) as *mut core::ffi::c_void));
            } else {
                cam_io_w_mb((rup_aup_mask).rup_mask, (((csid_clc_membase) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).rup_aup_cmd_addr) as isize) as *mut core::ffi::c_void));
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_start\0".as_ptr()) as *const u8), (7020 as i32), ((b"CSID:%u RUP:0x%x AUP: 0x%x MUP:0x%x at start updated: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (rup_aup_mask).rup_mask, (rup_aup_mask).aup_mask, (rup_aup_mask).rup_aup_set_mask, (if (!((*(start_args)).is_internal_start)) { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
        cam_ife_csid_ver2_enable_csi2(csid_hw);
        if (((*(csid_hw)).sync_mode) != ((((2 as i32)) as u32))) {
            soc_private = (((*(soc_info)).soc_private) as *mut cam_csid_soc_private);
            (conn_csid_info).phy_idx = ((((*(csid_hw)).rx_cfg).phy_sel).wrapping_sub((((1 as i32)) as u32)));
            (conn_csid_info).lane_cfg = ((*(csid_hw)).rx_cfg).lane_cfg;
            (conn_csid_info).core_idx = (((*((*(csid_hw)).hw_intf)).hw_idx) as i32);
            cam_subdev_notify_message((((65544 as i32)) as u32), (((4 as i32)) as u32), (((((&raw mut (conn_csid_info))) as *mut cam_subdev_msg_phy_conn_csid_info)) as *mut core::ffi::c_void));
            if (!((*(soc_private)).is_ife_csid_lite)) {
                cam_cpas_query_drv_enable((core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), (((&raw mut (cesta_enabled))) as *mut bool));
            }
            if cesta_enabled {
                (drv_info).use_hw_client_voting = (*(soc_info)).is_clk_drv_en;
                (drv_info).is_drv_config_en = (*(csid_hw)).is_drv_config_en;
            } else {
                (drv_info).use_hw_client_voting = ((0 as i32)) != 0;
                (drv_info).is_drv_config_en = ((0 as i32)) != 0;
            }
            (drv_info).phy_idx = ((((*(csid_hw)).rx_cfg).phy_sel).wrapping_sub((((1 as i32)) as u32)));
            (drv_info).lane_cfg = ((*(csid_hw)).rx_cfg).lane_cfg;
            cam_subdev_notify_message((((65544 as i32)) as u32), (((5 as i32)) as u32), (((((&raw mut (drv_info))) as *mut cam_subdev_msg_phy_drv_info)) as *mut core::ffi::c_void));
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(start_args)).num_res))) { break '__kf_loop_3; }
                res = (*((*(start_args)).node_res).wrapping_offset((i) as isize));
                if (((((((*(csid_hw)).flags).rdi_lcr_en) as i32)) != 0) && ((((*(res)).res_id) == ((0 as u32))))) {
                    delay_rdi0_enable = ((1 as i32)) != 0;
                    continue '__kf_loop_3;
                }
                cam_ife_csid_ver2_enable_path(csid_hw, res);
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_start\0".as_ptr()) as *const u8), (7071 as i32), ((b"CSID[%u] res_type :%d res_id:%d enabled\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
}
 };
            }
        }
        if delay_rdi0_enable {
            res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_isp_resource_node);
            cam_ife_csid_ver2_enable_path(csid_hw, res);
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_start\0".as_ptr()) as *const u8), (7078 as i32), ((b"CSID[%u] Enabling RDI0 after all paths for LCR-PD cases\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
        }
        if (((*(csid_hw)).debug_info).test_bus_val) != 0 {
            cam_ife_csid_ver2_testbus_config(csid_hw, ((*(csid_hw)).debug_info).test_bus_val);
            ((*(csid_hw)).debug_info).test_bus_enabled = ((1 as i32)) != 0;
        } else {
            cam_ife_csid_ver2_testbus_config(csid_hw, (*((*(csid_reg)).cmn_reg)).sync_reset_ctrl_testbus_val);
            ((*(csid_hw)).debug_info).test_bus_enabled = ((1 as i32)) != 0;
        }
        if (((((((*(csid_hw)).flags).rdi_lcr_en) as i32)) != 0) && ((!(((*(csid_hw)).top_cfg).dual_en)))) {
            cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).global_cmd_addr) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_start\0".as_ptr()) as *const u8), (7096 as i32), ((b"CSID[%u] global start set\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
        }
        ((*(csid_hw)).flags).reset_awaited = ((0 as i32)) != 0;
    } // label: end
    mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    if (((((!((rc) != 0))) && (((((*(start_args)).start_only) as i32)) != 0))) && (((((*(csid_hw)).standby_asserted) as i32)) != 0)) {
        if (((*(csid_hw)).sync_mode) != ((((2 as i32)) as u32))) {
            (halt_resume_info).reset_resume_phy = ((1 as i32)) != 0;
            (halt_resume_info).do_drv_ops = ((0 as i32)) != 0;
            (halt_resume_info).phy_idx = ((((*(csid_hw)).rx_cfg).phy_sel).wrapping_sub((((1 as i32)) as u32)));
            (halt_resume_info).lane_cfg = ((*(csid_hw)).rx_cfg).lane_cfg;
            (halt_resume_info).csid_state = (((2 as i32)) as u32);
            cam_subdev_notify_message((((65544 as i32)) as u32), (((6 as i32)) as u32), (((((&raw mut (halt_resume_info))) as *mut cam_subdev_msg_phy_halt_resume_info)) as *mut core::ffi::c_void));
            (*(csid_hw)).standby_asserted = ((0 as i32)) != 0;
        }
    }
    return rc;
    0 as i32
}

// source line 7122
unsafe extern "C" fn cam_ife_csid_ver2_maskout_all_irqs(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut csid_stop: *mut cam_csid_hw_stop_args) {
    let mut i: i32 = 0 as i32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut csi2_reg: *const cam_ife_csid_ver2_csi2_rx_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_csi2_rx_reg_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    '__lbl_disable_top_irq_status_reg0: {
        path_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
        csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
        csi2_reg = (*(csid_reg)).csi2_reg;
        soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
        mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
        if ((((((*((*(csid_reg)).cmn_reg)).capabilities) as u64)) & ((512 as u64)))) != 0 {
            break '__lbl_disable_top_irq_status_reg0;
        }
        if (!(((*(csid_hw)).flags).offline_mode)) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(csid_reg)).num_rx_regs))) { break '__kf_loop_1; }
                    cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*(csi2_reg)).irq_mask_addr)) as *const u32)).wrapping_offset((i) as isize))) as isize) as *mut core::ffi::c_void));
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(csid_stop)).num_res))) { break '__kf_loop_2; }
                res = (*((*(csid_stop)).node_res).wrapping_offset((i) as isize));
                path_reg = (*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
                cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_mask_addr) as isize) as *mut core::ffi::c_void));
            }
        }
        cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).buf_done_irq_mask_addr) as isize) as *mut core::ffi::c_void));
        if (((*(csid_reg)).num_top_regs) > ((((1 as i32)) as u32))) {
            cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*((*(csid_reg)).cmn_reg)).top_irq_mask_addr)) as *const u32)).wrapping_offset(((1 as i32)) as isize))) as isize) as *mut core::ffi::c_void));
        }
    } // label: disable_top_irq_status_reg0
    cam_io_w_mb((*((((&raw const (*((*(csid_reg)).cmn_reg)).top_reset_irq_mask)) as *const u32)).wrapping_offset(((0 as i32)) as isize)), (((mem_base) as *mut u8).wrapping_offset(((*((((&raw const (*((*(csid_reg)).cmn_reg)).top_irq_mask_addr)) as *const u32)).wrapping_offset(((0 as i32)) as isize))) as isize) as *mut core::ffi::c_void));
}

// source line 7172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver2_stop(mut hw_priv: *mut core::ffi::c_void, mut stop_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut csid_stop: *mut cam_csid_hw_stop_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_hw_stop_args);
    let mut reset: cam_csid_reset_cfg_args = { let mut __init: cam_csid_reset_cfg_args = core::mem::zeroed();
__init.reset_type = (0 as u32);
__init };
    let mut halt_resume_info: cam_subdev_msg_phy_halt_resume_info = { let mut __init: cam_subdev_msg_phy_halt_resume_info = core::mem::zeroed();
__init.phy_idx = (0 as u32);
__init };
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut csi2_reg: *const cam_ife_csid_ver2_csi2_rx_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_csi2_rx_reg_info);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    if (((((!(!(hw_priv).is_null()))) || ((!(!(stop_args).is_null()))))) || (((((arg_size) as u64)) != ((24u64))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_stop\0".as_ptr()) as *const u8), (7189 as i32), ((b"CSID: Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    hw_info = ((hw_priv) as *mut cam_hw_info);
    csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    csi2_reg = (*(csid_reg)).csi2_reg;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    if (((*((*(csid_hw)).hw_info)).hw_state) == ((0 as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_stop\0".as_ptr()) as *const u8), (7202 as i32), ((b"CSID:%u already powered down\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    csid_stop = ((stop_args) as *mut cam_csid_hw_stop_args);
    if (!(((*(csid_stop)).num_res) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_stop\0".as_ptr()) as *const u8), (7209 as i32), ((b"CSID:%u Invalid args\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_stop\0".as_ptr()) as *const u8), (7214 as i32), ((b"CSID:%u num_res %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(csid_stop)).num_res);
 };
}
 };
    ((*(csid_hw)).flags).device_enabled = ((0 as i32)) != 0;
    (*(csid_hw)).standby_asserted = ((((((*(csid_stop)).standby_en) as i32)) != 0) && ((((*(csid_hw)).sync_mode) != ((((2 as i32)) as u32)))));
    mutex_lock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    cam_ife_csid_ver2_maskout_all_irqs(csid_hw, csid_stop);
    mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    cam_ife_csid_ver2_send_cdr_sweep_csi2_rx_vals(csid_hw, csid_reg, (0 as u32));
    (halt_resume_info).do_drv_ops = (((((((((*((*(csid_hw)).hw_info)).soc_info).is_clk_drv_en) as i32)) != 0) && (((((*(csid_hw)).is_drv_config_en) as i32)) != 0))) && ((((*(csid_hw)).sync_mode) != ((((2 as i32)) as u32)))));
    if core::hint::likely((halt_resume_info).do_drv_ops) {
        (halt_resume_info).phy_idx = ((((*(csid_hw)).rx_cfg).phy_sel).wrapping_sub((((1 as i32)) as u32)));
        (halt_resume_info).lane_cfg = ((*(csid_hw)).rx_cfg).lane_cfg;
        (halt_resume_info).csid_state = (((1 as i32)) as u32);
        cam_subdev_notify_message((((65544 as i32)) as u32), (((6 as i32)) as u32), (((((&raw mut (halt_resume_info))) as *mut cam_subdev_msg_phy_halt_resume_info)) as *mut core::ffi::c_void));
    }
    (reset).reset_type = (((1 as i32)) as u32);
    rc = cam_ife_csid_ver2_reset(hw_priv, (((((&raw mut (reset))) as *mut cam_csid_reset_cfg_args)) as *mut core::ffi::c_void), (((16u64)) as u32));
    if ((((((*(csid_hw)).standby_asserted) as i32)) != 0) && ((!((rc) != 0)))) {
        cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
        (reset).reset_type = (((2 as i32)) as u32);
        cam_ife_csid_ver2_reset(hw_priv, (((((&raw mut (reset))) as *mut cam_csid_reset_cfg_args)) as *mut core::ffi::c_void), (((16u64)) as u32));
        (reset).reset_type = (((3 as i32)) as u32);
        cam_ife_csid_ver2_reset(hw_priv, (((((&raw mut (reset))) as *mut cam_csid_reset_cfg_args)) as *mut core::ffi::c_void), (((16u64)) as u32));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_stop\0".as_ptr()) as *const u8), (7260 as i32), ((b"CSID:%u global HW and irq reset issued at stop for standby\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
    }
    (halt_resume_info).reset_resume_phy = (*(csid_hw)).standby_asserted;
    (halt_resume_info).do_drv_ops = ((0 as i32)) != 0;
    if core::hint::likely((halt_resume_info).reset_resume_phy) {
        (halt_resume_info).phy_idx = ((((*(csid_hw)).rx_cfg).phy_sel).wrapping_sub((((1 as i32)) as u32)));
        (halt_resume_info).lane_cfg = ((*(csid_hw)).rx_cfg).lane_cfg;
        (halt_resume_info).csid_state = (((1 as i32)) as u32);
        cam_subdev_notify_message((((65544 as i32)) as u32), (((6 as i32)) as u32), (((((&raw mut (halt_resume_info))) as *mut cam_subdev_msg_phy_halt_resume_info)) as *mut core::ffi::c_void));
    }
    atomic_set((((&raw mut (*(csid_hw)).discard_frame_per_path)) as *mut atomic_t), (0 as i32));
    mutex_lock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(csid_stop)).num_res))) { break '__kf_loop_1; }
            res = (*((*(csid_stop)).node_res).wrapping_offset((i) as isize));
            rc = cam_ife_csid_ver2_disable_path(((0 as i32)) != 0, csid_hw, res);
            (*(res)).res_state = (((3 as i32)) as u32);
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_stop\0".as_ptr()) as *const u8), (7283 as i32), ((b"CSID:%u res_type %d Resource[id:%d name:%s]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}
 };
        }
    }
    if ((*(csid_hw)).buf_done_irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq_evt((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (((*(csid_hw)).buf_done_irq_handle) as u32));
        (*(csid_hw)).buf_done_irq_handle = (0 as i32);
        cam_irq_controller_unregister_dependent((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (*(csid_hw)).buf_done_irq_controller);
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(csid_reg)).num_top_regs))) { break '__kf_loop_2; }
            if (!(((*((((&raw mut (*(csid_hw)).top_err_irq_handle)) as *mut i32)).wrapping_offset((i) as isize))) != 0)) {
                continue '__kf_loop_2;
            }
            rc = cam_irq_controller_unsubscribe_irq_evt((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)), (((*((((&raw mut (*(csid_hw)).top_err_irq_handle)) as *mut i32)).wrapping_offset((i) as isize))) as u32));
            (*((((&raw mut (*(csid_hw)).top_err_irq_handle)) as *mut i32)).wrapping_offset((i) as isize)) = (0 as i32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(csid_reg)).num_top_regs))) { break '__kf_loop_3; }
            if (!(((*((((&raw mut ((*(csid_hw)).debug_info).top_mask)) as *mut u32)).wrapping_offset((i) as isize))) != 0)) {
                continue '__kf_loop_3;
            }
            rc = cam_irq_controller_unsubscribe_irq_evt((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)), (((*((((&raw mut (*(csid_hw)).top_info_irq_handle)) as *mut i32)).wrapping_offset((i) as isize))) as u32));
            (*((((&raw mut (*(csid_hw)).top_info_irq_handle)) as *mut i32)).wrapping_offset((i) as isize)) = (0 as i32);
        }
    }
    if ((*(csid_hw)).top_mc_irq_handle) != 0 {
        rc = cam_irq_controller_unsubscribe_irq_evt((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (((*(csid_hw)).top_mc_irq_handle) as u32));
        (*(csid_hw)).top_mc_irq_handle = (0 as i32);
    }
    if (((((*(csid_reg)).num_top_regs) > ((((1 as i32)) as u32)))) && (((*(csid_hw)).top_top2_irq_handle) != 0)) {
        rc = cam_irq_controller_unsubscribe_irq_evt((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (((*(csid_hw)).top_top2_irq_handle) as u32));
        (*(csid_hw)).top_top2_irq_handle = (0 as i32);
        cam_irq_controller_unregister_dependent((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize)));
    }
    cam_ife_csid_ver2_disable_csi2(((0 as i32)) != 0, csid_hw);
    if ((*(csid_hw)).debug_info).test_bus_enabled {
        cam_ife_csid_ver2_testbus_config(csid_hw, (0 as u32));
    }
    ((*(csid_hw)).debug_info).test_bus_enabled = ((0 as i32)) != 0;
    ((*(csid_hw)).flags).pf_err_detected = ((0 as i32)) != 0;
    ((*(csid_hw)).flags).rdi_lcr_en = ((0 as i32)) != 0;
    ((*(csid_hw)).flags).last_exp_valid = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    return rc;
}

// source line 7345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver2_read(mut hw_priv: *mut core::ffi::c_void, mut read_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_read\0".as_ptr()) as *const u8), (7348 as i32), ((b"CSID: un supported\0".as_ptr()) as *const u8));
 };
    return ((22 as i32)).wrapping_neg();
}

// source line 7353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver2_write(mut hw_priv: *mut core::ffi::c_void, mut write_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_write\0".as_ptr()) as *const u8), (7356 as i32), ((b"CSID: un supported\0".as_ptr()) as *const u8));
 };
    return ((22 as i32)).wrapping_neg();
}

// source line 7360
unsafe extern "C" fn cam_ife_csid_ver2_top_cfg(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut top_args: *mut cam_ife_csid_top_config_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_top_config_args);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut hw_idx: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    if (((!(!(csid_hw).is_null()))) || ((!(!(cmd_args).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    top_args = ((cmd_args) as *mut cam_ife_csid_top_config_args);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    hw_idx = (*((*(csid_hw)).hw_intf)).hw_idx;
    ((*(csid_hw)).top_cfg).out_ife_en = ((1 as i32)) != 0;
    let __kf_sw_s_1: usize = match (((*(top_args)).input_core_type) as i128) {
        0 => 0,
        1 => 1,
        3 => 2,
        2 => 3,
        4 => 4,
        _ => 5,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            ((*(csid_hw)).top_cfg).input_core_type = (0 as u32);
            ((*(csid_hw)).top_cfg).out_ife_en = ((0 as i32)) != 0;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 1 {
            ((*(csid_hw)).top_cfg).input_core_type = (((1 as i32)) as u32);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 2 {
            ((*(csid_hw)).top_cfg).out_ife_en = ((0 as i32)) != 0;
        }
        if __kf_sw_s_1 <= 3 {
            if (((*(top_args)).core_idx) == ((0 as u32))) {
                ((*(csid_hw)).top_cfg).input_core_type = (((2 as i32)) as u32);
            } else {
                if (((*(top_args)).core_idx) == ((((1 as i32)) as u32))) {
                    ((*(csid_hw)).top_cfg).input_core_type = (((3 as i32)) as u32);
                } else {
                    if (((*(top_args)).core_idx) == ((((2 as i32)) as u32))) {
                        ((*(csid_hw)).top_cfg).input_core_type = (((4 as i32)) as u32);
                    } else {
                        rc = ((22 as i32)).wrapping_neg();
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_top_cfg\0".as_ptr()) as *const u8), (7409 as i32), ((b"CSID: %u Invalid SFE node %d\0".as_ptr()) as *const u8), hw_idx, (*(top_args)).core_idx);
 };
                    }
                }
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 4 {
            if (!(((((((*((((&raw mut (*(csid_reg)).csid_cust_node_map)) as *const u32)).wrapping_offset((hw_idx) as isize))) as u64)) & ((((1 as u64)) << (((*(top_args)).core_idx) as u32))))) != 0)) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_top_cfg\0".as_ptr()) as *const u8), (7420 as i32), ((b"CSID: %u not supported for cust node %d\0".as_ptr()) as *const u8), hw_idx, (*(top_args)).core_idx);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            if (((*(top_args)).core_idx) == ((0 as u32))) {
                ((*(csid_hw)).top_cfg).input_core_type = (((5 as i32)) as u32);
            } else {
                if (((*(top_args)).core_idx) == ((((1 as i32)) as u32))) {
                    ((*(csid_hw)).top_cfg).input_core_type = (((6 as i32)) as u32);
                } else {
                    rc = ((22 as i32)).wrapping_neg();
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_top_cfg\0".as_ptr()) as *const u8), (7435 as i32), ((b"CSID: %u Invalid Cust node %d\0".as_ptr()) as *const u8), hw_idx, (*(top_args)).core_idx);
 };
                }
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            break '__kf_sw_1;
        }
    }
    ((*(csid_hw)).top_cfg).offline_sfe_en = (*(top_args)).is_sfe_offline;
    ((*(csid_hw)).top_cfg).sfe_fs = (*(top_args)).is_sfe_fs;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_top_cfg\0".as_ptr()) as *const u8), (7449 as i32), ((b"CSID[%u] input_core_type:%d ife_out:%d sfe_offline:%d sfe_fs:%d\0".as_ptr()) as *const u8), hw_idx, ((*(csid_hw)).top_cfg).input_core_type, ((((*(csid_hw)).top_cfg).out_ife_en) as i32), ((((*(csid_hw)).top_cfg).offline_sfe_en) as i32), ((((*(csid_hw)).top_cfg).sfe_fs) as i32));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_top_cfg\0".as_ptr()) as *const u8), (7452 as i32), ((b"CSID[%u] Top config received: input_core_type%d core_idx:%d\0".as_ptr()) as *const u8), hw_idx, (*(top_args)).input_core_type, (*(top_args)).core_idx);
 };
}
 };
    if (((*(csid_hw)).sync_mode) == ((0 as u32))) {
        return rc;
    } else {
        if (((*(csid_hw)).sync_mode) == ((((1 as i32)) as u32))) {
            ((*(csid_hw)).top_cfg).master_slave_sel = (*((*(csid_reg)).top_reg)).master_sel_val;
        } else {
            ((*(csid_hw)).top_cfg).master_slave_sel = (*((*(csid_reg)).top_reg)).slave_sel_val;
        }
    }
    ((*(csid_hw)).top_cfg).dual_en = ((1 as i32)) != 0;
    ((*(csid_hw)).top_cfg).dual_sync_core_sel = (((*(csid_hw)).dual_core_idx).wrapping_add((((1 as i32)) as u32)));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_top_cfg\0".as_ptr()) as *const u8), (7469 as i32), ((b"CSID[%u] Top dual sync config core_sel: %d sync_mode: %d\0".as_ptr()) as *const u8), hw_idx, (*(csid_hw)).sync_mode, ((*(csid_hw)).top_cfg).dual_sync_core_sel);
 };
}
 };
    return rc;
}

// source line 7474
unsafe extern "C" fn cam_ife_csid_ver2_get_mc_reg_val_pair(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut reg_val_pair: *mut u32, mut rup_args: *mut cam_isp_csid_reg_update_args) -> i32 {
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut rup_aup_mask: cam_ife_csid_ver2_rup_aup_mask = { let mut __init: cam_ife_csid_ver2_rup_aup_mask = core::mem::zeroed();
__init.rup_mask = (0 as u32);
__init };
    let mut rc: i32 = (0 as i32);
    let mut i: u32 = (0 as u32);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(rup_args)).num_res))) { break '__kf_loop_1; }
            path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*((*((((&raw mut (*(rup_args)).res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_id) as isize));
            if (!(!(path_reg).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_get_mc_reg_val_pair\0".as_ptr()) as *const u8), (7494 as i32), ((b"CSID:%d Invalid Path Resource [id %d name %s]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*((((&raw mut (*(rup_args)).res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_id, (((&raw mut (*((*((((&raw mut (*(rup_args)).res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_name)) as *mut u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            { let __lp = ((&raw mut (rup_aup_mask).rup_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(path_reg)).rup_mask)); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (rup_aup_mask).aup_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(path_reg)).aup_mask)); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (rup_aup_mask).rup_aup_set_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(path_reg)).rup_aup_set_mask)); *__lp = __nv; __nv };
        }
    }
    (*(reg_val_pair).wrapping_offset(((0 as i32)) as isize)) = (*((*(csid_reg)).cmn_reg)).rup_cmd_addr;
    (*(reg_val_pair).wrapping_offset(((1 as i32)) as isize)) = (rup_aup_mask).rup_mask;
    (*(reg_val_pair).wrapping_offset(((2 as i32)) as isize)) = (*((*(csid_reg)).cmn_reg)).aup_cmd_addr;
    (*(reg_val_pair).wrapping_offset(((3 as i32)) as isize)) = (rup_aup_mask).aup_mask;
    (*(reg_val_pair).wrapping_offset(((4 as i32)) as isize)) = (*((*(csid_reg)).cmn_reg)).rup_aup_cmd_addr;
    (*(reg_val_pair).wrapping_offset(((5 as i32)) as isize)) = (rup_aup_mask).rup_aup_set_mask;
    if (*(rup_args)).reg_write {
        { let __lp = (((reg_val_pair).wrapping_offset(((5 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(rup_args)).last_applied_mup) << (((*((*(csid_reg)).cmn_reg)).mup_shift_val) as u32)))); *__lp = __nv; __nv };
    } else {
        if core::hint::unlikely((*(rup_args)).add_toggled_mup_entry) {
            { let __lp = (((reg_val_pair).wrapping_offset(((5 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((!(((*(csid_hw)).rx_cfg).mup))) & ((((1 as i32)) as u32)))) << (((*((*(csid_reg)).cmn_reg)).mup_shift_val) as u32)))); *__lp = __nv; __nv };
        } else {
            { let __lp = (((reg_val_pair).wrapping_offset(((5 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((*(csid_hw)).rx_cfg).mup) << (((*((*(csid_reg)).cmn_reg)).mup_shift_val) as u32)))); *__lp = __nv; __nv };
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_get_mc_reg_val_pair\0".as_ptr()) as *const u8), (7528 as i32), ((b"CSID[%d] configure rup: 0x%x, offset: 0x%x, aup: 0x%x, offset: 0x%x toggle MUP: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reg_val_pair).wrapping_offset(((1 as i32)) as isize)), (*(reg_val_pair).wrapping_offset(((0 as i32)) as isize)), (*(reg_val_pair).wrapping_offset(((3 as i32)) as isize)), (*(reg_val_pair).wrapping_offset(((2 as i32)) as isize)), (if ((((*(rup_args)).add_toggled_mup_entry) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_get_mc_reg_val_pair\0".as_ptr()) as *const u8), (7531 as i32), ((b"CSID[%d] rup_aup_set reg: 0x%x, offset: 0x%x via %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reg_val_pair).wrapping_offset(((5 as i32)) as isize)), (*(reg_val_pair).wrapping_offset(((4 as i32)) as isize)), (if ((((*(rup_args)).reg_write) as i32)) != 0 { ((b"AHB\0".as_ptr()) as *mut u8) } else { ((b"CDM\0".as_ptr()) as *mut u8) }));
 };
}
 };
    return rc;
}

// source line 7535
unsafe extern "C" fn cam_ife_csid_ver2_get_sc_reg_val_pair(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut reg_val_pair: *mut u32, mut rup_args: *mut cam_isp_csid_reg_update_args) -> i32 {
    let mut i: u32 = (0 as u32);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut rc: i32 = (0 as i32);
    let mut rup_aup_mask: cam_ife_csid_ver2_rup_aup_mask = { let mut __init: cam_ife_csid_ver2_rup_aup_mask = core::mem::zeroed();
__init.rup_mask = (0 as u32);
__init };
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(rup_args)).num_res))) { break '__kf_loop_1; }
            path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*((*((((&raw mut (*(rup_args)).res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_id) as isize));
            if (!(!(path_reg).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_get_sc_reg_val_pair\0".as_ptr()) as *const u8), (7555 as i32), ((b"CSID:%d Invalid Path Resource [id %d name %s]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*((((&raw mut (*(rup_args)).res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_id, (((&raw mut (*((*((((&raw mut (*(rup_args)).res)) as *mut *mut cam_isp_resource_node)).wrapping_offset((i) as isize)))).res_name)) as *mut u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            { let __lp = ((&raw mut (rup_aup_mask).rup_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(path_reg)).rup_aup_mask)); *__lp = __nv; __nv };
        }
    }
    (*(reg_val_pair).wrapping_offset(((0 as i32)) as isize)) = (*((*(csid_reg)).cmn_reg)).rup_aup_cmd_addr;
    (*(reg_val_pair).wrapping_offset(((1 as i32)) as isize)) = (rup_aup_mask).rup_mask;
    if (*(rup_args)).reg_write {
        { let __lp = (((reg_val_pair).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(rup_args)).last_applied_mup) << (((*((*(csid_reg)).cmn_reg)).mup_shift_val) as u32)))); *__lp = __nv; __nv };
    } else {
        if core::hint::unlikely((*(rup_args)).add_toggled_mup_entry) {
            { let __lp = (((reg_val_pair).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((!(((*(csid_hw)).rx_cfg).mup))) & ((((1 as i32)) as u32)))) << (((*((*(csid_reg)).cmn_reg)).mup_shift_val) as u32)))); *__lp = __nv; __nv };
        } else {
            { let __lp = (((reg_val_pair).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((*(csid_hw)).rx_cfg).mup) << (((*((*(csid_reg)).cmn_reg)).mup_shift_val) as u32)))); *__lp = __nv; __nv };
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_get_sc_reg_val_pair\0".as_ptr()) as *const u8), (7582 as i32), ((b"CSID[%d] configure rup_aup_mup: 0x%x offset: 0x%x via %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reg_val_pair).wrapping_offset(((1 as i32)) as isize)), (*(reg_val_pair).wrapping_offset(((0 as i32)) as isize)), (if ((((*(rup_args)).reg_write) as i32)) != 0 { ((b"AHB\0".as_ptr()) as *mut u8) } else { ((b"CDM\0".as_ptr()) as *mut u8) }));
 };
}
 };
    return rc;
}

// source line 7586
unsafe extern "C" fn cam_ife_csid_ver2_reg_update(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rup_args: *mut cam_isp_csid_reg_update_args = ((cmd_args) as *mut cam_isp_csid_reg_update_args);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut num_reg_val_pairs: u32 = (0 as u32);
    let mut reg_val_pair: [u32; 6] = { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut rc: i32 = (0 as i32);
    let mut size: u32 = 0 as u32;
    let mut i: u32 = (0 as u32);
    let mut csid_clc_membase: *mut core::ffi::c_void = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    if ((((arg_size) as u64)) != ((136u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_reg_update\0".as_ptr()) as *const u8), (7607 as i32), ((b"CSID[%u] Invalid arg size: %d expected:%ld\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, arg_size, (136u64));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(rup_args).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_reg_update\0".as_ptr()) as *const u8), (7612 as i32), ((b"CSID[%u] Invalid args\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(((*(rup_args)).num_res) != 0))) || ((((*(rup_args)).num_res) > ((((12 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_reg_update\0".as_ptr()) as *const u8), (7619 as i32), ((b"CSID[%u] Invalid num_res %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(rup_args)).num_res);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (((*((*((((&raw mut (*(rup_args)).res)) as *mut *mut cam_isp_resource_node)).wrapping_offset(((0 as i32)) as isize)))).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_reg_update\0".as_ptr()) as *const u8), (7625 as i32), ((b"CSID[%u] Invalid CDM ops\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    num_reg_val_pairs = (((if ((((((*((*(csid_reg)).cmn_reg)).capabilities) as u64)) & ((16 as u64)))) != 0 { (3 as i32) } else { (1 as i32) })) as u32);
    size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())(num_reg_val_pairs);
    if (((!((*(rup_args)).reg_write))) && (((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(rup_args)).cmd).size)))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_reg_update\0".as_ptr()) as *const u8), (7636 as i32), ((b"CSID[%u] buf size:%d is not sufficient, expected: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*(rup_args)).cmd).size, ((size).wrapping_mul((((4 as i32)) as u32))));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(rup_args)).mup_en) != 0 {
        ((*(csid_hw)).rx_cfg).mup = (*(rup_args)).mup_val;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_reg_update\0".as_ptr()) as *const u8), (7644 as i32), ((b"CSID[%u] MUP %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*(csid_hw)).rx_cfg).mup);
 };
}
 };
    }
    if ((((((*((*(csid_reg)).cmn_reg)).capabilities) as u64)) & ((16 as u64)))) != 0 {
        cam_ife_csid_ver2_get_mc_reg_val_pair(csid_hw, (((&raw mut (reg_val_pair))) as *mut u32), rup_args);
    } else {
        cam_ife_csid_ver2_get_sc_reg_val_pair(csid_hw, (((&raw mut (reg_val_pair))) as *mut u32), rup_args);
    }
    if (*(rup_args)).reg_write {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: u32 = ((i).wrapping_add((((2 as i32)) as u32))); i = __v; __v }; }
                if !(((i) < ((((((2 as i32)) as u32)).wrapping_mul(num_reg_val_pairs))))) { break '__kf_loop_1; }
                cam_io_w_mb((*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize)), (((csid_clc_membase) as *mut u8).wrapping_offset(((*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset((i) as isize))) as isize) as *mut core::ffi::c_void));
            }
        }
    } else {
        (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(rup_args)).cmd).cmd_buf_addr, num_reg_val_pairs, (((&raw mut (reg_val_pair))) as *mut u32));
        ((*(rup_args)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    }
    return rc;
}

// source line 7663
unsafe extern "C" fn cam_ife_csid_ver2_program_offline_go_cmd(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut go_args: *mut cam_ife_csid_offline_cmd_update_args = ((cmd_args) as *mut cam_ife_csid_offline_cmd_update_args);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut size: u32 = 0 as u32;
    let mut reg_val_pair: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    if (!(!(go_args).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_program_offline_go_cmd\0".as_ptr()) as *const u8), (7674 as i32), ((b"CSID[%u] Invalid args\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((arg_size) as u64)) != ((24u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_program_offline_go_cmd\0".as_ptr()) as *const u8), (7682 as i32), ((b"CSID[%u] Invalid arg size: %d expected:%ld\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, arg_size, (24u64));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (((*((*(go_args)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_program_offline_go_cmd\0".as_ptr()) as *const u8), (7689 as i32), ((b"CSID[%u] Invalid CDM ops\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    size = (((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())((((1 as i32)) as u32));
    if ((((size).wrapping_mul((((4 as i32)) as u32)))) > (((*(go_args)).cmd).size)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_program_offline_go_cmd\0".as_ptr()) as *const u8), (7697 as i32), ((b"CSID[%u] buf size:%d is not sufficient, expected: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*(go_args)).cmd).size, ((size).wrapping_mul((((4 as i32)) as u32))));
 };
        return ((22 as i32)).wrapping_neg();
    }
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((*(csid_reg)).cmn_reg)).offline_cmd_addr;
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_program_offline_go_cmd\0".as_ptr()) as *const u8), (7709 as i32), ((b"CSID:%u offline_cmd 0x%x offset 0x%X\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
    (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(go_args)).cmd).cmd_buf_addr, (((1 as i32)) as u32), (((&raw mut (reg_val_pair))) as *mut u32));
    ((*(go_args)).cmd).used_bytes = ((size).wrapping_mul((((4 as i32)) as u32)));
    return (0 as i32);
}

// source line 7719
unsafe extern "C" fn cam_ife_csid_ver2_get_time_stamp(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut timestamp_args: *mut cam_csid_get_time_stamp_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_get_time_stamp_args);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
    timestamp_args = ((cmd_args) as *mut cam_csid_get_time_stamp_args);
    res = (*(timestamp_args)).node_res;
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    if (((((*(res)).res_type) != ((((3 as i32)) as u32)))) || ((((*(res)).res_id) >= ((((12 as i32)) as u32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_get_time_stamp\0".as_ptr()) as *const u8), (7740 as i32), ((b"CSID:%u Invalid res_type:%d res id%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((*(csid_hw)).hw_info)).hw_state) != ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_get_time_stamp\0".as_ptr()) as *const u8), (7747 as i32), ((b"CSID:%u Invalid dev state :%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(csid_hw)).hw_info)).hw_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
    if (!(!(path_reg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_get_time_stamp\0".as_ptr()) as *const u8), (7756 as i32), ((b"CSID:%u Invalid res :%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (*(timestamp_args)).get_prev_timestamp {
        (*(timestamp_args)).prev_time_stamp_val = __cam_ife_csid_ver2_get_time_stamp(((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base, (*(path_reg)).timestamp_perv0_sof_addr, (*(path_reg)).timestamp_perv1_sof_addr, (*(path_cfg)).ts_comb_vcdt_en, (*((*(csid_reg)).cmn_reg)).ts_comb_vcdt_mask);
    }
    if (*(timestamp_args)).get_curr_timestamp {
        (*(timestamp_args)).time_stamp_val = __cam_ife_csid_ver2_get_time_stamp(((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base, (*(path_reg)).timestamp_curr0_sof_addr, (*(path_reg)).timestamp_curr1_sof_addr, (*(path_cfg)).ts_comb_vcdt_en, (*((*(csid_reg)).cmn_reg)).ts_comb_vcdt_mask);
    } else {
        if (*(path_cfg)).ts_comb_vcdt_en {
            { let __lp = ((&raw mut (*(timestamp_args)).time_stamp_val)) as *mut u64; let __old = *__lp; let __nv = (__old & ((!((((*((*(csid_reg)).cmn_reg)).ts_comb_vcdt_mask) as u64))))); *__lp = __nv; __nv };
        }
        (*(timestamp_args)).time_stamp_val = mul_u64_u32_div((*(timestamp_args)).time_stamp_val, (((10000 as i32)) as u32), (((192 as i32)) as u32));
    }
    if ((qtime_to_boottime) == ((0 as i64))) {
        if !((*(timestamp_args)).raw_boot_time).is_null() {
            ts = (*((*(timestamp_args)).raw_boot_time));
        } else {
            ktime_get_boottime_ts64((((&raw mut (ts))) as *mut timespec64));
        }
        qtime_to_boottime = (((((((((((ts).tv_sec).wrapping_mul((((1000000000 as i32)) as i64)))).wrapping_add((ts).tv_nsec))) as u64)).wrapping_sub((((((*(timestamp_args)).time_stamp_val) as i64)) as u64)))) as i64);
    }
    (*(timestamp_args)).boot_timestamp = (((*(timestamp_args)).time_stamp_val).wrapping_add(((qtime_to_boottime) as u64)));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_get_time_stamp\0".as_ptr()) as *const u8), (7799 as i32), ((b"CSID:%u Resource[id:%d name:%s timestamp:%lld]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8), (*(timestamp_args)).boot_timestamp);
 };
}
 };
    ((*(csid_hw)).timestamp).prev_sof_ts = (*(timestamp_args)).time_stamp_val;
    ((*(csid_hw)).timestamp).prev_boot_ts = (*(timestamp_args)).boot_timestamp;
    return (0 as i32);
}

// source line 7806
unsafe extern "C" fn cam_ife_csid_ver2_print_hbi_vbi(mut csid_hw: *mut cam_ife_csid_ver2_hw) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut cmn_reg: *const cam_ife_csid_ver2_common_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_common_reg_info);
    let mut hbi: u32 = 0 as u32;
    let mut vbi: u32 = 0 as u32;
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    cmn_reg = (*(csid_reg)).cmn_reg;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    if (((*((*(csid_hw)).hw_info)).hw_state) != ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_print_hbi_vbi\0".as_ptr()) as *const u8), (7825 as i32), ((b"CSID[%u] Invalid dev state :%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(csid_hw)).hw_info)).hw_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((12 as i32)))) { break '__kf_loop_1; }
            res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node);
            if (((*(res)).res_state) != ((((4 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
            if (!(!(path_reg).is_null())) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_print_hbi_vbi\0".as_ptr()) as *const u8), (7837 as i32), ((b"CSID:%u invalid res %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
                return ((22 as i32)).wrapping_neg();
            }
            hbi = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure1_addr) as isize) as *mut core::ffi::c_void));
            vbi = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure2_addr) as isize) as *mut core::ffi::c_void));
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_print_hbi_vbi\0".as_ptr()) as *const u8), (7848 as i32), ((b"CSID[%u] Resource[id:%d, name:%s, min_hbi: %d max_hbi: %d cycles, vbi: %d cycles]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8), ((hbi) & ((*(cmn_reg)).format_measure_min_hbi_mask)), ((hbi) >> (((*(cmn_reg)).format_measure_max_hbi_shift) as u32)), vbi);
 };
        }
    }
    return (0 as i32);
}

// source line 7854
unsafe extern "C" fn cam_ife_csid_ver2_set_dynamic_switch_config(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut switch_update: *mut cam_ife_csid_mode_switch_update_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_mode_switch_update_args);
    if (!(!(csid_hw).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    switch_update = ((cmd_args) as *mut cam_ife_csid_mode_switch_update_args);
    if ((*(switch_update)).mup_args).use_mup {
        ((*(csid_hw)).rx_cfg).mup = ((*(switch_update)).mup_args).mup_val;
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_set_dynamic_switch_config\0".as_ptr()) as *const u8), (7869 as i32), ((b"CSID[%u] MUP %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*(csid_hw)).rx_cfg).mup);
 };
}
 };
    }
    if ((*(switch_update)).exp_update_args).reset_discard_cfg {
        let mut exp_update_args: *mut cam_ife_csid_discard_frame_cfg_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_discard_frame_cfg_update);
        let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
        let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
        let mut i: i32 = 0 as i32;
        exp_update_args = (((&raw mut (*(switch_update)).exp_update_args)) as *mut cam_ife_csid_discard_frame_cfg_update);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) <= ((2 as i32)))) { break '__kf_loop_1; }
                res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node);
                path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
                if (!(!(path_cfg).is_null())) {
                    continue '__kf_loop_1;
                }
                if (((((*(res)).res_state) == ((((2 as i32)) as u32)))) || ((((*(res)).res_state) == ((((3 as i32)) as u32))))) {
                    if ((((i) as u32)) >= ((*(exp_update_args)).num_exposures)) {
                        (*(path_cfg)).skip_discard_frame_cfg = ((1 as i32)) != 0;
                        if (*(path_cfg)).discard_init_frames {
                            (*(path_cfg)).discard_init_frames = ((0 as i32)) != 0;
                            (*(path_cfg)).num_frames_discard = (0 as u32);
                            atomic_dec((((&raw mut (*(csid_hw)).discard_frame_per_path)) as *mut atomic_t));
                            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_set_dynamic_switch_config\0".as_ptr()) as *const u8), (7900 as i32), ((b"CSID[%u] Reset discard config for %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}
 };
                        }
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 7910
unsafe extern "C" fn cam_ife_csid_ver2_set_csid_clock(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut clk_update: *mut cam_ife_csid_clock_update_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_clock_update_args);
    if (!(!(csid_hw).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    clk_update = ((cmd_args) as *mut cam_ife_csid_clock_update_args);
    (*(csid_hw)).clk_rate = (*(clk_update)).clk_rate;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_set_csid_clock\0".as_ptr()) as *const u8), (7924 as i32), ((b"CSID:%d, clk_rate=%lld\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(csid_hw)).clk_rate);
 };
}
 };
    return (0 as i32);
}

// source line 7929
unsafe extern "C" fn cam_ife_csid_ver2_mini_dump(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut md: *mut cam_ife_csid_ver2_mini_dump_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_mini_dump_data);
    let mut i: u32 = (0 as u32);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut md_res: *mut cam_ife_csid_ver2_res_mini_dump = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_res_mini_dump);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut md_args: *mut cam_hw_mini_dump_args = ((cmd_args) as *mut cam_hw_mini_dump_args);
    if (((*(md_args)).len) < ((3968u64))) {
        (*(md_args)).bytes_written = (0 as u64);
        return (0 as i32);
    }
    md = (((((*(md_args)).start_addr) as *mut u8)) as *mut cam_ife_csid_ver2_mini_dump_data);
    (*(md)).clk_rate = (*(csid_hw)).clk_rate;
    (*(md)).hw_state = (((*((*(csid_hw)).hw_info)).hw_state) as u8);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((12 as i32)) as u32)))) { break '__kf_loop_1; }
            res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node);
            path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
            if (!(!(path_cfg).is_null())) {
                continue '__kf_loop_1;
            }
            md_res = (((((((&raw mut (*(md)).res)) as *mut cam_ife_csid_ver2_res_mini_dump)).wrapping_offset((i) as isize))) as *mut cam_ife_csid_ver2_res_mini_dump);
            (*(md_res)).res_id = (*(res)).res_id;
            scnprintf((((&raw mut (*(md_res)).res_name)) as *mut u8), (((16 as i32)) as u64), (((((&raw mut (*(res)).res_name)) as *mut u8)) as *const u8));
            memcpy((((((&raw mut (*(md_res)).path_cfg)) as *mut cam_ife_csid_ver2_path_cfg)) as *mut core::ffi::c_void), ((path_cfg) as *const core::ffi::c_void), (280u64));
        }
    }
    memcpy((((((&raw mut (*(md)).rx_cfg)) as *mut cam_ife_csid_ver2_rx_cfg)) as *mut core::ffi::c_void), (((((&raw mut (*(csid_hw)).rx_cfg)) as *mut cam_ife_csid_ver2_rx_cfg)) as *const core::ffi::c_void), (60u64));
    memcpy((((((&raw mut (*(md)).flags)) as *mut cam_ife_csid_hw_flags)) as *mut core::ffi::c_void), (((((&raw mut (*(csid_hw)).flags)) as *mut cam_ife_csid_hw_flags)) as *const core::ffi::c_void), (15u64));
    memcpy((((((&raw mut (*(md)).cid_data)) as *mut cam_ife_csid_cid_data)) as *mut core::ffi::c_void), (((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)) as *const core::ffi::c_void), (224 as u64));
    (*(md_args)).bytes_written = (3968u64);
    return (0 as i32);
}

// source line 7972
unsafe extern "C" fn cam_ife_csid_ver2_user_dump_info(mut dump_struct: *mut core::ffi::c_void, mut addr_ptr: *mut u8) -> *mut core::ffi::c_void {
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut frame: u32 = (0 as u32);
    let mut val0: u32 = (0 as u32);
    let mut val1: u32 = (0 as u32);
    let mut val2: u32 = (0 as u32);
    res = ((dump_struct) as *mut cam_isp_resource_node);
    hw_info = (((*((*(res)).hw_intf)).hw_priv) as *mut cam_hw_info);
    csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    frame = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize)))).format_measure0_addr) as isize) as *mut core::ffi::c_void));
    val0 = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize)))).debug_camif_0_addr) as isize) as *mut core::ffi::c_void));
    val1 = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize)))).debug_camif_1_addr) as isize) as *mut core::ffi::c_void));
    val2 = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize)))).debug_halt_status_addr) as isize) as *mut core::ffi::c_void));
    addr = ((addr_ptr) as *mut u32);
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = ((((frame) >> (((*((*(csid_reg)).cmn_reg)).format_measure_height_shift_val) as u32))) & ((*((*(csid_reg)).cmn_reg)).format_measure_height_mask_val));
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = ((frame) & ((*((*(csid_reg)).cmn_reg)).format_measure_width_mask_val));
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = val0;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = val1;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = val2;
    return ((addr) as *mut core::ffi::c_void);
}

// source line 8012
unsafe extern "C" fn cam_ife_csid_ver2_user_dump(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut i: u32 = (0 as u32);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut dump_args: *mut cam_isp_hw_dump_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_dump_args);
    let mut rc: i32 = (0 as i32);
    if (((!(!(csid_hw).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_user_dump\0".as_ptr()) as *const u8), (8023 as i32), ((b"Invalid bus private data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    } else {
        if (((*((*(csid_hw)).hw_info)).hw_state) == ((0 as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_user_dump\0".as_ptr()) as *const u8), (8028 as i32), ((b"CSID:%u powered down\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    dump_args = ((cmd_args) as *mut cam_isp_hw_dump_args);
    rc = cam_common_user_dump_helper(((dump_args) as *mut core::ffi::c_void), Some(cam_common_user_dump_clock), (((*(csid_hw)).hw_info) as *mut core::ffi::c_void), (8u64), ((b"CLK_RATE_PRINT:\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_user_dump\0".as_ptr()) as *const u8), (8039 as i32), ((b"CSID:%u VER2: Clock dump failed, rc: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
        return rc;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((12 as i32)) as u32)))) { break '__kf_loop_1; }
            res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset((i) as isize))) as *mut cam_isp_resource_node);
            if (((*(res)).res_state) < ((((2 as i32)) as u32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_user_dump\0".as_ptr()) as *const u8), (8050 as i32), ((b"CSID:%u VER2: path inactive res ID: %d, continuing\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
}
 };
                continue '__kf_loop_1;
            }
            path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
            if (!(!(path_cfg).is_null())) {
                continue '__kf_loop_1;
            }
            rc = cam_common_user_dump_helper(((dump_args) as *mut core::ffi::c_void), Some(cam_ife_csid_ver2_user_dump_info), ((res) as *mut core::ffi::c_void), (4u64), ((b"CSID2_PATH.%s:\0".as_ptr()) as *const u8), (((&raw mut (*(res)).res_name)) as *mut u8));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_user_dump\0".as_ptr()) as *const u8), (8063 as i32), ((b"CSID:%u VER2: Info dump failed, rc:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
                return rc;
            }
        }
    }
    return (0 as i32);
}

// source line 8071
unsafe extern "C" fn cam_ife_csid_ver2_dual_sync_cfg(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut dual_sync_args: *mut cam_ife_csid_dual_sync_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_dual_sync_args);
    if (((!(!(csid_hw).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_dual_sync_cfg\0".as_ptr()) as *const u8), (8079 as i32), ((b"Invalid args %pK  %pK\0".as_ptr()) as *const u8), csid_hw, cmd_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    dual_sync_args = ((cmd_args) as *mut cam_ife_csid_dual_sync_args);
    (*(csid_hw)).sync_mode = (*(dual_sync_args)).sync_mode;
    (*(csid_hw)).dual_core_idx = (*(dual_sync_args)).dual_core_id;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_dual_sync_cfg\0".as_ptr()) as *const u8), (8089 as i32), ((b"CSID[%u] sync_mode %d dual_core_idx: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(csid_hw)).sync_mode, (*(csid_hw)).dual_core_idx);
 };
}
 };
    return (0 as i32);
}

// source line 8094
unsafe extern "C" fn cam_ife_csid_ver2_dump_crop_reg(mut hw_info: *mut cam_hw_info, mut path_id: *mut u32) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut path_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut hcrop: u32 = (0 as u32);
    let mut vcrop: u32 = (0 as u32);
    let mut cfg0: u32 = (0 as u32);
    let mut cfg1: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
    spin_lock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
    if (((((*((*(csid_hw)).hw_info)).hw_state) != ((((1 as i32)) as u32)))) || ((((*(path_id))) >= ((((12 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_dump_crop_reg\0".as_ptr()) as *const u8), (8115 as i32), ((b"CSID[%u] Invalid dev state :%d or path_id :%u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(csid_hw)).hw_info)).hw_state, (*(path_id)));
 };
        spin_unlock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
        return ((22 as i32)).wrapping_neg();
    }
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_dump_crop_reg\0".as_ptr()) as *const u8), (8126 as i32), ((b"CSID[%u] Clock Name=%s Clock Rate=%u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize)), cam_soc_util_get_applied_src_clk(soc_info, ((1 as i32)) != 0));
 };
    path_res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((*(path_id))) as isize))) as *mut cam_isp_resource_node);
    path_cfg = (((*(path_res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    if (((((*(path_res)).res_state) == ((((4 as i32)) as u32)))) && (!(path_cfg).is_null())) {
        path_reg = (*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(path_id))) as isize));
        hcrop = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).hcrop_addr) as isize) as *mut core::ffi::c_void));
        vcrop = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).vcrop_addr) as isize) as *mut core::ffi::c_void));
        cfg0 = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
        cfg1 = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg1_addr) as isize) as *mut core::ffi::c_void));
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_dump_crop_reg\0".as_ptr()) as *const u8), (8137 as i32), ((b"CSID[%u] %s HCROP=0x%x VCROP=0x%x, CFG0=0x%x CFG1=0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(path_res)).res_name)) as *mut u8), hcrop, vcrop, cfg0, cfg1);
 };
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_dump_crop_reg\0".as_ptr()) as *const u8), (8140 as i32), ((b"CSID[%u] %s width=%d height=%d start line:%d end line:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(path_res)).res_name)) as *mut u8), (*(path_cfg)).width, (*(path_cfg)).height, (*(path_cfg)).start_line, (*(path_cfg)).end_line);
 };
    }
    spin_unlock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
    return rc;
}

// source line 8147
unsafe extern "C" fn cam_ife_csid_ver2_set_discard_frame_cfg(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut discard_config: *mut cam_ife_csid_discard_init_frame_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_discard_init_frame_args);
    '__lbl_end: {
        discard_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_discard_init_frame_args);
        if (!(!(csid_hw).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        discard_config = ((cmd_args) as *mut cam_ife_csid_discard_init_frame_args);
        if (((*(discard_config)).num_frames) == ((4294967295 as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_set_discard_frame_cfg\0".as_ptr()) as *const u8), (8163 as i32), ((b"CSID[%u] Invalid number of frames: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(discard_config)).num_frames);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((*(discard_config)).num_frames) != 0)) {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_set_discard_frame_cfg\0".as_ptr()) as *const u8), (8168 as i32), ((b"CSID[%u] No discard requested\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
            return (0 as i32);
        }
        res = (*(discard_config)).res;
        if (((((*(res)).res_type) != ((((3 as i32)) as u32)))) || ((((*(res)).res_id) >= ((((12 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_set_discard_frame_cfg\0".as_ptr()) as *const u8), (8177 as i32), ((b"CSID[%u] Invalid res_type: %d res id: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(res)).res_state) == ((((2 as i32)) as u32)))) || ((((*(res)).res_state) == ((((3 as i32)) as u32))))) {
            path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
            if ((((((*(path_cfg)).skip_discard_frame_cfg) as i32)) != 0) || (((((*(path_cfg)).discard_init_frames) as i32)) != 0)) {
                break '__lbl_end;
            }
            (*(path_cfg)).discard_init_frames = ((1 as i32)) != 0;
            (*(path_cfg)).sof_cnt = (0 as u32);
            (*(path_cfg)).num_frames_discard = (*(discard_config)).num_frames;
            atomic_inc((((&raw mut (*(csid_hw)).discard_frame_per_path)) as *mut atomic_t));
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_set_discard_frame_cfg\0".as_ptr()) as *const u8), (8196 as i32), ((b"CSID[%u] discard num of frames: %u for path: %s discard_ref_cnt: %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(discard_config)).num_frames, (((&raw mut (*(res)).res_name)) as *mut u8), atomic_read((((((&raw mut (*(csid_hw)).discard_frame_per_path)) as *mut atomic_t)) as *const atomic_t)));
 };
}
 };
        }
    } // label: end
    return (0 as i32);
    0 as i32
}

// source line 8203
unsafe extern "C" fn cam_ife_csid_ver2_rdi_lcr_cfg(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut res: *mut cam_isp_resource_node = ((cmd_args) as *mut cam_isp_resource_node);
    if (((!(!(csid_hw).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rdi_lcr_cfg\0".as_ptr()) as *const u8), (8212 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    if (((((((!(!(path_cfg).is_null()))) || ((!(!(path_reg).is_null()))))) || ((!(((*(path_reg)).capabilities) != 0))))) || ((!(((((((*(path_reg)).capabilities) as u64)) & ((1 as u64)))) != 0)))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rdi_lcr_cfg\0".as_ptr()) as *const u8), (8224 as i32), ((b"CSID[%u] Invalid res %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!((*(path_cfg)).sfe_shdr))) && ((((*(res)).res_id) != ((0 as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rdi_lcr_cfg\0".as_ptr()) as *const u8), (8231 as i32), ((b"CSID[%u] Invalid res: %s, capabilities 0x%x sfe_shdr: %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), (*(path_reg)).capabilities, (((*(path_cfg)).sfe_shdr) as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((((&raw mut (*(path_cfg)).path_format)) as *mut cam_ife_csid_path_format)).wrapping_offset(((0 as i32)) as isize))).packing_fmt) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_rdi_lcr_cfg\0".as_ptr()) as *const u8), (8243 as i32), ((b"CSID[%u] [%s] LCR not supported in_format %d out_format %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), (*((((&raw mut (*(path_cfg)).in_format)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*(path_cfg)).out_format);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(path_cfg)).csid_out_unpack_msb)) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver2_rdi_lcr_cfg\0".as_ptr()) as *const u8), (8253 as i32), ((b"CSID[%u] [%s] Input data to LCR is in LSB, in_format %d out_format %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), (*((((&raw mut (*(path_cfg)).in_format)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*(path_cfg)).out_format);
 };
    }
    if ((*(csid_hw)).flags).sfe_en {
        { let __lp = ((&raw mut ((*(csid_hw)).top_cfg).rdi_lcr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((1 as u64)) << (((*(res)).res_id) as u32))) << (((*((*(csid_reg)).top_reg)).rdi_lcr_shift_val) as u32))) as u32))); *__lp = __nv; __nv };
    }
    ((*(csid_hw)).flags).rdi_lcr_en = ((1 as i32)) != 0;
    (*(path_cfg)).lcr_en = ((1 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_rdi_lcr_cfg\0".as_ptr()) as *const u8), (8263 as i32), ((b"CSID[%u] %s top_cfg %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), ((*(csid_hw)).top_cfg).rdi_lcr);
 };
}
 };
    return (0 as i32);
}

// source line 8268
unsafe extern "C" fn cam_ife_csid_init_config_update(mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut init_cfg: *mut cam_isp_hw_init_config_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_init_config_update);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    '__lbl_end: {
        init_cfg = ((cmd_args) as *mut cam_isp_hw_init_config_update);
        res = (*(init_cfg)).node_res;
        path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
        if ((((arg_size) as u64)) != ((16u64))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_init_config_update\0".as_ptr()) as *const u8), (8278 as i32), ((b"Invalid args size expected: %zu actual: %zu\0".as_ptr()) as *const u8), (16u64), arg_size);
 };
            return ((22 as i32)).wrapping_neg();
        }
        path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
        if (!((*(path_cfg)).handle_camif_irq)) {
            break '__lbl_end;
        }
        (*(path_cfg)).epoch_cfg = { let __a: u32 = (((((*(path_cfg)).end_line).wrapping_sub((*(path_cfg)).start_line))).wrapping_mul(((*((*(init_cfg)).init_config)).epoch_cfg).epoch_factor)); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        if (((*(path_cfg)).epoch_cfg) > ((*(path_cfg)).end_line)) {
            (*(path_cfg)).epoch_cfg = (*(path_cfg)).end_line;
        }
        if ((((*(path_cfg)).horizontal_bin) != 0) || (((*(path_cfg)).qcfa_bin) != 0)) {
            { let __lp = ((&raw mut (*(path_cfg)).epoch_cfg)) as *mut u32; let __old = *__lp; let __nv = (__old >> (((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_init_config_update\0".as_ptr()) as *const u8), (8298 as i32), ((b"Init Update for res_name: %s epoch_factor: %x\0".as_ptr()) as *const u8), (((&raw mut (*(res)).res_name)) as *mut u8), (*(path_cfg)).epoch_cfg);
 };
}
 };
    } // label: end
    return (0 as i32);
    0 as i32
}

// source line 8303
unsafe extern "C" fn cam_ife_csid_ver2_dump_irq_desc(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut args: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut offset: i32 = (0 as i32);
    let mut inject_params: *mut cam_isp_irq_inject_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_irq_inject_param);
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    if (!(!(args).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_dump_irq_desc\0".as_ptr()) as *const u8), (8311 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    inject_params = ((args) as *mut cam_isp_irq_inject_param);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
    { let __old = offset; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (*(inject_params)).line_buf)) as *mut u8)).wrapping_offset((offset) as isize), (((((1500 as i32)).wrapping_sub(offset))) as u64), ((b"Printing executable IRQ for hw_type: CSID reg_unit: %d\n\0".as_ptr()) as *const u8), (*(inject_params)).reg_unit)); offset = __nv; __nv };
    match (((*(inject_params)).reg_unit) as i128) {
        0 => '__kf_sw_1: {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
                    { let __old = offset; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (*(inject_params)).line_buf)) as *mut u8)).wrapping_offset((offset) as isize), (((((1500 as i32)).wrapping_sub(offset))) as u64), ((b"TOP_IRQ_STATUS_REG[%d]:\n\0".as_ptr()) as *const u8), i)); offset = __nv; __nv };
                    {
                        j = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as u32)) < ((*((*(csid_reg)).num_top_err_irqs).wrapping_offset((i) as isize))))) { break '__kf_loop_3; }
                            if (!((((*((((((((*(csid_reg)).top_irq_desc) as *mut [cam_ife_csid_top_irq_desc; 32])).wrapping_offset((i) as isize))) as *const cam_ife_csid_top_irq_desc)).wrapping_offset((j) as isize))).bitmask) != 0)) {
                                break '__kf_loop_3;
                            }
                            { let __old = offset; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (*(inject_params)).line_buf)) as *mut u8)).wrapping_offset((offset) as isize), (((((1500 as i32)).wrapping_sub(offset))) as u64), ((b"%#12x : %s - %s\n\0".as_ptr()) as *const u8), ((*((((((((*(csid_reg)).top_irq_desc) as *mut [cam_ife_csid_top_irq_desc; 32])).wrapping_offset((i) as isize))) as *const cam_ife_csid_top_irq_desc)).wrapping_offset((j) as isize))).bitmask, ((*((((((((*(csid_reg)).top_irq_desc) as *mut [cam_ife_csid_top_irq_desc; 32])).wrapping_offset((i) as isize))) as *const cam_ife_csid_top_irq_desc)).wrapping_offset((j) as isize))).err_name, ((*((((((((*(csid_reg)).top_irq_desc) as *mut [cam_ife_csid_top_irq_desc; 32])).wrapping_offset((i) as isize))) as *const cam_ife_csid_top_irq_desc)).wrapping_offset((j) as isize))).desc)); offset = __nv; __nv };
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((2 as i32)))) { break '__kf_loop_4; }
                    { let __old = offset; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (*(inject_params)).line_buf)) as *mut u8)).wrapping_offset((offset) as isize), (((((1500 as i32)).wrapping_sub(offset))) as u64), ((b"RX_IRQ_STATUS_REG[%d]:\n\0".as_ptr()) as *const u8), i)); offset = __nv; __nv };
                    {
                        j = (0 as i32);
                        let mut __kf_first_5: bool = true;
                        '__kf_loop_5: loop {
                            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as u32)) < ((*((*(csid_reg)).num_rx_err_irqs).wrapping_offset((i) as isize))))) { break '__kf_loop_5; }
                            if (!((((*((((((((*(csid_reg)).rx_irq_desc) as *mut [cam_ife_csid_irq_desc; 32])).wrapping_offset((i) as isize))) as *const cam_ife_csid_irq_desc)).wrapping_offset((j) as isize))).bitmask) != 0)) {
                                break '__kf_loop_5;
                            }
                            { let __old = offset; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (*(inject_params)).line_buf)) as *mut u8)).wrapping_offset((offset) as isize), (((((1500 as i32)).wrapping_sub(offset))) as u64), ((b"%#12x : %s\n\0".as_ptr()) as *const u8), ((*((((((((*(csid_reg)).rx_irq_desc) as *mut [cam_ife_csid_irq_desc; 32])).wrapping_offset((i) as isize))) as *const cam_ife_csid_irq_desc)).wrapping_offset((j) as isize))).bitmask, ((*((((((((*(csid_reg)).rx_irq_desc) as *mut [cam_ife_csid_irq_desc; 32])).wrapping_offset((i) as isize))) as *const cam_ife_csid_irq_desc)).wrapping_offset((j) as isize))).desc)); offset = __nv; __nv };
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        2 | 3 | 4 | 5 | 6 | 7 | 8 => '__kf_sw_1: {
            {
                i = (0 as i32);
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(csid_reg)).num_path_err_irqs))) { break '__kf_loop_6; }
                    { let __old = offset; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (*(inject_params)).line_buf)) as *mut u8)).wrapping_offset((offset) as isize), (((((1500 as i32)).wrapping_sub(offset))) as u64), ((b"%#12x : %s\n\0".as_ptr()) as *const u8), ((*((*(csid_reg)).path_irq_desc).wrapping_offset((i) as isize))).bitmask, ((*((*(csid_reg)).path_irq_desc).wrapping_offset((i) as isize))).desc)); offset = __nv; __nv };
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            scnprintf(((((&raw mut (*(inject_params)).line_buf)) as *mut u8)).wrapping_offset((offset) as isize), (((((1500 as i32)).wrapping_sub(offset))) as u64), ((b"No matched reg unit for injection\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 8385
unsafe extern "C" fn cam_ife_csid_ver2_irq_inject(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut args: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut irq_set_addr: u32 = (0 as u32);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut inject_params: *mut cam_isp_irq_inject_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_irq_inject_param);
    let mut csid_reg: *const cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_reg_info);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(args).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_irq_inject\0".as_ptr()) as *const u8), (8396 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    inject_params = ((args) as *mut cam_isp_irq_inject_param);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info)) as *const cam_ife_csid_ver2_reg_info);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    match (((*(inject_params)).reg_unit) as i128) {
        0 => '__kf_sw_1: {
            {
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
                        {
                            j = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as u32)) < ((*((*(csid_reg)).num_top_err_irqs).wrapping_offset((i) as isize))))) { break '__kf_loop_3; }
                                if ((((*((((((((*(csid_reg)).top_irq_desc) as *mut [cam_ife_csid_top_irq_desc; 32])).wrapping_offset((i) as isize))) as *const cam_ife_csid_top_irq_desc)).wrapping_offset((j) as isize))).bitmask) == ((((*(inject_params)).irq_mask) as u32))) {
                                    irq_set_addr = (*((((&raw const (*((*(csid_reg)).cmn_reg)).top_irq_set_addr)) as *const u32)).wrapping_offset((i) as isize));
                                    break '__kf_loop_3;
                                }
                            }
                        }
                    }
                }
                break '__kf_sw_1;
            }
        },
        1 => '__kf_sw_1: {
            {
                {
                    i = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((2 as i32)))) { break '__kf_loop_4; }
                        {
                            j = (0 as i32);
                            let mut __kf_first_5: bool = true;
                            '__kf_loop_5: loop {
                                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as u32)) < ((*((*(csid_reg)).num_rx_err_irqs).wrapping_offset((i) as isize))))) { break '__kf_loop_5; }
                                if ((((*((((((((*(csid_reg)).rx_irq_desc) as *mut [cam_ife_csid_irq_desc; 32])).wrapping_offset((i) as isize))) as *const cam_ife_csid_irq_desc)).wrapping_offset((j) as isize))).bitmask) == ((((*(inject_params)).irq_mask) as u32))) {
                                    irq_set_addr = (*((((&raw const (*((*(csid_reg)).csi2_reg)).irq_set_addr)) as *const u32)).wrapping_offset((i) as isize));
                                    break '__kf_loop_5;
                                }
                            }
                        }
                    }
                }
                break '__kf_sw_1;
            }
        },
        2 => '__kf_sw_1: {
            {
                irq_set_addr = (*((*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((5 as i32)) as isize)))).irq_set_addr;
                break '__kf_sw_1;
            }
        },
        3 => '__kf_sw_1: {
            {
                irq_set_addr = (*((*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((6 as i32)) as isize)))).irq_set_addr;
                break '__kf_sw_1;
            }
        },
        4 => '__kf_sw_1: {
            {
                irq_set_addr = (*((*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((0 as i32)) as isize)))).irq_set_addr;
                break '__kf_sw_1;
            }
        },
        5 => '__kf_sw_1: {
            {
                irq_set_addr = (*((*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((1 as i32)) as isize)))).irq_set_addr;
                break '__kf_sw_1;
            }
        },
        6 => '__kf_sw_1: {
            {
                irq_set_addr = (*((*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((2 as i32)) as isize)))).irq_set_addr;
                break '__kf_sw_1;
            }
        },
        7 => '__kf_sw_1: {
            {
                irq_set_addr = (*((*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((3 as i32)) as isize)))).irq_set_addr;
                break '__kf_sw_1;
            }
        },
        8 => '__kf_sw_1: {
            {
                irq_set_addr = (*((*((((&raw const (*(csid_reg)).path_reg)) as *const *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((4 as i32)) as isize)))).irq_set_addr;
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_irq_inject\0".as_ptr()) as *const u8), (8469 as i32), ((b"No matched reg unit for injection\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    cam_io_w_mb((((*(inject_params)).irq_mask) as u32), (((mem_base) as *mut u8).wrapping_offset((irq_set_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((16 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).irq_cmd_addr) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_irq_inject\0".as_ptr()) as *const u8), (8476 as i32), ((b"Injected : irq_mask %#x set_reg_offset %#x\0".as_ptr()) as *const u8), (*(inject_params)).irq_mask, irq_set_addr);
 };
    return (0 as i32);
}

// source line 8481
unsafe extern "C" fn cam_ife_csid_ver2_reset_out_of_sync_cnt(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut args: *mut core::ffi::c_void) -> i32 {
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    res = (*(((args) as *mut cam_csid_reset_out_of_sync_count_args))).node_res;
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    if (!(!(path_cfg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_reset_out_of_sync_cnt\0".as_ptr()) as *const u8), (8491 as i32), ((b"Invalid res %s\0".as_ptr()) as *const u8), (((&raw mut (*(res)).res_name)) as *mut u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    atomic_set((((&raw mut (*(path_cfg)).switch_out_of_sync_cnt)) as *mut atomic_t), (0 as i32));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_reset_out_of_sync_cnt\0".as_ptr()) as *const u8), (8499 as i32), ((b"Reset out of sync cnt for res:%s\0".as_ptr()) as *const u8), (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}
 };
    return (0 as i32);
}

// source line 8504
unsafe extern "C" fn cam_ife_csid_ver2_drv_config(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut drv_config: *mut cam_ife_csid_drv_config_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_drv_config_args);
    let mut cfg0_val: u32 = (0 as u32);
    let mut cfg1_val: u32 = (0 as u32);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: i32 = 0 as i32;
    if (((!(!(csid_hw).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_drv_config\0".as_ptr()) as *const u8), (8515 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    drv_config = ((cmd_args) as *mut cam_ife_csid_drv_config_args);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    cfg0_val = (((((((*(drv_config)).drv_en) as i32)) << (((*((*(csid_reg)).cmn_reg)).drv_en_shift) as u32))) as u32);
    if (*(drv_config)).is_init_config {
        if ((((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((5 as i32)) as isize))).res_state) >= ((((2 as i32)) as u32))) {
            cfg1_val = (*((((&raw const (*((*(csid_reg)).cmn_reg)).drv_rup_en_val_map)) as *const u32)).wrapping_offset(((5 as i32)) as isize));
        } else {
            if ((((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((0 as i32)) as isize))).res_state) >= ((((2 as i32)) as u32))) {
                cfg1_val = (*((((&raw const (*((*(csid_reg)).cmn_reg)).drv_rup_en_val_map)) as *const u32)).wrapping_offset(((0 as i32)) as isize));
            } else {
                if ((((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((6 as i32)) as isize))).res_state) >= ((((2 as i32)) as u32))) {
                    cfg1_val = (*((((&raw const (*((*(csid_reg)).cmn_reg)).drv_rup_en_val_map)) as *const u32)).wrapping_offset(((6 as i32)) as isize));
                } else {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_drv_config\0".as_ptr()) as *const u8), (8540 as i32), ((b"CSID:%u Failed to configure rup_en for drv\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
        cam_io_w_mb(cfg1_val, (((mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).drv_cfg1_addr) as isize) as *mut core::ffi::c_void));
        (*(csid_hw)).drv_init_done = ((1 as i32)) != 0;
    }
    if (!((*(csid_hw)).drv_init_done)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_drv_config\0".as_ptr()) as *const u8), (8550 as i32), ((b"CSID:%u Failed to update drv config, init config not done\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            { let __old = cfg0_val; let __nv = (__old | ((if ((((((*(drv_config)).path_idle_en) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0 { (*((((&raw const (*((*(csid_reg)).cmn_reg)).drv_path_idle_en_val_map)) as *const u32)).wrapping_offset((i) as isize)) } else { (0 as u32) }))); cfg0_val = __nv; __nv };
        }
    }
    cam_io_w_mb(cfg0_val, (((mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).drv_cfg0_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((*(drv_config)).timeout_val, (((mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).drv_cfg2_addr) as isize) as *mut core::ffi::c_void));
    if (debug_drv) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver2_drv_config\0".as_ptr()) as *const u8), (8567 as i32), ((b"CSID[%u] sfe_en:%s DRV config init_req:%s cfg0_val:0x%x cfg1_val:0x%x cfg2_val:0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (if (((((*(csid_hw)).flags).sfe_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if ((((*(drv_config)).is_init_config) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), cfg0_val, cfg1_val, (*(drv_config)).timeout_val);
 };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_drv_config\0".as_ptr()) as *const u8), (8573 as i32), ((b"CSID[%u] sfe_en:%s DRV config init_req:%s cfg0_val:0x%x cfg1_val:0x%x cfg2_val:0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (if (((((*(csid_hw)).flags).sfe_en) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if ((((*(drv_config)).is_init_config) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), cfg0_val, cfg1_val, (*(drv_config)).timeout_val);
 };
}
 };
    return (0 as i32);
}

// source line 8578
unsafe extern "C" fn cam_ife_csid_ver2_irq_comp_cfg(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut comp_cfg_mask: u32 = (0 as u32);
    let mut size: u64 = (0 as u64);
    let mut comp_cfg: *mut cam_isp_irq_comp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_irq_comp_cfg);
    let mut reg_info: *const cam_ife_csid_ver2_mc_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_mc_reg_info);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut cdm_args: *mut cam_isp_hw_get_cmd_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_get_cmd_update);
    let mut reg_val_pair: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    if ((((arg_size) as u64)) != ((56u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_irq_comp_cfg\0".as_ptr()) as *const u8), (8592 as i32), ((b"CSID %u Invalid args size expected: %zu actual: %zu\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (56u64), arg_size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_args = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    if (!(!(cdm_args).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_irq_comp_cfg\0".as_ptr()) as *const u8), (8598 as i32), ((b"CSID:%u Error, Invalid args\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    comp_cfg = (((*(cdm_args)).data) as *mut cam_isp_irq_comp_cfg);
    reg_info = (*((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info))).ipp_mc_reg;
    if (!(!(reg_info).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_irq_comp_cfg\0".as_ptr()) as *const u8), (8607 as i32), ((b"No multi-context support in CSID[%u]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
        return (0 as i32);
    }
    comp_cfg_mask = ((((core::ptr::read_unaligned(((&raw mut (*(comp_cfg)).ipp_src_ctxt_mask)) as *const u32)) << (((*(reg_info)).ipp_src_ctxt_mask_shift) as u32))) | (((core::ptr::read_unaligned(((&raw mut (*(comp_cfg)).ipp_dst_comp_mask)) as *const u32)) << (((*(reg_info)).ipp_dst_ctxt_mask_shift) as u32))));
    cdm_util_ops = (((*((*(cdm_args)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    size = (((((*(cdm_util_ops)).cdm_required_size_reg_random).unwrap_unchecked())((((1 as i32)) as u32))) as u64);
    if ((((size).wrapping_mul((((4 as i32)) as u64)))) > (((((*(cdm_args)).cmd).size) as u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_irq_comp_cfg\0".as_ptr()) as *const u8), (8619 as i32), ((b"CSID:%u buf size:%d is not sufficient, expected: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*(cdm_args)).cmd).size, ((size).wrapping_mul((((4 as i32)) as u64))));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(reg_info)).irq_comp_cfg0_addr;
    (*((((&raw mut (reg_val_pair))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = comp_cfg_mask;
    (((*(cdm_util_ops)).cdm_write_regrandom).unwrap_unchecked())(((*(cdm_args)).cmd).cmd_buf_addr, (((1 as i32)) as u32), (((&raw mut (reg_val_pair))) as *mut u32));
    ((*(cdm_args)).cmd).used_bytes = ((((size).wrapping_mul((((4 as i32)) as u64)))) as u32);
    return (0 as i32);
}

// source line 8632
unsafe extern "C" fn cam_ife_csid_ver2_get_primary_sof_timer_reg_addr(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut sof_addr: *mut cam_ife_csid_ts_reg_addr) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csid_res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut path_reg: *const cam_ife_csid_ver2_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver2_path_reg_info);
    if (((!(!(csid_hw).is_null()))) || ((((*(sof_addr)).res_id) >= ((((12 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_get_primary_sof_timer_reg_addr\0".as_ptr()) as *const u8), (8643 as i32), ((b"Invalid params, csid_hw is null: %s, res_id: %u\0".as_ptr()) as *const u8), (if !(csid_hw).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (*(sof_addr)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    csid_res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((*(sof_addr)).res_id) as isize))) as *mut cam_isp_resource_node);
    path_reg = (*((((&raw mut (*(csid_reg)).path_reg)) as *mut *const cam_ife_csid_ver2_path_reg_info)).wrapping_offset(((*(sof_addr)).res_id) as isize));
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    (*(sof_addr)).curr0_ts_addr = (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).timestamp_curr0_sof_addr) as isize) as *mut core::ffi::c_void);
    (*(sof_addr)).curr1_ts_addr = (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).timestamp_curr1_sof_addr) as isize) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 8661
unsafe extern "C" fn cam_ife_csid_ver2_get_num_dt_supported(mut csid_hw: *mut cam_ife_csid_ver2_hw) -> i32 {
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut num_dt: i32 = 0 as i32;
    if core::hint::unlikely((!(!(csid_hw).is_null()))) {
        return (0 as i32);
    }
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    if (!(((*((*(csid_reg)).cmn_reg)).multi_vcdt_supported) != 0)) {
        return (1 as i32);
    }
    num_dt = (((if ((*((*(csid_reg)).cmn_reg)).num_dt_supported) != 0 { (*((*(csid_reg)).cmn_reg)).num_dt_supported } else { (((2 as i32)) as u32) })) as i32);
    return num_dt;
}

// source line 8682
unsafe extern "C" fn cam_ife_csid_ver2_path_exp_info_update(mut csid_hw: *mut cam_ife_csid_ver2_hw, mut exp_info: *mut cam_ife_csid_exp_info_update_args) -> i32 {
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    if (((!(!(csid_hw).is_null()))) || ((!(!(exp_info).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_path_exp_info_update\0".as_ptr()) as *const u8), (8690 as i32), ((b"Invalid params, csid_hw is null: %s, exp_info is null: %s\0".as_ptr()) as *const u8), (if !(csid_hw).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(exp_info).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(exp_info)).num_sensor_out_exp) > ((((1 as i32)) as u32)))) && ((((*(exp_info)).num_sensor_out_exp) > ((*(exp_info)).num_process_exp)))) {
        path_cfg = ((((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((*(exp_info)).last_exp_res_id) as isize))).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    } else {
        path_cfg = ((((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((5 as i32)) as isize))).res_priv) as *mut cam_ife_csid_ver2_path_cfg);
    }
    if (!(!(path_cfg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_path_exp_info_update\0".as_ptr()) as *const u8), (8703 as i32), ((b"NULL path_cfg for exp info update\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(csid_hw)).flags).last_exp_valid = (*(exp_info)).last_exp_valid;
    (*(path_cfg)).allow_epoch_cb = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 8713
unsafe extern "C" fn cam_ife_csid_ver2_process_cmd(mut hw_priv: *mut core::ffi::c_void, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    if (((!(!(hw_priv).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_process_cmd\0".as_ptr()) as *const u8), (8721 as i32), ((b"CSID: Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    hw_info = ((hw_priv) as *mut cam_hw_info);
    csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver2_hw);
    match ((cmd_type) as i128) {
        45 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_get_time_stamp(csid_hw, cmd_args);
            if (((((((*(csid_hw)).debug_info).debug_val) as u64)) & ((128 as u64)))) != 0 {
                cam_ife_csid_ver2_print_hbi_vbi(csid_hw);
            }
            ((*(csid_hw)).counters).crc_error_irq_count = (0 as u32);
            break '__kf_sw_1;
        },
        46 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_set_debug(csid_hw, ((cmd_args) as *mut cam_ife_csid_debug_cfg_args));
            break '__kf_sw_1;
        },
        47 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_sof_irq_debug(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_set_csid_clock(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        49 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_top_cfg(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            rc = cam_ife_csid_get_base((((&raw mut (*(hw_info)).soc_info)) as *mut cam_hw_soc_info), (0 as u32), cmd_args, ((arg_size) as u64));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_reg_update(csid_hw, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        51 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_dual_sync_cfg(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        67 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_mini_dump(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        70 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_user_dump(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        50 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_program_offline_go_cmd(csid_hw, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        53 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_set_dynamic_switch_config(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        42 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            {
                let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
                (*(((cmd_args) as *mut *mut cam_hw_soc_info))) = soc_info;
                break '__kf_sw_1;
            }
        },
        54 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_set_discard_frame_cfg(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        71 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_rdi_lcr_cfg(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        48 => '__kf_sw_1: {
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        66 => '__kf_sw_1: {
            rc = cam_ife_csid_init_config_update(cmd_args, arg_size);
            break '__kf_sw_1;
        },
        72 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_drv_config(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        52 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_reset_out_of_sync_cnt(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        73 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_dump_crop_reg(hw_info, ((cmd_args) as *mut u32));
            break '__kf_sw_1;
        },
        75 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_irq_comp_cfg(csid_hw, cmd_args, arg_size);
            break '__kf_sw_1;
        },
        76 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_irq_inject(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        77 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_dump_irq_desc(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        78 => '__kf_sw_1: {
            {
                let mut sof_addr_args: *mut cam_ife_csid_ts_reg_addr = ((cmd_args) as *mut cam_ife_csid_ts_reg_addr);
                if (!((*(sof_addr_args)).get_addr)) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_process_cmd\0".as_ptr()) as *const u8), (8825 as i32), ((b"CSID does not support set of primary SOF ts addr\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                } else {
                    rc = cam_ife_csid_ver2_get_primary_sof_timer_reg_addr(csid_hw, sof_addr_args);
                }
            }
            break '__kf_sw_1;
        },
        44 => '__kf_sw_1: {
            {
                let mut csid_cap: *mut cam_isp_hw_cap = ((cmd_args) as *mut cam_isp_hw_cap);
                (*(csid_cap)).max_dt_supported = ((cam_ife_csid_ver2_get_num_dt_supported(csid_hw)) as u32);
                if (!(((*(csid_cap)).max_dt_supported) != 0)) {
                    rc = ((22 as i32)).wrapping_neg();
                }
            }
            break '__kf_sw_1;
        },
        82 => '__kf_sw_1: {
            rc = cam_ife_csid_ver2_path_exp_info_update(csid_hw, ((cmd_args) as *mut cam_ife_csid_exp_info_update_args));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_process_cmd\0".as_ptr()) as *const u8), (8846 as i32), ((b"CSID:%u unsupported cmd:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, cmd_type);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 8854
unsafe extern "C" fn cam_ife_csid_irq(mut irq_num: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = ((data) as *mut cam_ife_csid_ver2_hw);
    if (!(!(csid_hw).is_null())) {
        return (0 as u32);
    }
    return cam_irq_controller_handle_irq(irq_num, (*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), (0 as i32));
}

// source line 8866
unsafe extern "C" fn cam_ife_csid_ver2_free_res(mut csid_hw: *mut cam_ife_csid_ver2_hw) {
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut num_paths: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    num_paths = (*((*(csid_reg)).cmn_reg)).num_udis;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_paths))) { break '__kf_loop_1; }
            res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((((7 as i32)).wrapping_add(i))) as isize))) as *mut cam_isp_resource_node);
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(res)).res_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(res)).res_priv) as *const core::ffi::c_void)); } });
            (*(res)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
    }
    num_paths = (*((*(csid_reg)).cmn_reg)).num_rdis;
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_paths))) { break '__kf_loop_2; }
            res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((((0 as i32)).wrapping_add(i))) as isize))) as *mut cam_isp_resource_node);
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(res)).res_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(res)).res_priv) as *const core::ffi::c_void)); } });
            (*(res)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((5 as i32)) as isize))).res_priv) as *const core::ffi::c_void)); } } else { { kvfree(((((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((5 as i32)) as isize))).res_priv) as *const core::ffi::c_void)); } });
    ((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((5 as i32)) as isize))).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((10 as i32)) as isize))).res_priv) as *const core::ffi::c_void)); } } else { { kvfree(((((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((10 as i32)) as isize))).res_priv) as *const core::ffi::c_void)); } });
    ((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((10 as i32)) as isize))).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((11 as i32)) as isize))).res_priv) as *const core::ffi::c_void)); } } else { { kvfree(((((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((11 as i32)) as isize))).res_priv) as *const core::ffi::c_void)); } });
    ((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((11 as i32)) as isize))).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((6 as i32)) as isize))).res_priv) as *const core::ffi::c_void)); } } else { { kvfree(((((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((6 as i32)) as isize))).res_priv) as *const core::ffi::c_void)); } });
    ((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((6 as i32)) as isize))).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 8902
unsafe extern "C" fn cam_ife_ver2_hw_alloc_res(mut res: *mut cam_isp_resource_node, mut res_type: u32, mut hw_intf: *mut cam_hw_intf, mut res_id: u32) -> i32 {
    let mut path_cfg: *mut cam_ife_csid_ver2_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_path_cfg);
    path_cfg = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((280u64), (3264 as u32), ((b"cam_ife_ver2_hw_alloc_res\0".as_ptr()) as *const u8), (8911 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((280u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((280u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_ife_csid_ver2_path_cfg);
    if (!(!(path_cfg).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(res)).res_id = res_id;
    (*(res)).res_type = res_type;
    (*(res)).res_state = (((1 as i32)) as u32);
    (*(res)).hw_intf = hw_intf;
    (*(res)).res_priv = ((path_cfg) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 8925
unsafe extern "C" fn cam_ife_csid_ver2_hw_init_path_res(mut csid_hw: *mut cam_ife_csid_ver2_hw) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut res_id: i32 = 0 as i32;
    '__lbl_free_res: {
        rc = (0 as i32);
        res_id = ((1 as i32)).wrapping_neg();
        csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*((*(csid_reg)).cmn_reg)).num_pix))) { break '__kf_loop_1; }
                match ((i) as i128) {
                    0 => '__kf_sw_2: {
                        res_id = (5 as i32);
                        break '__kf_sw_2;
                    },
                    1 => '__kf_sw_2: {
                        res_id = (10 as i32);
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        res_id = (11 as i32);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        res_id = ((1 as i32)).wrapping_neg();
                        break '__kf_sw_2;
                    },
                }
                if ((res_id) == (((1 as i32)).wrapping_neg())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_hw_init_path_res\0".as_ptr()) as *const u8), (8956 as i32), ((b"CSID: %d Invalid res_id idx:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, i);
 };
                    break '__lbl_free_res;
                }
                res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset((res_id) as isize))) as *mut cam_isp_resource_node);
                rc = cam_ife_ver2_hw_alloc_res(res, (((3 as i32)) as u32), (*(csid_hw)).hw_intf, ((res_id) as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_hw_init_path_res\0".as_ptr()) as *const u8), (8965 as i32), ((b"CSID: %d IPP_%d res init fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, i);
 };
                    break '__lbl_free_res;
                }
                scnprintf((((&raw mut ((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset((res_id) as isize))).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"IPP_%d\0".as_ptr()) as *const u8), i);
            }
        }
        if ((*((*(csid_reg)).cmn_reg)).num_ppp) != 0 {
            res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((6 as i32)) as isize))) as *mut cam_isp_resource_node);
            rc = cam_ife_ver2_hw_alloc_res(res, (((3 as i32)) as u32), (*(csid_hw)).hw_intf, (((6 as i32)) as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_hw_init_path_res\0".as_ptr()) as *const u8), (8982 as i32), ((b"CSID: %u PPP res init fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                break '__lbl_free_res;
            }
            scnprintf((((&raw mut ((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((6 as i32)) as isize))).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"PPP\0".as_ptr()) as *const u8));
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*((*(csid_reg)).cmn_reg)).num_rdis))) { break '__kf_loop_3; }
                res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((((0 as i32)).wrapping_add(i))) as isize))) as *mut cam_isp_resource_node);
                rc = cam_ife_ver2_hw_alloc_res(res, (((3 as i32)) as u32), (*(csid_hw)).hw_intf, (((((0 as i32)).wrapping_add(i))) as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_hw_init_path_res\0".as_ptr()) as *const u8), (9000 as i32), ((b"CSID: %u RDI[%d] res init fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, i);
 };
                    break '__lbl_free_res;
                }
                scnprintf((((&raw mut (*(res)).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"RDI_%d\0".as_ptr()) as *const u8), i);
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*((*(csid_reg)).cmn_reg)).num_udis))) { break '__kf_loop_4; }
                res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((((7 as i32)).wrapping_add(i))) as isize))) as *mut cam_isp_resource_node);
                rc = cam_ife_ver2_hw_alloc_res(res, (((3 as i32)) as u32), (*(csid_hw)).hw_intf, (((((7 as i32)).wrapping_add(i))) as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_hw_init_path_res\0".as_ptr()) as *const u8), (9017 as i32), ((b"CSID: %u UDI[%d] res init fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, i);
 };
                    break '__lbl_free_res;
                }
                scnprintf((((&raw mut (*(res)).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"UDI_%d\0".as_ptr()) as *const u8), i);
            }
        }
        return rc;
    } // label: free_res
    cam_ife_csid_ver2_free_res(csid_hw);
    return rc;
    0 as i32
}

// source line 9030
unsafe extern "C" fn cam_ife_csid_hw_deinit_irq(mut csid_hw: *mut cam_ife_csid_ver2_hw) {
    let mut flags: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(csid_reg)).num_top_regs))) { break '__kf_loop_1; }
            cam_irq_controller_deinit((((((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))) as *mut *mut core::ffi::c_void));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(csid_reg)).num_rx_regs))) { break '__kf_loop_2; }
            cam_irq_controller_deinit((((((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))) as *mut *mut core::ffi::c_void));
        }
    }
    cam_irq_controller_deinit((((&raw mut (*(csid_hw)).buf_done_irq_controller)) as *mut *mut core::ffi::c_void));
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((12 as i32)))) { break '__kf_loop_3; }
            if !((*((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))).is_null() {
                cam_irq_controller_deinit((((((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))) as *mut *mut core::ffi::c_void));
            }
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    INIT_LIST_HEAD((((&raw mut (*(csid_hw)).path_free_payload_list)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_4; }
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(csid_hw)).path_evt_payload)) as *mut cam_ife_csid_ver2_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock), flags);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(csid_hw)).rx_payload_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    INIT_LIST_HEAD((((&raw mut (*(csid_hw)).rx_free_payload_list)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_5; }
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(csid_hw)).rx_evt_payload)) as *mut cam_ife_csid_ver2_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(csid_hw)).rx_payload_lock)) as *mut spinlock), flags);
}

// source line 9064
unsafe extern "C" fn cam_ife_csid_hw_init_irq(mut csid_hw: *mut cam_ife_csid_ver2_hw) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ipp_res_id: i32 = 0 as i32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    let mut name: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    '__lbl_deinit_controller: {
        rc = (0 as i32);
        csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
        soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
        mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(csid_reg)).num_top_regs))) { break '__kf_loop_1; }
                snprintf((((&raw mut (name))) as *mut u8), (((20 as i32)) as u64), ((b"csid%d_%s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((((&raw mut (cam_ife_csid_ver2_top_reg_name))) as *mut *mut u8)).wrapping_offset((i) as isize)));
                rc = cam_irq_controller_init((((((&raw mut (name))) as *mut u8)) as *const u8), mem_base, (((((*(csid_reg)).top_irq_reg_info).wrapping_offset((i) as isize))) as *mut cam_irq_controller_reg_info), (((((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))) as *mut *mut core::ffi::c_void));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_init_irq\0".as_ptr()) as *const u8), (9089 as i32), ((b"CSID:%u Failed to init CSID %s irq controller rc = %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((((&raw mut (cam_ife_csid_ver2_top_reg_name))) as *mut *mut u8)).wrapping_offset((i) as isize)), rc);
 };
                    break '__lbl_deinit_controller;
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(csid_reg)).num_rx_regs))) { break '__kf_loop_2; }
                snprintf((((&raw mut (name))) as *mut u8), (((20 as i32)) as u64), ((b"csid%d_%s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((((&raw mut (cam_ife_csid_ver2_rx_reg_name))) as *mut *mut u8)).wrapping_offset((i) as isize)));
                rc = cam_irq_controller_init((((((&raw mut (name))) as *mut u8)) as *const u8), mem_base, (((((*(csid_reg)).rx_irq_reg_info).wrapping_offset((i) as isize))) as *mut cam_irq_controller_reg_info), (((((((&raw mut (*(csid_hw)).rx_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))) as *mut *mut core::ffi::c_void));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_init_irq\0".as_ptr()) as *const u8), (9102 as i32), ((b"CSID:%u Failed to init CSID rx irq controller rc = %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
                    break '__lbl_deinit_controller;
                }
            }
        }
        snprintf((((&raw mut (name))) as *mut u8), (((20 as i32)) as u64), ((b"csid%d_buf_done\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
        rc = cam_irq_controller_init((((((&raw mut (name))) as *mut u8)) as *const u8), mem_base, (*(csid_reg)).buf_done_irq_reg_info, (((&raw mut (*(csid_hw)).buf_done_irq_controller)) as *mut *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_init_irq\0".as_ptr()) as *const u8), (9112 as i32), ((b"CSID:%u Failed to init CSID buf_done irq controller rc = %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
            break '__lbl_deinit_controller;
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*((*(csid_reg)).cmn_reg)).num_pix))) { break '__kf_loop_3; }
                match ((i) as i128) {
                    0 => '__kf_sw_4: {
                        ipp_res_id = (5 as i32);
                        break '__kf_sw_4;
                    },
                    1 => '__kf_sw_4: {
                        ipp_res_id = (10 as i32);
                        break '__kf_sw_4;
                    },
                    2 => '__kf_sw_4: {
                        ipp_res_id = (11 as i32);
                        break '__kf_sw_4;
                    },
                    _ => '__kf_sw_4: {
                        ipp_res_id = ((1 as i32)).wrapping_neg();
                        break '__kf_sw_4;
                    },
                }
                if ((ipp_res_id) == (((1 as i32)).wrapping_neg())) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_init_irq\0".as_ptr()) as *const u8), (9134 as i32), ((b"CSID: %d Invalid res_id idx:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, i);
 };
                    break '__lbl_deinit_controller;
                }
                snprintf((((&raw mut (name))) as *mut u8), (((20 as i32)) as u64), ((b"csid%d_ipp%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, i);
                rc = cam_irq_controller_init((((((&raw mut (name))) as *mut u8)) as *const u8), mem_base, (*((((&raw mut (*(csid_reg)).path_irq_reg_info)) as *mut *mut cam_irq_controller_reg_info)).wrapping_offset((ipp_res_id) as isize)), (((((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset((ipp_res_id) as isize))) as *mut *mut core::ffi::c_void));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_init_irq\0".as_ptr()) as *const u8), (9147 as i32), ((b"CSID:%u Failed to init CSID ipp%d irq controller rc = %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, i, rc);
 };
                    break '__lbl_deinit_controller;
                }
            }
        }
        if ((*((*(csid_reg)).cmn_reg)).num_ppp) != 0 {
            snprintf((((&raw mut (name))) as *mut u8), (((20 as i32)) as u64), ((b"csid%d_ppp\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
            rc = cam_irq_controller_init((((((&raw mut (name))) as *mut u8)) as *const u8), mem_base, (*((((&raw mut (*(csid_reg)).path_irq_reg_info)) as *mut *mut cam_irq_controller_reg_info)).wrapping_offset(((6 as i32)) as isize)), (((((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((6 as i32)) as isize))) as *mut *mut core::ffi::c_void));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_init_irq\0".as_ptr()) as *const u8), (9161 as i32), ((b"CSID:%u Failed to init CSID ppp irq controller rc = %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
                break '__lbl_deinit_controller;
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*((*(csid_reg)).cmn_reg)).num_rdis))) { break '__kf_loop_5; }
                snprintf((((&raw mut (name))) as *mut u8), (((20 as i32)) as u64), ((b"csid%d_rdi%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, i);
                rc = cam_irq_controller_init((((((&raw mut (name))) as *mut u8)) as *const u8), mem_base, (*((((&raw mut (*(csid_reg)).path_irq_reg_info)) as *mut *mut cam_irq_controller_reg_info)).wrapping_offset(((((0 as i32)).wrapping_add(i))) as isize)), (((((((&raw mut (*(csid_hw)).path_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((((0 as i32)).wrapping_add(i))) as isize))) as *mut *mut core::ffi::c_void));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_init_irq\0".as_ptr()) as *const u8), (9175 as i32), ((b"CSID:%u Failed to init CSID rdi%d irq controller rc = %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, i, rc);
 };
                    break '__lbl_deinit_controller;
                }
            }
        }
        {
            spinlock_check((((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock));
            (*((((&raw mut (*(csid_hw)).path_payload_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        INIT_LIST_HEAD((((&raw mut (*(csid_hw)).path_free_payload_list)) as *mut list_head));
        {
            i = (0 as i32);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((256 as i32)))) { break '__kf_loop_6; }
                INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(csid_hw)).path_evt_payload)) as *mut cam_ife_csid_ver2_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
                list_add_tail((((&raw mut ((*((((&raw mut (*(csid_hw)).path_evt_payload)) as *mut cam_ife_csid_ver2_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (*(csid_hw)).path_free_payload_list)) as *mut list_head));
            }
        }
        {
            spinlock_check((((&raw mut (*(csid_hw)).rx_payload_lock)) as *mut spinlock));
            (*((((&raw mut (*(csid_hw)).rx_payload_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        INIT_LIST_HEAD((((&raw mut (*(csid_hw)).rx_free_payload_list)) as *mut list_head));
        {
            i = (0 as i32);
            let mut __kf_first_7: bool = true;
            '__kf_loop_7: loop {
                if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((256 as i32)))) { break '__kf_loop_7; }
                INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(csid_hw)).rx_evt_payload)) as *mut cam_ife_csid_ver2_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
                list_add_tail((((&raw mut ((*((((&raw mut (*(csid_hw)).rx_evt_payload)) as *mut cam_ife_csid_ver2_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (*(csid_hw)).rx_free_payload_list)) as *mut list_head));
            }
        }
        return (0 as i32);
    } // label: deinit_controller
    cam_ife_csid_hw_deinit_irq(csid_hw);
    return rc;
    0 as i32
}

// source line 9202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver2_irq_line_test(mut hw_priv: *mut core::ffi::c_void) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut rc: i32 = (0 as i32);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut csid_reg: *mut cam_ife_csid_ver2_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_reg_info);
    if (!(!(hw_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_irq_line_test\0".as_ptr()) as *const u8), (9211 as i32), ((b"CSID: Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    csid_hw = (((*(((hw_priv) as *mut cam_hw_info))).core_info) as *mut cam_ife_csid_ver2_hw);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    mem_base = ((*((((&raw mut ((*((*(csid_hw)).hw_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver2_reg_info);
    rc = cam_ife_csid_enable_soc_resources(soc_info, (*(soc_info)).lowest_clk_level);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_irq_line_test\0".as_ptr()) as *const u8), (9222 as i32), ((b"CSID[%u] Enable soc failed\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver2_irq_line_test\0".as_ptr()) as *const u8), (9228 as i32), ((b"CSID[%u] hw-version:0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).hw_version_addr) as isize) as *mut core::ffi::c_void)));
 };
}
 };
    rc = cam_irq_controller_test_irq_line((*((((&raw mut (*(csid_hw)).top_irq_controller)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize)), ((b"CSID:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver2_irq_line_test\0".as_ptr()) as *const u8), (9234 as i32), ((b"CSID[%u] IRQ line test failed\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
    }
    cam_ife_csid_disable_soc_resources(soc_info);
    return rc;
}

// source line 9240
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_hw_ver2_init(mut hw_intf: *mut cam_hw_intf, mut core_info: *mut cam_ife_csid_core_info, mut is_custom: bool) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    if (((!(!(hw_intf).is_null()))) || ((!(!(core_info).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver2_init\0".as_ptr()) as *const u8), (9250 as i32), ((b"Invalid parameters intf: %pK hw_info: %pK\0".as_ptr()) as *const u8), hw_intf, core_info);
 };
        return rc;
    }
    hw_info = (((*(hw_intf)).hw_priv) as *mut cam_hw_info);
    csid_hw = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((32224u64), (3264 as u32), ((b"cam_ife_csid_hw_ver2_init\0".as_ptr()) as *const u8), (9256 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((32224u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((32224u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_ife_csid_ver2_hw);
    if (!(!(csid_hw).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver2_init\0".as_ptr()) as *const u8), (9260 as i32), ((b"Csid core %d hw allocation fails\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx);
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(hw_info)).core_info = ((csid_hw) as *mut core::ffi::c_void);
    (*(csid_hw)).hw_intf = hw_intf;
    (*(csid_hw)).hw_info = hw_info;
    (*(csid_hw)).core_info = core_info;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver2_init\0".as_ptr()) as *const u8), (9270 as i32), ((b"type %d index %d\0".as_ptr()) as *const u8), (*(hw_intf)).hw_type, (*(hw_intf)).hw_idx);
 };
}
 };
    ((*(csid_hw)).flags).device_enabled = ((0 as i32)) != 0;
    (*((*(csid_hw)).hw_info)).hw_state = (0 as u32);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex), ((b"&csid_hw->hw_info->hw_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        spinlock_check((((&raw mut (*((*(csid_hw)).hw_info)).hw_lock)) as *mut spinlock));
        (*((((&raw mut (*((*(csid_hw)).hw_info)).hw_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        spinlock_check((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
        (*((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    init_completion((((&raw mut (*((*(csid_hw)).hw_info)).hw_complete)) as *mut completion));
    atomic_set((((&raw mut (*(csid_hw)).discard_frame_per_path)) as *mut atomic_t), (0 as i32));
    rc = cam_ife_csid_init_soc_resources((((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info), Some(cam_ife_csid_irq), Some(cam_ife_csid_ver2_cpas_cb), ((csid_hw) as *mut core::ffi::c_void), is_custom);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver2_init\0".as_ptr()) as *const u8), (9284 as i32), ((b"CSID:%u Failed to init_soc\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx);
 };
        return rc;
    }
    if cam_cpas_is_feature_supported((0 as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)) {
        ((*(csid_hw)).flags).binning_enabled = ((1 as i32)) != 0;
    }
    if cam_cpas_query_domain_id_security_support() {
        ((*(csid_hw)).flags).domain_id_security = ((1 as i32)) != 0;
    }
    ((*((*(csid_hw)).hw_intf)).hw_ops).get_hw_caps = Some(cam_ife_csid_ver2_get_hw_caps);
    ((*((*(csid_hw)).hw_intf)).hw_ops).init = Some(cam_ife_csid_ver2_init_hw);
    ((*((*(csid_hw)).hw_intf)).hw_ops).deinit = Some(cam_ife_csid_ver2_deinit_hw);
    ((*((*(csid_hw)).hw_intf)).hw_ops).reset = Some(cam_ife_csid_ver2_reset);
    ((*((*(csid_hw)).hw_intf)).hw_ops).reserve = Some(cam_ife_csid_ver2_reserve);
    ((*((*(csid_hw)).hw_intf)).hw_ops).release = Some(cam_ife_csid_ver2_release);
    ((*((*(csid_hw)).hw_intf)).hw_ops).start = Some(cam_ife_csid_ver2_start);
    ((*((*(csid_hw)).hw_intf)).hw_ops).stop = Some(cam_ife_csid_ver2_stop);
    ((*((*(csid_hw)).hw_intf)).hw_ops).read = Some(cam_ife_csid_ver2_read);
    ((*((*(csid_hw)).hw_intf)).hw_ops).write = Some(cam_ife_csid_ver2_write);
    ((*((*(csid_hw)).hw_intf)).hw_ops).process_cmd = Some(cam_ife_csid_ver2_process_cmd);
    ((*((*(csid_hw)).hw_intf)).hw_ops).test_irq_line = Some(cam_ife_csid_ver2_irq_line_test);
    rc = cam_ife_csid_hw_init_irq(csid_hw);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver2_init\0".as_ptr()) as *const u8), (9310 as i32), ((b"Failed to init CSID irq\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    rc = cam_ife_csid_ver2_hw_init_path_res(csid_hw);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver2_init\0".as_ptr()) as *const u8), (9318 as i32), ((b"CSID[%u] Probe Init failed\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx);
 };
        return rc;
    }
    ((*(csid_hw)).debug_info).debug_val = (0 as u32);
    ((*(csid_hw)).counters).error_irq_count = (0 as u32);
    ((*(csid_hw)).debug_info).set_domain_id_enabled = ((0 as i32)) != 0;
    ((*(csid_hw)).debug_info).domain_id_value = (0 as u32);
    return (0 as i32);
}

// source line 9331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_hw_ver2_deinit(mut hw_priv: *mut cam_hw_info) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver2_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver2_hw);
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    csid_hw = (((*(hw_priv)).core_info) as *mut cam_ife_csid_ver2_hw);
    if (!(!(csid_hw).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver2_deinit\0".as_ptr()) as *const u8), (9339 as i32), ((b"Invalid param\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    cam_ife_csid_hw_deinit_irq(csid_hw);
    cam_ife_csid_ver2_free_res(csid_hw);
    cam_ife_csid_deinit_soc_resources((((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info));
    return (0 as i32);
}

