// ===========================================================================
// LAYER 1: Module Core Logic — ftsTest
// Source: qcom/opensource/touch-drivers/st/fts_lib/ftsTest.c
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
    pub static mut tests: TestToDo = unsafe { core::mem::zeroed() };
    pub static mut limit_file: LimitFile = unsafe { core::mem::zeroed() };
}
pub use __globals::tests;
use __globals::limit_file;

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn initTestToDo() -> i32 {
    (limit_file).size = (0 as i32);
    (limit_file).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    sized_strscpy((((&raw mut (limit_file).name)) as *mut u8), ((b" \0".as_ptr()) as *const u8), (((100 as i32)) as u64));
    (tests).MutualRawAdjITO = (1 as i32);
    (tests).MutualRaw = (1 as i32);
    (tests).MutualRawMap = (0 as i32);
    (tests).MutualRawGap = (0 as i32);
    (tests).MutualRawAdj = (0 as i32);
    (tests).MutualRawAdjGap = (0 as i32);
    (tests).MutualRawAdjPeak = (0 as i32);
    (tests).MutualRawLP = (1 as i32);
    (tests).MutualRawGapLP = (0 as i32);
    (tests).MutualRawMapLP = (0 as i32);
    (tests).MutualRawAdjLP = (0 as i32);
    (tests).MutualCx1 = (0 as i32);
    (tests).MutualCx2 = (0 as i32);
    (tests).MutualCx2Adj = (0 as i32);
    (tests).MutualCxTotal = (0 as i32);
    (tests).MutualCxTotalAdj = (0 as i32);
    (tests).MutualCx1LP = (0 as i32);
    (tests).MutualCx2LP = (1 as i32);
    (tests).MutualCx2AdjLP = (1 as i32);
    (tests).MutualCxTotalLP = (0 as i32);
    (tests).MutualCxTotalAdjLP = (0 as i32);
    (tests).MutualKeyRaw = (0 as i32);
    (tests).MutualKeyCx1 = (0 as i32);
    (tests).MutualKeyCx2 = (0 as i32);
    (tests).MutualKeyCxTotal = (0 as i32);
    (tests).SelfForceRaw = (1 as i32);
    (tests).SelfForceRawGap = (0 as i32);
    (tests).SelfForceRawLP = (1 as i32);
    (tests).SelfForceRawGapLP = (0 as i32);
    (tests).SelfForceIx1 = (0 as i32);
    (tests).SelfForceIx2 = (0 as i32);
    (tests).SelfForceIx2Adj = (0 as i32);
    (tests).SelfForceIxTotal = (1 as i32);
    (tests).SelfForceIxTotalAdj = (0 as i32);
    (tests).SelfForceCx1 = (0 as i32);
    (tests).SelfForceCx2 = (0 as i32);
    (tests).SelfForceCx2Adj = (0 as i32);
    (tests).SelfForceCxTotal = (0 as i32);
    (tests).SelfForceCxTotalAdj = (0 as i32);
    (tests).SelfForceIx1LP = (0 as i32);
    (tests).SelfForceIx2LP = (0 as i32);
    (tests).SelfForceIx2AdjLP = (0 as i32);
    (tests).SelfForceIxTotalLP = (1 as i32);
    (tests).SelfForceIxTotalAdjLP = (0 as i32);
    (tests).SelfForceCx1LP = (0 as i32);
    (tests).SelfForceCx2LP = (0 as i32);
    (tests).SelfForceCx2AdjLP = (0 as i32);
    (tests).SelfForceCxTotalLP = (0 as i32);
    (tests).SelfForceCxTotalAdjLP = (0 as i32);
    (tests).SelfSenseRaw = (1 as i32);
    (tests).SelfSenseRawGap = (0 as i32);
    (tests).SelfSenseRawLP = (1 as i32);
    (tests).SelfSenseRawGapLP = (0 as i32);
    (tests).SelfSenseIx1 = (0 as i32);
    (tests).SelfSenseIx2 = (0 as i32);
    (tests).SelfSenseIx2Adj = (0 as i32);
    (tests).SelfSenseIxTotal = (1 as i32);
    (tests).SelfSenseIxTotalAdj = (0 as i32);
    (tests).SelfSenseCx1 = (0 as i32);
    (tests).SelfSenseCx2 = (0 as i32);
    (tests).SelfSenseCx2Adj = (0 as i32);
    (tests).SelfSenseCxTotal = (0 as i32);
    (tests).SelfSenseCxTotalAdj = (0 as i32);
    (tests).SelfSenseIx1LP = (0 as i32);
    (tests).SelfSenseIx2LP = (0 as i32);
    (tests).SelfSenseIx2AdjLP = (0 as i32);
    (tests).SelfSenseIxTotalLP = (1 as i32);
    (tests).SelfSenseIxTotalAdjLP = (0 as i32);
    (tests).SelfSenseCx1LP = (0 as i32);
    (tests).SelfSenseCx2LP = (0 as i32);
    (tests).SelfSenseCx2AdjLP = (0 as i32);
    (tests).SelfSenseCxTotalLP = (0 as i32);
    (tests).SelfSenseCxTotalAdjLP = (0 as i32);
    return (0 as i32);
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn computeAdjHoriz(mut data: *mut i8, mut row: i32, mut column: i32, mut result: *mut *mut u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut size: i32 = ((row).wrapping_mul(((column).wrapping_sub((1 as i32)))));
    if ((column) < ((2 as i32))) {
        logError((1 as i32), ((b"%s computeAdjHoriz: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    (*(result)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (((*(result))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        logError((1 as i32), ((b"%s computeAdjHoriz: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483649 as u32)) as i32));
        return (((2147483649 as u32)) as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            {
                j = (1 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    (*(((*(result))).wrapping_offset((((((i).wrapping_mul(((column).wrapping_sub((1 as i32)))))).wrapping_add(((j).wrapping_sub((1 as i32)))))) as isize))) = (({ let mut __x: i32 = (((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)).wrapping_sub((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(((j).wrapping_sub((1 as i32)))))) as isize))) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u8);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn computeAdjHorizTotal(mut data: *mut i16, mut row: i32, mut column: i32, mut result: *mut *mut u16) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut size: i32 = ((row).wrapping_mul(((column).wrapping_sub((1 as i32)))));
    if ((column) < ((2 as i32))) {
        logError((1 as i32), ((b"%s computeAdjHorizTotal: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    (*(result)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((size) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((size) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u16);
    if (((*(result))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        logError((1 as i32), ((b"%s computeAdjHorizTotal: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483649 as u32)) as i32));
        return (((2147483649 as u32)) as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            {
                j = (1 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    (*(((*(result))).wrapping_offset((((((i).wrapping_mul(((column).wrapping_sub((1 as i32)))))).wrapping_add(((j).wrapping_sub((1 as i32)))))) as isize))) = (({ let mut __x: i32 = (((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)).wrapping_sub((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(((j).wrapping_sub((1 as i32)))))) as isize))) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u16);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn computeAdjVert(mut data: *mut i8, mut row: i32, mut column: i32, mut result: *mut *mut u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut size: i32 = ((((row).wrapping_sub((1 as i32)))).wrapping_mul(column));
    if ((row) < ((2 as i32))) {
        logError((1 as i32), ((b"%s computeAdjVert: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    (*(result)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (((*(result))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        logError((1 as i32), ((b"%s computeAdjVert: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483649 as u32)) as i32));
        return (((2147483649 as u32)) as i32);
    }
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    (*(((*(result))).wrapping_offset((((((((i).wrapping_sub((1 as i32)))).wrapping_mul(column))).wrapping_add(j))) as isize))) = (({ let mut __x: i32 = (((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)).wrapping_sub((((*(data).wrapping_offset((((((((i).wrapping_sub((1 as i32)))).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u8);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 415
#[unsafe(no_mangle)]
pub unsafe extern "C" fn computeAdjVertTotal(mut data: *mut i16, mut row: i32, mut column: i32, mut result: *mut *mut u16) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut size: i32 = ((((row).wrapping_sub((1 as i32)))).wrapping_mul(column));
    if ((row) < ((2 as i32))) {
        logError((1 as i32), ((b"%s computeAdjVertTotal: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    (*(result)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((size) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((size) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u16);
    if (((*(result))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        logError((1 as i32), ((b"%s computeAdjVertTotal: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483649 as u32)) as i32));
        return (((2147483649 as u32)) as i32);
    }
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    (*(((*(result))).wrapping_offset((((((((i).wrapping_sub((1 as i32)))).wrapping_mul(column))).wrapping_add(j))) as isize))) = (({ let mut __x: i32 = (((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)).wrapping_sub((((*(data).wrapping_offset((((((((i).wrapping_sub((1 as i32)))).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u16);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn computeAdjHorizFromU(mut data: *mut u8, mut row: i32, mut column: i32, mut result: *mut *mut u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut size: i32 = ((row).wrapping_mul(((column).wrapping_sub((1 as i32)))));
    if ((column) < ((2 as i32))) {
        logError((1 as i32), ((b"%s computeAdjHoriz: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    (*(result)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (((*(result))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        logError((1 as i32), ((b"%s computeAdjHoriz: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483649 as u32)) as i32));
        return (((2147483649 as u32)) as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            {
                j = (1 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    (*(((*(result))).wrapping_offset((((((i).wrapping_mul(((column).wrapping_sub((1 as i32)))))).wrapping_add(((j).wrapping_sub((1 as i32)))))) as isize))) = (({ let mut __x: i32 = (((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)).wrapping_sub((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(((j).wrapping_sub((1 as i32)))))) as isize))) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u8);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 497
#[unsafe(no_mangle)]
pub unsafe extern "C" fn computeAdjHorizTotalFromU(mut data: *mut u16, mut row: i32, mut column: i32, mut result: *mut *mut u16) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut size: i32 = ((row).wrapping_mul(((column).wrapping_sub((1 as i32)))));
    if ((column) < ((2 as i32))) {
        logError((1 as i32), ((b"%s computeAdjHorizTotal: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    (*(result)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((size) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((size) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u16);
    if (((*(result))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        logError((1 as i32), ((b"%s computeAdjHorizTotal: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483649 as u32)) as i32));
        return (((2147483649 as u32)) as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            {
                j = (1 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    (*(((*(result))).wrapping_offset((((((i).wrapping_mul(((column).wrapping_sub((1 as i32)))))).wrapping_add(((j).wrapping_sub((1 as i32)))))) as isize))) = (({ let mut __x: i32 = (((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)).wrapping_sub((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(((j).wrapping_sub((1 as i32)))))) as isize))) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u16);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn computeAdjVertFromU(mut data: *mut u8, mut row: i32, mut column: i32, mut result: *mut *mut u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut size: i32 = ((((row).wrapping_sub((1 as i32)))).wrapping_mul(column));
    if ((row) < ((2 as i32))) {
        logError((1 as i32), ((b"%s computeAdjVert: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    (*(result)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (((*(result))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        logError((1 as i32), ((b"%s computeAdjVert: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483649 as u32)) as i32));
        return (((2147483649 as u32)) as i32);
    }
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    (*(((*(result))).wrapping_offset((((((((i).wrapping_sub((1 as i32)))).wrapping_mul(column))).wrapping_add(j))) as isize))) = (({ let mut __x: i32 = (((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)).wrapping_sub((((*(data).wrapping_offset((((((((i).wrapping_sub((1 as i32)))).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u8);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn computeAdjVertTotalFromU(mut data: *mut u16, mut row: i32, mut column: i32, mut result: *mut *mut u16) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut size: i32 = ((((row).wrapping_sub((1 as i32)))).wrapping_mul(column));
    if ((row) < ((2 as i32))) {
        logError((1 as i32), ((b"%s computeAdjVertTotal: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    (*(result)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((size) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((size) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u16);
    if (((*(result))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        logError((1 as i32), ((b"%s computeAdjVertTotal: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483649 as u32)) as i32));
        return (((2147483649 as u32)) as i32);
    }
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    (*(((*(result))).wrapping_offset((((((((i).wrapping_sub((1 as i32)))).wrapping_mul(column))).wrapping_add(j))) as isize))) = (({ let mut __x: i32 = (((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)).wrapping_sub((((*(data).wrapping_offset((((((((i).wrapping_sub((1 as i32)))).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)));
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u16);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 619
#[unsafe(no_mangle)]
pub unsafe extern "C" fn checkLimitsMinMax(mut data: *mut i16, mut row: i32, mut column: i32, mut min: i32, mut max: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut count: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    if (((((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)) < (min))) || ((((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)) > (max)))) {
                        logError((1 as i32), ((b"%s checkLimitsMinMax: Node[%d,%d] = %d exceed limit [%d, %d]\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), i, j, (((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32), min, max);
                        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                    }
                }
            }
        }
    }
    return count;
}

// source line 651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn checkLimitsGap(mut data: *mut i16, mut row: i32, mut column: i32, mut threshold: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut min_node: i32 = 0 as i32;
    let mut max_node: i32 = 0 as i32;
    if ((((row) == ((0 as i32)))) || (((column) == ((0 as i32))))) {
        logError((1 as i32), ((b"%s checkLimitsGap: invalid number of rows = %d or columns = %d  ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), row, column, (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    min_node = (((*(data).wrapping_offset(((0 as i32)) as isize))) as i32);
    max_node = (((*(data).wrapping_offset(((0 as i32)) as isize))) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    if (((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)) < (min_node)) {
                        min_node = (((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32);
                    } else {
                        if (((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)) > (max_node)) {
                            max_node = (((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32);
                        }
                    }
                }
            }
        }
    }
    if ((((max_node).wrapping_sub(min_node))) > (threshold)) {
        logError((1 as i32), ((b"%s checkLimitsGap: GAP = %d exceed limit  %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((max_node).wrapping_sub(min_node)), threshold);
        return (((2147876864 as u32)) as i32);
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 701
#[unsafe(no_mangle)]
pub unsafe extern "C" fn checkLimitsGapOffsets(mut data: *mut i16, mut row: i32, mut column: i32, mut threshold: i32, mut row_start: i32, mut column_start: i32, mut row_end: i32, mut column_end: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut min_node: i32 = 0 as i32;
    let mut max_node: i32 = 0 as i32;
    if ((((row) == ((0 as i32)))) || (((column) == ((0 as i32))))) {
        logError((1 as i32), ((b"%s checkLimitsGap: invalid number of rows = %d or columns = %d  ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), row, column, (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    min_node = (((*(data).wrapping_offset((((((row_start).wrapping_mul(column))).wrapping_add(column_start))) as isize))) as i32);
    max_node = (((*(data).wrapping_offset((((((row_start).wrapping_mul(column))).wrapping_add(column_start))) as isize))) as i32);
    {
        i = row_start;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((row).wrapping_sub(row_end))))) { break '__kf_loop_1; }
            {
                j = column_start;
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (((column).wrapping_sub(column_end))))) { break '__kf_loop_2; }
                    if (((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)) < (min_node)) {
                        min_node = (((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32);
                    } else {
                        if (((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)) > (max_node)) {
                            max_node = (((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32);
                        }
                    }
                }
            }
        }
    }
    if ((((max_node).wrapping_sub(min_node))) > (threshold)) {
        logError((1 as i32), ((b"%s checkLimitsGap: GAP = %d exceed limit  %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((max_node).wrapping_sub(min_node)), threshold);
        return (((2147876864 as u32)) as i32);
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 749
#[unsafe(no_mangle)]
pub unsafe extern "C" fn checkLimitsMap(mut data: *mut i8, mut row: i32, mut column: i32, mut min: *mut i32, mut max: *mut i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut count: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    if (((((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)) < ((*(min).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))))) || ((((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)) > ((*(max).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize)))))) {
                        logError((1 as i32), ((b"%s checkLimitsMap: Node[%d,%d] = %d exceed limit [%d, %d]\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), i, j, (((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32), (*(min).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize)), (*(max).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize)));
                        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                    }
                }
            }
        }
    }
    return count;
}

// source line 786
#[unsafe(no_mangle)]
pub unsafe extern "C" fn checkLimitsMapTotal(mut data: *mut i16, mut row: i32, mut column: i32, mut min: *mut i32, mut max: *mut i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut count: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    if (((((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)) < ((*(min).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))))) || ((((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)) > ((*(max).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize)))))) {
                        logError((1 as i32), ((b"%s checkLimitsMapTotal: Node[%d,%d] = %d exceed limit [%d, %d]\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), i, j, (((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32), (*(min).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize)), (*(max).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize)));
                        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                    }
                }
            }
        }
    }
    return count;
}

// source line 823
#[unsafe(no_mangle)]
pub unsafe extern "C" fn checkLimitsMapFromU(mut data: *mut u8, mut row: i32, mut column: i32, mut min: *mut i32, mut max: *mut i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut count: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    if (((((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)) < ((*(min).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))))) || ((((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)) > ((*(max).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize)))))) {
                        logError((1 as i32), ((b"%s checkLimitsMap: Node[%d,%d] = %d exceed limit [%d, %d]\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), i, j, (((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32), (*(min).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize)), (*(max).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize)));
                        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                    }
                }
            }
        }
    }
    return count;
}

// source line 860
#[unsafe(no_mangle)]
pub unsafe extern "C" fn checkLimitsMapTotalFromU(mut data: *mut u16, mut row: i32, mut column: i32, mut min: *mut i32, mut max: *mut i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut count: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    if (((((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)) < ((*(min).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))))) || ((((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)) > ((*(max).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize)))))) {
                        logError((1 as i32), ((b"%s checkLimitsMapTotal: Node[%d,%d] = %d exceed limit [%d, %d]\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), i, j, (((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32), (*(min).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize)), (*(max).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize)));
                        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                    }
                }
            }
        }
    }
    return count;
}

// source line 895
#[unsafe(no_mangle)]
pub unsafe extern "C" fn checkLimitsMapAdj(mut data: *mut u8, mut row: i32, mut column: i32, mut max: *mut i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut count: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    if (((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)) > ((*(max).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize)))) {
                        logError((1 as i32), ((b"%s checkLimitsMapAdj: Node[%d,%d] = %d exceed limit > %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), i, j, (((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32), (*(max).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize)));
                        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                    }
                }
            }
        }
    }
    return count;
}

// source line 929
#[unsafe(no_mangle)]
pub unsafe extern "C" fn checkLimitsMapAdjTotal(mut data: *mut u16, mut row: i32, mut column: i32, mut max: *mut i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut count: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (row))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (column))) { break '__kf_loop_2; }
                    if (((((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32)) > ((*(max).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize)))) {
                        logError((1 as i32), ((b"%s checkLimitsMapAdjTotal: Node[%d,%d] = %d exceed limit > %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), i, j, (((*(data).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize))) as i32), (*(max).wrapping_offset((((((i).wrapping_mul(column))).wrapping_add(j))) as isize)));
                        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                    }
                }
            }
        }
    }
    return count;
}

// source line 959
#[unsafe(no_mangle)]
pub unsafe extern "C" fn production_test_ito(mut info: *mut fts_ts_info, mut path_limits: *mut u8, mut todo: *mut TestToDo) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut sett: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut msRawFrame: MutualSenseFrame = core::mem::zeroed::<MutualSenseFrame>();
    let mut thresholds: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut adj: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut trows: i32 = 0 as i32;
    let mut tcolumns: i32 = 0 as i32;
    '__lbl_ERROR: {
        res = (0 as i32);
        sett = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (0 as u8);
__init };
        thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
        adj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
        (msRawFrame).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
        logError((0 as i32), ((b"%s ITO Production test is starting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        res = fts_system_reset(info);
        if ((res) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"production_test_ito\0".as_ptr()) as *const u8), (((2197815296 as u32)) as i32));
            return ((res) | ((((2197815296 as u32)) as i32)));
        }
        (*((((&raw mut (sett))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u8);
        logError((0 as i32), ((b"%s Trimming Ioff...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        res = writeSysCmd(info, (((8 as i32)) as u8), (((&raw mut (sett))) as *mut u8), (2 as i32));
        if ((res) < ((0 as i32))) {
            logError((1 as i32), ((b"%s production_test_ito: Trimm Ioff ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((res) | ((((2197815296 as u32)) as i32))));
            return ((res) | ((((2197815296 as u32)) as i32)));
        }
        (*((((&raw mut (sett))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((255 as i32)) as u8);
        (*((((&raw mut (sett))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((255 as i32)) as u8);
        logError((0 as i32), ((b"%s ITO Check command sent...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        res = writeSysCmd(info, (((4 as i32)) as u8), (((&raw mut (sett))) as *mut u8), (2 as i32));
        if ((res) < ((0 as i32))) {
            logError((1 as i32), ((b"%s production_test_ito: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((res) | ((((2197815296 as u32)) as i32))));
            return ((res) | ((((2197815296 as u32)) as i32)));
        }
        logError((0 as i32), ((b"%s ITO Command = OK!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        logError((0 as i32), ((b"%s MS RAW ITO ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        if (((*(todo)).MutualRawAdjITO) == ((1 as i32))) {
            logError((0 as i32), ((b"%s Collecting MS Raw data...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            { let __old = res; let __nv = (__old | (getMSFrame3(info, (0 as u32), (((&raw mut (msRawFrame))) as *mut MutualSenseFrame)))); res = __nv; __nv };
            if ((res) < ((0 as i32))) {
                logError((1 as i32), ((b"%s %s: getMSFrame failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"production_test_ito\0".as_ptr()) as *const u8), (((2197815296 as u32)) as i32));
                break '__lbl_ERROR;
            }
            logError((0 as i32), ((b"%s MS RAW ITO ADJ HORIZONTAL TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            res = computeAdjHorizTotal((msRawFrame).node_data, ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node, (((&raw mut (adj))) as *mut *mut u16));
            if ((res) < ((0 as i32))) {
                logError((1 as i32), ((b"%s %s: computeAdjHoriz failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"production_test_ito\0".as_ptr()) as *const u8), (((2197815296 as u32)) as i32));
                break '__lbl_ERROR;
            }
            res = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_RAW_ITO_DATA_ADJ_HORIZONTAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
            if ((((res) < ((0 as i32)))) || (((((trows) != (((msRawFrame).header).force_node))) || (((tcolumns) != (((((msRawFrame).header).sense_node).wrapping_sub((1 as i32))))))))) {
                logError((1 as i32), ((b"%s %s: parseProductionTestLimits MS_RAW_ITO_ADJH failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"production_test_ito\0".as_ptr()) as *const u8), (((2164260864 as u32)) as i32));
                break '__lbl_ERROR;
            }
            res = checkLimitsMapAdjTotal(adj, ((msRawFrame).header).force_node, ((((msRawFrame).header).sense_node).wrapping_sub((1 as i32))), thresholds);
            if ((res) != ((0 as i32))) {
                logError((1 as i32), ((b"%s production_test_data: checkLimitsAdj MS RAW ITO ADJH failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
                logError((0 as i32), ((b"%s MS RAW ITO ADJ HORIZONTAL TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                print_frame_short(((b"MS Raw ITO frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((msRawFrame).node_data, (msRawFrame).node_data_size, ((msRawFrame).header).sense_node), ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node);
                res = (((2197815296 as u32)) as i32);
                break '__lbl_ERROR;
            } else {
                logError((0 as i32), ((b"%s MS RAW ITO ADJ HORIZONTAL TEST:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            kfree(((thresholds) as *const core::ffi::c_void));
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            kfree(((adj) as *const core::ffi::c_void));
            adj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
            logError((0 as i32), ((b"%s MS RAW ITO ADJ VERTICAL TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            res = computeAdjVertTotal((msRawFrame).node_data, ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node, (((&raw mut (adj))) as *mut *mut u16));
            if ((res) < ((0 as i32))) {
                logError((1 as i32), ((b"%s %s: computeAdjVert failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"production_test_ito\0".as_ptr()) as *const u8), (((2197815296 as u32)) as i32));
                break '__lbl_ERROR;
            }
            res = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_RAW_ITO_DATA_ADJ_VERTICAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
            if ((((res) < ((0 as i32)))) || (((((trows) != (((((msRawFrame).header).force_node).wrapping_sub((1 as i32)))))) || (((tcolumns) != (((msRawFrame).header).sense_node)))))) {
                logError((1 as i32), ((b"%s %s: parseProductionTestLimits MS_RAW_ITO_ADJV failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"production_test_ito\0".as_ptr()) as *const u8), (((2197815296 as u32)) as i32));
                break '__lbl_ERROR;
            }
            res = checkLimitsMapAdjTotal(adj, ((((msRawFrame).header).force_node).wrapping_sub((1 as i32))), ((msRawFrame).header).sense_node, thresholds);
            if ((res) != ((0 as i32))) {
                logError((1 as i32), ((b"%s %s: checkLimitsAdj MS RAW ITO ADJV failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"production_test_ito\0".as_ptr()) as *const u8), res);
                logError((0 as i32), ((b"%s MS RAW ITO ADJ VERTICAL TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                print_frame_short(((b"MS Raw ITO frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((msRawFrame).node_data, (msRawFrame).node_data_size, ((msRawFrame).header).sense_node), ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node);
                res = (((2197815296 as u32)) as i32);
                break '__lbl_ERROR;
            } else {
                logError((0 as i32), ((b"%s MS RAW ITO ADJ VERTICAL TEST:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            kfree(((thresholds) as *const core::ffi::c_void));
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            kfree(((adj) as *const core::ffi::c_void));
            adj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
        } else {
            logError((0 as i32), ((b"%s MS RAW ITO ADJ TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        }
    } // label: ERROR
    if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds) as *const core::ffi::c_void));
    }
    if ((adj) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        kfree(((adj) as *const core::ffi::c_void));
    }
    if (((msRawFrame).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        kfree((((msRawFrame).node_data) as *const core::ffi::c_void));
    }
    freeLimitsFile((((&raw mut (limit_file))) as *mut LimitFile));
    { let __old = res; let __nv = (__old | (fts_system_reset(info))); res = __nv; __nv };
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s production_test_ito: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2197815296 as u32)) as i32));
        res = ((res) | ((((2197815296 as u32)) as i32)));
    }
    return res;
    0 as i32
}

// source line 1150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn production_test_initialization(mut info: *mut fts_ts_info, mut r#type: u8) -> i32 {
    let mut res: i32 = 0 as i32;
    logError((0 as i32), ((b"%s INITIALIZATION Production test is starting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    if ((((((r#type) as i32)) != ((2 as i32)))) && (((((r#type) as i32)) != ((3 as i32))))) {
        logError((1 as i32), ((b"%s production_test_initialization: Type incompatible! Type = %02X ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((r#type) as i32), ((-2080374778i128) as i32));
        return ((-2080374778i128) as i32);
    }
    res = fts_system_reset(info);
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s production_test_initialization: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2214592512 as u32)) as i32));
        return ((res) | ((((2214592512 as u32)) as i32)));
    }
    logError((0 as i32), ((b"%s INITIALIZATION command sent... %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((r#type) as i32));
    res = writeSysCmd(info, (0 as u8), (((&raw mut (r#type))) as *mut u8), (1 as i32));
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s production_test_initialization: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((res) | ((((2214592512 as u32)) as i32))));
        return ((res) | ((((2214592512 as u32)) as i32)));
    }
    logError((0 as i32), ((b"%s Refresh Sys Info...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    { let __old = res; let __nv = (__old | (readSysInfo(info, (1 as i32)))); res = __nv; __nv };
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s production_test_initialization: read sys info ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2214592512 as u32)) as i32));
        res = ((res) | ((((2214592512 as u32)) as i32)));
    }
    return res;
}

// source line 1208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn production_test_main(mut info: *mut fts_ts_info, mut pathThresholds: *mut u8, mut stop_on_fail: i32, mut saveInit: i32, mut todo: *mut TestToDo, mut mpflag: u8) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_END: {
        logError((0 as i32), ((b"%s MAIN Production test is starting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        logError((0 as i32), ((b"%s ITO TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        res = production_test_ito(info, pathThresholds, todo);
        if ((res) < ((0 as i32))) {
            logError((0 as i32), ((b"%s Error during ITO TEST! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
            break '__lbl_END;
        } else {
            logError((0 as i32), ((b"%s ITO TEST OK!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        }
        logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        logError((0 as i32), ((b"%s INITIALIZATION TEST :\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        if ((saveInit) != ((0 as i32))) {
            res = production_test_initialization(info, ((saveInit) as u8));
            if ((res) < ((0 as i32))) {
                logError((0 as i32), ((b"%s Error during  INITIALIZATION TEST! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
                if (stop_on_fail) != 0 {
                    break '__lbl_END;
                }
            } else {
                logError((0 as i32), ((b"%s INITIALIZATION TEST OK!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
        } else {
            logError((0 as i32), ((b"%s INITIALIZATION TEST :................. SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        }
        logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        if ((saveInit) != ((0 as i32))) {
            logError((0 as i32), ((b"%s Cleaning up...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            ret = fts_system_reset(info);
            if ((ret) < ((0 as i32))) {
                logError((1 as i32), ((b"%s production_test_main: system reset ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                { let __old = res; let __nv = (__old | (ret)); res = __nv; __nv };
                if (stop_on_fail) != 0 {
                    break '__lbl_END;
                }
            }
            logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        }
        logError((0 as i32), ((b"%s PRODUCTION DATA TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        ret = production_test_data(info, pathThresholds, stop_on_fail, todo);
        if ((ret) < ((0 as i32))) {
            logError((0 as i32), ((b"%s Error during PRODUCTION DATA TEST! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
        } else {
            logError((0 as i32), ((b"%s PRODUCTION DATA TEST OK!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        }
        { let __old = res; let __nv = (__old | (ret)); res = __nv; __nv };
    } // label: END
    if ((res) < ((0 as i32))) {
        logError((0 as i32), ((b"%s MAIN Production test finished.................FAILED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        return res;
    } else {
        logError((0 as i32), ((b"%s MAIN Production test finished.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        return (0 as i32);
    }
    0 as i32
}

// source line 1321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn production_test_ms_raw(mut info: *mut fts_ts_info, mut path_limits: *mut u8, mut stop_on_fail: i32, mut todo: *mut TestToDo) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut count_fail: i32 = 0 as i32;
    let mut msRawFrame: MutualSenseFrame = core::mem::zeroed::<MutualSenseFrame>();
    let mut thresholds: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut trows: i32 = 0 as i32;
    let mut tcolumns: i32 = 0 as i32;
    let mut thresholds_min: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut thresholds_max: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut adj: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut maxAdjH: i32 = 0 as i32;
    let mut maxAdjV: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut z: i32 = 0 as i32;
    let mut __x: i16 = 0 as i16;
    let mut __x__1: i16 = 0 as i16;
    let mut __x__2: i16 = 0 as i16;
    let mut __x__3: i16 = 0 as i16;
    let mut __x__4: i16 = 0 as i16;
    let mut __x__5: i16 = 0 as i16;
    '__lbl_ERROR_LIMITS: {
        '__lbl_ERROR: {
            count_fail = (0 as i32);
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            adj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
            (msRawFrame).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
            logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            logError((0 as i32), ((b"%s MS RAW DATA TEST is starting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((((((((((((*(todo)).MutualRaw) == ((1 as i32)))) || ((((*(todo)).MutualRawGap) == ((1 as i32)))))) || ((((*(todo)).MutualRawAdj) == ((1 as i32)))))) || ((((*(todo)).MutualRawMap) == ((1 as i32)))))) || ((((*(todo)).MutualRawAdjGap) == ((1 as i32)))))) || ((((*(todo)).MutualRawAdjPeak) == ((1 as i32))))) {
                ret = setScanMode(info, (((3 as i32)) as u8), (0 as u8));
                msleep((((200 as i32)) as u32));
                { let __old = ret; let __nv = (__old | (setScanMode(info, (0 as u8), (0 as u8)))); ret = __nv; __nv };
                msleep((((50 as i32)) as u32));
                { let __old = ret; let __nv = (__old | (getMSFrame3(info, (0 as u32), (((&raw mut (msRawFrame))) as *mut MutualSenseFrame)))); ret = __nv; __nv };
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: getMSFrame failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    return ((ret) | ((((2164260864 as u32)) as i32)));
                }
                logError((0 as i32), ((b"%s MS RAW MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).MutualRaw) == ((1 as i32))) {
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_RAW_DATA_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_RAW_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMinMax((msRawFrame).node_data, ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node, (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax MS RAW failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s MS RAW MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if ((stop_on_fail) == ((1 as i32))) {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s MS RAW MIN MAX TEST:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds) as *const core::ffi::c_void));
                    thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                } else {
                    logError((0 as i32), ((b"%s MS RAW MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                logError((0 as i32), ((b"%s MS RAW MAP MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).MutualRawMap) == ((1 as i32))) {
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_RAW_DATA_EACH_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((msRawFrame).header).force_node))) || (((tcolumns) != (((msRawFrame).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_RAW_EACH_NODE_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_RAW_DATA_EACH_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((msRawFrame).header).force_node))) || (((tcolumns) != (((msRawFrame).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_RAW_EACH_NODE_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapTotal((msRawFrame).node_data, ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node, thresholds_min, thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMaxEachNodeData failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s MS RAW MAP MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if ((stop_on_fail) == ((1 as i32))) {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s MS RAW MAP MIN MAX TEST:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                        kfree(((thresholds_min) as *const core::ffi::c_void));
                        thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    }
                    if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                        kfree(((thresholds_max) as *const core::ffi::c_void));
                        thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    }
                } else {
                    logError((0 as i32), ((b"%s MS RAW MAP MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                logError((0 as i32), ((b"%s MS RAW GAP TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).MutualRawGap) == ((1 as i32))) {
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_RAW_DATA_GAP\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((1 as i32))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_RAW_GAP failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsGap((msRawFrame).node_data, ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node, (*(thresholds).wrapping_offset(((0 as i32)) as isize)));
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsGap MS RAW failed... ERROR = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if ((stop_on_fail) == ((1 as i32))) {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s MS RAW GAP TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds) as *const core::ffi::c_void));
                    thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                } else {
                    logError((0 as i32), ((b"%s MS RAW GAP TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                logError((0 as i32), ((b"%s MS RAW ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((((((*(todo)).MutualRawAdj) == ((1 as i32)))) || ((((*(todo)).MutualRawAdjGap) == ((1 as i32)))))) || ((((*(todo)).MutualRawAdjPeak) == ((1 as i32))))) {
                    logError((0 as i32), ((b"%s MS RAW ADJ HORIZONTAL TESTs:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = computeAdjHorizTotal((msRawFrame).node_data, ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node, (((&raw mut (adj))) as *mut *mut u16));
                    if ((ret) < ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: computeAdjHoriz failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    if ((*(todo)).MutualRawAdj) != 0 {
                        logError((0 as i32), ((b"%s MS RAW ADJ HORIZONTAL min/Max:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_RAW_DATA_ADJ_HORIZONTAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                        if ((((ret) < ((0 as i32)))) || (((((trows) != (((msRawFrame).header).force_node))) || (((tcolumns) != (((((msRawFrame).header).sense_node).wrapping_sub((1 as i32))))))))) {
                            logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_RAW_ADJH failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                            { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                            break '__lbl_ERROR_LIMITS;
                        }
                        ret = checkLimitsMapAdjTotal(adj, ((msRawFrame).header).force_node, ((((msRawFrame).header).sense_node).wrapping_sub((1 as i32))), thresholds);
                        if ((ret) != ((0 as i32))) {
                            logError((1 as i32), ((b"%s production_test_data: checkLimitsAdj MS RAW ADJH failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                            logError((0 as i32), ((b"%s MS RAW ADJ HORIZONTAL min/Max:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                            { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                            if ((stop_on_fail) == ((1 as i32))) {
                                break '__lbl_ERROR;
                            }
                        } else {
                            logError((0 as i32), ((b"%s MS RAW ADJ HORIZONTAL min/Max:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        }
                        if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                            kfree(((thresholds) as *const core::ffi::c_void));
                            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                        }
                    }
                    if ((*(todo)).MutualRawAdjGap) != 0 {
                        logError((0 as i32), ((b"%s MS RAW ADJ HORIZONTAL GAP:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_RAW_DATA_ADJ_HORIZONTAL_P2P\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                        if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((1 as i32))))))) {
                            logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_RAW_ADJH failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                            { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                            break '__lbl_ERROR_LIMITS;
                        }
                        ret = checkLimitsGapOffsets(((adj) as *mut i16), ((msRawFrame).header).force_node, ((((msRawFrame).header).sense_node).wrapping_sub((1 as i32))), (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (1 as i32), (1 as i32), (1 as i32), (1 as i32));
                        if ((ret) != ((0 as i32))) {
                            logError((1 as i32), ((b"%s production_test_data: checkLimitsAdj MS RAW ADJH GAP failed...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                            logError((0 as i32), ((b"%s MS RAW ADJ HORIZONTAL GAP:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                            { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                            if ((stop_on_fail) == ((1 as i32))) {
                                break '__lbl_ERROR;
                            }
                        } else {
                            logError((0 as i32), ((b"%s MS RAW ADJ HORIZONTAL GAP:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        }
                        if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                            kfree(((thresholds) as *const core::ffi::c_void));
                            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                        }
                    }
                    if ((*(todo)).MutualRawAdjPeak) != 0 {
                        logError((0 as i32), ((b"%s MS RAW ADJ Peak: Getting max ADJH\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        maxAdjH = { let mut __x: i16 = (((*(adj).wrapping_offset((((((msRawFrame).header).force_node).wrapping_add((1 as i32)))) as isize))) as i16);
(if ((((__x) as i32)) < ((0 as i32))) { (((__x) as i32)).wrapping_neg() } else { ((__x) as i32) }) };
                        {
                            i = (1 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < (((((msRawFrame).header).force_node).wrapping_sub((1 as i32)))))) { break '__kf_loop_1; }
                                {
                                    z = (1 as i32);
                                    let mut __kf_first_2: bool = true;
                                    '__kf_loop_2: loop {
                                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = z; let __nv = (__old).wrapping_add(1); z = __nv; __old }; }
                                        if !(((z) < (((((msRawFrame).header).sense_node).wrapping_sub((2 as i32)))))) { break '__kf_loop_2; }
                                        if ((maxAdjH) < ({ let mut __x__1: i16 = (((*(adj).wrapping_offset((((((i).wrapping_mul(((msRawFrame).header).force_node))).wrapping_add(z))) as isize))) as i16);
(if ((((__x__1) as i32)) < ((0 as i32))) { (((__x__1) as i32)).wrapping_neg() } else { ((__x__1) as i32) }) })) {
                                            maxAdjH = { let mut __x__2: i16 = (((*(adj).wrapping_offset((((((i).wrapping_mul(((msRawFrame).header).force_node))).wrapping_add(z))) as isize))) as i16);
(if ((((__x__2) as i32)) < ((0 as i32))) { (((__x__2) as i32)).wrapping_neg() } else { ((__x__2) as i32) }) };
                                        }
                                    }
                                }
                            }
                        }
                    }
                    kfree(((adj) as *const core::ffi::c_void));
                    adj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                    logError((0 as i32), ((b"%s MS RAW ADJ VERTICAL TESTs:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = computeAdjVertTotal((msRawFrame).node_data, ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node, (((&raw mut (adj))) as *mut *mut u16));
                    if ((ret) < ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: computeAdjVert failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    if ((*(todo)).MutualRawAdj) != 0 {
                        logError((0 as i32), ((b"%s MS RAW ADJ VERTICAL min/Max:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_RAW_DATA_ADJ_VERTICAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                        if ((((ret) < ((0 as i32)))) || (((((trows) != (((((msRawFrame).header).force_node).wrapping_sub((1 as i32)))))) || (((tcolumns) != (((msRawFrame).header).sense_node)))))) {
                            logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_RAW_ADJV failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                            { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                            break '__lbl_ERROR_LIMITS;
                        }
                        ret = checkLimitsMapAdjTotal(adj, ((((msRawFrame).header).force_node).wrapping_sub((1 as i32))), ((msRawFrame).header).sense_node, thresholds);
                        if ((ret) != ((0 as i32))) {
                            logError((1 as i32), ((b"%s production_test_data: checkLimitsAdj MS RAW ADJV failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                            logError((0 as i32), ((b"%s MS RAW ADJ VERTICAL min/Max:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                            { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                            if ((stop_on_fail) == ((1 as i32))) {
                                break '__lbl_ERROR;
                            }
                        } else {
                            logError((0 as i32), ((b"%s MS RAW ADJ VERTICAL min/Max:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        }
                        if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                            kfree(((thresholds) as *const core::ffi::c_void));
                            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                        }
                    }
                    if ((*(todo)).MutualRawAdjGap) != 0 {
                        logError((0 as i32), ((b"%s MS RAW ADJ VERTICAL GAP:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_RAW_DATA_ADJ_VERTICAL_P2P\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                        if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((1 as i32))))))) {
                            logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_RAW_ADJV_GAP failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                            { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                            break '__lbl_ERROR_LIMITS;
                        }
                        ret = checkLimitsGapOffsets(((adj) as *mut i16), ((((msRawFrame).header).force_node).wrapping_sub((1 as i32))), ((msRawFrame).header).sense_node, (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (1 as i32), (1 as i32), (1 as i32), (1 as i32));
                        if ((ret) != ((0 as i32))) {
                            logError((1 as i32), ((b"%s production_test_data: checkLimitsAdj MS RAW ADJV GAP failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                            logError((0 as i32), ((b"%s MS RAW ADJ VERTICAL GAP:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                            { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                            if ((stop_on_fail) == ((1 as i32))) {
                                break '__lbl_ERROR;
                            }
                        } else {
                            logError((0 as i32), ((b"%s MS RAW ADJ VERTICAL GAP:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        }
                        if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                            kfree(((thresholds) as *const core::ffi::c_void));
                            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                        }
                    }
                    if ((*(todo)).MutualRawAdjPeak) != 0 {
                        logError((0 as i32), ((b"%s MS RAW ADJ Peak: Getting max ADJV\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        maxAdjV = { let mut __x__3: i16 = (((*(adj).wrapping_offset((((((msRawFrame).header).force_node).wrapping_add((1 as i32)))) as isize))) as i16);
(if ((((__x__3) as i32)) < ((0 as i32))) { (((__x__3) as i32)).wrapping_neg() } else { ((__x__3) as i32) }) };
                        {
                            i = (1 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < (((((msRawFrame).header).force_node).wrapping_sub((2 as i32)))))) { break '__kf_loop_3; }
                                {
                                    z = (1 as i32);
                                    let mut __kf_first_4: bool = true;
                                    '__kf_loop_4: loop {
                                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = z; let __nv = (__old).wrapping_add(1); z = __nv; __old }; }
                                        if !(((z) < (((((msRawFrame).header).sense_node).wrapping_sub((1 as i32)))))) { break '__kf_loop_4; }
                                        if ((maxAdjV) < ({ let mut __x__4: i16 = (((*(adj).wrapping_offset((((((i).wrapping_mul(((msRawFrame).header).force_node))).wrapping_add(z))) as isize))) as i16);
(if ((((__x__4) as i32)) < ((0 as i32))) { (((__x__4) as i32)).wrapping_neg() } else { ((__x__4) as i32) }) })) {
                                            maxAdjV = { let mut __x__5: i16 = (((*(adj).wrapping_offset((((((i).wrapping_mul(((msRawFrame).header).force_node))).wrapping_add(z))) as isize))) as i16);
(if ((((__x__5) as i32)) < ((0 as i32))) { (((__x__5) as i32)).wrapping_neg() } else { ((__x__5) as i32) }) };
                                        }
                                    }
                                }
                            }
                        }
                        ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_RAW_DATA_ADJ_PEAK\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                        if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((1 as i32))))))) {
                            logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_RAW_ADJV_PEAK failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                            { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                            break '__lbl_ERROR_LIMITS;
                        }
                        logError((1 as i32), ((b"%s maxAdjH = %d  maxAdjV = %d  threshold = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), maxAdjH, maxAdjV, (*(thresholds).wrapping_offset(((0 as i32)) as isize)));
                        ret = (0 as i32);
                        if ((maxAdjH) > (maxAdjV)) {
                            if ((maxAdjH) > ((*(thresholds).wrapping_offset(((0 as i32)) as isize)))) {
                                ret = (((2164260864 as u32)) as i32);
                            }
                        } else {
                            if ((maxAdjV) > ((*(thresholds).wrapping_offset(((0 as i32)) as isize)))) {
                                ret = (((2164260864 as u32)) as i32);
                            }
                        }
                        if ((ret) != ((0 as i32))) {
                            logError((1 as i32), ((b"%s production_test_data: checkLimitsAdj MS RAW ADJV GAP failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                            logError((0 as i32), ((b"%s MS RAW ADJ PEAK:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                            { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                            if ((stop_on_fail) == ((1 as i32))) {
                                break '__lbl_ERROR;
                            }
                        } else {
                            logError((0 as i32), ((b"%s MS RAW ADJ PEAK:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        }
                        if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                            kfree(((thresholds) as *const core::ffi::c_void));
                            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                        }
                    }
                    kfree(((adj) as *const core::ffi::c_void));
                    adj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                } else {
                    logError((0 as i32), ((b"%s MS RAW ADJ TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
            } else {
                logError((0 as i32), ((b"%s MS RAW DATA TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            logError((0 as i32), ((b"%s MS KEY RAW TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).MutualKeyRaw) == ((1 as i32))) {
                ret = production_test_ms_key_raw(info, path_limits);
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: production_test_ms_key_raw failed... ERROR = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if ((count_fail) == ((1 as i32))) {
                        logError((0 as i32), ((b"%s MS RAW DATA TEST:.................FAIL fails_count = %d\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), count_fail);
                        break '__lbl_ERROR_LIMITS;
                    }
                }
            } else {
                logError((0 as i32), ((b"%s MS KEY RAW TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            ret = production_test_ms_raw_lp(info, path_limits, stop_on_fail, todo);
            if ((ret) < ((0 as i32))) {
                logError((1 as i32), ((b"%s production_test_data: production_test_ms_raw_lp failed... ERROR = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                if ((count_fail) == ((1 as i32))) {
                    logError((0 as i32), ((b"%s MS RAW DATA TEST:.................FAIL fails_count = %d\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), count_fail);
                    break '__lbl_ERROR_LIMITS;
                }
            }
        } // label: ERROR
        logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        if ((count_fail) == ((0 as i32))) {
            if (((msRawFrame).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
                kfree((((msRawFrame).node_data) as *const core::ffi::c_void));
                (msRawFrame).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
            }
            logError((0 as i32), ((b"%s MS RAW DATA TEST finished!.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            return (0 as i32);
        } else {
            print_frame_short(((b"MS Raw frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((msRawFrame).node_data, (msRawFrame).node_data_size, ((msRawFrame).header).sense_node), ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node);
            if (((msRawFrame).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
                kfree((((msRawFrame).node_data) as *const core::ffi::c_void));
            }
            if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds) as *const core::ffi::c_void));
            }
            if ((adj) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
                kfree(((adj) as *const core::ffi::c_void));
            }
            if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds_min) as *const core::ffi::c_void));
                thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            }
            if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            }
            logError((0 as i32), ((b"%s MS RAW DATA TEST:.................FAIL fails_count = %d\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), count_fail);
            return ((-2130313216i128) as i32);
        }
    } // label: ERROR_LIMITS
    if (((msRawFrame).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        kfree((((msRawFrame).node_data) as *const core::ffi::c_void));
    }
    if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds) as *const core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 1914
#[unsafe(no_mangle)]
pub unsafe extern "C" fn production_test_ms_raw_lp(mut info: *mut fts_ts_info, mut path_limits: *mut u8, mut stop_on_fail: i32, mut todo: *mut TestToDo) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut count_fail: i32 = 0 as i32;
    let mut msRawFrame: MutualSenseFrame = core::mem::zeroed::<MutualSenseFrame>();
    let mut thresholds: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut trows: i32 = 0 as i32;
    let mut tcolumns: i32 = 0 as i32;
    let mut thresholds_min: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut thresholds_max: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut adj: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    '__lbl_ERROR_LIMITS: {
        '__lbl_ERROR: {
            count_fail = (0 as i32);
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            adj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
            (msRawFrame).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
            logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            logError((0 as i32), ((b"%s MS RAW LP DATA TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((((((*(todo)).MutualRawLP) == ((1 as i32)))) || ((((*(todo)).MutualRawGapLP) == ((1 as i32)))))) || ((((*(todo)).MutualRawAdjLP) == ((1 as i32))))) {
                ret = setScanMode(info, (((3 as i32)) as u8), (((17 as i32)) as u8));
                msleep((((200 as i32)) as u32));
                { let __old = ret; let __nv = (__old | (setScanMode(info, (0 as u8), (0 as u8)))); ret = __nv; __nv };
                msleep((((50 as i32)) as u32));
                { let __old = ret; let __nv = (__old | (getMSFrame3(info, (0 as u32), (((&raw mut (msRawFrame))) as *mut MutualSenseFrame)))); ret = __nv; __nv };
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: getMSFrame failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    return ((ret) | ((((2164260864 as u32)) as i32)));
                }
                logError((0 as i32), ((b"%s MS RAW LP MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).MutualRawLP) == ((1 as i32))) {
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_RAW_LOWPOWER_DATA_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_RAW_LP_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMinMax((msRawFrame).node_data, ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node, (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax MS RAW LP failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s MS RAW LP MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if ((stop_on_fail) == ((1 as i32))) {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s MS RAW LP MIN MAX TEST:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds) as *const core::ffi::c_void));
                    thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                } else {
                    logError((0 as i32), ((b"%s MS RAW LP MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                logError((0 as i32), ((b"%s MS RAW LP MAP MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).MutualRawMapLP) == ((1 as i32))) {
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_RAW_LOWPOWER_DATA_EACH_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((msRawFrame).header).force_node))) || (((tcolumns) != (((msRawFrame).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_RAW_LP_EACH_NODE_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_RAW_LOWPOWER_DATA_EACH_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((msRawFrame).header).force_node))) || (((tcolumns) != (((msRawFrame).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_RAW_LP_EACH_NODE_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapTotal((msRawFrame).node_data, ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node, thresholds_min, thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMaxEachNodeData failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s MS RAW LP MAP MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if ((stop_on_fail) == ((1 as i32))) {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s MS RAW LP MAP MIN MAX TEST:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                        kfree(((thresholds_min) as *const core::ffi::c_void));
                        thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    }
                    if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                        kfree(((thresholds_max) as *const core::ffi::c_void));
                        thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    }
                } else {
                    logError((0 as i32), ((b"%s MS RAW LP MAP MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                logError((0 as i32), ((b"%s MS RAW LP GAP TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).MutualRawGapLP) == ((1 as i32))) {
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_RAW_LOWPOWER_DATA_GAP\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((1 as i32))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_RAW_LP_GAP failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsGap((msRawFrame).node_data, ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node, (*(thresholds).wrapping_offset(((0 as i32)) as isize)));
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsGap MS RAW LP failed... ERROR = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if ((stop_on_fail) == ((1 as i32))) {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s MS RAW LP GAP TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds) as *const core::ffi::c_void));
                    thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                } else {
                    logError((0 as i32), ((b"%s MS RAW LP GAP TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                logError((0 as i32), ((b"%s MS RAW LP ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).MutualRawAdjLP) == ((1 as i32))) {
                    logError((0 as i32), ((b"%s MS RAW LP ADJ HORIZONTAL TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = computeAdjHorizTotal((msRawFrame).node_data, ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node, (((&raw mut (adj))) as *mut *mut u16));
                    if ((ret) < ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: computeAdjHoriz failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_RAW_LOWPOWER_DATA_ADJ_HORIZONTAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((msRawFrame).header).force_node))) || (((tcolumns) != (((((msRawFrame).header).sense_node).wrapping_sub((1 as i32))))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_RAW_LP_ADJH failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapAdjTotal(adj, ((msRawFrame).header).force_node, ((((msRawFrame).header).sense_node).wrapping_sub((1 as i32))), thresholds);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsAdj MS RAW LP ADJH failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s MS RAW LP ADJ HORIZONTAL TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if ((stop_on_fail) == ((1 as i32))) {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s MS RAW LP ADJ HORIZONTAL TEST:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds) as *const core::ffi::c_void));
                    thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((adj) as *const core::ffi::c_void));
                    adj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                    logError((0 as i32), ((b"%s MS RAW LP ADJ VERTICAL TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = computeAdjVertTotal((msRawFrame).node_data, ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node, (((&raw mut (adj))) as *mut *mut u16));
                    if ((ret) < ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: computeAdjVert failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_RAW_LOWPOWER_DATA_ADJ_VERTICAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((((msRawFrame).header).force_node).wrapping_sub((1 as i32)))))) || (((tcolumns) != (((msRawFrame).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_RAW_ADJV failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapAdjTotal(adj, ((((msRawFrame).header).force_node).wrapping_sub((1 as i32))), ((msRawFrame).header).sense_node, thresholds);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsAdj MS RAW ADJV failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s MS RAW LP ADJ VERTICAL TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if ((stop_on_fail) == ((1 as i32))) {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s MS RAW LP ADJ VERTICAL TEST:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds) as *const core::ffi::c_void));
                    thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((adj) as *const core::ffi::c_void));
                    adj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                } else {
                    logError((0 as i32), ((b"%s MS RAW LP ADJ TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
            } else {
                logError((0 as i32), ((b"%s MS RAW LP DATA TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
        } // label: ERROR
        logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        if ((count_fail) == ((0 as i32))) {
            if (((msRawFrame).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
                kfree((((msRawFrame).node_data) as *const core::ffi::c_void));
                (msRawFrame).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
            }
            logError((0 as i32), ((b"%s MS RAW DATA TEST finished!.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            return (0 as i32);
        } else {
            if (((msRawFrame).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
                print_frame_short(((b"MS Raw LP frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((msRawFrame).node_data, (msRawFrame).node_data_size, ((msRawFrame).header).sense_node), ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node);
                kfree((((msRawFrame).node_data) as *const core::ffi::c_void));
            }
            if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds) as *const core::ffi::c_void));
            }
            if ((adj) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
                kfree(((adj) as *const core::ffi::c_void));
            }
            if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds_min) as *const core::ffi::c_void));
                thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            }
            if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            }
            logError((0 as i32), ((b"%s MS RAW LP DATA TEST:.................FAIL fails_count = %d\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), count_fail);
            return ((-2130313216i128) as i32);
        }
    } // label: ERROR_LIMITS
    if (((msRawFrame).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        kfree((((msRawFrame).node_data) as *const core::ffi::c_void));
    }
    if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds) as *const core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 2260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn production_test_ms_key_raw(mut info: *mut fts_ts_info, mut path_limits: *mut u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut msRawFrame: MutualSenseFrame = core::mem::zeroed::<MutualSenseFrame>();
    let mut thresholds: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut trows: i32 = 0 as i32;
    let mut tcolumns: i32 = 0 as i32;
    '__lbl_ERROR_LIMITS: {
        '__lbl_ERROR: {
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            logError((0 as i32), ((b"%s MS KEY RAW DATA TEST is starting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            ret = setScanMode(info, (0 as u8), (((255 as i32)) as u8));
            msleep((((200 as i32)) as u32));
            { let __old = ret; let __nv = (__old | (setScanMode(info, (0 as u8), (0 as u8)))); ret = __nv; __nv };
            msleep((((50 as i32)) as u32));
            { let __old = ret; let __nv = (__old | (getMSFrame3(info, (((4 as i32)) as u32), (((&raw mut (msRawFrame))) as *mut MutualSenseFrame)))); ret = __nv; __nv };
            if ((ret) < ((0 as i32))) {
                logError((1 as i32), ((b"%s production_test_data: getMSKeyFrame failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                return ((ret) | ((((2164260864 as u32)) as i32)));
            }
            ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_KEY_RAW_DATA_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
            if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_KEY_RAW_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                break '__lbl_ERROR_LIMITS;
            }
            ret = checkLimitsMinMax((msRawFrame).node_data, ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node, (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
            if ((ret) != ((0 as i32))) {
                logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax MS KEY RAW failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                break '__lbl_ERROR;
            } else {
                logError((0 as i32), ((b"%s MS KEY RAW TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            kfree(((thresholds) as *const core::ffi::c_void));
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            kfree((((msRawFrame).node_data) as *const core::ffi::c_void));
            (msRawFrame).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
            return (0 as i32);
        } // label: ERROR
        print_frame_short(((b"MS Key Raw frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((msRawFrame).node_data, (msRawFrame).node_data_size, ((msRawFrame).header).sense_node), ((msRawFrame).header).force_node, ((msRawFrame).header).sense_node);
        if (((msRawFrame).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
            kfree((((msRawFrame).node_data) as *const core::ffi::c_void));
        }
        if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
            kfree(((thresholds) as *const core::ffi::c_void));
        }
        logError((0 as i32), ((b"%s MS KEY RAW TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        return ((-2130313216i128) as i32);
    } // label: ERROR_LIMITS
    if (((msRawFrame).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        kfree((((msRawFrame).node_data) as *const core::ffi::c_void));
    }
    if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds) as *const core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 2344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn production_test_ms_cx(mut info: *mut fts_ts_info, mut path_limits: *mut u8, mut stop_on_fail: i32, mut todo: *mut TestToDo) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut count_fail: i32 = 0 as i32;
    let mut thresholds: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut thresholds_min: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut thresholds_max: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut trows: i32 = 0 as i32;
    let mut tcolumns: i32 = 0 as i32;
    let mut msCompData: MutualSenseData = core::mem::zeroed::<MutualSenseData>();
    let mut totCompData: TotMutualSenseData = core::mem::zeroed::<TotMutualSenseData>();
    let mut adjhor: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut adjvert: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut container: u16 = 0 as u16;
    let mut total_adjhor: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut total_adjvert: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    '__lbl_ERROR_LIMITS: {
        '__lbl_ERROR: {
            count_fail = (0 as i32);
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            total_adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
            total_adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
            logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            logError((0 as i32), ((b"%s MS CX Testes are starting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            ret = readMutualSenseCompensationData(info, (((16 as i32)) as u8), (((&raw mut (msCompData))) as *mut MutualSenseData));
            if ((ret) < ((0 as i32))) {
                logError((1 as i32), ((b"%s production_test_data: readMutualSenseCompensationData failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                return ((ret) | ((((2164260864 as u32)) as i32)));
            }
            ret = readTotMutualSenseCompensationData(info, (((80 as i32)) as u8), (((&raw mut (totCompData))) as *mut TotMutualSenseData));
            if ((ret) < ((0 as i32))) {
                logError((1 as i32), ((b"%s production_test_data: readTotMutualSenseCompensationData failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                kfree((((msCompData).node_data) as *const core::ffi::c_void));
                (msCompData).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i8);
                return ((ret) | ((((2164260864 as u32)) as i32)));
            }
            logError((0 as i32), ((b"%s MS CX1 TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).MutualCx1) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_ACTIVE_CX1_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_CX1_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                container = (((msCompData).cx1) as u16);
                ret = checkLimitsMinMax((((((&raw mut (container))) as *mut u16)) as *mut i16), (1 as i32), (1 as i32), (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax MS CX1 failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s MS CX1 TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s MS CX1 TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
            } else {
                logError((0 as i32), ((b"%s MS CX1 TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            kfree(((thresholds) as *const core::ffi::c_void));
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            logError((0 as i32), ((b"%s MS CX2 MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).MutualCx2) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_ACTIVE_CX2_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((msCompData).header).force_node))) || (((tcolumns) != (((msCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_CX2_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_ACTIVE_CX2_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((msCompData).header).force_node))) || (((tcolumns) != (((msCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_CX2_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMap((msCompData).node_data, ((msCompData).header).force_node, ((msCompData).header).sense_node, thresholds_min, thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMap MS CX2 MIN MAX failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s MS CX2 MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s MS CX2 MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_min) as *const core::ffi::c_void));
                thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s MS CX2 MIN MAX TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s MS CX2 ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).MutualCx2Adj) == ((1 as i32))) {
                logError((0 as i32), ((b"%s MS CX2 ADJ HORIZ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = computeAdjHoriz((msCompData).node_data, ((msCompData).header).force_node, ((msCompData).header).sense_node, (((&raw mut (adjhor))) as *mut *mut u8));
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: computeAdjHoriz failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                logError((0 as i32), ((b"%s MS CX2 ADJ HORIZ computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_ACTIVE_CX2_ADJ_HORIZONTAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((msCompData).header).force_node))) || (((tcolumns) != (((((msCompData).header).sense_node).wrapping_sub((1 as i32))))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_CX2_ADJH_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapAdj(adjhor, ((msCompData).header).force_node, ((((msCompData).header).sense_node).wrapping_sub((1 as i32))), thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMapAdj CX2 ADJH failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s MS CX2 ADJ HORIZ TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s MS CX2 ADJ HORIZ TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((adjhor) as *const core::ffi::c_void));
                adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                logError((0 as i32), ((b"%s MS CX2 ADJ VERT TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = computeAdjVert((msCompData).node_data, ((msCompData).header).force_node, ((msCompData).header).sense_node, (((&raw mut (adjvert))) as *mut *mut u8));
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: computeAdjVert failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                logError((0 as i32), ((b"%s MS CX2 ADJ VERT computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_ACTIVE_CX2_ADJ_VERTICAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((((msCompData).header).force_node).wrapping_sub((1 as i32)))))) || (((tcolumns) != (((msCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_CX2_ADJV_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapAdj(adjvert, ((((msCompData).header).force_node).wrapping_sub((1 as i32))), ((((msCompData).header).sense_node).wrapping_sub((1 as i32))), thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMapAdj CX2 ADJV failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s MS CX2 ADJ HORIZ TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s MS CX2 ADJ VERT TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((adjvert) as *const core::ffi::c_void));
                adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            } else {
                logError((0 as i32), ((b"%s MS CX2 ADJ TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s MS TOTAL CX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((((*(todo)).MutualCxTotal) == ((1 as i32)))) || ((((*(todo)).MutualCxTotalAdj) == ((1 as i32))))) {
                logError((0 as i32), ((b"%s MS TOTAL CX MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).MutualCxTotal) == ((1 as i32))) {
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_ACTIVE_TOTAL_CX_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((totCompData).header).force_node))) || (((tcolumns) != (((totCompData).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_TOTAL_CX_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_ACTIVE_TOTAL_CX_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((totCompData).header).force_node))) || (((tcolumns) != (((totCompData).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_TOTAL_CX_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapTotal((totCompData).node_data, ((totCompData).header).force_node, ((totCompData).header).sense_node, thresholds_min, thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMap  MS TOTAL CX TEST failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s MS TOTAL CX MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s MS TOTAL CX MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_min) as *const core::ffi::c_void));
                    thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                } else {
                    logError((0 as i32), ((b"%s MS TOTAL CX MIN MAX TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                logError((0 as i32), ((b"%s MS TOTAL CX ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).MutualCxTotalAdj) == ((1 as i32))) {
                    logError((0 as i32), ((b"%s MS TOTAL CX ADJ HORIZ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = computeAdjHorizTotal((totCompData).node_data, ((totCompData).header).force_node, ((totCompData).header).sense_node, (((&raw mut (total_adjhor))) as *mut *mut u16));
                    if ((ret) < ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: computeAdjHoriz failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    logError((0 as i32), ((b"%s MS TOTAL CX ADJ HORIZ computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_ACTIVE_TOTAL_CX_ADJ_HORIZONTAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((totCompData).header).force_node))) || (((tcolumns) != (((((totCompData).header).sense_node).wrapping_sub((1 as i32))))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_TOTAL_CX_ADJH_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapAdjTotal(total_adjhor, ((totCompData).header).force_node, ((((totCompData).header).sense_node).wrapping_sub((1 as i32))), thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMapAdj MS TOTAL CX ADJH failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s MS TOTAL CX ADJ HORIZ TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s MS TOTAL CX ADJ HORIZ TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((total_adjhor) as *const core::ffi::c_void));
                    total_adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                    logError((0 as i32), ((b"%s MS TOTAL CX ADJ VERT TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = computeAdjVertTotal((totCompData).node_data, ((totCompData).header).force_node, ((totCompData).header).sense_node, (((&raw mut (total_adjvert))) as *mut *mut u16));
                    if ((ret) < ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: computeAdjVert failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    logError((0 as i32), ((b"%s MS TOTAL CX ADJ VERT computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_ACTIVE_TOTAL_CX_ADJ_VERTICAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((((totCompData).header).force_node).wrapping_sub((1 as i32)))))) || (((tcolumns) != (((totCompData).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_TOTAL_CX_ADJV_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapAdjTotal(total_adjvert, ((((totCompData).header).force_node).wrapping_sub((1 as i32))), ((((totCompData).header).sense_node).wrapping_sub((1 as i32))), thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMapAdj MS TOTAL CX ADJV failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s MS TOTAL CX ADJ HORIZ TEST:.................FAIL\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s MS TOTAL CX ADJ VERT TEST:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((total_adjvert) as *const core::ffi::c_void));
                    total_adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                } else {
                    logError((0 as i32), ((b"%s MS TOTAL CX ADJ TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree((((totCompData).node_data) as *const core::ffi::c_void));
                (totCompData).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
            } else {
                logError((0 as i32), ((b"%s MS TOTAL CX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            if (((((((((((*(todo)).MutualCx1LP) | ((*(todo)).MutualCx2LP))) | ((*(todo)).MutualCx2AdjLP))) | ((*(todo)).MutualCxTotalLP))) | ((*(todo)).MutualCxTotalAdjLP))) == ((1 as i32))) {
                ret = production_test_ms_cx_lp(info, path_limits, stop_on_fail, todo);
                if ((ret) < ((0 as i32))) {
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    logError((1 as i32), ((b"%s production_test_data: production_test_cx_lp failed... ERROR = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s MS CX testes finished!.................FAILED  fails_count = %d\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), count_fail);
                    return ret;
                }
            } else {
                logError((0 as i32), ((b"%s MS CX LP TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            if (((((((*(todo)).MutualKeyCx1) | ((*(todo)).MutualKeyCx2))) | ((*(todo)).MutualKeyCxTotal))) == ((1 as i32))) {
                ret = production_test_ms_key_cx(info, path_limits, stop_on_fail, todo);
                if ((ret) < ((0 as i32))) {
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    logError((1 as i32), ((b"%s production_test_data: production_test_ms_key_cx failed... ERROR = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s MS CX testes finished!.................FAILED  fails_count = %d\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), count_fail);
                    return ret;
                }
            } else {
                logError((0 as i32), ((b"%s MS KEY CX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
        } // label: ERROR
        logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        if ((count_fail) == ((0 as i32))) {
            logError((0 as i32), ((b"%s MS CX testes finished!.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            kfree((((msCompData).node_data) as *const core::ffi::c_void));
            (msCompData).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i8);
            return (0 as i32);
        } else {
            print_frame_i8(((b"MS Init Data (Cx2) =\0".as_ptr()) as *mut u8), array1dTo2d_i8((msCompData).node_data, (msCompData).node_data_size, ((msCompData).header).sense_node), ((msCompData).header).force_node, ((msCompData).header).sense_node);
            print_frame_short(((b" TOT MS Init Data (Cx) =\0".as_ptr()) as *mut u8), array1dTo2d_short((totCompData).node_data, (totCompData).node_data_size, ((totCompData).header).sense_node), ((totCompData).header).force_node, ((totCompData).header).sense_node);
            logError((0 as i32), ((b"%s MS CX testes finished!.................FAILED  fails_count = %d\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), count_fail);
            if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds) as *const core::ffi::c_void));
            }
            if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds_min) as *const core::ffi::c_void));
            }
            if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds_max) as *const core::ffi::c_void));
            }
            if ((adjhor) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                kfree(((adjhor) as *const core::ffi::c_void));
            }
            if ((adjvert) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                kfree(((adjvert) as *const core::ffi::c_void));
            }
            if (((totCompData).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
                kfree((((totCompData).node_data) as *const core::ffi::c_void));
            }
            if ((total_adjhor) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
                kfree(((total_adjhor) as *const core::ffi::c_void));
            }
            if ((total_adjvert) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
                kfree(((total_adjvert) as *const core::ffi::c_void));
            }
            if (((msCompData).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i8))) {
                kfree((((msCompData).node_data) as *const core::ffi::c_void));
            }
            return ((-2130313216i128) as i32);
        }
    } // label: ERROR_LIMITS
    if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds) as *const core::ffi::c_void));
    }
    if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds_min) as *const core::ffi::c_void));
    }
    if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds_max) as *const core::ffi::c_void));
    }
    if ((adjhor) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        kfree(((adjhor) as *const core::ffi::c_void));
    }
    if ((adjvert) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        kfree(((adjvert) as *const core::ffi::c_void));
    }
    if (((totCompData).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        kfree((((totCompData).node_data) as *const core::ffi::c_void));
    }
    if ((total_adjhor) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        kfree(((total_adjhor) as *const core::ffi::c_void));
    }
    if ((total_adjvert) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        kfree(((total_adjvert) as *const core::ffi::c_void));
    }
    if (((msCompData).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i8))) {
        kfree((((msCompData).node_data) as *const core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 2918
#[unsafe(no_mangle)]
pub unsafe extern "C" fn production_test_ms_key_cx(mut info: *mut fts_ts_info, mut path_limits: *mut u8, mut stop_on_fail: i32, mut todo: *mut TestToDo) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut count_fail: i32 = 0 as i32;
    let mut num_keys: i32 = 0 as i32;
    let mut thresholds: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut thresholds_min: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut thresholds_max: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut trows: i32 = 0 as i32;
    let mut tcolumns: i32 = 0 as i32;
    let mut msCompData: MutualSenseData = core::mem::zeroed::<MutualSenseData>();
    let mut totCompData: TotMutualSenseData = core::mem::zeroed::<TotMutualSenseData>();
    let mut container: i16 = 0 as i16;
    '__lbl_ERROR_LIMITS: {
        '__lbl_ERROR: {
            count_fail = (0 as i32);
            num_keys = (0 as i32);
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            logError((0 as i32), ((b"%s MS KEY CX Testes are starting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            ret = readMutualSenseCompensationData(info, (((20 as i32)) as u8), (((&raw mut (msCompData))) as *mut MutualSenseData));
            if ((ret) < ((0 as i32))) {
                logError((1 as i32), ((b"%s production_test_data: readMutualSenseCompensationData failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                return ((ret) | ((((2164260864 as u32)) as i32)));
            }
            if ((((msCompData).header).force_node) > (((msCompData).header).sense_node)) {
                num_keys = ((msCompData).header).force_node;
            } else {
                num_keys = ((msCompData).header).sense_node;
            }
            logError((0 as i32), ((b"%s MS KEY CX1 TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).MutualKeyCx1) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_KEY_CX1_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_KEY_CX1_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                container = (((msCompData).cx1) as i16);
                ret = checkLimitsMinMax((((&raw mut (container))) as *mut i16), (1 as i32), (1 as i32), (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax MS CX1 failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s MS KEY CX1 TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s MS KEY CX1 TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
            } else {
                logError((0 as i32), ((b"%s MS KEY CX1 TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            kfree(((thresholds) as *const core::ffi::c_void));
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            logError((0 as i32), ((b"%s MS KEY CX2 TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).MutualKeyCx2) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_KEY_CX2_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((msCompData).header).force_node))) || (((tcolumns) != (((msCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_KEY_CX2_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_KEY_CX2_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((msCompData).header).force_node))) || (((tcolumns) != (((msCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_KEY_CX2_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMap((msCompData).node_data, ((msCompData).header).force_node, ((msCompData).header).sense_node, thresholds_min, thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMap MS KEY CX2 failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s MS KEY CX2 TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s MS KEY CX2 TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_min) as *const core::ffi::c_void));
                thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s MS CX2 TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s MS KEY TOTAL CX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).MutualKeyCxTotal) == ((1 as i32))) {
                ret = readTotMutualSenseCompensationData(info, (((84 as i32)) as u8), (((&raw mut (totCompData))) as *mut TotMutualSenseData));
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: computeTotalCx failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_KEY_TOTAL_CX_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((totCompData).header).force_node))) || (((tcolumns) != (((totCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_KEY_TOTAL_CX_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_KEY_TOTAL_CX_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((totCompData).header).force_node))) || (((tcolumns) != (((totCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_KEY_TOTAL_CX_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapTotal((totCompData).node_data, ((totCompData).header).force_node, ((totCompData).header).sense_node, thresholds_min, thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMap  MS TOTAL KEY CX TEST failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s MS KEY TOTAL CX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s MS KEY TOTAL CX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_min) as *const core::ffi::c_void));
                thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree((((totCompData).node_data) as *const core::ffi::c_void));
                (totCompData).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
            } else {
                logError((0 as i32), ((b"%s MS KEY TOTAL CX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
        } // label: ERROR
        logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        if ((count_fail) == ((0 as i32))) {
            logError((0 as i32), ((b"%s MS KEY CX testes finished!.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            kfree((((msCompData).node_data) as *const core::ffi::c_void));
            (msCompData).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i8);
            return (0 as i32);
        } else {
            print_frame_i8(((b"MS Key Init Data (Cx2) =\0".as_ptr()) as *mut u8), array1dTo2d_i8((msCompData).node_data, (msCompData).node_data_size, ((msCompData).header).sense_node), ((msCompData).header).force_node, ((msCompData).header).sense_node);
            logError((0 as i32), ((b"%s MS Key CX testes finished!.................FAILED  fails_count = %d\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), count_fail);
            if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds) as *const core::ffi::c_void));
            }
            if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds_min) as *const core::ffi::c_void));
            }
            if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds_max) as *const core::ffi::c_void));
            }
            if (((msCompData).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i8))) {
                kfree((((msCompData).node_data) as *const core::ffi::c_void));
            }
            if (((totCompData).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
                kfree((((totCompData).node_data) as *const core::ffi::c_void));
            }
            return ((-2130313216i128) as i32);
        }
    } // label: ERROR_LIMITS
    if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds) as *const core::ffi::c_void));
    }
    if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds_min) as *const core::ffi::c_void));
    }
    if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds_max) as *const core::ffi::c_void));
    }
    if (((msCompData).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i8))) {
        kfree((((msCompData).node_data) as *const core::ffi::c_void));
    }
    if (((totCompData).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        kfree((((totCompData).node_data) as *const core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 3182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn production_test_ms_cx_lp(mut info: *mut fts_ts_info, mut path_limits: *mut u8, mut stop_on_fail: i32, mut todo: *mut TestToDo) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut count_fail: i32 = 0 as i32;
    let mut thresholds: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut thresholds_min: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut thresholds_max: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut trows: i32 = 0 as i32;
    let mut tcolumns: i32 = 0 as i32;
    let mut msCompData: MutualSenseData = core::mem::zeroed::<MutualSenseData>();
    let mut totCompData: TotMutualSenseData = core::mem::zeroed::<TotMutualSenseData>();
    let mut adjhor: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut adjvert: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut container: u16 = 0 as u16;
    let mut total_adjhor: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut total_adjvert: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    '__lbl_ERROR_LIMITS: {
        '__lbl_ERROR: {
            count_fail = (0 as i32);
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            total_adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
            total_adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
            logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            logError((0 as i32), ((b"%s MS LP CX Testes are starting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            ret = readMutualSenseCompensationData(info, (((17 as i32)) as u8), (((&raw mut (msCompData))) as *mut MutualSenseData));
            if ((ret) < ((0 as i32))) {
                logError((1 as i32), ((b"%s production_test_data: readMutualSenseCompensationData failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                return ((ret) | ((((2164260864 as u32)) as i32)));
            }
            ret = readTotMutualSenseCompensationData(info, (((81 as i32)) as u8), (((&raw mut (totCompData))) as *mut TotMutualSenseData));
            if ((ret) < ((0 as i32))) {
                logError((1 as i32), ((b"%s production_test_data: readTotMutualSenseCompensationData failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                kfree((((msCompData).node_data) as *const core::ffi::c_void));
                (msCompData).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i8);
                return ((ret) | ((((2164260864 as u32)) as i32)));
            }
            logError((0 as i32), ((b"%s MS LP CX1 TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).MutualCx1LP) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_LOWPOWER_CX1_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_CX1_LP_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                container = (((msCompData).cx1) as u16);
                ret = checkLimitsMinMax((((((&raw mut (container))) as *mut u16)) as *mut i16), (1 as i32), (1 as i32), (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax MS LP CX1 failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s MS LP CX1 TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s MS LP CX1 TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
            } else {
                logError((0 as i32), ((b"%s MS LP CX1 TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            kfree(((thresholds) as *const core::ffi::c_void));
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            logError((0 as i32), ((b"%s MS LP CX2 MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).MutualCx2LP) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_LOWPOWER_CX2_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((msCompData).header).force_node))) || (((tcolumns) != (((msCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_CX2_LP_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_LOWPOWER_CX2_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((msCompData).header).force_node))) || (((tcolumns) != (((msCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_CX2_LP_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMap((msCompData).node_data, ((msCompData).header).force_node, ((msCompData).header).sense_node, thresholds_min, thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMap MS LP CX2 MIN MAX failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s MS LP CX2 MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s MS LP CX2 MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_min) as *const core::ffi::c_void));
                thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s MS LP CX2 MIN MAX TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s MS LP CX2 ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).MutualCx2AdjLP) == ((1 as i32))) {
                logError((0 as i32), ((b"%s MS LP CX2 ADJ HORIZ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = computeAdjHoriz((msCompData).node_data, ((msCompData).header).force_node, ((msCompData).header).sense_node, (((&raw mut (adjhor))) as *mut *mut u8));
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: computeAdjHoriz failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                logError((0 as i32), ((b"%s MS LP CX2 ADJ HORIZ computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_LOWPOWER_CX2_ADJ_HORIZONTAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((msCompData).header).force_node))) || (((tcolumns) != (((((msCompData).header).sense_node).wrapping_sub((1 as i32))))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_CX2_ADJH_LP_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapAdj(adjhor, ((msCompData).header).force_node, ((((msCompData).header).sense_node).wrapping_sub((1 as i32))), thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMapAdj CX2 ADJH LP failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s MS LP CX2 ADJ HORIZ TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s MS LP CX2 ADJ HORIZ TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((adjhor) as *const core::ffi::c_void));
                adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                logError((0 as i32), ((b"%s MS LP CX2 ADJ VERT TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = computeAdjVert((msCompData).node_data, ((msCompData).header).force_node, ((msCompData).header).sense_node, (((&raw mut (adjvert))) as *mut *mut u8));
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: computeAdjVert failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                logError((0 as i32), ((b"%s MS LP CX2 ADJ VERT computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_LOWPOWER_CX2_ADJ_VERTICAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((((msCompData).header).force_node).wrapping_sub((1 as i32)))))) || (((tcolumns) != (((msCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_CX2_ADJV_LP_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapAdj(adjvert, ((((msCompData).header).force_node).wrapping_sub((1 as i32))), ((((msCompData).header).sense_node).wrapping_sub((1 as i32))), thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMapAdj CX2 ADJV LP failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s MS LP CX2 ADJ HORIZ TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s MS LP CX2 ADJ VERT TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((adjvert) as *const core::ffi::c_void));
                adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            } else {
                logError((0 as i32), ((b"%s MS LP CX2 ADJ TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s MS TOTAL LP CX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((((*(todo)).MutualCxTotalLP) == ((1 as i32)))) || ((((*(todo)).MutualCxTotalAdjLP) == ((1 as i32))))) {
                logError((0 as i32), ((b"%s MS TOTAL LP CX MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).MutualCxTotalLP) == ((1 as i32))) {
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_LOWPOWER_TOTAL_CX_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((totCompData).header).force_node))) || (((tcolumns) != (((totCompData).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_TOTAL_CX_LP_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_LOWPOWER_TOTAL_CX_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((totCompData).header).force_node))) || (((tcolumns) != (((totCompData).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_TOTAL_CX_LP_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapTotal((totCompData).node_data, ((totCompData).header).force_node, ((totCompData).header).sense_node, thresholds_min, thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMap  MS TOTAL CX LP TEST failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s MS TOTAL CX LP MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s MS TOTAL CX LP MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_min) as *const core::ffi::c_void));
                    thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                } else {
                    logError((0 as i32), ((b"%s MS TOTAL CX LP MIN MAX TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                logError((0 as i32), ((b"%s MS TOTAL CX ADJ LP TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).MutualCxTotalAdjLP) == ((1 as i32))) {
                    logError((0 as i32), ((b"%s MS TOTAL CX ADJ HORIZ LP TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = computeAdjHorizTotal((totCompData).node_data, ((totCompData).header).force_node, ((totCompData).header).sense_node, (((&raw mut (total_adjhor))) as *mut *mut u16));
                    if ((ret) < ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: computeAdjHoriz failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    logError((0 as i32), ((b"%s MS TOTAL CX ADJ HORIZ LP computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_LOWPOWER_TOTAL_CX_ADJ_HORIZONTAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((totCompData).header).force_node))) || (((tcolumns) != (((((totCompData).header).sense_node).wrapping_sub((1 as i32))))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_TOTAL_CX_ADJH_LP_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapAdjTotal(total_adjhor, ((totCompData).header).force_node, ((((totCompData).header).sense_node).wrapping_sub((1 as i32))), thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMapAdj MS TOTAL CX ADJH LP failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s MS TOTAL CX ADJ HORIZ LP TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s MS TOTAL CX ADJ HORIZ LP TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((total_adjhor) as *const core::ffi::c_void));
                    total_adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                    logError((0 as i32), ((b"%s MS TOTAL CX ADJ VERT LP TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = computeAdjVertTotal((totCompData).node_data, ((totCompData).header).force_node, ((totCompData).header).sense_node, (((&raw mut (total_adjvert))) as *mut *mut u16));
                    if ((ret) < ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: computeAdjVert failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    logError((0 as i32), ((b"%s MS TOTAL CX ADJ VERT LP computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"MS_TOUCH_LOWPOWER_TOTAL_CX_ADJ_VERTICAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((((totCompData).header).force_node).wrapping_sub((1 as i32)))))) || (((tcolumns) != (((totCompData).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits MS_TOTAL_CX_ADJV_LP_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapAdjTotal(total_adjvert, ((((totCompData).header).force_node).wrapping_sub((1 as i32))), ((((totCompData).header).sense_node).wrapping_sub((1 as i32))), thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMapAdj MS TOTAL CX ADJV failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s MS TOTAL CX ADJ HORIZ LP TEST:.................FAIL\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s MS TOTAL CX ADJ VERT LP TEST:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((total_adjvert) as *const core::ffi::c_void));
                    total_adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                } else {
                    logError((0 as i32), ((b"%s MS TOTAL CX ADJ LP TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree((((totCompData).node_data) as *const core::ffi::c_void));
                (totCompData).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
            } else {
                logError((0 as i32), ((b"%s MS TOTAL CX LP TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
        } // label: ERROR
        logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        if ((count_fail) == ((0 as i32))) {
            logError((0 as i32), ((b"%s MS LP CX testes finished!.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            kfree((((msCompData).node_data) as *const core::ffi::c_void));
            (msCompData).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i8);
            return (0 as i32);
        } else {
            print_frame_i8(((b"MS LP Init Data (Cx2) =\0".as_ptr()) as *mut u8), array1dTo2d_i8((msCompData).node_data, (msCompData).node_data_size, ((msCompData).header).sense_node), ((msCompData).header).force_node, ((msCompData).header).sense_node);
            print_frame_short(((b" TOT MS LP Init Data (Cx) =\0".as_ptr()) as *mut u8), array1dTo2d_short((totCompData).node_data, (totCompData).node_data_size, ((totCompData).header).sense_node), ((totCompData).header).force_node, ((totCompData).header).sense_node);
            logError((0 as i32), ((b"%s MS LP CX testes finished!.................FAILED  fails_count = %d\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), count_fail);
            if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds) as *const core::ffi::c_void));
            }
            if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds_min) as *const core::ffi::c_void));
            }
            if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds_max) as *const core::ffi::c_void));
            }
            if ((adjhor) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                kfree(((adjhor) as *const core::ffi::c_void));
            }
            if ((adjvert) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                kfree(((adjvert) as *const core::ffi::c_void));
            }
            if (((totCompData).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
                kfree((((totCompData).node_data) as *const core::ffi::c_void));
            }
            if ((total_adjhor) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
                kfree(((total_adjhor) as *const core::ffi::c_void));
            }
            if ((total_adjvert) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
                kfree(((total_adjvert) as *const core::ffi::c_void));
            }
            if (((msCompData).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i8))) {
                kfree((((msCompData).node_data) as *const core::ffi::c_void));
            }
            return ((-2130313216i128) as i32);
        }
    } // label: ERROR_LIMITS
    if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds) as *const core::ffi::c_void));
    }
    if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds_min) as *const core::ffi::c_void));
    }
    if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds_max) as *const core::ffi::c_void));
    }
    if ((adjhor) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        kfree(((adjhor) as *const core::ffi::c_void));
    }
    if ((adjvert) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        kfree(((adjvert) as *const core::ffi::c_void));
    }
    if (((totCompData).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        kfree((((totCompData).node_data) as *const core::ffi::c_void));
    }
    if ((total_adjhor) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        kfree(((total_adjhor) as *const core::ffi::c_void));
    }
    if ((total_adjvert) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        kfree(((total_adjvert) as *const core::ffi::c_void));
    }
    if (((msCompData).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i8))) {
        kfree((((msCompData).node_data) as *const core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 3714
#[unsafe(no_mangle)]
pub unsafe extern "C" fn production_test_ss_raw(mut info: *mut fts_ts_info, mut path_limits: *mut u8, mut stop_on_fail: i32, mut todo: *mut TestToDo) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut count_fail: i32 = 0 as i32;
    let mut rows: i32 = 0 as i32;
    let mut columns: i32 = 0 as i32;
    let mut ssRawFrame: SelfSenseFrame = core::mem::zeroed::<SelfSenseFrame>();
    let mut thresholds: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut trows: i32 = 0 as i32;
    let mut tcolumns: i32 = 0 as i32;
    let mut thresholds_min: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut thresholds_max: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    '__lbl_ERROR_LIMITS: {
        count_fail = (0 as i32);
        thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
        thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
        thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
        logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        logError((0 as i32), ((b"%s SS RAW Testes are starting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        logError((0 as i32), ((b"%s Getting SS Frame...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        ret = setScanMode(info, (((3 as i32)) as u8), (0 as u8));
        msleep((((200 as i32)) as u32));
        { let __old = ret; let __nv = (__old | (setScanMode(info, (0 as u8), (0 as u8)))); ret = __nv; __nv };
        msleep((((50 as i32)) as u32));
        { let __old = ret; let __nv = (__old | (getSSFrame3(info, (0 as u32), (((&raw mut (ssRawFrame))) as *mut SelfSenseFrame)))); ret = __nv; __nv };
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s production_test_data: getSSFrame failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
            return ((ret) | ((((2164260864 as u32)) as i32)));
        }
        logError((0 as i32), ((b"%s SS RAW FORCE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        if (((((((*(todo)).SelfForceRaw) == ((1 as i32)))) || ((((*(todo)).SelfForceRawGap) == ((1 as i32)))))) || ((((*(todo)).SelfForceRawMap) == ((1 as i32))))) {
            columns = (1 as i32);
            rows = ((ssRawFrame).header).force_node;
            logError((0 as i32), ((b"%s SS RAW FORCE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceRaw) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_RAW_DATA_FORCE_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_RAW_FORCE_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMinMax((ssRawFrame).force_data, rows, columns, (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax SS RAW FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS RAW (PROXIMITY) FORCE MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    print_frame_short(((b"SS Raw force frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((ssRawFrame).force_data, ((rows).wrapping_mul(columns)), columns), rows, columns);
                    if (stop_on_fail) != 0 {
                        ret = ((-2130313216i128) as i32);
                        break '__lbl_ERROR_LIMITS;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS RAW FORCE MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds) as *const core::ffi::c_void));
                thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS RAW FORCE MIN MAX TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS RAW FORCE MAP MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceRawMap) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_RAW_DATA_FORCE_EACH_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (rows))) || (((tcolumns) != (columns)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_RAW_FORCE_EACH_NODE_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_RAW_DATA_FORCE_EACH_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (rows))) || (((tcolumns) != (columns)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_RAW_FORCE_EACH_NODE_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapTotal((ssRawFrame).force_data, rows, columns, thresholds_min, thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax SS RAW FORCE MAP failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS RAW FORCE MAP MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    print_frame_short(((b"SS Raw force frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((ssRawFrame).force_data, ((rows).wrapping_mul(columns)), columns), rows, columns);
                    if (stop_on_fail) != 0 {
                        ret = ((-2130313216i128) as i32);
                        break '__lbl_ERROR_LIMITS;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS RAW FORCE MAP MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                    kfree(((thresholds_min) as *const core::ffi::c_void));
                    thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                }
                if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                }
            } else {
                logError((0 as i32), ((b"%s SS RAW FORCE MAP MIN MAX TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            logError((0 as i32), ((b"%s SS RAW FORCE GAP TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceRawGap) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_RAW_DATA_FORCE_GAP\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((1 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_RAW_FORCE_GAP failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsGap((ssRawFrame).force_data, rows, columns, (*(thresholds).wrapping_offset(((0 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsGap SS RAW FORCE GAP failed... ERROR = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS RAW FORCE GAP TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    print_frame_short(((b"SS Raw force frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((ssRawFrame).force_data, ((rows).wrapping_mul(columns)), columns), rows, columns);
                    if (stop_on_fail) != 0 {
                        ret = ((-2130313216i128) as i32);
                        break '__lbl_ERROR_LIMITS;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS RAW FORCE GAP TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds) as *const core::ffi::c_void));
                thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS RAW FORCE GAP TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            kfree((((ssRawFrame).force_data) as *const core::ffi::c_void));
            (ssRawFrame).force_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
        } else {
            logError((0 as i32), ((b"%s SS RAW FORCE TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        }
        logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        logError((0 as i32), ((b"%s SS RAW SENSE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        if (((((((*(todo)).SelfSenseRaw) == ((1 as i32)))) || ((((*(todo)).SelfSenseRawGap) == ((1 as i32)))))) || ((((*(todo)).SelfSenseRawMap) == ((1 as i32))))) {
            columns = ((ssRawFrame).header).sense_node;
            rows = (1 as i32);
            logError((0 as i32), ((b"%s SS RAW SENSE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseRaw) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_RAW_DATA_SENSE_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_RAW_SENSE_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMinMax((ssRawFrame).sense_data, rows, columns, (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax SS RAW SENSE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS RAW SENSE MIN MAX TEST:.................FAIL\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    print_frame_short(((b"SS Raw sense frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((ssRawFrame).sense_data, ((rows).wrapping_mul(columns)), columns), rows, columns);
                    if (stop_on_fail) != 0 {
                        ret = ((-2130313216i128) as i32);
                        break '__lbl_ERROR_LIMITS;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS RAW SENSE MIN MAX TEST:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds) as *const core::ffi::c_void));
                thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS RAW SENSE MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS RAW SENSE MAP MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseRawMap) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_RAW_DATA_SENSE_EACH_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (rows))) || (((tcolumns) != (columns)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_RAW_SENSE_EACH_NODE_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_RAW_DATA_SENSE_EACH_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (rows))) || (((tcolumns) != (columns)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_RAW_SENSE_EACH_NODE_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapTotal((ssRawFrame).sense_data, rows, columns, thresholds_min, thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax SS RAW SENSE MAP failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS RAW SENSE MAP MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    print_frame_short(((b"SS Raw sense frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((ssRawFrame).sense_data, ((rows).wrapping_mul(columns)), columns), rows, columns);
                    if (stop_on_fail) != 0 {
                        ret = ((-2130313216i128) as i32);
                        break '__lbl_ERROR_LIMITS;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS RAW SENSE MAP MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                    kfree(((thresholds_min) as *const core::ffi::c_void));
                    thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                }
                if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                }
            } else {
                logError((0 as i32), ((b"%s SS RAW SENSE MAP MIN MAX TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            logError((0 as i32), ((b"%s SS RAW SENSE GAP TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseRawGap) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_RAW_DATA_SENSE_GAP\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((1 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_RAW_SENSE_GAP failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsGap((ssRawFrame).sense_data, rows, columns, (*(thresholds).wrapping_offset(((0 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsGap SS RAW SENSE GAP failed... ERROR = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS RAW SENSE GAP TEST:.................FAIL\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    print_frame_short(((b"SS Raw sense frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((ssRawFrame).sense_data, ((rows).wrapping_mul(columns)), columns), rows, columns);
                    if (stop_on_fail) != 0 {
                        ret = ((-2130313216i128) as i32);
                        break '__lbl_ERROR_LIMITS;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS RAW SENSE GAP TEST:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds) as *const core::ffi::c_void));
                thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS RAW SENSE GAP TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            kfree((((ssRawFrame).sense_data) as *const core::ffi::c_void));
            (ssRawFrame).sense_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
        } else {
            logError((0 as i32), ((b"%s SS RAW SENSE TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        }
        ret = production_test_ss_raw_lp(info, path_limits, stop_on_fail, todo);
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s production_test_data: production_test_ss_raw_lp failed... ERROR = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
            { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
        }
        logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        if ((count_fail) == ((0 as i32))) {
            logError((0 as i32), ((b"%s SS RAW testes finished!.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            return (0 as i32);
        } else {
            logError((0 as i32), ((b"%s SS RAW testes finished!.................FAILED  fails_count = %d\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), count_fail);
            return ((-2130313216i128) as i32);
        }
    } // label: ERROR_LIMITS
    if (((ssRawFrame).force_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        kfree((((ssRawFrame).force_data) as *const core::ffi::c_void));
    }
    if (((ssRawFrame).sense_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        kfree((((ssRawFrame).sense_data) as *const core::ffi::c_void));
    }
    if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds) as *const core::ffi::c_void));
    }
    if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds_min) as *const core::ffi::c_void));
    }
    if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds_max) as *const core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 4163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn production_test_ss_raw_lp(mut info: *mut fts_ts_info, mut path_limits: *mut u8, mut stop_on_fail: i32, mut todo: *mut TestToDo) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut count_fail: i32 = 0 as i32;
    let mut rows: i32 = 0 as i32;
    let mut columns: i32 = 0 as i32;
    let mut ssRawFrame: SelfSenseFrame = core::mem::zeroed::<SelfSenseFrame>();
    let mut thresholds: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut trows: i32 = 0 as i32;
    let mut tcolumns: i32 = 0 as i32;
    let mut thresholds_min: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut thresholds_max: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    '__lbl_ERROR_LIMITS: {
        count_fail = (0 as i32);
        thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
        thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
        thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
        logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        logError((0 as i32), ((b"%s SS RAW LP Testes are starting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        logError((0 as i32), ((b"%s Getting SS LP Frame...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        ret = setScanMode(info, (((3 as i32)) as u8), (((16 as i32)) as u8));
        msleep((((200 as i32)) as u32));
        { let __old = ret; let __nv = (__old | (setScanMode(info, (0 as u8), (0 as u8)))); ret = __nv; __nv };
        msleep((((50 as i32)) as u32));
        { let __old = ret; let __nv = (__old | (getSSFrame3(info, (((12 as i32)) as u32), (((&raw mut (ssRawFrame))) as *mut SelfSenseFrame)))); ret = __nv; __nv };
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s production_test_data: getSSFrame failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
            return ((ret) | ((((2164260864 as u32)) as i32)));
        }
        logError((0 as i32), ((b"%s SS RAW LP FORCE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        if (((((((((*(todo)).SelfForceRawLP) == ((1 as i32)))) || ((((*(todo)).SelfForceRawGapLP) == ((1 as i32)))))) || ((((*(todo)).SelfForceRawMapLP) == ((1 as i32)))))) && (((((ssRawFrame).header).force_node) != ((0 as i32))))) {
            columns = (1 as i32);
            rows = ((ssRawFrame).header).force_node;
            logError((0 as i32), ((b"%s SS RAW LP FORCE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceRawLP) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_RAW_LOWPOWER_DATA_FORCE_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_RAW_FORCE_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMinMax((ssRawFrame).force_data, rows, columns, (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax SS RAW FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS RAW LP FORCE MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    print_frame_short(((b"SS Raw LP force frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((ssRawFrame).force_data, ((rows).wrapping_mul(columns)), columns), rows, columns);
                    if (stop_on_fail) != 0 {
                        ret = ((-2130313216i128) as i32);
                        break '__lbl_ERROR_LIMITS;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS RAW LP FORCE MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds) as *const core::ffi::c_void));
                thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS RAW LP FORCE MIN MAX TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS RAW LP FORCE MAP MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceRawMapLP) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_RAW_LOWPOWER_DATA_FORCE_EACH_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (rows))) || (((tcolumns) != (columns)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_RAW_LP_FORCE_EACH_NODE_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_RAW_LOWPOWER_DATA_FORCE_EACH_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (rows))) || (((tcolumns) != (columns)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_RAW_LP_FORCE_EACH_NODE_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapTotal((ssRawFrame).force_data, rows, columns, thresholds_min, thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax SS RAW LP FORCE MAP failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS RAW LP FORCE MAP MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    print_frame_short(((b"SS Raw LP force frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((ssRawFrame).force_data, ((rows).wrapping_mul(columns)), columns), rows, columns);
                    if (stop_on_fail) != 0 {
                        ret = ((-2130313216i128) as i32);
                        break '__lbl_ERROR_LIMITS;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS RAW FORCE LP MAP MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                    kfree(((thresholds_min) as *const core::ffi::c_void));
                    thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                }
                if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                }
            } else {
                logError((0 as i32), ((b"%s SS RAW FORCE LP MAP MIN MAX TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            logError((0 as i32), ((b"%s SS RAW LP FORCE GAP TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceRawGapLP) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_RAW_LOWPOWER_DATA_FORCE_GAP\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((1 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_RAW_FORCE_GAP failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsGap((ssRawFrame).force_data, rows, columns, (*(thresholds).wrapping_offset(((0 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsGap SS RAW FORCE GAP failed... ERROR = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS RAW LP FORCE GAP TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    print_frame_short(((b"SS Raw LP force frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((ssRawFrame).force_data, ((rows).wrapping_mul(columns)), columns), rows, columns);
                    if (stop_on_fail) != 0 {
                        ret = ((-2130313216i128) as i32);
                        break '__lbl_ERROR_LIMITS;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS RAW LP FORCE GAP TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds) as *const core::ffi::c_void));
                thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS RAW LP FORCE GAP TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            kfree((((ssRawFrame).force_data) as *const core::ffi::c_void));
            (ssRawFrame).force_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
        } else {
            logError((0 as i32), ((b"%s SS RAW LP FORCE TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        }
        logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        logError((0 as i32), ((b"%s SS RAW LP SENSE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        if (((((((((*(todo)).SelfSenseRawLP) == ((1 as i32)))) || ((((*(todo)).SelfSenseRawGapLP) == ((1 as i32)))))) || ((((*(todo)).SelfSenseRawMapLP) == ((1 as i32)))))) && (((((ssRawFrame).header).sense_node) != ((0 as i32))))) {
            columns = ((ssRawFrame).header).sense_node;
            rows = (1 as i32);
            logError((0 as i32), ((b"%s SS RAW LP SENSE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseRawLP) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_RAW_LOWPOWER_DATA_SENSE_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_RAW_LP_SENSE_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMinMax((ssRawFrame).sense_data, rows, columns, (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax SS RAW LP SENSE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS RAW LP SENSE MIN MAX TEST:.................FAIL\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    print_frame_short(((b"SS Raw LP sense frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((ssRawFrame).sense_data, ((rows).wrapping_mul(columns)), columns), rows, columns);
                    if (stop_on_fail) != 0 {
                        ret = ((-2130313216i128) as i32);
                        break '__lbl_ERROR_LIMITS;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS RAW SENSE MIN MAX TEST:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds) as *const core::ffi::c_void));
                thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS RAW LP SENSE MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS RAW LP SENSE MAP MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseRawMapLP) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_RAW_LOWPOWER_DATA_SENSE_EACH_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (rows))) || (((tcolumns) != (columns)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_RAW_LP_SENSE_EACH_NODE_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_RAW_LOWPOWER_DATA_SENSE_EACH_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (rows))) || (((tcolumns) != (columns)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_RAW_LP_SENSE_EACH_NODE_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapTotal((ssRawFrame).sense_data, rows, columns, thresholds_min, thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax SS RAW LP SENSE MAP failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS RAW LP SENSE MAP MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    print_frame_short(((b"SS Raw LP sense frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((ssRawFrame).sense_data, ((rows).wrapping_mul(columns)), columns), rows, columns);
                    if (stop_on_fail) != 0 {
                        ret = ((-2130313216i128) as i32);
                        break '__lbl_ERROR_LIMITS;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS RAW LP SENSE MAP MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                    kfree(((thresholds_min) as *const core::ffi::c_void));
                    thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                }
                if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                }
            } else {
                logError((0 as i32), ((b"%s SS RAW LP SENSE MAP MIN MAX TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            logError((0 as i32), ((b"%s SS RAW LP SENSE GAP TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseRawGapLP) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_RAW_LOWPOWER_DATA_SENSE_GAP\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((1 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_RAW_LP_SENSE_GAP failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsGap((ssRawFrame).sense_data, rows, columns, (*(thresholds).wrapping_offset(((0 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsGap SS RAW LP SENSE GAP failed... ERROR = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS RAW LP SENSE GAP TEST:.................FAIL\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    print_frame_short(((b"SS Raw LP sense frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((ssRawFrame).sense_data, ((rows).wrapping_mul(columns)), columns), rows, columns);
                    if (stop_on_fail) != 0 {
                        ret = ((-2130313216i128) as i32);
                        break '__lbl_ERROR_LIMITS;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS RAW LP SENSE GAP TEST:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds) as *const core::ffi::c_void));
                thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS RAW LP SENSE GAP TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            kfree((((ssRawFrame).sense_data) as *const core::ffi::c_void));
            (ssRawFrame).sense_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
        } else {
            logError((0 as i32), ((b"%s SS RAW LP SENSE TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        }
        logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        if ((count_fail) == ((0 as i32))) {
            logError((0 as i32), ((b"%s SS RAW LP testes finished!.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            return (0 as i32);
        } else {
            logError((0 as i32), ((b"%s SS RAW LP testes finished!.................FAILED  fails_count = %d\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), count_fail);
            return ((-2130313216i128) as i32);
        }
    } // label: ERROR_LIMITS
    if (((ssRawFrame).force_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        kfree((((ssRawFrame).force_data) as *const core::ffi::c_void));
    }
    if (((ssRawFrame).sense_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        kfree((((ssRawFrame).sense_data) as *const core::ffi::c_void));
    }
    if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds) as *const core::ffi::c_void));
    }
    if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds_min) as *const core::ffi::c_void));
    }
    if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds_max) as *const core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 4603
#[unsafe(no_mangle)]
pub unsafe extern "C" fn production_test_ss_ix_cx(mut info: *mut fts_ts_info, mut path_limits: *mut u8, mut stop_on_fail: i32, mut todo: *mut TestToDo) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut count_fail: i32 = 0 as i32;
    let mut thresholds: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut trows: i32 = 0 as i32;
    let mut tcolumns: i32 = 0 as i32;
    let mut thresholds_min: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut thresholds_max: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut ssCompData: SelfSenseData = core::mem::zeroed::<SelfSenseData>();
    let mut totCompData: TotSelfSenseData = core::mem::zeroed::<TotSelfSenseData>();
    let mut adjhor: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut adjvert: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut container: i16 = 0 as i16;
    let mut total_adjhor: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut total_adjvert: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    '__lbl_ERROR_LIMITS: {
        '__lbl_ERROR: {
            count_fail = (0 as i32);
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            total_adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
            total_adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
            logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            logError((0 as i32), ((b"%s SS IX CX testes are starting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            ret = readSelfSenseCompensationData(info, (((18 as i32)) as u8), (((&raw mut (ssCompData))) as *mut SelfSenseData));
            if ((ret) < ((0 as i32))) {
                logError((1 as i32), ((b"%s production_test_data: readSelfSenseCompensationData failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                return ((ret) | ((((2164260864 as u32)) as i32)));
            }
            ret = readTotSelfSenseCompensationData(info, (((82 as i32)) as u8), (((&raw mut (totCompData))) as *mut TotSelfSenseData));
            if ((ret) < ((0 as i32))) {
                logError((1 as i32), ((b"%s production_test_data: readTotSelfSenseCompensationData failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                kfree((((ssCompData).ix2_fm) as *const core::ffi::c_void));
                kfree((((ssCompData).ix2_sn) as *const core::ffi::c_void));
                kfree((((ssCompData).cx2_fm) as *const core::ffi::c_void));
                kfree((((ssCompData).cx2_sn) as *const core::ffi::c_void));
                return ((ret) | ((((2164260864 as u32)) as i32)));
            }
            logError((0 as i32), ((b"%s SS IX1 FORCE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceIx1) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_IX1_FORCE_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX1_FORCE_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                container = (((ssCompData).f_ix1) as i16);
                ret = checkLimitsMinMax((((&raw mut (container))) as *mut i16), (1 as i32), (1 as i32), (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax SS IX1 FORCE TEST failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS IX1 FORCE TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
            } else {
                logError((0 as i32), ((b"%s SS IX1 FORCE TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            kfree(((thresholds) as *const core::ffi::c_void));
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            logError((0 as i32), ((b"%s SS IX2 FORCE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceIx2) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_IX2_FORCE_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((ssCompData).header).force_node))) || (((tcolumns) != ((1 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX2_FORCE_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_IX2_FORCE_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((ssCompData).header).force_node))) || (((tcolumns) != ((1 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX2_FORCE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapFromU((ssCompData).ix2_fm, ((ssCompData).header).force_node, (1 as i32), thresholds_min, thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS IX2 FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS IX2 FORCE MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS IX2 FORCE MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_min) as *const core::ffi::c_void));
                thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS IX2 FORCE MIN MAX TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS IX2 FORCE ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceIx2Adj) == ((1 as i32))) {
                logError((0 as i32), ((b"%s SS IX2 FORCE ADJVERT TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = computeAdjVertFromU((ssCompData).ix2_fm, ((ssCompData).header).force_node, (1 as i32), (((&raw mut (adjvert))) as *mut *mut u8));
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: computeAdjVert SS IX2 FORCE ADJV failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                logError((0 as i32), ((b"%s SS IX2 FORCE ADJV computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_IX2_ADJ_VERTICAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((((ssCompData).header).force_node).wrapping_sub((1 as i32)))))) || (((tcolumns) != ((1 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX2_FORCE_ADJV_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapAdj(adjvert, ((((ssCompData).header).force_node).wrapping_sub((1 as i32))), (1 as i32), thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS IX2 FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS IX2 FORCE ADJV TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS IX2 FORCE ADJV TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((adjvert) as *const core::ffi::c_void));
                adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            } else {
                logError((0 as i32), ((b"%s SS IX2 FORCE ADJ TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS TOTAL IX FORCE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((((*(todo)).SelfForceIxTotal) == ((1 as i32)))) || ((((*(todo)).SelfForceIxTotalAdj) == ((1 as i32))))) {
                logError((0 as i32), ((b"%s SS TOTAL IX FORCE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).SelfForceIxTotal) == ((1 as i32))) {
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_TOTAL_IX_FORCE_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((totCompData).header).force_node))) || (((tcolumns) != ((1 as i32))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_IX_FORCE_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_TOTAL_IX_FORCE_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((totCompData).header).force_node))) || (((tcolumns) != ((1 as i32))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_IX_FORCE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapTotalFromU((totCompData).ix_fm, ((totCompData).header).force_node, (1 as i32), thresholds_min, thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMap  SS TOTAL IX FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s SS TOTAL IX FORCE MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s SS TOTAL IX FORCE MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_min) as *const core::ffi::c_void));
                    thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                } else {
                    logError((0 as i32), ((b"%s SS TOTAL IX FORCE MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                logError((0 as i32), ((b"%s SS TOTAL IX FORCE ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).SelfForceIxTotalAdj) == ((1 as i32))) {
                    logError((0 as i32), ((b"%s SS TOTAL IX FORCE ADJVERT TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = computeAdjVertTotalFromU((totCompData).ix_fm, ((totCompData).header).force_node, (1 as i32), (((&raw mut (total_adjvert))) as *mut *mut u16));
                    if ((ret) < ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: computeAdjVert SS TOTAL IX FORCE ADJV failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    logError((0 as i32), ((b"%s SS TOTAL IX FORCE ADJV computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_TOTAL_IX_ADJ_VERTICAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((((totCompData).header).force_node).wrapping_sub((1 as i32)))))) || (((tcolumns) != ((1 as i32))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_IX_FORCE_ADJV_MAP_MAX... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapAdjTotal(total_adjvert, ((((totCompData).header).force_node).wrapping_sub((1 as i32))), (1 as i32), thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS TOTAL IX FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s SS TOTAL IX FORCE ADJV TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s SS TOTAL IX FORCE ADJV TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((total_adjvert) as *const core::ffi::c_void));
                    total_adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                } else {
                    logError((0 as i32), ((b"%s SS TOTAL IX FORCE ADJ TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
            } else {
                logError((0 as i32), ((b"%s SS TOTAL IX FORCE TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS IX1 SENSE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseIx1) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_IX1_SENSE_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX1_SENSE_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                container = (((ssCompData).s_ix1) as i16);
                ret = checkLimitsMinMax((((&raw mut (container))) as *mut i16), (1 as i32), (1 as i32), (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax SS IX1 SENSE TEST failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS IX1 SENSE TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
            } else {
                logError((0 as i32), ((b"%s SS IX1 SENSE TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            kfree(((thresholds) as *const core::ffi::c_void));
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            logError((0 as i32), ((b"%s SS IX2 SENSE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseIx2) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_IX2_SENSE_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((ssCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX2_SENSE_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_IX2_SENSE_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((ssCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX2_SENSE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapFromU((ssCompData).ix2_sn, (1 as i32), ((ssCompData).header).sense_node, thresholds_min, thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS IX2 SENSE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS IX2 SENSE MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS IX2 SENSE MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_min) as *const core::ffi::c_void));
                thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS IX2 SENSE MIN MAX TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS IX2 SENSE ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseIx2Adj) == ((1 as i32))) {
                logError((0 as i32), ((b"%s SS IX2 SENSE ADJHORIZ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = computeAdjHorizFromU((ssCompData).ix2_sn, (1 as i32), ((ssCompData).header).sense_node, (((&raw mut (adjhor))) as *mut *mut u8));
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: computeAdjHoriz SS IX2 SENSE ADJH failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                logError((0 as i32), ((b"%s SS IX2 SENSE ADJ HORIZ computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_IX2_ADJ_HORIZONTAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((((ssCompData).header).sense_node).wrapping_sub((1 as i32))))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX2_SENSE_ADJH_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapAdj(adjhor, (1 as i32), ((((ssCompData).header).sense_node).wrapping_sub((1 as i32))), thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMapAdj SS IX2 SENSE ADJH failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS IX2 SENSE ADJH TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS IX2 SENSE ADJH TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((adjhor) as *const core::ffi::c_void));
                adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            } else {
                logError((0 as i32), ((b"%s SS IX2 SENSE ADJ TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS TOTAL IX SENSE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((((*(todo)).SelfSenseIxTotal) == ((1 as i32)))) || ((((*(todo)).SelfSenseIxTotalAdj) == ((1 as i32))))) {
                logError((0 as i32), ((b"%s SS TOTAL IX SENSE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).SelfSenseIxTotal) == ((1 as i32))) {
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_TOTAL_IX_SENSE_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((totCompData).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_IX_SENSE_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_TOTAL_IX_SENSE_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((totCompData).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_IX_SENSE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapTotalFromU((totCompData).ix_sn, (1 as i32), ((totCompData).header).sense_node, thresholds_min, thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS TOTAL IX SENSE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s SS TOTAL IX SENSE MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s SS TOTAL IX SENSE MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_min) as *const core::ffi::c_void));
                    thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                } else {
                    logError((0 as i32), ((b"%s SS TOTAL IX SENSE MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                logError((0 as i32), ((b"%s SS TOTAL IX SENSE ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).SelfSenseIxTotalAdj) == ((1 as i32))) {
                    logError((0 as i32), ((b"%s SS TOTAL IX SENSE ADJHORIZ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = computeAdjHorizTotalFromU((totCompData).ix_sn, (1 as i32), ((totCompData).header).sense_node, (((&raw mut (total_adjhor))) as *mut *mut u16));
                    if ((ret) < ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: computeAdjHoriz SS TOTAL IX SENSE ADJH failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    logError((0 as i32), ((b"%s SS TOTAL IX SENSE ADJ HORIZ computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_TOTAL_IX_ADJ_HORIZONTAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((((totCompData).header).sense_node).wrapping_sub((1 as i32))))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_IX_SENSE_ADJH_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapAdjTotal(total_adjhor, (1 as i32), ((((totCompData).header).sense_node).wrapping_sub((1 as i32))), thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMapAdj SS TOTAL IX SENSE ADJH failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s SS TOTAL IX SENSE ADJH TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s SS TOTAL IX SENSE ADJH TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((total_adjhor) as *const core::ffi::c_void));
                    total_adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                } else {
                    logError((0 as i32), ((b"%s SS TOTAL IX SENSE ADJ TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
            } else {
                logError((0 as i32), ((b"%s SS TOTAL IX SENSE TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS CX1 FORCE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceCx1) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_CX1_FORCE_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_CX1_FORCE_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                container = (((ssCompData).f_cx1) as i16);
                ret = checkLimitsMinMax((((&raw mut (container))) as *mut i16), (1 as i32), (1 as i32), (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax SS CX1 FORCE TEST failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS CX1 FORCE TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds) as *const core::ffi::c_void));
                thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS CX1 FORCE TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS CX2 FORCE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceCx2) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_CX2_FORCE_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((ssCompData).header).force_node))) || (((tcolumns) != ((1 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_CX2_FORCE_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_CX2_FORCE_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((ssCompData).header).force_node))) || (((tcolumns) != ((1 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_CX2_FORCE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMap((ssCompData).cx2_fm, ((ssCompData).header).force_node, (1 as i32), thresholds_min, thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS CX2 FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS CX2 FORCE MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS CX2 FORCE MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_min) as *const core::ffi::c_void));
                thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS CX2 FORCE MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS CX2 FORCE ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceCx2Adj) == ((1 as i32))) {
                logError((0 as i32), ((b"%s SS CX2 FORCE ADJVERT TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = computeAdjVert((ssCompData).cx2_fm, ((ssCompData).header).force_node, (1 as i32), (((&raw mut (adjvert))) as *mut *mut u8));
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: computeAdjVert SS CX2 FORCE ADJV failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                logError((0 as i32), ((b"%s SS CX2 FORCE ADJV computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_CX2_ADJ_VERTICAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((((ssCompData).header).force_node).wrapping_sub((1 as i32)))))) || (((tcolumns) != ((1 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_CX2_FORCE_ADJV_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapAdj(adjvert, ((((ssCompData).header).force_node).wrapping_sub((1 as i32))), (1 as i32), thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS IX2 FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS CX2 FORCE ADJV TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS CX2 FORCE ADJV TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((adjvert) as *const core::ffi::c_void));
                adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            } else {
                logError((0 as i32), ((b"%s SS CX2 FORCE ADJ TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS TOTAL CX FORCE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((((*(todo)).SelfForceCxTotal) == ((1 as i32)))) || ((((*(todo)).SelfForceCxTotalAdj) == ((1 as i32))))) {
                logError((0 as i32), ((b"%s SS TOTAL CX FORCE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).SelfForceCxTotal) == ((1 as i32))) {
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_TOTAL_CX_FORCE_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((totCompData).header).force_node))) || (((tcolumns) != ((1 as i32))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_CX_FORCE_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_TOTAL_CX_FORCE_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((totCompData).header).force_node))) || (((tcolumns) != ((1 as i32))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_CX_FORCE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapTotal((totCompData).cx_fm, ((totCompData).header).force_node, (1 as i32), thresholds_min, thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS TOTAL FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s SS TOTAL FORCE MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s SS TOTAL FORCE MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_min) as *const core::ffi::c_void));
                    thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                } else {
                    logError((0 as i32), ((b"%s SS TOTAL CX FORCE MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                logError((0 as i32), ((b"%s SS TOTAL CX FORCE ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).SelfForceCxTotalAdj) == ((1 as i32))) {
                    logError((0 as i32), ((b"%s SS TOTAL CX FORCE ADJVERT TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = computeAdjVertTotal((totCompData).cx_fm, ((totCompData).header).force_node, (1 as i32), (((&raw mut (total_adjvert))) as *mut *mut u16));
                    if ((ret) < ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: computeAdjVert SS TOTAL CX FORCE ADJV failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    logError((0 as i32), ((b"%s SS TOTAL CX FORCE ADJV computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_TOTAL_CX_ADJ_VERTICAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((((totCompData).header).force_node).wrapping_sub((1 as i32)))))) || (((tcolumns) != ((1 as i32))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_CX_FORCE_ADJV_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapAdjTotal(total_adjvert, ((((totCompData).header).force_node).wrapping_sub((1 as i32))), (1 as i32), thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS TOTAL CX FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s SS TOTAL CX FORCE ADJV TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s SS TOTAL CX FORCE ADJV TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((total_adjvert) as *const core::ffi::c_void));
                    total_adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                } else {
                    logError((0 as i32), ((b"%s SS TOTAL CX FORCE ADJ TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
            } else {
                logError((0 as i32), ((b"%s SS TOTAL CX FORCE TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS CX1 SENSE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseCx1) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_CX1_SENSE_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_CX1_SENSE_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                container = (((ssCompData).s_cx1) as i16);
                ret = checkLimitsMinMax((((&raw mut (container))) as *mut i16), (1 as i32), (1 as i32), (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax SS CX1 SENSE TEST failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS CX1 SENSE TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds) as *const core::ffi::c_void));
                thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS CX1 SENSE TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS CX2 SENSE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseCx2) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_CX2_SENSE_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((ssCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_CX2_SENSE_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_CX2_SENSE_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((ssCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_CX2_SENSE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMap((ssCompData).cx2_sn, (1 as i32), ((ssCompData).header).sense_node, thresholds_min, thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS CX2 SENSE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS CX2 SENSE MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS CX2 SENSE MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_min) as *const core::ffi::c_void));
                thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS CX2 SENSE MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS CX2 SENSE ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseCx2Adj) == ((1 as i32))) {
                logError((0 as i32), ((b"%s SS CX2 SENSE ADJHORIZ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = computeAdjHoriz((ssCompData).cx2_sn, (1 as i32), ((ssCompData).header).sense_node, (((&raw mut (adjhor))) as *mut *mut u8));
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: computeAdjHoriz SS CX2 SENSE ADJH failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                logError((0 as i32), ((b"%s SS CX2 SENSE ADJH computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_CX2_ADJ_HORIZONTAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((((ssCompData).header).sense_node).wrapping_sub((1 as i32))))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX2_SENSE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapAdj(adjhor, (1 as i32), ((((ssCompData).header).sense_node).wrapping_sub((1 as i32))), thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMapAdj SS CX2 SENSE ADJH failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS CX2 SENSE ADJH TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS CX2 SENSE ADJH TEST:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((adjhor) as *const core::ffi::c_void));
                adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            } else {
                logError((0 as i32), ((b"%s SS CX2 SENSE ADJ TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS TOTAL CX SENSE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((((*(todo)).SelfSenseCxTotal) == ((1 as i32)))) || ((((*(todo)).SelfSenseCxTotalAdj) == ((1 as i32))))) {
                logError((0 as i32), ((b"%s SS TOTAL CX SENSE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).SelfSenseCxTotal) == ((1 as i32))) {
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_TOTAL_CX_SENSE_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((totCompData).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_CX_SENSE_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_TOTAL_CX_SENSE_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((totCompData).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_CX_SENSE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapTotal((totCompData).cx_sn, (1 as i32), ((totCompData).header).sense_node, thresholds_min, thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS TOTAL CX SENSE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s SS TOTAL CX SENSE MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s SS TOTAL CX SENSE MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_min) as *const core::ffi::c_void));
                    thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                } else {
                    logError((0 as i32), ((b"%s SS TOTAL CX SENSE MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                logError((0 as i32), ((b"%s SS TOTAL CX SENSE ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).SelfSenseCxTotalAdj) == ((1 as i32))) {
                    logError((0 as i32), ((b"%s SS TOTAL CX SENSE ADJHORIZ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = computeAdjHorizTotal((totCompData).cx_sn, (1 as i32), ((totCompData).header).sense_node, (((&raw mut (total_adjhor))) as *mut *mut u16));
                    if ((ret) < ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: computeAdjHoriz SS TOTAL CX SENSE ADJH failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    logError((0 as i32), ((b"%s SS TOTAL CX SENSE ADJ HORIZ computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_TOTAL_CX_ADJ_HORIZONTAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((((totCompData).header).sense_node).wrapping_sub((1 as i32))))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_CX_SENSE_ADJH_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapAdjTotal(total_adjhor, (1 as i32), ((((totCompData).header).sense_node).wrapping_sub((1 as i32))), thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMapAdj SS TOTAL CX SENSE ADJH failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s SS TOTAL CX SENSE ADJH TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s SS TOTAL CX SENSE ADJH TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((total_adjhor) as *const core::ffi::c_void));
                    total_adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                } else {
                    logError((0 as i32), ((b"%s SS TOTAL CX SENSE ADJ TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
            } else {
                logError((0 as i32), ((b"%s SS TOTAL CX SENSE TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            if (((((((((((((((((((((*(todo)).SelfSenseCx1LP) | ((*(todo)).SelfSenseCx2LP))) | ((*(todo)).SelfSenseCx2AdjLP))) | ((*(todo)).SelfSenseCxTotalLP))) | ((*(todo)).SelfSenseCxTotalAdjLP))) | ((*(todo)).SelfSenseIx1LP))) | ((*(todo)).SelfSenseIx2LP))) | ((*(todo)).SelfSenseIx2AdjLP))) | ((*(todo)).SelfSenseIxTotalLP))) | ((*(todo)).SelfSenseIxTotalAdjLP))) == ((1 as i32))) {
                ret = production_test_ss_ix_cx_lp(info, path_limits, stop_on_fail, todo);
                if ((ret) < ((0 as i32))) {
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    logError((1 as i32), ((b"%s production_test_data: production_test_ss_ix_cx_lp failed... ERROR = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    break '__lbl_ERROR;
                }
            } else {
                logError((0 as i32), ((b"%s SS IX CX LP TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
        } // label: ERROR
        logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        if ((count_fail) == ((0 as i32))) {
            kfree((((ssCompData).ix2_fm) as *const core::ffi::c_void));
            (ssCompData).ix2_fm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            kfree((((ssCompData).ix2_sn) as *const core::ffi::c_void));
            (ssCompData).ix2_sn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            kfree((((ssCompData).cx2_fm) as *const core::ffi::c_void));
            (ssCompData).cx2_fm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i8);
            kfree((((ssCompData).cx2_sn) as *const core::ffi::c_void));
            (ssCompData).cx2_sn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i8);
            kfree((((totCompData).ix_fm) as *const core::ffi::c_void));
            (totCompData).ix_fm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
            kfree((((totCompData).ix_sn) as *const core::ffi::c_void));
            (totCompData).ix_sn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
            kfree((((totCompData).cx_fm) as *const core::ffi::c_void));
            (totCompData).cx_fm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
            kfree((((totCompData).cx_sn) as *const core::ffi::c_void));
            (totCompData).cx_sn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
            logError((0 as i32), ((b"%s SS IX CX testes finished!.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            return (0 as i32);
        } else {
            print_frame_u8(((b"SS Init Data Ix2_fm = \0".as_ptr()) as *mut u8), array1dTo2d_u8((ssCompData).ix2_fm, ((ssCompData).header).force_node, (1 as i32)), ((ssCompData).header).force_node, (1 as i32));
            print_frame_i8(((b"SS Init Data Cx2_fm = \0".as_ptr()) as *mut u8), array1dTo2d_i8((ssCompData).cx2_fm, ((ssCompData).header).force_node, (1 as i32)), ((ssCompData).header).force_node, (1 as i32));
            print_frame_u8(((b"SS Init Data Ix2_sn = \0".as_ptr()) as *mut u8), array1dTo2d_u8((ssCompData).ix2_sn, ((ssCompData).header).sense_node, ((ssCompData).header).sense_node), (1 as i32), ((ssCompData).header).sense_node);
            print_frame_i8(((b"SS Init Data Cx2_sn = \0".as_ptr()) as *mut u8), array1dTo2d_i8((ssCompData).cx2_sn, ((ssCompData).header).sense_node, ((ssCompData).header).sense_node), (1 as i32), ((ssCompData).header).sense_node);
            print_frame_u16(((b"TOT SS Init Data Ix_fm = \0".as_ptr()) as *mut u8), array1dTo2d_u16((totCompData).ix_fm, ((totCompData).header).force_node, (1 as i32)), ((totCompData).header).force_node, (1 as i32));
            print_frame_short(((b"TOT SS Init Data Cx_fm = \0".as_ptr()) as *mut u8), array1dTo2d_short((totCompData).cx_fm, ((totCompData).header).force_node, (1 as i32)), ((totCompData).header).force_node, (1 as i32));
            print_frame_u16(((b"TOT SS Init Data Ix_sn = \0".as_ptr()) as *mut u8), array1dTo2d_u16((totCompData).ix_sn, ((totCompData).header).sense_node, ((totCompData).header).sense_node), (1 as i32), ((totCompData).header).sense_node);
            print_frame_short(((b"TOT SS Init Data Cx_sn = \0".as_ptr()) as *mut u8), array1dTo2d_short((totCompData).cx_sn, ((totCompData).header).sense_node, ((totCompData).header).sense_node), (1 as i32), ((totCompData).header).sense_node);
            logError((0 as i32), ((b"%s SS IX CX testes finished!.................FAILED  fails_count = %d\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), count_fail);
            if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds) as *const core::ffi::c_void));
            }
            if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds_min) as *const core::ffi::c_void));
            }
            if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds_max) as *const core::ffi::c_void));
            }
            if ((adjhor) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                kfree(((adjhor) as *const core::ffi::c_void));
            }
            if ((adjvert) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                kfree(((adjvert) as *const core::ffi::c_void));
            }
            if ((total_adjhor) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
                kfree(((total_adjhor) as *const core::ffi::c_void));
            }
            if ((total_adjvert) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
                kfree(((total_adjvert) as *const core::ffi::c_void));
            }
            if (((ssCompData).ix2_fm) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                kfree((((ssCompData).ix2_fm) as *const core::ffi::c_void));
            }
            if (((ssCompData).ix2_sn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                kfree((((ssCompData).ix2_sn) as *const core::ffi::c_void));
            }
            if (((ssCompData).cx2_fm) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i8))) {
                kfree((((ssCompData).cx2_fm) as *const core::ffi::c_void));
            }
            if (((ssCompData).cx2_sn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i8))) {
                kfree((((ssCompData).cx2_sn) as *const core::ffi::c_void));
            }
            if (((totCompData).ix_fm) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
                kfree((((totCompData).ix_fm) as *const core::ffi::c_void));
            }
            if (((totCompData).ix_sn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
                kfree((((totCompData).ix_sn) as *const core::ffi::c_void));
            }
            if (((totCompData).cx_fm) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
                kfree((((totCompData).cx_fm) as *const core::ffi::c_void));
            }
            if (((totCompData).cx_sn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
                kfree((((totCompData).cx_sn) as *const core::ffi::c_void));
            }
            return ((-2130313216i128) as i32);
        }
    } // label: ERROR_LIMITS
    if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds) as *const core::ffi::c_void));
    }
    if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds_min) as *const core::ffi::c_void));
    }
    if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds_max) as *const core::ffi::c_void));
    }
    if ((adjhor) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        kfree(((adjhor) as *const core::ffi::c_void));
    }
    if ((adjvert) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        kfree(((adjvert) as *const core::ffi::c_void));
    }
    if ((total_adjhor) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        kfree(((total_adjhor) as *const core::ffi::c_void));
    }
    if ((total_adjvert) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        kfree(((total_adjvert) as *const core::ffi::c_void));
    }
    if (((ssCompData).ix2_fm) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        kfree((((ssCompData).ix2_fm) as *const core::ffi::c_void));
    }
    if (((ssCompData).ix2_sn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        kfree((((ssCompData).ix2_sn) as *const core::ffi::c_void));
    }
    if (((ssCompData).cx2_fm) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i8))) {
        kfree((((ssCompData).cx2_fm) as *const core::ffi::c_void));
    }
    if (((ssCompData).cx2_sn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i8))) {
        kfree((((ssCompData).cx2_sn) as *const core::ffi::c_void));
    }
    if (((totCompData).ix_fm) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        kfree((((totCompData).ix_fm) as *const core::ffi::c_void));
    }
    if (((totCompData).ix_sn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        kfree((((totCompData).ix_sn) as *const core::ffi::c_void));
    }
    if (((totCompData).cx_fm) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        kfree((((totCompData).cx_fm) as *const core::ffi::c_void));
    }
    if (((totCompData).cx_sn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        kfree((((totCompData).cx_sn) as *const core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 5974
#[unsafe(no_mangle)]
pub unsafe extern "C" fn production_test_ss_ix_cx_lp(mut info: *mut fts_ts_info, mut path_limits: *mut u8, mut stop_on_fail: i32, mut todo: *mut TestToDo) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut count_fail: i32 = 0 as i32;
    let mut thresholds: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut trows: i32 = 0 as i32;
    let mut tcolumns: i32 = 0 as i32;
    let mut thresholds_min: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut thresholds_max: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut ssCompData: SelfSenseData = core::mem::zeroed::<SelfSenseData>();
    let mut totCompData: TotSelfSenseData = core::mem::zeroed::<TotSelfSenseData>();
    let mut adjhor: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut adjvert: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut container: i16 = 0 as i16;
    let mut total_adjhor: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut total_adjvert: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    '__lbl_ERROR_LIMITS: {
        '__lbl_ERROR: {
            count_fail = (0 as i32);
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            total_adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
            total_adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
            logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            logError((0 as i32), ((b"%s SS LP IX CX testes are starting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            ret = readSelfSenseCompensationData(info, (((19 as i32)) as u8), (((&raw mut (ssCompData))) as *mut SelfSenseData));
            if ((ret) < ((0 as i32))) {
                logError((1 as i32), ((b"%s production_test_data: readSelfSenseCompensationData failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                return ((ret) | ((((2164260864 as u32)) as i32)));
            }
            ret = readTotSelfSenseCompensationData(info, (((83 as i32)) as u8), (((&raw mut (totCompData))) as *mut TotSelfSenseData));
            if ((ret) < ((0 as i32))) {
                logError((1 as i32), ((b"%s production_test_data: readTotSelfSenseCompensationData failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                kfree((((ssCompData).ix2_fm) as *const core::ffi::c_void));
                kfree((((ssCompData).ix2_sn) as *const core::ffi::c_void));
                kfree((((ssCompData).cx2_fm) as *const core::ffi::c_void));
                kfree((((ssCompData).cx2_sn) as *const core::ffi::c_void));
                return ((ret) | ((((2164260864 as u32)) as i32)));
            }
            logError((0 as i32), ((b"%s SS IX1 LP FORCE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceIx1LP) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_IX1_FORCE_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX1_LP_FORCE_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                container = (((ssCompData).f_ix1) as i16);
                ret = checkLimitsMinMax((((&raw mut (container))) as *mut i16), (1 as i32), (1 as i32), (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax SS IX1 LP FORCE TEST failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS IX1 LP FORCE TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
            } else {
                logError((0 as i32), ((b"%s SS IX1 LP FORCE TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            kfree(((thresholds) as *const core::ffi::c_void));
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            logError((0 as i32), ((b"%s SS IX2 LP FORCE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceIx2LP) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_IX2_FORCE_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((ssCompData).header).force_node))) || (((tcolumns) != ((1 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX2_LP_FORCE_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_IX2_FORCE_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((ssCompData).header).force_node))) || (((tcolumns) != ((1 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX2_LP_FORCE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapFromU((ssCompData).ix2_fm, ((ssCompData).header).force_node, (1 as i32), thresholds_min, thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS IX2 LP FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS IX2 LP FORCE MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS IX2 LP FORCE MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_min) as *const core::ffi::c_void));
                thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS IX2 LP FORCE MIN MAX TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS IX2 LP FORCE ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceIx2AdjLP) == ((1 as i32))) {
                logError((0 as i32), ((b"%s SS IX2 LP FORCE ADJVERT TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = computeAdjVertFromU((ssCompData).ix2_fm, ((ssCompData).header).force_node, (1 as i32), (((&raw mut (adjvert))) as *mut *mut u8));
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: computeAdjVert SS IX2 LP FORCE ADJV failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                logError((0 as i32), ((b"%s SS IX2 LP FORCE ADJV computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_IX2_ADJ_VERTICAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((((ssCompData).header).force_node).wrapping_sub((1 as i32)))))) || (((tcolumns) != ((1 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX2_LP_FORCE_ADJV_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapAdj(adjvert, ((((ssCompData).header).force_node).wrapping_sub((1 as i32))), (1 as i32), thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS IX2 LP FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS IX2 LP FORCE ADJV TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS IX2 LP FORCE ADJV TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((adjvert) as *const core::ffi::c_void));
                adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            } else {
                logError((0 as i32), ((b"%s SS IX2 LP FORCE ADJ TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS TOTAL IX LP FORCE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((((*(todo)).SelfForceIxTotalLP) == ((1 as i32)))) || ((((*(todo)).SelfForceIxTotalAdjLP) == ((1 as i32))))) {
                logError((0 as i32), ((b"%s SS TOTAL IX LP FORCE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).SelfForceIxTotalLP) == ((1 as i32))) {
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_TOTAL_IX_FORCE_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((totCompData).header).force_node))) || (((tcolumns) != ((1 as i32))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_IX_LP_FORCE_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_TOTAL_IX_FORCE_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((totCompData).header).force_node))) || (((tcolumns) != ((1 as i32))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_IX_LP_FORCE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapTotalFromU((totCompData).ix_fm, ((totCompData).header).force_node, (1 as i32), thresholds_min, thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMap  SS TOTAL IX LP FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s SS TOTAL IX LP FORCE MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s SS TOTAL IX LP FORCE MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_min) as *const core::ffi::c_void));
                    thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                } else {
                    logError((0 as i32), ((b"%s SS TOTAL IX LP FORCE MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                logError((0 as i32), ((b"%s SS TOTAL IX LP FORCE ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).SelfForceIxTotalAdjLP) == ((1 as i32))) {
                    logError((0 as i32), ((b"%s SS TOTAL IX LP FORCE ADJVERT TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = computeAdjVertTotalFromU((totCompData).ix_fm, ((totCompData).header).force_node, (1 as i32), (((&raw mut (total_adjvert))) as *mut *mut u16));
                    if ((ret) < ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: computeAdjVert SS TOTAL IX LP FORCE ADJV failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    logError((0 as i32), ((b"%s SS TOTAL IX LP FORCE ADJV computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_TOTAL_IX_ADJ_VERTICAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((((totCompData).header).force_node).wrapping_sub((1 as i32)))))) || (((tcolumns) != ((1 as i32))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_IX_LP_FORCE_ADJV_MAP_MAX... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapAdjTotal(total_adjvert, ((((totCompData).header).force_node).wrapping_sub((1 as i32))), (1 as i32), thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS TOTAL IX LP FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s SS TOTAL IX LP FORCE ADJV TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s SS TOTAL IX LP FORCE ADJV TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((total_adjvert) as *const core::ffi::c_void));
                    total_adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                } else {
                    logError((0 as i32), ((b"%s SS TOTAL IX LP FORCE ADJ TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
            } else {
                logError((0 as i32), ((b"%s SS TOTAL IX LP FORCE TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS IX1 LP SENSE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseIx1LP) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_IX1_SENSE_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX1_LP_SENSE_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                container = (((ssCompData).s_ix1) as i16);
                ret = checkLimitsMinMax((((&raw mut (container))) as *mut i16), (1 as i32), (1 as i32), (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax SS IX1 SENSE LP TEST failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS IX1 LP SENSE TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
            } else {
                logError((0 as i32), ((b"%s SS IX1 LP SENSE TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            kfree(((thresholds) as *const core::ffi::c_void));
            thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            logError((0 as i32), ((b"%s SS IX2 LP SENSE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseIx2LP) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_IX2_SENSE_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((ssCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX2_LP_SENSE_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_IX2_SENSE_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((ssCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX2_LP_SENSE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapFromU((ssCompData).ix2_sn, (1 as i32), ((ssCompData).header).sense_node, thresholds_min, thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS IX2 LP SENSE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS IX2 LP SENSE MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS IX2 LP SENSE MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_min) as *const core::ffi::c_void));
                thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS IX2 LP SENSE MIN MAX TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS IX2 LP SENSE ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseIx2AdjLP) == ((1 as i32))) {
                logError((0 as i32), ((b"%s SS IX2 SENSE ADJHORIZ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = computeAdjHorizFromU((ssCompData).ix2_sn, (1 as i32), ((ssCompData).header).sense_node, (((&raw mut (adjhor))) as *mut *mut u8));
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: computeAdjHoriz SS IX2 SENSE ADJH failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                logError((0 as i32), ((b"%s SS IX2 SENSE ADJ HORIZ computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_ACTIVE_IX2_ADJ_HORIZONTAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((((ssCompData).header).sense_node).wrapping_sub((1 as i32))))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX2_LP_SENSE_ADJH_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapAdj(adjhor, (1 as i32), ((((ssCompData).header).sense_node).wrapping_sub((1 as i32))), thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMapAdj SS IX2 LP SENSE ADJH failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS IX2 LP SENSE ADJH TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS IX2 LP SENSE ADJH TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((adjhor) as *const core::ffi::c_void));
                adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            } else {
                logError((0 as i32), ((b"%s SS IX2 LP SENSE ADJ TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS TOTAL IX LP SENSE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((((*(todo)).SelfSenseIxTotalLP) == ((1 as i32)))) || ((((*(todo)).SelfSenseIxTotalAdjLP) == ((1 as i32))))) {
                logError((0 as i32), ((b"%s SS TOTAL IX LP SENSE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).SelfSenseIxTotalLP) == ((1 as i32))) {
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_TOTAL_IX_SENSE_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((totCompData).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_IX_LP_SENSE_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_TOTAL_IX_SENSE_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((totCompData).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_IX_LP_SENSE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapTotalFromU((totCompData).ix_sn, (1 as i32), ((totCompData).header).sense_node, thresholds_min, thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS TOTAL IX LP SENSE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s SS TOTAL IX LP SENSE MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s SS TOTAL IX LP SENSE MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_min) as *const core::ffi::c_void));
                    thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                } else {
                    logError((0 as i32), ((b"%s SS TOTAL IX LP SENSE MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                logError((0 as i32), ((b"%s SS TOTAL IX LP SENSE ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).SelfSenseIxTotalAdjLP) == ((1 as i32))) {
                    logError((0 as i32), ((b"%s SS TOTAL IX LP SENSE ADJHORIZ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = computeAdjHorizTotalFromU((totCompData).ix_sn, (1 as i32), ((totCompData).header).sense_node, (((&raw mut (total_adjhor))) as *mut *mut u16));
                    if ((ret) < ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: computeAdjHoriz SS TOTAL IX LP SENSE ADJH failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    logError((0 as i32), ((b"%s SS TOTAL IX LP SENSE ADJ HORIZ computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_TOTAL_IX_ADJ_HORIZONTAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((((totCompData).header).sense_node).wrapping_sub((1 as i32))))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_IX_LP_SENSE_ADJH_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapAdjTotal(total_adjhor, (1 as i32), ((((totCompData).header).sense_node).wrapping_sub((1 as i32))), thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMapAdj SS TOTAL IX LP SENSE ADJH failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s SS TOTAL IX LP SENSE ADJH TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s SS TOTAL IX LP SENSE ADJH TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((total_adjhor) as *const core::ffi::c_void));
                    total_adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                } else {
                    logError((0 as i32), ((b"%s SS TOTAL IX LP SENSE ADJ TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
            } else {
                logError((0 as i32), ((b"%s SS TOTAL IX LP SENSE TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS CX1 LP FORCE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceCx1LP) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_CX1_FORCE_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_CX1_LP_FORCE_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                container = (((ssCompData).f_cx1) as i16);
                ret = checkLimitsMinMax((((&raw mut (container))) as *mut i16), (1 as i32), (1 as i32), (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax SS CX1 LP FORCE TEST failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS CX1 LP FORCE TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds) as *const core::ffi::c_void));
                thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS CX1 LP FORCE TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS CX2 LP FORCE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceCx2LP) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_CX2_FORCE_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((ssCompData).header).force_node))) || (((tcolumns) != ((1 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_CX2_LP_FORCE_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_CX2_FORCE_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((ssCompData).header).force_node))) || (((tcolumns) != ((1 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_CX2_LP_FORCE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMap((ssCompData).cx2_fm, ((ssCompData).header).force_node, (1 as i32), thresholds_min, thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS CX2 LP FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS CX2 LP FORCE MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS CX2 LP FORCE MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_min) as *const core::ffi::c_void));
                thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS CX2 LP FORCE MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS CX2 LP FORCE ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfForceCx2AdjLP) == ((1 as i32))) {
                logError((0 as i32), ((b"%s SS CX2 LP FORCE ADJVERT TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = computeAdjVert((ssCompData).cx2_fm, ((ssCompData).header).force_node, (1 as i32), (((&raw mut (adjvert))) as *mut *mut u8));
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: computeAdjVert SS CX2 LP FORCE ADJV failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                logError((0 as i32), ((b"%s SS CX2 LP FORCE ADJV computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_CX2_ADJ_VERTICAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != (((((ssCompData).header).force_node).wrapping_sub((1 as i32)))))) || (((tcolumns) != ((1 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_CX2_LP_FORCE_ADJV_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapAdj(adjvert, ((((ssCompData).header).force_node).wrapping_sub((1 as i32))), (1 as i32), thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS IX2 LP FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS CX2 LP FORCE ADJV TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS CX2 LP FORCE ADJV TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((adjvert) as *const core::ffi::c_void));
                adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            } else {
                logError((0 as i32), ((b"%s SS CX2 LP FORCE ADJ TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS TOTAL CX LP FORCE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((((*(todo)).SelfForceCxTotalLP) == ((1 as i32)))) || ((((*(todo)).SelfForceCxTotalAdjLP) == ((1 as i32))))) {
                logError((0 as i32), ((b"%s SS TOTAL CX LP FORCE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).SelfForceCxTotalLP) == ((1 as i32))) {
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_TOTAL_CX_FORCE_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((totCompData).header).force_node))) || (((tcolumns) != ((1 as i32))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_CX_LP_FORCE_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_TOTAL_CX_FORCE_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((totCompData).header).force_node))) || (((tcolumns) != ((1 as i32))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_CX_LP_FORCE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapTotal((totCompData).cx_fm, ((totCompData).header).force_node, (1 as i32), thresholds_min, thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS TOTAL LP FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s SS TOTAL FORCE LP MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s SS TOTAL FORCE LP MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_min) as *const core::ffi::c_void));
                    thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                } else {
                    logError((0 as i32), ((b"%s SS TOTAL CX LP FORCE MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                logError((0 as i32), ((b"%s SS TOTAL CX LP FORCE ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).SelfForceCxTotalAdjLP) == ((1 as i32))) {
                    logError((0 as i32), ((b"%s SS TOTAL CX LP FORCE ADJVERT TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = computeAdjVertTotal((totCompData).cx_fm, ((totCompData).header).force_node, (1 as i32), (((&raw mut (total_adjvert))) as *mut *mut u16));
                    if ((ret) < ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: computeAdjVert SS TOTAL CX LP FORCE ADJV failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    logError((0 as i32), ((b"%s SS TOTAL CX LP FORCE ADJV computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_TOTAL_CX_ADJ_VERTICAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != (((((totCompData).header).force_node).wrapping_sub((1 as i32)))))) || (((tcolumns) != ((1 as i32))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_CX_LP_FORCE_ADJV_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapAdjTotal(total_adjvert, ((((totCompData).header).force_node).wrapping_sub((1 as i32))), (1 as i32), thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS TOTAL CX LP FORCE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s SS TOTAL CX LP FORCE ADJV TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s SS TOTAL CX LP FORCE ADJV TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((total_adjvert) as *const core::ffi::c_void));
                    total_adjvert = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                } else {
                    logError((0 as i32), ((b"%s SS TOTAL CX LP FORCE ADJ TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
            } else {
                logError((0 as i32), ((b"%s SS TOTAL CX LP FORCE TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS CX1 LP SENSE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseCx1LP) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_CX1_SENSE_MIN_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != ((2 as i32))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_CX1_LP_SENSE_MIN_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                container = (((ssCompData).s_cx1) as i16);
                ret = checkLimitsMinMax((((&raw mut (container))) as *mut i16), (1 as i32), (1 as i32), (*(thresholds).wrapping_offset(((0 as i32)) as isize)), (*(thresholds).wrapping_offset(((1 as i32)) as isize)));
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMinMax SS CX1 LP SENSE TEST failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS CX1 LP SENSE TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds) as *const core::ffi::c_void));
                thresholds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS CX1 LP SENSE TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS CX2 LP SENSE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseCx2LP) == ((1 as i32))) {
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_CX2_SENSE_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((ssCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_CX2_LP_SENSE_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_CX2_SENSE_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((ssCompData).header).sense_node)))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_CX2_LP_SENSE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMap((ssCompData).cx2_sn, (1 as i32), ((ssCompData).header).sense_node, thresholds_min, thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS CX2 LP SENSE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS CX2 LP SENSE MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS CX2 LP SENSE MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_min) as *const core::ffi::c_void));
                thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
            } else {
                logError((0 as i32), ((b"%s SS CX2 LP SENSE MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS CX2 LP SENSE ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((*(todo)).SelfSenseCx2AdjLP) == ((1 as i32))) {
                logError((0 as i32), ((b"%s SS CX2 LP SENSE ADJHORIZ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = computeAdjHoriz((ssCompData).cx2_sn, (1 as i32), ((ssCompData).header).sense_node, (((&raw mut (adjhor))) as *mut *mut u8));
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: computeAdjHoriz SS CX2 LP SENSE ADJH failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                logError((0 as i32), ((b"%s SS CX2 LP SENSE ADJH computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_CX2_ADJ_HORIZONTAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((((ssCompData).header).sense_node).wrapping_sub((1 as i32))))))))) {
                    logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_IX2_SENSE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                    { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                    break '__lbl_ERROR_LIMITS;
                }
                ret = checkLimitsMapAdj(adjhor, (1 as i32), ((((ssCompData).header).sense_node).wrapping_sub((1 as i32))), thresholds_max);
                if ((ret) != ((0 as i32))) {
                    logError((1 as i32), ((b"%s production_test_data: checkLimitsMapAdj SS CX2 LP SENSE ADJH failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                    logError((0 as i32), ((b"%s SS CX2 LP SENSE ADJH TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                    if (stop_on_fail) != 0 {
                        break '__lbl_ERROR;
                    }
                } else {
                    logError((0 as i32), ((b"%s SS CX2 LP SENSE ADJH TEST:.................OK\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                kfree(((thresholds_max) as *const core::ffi::c_void));
                thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                kfree(((adjhor) as *const core::ffi::c_void));
                adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            } else {
                logError((0 as i32), ((b"%s SS CX2 LP SENSE ADJ TEST:.................SKIPPED\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
            logError((0 as i32), ((b"%s SS TOTAL CX LP SENSE TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            if (((((*(todo)).SelfSenseCxTotalLP) == ((1 as i32)))) || ((((*(todo)).SelfSenseCxTotalAdjLP) == ((1 as i32))))) {
                logError((0 as i32), ((b"%s SS TOTAL CX LP SENSE MIN MAX TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).SelfSenseCxTotalLP) == ((1 as i32))) {
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_TOTAL_CX_SENSE_MIN\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_min))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((totCompData).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_CX_LP_SENSE_MAP_MIN failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_TOTAL_CX_SENSE_MAX\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((totCompData).header).sense_node)))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_CX_LP_SENSE_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapTotal((totCompData).cx_sn, (1 as i32), ((totCompData).header).sense_node, thresholds_min, thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMap SS TOTAL CX LP SENSE failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s SS TOTAL CX LP SENSE MIN MAX TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s SS TOTAL CX LP SENSE MIN MAX TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_min) as *const core::ffi::c_void));
                    thresholds_min = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                } else {
                    logError((0 as i32), ((b"%s SS TOTAL CX LP SENSE MIN MAX TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
                logError((0 as i32), ((b"%s SS TOTAL CX LP SENSE ADJ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (((*(todo)).SelfSenseCxTotalAdjLP) == ((1 as i32))) {
                    logError((0 as i32), ((b"%s SS TOTAL CX LP SENSE ADJHORIZ TEST:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = computeAdjHorizTotal((totCompData).cx_sn, (1 as i32), ((totCompData).header).sense_node, (((&raw mut (total_adjhor))) as *mut *mut u16));
                    if ((ret) < ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: computeAdjHoriz SS TOTAL CX LP SENSE ADJH failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    logError((0 as i32), ((b"%s SS TOTAL CX LP SENSE ADJ HORIZ computed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    ret = parseProductionTestLimits(info, path_limits, (((&raw mut (limit_file))) as *mut LimitFile), ((b"SS_TOUCH_IDLE_TOTAL_CX_ADJ_HORIZONTAL\0".as_ptr()) as *mut u8), (((&raw mut (thresholds_max))) as *mut *mut i32), (((&raw mut (trows))) as *mut i32), (((&raw mut (tcolumns))) as *mut i32));
                    if ((((ret) < ((0 as i32)))) || (((((trows) != ((1 as i32)))) || (((tcolumns) != (((((totCompData).header).sense_node).wrapping_sub((1 as i32))))))))) {
                        logError((1 as i32), ((b"%s production_test_data: parseProductionTestLimits SS_TOTAL_CX_LP_SENSE_ADJH_MAP_MAX failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2164260864 as u32)) as i32));
                        { let __old = ret; let __nv = (__old | ((((2164260864 as u32)) as i32))); ret = __nv; __nv };
                        break '__lbl_ERROR_LIMITS;
                    }
                    ret = checkLimitsMapAdjTotal(total_adjhor, (1 as i32), ((((totCompData).header).sense_node).wrapping_sub((1 as i32))), thresholds_max);
                    if ((ret) != ((0 as i32))) {
                        logError((1 as i32), ((b"%s production_test_data: checkLimitsMapAdj SS TOTAL CX LP SENSE ADJH failed... ERROR COUNT = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                        logError((0 as i32), ((b"%s SS TOTAL CX LP SENSE ADJH TEST:.................FAIL\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = count_fail; let __nv = __old.wrapping_add((1 as i32)); count_fail = __nv; __nv };
                        if (stop_on_fail) != 0 {
                            break '__lbl_ERROR;
                        }
                    } else {
                        logError((0 as i32), ((b"%s SS TOTAL CX LP SENSE ADJH TEST:.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    }
                    kfree(((thresholds_max) as *const core::ffi::c_void));
                    thresholds_max = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
                    kfree(((total_adjhor) as *const core::ffi::c_void));
                    total_adjhor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                } else {
                    logError((0 as i32), ((b"%s SS TOTAL CX LP SENSE ADJ TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                }
            } else {
                logError((0 as i32), ((b"%s SS TOTAL CX LP SENSE TEST:.................SKIPPED\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            }
        } // label: ERROR
        logError((0 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        if ((count_fail) == ((0 as i32))) {
            kfree((((ssCompData).ix2_fm) as *const core::ffi::c_void));
            (ssCompData).ix2_fm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            kfree((((ssCompData).ix2_sn) as *const core::ffi::c_void));
            (ssCompData).ix2_sn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            kfree((((ssCompData).cx2_fm) as *const core::ffi::c_void));
            (ssCompData).cx2_fm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i8);
            kfree((((ssCompData).cx2_sn) as *const core::ffi::c_void));
            (ssCompData).cx2_sn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i8);
            kfree((((totCompData).ix_fm) as *const core::ffi::c_void));
            (totCompData).ix_fm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
            kfree((((totCompData).ix_sn) as *const core::ffi::c_void));
            (totCompData).ix_sn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
            kfree((((totCompData).cx_fm) as *const core::ffi::c_void));
            (totCompData).cx_fm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
            kfree((((totCompData).cx_sn) as *const core::ffi::c_void));
            (totCompData).cx_sn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
            logError((0 as i32), ((b"%s SS LP IX CX  testes finished!.................OK\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            return (0 as i32);
        } else {
            print_frame_u8(((b"SS LP Init Data Ix2_fm = \0".as_ptr()) as *mut u8), array1dTo2d_u8((ssCompData).ix2_fm, ((ssCompData).header).force_node, (1 as i32)), ((ssCompData).header).force_node, (1 as i32));
            print_frame_i8(((b"SS LP Init Data Cx2_fm = \0".as_ptr()) as *mut u8), array1dTo2d_i8((ssCompData).cx2_fm, ((ssCompData).header).force_node, (1 as i32)), ((ssCompData).header).force_node, (1 as i32));
            print_frame_u8(((b"SS LP Init Data Ix2_sn = \0".as_ptr()) as *mut u8), array1dTo2d_u8((ssCompData).ix2_sn, ((ssCompData).header).sense_node, ((ssCompData).header).sense_node), (1 as i32), ((ssCompData).header).sense_node);
            print_frame_i8(((b"SS LP Init Data Cx2_sn = \0".as_ptr()) as *mut u8), array1dTo2d_i8((ssCompData).cx2_sn, ((ssCompData).header).sense_node, ((ssCompData).header).sense_node), (1 as i32), ((ssCompData).header).sense_node);
            print_frame_u16(((b"TOT SS LP Init Data Ix_fm = \0".as_ptr()) as *mut u8), array1dTo2d_u16((totCompData).ix_fm, ((totCompData).header).force_node, (1 as i32)), ((totCompData).header).force_node, (1 as i32));
            print_frame_short(((b"TOT SS LP Init Data Cx_fm = \0".as_ptr()) as *mut u8), array1dTo2d_short((totCompData).cx_fm, ((totCompData).header).force_node, (1 as i32)), ((totCompData).header).force_node, (1 as i32));
            print_frame_u16(((b"TOT SS LP Init Data Ix_sn = \0".as_ptr()) as *mut u8), array1dTo2d_u16((totCompData).ix_sn, ((totCompData).header).sense_node, ((totCompData).header).sense_node), (1 as i32), ((totCompData).header).sense_node);
            print_frame_short(((b"TOT SS LP Init Data Cx_sn = \0".as_ptr()) as *mut u8), array1dTo2d_short((totCompData).cx_sn, ((totCompData).header).sense_node, ((totCompData).header).sense_node), (1 as i32), ((totCompData).header).sense_node);
            logError((0 as i32), ((b"%s SS LP IX CX testes finished!.................FAILED  fails_count = %d\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), count_fail);
            if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds) as *const core::ffi::c_void));
            }
            if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds_min) as *const core::ffi::c_void));
            }
            if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                kfree(((thresholds_max) as *const core::ffi::c_void));
            }
            if ((adjhor) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                kfree(((adjhor) as *const core::ffi::c_void));
            }
            if ((adjvert) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                kfree(((adjvert) as *const core::ffi::c_void));
            }
            if ((total_adjhor) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
                kfree(((total_adjhor) as *const core::ffi::c_void));
            }
            if ((total_adjvert) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
                kfree(((total_adjvert) as *const core::ffi::c_void));
            }
            if (((ssCompData).ix2_fm) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                kfree((((ssCompData).ix2_fm) as *const core::ffi::c_void));
            }
            if (((ssCompData).ix2_sn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                kfree((((ssCompData).ix2_sn) as *const core::ffi::c_void));
            }
            if (((ssCompData).cx2_fm) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i8))) {
                kfree((((ssCompData).cx2_fm) as *const core::ffi::c_void));
            }
            if (((ssCompData).cx2_sn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i8))) {
                kfree((((ssCompData).cx2_sn) as *const core::ffi::c_void));
            }
            if (((totCompData).ix_fm) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
                kfree((((totCompData).ix_fm) as *const core::ffi::c_void));
            }
            if (((totCompData).ix_sn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
                kfree((((totCompData).ix_sn) as *const core::ffi::c_void));
            }
            if (((totCompData).cx_fm) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
                kfree((((totCompData).cx_fm) as *const core::ffi::c_void));
            }
            if (((totCompData).cx_sn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
                kfree((((totCompData).cx_sn) as *const core::ffi::c_void));
            }
            return ((-2130313216i128) as i32);
        }
    } // label: ERROR_LIMITS
    if ((thresholds) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds) as *const core::ffi::c_void));
    }
    if ((thresholds_min) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds_min) as *const core::ffi::c_void));
    }
    if ((thresholds_max) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
        kfree(((thresholds_max) as *const core::ffi::c_void));
    }
    if ((adjhor) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        kfree(((adjhor) as *const core::ffi::c_void));
    }
    if ((adjvert) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        kfree(((adjvert) as *const core::ffi::c_void));
    }
    if ((total_adjhor) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        kfree(((total_adjhor) as *const core::ffi::c_void));
    }
    if ((total_adjvert) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        kfree(((total_adjvert) as *const core::ffi::c_void));
    }
    if (((ssCompData).ix2_fm) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        kfree((((ssCompData).ix2_fm) as *const core::ffi::c_void));
    }
    if (((ssCompData).ix2_sn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        kfree((((ssCompData).ix2_sn) as *const core::ffi::c_void));
    }
    if (((ssCompData).cx2_fm) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i8))) {
        kfree((((ssCompData).cx2_fm) as *const core::ffi::c_void));
    }
    if (((ssCompData).cx2_sn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i8))) {
        kfree((((ssCompData).cx2_sn) as *const core::ffi::c_void));
    }
    if (((totCompData).ix_fm) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        kfree((((totCompData).ix_fm) as *const core::ffi::c_void));
    }
    if (((totCompData).ix_sn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        kfree((((totCompData).ix_sn) as *const core::ffi::c_void));
    }
    if (((totCompData).cx_fm) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        kfree((((totCompData).cx_fm) as *const core::ffi::c_void));
    }
    if (((totCompData).cx_sn) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        kfree((((totCompData).cx_sn) as *const core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 7325
#[unsafe(no_mangle)]
pub unsafe extern "C" fn production_test_data(mut info: *mut fts_ts_info, mut path_limits: *mut u8, mut stop_on_fail: i32, mut todo: *mut TestToDo) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_END: {
        res = (0 as i32);
        if ((todo) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut TestToDo))) {
            logError((1 as i32), ((b"%s production_test_data: No TestToDo specified!! ERROR = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((-2130706426i128) as i32));
            return ((-2130706426i128) as i32);
        }
        logError((0 as i32), ((b"%s DATA Production test is starting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        ret = production_test_ms_raw(info, path_limits, stop_on_fail, todo);
        { let __old = res; let __nv = (__old | (ret)); res = __nv; __nv };
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s production_test_data: production_test_ms_raw failed... ERROR = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
            if ((stop_on_fail) == ((1 as i32))) {
                break '__lbl_END;
            }
        }
        ret = production_test_ms_cx(info, path_limits, stop_on_fail, todo);
        { let __old = res; let __nv = (__old | (ret)); res = __nv; __nv };
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s production_test_data: production_test_ms_cx failed... ERROR = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
            if ((stop_on_fail) == ((1 as i32))) {
                break '__lbl_END;
            }
        }
        ret = production_test_ss_raw(info, path_limits, stop_on_fail, todo);
        { let __old = res; let __nv = (__old | (ret)); res = __nv; __nv };
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s production_test_data: production_test_ss_raw failed... ERROR = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
            if ((stop_on_fail) == ((1 as i32))) {
                break '__lbl_END;
            }
        }
        ret = production_test_ss_ix_cx(info, path_limits, stop_on_fail, todo);
        { let __old = res; let __nv = (__old | (ret)); res = __nv; __nv };
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s production_test_data: production_test_ss_ix_cx failed... ERROR = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
            if ((stop_on_fail) == ((1 as i32))) {
                break '__lbl_END;
            }
        }
    } // label: END
    freeLimitsFile((((&raw mut (limit_file))) as *mut LimitFile));
    if ((res) < ((0 as i32))) {
        logError((0 as i32), ((b"%s DATA Production test failed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    } else {
        logError((0 as i32), ((b"%s DATA Production test finished!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    }
    return res;
    0 as i32
}

// source line 7407
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getLimitsFile(mut info: *mut fts_ts_info, mut path: *mut u8, mut file: *mut LimitFile) -> i32 {
    let mut fw: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut fd: i32 = ((1 as i32)).wrapping_neg();
    logError((0 as i32), ((b"%s Get Limits File starting... %s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), path);
    if (((*(file)).data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        logError((0 as i32), ((b"%s Pointer to Limits Data already contains something... freeing its content!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        kfree((((*(file)).data) as *const core::ffi::c_void));
        (*(file)).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (*(file)).size = (0 as i32);
    }
    sized_strscpy((((&raw mut (*(file)).name)) as *mut u8), ((path) as *const u8), (((100 as i32)) as u64));
    if ((strncmp(((path) as *const u8), ((b"NULL\0".as_ptr()) as *const u8), (((4 as i32)) as u64))) == ((0 as i32))) {
        logError((1 as i32), ((b"%s limit file path NULL... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483656 as u32)) as i32));
        return (((2147483656 as u32)) as i32);
    } else {
        dev = getDev(info);
        if ((dev) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device))) {
            logError((0 as i32), ((b"%s Loading Limits File from .csv!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            fd = request_firmware((((&raw mut (fw))) as *mut *const firmware), ((path) as *const u8), dev);
            if ((fd) == ((0 as i32))) {
                logError((0 as i32), ((b"%s Start to copy %s...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), path);
                (*(file)).size = (((*(fw)).size) as i32);
                (*(file)).data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((*(file)).size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((*(file)).size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                if (((*(file)).data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    memcpy((((*(file)).data) as *mut core::ffi::c_void), (((((*(fw)).data) as *mut u8)) as *const core::ffi::c_void), (((*(file)).size) as u64));
                    logError((0 as i32), ((b"%s Limit file Size = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(file)).size);
                    release_firmware(fw);
                    return (0 as i32);
                } else {
                    logError((1 as i32), ((b"%s Error while allocating data... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483649 as u32)) as i32));
                    release_firmware(fw);
                    return (((2147483649 as u32)) as i32);
                }
            } else {
                logError((1 as i32), ((b"%s Request the file %s failed... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), path, (((2147483656 as u32)) as i32));
                return (((2147483656 as u32)) as i32);
            }
        } else {
            logError((1 as i32), ((b"%s Error while getting the device ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483658 as u32)) as i32));
            return (((2147483658 as u32)) as i32);
        }
    }
    0 as i32
}

// source line 7500
#[unsafe(no_mangle)]
pub unsafe extern "C" fn freeLimitsFile(mut file: *mut LimitFile) -> i32 {
    logError((0 as i32), ((b"%s Freeing Limit File ...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    if ((file) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut LimitFile))) {
        if (((*(file)).data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            kfree((((*(file)).data) as *const core::ffi::c_void));
            (*(file)).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        } else {
            logError((0 as i32), ((b"%s Limit File was already freed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        }
        (*(file)).size = (0 as i32);
        sized_strscpy((((&raw mut (*(file)).name)) as *mut u8), ((b" \0".as_ptr()) as *const u8), (((100 as i32)) as u64));
        return (0 as i32);
    } else {
        logError((1 as i32), ((b"%s Passed a NULL argument! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    0 as i32
}

// source line 7526
#[unsafe(no_mangle)]
pub unsafe extern "C" fn freeCurrentLimitsFile() -> i32 {
    return freeLimitsFile((((&raw mut (limit_file))) as *mut LimitFile));
}

// source line 7551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parseProductionTestLimits(mut info: *mut fts_ts_info, mut path: *mut u8, mut file: *mut LimitFile, mut label: *mut u8, mut data: *mut *mut i32, mut row: *mut i32, mut column: *mut i32) -> i32 {
    let mut find: i32 = 0 as i32;
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut z: i32 = 0 as i32;
    let mut line2: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut line: [u8; 800] = core::mem::zeroed::<[u8; 800]>();
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut n: i32 = 0 as i32;
    let mut size: i32 = 0 as i32;
    let mut pointer: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut data_file: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_END: {
        find = (0 as i32);
        token = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        i = (0 as i32);
        j = (0 as i32);
        z = (0 as i32);
        line2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        pointer = (0 as i32);
        ret = (0 as i32);
        data_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        if ((((((file) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut LimitFile)))) || (((strcmp(((path) as *const u8), (((((&raw mut (*(file)).name)) as *mut u8)) as *const u8))) != ((0 as i32)))))) || ((((*(file)).size) == ((0 as i32))))) {
            logError((0 as i32), ((b"%s No limit File data passed... try to get them from the system!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            ret = getLimitsFile(info, ((b"stm_fts_production_limits.csv\0".as_ptr()) as *mut u8), (((&raw mut (limit_file))) as *mut LimitFile));
            if ((ret) < ((0 as i32))) {
                logError((1 as i32), ((b"%s parseProductionTestLimits: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483656 as u32)) as i32));
                return (((2147483656 as u32)) as i32);
            }
            size = (limit_file).size;
            data_file = (limit_file).data;
        } else {
            logError((0 as i32), ((b"%s Limit File data passed as arguments!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            size = (*(file)).size;
            data_file = (*(file)).data;
        }
        logError((0 as i32), ((b"%s The size of the limits file is %d bytes...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), size);
        '__kf_loop_1: while ((find) == ((0 as i32))) {
            if ((readLine(((((data_file).wrapping_offset((pointer) as isize))) as *mut u8), (((&raw mut (line))) as *mut u8), ((size).wrapping_sub(pointer)), (((&raw mut (n))) as *mut i32))) < ((0 as i32))) {
                find = ((1 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            { let __old = pointer; let __nv = __old.wrapping_add(n); pointer = __nv; __nv };
            if (((((*((((&raw mut (line))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((42 as i32))) {
                line2 = kstrdup((((((&raw mut (line))) as *mut u8)) as *const u8), (3264 as u32));
                if ((line2) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    logError((1 as i32), ((b"%s parseProductionTestLimits: kstrdup ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483649 as u32)) as i32));
                    ret = (((2147483649 as u32)) as i32);
                    break '__lbl_END;
                }
                buf = line2;
                { let __old = line2; let __nv = __old.wrapping_offset(((1 as i32)) as isize); line2 = __nv; __nv };
                token = strsep((((&raw mut (line2))) as *mut *mut u8), ((b",\0".as_ptr()) as *const u8));
                if ((strcmp(((token) as *const u8), ((label) as *const u8))) == ((0 as i32))) {
                    find = (1 as i32);
                    token = strsep((((&raw mut (line2))) as *mut *mut u8), ((b",\0".as_ptr()) as *const u8));
                    if ((token) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                        if ((sscanf(((token) as *const u8), ((b"%d\0".as_ptr()) as *const u8), row)) == ((1 as i32))) {
                            logError((0 as i32), ((b"%s Row = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(row)));
                        } else {
                            logError((0 as i32), ((b"%s ERROR while reading the row value! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483657 as u32)) as i32));
                            ret = (((2147483657 as u32)) as i32);
                            break '__lbl_END;
                        }
                    } else {
                        logError((1 as i32), ((b"%s parseProductionTestLimits 1: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483657 as u32)) as i32));
                        ret = (((2147483657 as u32)) as i32);
                        break '__lbl_END;
                    }
                    token = strsep((((&raw mut (line2))) as *mut *mut u8), ((b",\0".as_ptr()) as *const u8));
                    if ((token) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                        if ((sscanf(((token) as *const u8), ((b"%d\0".as_ptr()) as *const u8), column)) == ((1 as i32))) {
                            logError((0 as i32), ((b"%s Column = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(column)));
                        } else {
                            logError((0 as i32), ((b"%s ERROR while reading the column value! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483657 as u32)) as i32));
                            ret = (((2147483657 as u32)) as i32);
                            break '__lbl_END;
                        }
                    } else {
                        logError((1 as i32), ((b"%s parseProductionTestLimits 2: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483657 as u32)) as i32));
                        ret = (((2147483657 as u32)) as i32);
                        break '__lbl_END;
                    }
                    kfree(((buf) as *const core::ffi::c_void));
                    buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    (*(data)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((((((*(row))).wrapping_mul((*(column))))) as u64)).wrapping_mul((4u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((((((*(row))).wrapping_mul((*(column))))) as u64)).wrapping_mul((4u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i32);
                    j = (0 as i32);
                    if (((*(data))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) {
                        logError((1 as i32), ((b"%s parseProductionTestLimits: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483649 as u32)) as i32));
                        ret = (((2147483649 as u32)) as i32);
                        break '__lbl_END;
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((*(row))))) { break '__kf_loop_2; }
                            if ((readLine(((((data_file).wrapping_offset((pointer) as isize))) as *mut u8), (((&raw mut (line))) as *mut u8), ((size).wrapping_sub(pointer)), (((&raw mut (n))) as *mut i32))) < ((0 as i32))) {
                                logError((1 as i32), ((b"%s parseProductionTestLimits : ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483658 as u32)) as i32));
                                ret = (((2147483658 as u32)) as i32);
                                break '__lbl_END;
                            }
                            { let __old = pointer; let __nv = __old.wrapping_add(n); pointer = __nv; __nv };
                            line2 = kstrdup((((((&raw mut (line))) as *mut u8)) as *const u8), (3264 as u32));
                            if ((line2) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                                logError((1 as i32), ((b"%s parseProductionTestLimits: kstrdup ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483649 as u32)) as i32));
                                ret = (((2147483649 as u32)) as i32);
                                break '__lbl_END;
                            }
                            buf = line2;
                            token = strsep((((&raw mut (line2))) as *mut *mut u8), ((b",\0".as_ptr()) as *const u8));
                            {
                                z = (0 as i32);
                                let mut __kf_first_3: bool = true;
                                '__kf_loop_3: loop {
                                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = z; let __nv = (__old).wrapping_add(1); z = __nv; __old }; }
                                    if !(((((z) < ((*(column))))) && (((token) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))))) { break '__kf_loop_3; }
                                    if ((sscanf(((token) as *const u8), ((b"%d\0".as_ptr()) as *const u8), ((*(data))).wrapping_offset((j) as isize))) == ((1 as i32))) {
                                        { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                                        token = strsep((((&raw mut (line2))) as *mut *mut u8), ((b",\0".as_ptr()) as *const u8));
                                    }
                                }
                            }
                            kfree(((buf) as *const core::ffi::c_void));
                            buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                        }
                    }
                    if ((j) == ((((*(row))).wrapping_mul((*(column)))))) {
                        logError((0 as i32), ((b"%s READ DONE!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        ret = (0 as i32);
                        break '__lbl_END;
                    }
                    logError((1 as i32), ((b"%s parseProductionTestLimits 3: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483657 as u32)) as i32));
                    ret = (((2147483657 as u32)) as i32);
                    break '__lbl_END;
                }
                kfree(((buf) as *const core::ffi::c_void));
                buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            }
        }
        logError((1 as i32), ((b"%s parseProductionTestLimits: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483659 as u32)) as i32));
        ret = (((2147483659 as u32)) as i32);
    } // label: END
    if ((buf) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        kfree(((buf) as *const core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 7746
#[unsafe(no_mangle)]
pub unsafe extern "C" fn readLine(mut data: *mut u8, mut line: *mut u8, mut size: i32, mut n: *mut i32) -> i32 {
    let mut i: i32 = (0 as i32);
    if ((size) < ((1 as i32))) {
        return (((2147483654 as u32)) as i32);
    }
    '__kf_loop_1: while (((((((*(data).wrapping_offset((i) as isize))) as i32)) != ((10 as i32)))) && (((i) < (size)))) {
        (*(line).wrapping_offset((i) as isize)) = (*(data).wrapping_offset((i) as isize));
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    (*(n)) = ((i).wrapping_add((1 as i32)));
    (*(line).wrapping_offset((i) as isize)) = (0 as u8);
    return (0 as i32);
}

