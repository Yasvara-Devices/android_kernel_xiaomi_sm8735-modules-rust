// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_reg_dma_v1
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_reg_dma_v1.c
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
    pub static mut reg_dma_register_count: u32 = 0 as u32;
    pub static mut reg_dma_decode_sel: u32 = 0 as u32;
    pub static mut reg_dma_opmode_offset: u32 = 0 as u32;
    pub static mut reg_dma_ctl0_queue0_cmd0_offset: u32 = 0 as u32;
    pub static mut reg_dma_ctl0_queue1_cmd0_offset: u32 = 0 as u32;
    pub static mut reg_dma_intr_0_status_offset: [[u32; 2]; 7] = [[0 as u32; 2]; 7];
    pub static mut reg_dma_intr_0_clear_offset: [[u32; 2]; 7] = [[0 as u32; 2]; 7];
    pub static mut reg_dma_intr_4_status_offset: u32 = 0 as u32;
    pub static mut reg_dma_intr_4_clear_offset: u32 = 0 as u32;
    pub static mut reg_dma_ctl_trigger_offset: u32 = 0 as u32;
    pub static mut reg_dma_ctl0_reset_offset: [[u32; 2]; 7] = [[0 as u32; 2]; 7];
    pub static mut reg_dma_error_clear_mask: u32 = 0 as u32;
    pub static mut reg_dma_ctl_queue_off: [u32; 7] = [0 as u32; 7];
    pub static mut reg_dma_ctl_queue1_off: [u32; 7] = [0 as u32; 7];
    pub static mut reg_dma: [*mut sde_hw_reg_dma; 2] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_reg_dma); 2];
    pub static mut ops_mem_size: [u32; 7] = unsafe { { let mut __init: [u32; 7] = core::mem::zeroed();
__init[2] = (((8 as u64)) as u32);
__init[3] = (((8 as u64)) as u32);
__init[4] = (((8 as u64)) as u32);
__init[0] = (((8 as u64)) as u32);
__init[1] = (((8 as u64)) as u32);
__init[5] = (((12 as u64)) as u32);
__init[6] = (((8 as u64)) as u32);
__init } };
    pub static mut queue_sel: [u32; 2] = unsafe { { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (((1 as u64)) as u32);
__init[1] = (((16 as u64)) as u32);
__init } };
    pub static mut dspp_read_sel: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((1 as i32)) as u32);
__init[2] = (((2 as i32)) as u32);
__init[3] = (((3 as i32)) as u32);
__init } };
    pub static mut v1_supported: [u32; 25] = unsafe { { let mut __init: [u32; 25] = core::mem::zeroed();
__init[1] = (251662095 as u32);
__init[4] = (3840 as u32);
__init[11] = (3840 as u32);
__init[2] = (134912 as u32);
__init[3] = (3840 as u32);
__init } };
    pub static mut ctl_trigger_done_mask: [[u32; 2]; 7] = unsafe { { let mut __init: [[u32; 2]; 7] = core::mem::zeroed();
__init[1][0] = (((65536 as u64)) as u32);
__init[1][1] = (((2097152 as u64)) as u32);
__init[2][0] = (((131072 as u64)) as u32);
__init[2][1] = (((4194304 as u64)) as u32);
__init[3][0] = (((262144 as u64)) as u32);
__init[3][1] = (((8388608 as u64)) as u32);
__init[4][0] = (((524288 as u64)) as u32);
__init[4][1] = (((16777216 as u64)) as u32);
__init[5][0] = (((33554432 as u64)) as u32);
__init[5][1] = (((134217728 as u64)) as u32);
__init[6][0] = (((67108864 as u64)) as u32);
__init[6][1] = (((268435456 as u64)) as u32);
__init } };
    pub static mut write_dma_op_params: [Option<unsafe extern "C" fn(*mut sde_reg_dma_setup_ops_cfg) -> i32>; 7] = unsafe { { let mut __init: [Option<unsafe extern "C" fn(*mut sde_reg_dma_setup_ops_cfg) -> i32>; 7] = core::mem::zeroed();
__init[0] = Some(write_decode_sel);
__init[1] = Some(write_single_reg);
__init[2] = Some(write_multi_reg_inc);
__init[3] = Some(write_multi_reg_index);
__init[4] = Some(write_multi_lut_reg);
__init[5] = Some(write_single_modify);
__init[6] = Some(write_block_lut_reg);
__init } };
    pub static mut validate_dma_op_params: [Option<unsafe extern "C" fn(*mut sde_reg_dma_setup_ops_cfg) -> i32>; 7] = unsafe { { let mut __init: [Option<unsafe extern "C" fn(*mut sde_reg_dma_setup_ops_cfg) -> i32>; 7] = core::mem::zeroed();
__init[0] = Some(validate_write_decode_sel);
__init[1] = Some(validate_write_reg);
__init[2] = Some(validate_write_reg);
__init[3] = Some(validate_write_reg);
__init[4] = Some(validate_write_multi_lut_reg);
__init[5] = Some(validate_write_reg);
__init[6] = Some(validate_blk_lut_write);
__init } };
    pub static mut last_cmd_buf_db: [[*mut sde_reg_dma_buffer; 2]; 7] = [[(core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer); 2]; 7];
    pub static mut last_cmd_buf_sb: [[*mut sde_reg_dma_buffer; 2]; 7] = [[(core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer); 2]; 7];
}
use __globals::reg_dma_register_count;
use __globals::reg_dma_decode_sel;
use __globals::reg_dma_opmode_offset;
use __globals::reg_dma_ctl0_queue0_cmd0_offset;
use __globals::reg_dma_ctl0_queue1_cmd0_offset;
use __globals::reg_dma_intr_0_status_offset;
use __globals::reg_dma_intr_0_clear_offset;
use __globals::reg_dma_intr_4_status_offset;
use __globals::reg_dma_intr_4_clear_offset;
use __globals::reg_dma_ctl_trigger_offset;
use __globals::reg_dma_ctl0_reset_offset;
use __globals::reg_dma_error_clear_mask;
use __globals::reg_dma_ctl_queue_off;
use __globals::reg_dma_ctl_queue1_off;
use __globals::reg_dma;
use __globals::ops_mem_size;
use __globals::queue_sel;
use __globals::dspp_read_sel;
use __globals::v1_supported;
use __globals::ctl_trigger_done_mask;
use __globals::write_dma_op_params;
use __globals::validate_dma_op_params;
use __globals::last_cmd_buf_db;
use __globals::last_cmd_buf_sb;

// source line 187
unsafe extern "C" fn get_decode_sel(mut blk: u64, mut decode_sel: *mut u32) {
    let mut i: i32 = (0 as i32);
    (*(decode_sel)) = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((((&raw mut (blk))) as *mut u64)) as *const u64), (((32 as i32)) as u64), ((i) as u64))) as i32); i = __v; __v }; ((i) < ((32 as i32))) }) { break '__kf_loop_1; }
            match (((((1 as u64)) << ((i) as u32))) as i128) {
                1 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                8 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                4096 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                8192 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                16384 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((128 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                32768 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                1048576 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                2097152 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1024 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                16777216 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8192 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                33554432 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16384 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                67108864 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32768 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                134217728 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((65536 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                256 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((131072 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                512 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((262144 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                1024 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((524288 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                2048 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1048576 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                65536 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                131072 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2097152 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                262144 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4194304 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                524288 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8388608 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                4194304 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16777216 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                8388608 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((33554432 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                2147483648 => '__kf_sw_2: {
                    { let __lp = (decode_sel) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2147483648 as u64)) as u32))); *__lp = __nv; __nv };
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    __drm_err(((b"block not supported %zx\n\0".as_ptr()) as *const u8), (((1 as u64)) << ((i) as u32)));
                    break '__kf_sw_2;
                },
            }
        }
    }
}

// source line 276
unsafe extern "C" fn write_multi_reg(mut cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut loc: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    loc = ((((*((*(cfg)).dma_buf)).vaddr) as *mut u8)).wrapping_offset(((*((*(cfg)).dma_buf)).index) as isize);
    memcpy(((loc) as *mut core::ffi::c_void), (((*(cfg)).data) as *const core::ffi::c_void), (((*(cfg)).data_size) as u64));
    { let __lp = ((&raw mut (*((*(cfg)).dma_buf)).index)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(cfg)).data_size); *__lp = __nv; __nv };
    (*((*(cfg)).dma_buf)).next_op_allowed = (((127 as u64)) as u32);
    { let __lp = ((&raw mut (*((*(cfg)).dma_buf)).ops_completed)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((126 as u64)) as u32))); *__lp = __nv; __nv };
    if (((*(cfg)).blk) == ((2147483648 as u32))) {
        { let __lp = ((&raw mut (*((*(cfg)).dma_buf)).abs_write_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((({ let __a: u64 = (((*(cfg)).data_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32)); *__lp = __nv; __nv };
    }
    return (0 as i32);
}

// source line 292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_multi_reg_index(mut cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut loc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    loc = ((((((*((*(cfg)).dma_buf)).vaddr) as *mut u8)).wrapping_offset(((*((*(cfg)).dma_buf)).index) as isize)) as *mut u32);
    (*(loc).wrapping_offset(((0 as i32)) as isize)) = (((805306368 as u64)) as u32);
    { let __lp = (((loc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(cfg)).blk_offset) as u64)) & ((2097151 as u64)))) as u32))); *__lp = __nv; __nv };
    if (((*(cfg)).blk) == ((2147483648 as u32))) {
        { let __lp = (((loc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((134217728 as u64)) as u32))); *__lp = __nv; __nv };
    }
    (*(loc).wrapping_offset(((1 as i32)) as isize)) = (({ let __a: u64 = (((*(cfg)).data_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    { let __lp = ((&raw mut (*((*(cfg)).dma_buf)).index)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (ops_mem_size))) as *mut u32)).wrapping_offset(((*(cfg)).ops) as isize))); *__lp = __nv; __nv };
    return write_multi_reg(cfg);
}

// source line 309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_multi_reg_inc(mut cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut loc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    loc = ((((((*((*(cfg)).dma_buf)).vaddr) as *mut u8)).wrapping_offset(((*((*(cfg)).dma_buf)).index) as isize)) as *mut u32);
    (*(loc).wrapping_offset(((0 as i32)) as isize)) = (((1073741824 as u64)) as u32);
    if (((*(cfg)).blk) == ((2147483648 as u32))) {
        { let __lp = (((loc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((134217728 as u64)) as u32))); *__lp = __nv; __nv };
    }
    { let __lp = (((loc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(cfg)).blk_offset) as u64)) & ((2097151 as u64)))) as u32))); *__lp = __nv; __nv };
    (*(loc).wrapping_offset(((1 as i32)) as isize)) = (({ let __a: u64 = (((*(cfg)).data_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    { let __lp = ((&raw mut (*((*(cfg)).dma_buf)).index)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (ops_mem_size))) as *mut u32)).wrapping_offset(((*(cfg)).ops) as isize))); *__lp = __nv; __nv };
    return write_multi_reg(cfg);
}

// source line 326
unsafe extern "C" fn write_multi_lut_reg(mut cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut loc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    loc = ((((((*((*(cfg)).dma_buf)).vaddr) as *mut u8)).wrapping_offset(((*((*(cfg)).dma_buf)).index) as isize)) as *mut u32);
    (*(loc).wrapping_offset(((0 as i32)) as isize)) = (((1342177280 as u64)) as u32);
    { let __lp = (((loc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(cfg)).blk_offset) as u64)) & ((2097151 as u64)))) as u32))); *__lp = __nv; __nv };
    if (((*(cfg)).blk) == ((2147483648 as u32))) {
        { let __lp = (((loc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((134217728 as u64)) as u32))); *__lp = __nv; __nv };
    }
    (*(loc).wrapping_offset(((1 as i32)) as isize)) = (((if ((*(cfg)).inc) != 0 { (0 as u64) } else { (2147483648 as u64) })) as u32);
    { let __lp = (((loc).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(cfg)).wrap_size) as u64)) & ((15 as u64)))) << (((16 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = (((loc).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((({ let __a: u64 = (((*(cfg)).data_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((16383 as u64)))) as u32))); *__lp = __nv; __nv };
    (*((*(cfg)).dma_buf)).next_op_allowed = (((126 as u64)) as u32);
    { let __lp = ((&raw mut (*((*(cfg)).dma_buf)).index)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (ops_mem_size))) as *mut u32)).wrapping_offset(((*(cfg)).ops) as isize))); *__lp = __nv; __nv };
    return write_multi_reg(cfg);
}

// source line 346
unsafe extern "C" fn write_single_reg(mut cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut loc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    loc = ((((((*((*(cfg)).dma_buf)).vaddr) as *mut u8)).wrapping_offset(((*((*(cfg)).dma_buf)).index) as isize)) as *mut u32);
    (*(loc).wrapping_offset(((0 as i32)) as isize)) = (((268435456 as u64)) as u32);
    { let __lp = (((loc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(cfg)).blk_offset) as u64)) & ((2097151 as u64)))) as u32))); *__lp = __nv; __nv };
    if (((*(cfg)).blk) == ((2147483648 as u32))) {
        { let __lp = (((loc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((134217728 as u64)) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*((*(cfg)).dma_buf)).abs_write_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    (*(loc).wrapping_offset(((1 as i32)) as isize)) = (*((*(cfg)).data));
    { let __lp = ((&raw mut (*((*(cfg)).dma_buf)).index)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (ops_mem_size))) as *mut u32)).wrapping_offset(((*(cfg)).ops) as isize))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*((*(cfg)).dma_buf)).ops_completed)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((126 as u64)) as u32))); *__lp = __nv; __nv };
    (*((*(cfg)).dma_buf)).next_op_allowed = (((127 as u64)) as u32);
    return (0 as i32);
}

// source line 367
unsafe extern "C" fn write_single_modify(mut cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut loc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    loc = ((((((*((*(cfg)).dma_buf)).vaddr) as *mut u8)).wrapping_offset(((*((*(cfg)).dma_buf)).index) as isize)) as *mut u32);
    (*(loc).wrapping_offset(((0 as i32)) as isize)) = (((536870912 as u64)) as u32);
    { let __lp = (((loc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(cfg)).blk_offset) as u64)) & ((2097151 as u64)))) as u32))); *__lp = __nv; __nv };
    if (((*(cfg)).blk) == ((2147483648 as u32))) {
        { let __lp = (((loc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((134217728 as u64)) as u32))); *__lp = __nv; __nv };
    }
    (*(loc).wrapping_offset(((1 as i32)) as isize)) = (*(cfg)).mask;
    (*(loc).wrapping_offset(((2 as i32)) as isize)) = (*((*(cfg)).data));
    { let __lp = ((&raw mut (*((*(cfg)).dma_buf)).index)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (ops_mem_size))) as *mut u32)).wrapping_offset(((*(cfg)).ops) as isize))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*((*(cfg)).dma_buf)).ops_completed)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((126 as u64)) as u32))); *__lp = __nv; __nv };
    (*((*(cfg)).dma_buf)).next_op_allowed = (((127 as u64)) as u32);
    return (0 as i32);
}

// source line 387
unsafe extern "C" fn write_block_lut_reg(mut cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut loc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    loc = ((((((*((*(cfg)).dma_buf)).vaddr) as *mut u8)).wrapping_offset(((*((*(cfg)).dma_buf)).index) as isize)) as *mut u32);
    (*(loc).wrapping_offset(((0 as i32)) as isize)) = (((1610612736 as u64)) as u32);
    { let __lp = (((loc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(cfg)).table_sel) << (((16 as i32)) as u32))) & ((((65536 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (((loc).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(cfg)).block_sel) & ((((65535 as i32)) as u32))))); *__lp = __nv; __nv };
    (*(loc).wrapping_offset(((1 as i32)) as isize)) = (((((*(cfg)).trans_size) << (((16 as i32)) as u32))) & ((((16711680 as i32)) as u32)));
    { let __lp = (((loc).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(cfg)).lut_size) & ((((16383 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*((*(cfg)).dma_buf)).index)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (ops_mem_size))) as *mut u32)).wrapping_offset(((*(cfg)).ops) as isize))); *__lp = __nv; __nv };
    rc = write_multi_reg(cfg);
    if (rc) != 0 {
        return rc;
    }
    loc = ((((((*((*(cfg)).dma_buf)).vaddr) as *mut u8)).wrapping_offset(((*((*(cfg)).dma_buf)).index) as isize)) as *mut u32);
    (*(loc).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
    (*(loc).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
    (*(loc).wrapping_offset(((2 as i32)) as isize)) = (0 as u32);
    { let __lp = ((&raw mut (*((*(cfg)).dma_buf)).index)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((12 as u64)) as u32)); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 419
unsafe extern "C" fn write_decode_sel(mut cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut loc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    loc = ((((((*((*(cfg)).dma_buf)).vaddr) as *mut u8)).wrapping_offset(((*((*(cfg)).dma_buf)).index) as isize)) as *mut u32);
    (*(loc).wrapping_offset(((0 as i32)) as isize)) = reg_dma_decode_sel;
    get_decode_sel((((*(cfg)).blk) as u64), ((((loc).wrapping_offset(((1 as i32)) as isize))) as *mut u32));
    { let __lp = ((&raw mut (*((*(cfg)).dma_buf)).index)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (ops_mem_size))) as *mut u32)).wrapping_offset(((*(cfg)).ops) as isize))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*((*(cfg)).dma_buf)).ops_completed)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
    (*((*(cfg)).dma_buf)).next_op_allowed = (((126 as u64)) as u32);
    return (0 as i32);
}

// source line 434
unsafe extern "C" fn validate_write_multi_lut_reg(mut cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut rc: i32 = validate_write_reg(cfg);
    if (rc) != 0 {
        return rc;
    }
    if (((((*(cfg)).wrap_size) < ((((2 as i32)) as u32)))) || ((((((*(cfg)).wrap_size) as u64)) > ((15 as u64))))) {
        __drm_err(((b"invalid wrap sz %d min %d max %zd\n\0".as_ptr()) as *const u8), (*(cfg)).wrap_size, (2 as i32), (15 as u64));
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 451
unsafe extern "C" fn validate_blk_lut_write(mut cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut rc: i32 = validate_write_reg(cfg);
    if (rc) != 0 {
        return rc;
    }
    if (((((((*(cfg)).table_sel) >= ((((2 as i32)) as u32)))) || ((((*(cfg)).block_sel) >= ((((4 as i32)) as u32)))))) || ((((((((*(cfg)).trans_size) != ((((3 as i32)) as u32)))) && ((((*(cfg)).trans_size) != ((((6 as i32)) as u32)))))) && ((((*(cfg)).trans_size) != ((((5 as i32)) as u32))))))) {
        __drm_err(((b"invalid table_sel %d block_sel %d trans_size %d\n\0".as_ptr()) as *const u8), (*(cfg)).table_sel, (*(cfg)).block_sel, (*(cfg)).trans_size);
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 473
unsafe extern "C" fn validate_write_reg(mut cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut remain_len: u32 = 0 as u32;
    let mut write_len: u32 = 0 as u32;
    remain_len = (((*((*(cfg)).dma_buf)).buffer_size).wrapping_sub((*((*(cfg)).dma_buf)).index));
    write_len = (((*((((&raw mut (ops_mem_size))) as *mut u32)).wrapping_offset(((*(cfg)).ops) as isize))).wrapping_add((*(cfg)).data_size));
    if ((remain_len) < (write_len)) {
        __drm_err(((b"buffer is full sz %d needs %d bytes\n\0".as_ptr()) as *const u8), remain_len, write_len);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(cfg)).data).is_null())) {
        __drm_err(((b"invalid data %pK size %d exp sz %d\n\0".as_ptr()) as *const u8), (*(cfg)).data, (*(cfg)).data_size, write_len);
        return ((22 as i32)).wrapping_neg();
    }
    if (((({ let __a: u64 = (((*(cfg)).data_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) > ((16383 as u64)))) || (((((*(cfg)).data_size) & ((((3 as i32)) as u32)))) != 0)) {
        __drm_err(((b"Invalid data size %d max %zd align %x\n\0".as_ptr()) as *const u8), (*(cfg)).data_size, (16383 as u64), (((*(cfg)).data_size) & ((((3 as i32)) as u32))));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(cfg)).blk_offset) as u64)) > ((2097151 as u64)))) || (((((*(cfg)).blk_offset) & ((((3 as i32)) as u32)))) != 0)) {
        __drm_err(((b"invalid offset %d max %zd align %x\n\0".as_ptr()) as *const u8), (*(cfg)).blk_offset, (2097151 as u64), (((*(cfg)).blk_offset) & ((((3 as i32)) as u32))));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 509
unsafe extern "C" fn validate_write_decode_sel(mut cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut remain_len: u32 = 0 as u32;
    let mut vig_blk: bool = false;
    let mut dma_blk: bool = false;
    let mut dspp_blk: bool = false;
    let mut mdss_blk: bool = false;
    remain_len = (((*((*(cfg)).dma_buf)).buffer_size).wrapping_sub((*((*(cfg)).dma_buf)).index));
    if ((remain_len) < ((*((((&raw mut (ops_mem_size))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) {
        __drm_err(((b"buffer is full needs %d bytes\n\0".as_ptr()) as *const u8), (*((((&raw mut (ops_mem_size))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(cfg)).blk) != 0)) {
        __drm_err(((b"blk set as 0\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    vig_blk = ((if ((((*(cfg)).blk) & ((251658255 as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    dma_blk = ((if ((((*(cfg)).blk) & ((3207168 as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    dspp_blk = ((if ((((*(cfg)).blk) & ((3840 as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    mdss_blk = ((if ((((*(cfg)).blk) & ((2147483648 as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    if (((((((((((vig_blk) as i32)) != 0) && ((((dspp_blk) as i32)) != 0))) || ((((((dma_blk) as i32)) != 0) && ((((dspp_blk) as i32)) != 0))))) || ((((((vig_blk) as i32)) != 0) && ((((dma_blk) as i32)) != 0))))) || ((((((mdss_blk) as i32)) != 0) && ((((((((vig_blk) as i32)) | (((dma_blk) as i32)))) | (((dspp_blk) as i32)))) != 0)))) {
        __drm_err(((b"invalid blk combination %x\n\0".as_ptr()) as *const u8), (*(cfg)).blk);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 541
unsafe extern "C" fn validate_dma_cfg(mut cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut supported: bool = false;
    if (((((!(!(cfg).is_null()))) || ((((*(cfg)).ops) >= ((((7 as i32)) as u32)))))) || ((!(!((*(cfg)).dma_buf).is_null())))) {
        __drm_err(((b"invalid param cfg %pK ops %d dma_buf %pK\n\0".as_ptr()) as *const u8), cfg, (if !(cfg).is_null() { (*(cfg)).ops } else { (((7 as i32)) as u32) }), (if !(cfg).is_null() { (*(cfg)).dma_buf } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer) }));
        return ((22 as i32)).wrapping_neg();
    }
    rc = check_support_v1((*(cfg)).feature, (*(cfg)).blk, (((&raw mut (supported))) as *mut bool));
    if (((rc) != 0) || ((!(supported)))) {
        __drm_err(((b"check support failed rc %d supported %d\n\0".as_ptr()) as *const u8), rc, ((supported) as i32));
        rc = ((22 as i32)).wrapping_neg();
        return rc;
    }
    if (((((*((*(cfg)).dma_buf)).index) >= ((*((*(cfg)).dma_buf)).buffer_size))) || (((((*((*(cfg)).dma_buf)).index) & ((((3 as i32)) as u32)))) != 0)) {
        __drm_err(((b"Buf Overflow index %d max size %d align %x\n\0".as_ptr()) as *const u8), (*((*(cfg)).dma_buf)).index, (*((*(cfg)).dma_buf)).buffer_size, (((*((*(cfg)).dma_buf)).index) & ((((3 as i32)) as u32))));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*((*(cfg)).dma_buf)).iova) & ((255 as u64)))) != 0) || ((!(!((*((*(cfg)).dma_buf)).vaddr).is_null())))) {
        __drm_err(((b"iova not aligned to %zx iova %llx kva %pK\0".as_ptr()) as *const u8), (256 as u64), (*((*(cfg)).dma_buf)).iova, (*((*(cfg)).dma_buf)).vaddr);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((((1 as u64)) << (((*(cfg)).ops) as u32))) & ((((*((*(cfg)).dma_buf)).next_op_allowed) as u64)))) != 0)) {
        __drm_err(((b"invalid op %x allowed %x\n\0".as_ptr()) as *const u8), (*(cfg)).ops, (*((*(cfg)).dma_buf)).next_op_allowed);
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(((*((((&raw mut (validate_dma_op_params))) as *mut Option<unsafe extern "C" fn(*mut sde_reg_dma_setup_ops_cfg) -> i32>)).wrapping_offset(((*(cfg)).ops) as isize))).is_some()))) || ((!(((*((((&raw mut (write_dma_op_params))) as *mut Option<unsafe extern "C" fn(*mut sde_reg_dma_setup_ops_cfg) -> i32>)).wrapping_offset(((*(cfg)).ops) as isize))).is_some())))) {
        __drm_err(((b"invalid op %d validate %pK write %pK\n\0".as_ptr()) as *const u8), (*(cfg)).ops, (*((((&raw mut (validate_dma_op_params))) as *mut Option<unsafe extern "C" fn(*mut sde_reg_dma_setup_ops_cfg) -> i32>)).wrapping_offset(((*(cfg)).ops) as isize)), (*((((&raw mut (write_dma_op_params))) as *mut Option<unsafe extern "C" fn(*mut sde_reg_dma_setup_ops_cfg) -> i32>)).wrapping_offset(((*(cfg)).ops) as isize)));
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 591
unsafe extern "C" fn validate_kick_off_v1(mut cfg: *mut sde_reg_dma_kickoff_cfg, mut dpu_idx: u32) -> i32 {
    if (((((((!(!(cfg).is_null()))) || ((!(!((*(cfg)).ctl).is_null()))))) || ((!(!((*(cfg)).dma_buf).is_null()))))) || ((((*(cfg)).dma_type) >= ((((2 as i32)) as u32))))) {
        __drm_err(((b"invalid cfg %pK ctl %pK dma_buf %pK dma type %d\n\0".as_ptr()) as *const u8), cfg, (if (!(!(cfg).is_null())) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl) } else { (*(cfg)).ctl }), (if (!(!(cfg).is_null())) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer) } else { (*(cfg)).dma_buf }), (if (!(!(cfg).is_null())) { (0 as u32) } else { (*(cfg)).dma_type }));
        return ((22 as i32)).wrapping_neg();
    }
    if ((dpu_idx) >= ((((2 as i32)) as u32))) {
        __drm_err(((b"invalid dpu idx %d\n\0".as_ptr()) as *const u8), dpu_idx);
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*((((&raw const (*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset(((*(cfg)).dma_type) as isize))).valid) as i32)) == ((0 as i32))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"REG dma type %d is not supported\n\0".as_ptr()) as *const u8), (*(cfg)).dma_type);
        return ((95 as i32)).wrapping_neg();
    }
    if (((((*((*(cfg)).ctl)).idx) < ((1 as i32)))) || ((((*((*(cfg)).ctl)).idx) >= ((7 as i32))))) {
        __drm_err(((b"invalid ctl idx %d\n\0".as_ptr()) as *const u8), (*((*(cfg)).ctl)).idx);
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(cfg)).op) >= ((((2 as i32)) as u32))) {
        __drm_err(((b"invalid op %d\n\0".as_ptr()) as *const u8), (*(cfg)).op);
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(cfg)).op) == ((((1 as i32)) as u32)))) && ((((!(((((((*((*(cfg)).dma_buf)).ops_completed) as u64)) & ((1 as u64)))) != 0))) || ((!(((((((*((*(cfg)).dma_buf)).ops_completed) as u64)) & ((126 as u64)))) != 0)))))) {
        __drm_err(((b"incomplete write ops %x\n\0".as_ptr()) as *const u8), (*((*(cfg)).dma_buf)).ops_completed);
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(cfg)).op) == ((0 as u32)))) && ((((*(cfg)).block_select) >= ((((4 as i32)) as u32))))) {
        __drm_err(((b"invalid block for read %d\n\0".as_ptr()) as *const u8), (*(cfg)).block_select);
        return ((22 as i32)).wrapping_neg();
    }
    (*(cfg)).trigger_mode = (((if (((*(cfg)).op) == ((0 as u32))) { (3 as i32) } else { (1 as i32) })) as u32);
    if ((((*((*(cfg)).dma_buf)).iova) & ((255 as u64)))) != 0 {
        __drm_err(((b"Address is not aligned to %zx iova %llx\0".as_ptr()) as *const u8), (256 as u64), (*((*(cfg)).dma_buf)).iova);
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(cfg)).queue_select) >= ((((2 as i32)) as u32))) {
        __drm_err(((b"invalid queue selected %d\n\0".as_ptr()) as *const u8), (*(cfg)).queue_select);
        return ((22 as i32)).wrapping_neg();
    }
    if (((({ let __a: u64 = (((*((*(cfg)).dma_buf)).index) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) > ((16383 as u64)))) || ((!(((*((*(cfg)).dma_buf)).index) != 0)))) {
        __drm_err(((b"invalid dword size %zd max %zd\n\0".as_ptr()) as *const u8), { let __a: u64 = (((*((*(cfg)).dma_buf)).index) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (16383 as u64));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(cfg)).dma_type) == ((((1 as i32)) as u32)))) && ((((((*(cfg)).queue_select) != ((((1 as i32)) as u32)))) || ((((*(cfg)).op) == ((0 as u32))))))) {
        __drm_err(((b"invalid queue selected %d or op %d for SB LUTDMA\n\0".as_ptr()) as *const u8), (*(cfg)).queue_select, (*(cfg)).op);
        return ((22 as i32)).wrapping_neg();
    }
    if (({ let __a: u32 = (*((*(cfg)).dma_buf)).abs_write_cnt; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != ((0 as u32))) {
        let mut reg: u32 = (0 as u32);
        let mut dma_write_cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
        (dma_write_cfg).dma_buf = (*(cfg)).dma_buf;
        (dma_write_cfg).blk = (2147483648 as u32);
        (dma_write_cfg).feature = (((25 as i32)) as u32);
        (dma_write_cfg).ops = (0 as u32);
        if (((validate_write_decode_sel((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg))) != 0) || ((write_decode_sel((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg))) != 0)) {
            __drm_err(((b"Failed setting MDSS decode select for LUTDMA touch up\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        (dma_write_cfg).ops = (((1 as i32)) as u32);
        (dma_write_cfg).blk_offset = (((*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).caps)).base_off).wrapping_add(((*((((&raw const (*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset(((*(cfg)).dma_type) as isize))).base));
        (dma_write_cfg).data = (((&raw mut (reg))) as *mut u32);
        (dma_write_cfg).data_size = (((4u64)) as u32);
        if (((validate_write_reg((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg))) != 0) || ((write_single_reg((((&raw mut (dma_write_cfg))) as *mut sde_reg_dma_setup_ops_cfg))) != 0)) {
            __drm_err(((b"Failed to add touch up write to LUTDMA buffer\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 696
unsafe extern "C" fn write_kick_off_v1(mut cfg: *mut sde_reg_dma_kickoff_cfg, mut dpu_idx: u32) -> i32 {
    let mut cmd1: u32 = 0 as u32;
    let mut mask: u32 = (0 as u32);
    let mut val: u32 = (0 as u32);
    let mut hw: sde_hw_blk_reg_map = core::mem::zeroed::<sde_hw_blk_reg_map>();
    if ((dpu_idx) >= ((((2 as i32)) as u32))) {
        __drm_err(((b"invalid dpu idx %d\n\0".as_ptr()) as *const u8), dpu_idx);
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (hw))) as *mut sde_hw_blk_reg_map)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    msm_gem_sync((*((*(cfg)).dma_buf)).buf);
    cmd1 = (if (((*(cfg)).op) == ((0 as u32))) { (((*((((&raw mut (dspp_read_sel))) as *mut u32)).wrapping_offset(((*(cfg)).block_select) as isize))) << (((30 as i32)) as u32)) } else { (0 as u32) });
    { let __old = cmd1; let __nv = (__old | ((((if ((*(cfg)).last_command) != 0 { (16777216 as u64) } else { (0 as u64) })) as u32))); cmd1 = __nv; __nv };
    { let __old = cmd1; let __nv = (__old | ((((if (((*(cfg)).op) == ((0 as u32))) { (8388608 as i32) } else { (0 as i32) })) as u32))); cmd1 = __nv; __nv };
    { let __old = cmd1; let __nv = (__old | ((((if (((*(cfg)).op) == ((((1 as i32)) as u32))) { (4194304 as u64) } else { (0 as u64) })) as u32))); cmd1 = __nv; __nv };
    { let __old = cmd1; let __nv = (__old | ((((({ let __a: u64 = (((*((*(cfg)).dma_buf)).index) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) & ((16383 as u64)))) as u32))); cmd1 = __nv; __nv };
    if (((*(cfg)).dma_type) == ((0 as u32))) {
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                if ((((((*((((&raw const (*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset(((0 as i32)) as isize))).valid) as i32)) == ((0 as i32))) {
                    break '__kf_loop_1;
                }
                (hw).base_off = (*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).addr;
                (hw).blk_off = ((*((((&raw const (*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset(((0 as i32)) as isize))).base;
                (hw).hw_rev = (*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).caps)).version;
                (hw).log_mask = (((16384 as i32)) as u32);
            }
            if !(((0 as i32)) != 0) { break '__kf_loop_1; }
        }
    } else {
        if (((*(cfg)).dma_type) == ((((1 as i32)) as u32))) {
            '__kf_loop_2: loop {
                '__kf_dw_2: {
                    if ((((((*((((&raw const (*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset(((1 as i32)) as isize))).valid) as i32)) == ((0 as i32))) {
                        break '__kf_loop_2;
                    }
                    (hw).base_off = (*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).addr;
                    (hw).blk_off = ((*((((&raw const (*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset(((1 as i32)) as isize))).base;
                    (hw).hw_rev = (*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).caps)).version;
                    (hw).log_mask = (((16384 as i32)) as u32);
                }
                if !(((0 as i32)) != 0) { break '__kf_loop_2; }
            }
        }
    }
    if (((hw).hw_rev) == ((0 as u32))) {
        __drm_err(((b"DMA type %d is unsupported\n\0".as_ptr()) as *const u8), (*(cfg)).dma_type);
        return ((95 as i32)).wrapping_neg();
    }
    sde_reg_write((((&raw mut (hw))) as *mut sde_hw_blk_reg_map), reg_dma_opmode_offset, (((1 as u64)) as u32), ((b"reg_dma_opmode_offset\0".as_ptr()) as *const u8));
    val = ((sde_reg_read((((&raw mut (hw))) as *mut sde_hw_blk_reg_map), reg_dma_intr_4_status_offset)) as u32);
    if (val) != 0 {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"LUT dma status %x\n\0".as_ptr()) as *const u8), val);
        mask = reg_dma_error_clear_mask;
        sde_reg_write((((&raw mut (hw))) as *mut sde_hw_blk_reg_map), reg_dma_intr_4_clear_offset, mask, ((b"reg_dma_intr_4_clear_offset\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"write_kick_off_v1\0".as_ptr()) as *const u8), (731 as i32), ((-1i128) as i32), val, (3235823343 as u32));
    }
    if ((*(cfg)).last_command) != 0 {
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    }
    if (((*(cfg)).dma_type) == ((0 as u32))) {
        sde_reg_write((((&raw mut (hw))) as *mut sde_hw_blk_reg_map), (*((((&raw mut (reg_dma_ctl_queue_off))) as *mut u32)).wrapping_offset(((*((*(cfg)).ctl)).idx) as isize)), (((*((*(cfg)).dma_buf)).iova) as u32), ((b"reg_dma_ctl_queue_off[cfg->ctl->idx]\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (hw))) as *mut sde_hw_blk_reg_map), (((*((((&raw mut (reg_dma_ctl_queue_off))) as *mut u32)).wrapping_offset(((*((*(cfg)).ctl)).idx) as isize))).wrapping_add((((4 as i32)) as u32))), cmd1, ((b"reg_dma_ctl_queue_off[cfg->ctl->idx] + 0x4\0".as_ptr()) as *const u8));
    } else {
        if (((*(cfg)).dma_type) == ((((1 as i32)) as u32))) {
            sde_reg_write((((&raw mut (hw))) as *mut sde_hw_blk_reg_map), (*((((&raw mut (reg_dma_ctl_queue1_off))) as *mut u32)).wrapping_offset(((*((*(cfg)).ctl)).idx) as isize)), (((*((*(cfg)).dma_buf)).iova) as u32), ((b"reg_dma_ctl_queue1_off[cfg->ctl->idx]\0".as_ptr()) as *const u8));
            sde_reg_write((((&raw mut (hw))) as *mut sde_hw_blk_reg_map), (((*((((&raw mut (reg_dma_ctl_queue1_off))) as *mut u32)).wrapping_offset(((*((*(cfg)).ctl)).idx) as isize))).wrapping_add((((4 as i32)) as u32))), cmd1, ((b"reg_dma_ctl_queue1_off[cfg->ctl->idx] + 0x4\0".as_ptr()) as *const u8));
        }
    }
    if ((*(cfg)).last_command) != 0 {
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        mask = (*((((((((&raw mut (ctl_trigger_done_mask))) as *mut [u32; 2])).wrapping_offset(((*((*(cfg)).ctl)).idx) as isize))) as *mut u32)).wrapping_offset(((*(cfg)).queue_select) as isize));
        sde_reg_write((((&raw mut (hw))) as *mut sde_hw_blk_reg_map), (*((((((((&raw mut (reg_dma_intr_0_clear_offset))) as *mut [u32; 2])).wrapping_offset(((*((*(cfg)).ctl)).idx) as isize))) as *mut u32)).wrapping_offset(((*(cfg)).queue_select) as isize)), mask, ((b"reg_dma_intr_0_clear_offset[cfg->ctl->idx][cfg->queue_select]\0".as_ptr()) as *const u8));
        if (((*(cfg)).dma_type) == ((0 as u32))) {
            sde_reg_write((((&raw mut (*((*(cfg)).ctl)).hw)) as *mut sde_hw_blk_reg_map), reg_dma_ctl_trigger_offset, (*((((&raw mut (queue_sel))) as *mut u32)).wrapping_offset(((*(cfg)).queue_select) as isize)), ((b"reg_dma_ctl_trigger_offset\0".as_ptr()) as *const u8));
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"write_kick_off_v1\0".as_ptr()) as *const u8), (777 as i32), ((-1i128) as i32), (*(cfg)).feature, (*(cfg)).dma_type, (((((*(cfg)).dma_buf) as u64)) >> (((32 as i32)) as u32)), (((((*(cfg)).dma_buf) as u64)) & ((((4294967295 as u32)) as u64))), (((*((*(cfg)).dma_buf)).iova) >> (((32 as i32)) as u32)), (((*((*(cfg)).dma_buf)).iova) & ((((4294967295 as u32)) as u64))), (*(cfg)).op, (*(cfg)).queue_select, (*((*(cfg)).ctl)).idx, { let __a: u64 = (((*((*(cfg)).dma_buf)).index) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, dpu_idx, (3235823343 as u32));
    return (0 as i32);
}

// source line 781
unsafe extern "C" fn setup_clk_force_ctrl(mut hw: *mut sde_hw_blk_reg_map, mut clk_ctrl: u32, mut enable: bool) -> bool {
    let mut reg_val: u32 = 0 as u32;
    let mut new_val: u32 = 0 as u32;
    if (!(!(hw).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!(((clk_ctrl) == ((((18 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    reg_val = ((sde_reg_read(hw, (((496 as i32)) as u32))) as u32);
    if enable {
        new_val = ((((((reg_val) as u64)) | ((65537 as u64)))) as u32);
    } else {
        new_val = ((((((reg_val) as u64)) & ((!((65537 as u64)))))) as u32);
    }
    sde_reg_write(hw, (((496 as i32)) as u32), new_val, ((b"PMU_CLK_CTRL\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return (!((((((reg_val) as u64)) & ((65537 as u64)))) != 0));
}

// source line 805
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_v1(mut cfg: *mut sde_hw_reg_dma, mut dpu_idx: u32) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    if (((!(!(cfg).is_null()))) || (((dpu_idx) >= ((((2 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)) = cfg;
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((7 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((((((&raw mut (last_cmd_buf_db))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize))).is_null())) {
                (*((((((((&raw mut (last_cmd_buf_db))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize)) = alloc_reg_dma_buf_v1((((512 as u64)) as u32), dpu_idx);
                if IS_ERR_OR_NULL((((*((((((((&raw mut (last_cmd_buf_db))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize))) as *const core::ffi::c_void)) {
                    { {
}
_printk(((b"\x016Failed to allocate reg dma, ret:%lu\n\0".as_ptr()) as *const u8), __kforge_ptr_err((((*((((((((&raw mut (last_cmd_buf_db))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize))) as *const core::ffi::c_void))) };
                    return (0 as i32);
                }
            }
            if (!(!((*((((((((&raw mut (last_cmd_buf_sb))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize))).is_null())) {
                (*((((((((&raw mut (last_cmd_buf_sb))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize)) = alloc_reg_dma_buf_v1((((512 as u64)) as u32), dpu_idx);
                if IS_ERR_OR_NULL((((*((((((((&raw mut (last_cmd_buf_sb))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize))) as *const core::ffi::c_void)) {
                    { {
}
_printk(((b"\x016Failed to allocate reg dma, ret:%lu\n\0".as_ptr()) as *const u8), __kforge_ptr_err((((*((((((((&raw mut (last_cmd_buf_sb))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize))) as *const core::ffi::c_void))) };
                    return (0 as i32);
                }
            }
        }
    }
    if (rc) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((7 as i32)))) { break '__kf_loop_2; }
                if (!(!((*((((((((&raw mut (last_cmd_buf_db))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize))).is_null())) {
                    continue '__kf_loop_2;
                }
                dealloc_reg_dma_v1((*((((((((&raw mut (last_cmd_buf_db))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize)), dpu_idx);
                (*((((((((&raw mut (last_cmd_buf_db))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer);
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((7 as i32)))) { break '__kf_loop_3; }
                if (!(!((*((((((((&raw mut (last_cmd_buf_sb))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize))).is_null())) {
                    continue '__kf_loop_3;
                }
                dealloc_reg_dma_v1((*((((((((&raw mut (last_cmd_buf_sb))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize)), dpu_idx);
                (*((((((((&raw mut (last_cmd_buf_sb))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer);
            }
        }
        return rc;
    }
    ((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).ops).check_support = Some(check_support_v1);
    ((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).ops).setup_payload = Some(setup_payload_v1);
    ((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).ops).kick_off = Some(kick_off_v1);
    ((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).ops).reset = Some(reset_v1);
    ((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).ops).alloc_reg_dma_buf = Some(alloc_reg_dma_buf_v1);
    ((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).ops).dealloc_reg_dma = Some(dealloc_reg_dma_v1);
    ((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).ops).reset_reg_dma_buf = Some(reset_reg_dma_buffer_v1);
    ((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).ops).last_command = Some(last_cmd_v1);
    ((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).ops).dump_regs = Some(dump_regs_v1);
    reg_dma_register_count = (((60 as i32)) as u32);
    reg_dma_decode_sel = (((403357792 as i32)) as u32);
    reg_dma_opmode_offset = (((4 as i32)) as u32);
    reg_dma_ctl0_queue0_cmd0_offset = (((20 as i32)) as u32);
    reg_dma_intr_4_status_offset = (((160 as i32)) as u32);
    reg_dma_ctl_trigger_offset = (((212 as i32)) as u32);
    reg_dma_error_clear_mask = (((65543 as u64)) as u32);
    reg_dma_intr_4_clear_offset = (((192 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((7 as i32)))) { break '__kf_loop_4; }
            (*((((((((&raw mut (reg_dma_intr_0_status_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((144 as i32)) as u32);
            (*((((((((&raw mut (reg_dma_intr_0_status_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((144 as i32)) as u32);
            (*((((((((&raw mut (reg_dma_intr_0_clear_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((176 as i32)) as u32);
            (*((((((((&raw mut (reg_dma_intr_0_clear_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((176 as i32)) as u32);
            (*((((((((&raw mut (reg_dma_ctl0_reset_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((228 as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))) as u32);
            (*((((((((&raw mut (reg_dma_ctl0_reset_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((228 as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))) as u32);
        }
    }
    (*((((&raw mut (reg_dma_ctl_queue_off))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = reg_dma_ctl0_queue0_cmd0_offset;
    {
        i = (2 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((7 as u64)))) { break '__kf_loop_5; }
            (*((((&raw mut (reg_dma_ctl_queue_off))) as *mut u32)).wrapping_offset((i) as isize)) = (((((((*((((&raw mut (reg_dma_ctl_queue_off))) as *mut u32)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))) as u64)).wrapping_add((16 as u64)))) as u32);
        }
    }
    return (0 as i32);
}

// source line 893
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_v11(mut cfg: *mut sde_hw_reg_dma, mut dpu_idx: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    ret = init_v1(cfg, dpu_idx);
    if (ret) != 0 {
        __drm_err(((b"failed to initialize v1: ret %d\n\0".as_ptr()) as *const u8), ret);
        return ((22 as i32)).wrapping_neg();
    }
    reg_dma_register_count = (((133 as i32)) as u32);
    reg_dma_decode_sel = (((403357972 as i32)) as u32);
    reg_dma_opmode_offset = (((4 as i32)) as u32);
    reg_dma_ctl0_queue0_cmd0_offset = (((20 as i32)) as u32);
    reg_dma_intr_4_status_offset = (((368 as i32)) as u32);
    reg_dma_ctl_trigger_offset = (((212 as i32)) as u32);
    reg_dma_intr_4_clear_offset = (((432 as i32)) as u32);
    reg_dma_error_clear_mask = (((458759 as u64)) as u32);
    (*((((&raw mut (reg_dma_ctl_queue_off))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = reg_dma_ctl0_queue0_cmd0_offset;
    {
        i = (2 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((7 as u64)))) { break '__kf_loop_1; }
            (*((((&raw mut (reg_dma_ctl_queue_off))) as *mut u32)).wrapping_offset((i) as isize)) = (((((((*((((&raw mut (reg_dma_ctl_queue_off))) as *mut u32)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))) as u64)).wrapping_add((16 as u64)))) as u32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((7 as i32)))) { break '__kf_loop_2; }
            (*((((((((&raw mut (reg_dma_intr_0_status_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((352 as i32)) as u32);
            (*((((((((&raw mut (reg_dma_intr_0_status_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((352 as i32)) as u32);
            (*((((((((&raw mut (reg_dma_intr_0_clear_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((416 as i32)) as u32);
            (*((((((((&raw mut (reg_dma_intr_0_clear_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((416 as i32)) as u32);
            (*((((((((&raw mut (reg_dma_ctl0_reset_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((512 as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))) as u32);
            (*((((((((&raw mut (reg_dma_ctl0_reset_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((512 as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))) as u32);
        }
    }
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (255000335 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((11 as i32)) as isize)) = (3211008 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((10 as i32)) as isize)) = (3840 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((9 as i32)) as isize)) = (3840 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((5 as i32)) as isize)) = (3840 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((6 as i32)) as isize)) = (3840 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((7 as i32)) as isize)) = (3840 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((8 as i32)) as isize)) = (3840 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (251658255 as u32);
    return (0 as i32);
}

// source line 941
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_v12(mut cfg: *mut sde_hw_reg_dma, mut dpu_idx: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = init_v11(cfg, dpu_idx);
    if (ret) != 0 {
        __drm_err(((b"failed to initialize v11: ret %d\n\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((15 as i32)) as isize)) = (13369344 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((16 as i32)) as isize)) = (13369344 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((17 as i32)) as isize)) = (13369344 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((18 as i32)) as isize)) = (2147487488 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((19 as i32)) as isize)) = (2147487488 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((12 as i32)) as isize)) = (2147487488 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((13 as i32)) as isize)) = (2147487488 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((14 as i32)) as isize)) = (2147487488 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((20 as i32)) as isize)) = (2147484416 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((21 as i32)) as isize)) = (2147484416 as u32);
    return (0 as i32);
}

// source line 970
unsafe extern "C" fn init_reg_dma_vbif(mut cfg: *mut sde_hw_reg_dma) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut hw: *mut sde_hw_blk_reg_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_blk_reg_map);
    let mut clk_client: sde_vbif_clk_client = core::mem::zeroed::<sde_vbif_clk_client>();
    let mut r#priv: *mut msm_drm_private = (((*((*(cfg)).drm_dev)).dev_private) as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (*(r#priv)).kms;
    let mut sde_kms: *mut sde_kms = { {
}
(((((((kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    if (((*((*(cfg)).caps)).clk_ctrl) != ((((18 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[sde error]invalid lutdma clk ctrl type %d\n\0".as_ptr()) as *const u8), (*((*(cfg)).caps)).clk_ctrl) };
        return ((22 as i32)).wrapping_neg();
    }
    hw = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_blk_reg_map);
    if (!(!(hw).is_null())) {
        { {
}
_printk(((b"\x013[sde error]failed to create hw block\n\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    (*(hw)).base_off = (*(cfg)).addr;
    (*(hw)).blk_off = ((*((((&raw const (*((*(cfg)).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset(((0 as i32)) as isize))).base;
    (clk_client).hw = hw;
    (clk_client).clk_ctrl = (*((*(cfg)).caps)).clk_ctrl;
    ((clk_client).ops).setup_clk_force_ctrl = Some(setup_clk_force_ctrl);
    ret = sde_vbif_clk_register(sde_kms, (((&raw mut (clk_client))) as *mut sde_vbif_clk_client));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[sde error]failed to register vbif client %d\n\0".as_ptr()) as *const u8), (*((*(cfg)).caps)).clk_ctrl) };
        kfree(((hw) as *const core::ffi::c_void));
    }
    return ret;
}

// source line 1007
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_v2(mut cfg: *mut sde_hw_reg_dma, mut dpu_idx: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    ret = init_v12(cfg, dpu_idx);
    if (ret) != 0 {
        __drm_err(((b"failed to initialize v12: ret %d\n\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    reg_dma_register_count = (((145 as i32)) as u32);
    reg_dma_ctl0_queue1_cmd0_offset = (((28 as i32)) as u32);
    { let __old = reg_dma_error_clear_mask; let __nv = (__old | ((((524288 as u64)) as u32))); reg_dma_error_clear_mask = __nv; __nv };
    (*((((&raw mut (reg_dma_ctl_queue1_off))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = reg_dma_ctl0_queue1_cmd0_offset;
    {
        i = (2 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((7 as u64)))) { break '__kf_loop_1; }
            (*((((&raw mut (reg_dma_ctl_queue1_off))) as *mut u32)).wrapping_offset((i) as isize)) = (((((((*((((&raw mut (reg_dma_ctl_queue1_off))) as *mut u32)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))) as u64)).wrapping_add((16 as u64)))) as u32);
        }
    }
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (254869263 as u32);
    if ((((((*((((&raw const (*((*(cfg)).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset(((1 as i32)) as isize))).valid) as i32)) == ((1 as i32))) {
        let mut name: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
        let mut base: u32 = ((*((((&raw const (*((*(cfg)).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset(((1 as i32)) as isize))).base;
        snprintf((((&raw mut (name))) as *mut u8), (20u64), ((b"REG_DMA_SB\0".as_ptr()) as *const u8));
        sde_dbg_reg_register_dump_range(((b"reg_dma\0".as_ptr()) as *const u8), (((((&raw mut (name))) as *mut u8)) as *const u8), base, ((base).wrapping_add((((1024 as i32)) as u32))), (*((*(cfg)).caps)).xin_id);
        ((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).ops).last_command_sb = Some(last_cmd_sb_v2);
    }
    if ((((((*((((&raw const (*((*(cfg)).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset(((0 as i32)) as isize))).valid) as i32)) == ((1 as i32))) {
        let mut name: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
        let mut base: u32 = ((*((((&raw const (*((*(cfg)).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset(((0 as i32)) as isize))).base;
        snprintf((((&raw mut (name))) as *mut u8), (20u64), ((b"REG_DMA_DB\0".as_ptr()) as *const u8));
        sde_dbg_reg_register_dump_range(((b"reg_dma\0".as_ptr()) as *const u8), (((((&raw mut (name))) as *mut u8)) as *const u8), base, ((base).wrapping_add((((1024 as i32)) as u32))), (*((*(cfg)).caps)).xin_id);
    }
    if ((*((*(cfg)).caps)).split_vbif_supported) != 0 {
        ret = init_reg_dma_vbif(cfg);
    }
    return ret;
}

// source line 1055
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_v3(mut cfg: *mut sde_hw_reg_dma, mut dpu_idx: u32) -> i32 {
    let mut name: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    ret = init_v2(cfg, dpu_idx);
    if (ret) != 0 {
        __drm_err(((b"failed to initialize v12: ret %d\n\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    reg_dma_register_count = (((28672 as i32)) as u32);
    reg_dma_decode_sel = (((404226324 as i32)) as u32);
    reg_dma_ctl0_queue0_cmd0_offset = (((4096 as i32)) as u32);
    reg_dma_ctl0_queue1_cmd0_offset = (((4096 as i32)) as u32);
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((7 as u64)))) { break '__kf_loop_1; }
            (*((((&raw mut (reg_dma_ctl_queue_off))) as *mut u32)).wrapping_offset((i) as isize)) = ((reg_dma_ctl0_queue0_cmd0_offset).wrapping_mul(((i) as u32)));
            (*((((&raw mut (reg_dma_ctl_queue1_off))) as *mut u32)).wrapping_offset((i) as isize)) = ((((reg_dma_ctl0_queue1_cmd0_offset).wrapping_mul(((i) as u32)))).wrapping_add((((8 as i32)) as u32)));
        }
    }
    if ((*((((&raw const (*((*(cfg)).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset(((0 as i32)) as isize))).valid {
        {
            i = (1 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((7 as u64)))) { break '__kf_loop_2; }
                let mut base: u32 = ((((*((((&raw const (*((*(cfg)).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset(((0 as i32)) as isize))).base).wrapping_add((*((((&raw mut (reg_dma_ctl_queue_off))) as *mut u32)).wrapping_offset((i) as isize))));
                snprintf((((&raw mut (name))) as *mut u8), (20u64), ((b"REG_DMA_DB_CTL%d\0".as_ptr()) as *const u8), i);
                sde_dbg_reg_register_dump_range(((b"reg_dma\0".as_ptr()) as *const u8), (((((&raw mut (name))) as *mut u8)) as *const u8), base, ((base).wrapping_add((((128 as i32)) as u32))), (*((*(cfg)).caps)).xin_id);
            }
        }
    }
    if ((*((((&raw const (*((*(cfg)).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset(((1 as i32)) as isize))).valid {
        {
            i = (1 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((7 as u64)))) { break '__kf_loop_3; }
                let mut base: u32 = ((((*((((&raw const (*((*(cfg)).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset(((1 as i32)) as isize))).base).wrapping_add((*((((&raw mut (reg_dma_ctl_queue_off))) as *mut u32)).wrapping_offset((i) as isize))));
                snprintf((((&raw mut (name))) as *mut u8), (20u64), ((b"REG_DMA_SB_CTL%d\0".as_ptr()) as *const u8), i);
                sde_dbg_reg_register_dump_range(((b"reg_dma\0".as_ptr()) as *const u8), (((((&raw mut (name))) as *mut u8)) as *const u8), base, ((base).wrapping_add((((128 as i32)) as u32))), (*((*(cfg)).caps)).xin_id);
            }
        }
    }
    {
        i = (1 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((7 as i32)))) { break '__kf_loop_4; }
            (*((((((((&raw mut (ctl_trigger_done_mask))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((8 as u64)) as u32);
            (*((((((((&raw mut (ctl_trigger_done_mask))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((16 as u64)) as u32);
            (*((((((((&raw mut (reg_dma_intr_0_status_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((4096 as i32)).wrapping_mul(i))).wrapping_add((68 as i32)))) as u32);
            (*((((((((&raw mut (reg_dma_intr_0_status_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((((4096 as i32)).wrapping_mul(i))).wrapping_add((68 as i32)))) as u32);
            (*((((((((&raw mut (reg_dma_intr_0_clear_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((*((((((((&raw mut (reg_dma_intr_0_status_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add((((4 as i32)) as u32)));
            (*((((((((&raw mut (reg_dma_intr_0_clear_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((*((((((((&raw mut (reg_dma_intr_0_status_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_add((((4 as i32)) as u32)));
            (*((((((((&raw mut (reg_dma_ctl0_reset_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((((4096 as i32)).wrapping_mul(i))).wrapping_add((84 as i32)))) as u32);
            (*((((((((&raw mut (reg_dma_ctl0_reset_offset))) as *mut [u32; 2])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((((((4096 as i32)).wrapping_mul(i))).wrapping_add((84 as i32)))) as u32);
        }
    }
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((20 as i32)) as isize)) = (((((*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((20 as i32)) as isize))) | ((1024 as u32)))) | ((2048 as u32)));
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((21 as i32)) as isize)) = (((((*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((21 as i32)) as isize))) | ((1024 as u32)))) | ((2048 as u32)));
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((22 as i32)) as isize)) = (2147484928 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((23 as i32)) as isize)) = (2147484928 as u32);
    (*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset(((24 as i32)) as isize)) = (2147484928 as u32);
    return (0 as i32);
}

// source line 1119
unsafe extern "C" fn check_support_v1(mut feature: u32, mut blk: u32, mut is_supported: *mut bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(is_supported).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((feature) >= ((((25 as i32)) as u32)))) || (((((blk) as u64)) >= ((4294967296 as u64))))) {
        (*(is_supported)) = ((0 as i32)) != 0;
        return ret;
    }
    (*(is_supported)) = ((if (((blk) & ((*((((&raw mut (v1_supported))) as *mut u32)).wrapping_offset((feature) as isize))))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    return ret;
}

// source line 1138
unsafe extern "C" fn setup_payload_v1(mut cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = validate_dma_cfg(cfg);
    if (!((rc) != 0)) {
        rc = (((*((((&raw mut (validate_dma_op_params))) as *mut Option<unsafe extern "C" fn(*mut sde_reg_dma_setup_ops_cfg) -> i32>)).wrapping_offset(((*(cfg)).ops) as isize))).unwrap_unchecked())(cfg);
    }
    if (!((rc) != 0)) {
        rc = (((*((((&raw mut (write_dma_op_params))) as *mut Option<unsafe extern "C" fn(*mut sde_reg_dma_setup_ops_cfg) -> i32>)).wrapping_offset(((*(cfg)).ops) as isize))).unwrap_unchecked())(cfg);
    }
    return rc;
}

// source line 1154
unsafe extern "C" fn kick_off_v1(mut cfg: *mut sde_reg_dma_kickoff_cfg, mut dpu_idx: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = validate_kick_off_v1(cfg, dpu_idx);
    if (rc) != 0 {
        return rc;
    }
    rc = write_kick_off_v1(cfg, dpu_idx);
    return rc;
}

// source line 1166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reset_v1(mut ctl: *mut sde_hw_ctl) -> i32 {
    let mut hw: sde_hw_blk_reg_map = core::mem::zeroed::<sde_hw_blk_reg_map>();
    let mut val: u32 = 0 as u32;
    let mut i: u32 = (0 as u32);
    let mut k: u32 = (0 as u32);
    if (((!(!(ctl).is_null()))) || ((((*(ctl)).idx) >= ((7 as i32))))) {
        __drm_err(((b"invalid ctl %pK ctl idx %d\n\0".as_ptr()) as *const u8), ctl, (if !(ctl).is_null() { (*(ctl)).idx } else { (0 as i32) }));
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(ctl)).dpu_idx) >= ((((2 as i32)) as u32))) {
        __drm_err(((b"invalid dpu idx %d\n\0".as_ptr()) as *const u8), (*(ctl)).dpu_idx);
        return ((22 as i32)).wrapping_neg();
    }
    {
        k = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
            if !(((k) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            memset((((((&raw mut (hw))) as *mut sde_hw_blk_reg_map)) as *mut core::ffi::c_void), (0 as i32), (32u64));
            '__kf_loop_2: loop {
                '__kf_dw_2: {
                    if ((((((*((((&raw const (*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset(((*(ctl)).dpu_idx) as isize)))).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset((k) as isize))).valid) as i32)) == ((0 as i32))) {
                        break '__kf_loop_2;
                    }
                    (hw).base_off = (*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset(((*(ctl)).dpu_idx) as isize)))).addr;
                    (hw).blk_off = ((*((((&raw const (*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset(((*(ctl)).dpu_idx) as isize)))).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset((k) as isize))).base;
                    (hw).hw_rev = (*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset(((*(ctl)).dpu_idx) as isize)))).caps)).version;
                    (hw).log_mask = (((16384 as i32)) as u32);
                }
                if !(((0 as i32)) != 0) { break '__kf_loop_2; }
            }
            if (((hw).hw_rev) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            sde_reg_write((((&raw mut (hw))) as *mut sde_hw_blk_reg_map), reg_dma_opmode_offset, (((1 as u64)) as u32), ((b"reg_dma_opmode_offset\0".as_ptr()) as *const u8));
            sde_reg_write((((&raw mut (hw))) as *mut sde_hw_blk_reg_map), (*((((((((&raw mut (reg_dma_ctl0_reset_offset))) as *mut [u32; 2])).wrapping_offset(((*(ctl)).idx) as isize))) as *mut u32)).wrapping_offset((k) as isize)), (((1 as u64)) as u32), ((b"reg_dma_ctl0_reset_offset[ctl->idx][k]\0".as_ptr()) as *const u8));
            i = (0 as u32);
            '__kf_loop_3: loop {
                '__kf_dw_3: {
                    udelay((((1000 as i32)) as u64));
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                    val = ((sde_reg_read((((&raw mut (hw))) as *mut sde_hw_blk_reg_map), (*((((((((&raw mut (reg_dma_ctl0_reset_offset))) as *mut [u32; 2])).wrapping_offset(((*(ctl)).idx) as isize))) as *mut u32)).wrapping_offset((k) as isize)))) as u32);
                }
                if !(((((i) < ((((2 as i32)) as u32)))) && ((val) != 0))) { break '__kf_loop_3; }
            }
        }
    }
    return (0 as i32);
}

// source line 1202
unsafe extern "C" fn sde_reg_dma_aspace_cb_locked(mut cb_data: *mut core::ffi::c_void, mut is_detach: bool) {
    let mut dma_buf: *mut sde_reg_dma_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer);
    let mut aspace: *mut msm_gem_address_space = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    let mut iova_aligned: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    if (!(!(cb_data).is_null())) {
        __drm_err(((b"aspace cb called with invalid dma_buf\n\0".as_ptr()) as *const u8));
        return;
    }
    dma_buf = ((cb_data) as *mut sde_reg_dma_buffer);
    aspace = (*(dma_buf)).aspace;
    if is_detach {
        (*(dma_buf)).iova = (0 as u64);
        msm_gem_put_vaddr((*(dma_buf)).buf);
        msm_gem_vunmap((*(dma_buf)).buf, (0 as u32));
    } else {
        rc = msm_gem_get_iova((*(dma_buf)).buf, aspace, (((&raw mut (*(dma_buf)).iova)) as *mut u64));
        if (rc) != 0 {
            __drm_err(((b"failed to get the iova rc %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        (*(dma_buf)).vaddr = msm_gem_get_vaddr((*(dma_buf)).buf);
        if IS_ERR_OR_NULL((((*(dma_buf)).vaddr) as *const core::ffi::c_void)) {
            __drm_err(((b"failed to get va rc %d\n\0".as_ptr()) as *const u8), rc);
            return;
        }
        iova_aligned = (((((((*(dma_buf)).iova).wrapping_add((255 as u64)))) & ((4294967040 as u64)))) as u32);
        offset = ((((((iova_aligned) as u64)).wrapping_sub((*(dma_buf)).iova))) as u32);
        (*(dma_buf)).iova = (((*(dma_buf)).iova).wrapping_add(((offset) as u64)));
        (*(dma_buf)).vaddr = ((((((*(dma_buf)).vaddr) as *mut u8)).wrapping_offset((offset) as isize)) as *mut core::ffi::c_void);
        (*(dma_buf)).next_op_allowed = (((1 as u64)) as u32);
    }
}

// source line 1247
unsafe extern "C" fn alloc_reg_dma_buf_v1(mut size: u32, mut dpu_idx: u32) -> *mut sde_reg_dma_buffer {
    let mut dma_buf: *mut sde_reg_dma_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer);
    let mut iova_aligned: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut rsize: u32 = 0 as u32;
    let mut aspace: *mut msm_gem_address_space = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail: {
        '__lbl_free_gem: {
            '__lbl_free_aspace_cb: {
                '__lbl_put_iova: {
                    dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer);
                    rsize = ((((((size) as u64)).wrapping_add((255 as u64)))) as u32);
                    aspace = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
                    rc = (0 as i32);
                    if (((!((size) != 0))) || ((({ let __a: u64 = ((size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) > ((16383 as u64))))) {
                        __drm_err(((b"invalid buffer size %lu, max %lu\n\0".as_ptr()) as *const u8), { let __a: u64 = ((size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (16383 as u64));
                        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_reg_dma_buffer);
                    }
                    if ((dpu_idx) >= ((((2 as i32)) as u32))) {
                        __drm_err(((b"invalid dpu idx %d\n\0".as_ptr()) as *const u8), dpu_idx);
                        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_reg_dma_buffer);
                    }
                    dma_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_reg_dma_buffer);
                    if (!(!(dma_buf).is_null())) {
                        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_reg_dma_buffer);
                    }
                    (*(dma_buf)).buf = msm_gem_new((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).drm_dev, rsize, (((262144 as i32)) as u32));
                    if IS_ERR_OR_NULL((((*(dma_buf)).buf) as *const core::ffi::c_void)) {
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_fail;
                    }
                    aspace = msm_gem_smmu_address_space_get((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).drm_dev, (0 as u32));
                    if ((__kforge_ptr_err(((aspace) as *const core::ffi::c_void))) == (((((19 as i32)).wrapping_neg()) as i64))) {
                        aspace = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"IOMMU not present, relying on VRAM\n\0".as_ptr()) as *const u8));
                    } else {
                        if IS_ERR_OR_NULL(((aspace) as *const core::ffi::c_void)) {
                            rc = ((__kforge_ptr_err(((aspace) as *const core::ffi::c_void))) as i32);
                            aspace = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
                            __drm_err(((b"failed to get aspace %d\0".as_ptr()) as *const u8), rc);
                            break '__lbl_free_gem;
                        } else {
                            if !(aspace).is_null() {
                                rc = msm_gem_address_space_register_cb(aspace, Some(sde_reg_dma_aspace_cb_locked), ((dma_buf) as *mut core::ffi::c_void));
                                if (rc) != 0 {
                                    __drm_err(((b"failed to register callback %d\0".as_ptr()) as *const u8), rc);
                                    break '__lbl_free_gem;
                                }
                            }
                        }
                    }
                    (*(dma_buf)).aspace = aspace;
                    rc = msm_gem_get_iova((*(dma_buf)).buf, aspace, (((&raw mut (*(dma_buf)).iova)) as *mut u64));
                    if (rc) != 0 {
                        __drm_err(((b"failed to get the iova rc %d\n\0".as_ptr()) as *const u8), rc);
                        break '__lbl_free_aspace_cb;
                    }
                    (*(dma_buf)).vaddr = msm_gem_get_vaddr((*(dma_buf)).buf);
                    if IS_ERR_OR_NULL((((*(dma_buf)).vaddr) as *const core::ffi::c_void)) {
                        __drm_err(((b"failed to get va rc %d\n\0".as_ptr()) as *const u8), rc);
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_put_iova;
                    }
                    (*(dma_buf)).buffer_size = size;
                    iova_aligned = (((((((*(dma_buf)).iova).wrapping_add((255 as u64)))) & ((4294967040 as u64)))) as u32);
                    offset = ((((((iova_aligned) as u64)).wrapping_sub((*(dma_buf)).iova))) as u32);
                    (*(dma_buf)).iova = (((*(dma_buf)).iova).wrapping_add(((offset) as u64)));
                    (*(dma_buf)).vaddr = ((((((*(dma_buf)).vaddr) as *mut u8)).wrapping_offset((offset) as isize)) as *mut core::ffi::c_void);
                    (*(dma_buf)).next_op_allowed = (((1 as u64)) as u32);
                    return dma_buf;
                } // label: put_iova
                msm_gem_put_iova((*(dma_buf)).buf, aspace);
            } // label: free_aspace_cb
            msm_gem_address_space_unregister_cb(aspace, Some(sde_reg_dma_aspace_cb_locked), ((dma_buf) as *mut core::ffi::c_void));
        } // label: free_gem
        mutex_lock((((&raw mut (*((((*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).drm_dev)).dev_private) as *mut msm_drm_private))).struct_mutex)) as *mut mutex));
        msm_gem_free_object((*(dma_buf)).buf);
        mutex_unlock((((&raw mut (*((((*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).drm_dev)).dev_private) as *mut msm_drm_private))).struct_mutex)) as *mut mutex));
    } // label: fail
    kfree(((dma_buf) as *const core::ffi::c_void));
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut sde_reg_dma_buffer);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer)
}

// source line 1336
unsafe extern "C" fn dealloc_reg_dma_v1(mut dma_buf: *mut sde_reg_dma_buffer, mut dpu_idx: u32) -> i32 {
    if (!(!(dma_buf).is_null())) {
        __drm_err(((b"invalid param reg_buf %pK\n\0".as_ptr()) as *const u8), dma_buf);
        return ((22 as i32)).wrapping_neg();
    }
    if ((dpu_idx) >= ((((2 as i32)) as u32))) {
        __drm_err(((b"invalid dpu idx %d\n\0".as_ptr()) as *const u8), dpu_idx);
        return ((22 as i32)).wrapping_neg();
    }
    if !((*(dma_buf)).buf).is_null() {
        msm_gem_put_iova((*(dma_buf)).buf, (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space));
        msm_gem_address_space_unregister_cb((*(dma_buf)).aspace, Some(sde_reg_dma_aspace_cb_locked), ((dma_buf) as *mut core::ffi::c_void));
        mutex_lock((((&raw mut (*((((*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).drm_dev)).dev_private) as *mut msm_drm_private))).struct_mutex)) as *mut mutex));
        msm_gem_free_object((*(dma_buf)).buf);
        mutex_unlock((((&raw mut (*((((*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).drm_dev)).dev_private) as *mut msm_drm_private))).struct_mutex)) as *mut mutex));
    }
    kfree(((dma_buf) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 1361
unsafe extern "C" fn reset_reg_dma_buffer_v1(mut lut_buf: *mut sde_reg_dma_buffer) -> i32 {
    if (!(!(lut_buf).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(lut_buf)).index = (0 as u32);
    (*(lut_buf)).ops_completed = (0 as u32);
    (*(lut_buf)).next_op_allowed = (((1 as u64)) as u32);
    (*(lut_buf)).abs_write_cnt = (0 as u32);
    return (0 as i32);
}

// source line 1373
unsafe extern "C" fn validate_last_cmd(mut cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut remain_len: u32 = 0 as u32;
    let mut write_len: u32 = 0 as u32;
    remain_len = (((*((*(cfg)).dma_buf)).buffer_size).wrapping_sub((*((*(cfg)).dma_buf)).index));
    write_len = (((4u64)) as u32);
    if ((remain_len) < (write_len)) {
        __drm_err(((b"buffer is full sz %d needs %d bytes\n\0".as_ptr()) as *const u8), remain_len, write_len);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1387
unsafe extern "C" fn write_last_cmd(mut cfg: *mut sde_reg_dma_setup_ops_cfg) -> i32 {
    let mut loc: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    loc = ((((((*((*(cfg)).dma_buf)).vaddr) as *mut u8)).wrapping_offset(((*((*(cfg)).dma_buf)).index) as isize)) as *mut u32);
    (*(loc).wrapping_offset(((0 as i32)) as isize)) = reg_dma_decode_sel;
    (*(loc).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
    (*((*(cfg)).dma_buf)).index = (((8 as u64)) as u32);
    (*((*(cfg)).dma_buf)).ops_completed = (((127 as u64)) as u32);
    (*((*(cfg)).dma_buf)).next_op_allowed = (((126 as u64)) as u32);
    return (0 as i32);
}

// source line 1402
unsafe extern "C" fn last_cmd_v1(mut ctl: *mut sde_hw_ctl, mut q: u32, mut mode: u32) -> i32 {
    let mut cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut hw: sde_hw_blk_reg_map = core::mem::zeroed::<sde_hw_blk_reg_map>();
    let mut val: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    if (((((!(!(ctl).is_null()))) || ((((*(ctl)).idx) >= ((7 as i32)))))) || (((q) >= ((((2 as i32)) as u32))))) {
        __drm_err(((b"ctl %pK q %d index %d\n\0".as_ptr()) as *const u8), ctl, q, (if !(ctl).is_null() { (*(ctl)).idx } else { ((1 as i32)).wrapping_neg() }));
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!((*((((((((&raw mut (last_cmd_buf_db))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctl)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctl)).dpu_idx) as isize))).is_null()))) || ((!(((*((*((((((((&raw mut (last_cmd_buf_db))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctl)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctl)).dpu_idx) as isize)))).iova) != 0)))) {
        __drm_err(((b"invalid last cmd buf for idx %d\n\0".as_ptr()) as *const u8), (*(ctl)).idx);
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(ctl)).dpu_idx) >= ((((2 as i32)) as u32))) {
        __drm_err(((b"invalid dpu idx %d\n\0".as_ptr()) as *const u8), (*(ctl)).dpu_idx);
        return ((22 as i32)).wrapping_neg();
    }
    (cfg).dma_buf = (*((((((((&raw mut (last_cmd_buf_db))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctl)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctl)).dpu_idx) as isize));
    reset_reg_dma_buffer_v1((*((((((((&raw mut (last_cmd_buf_db))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctl)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctl)).dpu_idx) as isize)));
    if (validate_last_cmd((((&raw mut (cfg))) as *mut sde_reg_dma_setup_ops_cfg))) != 0 {
        __drm_err(((b"validate buf failed\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (write_last_cmd((((&raw mut (cfg))) as *mut sde_reg_dma_setup_ops_cfg))) != 0 {
        __drm_err(((b"write buf failed\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (kick_off).ctl = ctl;
    (kick_off).queue_select = q;
    (kick_off).trigger_mode = (0 as u32);
    (kick_off).last_command = (((1 as i32)) as u32);
    (kick_off).op = (((1 as i32)) as u32);
    (kick_off).dma_type = (0 as u32);
    (kick_off).dma_buf = (*((((((((&raw mut (last_cmd_buf_db))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctl)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctl)).dpu_idx) as isize));
    (kick_off).feature = (((25 as i32)) as u32);
    rc = kick_off_v1((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctl)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"kick off last cmd failed\n\0".as_ptr()) as *const u8));
        return rc;
    }
    memset((((((&raw mut (hw))) as *mut sde_hw_blk_reg_map)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if ((((((*((((&raw const (*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset(((*(ctl)).dpu_idx) as isize)))).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset(((kick_off).dma_type) as isize))).valid) as i32)) == ((0 as i32))) {
                break '__kf_loop_1;
            }
            (hw).base_off = (*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset(((*(ctl)).dpu_idx) as isize)))).addr;
            (hw).blk_off = ((*((((&raw const (*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset(((*(ctl)).dpu_idx) as isize)))).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset(((kick_off).dma_type) as isize))).base;
            (hw).hw_rev = (*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset(((*(ctl)).dpu_idx) as isize)))).caps)).version;
            (hw).log_mask = (((16384 as i32)) as u32);
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"last_cmd_v1\0".as_ptr()) as *const u8), (1459 as i32), ((-1i128) as i32), (4369 as i32), mode, (*(ctl)).idx, (kick_off).queue_select, (kick_off).dma_type, (kick_off).op, (*(ctl)).dpu_idx, (3235823343 as u32));
    if ((mode) == ((0 as u32))) {
        rc = { let mut __timeout_us: u64 = (((20000 as i32)) as u64);
let mut __sleep_us: u64 = (((10 as i32)) as u64);
let mut __timeout: i64 = ktime_add_us(ktime_get(), __timeout_us);
let mut ___ret: i32 = 0 as i32;
{
    if ((__sleep_us) != ((0 as u64))) {
        {
        }
    }
}
{
    '__kf_loop_102: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((ktime_compare(ktime_get(), __timeout)) > ((0 as i32)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        val = ((sde_reg_read((((&raw mut (hw))) as *mut sde_hw_blk_reg_map), (*((((((((&raw mut (reg_dma_intr_0_status_offset))) as *mut [u32; 2])).wrapping_offset(((*(ctl)).idx) as isize))) as *mut u32)).wrapping_offset((q) as isize)))) as u32);
        if (((val) & ((*((((((((&raw mut (ctl_trigger_done_mask))) as *mut [u32; 2])).wrapping_offset(((*(ctl)).idx) as isize))) as *mut u32)).wrapping_offset((q) as isize))))) != 0 {
            ___ret = (0 as i32);
            break '__kf_loop_102;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_102;
        }
        if (__sleep_us) != 0 {
            usleep_range(((((__sleep_us) >> (((2 as i32)) as u32))).wrapping_add((((1 as i32)) as u64))), __sleep_us);
        }
        cpu_relax();
    }
}
___ret };
        if (rc) != 0 {
            __drm_err(((b"poll wait failed %d val %x mask %x\n\0".as_ptr()) as *const u8), rc, val, (*((((((((&raw mut (ctl_trigger_done_mask))) as *mut [u32; 2])).wrapping_offset(((*(ctl)).idx) as isize))) as *mut u32)).wrapping_offset((q) as isize)));
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"last_cmd_v1\0".as_ptr()) as *const u8), (1477 as i32), ((-1i128) as i32), (8738 as i32), mode, (*(ctl)).dpu_idx, rc, (3235823343 as u32));
    }
    return rc;
}

// source line 1483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn deinit_v1(mut dpu_idx: u32) {
    let mut i: i32 = (0 as i32);
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((7 as i32)))) { break '__kf_loop_1; }
            if !((*((((((((&raw mut (last_cmd_buf_db))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize))).is_null() {
                dealloc_reg_dma_v1((*((((((((&raw mut (last_cmd_buf_db))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize)), dpu_idx);
            }
            (*((((((((&raw mut (last_cmd_buf_db))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer);
            if !((*((((((((&raw mut (last_cmd_buf_sb))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize))).is_null() {
                dealloc_reg_dma_v1((*((((((((&raw mut (last_cmd_buf_sb))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize)), dpu_idx);
            }
            (*((((((((&raw mut (last_cmd_buf_sb))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset((i) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset((dpu_idx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_reg_dma_buffer);
        }
    }
}

// source line 1497
unsafe extern "C" fn dump_regs_v1(mut dpu_idx: u32) {
    let mut i: u32 = (0 as u32);
    let mut k: u32 = (0 as u32);
    let mut val: u32 = 0 as u32;
    let mut hw: sde_hw_blk_reg_map = core::mem::zeroed::<sde_hw_blk_reg_map>();
    if ((dpu_idx) >= ((((2 as i32)) as u32))) {
        __drm_err(((b"invalid dpu idx %d\n\0".as_ptr()) as *const u8), dpu_idx);
        return;
    }
    {
        k = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
            if !(((k) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            memset((((((&raw mut (hw))) as *mut sde_hw_blk_reg_map)) as *mut core::ffi::c_void), (0 as i32), (32u64));
            '__kf_loop_2: loop {
                '__kf_dw_2: {
                    if ((((((*((((&raw const (*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset((k) as isize))).valid) as i32)) == ((0 as i32))) {
                        break '__kf_loop_2;
                    }
                    (hw).base_off = (*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).addr;
                    (hw).blk_off = ((*((((&raw const (*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).caps)).reg_dma_blks)) as *const sde_reg_dma_blk_info)).wrapping_offset((k) as isize))).base;
                    (hw).hw_rev = (*((*((*((((&raw mut (reg_dma))) as *mut *mut sde_hw_reg_dma)).wrapping_offset((dpu_idx) as isize)))).caps)).version;
                    (hw).log_mask = (((16384 as i32)) as u32);
                }
                if !(((0 as i32)) != 0) { break '__kf_loop_2; }
            }
            if (((hw).hw_rev) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            {
                i = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (reg_dma_register_count))) { break '__kf_loop_3; }
                    val = ((sde_reg_read((((&raw mut (hw))) as *mut sde_hw_blk_reg_map), ((((((i) as u64)).wrapping_mul((4u64)))) as u32))) as u32);
                    __drm_err(((b"offset %x val %x\n\0".as_ptr()) as *const u8), ((((((i) as u64)).wrapping_mul((4u64)))) as u32), val);
                }
            }
        }
    }
}

// source line 1523
unsafe extern "C" fn last_cmd_sb_v2(mut ctl: *mut sde_hw_ctl, mut q: u32, mut mode: u32) -> i32 {
    let mut cfg: sde_reg_dma_setup_ops_cfg = core::mem::zeroed::<sde_reg_dma_setup_ops_cfg>();
    let mut kick_off: sde_reg_dma_kickoff_cfg = core::mem::zeroed::<sde_reg_dma_kickoff_cfg>();
    let mut rc: i32 = (0 as i32);
    if (((((!(!(ctl).is_null()))) || ((((*(ctl)).idx) >= ((7 as i32)))))) || (((q) >= ((((2 as i32)) as u32))))) {
        __drm_err(((b"ctl %pK q %d index %d\n\0".as_ptr()) as *const u8), ctl, q, (if !(ctl).is_null() { (*(ctl)).idx } else { ((1 as i32)).wrapping_neg() }));
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!((*((((((((&raw mut (last_cmd_buf_sb))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctl)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctl)).dpu_idx) as isize))).is_null()))) || ((!(((*((*((((((((&raw mut (last_cmd_buf_sb))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctl)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctl)).dpu_idx) as isize)))).iova) != 0)))) {
        __drm_err(((b"invalid last cmd buf for idx %d\n\0".as_ptr()) as *const u8), (*(ctl)).idx);
        return ((22 as i32)).wrapping_neg();
    }
    (cfg).dma_buf = (*((((((((&raw mut (last_cmd_buf_sb))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctl)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctl)).dpu_idx) as isize));
    reset_reg_dma_buffer_v1((*((((((((&raw mut (last_cmd_buf_sb))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctl)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctl)).dpu_idx) as isize)));
    if (validate_last_cmd((((&raw mut (cfg))) as *mut sde_reg_dma_setup_ops_cfg))) != 0 {
        __drm_err(((b"validate buf failed\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (write_last_cmd((((&raw mut (cfg))) as *mut sde_reg_dma_setup_ops_cfg))) != 0 {
        __drm_err(((b"write buf failed\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (kick_off).ctl = ctl;
    (kick_off).trigger_mode = (0 as u32);
    (kick_off).last_command = (((1 as i32)) as u32);
    (kick_off).op = (((1 as i32)) as u32);
    (kick_off).dma_type = (((1 as i32)) as u32);
    (kick_off).queue_select = (((1 as i32)) as u32);
    (kick_off).dma_buf = (*((((((((&raw mut (last_cmd_buf_sb))) as *mut [*mut sde_reg_dma_buffer; 2])).wrapping_offset(((*(ctl)).idx) as isize))) as *mut *mut sde_reg_dma_buffer)).wrapping_offset(((*(ctl)).dpu_idx) as isize));
    (kick_off).feature = (((25 as i32)) as u32);
    rc = kick_off_v1((((&raw mut (kick_off))) as *mut sde_reg_dma_kickoff_cfg), (*(ctl)).dpu_idx);
    if (rc) != 0 {
        __drm_err(((b"kick off last cmd failed\n\0".as_ptr()) as *const u8));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"last_cmd_sb_v2\0".as_ptr()) as *const u8), (1567 as i32), ((-1i128) as i32), (*(ctl)).idx, (kick_off).queue_select, (kick_off).dma_type, (kick_off).op, (*(ctl)).dpu_idx, (3235823343 as u32));
    return rc;
}

