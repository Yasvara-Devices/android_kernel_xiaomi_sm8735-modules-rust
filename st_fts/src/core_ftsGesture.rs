// ===========================================================================
// LAYER 1: Module Core Logic — ftsGesture
// Source: qcom/opensource/touch-drivers/st/fts_lib/ftsGesture.c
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
    pub static mut gesture_mask: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut gesture_coordinates_x: [u16; 100] = unsafe { { let mut __init: [u16; 100] = core::mem::zeroed();
__init[0] = (0 as u16);
__init } };
    #[unsafe(no_mangle)]
    pub static mut gesture_coordinates_y: [u16; 100] = unsafe { { let mut __init: [u16; 100] = core::mem::zeroed();
__init[0] = (0 as u16);
__init } };
    #[unsafe(no_mangle)]
    pub static mut gesture_coords_reported: i32 = (((2147483654 as u32)) as i32);
    pub static mut refreshGestureMask: u8 = 0 as u8;
    #[unsafe(no_mangle)]
    pub static mut gestureMask_mutex: mutex = unsafe { core::mem::zeroed() };
}
use __globals::gesture_mask;
pub use __globals::gesture_coordinates_x;
pub use __globals::gesture_coordinates_y;
pub use __globals::gesture_coords_reported;
use __globals::refreshGestureMask;
pub use __globals::gestureMask_mutex;

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn updateGestureMask(mut mask: *mut u8, mut size: i32, mut en: i32) -> i32 {
    let mut temp: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    if ((mask) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        if ((size) <= ((4 as i32))) {
            if ((en) == ((1 as i32))) {
                mutex_lock((((&raw mut (gestureMask_mutex))) as *mut mutex));
                logError((0 as i32), ((b"%s updateGestureMask: setting gesture mask to enable...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if ((mask) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (size))) { break '__kf_loop_1; }
                            (*((((&raw mut (gesture_mask))) as *mut u8)).wrapping_offset((i) as isize)) = (((((((*((((&raw mut (gesture_mask))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) | ((((*(mask).wrapping_offset((i) as isize))) as i32)))) as u8);
                        }
                    }
                }
                refreshGestureMask = (((1 as i32)) as u8);
                logError((0 as i32), ((b"%s updateGestureMask: gesture mask to enable SET!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                mutex_unlock((((&raw mut (gestureMask_mutex))) as *mut mutex));
                return (0 as i32);
            } else {
                if ((en) == ((0 as i32))) {
                    mutex_lock((((&raw mut (gestureMask_mutex))) as *mut mutex));
                    logError((0 as i32), ((b"%s updateGestureMask: setting gesture mask to disable...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (size))) { break '__kf_loop_2; }
                            temp = (((((((*((((&raw mut (gesture_mask))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) ^ ((((*(mask).wrapping_offset((i) as isize))) as i32)))) as u8);
                            (*((((&raw mut (gesture_mask))) as *mut u8)).wrapping_offset((i) as isize)) = ((((((temp) as i32)) & ((((*((((&raw mut (gesture_mask))) as *mut u8)).wrapping_offset((i) as isize))) as i32)))) as u8);
                        }
                    }
                    logError((0 as i32), ((b"%s updateGestureMask: gesture mask to disable SET!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    refreshGestureMask = (((1 as i32)) as u8);
                    mutex_unlock((((&raw mut (gestureMask_mutex))) as *mut mutex));
                    return (0 as i32);
                } else {
                    logError((1 as i32), ((b"%s updateGestureMask: Enable parameter Invalid! %d != %d or %d ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), en, (0 as i32), (1 as i32), (((2147483654 as u32)) as i32));
                    return (((2147483654 as u32)) as i32);
                }
            }
        } else {
            logError((1 as i32), ((b"%s updateGestureMask: Size not valid! %d > %d ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), size, (4 as i32), (((2147483654 as u32)) as i32));
            return (((2147483654 as u32)) as i32);
        }
    } else {
        logError((1 as i32), ((b"%s updateGestureMask: Mask NULL! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    0 as i32
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn enableGesture(mut info: *mut fts_ts_info, mut mask: *mut u8, mut size: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                logError((0 as i32), ((b"%s Trying to enable gesture...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (!(((size) <= ((4 as i32))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                mutex_lock((((&raw mut (gestureMask_mutex))) as *mut mutex));
                if ((mask) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (size))) { break '__kf_loop_1; }
                            (*((((&raw mut (gesture_mask))) as *mut u8)).wrapping_offset((i) as isize)) = (((((((*((((&raw mut (gesture_mask))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) | ((((*(mask).wrapping_offset((i) as isize))) as i32)))) as u8);
                        }
                    }
                }
                res = setFeatures(info, (((3 as i32)) as u8), (((&raw mut (gesture_mask))) as *mut u8), (4 as i32));
                if ((res) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s enableGesture: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                logError((0 as i32), ((b"%s enableGesture DONE!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                res = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: END
            1 => {
                mutex_unlock((((&raw mut (gestureMask_mutex))) as *mut mutex));
                return res;
                __kforge_lbl = 3; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_0
            2 => {
                {
                    logError((1 as i32), ((b"%s enableGesture: Size not valid! %d > %d ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), size, (4 as i32), (((2147483654 as u32)) as i32));
                    return (((2147483654 as u32)) as i32);
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            3 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn disableGesture(mut info: *mut fts_ts_info, mut mask: *mut u8, mut size: i32) -> i32 {
    let mut temp: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut pointer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                logError((0 as i32), ((b"%s Trying to disable gesture...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                if (!(((size) <= ((4 as i32))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                mutex_lock((((&raw mut (gestureMask_mutex))) as *mut mutex));
                if ((mask) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (size))) { break '__kf_loop_1; }
                            temp = (((((((*((((&raw mut (gesture_mask))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) ^ ((((*(mask).wrapping_offset((i) as isize))) as i32)))) as u8);
                            (*((((&raw mut (gesture_mask))) as *mut u8)).wrapping_offset((i) as isize)) = ((((((temp) as i32)) & ((((*((((&raw mut (gesture_mask))) as *mut u8)).wrapping_offset((i) as isize))) as i32)))) as u8);
                        }
                    }
                    pointer = (((&raw mut (gesture_mask))) as *mut u8);
                } else {
                    i = (0 as i32);
                    pointer = (((((&raw mut (i))) as *mut i32)) as *mut u8);
                }
                res = setFeatures(info, (((3 as i32)) as u8), pointer, (4 as i32));
                if ((res) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s disableGesture: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                logError((0 as i32), ((b"%s disableGesture DONE!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                res = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: END
            1 => {
                mutex_unlock((((&raw mut (gestureMask_mutex))) as *mut mutex));
                return res;
                __kforge_lbl = 3; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_0
            2 => {
                {
                    logError((1 as i32), ((b"%s disableGesture: Size not valid! %d > %d ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), size, (4 as i32), (((2147483654 as u32)) as i32));
                    return (((2147483654 as u32)) as i32);
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            3 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn enterGestureMode(mut info: *mut fts_ts_info, mut reload: i32) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_END: {
        res = fts_disableInterrupt(info);
        if ((res) < ((0 as i32))) {
            logError((1 as i32), ((b"%s enterGestureMode: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((res) | ((((2147484160 as u32)) as i32))));
            return ((res) | ((((2147484160 as u32)) as i32)));
        }
        if ((((reload) == ((1 as i32)))) || (((((refreshGestureMask) as i32)) == ((1 as i32))))) {
            res = enableGesture(info, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as i32));
            if ((res) < ((0 as i32))) {
                logError((1 as i32), ((b"%s enterGestureMode: enableGesture ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
                break '__lbl_END;
            }
            refreshGestureMask = (0 as u8);
        }
        res = setScanMode(info, (((1 as i32)) as u8), (0 as u8));
        if ((res) < ((0 as i32))) {
            logError((1 as i32), ((b"%s enterGestureMode: enter gesture mode ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
            break '__lbl_END;
        }
        res = (0 as i32);
    } // label: END
    ret = fts_enableInterrupt(info);
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s enterGestureMode: fts_enableInterrupt ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((res) | ((((2147484416 as u32)) as i32))));
        { let __old = res; let __nv = (__old | (((ret) | ((((2147484416 as u32)) as i32))))); res = __nv; __nv };
    }
    return res;
    0 as i32
}

// source line 300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn isAnyGestureActive() -> i32 {
    let mut res: i32 = (0 as i32);
    '__kf_loop_1: while ((((res) < ((3 as i32)))) && ((((((*((((&raw mut (gesture_mask))) as *mut u8)).wrapping_offset((res) as isize))) as i32)) == ((0 as i32))))) {
        { let __old = res; let __nv = (__old).wrapping_add(1); res = __nv; __old };
    }
    if (((((*((((&raw mut (gesture_mask))) as *mut u8)).wrapping_offset((res) as isize))) as i32)) != ((0 as i32))) {
        logError((0 as i32), ((b"%s %s: Active Gestures Found! gesture_mask[%d] = %02X !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"isAnyGestureActive\0".as_ptr()) as *const u8), res, (((*((((&raw mut (gesture_mask))) as *mut u8)).wrapping_offset((res) as isize))) as i32));
        return (1 as i32);
    } else {
        logError((0 as i32), ((b"%s %s: All Gestures Disabled!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"isAnyGestureActive\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    0 as i32
}

// source line 329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn readGestureCoords(mut info: *mut fts_ts_info, mut event: *mut u8) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut address: u64 = (0 as u64);
    let mut res: i32 = 0 as i32;
    let mut val: [u8; 400] = core::mem::zeroed::<[u8; 400]>();
    if (((((((*(event).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((83 as i32)))) && ((((((*(event).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((2 as i32))))) {
        address = (((((((((*(event).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*(event).wrapping_offset(((3 as i32)) as isize))) as i32)))) as u64);
        gesture_coords_reported = (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32);
        if ((gesture_coords_reported) > ((100 as i32))) {
            logError((1 as i32), ((b"%s %s:  FW reported more than %d points for the gestures! Decreasing to %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readGestureCoords\0".as_ptr()) as *const u8), gesture_coords_reported, (100 as i32));
            gesture_coords_reported = (100 as i32);
        }
        logError((1 as i32), ((b"%s %s: Offset: %08llX , coords pairs = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readGestureCoords\0".as_ptr()) as *const u8), address, gesture_coords_reported);
        res = fts_writeReadU8UX(info, (((167 as i32)) as u8), (((2 as i32)) as u32), address, (((&raw mut (val))) as *mut u8), ((((gesture_coords_reported).wrapping_mul((2 as i32)))).wrapping_mul((2 as i32))), (1 as i32));
        if ((res) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: Cannot read the coordinates! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readGestureCoords\0".as_ptr()) as *const u8), res);
            gesture_coords_reported = (((2147483654 as u32)) as i32);
            return res;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (gesture_coords_reported))) { break '__kf_loop_1; }
                (*((((&raw mut (gesture_coordinates_x))) as *mut u16)).wrapping_offset((i) as isize)) = (((((((((((((*((((&raw mut (val))) as *mut u8)).wrapping_offset((((((i).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize))) as u16)) as i32)) & ((15 as i32)))) << (((8 as i32)) as u32))) | ((((((((*((((&raw mut (val))) as *mut u8)).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize))) as u16)) as i32)) & ((255 as i32)))))) as u16);
                (*((((&raw mut (gesture_coordinates_y))) as *mut u16)).wrapping_offset((i) as isize)) = (((((((((((((*((((&raw mut (val))) as *mut u8)).wrapping_offset((((((((gesture_coords_reported).wrapping_mul((2 as i32)))).wrapping_add(((i).wrapping_mul((2 as i32)))))).wrapping_add((1 as i32)))) as isize))) as u16)) as i32)) & ((15 as i32)))) << (((8 as i32)) as u32))) | ((((((((*((((&raw mut (val))) as *mut u8)).wrapping_offset((((((gesture_coords_reported).wrapping_mul((2 as i32)))).wrapping_add(((i).wrapping_mul((2 as i32)))))) as isize))) as u16)) as i32)) & ((255 as i32)))))) as u16);
            }
        }
        logError((1 as i32), ((b"%s %s: Reading Gesture Coordinates DONE!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readGestureCoords\0".as_ptr()) as *const u8));
        return (0 as i32);
    } else {
        logError((1 as i32), ((b"%s %s: The event passsed as argument is invalid! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"readGestureCoords\0".as_ptr()) as *const u8), (((2147483654 as u32)) as i32));
        return (((2147483654 as u32)) as i32);
    }
    0 as i32
}

// source line 404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getGestureCoords(mut x: *mut *mut u16, mut y: *mut *mut u16) -> i32 {
    (*(x)) = (((&raw mut (gesture_coordinates_x))) as *mut u16);
    (*(y)) = (((&raw mut (gesture_coordinates_y))) as *mut u16);
    logError((1 as i32), ((b"%s %s: Number of gesture coordinates pairs returned = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"getGestureCoords\0".as_ptr()) as *const u8), gesture_coords_reported);
    return gesture_coords_reported;
}

