// ===========================================================================
// LAYER 1: Module Core Logic — cam_cdm_util
// Source: qcom/opensource/camera-kernel/drivers/cam_cdm/cam_cdm_util.c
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
    pub static mut CDMCmdHeaderSizes: [u32; 17] = unsafe { { let mut __init: [u32; 17] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((3 as i32)) as u32);
__init[2] = (0 as u32);
__init[3] = (((2 as i32)) as u32);
__init[4] = (((1 as i32)) as u32);
__init[5] = (((2 as i32)) as u32);
__init[6] = (((2 as i32)) as u32);
__init[7] = (((3 as i32)) as u32);
__init[8] = (((1 as i32)) as u32);
__init[9] = (((1 as i32)) as u32);
__init[10] = (((3 as i32)) as u32);
__init[11] = (((3 as i32)) as u32);
__init[12] = (((3 as i32)) as u32);
__init[13] = (((3 as i32)) as u32);
__init[14] = (((3 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut CDM170_ops: cam_cdm_utils_ops = unsafe { { let mut __init: cam_cdm_utils_ops = core::mem::zeroed();
__init.cdm_get_cmd_header_size = Some(cam_cdm_get_cmd_header_size);
__init.cdm_required_size_dmi = Some(cam_cdm_required_size_dmi);
__init.cdm_required_size_reg_continuous = Some(cam_cdm_required_size_reg_continuous);
__init.cdm_required_size_reg_random = Some(cam_cdm_required_size_reg_random);
__init.cdm_required_size_indirect = Some(cam_cdm_required_size_indirect);
__init.cdm_required_size_genirq = Some(cam_cdm_required_size_genirq);
__init.cdm_required_size_wait_event = Some(cam_cdm_required_size_wait_event);
__init.cdm_required_size_changebase = Some(cam_cdm_required_size_changebase);
__init.cdm_required_size_comp_wait = Some(cam_cdm_required_size_comp_wait);
__init.cdm_required_size_clear_comp_event = Some(cam_cdm_required_size_clear_comp_event);
__init.cdm_required_size_prefetch_disable = Some(cam_cdm_required_size_prefetch_disable);
__init.cdm_offsetof_dmi_addr = Some(cam_cdm_offsetof_dmi_addr);
__init.cdm_offsetof_indirect_addr = Some(cam_cdm_offsetof_indirect_addr);
__init.cdm_write_dmi = Some(cam_cdm_write_dmi);
__init.cdm_write_regcontinuous = Some(cam_cdm_write_regcontinuous);
__init.cdm_write_regrandom = Some(cam_cdm_write_regrandom);
__init.cdm_write_indirect = Some(cam_cdm_write_indirect);
__init.cdm_write_genirq = Some(cam_cdm_write_genirq);
__init.cdm_write_wait_event = Some(cam_cdm_write_wait_event);
__init.cdm_write_changebase = Some(cam_cdm_write_changebase);
__init.cdm_write_wait_comp_event = Some(cam_cdm_write_wait_comp_event);
__init.cdm_write_clear_comp_event = Some(cam_cdm_write_clear_comp_event);
__init.cdm_write_wait_prefetch_disable = Some(cam_cdm_write_wait_prefetch_disable);
__init } };
}
use __globals::CDMCmdHeaderSizes;
pub use __globals::CDM170_ops;

// source line 191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_get_cmd_header_size(mut command: u32) -> u32 {
    return (*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset((command) as isize));
}

// source line 196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_required_size_dmi() -> u32 {
    return cam_cdm_get_cmd_header_size((((1 as i32)) as u32));
}

// source line 201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_required_size_reg_continuous(mut numVals: u32) -> u32 {
    if (!((numVals) != 0)) {
        { cam_print_log((3 as i32), (0 as i32), (2 as i32), ((b"cam_cdm_required_size_reg_continuous\0".as_ptr()) as *const u8), (204 as i32), ((b"numVals cant be 0\0".as_ptr()) as *const u8));
 };
        return (0 as u32);
    }
    return ((cam_cdm_get_cmd_header_size((((3 as i32)) as u32))).wrapping_add(numVals));
}

// source line 211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_required_size_reg_random(mut numRegVals: u32) -> u32 {
    return ((cam_cdm_get_cmd_header_size((((4 as i32)) as u32))).wrapping_add((((((2 as i32)) as u32)).wrapping_mul(numRegVals))));
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_required_size_indirect() -> u32 {
    return cam_cdm_get_cmd_header_size((((5 as i32)) as u32));
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_required_size_genirq() -> u32 {
    return cam_cdm_get_cmd_header_size((((6 as i32)) as u32));
}

// source line 227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_required_size_wait_event() -> u32 {
    return cam_cdm_get_cmd_header_size((((7 as i32)) as u32));
}

// source line 232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_required_size_changebase() -> u32 {
    return cam_cdm_get_cmd_header_size((((8 as i32)) as u32));
}

// source line 237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_required_size_comp_wait() -> u32 {
    return cam_cdm_get_cmd_header_size((((12 as i32)) as u32));
}

// source line 242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_required_size_clear_comp_event() -> u32 {
    return cam_cdm_get_cmd_header_size((((13 as i32)) as u32));
}

// source line 247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_required_size_prefetch_disable() -> u32 {
    return cam_cdm_get_cmd_header_size((((14 as i32)) as u32));
}

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_offsetof_dmi_addr() -> u32 {
    return (((4 as u64)) as u32);
}

// source line 257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_offsetof_indirect_addr() -> u32 {
    return (((4 as u64)) as u32);
}

// source line 262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_write_dmi(mut pCmdBuffer: *mut u32, mut dmiCmd: u8, mut DMIAddr: u32, mut DMISel: u8, mut dmiBufferAddr: u32, mut length: u32) -> *mut u32 {
    let mut pHeader: *mut cdm_dmi_cmd = ((pCmdBuffer) as *mut cdm_dmi_cmd);
    cdm_dmi_cmd::__bf_set_cmd(((pHeader) as *mut cdm_dmi_cmd), (((1 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(pHeader)).addr)) as *mut u32, dmiBufferAddr);
    cdm_dmi_cmd::__bf_set_length(((pHeader) as *mut cdm_dmi_cmd), length);
    cdm_dmi_cmd::__bf_set_DMIAddr(((pHeader) as *mut cdm_dmi_cmd), DMIAddr);
    cdm_dmi_cmd::__bf_set_DMISel(((pHeader) as *mut cdm_dmi_cmd), ((DMISel) as u32));
    { let __old = pCmdBuffer; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((1 as i32)) as u32))) as isize); pCmdBuffer = __nv; __nv };
    return pCmdBuffer;
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_write_regcontinuous(mut pCmdBuffer: *mut u32, mut reg: u32, mut numVals: u32, mut pVals: *mut u32) -> *mut u32 {
    let mut i: u32 = 0 as u32;
    let mut pHeader: *mut cdm_regcontinuous_cmd = ((pCmdBuffer) as *mut cdm_regcontinuous_cmd);
    cdm_regcontinuous_cmd::__bf_set_count(((pHeader) as *mut cdm_regcontinuous_cmd), numVals);
    cdm_regcontinuous_cmd::__bf_set_cmd(((pHeader) as *mut cdm_regcontinuous_cmd), (((3 as i32)) as u32));
    cdm_regcontinuous_cmd::__bf_set_reserved0(((pHeader) as *mut cdm_regcontinuous_cmd), (0 as u32));
    cdm_regcontinuous_cmd::__bf_set_reserved1(((pHeader) as *mut cdm_regcontinuous_cmd), (0 as u32));
    cdm_regcontinuous_cmd::__bf_set_offset(((pHeader) as *mut cdm_regcontinuous_cmd), reg);
    { let __old = pCmdBuffer; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((3 as i32)) as u32))) as isize); pCmdBuffer = __nv; __nv };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (numVals))) { break '__kf_loop_1; }
            (*(pCmdBuffer).wrapping_offset((i) as isize)) = (*(pVals).wrapping_offset((i) as isize));
        }
    }
    { let __old = pCmdBuffer; let __nv = __old.wrapping_offset((numVals) as isize); pCmdBuffer = __nv; __nv };
    return pCmdBuffer;
}

// source line 302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_write_regrandom(mut pCmdBuffer: *mut u32, mut numRegVals: u32, mut pRegVals: *mut u32) -> *mut u32 {
    let mut i: u32 = 0 as u32;
    let mut dst: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut src: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut pHeader: *mut cdm_regrandom_cmd = ((pCmdBuffer) as *mut cdm_regrandom_cmd);
    if (!((numRegVals) != 0)) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_write_regrandom\0".as_ptr()) as *const u8), (311 as i32), ((b"Number of reg-val pairs can not be 0\0".as_ptr()) as *const u8));
 };
        return pCmdBuffer;
    }
    cdm_regrandom_cmd::__bf_set_count(((pHeader) as *mut cdm_regrandom_cmd), numRegVals);
    cdm_regrandom_cmd::__bf_set_cmd(((pHeader) as *mut cdm_regrandom_cmd), (((4 as i32)) as u32));
    cdm_regrandom_cmd::__bf_set_reserved(((pHeader) as *mut cdm_regrandom_cmd), (0 as u32));
    { let __old = pCmdBuffer; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((4 as i32)) as u32))) as isize); pCmdBuffer = __nv; __nv };
    dst = pCmdBuffer;
    src = pRegVals;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (numRegVals))) { break '__kf_loop_1; }
            (*({ let __old = dst; let __nv = (__old).wrapping_offset(1); dst = __nv; __old })) = (*({ let __old = src; let __nv = (__old).wrapping_offset(1); src = __nv; __old }));
            (*({ let __old = dst; let __nv = (__old).wrapping_offset(1); dst = __nv; __old })) = (*({ let __old = src; let __nv = (__old).wrapping_offset(1); src = __nv; __old }));
        }
    }
    return dst;
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_write_indirect(mut pCmdBuffer: *mut u32, mut indirectBufAddr: u32, mut length: u32) -> *mut u32 {
    let mut pHeader: *mut cdm_indirect_cmd = ((pCmdBuffer) as *mut cdm_indirect_cmd);
    cdm_indirect_cmd::__bf_set_cmd(((pHeader) as *mut cdm_indirect_cmd), (((5 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(pHeader)).addr)) as *mut u32, indirectBufAddr);
    cdm_indirect_cmd::__bf_set_length(((pHeader) as *mut cdm_indirect_cmd), ((length).wrapping_sub((((1 as i32)) as u32))));
    { let __old = pCmdBuffer; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((5 as i32)) as u32))) as isize); pCmdBuffer = __nv; __nv };
    return pCmdBuffer;
}

// source line 345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_write_genirq(mut pCmdBuffer: *mut u32, mut userdata: u32, mut bit_wr_enable: bool, mut fifo_idx: u32) {
    let mut pHeader: *mut cdm_genirq_cmd = ((pCmdBuffer) as *mut cdm_genirq_cmd);
    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_write_genirq\0".as_ptr()) as *const u8), (351 as i32), ((b"userdata 0x%x, fifo_idx %d\0".as_ptr()) as *const u8), userdata, fifo_idx);
 };
}
 };
    if bit_wr_enable {
        cdm_genirq_cmd::__bf_set_reserved(((pHeader) as *mut cdm_genirq_cmd), ((((fifo_idx) << (((1 as i32)) as u32))) | (((bit_wr_enable) as u32))));
    }
    cdm_genirq_cmd::__bf_set_cmd(((pHeader) as *mut cdm_genirq_cmd), (((6 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(pHeader)).userdata)) as *mut u32, ((userdata) << (((((((8 as i32)) as u32)).wrapping_mul(fifo_idx))) as u32)));
}

// source line 361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_write_wait_event(mut pcmdbuffer: *mut u32, mut iw: u32, mut id: u32, mut mask: u32, mut offset: u32, mut data: u32) -> *mut u32 {
    let mut pheader: *mut cdm_wait_event_cmd = ((pcmdbuffer) as *mut cdm_wait_event_cmd);
    cdm_wait_event_cmd::__bf_set_cmd(((pheader) as *mut cdm_wait_event_cmd), (((7 as i32)) as u32));
    cdm_wait_event_cmd::__bf_set_mask(((pheader) as *mut cdm_wait_event_cmd), mask);
    core::ptr::write_unaligned(((&raw mut (*(pheader)).data)) as *mut u32, data);
    cdm_wait_event_cmd::__bf_set_id(((pheader) as *mut cdm_wait_event_cmd), id);
    cdm_wait_event_cmd::__bf_set_iw(((pheader) as *mut cdm_wait_event_cmd), iw);
    cdm_wait_event_cmd::__bf_set_offset(((pheader) as *mut cdm_wait_event_cmd), offset);
    cdm_wait_event_cmd::__bf_set_iw_reserved(((pheader) as *mut cdm_wait_event_cmd), (0 as u32));
    cdm_wait_event_cmd::__bf_set_offset_reserved(((pheader) as *mut cdm_wait_event_cmd), (0 as u32));
    { let __old = pcmdbuffer; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((7 as i32)) as u32))) as isize); pcmdbuffer = __nv; __nv };
    return pcmdbuffer;
}

// source line 382
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_write_changebase(mut pCmdBuffer: *mut u32, mut base: u32) -> *mut u32 {
    let mut pHeader: *mut cdm_changebase_cmd = ((pCmdBuffer) as *mut cdm_changebase_cmd);
    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_write_changebase\0".as_ptr()) as *const u8), (387 as i32), ((b"Change to base 0x%x\0".as_ptr()) as *const u8), base);
 };
}
 };
    cdm_changebase_cmd::__bf_set_cmd(((pHeader) as *mut cdm_changebase_cmd), (((8 as i32)) as u32));
    cdm_changebase_cmd::__bf_set_base(((pHeader) as *mut cdm_changebase_cmd), base);
    { let __old = pCmdBuffer; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((8 as i32)) as u32))) as isize); pCmdBuffer = __nv; __nv };
    return pCmdBuffer;
}

// source line 396
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_write_wait_comp_event(mut pCmdBuffer: *mut u32, mut mask1: u32, mut mask2: u32) -> *mut u32 {
    let mut pHeader: *mut cdm_wait_comp_event_cmd = ((pCmdBuffer) as *mut cdm_wait_comp_event_cmd);
    cdm_wait_comp_event_cmd::__bf_set_cmd(((pHeader) as *mut cdm_wait_comp_event_cmd), (((12 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(pHeader)).mask1)) as *mut u32, mask1);
    core::ptr::write_unaligned(((&raw mut (*(pHeader)).mask2)) as *mut u32, mask2);
    { let __old = pCmdBuffer; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((12 as i32)) as u32))) as isize); pCmdBuffer = __nv; __nv };
    return pCmdBuffer;
}

// source line 411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_write_clear_comp_event(mut pCmdBuffer: *mut u32, mut mask1: u32, mut mask2: u32) -> *mut u32 {
    let mut pHeader: *mut cdm_clear_comp_event_cmd = ((pCmdBuffer) as *mut cdm_clear_comp_event_cmd);
    cdm_clear_comp_event_cmd::__bf_set_cmd(((pHeader) as *mut cdm_clear_comp_event_cmd), (((13 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(pHeader)).mask1)) as *mut u32, mask1);
    core::ptr::write_unaligned(((&raw mut (*(pHeader)).mask2)) as *mut u32, mask2);
    { let __old = pCmdBuffer; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((13 as i32)) as u32))) as isize); pCmdBuffer = __nv; __nv };
    return pCmdBuffer;
}

// source line 426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_write_wait_prefetch_disable(mut pCmdBuffer: *mut u32, mut id: u32, mut mask1: u32, mut mask2: u32) -> *mut u32 {
    let mut pHeader: *mut cdm_prefetch_disable_event_cmd = ((pCmdBuffer) as *mut cdm_prefetch_disable_event_cmd);
    cdm_prefetch_disable_event_cmd::__bf_set_cmd(((pHeader) as *mut cdm_prefetch_disable_event_cmd), (((14 as i32)) as u32));
    cdm_prefetch_disable_event_cmd::__bf_set_id(((pHeader) as *mut cdm_prefetch_disable_event_cmd), id);
    core::ptr::write_unaligned(((&raw mut (*(pHeader)).mask1)) as *mut u32, mask1);
    core::ptr::write_unaligned(((&raw mut (*(pHeader)).mask2)) as *mut u32, mask2);
    { let __old = pCmdBuffer; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((14 as i32)) as u32))) as isize); pCmdBuffer = __nv; __nv };
    return pCmdBuffer;
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_get_ioremap_from_base(mut hw_base: u32, mut base_array_size: u32, mut base_table: *mut *mut cam_soc_reg_map, mut device_base: *mut *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (base_array_size))) { break '__kf_loop_1; }
            if !((*(base_table).wrapping_offset((i) as isize))).is_null() {
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_get_ioremap_from_base\0".as_ptr()) as *const u8), (482 as i32), ((b"In loop %d ioremap for %x addr=%x\0".as_ptr()) as *const u8), i, (*((*(base_table).wrapping_offset((i) as isize)))).mem_cam_base, hw_base);
 };
}
 };
            }
            if ((!((*(base_table).wrapping_offset((i) as isize))).is_null()) && ((((*((*(base_table).wrapping_offset((i) as isize)))).mem_cam_base) == (hw_base)))) {
                (*(device_base)) = (*((*(base_table).wrapping_offset((i) as isize)))).mem_base;
                ret = (0 as i32);
                break '__kf_loop_1;
            }
        }
    }
    return ret;
}

// source line 494
unsafe extern "C" fn cam_cdm_util_cmd_buf_validation(mut base_addr: *mut core::ffi::c_void, mut base_array_size: u32, mut base_table: *mut *mut cam_soc_reg_map, mut cmd_buf_size: u32, mut buf: *mut core::ffi::c_void, mut size: *mut u64, mut cmd_type: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    if (!(!(base_addr).is_null())) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cmd_buf_validation\0".as_ptr()) as *const u8), (505 as i32), ((b"invalid base address\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (base_array_size))) { break '__kf_loop_1; }
            if ((!((*(base_table).wrapping_offset((i) as isize))).is_null()) && ((((*((*(base_table).wrapping_offset((i) as isize)))).mem_base) == (base_addr)))) {
                (*(size)) = (*((*(base_table).wrapping_offset((i) as isize)))).size;
                break '__kf_loop_1;
            }
        }
    }
    if (((*(size))) == ((0 as u64))) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cmd_buf_validation\0".as_ptr()) as *const u8), (518 as i32), ((b"Could not retrieve ioremap size, address not mapped!\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd_type) as i128) {
        4 => '__kf_sw_2: {
            {
                let mut reg_random: *mut cdm_regrandom_cmd = ((buf) as *mut cdm_regrandom_cmd);
                let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                let mut offset: u32 = 0 as u32;
                if (((!((cdm_regrandom_cmd::__bf_get_count(((reg_random) as *const cdm_regrandom_cmd))) != 0))) || (((((((((cdm_regrandom_cmd::__bf_get_count(((reg_random) as *const cdm_regrandom_cmd))) as u64)).wrapping_mul((8 as u64)))).wrapping_add(((cam_cdm_get_cmd_header_size((((4 as i32)) as u32))) as u64)))) > (((cmd_buf_size) as u64))))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cmd_buf_validation\0".as_ptr()) as *const u8), (531 as i32), ((b"invalid reg_count  %d cmd_buf_size %d\0".as_ptr()) as *const u8), ((cdm_regrandom_cmd::__bf_get_count(((reg_random) as *const cdm_regrandom_cmd))) as i32), cmd_buf_size);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                data = (((buf) as *mut u32)).wrapping_offset((cam_cdm_get_cmd_header_size((((4 as i32)) as u32))) as isize);
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (((cdm_regrandom_cmd::__bf_get_count(((reg_random) as *const cdm_regrandom_cmd))) as i32)))) { break '__kf_loop_3; }
                        offset = (*(data).wrapping_offset(((0 as i32)) as isize));
                        if ((((offset) as u64)) > ((((*(size))).wrapping_sub((4u64))))) {
                            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cmd_buf_validation\0".as_ptr()) as *const u8), (541 as i32), ((b"Offset out of mapped range, size:%llu offset:%u\0".as_ptr()) as *const u8), (*(size)), offset);
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                        { let __old = data; let __nv = __old.wrapping_offset(((2 as i32)) as isize); data = __nv; __nv };
                    }
                }
            }
            break '__kf_sw_2;
        },
        3 => '__kf_sw_2: {
            {
                let mut reg_cont: *mut cdm_regcontinuous_cmd = ((buf) as *mut cdm_regcontinuous_cmd);
                if (((!((cdm_regcontinuous_cmd::__bf_get_count(((reg_cont) as *const cdm_regcontinuous_cmd))) != 0))) || (((((((((cdm_regcontinuous_cmd::__bf_get_count(((reg_cont) as *const cdm_regcontinuous_cmd))) as u64)).wrapping_mul((4u64)))).wrapping_add(((cam_cdm_get_cmd_header_size((((3 as i32)) as u32))) as u64)))) > (((cmd_buf_size) as u64))))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cmd_buf_validation\0".as_ptr()) as *const u8), (556 as i32), ((b"buffer size %d is not sufficient for count%d\0".as_ptr()) as *const u8), cmd_buf_size, ((cdm_regcontinuous_cmd::__bf_get_count(((reg_cont) as *const cdm_regcontinuous_cmd))) as i32));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if ((((((cdm_regcontinuous_cmd::__bf_get_offset(((reg_cont) as *const cdm_regcontinuous_cmd))) as u64)) > ((((*(size))).wrapping_sub((4u64)))))) || (((((((cdm_regcontinuous_cmd::__bf_get_offset(((reg_cont) as *const cdm_regcontinuous_cmd))) as u64)).wrapping_add(((((cdm_regcontinuous_cmd::__bf_get_count(((reg_cont) as *const cdm_regcontinuous_cmd))) as u64)).wrapping_mul((4u64)))))) > ((*(size)))))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cmd_buf_validation\0".as_ptr()) as *const u8), (563 as i32), ((b"Offset out of mapped range! size: %lu, offset: %u\0".as_ptr()) as *const u8), (*(size)), ((cdm_regcontinuous_cmd::__bf_get_offset(((reg_cont) as *const cdm_regcontinuous_cmd))) as i32));
 };
                    return ((22 as i32)).wrapping_neg();
                }
            }
            break '__kf_sw_2;
        },
        116 => '__kf_sw_2: {
            {
                let mut swd_dmi: *mut cdm_dmi_cmd = ((buf) as *mut cdm_dmi_cmd);
                let mut count: u32 = (0 as u32);
                let mut low_off: u32 = (0 as u32);
                let mut high_off: u32 = (0 as u32);
                if ((cmd_buf_size) < (((((cam_cdm_required_size_dmi()).wrapping_add(cdm_dmi_cmd::__bf_get_length(((swd_dmi) as *const cdm_dmi_cmd))))).wrapping_add((((1 as i32)) as u32))))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cmd_buf_validation\0".as_ptr()) as *const u8), (574 as i32), ((b"invalid CDM_SWD_DMI length %d\0".as_ptr()) as *const u8), ((((cdm_dmi_cmd::__bf_get_length(((swd_dmi) as *const cdm_dmi_cmd))) as i32)).wrapping_add((1 as i32))));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                count = (({ let __a: i32 = ((((cdm_dmi_cmd::__bf_get_length(((swd_dmi) as *const cdm_dmi_cmd))) as i32)).wrapping_add((1 as i32))); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                low_off = ((((((cdm_dmi_cmd::__bf_get_DMIAddr(((swd_dmi) as *const cdm_dmi_cmd))) as i32)).wrapping_add((12 as i32)))) as u32);
                high_off = ((((((cdm_dmi_cmd::__bf_get_DMIAddr(((swd_dmi) as *const cdm_dmi_cmd))) as i32)).wrapping_add((8 as i32)))) as u32);
                if ((((((((((low_off) as u64)).wrapping_add(((((count) as u64)).wrapping_mul((8u64)))))).wrapping_sub((4u64)))) > ((*(size))))) || (((((((high_off) as u64)).wrapping_add(((((count) as u64)).wrapping_mul((8u64)))))) > ((*(size)))))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cmd_buf_validation\0".as_ptr()) as *const u8), (586 as i32), ((b"Offset out of mapped range! size:%llu lo_offset:%u hi_offset:%u\0".as_ptr()) as *const u8), (*(size)), low_off, high_off);
 };
                    return ((22 as i32)).wrapping_neg();
                }
            }
            break '__kf_sw_2;
        },
        115 => '__kf_sw_2: {
            {
                let mut swd_dmi: *mut cdm_dmi_cmd = ((buf) as *mut cdm_dmi_cmd);
                let mut count: u32 = (0 as u32);
                let mut low_off: u32 = (0 as u32);
                if ((cmd_buf_size) < (((((cam_cdm_required_size_dmi()).wrapping_add(cdm_dmi_cmd::__bf_get_length(((swd_dmi) as *const cdm_dmi_cmd))))).wrapping_add((((1 as i32)) as u32))))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cmd_buf_validation\0".as_ptr()) as *const u8), (597 as i32), ((b"invalid CDM_SWD_DMI length %d\0".as_ptr()) as *const u8), ((((cdm_dmi_cmd::__bf_get_length(((swd_dmi) as *const cdm_dmi_cmd))) as i32)).wrapping_add((1 as i32))));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                count = (({ let __a: i32 = ((((cdm_dmi_cmd::__bf_get_length(((swd_dmi) as *const cdm_dmi_cmd))) as i32)).wrapping_add((1 as i32))); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                low_off = ((((((cdm_dmi_cmd::__bf_get_DMIAddr(((swd_dmi) as *const cdm_dmi_cmd))) as i32)).wrapping_add((12 as i32)))) as u32);
                if ((((((low_off) as u64)).wrapping_add(((((count) as u64)).wrapping_mul((4u64)))))) > ((*(size)))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cmd_buf_validation\0".as_ptr()) as *const u8), (606 as i32), ((b"Offset out of mapped range! size:%llu lo_offset:%u\0".as_ptr()) as *const u8), (*(size)), low_off);
 };
                    return ((22 as i32)).wrapping_neg();
                }
            }
            break '__kf_sw_2;
        },
        1 => '__kf_sw_2: {
            {
                let mut swd_dmi: *mut cdm_dmi_cmd = ((buf) as *mut cdm_dmi_cmd);
                let mut count: u32 = (0 as u32);
                let mut data_off: u32 = (0 as u32);
                if ((cmd_buf_size) < (((((cam_cdm_required_size_dmi()).wrapping_add(cdm_dmi_cmd::__bf_get_length(((swd_dmi) as *const cdm_dmi_cmd))))).wrapping_add((((1 as i32)) as u32))))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cmd_buf_validation\0".as_ptr()) as *const u8), (617 as i32), ((b"invalid CDM_SWD_DMI length %d\0".as_ptr()) as *const u8), ((((cdm_dmi_cmd::__bf_get_length(((swd_dmi) as *const cdm_dmi_cmd))) as i32)).wrapping_add((1 as i32))));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                count = (({ let __a: i32 = ((((cdm_dmi_cmd::__bf_get_length(((swd_dmi) as *const cdm_dmi_cmd))) as i32)).wrapping_add((1 as i32))); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                data_off = ((((((cdm_dmi_cmd::__bf_get_DMIAddr(((swd_dmi) as *const cdm_dmi_cmd))) as i32)).wrapping_add((8 as i32)))) as u32);
                if ((((((data_off) as u64)).wrapping_add(((((count) as u64)).wrapping_mul((4u64)))))) > ((*(size)))) {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cmd_buf_validation\0".as_ptr()) as *const u8), (626 as i32), ((b"Offset out of mapped range! size:%llu offset:%u\0".as_ptr()) as *const u8), (*(size)), data_off);
 };
                    return ((22 as i32)).wrapping_neg();
                }
            }
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cmd_buf_validation\0".as_ptr()) as *const u8), (633 as i32), ((b"unsupported cdm_cmd_type type 0%x\0".as_ptr()) as *const u8), cmd_type);
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_2;
        },
    }
    return ret;
}

// source line 641
unsafe extern "C" fn cam_cdm_util_reg_cont_write(mut base_addr: *mut core::ffi::c_void, mut cmd_buf: *mut u32, mut cmd_buf_size: u32, mut used_bytes: *mut u32, mut base_array_size: u32, mut base_table: *mut *mut cam_soc_reg_map) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut reg_cont: cdm_regcontinuous_cmd = core::mem::zeroed::<cdm_regcontinuous_cmd>();
    let mut size: u64 = (0 as u64);
    memcpy((((((&raw mut (reg_cont))) as *mut cdm_regcontinuous_cmd)) as *mut core::ffi::c_void), ((cmd_buf) as *const core::ffi::c_void), (8u64));
    rc = cam_cdm_util_cmd_buf_validation(base_addr, base_array_size, base_table, cmd_buf_size, (((((&raw mut (reg_cont))) as *mut cdm_regcontinuous_cmd)) as *mut core::ffi::c_void), (((&raw mut (size))) as *mut u64), (((3 as i32)) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_reg_cont_write\0".as_ptr()) as *const u8), (654 as i32), ((b"Validation failed! rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    data = (cmd_buf).wrapping_offset((cam_cdm_get_cmd_header_size((((3 as i32)) as u32))) as isize);
    cam_io_memcpy((((base_addr) as *mut u8).wrapping_offset((((cdm_regcontinuous_cmd::__bf_get_offset((((&raw mut (reg_cont))) as *const cdm_regcontinuous_cmd))) as i32)) as isize) as *mut core::ffi::c_void), ((data) as *mut core::ffi::c_void), ((((((cdm_regcontinuous_cmd::__bf_get_count((((&raw mut (reg_cont))) as *const cdm_regcontinuous_cmd))) as u64)).wrapping_mul((4u64)))) as u32));
    (*(used_bytes)) = ((((((((cdm_regcontinuous_cmd::__bf_get_count((((&raw mut (reg_cont))) as *const cdm_regcontinuous_cmd))) as u64)).wrapping_mul((4u64)))).wrapping_add((((((((4 as i32)) as u32)).wrapping_mul(cam_cdm_get_cmd_header_size((((3 as i32)) as u32))))) as u64)))) as u32);
    return rc;
}

// source line 668
unsafe extern "C" fn cam_cdm_util_reg_random_write(mut base_addr: *mut core::ffi::c_void, mut cmd_buf: *mut u32, mut cmd_buf_size: u32, mut used_bytes: *mut u32, mut base_array_size: u32, mut base_table: *mut *mut cam_soc_reg_map) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut reg_random: *mut cdm_regrandom_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdm_regrandom_cmd);
    let mut kbuf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut size: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        rc = (0 as i32);
        kbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        size = (0 as u64);
        kbuf = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((cmd_buf_size) as u64), (3264 as u32), ((b"cam_cdm_util_reg_random_write\0".as_ptr()) as *const u8), (678 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((cmd_buf_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((cmd_buf_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } });
        if (!(!(kbuf).is_null())) {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_reg_random_write\0".as_ptr()) as *const u8), (680 as i32), ((b"Mem alloc failed! rc=%d\0".as_ptr()) as *const u8), ((12 as i32)).wrapping_neg());
 };
            return ((12 as i32)).wrapping_neg();
        }
        memcpy(kbuf, ((cmd_buf) as *const core::ffi::c_void), ((cmd_buf_size) as u64));
        rc = cam_cdm_util_cmd_buf_validation(base_addr, base_array_size, base_table, cmd_buf_size, kbuf, (((&raw mut (size))) as *mut u64), (((4 as i32)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_reg_random_write\0".as_ptr()) as *const u8), (688 as i32), ((b"Validation failed! rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_end;
        }
        data = (((kbuf) as *mut u32)).wrapping_offset((cam_cdm_get_cmd_header_size((((4 as i32)) as u32))) as isize);
        reg_random = ((kbuf) as *mut cdm_regrandom_cmd);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((cdm_regrandom_cmd::__bf_get_count(((reg_random) as *const cdm_regrandom_cmd))) as i32)))) { break '__kf_loop_1; }
                { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_util_reg_random_write\0".as_ptr()) as *const u8), (698 as i32), ((b"reg random: offset %pK, value 0x%x\0".as_ptr()) as *const u8), (((base_addr) as *mut u8).wrapping_offset(((*(data).wrapping_offset(((0 as i32)) as isize))) as isize) as *mut core::ffi::c_void), (*(data).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
                cam_io_w((*(data).wrapping_offset(((1 as i32)) as isize)), (((base_addr) as *mut u8).wrapping_offset(((*(data).wrapping_offset(((0 as i32)) as isize))) as isize) as *mut core::ffi::c_void));
                { let __old = data; let __nv = __old.wrapping_offset(((2 as i32)) as isize); data = __nv; __nv };
            }
        }
        (*(used_bytes)) = ((((((((cdm_regrandom_cmd::__bf_get_count(((reg_random) as *const cdm_regrandom_cmd))) as u64)).wrapping_mul((8 as u64)))).wrapping_add((((((((4 as i32)) as u32)).wrapping_mul(cam_cdm_get_cmd_header_size((((4 as i32)) as u32))))) as u64)))) as u32);
    } // label: end
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((kbuf) as *const core::ffi::c_void)); } } else { { kvfree(((kbuf) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 710
unsafe extern "C" fn cam_cdm_util_swd_dmi_write(mut cdm_cmd_type: u32, mut base_addr: *mut core::ffi::c_void, mut cmd_buf: *mut u32, mut cmd_buf_size: u32, mut used_bytes: *mut u32, mut base_array_size: u32, mut base_table: *mut *mut cam_soc_reg_map) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut swd_dmi: cdm_dmi_cmd = core::mem::zeroed::<cdm_dmi_cmd>();
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut size: u64 = (0 as u64);
    memcpy((((((&raw mut (swd_dmi))) as *mut cdm_dmi_cmd)) as *mut core::ffi::c_void), ((cmd_buf) as *const core::ffi::c_void), (12u64));
    rc = cam_cdm_util_cmd_buf_validation(base_addr, base_array_size, base_table, cmd_buf_size, (((((&raw mut (swd_dmi))) as *mut cdm_dmi_cmd)) as *mut core::ffi::c_void), (((&raw mut (size))) as *mut u64), cdm_cmd_type);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_swd_dmi_write\0".as_ptr()) as *const u8), (724 as i32), ((b"Validation failed! rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    data = (cmd_buf).wrapping_offset((cam_cdm_required_size_dmi()) as isize);
    if ((cdm_cmd_type) == ((((116 as i32)) as u32))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ({ let __a: i32 = ((((cdm_dmi_cmd::__bf_get_length((((&raw mut (swd_dmi))) as *const cdm_dmi_cmd))) as i32)).wrapping_add((1 as i32))); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
                cam_io_w_mb((*(data).wrapping_offset(((0 as i32)) as isize)), ((((((base_addr) as *mut u8).wrapping_offset((((cdm_dmi_cmd::__bf_get_DMIAddr((((&raw mut (swd_dmi))) as *const cdm_dmi_cmd))) as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void));
                cam_io_w_mb((*(data).wrapping_offset(((1 as i32)) as isize)), ((((((base_addr) as *mut u8).wrapping_offset((((cdm_dmi_cmd::__bf_get_DMIAddr((((&raw mut (swd_dmi))) as *const cdm_dmi_cmd))) as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void));
                { let __old = data; let __nv = __old.wrapping_offset(((2 as i32)) as isize); data = __nv; __nv };
            }
        }
    } else {
        if ((cdm_cmd_type) == ((((1 as i32)) as u32))) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ({ let __a: i32 = ((((cdm_dmi_cmd::__bf_get_length((((&raw mut (swd_dmi))) as *const cdm_dmi_cmd))) as i32)).wrapping_add((1 as i32))); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_2; }
                    cam_io_w_mb((*(data).wrapping_offset(((0 as i32)) as isize)), ((((((base_addr) as *mut u8).wrapping_offset((((cdm_dmi_cmd::__bf_get_DMIAddr((((&raw mut (swd_dmi))) as *const cdm_dmi_cmd))) as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void));
                    { let __old = data; let __nv = __old.wrapping_offset(((1 as i32)) as isize); data = __nv; __nv };
                }
            }
        } else {
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ({ let __a: i32 = ((((cdm_dmi_cmd::__bf_get_length((((&raw mut (swd_dmi))) as *const cdm_dmi_cmd))) as i32)).wrapping_add((1 as i32))); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_3; }
                    cam_io_w_mb((*(data).wrapping_offset(((0 as i32)) as isize)), ((((((base_addr) as *mut u8).wrapping_offset((((cdm_dmi_cmd::__bf_get_DMIAddr((((&raw mut (swd_dmi))) as *const cdm_dmi_cmd))) as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void));
                    { let __old = data; let __nv = __old.wrapping_offset(((1 as i32)) as isize); data = __nv; __nv };
                }
            }
        }
    }
    (*(used_bytes)) = (((((((((4 as i32)) as u32)).wrapping_mul(cam_cdm_required_size_dmi()))).wrapping_add(cdm_dmi_cmd::__bf_get_length((((&raw mut (swd_dmi))) as *const cdm_dmi_cmd))))).wrapping_add((((1 as i32)) as u32)));
    return rc;
}

// source line 757
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_util_cmd_buf_write(mut current_device_base: *mut *mut core::ffi::c_void, mut cmd_buf: *mut u32, mut cmd_buf_size: u32, mut base_table: *mut *mut cam_soc_reg_map, mut base_array_size: u32, mut bl_tag: u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut cdm_cmd_type: u32 = (0 as u32);
    let mut used_bytes: u32 = (0 as u32);
    '__kf_loop_1: while ((cmd_buf_size) > ((0 as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_util_cmd_buf_write\0".as_ptr()) as *const u8), (767 as i32), ((b"cmd data=%x\0".as_ptr()) as *const u8), (*(cmd_buf)));
 };
}
 };
        cdm_cmd_type = (((*(cmd_buf))) >> (((24 as i32)) as u32));
        match ((cdm_cmd_type) as i128) {
            3 => '__kf_sw_2: {
                {
                    ret = cam_cdm_util_reg_cont_write((*(current_device_base)), cmd_buf, cmd_buf_size, (((&raw mut (used_bytes))) as *mut u32), base_array_size, base_table);
                    if (ret) != 0 {
                        break '__kf_sw_2;
                    }
                    if ((used_bytes) > ((0 as u32))) {
                        { let __old = cmd_buf_size; let __nv = __old.wrapping_sub(used_bytes); cmd_buf_size = __nv; __nv };
                        { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u32 = used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                    }
                }
                break '__kf_sw_2;
            },
            4 => '__kf_sw_2: {
                {
                    ret = cam_cdm_util_reg_random_write((*(current_device_base)), cmd_buf, cmd_buf_size, (((&raw mut (used_bytes))) as *mut u32), base_array_size, base_table);
                    if (ret) != 0 {
                        break '__kf_sw_2;
                    }
                    if ((used_bytes) > ((0 as u32))) {
                        { let __old = cmd_buf_size; let __nv = __old.wrapping_sub(used_bytes); cmd_buf_size = __nv; __nv };
                        { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u32 = used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                    }
                }
                break '__kf_sw_2;
            },
            1 | 115 | 116 => '__kf_sw_2: {
                {
                    if (((*(current_device_base))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cmd_buf_write\0".as_ptr()) as *const u8), (802 as i32), ((b"Got SWI DMI cmd =%d for invalid hw\0".as_ptr()) as *const u8), cdm_cmd_type);
 };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__kf_sw_2;
                    }
                    ret = cam_cdm_util_swd_dmi_write(cdm_cmd_type, (*(current_device_base)), cmd_buf, cmd_buf_size, (((&raw mut (used_bytes))) as *mut u32), base_array_size, base_table);
                    if (ret) != 0 {
                        break '__kf_sw_2;
                    }
                    if ((used_bytes) > ((0 as u32))) {
                        { let __old = cmd_buf_size; let __nv = __old.wrapping_sub(used_bytes); cmd_buf_size = __nv; __nv };
                        { let __old = cmd_buf; let __nv = __old.wrapping_offset(({ let __a: u32 = used_bytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); cmd_buf = __nv; __nv };
                    }
                }
                break '__kf_sw_2;
            },
            8 => '__kf_sw_2: {
                {
                    let mut change_base_cmd: *mut cdm_changebase_cmd = ((cmd_buf) as *mut cdm_changebase_cmd);
                    ret = cam_cdm_get_ioremap_from_base(cdm_changebase_cmd::__bf_get_base(((change_base_cmd) as *const cdm_changebase_cmd)), base_array_size, base_table, current_device_base);
                    if ((ret) != ((0 as i32))) {
                        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cmd_buf_write\0".as_ptr()) as *const u8), (828 as i32), ((b"Get ioremap change base failed %x\0".as_ptr()) as *const u8), ((cdm_changebase_cmd::__bf_get_base(((change_base_cmd) as *const cdm_changebase_cmd))) as i32));
 };
                        break '__kf_sw_2;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((1 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (0 as i32), (4 as i32), ((b"cam_cdm_util_cmd_buf_write\0".as_ptr()) as *const u8), (833 as i32), ((b"Got ioremap for %x addr=%pK\0".as_ptr()) as *const u8), ((cdm_changebase_cmd::__bf_get_base(((change_base_cmd) as *const cdm_changebase_cmd))) as i32), current_device_base);
 };
}
 };
                    { let __old = cmd_buf_size; let __nv = __old.wrapping_sub((((((4 as i32)) as u32)).wrapping_mul(cam_cdm_required_size_changebase()))); cmd_buf_size = __nv; __nv };
                    { let __old = cmd_buf; let __nv = __old.wrapping_offset((cam_cdm_required_size_changebase()) as isize); cmd_buf = __nv; __nv };
                }
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_cmd_buf_write\0".as_ptr()) as *const u8), (841 as i32), ((b"unsupported cdm_cmd_type type 0%x\0".as_ptr()) as *const u8), cdm_cmd_type);
 };
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_sw_2;
            },
        }
        if ((ret) < ((0 as i32))) {
            break '__kf_loop_1;
        }
    }
    return ret;
}

// source line 853
unsafe extern "C" fn cam_cdm_util_dump_dmi_cmd(mut cmd_buf_addr: *mut u32, mut cmd_buf_addr_end: *mut u32) -> i64 {
    let mut ret: i64 = (0 as i64);
    let mut p_dmi_cmd: *mut cdm_dmi_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdm_dmi_cmd);
    let mut temp_ptr: *mut u32 = cmd_buf_addr;
    p_dmi_cmd = ((cmd_buf_addr) as *mut cdm_dmi_cmd);
    { let __old = temp_ptr; let __nv = __old.wrapping_offset(((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize); temp_ptr = __nv; __nv };
    { let __old = ret; let __nv = __old.wrapping_add((((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i64)); ret = __nv; __nv };
    if ((temp_ptr) > (cmd_buf_addr_end)) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_dump_dmi_cmd\0".as_ptr()) as *const u8), (867 as i32), ((b"Invalid cmd start addr:%pK end addr:%pK\0".as_ptr()) as *const u8), temp_ptr, cmd_buf_addr_end);
 };
    }
    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_cdm_util_dump_dmi_cmd\0".as_ptr()) as *const u8), (872 as i32), ((b"DMI: LEN: %u DMIAddr: 0x%X DMISel: 0x%X LUT_addr: 0x%X\0".as_ptr()) as *const u8), ((cdm_dmi_cmd::__bf_get_length(((p_dmi_cmd) as *const cdm_dmi_cmd))) as i32), ((cdm_dmi_cmd::__bf_get_DMIAddr(((p_dmi_cmd) as *const cdm_dmi_cmd))) as i32), ((cdm_dmi_cmd::__bf_get_DMISel(((p_dmi_cmd) as *const cdm_dmi_cmd))) as i32), core::ptr::read_unaligned(((&raw mut (*(p_dmi_cmd)).addr)) as *const u32));
 };
    return ret;
}

// source line 876
unsafe extern "C" fn cam_cdm_util_dump_buff_indirect(mut cmd_buf_addr: *mut u32, mut cmd_buf_addr_end: *mut u32) -> i64 {
    let mut ret: i64 = (0 as i64);
    let mut p_indirect_cmd: *mut cdm_indirect_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdm_indirect_cmd);
    let mut temp_ptr: *mut u32 = cmd_buf_addr;
    p_indirect_cmd = ((cmd_buf_addr) as *mut cdm_indirect_cmd);
    { let __old = temp_ptr; let __nv = __old.wrapping_offset(((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) as isize); temp_ptr = __nv; __nv };
    { let __old = ret; let __nv = __old.wrapping_add((((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) as i64)); ret = __nv; __nv };
    if ((temp_ptr) > (cmd_buf_addr_end)) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_dump_buff_indirect\0".as_ptr()) as *const u8), (890 as i32), ((b"Invalid cmd start addr:%pK end addr:%pK\0".as_ptr()) as *const u8), temp_ptr, cmd_buf_addr_end);
 };
    }
    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_cdm_util_dump_buff_indirect\0".as_ptr()) as *const u8), (894 as i32), ((b"Buff Indirect: LEN: %u addr: 0x%X\0".as_ptr()) as *const u8), ((cdm_indirect_cmd::__bf_get_length(((p_indirect_cmd) as *const cdm_indirect_cmd))) as i32), core::ptr::read_unaligned(((&raw mut (*(p_indirect_cmd)).addr)) as *const u32));
 };
    return ret;
}

// source line 898
unsafe extern "C" fn cam_cdm_util_dump_reg_cont_cmd(mut cmd_buf_addr: *mut u32, mut cmd_buf_addr_end: *mut u32) -> i64 {
    let mut ret: i64 = (0 as i64);
    let mut p_regcont_cmd: *mut cdm_regcontinuous_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdm_regcontinuous_cmd);
    let mut temp_ptr: *mut u32 = cmd_buf_addr;
    let mut i: i32 = (0 as i32);
    p_regcont_cmd = ((temp_ptr) as *mut cdm_regcontinuous_cmd);
    { let __old = temp_ptr; let __nv = __old.wrapping_offset(((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as isize); temp_ptr = __nv; __nv };
    { let __old = ret; let __nv = __old.wrapping_add((((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as i64)); ret = __nv; __nv };
    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_cdm_util_dump_reg_cont_cmd\0".as_ptr()) as *const u8), (911 as i32), ((b"REG_CONT: COUNT: %u OFFSET: 0x%X\0".as_ptr()) as *const u8), ((cdm_regcontinuous_cmd::__bf_get_count(((p_regcont_cmd) as *const cdm_regcontinuous_cmd))) as i32), ((cdm_regcontinuous_cmd::__bf_get_offset(((p_regcont_cmd) as *const cdm_regcontinuous_cmd))) as i32));
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((cdm_regcontinuous_cmd::__bf_get_count(((p_regcont_cmd) as *const cdm_regcontinuous_cmd))) as i32)))) { break '__kf_loop_1; }
            if ((temp_ptr) > (cmd_buf_addr_end)) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_dump_reg_cont_cmd\0".as_ptr()) as *const u8), (917 as i32), ((b"Invalid cmd(%d) start addr:%pK end addr:%pK\0".as_ptr()) as *const u8), i, temp_ptr, cmd_buf_addr_end);
 };
                break '__kf_loop_1;
            }
            { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_cdm_util_dump_reg_cont_cmd\0".as_ptr()) as *const u8), (921 as i32), ((b"DATA_%d: 0x%X\0".as_ptr()) as *const u8), i, (*(temp_ptr)));
 };
            { let __old = temp_ptr; let __nv = (__old).wrapping_offset(1); temp_ptr = __nv; __old };
            { let __old = ret; let __nv = (__old).wrapping_add(1); ret = __nv; __old };
        }
    }
    return ret;
}

// source line 929
unsafe extern "C" fn cam_cdm_util_dump_reg_random_cmd(mut cmd_buf_addr: *mut u32, mut cmd_buf_addr_end: *mut u32) -> i64 {
    let mut p_regrand_cmd: *mut cdm_regrandom_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdm_regrandom_cmd);
    let mut temp_ptr: *mut u32 = cmd_buf_addr;
    let mut ret: i64 = (0 as i64);
    let mut i: i32 = (0 as i32);
    p_regrand_cmd = ((temp_ptr) as *mut cdm_regrandom_cmd);
    { let __old = temp_ptr; let __nv = __old.wrapping_offset(((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as isize); temp_ptr = __nv; __nv };
    { let __old = ret; let __nv = __old.wrapping_add((((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as i64)); ret = __nv; __nv };
    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_cdm_util_dump_reg_random_cmd\0".as_ptr()) as *const u8), (942 as i32), ((b"REG_RAND: COUNT: %u\0".as_ptr()) as *const u8), ((cdm_regrandom_cmd::__bf_get_count(((p_regrand_cmd) as *const cdm_regrandom_cmd))) as i32));
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((cdm_regrandom_cmd::__bf_get_count(((p_regrand_cmd) as *const cdm_regrandom_cmd))) as i32)))) { break '__kf_loop_1; }
            if ((temp_ptr) > (cmd_buf_addr_end)) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_dump_reg_random_cmd\0".as_ptr()) as *const u8), (948 as i32), ((b"Invalid cmd(%d) start addr:%pK end addr:%pK\0".as_ptr()) as *const u8), i, temp_ptr, cmd_buf_addr_end);
 };
                break '__kf_loop_1;
            }
            { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_cdm_util_dump_reg_random_cmd\0".as_ptr()) as *const u8), (953 as i32), ((b"OFFSET_%d: 0x%X DATA_%d: 0x%X\0".as_ptr()) as *const u8), i, (((*(temp_ptr))) & ((((16777215 as i32)) as u32))), i, (*((temp_ptr).wrapping_offset(((1 as i32)) as isize))));
 };
            { let __old = temp_ptr; let __nv = __old.wrapping_offset(((2 as i32)) as isize); temp_ptr = __nv; __nv };
            { let __old = ret; let __nv = __old.wrapping_add((((2 as i32)) as i64)); ret = __nv; __nv };
        }
    }
    return ret;
}

// source line 961
unsafe extern "C" fn cam_cdm_util_dump_gen_irq_cmd(mut cmd_buf_addr: *mut u32) -> i64 {
    let mut ret: i64 = (0 as i64);
    { let __old = ret; let __nv = __old.wrapping_add((((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((6 as i32)) as isize))) as i64)); ret = __nv; __nv };
    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_cdm_util_dump_gen_irq_cmd\0".as_ptr()) as *const u8), (967 as i32), ((b"GEN_IRQ\0".as_ptr()) as *const u8));
 };
    return ret;
}

// source line 972
unsafe extern "C" fn cam_cdm_util_dump_wait_event_cmd(mut cmd_buf_addr: *mut u32) -> i64 {
    let mut ret: i64 = (0 as i64);
    { let __old = ret; let __nv = __old.wrapping_add((((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((7 as i32)) as isize))) as i64)); ret = __nv; __nv };
    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_cdm_util_dump_wait_event_cmd\0".as_ptr()) as *const u8), (978 as i32), ((b"WAIT_EVENT\0".as_ptr()) as *const u8));
 };
    return ret;
}

// source line 983
unsafe extern "C" fn cam_cdm_util_dump_change_base_cmd(mut cmd_buf_addr: *mut u32, mut cmd_buf_addr_end: *mut u32) -> i64 {
    let mut ret: i64 = (0 as i64);
    let mut p_cbase_cmd: *mut cdm_changebase_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdm_changebase_cmd);
    let mut temp_ptr: *mut u32 = cmd_buf_addr;
    if ((temp_ptr) > (cmd_buf_addr_end)) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_dump_change_base_cmd\0".as_ptr()) as *const u8), (993 as i32), ((b"Invalid cmd start addr:%pK end addr:%pK\0".as_ptr()) as *const u8), temp_ptr, cmd_buf_addr_end);
 };
        return (0 as i64);
    }
    p_cbase_cmd = ((temp_ptr) as *mut cdm_changebase_cmd);
    { let __old = temp_ptr; let __nv = __old.wrapping_offset(((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((8 as i32)) as isize))) as isize); temp_ptr = __nv; __nv };
    { let __old = ret; let __nv = __old.wrapping_add((((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((8 as i32)) as isize))) as i64)); ret = __nv; __nv };
    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_cdm_util_dump_change_base_cmd\0".as_ptr()) as *const u8), (1003 as i32), ((b"CHANGE_BASE: 0x%X, curr cmd addr: %pK\0".as_ptr()) as *const u8), ((cdm_changebase_cmd::__bf_get_base(((p_cbase_cmd) as *const cdm_changebase_cmd))) as i32), temp_ptr);
 };
    return ret;
}

// source line 1008
unsafe extern "C" fn cam_cdm_util_dump_comp_wait_event_cmd(mut cmd_buf_addr: *mut u32) -> i64 {
    let mut ret: i64 = (0 as i64);
    { let __old = ret; let __nv = __old.wrapping_add((((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((12 as i32)) as isize))) as i64)); ret = __nv; __nv };
    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_cdm_util_dump_comp_wait_event_cmd\0".as_ptr()) as *const u8), (1014 as i32), ((b"WAIT_EVENT\0".as_ptr()) as *const u8));
 };
    return ret;
}

// source line 1019
unsafe extern "C" fn cam_cdm_util_dump_perf_ctrl_cmd(mut cmd_buf_addr: *mut u32) -> i64 {
    let mut ret: i64 = (0 as i64);
    { let __old = ret; let __nv = __old.wrapping_add((((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((9 as i32)) as isize))) as i64)); ret = __nv; __nv };
    { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_cdm_util_dump_perf_ctrl_cmd\0".as_ptr()) as *const u8), (1025 as i32), ((b"PERF_CTRL\0".as_ptr()) as *const u8));
 };
    return ret;
}

// source line 1030
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_util_validate_cmd_buf(mut cmd_buf_start: *mut u32, mut cmd_buf_end: *mut u32) -> bool {
    let mut buf_now: *mut u32 = cmd_buf_start;
    let mut buf_end: *mut u32 = cmd_buf_end;
    let mut cmd: u32 = (0 as u32);
    let mut i: i32 = (0 as i32);
    let mut p_regcont_cmd: *mut cdm_regcontinuous_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdm_regcontinuous_cmd);
    let mut p_regrand_cmd: *mut cdm_regrandom_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdm_regrandom_cmd);
    if (((!(!(cmd_buf_start).is_null()))) || ((!(!(cmd_buf_end).is_null())))) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_validate_cmd_buf\0".as_ptr()) as *const u8), (1041 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((1 as i32)) != 0;
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            cmd = (*(buf_now));
            cmd = ((cmd) >> (((24 as i32)) as u32));
            match ((cmd) as i128) {
                1 | 10 | 11 => '__kf_sw_2: {
                    if ((buf_now) > (buf_end)) {
                        return ((1 as i32)) != 0;
                    }
                    { let __old = buf_now; let __nv = __old.wrapping_offset(((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    p_regcont_cmd = ((buf_now) as *mut cdm_regcontinuous_cmd);
                    { let __old = buf_now; let __nv = __old.wrapping_offset(((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as isize); buf_now = __nv; __nv };
                    {
                        i = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (((cdm_regcontinuous_cmd::__bf_get_count(((p_regcont_cmd) as *const cdm_regcontinuous_cmd))) as i32)))) { break '__kf_loop_3; }
                            if ((buf_now) > (buf_end)) {
                                return ((1 as i32)) != 0;
                            }
                            { let __old = buf_now; let __nv = (__old).wrapping_offset(1); buf_now = __nv; __old };
                        }
                    }
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    p_regrand_cmd = ((buf_now) as *mut cdm_regrandom_cmd);
                    { let __old = buf_now; let __nv = __old.wrapping_offset(((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as isize); buf_now = __nv; __nv };
                    {
                        i = (0 as i32);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (((cdm_regrandom_cmd::__bf_get_count(((p_regrand_cmd) as *const cdm_regrandom_cmd))) as i32)))) { break '__kf_loop_4; }
                            if ((buf_now) > (buf_end)) {
                                return ((1 as i32)) != 0;
                            }
                            { let __old = buf_now; let __nv = __old.wrapping_offset(((2 as i32)) as isize); buf_now = __nv; __nv };
                        }
                    }
                    break '__kf_sw_2;
                },
                5 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset(((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) as isize); buf_now = __nv; __nv };
                    if ((buf_now) > (buf_end)) {
                        return ((1 as i32)) != 0;
                    }
                    break '__kf_sw_2;
                },
                6 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset(((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((6 as i32)) as isize))) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                7 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset(((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((7 as i32)) as isize))) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                8 => '__kf_sw_2: {
                    if ((buf_now) > (buf_end)) {
                        return ((1 as i32)) != 0;
                    }
                    { let __old = buf_now; let __nv = __old.wrapping_offset(((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((8 as i32)) as isize))) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                9 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset(((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((9 as i32)) as isize))) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                12 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset(((*((((&raw mut (CDMCmdHeaderSizes))) as *mut u32)).wrapping_offset(((12 as i32)) as isize))) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_validate_cmd_buf\0".as_ptr()) as *const u8), (1104 as i32), ((b"Invalid CMD: 0x%x buf 0x%x\0".as_ptr()) as *const u8), cmd, (*(buf_now)));
 };
                    return ((1 as i32)) != 0;
                },
            }
        }
        if !(((buf_now) < (cmd_buf_end))) { break '__kf_loop_1; }
    }
    return ((0 as i32)) != 0;
}

// source line 1112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_util_dump_cmd_buf(mut cmd_buf_start: *mut u32, mut cmd_buf_end: *mut u32) {
    let mut buf_now: *mut u32 = cmd_buf_start;
    let mut buf_end: *mut u32 = cmd_buf_end;
    let mut cmd: u32 = (0 as u32);
    if (((!(!(cmd_buf_start).is_null()))) || ((!(!(cmd_buf_end).is_null())))) {
        { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_dump_cmd_buf\0".as_ptr()) as *const u8), (1120 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return;
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            cmd = (*(buf_now));
            cmd = ((cmd) >> (((24 as i32)) as u32));
            match ((cmd) as i128) {
                1 | 10 | 11 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_util_dump_dmi_cmd(buf_now, buf_end)) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_util_dump_reg_cont_cmd(buf_now, buf_end)) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_util_dump_reg_random_cmd(buf_now, buf_end)) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                5 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_util_dump_buff_indirect(buf_now, buf_end)) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                6 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_util_dump_gen_irq_cmd(buf_now)) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                7 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_util_dump_wait_event_cmd(buf_now)) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                8 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_util_dump_change_base_cmd(buf_now, buf_end)) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                9 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_util_dump_perf_ctrl_cmd(buf_now)) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                12 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_util_dump_comp_wait_event_cmd(buf_now)) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_dump_cmd_buf\0".as_ptr()) as *const u8), (1166 as i32), ((b"Invalid CMD: 0x%x buf 0x%x\0".as_ptr()) as *const u8), cmd, (*(buf_now)));
 };
                    { let __old = buf_now; let __nv = (__old).wrapping_offset(1); buf_now = __nv; __old };
                    break '__kf_sw_2;
                },
            }
        }
        if !(((buf_now) < (cmd_buf_end))) { break '__kf_loop_1; }
    }
}

// source line 1173
unsafe extern "C" fn cam_cdm_util_dump_reg_cont_cmd_v2(mut cmd_buf_addr: *mut u32, mut dump_info: *mut cam_cdm_cmd_buf_dump_info) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut ret: u32 = 0 as u32;
    let mut dst: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut remain_len: u64 = 0 as u64;
    let mut temp_ptr: *mut u32 = cmd_buf_addr;
    let mut addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut start: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut min_len: u32 = 0 as u32;
    let mut p_regcont_cmd: *mut cdm_regcontinuous_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdm_regcontinuous_cmd);
    let mut hdr: *mut cam_cdm_cmd_dump_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_cmd_dump_header);
    p_regcont_cmd = ((temp_ptr) as *mut cdm_regcontinuous_cmd);
    { let __old = temp_ptr; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((3 as i32)) as u32))) as isize); temp_ptr = __nv; __nv };
    ret = cam_cdm_get_cmd_header_size((((3 as i32)) as u32));
    min_len = (((((((((4u64)).wrapping_mul(((cdm_regcontinuous_cmd::__bf_get_count(((p_regcont_cmd) as *const cdm_regcontinuous_cmd))) as u64)))).wrapping_add((144u64)))).wrapping_add((8 as u64)))) as u32);
    remain_len = (((*(dump_info)).dst_max_size).wrapping_sub((*(dump_info)).dst_offset));
    if ((remain_len) < (((min_len) as u64))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_cdm_util_dump_reg_cont_cmd_v2\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (0 as i32), (2 as i32), ((b"cam_cdm_util_dump_reg_cont_cmd_v2\0".as_ptr()) as *const u8), (1199 as i32), ((b"Dump buffer exhaust remain %zu min %u\0".as_ptr()) as *const u8), remain_len, min_len);
 };
 };
        return ret;
    }
    dst = ((((*(dump_info)).dst_start) as *mut u8)).wrapping_offset(((*(dump_info)).dst_offset) as isize);
    hdr = ((dst) as *mut cam_cdm_cmd_dump_header);
    scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"CDM_REG_CONT:\0".as_ptr()) as *const u8));
    (*(hdr)).word_size = (((4u64)) as u32);
    addr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u32);
    start = addr;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = cdm_regcontinuous_cmd::__bf_get_offset(((p_regcont_cmd) as *const cdm_regcontinuous_cmd));
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = cdm_regcontinuous_cmd::__bf_get_count(((p_regcont_cmd) as *const cdm_regcontinuous_cmd));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((cdm_regcontinuous_cmd::__bf_get_count(((p_regcont_cmd) as *const cdm_regcontinuous_cmd))) as i32)))) { break '__kf_loop_1; }
            (*(addr)) = (*(temp_ptr));
            { let __old = temp_ptr; let __nv = (__old).wrapping_offset(1); temp_ptr = __nv; __old };
            { let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old };
            { let __old = ret; let __nv = (__old).wrapping_add(1); ret = __nv; __old };
        }
    }
    (*(hdr)).size = (((((((*(hdr)).word_size) as i64)).wrapping_mul(((((((addr) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)))) as u64);
    { let __lp = ((&raw mut (*(dump_info)).dst_offset)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(hdr)).size).wrapping_add((144u64)))); *__lp = __nv; __nv };
    return ret;
}

// source line 1224
unsafe extern "C" fn cam_cdm_util_dump_reg_random_cmd_v2(mut cmd_buf_addr: *mut u32, mut dump_info: *mut cam_cdm_cmd_buf_dump_info) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut ret: u32 = 0 as u32;
    let mut dst: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut temp_ptr: *mut u32 = cmd_buf_addr;
    let mut addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut start: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut remain_len: u64 = 0 as u64;
    let mut min_len: u32 = 0 as u32;
    let mut p_regrand_cmd: *mut cdm_regrandom_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdm_regrandom_cmd);
    let mut hdr: *mut cam_cdm_cmd_dump_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cdm_cmd_dump_header);
    p_regrand_cmd = ((temp_ptr) as *mut cdm_regrandom_cmd);
    { let __old = temp_ptr; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((4 as i32)) as u32))) as isize); temp_ptr = __nv; __nv };
    ret = cam_cdm_get_cmd_header_size((((4 as i32)) as u32));
    min_len = (((((((((8 as u64)).wrapping_mul(((cdm_regrandom_cmd::__bf_get_count(((p_regrand_cmd) as *const cdm_regrandom_cmd))) as u64)))).wrapping_add((144u64)))).wrapping_add((4u64)))) as u32);
    remain_len = (((*(dump_info)).dst_max_size).wrapping_sub((*(dump_info)).dst_offset));
    if ((remain_len) < (((min_len) as u64))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_cdm_util_dump_reg_random_cmd_v2\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (0 as i32), (2 as i32), ((b"cam_cdm_util_dump_reg_random_cmd_v2\0".as_ptr()) as *const u8), (1249 as i32), ((b"Dump buffer exhaust remain %zu min %u\0".as_ptr()) as *const u8), remain_len, min_len);
 };
 };
        return ret;
    }
    dst = ((((*(dump_info)).dst_start) as *mut u8)).wrapping_offset(((*(dump_info)).dst_offset) as isize);
    hdr = ((dst) as *mut cam_cdm_cmd_dump_header);
    scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"CDM_REG_RANDOM:\0".as_ptr()) as *const u8));
    (*(hdr)).word_size = (((4u64)) as u32);
    addr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u32);
    start = addr;
    (*({ let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old })) = cdm_regrandom_cmd::__bf_get_count(((p_regrand_cmd) as *const cdm_regrandom_cmd));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((cdm_regrandom_cmd::__bf_get_count(((p_regrand_cmd) as *const cdm_regrandom_cmd))) as i32)))) { break '__kf_loop_1; }
            (*(addr).wrapping_offset(((0 as i32)) as isize)) = (((*(temp_ptr).wrapping_offset(((0 as i32)) as isize))) & ((((16777215 as i32)) as u32)));
            (*(addr).wrapping_offset(((1 as i32)) as isize)) = (*(temp_ptr).wrapping_offset(((1 as i32)) as isize));
            { let __old = temp_ptr; let __nv = __old.wrapping_offset(((2 as i32)) as isize); temp_ptr = __nv; __nv };
            { let __old = addr; let __nv = __old.wrapping_offset(((2 as i32)) as isize); addr = __nv; __nv };
            { let __old = ret; let __nv = __old.wrapping_add((((2 as i32)) as u32)); ret = __nv; __nv };
        }
    }
    (*(hdr)).size = (((((((*(hdr)).word_size) as i64)).wrapping_mul(((((((addr) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)))) as u64);
    { let __lp = ((&raw mut (*(dump_info)).dst_offset)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(hdr)).size).wrapping_add((144u64)))); *__lp = __nv; __nv };
    return ret;
}

// source line 1273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cdm_util_dump_cmd_bufs_v2(mut dump_info: *mut cam_cdm_cmd_buf_dump_info) -> i32 {
    let mut cmd: u32 = 0 as u32;
    let mut buf_now: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rc: i32 = (0 as i32);
    if (((((((!(!(dump_info).is_null()))) || ((!(!((*(dump_info)).src_start).is_null()))))) || ((!(!((*(dump_info)).src_end).is_null()))))) || ((!(((*(dump_info)).dst_start) != 0)))) {
        { cam_print_log((3 as i32), (0 as i32), (3 as i32), ((b"cam_cdm_util_dump_cmd_bufs_v2\0".as_ptr()) as *const u8), (1282 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    buf_now = (*(dump_info)).src_start;
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if (((*(dump_info)).dst_offset) >= ((*(dump_info)).dst_max_size)) {
                { cam_print_log((3 as i32), (0 as i32), (2 as i32), ((b"cam_cdm_util_dump_cmd_bufs_v2\0".as_ptr()) as *const u8), (1292 as i32), ((b"Dump overshoot offset %zu size %zu\0".as_ptr()) as *const u8), (*(dump_info)).dst_offset, (*(dump_info)).dst_max_size);
 };
                return ((28 as i32)).wrapping_neg();
            }
            cmd = (*(buf_now));
            cmd = ((cmd) >> (((24 as i32)) as u32));
            match ((cmd) as i128) {
                1 | 10 | 11 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((1 as i32)) as u32))) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_util_dump_reg_cont_cmd_v2(buf_now, dump_info)) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_util_dump_reg_random_cmd_v2(buf_now, dump_info)) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                5 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((5 as i32)) as u32))) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                6 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((6 as i32)) as u32))) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                7 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((7 as i32)) as u32))) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                8 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((8 as i32)) as u32))) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                9 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((9 as i32)) as u32))) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                12 => '__kf_sw_2: {
                    { let __old = buf_now; let __nv = __old.wrapping_offset((cam_cdm_get_cmd_header_size((((12 as i32)) as u32))) as isize); buf_now = __nv; __nv };
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_cdm_util_dump_cmd_bufs_v2\0".as_ptr()) as *const u8), (1337 as i32), ((b"Invalid CMD: 0x%x\0".as_ptr()) as *const u8), cmd);
 };
                    { let __old = buf_now; let __nv = (__old).wrapping_offset(1); buf_now = __nv; __old };
                    break '__kf_sw_2;
                },
            }
        }
        if !(((buf_now) < ((*(dump_info)).src_end))) { break '__kf_loop_1; }
    }
    return rc;
}

