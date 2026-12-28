// ===========================================================================
// LAYER 1: Module Core Logic — ftsFrame
// Source: qcom/opensource/touch-drivers/st/fts_lib/ftsFrame.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getChannelsLength(mut info: *mut fts_ts_info) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut data: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    ret = readConfig(info, (((48 as i32)) as u16), (((&raw mut (data))) as *mut u8), (2 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s getChannelsLength: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
        return ret;
    }
    ((*(info)).systemInfo).u8_scrRxLen = (((((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) as u8);
    ((*(info)).systemInfo).u8_scrTxLen = (((((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) as u8);
    logError((0 as i32), ((b"%s Force_len = %d   Sense_Len = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((((*(info)).systemInfo).u8_scrTxLen) as i32), ((((*(info)).systemInfo).u8_scrRxLen) as i32));
    return (0 as i32);
}

// source line 93
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getFrameData(mut info: *mut fts_ts_info, mut address: u16, mut size: i32, mut frame: *mut i16) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut data: *mut u8 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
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
        logError((1 as i32), ((b"%s getFrameData: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483649 as u32)) as i32));
        return (((2147483649 as u32)) as i32);
    }
    ret = fts_writeReadU8UX(info, (((167 as i32)) as u8), (((2 as i32)) as u32), ((address) as u64), data, size, (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s getFrameData: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483650 as u32)) as i32));
        kfree(((data) as *const core::ffi::c_void));
        return (((2147483650 as u32)) as i32);
    }
    j = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((2 as i32)); i = __nv; __nv }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            (*(frame).wrapping_offset((j) as isize)) = (((((((((*(data).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as i32)) << (((8 as i32)) as u32))).wrapping_add((((*(data).wrapping_offset((i) as isize))) as i32)))) as i16);
            { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
        }
    }
    kfree(((data) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getSenseLen(mut info: *mut fts_ts_info) -> i32 {
    if ((((((*(info)).systemInfo).u8_scrRxLen) as i32)) == ((0 as i32))) {
        getChannelsLength(info);
    }
    return ((((*(info)).systemInfo).u8_scrRxLen) as i32);
}

// source line 135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getForceLen(mut info: *mut fts_ts_info) -> i32 {
    if ((((((*(info)).systemInfo).u8_scrTxLen) as i32)) == ((0 as i32))) {
        getChannelsLength(info);
    }
    return ((((*(info)).systemInfo).u8_scrTxLen) as i32);
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getMSFrame3(mut info: *mut fts_ts_info, mut r#type: u32, mut frame: *mut MutualSenseFrame) -> i32 {
    let mut offset: u16 = 0 as u16;
    let mut ret: i32 = 0 as i32;
    let mut force_len: i32 = 0 as i32;
    let mut sense_len: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                force_len = getForceLen(info);
                sense_len = getSenseLen(info);
                (*(frame)).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
                logError((0 as i32), ((b"%s %s: Starting to get frame %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getMSFrame3\0".as_ptr()) as *const u8), r#type);
                match ((r#type) as i128) {
                    0 => '__kf_sw_1: {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    },
                    1 => '__kf_sw_1: {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    },
                    2 => '__kf_sw_1: {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    },
                    3 => '__kf_sw_1: {
                        __kforge_lbl = 4; continue '__kforge_sm;
                    },
                    4 => '__kf_sw_1: {
                        __kforge_lbl = 6; continue '__kforge_sm;
                    },
                    5 => '__kf_sw_1: {
                        __kforge_lbl = 7; continue '__kforge_sm;
                    },
                    6 => '__kf_sw_1: {
                        __kforge_lbl = 8; continue '__kforge_sm;
                    },
                    7 => '__kf_sw_1: {
                        __kforge_lbl = 9; continue '__kforge_sm;
                    },
                    8 => '__kf_sw_1: {
                        __kforge_lbl = 11; continue '__kforge_sm;
                    },
                    9 => '__kf_sw_1: {
                        __kforge_lbl = 12; continue '__kforge_sm;
                    },
                    10 => '__kf_sw_1: {
                        __kforge_lbl = 13; continue '__kforge_sm;
                    },
                    11 => '__kf_sw_1: {
                        __kforge_lbl = 14; continue '__kforge_sm;
                    },
                    _ => '__kf_sw_1: {
                        __kforge_lbl = 16; continue '__kforge_sm;
                    },
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_0
            1 => {
                offset = ((*(info)).systemInfo).u16_msTchRawAddr;
                __kforge_lbl = 5; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_1
            2 => {
                offset = ((*(info)).systemInfo).u16_msTchFilterAddr;
                __kforge_lbl = 5; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_2
            3 => {
                offset = ((*(info)).systemInfo).u16_msTchStrenAddr;
                __kforge_lbl = 5; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_3
            4 => {
                offset = ((*(info)).systemInfo).u16_msTchBaselineAddr;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: LOAD_NORM
            5 => {
                if ((((force_len) == ((0 as i32)))) || (((sense_len) == ((0 as i32))))) {
                    logError((1 as i32), ((b"%s %s: number of channels not initialized ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getMSFrame3\0".as_ptr()) as *const u8), (((2147489024 as u32)) as i32));
                    return ((-2146495232i128) as i32);
                }
                __kforge_lbl = 17; continue '__kforge_sm;
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_4
            6 => {
                offset = ((*(info)).systemInfo).u16_keyRawAddr;
                __kforge_lbl = 10; continue '__kforge_sm;
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_5
            7 => {
                offset = ((*(info)).systemInfo).u16_keyFilterAddr;
                __kforge_lbl = 10; continue '__kforge_sm;
                __kforge_lbl = 8;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_6
            8 => {
                offset = ((*(info)).systemInfo).u16_keyStrenAddr;
                __kforge_lbl = 10; continue '__kforge_sm;
                __kforge_lbl = 9;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_7
            9 => {
                offset = ((*(info)).systemInfo).u16_keyBaselineAddr;
                __kforge_lbl = 10;
                continue '__kforge_sm;
            }
            // label: LOAD_KEY
            10 => {
                if ((((((*(info)).systemInfo).u8_keyLen) as i32)) == ((0 as i32))) {
                    logError((1 as i32), ((b"%s %s: number of channels not initialized ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getMSFrame3\0".as_ptr()) as *const u8), (((2147489024 as u32)) as i32));
                    return ((-2146495232i128) as i32);
                }
                force_len = (1 as i32);
                sense_len = ((((*(info)).systemInfo).u8_keyLen) as i32);
                __kforge_lbl = 17; continue '__kforge_sm;
                __kforge_lbl = 11;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_8
            11 => {
                offset = ((*(info)).systemInfo).u16_frcRawAddr;
                __kforge_lbl = 15; continue '__kforge_sm;
                __kforge_lbl = 12;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_9
            12 => {
                offset = ((*(info)).systemInfo).u16_frcFilterAddr;
                __kforge_lbl = 15; continue '__kforge_sm;
                __kforge_lbl = 13;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_10
            13 => {
                offset = ((*(info)).systemInfo).u16_frcStrenAddr;
                __kforge_lbl = 15; continue '__kforge_sm;
                __kforge_lbl = 14;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_11
            14 => {
                offset = ((*(info)).systemInfo).u16_frcBaselineAddr;
                __kforge_lbl = 15;
                continue '__kforge_sm;
            }
            // label: LOAD_FRC
            15 => {
                if ((force_len) == ((0 as i32))) {
                    logError((1 as i32), ((b"%s %s: number of channels not initialized ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getMSFrame3\0".as_ptr()) as *const u8), (((2147489024 as u32)) as i32));
                    return ((-2146495232i128) as i32);
                }
                sense_len = (1 as i32);
                __kforge_lbl = 17; continue '__kforge_sm;
                __kforge_lbl = 16;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_12
            16 => {
                logError((1 as i32), ((b"%s %s: Invalid type ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getMSFrame3\0".as_ptr()) as *const u8), ((-2146500602i128) as i32));
                return ((-2146500602i128) as i32);
                __kforge_lbl = 17;
                continue '__kforge_sm;
            }
            // label: __kf_swend_0
            17 => {
                (*(frame)).node_data_size = ((force_len).wrapping_mul(sense_len));
                ((*(frame)).header).force_node = force_len;
                ((*(frame)).header).sense_node = sense_len;
                ((*(frame)).header).r#type = ((r#type) as i32);
                logError((0 as i32), ((b"%s %s: Force_len = %d Sense_len = %d Offset = %04X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getMSFrame3\0".as_ptr()) as *const u8), force_len, sense_len, ((offset) as i32));
                (*(frame)).node_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((((*(frame)).node_data_size) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((((*(frame)).node_data_size) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i16);
                if (((*(frame)).node_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
                    logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getMSFrame3\0".as_ptr()) as *const u8), ((-2146500607i128) as i32));
                    return ((-2146500607i128) as i32);
                }
                ret = getFrameData(info, offset, (((*(frame)).node_data_size).wrapping_mul((2 as i32))), (*(frame)).node_data);
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getMSFrame3\0".as_ptr()) as *const u8), (((2147485184 as u32)) as i32));
                    kfree((((*(frame)).node_data) as *const core::ffi::c_void));
                    (*(frame)).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
                    return ((((ret) | ((((2147485184 as u32)) as i32)))) | ((((2148466688 as u32)) as i32)));
                }
                logError((0 as i32), ((b"%s Frame acquired!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                return (*(frame)).node_data_size;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getSSFrame3(mut info: *mut fts_ts_info, mut r#type: u32, mut frame: *mut SelfSenseFrame) -> i32 {
    let mut offset_force: u16 = 0 as u16;
    let mut offset_sense: u16 = 0 as u16;
    let mut ret: i32 = 0 as i32;
    (*(frame)).force_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
    (*(frame)).sense_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
    ((*(frame)).header).force_node = getForceLen(info);
    ((*(frame)).header).sense_node = getSenseLen(info);
    if ((((((*(frame)).header).force_node) == ((0 as i32)))) || (((((*(frame)).header).sense_node) == ((0 as i32))))) {
        logError((1 as i32), ((b"%s %s: number of channels not initialized ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSSFrame3\0".as_ptr()) as *const u8), (((2147489024 as u32)) as i32));
        return ((-2146495232i128) as i32);
    }
    logError((0 as i32), ((b"%s %s: Starting to get frame %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSSFrame3\0".as_ptr()) as *const u8), r#type);
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            offset_force = ((*(info)).systemInfo).u16_ssTchTxRawAddr;
            offset_sense = ((*(info)).systemInfo).u16_ssTchRxRawAddr;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            offset_force = ((*(info)).systemInfo).u16_ssTchTxFilterAddr;
            offset_sense = ((*(info)).systemInfo).u16_ssTchRxFilterAddr;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            offset_force = ((*(info)).systemInfo).u16_ssTchTxStrenAddr;
            offset_sense = ((*(info)).systemInfo).u16_ssTchRxStrenAddr;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            offset_force = ((*(info)).systemInfo).u16_ssTchTxBaselineAddr;
            offset_sense = ((*(info)).systemInfo).u16_ssTchRxBaselineAddr;
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            offset_force = ((*(info)).systemInfo).u16_ssHvrTxRawAddr;
            offset_sense = ((*(info)).systemInfo).u16_ssHvrRxRawAddr;
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            offset_force = ((*(info)).systemInfo).u16_ssHvrTxFilterAddr;
            offset_sense = ((*(info)).systemInfo).u16_ssHvrRxFilterAddr;
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            offset_force = ((*(info)).systemInfo).u16_ssHvrTxStrenAddr;
            offset_sense = ((*(info)).systemInfo).u16_ssHvrRxStrenAddr;
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            offset_force = ((*(info)).systemInfo).u16_ssHvrTxBaselineAddr;
            offset_sense = ((*(info)).systemInfo).u16_ssHvrRxBaselineAddr;
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            offset_force = ((*(info)).systemInfo).u16_ssPrxTxRawAddr;
            offset_sense = ((*(info)).systemInfo).u16_ssPrxRxRawAddr;
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            offset_force = ((*(info)).systemInfo).u16_ssPrxTxFilterAddr;
            offset_sense = ((*(info)).systemInfo).u16_ssPrxRxFilterAddr;
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            offset_force = ((*(info)).systemInfo).u16_ssPrxTxStrenAddr;
            offset_sense = ((*(info)).systemInfo).u16_ssPrxRxStrenAddr;
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            offset_force = ((*(info)).systemInfo).u16_ssPrxTxBaselineAddr;
            offset_sense = ((*(info)).systemInfo).u16_ssPrxRxBaselineAddr;
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            if ((((((*(info)).systemInfo).u8_ssDetScanSet) as i32)) == ((0 as i32))) {
                offset_force = ((*(info)).systemInfo).u16_ssDetRawAddr;
                offset_sense = (0 as u16);
                ((*(frame)).header).sense_node = (0 as i32);
            } else {
                offset_sense = ((*(info)).systemInfo).u16_ssDetRawAddr;
                offset_force = (0 as u16);
                ((*(frame)).header).force_node = (0 as i32);
            }
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            if ((((((*(info)).systemInfo).u8_ssDetScanSet) as i32)) == ((0 as i32))) {
                offset_force = ((*(info)).systemInfo).u16_ssDetFilterAddr;
                offset_sense = (0 as u16);
                ((*(frame)).header).sense_node = (0 as i32);
            } else {
                offset_sense = ((*(info)).systemInfo).u16_ssDetFilterAddr;
                offset_force = (0 as u16);
                ((*(frame)).header).force_node = (0 as i32);
            }
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            if ((((((*(info)).systemInfo).u8_ssDetScanSet) as i32)) == ((0 as i32))) {
                offset_force = ((*(info)).systemInfo).u16_ssDetBaselineAddr;
                offset_sense = (0 as u16);
                ((*(frame)).header).sense_node = (0 as i32);
            } else {
                offset_sense = ((*(info)).systemInfo).u16_ssDetBaselineAddr;
                offset_force = (0 as u16);
                ((*(frame)).header).force_node = (0 as i32);
            }
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            if ((((((*(info)).systemInfo).u8_ssDetScanSet) as i32)) == ((0 as i32))) {
                offset_force = ((*(info)).systemInfo).u16_ssDetStrenAddr;
                offset_sense = (0 as u16);
                ((*(frame)).header).sense_node = (0 as i32);
            } else {
                offset_sense = ((*(info)).systemInfo).u16_ssDetStrenAddr;
                offset_force = (0 as u16);
                ((*(frame)).header).force_node = (0 as i32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            logError((1 as i32), ((b"%s %s: Invalid type ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSSFrame3\0".as_ptr()) as *const u8), ((-2146500602i128) as i32));
            return ((-2146500602i128) as i32);
        },
    }
    ((*(frame)).header).r#type = ((r#type) as i32);
    logError((0 as i32), ((b"%s %s: Force_len = %d Sense_len = %d Offset_force = %04X Offset_sense = %04X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSSFrame3\0".as_ptr()) as *const u8), ((*(frame)).header).force_node, ((*(frame)).header).sense_node, ((offset_force) as i32), ((offset_sense) as i32));
    (*(frame)).force_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((((*(frame)).header).force_node) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((((*(frame)).header).force_node) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i16);
    if (((*(frame)).force_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        logError((1 as i32), ((b"%s %s: can not allocate force_data ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSSFrame3\0".as_ptr()) as *const u8), ((-2146500607i128) as i32));
        return ((-2146500607i128) as i32);
    }
    (*(frame)).sense_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((((*(frame)).header).sense_node) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((((*(frame)).header).sense_node) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i16);
    if (((*(frame)).sense_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
        kfree((((*(frame)).force_data) as *const core::ffi::c_void));
        (*(frame)).force_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
        logError((1 as i32), ((b"%s %s: can not allocate sense_data ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSSFrame3\0".as_ptr()) as *const u8), ((-2146500607i128) as i32));
        return ((-2146500607i128) as i32);
    }
    ret = getFrameData(info, offset_force, ((((*(frame)).header).force_node).wrapping_mul((2 as i32))), (*(frame)).force_data);
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: error while reading force data ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSSFrame3\0".as_ptr()) as *const u8), (((2147485184 as u32)) as i32));
        kfree((((*(frame)).force_data) as *const core::ffi::c_void));
        (*(frame)).force_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
        kfree((((*(frame)).sense_data) as *const core::ffi::c_void));
        (*(frame)).sense_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
        return ((((ret) | ((((2147485184 as u32)) as i32)))) | ((((2148466688 as u32)) as i32)));
    }
    ret = getFrameData(info, offset_sense, ((((*(frame)).header).sense_node).wrapping_mul((2 as i32))), (*(frame)).sense_data);
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: error while reading sense data ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSSFrame3\0".as_ptr()) as *const u8), (((2147485184 as u32)) as i32));
        kfree((((*(frame)).force_data) as *const core::ffi::c_void));
        (*(frame)).force_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
        kfree((((*(frame)).sense_data) as *const core::ffi::c_void));
        (*(frame)).sense_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
        return ((((ret) | ((((2147485184 as u32)) as i32)))) | ((((2148466688 as u32)) as i32)));
    }
    logError((0 as i32), ((b"%s Frame acquired!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    return ((((*(frame)).header).force_node).wrapping_add(((*(frame)).header).sense_node));
}

// source line 481
unsafe extern "C" fn readSyncDataHeader(mut info: *mut fts_ts_info, mut r#type: u8, mut msHeader: *mut DataHeader, mut ssHeader: *mut DataHeader, mut address: *mut u64) -> i32 {
    let mut offset: u64 = (0 as u64);
    let mut data: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut ret: i32 = fts_writeReadU8UX(info, (((167 as i32)) as u8), (((2 as i32)) as u32), offset, (((&raw mut (data))) as *mut u8), (16 as i32), (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: error while reading data header ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSyncDataHeader\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    logError((0 as i32), ((b"%s Read Data Header done!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    if (((((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((165 as i32))) {
        logError((1 as i32), ((b"%s %s: The Header Signature was wrong! %02X != %02X ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSyncDataHeader\0".as_ptr()) as *const u8), (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (165 as i32), (((2147485696 as u32)) as i32));
        return (((2147485696 as u32)) as i32);
    }
    if (((((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) != (((r#type) as i32))) {
        logError((1 as i32), ((b"%s %s: Wrong type found! %02X!=%02X ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSyncDataHeader\0".as_ptr()) as *const u8), (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), ((r#type) as i32), (((2147485440 as u32)) as i32));
        return (((2147485440 as u32)) as i32);
    }
    logError((0 as i32), ((b"%s Type = %02X of SyncFrame data OK!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((r#type) as i32));
    (*(msHeader)).force_node = (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32);
    (*(msHeader)).sense_node = (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32);
    logError((0 as i32), ((b"%s MS Frame force_node = %d, sense_node = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(msHeader)).force_node, (*(msHeader)).sense_node);
    (*(ssHeader)).force_node = (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32);
    (*(ssHeader)).sense_node = (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as i32);
    logError((0 as i32), ((b"%s SS Frame force_node = %d, sense_node = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(ssHeader)).force_node, (*(ssHeader)).sense_node);
    (*(address)) = ((((offset).wrapping_add((((16 as i32)) as u64)))).wrapping_add((((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as u64)));
    return (0 as i32);
}

// source line 545
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getSyncFrame(mut info: *mut fts_ts_info, mut r#type: u8, mut msFrame: *mut MutualSenseFrame, mut ssFrame: *mut SelfSenseFrame) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut address: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_ERROR: {
        (*(msFrame)).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
        (*(ssFrame)).force_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
        (*(ssFrame)).sense_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
        logError((0 as i32), ((b"%s %s: Starting to get Sync Frame %02X...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSyncFrame\0".as_ptr()) as *const u8), ((r#type) as i32));
        match ((((r#type) as i32)) as i128) {
            48 => '__kf_sw_1: {
                ((*(msFrame)).header).r#type = (0 as i32);
                ((*(ssFrame)).header).r#type = (0 as i32);
                break '__kf_sw_1;
            },
            49 => '__kf_sw_1: {
                ((*(msFrame)).header).r#type = (1 as i32);
                ((*(ssFrame)).header).r#type = (1 as i32);
                break '__kf_sw_1;
            },
            50 => '__kf_sw_1: {
                ((*(msFrame)).header).r#type = (3 as i32);
                ((*(ssFrame)).header).r#type = (3 as i32);
                break '__kf_sw_1;
            },
            51 => '__kf_sw_1: {
                ((*(msFrame)).header).r#type = (2 as i32);
                ((*(ssFrame)).header).r#type = (2 as i32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                return ((-2146500602i128) as i32);
            },
        }
        logError((0 as i32), ((b"%s %s: Requesting Sync Frame %02X...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSyncFrame\0".as_ptr()) as *const u8), ((r#type) as i32));
        res = requestSyncFrame(info, r#type);
        if ((res) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: error while requesting Sync Frame ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSyncFrame\0".as_ptr()) as *const u8), ((res) | ((((2147485184 as u32)) as i32))));
            return ((res) | ((((2147485184 as u32)) as i32)));
        }
        res = readSyncDataHeader(info, r#type, (((&raw mut (*(msFrame)).header)) as *mut DataHeader), (((&raw mut (*(ssFrame)).header)) as *mut DataHeader), (((&raw mut (address))) as *mut u64));
        if ((res) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: error while reading Sync Frame header... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSyncFrame\0".as_ptr()) as *const u8), ((res) | ((((2147485184 as u32)) as i32))));
            return ((res) | ((((2147485184 as u32)) as i32)));
        }
        (*(msFrame)).node_data_size = ((((*(msFrame)).header).force_node).wrapping_mul(((*(msFrame)).header).sense_node));
        (*(msFrame)).node_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((((*(msFrame)).node_data_size) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((((*(msFrame)).node_data_size) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i16);
        if (((*(msFrame)).node_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
            logError((1 as i32), ((b"%s %s: impossible allocate memory for MS frame... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSyncFrame\0".as_ptr()) as *const u8), ((-2146500607i128) as i32));
            return ((-2146500607i128) as i32);
        }
        logError((0 as i32), ((b"%s %s: Getting MS frame at %04llX...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSyncFrame\0".as_ptr()) as *const u8), address);
        res = getFrameData(info, ((address) as u16), (((*(msFrame)).node_data_size).wrapping_mul((2 as i32))), (*(msFrame)).node_data);
        if ((res) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: error while getting MS data...ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSyncFrame\0".as_ptr()) as *const u8), res);
            { let __old = res; let __nv = (__old | (((-2146499072i128) as i32))); res = __nv; __nv };
            break '__lbl_ERROR;
        }
        { let __old = address; let __nv = __old.wrapping_add((((((*(msFrame)).node_data_size).wrapping_mul((2 as i32)))) as u64)); address = __nv; __nv };
        (*(ssFrame)).force_data = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_noprof(((((((*(ssFrame)).header).force_node) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_noprof(((((((*(ssFrame)).header).force_node) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut i16);
        if (((*(ssFrame)).force_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
            logError((1 as i32), ((b"%s %s: impossible allocate memory for SS force frame...ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSyncFrame\0".as_ptr()) as *const u8), ((-2146500607i128) as i32));
            res = ((-2146500607i128) as i32);
            break '__lbl_ERROR;
        }
        logError((0 as i32), ((b"%s %s: Getting SS force frame at %04llX...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSyncFrame\0".as_ptr()) as *const u8), address);
        res = getFrameData(info, ((address) as u16), ((((*(ssFrame)).header).force_node).wrapping_mul((2 as i32))), (*(ssFrame)).force_data);
        if ((res) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: error while getting SS force data...ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSyncFrame\0".as_ptr()) as *const u8), res);
            { let __old = res; let __nv = (__old | (((-2146499072i128) as i32))); res = __nv; __nv };
            break '__lbl_ERROR;
        }
        { let __old = address; let __nv = __old.wrapping_add(((((((*(ssFrame)).header).force_node).wrapping_mul((2 as i32)))) as u64)); address = __nv; __nv };
        (*(ssFrame)).sense_data = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_noprof(((((((*(ssFrame)).header).sense_node) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_noprof(((((((*(ssFrame)).header).sense_node) as u64)).wrapping_mul((2u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut i16);
        if (((*(ssFrame)).sense_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
            logError((1 as i32), ((b"%s %s: impossible allocate memory for SS sense frame...ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSyncFrame\0".as_ptr()) as *const u8), ((-2146500607i128) as i32));
            res = ((-2146500607i128) as i32);
            break '__lbl_ERROR;
        }
        logError((0 as i32), ((b"%s %s: Getting SS sense frame at %04llX...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSyncFrame\0".as_ptr()) as *const u8), address);
        res = getFrameData(info, ((address) as u16), ((((*(ssFrame)).header).sense_node).wrapping_mul((2 as i32))), (*(ssFrame)).sense_data);
        if ((res) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: error while getting SS sense data...ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getSyncFrame\0".as_ptr()) as *const u8), res);
            { let __old = res; let __nv = (__old | (((-2146499072i128) as i32))); res = __nv; __nv };
            break '__lbl_ERROR;
        }
    } // label: ERROR
    if ((res) < ((0 as i32))) {
        if (((*(msFrame)).node_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
            kfree((((*(msFrame)).node_data) as *const core::ffi::c_void));
            (*(msFrame)).node_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
        }
        if (((*(ssFrame)).force_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
            kfree((((*(ssFrame)).force_data) as *const core::ffi::c_void));
            (*(ssFrame)).force_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
        }
        if (((*(ssFrame)).sense_data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut i16))) {
            kfree((((*(ssFrame)).sense_data) as *const core::ffi::c_void));
            (*(ssFrame)).sense_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
        }
        logError((0 as i32), ((b"Getting Sync Frame FAILED! ERROR %08X!\n\0".as_ptr()) as *const u8), res);
    } else {
        logError((0 as i32), ((b"Getting Sync Frame FINISHED!\n\0".as_ptr()) as *const u8));
        res = (((((*(msFrame)).node_data_size).wrapping_add(((*(ssFrame)).header).force_node))).wrapping_add(((*(ssFrame)).header).sense_node));
    }
    return res;
    0 as i32
}

