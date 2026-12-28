// ===========================================================================
// LAYER 1: Module Core Logic — cam_csiphy_core
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_csiphy/cam_csiphy_core.c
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
    pub static mut xm_mipi_kmd_setting: u64 = (0 as u64);
    #[unsafe(no_mangle)]
    pub static mut xm_mipi_para_index: [u8; 8] = unsafe { { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    pub static mut active_csiphy_cnt_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut main_aon_selection: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut g_phy_data: [g_csiphy_data; 8] = unsafe { { let mut __init: [g_csiphy_data; 8] = core::mem::zeroed();
__init } };
    pub static mut active_csiphy_hw_cnt: i32 = 0 as i32;
    pub static mut csiphy_onthego_regs: [u8; 140] = [0 as u8; 140];
    pub static mut csiphy_onthego_reg_count: [i32; 8] = [0 as i32; 8];
    pub static mut csiphy_onthego_regvals: [[u32; 150]; 8] = [[0 as u32; 150]; 8];
    pub static mut csiphy_qmargin: [u8; 20] = [0 as u8; 20];
    pub static mut csiphy_onthego_read_count: [u32; 8] = [0 as u32; 8];
    pub static mut csiphy_onthego_readregs: [[u32; 25]; 8] = [[0 as u32; 25]; 8];
    pub static csiphy_onthego_ops: kernel_param_ops = unsafe { { let mut __init: kernel_param_ops = core::mem::zeroed();
__init.set = Some(csiphy_set_onthego_values);
__init.get = Some(csiphy_get_onthego_values);
__init } };
    pub static csiphy_qmargin_ops: kernel_param_ops = unsafe { { let mut __init: kernel_param_ops = core::mem::zeroed();
__init.set = Some(csiphy_qmargin_set);
__init.get = Some(csiphy_qmargin_get);
__init } };
    pub static __param_str_csiphy_onthego_regs: [u8; 20] = [99u8, 115u8, 105u8, 112u8, 104u8, 121u8, 95u8, 111u8, 110u8, 116u8, 104u8, 101u8, 103u8, 111u8, 95u8, 114u8, 101u8, 103u8, 115u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_csiphy_onthego_regs: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_csiphy_onthego_regs))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (csiphy_onthego_ops))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static __param_str_csiphy_qmargin: [u8; 15] = [99u8, 115u8, 105u8, 112u8, 104u8, 121u8, 95u8, 113u8, 109u8, 97u8, 114u8, 103u8, 105u8, 110u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_csiphy_qmargin: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_csiphy_qmargin))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (csiphy_qmargin_ops))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
}
pub use __globals::xm_mipi_kmd_setting;
pub use __globals::xm_mipi_para_index;
use __globals::active_csiphy_cnt_mutex;
use __globals::main_aon_selection;
use __globals::g_phy_data;
use __globals::active_csiphy_hw_cnt;
use __globals::csiphy_onthego_regs;
use __globals::csiphy_onthego_reg_count;
use __globals::csiphy_onthego_regvals;
use __globals::csiphy_qmargin;
use __globals::csiphy_onthego_read_count;
use __globals::csiphy_onthego_readregs;
use __globals::csiphy_onthego_ops;
use __globals::csiphy_qmargin_ops;
use __globals::__param_str_csiphy_onthego_regs;
use __globals::__param_csiphy_onthego_regs;
use __globals::__param_str_csiphy_qmargin;
use __globals::__param_csiphy_qmargin;

// source line 77
unsafe extern "C" fn csiphy_set_onthego_write_regs(mut inp: *mut i32, mut num_input: i32, mut phy_idx: i32) {
    let mut i: i32 = 0 as i32;
    if ((phy_idx) >= ((8 as i32))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < (num_input))) && (((i) < ((150 as i32)))))) { break '__kf_loop_1; }
            (*((((((((&raw mut (csiphy_onthego_regvals))) as *mut [u32; 150])).wrapping_offset((phy_idx) as isize))) as *mut u32)).wrapping_offset((i) as isize)) = (((*(inp).wrapping_offset((i) as isize))) as u32);
        }
    }
    (*((((&raw mut (csiphy_onthego_reg_count))) as *mut i32)).wrapping_offset((phy_idx) as isize)) = i;
}

// source line 90
unsafe extern "C" fn csiphy_set_onthego_read_regs(mut inp: *mut i32, mut num_input: i32, mut phy_idx: i32) {
    let mut i: i32 = 0 as i32;
    if ((phy_idx) >= ((8 as i32))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < (num_input))) && (((i) < ((25 as i32)))))) { break '__kf_loop_1; }
            (*((((((((&raw mut (csiphy_onthego_readregs))) as *mut [u32; 25])).wrapping_offset((phy_idx) as isize))) as *mut u32)).wrapping_offset((i) as isize)) = (((*(inp).wrapping_offset((i) as isize))) as u32);
        }
    }
    (*((((&raw mut (csiphy_onthego_read_count))) as *mut u32)).wrapping_offset((phy_idx) as isize)) = ((i) as u32);
}

// source line 103
unsafe extern "C" fn csiphy_set_onthego_values(mut val: *const u8, mut kp: *const kernel_param) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut onthego_val: i32 = 0 as i32;
    let mut onthego_idx: i32 = (0 as i32);
    let mut onthego_values: [i32; 150] = { let mut __init: [i32; 150] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    let mut p1: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut p2: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut phy_target: [bool; 8] = { let mut __init: [bool; 8] = core::mem::zeroed();
__init[0] = ((0 as i32)) != 0;
__init };
    let mut read: bool = ((0 as i32)) != 0;
    p1 = strnchr(val, (((1 as i32)) as u64), (58 as i32));
    p2 = strrchr(val, (58 as i32));
    if (((((!(!(p1).is_null()))) || ((!(!(p2).is_null()))))) || (((((((((p2) as usize as isize).wrapping_sub((p1) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) < ((((2 as i32)) as i64))))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"csiphy_set_onthego_values\0".as_ptr()) as *const u8), (119 as i32), ((b"Invalid csiphy onthego input string: %s\0".as_ptr()) as *const u8), val);
 };
        return ((22 as i32)).wrapping_neg();
    }
    sized_strscpy((((&raw mut (csiphy_onthego_regs))) as *mut u8), ((p1) as *const u8), (140 as u64));
    '__kf_loop_1: while (({ let __v: *mut u8 = strsep((((&raw mut (p1))) as *mut *mut u8), ((b":\0".as_ptr()) as *const u8)); token = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        if (((((!((kstrtoint(((token) as *const u8), (0 as u32), (((&raw mut (idx))) as *mut i32))) != 0))) && (((idx) >= ((0 as i32)))))) && (((idx) < ((8 as i32))))) {
            (*((((&raw mut (phy_target))) as *mut bool)).wrapping_offset((idx) as isize)) = ((1 as i32)) != 0;
        }
    }
    p1 = (p2).wrapping_offset(((1 as i32)) as isize);
    if (!((strncasecmp(((p1) as *const u8), ((b"X\0".as_ptr()) as *const u8), (((1 as i32)) as u64))) != 0)) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
                if (*((((&raw mut (phy_target))) as *mut bool)).wrapping_offset((i) as isize)) {
                    (*((((&raw mut (csiphy_onthego_reg_count))) as *mut i32)).wrapping_offset((i) as isize)) = (0 as i32);
                    (*((((&raw mut (csiphy_onthego_read_count))) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
                }
            }
        }
        return (0 as i32);
    }
    if (*((((&raw mut (phy_target))) as *mut bool)).wrapping_offset((idx) as isize)) {
        (*((((&raw mut (csiphy_onthego_reg_count))) as *mut i32)).wrapping_offset((idx) as isize)) = (0 as i32);
    }
    '__kf_loop_3: while (((({ let __v: *mut u8 = strsep((((&raw mut (p1))) as *mut *mut u8), ((b",\0".as_ptr()) as *const u8)); token = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))) && (((onthego_idx) < ((150 as i32))))) {
        '__kf_loop_4: while ((!(token).is_null()) && ((((((*(token).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((32 as i32))))) {
            { let __old = token; let __nv = (__old).wrapping_offset(1); token = __nv; __old };
        }
        if ((!(token).is_null()) && ((!((strncasecmp(((token) as *const u8), ((b"R\0".as_ptr()) as *const u8), (((1 as i32)) as u64))) != 0)))) {
            read = ((1 as i32)) != 0;
        }
        if (!((kstrtoint(((token) as *const u8), (0 as u32), (((&raw mut (onthego_val))) as *mut i32))) != 0)) {
            (*((((&raw mut (onthego_values))) as *mut i32)).wrapping_offset(({ let __old = onthego_idx; let __nv = (__old).wrapping_add(1); onthego_idx = __nv; __old }) as isize)) = onthego_val;
        }
    }
    if (((!((onthego_idx) != 0))) || ((((!(read))) && (({ let __a: i32 = onthego_idx; let __b: i32 = (3 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0)))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"csiphy_set_onthego_values\0".as_ptr()) as *const u8), (157 as i32), ((b"Invalid multiple of onthego entries: %d,\0".as_ptr()) as *const u8), onthego_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < ((8 as i32)))) && ((onthego_idx) != 0))) { break '__kf_loop_5; }
            if (*((((&raw mut (phy_target))) as *mut bool)).wrapping_offset((i) as isize)) {
                if read {
                    csiphy_set_onthego_read_regs((((&raw mut (onthego_values))) as *mut i32), onthego_idx, i);
                } else {
                    csiphy_set_onthego_write_regs((((&raw mut (onthego_values))) as *mut i32), onthego_idx, i);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 173
unsafe extern "C" fn csiphy_get_onthego_values(mut buffer: *mut u8, mut kp: *const kernel_param) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut reg_count: i32 = 0 as i32;
    let mut p: *mut u8 = buffer;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            reg_count = (*((((&raw mut (csiphy_onthego_reg_count))) as *mut i32)).wrapping_offset((i) as isize));
            { let __old = rc; let __nv = __old.wrapping_add(scnprintf((p).wrapping_offset((rc) as isize), (((4096 as u64)).wrapping_sub(((rc) as u64))), ((b"PHY idx %d: \0".as_ptr()) as *const u8), i)); rc = __nv; __nv };
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (reg_count))) { break '__kf_loop_2; }
                    { let __old = rc; let __nv = __old.wrapping_add(scnprintf((p).wrapping_offset((rc) as isize), (((4096 as u64)).wrapping_sub(((rc) as u64))), ((b"0x%x,\0".as_ptr()) as *const u8), (*((((((((&raw mut (csiphy_onthego_regvals))) as *mut [u32; 150])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize)))); rc = __nv; __nv };
                }
            }
            { let __old = rc; let __nv = __old.wrapping_add(scnprintf((p).wrapping_offset((rc) as isize), (((4096 as u64)).wrapping_sub(((rc) as u64))), ((b"\n\0".as_ptr()) as *const u8))); rc = __nv; __nv };
            if ((*((((&raw mut (csiphy_onthego_read_count))) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                { let __old = rc; let __nv = __old.wrapping_add(scnprintf((p).wrapping_offset((rc) as isize), (((4096 as u64)).wrapping_sub(((rc) as u64))), ((b"Reg read for PHY_%d:\n\0".as_ptr()) as *const u8), i)); rc = __nv; __nv };
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*((((&raw mut (csiphy_onthego_read_count))) as *mut u32)).wrapping_offset((i) as isize))))) { break '__kf_loop_3; }
                        { let __old = rc; let __nv = __old.wrapping_add(scnprintf((p).wrapping_offset((rc) as isize), (((4096 as u64)).wrapping_sub(((rc) as u64))), ((b"\tOffset: 0x%x, Val: 0x%x\n\0".as_ptr()) as *const u8), (*((((((((&raw mut (csiphy_onthego_readregs))) as *mut [u32; 25])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize)), cam_io_r_mb((((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((i) as isize))).base_address) as *mut u8).wrapping_offset(((*((((((((&raw mut (csiphy_onthego_readregs))) as *mut [u32; 25])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset((j) as isize))) as isize) as *mut core::ffi::c_void)))); rc = __nv; __nv };
                    }
                }
                { let __old = rc; let __nv = __old.wrapping_add(scnprintf((p).wrapping_offset((rc) as isize), (((4096 as u64)).wrapping_sub(((rc) as u64))), ((b"\n\0".as_ptr()) as *const u8))); rc = __nv; __nv };
            }
        }
    }
    return rc;
}

// source line 206
unsafe extern "C" fn csiphy_qmargin_get_defaults(mut buffer: *mut u8, mut phy_idx: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut bytes_written: i32 = (0 as i32);
    let mut p: *mut u8 = buffer;
    let mut cdr_regs: *mut csiphy_reg_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_reg_t);
    let mut qmargin_csid_output: *mut csiphy_qmargin_csid_output = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_qmargin_csid_output);
    if (!(!(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).qmargin_data).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"csiphy_qmargin_get_defaults\0".as_ptr()) as *const u8), (214 as i32), ((b"Invalid PHY idx: %u\0".as_ptr()) as *const u8), phy_idx);
 };
        return (0 as i32);
    }
    cdr_regs = (((((((&raw mut (*(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).qmargin_data)).cdr_regs)) as *mut csiphy_reg_t)).wrapping_offset(((0 as i32)) as isize))) as *mut csiphy_reg_t);
    qmargin_csid_output = (((&raw mut (*(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).qmargin_data)).qmargin_csid_output)) as *mut csiphy_qmargin_csid_output);
    if (((*(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).qmargin_data)).bw) != ((0 as u64))) {
        { let __old = bytes_written; let __nv = __old.wrapping_add(scnprintf((p).wrapping_offset((bytes_written) as isize), (((4096 as u64)).wrapping_sub(((bytes_written) as u64))), ((b"PHY%d_BW: 0x%llx\n\0".as_ptr()) as *const u8), phy_idx, (*(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).qmargin_data)).bw)); bytes_written = __nv; __nv };
        { let __old = bytes_written; let __nv = __old.wrapping_add(scnprintf((p).wrapping_offset((bytes_written) as isize), (((4096 as u64)).wrapping_sub(((bytes_written) as u64))), ((b"PHY%d_EPD_ENABLED: %s\n\0".as_ptr()) as *const u8), phy_idx, (if ((((*(qmargin_csid_output)).epd_enabled) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }))); bytes_written = __nv; __nv };
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if (!((((*(cdr_regs).wrapping_offset((i) as isize))).reg_addr) != 0)) {
                return bytes_written;
            }
            { let __old = bytes_written; let __nv = __old.wrapping_add(scnprintf((p).wrapping_offset((bytes_written) as isize), (((4096 as u64)).wrapping_sub(((bytes_written) as u64))), ((b"PHY%d_CDR_%d, ADDR: 0x%x, DEFAULT: 0x%x\n\0".as_ptr()) as *const u8), phy_idx, i, ((*(cdr_regs).wrapping_offset((i) as isize))).reg_addr, ((*(cdr_regs).wrapping_offset((i) as isize))).reg_data)); bytes_written = __nv; __nv };
        }
    }
    { let __old = bytes_written; let __nv = __old.wrapping_add(scnprintf((p).wrapping_offset((bytes_written) as isize), (((4096 as u64)).wrapping_sub(((bytes_written) as u64))), ((b"\n\0".as_ptr()) as *const u8))); bytes_written = __nv; __nv };
    return bytes_written;
}

// source line 242
unsafe extern "C" fn csiphy_qmargin_get(mut buffer: *mut u8, mut kp: *const kernel_param) -> i32 {
    let mut bytes_written: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut p: *mut u8 = buffer;
    let mut qmargin_csid_output: *mut csiphy_qmargin_csid_output = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_qmargin_csid_output);
    let mut csiphy_qmargin_output_regs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if !(strstr((((((&raw mut (csiphy_qmargin))) as *mut u8)) as *const u8), ((b"default\0".as_ptr()) as *const u8))).is_null() {
                { let __old = bytes_written; let __nv = __old.wrapping_add(csiphy_qmargin_get_defaults((p).wrapping_offset((bytes_written) as isize), i)); bytes_written = __nv; __nv };
            }
            snprintf((((&raw mut (num))) as *mut u8), (((10 as i32)) as u64), ((b"%d\0".as_ptr()) as *const u8), i);
            if ((!(strstr((((((&raw mut (csiphy_qmargin))) as *mut u8)) as *const u8), (((((&raw mut (num))) as *mut u8)) as *const u8))).is_null()) && (!(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((i) as isize))).qmargin_data).is_null())) {
                qmargin_csid_output = (((&raw mut (*(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((i) as isize))).qmargin_data)).qmargin_csid_output)) as *mut csiphy_qmargin_csid_output);
                csiphy_qmargin_output_regs = (((&raw mut (*(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((i) as isize))).qmargin_data)).csiphy_qmargin_output_regs)) as *mut u32);
                { let __old = bytes_written; let __nv = __old.wrapping_add(scnprintf((p).wrapping_offset((bytes_written) as isize), (((4096 as u64)).wrapping_sub(((bytes_written) as u64))), ((b"PHY%d_CSI2_RX: 0x%x\n\0".as_ptr()) as *const u8), i, (*(qmargin_csid_output)).csi2_rx_status)); bytes_written = __nv; __nv };
                { let __old = bytes_written; let __nv = __old.wrapping_add(scnprintf((p).wrapping_offset((bytes_written) as isize), (((4096 as u64)).wrapping_sub(((bytes_written) as u64))), ((b"PHY%d_CSI2_CRC: 0x%x\n\0".as_ptr()) as *const u8), i, (*(qmargin_csid_output)).csi2_total_crc_err)); bytes_written = __nv; __nv };
                { let __old = bytes_written; let __nv = __old.wrapping_add(scnprintf((p).wrapping_offset((bytes_written) as isize), (((4096 as u64)).wrapping_sub(((bytes_written) as u64))), ((b"PHY%d_CSI2_PKT: 0x%x\n\0".as_ptr()) as *const u8), i, (*(qmargin_csid_output)).csi2_total_pkts_rcvd)); bytes_written = __nv; __nv };
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((11 as i32)))) { break '__kf_loop_2; }
                        { let __old = bytes_written; let __nv = __old.wrapping_add(scnprintf((p).wrapping_offset((bytes_written) as isize), (((4096 as u64)).wrapping_sub(((bytes_written) as u64))), ((b"PHY%d_COMMON_STATUS%u: 0x%x\n\0".as_ptr()) as *const u8), i, j, (*(csiphy_qmargin_output_regs).wrapping_offset((j) as isize)))); bytes_written = __nv; __nv };
                        (*(csiphy_qmargin_output_regs).wrapping_offset((j) as isize)) = (0 as u32);
                    }
                }
                { let __old = bytes_written; let __nv = __old.wrapping_add(scnprintf((p).wrapping_offset((bytes_written) as isize), (((4096 as u64)).wrapping_sub(((bytes_written) as u64))), ((b"\n\0".as_ptr()) as *const u8))); bytes_written = __nv; __nv };
            }
            if !(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((i) as isize))).qmargin_data).is_null() {
                memset(((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((i) as isize))).qmargin_data) as *mut core::ffi::c_void), (0 as i32), (120u64));
            }
        }
    }
    (*((((&raw mut (csiphy_qmargin))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    return bytes_written;
}

// source line 290
unsafe extern "C" fn csiphy_qmargin_set(mut val: *const u8, mut kp: *const kernel_param) -> i32 {
    sized_strscpy((((&raw mut (csiphy_qmargin))) as *mut u8), val, (((20 as i32)) as u64));
    return (0 as i32);
}

// source line 307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_update_auxiliary_mask(mut csiphy_dev: *mut csiphy_device) {
    if (!(!(csiphy_dev).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_update_auxiliary_mask\0".as_ptr()) as *const u8), (310 as i32), ((b"Invalid param\0".as_ptr()) as *const u8));
 };
        return;
    }
    if (!((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((((*(csiphy_dev)).soc_info).index) as isize))).is_3phase) != 0)) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_csiphy_update_auxiliary_mask\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (15 as i32), (3 as i32), ((b"cam_csiphy_update_auxiliary_mask\0".as_ptr()) as *const u8), (315 as i32), ((b"2PH Sensor is connected to the PHY\0".as_ptr()) as *const u8));
 };
 };
        return;
    }
    { let __lp = ((&raw mut ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((((*(csiphy_dev)).soc_info).index) as isize))).data_rate_aux_mask)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((1 as u64)) << (((((*(csiphy_dev)).curr_data_rate_idx) as i32)) as u32)))); *__lp = __nv; __nv };
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_update_auxiliary_mask\0".as_ptr()) as *const u8), (326 as i32), ((b"CSIPHY:%u configuring aux settings curr_data_rate_idx: %u curr_data_rate: %llu curr_aux_mask: 0x%lx\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, (((*(csiphy_dev)).curr_data_rate_idx) as i32), (*(csiphy_dev)).current_data_rate, ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((((*(csiphy_dev)).soc_info).index) as isize))).data_rate_aux_mask);
 };
}
 };
}

// source line 329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_update_qmargin_csid_vals(mut data: *mut core::ffi::c_void, mut phy_idx: i32) {
    let mut qmargin_csid_update: *mut cam_subdev_msg_cdr_sweep_info = ((data) as *mut cam_subdev_msg_cdr_sweep_info);
    let mut qmargin_csid_output: *mut csiphy_qmargin_csid_output = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_qmargin_csid_output);
    if ((((phy_idx) < ((0 as i32)))) || (((phy_idx) >= ((8 as i32))))) {
        return;
    }
    qmargin_csid_output = (((&raw mut (*(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).qmargin_data)).qmargin_csid_output)) as *mut csiphy_qmargin_csid_output);
    if (((!((*(qmargin_csid_update)).csi2_err_seen))) && (((((*(qmargin_csid_output)).csi2_err_seen) as i32)) != 0)) {
        return;
    }
    (*(qmargin_csid_output)).csi2_rx_status = (*(qmargin_csid_update)).csi2_rx_status;
    (*(qmargin_csid_output)).csi2_total_crc_err = (*(qmargin_csid_update)).csi2_rx_total_crc_err;
    (*(qmargin_csid_output)).csi2_total_pkts_rcvd = (*(qmargin_csid_update)).csi2_rx_total_pkts_rcvd;
    (*(qmargin_csid_output)).csi2_err_seen = (*(qmargin_csid_update)).csi2_err_seen;
    (*(qmargin_csid_output)).epd_enabled = (*(qmargin_csid_update)).epd_enabled;
}

// source line 350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_get_instance_offset(mut csiphy_dev: *mut csiphy_device, mut dev_handle: i32) -> i32 {
    let mut i: i32 = (0 as i32);
    if (((*(csiphy_dev)).acquire_count) > ((((*(csiphy_dev)).session_max_device_support) as u32))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_get_instance_offset\0".as_ptr()) as *const u8), (358 as i32), ((b"Invalid acquire count: %d, Max supported device for session: %u\0".as_ptr()) as *const u8), (*(csiphy_dev)).acquire_count, (((*(csiphy_dev)).session_max_device_support) as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(csiphy_dev)).acquire_count))) { break '__kf_loop_1; }
            if ((dev_handle) == ((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).hdl_data).device_hdl)) {
                break '__kf_loop_1;
            }
        }
    }
    return i;
}

// source line 371
unsafe extern "C" fn cam_csiphy_get_settle_count(mut csiphy_dev: *mut csiphy_device, mut index: i32, mut settle_cnt: *mut u16) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(csiphy_dev)).soc_info)) as *mut cam_hw_soc_info);
    let mut intermediate_var: u64 = (0 as u64);
    let mut t3_prepare: u32 = ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).t3_prepare;
    let mut t3_preamble: u32 = ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).t3_preamble;
    let mut vote_level: u32 = (((*((*(csiphy_dev)).ctrl_reg)).getclockvoting).unwrap_unchecked())(csiphy_dev, index);
    let mut timer_clk_rate: i64 = (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((vote_level) as isize))) as *mut i32)).wrapping_offset(((*(csiphy_dev)).timer_clk_src_idx) as isize))) as i64);
    intermediate_var = ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).settle_time;
    { let mut __base: u32 = (((200000000 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = intermediate_var; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
intermediate_var = { let __a: u64 = intermediate_var; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    (*(settle_cnt)) = ((intermediate_var) as u16);
    if (((((*(settle_cnt))) as i32)) == ((0 as i32))) {
        if (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_3phase) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_get_settle_count\0".as_ptr()) as *const u8), (397 as i32), ((b"PHY:%d cphy:%d, timer_clk_rate:%lld, t3_prepare:%u, t3_preamble:%u\0".as_ptr()) as *const u8), (*(soc_info)).index, ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_3phase, timer_clk_rate, t3_prepare, t3_preamble);
 };
}
 };
            intermediate_var = ((((((((t3_prepare).wrapping_add({ let __a: u32 = t3_preamble; let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as i64)).wrapping_mul(timer_clk_rate))) as u64);
            { let __old = intermediate_var; let __nv = { let __b: u64 = (((1000000000 as i64)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; intermediate_var = __nv; __nv };
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_get_settle_count\0".as_ptr()) as *const u8), (408 as i32), ((b"PHY:%d cphy:%d, timer_clk_rate:%lld, data_rate:%llu\0".as_ptr()) as *const u8), (*(soc_info)).index, ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_3phase, timer_clk_rate, ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).data_rate);
 };
}
 };
            intermediate_var = (((((((85 as i32)) as u64)).wrapping_add({ let __a: u64 = (((6000000000 as i64)) as u64); let __b: u64 = ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).data_rate; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul(((timer_clk_rate) as u64)));
            { let __old = intermediate_var; let __nv = { let __b: u64 = (((1000000000 as i64)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; intermediate_var = __nv; __nv };
        }
        if ((intermediate_var) > ((((10 as i32)) as u64))) {
            { let __old = intermediate_var; let __nv = __old.wrapping_sub((((10 as i32)) as u64)); intermediate_var = __nv; __nv };
        } else {
            { cam_print_log((3 as i32), (15 as i32), (2 as i32), ((b"cam_csiphy_get_settle_count\0".as_ptr()) as *const u8), (423 as i32), ((b"PHY:%d Invalid calculated settle count:%d, setting to 0\0".as_ptr()) as *const u8), (*(soc_info)).index, ((intermediate_var).wrapping_sub((((10 as i32)) as u64))));
 };
            intermediate_var = (0 as u64);
        }
        (*(settle_cnt)) = ((intermediate_var) as u16);
        { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_get_settle_count\0".as_ptr()) as *const u8), (428 as i32), ((b"PHY:%d Calculated settle count:%u\0".as_ptr()) as *const u8), (*(soc_info)).index, (((*(settle_cnt))) as i32));
 };
    }
    return (0 as i32);
}

// source line 434
unsafe extern "C" fn cam_csiphy_cpas_ops(mut cpas_handle: u32, mut start: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ahb_vote: cam_ahb_vote = core::mem::zeroed::<cam_ahb_vote>();
    let mut axi_vote: cam_axi_vote = { let mut __init: cam_axi_vote = core::mem::zeroed();
__init.num_paths = (0 as u32);
__init };
    if start {
        (ahb_vote).r#type = (0 as u32);
        ((ahb_vote).vote).level = (((2 as i32)) as u32);
        (axi_vote).num_paths = (((1 as i32)) as u32);
        ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((256 as i32)) as u32);
        ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).transac_type = (((1 as i32)) as u32);
        ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).camnoc_bw = (((1024 as i32)) as u64);
        ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ab_bw = (((1024 as i32)) as u64);
        ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ib_bw = (((1024 as i32)) as u64);
        rc = cam_cpas_start(cpas_handle, (((&raw mut (ahb_vote))) as *mut cam_ahb_vote), (((&raw mut (axi_vote))) as *mut cam_axi_vote));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_cpas_ops\0".as_ptr()) as *const u8), (459 as i32), ((b"voting CPAS: %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_cpas_ops\0".as_ptr()) as *const u8), (462 as i32), ((b"CPAS START\0".as_ptr()) as *const u8));
 };
}
 };
    } else {
        rc = cam_cpas_stop(cpas_handle);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_cpas_ops\0".as_ptr()) as *const u8), (466 as i32), ((b"de-voting CPAS: %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_cpas_ops\0".as_ptr()) as *const u8), (469 as i32), ((b"CPAS STOPPED\0".as_ptr()) as *const u8));
 };
}
 };
    }
    return rc;
}

// source line 475
unsafe extern "C" fn cam_csiphy_reset_phyconfig_param(mut csiphy_dev: *mut csiphy_device, mut index: i32) {
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_reset_phyconfig_param\0".as_ptr()) as *const u8), (478 as i32), ((b"Resetting phyconfig param at index: %d\0".as_ptr()) as *const u8), index);
 };
}
 };
    ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_cnt = (0 as u8);
    ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_assign = (0 as u16);
    ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_enable = (0 as u32);
    ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).settle_time = (0 as u64);
    ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).data_rate = (0 as u64);
    ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).secure_mode = (0 as u8);
    ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).mipi_flags = (0 as u16);
    (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).hdl_data).device_hdl = ((1 as i32)).wrapping_neg();
    ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_3phase = ((1 as i32)).wrapping_neg();
    ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).conn_csid_idx = ((1 as i32)).wrapping_neg();
    ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).use_hw_client_voting = ((0 as i32)) != 0;
    ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).is_drv_config_en = ((0 as i32)) != 0;
    ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).t3_prepare = (0 as u32);
    ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).t3_preamble = (0 as u32);
}

// source line 495
#[inline(always)]
unsafe extern "C" fn cam_csiphy_apply_onthego_reg_values(mut csiphybase: *mut core::ffi::c_void, mut csiphy_idx: u8) {
    let mut i: i32 = 0 as i32;
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_apply_onthego_reg_values\0".as_ptr()) as *const u8), (501 as i32), ((b"csiphy: %d, onthego_reg_count: %d\0".as_ptr()) as *const u8), ((csiphy_idx) as i32), (*((((&raw mut (csiphy_onthego_reg_count))) as *mut i32)).wrapping_offset((csiphy_idx) as isize)));
 };
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((3 as i32)); i = __nv; __nv }; }
            if !(((i) < ((*((((&raw mut (csiphy_onthego_reg_count))) as *mut i32)).wrapping_offset((csiphy_idx) as isize))))) { break '__kf_loop_1; }
            cam_io_w_mb((*((((((((&raw mut (csiphy_onthego_regvals))) as *mut [u32; 150])).wrapping_offset((csiphy_idx) as isize))) as *mut u32)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize)), (((csiphybase) as *mut u8).wrapping_offset(((*((((((((&raw mut (csiphy_onthego_regvals))) as *mut [u32; 150])).wrapping_offset((csiphy_idx) as isize))) as *mut u32)).wrapping_offset((i) as isize))) as isize) as *mut core::ffi::c_void));
            if ((*((((((((&raw mut (csiphy_onthego_regvals))) as *mut [u32; 150])).wrapping_offset((csiphy_idx) as isize))) as *mut u32)).wrapping_offset((((i).wrapping_add((2 as i32)))) as isize))) != 0 {
                usleep_range((((*((((((((&raw mut (csiphy_onthego_regvals))) as *mut [u32; 150])).wrapping_offset((csiphy_idx) as isize))) as *mut u32)).wrapping_offset((((i).wrapping_add((2 as i32)))) as isize))) as u64), (((((*((((((((&raw mut (csiphy_onthego_regvals))) as *mut [u32; 150])).wrapping_offset((csiphy_idx) as isize))) as *mut u32)).wrapping_offset((((i).wrapping_add((2 as i32)))) as isize))).wrapping_add((((5 as i32)) as u32)))) as u64));
            }
            { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_apply_onthego_reg_values\0".as_ptr()) as *const u8), (514 as i32), ((b"Offset: 0x%x, Val: 0x%x Delay(us): %u\0".as_ptr()) as *const u8), (*((((((((&raw mut (csiphy_onthego_regvals))) as *mut [u32; 150])).wrapping_offset((csiphy_idx) as isize))) as *mut u32)).wrapping_offset((i) as isize)), cam_io_r_mb((((csiphybase) as *mut u8).wrapping_offset(((*((((((((&raw mut (csiphy_onthego_regvals))) as *mut [u32; 150])).wrapping_offset((csiphy_idx) as isize))) as *mut u32)).wrapping_offset((i) as isize))) as isize) as *mut core::ffi::c_void)), (*((((((((&raw mut (csiphy_onthego_regvals))) as *mut [u32; 150])).wrapping_offset((csiphy_idx) as isize))) as *mut u32)).wrapping_offset((((i).wrapping_add((2 as i32)))) as isize)));
 };
        }
    }
}

// source line 519
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_release_from_reset_state(mut csiphy_dev: *mut csiphy_device, mut csiphybase: *mut core::ffi::c_void, mut instance: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut csiphy_reg: *mut csiphy_reg_parms_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_reg_parms_t);
    let mut csiphy_reset_release_reg: *mut csiphy_reg_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_reg_t);
    let mut config_found: bool = ((0 as i32)) != 0;
    if (((!(!(csiphy_dev).is_null()))) || ((!(!(csiphybase).is_null())))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_release_from_reset_state\0".as_ptr()) as *const u8), (530 as i32), ((b"Invalid input params: csiphy_dev: %s, csiphybase: %s\0".as_ptr()) as *const u8), (if !(csiphy_dev).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(csiphybase).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_release_from_reset_state\0".as_ptr()) as *const u8), (534 as i32), ((b"Csiphy idx: %d\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index);
 };
}
 };
    csiphy_reg = (*((*(csiphy_dev)).ctrl_reg)).csiphy_reg;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(csiphy_reg)).csiphy_reset_exit_array_size))) { break '__kf_loop_1; }
            csiphy_reset_release_reg = (((((*((*(csiphy_dev)).ctrl_reg)).csiphy_reset_exit_regs).wrapping_offset((i) as isize))) as *mut csiphy_reg_t);
            match (((*(csiphy_reset_release_reg)).csiphy_param_type) as i128) {
                16 => '__kf_sw_2: {
                    if (((((!((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((((*(csiphy_dev)).soc_info).index) as isize))).is_3phase) != 0))) && ((!(((*(csiphy_dev)).combo_mode) != 0))))) && ((!(((*(csiphy_dev)).cphy_dphy_combo_mode) != 0)))) {
                        cam_io_w_mb((((*(csiphy_reset_release_reg)).reg_data) as u32), (((csiphybase) as *mut u8).wrapping_offset(((*(csiphy_reset_release_reg)).reg_addr) as isize) as *mut core::ffi::c_void));
                        config_found = ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                32 => '__kf_sw_2: {
                    if (((((((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((((*(csiphy_dev)).soc_info).index) as isize))).is_3phase) as i32)) != 0) && ((!(((*(csiphy_dev)).combo_mode) != 0))))) && ((!(((*(csiphy_dev)).cphy_dphy_combo_mode) != 0)))) {
                        cam_io_w_mb((((*(csiphy_reset_release_reg)).reg_data) as u32), (((csiphybase) as *mut u8).wrapping_offset(((*(csiphy_reset_release_reg)).reg_addr) as isize) as *mut core::ffi::c_void));
                        config_found = ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                128 => '__kf_sw_2: {
                    if (((((!((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((instance) as isize))).csiphy_3phase) != 0))) && (((((*(csiphy_dev)).combo_mode) as i32)) != 0))) && ((!(((*(csiphy_dev)).cphy_dphy_combo_mode) != 0)))) {
                        cam_io_w_mb((((*(csiphy_reset_release_reg)).reg_data) as u32), (((csiphybase) as *mut u8).wrapping_offset(((*(csiphy_reset_release_reg)).reg_addr) as isize) as *mut core::ffi::c_void));
                        config_found = ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                256 => '__kf_sw_2: {
                    if (((((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((instance) as isize))).csiphy_3phase) != 0) && (((((*(csiphy_dev)).combo_mode) as i32)) != 0))) && ((!(((*(csiphy_dev)).cphy_dphy_combo_mode) != 0)))) {
                        cam_io_w_mb((((*(csiphy_reset_release_reg)).reg_data) as u32), (((csiphybase) as *mut u8).wrapping_offset(((*(csiphy_reset_release_reg)).reg_addr) as isize) as *mut core::ffi::c_void));
                        config_found = ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                512 => '__kf_sw_2: {
                    if (((!(((*(csiphy_dev)).combo_mode) != 0))) && (((((*(csiphy_dev)).cphy_dphy_combo_mode) as i32)) != 0)) {
                        cam_io_w_mb((((*(csiphy_reset_release_reg)).reg_data) as u32), (((csiphybase) as *mut u8).wrapping_offset(((*(csiphy_reset_release_reg)).reg_addr) as isize) as *mut core::ffi::c_void));
                        config_found = ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_release_from_reset_state\0".as_ptr()) as *const u8), (585 as i32), ((b"Invalid combination\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                    break '__kf_sw_2;
                },
            }
            if config_found {
                if ((*(csiphy_reset_release_reg)).delay) != 0 {
                    usleep_range((((*(csiphy_reset_release_reg)).delay) as u64), (((((*(csiphy_reset_release_reg)).delay).wrapping_add((5 as i32)))) as u64));
                }
                break '__kf_loop_1;
            }
        }
    }
    return (0 as i32);
}

// source line 603
unsafe extern "C" fn __csiphy_prgm_common_data(mut phy_idx: u32, mut csiphy_common_reg: *mut csiphy_reg_t, mut size: u32, mut reset: bool) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut csiphybase: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut is_3phase: u8 = 0 as u8;
    csiphybase = ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).base_address;
    is_3phase = ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).is_3phase;
    if (!(!(csiphybase).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"__csiphy_prgm_common_data\0".as_ptr()) as *const u8), (614 as i32), ((b"CSIPHY: %d is not available in platform\0".as_ptr()) as *const u8), phy_idx);
 };
}
 };
        return (0 as i32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"__csiphy_prgm_common_data\0".as_ptr()) as *const u8), (619 as i32), ((b"common_data_array_size: %d, is_3phase: %d, reset: %s\0".as_ptr()) as *const u8), size, ((is_3phase) as i32), (if (((reset) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }));
 };
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (size))) { break '__kf_loop_1; }
            match ((((*(csiphy_common_reg).wrapping_offset((i) as isize))).csiphy_param_type) as i128) {
                1 => '__kf_sw_2: {
                    cam_io_w_mb((((if (((reset) as i32)) != 0 { (0 as i32) } else { ((*(csiphy_common_reg).wrapping_offset((i) as isize))).reg_data })) as u32), (((csiphybase) as *mut u8).wrapping_offset((((*(csiphy_common_reg).wrapping_offset((i) as isize))).reg_addr) as isize) as *mut core::ffi::c_void));
                    break '__kf_sw_2;
                },
                16 => '__kf_sw_2: {
                    if (!((is_3phase) != 0)) {
                        cam_io_w_mb((((if (((reset) as i32)) != 0 { (0 as i32) } else { ((*(csiphy_common_reg).wrapping_offset((i) as isize))).reg_data })) as u32), (((csiphybase) as *mut u8).wrapping_offset((((*(csiphy_common_reg).wrapping_offset((i) as isize))).reg_addr) as isize) as *mut core::ffi::c_void));
                    }
                    break '__kf_sw_2;
                },
                32 => '__kf_sw_2: {
                    if (is_3phase) != 0 {
                        cam_io_w_mb((((if (((reset) as i32)) != 0 { (0 as i32) } else { ((*(csiphy_common_reg).wrapping_offset((i) as isize))).reg_data })) as u32), (((csiphybase) as *mut u8).wrapping_offset((((*(csiphy_common_reg).wrapping_offset((i) as isize))).reg_addr) as isize) as *mut core::ffi::c_void));
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            if ((((*(csiphy_common_reg).wrapping_offset((i) as isize))).delay) > ((0 as i32))) {
                usleep_range(((((*(csiphy_common_reg).wrapping_offset((i) as isize))).delay) as u64), ((((((*(csiphy_common_reg).wrapping_offset((i) as isize))).delay).wrapping_add((5 as i32)))) as u64));
            }
        }
    }
    return (0 as i32);
}

// source line 650
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_query_cap(mut csiphy_dev: *mut csiphy_device, mut csiphy_cap: *mut cam_csiphy_query_cap) {
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(csiphy_dev)).soc_info)) as *mut cam_hw_soc_info);
    core::ptr::write_unaligned(((&raw mut (*(csiphy_cap)).slot_info)) as *mut u32, (*(soc_info)).index);
    core::ptr::write_unaligned(((&raw mut (*(csiphy_cap)).version)) as *mut u32, (*(csiphy_dev)).hw_version);
    core::ptr::write_unaligned(((&raw mut (*(csiphy_cap)).clk_lane)) as *mut u32, (*(csiphy_dev)).clk_lane);
}

// source line 660
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_dump_status_reg(mut csiphy_dev: *mut csiphy_device) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut phybase: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut lane0_offset: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut lane1_offset: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut lane2_offset: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut lane3_offset: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut clk_offset: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut csiphy_reg: *mut csiphy_reg_parms_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_reg_parms_t);
    let mut status_regs: *mut cam_cphy_dphy_status_reg_params_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cphy_dphy_status_reg_params_t);
    let mut i: i32 = (0 as i32);
    if (!(!(csiphy_dev).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_dump_status_reg\0".as_ptr()) as *const u8), (674 as i32), ((b"Null csiphy_dev\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*(csiphy_dev)).soc_info)) as *mut cam_hw_soc_info);
    if (!(!(soc_info).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_dump_status_reg\0".as_ptr()) as *const u8), (680 as i32), ((b"Null soc_info\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).base_address).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_dump_status_reg\0".as_ptr()) as *const u8), (685 as i32), ((b"Invalid cphy_idx: %d\0".as_ptr()) as *const u8), (*(soc_info)).index);
 };
        return ((22 as i32)).wrapping_neg();
    }
    csiphy_reg = (*((*(csiphy_dev)).ctrl_reg)).csiphy_reg;
    status_regs = (*(csiphy_reg)).status_reg_params;
    phybase = ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).base_address;
    if (!(!(status_regs).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_dump_status_reg\0".as_ptr()) as *const u8), (694 as i32), ((b"2ph/3ph status offset not set\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).is_3phase) != 0 {
        { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_dump_status_reg\0".as_ptr()) as *const u8), (699 as i32), ((b"Dumping 3ph status regs\0".as_ptr()) as *const u8));
 };
        lane0_offset = (((phybase) as *mut u8).wrapping_offset(((*(status_regs)).csiphy_3ph_status0_offset) as isize) as *mut core::ffi::c_void);
        lane1_offset = (((lane0_offset) as *mut u8).wrapping_offset(((*(csiphy_reg)).size_offset_betn_lanes) as isize) as *mut core::ffi::c_void);
        lane2_offset = (((lane1_offset) as *mut u8).wrapping_offset(((*(csiphy_reg)).size_offset_betn_lanes) as isize) as *mut core::ffi::c_void);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(status_regs)).csiphy_3ph_status_size) as i32)))) { break '__kf_loop_1; }
                { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_dump_status_reg\0".as_ptr()) as *const u8), (712 as i32), ((b"PHY: %d, Status%u. Ln0: 0x%x, Ln1: 0x%x, Ln2: 0x%x\0".as_ptr()) as *const u8), (*(soc_info)).index, i, cam_io_r((((lane0_offset) as *mut u8).wrapping_offset((((i).wrapping_mul((4 as i32)))) as isize) as *mut core::ffi::c_void)), cam_io_r((((lane1_offset) as *mut u8).wrapping_offset((((i).wrapping_mul((4 as i32)))) as isize) as *mut core::ffi::c_void)), cam_io_r((((lane2_offset) as *mut u8).wrapping_offset((((i).wrapping_mul((4 as i32)))) as isize) as *mut core::ffi::c_void)));
 };
            }
        }
    } else {
        { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_dump_status_reg\0".as_ptr()) as *const u8), (715 as i32), ((b"Dumping 2ph status regs\0".as_ptr()) as *const u8));
 };
        lane0_offset = (((phybase) as *mut u8).wrapping_offset(((*(status_regs)).csiphy_2ph_status0_offset) as isize) as *mut core::ffi::c_void);
        lane1_offset = (((lane0_offset) as *mut u8).wrapping_offset(((*(csiphy_reg)).size_offset_betn_lanes) as isize) as *mut core::ffi::c_void);
        lane2_offset = (((lane1_offset) as *mut u8).wrapping_offset(((*(csiphy_reg)).size_offset_betn_lanes) as isize) as *mut core::ffi::c_void);
        lane3_offset = (((lane2_offset) as *mut u8).wrapping_offset(((*(csiphy_reg)).size_offset_betn_lanes) as isize) as *mut core::ffi::c_void);
        clk_offset = (((lane3_offset) as *mut u8).wrapping_offset(({ let __a: u32 = (*(csiphy_reg)).size_offset_betn_lanes; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize) as *mut core::ffi::c_void);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(status_regs)).csiphy_2ph_status_size) as i32)))) { break '__kf_loop_2; }
                { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_dump_status_reg\0".as_ptr()) as *const u8), (735 as i32), ((b"PHY: %d, Status%u. CLK_LN: 0x%x Ln0: 0x%x, Ln1: 0x%x, Ln2: 0x%x, Ln3: 0x%x\0".as_ptr()) as *const u8), (*(soc_info)).index, i, cam_io_r((((clk_offset) as *mut u8).wrapping_offset((((i).wrapping_mul((4 as i32)))) as isize) as *mut core::ffi::c_void)), cam_io_r((((lane0_offset) as *mut u8).wrapping_offset((((i).wrapping_mul((4 as i32)))) as isize) as *mut core::ffi::c_void)), cam_io_r((((lane1_offset) as *mut u8).wrapping_offset((((i).wrapping_mul((4 as i32)))) as isize) as *mut core::ffi::c_void)), cam_io_r((((lane2_offset) as *mut u8).wrapping_offset((((i).wrapping_mul((4 as i32)))) as isize) as *mut core::ffi::c_void)), cam_io_r((((lane3_offset) as *mut u8).wrapping_offset((((i).wrapping_mul((4 as i32)))) as isize) as *mut core::ffi::c_void)));
 };
            }
        }
    }
    return (0 as i32);
}

// source line 741
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_reset(mut csiphy_dev: *mut csiphy_device) {
    let mut i: i32 = 0 as i32;
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut size: u32 = (*((*((*(csiphy_dev)).ctrl_reg)).csiphy_reg)).csiphy_reset_enter_array_size;
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(csiphy_dev)).soc_info)) as *mut cam_hw_soc_info);
    base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (size))) { break '__kf_loop_1; }
            cam_io_w_mb(((((*((*((*(csiphy_dev)).ctrl_reg)).csiphy_reset_enter_regs).wrapping_offset((i) as isize))).reg_data) as u32), (((base) as *mut u8).wrapping_offset((((*((*((*(csiphy_dev)).ctrl_reg)).csiphy_reset_enter_regs).wrapping_offset((i) as isize))).reg_addr) as isize) as *mut core::ffi::c_void));
            if ((((*((*((*(csiphy_dev)).ctrl_reg)).csiphy_reset_enter_regs).wrapping_offset((i) as isize))).delay) > ((0 as i32))) {
                usleep_range(((((*((*((*(csiphy_dev)).ctrl_reg)).csiphy_reset_enter_regs).wrapping_offset((i) as isize))).delay) as u64), ((((((*((*((*(csiphy_dev)).ctrl_reg)).csiphy_reset_enter_regs).wrapping_offset((i) as isize))).delay).wrapping_add((5 as i32)))) as u64));
            }
        }
    }
    if (*(csiphy_dev)).en_lane_status_reg_dump {
        { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_reset\0".as_ptr()) as *const u8), (764 as i32), ((b"Status Reg Dump after phy reset\0".as_ptr()) as *const u8));
 };
        cam_csiphy_dump_status_reg(csiphy_dev);
    }
}

// source line 769
unsafe extern "C" fn cam_csiphy_program_common_registers(mut csiphy_dev: *mut csiphy_device, mut reset: bool, mut selection: u32) {
    let mut csiphy_idx: i32 = 0 as i32;
    let mut size: u32 = 0 as u32;
    let mut csiphy_common_reg: *mut csiphy_reg_t = (*((*(csiphy_dev)).ctrl_reg)).csiphy_common_reg;
    size = (*((*((*(csiphy_dev)).ctrl_reg)).csiphy_reg)).csiphy_common_reg_array_size;
    if ((selection) == ((0 as u32))) {
        if ((((active_csiphy_hw_cnt) < ((0 as i32)))) || (((active_csiphy_hw_cnt) >= ((8 as i32))))) {
            { cam_print_log((3 as i32), (15 as i32), (2 as i32), ((b"cam_csiphy_program_common_registers\0".as_ptr()) as *const u8), (785 as i32), ((b"MisMatched in active phy hw: %d and Max supported: %d\0".as_ptr()) as *const u8), active_csiphy_hw_cnt, (8 as i32));
 };
            return;
        }
        if (active_csiphy_hw_cnt) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_program_common_registers\0".as_ptr()) as *const u8), (792 as i32), ((b"Common Settings already applied for all PHYs. active_phy_cnt: %d\0".as_ptr()) as *const u8), active_csiphy_hw_cnt);
 };
}
 };
            return;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_program_common_registers\0".as_ptr()) as *const u8), (796 as i32), ((b"Is reset required: %d\0".as_ptr()) as *const u8), ((reset) as i32));
 };
}
 };
        {
            csiphy_idx = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = csiphy_idx; let __nv = (__old).wrapping_add(1); csiphy_idx = __nv; __old }; }
                if !(((csiphy_idx) < ((8 as i32)))) { break '__kf_loop_1; }
                __csiphy_prgm_common_data(((csiphy_idx) as u32), csiphy_common_reg, size, reset);
            }
        }
    } else {
        __csiphy_prgm_common_data(((*(csiphy_dev)).soc_info).index, csiphy_common_reg, size, reset);
    }
}

// source line 806
unsafe extern "C" fn cam_csiphy_update_secure_info(mut csiphy_dev: *mut csiphy_device, mut index: i32) -> i32 {
    let mut lane_assign_bitmask: u64 = (0 as u64);
    let mut lane_assign: u16 = 0 as u16;
    let mut bit_offset_bet_phys_in_cp_ctrl: u32 = 0 as u32;
    let mut lane_cnt: u8 = 0 as u8;
    let mut cpas_version: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    if (*(csiphy_dev)).domain_id_security {
        { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_update_secure_info\0".as_ptr()) as *const u8), (816 as i32), ((b"Target supports domain ID security, skipping legacy update\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    lane_assign = ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_assign;
    lane_cnt = ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_cnt;
    '__kf_loop_1: while ({ let __old = lane_cnt; let __nv = (__old).wrapping_sub(1); lane_cnt = __nv; __old }) != 0 {
        { let __old = lane_assign_bitmask; let __nv = (__old | ((((((1 as i32)) << ((((((lane_assign) as i32)) & ((15 as i32)))) as u32))) as u64))); lane_assign_bitmask = __nv; __nv };
        { let __old = lane_assign; let __nv = ((((__old) as i32) >> (((4 as i32)) as u32)) as u16); lane_assign = __nv; __nv };
    }
    rc = cam_cpas_get_cpas_hw_version((((&raw mut (cpas_version))) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_csiphy_update_secure_info\0".as_ptr()) as *const u8), (830 as i32), ((b"Failed while getting CPAS Version\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    match ((cpas_version) as i128) {
        5767424 | 6816000 | 7864576 => '__kf_sw_2: {
            bit_offset_bet_phys_in_cp_ctrl = (((if ((((*(csiphy_dev)).soc_info).index) < ((((4 as i32)) as u32))) { (7 as i32) } else { (8 as i32) })) as u32);
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            bit_offset_bet_phys_in_cp_ctrl = (((7 as i32)) as u32);
            break '__kf_sw_2;
        },
    }
    if ((((*(csiphy_dev)).soc_info).index) < ((((4 as i32)) as u32))) {
        ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_cpas_cp_reg_mask = ((lane_assign_bitmask) << ((((((((*(csiphy_dev)).soc_info).index).wrapping_mul(bit_offset_bet_phys_in_cp_ctrl))).wrapping_add((((((((!((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_3phase) != 0))) as i32)).wrapping_mul((3 as i32)))) as u32)))) as u32));
    } else {
        ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_cpas_cp_reg_mask = ((lane_assign_bitmask) << ((((((((((((*(csiphy_dev)).soc_info).index).wrapping_sub((((4 as i32)) as u32)))).wrapping_mul(bit_offset_bet_phys_in_cp_ctrl))).wrapping_add((((32 as i32)) as u32)))).wrapping_add((((((((!((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_3phase) != 0))) as i32)).wrapping_mul((3 as i32)))) as u32)))) as u32));
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_update_secure_info\0".as_ptr()) as *const u8), (866 as i32), ((b"CSIPHY_idx:%d, cp_reg_mask:0x%llx\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_cpas_cp_reg_mask);
 };
}
 };
    return (0 as i32);
}

// source line 871
unsafe extern "C" fn cam_csiphy_get_lane_enable(mut csiphy: *mut csiphy_device, mut index: i32, mut lane_assign: u16, mut lane_enable: *mut u32) -> i32 {
    let mut lane_select: u32 = (0 as u32);
    if (((*((((&raw mut (*(csiphy)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_3phase) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_get_lane_enable\0".as_ptr()) as *const u8), (878 as i32), ((b"LaneEnable for CPHY\0".as_ptr()) as *const u8));
 };
}
 };
        match ((((((lane_assign) as i32)) & ((15 as i32)))) as i128) {
            0 => '__kf_sw_1: {
                { let __old = lane_select; let __nv = (__old | ((((2 as u64)) as u32))); lane_select = __nv; __nv };
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                { let __old = lane_select; let __nv = (__old | ((((8 as u64)) as u32))); lane_select = __nv; __nv };
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                { let __old = lane_select; let __nv = (__old | ((((32 as u64)) as u32))); lane_select = __nv; __nv };
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_get_lane_enable\0".as_ptr()) as *const u8), (892 as i32), ((b"Wrong lane configuration for CPHY : %d\0".as_ptr()) as *const u8), ((lane_assign) as i32));
 };
                (*(lane_enable)) = (0 as u32);
                return ((22 as i32)).wrapping_neg();
            },
        }
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_get_lane_enable\0".as_ptr()) as *const u8), (897 as i32), ((b"LaneEnable for DPHY\0".as_ptr()) as *const u8));
 };
}
 };
        match ((((((lane_assign) as i32)) & ((15 as i32)))) as i128) {
            0 => '__kf_sw_2: {
                { let __old = lane_select; let __nv = (__old | ((((1 as u64)) as u32))); lane_select = __nv; __nv };
                { let __old = lane_select; let __nv = (__old | ((((128 as u64)) as u32))); lane_select = __nv; __nv };
                break '__kf_sw_2;
            },
            1 => '__kf_sw_2: {
                { let __old = lane_select; let __nv = (__old | ((((4 as u64)) as u32))); lane_select = __nv; __nv };
                { let __old = lane_select; let __nv = (__old | ((((128 as u64)) as u32))); lane_select = __nv; __nv };
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                { let __old = lane_select; let __nv = (__old | ((((16 as u64)) as u32))); lane_select = __nv; __nv };
                if ((*(csiphy)).combo_mode) != 0 {
                    { let __old = lane_select; let __nv = (__old | ((((64 as u64)) as u32))); lane_select = __nv; __nv };
                } else {
                    { let __old = lane_select; let __nv = (__old | ((((128 as u64)) as u32))); lane_select = __nv; __nv };
                }
                break '__kf_sw_2;
            },
            3 => '__kf_sw_2: {
                if ((*(csiphy)).combo_mode) != 0 {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_get_lane_enable\0".as_ptr()) as *const u8), (918 as i32), ((b"Wrong lane configuration for DPHYCombo: %d\0".as_ptr()) as *const u8), ((lane_assign) as i32));
 };
                    (*(lane_enable)) = (0 as u32);
                    return ((22 as i32)).wrapping_neg();
                }
                { let __old = lane_select; let __nv = (__old | ((((64 as u64)) as u32))); lane_select = __nv; __nv };
                { let __old = lane_select; let __nv = (__old | ((((128 as u64)) as u32))); lane_select = __nv; __nv };
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_get_lane_enable\0".as_ptr()) as *const u8), (928 as i32), ((b"Wrong lane configuration for DPHY: %d\0".as_ptr()) as *const u8), ((lane_assign) as i32));
 };
                (*(lane_enable)) = (0 as u32);
                return ((22 as i32)).wrapping_neg();
            },
        }
    }
    (*(lane_enable)) = lane_select;
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_get_lane_enable\0".as_ptr()) as *const u8), (935 as i32), ((b"Lane_select: 0x%x\0".as_ptr()) as *const u8), lane_select);
 };
}
 };
    return (0 as i32);
}

// source line 940
unsafe extern "C" fn cam_csiphy_sanitize_lane_cnt(mut csiphy_dev: *mut csiphy_device, mut index: i32, mut lane_cnt: u8) -> i32 {
    let mut max_supported_lanes: u8 = (0 as u8);
    if ((*(csiphy_dev)).combo_mode) != 0 {
        if (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_3phase) != 0 {
            max_supported_lanes = (((1 as i32)) as u8);
        } else {
            max_supported_lanes = (((2 as i32)) as u8);
        }
    } else {
        if ((*(csiphy_dev)).cphy_dphy_combo_mode) != 0 {
            if (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_3phase) != 0 {
                max_supported_lanes = (((2 as i32)) as u8);
            } else {
                max_supported_lanes = (((2 as i32)) as u8);
            }
        } else {
            if (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_3phase) != 0 {
                max_supported_lanes = (((3 as i32)) as u8);
            } else {
                max_supported_lanes = (((4 as i32)) as u8);
            }
        }
    }
    if ((((((lane_cnt) as i32)) <= ((0 as i32)))) || (((((lane_cnt) as i32)) > (((max_supported_lanes) as i32))))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_sanitize_lane_cnt\0".as_ptr()) as *const u8), (968 as i32), ((b"wrong lane_cnt configuration: expected max lane_cnt: %u received lane_cnt: %u\0".as_ptr()) as *const u8), ((max_supported_lanes) as i32), ((lane_cnt) as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 975
unsafe extern "C" fn __cam_csiphy_parse_lane_info_cmd_buf(mut dev_handle: i32, mut csiphy_dev: *mut csiphy_device, mut cmd_desc: *mut cam_cmd_buf_desc) -> i32 {
    let mut index: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut lane_cnt: u8 = 0 as u8;
    let mut lane_enable: u32 = 0 as u32;
    let mut lane_assign: u16 = 0 as u16;
    let mut preamble_en: u16 = 0 as u16;
    let mut generic_ptr: u64 = 0 as u64;
    let mut cmd_buf: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut len: u64 = 0 as u64;
    let mut cam_cmd_csiphy_info_v2: *mut cam_csiphy_info_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csiphy_info_v2);
    let mut cam_cmd_csiphy_info: *mut cam_csiphy_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csiphy_info);
    '__lbl_reset_settings: {
        rc = (0 as i32);
        lane_cnt = (0 as u8);
        lane_enable = (0 as u32);
        lane_assign = (0 as u16);
        preamble_en = (0 as u16);
        cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        rc = cam_mem_get_cpu_buf((*(cmd_desc)).mem_handle, (((&raw mut (generic_ptr))) as *mut u64), (((&raw mut (len))) as *mut u64));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__cam_csiphy_parse_lane_info_cmd_buf\0".as_ptr()) as *const u8), (991 as i32), ((b"Failed to get cmd buf mem address : %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        cmd_buf = ((generic_ptr) as *mut u32);
        { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u32 = (*(cmd_desc)).offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
        index = cam_csiphy_get_instance_offset(csiphy_dev, dev_handle);
        if ((((index) < ((0 as i32)))) || (((index) >= ((((*(csiphy_dev)).session_max_device_support) as i32))))) {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__cam_csiphy_parse_lane_info_cmd_buf\0".as_ptr()) as *const u8), (999 as i32), ((b"index in invalid: %d\0".as_ptr()) as *const u8), index);
 };
            cam_mem_put_cpu_buf((*(cmd_desc)).mem_handle);
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(cmd_desc)).meta_data) == ((((2 as i32)) as u32))) {
            cam_cmd_csiphy_info_v2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csiphy_info_v2);
            if ((((len) < ((56u64)))) || ((((((*(cmd_desc)).offset) as u64)) > (((len).wrapping_sub((56u64))))))) {
                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__cam_csiphy_parse_lane_info_cmd_buf\0".as_ptr()) as *const u8), (1010 as i32), ((b"Not enough buffer provided for cam_csiphy_info\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                cam_mem_put_cpu_buf((*(cmd_desc)).mem_handle);
                return rc;
            }
            cam_cmd_csiphy_info_v2 = ((cmd_buf) as *mut cam_csiphy_info_v2);
            rc = cam_csiphy_sanitize_lane_cnt(csiphy_dev, index, core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info_v2)).lane_cnt)) as *const u8));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__cam_csiphy_parse_lane_info_cmd_buf\0".as_ptr()) as *const u8), (1021 as i32), ((b"Wrong configuration lane_cnt: %u\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info_v2)).lane_cnt)) as *const u8)) as i32));
 };
                cam_mem_put_cpu_buf((*(cmd_desc)).mem_handle);
                return rc;
            }
            preamble_en = ((((((core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info_v2)).mipi_flags)) as *const u16)) as u64)) & ((4 as u64)))) as u16);
            ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_cnt = core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info_v2)).lane_cnt)) as *const u8);
            ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_assign = core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info_v2)).lane_assign)) as *const u16);
            ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).settle_time = core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info_v2)).settle_time)) as *const u64);
            ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).data_rate = core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info_v2)).data_rate)) as *const u64);
            ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).secure_mode = core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info_v2)).secure_mode)) as *const u8);
            ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).mipi_flags = ((((((core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info_v2)).mipi_flags)) as *const u16)) as u64)) & ((2 as u64)))) as u16);
            ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).channel_type = core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info_v2)).channel_type)) as *const u32);
            ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).t3_prepare = (0 as u32);
            ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).t3_preamble = (0 as u32);
            if ((core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info_v2)).num_valid_params)) as *const u32)) > ((0 as u32))) {
                if (((((core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info_v2)).param_mask)) as *const u32)) as u64)) & ((1 as u64)))) != 0 {
                    ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).t3_prepare = (*((((&raw mut (*(cam_cmd_csiphy_info_v2)).params)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                }
                if (((((core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info_v2)).param_mask)) as *const u32)) as u64)) & ((2 as u64)))) != 0 {
                    ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).t3_preamble = (*((((&raw mut (*(cam_cmd_csiphy_info_v2)).params)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                }
            }
        } else {
            if (((*(cmd_desc)).meta_data) == ((0 as u32))) {
                cam_cmd_csiphy_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csiphy_info);
                if ((((len) < ((24u64)))) || ((((((*(cmd_desc)).offset) as u64)) > (((len).wrapping_sub((24u64))))))) {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__cam_csiphy_parse_lane_info_cmd_buf\0".as_ptr()) as *const u8), (1062 as i32), ((b"Not enough buffer provided for cam_csiphy_info\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    cam_mem_put_cpu_buf((*(cmd_desc)).mem_handle);
                    return rc;
                }
                cam_cmd_csiphy_info = ((cmd_buf) as *mut cam_csiphy_info);
                rc = cam_csiphy_sanitize_lane_cnt(csiphy_dev, index, core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info)).lane_cnt)) as *const u8));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__cam_csiphy_parse_lane_info_cmd_buf\0".as_ptr()) as *const u8), (1073 as i32), ((b"Wrong configuration lane_cnt: %u\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info)).lane_cnt)) as *const u8)) as i32));
 };
                    cam_mem_put_cpu_buf((*(cmd_desc)).mem_handle);
                    return rc;
                }
                preamble_en = ((((((core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info)).mipi_flags)) as *const u16)) as u64)) & ((4 as u64)))) as u16);
                ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_cnt = core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info)).lane_cnt)) as *const u8);
                ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_assign = core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info)).lane_assign)) as *const u16);
                ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).settle_time = core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info)).settle_time)) as *const u64);
                ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).data_rate = core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info)).data_rate)) as *const u64);
                ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).secure_mode = core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info)).secure_mode)) as *const u8);
                ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).mipi_flags = ((((((core::ptr::read_unaligned(((&raw mut (*(cam_cmd_csiphy_info)).mipi_flags)) as *const u16)) as u64)) & ((2 as u64)))) as u16);
                ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).channel_type = (0 as u32);
            }
        }
        if ((((((((((*(csiphy_dev)).preamble_enable) as i32)) != 0) && ((!((preamble_en) != 0))))) && (((((*(csiphy_dev)).combo_mode) as i32)) != 0))) && ((!(((*(csiphy_dev)).cphy_dphy_combo_mode) != 0)))) {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__cam_csiphy_parse_lane_info_cmd_buf\0".as_ptr()) as *const u8), (1107 as i32), ((b"Cannot support %s combo mode with differnt preamble settings\0".as_ptr()) as *const u8), (if (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_3phase) != 0 { ((b"CPHY\0".as_ptr()) as *mut u8) } else { ((b"DPHY\0".as_ptr()) as *mut u8) }));
 };
            cam_mem_put_cpu_buf((*(cmd_desc)).mem_handle);
            return ((22 as i32)).wrapping_neg();
        }
        (*(csiphy_dev)).preamble_enable = preamble_en;
        lane_assign = ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_assign;
        lane_cnt = ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_cnt;
        '__kf_loop_1: while ({ let __old = lane_cnt; let __nv = (__old).wrapping_sub(1); lane_cnt = __nv; __old }) != 0 {
            rc = cam_csiphy_get_lane_enable(csiphy_dev, index, ((((((lane_assign) as i32)) & ((15 as i32)))) as u16), (((&raw mut (lane_enable))) as *mut u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__cam_csiphy_parse_lane_info_cmd_buf\0".as_ptr()) as *const u8), (1121 as i32), ((b"Wrong lane configuration: %d\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_assign) as i32));
 };
                if ((((((*(csiphy_dev)).combo_mode) as i32)) != 0) || (((((*(csiphy_dev)).cphy_dphy_combo_mode) as i32)) != 0)) {
                    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"__cam_csiphy_parse_lane_info_cmd_buf\0".as_ptr()) as *const u8), (1125 as i32), ((b"Resetting error to zero for other devices to configure\0".as_ptr()) as *const u8));
 };
}
 };
                    rc = (0 as i32);
                }
                lane_enable = (0 as u32);
                ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_enable = lane_enable;
                break '__lbl_reset_settings;
            }
            { let __lp = ((&raw mut ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_enable)) as *mut u32; let __old = *__lp; let __nv = (__old | (lane_enable)); *__lp = __nv; __nv };
            { let __old = lane_assign; let __nv = ((((__old) as i32) >> (((4 as i32)) as u32)) as u16); lane_assign = __nv; __nv };
        }
        if ((((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).secure_mode) as i32)) == ((1 as i32))) {
            rc = cam_csiphy_update_secure_info(csiphy_dev, index);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__cam_csiphy_parse_lane_info_cmd_buf\0".as_ptr()) as *const u8), (1140 as i32), ((b"Secure info configuration failed for index: %d\0".as_ptr()) as *const u8), index);
 };
                break '__lbl_reset_settings;
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"__cam_csiphy_parse_lane_info_cmd_buf\0".as_ptr()) as *const u8), (1149 as i32), ((b"phy version:%d, phy_idx: %d, preamble_en: %u\0".as_ptr()) as *const u8), (*(csiphy_dev)).hw_version, ((*(csiphy_dev)).soc_info).index, (((*(csiphy_dev)).preamble_enable) as i32));
 };
}
 };
        { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"__cam_csiphy_parse_lane_info_cmd_buf\0".as_ptr()) as *const u8), (1154 as i32), ((b"3phase:%d, combo mode:%d, secure mode:%d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_3phase, (((*(csiphy_dev)).combo_mode) as i32), ((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).secure_mode) as i32));
 };
}
 };
        { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"__cam_csiphy_parse_lane_info_cmd_buf\0".as_ptr()) as *const u8), (1161 as i32), ((b"lane_cnt: 0x%x, lane_assign: 0x%x, lane_enable: 0x%x, settle time:%llu, datarate:%llu\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_cnt) as i32), ((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_assign) as i32), ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_enable, ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).settle_time, ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).data_rate);
 };
}
 };
        cam_mem_put_cpu_buf((*(cmd_desc)).mem_handle);
        return rc;
    } // label: reset_settings
    cam_csiphy_reset_phyconfig_param(csiphy_dev, index);
    cam_mem_put_cpu_buf((*(cmd_desc)).mem_handle);
    return rc;
    0 as i32
}

// source line 1172
unsafe extern "C" fn __cam_csiphy_handle_cdr_sweep_info(mut csiphy_dev: *mut csiphy_device, mut cdr_sweep_params: *mut cam_csiphy_cdr_sweep_params) -> i32 {
    if (((((*(cdr_sweep_params)).tolerance_op_type) != ((((1 as i32)) as u32)))) && ((((*(cdr_sweep_params)).tolerance_op_type) != ((((2 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__cam_csiphy_handle_cdr_sweep_info\0".as_ptr()) as *const u8), (1179 as i32), ((b"Invalid tolerance op type: %u\0".as_ptr()) as *const u8), (*(cdr_sweep_params)).tolerance_op_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(csiphy_dev)).cdr_params).cdr_tolerance = (*(cdr_sweep_params)).cdr_tolerance;
    ((*(csiphy_dev)).cdr_params).tolerance_op_type = (*(cdr_sweep_params)).tolerance_op_type;
    ((*(csiphy_dev)).cdr_params).cdr_sweep_enabled = ((1 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"__cam_csiphy_handle_cdr_sweep_info\0".as_ptr()) as *const u8), (1190 as i32), ((b"CSIPHY:%u cdr sweep with tolerance: %u op_type: %u\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, ((*(csiphy_dev)).cdr_params).cdr_tolerance, ((*(csiphy_dev)).cdr_params).tolerance_op_type);
 };
}
 };
    return (0 as i32);
}

// source line 1195
unsafe extern "C" fn __cam_csiphy_handle_aux_mem_buffer(mut csiphy_dev: *mut csiphy_device, mut aux_setting_params: *mut cam_csiphy_aux_settings_params) -> i32 {
    if ((*(aux_setting_params)).data_rate_aux_mask) != 0 {
        { let __lp = ((&raw mut ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((((*(csiphy_dev)).soc_info).index) as isize))).data_rate_aux_mask)) as *mut u64; let __old = *__lp; let __nv = (__old | ((*(aux_setting_params)).data_rate_aux_mask)); *__lp = __nv; __nv };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"__cam_csiphy_handle_aux_mem_buffer\0".as_ptr()) as *const u8), (1207 as i32), ((b"CSIPHY:%u provided_mask: 0x%llx current_mask :0x%llx\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, (*(aux_setting_params)).data_rate_aux_mask, ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((((*(csiphy_dev)).soc_info).index) as isize))).data_rate_aux_mask);
 };
}
 };
    return (0 as i32);
}

// source line 1212
unsafe extern "C" fn cam_csiphy_aux_data_populate(mut aux_config_ptr: *mut u64, mut csiphy_dev: *mut csiphy_device) {
    if (!(!(csiphy_dev).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_aux_data_populate\0".as_ptr()) as *const u8), (1217 as i32), ((b"Invalid param\0".as_ptr()) as *const u8));
 };
        return;
    }
    if (!((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((((*(csiphy_dev)).soc_info).index) as isize))).is_3phase) != 0)) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_csiphy_aux_data_populate\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (15 as i32), (3 as i32), ((b"cam_csiphy_aux_data_populate\0".as_ptr()) as *const u8), (1222 as i32), ((b"2PH Sensor is connected to the PHY\0".as_ptr()) as *const u8));
 };
 };
        return;
    }
    (*(aux_config_ptr)) = ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((((*(csiphy_dev)).soc_info).index) as isize))).data_rate_aux_mask;
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_aux_data_populate\0".as_ptr()) as *const u8), (1233 as i32), ((b"CSIPHY:%u configuring aux settings curr_data_rate_idx: %u curr_data_rate: %llu curr_aux_mask: 0x%lx\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, (((*(csiphy_dev)).curr_data_rate_idx) as i32), (*(csiphy_dev)).current_data_rate, ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((((*(csiphy_dev)).soc_info).index) as isize))).data_rate_aux_mask);
 };
}
 };
}

// source line 1236
unsafe extern "C" fn cam_csiphy_cdr_data_populate(mut computed_cdr: *mut u32, mut csiphy_dev: *mut csiphy_device) {
    if (!(!(csiphy_dev).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_cdr_data_populate\0".as_ptr()) as *const u8), (1241 as i32), ((b"Invalid param\0".as_ptr()) as *const u8));
 };
        return;
    }
    if (!((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((((*(csiphy_dev)).soc_info).index) as isize))).is_3phase) != 0)) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_csiphy_cdr_data_populate\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (15 as i32), (3 as i32), ((b"cam_csiphy_cdr_data_populate\0".as_ptr()) as *const u8), (1246 as i32), ((b"2PH Sensor is connected to the PHY\0".as_ptr()) as *const u8));
 };
 };
        return;
    }
    if ((*(csiphy_dev)).cdr_params).cdr_sweep_enabled {
        (*(computed_cdr)) = ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((((*(csiphy_dev)).soc_info).index) as isize))).computed_cdr_value;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_cdr_data_populate\0".as_ptr()) as *const u8), (1259 as i32), ((b"CSIPHY:%u configuring cdr settings curr_data_rate_idx: %u curr_data_rate: %llu curr_cdr_mask: 0x%x updated in memory: %s\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, (((*(csiphy_dev)).curr_data_rate_idx) as i32), (*(csiphy_dev)).current_data_rate, ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((((*(csiphy_dev)).soc_info).index) as isize))).computed_cdr_value, (if (((((*(csiphy_dev)).cdr_params).cdr_sweep_enabled) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
}

// source line 1262
unsafe extern "C" fn cam_csiphy_generic_data_update(mut user_data: *mut core::ffi::c_void, mut blob_type: u32, mut blob_size: u32, mut blob_data: *mut u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csiphy_dev: *mut csiphy_device = ((user_data) as *mut csiphy_device);
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_generic_data_update\0".as_ptr()) as *const u8), (1270 as i32), ((b"blob_type=%d, blob_size=%d\0".as_ptr()) as *const u8), blob_type, blob_size);
 };
}
 };
    match ((blob_type) as i128) {
        0 => '__kf_sw_1: {
            {
                let mut cdr_config_update: *mut cam_csiphy_cdr_sweep_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csiphy_cdr_sweep_params);
                if ((((blob_size) as u64)) < ((32u64))) {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_generic_data_update\0".as_ptr()) as *const u8), (1278 as i32), ((b"Invalid blob size %u, blob_type=%d for CDR update\0".as_ptr()) as *const u8), blob_size, blob_type);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                cdr_config_update = ((blob_data) as *mut cam_csiphy_cdr_sweep_params);
                cam_csiphy_cdr_data_populate((((&raw mut (*(cdr_config_update)).configured_cdr)) as *mut u32), csiphy_dev);
                break '__kf_sw_1;
            }
        },
        1 => '__kf_sw_1: {
            {
                let mut aux_config_update: *mut cam_csiphy_aux_settings_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csiphy_aux_settings_params);
                if ((((blob_size) as u64)) < ((24u64))) {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_generic_data_update\0".as_ptr()) as *const u8), (1291 as i32), ((b"Invalid blob size %u, blob_type=%d for aux update\0".as_ptr()) as *const u8), blob_size, blob_type);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                aux_config_update = ((blob_data) as *mut cam_csiphy_aux_settings_params);
                cam_csiphy_aux_data_populate((((&raw mut (*(aux_config_update)).data_rate_aux_mask)) as *mut u64), csiphy_dev);
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (15 as i32), (2 as i32), ((b"cam_csiphy_generic_data_update\0".as_ptr()) as *const u8), (1301 as i32), ((b"Unknown op code %d for CSIPHY = %d\0".as_ptr()) as *const u8), blob_type, ((*(csiphy_dev)).soc_info).index);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1309
unsafe extern "C" fn __cam_csiphy_generic_blob_handler(mut user_data: *mut core::ffi::c_void, mut blob_type: u32, mut blob_size: u32, mut blob_data: *mut u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csiphy_dev: *mut csiphy_device = ((user_data) as *mut csiphy_device);
    if (((!(!(blob_data).is_null()))) || (((blob_size) == ((0 as u32))))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__cam_csiphy_generic_blob_handler\0".as_ptr()) as *const u8), (1318 as i32), ((b"Invalid blob info %pK %u\0".as_ptr()) as *const u8), blob_data, blob_size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(csiphy_dev).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__cam_csiphy_generic_blob_handler\0".as_ptr()) as *const u8), (1323 as i32), ((b"Invalid user data\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((blob_type) as i128) {
        0 => '__kf_sw_1: {
            {
                let mut cdr_sweep_params: *mut cam_csiphy_cdr_sweep_params = ((blob_data) as *mut cam_csiphy_cdr_sweep_params);
                if ((((blob_size) as u64)) < ((32u64))) {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__cam_csiphy_generic_blob_handler\0".as_ptr()) as *const u8), (1334 as i32), ((b"Invalid blob size expected: 0x%x actual: 0x%x\0".as_ptr()) as *const u8), (32u64), blob_size);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                rc = __cam_csiphy_handle_cdr_sweep_info(csiphy_dev, cdr_sweep_params);
                break '__kf_sw_1;
            }
        },
        1 => '__kf_sw_1: {
            {
                let mut aux_setting_params: *mut cam_csiphy_aux_settings_params = ((blob_data) as *mut cam_csiphy_aux_settings_params);
                if ((((blob_size) as u64)) < ((24u64))) {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__cam_csiphy_generic_blob_handler\0".as_ptr()) as *const u8), (1347 as i32), ((b"Invalid blob size expected: 0x%x actual: 0x%x\0".as_ptr()) as *const u8), (24u64), blob_size);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                rc = __cam_csiphy_handle_aux_mem_buffer(csiphy_dev, aux_setting_params);
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (15 as i32), (2 as i32), ((b"__cam_csiphy_generic_blob_handler\0".as_ptr()) as *const u8), (1355 as i32), ((b"Invalid blob type %d\0".as_ptr()) as *const u8), blob_type);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cmd_buf_parser(mut csiphy_dev: *mut csiphy_device, mut cfg_dev: *mut cam_config_dev_cmd) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut generic_pkt_ptr: u64 = 0 as u64;
    let mut csl_packet: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut csl_packet_u: *mut cam_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut len: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut cmd_buf_type: u32 = 0 as u32;
    '__lbl_put_buf: {
        '__lbl_end: {
            rc = (0 as i32);
            csl_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
            csl_packet_u = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
            cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
            if (((!(!(cfg_dev).is_null()))) || ((!(!(csiphy_dev).is_null())))) {
                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_cmd_buf_parser\0".as_ptr()) as *const u8), (1374 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            rc = cam_mem_get_cpu_buf((((*(cfg_dev)).packet_handle) as i32), (((&raw mut (generic_pkt_ptr))) as *mut u64), (((&raw mut (len))) as *mut u64));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_cmd_buf_parser\0".as_ptr()) as *const u8), (1381 as i32), ((b"Failed to get packet Mem address: %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            remain_len = len;
            if (((((64u64)) > (len))) || ((((*(cfg_dev)).offset) >= (((len).wrapping_sub((64u64))))))) {
                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_cmd_buf_parser\0".as_ptr()) as *const u8), (1390 as i32), ((b"Inval cam_packet strut size: %zu, len_of_buff: %zu\0".as_ptr()) as *const u8), (64u64), len);
 };
                cam_mem_put_cpu_buf((((*(cfg_dev)).packet_handle) as i32));
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_put_buf;
            }
            { let __old = remain_len; let __nv = __old.wrapping_sub((*(cfg_dev)).offset); remain_len = __nv; __nv };
            csl_packet_u = ((((generic_pkt_ptr).wrapping_add((((((*(cfg_dev)).offset) as u32)) as u64)))) as *mut cam_packet);
            rc = cam_packet_util_copy_pkt_to_kmd(csl_packet_u, (((&raw mut (csl_packet))) as *mut *mut cam_packet), remain_len);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_cmd_buf_parser\0".as_ptr()) as *const u8), (1402 as i32), ((b"Copying packet to KMD failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_put_buf;
            }
            if ((*(csl_packet)).num_cmd_buf) != 0 {
                cmd_desc = (((((((cam_packet::__fld_ptr_payload_flex(((csl_packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32)).wrapping_offset(({ let __a: u32 = (*(csl_packet)).cmd_buf_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut cam_cmd_buf_desc);
            } else {
                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_cmd_buf_parser\0".as_ptr()) as *const u8), (1411 as i32), ((b"num_cmd_buffer = %d\0".as_ptr()) as *const u8), (*(csl_packet)).num_cmd_buf);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_cmd_buf_parser\0".as_ptr()) as *const u8), (1417 as i32), ((b"CSIPHY:%u num cmd buffers received: %u\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, (*(csl_packet)).num_cmd_buf);
 };
}
 };
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(csl_packet)).num_cmd_buf))) { break '__kf_loop_1; }
                    rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
                    if (rc) != 0 {
                        break '__lbl_end;
                    }
                    cmd_buf_type = ((*(cmd_desc).wrapping_offset((i) as isize))).meta_data;
                    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_cmd_buf_parser\0".as_ptr()) as *const u8), (1427 as i32), ((b"CSIPHY:%u cmd_buffer_%d type: %u\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, i, cmd_buf_type);
 };
}
 };
                    match ((cmd_buf_type) as i128) {
                        0 => '__kf_sw_2: {
                            rc = __cam_csiphy_parse_lane_info_cmd_buf((*(cfg_dev)).dev_handle, csiphy_dev, ((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
                            break '__kf_sw_2;
                        },
                        2 => '__kf_sw_2: {
                            rc = __cam_csiphy_parse_lane_info_cmd_buf((*(cfg_dev)).dev_handle, csiphy_dev, ((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
                            break '__kf_sw_2;
                        },
                        1 => '__kf_sw_2: {
                            rc = cam_packet_util_process_generic_cmd_buffer(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc), Some(__cam_csiphy_generic_blob_handler), ((csiphy_dev) as *mut core::ffi::c_void));
                            break '__kf_sw_2;
                        },
                        _ => '__kf_sw_2: {
                            { cam_print_log((3 as i32), (15 as i32), (2 as i32), ((b"cam_cmd_buf_parser\0".as_ptr()) as *const u8), (1444 as i32), ((b"Invalid meta type: %u\0".as_ptr()) as *const u8), cmd_buf_type);
 };
                            break '__kf_sw_2;
                        },
                    }
                    if (rc) != 0 {
                        break '__kf_loop_1;
                    }
                }
            }
        } // label: end
        cam_common_mem_free(((csl_packet) as *mut core::ffi::c_void));
    } // label: put_buf
    cam_mem_put_cpu_buf((((*(cfg_dev)).packet_handle) as i32));
    return rc;
    0 as i32
}

// source line 1459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_cphy_irq_config(mut csiphy_dev: *mut csiphy_device) {
    let mut i: i32 = 0 as i32;
    let mut csiphy_irq_reg: *mut csiphy_reg_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_reg_t);
    let mut num_of_irq_status_regs: u32 = (0 as u32);
    let mut csiphybase: *mut core::ffi::c_void = ((*((((&raw mut ((*(csiphy_dev)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    num_of_irq_status_regs = (*((*((*(csiphy_dev)).ctrl_reg)).csiphy_reg)).csiphy_interrupt_status_size;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_of_irq_status_regs))) { break '__kf_loop_1; }
            csiphy_irq_reg = (((((*((*(csiphy_dev)).ctrl_reg)).csiphy_irq_reg).wrapping_offset((i) as isize))) as *mut csiphy_reg_t);
            cam_io_w_mb((((*(csiphy_irq_reg)).reg_data) as u32), (((csiphybase) as *mut u8).wrapping_offset(((*(csiphy_irq_reg)).reg_addr) as isize) as *mut core::ffi::c_void));
            if ((*(csiphy_irq_reg)).delay) != 0 {
                usleep_range((((*(csiphy_irq_reg)).delay) as u64), (((((*(csiphy_irq_reg)).delay).wrapping_add((5 as i32)))) as u64));
            }
        }
    }
}

// source line 1482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_cphy_irq_disable(mut csiphy_dev: *mut csiphy_device) {
    let mut i: i32 = 0 as i32;
    let mut csiphybase: *mut core::ffi::c_void = ((*((((&raw mut ((*(csiphy_dev)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    let mut num_of_irq_status_regs: u32 = (0 as u32);
    num_of_irq_status_regs = (*((*((*(csiphy_dev)).ctrl_reg)).csiphy_reg)).csiphy_interrupt_status_size;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_of_irq_status_regs))) { break '__kf_loop_1; }
            cam_io_w_mb((0 as u32), (((csiphybase) as *mut u8).wrapping_offset((((*((*((*(csiphy_dev)).ctrl_reg)).csiphy_irq_reg).wrapping_offset((i) as isize))).reg_addr) as isize) as *mut core::ffi::c_void));
        }
    }
}

// source line 1497
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_irq(mut irq_num: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut csiphy_dev: *mut csiphy_device = ((data) as *mut csiphy_device);
    let mut csiphy_reg: *mut csiphy_reg_parms_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_reg_parms_t);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(csiphy_dev).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_irq\0".as_ptr()) as *const u8), (1505 as i32), ((b"Invalid Args\0".as_ptr()) as *const u8));
 };
        return (0 as u32);
    }
    base = ((*((((&raw mut ((*(csiphy_dev)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    csiphy_reg = (*((*(csiphy_dev)).ctrl_reg)).csiphy_reg;
    if (*(csiphy_dev)).en_common_status_reg_dump {
        cam_csiphy_common_status_reg_dump(csiphy_dev, ((1 as i32)) != 0);
        cam_io_w_mb((((1 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((*(csiphy_reg)).mipi_csiphy_glbl_irq_cmd_addr) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((0 as u32), (((base) as *mut u8).wrapping_offset(((*(csiphy_reg)).mipi_csiphy_glbl_irq_cmd_addr) as isize) as *mut core::ffi::c_void));
    }
    return (((1 as i32)) as u32);
}

// source line 1521
#[inline(always)]
unsafe extern "C" fn __cam_csiphy_compute_cdr_value(mut cdr_val: *mut i32, mut csiphy_device: *mut csiphy_device) {
    if ((((*(csiphy_device)).cdr_params).tolerance_op_type) == ((((1 as i32)) as u32))) {
        { let __lp = (cdr_val) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(((((*(csiphy_device)).cdr_params).cdr_tolerance) as i32)); *__lp = __nv; __nv };
    } else {
        { let __lp = (cdr_val) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(((((*(csiphy_device)).cdr_params).cdr_tolerance) as i32)); *__lp = __nv; __nv };
    }
}

// source line 1532
unsafe extern "C" fn XM_MIPI_KMD_GET_CTRL_FLAG_VAL(mut ctl_no: i32, mut flag: *mut u8, mut val: *mut u8) {
    let mut p1: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut p2: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    p1 = flag;
    p2 = val;
    (*(p1)) = ((((((((((xm_mipi_kmd_setting) >> (((56 as i32)) as u32))) & ((((255 as i32)) as u64)))) >> ((ctl_no) as u32))) & ((((1 as i32)) as u64)))) as u8);
    (*(p2)) = ((((((xm_mipi_kmd_setting) >> ((((((ctl_no) as u64)) << (((2 as i32)) as u32))) as u32))) & ((((15 as i32)) as u64)))) as u8);
    return;
}

// source line 1545
unsafe extern "C" fn cam_csiphy_cphy_reconfig_work(mut csiphy_device: *mut csiphy_device, mut drate_settings: *mut data_rate_reg_info_t) -> i32 {
    let mut p: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut phy_index: u8 = (0 as u8);
    let mut phy_flag: u8 = (0 as u8);
    let mut phy_val: u8 = (0 as u8);
    let mut ret: i32 = (0 as i32);
    let mut skip_current_setting: i32 = (0 as i32);
    if (((!(!(csiphy_device).is_null()))) || ((!(!(drate_settings).is_null())))) {
        skip_current_setting = (0 as i32);
        return skip_current_setting;
    }
    if (((((*(drate_settings)).this_setting_max_choice) as i32)) != ((0 as i32))) {
        p = (((((&raw mut (*(csiphy_device)).device_name)) as *mut u8)) as *const u8);
        { let __old = p; let __nv = __old.wrapping_offset((((strlen((((((&raw mut (*(csiphy_device)).device_name)) as *mut u8)) as *const u8))).wrapping_sub((((1 as i32)) as u64)))) as isize); p = __nv; __nv };
        ret = kstrtou8(p, (0 as u32), (((&raw mut (phy_index))) as *mut u8));
        XM_MIPI_KMD_GET_CTRL_FLAG_VAL(((phy_index) as i32), (((&raw mut (phy_flag))) as *mut u8), (((&raw mut (phy_val))) as *mut u8));
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_csiphy_cphy_reconfig_work\0".as_ptr()) as *const u8), (1565 as i32), ((b"phy_index[%d], flag=[%d], val=[%d], max_choice[%d], ret %d\0".as_ptr()) as *const u8), ((phy_index) as i32), ((phy_flag) as i32), ((phy_val) as i32), (((*(drate_settings)).this_setting_max_choice) as i32), ret);
 };
        if (phy_flag) != 0 {
            if (((((((*((((&raw mut (xm_mipi_para_index))) as *mut u8)).wrapping_offset((phy_index) as isize))) as i32)).wrapping_add((1 as i32)))) == ((((*(drate_settings)).this_setting_max_choice) as i32))) {
                (*((((&raw mut (xm_mipi_para_index))) as *mut u8)).wrapping_offset((phy_index) as isize)) = (0 as u8);
                skip_current_setting = (0 as i32);
            }
            if (((((*((((&raw mut (xm_mipi_para_index))) as *mut u8)).wrapping_offset((phy_index) as isize))) as i32)) >= ((((*(drate_settings)).this_setting_current_choice) as i32))) {
                skip_current_setting = (1 as i32);
            } else {
                {
                    { let __old = xm_mipi_kmd_setting; let __nv = (__old & ((!((((((15 as i32)) as u64)) << ((((((phy_index) as i32)) << (((2 as i32)) as u32))) as u32)))))); xm_mipi_kmd_setting = __nv; __nv };
                    { let __old = xm_mipi_kmd_setting; let __nv = (__old | ((((((1 as i32)) as u64)) << ((((((phy_index) as i32)).wrapping_add((56 as i32)))) as u32)))); xm_mipi_kmd_setting = __nv; __nv };
                    { let __old = xm_mipi_kmd_setting; let __nv = (__old | ((((0 as u64)) << ((((((phy_index) as i32)) << (((2 as i32)) as u32))) as u32)))); xm_mipi_kmd_setting = __nv; __nv };
                }
                { let __lp = ((((((&raw mut (xm_mipi_para_index))) as *mut u8)).wrapping_offset((phy_index) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((((((&raw mut (xm_mipi_para_index))) as *mut u8)).wrapping_offset((phy_index) as isize))) as *mut u8; let __old = *__lp; let __nv = { let __b: u8 = (((((*(drate_settings)).this_setting_max_choice) as i32)) as u8); if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; *__lp = __nv; __nv };
                skip_current_setting = (0 as i32);
            }
        }
    }
    return skip_current_setting;
}

// source line 1588
unsafe extern "C" fn cam_csiphy_cphy_data_rate_config(mut csiphy_device: *mut csiphy_device, mut idx: i32, mut datarate_variant_idx: u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut data_rate_idx: u32 = 0 as u32;
    let mut required_phy_data_rate: u64 = 0 as u64;
    let mut csiphybase: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut num_data_rates: i64 = 0 as i64;
    let mut settings_table: *mut data_rate_settings_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut data_rate_settings_t);
    let mut settle_cnt: u16 = (0 as u16);
    let mut reg_addr: u32 = 0 as u32;
    let mut reg_data: u32 = 0 as u32;
    let mut reg_param_type: u32 = 0 as u32;
    let mut delay: i32 = 0 as i32;
    let mut config_params: *mut csiphy_reg_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_reg_t);
    let mut cdr_regs: *mut csiphy_reg_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_reg_t);
    let mut csiphy_index: u8 = (0 as u8);
    let mut channel_type: u32 = 0 as u32;
    if ((((csiphy_device) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_device)))) || ((((*(csiphy_device)).ctrl_reg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_ctrl_t))))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_cphy_data_rate_config\0".as_ptr()) as *const u8), (1605 as i32), ((b"Device is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((*(csiphy_device)).ctrl_reg)).data_rates_settings_table) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut data_rate_settings_t))) {
        { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_cphy_data_rate_config\0".as_ptr()) as *const u8), (1611 as i32), ((b"Data rate specific register table not available\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    if ((((*(csiphy_device)).soc_info).index) >= ((((8 as i32)) as u32))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_cphy_data_rate_config\0".as_ptr()) as *const u8), (1617 as i32), ((b"soc_info.index:%d >= MAX_CSIPHY:%d \0".as_ptr()) as *const u8), ((*(csiphy_device)).soc_info).index, (8 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    required_phy_data_rate = ((*((((&raw mut (*(csiphy_device)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((idx) as isize))).data_rate;
    csiphybase = ((*((((&raw mut ((*(csiphy_device)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    settings_table = (*((*(csiphy_device)).ctrl_reg)).data_rates_settings_table;
    num_data_rates = (*(settings_table)).num_data_rate_settings;
    rc = cam_csiphy_get_settle_count(csiphy_device, idx, (((&raw mut (settle_cnt))) as *mut u16));
    if (rc) != 0 {
        return rc;
    }
    csiphy_index = ((((*(csiphy_device)).soc_info).index) as u8);
    channel_type = ((*((((&raw mut (*(csiphy_device)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((idx) as isize))).channel_type;
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_cphy_data_rate_config\0".as_ptr()) as *const u8), (1633 as i32), ((b"required data rate : %llu\0".as_ptr()) as *const u8), required_phy_data_rate);
 };
}
 };
    {
        data_rate_idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = data_rate_idx; let __nv = (__old).wrapping_add(1); data_rate_idx = __nv; __old }; }
            if !(((((data_rate_idx) as i64)) < (num_data_rates))) { break '__kf_loop_1; }
            let mut drate_settings: *mut data_rate_reg_info_t = (*(settings_table)).data_rate_settings;
            let mut supported_phy_bw: u64 = ((*(drate_settings).wrapping_offset((data_rate_idx) as isize))).bandwidth;
            let mut num_reg_entries: i64 = ((*(drate_settings).wrapping_offset((data_rate_idx) as isize))).data_rate_reg_array_size;
            let mut drate_reg_array: *mut *mut csiphy_reg_t = (((((((&raw mut ((*(drate_settings).wrapping_offset((data_rate_idx) as isize))).data_rate_reg_array)) as *mut [*mut csiphy_reg_t; 3])).wrapping_offset((csiphy_index) as isize))) as *mut *mut csiphy_reg_t);
            if ((((required_phy_data_rate) > (supported_phy_bw))) && (((((data_rate_idx) as i64)) < (((num_data_rates).wrapping_sub((((1 as i32)) as i64))))))) {
                { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_cphy_data_rate_config\0".as_ptr()) as *const u8), (1645 as i32), ((b"Skipping table [%d] with BW: %llu, Required data_rate: %llu\0".as_ptr()) as *const u8), data_rate_idx, supported_phy_bw, required_phy_data_rate);
 };
}
 };
                continue '__kf_loop_1;
            }
            if (((cam_csiphy_xm_data).auto_eq_enable) == ((((1 as i32)) as u32))) {
                { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_cphy_data_rate_config\0".as_ptr()) as *const u8), (1651 as i32), ((b"auto eq enable\0".as_ptr()) as *const u8));
 };
                if ((cam_csiphy_cphy_reconfig_work(csiphy_device, ((((drate_settings).wrapping_offset((data_rate_idx) as isize))) as *mut data_rate_reg_info_t))) == ((1 as i32))) {
                    { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_cphy_data_rate_config\0".as_ptr()) as *const u8), (1655 as i32), ((b"double Skipping table [%d] with BW: %llu, Required data_rate: %llu\0".as_ptr()) as *const u8), data_rate_idx, supported_phy_bw, required_phy_data_rate);
 };
                    continue '__kf_loop_1;
                }
                { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_cphy_data_rate_config\0".as_ptr()) as *const u8), (1661 as i32), ((b"table [%d] with BW: %llu, Required data_rate: %llu, max.using[%d.%d]\0".as_ptr()) as *const u8), data_rate_idx, supported_phy_bw, required_phy_data_rate, ((((*(drate_settings).wrapping_offset((data_rate_idx) as isize))).this_setting_max_choice) as i32), ((((*(drate_settings).wrapping_offset((data_rate_idx) as isize))).this_setting_current_choice) as i32));
 };
            }
            { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_cphy_data_rate_config\0".as_ptr()) as *const u8), (1666 as i32), ((b"table[%d] BW : %llu Selected\0".as_ptr()) as *const u8), data_rate_idx, supported_phy_bw);
 };
}
 };
            if !(strstr((((((&raw mut (csiphy_qmargin))) as *mut u8)) as *const u8), ((b"default\0".as_ptr()) as *const u8))).is_null() {
                ((*(csiphy_device)).qmargin_data).bw = supported_phy_bw;
            }
            if ((((datarate_variant_idx) as i32)) >= ((3 as i32))) {
                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_cphy_data_rate_config\0".as_ptr()) as *const u8), (1673 as i32), ((b"Datarate variant Idx: %u can not exceed %u\0".as_ptr()) as *const u8), ((datarate_variant_idx) as i32), (2 as i32));
 };
                return ((22 as i32)).wrapping_neg();
            }
            config_params = (*(drate_reg_array).wrapping_offset((datarate_variant_idx) as isize));
            if (!(!(config_params).is_null())) {
                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_cphy_data_rate_config\0".as_ptr()) as *const u8), (1680 as i32), ((b"Datarate settings are null. datarate variant idx: %u\0".as_ptr()) as *const u8), ((datarate_variant_idx) as i32));
 };
                return ((22 as i32)).wrapping_neg();
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i64)) < (num_reg_entries))) { break '__kf_loop_2; }
                    reg_addr = ((((*(config_params).wrapping_offset((i) as isize))).reg_addr) as u32);
                    reg_data = ((((*(config_params).wrapping_offset((i) as isize))).reg_data) as u32);
                    reg_param_type = ((*(config_params).wrapping_offset((i) as isize))).csiphy_param_type;
                    delay = ((*(config_params).wrapping_offset((i) as isize))).delay;
                    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_cphy_data_rate_config\0".as_ptr()) as *const u8), (1692 as i32), ((b"param_type: %d writing reg : %x val : %x delay: %dus\0".as_ptr()) as *const u8), reg_param_type, reg_addr, reg_data, delay);
 };
}
 };
                    match ((reg_param_type) as i128) {
                        1 => '__kf_sw_3: {
                            cam_io_w_mb(reg_data, (((csiphybase) as *mut u8).wrapping_offset((reg_addr) as isize) as *mut core::ffi::c_void));
                            break '__kf_sw_3;
                        },
                        4096 => '__kf_sw_3: {
                            if ((channel_type) == ((0 as u32))) {
                                cam_io_w_mb(reg_data, (((csiphybase) as *mut u8).wrapping_offset((reg_addr) as isize) as *mut core::ffi::c_void));
                            }
                            break '__kf_sw_3;
                        },
                        8192 => '__kf_sw_3: {
                            if ((channel_type) == ((((1 as i32)) as u32))) {
                                cam_io_w_mb(reg_data, (((csiphybase) as *mut u8).wrapping_offset((reg_addr) as isize) as *mut core::ffi::c_void));
                            }
                            break '__kf_sw_3;
                        },
                        4 => '__kf_sw_3: {
                            cam_io_w_mb(((((((settle_cnt) as i32)) & ((255 as i32)))) as u32), (((csiphybase) as *mut u8).wrapping_offset((reg_addr) as isize) as *mut core::ffi::c_void));
                            break '__kf_sw_3;
                        },
                        8 => '__kf_sw_3: {
                            cam_io_w_mb(((((((((settle_cnt) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u32), (((csiphybase) as *mut u8).wrapping_offset((reg_addr) as isize) as *mut core::ffi::c_void));
                            break '__kf_sw_3;
                        },
                        1024 => '__kf_sw_3: {
                            {
                                let mut phy_idx: u32 = ((*(csiphy_device)).soc_info).index;
                                if (((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).data_rate_aux_mask) & ((((1 as u64)) << ((data_rate_idx) as u32))))) != 0 {
                                    cam_io_w_mb(reg_data, (((csiphybase) as *mut u8).wrapping_offset((reg_addr) as isize) as *mut core::ffi::c_void));
                                    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_cphy_data_rate_config\0".as_ptr()) as *const u8), (1724 as i32), ((b"CSIPHY: %u configuring new aux setting reg_addr: 0x%x reg_val: 0x%x\0".as_ptr()) as *const u8), ((*(csiphy_device)).soc_info).index, reg_addr, reg_data);
 };
}
 };
                                }
                            }
                            break '__kf_sw_3;
                        },
                        _ => '__kf_sw_3: {
                            { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_cphy_data_rate_config\0".as_ptr()) as *const u8), (1729 as i32), ((b"Do Nothing\0".as_ptr()) as *const u8));
 };
}
 };
                            break '__kf_sw_3;
                        },
                    }
                    if ((((((((((reg_param_type) as u64)) == ((6144 as u64)))) && (((channel_type) == ((0 as u32)))))) || (((((((reg_param_type) as u64)) == ((10240 as u64)))) && (((channel_type) == ((((1 as i32)) as u32)))))))) || (((((reg_param_type) as u64)) == ((2048 as u64))))) {
                        let mut cdr_val: i32 = ((reg_data) as i32);
                        let mut cdr_params: *mut cam_csiphy_dev_cdr_sweep_params = (((&raw mut (*(csiphy_device)).cdr_params)) as *mut cam_csiphy_dev_cdr_sweep_params);
                        if (*(cdr_params)).cdr_sweep_enabled {
                            __cam_csiphy_compute_cdr_value((((&raw mut (cdr_val))) as *mut i32), csiphy_device);
                            if ((cdr_val) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_cphy_data_rate_config\0".as_ptr()) as *const u8), (1752 as i32), ((b"CSIPHY: %u invalid CDR tolerance computation, default: 0x%x tolerance: 0x%x op_type: 0x%x\0".as_ptr()) as *const u8), ((*(csiphy_device)).soc_info).index, reg_data, (*(cdr_params)).cdr_tolerance, (*(cdr_params)).tolerance_op_type);
 };
                                return ((22 as i32)).wrapping_neg();
                            }
                            ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((((*(csiphy_device)).soc_info).index) as isize))).computed_cdr_value = ((cdr_val) as u32);
                        }
                        cam_io_w_mb(((cdr_val) as u32), (((csiphybase) as *mut u8).wrapping_offset((reg_addr) as isize) as *mut core::ffi::c_void));
                        { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_cphy_data_rate_config\0".as_ptr()) as *const u8), (1763 as i32), ((b"CSIPHY: %u CDR reg_addr: 0x%x reg_val: 0x%x sweep test: %s\0".as_ptr()) as *const u8), ((*(csiphy_device)).soc_info).index, reg_addr, cdr_val, (if ((((*(cdr_params)).cdr_sweep_enabled) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
                    }
                    if ((!(strstr((((((&raw mut (csiphy_qmargin))) as *mut u8)) as *const u8), ((b"default\0".as_ptr()) as *const u8))).is_null()) && (((((reg_param_type) as u64)) == ((2048 as u64))))) {
                        cdr_regs = (((((((&raw mut ((*(csiphy_device)).qmargin_data).cdr_regs)) as *mut csiphy_reg_t)).wrapping_offset(((0 as i32)) as isize))) as *mut csiphy_reg_t);
                        ((*(cdr_regs).wrapping_offset((j) as isize))).reg_addr = ((reg_addr) as i32);
                        ((*(cdr_regs).wrapping_offset((j) as isize))).reg_data = ((reg_data) as i32);
                        ((*(cdr_regs).wrapping_offset((j) as isize))).delay = delay;
                        { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                    }
                    if ((delay) > ((0 as i32))) {
                        usleep_range(((delay) as u64), ((((delay).wrapping_add((5 as i32)))) as u64));
                    }
                }
            }
            (*(csiphy_device)).curr_data_rate_idx = ((data_rate_idx) as u8);
            break '__kf_loop_1;
        }
    }
    return (0 as i32);
}

// source line 1786
unsafe extern "C" fn __cam_csiphy_prgm_bist_reg(mut csiphy_dev: *mut csiphy_device, mut is_3phase: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut bist_arr_size: i32 = 0 as i32;
    let mut csiphy_common_reg: *mut csiphy_reg_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_reg_t);
    let mut csiphybase: *mut core::ffi::c_void = ((*((((&raw mut ((*(csiphy_dev)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    if is_3phase {
        csiphy_common_reg = (*((*((*(csiphy_dev)).ctrl_reg)).csiphy_bist_reg)).bist_3ph_settings_arry;
        bist_arr_size = (((*((*((*(csiphy_dev)).ctrl_reg)).csiphy_bist_reg)).num_3ph_bist_settings) as i32);
    } else {
        csiphy_common_reg = (*((*((*(csiphy_dev)).ctrl_reg)).csiphy_bist_reg)).bist_2ph_settings_arry;
        bist_arr_size = (((*((*((*(csiphy_dev)).ctrl_reg)).csiphy_bist_reg)).num_2ph_bist_settings) as i32);
    }
    if (!(!(csiphy_common_reg).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"__cam_csiphy_prgm_bist_reg\0".as_ptr()) as *const u8), (1805 as i32), ((b"No Bist Settings available for %s\0".as_ptr()) as *const u8), (if (((is_3phase) as i32)) != 0 { ((b"CPHY\0".as_ptr()) as *mut u8) } else { ((b"DPHY\0".as_ptr()) as *mut u8) }));
 };
}
 };
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (bist_arr_size))) { break '__kf_loop_1; }
            cam_io_w_mb(((((*(csiphy_common_reg).wrapping_offset((i) as isize))).reg_data) as u32), (((csiphybase) as *mut u8).wrapping_offset((((*(csiphy_common_reg).wrapping_offset((i) as isize))).reg_addr) as isize) as *mut core::ffi::c_void));
            if (((*(csiphy_common_reg).wrapping_offset((i) as isize))).delay) != 0 {
                usleep_range(((((*(csiphy_common_reg).wrapping_offset((i) as isize))).delay) as u64), ((((((*(csiphy_common_reg).wrapping_offset((i) as isize))).delay).wrapping_add((5 as i32)))) as u64));
            }
        }
    }
    return (0 as i32);
}

// source line 1820
unsafe extern "C" fn cam_csiphy_program_secure_mode(mut csiphy_dev: *mut csiphy_device, mut protect: bool, mut offset: i32, mut is_shutdown: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (*(csiphy_dev)).domain_id_security {
        if (!(((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset) as isize))).secure_info_updated)) {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_program_secure_mode\0".as_ptr()) as *const u8), (1829 as i32), ((b"PHY[%u] domain id info not updated, aborting secure call\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index);
 };
            return ((22 as i32)).wrapping_neg();
        }
        rc = cam_cpas_enable_clks_for_domain_id(((1 as i32)) != 0);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_program_secure_mode\0".as_ptr()) as *const u8), (1836 as i32), ((b"Failed to enable the Domain ID clocks\0".as_ptr()) as *const u8));
 };
            return rc;
        }
    }
    rc = cam_csiphy_notify_secure_mode(csiphy_dev, protect, offset, is_shutdown);
    if (*(csiphy_dev)).domain_id_security {
        if (cam_cpas_enable_clks_for_domain_id(((0 as i32)) != 0)) != 0 {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_program_secure_mode\0".as_ptr()) as *const u8), (1845 as i32), ((b"Failed to disable the Domain ID clocks\0".as_ptr()) as *const u8));
 };
        }
        if (!(protect)) {
            ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset) as isize))).secure_info_updated = ((0 as i32)) != 0;
        }
    }
    return rc;
}

// source line 1854
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_config_dev(mut csiphy_dev: *mut csiphy_device, mut dev_handle: i32, mut datarate_variant_idx: u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut lane_enable: u32 = (0 as u32);
    let mut i: u16 = (0 as u16);
    let mut cfg_size: u16 = (0 as u16);
    let mut settle_cnt: u16 = (0 as u16);
    let mut skew_cal_enable: u8 = (0 as u8);
    let mut index: i32 = 0 as i32;
    let mut csiphybase: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut reg_array: *mut csiphy_reg_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_reg_t);
    let mut csiphy_reg: *mut csiphy_reg_parms_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_reg_parms_t);
    let mut is_3phase: bool = ((0 as i32)) != 0;
    csiphybase = ((*((((&raw mut ((*(csiphy_dev)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_config_dev\0".as_ptr()) as *const u8), (1870 as i32), ((b"ENTER\0".as_ptr()) as *const u8));
 };
}
 };
    if (!(!(csiphybase).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_config_dev\0".as_ptr()) as *const u8), (1872 as i32), ((b"csiphybase NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    index = cam_csiphy_get_instance_offset(csiphy_dev, dev_handle);
    if ((((index) < ((0 as i32)))) || (((index) >= ((((*(csiphy_dev)).session_max_device_support) as i32))))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_config_dev\0".as_ptr()) as *const u8), (1878 as i32), ((b"index is invalid: %d\0".as_ptr()) as *const u8), index);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_config_dev\0".as_ptr()) as *const u8), (1885 as i32), ((b"Index: %d: expected dev_hdl: 0x%x : derived dev_hdl: 0x%x\0".as_ptr()) as *const u8), index, dev_handle, (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).hdl_data).device_hdl);
 };
}
 };
    if (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_3phase) != 0 {
        is_3phase = ((1 as i32)) != 0;
    }
    csiphy_reg = (*((*(csiphy_dev)).ctrl_reg)).csiphy_reg;
    if ((*(csiphy_dev)).combo_mode) != 0 {
        if is_3phase {
            if !((*((*(csiphy_dev)).ctrl_reg)).csiphy_3ph_combo_reg).is_null() {
                reg_array = (*((*(csiphy_dev)).ctrl_reg)).csiphy_3ph_combo_reg;
                cfg_size = (((*(csiphy_reg)).csiphy_3ph_combo_config_array_size) as u16);
            } else {
                { cam_print_log((3 as i32), (15 as i32), (2 as i32), ((b"cam_csiphy_config_dev\0".as_ptr()) as *const u8), (1899 as i32), ((b"CPHY combo mode reg settings not found\0".as_ptr()) as *const u8));
 };
                reg_array = (*((*(csiphy_dev)).ctrl_reg)).csiphy_3ph_reg;
                cfg_size = (((*(csiphy_reg)).csiphy_3ph_config_array_size) as u16);
            }
        } else {
            if !((*((*(csiphy_dev)).ctrl_reg)).csiphy_2ph_combo_mode_reg).is_null() {
                reg_array = (*((*(csiphy_dev)).ctrl_reg)).csiphy_2ph_combo_mode_reg;
                cfg_size = (((*(csiphy_reg)).csiphy_2ph_combo_config_array_size) as u16);
            } else {
                { cam_print_log((3 as i32), (15 as i32), (2 as i32), ((b"cam_csiphy_config_dev\0".as_ptr()) as *const u8), (1909 as i32), ((b"DPHY combo mode reg settings not found\0".as_ptr()) as *const u8));
 };
                reg_array = (*((*(csiphy_dev)).ctrl_reg)).csiphy_2ph_reg;
                cfg_size = (((*(csiphy_reg)).csiphy_2ph_config_array_size) as u16);
            }
        }
    } else {
        if ((*(csiphy_dev)).cphy_dphy_combo_mode) != 0 {
            if !((*((*(csiphy_dev)).ctrl_reg)).csiphy_2ph_3ph_mode_reg).is_null() {
                reg_array = (*((*(csiphy_dev)).ctrl_reg)).csiphy_2ph_3ph_mode_reg;
                cfg_size = (((*(csiphy_reg)).csiphy_2ph_3ph_config_array_size) as u16);
            } else {
                reg_array = (*((*(csiphy_dev)).ctrl_reg)).csiphy_3ph_reg;
                cfg_size = (((*(csiphy_reg)).csiphy_3ph_config_array_size) as u16);
                { cam_print_log((3 as i32), (15 as i32), (2 as i32), ((b"cam_csiphy_config_dev\0".as_ptr()) as *const u8), (1923 as i32), ((b"Unsupported configuration, Falling back to CPHY mission mode\0".as_ptr()) as *const u8));
 };
            }
        } else {
            if is_3phase {
                { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_config_dev\0".as_ptr()) as *const u8), (1929 as i32), ((b"3phase Non combo mode reg array selected\0".as_ptr()) as *const u8));
 };
}
 };
                reg_array = (*((*(csiphy_dev)).ctrl_reg)).csiphy_3ph_reg;
                cfg_size = (((*(csiphy_reg)).csiphy_3ph_config_array_size) as u16);
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_config_dev\0".as_ptr()) as *const u8), (1934 as i32), ((b"2PHASE Non combo mode reg array selected\0".as_ptr()) as *const u8));
 };
}
 };
                reg_array = (*((*(csiphy_dev)).ctrl_reg)).csiphy_2ph_reg;
                cfg_size = (((*(csiphy_reg)).csiphy_2ph_config_array_size) as u16);
            }
        }
    }
    lane_enable = ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_enable;
    if (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_3phase) != 0 {
        rc = cam_csiphy_cphy_data_rate_config(csiphy_dev, index, datarate_variant_idx);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_config_dev\0".as_ptr()) as *const u8), (1947 as i32), ((b"Date rate specific configuration failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
    }
    rc = cam_csiphy_get_settle_count(csiphy_dev, index, (((&raw mut (settle_cnt))) as *mut u16));
    if (rc) != 0 {
        return rc;
    }
    skew_cal_enable = ((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).mipi_flags) as u8);
    if (!((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_3phase) != 0)) {
        {
            i = (0 as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((cfg_size) as i32)))) { break '__kf_loop_1; }
                { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_csiphy_config_dev\0".as_ptr()) as *const u8), (1963 as i32), ((b"register index: %d/%d, param_type: %d, writing reg: %x, val: %x, delay: %dus\0".as_ptr()) as *const u8), ((i) as i32), ((cfg_size) as i32), ((*(reg_array).wrapping_offset((i) as isize))).csiphy_param_type, ((*(reg_array).wrapping_offset((i) as isize))).reg_addr, ((*(reg_array).wrapping_offset((i) as isize))).reg_data, ((*(reg_array).wrapping_offset((i) as isize))).delay);
 };
}
 };
            }
        }
    }
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((cfg_size) as i32)))) { break '__kf_loop_2; }
            match ((((*(reg_array).wrapping_offset((i) as isize))).csiphy_param_type) as i128) {
                2 => '__kf_sw_3: {
                    cam_io_w_mb(lane_enable, (((csiphybase) as *mut u8).wrapping_offset((((*(reg_array).wrapping_offset((i) as isize))).reg_addr) as isize) as *mut core::ffi::c_void));
                    break '__kf_sw_3;
                },
                1 => '__kf_sw_3: {
                    cam_io_w_mb(((((*(reg_array).wrapping_offset((i) as isize))).reg_data) as u32), (((csiphybase) as *mut u8).wrapping_offset((((*(reg_array).wrapping_offset((i) as isize))).reg_addr) as isize) as *mut core::ffi::c_void));
                    break '__kf_sw_3;
                },
                4 => '__kf_sw_3: {
                    cam_io_w_mb(((((((settle_cnt) as i32)) & ((255 as i32)))) as u32), (((csiphybase) as *mut u8).wrapping_offset((((*(reg_array).wrapping_offset((i) as isize))).reg_addr) as isize) as *mut core::ffi::c_void));
                    break '__kf_sw_3;
                },
                8 => '__kf_sw_3: {
                    cam_io_w_mb(((((((((settle_cnt) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u32), (((csiphybase) as *mut u8).wrapping_offset((((*(reg_array).wrapping_offset((i) as isize))).reg_addr) as isize) as *mut core::ffi::c_void));
                    break '__kf_sw_3;
                },
                64 => '__kf_sw_3: {
                    if (skew_cal_enable) != 0 {
                        cam_io_w_mb(((((*(reg_array).wrapping_offset((i) as isize))).reg_data) as u32), (((csiphybase) as *mut u8).wrapping_offset((((*(reg_array).wrapping_offset((i) as isize))).reg_addr) as isize) as *mut core::ffi::c_void));
                    } else {
                        cam_io_w_mb((0 as u32), (((csiphybase) as *mut u8).wrapping_offset((((*(reg_array).wrapping_offset((i) as isize))).reg_addr) as isize) as *mut core::ffi::c_void));
                    }
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_config_dev\0".as_ptr()) as *const u8), (1989 as i32), ((b"Do Nothing\0".as_ptr()) as *const u8));
 };
}
 };
                    break '__kf_sw_3;
                },
            }
            if ((((*(reg_array).wrapping_offset((i) as isize))).delay) > ((0 as i32))) {
                usleep_range(((((*(reg_array).wrapping_offset((i) as isize))).delay) as u64), ((((((*(reg_array).wrapping_offset((i) as isize))).delay).wrapping_add((5 as i32)))) as u64));
            }
        }
    }
    if ((*(csiphy_dev)).preamble_enable) != 0 {
        __cam_csiphy_prgm_bist_reg(csiphy_dev, is_3phase);
    }
    cam_csiphy_cphy_irq_config(csiphy_dev);
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_config_dev\0".as_ptr()) as *const u8), (2002 as i32), ((b"EXIT\0".as_ptr()) as *const u8));
 };
}
 };
    return rc;
}

// source line 2006
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_shutdown(mut csiphy_dev: *mut csiphy_device) {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut param: *mut cam_csiphy_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csiphy_param);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    if (((*(csiphy_dev)).csiphy_state) == ((0 as u32))) {
        return;
    }
    if (((!(((*(csiphy_dev)).acquire_count) != 0))) && ((!(((*(csiphy_dev)).start_dev_count) != 0)))) {
        return;
    }
    if (((*(csiphy_dev)).acquire_count) >= ((((3 as i32)) as u32))) {
        { cam_print_log((3 as i32), (15 as i32), (2 as i32), ((b"cam_csiphy_shutdown\0".as_ptr()) as *const u8), (2020 as i32), ((b"acquire count is invalid: %u\0".as_ptr()) as *const u8), (*(csiphy_dev)).acquire_count);
 };
        (*(csiphy_dev)).acquire_count = (((3 as i32)) as u32);
    }
    if (((((*(csiphy_dev)).csiphy_state) == ((((2 as i32)) as u32)))) || (((*(csiphy_dev)).start_dev_count) != 0)) {
        soc_info = (((&raw mut (*(csiphy_dev)).soc_info)) as *mut cam_hw_soc_info);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(csiphy_dev)).acquire_count))) { break '__kf_loop_1; }
                param = (((((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))) as *mut cam_csiphy_param);
                if ((*(param)).secure_mode) != 0 {
                    cam_csiphy_program_secure_mode(csiphy_dev, ((0 as i32)) != 0, i, ((1 as i32)) != 0);
                }
                (*(param)).secure_mode = (0 as u8);
                if ((((((*(soc_info)).is_clk_drv_en) as i32)) != 0) && (((((*(param)).use_hw_client_voting) as i32)) != 0)) {
                    rc = cam_soc_util_set_src_clk_rate(soc_info, (*(param)).conn_csid_idx, (0 as u64), (0 as u64));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_shutdown\0".as_ptr()) as *const u8), (2044 as i32), ((b"[%d] Failed in setting clk rate for %d\0".as_ptr()) as *const u8), (*(soc_info)).index, (*(param)).conn_csid_idx);
 };
                    } else {
                        rc = cam_soc_util_cesta_channel_switch((((*(param)).conn_csid_idx) as u32), ((b"csiphy_shutdown\0".as_ptr()) as *const u8));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_shutdown\0".as_ptr()) as *const u8), (2051 as i32), ((b"Failed to apply power states for cesta client:%d rc:%d\0".as_ptr()) as *const u8), (*(param)).conn_csid_idx, rc);
 };
                        }
                    }
                }
                cam_csiphy_reset_phyconfig_param(csiphy_dev, i);
            }
        }
        mutex_lock((((&raw mut (active_csiphy_cnt_mutex))) as *mut mutex));
        if ((((((*(csiphy_dev)).prgm_cmn_reg_across_csiphy) as i32)) != 0) && (((active_csiphy_hw_cnt) > ((0 as i32))))) {
            { let __old = active_csiphy_hw_cnt; let __nv = (__old).wrapping_sub(1); active_csiphy_hw_cnt = __nv; __old };
            cam_csiphy_program_common_registers(csiphy_dev, ((1 as i32)) != 0, (0 as u32));
        }
        mutex_unlock((((&raw mut (active_csiphy_cnt_mutex))) as *mut mutex));
        cam_csiphy_reset(csiphy_dev);
        cam_soc_util_disable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ((1 as i32)) != 0);
        if ((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).aon_cam_id) == ((((255 as i32)) as u32))) {
            cam_cpas_stop((*(csiphy_dev)).cpas_handle);
        }
        (*(csiphy_dev)).csiphy_state = (((1 as i32)) as u32);
    }
    if (((*(csiphy_dev)).csiphy_state) == ((((1 as i32)) as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(csiphy_dev)).acquire_count))) { break '__kf_loop_2; }
                if (((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).hdl_data).device_hdl) != (((1 as i32)).wrapping_neg())) {
                    rc = cam_destroy_device_hdl((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).hdl_data).device_hdl);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_shutdown\0".as_ptr()) as *const u8), (2084 as i32), ((b"Failed at destroying the device hdl: 0x%x\0".as_ptr()) as *const u8), (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).hdl_data).device_hdl);
 };
                    }
                }
                (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).hdl_data).device_hdl = ((1 as i32)).wrapping_neg();
                (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((i) as isize))).hdl_data).session_hdl = ((1 as i32)).wrapping_neg();
            }
        }
    }
    (*(csiphy_dev)).ref_count = (0 as i32);
    (*(csiphy_dev)).acquire_count = (0 as u32);
    (*(csiphy_dev)).start_dev_count = (0 as u32);
    (*(csiphy_dev)).csiphy_state = (0 as u32);
}

// source line 2097
unsafe extern "C" fn cam_csiphy_external_cmd(mut csiphy_dev: *mut csiphy_device, mut p_submit_cmd: *mut cam_config_dev_cmd) -> i32 {
    let mut cam_cmd_csiphy_info: cam_csiphy_info = core::mem::zeroed::<cam_csiphy_info>();
    let mut rc: i32 = (0 as i32);
    let mut index: i32 = ((1 as i32)).wrapping_neg();
    if (copy_from_user((((((&raw mut (cam_cmd_csiphy_info))) as *mut cam_csiphy_info)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(p_submit_cmd)).packet_handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) != 0 {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_external_cmd\0".as_ptr()) as *const u8), (2107 as i32), ((b"failed to copy cam_csiphy_info\n\0".as_ptr()) as *const u8));
 };
        rc = ((14 as i32)).wrapping_neg();
    } else {
        index = cam_csiphy_get_instance_offset(csiphy_dev, (*(p_submit_cmd)).dev_handle);
        if ((((index) < ((0 as i32)))) || (((index) >= ((((*(csiphy_dev)).session_max_device_support) as i32))))) {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_external_cmd\0".as_ptr()) as *const u8), (2114 as i32), ((b"index is invalid: %d\0".as_ptr()) as *const u8), index);
 };
            return ((22 as i32)).wrapping_neg();
        }
        ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_cnt = core::ptr::read_unaligned(((&raw mut (cam_cmd_csiphy_info).lane_cnt)) as *const u8);
        ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_assign = core::ptr::read_unaligned(((&raw mut (cam_cmd_csiphy_info).lane_assign)) as *const u16);
        ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).settle_time = core::ptr::read_unaligned(((&raw mut (cam_cmd_csiphy_info).settle_time)) as *const u64);
        ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).data_rate = core::ptr::read_unaligned(((&raw mut (cam_cmd_csiphy_info).data_rate)) as *const u64);
        { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_external_cmd\0".as_ptr()) as *const u8), (2130 as i32), ((b"%s CONFIG_DEV_EXT settle_time= %lld lane_cnt=%d\0".as_ptr()) as *const u8), ((b"cam_csiphy_external_cmd\0".as_ptr()) as *const u8), ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).settle_time, ((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_cnt) as i32));
 };
}
 };
    }
    return rc;
}

// source line 2136
unsafe extern "C" fn cam_csiphy_update_lane_selection(mut csiphy: *mut csiphy_device, mut index: i32, mut enable: bool) -> i32 {
    let mut lane_enable: u32 = 0 as u32;
    let mut base_address: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut lane_reg_addr: i32 = 0 as i32;
    let mut delay: i32 = 0 as i32;
    base_address = ((*((((&raw mut ((*(csiphy)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    lane_reg_addr = (*((*((*(csiphy)).ctrl_reg)).csiphy_lane_config_reg)).reg_addr;
    delay = (*((*((*(csiphy)).ctrl_reg)).csiphy_lane_config_reg)).delay;
    lane_enable = cam_io_r((((base_address) as *mut u8).wrapping_offset((lane_reg_addr) as isize) as *mut core::ffi::c_void));
    if enable {
        { let __old = lane_enable; let __nv = (__old | (((*((((&raw mut (*(csiphy)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_enable)); lane_enable = __nv; __nv };
    } else {
        { let __old = lane_enable; let __nv = (__old & ((!(((*((((&raw mut (*(csiphy)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_enable)))); lane_enable = __nv; __nv };
    }
    { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_update_lane_selection\0".as_ptr()) as *const u8), (2155 as i32), ((b"lane_reg_addr: 0x%x, lane_assign: 0x%x, lane_enable: 0x%x, delay: %d\0".as_ptr()) as *const u8), lane_reg_addr, ((((*((((&raw mut (*(csiphy)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).lane_assign) as i32), lane_enable, delay);
 };
    cam_io_w_mb(lane_enable, (((base_address) as *mut u8).wrapping_offset((lane_reg_addr) as isize) as *mut core::ffi::c_void));
    if (delay) != 0 {
        usleep_range(((delay) as u64), ((((delay).wrapping_add((5 as i32)))) as u64));
    }
    return (0 as i32);
}

// source line 2165
unsafe extern "C" fn __csiphy_cpas_configure_for_main_or_aon(mut get_access: bool, mut phy_idx: u32, mut aon_sel_params: *mut cam_csiphy_aon_sel_params_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut aon_config: u32 = (0 as u32);
    let mut cpas_handle: u32 = ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).cpas_handle;
    if ((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).aon_cam_id) == ((((255 as i32)) as u32))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__csiphy_cpas_configure_for_main_or_aon\0".as_ptr()) as *const u8), (2174 as i32), ((b"Not an AON Camera\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*((((&raw mut (*(aon_sel_params)).aon_cam_sel_offset)) as *mut u32)).wrapping_offset((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).aon_cam_id) as isize))) != 0)) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__csiphy_cpas_configure_for_main_or_aon\0".as_ptr()) as *const u8), (2180 as i32), ((b"Mux register offset can not be 0. AON_Cam_ID: %u\0".as_ptr()) as *const u8), ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).aon_cam_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((get_access) as i32)) == (((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).is_configured_for_main) as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"__csiphy_cpas_configure_for_main_or_aon\0".as_ptr()) as *const u8), (2186 as i32), ((b"Already Configured/Released for %s\0".as_ptr()) as *const u8), (if (((get_access) as i32)) != 0 { ((b"Main\0".as_ptr()) as *mut u8) } else { ((b"AON\0".as_ptr()) as *mut u8) }));
 };
}
 };
        return (0 as i32);
    }
    if get_access {
        rc = cam_csiphy_cpas_ops(cpas_handle, ((1 as i32)) != 0);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__csiphy_cpas_configure_for_main_or_aon\0".as_ptr()) as *const u8), (2193 as i32), ((b"voting CPAS: %d failed\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
    }
    rc = cam_cpas_reg_read(cpas_handle, (0 as u32), (*((((&raw mut (*(aon_sel_params)).aon_cam_sel_offset)) as *mut u32)).wrapping_offset((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).aon_cam_id) as isize)), ((1 as i32)) != 0, (((&raw mut (aon_config))) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (15 as i32), (2 as i32), ((b"__csiphy_cpas_configure_for_main_or_aon\0".as_ptr()) as *const u8), (2202 as i32), ((b"CPAS AON sel register read failed\0".as_ptr()) as *const u8));
 };
    }
    if (((((get_access) as i32)) != 0) && ((!(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).is_configured_for_main)))) {
        { let __old = aon_config; let __nv = (__old & ((!((((*(aon_sel_params)).cam_sel_mask) | ((*(aon_sel_params)).mclk_sel_mask)))))); aon_config = __nv; __nv };
        { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"__csiphy_cpas_configure_for_main_or_aon\0".as_ptr()) as *const u8), (2208 as i32), ((b"Selecting MainCamera over AON Camera\0".as_ptr()) as *const u8));
 };
        ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).is_configured_for_main = ((1 as i32)) != 0;
    } else {
        if (((!(get_access))) && ((((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).is_configured_for_main) as i32)) != 0)) {
            { let __old = aon_config; let __nv = (__old | ((((*(aon_sel_params)).cam_sel_mask) | ((*(aon_sel_params)).mclk_sel_mask)))); aon_config = __nv; __nv };
            { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"__csiphy_cpas_configure_for_main_or_aon\0".as_ptr()) as *const u8), (2214 as i32), ((b"Releasing MainCamera to AON Camera\0".as_ptr()) as *const u8));
 };
            ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).is_configured_for_main = ((0 as i32)) != 0;
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"__csiphy_cpas_configure_for_main_or_aon\0".as_ptr()) as *const u8), (2218 as i32), ((b"value of aon_config = %u\0".as_ptr()) as *const u8), aon_config);
 };
}
 };
    rc = cam_cpas_reg_write(cpas_handle, (0 as u32), (*((((&raw mut (*(aon_sel_params)).aon_cam_sel_offset)) as *mut u32)).wrapping_offset((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).aon_cam_id) as isize)), ((1 as i32)) != 0, aon_config);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__csiphy_cpas_configure_for_main_or_aon\0".as_ptr()) as *const u8), (2223 as i32), ((b"CPAS AON sel register write failed\0".as_ptr()) as *const u8));
 };
    }
    if (!(get_access)) {
        rc = cam_csiphy_cpas_ops(cpas_handle, ((0 as i32)) != 0);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"__csiphy_cpas_configure_for_main_or_aon\0".as_ptr()) as *const u8), (2228 as i32), ((b"voting CPAS: %d failed\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
    }
    return rc;
}

// source line 2236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_util_update_aon_registration(mut phy_idx: u32, mut aon_cam_id: u32) -> i32 {
    if ((phy_idx) >= ((((8 as i32)) as u32))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_util_update_aon_registration\0".as_ptr()) as *const u8), (2241 as i32), ((b"Invalid PHY index: %u\0".as_ptr()) as *const u8), phy_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).base_address).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_util_update_aon_registration\0".as_ptr()) as *const u8), (2246 as i32), ((b"Invalid PHY idx: %d from Sensor user\0".as_ptr()) as *const u8), phy_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).aon_cam_id = aon_cam_id;
    return (0 as i32);
}

// source line 2255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_util_update_aon_ops(mut get_access: bool, mut phy_idx: u32) -> i32 {
    let mut aon_sel_params: *mut cam_csiphy_aon_sel_params_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csiphy_aon_sel_params_t);
    let mut rc: i32 = (0 as i32);
    if ((phy_idx) >= ((((8 as i32)) as u32))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_util_update_aon_ops\0".as_ptr()) as *const u8), (2262 as i32), ((b"Null device\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if (!(!(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).base_address).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_util_update_aon_ops\0".as_ptr()) as *const u8), (2267 as i32), ((b"phy_idx: %d is not supported\0".as_ptr()) as *const u8), phy_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).aon_sel_param).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_util_update_aon_ops\0".as_ptr()) as *const u8), (2272 as i32), ((b"AON select parameters are null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    aon_sel_params = ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).aon_sel_param;
    mutex_lock((((&raw mut (main_aon_selection))) as *mut mutex));
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_util_update_aon_ops\0".as_ptr()) as *const u8), (2281 as i32), ((b"PHY idx: %d, AON_support %s\0".as_ptr()) as *const u8), phy_idx, (if (((get_access) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }));
 };
}
 };
    rc = __csiphy_cpas_configure_for_main_or_aon(get_access, phy_idx, aon_sel_params);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_util_update_aon_ops\0".as_ptr()) as *const u8), (2286 as i32), ((b"Configuration for AON ops failed: rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    mutex_unlock((((&raw mut (main_aon_selection))) as *mut mutex));
    return rc;
}

// source line 2292
unsafe extern "C" fn __cam_csiphy_read_2phase_bist_counter_status(mut csiphy_dev: *mut csiphy_device, mut counter: *mut u32) {
    let mut i: i32 = (0 as i32);
    let mut lane_count: i32 = 0 as i32;
    let mut bist_status_arr_size: i32 = (((*((*((*(csiphy_dev)).ctrl_reg)).csiphy_bist_reg)).number_of_counters) as i32);
    let mut base_offset: u32 = (0 as u32);
    let mut phy_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = (0 as u32);
    let mut offset_betwn_lane: u32 = (0 as u32);
    let mut bist_reg: *mut bist_reg_settings_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bist_reg_settings_t);
    phy_base = ((*((((&raw mut ((*(csiphy_dev)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    bist_reg = (*((*(csiphy_dev)).ctrl_reg)).csiphy_bist_reg;
    offset_betwn_lane = (*((*((*(csiphy_dev)).ctrl_reg)).csiphy_reg)).size_offset_betn_lanes;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (bist_status_arr_size))) { break '__kf_loop_1; }
            base_offset = (((*(bist_reg)).bist_counter_2ph_base_offset).wrapping_add((((((4 as i32)).wrapping_mul(i))) as u32)));
            val = (0 as u32);
            {
                lane_count = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = lane_count; let __nv = (__old).wrapping_add(1); lane_count = __nv; __old }; }
                    if !(((lane_count) < ((4 as i32)))) { break '__kf_loop_2; }
                    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"__cam_csiphy_read_2phase_bist_counter_status\0".as_ptr()) as *const u8), (2315 as i32), ((b"value to be read from addr: 0x%x is 0x%x\0".as_ptr()) as *const u8), ((base_offset).wrapping_add(((((lane_count) as u32)).wrapping_mul(offset_betwn_lane)))), cam_io_r(((((((phy_base) as *mut u8).wrapping_offset((base_offset) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((lane_count) as u32)).wrapping_mul(offset_betwn_lane))) as isize) as *mut core::ffi::c_void)));
 };
}
 };
                    { let __old = val; let __nv = (__old | (cam_io_r(((((((phy_base) as *mut u8).wrapping_offset((base_offset) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((lane_count) as u32)).wrapping_mul(offset_betwn_lane))) as isize) as *mut core::ffi::c_void)))); val = __nv; __nv };
                }
            }
            { let __lp = (counter) as *mut u32; let __old = *__lp; let __nv = (__old | (((val) << ((((i).wrapping_mul((8 as i32)))) as u32)))); *__lp = __nv; __nv };
            { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"__cam_csiphy_read_2phase_bist_counter_status\0".as_ptr()) as *const u8), (2319 as i32), ((b"COUNTER VALUE is 0x%x\0".as_ptr()) as *const u8), (*(counter)));
 };
}
 };
        }
    }
    return;
}

// source line 2325
unsafe extern "C" fn __cam_csiphy_get_2phase_pattern_status(mut csiphy_dev: *mut csiphy_device) {
    let mut i: i32 = 0 as i32;
    let mut bist_status_arr_size: i32 = (((*((*((*(csiphy_dev)).ctrl_reg)).csiphy_bist_reg)).num_status_reg) as i32);
    let mut csiphy_common_reg: *mut csiphy_reg_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_reg_t);
    let mut csiphybase: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = (0 as u32);
    let mut counter: u32 = (0 as u32);
    let mut bist_reg: *mut bist_reg_settings_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bist_reg_settings_t);
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"__cam_csiphy_get_2phase_pattern_status\0".as_ptr()) as *const u8), (2336 as i32), ((b"ENTER\0".as_ptr()) as *const u8));
 };
}
 };
    csiphybase = ((*((((&raw mut ((*(csiphy_dev)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    bist_reg = (*((*(csiphy_dev)).ctrl_reg)).csiphy_bist_reg;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (bist_status_arr_size))) { break '__kf_loop_1; }
            csiphy_common_reg = (((((*(bist_reg)).bist_status_arr).wrapping_offset((i) as isize))) as *mut csiphy_reg_t);
            match (((*(csiphy_common_reg)).csiphy_param_type) as i128) {
                16 => '__kf_sw_2: {
                    { let __old = status; let __nv = (__old | (cam_io_r((((csiphybase) as *mut u8).wrapping_offset(((*(csiphy_common_reg)).reg_addr) as isize) as *mut core::ffi::c_void)))); status = __nv; __nv };
                    break '__kf_sw_2;
                },
                _ => {}
            }
        }
    }
    __cam_csiphy_read_2phase_bist_counter_status(csiphy_dev, (((&raw mut (counter))) as *mut u32));
    if (((((((status) as u64)) & ((1 as u64)))) != 0) && ((((status) & ((*(bist_reg)).error_status_val_2ph))) != 0)) {
        if ((counter) <= ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"__cam_csiphy_get_2phase_pattern_status\0".as_ptr()) as *const u8), (2369 as i32), ((b"PN9 Pattern rxced succesfully:: counter value: 0x%x, Status0: 0x%x\0".as_ptr()) as *const u8), counter, status);
 };
        } else {
            { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"__cam_csiphy_get_2phase_pattern_status\0".as_ptr()) as *const u8), (2373 as i32), ((b"PN9 Pattern is corrupted:: counter value: 0x%x, Status0: 0x%x\0".as_ptr()) as *const u8), counter, status);
 };
        }
    } else {
        if (((((((status) as u64)) & ((1 as u64)))) != 0) && ((!((((status) & ((*(bist_reg)).error_status_val_2ph))) != 0)))) {
            { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"__cam_csiphy_get_2phase_pattern_status\0".as_ptr()) as *const u8), (2384 as i32), ((b"PN9 Pattern rxced succesfully:: counter value: 0x%x, Status0: 0x%x\0".as_ptr()) as *const u8), counter, status);
 };
        } else {
            { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"__cam_csiphy_get_2phase_pattern_status\0".as_ptr()) as *const u8), (2388 as i32), ((b"PN9 Pattern is corrupted:: counter value: 0x%x Status0: 0x%x\0".as_ptr()) as *const u8), counter, status);
 };
        }
    }
    return;
}

// source line 2394
unsafe extern "C" fn __cam_csiphy_2ph_status_checker_ops(mut csiphy_dev: *mut csiphy_device, mut set: bool) {
    let mut i: i32 = (0 as i32);
    let mut csiphybase: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut base_offset: u32 = (0 as u32);
    let mut read_back_value: u32 = 0 as u32;
    let mut lane_offset: u32 = (0 as u32);
    let mut offset_betwn_lane: u32 = (0 as u32);
    let mut bist_reg: *mut bist_reg_settings_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bist_reg_settings_t);
    csiphybase = ((*((((&raw mut ((*(csiphy_dev)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    bist_reg = (*((*(csiphy_dev)).ctrl_reg)).csiphy_bist_reg;
    base_offset = (*(bist_reg)).set_status_update_2ph_base_offset;
    offset_betwn_lane = (*((*((*(csiphy_dev)).ctrl_reg)).csiphy_reg)).size_offset_betn_lanes;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            lane_offset = ((base_offset).wrapping_add(((((i) as u32)).wrapping_mul(offset_betwn_lane))));
            read_back_value = cam_io_r((((csiphybase) as *mut u8).wrapping_offset((lane_offset) as isize) as *mut core::ffi::c_void));
            (if (((set) as i32)) != 0 { { let __old = read_back_value; let __nv = (__old | ((((16 as u64)) as u32))); read_back_value = __nv; __nv } } else { { let __old = read_back_value; let __nv = (__old & ((((!((16 as u64)))) as u32))); read_back_value = __nv; __nv } });
            cam_io_w_mb(read_back_value, (((csiphybase) as *mut u8).wrapping_offset((lane_offset) as isize) as *mut core::ffi::c_void));
        }
    }
}

// source line 2421
unsafe extern "C" fn __cam_csiphy_read_3phase_bist_counter_status(mut csiphy_dev: *mut csiphy_device, mut counter: *mut u32) {
    let mut i: i32 = (0 as i32);
    let mut lane_count: i32 = 0 as i32;
    let mut bist_status_arr_size: i32 = (((*((*((*(csiphy_dev)).ctrl_reg)).csiphy_bist_reg)).number_of_counters) as i32);
    let mut base_offset: u32 = (0 as u32);
    let mut phy_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = (0 as u32);
    let mut offset_betwn_lane: u32 = (0 as u32);
    let mut bist_reg: *mut bist_reg_settings_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bist_reg_settings_t);
    phy_base = ((*((((&raw mut ((*(csiphy_dev)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    bist_reg = (*((*(csiphy_dev)).ctrl_reg)).csiphy_bist_reg;
    offset_betwn_lane = (*((*((*(csiphy_dev)).ctrl_reg)).csiphy_reg)).size_offset_betn_lanes;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (bist_status_arr_size))) { break '__kf_loop_1; }
            base_offset = (((*(bist_reg)).bist_counter_3ph_base_offset).wrapping_add((((((4 as i32)).wrapping_mul(i))) as u32)));
            val = (0 as u32);
            {
                lane_count = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = lane_count; let __nv = (__old).wrapping_add(1); lane_count = __nv; __old }; }
                    if !(((lane_count) < ((3 as i32)))) { break '__kf_loop_2; }
                    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"__cam_csiphy_read_3phase_bist_counter_status\0".as_ptr()) as *const u8), (2444 as i32), ((b"value to be read from addr: 0x%x is 0x%x\0".as_ptr()) as *const u8), ((base_offset).wrapping_add(((((lane_count) as u32)).wrapping_mul(offset_betwn_lane)))), cam_io_r(((((((phy_base) as *mut u8).wrapping_offset((base_offset) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((lane_count) as u32)).wrapping_mul(offset_betwn_lane))) as isize) as *mut core::ffi::c_void)));
 };
}
 };
                    { let __old = val; let __nv = (__old | (cam_io_r(((((((phy_base) as *mut u8).wrapping_offset((base_offset) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((lane_count) as u32)).wrapping_mul(offset_betwn_lane))) as isize) as *mut core::ffi::c_void)))); val = __nv; __nv };
                }
            }
            { let __lp = (counter) as *mut u32; let __old = *__lp; let __nv = (__old | (((val) << ((((i).wrapping_mul((8 as i32)))) as u32)))); *__lp = __nv; __nv };
            { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"__cam_csiphy_read_3phase_bist_counter_status\0".as_ptr()) as *const u8), (2449 as i32), ((b"COUNTER VALUE is 0x%x\0".as_ptr()) as *const u8), (*(counter)));
 };
}
 };
        }
    }
    return;
}

// source line 2455
unsafe extern "C" fn __cam_csiphy_get_3phase_pattern_status(mut csiphy_dev: *mut csiphy_device) {
    let mut i: i32 = (0 as i32);
    let mut bist_status_arr_size: i32 = (((*((*((*(csiphy_dev)).ctrl_reg)).csiphy_bist_reg)).num_status_reg) as i32);
    let mut csiphy_common_reg: *mut csiphy_reg_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_reg_t);
    let mut csiphybase: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut base_offset: u32 = (0 as u32);
    let mut lane_offset: u32 = (0 as u32);
    let mut status1: u32 = (0 as u32);
    let mut status0: u32 = (0 as u32);
    let mut counter: u32 = (0 as u32);
    let mut offset_betwn_lane: u32 = (0 as u32);
    let mut bist_reg: *mut bist_reg_settings_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bist_reg_settings_t);
    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"__cam_csiphy_get_3phase_pattern_status\0".as_ptr()) as *const u8), (2470 as i32), ((b"ENTER\0".as_ptr()) as *const u8));
 };
}
 };
    csiphybase = ((*((((&raw mut ((*(csiphy_dev)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    bist_reg = (*((*(csiphy_dev)).ctrl_reg)).csiphy_bist_reg;
    base_offset = (*(bist_reg)).bist_sensor_data_3ph_status_base_offset;
    offset_betwn_lane = (*((*((*(csiphy_dev)).ctrl_reg)).csiphy_reg)).size_offset_betn_lanes;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (bist_status_arr_size))) { break '__kf_loop_1; }
            csiphy_common_reg = (((((*(bist_reg)).bist_status_arr).wrapping_offset((i) as isize))) as *mut csiphy_reg_t);
            match (((*(csiphy_common_reg)).csiphy_param_type) as i128) {
                32 => '__kf_sw_2: {
                    { let __old = status1; let __nv = (__old | (cam_io_r((((csiphybase) as *mut u8).wrapping_offset(((*(csiphy_common_reg)).reg_addr) as isize) as *mut core::ffi::c_void)))); status1 = __nv; __nv };
                    break '__kf_sw_2;
                },
                _ => {}
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_3; }
            lane_offset = ((base_offset).wrapping_add(((((i) as u32)).wrapping_mul(offset_betwn_lane))));
            { let __old = status0; let __nv = (__old | (cam_io_r((((csiphybase) as *mut u8).wrapping_offset((lane_offset) as isize) as *mut core::ffi::c_void)))); status0 = __nv; __nv };
        }
    }
    __cam_csiphy_read_3phase_bist_counter_status(csiphy_dev, (((&raw mut (counter))) as *mut u32));
    if (((((((status1) as u64)) & ((1 as u64)))) != 0) && ((((status1) & ((*(bist_reg)).error_status_val_3ph))) != 0)) {
        if ((counter) <= ((((2 as i32)) as u32))) {
            { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"__cam_csiphy_get_3phase_pattern_status\0".as_ptr()) as *const u8), (2513 as i32), ((b"PN9 Pattern rxced succesfully after sensor streamoff:: counter value: 0x%x Status1: 0x%x Status0: 0x%x\0".as_ptr()) as *const u8), counter, status1, status0);
 };
        } else {
            { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"__cam_csiphy_get_3phase_pattern_status\0".as_ptr()) as *const u8), (2517 as i32), ((b"PN9 Pattern is corrupted:: counter value: 0x%x Status1: 0x%x Status0: 0x%x\0".as_ptr()) as *const u8), counter, status1, status0);
 };
        }
    } else {
        if (((((((status1) as u64)) & ((1 as u64)))) != 0) && ((!((((status1) & ((*(bist_reg)).error_status_val_3ph))) != 0)))) {
            { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"__cam_csiphy_get_3phase_pattern_status\0".as_ptr()) as *const u8), (2528 as i32), ((b"PN9 Pattern rxced succesfully before sensor streamoff:: counter value: 0x%x Status1: 0x%x Status0: 0x%x\0".as_ptr()) as *const u8), counter, status1, status0);
 };
        } else {
            { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"__cam_csiphy_get_3phase_pattern_status\0".as_ptr()) as *const u8), (2532 as i32), ((b"PN9 Pattern is corrupted:: counter value: 0x%x Status1: 0x%x Status0: 0x%x\0".as_ptr()) as *const u8), counter, status1, status0);
 };
        }
    }
    return;
}

// source line 2538
unsafe extern "C" fn __cam_csiphy_3ph_status_checker_ops(mut csiphy_dev: *mut csiphy_device, mut set: bool) {
    let mut i: i32 = (0 as i32);
    let mut csiphybase: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut base_offset: u32 = (0 as u32);
    let mut read_back_value: u32 = 0 as u32;
    let mut lane_offset: u32 = (0 as u32);
    let mut offset_betwn_lane: u32 = (0 as u32);
    csiphybase = ((*((((&raw mut ((*(csiphy_dev)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    base_offset = (*((*((*(csiphy_dev)).ctrl_reg)).csiphy_bist_reg)).set_status_update_3ph_base_offset;
    offset_betwn_lane = (*((*((*(csiphy_dev)).ctrl_reg)).csiphy_reg)).size_offset_betn_lanes;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            lane_offset = ((base_offset).wrapping_add(((((i) as u32)).wrapping_mul(offset_betwn_lane))));
            read_back_value = cam_io_r((((csiphybase) as *mut u8).wrapping_offset((lane_offset) as isize) as *mut core::ffi::c_void));
            (if (((set) as i32)) != 0 { { let __old = read_back_value; let __nv = (__old | ((((16 as u64)) as u32))); read_back_value = __nv; __nv } } else { { let __old = read_back_value; let __nv = (__old & ((((!((16 as u64)))) as u32))); read_back_value = __nv; __nv } });
            cam_io_w_mb(read_back_value, (((csiphybase) as *mut u8).wrapping_offset((lane_offset) as isize) as *mut core::ffi::c_void));
        }
    }
}

// source line 2563
unsafe extern "C" fn __cam_csiphy_get_preamble_status(mut csiphy_dev: *mut csiphy_device, mut offset: i32) {
    let mut is_3phase: bool = ((0 as i32)) != 0;
    is_3phase = (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset) as isize))).csiphy_3phase) != 0;
    if is_3phase {
        __cam_csiphy_3ph_status_checker_ops(csiphy_dev, ((1 as i32)) != 0);
        __cam_csiphy_get_3phase_pattern_status(csiphy_dev);
        __cam_csiphy_3ph_status_checker_ops(csiphy_dev, ((0 as i32)) != 0);
    } else {
        __cam_csiphy_2ph_status_checker_ops(csiphy_dev, ((1 as i32)) != 0);
        __cam_csiphy_get_2phase_pattern_status(csiphy_dev);
        __cam_csiphy_2ph_status_checker_ops(csiphy_dev, ((0 as i32)) != 0);
    }
    return;
}

// source line 2582
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_core_cfg(mut phy_dev: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut cmd: *mut cam_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
    let mut csiphy_dev: *mut csiphy_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_device);
    let mut status_reg_ptr: *mut cam_cphy_dphy_status_reg_params_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cphy_dphy_status_reg_params_t);
    let mut csiphy_reg: *mut csiphy_reg_parms_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut csiphy_reg_parms_t);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut cphy_trio_status: u32 = 0 as u32;
    let mut refgen_status: u32 = 0 as u32;
    let mut csiphybase: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut csiphy_acq_dev: cam_sensor_acquire_dev = core::mem::zeroed::<cam_sensor_acquire_dev>();
    let mut csiphy_acq_params: cam_csiphy_acquire_dev_info = core::mem::zeroed::<cam_csiphy_acquire_dev_info>();
    let mut index: i32 = 0 as i32;
    let mut bridge_params: cam_create_dev_hdl = core::mem::zeroed::<cam_create_dev_hdl>();
    let mut csiphy_cap: cam_csiphy_query_cap = core::mem::zeroed::<cam_csiphy_query_cap>();
    let mut offset: i32 = 0 as i32;
    let mut rc__1: i32 = 0 as i32;
    let mut config: cam_start_stop_dev_cmd = core::mem::zeroed::<cam_start_stop_dev_cmd>();
    let mut param: *mut cam_csiphy_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csiphy_param);
    let mut settle_cnt: u16 = 0 as u16;
    let mut offset__2: i32 = 0 as i32;
    let mut release: cam_release_dev_cmd = core::mem::zeroed::<cam_release_dev_cmd>();
    let mut config__3: cam_config_dev_cmd = core::mem::zeroed::<cam_config_dev_cmd>();
    let mut param__4: *mut cam_csiphy_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csiphy_param);
    let mut config__5: cam_start_stop_dev_cmd = core::mem::zeroed::<cam_start_stop_dev_cmd>();
    let mut offset__6: i32 = 0 as i32;
    let mut clk_vote_level_high: i32 = 0 as i32;
    let mut clk_vote_level_low: i32 = 0 as i32;
    let mut data_rate_variant_idx: u8 = 0 as u8;
    let mut settle_cnt__7: u16 = 0 as u16;
    let mut submit_cmd: cam_config_dev_cmd = core::mem::zeroed::<cam_config_dev_cmd>();
    let mut blob_data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_release_mutex: {
        '__lbl_cpas_stop: {
            '__lbl_hw_cnt_decrement: {
                cmd = ((arg) as *mut cam_control);
                csiphy_dev = ((phy_dev) as *mut csiphy_device);
                refgen_status = (0 as u32);
                rc = (0 as i32);
                if (((!(!(csiphy_dev).is_null()))) || ((!(!(cmd).is_null())))) {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2597 as i32), ((b"Invalid input args\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (((*(cmd)).handle_type) != ((((1 as i32)) as u32))) {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2603 as i32), ((b"Invalid handle type: %d\0".as_ptr()) as *const u8), (*(cmd)).handle_type);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                soc_info = (((&raw mut (*(csiphy_dev)).soc_info)) as *mut cam_hw_soc_info);
                if (!(!(soc_info).is_null())) {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2609 as i32), ((b"Null Soc_info\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (!(!(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).base_address).is_null())) {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2615 as i32), ((b"CSIPHY hw is not avaialble at index: %d\0".as_ptr()) as *const u8), (*(soc_info)).index);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                csiphybase = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
                csiphy_reg = (*((*(csiphy_dev)).ctrl_reg)).csiphy_reg;
                status_reg_ptr = (*(csiphy_reg)).status_reg_params;
                if (!(!(status_reg_ptr).is_null())) {
                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2625 as i32), ((b"CSIPHY %d status reg is NULL: %s\0".as_ptr()) as *const u8), (*(soc_info)).index, (if !(status_reg_ptr).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2629 as i32), ((b"Opcode received: %d\0".as_ptr()) as *const u8), (*(cmd)).op_code);
 };
}
 };
                mutex_lock((((&raw mut (*(csiphy_dev)).mutex)) as *mut mutex));
                match (((*(cmd)).op_code) as i128) {
                    258 => '__kf_sw_1: {
                        {
                            { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2640 as i32), ((b"ACQUIRE_CNT: %d COMBO_MODE: %d\0".as_ptr()) as *const u8), (*(csiphy_dev)).acquire_count, (((*(csiphy_dev)).combo_mode) as i32));
 };
}
 };
                            if (((((((*(csiphy_dev)).csiphy_state) == ((((2 as i32)) as u32)))) && ((((((*(csiphy_dev)).combo_mode) as i32)) == ((0 as i32)))))) && ((((*(csiphy_dev)).acquire_count) > ((0 as u32))))) {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2646 as i32), ((b"NonComboMode does not support multiple acquire: Acquire_count: %d\0".as_ptr()) as *const u8), (*(csiphy_dev)).acquire_count);
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_release_mutex;
                            }
                            if ((((*(csiphy_dev)).acquire_count) != 0) && ((((*(csiphy_dev)).acquire_count) >= ((((*(csiphy_dev)).session_max_device_support) as u32))))) {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2656 as i32), ((b"Max acquires are allowed in combo mode: %d\0".as_ptr()) as *const u8), (((*(csiphy_dev)).session_max_device_support) as i32));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_release_mutex;
                            }
                            rc = ((copy_from_user((((((&raw mut (csiphy_acq_dev))) as *mut cam_sensor_acquire_dev)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) as i32);
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2665 as i32), ((b"Failed copying from User\0".as_ptr()) as *const u8));
 };
                                break '__lbl_release_mutex;
                            }
                            core::ptr::write_unaligned(((&raw mut (csiphy_acq_params).combo_mode)) as *mut u32, (0 as u32));
                            if (copy_from_user((((((&raw mut (csiphy_acq_params))) as *mut cam_csiphy_acquire_dev_info)) as *mut core::ffi::c_void), (({ (1 as i32);
((core::ptr::read_unaligned(((&raw mut (csiphy_acq_dev).info_handle)) as *const u64)) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (8u64))) != 0 {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2675 as i32), ((b"Failed copying from User\0".as_ptr()) as *const u8));
 };
                                break '__lbl_release_mutex;
                            }
                            if (((core::ptr::read_unaligned(((&raw mut (csiphy_acq_params).combo_mode)) as *const u32)) != 0) && ((((core::ptr::read_unaligned(((&raw mut (csiphy_acq_params).cphy_dphy_combo_mode)) as *const u16)) as i32)) != 0)) {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2682 as i32), ((b"Cannot support both Combo_mode and cphy_dphy_combo_mode\0".as_ptr()) as *const u8));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_release_mutex;
                            }
                            if ((core::ptr::read_unaligned(((&raw mut (csiphy_acq_params).combo_mode)) as *const u32)) == ((((1 as i32)) as u32))) {
                                { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2688 as i32), ((b"combo mode stream detected\0".as_ptr()) as *const u8));
 };
}
 };
                                (*(csiphy_dev)).combo_mode = (((1 as i32)) as u8);
                                if (core::ptr::read_unaligned(((&raw mut (csiphy_acq_params).csiphy_3phase)) as *const u8)) != 0 {
                                    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2691 as i32), ((b"3Phase ComboMode\0".as_ptr()) as *const u8));
 };
}
 };
                                    (*(csiphy_dev)).session_max_device_support = (((3 as i32)) as u8);
                                } else {
                                    (*(csiphy_dev)).session_max_device_support = (((2 as i32)) as u8);
                                    { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2697 as i32), ((b"2Phase ComboMode\0".as_ptr()) as *const u8));
 };
}
 };
                                }
                            }
                            if ((((core::ptr::read_unaligned(((&raw mut (csiphy_acq_params).cphy_dphy_combo_mode)) as *const u16)) as i32)) == ((1 as i32))) {
                                { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2702 as i32), ((b"cphy_dphy_combo_mode stream detected\0".as_ptr()) as *const u8));
 };
}
 };
                                (*(csiphy_dev)).cphy_dphy_combo_mode = (((1 as i32)) as u8);
                                (*(csiphy_dev)).session_max_device_support = (((2 as i32)) as u8);
                            }
                            if (((!((core::ptr::read_unaligned(((&raw mut (csiphy_acq_params).combo_mode)) as *const u32)) != 0))) && ((!((core::ptr::read_unaligned(((&raw mut (csiphy_acq_params).cphy_dphy_combo_mode)) as *const u16)) != 0)))) {
                                { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2710 as i32), ((b"Non Combo Mode stream\0".as_ptr()) as *const u8));
 };
}
 };
                                (*(csiphy_dev)).session_max_device_support = (((1 as i32)) as u8);
                            }
                            (bridge_params).ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                            (bridge_params).session_hdl = ((core::ptr::read_unaligned(((&raw mut (csiphy_acq_dev).session_handle)) as *const u32)) as i32);
                            (bridge_params).v4l2_sub_dev_flag = (0 as i32);
                            (bridge_params).media_entity_flag = (0 as i32);
                            (bridge_params).r#priv = ((csiphy_dev) as *mut core::ffi::c_void);
                            (bridge_params).dev_id = (((15 as i32)) as u64);
                            index = (((*(csiphy_dev)).acquire_count) as i32);
                            core::ptr::write_unaligned(((&raw mut (csiphy_acq_dev).device_handle)) as *mut u32, ((cam_create_device_hdl((((&raw mut (bridge_params))) as *mut cam_create_dev_hdl))) as u32));
                            if ((core::ptr::read_unaligned(((&raw mut (csiphy_acq_dev).device_handle)) as *const u32)) <= ((0 as u32))) {
                                rc = ((14 as i32)).wrapping_neg();
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2725 as i32), ((b"Can not create device handle\0".as_ptr()) as *const u8));
 };
                                break '__lbl_release_mutex;
                            }
                            (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).hdl_data).device_hdl = ((core::ptr::read_unaligned(((&raw mut (csiphy_acq_dev).device_handle)) as *const u32)) as i32);
                            (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).hdl_data).session_hdl = ((core::ptr::read_unaligned(((&raw mut (csiphy_acq_dev).session_handle)) as *const u32)) as i32);
                            ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).csiphy_3phase = ((core::ptr::read_unaligned(((&raw mut (csiphy_acq_params).csiphy_3phase)) as *const u8)) as i32);
                            ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).conn_csid_idx = ((1 as i32)).wrapping_neg();
                            ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).use_hw_client_voting = ((0 as i32)) != 0;
                            ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).is_drv_config_en = ((0 as i32)) != 0;
                            { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2741 as i32), ((b"Add dev_handle:0x%x at index: %d \0".as_ptr()) as *const u8), (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((index) as isize))).hdl_data).device_hdl, index);
 };
}
 };
                            if (copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (csiphy_acq_dev))) as *mut cam_sensor_acquire_dev)) as *const core::ffi::c_void), (24u64))) != 0 {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2745 as i32), ((b"Failed copying from User\0".as_ptr()) as *const u8));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_release_mutex;
                            }
                            if (!(((*(csiphy_dev)).acquire_count) != 0)) {
                                ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).is_3phase = core::ptr::read_unaligned(((&raw mut (csiphy_acq_params).csiphy_3phase)) as *const u8);
                                { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2755 as i32), ((b"g_csiphy data is updated for index: %d is_3phase: %u\0".as_ptr()) as *const u8), (*(soc_info)).index, ((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).is_3phase) as i32));
 };
}
 };
                                memset((((((&raw mut (*(csiphy_dev)).qmargin_data)) as *mut csiphy_qmargin_sweep_data)) as *mut core::ffi::c_void), (0 as i32), (120u64));
                            }
                            if ((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).aon_cam_id) != ((((255 as i32)) as u32))) {
                                rc = cam_csiphy_util_update_aon_ops(((1 as i32)) != 0, (*(soc_info)).index);
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2765 as i32), ((b"Error in setting up AON operation for phy_idx: %d, rc: %d\0".as_ptr()) as *const u8), (*(soc_info)).index, rc);
 };
                                    break '__lbl_release_mutex;
                                }
                            }
                            { let __lp = ((&raw mut (*(csiphy_dev)).acquire_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            if (((*(csiphy_dev)).csiphy_state) == ((0 as u32))) {
                                (*(csiphy_dev)).csiphy_state = (((1 as i32)) as u32);
                            }
                            { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2781 as i32), ((b"CAM_ACQUIRE_DEV: %u Type: %s acquire_count: %d combo: %u cphy+dphy combo: %u\0".as_ptr()) as *const u8), (*(soc_info)).index, (if (((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).is_3phase) as i32)) != 0 { ((b"CPHY\0".as_ptr()) as *mut u8) } else { ((b"DPHY\0".as_ptr()) as *mut u8) }), (*(csiphy_dev)).acquire_count, (((*(csiphy_dev)).combo_mode) as i32), (((*(csiphy_dev)).cphy_dphy_combo_mode) as i32));
 };
                        }
                        break '__kf_sw_1;
                    },
                    257 => '__kf_sw_1: {
                        {
                            csiphy_cap = { let mut __init: cam_csiphy_query_cap = core::mem::zeroed();
__init.slot_info = (0 as u32);
__init };
                            cam_csiphy_query_cap(csiphy_dev, (((&raw mut (csiphy_cap))) as *mut cam_csiphy_query_cap));
                            if (copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (csiphy_cap))) as *mut cam_csiphy_query_cap)) as *const core::ffi::c_void), (16u64))) != 0 {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2790 as i32), ((b"Failed copying from User\0".as_ptr()) as *const u8));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_release_mutex;
                            }
                        }
                        break '__kf_sw_1;
                    },
                    260 => '__kf_sw_1: {
                        {
                            rc__1 = (0 as i32);
                            settle_cnt = (0 as u16);
                            rc__1 = ((copy_from_user((((((&raw mut (config))) as *mut cam_start_stop_dev_cmd)) as *mut core::ffi::c_void), (((((*(cmd)).handle) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (8u64))) as i32);
                            if ((rc__1) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2805 as i32), ((b"Failed copying from User\0".as_ptr()) as *const u8));
 };
                                break '__lbl_release_mutex;
                            }
                            if (((*(csiphy_dev)).csiphy_state) != ((((2 as i32)) as u32))) {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2811 as i32), ((b"Csiphy:%d Not in right state to stop : %d\0".as_ptr()) as *const u8), (*(soc_info)).index, (*(csiphy_dev)).csiphy_state);
 };
                                break '__lbl_release_mutex;
                            }
                            offset = cam_csiphy_get_instance_offset(csiphy_dev, (config).dev_handle);
                            if ((((offset) < ((0 as i32)))) || (((offset) >= ((((*(csiphy_dev)).session_max_device_support) as i32))))) {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2819 as i32), ((b"Index is invalid: %d\0".as_ptr()) as *const u8), offset);
 };
                                break '__lbl_release_mutex;
                            }
                            param = (((((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset) as isize))) as *mut cam_csiphy_param);
                            cam_csiphy_get_settle_count(csiphy_dev, offset, (((&raw mut (settle_cnt))) as *mut u16));
                            if (strlen((((((&raw mut (csiphy_qmargin))) as *mut u8)) as *const u8))) != 0 {
                                cam_csiphy_common_status_reg_dump(csiphy_dev, ((0 as i32)) != 0);
                            }
                            if ({ let __lp = ((&raw mut (*(csiphy_dev)).start_dev_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) != 0 {
                                if ((*(param)).secure_mode) != 0 {
                                    cam_csiphy_program_secure_mode(csiphy_dev, ((0 as i32)) != 0, offset, ((0 as i32)) != 0);
                                }
                                (*(param)).secure_mode = (0 as u8);
                                (*(param)).csiphy_cpas_cp_reg_mask = (0 as u64);
                                cam_csiphy_update_lane_selection(csiphy_dev, offset, ((0 as i32)) != 0);
                                if ((((((*(soc_info)).is_clk_drv_en) as i32)) != 0) && (((((*(param)).use_hw_client_voting) as i32)) != 0)) {
                                    rc__1 = cam_soc_util_set_src_clk_rate(soc_info, (*(param)).conn_csid_idx, (0 as u64), (0 as u64));
                                    if (rc__1) != 0 {
                                        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2846 as i32), ((b"[%d] Failed in setting clk rate for %d\0".as_ptr()) as *const u8), (*(soc_info)).index, (*(param)).conn_csid_idx);
 };
                                    } else {
                                        rc__1 = cam_soc_util_cesta_channel_switch((((*(param)).conn_csid_idx) as u32), ((b"csiphy_stop_dev\0".as_ptr()) as *const u8));
                                        if (rc__1) != 0 {
                                            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2853 as i32), ((b"Failed to apply power states for cesta client:%d rc:%d\0".as_ptr()) as *const u8), (*(param)).conn_csid_idx, rc__1);
 };
                                        }
                                    }
                                }
                                { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2863 as i32), ((b"CAM_STOP_PHYDEV: %d, CSID:%d, Type: %s, dev_cnt: %u, slot: %d, Datarate: %llu, Settlecount: %u\0".as_ptr()) as *const u8), (*(soc_info)).index, (*(param)).conn_csid_idx, (if (((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).is_3phase) as i32)) != 0 { ((b"CPHY\0".as_ptr()) as *mut u8) } else { ((b"DPHY\0".as_ptr()) as *mut u8) }), (*(csiphy_dev)).start_dev_count, offset, (*(param)).data_rate, ((settle_cnt) as i32));
 };
                                break '__lbl_release_mutex;
                            }
                            if ((*(param)).secure_mode) != 0 {
                                cam_csiphy_program_secure_mode(csiphy_dev, ((0 as i32)) != 0, offset, ((0 as i32)) != 0);
                            }
                            (*(param)).secure_mode = (0 as u8);
                            (*(param)).csiphy_cpas_cp_reg_mask = (0 as u64);
                            if (*(csiphy_dev)).prgm_cmn_reg_across_csiphy {
                                mutex_lock((((&raw mut (active_csiphy_cnt_mutex))) as *mut mutex));
                                { let __old = active_csiphy_hw_cnt; let __nv = (__old).wrapping_sub(1); active_csiphy_hw_cnt = __nv; __old };
                                mutex_unlock((((&raw mut (active_csiphy_cnt_mutex))) as *mut mutex));
                                cam_csiphy_program_common_registers(csiphy_dev, ((1 as i32)) != 0, (0 as u32));
                            } else {
                                cam_csiphy_program_common_registers(csiphy_dev, ((1 as i32)) != 0, (((1 as i32)) as u32));
                            }
                            if ((*(csiphy_dev)).preamble_enable) != 0 {
                                __cam_csiphy_get_preamble_status(csiphy_dev, offset);
                            }
                            cam_csiphy_update_lane_selection(csiphy_dev, offset, ((0 as i32)) != 0);
                            rc__1 = cam_csiphy_disable_hw(csiphy_dev, offset);
                            if ((rc__1) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2894 as i32), ((b"Failed in csiphy release\0".as_ptr()) as *const u8));
 };
                            }
                            if (!(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).is_configured_for_main)) {
                                if (cam_csiphy_cpas_ops((*(csiphy_dev)).cpas_handle, ((0 as i32)) != 0)) != 0 {
                                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2898 as i32), ((b"Failed in de-voting CPAS\0".as_ptr()) as *const u8));
 };
                                    rc__1 = ((14 as i32)).wrapping_neg();
                                }
                            }
                            (*(csiphy_dev)).csiphy_state = (((1 as i32)) as u32);
                            { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2909 as i32), ((b"CAM_STOP_PHYDEV: %u, CSID:%d, Type: %s, slot: %d, Datarate: %llu, Settlecount: %u\0".as_ptr()) as *const u8), (*(soc_info)).index, (*(param)).conn_csid_idx, (if (((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).is_3phase) as i32)) != 0 { ((b"CPHY\0".as_ptr()) as *mut u8) } else { ((b"DPHY\0".as_ptr()) as *mut u8) }), offset, (*(param)).data_rate, ((settle_cnt) as i32));
 };
                        }
                        break '__kf_sw_1;
                    },
                    262 => '__kf_sw_1: {
                        {
                            if (!(((*(csiphy_dev)).acquire_count) != 0)) {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2917 as i32), ((b"No valid devices to release\0".as_ptr()) as *const u8));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_release_mutex;
                            }
                            if (copy_from_user((((((&raw mut (release))) as *mut cam_release_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (8u64))) != 0 {
                                rc = ((14 as i32)).wrapping_neg();
                                break '__lbl_release_mutex;
                            }
                            offset__2 = cam_csiphy_get_instance_offset(csiphy_dev, (release).dev_handle);
                            if ((((offset__2) < ((0 as i32)))) || (((offset__2) >= ((((*(csiphy_dev)).session_max_device_support) as i32))))) {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2933 as i32), ((b"index is invalid: %d\0".as_ptr()) as *const u8), offset__2);
 };
                                break '__lbl_release_mutex;
                            }
                            if (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__2) as isize))).secure_mode) != 0 {
                                cam_csiphy_program_secure_mode(csiphy_dev, ((0 as i32)) != 0, offset__2, ((0 as i32)) != 0);
                            }
                            ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__2) as isize))).secure_mode = (0 as u8);
                            (*((((&raw mut (*(csiphy_dev)).csiphy_cpas_cp_reg_mask)) as *mut u64)).wrapping_offset((offset__2) as isize)) = (0 as u64);
                            (*(csiphy_dev)).preamble_enable = (0 as u16);
                            rc = cam_destroy_device_hdl((release).dev_handle);
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2950 as i32), ((b"destroying the device hdl\0".as_ptr()) as *const u8));
 };
                            }
                            (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__2) as isize))).hdl_data).device_hdl = ((1 as i32)).wrapping_neg();
                            (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__2) as isize))).hdl_data).session_hdl = ((1 as i32)).wrapping_neg();
                            cam_csiphy_reset_phyconfig_param(csiphy_dev, offset__2);
                            if ((*(csiphy_dev)).acquire_count) != 0 {
                                { let __lp = ((&raw mut (*(csiphy_dev)).acquire_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                                { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2959 as i32), ((b"Acquire_cnt: %d\0".as_ptr()) as *const u8), (*(csiphy_dev)).acquire_count);
 };
}
 };
                            }
                            if (((*(csiphy_dev)).acquire_count) == ((0 as u32))) {
                                { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2963 as i32), ((b"All PHY devices released\0".as_ptr()) as *const u8));
 };
}
 };
                                if ((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).aon_cam_id) != ((((255 as i32)) as u32))) {
                                    rc = cam_csiphy_util_update_aon_ops(((0 as i32)) != 0, (*(soc_info)).index);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (15 as i32), (2 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2969 as i32), ((b"Error in releasing AON operation for phy_idx: %d, rc: %d\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, rc);
 };
                                        rc = (0 as i32);
                                    }
                                }
                                (*(csiphy_dev)).combo_mode = (0 as u8);
                                (*(csiphy_dev)).csiphy_state = (0 as u32);
                            }
                            if ((*(csiphy_dev)).cdr_params).cdr_sweep_enabled {
                                memset((((((&raw mut (*(csiphy_dev)).cdr_params)) as *mut cam_csiphy_dev_cdr_sweep_params)) as *mut core::ffi::c_void), (0 as i32), (12u64));
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2983 as i32), ((b"CAM_RELEASE_PHYDEV: %u Type: %s\0".as_ptr()) as *const u8), (*(soc_info)).index, (if (((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).is_3phase) as i32)) != 0 { ((b"CPHY\0".as_ptr()) as *mut u8) } else { ((b"DPHY\0".as_ptr()) as *mut u8) }));
 };
}
 };
                            if (((*(csiphy_dev)).acquire_count) < ((*(csiphy_dev)).start_dev_count)) {
                                rc = ((22 as i32)).wrapping_neg();
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2990 as i32), ((b"PHYDEV %u streamon count:%u bigger than acquire count:%u, missing stream offs\0".as_ptr()) as *const u8), (*(soc_info)).index, (*(csiphy_dev)).start_dev_count, (*(csiphy_dev)).acquire_count);
 };
                            }
                            break '__kf_sw_1;
                        }
                    },
                    261 => '__kf_sw_1: {
                        {
                            { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (2998 as i32), ((b"CONFIG_DEV Called\0".as_ptr()) as *const u8));
 };
}
 };
                            if (copy_from_user((((((&raw mut (config__3))) as *mut cam_config_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) != 0 {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3001 as i32), ((b"Couldn't copy the Entire Config From User\0".as_ptr()) as *const u8));
 };
                                rc = ((14 as i32)).wrapping_neg();
                            } else {
                                rc = cam_cmd_buf_parser(csiphy_dev, (((&raw mut (config__3))) as *mut cam_config_dev_cmd));
                                if ((rc) < ((0 as i32))) {
                                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3006 as i32), ((b"Fail in cmd buf parser\0".as_ptr()) as *const u8));
 };
                                    break '__lbl_release_mutex;
                                }
                            }
                            break '__kf_sw_1;
                        }
                    },
                    259 => '__kf_sw_1: {
                        {
                            clk_vote_level_high = ((1 as i32)).wrapping_neg();
                            clk_vote_level_low = ((1 as i32)).wrapping_neg();
                            data_rate_variant_idx = (0 as u8);
                            settle_cnt__7 = (0 as u16);
                            { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3021 as i32), ((b"START_DEV Called\0".as_ptr()) as *const u8));
 };
}
 };
                            rc = ((copy_from_user((((((&raw mut (config__5))) as *mut cam_start_stop_dev_cmd)) as *mut core::ffi::c_void), (((((*(cmd)).handle) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (8u64))) as i32);
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3025 as i32), ((b"Failed copying from User\0".as_ptr()) as *const u8));
 };
                                break '__lbl_release_mutex;
                            }
                            if (((((*(csiphy_dev)).csiphy_state) == ((((2 as i32)) as u32)))) && ((((*(csiphy_dev)).start_dev_count) > ((((*(csiphy_dev)).session_max_device_support) as u32))))) {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3035 as i32), ((b"Invalid start count: %d, Max supported devices: %u\0".as_ptr()) as *const u8), (*(csiphy_dev)).start_dev_count, (((*(csiphy_dev)).session_max_device_support) as i32));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_release_mutex;
                            }
                            offset__6 = cam_csiphy_get_instance_offset(csiphy_dev, (config__5).dev_handle);
                            if ((((offset__6) < ((0 as i32)))) || (((offset__6) >= ((((*(csiphy_dev)).session_max_device_support) as i32))))) {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3044 as i32), ((b"index is invalid: %d\0".as_ptr()) as *const u8), offset__6);
 };
                                break '__lbl_release_mutex;
                            }
                            param__4 = (((((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__6) as isize))) as *mut cam_csiphy_param);
                            rc = cam_cpas_query_drv_enable((core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), (((&raw mut (*(soc_info)).is_clk_drv_en)) as *mut bool));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3052 as i32), ((b"Failed to query DRV enable rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_release_mutex;
                            }
                            cam_csiphy_get_settle_count(csiphy_dev, offset__6, (((&raw mut (settle_cnt__7))) as *mut u16));
                            if ((*(csiphy_dev)).start_dev_count) != 0 {
                                clk_vote_level_high = (((((*((*(csiphy_dev)).ctrl_reg)).getclockvoting).unwrap_unchecked())(csiphy_dev, offset__6)) as i32);
                                clk_vote_level_low = clk_vote_level_high;
                                { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3067 as i32), ((b"CSIPHY[%d] is_clk_drv_en[%d] conn_csid_idx[%d] use_hw_client_voting[%d] is_drv_config_en[%d]\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, (((*(soc_info)).is_clk_drv_en) as i32), (*(param__4)).conn_csid_idx, (((*(param__4)).use_hw_client_voting) as i32), (((*(param__4)).is_drv_config_en) as i32));
 };
}
 };
                                if ((((((*(soc_info)).is_clk_drv_en) as i32)) != 0) && (((((*(param__4)).use_hw_client_voting) as i32)) != 0)) {
                                    if (*(param__4)).is_drv_config_en {
                                        clk_vote_level_low = (((*(soc_info)).lowest_clk_level) as i32);
                                    }
                                    rc = cam_soc_util_set_clk_rate_level((((&raw mut (*(csiphy_dev)).soc_info)) as *mut cam_hw_soc_info), (*(param__4)).conn_csid_idx, ((clk_vote_level_high) as u32), ((clk_vote_level_low) as u32), ((0 as i32)) != 0);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3082 as i32), ((b"Failed to set the req clk_rate level[high low]: [%s %s] cesta_client_idx: %d rc: %d\0".as_ptr()) as *const u8), cam_soc_util_get_string_from_level(((clk_vote_level_high) as u32)), cam_soc_util_get_string_from_level(((clk_vote_level_low) as u32)), (*(param__4)).conn_csid_idx, rc);
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__lbl_release_mutex;
                                    }
                                    rc = cam_soc_util_cesta_channel_switch((((*(param__4)).conn_csid_idx) as u32), ((b"csiphy_combo\0".as_ptr()) as *const u8));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3092 as i32), ((b"Failed to apply power states for crm client:%d rc:%d\0".as_ptr()) as *const u8), (*(param__4)).conn_csid_idx, rc);
 };
                                        rc = (0 as i32);
                                    }
                                } else {
                                    rc = cam_soc_util_set_clk_rate_level((((&raw mut (*(csiphy_dev)).soc_info)) as *mut cam_hw_soc_info), ((1 as i32)).wrapping_neg(), ((clk_vote_level_high) as u32), (0 as u32), ((0 as i32)) != 0);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (15 as i32), (2 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3102 as i32), ((b"Failed to set the req clk_rate level: %s\0".as_ptr()) as *const u8), cam_soc_util_get_string_from_level(((clk_vote_level_high) as u32)));
 };
                                        rc = ((22 as i32)).wrapping_neg();
                                        break '__lbl_release_mutex;
                                    }
                                }
                                if ((((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__6) as isize))).secure_mode) as i32)) == ((1 as i32))) {
                                    if (!(cam_cpas_is_feature_supported((((1 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))) {
                                        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3114 as i32), ((b"sec_cam: camera fuse bit not set\0".as_ptr()) as *const u8));
 };
                                        break '__lbl_release_mutex;
                                    }
                                    rc = cam_csiphy_program_secure_mode(csiphy_dev, ((1 as i32)) != 0, offset__6, ((0 as i32)) != 0);
                                    if (rc) != 0 {
                                        ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__6) as isize))).secure_mode = (0 as u8);
                                        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3126 as i32), ((b"sec_cam: notify failed: rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                        break '__lbl_release_mutex;
                                    }
                                }
                                if (((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__6) as isize))).csiphy_3phase) != 0 {
                                    rc = cam_csiphy_cphy_data_rate_config(csiphy_dev, offset__6, data_rate_variant_idx);
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3137 as i32), ((b"Data rate specific configuration failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                        break '__lbl_release_mutex;
                                    }
                                }
                                rc = cam_csiphy_update_lane_selection(csiphy_dev, offset__6, ((1 as i32)) != 0);
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3144 as i32), ((b"Update enable lane failed, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                    break '__lbl_release_mutex;
                                }
                                if (*(csiphy_dev)).en_full_phy_reg_dump {
                                    cam_csiphy_reg_dump((((&raw mut (*(csiphy_dev)).soc_info)) as *mut cam_hw_soc_info));
                                }
                                { let __lp = ((&raw mut (*(csiphy_dev)).start_dev_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3165 as i32), ((b"CAM_START_PHYDEV: %d, CSID:%d, Type: %s, dev_cnt: %u, slot: %d, combo: %u, cphy+dphy: %u, skew_en: %d, sec_mode: %d, Datarate: %llu, Settlecount: %u\0".as_ptr()) as *const u8), (*(soc_info)).index, ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__6) as isize))).conn_csid_idx, (if (((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).is_3phase) as i32)) != 0 { ((b"CPHY\0".as_ptr()) as *mut u8) } else { ((b"DPHY\0".as_ptr()) as *mut u8) }), (*(csiphy_dev)).start_dev_count, offset__6, (((*(csiphy_dev)).combo_mode) as i32), (((*(csiphy_dev)).cphy_dphy_combo_mode) as i32), ((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__6) as isize))).mipi_flags) as i32), ((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__6) as isize))).secure_mode) as i32), ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__6) as isize))).data_rate, ((settle_cnt__7) as i32));
 };
                                break '__lbl_release_mutex;
                            }
                            if (!(((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).is_configured_for_main)) {
                                if (cam_csiphy_cpas_ops((*(csiphy_dev)).cpas_handle, ((1 as i32)) != 0)) != 0 {
                                    rc = ((14 as i32)).wrapping_neg();
                                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3173 as i32), ((b"voting CPAS: %d\0".as_ptr()) as *const u8), rc);
 };
                                    break '__lbl_release_mutex;
                                }
                            }
                            if ((((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__6) as isize))).secure_mode) as i32)) == ((1 as i32))) {
                                if (!(cam_cpas_is_feature_supported((((1 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))) {
                                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3183 as i32), ((b"sec_cam: camera fuse bit not set\0".as_ptr()) as *const u8));
 };
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_cpas_stop;
                                }
                                rc = cam_csiphy_program_secure_mode(csiphy_dev, ((1 as i32)) != 0, offset__6, ((0 as i32)) != 0);
                                if (rc) != 0 {
                                    ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__6) as isize))).secure_mode = (0 as u8);
                                    break '__lbl_cpas_stop;
                                }
                            }
                            rc = cam_csiphy_enable_hw(csiphy_dev, offset__6);
                            if ((rc) != ((0 as i32))) {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3200 as i32), ((b"cam_csiphy_enable_hw failed\0".as_ptr()) as *const u8));
 };
                                break '__lbl_cpas_stop;
                            }
                            if (cam_common_read_poll_timeout((((csiphybase) as *mut u8).wrapping_offset(((*(status_reg_ptr)).refgen_status_offset) as isize) as *mut core::ffi::c_void), (((500 as i32)) as u64), (((10000 as i32)) as u64), (((128 as i32)) as u32), (((128 as i32)) as u32), (((&raw mut (refgen_status))) as *mut u32))) != 0 {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3209 as i32), ((b"Response poll timed out: status=0x%08x\0".as_ptr()) as *const u8), refgen_status);
 };
                                rc = ((110 as i32)).wrapping_neg();
                                break '__lbl_cpas_stop;
                            }
                            rc = cam_csiphy_update_lane_selection(csiphy_dev, offset__6, ((1 as i32)) != 0);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3216 as i32), ((b"Update enable lane failed, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_cpas_stop;
                            }
                            if (*(csiphy_dev)).prgm_cmn_reg_across_csiphy {
                                cam_csiphy_program_common_registers(csiphy_dev, ((0 as i32)) != 0, (0 as u32));
                                mutex_lock((((&raw mut (active_csiphy_cnt_mutex))) as *mut mutex));
                                { let __old = active_csiphy_hw_cnt; let __nv = (__old).wrapping_add(1); active_csiphy_hw_cnt = __nv; __old };
                                mutex_unlock((((&raw mut (active_csiphy_cnt_mutex))) as *mut mutex));
                            } else {
                                cam_csiphy_program_common_registers(csiphy_dev, ((0 as i32)) != 0, (((1 as i32)) as u32));
                            }
                            rc = cam_csiphy_config_dev(csiphy_dev, (config__5).dev_handle, data_rate_variant_idx);
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3232 as i32), ((b"cam_csiphy_config_dev failed\0".as_ptr()) as *const u8));
 };
                                cam_csiphy_disable_hw(csiphy_dev, offset__6);
                                break '__lbl_hw_cnt_decrement;
                            }
                            if ((*((((&raw mut (csiphy_onthego_reg_count))) as *mut i32)).wrapping_offset(((*(soc_info)).index) as isize))) != 0 {
                                cam_csiphy_apply_onthego_reg_values(csiphybase, (((*(soc_info)).index) as u8));
                            }
                            cam_csiphy_release_from_reset_state(csiphy_dev, csiphybase, offset__6);
                            if (((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).is_3phase) != 0 {
                                {
                                    i = (0 as u32);
                                    let mut __kf_first_2: bool = true;
                                    '__kf_loop_2: loop {
                                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                        if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_2; }
                                        if ((*((((&raw mut (*(status_reg_ptr)).cphy_lane_status)) as *mut u32)).wrapping_offset((i) as isize))) != 0 {
                                            cphy_trio_status = cam_io_r_mb((((csiphybase) as *mut u8).wrapping_offset(((*((((&raw mut (*(status_reg_ptr)).cphy_lane_status)) as *mut u32)).wrapping_offset((i) as isize))) as isize) as *mut core::ffi::c_void));
                                            { let __old = cphy_trio_status; let __nv = (__old & ((((31 as i32)) as u32))); cphy_trio_status = __nv; __nv };
                                            if ((((cphy_trio_status) == ((0 as u32)))) || (((cphy_trio_status) == ((((8 as i32)) as u32))))) {
                                                { if core::hint::unlikely((((((debug_mdl) & ((32768 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (15 as i32), (4 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3253 as i32), ((b"Reg_offset: 0x%x, cphy_trio%d_status = 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (*(status_reg_ptr)).cphy_lane_status)) as *mut u32)).wrapping_offset((i) as isize)), i, cphy_trio_status);
 };
}
 };
                                            } else {
                                                { cam_print_log((3 as i32), (15 as i32), (2 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3258 as i32), ((b"Reg_offset: 0x%x, Cphy_trio%d_status = 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (*(status_reg_ptr)).cphy_lane_status)) as *mut u32)).wrapping_offset((i) as isize)), i, cphy_trio_status);
 };
                                            }
                                        }
                                    }
                                }
                            }
                            if (*(csiphy_dev)).en_full_phy_reg_dump {
                                cam_csiphy_reg_dump((((&raw mut (*(csiphy_dev)).soc_info)) as *mut cam_hw_soc_info));
                            }
                            if (*(csiphy_dev)).en_lane_status_reg_dump {
                                usleep_range((((50000 as i32)) as u64), (((50005 as i32)) as u64));
                                { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3269 as i32), ((b"Status Reg Dump after config\0".as_ptr()) as *const u8));
 };
                                cam_csiphy_dump_status_reg(csiphy_dev);
                            }
                            { let __lp = ((&raw mut (*(csiphy_dev)).start_dev_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            (*(csiphy_dev)).csiphy_state = (((2 as i32)) as u32);
                            { cam_print_log((3 as i32), (15 as i32), (3 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3288 as i32), ((b"CAM_START_PHYDEV: %d, CSID:%d, Type: %s, dev_cnt: %u, slot: %d, combo: %u, cphy+dphy: %u, skew_en: %d, sec_mode: %d, Datarate: %llu, Settlecount: %u\0".as_ptr()) as *const u8), (*(soc_info)).index, ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__6) as isize))).conn_csid_idx, (if (((((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset(((*(soc_info)).index) as isize))).is_3phase) as i32)) != 0 { ((b"CPHY\0".as_ptr()) as *mut u8) } else { ((b"DPHY\0".as_ptr()) as *mut u8) }), (*(csiphy_dev)).start_dev_count, offset__6, (((*(csiphy_dev)).combo_mode) as i32), (((*(csiphy_dev)).cphy_dphy_combo_mode) as i32), ((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__6) as isize))).mipi_flags) as i32), ((((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__6) as isize))).secure_mode) as i32), ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset__6) as isize))).data_rate, ((settle_cnt__7) as i32));
 };
                        }
                        break '__kf_sw_1;
                    },
                    513 => '__kf_sw_1: {
                        {
                            if (copy_from_user((((((&raw mut (submit_cmd))) as *mut cam_config_dev_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) != 0 {
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3297 as i32), ((b"failed copy config ext\n\0".as_ptr()) as *const u8));
 };
                                rc = ((14 as i32)).wrapping_neg();
                                break '__lbl_release_mutex;
                            } else {
                                rc = cam_csiphy_external_cmd(csiphy_dev, (((&raw mut (submit_cmd))) as *mut cam_config_dev_cmd));
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3305 as i32), ((b"exteranal command configuration failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                    break '__lbl_release_mutex;
                                }
                            }
                            break '__kf_sw_1;
                        }
                    },
                    345 => '__kf_sw_1: {
                        {
                            blob_data = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((*(cmd)).size) as u64), (3264 as u32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3312 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((*(cmd)).size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((*(cmd)).size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } });
                            if !(blob_data).is_null() {
                                rc = ((copy_from_user(blob_data, (({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(cmd)).size) as u64))) as i32);
                                if (rc) != 0 {
                                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((blob_data) as *const core::ffi::c_void)); } } else { { kvfree(((blob_data) as *const core::ffi::c_void)); } });
                                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3320 as i32), ((b"Failed in copy from user, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                                    break '__kf_sw_1;
                                }
                                rc = cam_packet_util_process_generic_blob((*(cmd)).size, ((blob_data) as *mut u32), Some(cam_csiphy_generic_data_update), ((csiphy_dev) as *mut core::ffi::c_void));
                                if (rc) != 0 {
                                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((blob_data) as *const core::ffi::c_void)); } } else { { kvfree(((blob_data) as *const core::ffi::c_void)); } });
                                    break '__kf_sw_1;
                                }
                                rc = ((copy_to_user({ (1 as i32);
(((*(cmd)).handle) as *mut core::ffi::c_void) }, ((blob_data) as *const core::ffi::c_void), (((*(cmd)).size) as u64))) as i32);
                                if (rc) != 0 {
                                    { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3334 as i32), ((b"Failed in copy to user, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                                }
                                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((blob_data) as *const core::ffi::c_void)); } } else { { kvfree(((blob_data) as *const core::ffi::c_void)); } });
                            } else {
                                rc = ((12 as i32)).wrapping_neg();
                                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3339 as i32), ((b"memory allocation is failed rc = %d\0".as_ptr()) as *const u8), rc);
 };
                            }
                            break '__kf_sw_1;
                        }
                    },
                    _ => '__kf_sw_1: {
                        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3344 as i32), ((b"Invalid Opcode: %d\0".as_ptr()) as *const u8), (*(cmd)).op_code);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_release_mutex;
                    },
                }
                mutex_unlock((((&raw mut (*(csiphy_dev)).mutex)) as *mut mutex));
                return rc;
            } // label: hw_cnt_decrement
            if (*(csiphy_dev)).prgm_cmn_reg_across_csiphy {
                mutex_lock((((&raw mut (active_csiphy_cnt_mutex))) as *mut mutex));
                { let __old = active_csiphy_hw_cnt; let __nv = (__old).wrapping_sub(1); active_csiphy_hw_cnt = __nv; __old };
                mutex_unlock((((&raw mut (active_csiphy_cnt_mutex))) as *mut mutex));
            }
        } // label: cpas_stop
        if (cam_csiphy_cpas_ops((*(csiphy_dev)).cpas_handle, ((0 as i32)) != 0)) != 0 {
            { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_core_cfg\0".as_ptr()) as *const u8), (3361 as i32), ((b"cpas stop failed\0".as_ptr()) as *const u8));
 };
        }
    } // label: release_mutex
    mutex_unlock((((&raw mut (*(csiphy_dev)).mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 3368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_register_baseaddress(mut csiphy_dev: *mut csiphy_device) -> i32 {
    let mut phy_idx: i32 = 0 as i32;
    if (!(!(csiphy_dev).is_null())) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_register_baseaddress\0".as_ptr()) as *const u8), (3373 as i32), ((b"Data is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(csiphy_dev)).soc_info).index) >= ((((8 as i32)) as u32))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_register_baseaddress\0".as_ptr()) as *const u8), (3379 as i32), ((b"Invalid soc index: %u Max soc index: %u\0".as_ptr()) as *const u8), ((*(csiphy_dev)).soc_info).index, (8 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    phy_idx = ((((*(csiphy_dev)).soc_info).index) as i32);
    ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).base_address = ((*((((&raw mut ((*(csiphy_dev)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).cpas_handle = (*(csiphy_dev)).cpas_handle;
    ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).aon_sel_param = (*((*((*(csiphy_dev)).ctrl_reg)).csiphy_reg)).aon_sel_params;
    ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).aon_cam_id = (((255 as i32)) as u32);
    ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).is_configured_for_main = ((0 as i32)) != 0;
    ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).data_rate_aux_mask = (0 as u64);
    ((*((((&raw mut (g_phy_data))) as *mut g_csiphy_data)).wrapping_offset((phy_idx) as isize))).qmargin_data = (((&raw mut (*(csiphy_dev)).qmargin_data)) as *mut csiphy_qmargin_sweep_data);
    return (0 as i32);
}

