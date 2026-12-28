// ===========================================================================
// LAYER 1: Module Core Logic — ftsCore
// Source: qcom/opensource/touch-drivers/st/fts_lib/ftsCore.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn initCore(mut info: *mut fts_ts_info) -> i32 {
    let mut ret: i32 = (0 as i32);
    logError((0 as i32), ((b"%s %s: Initialization of the Core...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"initCore\0".as_ptr()) as *const u8));
    { let __old = ret; let __nv = (__old | (openChannel(((info) as *mut core::ffi::c_void)))); ret = __nv; __nv };
    if (*(info)).is_primary {
        { let __old = ret; let __nv = (__old | (resetErrorList())); ret = __nv; __nv };
        { let __old = ret; let __nv = (__old | (initTestToDo())); ret = __nv; __nv };
    }
    (*(info)).reset_gpio = (*((*(info)).board)).reset_gpio;
    logError((1 as i32), ((b"%s setResetGpio: reset_gpio = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(info)).reset_gpio);
    if ((ret) < ((0 as i32))) {
        logError((0 as i32), ((b"%s %s: Initialization Core ERROR %08X!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"initCore\0".as_ptr()) as *const u8), ret);
    } else {
        logError((0 as i32), ((b"%s %s: Initialization Finished!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"initCore\0".as_ptr()) as *const u8));
    }
    return ret;
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_system_reset(mut info: *mut fts_ts_info) -> i32 {
    let mut readData: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut event_to_search: i32 = 0 as i32;
    let mut res: i32 = ((1 as i32)).wrapping_neg();
    let mut i: i32 = 0 as i32;
    let mut data: [u8; 1] = { let mut __init: [u8; 1] = core::mem::zeroed();
__init[0] = (((129 as i32)) as u8);
__init };
    event_to_search = (3 as i32);
    logError((0 as i32), ((b"%s System resetting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < ((3 as i32)))) && (((res) < ((0 as i32)))))) { break '__kf_loop_1; }
            resetErrorList();
            fts_disableInterrupt(info);
            if (((*((*(info)).board)).reset_gpio) == (((1 as i32)).wrapping_neg())) {
                res = fts_writeU8UX(info, (((250 as i32)) as u8), (((4 as i32)) as u32), (((536870948 as i32)) as u64), (((&raw mut (data))) as *mut u8), (((1 as u64)) as i32));
            } else {
                gpio_set_value((((*((*(info)).board)).reset_gpio) as u32), (0 as i32));
                msleep((((10 as i32)) as u32));
                gpio_set_value((((*((*(info)).board)).reset_gpio) as u32), (1 as i32));
                res = (0 as i32);
            }
            if ((res) < ((0 as i32))) {
                logError((1 as i32), ((b"%s fts_system_reset: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483651 as u32)) as i32));
            } else {
                res = pollForEvent(info, (((&raw mut (event_to_search))) as *mut i32), (1 as i32), (((&raw mut (readData))) as *mut u8), (750 as i32));
                if ((res) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s fts_system_reset: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
                }
            }
        }
    }
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s fts_system_reset...failed after 3 attempts: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((res) | ((((2147486464 as u32)) as i32))));
        return ((res) | ((((2147486464 as u32)) as i32)));
    } else {
        logError((0 as i32), ((b"%s System reset DONE!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        (*(info)).system_reseted_down = (1 as i32);
        (*(info)).system_reseted_up = (1 as i32);
        return (0 as i32);
    }
    0 as i32
}

// source line 127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn isSystemResettedDown(mut info: *mut fts_ts_info) -> i32 {
    return (*(info)).system_reseted_down;
}

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn isSystemResettedUp(mut info: *mut fts_ts_info) -> i32 {
    return (*(info)).system_reseted_up;
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn setSystemResetedDown(mut info: *mut fts_ts_info, mut val: i32) {
    (*(info)).system_reseted_down = val;
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn setSystemResetedUp(mut info: *mut fts_ts_info, mut val: i32) {
    (*(info)).system_reseted_up = val;
}

// source line 178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pollForEvent(mut info: *mut fts_ts_info, mut event_to_search: *mut i32, mut event_bytes: i32, mut readData: *mut u8, mut time_to_wait: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut find: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut count_err: i32 = 0 as i32;
    let mut time_to_count: i32 = 0 as i32;
    let mut err_handling: i32 = (0 as i32);
    let mut clock: StopWatch = core::mem::zeroed::<StopWatch>();
    let mut cmd: [u8; 1] = { let mut __init: [u8; 1] = core::mem::zeroed();
__init[0] = (((135 as i32)) as u8);
__init };
    let mut temp: [u8; 128] = { let mut __init: [u8; 128] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    find = (0 as i32);
    retry = (0 as i32);
    count_err = (0 as i32);
    time_to_count = { let __a: i32 = time_to_wait; let __b: i32 = (50 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    startStopWatch((((&raw mut (clock))) as *mut StopWatch));
    '__kf_loop_1: while ((((((find) != ((1 as i32)))) && (((retry) < (time_to_count))))) && (((fts_writeReadU8UX(info, (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)), (0 as u32), (0 as u64), readData, (8 as i32), (1 as i32))) >= ((0 as i32))))) {
        if (((((*(readData).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((243 as i32))) {
            logError((1 as i32), ((b"%s %s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), printHex(((b"ERROR EVENT = \0".as_ptr()) as *mut u8), readData, (8 as i32), (((&raw mut (temp))) as *mut u8)));
            memset((((((&raw mut (temp))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((128 as i32)) as u64));
            { let __old = count_err; let __nv = (__old).wrapping_add(1); count_err = __nv; __old };
            err_handling = errorHandler(info, readData, (8 as i32));
            if ((((((err_handling) as u32)) & ((4043243520 as u32)))) == ((((((2148335616 as u32)) as i32)) as u32))) {
                logError((1 as i32), ((b"%s pollForEvent: forced to be stopped! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), err_handling);
                return err_handling;
            }
        } else {
            if (((((*(readData).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32))) {
                logError((1 as i32), ((b"%s %s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), printHex(((b"READ EVENT = \0".as_ptr()) as *mut u8), readData, (8 as i32), (((&raw mut (temp))) as *mut u8)));
                memset((((((&raw mut (temp))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((128 as i32)) as u64));
            }
            if (((((((*(readData).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((3 as i32)))) && ((((*(event_to_search).wrapping_offset(((0 as i32)) as isize))) != ((3 as i32))))) {
                logError((1 as i32), ((b"%s pollForEvent: Unmanned Controller Ready Event! Setting reset flags...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                setSystemResetedUp(info, (1 as i32));
                setSystemResetedDown(info, (1 as i32));
            }
        }
        find = (1 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (event_bytes))) { break '__kf_loop_2; }
                if (((((*(event_to_search).wrapping_offset((i) as isize))) != (((1 as i32)).wrapping_neg()))) && ((((((*(readData).wrapping_offset((i) as isize))) as i32)) != ((*(event_to_search).wrapping_offset((i) as isize)))))) {
                    find = (0 as i32);
                    break '__kf_loop_2;
                }
            }
        }
        { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
        msleep((((50 as i32)) as u32));
    }
    stopStopWatch((((&raw mut (clock))) as *mut StopWatch));
    if ((((retry) >= (time_to_count))) && (((find) != ((1 as i32))))) {
        logError((1 as i32), ((b"%s pollForEvent: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483655 as u32)) as i32));
        return (((2147483655 as u32)) as i32);
    } else {
        if ((find) == ((1 as i32))) {
            logError((0 as i32), ((b"%s %s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), printHex(((b"FOUND EVENT = \0".as_ptr()) as *mut u8), readData, (8 as i32), (((&raw mut (temp))) as *mut u8)));
            memset((((((&raw mut (temp))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((128 as i32)) as u64));
            logError((0 as i32), ((b"%s Event found in %d ms (%d iterations)! Number of errors found = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), elapsedMillisecond((((&raw mut (clock))) as *mut StopWatch)), retry, count_err);
            return count_err;
        } else {
            logError((1 as i32), ((b"%s pollForEvent: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483650 as u32)) as i32));
            return (((2147483650 as u32)) as i32);
        }
    }
    0 as i32
}

// source line 280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn checkEcho(mut info: *mut fts_ts_info, mut cmd: *mut u8, mut size: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut event_to_search: [i32; 8] = core::mem::zeroed::<[i32; 8]>();
    let mut readData: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    if ((size) < ((1 as i32))) {
        logError((1 as i32), ((b"%s checkEcho: Invalid Size = %d not valid! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), size, (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    } else {
        if ((((size).wrapping_add((4 as i32)))) > ((8 as i32))) {
            size = (4 as i32);
        }
        (*((((&raw mut (event_to_search))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (67 as i32);
        (*((((&raw mut (event_to_search))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (1 as i32);
        {
            i = (2 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((size).wrapping_add((2 as i32)))))) { break '__kf_loop_1; }
                (*((((&raw mut (event_to_search))) as *mut i32)).wrapping_offset((i) as isize)) = (((*(cmd).wrapping_offset((((i).wrapping_sub((2 as i32)))) as isize))) as i32);
            }
        }
        if (((((((((*(cmd).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((164 as i32)))) && ((((((*(cmd).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32)))))) && ((((((((*(cmd).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((3 as i32)))) || ((((((*(cmd).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((2 as i32))))))) {
            ret = pollForEvent(info, (((&raw mut (event_to_search))) as *mut i32), ((size).wrapping_add((2 as i32))), (((&raw mut (readData))) as *mut u8), (10000 as i32));
        } else {
            if (((((((*(cmd).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((164 as i32)))) && ((((((*(cmd).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((3 as i32))))) {
                ret = pollForEvent(info, (((&raw mut (event_to_search))) as *mut i32), ((size).wrapping_add((2 as i32))), (((&raw mut (readData))) as *mut u8), (5000 as i32));
            } else {
                ret = pollForEvent(info, (((&raw mut (event_to_search))) as *mut i32), ((size).wrapping_add((2 as i32))), (((&raw mut (readData))) as *mut u8), (2500 as i32));
            }
        }
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s checkEcho: Echo Event not found! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
            return ((ret) | ((((2148401152 as u32)) as i32)));
        } else {
            if ((ret) > ((0 as i32))) {
                logError((1 as i32), ((b"%s checkEcho: Echo Event found but with some error events before! num_error = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
                return (((2148401152 as u32)) as i32);
            }
        }
        logError((0 as i32), ((b"%s ECHO OK!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        return ret;
    }
    0 as i32
}

// source line 345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn setScanMode(mut info: *mut fts_ts_info, mut mode: u8, mut settings: u8) -> i32 {
    let mut cmd: [u8; 3] = { let mut __init: [u8; 3] = core::mem::zeroed();
__init[0] = (((160 as i32)) as u8);
__init[1] = mode;
__init[2] = settings;
__init };
    let mut ret: i32 = 0 as i32;
    let mut size: i32 = (3 as i32);
    logError((0 as i32), ((b"%s %s: Setting scan mode: mode = %02X settings = %02X !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"setScanMode\0".as_ptr()) as *const u8), ((mode) as i32), ((settings) as i32));
    if ((((mode) as i32)) == ((1 as i32))) {
        size = (2 as i32);
    }
    ret = fts_write(info, (((&raw mut (cmd))) as *mut u8), size);
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: write failed...ERROR %08X !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"setScanMode\0".as_ptr()) as *const u8), ret);
        return ((ret) | ((((2147485952 as u32)) as i32)));
    }
    logError((0 as i32), ((b"%s %s: Setting scan mode OK!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"setScanMode\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn setFeatures(mut info: *mut fts_ts_info, mut feat: u8, mut settings: *mut u8, mut size: i32) -> i32 {
    let mut cmd: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    cmd = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((((2 as i32)).wrapping_add(size))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((((2 as i32)).wrapping_add(size))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((cmd) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        return (((2147483649 as u32)) as i32);
    }
    logError((0 as i32), ((b"%s %s: Setting feature: feat = %02X !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"setFeatures\0".as_ptr()) as *const u8), ((feat) as i32));
    (*(cmd).wrapping_offset(((0 as i32)) as isize)) = (((162 as i32)) as u8);
    (*(cmd).wrapping_offset(((1 as i32)) as isize)) = feat;
    logError((0 as i32), ((b"%s %s: Settings = \0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"setFeatures\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            (*(cmd).wrapping_offset(((((2 as i32)).wrapping_add(i))) as isize)) = (*(settings).wrapping_offset((i) as isize));
            logError((0 as i32), ((b"%02X \0".as_ptr()) as *const u8), (((*(settings).wrapping_offset((i) as isize))) as i32));
        }
    }
    logError((0 as i32), ((b"\n\0".as_ptr()) as *const u8));
    ret = fts_write(info, cmd, (((2 as i32)).wrapping_add(size)));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: write failed...ERROR %08X !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"setFeatures\0".as_ptr()) as *const u8), ret);
        kfree(((cmd) as *const core::ffi::c_void));
        return ((ret) | ((((2147486208 as u32)) as i32)));
    }
    logError((0 as i32), ((b"%s %s: Setting feature OK!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"setFeatures\0".as_ptr()) as *const u8));
    kfree(((cmd) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn writeSysCmd(mut info: *mut fts_ts_info, mut sys_cmd: u8, mut sett: *mut u8, mut size: i32) -> i32 {
    let mut cmd: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    cmd = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((((2 as i32)).wrapping_add(size))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((((2 as i32)).wrapping_add(size))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((cmd) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        return (((2147483649 as u32)) as i32);
    }
    (*(cmd).wrapping_offset(((0 as i32)) as isize)) = (((164 as i32)) as u8);
    (*(cmd).wrapping_offset(((1 as i32)) as isize)) = sys_cmd;
    logError((0 as i32), ((b"%s %s: Command = %02X %02X \0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"writeSysCmd\0".as_ptr()) as *const u8), (((*(cmd).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(cmd).wrapping_offset(((1 as i32)) as isize))) as i32));
    {
        ret = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ret; let __nv = (__old).wrapping_add(1); ret = __nv; __old }; }
            if !(((ret) < (size))) { break '__kf_loop_1; }
            (*(cmd).wrapping_offset(((((2 as i32)).wrapping_add(ret))) as isize)) = (*(sett).wrapping_offset((ret) as isize));
            logError((0 as i32), ((b"%02X \0".as_ptr()) as *const u8), (((*(cmd).wrapping_offset(((((2 as i32)).wrapping_add(ret))) as isize))) as i32));
        }
    }
    logError((0 as i32), ((b"\n\0".as_ptr()) as *const u8));
    logError((0 as i32), ((b"%s %s: Writing Sys command...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"writeSysCmd\0".as_ptr()) as *const u8));
    if ((((sys_cmd) as i32)) != ((6 as i32))) {
        ret = fts_writeFwCmd(info, cmd, (((2 as i32)).wrapping_add(size)));
    } else {
        if ((size) >= ((1 as i32))) {
            ret = requestSyncFrame(info, (*(sett).wrapping_offset(((0 as i32)) as isize)));
        } else {
            logError((1 as i32), ((b"%s %s: No setting argument! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"writeSysCmd\0".as_ptr()) as *const u8), (((2147483654 as u32)) as i32));
            kfree(((cmd) as *const core::ffi::c_void));
            return (((2147483654 as u32)) as i32);
        }
    }
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"writeSysCmd\0".as_ptr()) as *const u8), ret);
    } else {
        logError((0 as i32), ((b"%s %s: FINISHED!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"writeSysCmd\0".as_ptr()) as *const u8));
    }
    kfree(((cmd) as *const core::ffi::c_void));
    return ret;
}

// source line 482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn defaultSysInfo(mut info: *mut fts_ts_info, mut i2cError: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    logError((0 as i32), ((b"%s Setting default System Info...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    if ((i2cError) == ((1 as i32))) {
        ((*(info)).systemInfo).u16_fwVer = (((65535 as i32)) as u16);
        ((*(info)).systemInfo).u16_cfgProjectId = (((65535 as i32)) as u16);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut ((*(info)).systemInfo).u8_releaseInfo)) as *mut u8)).wrapping_offset((i) as isize)) = (((255 as i32)) as u8);
            }
        }
        ((*(info)).systemInfo).u16_cxVer = (((65535 as i32)) as u16);
    } else {
        ((*(info)).systemInfo).u16_fwVer = (0 as u16);
        ((*(info)).systemInfo).u16_cfgProjectId = (0 as u16);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
                (*((((&raw mut ((*(info)).systemInfo).u8_releaseInfo)) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
            }
        }
        ((*(info)).systemInfo).u16_cxVer = (0 as u16);
    }
    ((*(info)).systemInfo).u8_scrRxLen = (0 as u8);
    ((*(info)).systemInfo).u8_scrTxLen = (0 as u8);
    logError((0 as i32), ((b"%s default System Info DONE!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    return (0 as i32);
}

// source line 516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn readSysInfo(mut info: *mut fts_ts_info, mut request: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut sett: u8 = 0 as u8;
    let mut data: [u8; 216] = core::mem::zeroed::<[u8; 216]>();
    let mut temp: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    '__lbl_FAIL: {
        index = (0 as i32);
        sett = (((1 as i32)) as u8);
        data = { let mut __init: [u8; 216] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        temp = { let mut __init: [u8; 256] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        if ((request) == ((1 as i32))) {
            logError((0 as i32), ((b"%s %s: Requesting System Info...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSysInfo\0".as_ptr()) as *const u8));
            ret = writeSysCmd(info, (((6 as i32)) as u8), (((&raw mut (sett))) as *mut u8), (1 as i32));
            if ((ret) < ((0 as i32))) {
                logError((1 as i32), ((b"%s %s: error while writing the sys cmd ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSysInfo\0".as_ptr()) as *const u8), ret);
                break '__lbl_FAIL;
            }
        }
        logError((0 as i32), ((b"%s %s: Reading System Info...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSysInfo\0".as_ptr()) as *const u8));
        ret = fts_writeReadU8UX(info, (((167 as i32)) as u8), (((2 as i32)) as u32), (0 as u64), (((&raw mut (data))) as *mut u8), (216 as i32), (1 as i32));
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: error while reading the system data ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSysInfo\0".as_ptr()) as *const u8), ret);
            break '__lbl_FAIL;
        }
        logError((0 as i32), ((b"%s %s: Parsing System Info...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSysInfo\0".as_ptr()) as *const u8));
        if (((((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((165 as i32))) {
            logError((1 as i32), ((b"%s %s: The Header Signature is wrong!  sign: %02X != %02X ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSysInfo\0".as_ptr()) as *const u8), (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (165 as i32), (((2147485696 as u32)) as i32));
            ret = (((2147485696 as u32)) as i32);
            break '__lbl_FAIL;
        }
        if (((((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) != ((1 as i32))) {
            logError((1 as i32), ((b"%s %s: The Data ID is wrong!  ids: %02X != %02X ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSysInfo\0".as_ptr()) as *const u8), (((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (1 as i32), (((2147485440 as u32)) as i32));
            ret = (((2147485440 as u32)) as i32);
            break '__lbl_FAIL;
        }
        { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_apiVer_rev)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        ((*(info)).systemInfo).u8_apiVer_minor = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
        ((*(info)).systemInfo).u8_apiVer_major = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_chip0Ver)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_chip0Id)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_chip1Ver)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_chip1Id)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_fwVer)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        logError((1 as i32), ((b"%s FW VER = %04X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((((*(info)).systemInfo).u16_fwVer) as i32));
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_svnRev)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        logError((1 as i32), ((b"%s SVN REV = %04X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((((*(info)).systemInfo).u16_svnRev) as i32));
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_cfgVer)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        logError((1 as i32), ((b"%s CONFIG VER = %04X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((((*(info)).systemInfo).u16_cfgVer) as i32));
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_cfgProjectId)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        logError((1 as i32), ((b"%s CONFIG PROJECT ID = %04X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((((*(info)).systemInfo).u16_cfgProjectId) as i32));
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_cxVer)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        logError((1 as i32), ((b"%s CX VER = %04X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((((*(info)).systemInfo).u16_cxVer) as i32));
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_cxProjectId)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        logError((1 as i32), ((b"%s CX PROJECT ID = %04X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((((*(info)).systemInfo).u16_cxProjectId) as i32));
        ((*(info)).systemInfo).u8_cfgAfeVer = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
        ((*(info)).systemInfo).u8_cxAfeVer = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
        ((*(info)).systemInfo).u8_panelCfgAfeVer = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
        logError((1 as i32), ((b"%s AFE VER: CFG = %02X - CX = %02X - PANEL = %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((((*(info)).systemInfo).u8_cfgAfeVer) as i32), ((((*(info)).systemInfo).u8_cxAfeVer) as i32), ((((*(info)).systemInfo).u8_panelCfgAfeVer) as i32));
        ((*(info)).systemInfo).u8_protocol = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
        logError((1 as i32), ((b"%s Protocol = %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((((*(info)).systemInfo).u8_protocol) as i32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut ((*(info)).systemInfo).u8_dieInfo)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
            }
        }
        logError((1 as i32), ((b"%s %s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), printHex(((b"Die Info =  \0".as_ptr()) as *mut u8), (((&raw mut ((*(info)).systemInfo).u8_dieInfo)) as *mut u8), (16 as i32), (((&raw mut (temp))) as *mut u8)));
        memset((((((&raw mut (temp))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((256 as i32)) as u64));
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
                (*((((&raw mut ((*(info)).systemInfo).u8_releaseInfo)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
            }
        }
        logError((1 as i32), ((b"%s %s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), printHex(((b"Release Info =  \0".as_ptr()) as *mut u8), (((&raw mut ((*(info)).systemInfo).u8_releaseInfo)) as *mut u8), (8 as i32), (((&raw mut (temp))) as *mut u8)));
        memset((((((&raw mut (temp))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((256 as i32)) as u64));
        u8ToU32((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u32_fwCrc)) as *mut u32));
        { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
        u8ToU32((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u32_cfgCrc)) as *mut u32));
        { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
        { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
        ((*(info)).systemInfo).u8_mpFlag = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
        logError((1 as i32), ((b"%s MP FLAG = %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((((*(info)).systemInfo).u8_mpFlag) as i32));
        { let __old = index; let __nv = __old.wrapping_add((7 as i32)); index = __nv; __nv };
        ((*(info)).systemInfo).u8_ssDetScanSet = (*((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize));
        logError((1 as i32), ((b"%s SS Detect Scan Select = %d \n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((((*(info)).systemInfo).u8_ssDetScanSet) as i32));
        { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_scrResX)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_scrResY)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        logError((1 as i32), ((b"%s Screen Resolution = %d x %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((((*(info)).systemInfo).u16_scrResX) as i32), ((((*(info)).systemInfo).u16_scrResY) as i32));
        ((*(info)).systemInfo).u8_scrTxLen = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
        logError((1 as i32), ((b"%s TX Len = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((((*(info)).systemInfo).u8_scrTxLen) as i32));
        ((*(info)).systemInfo).u8_scrRxLen = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
        logError((1 as i32), ((b"%s RX Len = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((((*(info)).systemInfo).u8_scrRxLen) as i32));
        ((*(info)).systemInfo).u8_keyLen = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
        logError((1 as i32), ((b"%s Key Len = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((((*(info)).systemInfo).u8_keyLen) as i32));
        ((*(info)).systemInfo).u8_forceLen = (*((((&raw mut (data))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
        logError((1 as i32), ((b"%s Force Len = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((((*(info)).systemInfo).u8_forceLen) as i32));
        { let __old = index; let __nv = __old.wrapping_add((8 as i32)); index = __nv; __nv };
        u8ToU32((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u32_productionTimestamp)) as *mut u32));
        logError((1 as i32), ((b"%s Production Timestamp = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((*(info)).systemInfo).u32_productionTimestamp);
        { let __old = index; let __nv = __old.wrapping_add((32 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_dbgInfoAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        { let __old = index; let __nv = __old.wrapping_add((6 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_msTchRawAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_msTchFilterAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_msTchStrenAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_msTchBaselineAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssTchTxRawAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssTchTxFilterAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssTchTxStrenAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssTchTxBaselineAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssTchRxRawAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssTchRxFilterAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssTchRxStrenAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssTchRxBaselineAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_keyRawAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_keyFilterAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_keyStrenAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_keyBaselineAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_frcRawAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_frcFilterAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_frcStrenAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_frcBaselineAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssHvrTxRawAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssHvrTxFilterAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssHvrTxStrenAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssHvrTxBaselineAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssHvrRxRawAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssHvrRxFilterAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssHvrRxStrenAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssHvrRxBaselineAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssPrxTxRawAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssPrxTxFilterAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssPrxTxStrenAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssPrxTxBaselineAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssPrxRxRawAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssPrxRxFilterAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssPrxRxStrenAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssPrxRxBaselineAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssDetRawAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssDetFilterAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssDetStrenAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        u8ToU16((((((((&raw mut (data))) as *mut u8)).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut ((*(info)).systemInfo).u16_ssDetBaselineAddr)) as *mut u16));
        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
        logError((1 as i32), ((b"%s Parsed %d bytes!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), index);
        if ((index) != ((216 as i32))) {
            logError((1 as i32), ((b"%s %s: index = %d different from %d ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readSysInfo\0".as_ptr()) as *const u8), index, (216 as i32), (((2147483654 as u32)) as i32));
            return (((2147483654 as u32)) as i32);
        }
        logError((1 as i32), ((b"%s System Info Read DONE!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        return (0 as i32);
    } // label: FAIL
    defaultSysInfo(info, isI2cError(ret));
    return ret;
    0 as i32
}

// source line 797
#[unsafe(no_mangle)]
pub unsafe extern "C" fn readConfig(mut info: *mut fts_ts_info, mut offset: u16, mut outBuf: *mut u8, mut len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut final_address: u64 = ((offset) as u64);
    logError((0 as i32), ((b"%s %s: Starting to read config memory at %08llX ...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readConfig\0".as_ptr()) as *const u8), final_address);
    ret = fts_writeReadU8UX(info, (((169 as i32)) as u8), (((2 as i32)) as u32), final_address, outBuf, len, (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: Impossible to read Config Memory... ERROR %08X!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readConfig\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    logError((0 as i32), ((b"%s %s: Read config memory FINISHED!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readConfig\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 825
#[unsafe(no_mangle)]
pub unsafe extern "C" fn writeConfig(mut info: *mut fts_ts_info, mut offset: u16, mut data: *mut u8, mut len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut final_address: u64 = ((offset) as u64);
    logError((0 as i32), ((b"%s %s: Starting to write config memory at %08llX ...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"writeConfig\0".as_ptr()) as *const u8), final_address);
    ret = fts_writeU8UX(info, (((168 as i32)) as u8), (((2 as i32)) as u32), final_address, data, len);
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: Impossible to write Config Memory... ERROR %08X!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"writeConfig\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    logError((0 as i32), ((b"%s %s: Write config memory FINISHED!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"writeConfig\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 849
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_disableInterrupt(mut info: *mut fts_ts_info) -> i32 {
    if ((getClient(info)) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut client_info))) {
        mutex_lock((((&raw mut (*(info)).fts_int)) as *mut mutex));
        logError((0 as i32), ((b"%s Number of disable = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(info)).disable_irq_count);
        if (((*(info)).disable_irq_count) == ((0 as i32))) {
            logError((0 as i32), ((b"%s Executing Disable...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            disable_irq((((*(getClient(info))).irq) as u32));
            { let __lp = ((&raw mut (*(info)).disable_irq_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        mutex_unlock((((&raw mut (*(info)).fts_int)) as *mut mutex));
        logError((0 as i32), ((b"%s Interrupt Disabled!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        return (0 as i32);
    } else {
        logError((1 as i32), ((b"%s %s: Impossible get client irq... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_disableInterrupt\0".as_ptr()) as *const u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    0 as i32
}

// source line 877
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_disableInterruptNoSync(mut info: *mut fts_ts_info) -> i32 {
    if ((getClient(info)) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut client_info))) {
        mutex_lock((((&raw mut (*(info)).fts_int)) as *mut mutex));
        logError((0 as i32), ((b"%s Number of disable = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(info)).disable_irq_count);
        if (((*(info)).disable_irq_count) == ((0 as i32))) {
            logError((0 as i32), ((b"%s Executing Disable...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            disable_irq_nosync((((*(getClient(info))).irq) as u32));
            { let __lp = ((&raw mut (*(info)).disable_irq_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        mutex_unlock((((&raw mut (*(info)).fts_int)) as *mut mutex));
        logError((0 as i32), ((b"%s Interrupt No Sync Disabled!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        return (0 as i32);
    } else {
        logError((1 as i32), ((b"%s %s: Impossible get client irq... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_disableInterruptNoSync\0".as_ptr()) as *const u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    0 as i32
}

// source line 906
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_resetDisableIrqCount(mut info: *mut fts_ts_info) -> i32 {
    (*(info)).disable_irq_count = (0 as i32);
    return (0 as i32);
}

// source line 916
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_enableInterrupt(mut info: *mut fts_ts_info) -> i32 {
    if ((getClient(info)) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut client_info))) {
        mutex_lock((((&raw mut (*(info)).fts_int)) as *mut mutex));
        logError((0 as i32), ((b"%s Number of re-enable = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(info)).disable_irq_count);
        '__kf_loop_1: while (((*(info)).disable_irq_count) > ((0 as i32))) {
            logError((0 as i32), ((b"%s Executing Enable...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            enable_irq((((*(getClient(info))).irq) as u32));
            { let __lp = ((&raw mut (*(info)).disable_irq_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
        mutex_unlock((((&raw mut (*(info)).fts_int)) as *mut mutex));
        logError((0 as i32), ((b"%s Interrupt Enabled!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        return (0 as i32);
    } else {
        logError((1 as i32), ((b"%s %s: Impossible get client irq... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_enableInterrupt\0".as_ptr()) as *const u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    0 as i32
}

// source line 945
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_crc_check(mut info: *mut fts_ts_info) -> i32 {
    let mut val: u8 = 0 as u8;
    let mut crc_status: u8 = 0 as u8;
    let mut res: i32 = 0 as i32;
    let mut error_to_search: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((32 as i32)) as u8);
__init[1] = (((33 as i32)) as u8);
__init[2] = (((161 as i32)) as u8);
__init[3] = (((160 as i32)) as u8);
__init[4] = (((166 as i32)) as u8);
__init[5] = (((165 as i32)) as u8);
__init };
    res = fts_writeReadU8UX(info, (((251 as i32)) as u8), (((4 as i32)) as u32), (((536871032 as i32)) as u64), (((&raw mut (val))) as *mut u8), (1 as i32), (1 as i32));
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s Cannot read crc status ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_crc_check\0".as_ptr()) as *const u8), res);
        return res;
    }
    crc_status = ((((((val) as i32)) & ((3 as i32)))) as u8);
    if ((((crc_status) as i32)) != ((0 as i32))) {
        logError((1 as i32), ((b"%s %s CRC ERROR = %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_crc_check\0".as_ptr()) as *const u8), ((crc_status) as i32));
        return (1 as i32);
    }
    logError((1 as i32), ((b"%s %s: Verifying if Config CRC Error...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_crc_check\0".as_ptr()) as *const u8));
    res = fts_system_reset(info);
    if ((res) >= ((0 as i32))) {
        res = pollForErrorType((((&raw mut (error_to_search))) as *mut u8), (2 as i32));
        if ((res) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: No Config CRC Error Found!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_crc_check\0".as_ptr()) as *const u8));
            logError((1 as i32), ((b"%s %s: Verifying if Cx CRC Error...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_crc_check\0".as_ptr()) as *const u8));
            res = pollForErrorType((((((((&raw mut (error_to_search))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8), (4 as i32));
            if ((res) < ((0 as i32))) {
                logError((1 as i32), ((b"%s %s: No Cx CRC Error Found!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_crc_check\0".as_ptr()) as *const u8));
                return (0 as i32);
            } else {
                logError((1 as i32), ((b"%s %s: Cx CRC Error found! CRC ERROR = %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_crc_check\0".as_ptr()) as *const u8), res);
                return (3 as i32);
            }
        } else {
            logError((1 as i32), ((b"%s %s: Config CRC Error found! CRC ERROR = %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_crc_check\0".as_ptr()) as *const u8), res);
            return (2 as i32);
        }
    } else {
        logError((1 as i32), ((b"%s %s: Error while executing system reset! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_crc_check\0".as_ptr()) as *const u8), res);
        return res;
    }
    return (0 as i32);
}

// source line 1018
#[unsafe(no_mangle)]
pub unsafe extern "C" fn requestSyncFrame(mut info: *mut fts_ts_info, mut r#type: u8) -> i32 {
    let mut request: [u8; 3] = { let mut __init: [u8; 3] = core::mem::zeroed();
__init[0] = (((164 as i32)) as u8);
__init[1] = (((6 as i32)) as u8);
__init[2] = r#type;
__init };
    let mut readData: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = 0 as i32;
    let mut retry: i32 = (0 as i32);
    let mut retry2: i32 = (0 as i32);
    let mut time_to_count: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut new_count: i32 = 0 as i32;
    logError((0 as i32), ((b"%s %s: Starting to get a sync frame...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"requestSyncFrame\0".as_ptr()) as *const u8));
    '__kf_loop_1: while ((retry2) < ((2 as i32))) {
        logError((0 as i32), ((b"%s %s: Reading count...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"requestSyncFrame\0".as_ptr()) as *const u8));
        ret = fts_writeReadU8UX(info, (((167 as i32)) as u8), (((2 as i32)) as u32), (0 as u64), (((&raw mut (readData))) as *mut u8), (4 as i32), (1 as i32));
        if ((ret) < ((0 as i32))) {
            logError((0 as i32), ((b"%s %s: Error while reading count! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"requestSyncFrame\0".as_ptr()) as *const u8), ((ret) | ((((2147614720 as u32)) as i32))));
            { let __old = ret; let __nv = (__old | ((((2147614720 as u32)) as i32))); ret = __nv; __nv };
            { let __old = retry2; let __nv = (__old).wrapping_add(1); retry2 = __nv; __old };
            continue '__kf_loop_1;
        }
        if (((((*((((&raw mut (readData))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((165 as i32))) {
            logError((1 as i32), ((b"%s %s: Invalid Signature while reading count! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"requestSyncFrame\0".as_ptr()) as *const u8), ((ret) | ((((2147614720 as u32)) as i32))));
        }
        count = (((((((*((((&raw mut (readData))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (readData))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)));
        new_count = count;
        logError((0 as i32), ((b"%s %s: Base count = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"requestSyncFrame\0".as_ptr()) as *const u8), count);
        logError((0 as i32), ((b"%s %s: Requesting frame %02X  attempt = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"requestSyncFrame\0".as_ptr()) as *const u8), ((r#type) as i32), ((retry2).wrapping_add((1 as i32))));
        ret = fts_write(info, (((&raw mut (request))) as *mut u8), (((3 as u64)) as i32));
        if ((ret) >= ((0 as i32))) {
            logError((0 as i32), ((b"%s %s: Polling for new count...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"requestSyncFrame\0".as_ptr()) as *const u8));
            time_to_count = (8 as i32);
            '__kf_loop_2: while ((((count) == (new_count))) && (((retry) < (time_to_count)))) {
                ret = fts_writeReadU8UX(info, (((167 as i32)) as u8), (((2 as i32)) as u32), (0 as u64), (((&raw mut (readData))) as *mut u8), (4 as i32), (1 as i32));
                if ((((((ret) >= ((0 as i32)))) && ((((((*((((&raw mut (readData))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((165 as i32)))))) && ((((((*((((&raw mut (readData))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == (((r#type) as i32))))) {
                    new_count = (((((((*((((&raw mut (readData))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (readData))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)));
                } else {
                    logError((0 as i32), ((b"%s %s: invalid Signature or can not read count... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"requestSyncFrame\0".as_ptr()) as *const u8), ret);
                }
                { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
                msleep((((50 as i32)) as u32));
            }
            if ((count) == (new_count)) {
                logError((1 as i32), ((b"%s %s: New count not received! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"requestSyncFrame\0".as_ptr()) as *const u8), ((-2147352569i128) as i32));
                ret = ((-2147352569i128) as i32);
            } else {
                logError((0 as i32), ((b"%s %s: New count found! count = %d! Frame ready!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"requestSyncFrame\0".as_ptr()) as *const u8), new_count);
                return (0 as i32);
            }
        }
        { let __old = retry2; let __nv = (__old).wrapping_add(1); retry2 = __nv; __old };
    }
    logError((1 as i32), ((b"%s %s: Request Data failed! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"requestSyncFrame\0".as_ptr()) as *const u8), ret);
    return ret;
}

// source line 1108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn saveMpFlag(mut info: *mut fts_ts_info, mut mpflag: u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    logError((1 as i32), ((b"%s %s: Saving MP Flag = %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"saveMpFlag\0".as_ptr()) as *const u8), ((mpflag) as i32));
    ret = writeSysCmd(info, (((12 as i32)) as u8), (((&raw mut (mpflag))) as *mut u8), (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: Error while writing MP flag on ram... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"saveMpFlag\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    mpflag = (((4 as i32)) as u8);
    ret = writeSysCmd(info, (((5 as i32)) as u8), (((&raw mut (mpflag))) as *mut u8), (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: Error while saving MP flag on flash... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"saveMpFlag\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    ret = readSysInfo(info, (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: Error while refreshing SysInfo... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"saveMpFlag\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    logError((1 as i32), ((b"%s %s: Saving MP Flag OK!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"saveMpFlag\0".as_ptr()) as *const u8));
    return (0 as i32);
}

