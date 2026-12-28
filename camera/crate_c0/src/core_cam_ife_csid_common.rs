// ===========================================================================
// LAYER 1: Module Core Logic — cam_ife_csid_common
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/ife_csid_hw/cam_ife_csid_common.c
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
    pub static mut qtime_to_boottime: i64 = 0 as i64;
    pub static mut mipi_error_flag_cnt: i32 = (6 as i32);
    pub static mut crc_error_cnt: i32 = (0 as i32);
    pub static mut mipi_error_flag: [i64; 6] = unsafe { { let mut __init: [i64; 6] = core::mem::zeroed();
__init[0] = (0 as i64);
__init[1] = (0 as i64);
__init[2] = (0 as i64);
__init[3] = (0 as i64);
__init[4] = (0 as i64);
__init[5] = (0 as i64);
__init } };
    pub static __param_arr_mipi_error_flag: kparam_array = unsafe { { let mut __init: kparam_array = core::mem::zeroed();
__init.max = (((6 as u64)) as u32);
__init.num = (((((&raw mut (mipi_error_flag_cnt))) as *mut i32)) as *mut u32);
__init.ops = (((&raw const (param_ops_long))) as *const kernel_param_ops);
__init.elemsize = (((8u64)) as u32);
__init.elem = (((((&raw mut (mipi_error_flag))) as *mut i64)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_mipi_error_flag: [u8; 16] = [109u8, 105u8, 112u8, 105u8, 95u8, 101u8, 114u8, 114u8, 111u8, 114u8, 95u8, 102u8, 108u8, 97u8, 103u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_mipi_error_flag: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_mipi_error_flag))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_array_ops))) as *const kernel_param_ops);
(*__p).perm = (((420 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_arr(&raw mut (*__p), (((&raw const (__param_arr_mipi_error_flag))) as *const kparam_array));
__init } };
    pub static __param_str_crc_error_cnt: [u8; 14] = [99u8, 114u8, 99u8, 95u8, 101u8, 114u8, 114u8, 111u8, 114u8, 95u8, 99u8, 110u8, 116u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_crc_error_cnt: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_crc_error_cnt))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (crc_error_cnt))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_ife_csid_irq_reg_tag: [*const u8; 17] = unsafe { { let mut __init: [*const u8; 17] = core::mem::zeroed();
__init[0] = ((b"TOP\0".as_ptr()) as *const u8);
__init[1] = ((b"RX\0".as_ptr()) as *const u8);
__init[2] = ((b"RDI0\0".as_ptr()) as *const u8);
__init[3] = ((b"RDI1\0".as_ptr()) as *const u8);
__init[4] = ((b"RDI2\0".as_ptr()) as *const u8);
__init[5] = ((b"RDI3\0".as_ptr()) as *const u8);
__init[6] = ((b"RDI4\0".as_ptr()) as *const u8);
__init[7] = ((b"IPP\0".as_ptr()) as *const u8);
__init[8] = ((b"PPP\0".as_ptr()) as *const u8);
__init[9] = ((b"UDI0\0".as_ptr()) as *const u8);
__init[10] = ((b"UDI1\0".as_ptr()) as *const u8);
__init[11] = ((b"UDI2\0".as_ptr()) as *const u8);
__init[12] = ((b"TOP2\0".as_ptr()) as *const u8);
__init[13] = ((b"RX2\0".as_ptr()) as *const u8);
__init[14] = ((b"IPP1\0".as_ptr()) as *const u8);
__init[15] = ((b"IPP2\0".as_ptr()) as *const u8);
__init[16] = ((b"MAX\0".as_ptr()) as *const u8);
__init } };
}
pub use __globals::qtime_to_boottime;
use __globals::mipi_error_flag_cnt;
use __globals::crc_error_cnt;
use __globals::mipi_error_flag;
use __globals::__param_arr_mipi_error_flag;
use __globals::__param_str_mipi_error_flag;
use __globals::__param_mipi_error_flag;
use __globals::__param_str_crc_error_cnt;
use __globals::__param_crc_error_cnt;
pub use __globals::cam_ife_csid_irq_reg_tag;

// source line 38
#[unsafe(no_mangle)]
pub unsafe extern "C" fn count_mipi_error(mut res_type: u32) {
    let mut timestamp: timespec64 = core::mem::zeroed::<timespec64>();
    let mut phy_id: u32 = (0 as u32);
    if ((((res_type) < (((((mipi_error_flag_cnt).wrapping_add((16385 as i32)))) as u32)))) && (((res_type) >= ((((16385 as i32)) as u32))))) {
        phy_id = ((res_type).wrapping_sub((((16385 as i32)) as u32)));
        ktime_get_real_ts64((((&raw mut (timestamp))) as *mut timespec64));
        (*((((&raw mut (mipi_error_flag))) as *mut i64)).wrapping_offset((phy_id) as isize)) = (timestamp).tv_sec;
        { let __old = crc_error_cnt; let __nv = (__old).wrapping_add(1); crc_error_cnt = __nv; __old };
        crc_error_cnt = { let __a: i32 = crc_error_cnt; let __b: i32 = (65535 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"count_mipi_error\0".as_ptr()) as *const u8), (50 as i32), ((b"set mipi error flag: phy_id: %d, timestamp: sec: %ld, nsec: %ld,crc_error_cnt:%d\0".as_ptr()) as *const u8), phy_id, (timestamp).tv_sec, (timestamp).tv_nsec, crc_error_cnt);
 };
    }
}

// source line 76
unsafe extern "C" fn cam_ife_csid_get_cid(mut cid_data: *mut cam_ife_csid_cid_data, mut reserve: *mut cam_csid_hw_reserve_resource_args) -> i32 {
    let mut i: u32 = 0 as u32;
    if (((*(cid_data)).cid_cnt) == ((0 as u32))) {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*((*(reserve)).in_port)).num_valid_vc_dt))) { break '__kf_loop_1; }
                ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((i) as isize))).vc = (*((((&raw mut (*((*(reserve)).in_port)).vc)) as *mut u32)).wrapping_offset((i) as isize));
                ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((i) as isize))).dt = (*((((&raw mut (*((*(reserve)).in_port)).dt)) as *mut u32)).wrapping_offset((i) as isize));
                ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((i) as isize))).valid = ((1 as i32)) != 0;
            }
        }
        (*(cid_data)).num_vc_dt = (*((*(reserve)).in_port)).num_valid_vc_dt;
        return (0 as i32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(reserve)).in_port)).num_valid_vc_dt))) { break '__kf_loop_2; }
            if ((((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((i) as isize))).vc) == ((*((((&raw mut (*((*(reserve)).in_port)).vc)) as *mut u32)).wrapping_offset((i) as isize))))) && (((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((i) as isize))).dt) == ((*((((&raw mut (*((*(reserve)).in_port)).dt)) as *mut u32)).wrapping_offset((i) as isize)))))) {
                return (0 as i32);
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_is_pix_res_format_supported(mut in_format: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    match ((in_format) as i128) {
        1 | 2 | 3 | 4 | 5 | 6 | 7 | 25 | 26 | 27 | 28 | 29 | 30 | 46 | 34 | 50 => '__kf_sw_1: {
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 133
unsafe extern "C" fn cam_ife_csid_validate_rdi_format(mut in_format: u32, mut out_format: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    match ((in_format) as i128) {
        1 => '__kf_sw_1: {
            match ((out_format) as i128) {
                1 | 12 => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            match ((out_format) as i128) {
                2 | 20 | 12 => '__kf_sw_3: {
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_3;
                },
            }
            break '__kf_sw_1;
        },
        3 | 4 | 5 => '__kf_sw_1: {
            match ((out_format) as i128) {
                3 | 4 | 5 | 20 | 14 | 49 | 15 | 16 | 17 => '__kf_sw_4: {
                    break '__kf_sw_4;
                },
                _ => '__kf_sw_4: {
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_4;
                },
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            match ((out_format) as i128) {
                6 | 17 => '__kf_sw_5: {
                    break '__kf_sw_5;
                },
                _ => '__kf_sw_5: {
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_5;
                },
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            match ((out_format) as i128) {
                7 | 18 => '__kf_sw_6: {
                    break '__kf_sw_6;
                },
                _ => '__kf_sw_6: {
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_6;
                },
            }
            break '__kf_sw_1;
        },
        34 => '__kf_sw_1: {
            match ((out_format) as i128) {
                34 => '__kf_sw_7: {
                    break '__kf_sw_7;
                },
                _ => '__kf_sw_7: {
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_7;
                },
            }
            break '__kf_sw_1;
        },
        50 => '__kf_sw_1: {
            match ((out_format) as i128) {
                50 => '__kf_sw_8: {
                    break '__kf_sw_8;
                },
                _ => '__kf_sw_8: {
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_8;
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_validate_rdi_format\0".as_ptr()) as *const u8), (224 as i32), ((b"Unsupported format pair in %d out %d\0".as_ptr()) as *const u8), in_format, out_format);
 };
    }
    return rc;
}

// source line 228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_get_format_rdi(mut in_format: u32, mut out_format: u32, mut path_format: *mut cam_ife_csid_path_format, mut mipi_pack_supported: bool, mut mipi_unpacked: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err: {
        '__lbl_end: {
            rc = (0 as i32);
            rc = cam_ife_csid_validate_rdi_format(in_format, out_format);
            if (rc) != 0 {
                break '__lbl_err;
            }
            memset(((path_format) as *mut core::ffi::c_void), (0 as i32), (16u64));
            if (((!(mipi_pack_supported))) && (((in_format) == (out_format)))) {
                (*(path_format)).decode_fmt = (((15 as i32)) as u32);
                break '__lbl_end;
            }
            match ((in_format) as i128) {
                1 => '__kf_sw_1: {
                    (*(path_format)).decode_fmt = (0 as u32);
                    (*(path_format)).bits_per_pxl = (((6 as i32)) as u32);
                    break '__kf_sw_1;
                },
                2 | 34 => '__kf_sw_1: {
                    (*(path_format)).decode_fmt = (((1 as i32)) as u32);
                    (*(path_format)).bits_per_pxl = (((8 as i32)) as u32);
                    break '__kf_sw_1;
                },
                3 | 50 => '__kf_sw_1: {
                    (*(path_format)).decode_fmt = (((2 as i32)) as u32);
                    (*(path_format)).bits_per_pxl = (((10 as i32)) as u32);
                    break '__kf_sw_1;
                },
                4 => '__kf_sw_1: {
                    (*(path_format)).decode_fmt = (((3 as i32)) as u32);
                    (*(path_format)).bits_per_pxl = (((12 as i32)) as u32);
                    break '__kf_sw_1;
                },
                5 => '__kf_sw_1: {
                    (*(path_format)).decode_fmt = (((4 as i32)) as u32);
                    (*(path_format)).bits_per_pxl = (((14 as i32)) as u32);
                    break '__kf_sw_1;
                },
                6 => '__kf_sw_1: {
                    (*(path_format)).decode_fmt = (((5 as i32)) as u32);
                    (*(path_format)).bits_per_pxl = (((16 as i32)) as u32);
                    break '__kf_sw_1;
                },
                7 => '__kf_sw_1: {
                    (*(path_format)).decode_fmt = (((6 as i32)) as u32);
                    (*(path_format)).bits_per_pxl = (((20 as i32)) as u32);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_err;
                },
            }
            match ((out_format) as i128) {
                1 | 2 | 34 | 20 => '__kf_sw_2: {
                    if mipi_unpacked {
                        (*(path_format)).plain_fmt = (0 as u32);
                    } else {
                        (*(path_format)).packing_fmt = (((1 as i32)) as u32);
                    }
                    break '__kf_sw_2;
                },
                12 => '__kf_sw_2: {
                    (*(path_format)).plain_fmt = (0 as u32);
                    break '__kf_sw_2;
                },
                3 | 4 | 5 | 6 | 50 => '__kf_sw_2: {
                    if mipi_unpacked {
                        (*(path_format)).plain_fmt = (((1 as i32)) as u32);
                    } else {
                        (*(path_format)).packing_fmt = (((1 as i32)) as u32);
                    }
                    break '__kf_sw_2;
                },
                14 | 49 | 15 | 16 | 17 => '__kf_sw_2: {
                    (*(path_format)).plain_fmt = (((1 as i32)) as u32);
                    break '__kf_sw_2;
                },
                7 => '__kf_sw_2: {
                    if mipi_unpacked {
                        (*(path_format)).plain_fmt = (((2 as i32)) as u32);
                    } else {
                        (*(path_format)).packing_fmt = (((1 as i32)) as u32);
                    }
                    break '__kf_sw_2;
                },
                18 => '__kf_sw_2: {
                    (*(path_format)).plain_fmt = (((2 as i32)) as u32);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_err;
                },
            }
        } // label: end
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_get_format_rdi\0".as_ptr()) as *const u8), (333 as i32), ((b"in %u out %u plain_fmt %u packing %u decode %u bpp %u unpack %u pack supported %u\0".as_ptr()) as *const u8), in_format, out_format, (*(path_format)).plain_fmt, (*(path_format)).packing_fmt, (*(path_format)).decode_fmt, (*(path_format)).bits_per_pxl, ((mipi_unpacked) as i32), ((mipi_pack_supported) as i32));
 };
}
 };
        return rc;
    } // label: err
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_get_format_rdi\0".as_ptr()) as *const u8), (338 as i32), ((b"Unsupported format pair in %d out %d\0".as_ptr()) as *const u8), in_format, out_format);
 };
    return rc;
    0 as i32
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_get_format_ipp_ppp(mut in_format: u32, mut path_format: *mut cam_ife_csid_path_format) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_get_format_ipp_ppp\0".as_ptr()) as *const u8), (349 as i32), ((b"input format:%d\0".as_ptr()) as *const u8), in_format);
 };
}
 };
    match ((in_format) as i128) {
        1 => '__kf_sw_1: {
            (*(path_format)).decode_fmt = (0 as u32);
            (*(path_format)).plain_fmt = (0 as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(path_format)).decode_fmt = (((1 as i32)) as u32);
            (*(path_format)).plain_fmt = (0 as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(path_format)).decode_fmt = (((2 as i32)) as u32);
            (*(path_format)).plain_fmt = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(path_format)).decode_fmt = (((3 as i32)) as u32);
            (*(path_format)).plain_fmt = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (*(path_format)).decode_fmt = (((4 as i32)) as u32);
            (*(path_format)).plain_fmt = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (*(path_format)).decode_fmt = (((5 as i32)) as u32);
            (*(path_format)).plain_fmt = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            (*(path_format)).decode_fmt = (((6 as i32)) as u32);
            (*(path_format)).plain_fmt = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            (*(path_format)).decode_fmt = (((7 as i32)) as u32);
            (*(path_format)).plain_fmt = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            (*(path_format)).decode_fmt = (((8 as i32)) as u32);
            (*(path_format)).plain_fmt = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            (*(path_format)).decode_fmt = (((9 as i32)) as u32);
            (*(path_format)).plain_fmt = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            (*(path_format)).decode_fmt = (((10 as i32)) as u32);
            (*(path_format)).plain_fmt = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        29 => '__kf_sw_1: {
            (*(path_format)).decode_fmt = (((11 as i32)) as u32);
            (*(path_format)).plain_fmt = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            (*(path_format)).decode_fmt = (((12 as i32)) as u32);
            (*(path_format)).plain_fmt = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        46 => '__kf_sw_1: {
            (*(path_format)).decode_fmt = (((13 as i32)) as u32);
            (*(path_format)).plain_fmt = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        34 => '__kf_sw_1: {
            (*(path_format)).decode_fmt = (((1 as i32)) as u32);
            (*(path_format)).plain_fmt = (0 as u32);
            break '__kf_sw_1;
        },
        50 => '__kf_sw_1: {
            (*(path_format)).decode_fmt = (((2 as i32)) as u32);
            (*(path_format)).plain_fmt = (0 as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_get_format_ipp_ppp\0".as_ptr()) as *const u8), (418 as i32), ((b"Unsupported format %d\0".as_ptr()) as *const u8), in_format);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_get_format_ipp_ppp\0".as_ptr()) as *const u8), (424 as i32), ((b"decode_fmt:%d plain_fmt:%d\0".as_ptr()) as *const u8), (*(path_format)).decode_fmt, (*(path_format)).plain_fmt);
 };
}
 };
    return rc;
}

// source line 429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_hw_probe_init(mut hw_intf: *mut cam_hw_intf, mut core_info: *mut cam_ife_csid_core_info, mut is_custom: bool) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((*(core_info)).sw_version) == ((((256 as i32)) as u32))) {
        rc = cam_ife_csid_hw_ver1_init(hw_intf, core_info, is_custom);
    } else {
        if (((*(core_info)).sw_version) == ((((512 as i32)) as u32))) {
            rc = cam_ife_csid_hw_ver2_init(hw_intf, core_info, is_custom);
        }
    }
    return rc;
}

// source line 446
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_hw_deinit(mut hw_intf: *mut cam_hw_intf, mut core_info: *mut cam_ife_csid_core_info) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((*(core_info)).sw_version) == ((((256 as i32)) as u32))) {
        rc = cam_ife_csid_hw_ver1_deinit((((*(hw_intf)).hw_priv) as *mut cam_hw_info));
    } else {
        if (((*(core_info)).sw_version) == ((((512 as i32)) as u32))) {
            rc = cam_ife_csid_hw_ver2_deinit((((*(hw_intf)).hw_priv) as *mut cam_hw_info));
        }
    }
    return rc;
}

// source line 460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_is_vc_full_width(mut cid_data: *mut cam_ife_csid_cid_data) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut p_cid: *mut cam_ife_csid_cid_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_cid_data);
    '__lbl_end: {
        rc = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                p_cid = ((((cid_data).wrapping_offset((i) as isize))) as *mut cam_ife_csid_cid_data);
                if (!(((*(p_cid)).cid_cnt) != 0)) {
                    continue '__kf_loop_1;
                }
                if (((*(p_cid)).num_vc_dt) > ((((4 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_is_vc_full_width\0".as_ptr()) as *const u8), (474 as i32), ((b"Invalid num_vc_dt:%d cid: %d\0".as_ptr()) as *const u8), (*(p_cid)).num_vc_dt, i);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(p_cid)).num_vc_dt))) { break '__kf_loop_2; }
                        if (((((((*((((&raw mut (*(p_cid)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((j) as isize))).valid) as i32)) != 0) && (((((*((((&raw mut (*(p_cid)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((j) as isize))).vc) > ((((3 as i32)) as u32))))) {
                            rc = (1 as i32);
                            break '__lbl_end;
                        }
                    }
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 492
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_cid_reserve(mut cid_data: *mut cam_ife_csid_cid_data, mut cid_value: *mut u32, mut hw_idx: u32, mut reserve: *mut cam_csid_hw_reserve_resource_args) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            rc = cam_ife_csid_get_cid(((((cid_data).wrapping_offset((i) as isize))) as *mut cam_ife_csid_cid_data), reserve);
            if (!((rc) != 0)) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == ((4 as i32))) {
        {
            j = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as u32)) < ((*((*(reserve)).in_port)).num_valid_vc_dt))) { break '__kf_loop_2; }
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_cid_reserve\0".as_ptr()) as *const u8), (510 as i32), ((b"CSID[%d] reserve fail vc[%d] dt[%d]\0".as_ptr()) as *const u8), hw_idx, (*((((&raw mut (*((*(reserve)).in_port)).vc)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*((*(reserve)).in_port)).dt)) as *mut u32)).wrapping_offset((j) as isize)));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut ((*(cid_data).wrapping_offset((i) as isize))).cid_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(cid_value)) = ((i) as u32);
    return (0 as i32);
}

// source line 521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_cid_release(mut cid_data: *mut cam_ife_csid_cid_data, mut hw_idx: u32, mut cid: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    if (!(((*(cid_data)).cid_cnt) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_cid_release\0".as_ptr()) as *const u8), (530 as i32), ((b"CSID[%d] unbalanced cid:%d release\0".as_ptr()) as *const u8), hw_idx, cid);
 };
        return (0 as i32);
    }
    { let __lp = ((&raw mut (*(cid_data)).cid_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if (((*(cid_data)).cid_cnt) == ((0 as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cid_data)).num_vc_dt))) { break '__kf_loop_1; }
                ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset((i) as isize))).valid = ((0 as i32)) != 0;
            }
        }
        (*(cid_data)).num_vc_dt = (0 as u32);
    }
    return (0 as i32);
}

// source line 547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_check_in_port_args(mut reserve: *mut cam_csid_hw_reserve_resource_args, mut hw_idx: u32) -> i32 {
    if (((*((*(reserve)).in_port)).res_type) >= ((((16395 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_check_in_port_args\0".as_ptr()) as *const u8), (555 as i32), ((b"CSID:%d  Invalid phy sel %d\0".as_ptr()) as *const u8), hw_idx, (*((*(reserve)).in_port)).res_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*((*(reserve)).in_port)).lane_type) >= ((((2 as i32)) as u32)))) && ((((*((*(reserve)).in_port)).res_type) != ((((16384 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_check_in_port_args\0".as_ptr()) as *const u8), (563 as i32), ((b"CSID:%d  Invalid lane type %d\0".as_ptr()) as *const u8), hw_idx, (*((*(reserve)).in_port)).lane_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*((*(reserve)).in_port)).lane_type) == ((0 as u32)))) && ((((*((*(reserve)).in_port)).lane_num) > ((((4 as i32)) as u32)))))) && ((((*((*(reserve)).in_port)).res_type) != ((((16384 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_check_in_port_args\0".as_ptr()) as *const u8), (572 as i32), ((b"CSID:%d Invalid lane num %d\0".as_ptr()) as *const u8), hw_idx, (*((*(reserve)).in_port)).lane_num);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*((*(reserve)).in_port)).lane_type) == ((((1 as i32)) as u32)))) && ((((*((*(reserve)).in_port)).lane_num) > ((((3 as i32)) as u32)))))) && ((((*((*(reserve)).in_port)).res_type) != ((((16384 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_check_in_port_args\0".as_ptr()) as *const u8), (583 as i32), ((b" CSID:%d Invalid lane type %d & num %d\0".as_ptr()) as *const u8), hw_idx, (*((*(reserve)).in_port)).lane_type, (*((*(reserve)).in_port)).lane_num);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(reserve)).res_id) == ((((5 as i32)) as u32)))) || ((((*(reserve)).res_id) == ((((6 as i32)) as u32)))))) && ((cam_ife_csid_is_pix_res_format_supported((*((((&raw mut (*((*(reserve)).in_port)).format)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_check_in_port_args\0".as_ptr()) as *const u8), (594 as i32), ((b"CSID %d, res_id %d, unsupported format %d\0".as_ptr()) as *const u8), hw_idx, (*(reserve)).res_id, (*((((&raw mut (*((*(reserve)).in_port)).format)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 601
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_convert_res_to_irq_reg(mut res_id: u32) -> i32 {
    match ((res_id) as i128) {
        0 => '__kf_sw_1: {
            return (2 as i32);
        },
        1 => '__kf_sw_1: {
            return (3 as i32);
        },
        2 => '__kf_sw_1: {
            return (4 as i32);
        },
        3 => '__kf_sw_1: {
            return (5 as i32);
        },
        4 => '__kf_sw_1: {
            return (6 as i32);
        },
        5 => '__kf_sw_1: {
            return (7 as i32);
        },
        6 => '__kf_sw_1: {
            return (8 as i32);
        },
        7 => '__kf_sw_1: {
            return (9 as i32);
        },
        8 => '__kf_sw_1: {
            return (10 as i32);
        },
        9 => '__kf_sw_1: {
            return (11 as i32);
        },
        10 => '__kf_sw_1: {
            return (14 as i32);
        },
        11 => '__kf_sw_1: {
            return (15 as i32);
        },
        _ => '__kf_sw_1: {
            return (16 as i32);
        },
    }
    0 as i32
}

// source line 634
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_reset_type_to_string(mut reset_type: u32) -> *const u8 {
    match ((reset_type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"global\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"path\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"global_hw\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"global_irq_rst\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"invalid\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 645
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_get_base(mut soc_info: *mut cam_hw_soc_info, mut base_id: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u64) -> i32 {
    let mut cdm_args: *mut cam_isp_hw_get_cmd_update = ((cmd_args) as *mut cam_isp_hw_get_cmd_update);
    let mut cdm_util_ops: *mut cam_cdm_utils_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_utils_ops);
    let mut size: u64 = (0 as u64);
    let mut mem_base: u32 = (0 as u32);
    let mut soc_private: *mut cam_csid_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_soc_private);
    if ((arg_size) != ((56u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_get_base\0".as_ptr()) as *const u8), (656 as i32), ((b"Error, Invalid cmd size\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((!(!(cdm_args).is_null()))) || ((!(!((*(cdm_args)).res).is_null()))))) || ((!(!(soc_info).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_get_base\0".as_ptr()) as *const u8), (661 as i32), ((b"Error, Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_private = (((*(soc_info)).soc_private) as *mut cam_csid_soc_private);
    if (!(!(soc_private).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_get_base\0".as_ptr()) as *const u8), (667 as i32), ((b"soc_private is null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cdm_util_ops = (((*((*(cdm_args)).res)).cdm_ops) as *mut cam_cdm_utils_ops);
    if (!(!(cdm_util_ops).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_get_base\0".as_ptr()) as *const u8), (675 as i32), ((b"Invalid CDM ops\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    size = (((((*(cdm_util_ops)).cdm_required_size_changebase).unwrap_unchecked())()) as u64);
    if ((((size).wrapping_mul((((4 as i32)) as u64)))) > (((((*(cdm_args)).cmd).size) as u64))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_get_base\0".as_ptr()) as *const u8), (683 as i32), ((b"buf size:%d is not sufficient, expected: %d\0".as_ptr()) as *const u8), ((*(cdm_args)).cmd).size, size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mem_base = (if (((!(!(soc_info).is_null()))) || (((base_id) >= ((*(soc_info)).num_reg_map)))) { ((((1 as i32)).wrapping_neg()) as u32) } else { ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((base_id) as isize))).mem_cam_base });
    if ((mem_base) == (((((1 as i32)).wrapping_neg()) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_get_base\0".as_ptr()) as *const u8), (690 as i32), ((b"failed to get mem_base, index: %d num_reg_map: %u\0".as_ptr()) as *const u8), base_id, (*(soc_info)).num_reg_map);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(cdm_args)).cdm_id) == ((((10 as i32)) as u32))) {
        if (!(((*(soc_private)).rt_wrapper_base) != 0)) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_get_base\0".as_ptr()) as *const u8), (696 as i32), ((b"rt_wrapper_base_addr is null\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        { let __old = mem_base; let __nv = __old.wrapping_sub((*(soc_private)).rt_wrapper_base); mem_base = __nv; __nv };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_get_base\0".as_ptr()) as *const u8), (704 as i32), ((b"core %d mem_base 0x%x, cdm_id:%u\0".as_ptr()) as *const u8), (*(soc_info)).index, mem_base, (*(cdm_args)).cdm_id);
 };
}
 };
    (((*(cdm_util_ops)).cdm_write_changebase).unwrap_unchecked())(((*(cdm_args)).cmd).cmd_buf_addr, mem_base);
    ((*(cdm_args)).cmd).used_bytes = ((((size).wrapping_mul((((4 as i32)) as u64)))) as u32);
    return (0 as i32);
}

// source line 711
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_get_irq_reg_tag_ptr() -> *mut *const u8 {
    return (((&raw mut (cam_ife_csid_irq_reg_tag))) as *mut *const u8);
}

