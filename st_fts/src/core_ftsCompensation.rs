// ===========================================================================
// LAYER 1: Module Core Logic — ftsCompensation
// Source: qcom/opensource/touch-drivers/st/fts_lib/ftsCompensation.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn requestCompensationData(mut info: *mut fts_ts_info, mut r#type: u8) -> i32 {
    let mut ret: i32 = (((2147483654 as u32)) as i32);
    let mut retry: i32 = (0 as i32);
    logError((0 as i32), ((b"%s %s: Requesting compensation data... attemp = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"requestCompensationData\0".as_ptr()) as *const u8), ((retry).wrapping_add((1 as i32))));
    '__kf_loop_1: while ((retry) < ((2 as i32))) {
        ret = writeSysCmd(info, (((6 as i32)) as u8), (((&raw mut (r#type))) as *mut u8), (1 as i32));
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: failed at %d attemp!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"requestCompensationData\0".as_ptr()) as *const u8), ((retry).wrapping_add((1 as i32))));
            { let __old = retry; let __nv = __old.wrapping_add((1 as i32)); retry = __nv; __nv };
        } else {
            logError((0 as i32), ((b"%s %s: Request Compensation data FINISHED!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"requestCompensationData\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
    }
    logError((1 as i32), ((b"%s %s: Requesting compensation data... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"requestCompensationData\0".as_ptr()) as *const u8), ((ret) | ((((2147549184 as u32)) as i32))));
    return ((ret) | ((((2147549184 as u32)) as i32)));
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn readCompensationDataHeader(mut info: *mut fts_ts_info, mut r#type: u8, mut header: *mut DataHeader, mut address: *mut u64) -> i32 {
    let mut offset: u64 = (0 as u64);
    let mut data: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ret: i32 = fts_writeReadU8UX(info, (((167 as i32)) as u8), (((2 as i32)) as u32), offset, (((&raw mut (data))) as *mut u8), (4 as i32), (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: error while reading data header ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readCompensationDataHeader\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    logError((0 as i32), ((b"%s Read Data Header done!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    if (((((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((165 as i32))) {
        logError((1 as i32), ((b"%s %s: The Header Signature was wrong! %02X != %02X ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readCompensationDataHeader\0".as_ptr()) as *const u8), (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (165 as i32), (((2147485696 as u32)) as i32));
        return (((2147485696 as u32)) as i32);
    }
    if (((((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) != (((r#type) as i32))) {
        logError((1 as i32), ((b"%s %s: Wrong type found! %02X!=%02X ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readCompensationDataHeader\0".as_ptr()) as *const u8), (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), ((r#type) as i32), (((2147485440 as u32)) as i32));
        return (((2147485440 as u32)) as i32);
    }
    logError((0 as i32), ((b"%s Type = %02X of Compensation data OK!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((r#type) as i32));
    (*(header)).r#type = ((r#type) as i32);
    (*(address)) = ((offset).wrapping_add((((4 as i32)) as u64)));
    return (0 as i32);
}

// source line 152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn readMutualSenseGlobalData(mut info: *mut fts_ts_info, mut address: *mut u64, mut global: *mut MutualSenseData) -> i32 {
    let mut data: [u8; 12] = core::mem::zeroed::<[u8; 12]>();
    let mut ret: i32 = 0 as i32;
    logError((0 as i32), ((b"%s Address for Global data= %08llX\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(address)));
    ret = fts_writeReadU8UX(info, (((167 as i32)) as u8), (((2 as i32)) as u32), (*(address)), (((&raw mut (data))) as *mut u8), (12 as i32), (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: error while reading info data ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readMutualSenseGlobalData\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    logError((0 as i32), ((b"%s Global data Read !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    ((*(global)).header).force_node = (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32);
    ((*(global)).header).sense_node = (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32);
    (*(global)).cx1 = (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i8);
    logError((0 as i32), ((b"%s force_len = %d sense_len = %d CX1 = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((*(global)).header).force_node, ((*(global)).header).sense_node, (((*(global)).cx1) as i32));
    { let __lp = (address) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((12 as i32)) as u64)); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn readMutualSenseNodeData(mut info: *mut fts_ts_info, mut address: u64, mut node: *mut MutualSenseData) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut size: i32 = ((((*(node)).header).force_node).wrapping_mul(((*(node)).header).sense_node));
    logError((0 as i32), ((b"%s Address for Node data = %08llX\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), address);
    (*(node)).node_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i8);
    if (((*(node)).node_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i8))) {
        logError((1 as i32), ((b"%s %s: can not allocate node_data... ERROR %08X\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readMutualSenseNodeData\0".as_ptr()) as *const u8), (((2147483649 as u32)) as i32));
        return (((2147483649 as u32)) as i32);
    }
    logError((0 as i32), ((b"%s Node Data to read %d bytes\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), size);
    ret = fts_writeReadU8UX(info, (((167 as i32)) as u8), (((2 as i32)) as u32), address, (((*(node)).node_data) as *mut u8), size, (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: error while reading node data ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readMutualSenseNodeData\0".as_ptr()) as *const u8), ret);
        kfree((((*(node)).node_data) as *const core::ffi::c_void));
        return ret;
    }
    (*(node)).node_data_size = size;
    logError((0 as i32), ((b"%s Read node data OK!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    return size;
}

// source line 232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn readMutualSenseCompensationData(mut info: *mut fts_ts_info, mut r#type: u8, mut data: *mut MutualSenseData) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut address: u64 = 0 as u64;
    (*(data)).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i8);
    if (!(((((((((((r#type) as i32)) == ((16 as i32)))) || (((((r#type) as i32)) == ((17 as i32)))))) || (((((r#type) as i32)) == ((20 as i32)))))) || (((((r#type) as i32)) == ((22 as i32))))))) {
        logError((1 as i32), ((b"%s %s: Choose a MS type of compensation data ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readMutualSenseCompensationData\0".as_ptr()) as *const u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    ret = requestCompensationData(info, r#type);
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readMutualSenseCompensationData\0".as_ptr()) as *const u8), (((2147549184 as u32)) as i32));
        return ((ret) | ((((2147549184 as u32)) as i32)));
    }
    ret = readCompensationDataHeader(info, r#type, (((&raw mut (*(data)).header)) as *mut DataHeader), (((&raw mut (address))) as *mut u64));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readMutualSenseCompensationData\0".as_ptr()) as *const u8), (((2147680256 as u32)) as i32));
        return ((ret) | ((((2147680256 as u32)) as i32)));
    }
    ret = readMutualSenseGlobalData(info, (((&raw mut (address))) as *mut u64), data);
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readMutualSenseCompensationData\0".as_ptr()) as *const u8), (((2147745792 as u32)) as i32));
        return ((ret) | ((((2147745792 as u32)) as i32)));
    }
    ret = readMutualSenseNodeData(info, address, data);
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readMutualSenseCompensationData\0".as_ptr()) as *const u8), (((2147811328 as u32)) as i32));
        return ((ret) | ((((2147811328 as u32)) as i32)));
    }
    return (0 as i32);
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn readSelfSenseGlobalData(mut info: *mut fts_ts_info, mut address: *mut u64, mut global: *mut SelfSenseData) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut data: [u8; 12] = core::mem::zeroed::<[u8; 12]>();
    logError((0 as i32), ((b"%s Address for Global data= %08llX\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(address)));
    ret = fts_writeReadU8UX(info, (((167 as i32)) as u8), (((2 as i32)) as u32), (*(address)), (((&raw mut (data))) as *mut u8), (12 as i32), (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: error while reading the data... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSelfSenseGlobalData\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    logError((0 as i32), ((b"%s Global data Read !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    ((*(global)).header).force_node = (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32);
    ((*(global)).header).sense_node = (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32);
    (*(global)).f_ix1 = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
    (*(global)).s_ix1 = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(((3 as i32)) as isize));
    (*(global)).f_cx1 = (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i8);
    (*(global)).s_cx1 = (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i8);
    (*(global)).f_max_n = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(((6 as i32)) as isize));
    (*(global)).s_max_n = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(((7 as i32)) as isize));
    (*(global)).f_ix0 = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(((8 as i32)) as isize));
    (*(global)).s_ix0 = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(((9 as i32)) as isize));
    logError((0 as i32), ((b"%s force_len = %d sense_len = %d  f_ix1 = %d   s_ix1 = %d   f_cx1 = %d   s_cx1 = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((*(global)).header).force_node, ((*(global)).header).sense_node, (((*(global)).f_ix1) as i32), (((*(global)).s_ix1) as i32), (((*(global)).f_cx1) as i32), (((*(global)).s_cx1) as i32));
    logError((0 as i32), ((b"%s max_n = %d   s_max_n = %d f_ix0 = %d  s_ix0 = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((*(global)).f_max_n) as i32), (((*(global)).s_max_n) as i32), (((*(global)).f_ix0) as i32), (((*(global)).s_ix0) as i32));
    { let __lp = (address) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((12 as i32)) as u64)); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn readSelfSenseNodeData(mut info: *mut fts_ts_info, mut address: u64, mut node: *mut SelfSenseData) -> i32 {
    let mut size: i32 = ((((((*(node)).header).force_node).wrapping_mul((2 as i32)))).wrapping_add(((((*(node)).header).sense_node).wrapping_mul((2 as i32)))));
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        logError((1 as i32), ((b"%s %s: can not allocate memory for data... ERROR %08X\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSelfSenseNodeData\0".as_ptr()) as *const u8), (((2147483649 as u32)) as i32));
        return (((2147483649 as u32)) as i32);
    }
    (*(node)).ix2_fm = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((*(node)).header).force_node) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((*(node)).header).force_node) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (((*(node)).ix2_fm) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        logError((1 as i32), ((b"%s %s: can not allocate memory for ix2_fm... ERROR %08X\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSelfSenseNodeData\0".as_ptr()) as *const u8), (((2147483649 as u32)) as i32));
        kfree(((data) as *const core::ffi::c_void));
        return (((2147483649 as u32)) as i32);
    }
    (*(node)).cx2_fm = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((*(node)).header).force_node) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((*(node)).header).force_node) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i8);
    if (((*(node)).cx2_fm) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i8))) {
        logError((1 as i32), ((b"%s %s: can not allocate memory for cx2_fm ... ERROR %08X\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSelfSenseNodeData\0".as_ptr()) as *const u8), (((2147483649 as u32)) as i32));
        kfree(((data) as *const core::ffi::c_void));
        kfree((((*(node)).ix2_fm) as *const core::ffi::c_void));
        return (((2147483649 as u32)) as i32);
    }
    (*(node)).ix2_sn = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((*(node)).header).sense_node) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((*(node)).header).sense_node) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (((*(node)).ix2_sn) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        logError((1 as i32), ((b"%s %s: can not allocate memory for ix2_sn ERROR %08X\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSelfSenseNodeData\0".as_ptr()) as *const u8), (((2147483649 as u32)) as i32));
        kfree(((data) as *const core::ffi::c_void));
        kfree((((*(node)).ix2_fm) as *const core::ffi::c_void));
        kfree((((*(node)).cx2_fm) as *const core::ffi::c_void));
        return (((2147483649 as u32)) as i32);
    }
    (*(node)).cx2_sn = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((*(node)).header).sense_node) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((*(node)).header).sense_node) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i8);
    if (((*(node)).cx2_sn) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i8))) {
        logError((1 as i32), ((b"%s %s: can not allocate memory for cx2_sn ERROR %08X\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSelfSenseNodeData\0".as_ptr()) as *const u8), (((2147483649 as u32)) as i32));
        kfree(((data) as *const core::ffi::c_void));
        kfree((((*(node)).ix2_fm) as *const core::ffi::c_void));
        kfree((((*(node)).cx2_fm) as *const core::ffi::c_void));
        kfree((((*(node)).ix2_sn) as *const core::ffi::c_void));
        return (((2147483649 as u32)) as i32);
    }
    logError((0 as i32), ((b"%s Address for Node data = %08llX\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), address);
    logError((0 as i32), ((b"%s Node Data to read %d bytes\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), size);
    ret = fts_writeReadU8UX(info, (((167 as i32)) as u8), (((2 as i32)) as u32), address, data, size, (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: error while reading data... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSelfSenseNodeData\0".as_ptr()) as *const u8), ret);
        kfree(((data) as *const core::ffi::c_void));
        kfree((((*(node)).ix2_fm) as *const core::ffi::c_void));
        kfree((((*(node)).cx2_fm) as *const core::ffi::c_void));
        kfree((((*(node)).ix2_sn) as *const core::ffi::c_void));
        kfree((((*(node)).cx2_sn) as *const core::ffi::c_void));
        return ret;
    }
    logError((0 as i32), ((b"%s Read node data ok!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    memcpy((((*(node)).ix2_fm) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((((*(node)).header).force_node) as u64));
    memcpy((((*(node)).ix2_sn) as *mut core::ffi::c_void), ((((((data).wrapping_offset((((*(node)).header).force_node) as isize))) as *mut u8)) as *const core::ffi::c_void), ((((*(node)).header).sense_node) as u64));
    memcpy((((*(node)).cx2_fm) as *mut core::ffi::c_void), ((((((data).wrapping_offset((((((*(node)).header).force_node).wrapping_add(((*(node)).header).sense_node))) as isize))) as *mut u8)) as *const core::ffi::c_void), ((((*(node)).header).force_node) as u64));
    memcpy((((*(node)).cx2_sn) as *mut core::ffi::c_void), ((((((data).wrapping_offset((((((((*(node)).header).force_node).wrapping_mul((2 as i32)))).wrapping_add(((*(node)).header).sense_node))) as isize))) as *mut u8)) as *const core::ffi::c_void), ((((*(node)).header).sense_node) as u64));
    return (0 as i32);
}

// source line 444
#[unsafe(no_mangle)]
pub unsafe extern "C" fn readSelfSenseCompensationData(mut info: *mut fts_ts_info, mut r#type: u8, mut data: *mut SelfSenseData) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut address: u64 = 0 as u64;
    (*(data)).ix2_fm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(data)).cx2_fm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i8);
    (*(data)).ix2_sn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(data)).cx2_sn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i8);
    if (!(((((((((((r#type) as i32)) == ((18 as i32)))) || (((((r#type) as i32)) == ((19 as i32)))))) || (((((r#type) as i32)) == ((21 as i32)))))) || (((((r#type) as i32)) == ((23 as i32))))))) {
        logError((1 as i32), ((b"%s %s: Choose a SS type of compensation data ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSelfSenseCompensationData\0".as_ptr()) as *const u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    ret = requestCompensationData(info, r#type);
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: error while requesting data... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSelfSenseCompensationData\0".as_ptr()) as *const u8), (((2147549184 as u32)) as i32));
        return ((ret) | ((((2147549184 as u32)) as i32)));
    }
    ret = readCompensationDataHeader(info, r#type, (((&raw mut (*(data)).header)) as *mut DataHeader), (((&raw mut (address))) as *mut u64));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: error while reading data header... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSelfSenseCompensationData\0".as_ptr()) as *const u8), (((2147680256 as u32)) as i32));
        return ((ret) | ((((2147680256 as u32)) as i32)));
    }
    ret = readSelfSenseGlobalData(info, (((&raw mut (address))) as *mut u64), data);
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSelfSenseCompensationData\0".as_ptr()) as *const u8), (((2147745792 as u32)) as i32));
        return ((ret) | ((((2147745792 as u32)) as i32)));
    }
    ret = readSelfSenseNodeData(info, address, data);
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSelfSenseCompensationData\0".as_ptr()) as *const u8), (((2147811328 as u32)) as i32));
        return ((ret) | ((((2147811328 as u32)) as i32)));
    }
    return (0 as i32);
}

// source line 506
unsafe extern "C" fn readTotMutualSenseGlobalData(mut info: *mut fts_ts_info, mut address: *mut u64, mut global: *mut TotMutualSenseData) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut data: [u8; 12] = core::mem::zeroed::<[u8; 12]>();
    logError((0 as i32), ((b"%s Address for Global data= %04llX\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(address)));
    ret = fts_writeReadU8UX(info, (((167 as i32)) as u8), (((2 as i32)) as u32), (*(address)), (((&raw mut (data))) as *mut u8), (12 as i32), (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: error while reading info data ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotMutualSenseGlobalData\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    logError((0 as i32), ((b"%s Global data Read !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    ((*(global)).header).force_node = (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32);
    ((*(global)).header).sense_node = (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32);
    logError((0 as i32), ((b"%s force_len = %d sense_len = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((*(global)).header).force_node, ((*(global)).header).sense_node);
    { let __lp = (address) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((12 as i32)) as u64)); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 542
unsafe extern "C" fn readTotMutualSenseNodeData(mut info: *mut fts_ts_info, mut address: u64, mut node: *mut TotMutualSenseData) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut size: i32 = ((((*(node)).header).force_node).wrapping_mul(((*(node)).header).sense_node));
    let mut toRead: i32 = ((((((size) as u64)).wrapping_mul((2u64)))) as i32);
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((toRead) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((toRead) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        logError((1 as i32), ((b"%s %s: can not allocate memory for data... ERROR %08X\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotMutualSenseNodeData\0".as_ptr()) as *const u8), (((2147483649 as u32)) as i32));
        return (((2147483649 as u32)) as i32);
    }
    logError((0 as i32), ((b"%s Address for Node data = %04llX\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), address);
    (*(node)).node_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((size) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((size) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i16);
    if (((*(node)).node_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        logError((1 as i32), ((b"%s %s: can not allocate node_data... ERROR %08X\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotMutualSenseNodeData\0".as_ptr()) as *const u8), (((2147483649 as u32)) as i32));
        kfree(((data) as *const core::ffi::c_void));
        return (((2147483649 as u32)) as i32);
    }
    logError((0 as i32), ((b"%s Node Data to read %d bytes\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), size);
    ret = fts_writeReadU8UX(info, (((167 as i32)) as u8), (((2 as i32)) as u32), address, data, toRead, (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: error while reading node data ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotMutualSenseNodeData\0".as_ptr()) as *const u8), ret);
        kfree(((data) as *const core::ffi::c_void));
        kfree((((*(node)).node_data) as *const core::ffi::c_void));
        return ret;
    }
    (*(node)).node_data_size = size;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            (*((*(node)).node_data).wrapping_offset((i) as isize)) = (((((((((((*(data).wrapping_offset((((((i).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize))) as i16)) as i32)) << (((8 as i32)) as u32))) | ((((*(data).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize))) as i32)))) as i16);
        }
    }
    logError((0 as i32), ((b"%s Read node data OK!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    kfree(((data) as *const core::ffi::c_void));
    return size;
}

// source line 604
#[unsafe(no_mangle)]
pub unsafe extern "C" fn readTotMutualSenseCompensationData(mut info: *mut fts_ts_info, mut r#type: u8, mut data: *mut TotMutualSenseData) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut address: u64 = 0 as u64;
    (*(data)).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
    if (!(((((((((((r#type) as i32)) == ((80 as i32)))) || (((((r#type) as i32)) == ((81 as i32)))))) || (((((r#type) as i32)) == ((84 as i32)))))) || (((((r#type) as i32)) == ((86 as i32))))))) {
        logError((1 as i32), ((b"%s %s: Choose a TOT MS type of compensation data ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotMutualSenseCompensationData\0".as_ptr()) as *const u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    ret = requestCompensationData(info, r#type);
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotMutualSenseCompensationData\0".as_ptr()) as *const u8), (((2147549184 as u32)) as i32));
        return ((ret) | ((((2147549184 as u32)) as i32)));
    }
    ret = readCompensationDataHeader(info, r#type, (((&raw mut (*(data)).header)) as *mut DataHeader), (((&raw mut (address))) as *mut u64));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotMutualSenseCompensationData\0".as_ptr()) as *const u8), (((2147680256 as u32)) as i32));
        return ((ret) | ((((2147680256 as u32)) as i32)));
    }
    ret = readTotMutualSenseGlobalData(info, (((&raw mut (address))) as *mut u64), data);
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotMutualSenseCompensationData\0".as_ptr()) as *const u8), (((2147745792 as u32)) as i32));
        return ((ret) | ((((2147745792 as u32)) as i32)));
    }
    ret = readTotMutualSenseNodeData(info, address, data);
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotMutualSenseCompensationData\0".as_ptr()) as *const u8), (((2147811328 as u32)) as i32));
        return ((ret) | ((((2147811328 as u32)) as i32)));
    }
    return (0 as i32);
}

// source line 661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn readTotSelfSenseGlobalData(mut info: *mut fts_ts_info, mut address: *mut u64, mut global: *mut TotSelfSenseData) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut data: [u8; 12] = core::mem::zeroed::<[u8; 12]>();
    logError((0 as i32), ((b"%s Address for Global data= %04llX\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(address)));
    ret = fts_writeReadU8UX(info, (((167 as i32)) as u8), (((2 as i32)) as u32), (*(address)), (((&raw mut (data))) as *mut u8), (12 as i32), (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: error while reading the data... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotSelfSenseGlobalData\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    logError((0 as i32), ((b"%s Global data Read !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    ((*(global)).header).force_node = (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32);
    ((*(global)).header).sense_node = (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32);
    logError((0 as i32), ((b"%s force_len = %d sense_len = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((*(global)).header).force_node, ((*(global)).header).sense_node);
    { let __lp = (address) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((12 as i32)) as u64)); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 702
#[unsafe(no_mangle)]
pub unsafe extern "C" fn readTotSelfSenseNodeData(mut info: *mut fts_ts_info, mut address: u64, mut node: *mut TotSelfSenseData) -> i32 {
    let mut size: i32 = ((((((*(node)).header).force_node).wrapping_mul((2 as i32)))).wrapping_add(((((*(node)).header).sense_node).wrapping_mul((2 as i32)))));
    let mut toRead: i32 = ((size).wrapping_mul((2 as i32)));
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = (0 as i32);
    data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((toRead) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((toRead) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        logError((1 as i32), ((b"%s %s: can not allocate memory for data... ERROR %08X\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotSelfSenseNodeData\0".as_ptr()) as *const u8), (((2147483649 as u32)) as i32));
        return (((2147483649 as u32)) as i32);
    }
    (*(node)).ix_fm = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((((*(node)).header).force_node) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((((*(node)).header).force_node) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u16);
    if (((*(node)).ix_fm) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        logError((1 as i32), ((b"%s %s: can not allocate memory for ix2_fm... ERROR %08X\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotSelfSenseNodeData\0".as_ptr()) as *const u8), (((2147483649 as u32)) as i32));
        kfree(((data) as *const core::ffi::c_void));
        return (((2147483649 as u32)) as i32);
    }
    (*(node)).cx_fm = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((((*(node)).header).force_node) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((((*(node)).header).force_node) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i16);
    if (((*(node)).cx_fm) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        logError((1 as i32), ((b"%s %s: can not allocate memory for cx2_fm ... ERROR %08X\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotSelfSenseNodeData\0".as_ptr()) as *const u8), (((2147483649 as u32)) as i32));
        kfree(((data) as *const core::ffi::c_void));
        kfree((((*(node)).ix_fm) as *const core::ffi::c_void));
        return (((2147483649 as u32)) as i32);
    }
    (*(node)).ix_sn = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((((*(node)).header).sense_node) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((((*(node)).header).sense_node) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u16);
    if (((*(node)).ix_sn) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u16))) {
        logError((1 as i32), ((b"%s %s: can not allocate memory for ix2_sn ERROR %08X\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotSelfSenseNodeData\0".as_ptr()) as *const u8), (((2147483649 as u32)) as i32));
        kfree(((data) as *const core::ffi::c_void));
        kfree((((*(node)).ix_fm) as *const core::ffi::c_void));
        kfree((((*(node)).cx_fm) as *const core::ffi::c_void));
        return (((2147483649 as u32)) as i32);
    }
    (*(node)).cx_sn = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((((*(node)).header).sense_node) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((((*(node)).header).sense_node) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i16);
    if (((*(node)).cx_sn) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        logError((1 as i32), ((b"%s %s: can not allocate memory for cx2_sn ERROR %08X\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotSelfSenseNodeData\0".as_ptr()) as *const u8), (((2147483649 as u32)) as i32));
        kfree(((data) as *const core::ffi::c_void));
        kfree((((*(node)).ix_fm) as *const core::ffi::c_void));
        kfree((((*(node)).cx_fm) as *const core::ffi::c_void));
        kfree((((*(node)).ix_sn) as *const core::ffi::c_void));
        return (((2147483649 as u32)) as i32);
    }
    logError((0 as i32), ((b"%s Address for Node data = %04llX\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), address);
    logError((0 as i32), ((b"%s Node Data to read %d bytes\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), size);
    ret = fts_writeReadU8UX(info, (((167 as i32)) as u8), (((2 as i32)) as u32), address, data, toRead, (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: error while reading data... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotSelfSenseNodeData\0".as_ptr()) as *const u8), ret);
        kfree(((data) as *const core::ffi::c_void));
        kfree((((*(node)).ix_fm) as *const core::ffi::c_void));
        kfree((((*(node)).cx_fm) as *const core::ffi::c_void));
        kfree((((*(node)).ix_sn) as *const core::ffi::c_void));
        kfree((((*(node)).cx_sn) as *const core::ffi::c_void));
        return ret;
    }
    logError((0 as i32), ((b"%s Read node data ok!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    j = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*(node)).header).force_node))) { break '__kf_loop_1; }
            (*((*(node)).ix_fm).wrapping_offset((i) as isize)) = (((((((((((*(data).wrapping_offset((((j).wrapping_add((1 as i32)))) as isize))) as u16)) as i32)) << (((8 as i32)) as u32))) | ((((*(data).wrapping_offset((j) as isize))) as i32)))) as u16);
            { let __old = j; let __nv = __old.wrapping_add((2 as i32)); j = __nv; __nv };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*(node)).header).sense_node))) { break '__kf_loop_2; }
            (*((*(node)).ix_sn).wrapping_offset((i) as isize)) = (((((((((((*(data).wrapping_offset((((j).wrapping_add((1 as i32)))) as isize))) as u16)) as i32)) << (((8 as i32)) as u32))) | ((((*(data).wrapping_offset((j) as isize))) as i32)))) as u16);
            { let __old = j; let __nv = __old.wrapping_add((2 as i32)); j = __nv; __nv };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*(node)).header).force_node))) { break '__kf_loop_3; }
            (*((*(node)).cx_fm).wrapping_offset((i) as isize)) = (((((((((((*(data).wrapping_offset((((j).wrapping_add((1 as i32)))) as isize))) as i16)) as i32)) << (((8 as i32)) as u32))) | ((((*(data).wrapping_offset((j) as isize))) as i32)))) as i16);
            { let __old = j; let __nv = __old.wrapping_add((2 as i32)); j = __nv; __nv };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*(node)).header).sense_node))) { break '__kf_loop_4; }
            (*((*(node)).cx_sn).wrapping_offset((i) as isize)) = (((((((((((*(data).wrapping_offset((((j).wrapping_add((1 as i32)))) as isize))) as i16)) as i32)) << (((8 as i32)) as u32))) | ((((*(data).wrapping_offset((j) as isize))) as i32)))) as i16);
            { let __old = j; let __nv = __old.wrapping_add((2 as i32)); j = __nv; __nv };
        }
    }
    if ((j) != (toRead)) {
        logError((1 as i32), ((b"%s %s: parsed a wrong number of bytes %d!=%d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotSelfSenseNodeData\0".as_ptr()) as *const u8), j, toRead);
    }
    kfree(((data) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 824
#[unsafe(no_mangle)]
pub unsafe extern "C" fn readTotSelfSenseCompensationData(mut info: *mut fts_ts_info, mut r#type: u8, mut data: *mut TotSelfSenseData) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut address: u64 = 0 as u64;
    (*(data)).ix_fm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    (*(data)).cx_fm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
    (*(data)).ix_sn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    (*(data)).cx_sn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
    if (!(((((((((((r#type) as i32)) == ((82 as i32)))) || (((((r#type) as i32)) == ((83 as i32)))))) || (((((r#type) as i32)) == ((85 as i32)))))) || (((((r#type) as i32)) == ((87 as i32))))))) {
        logError((1 as i32), ((b"%s %s: Choose a TOT SS type of compensation data ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotSelfSenseCompensationData\0".as_ptr()) as *const u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    ret = requestCompensationData(info, r#type);
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: error while requesting data... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotSelfSenseCompensationData\0".as_ptr()) as *const u8), (((2147549184 as u32)) as i32));
        return ((ret) | ((((2147549184 as u32)) as i32)));
    }
    ret = readCompensationDataHeader(info, r#type, (((&raw mut (*(data)).header)) as *mut DataHeader), (((&raw mut (address))) as *mut u64));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: error while reading data header... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotSelfSenseCompensationData\0".as_ptr()) as *const u8), (((2147680256 as u32)) as i32));
        return ((ret) | ((((2147680256 as u32)) as i32)));
    }
    ret = readTotSelfSenseGlobalData(info, (((&raw mut (address))) as *mut u64), data);
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotSelfSenseCompensationData\0".as_ptr()) as *const u8), (((2147745792 as u32)) as i32));
        return ((ret) | ((((2147745792 as u32)) as i32)));
    }
    ret = readTotSelfSenseNodeData(info, address, data);
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readTotSelfSenseCompensationData\0".as_ptr()) as *const u8), (((2147811328 as u32)) as i32));
        return ((ret) | ((((2147811328 as u32)) as i32)));
    }
    return (0 as i32);
}

