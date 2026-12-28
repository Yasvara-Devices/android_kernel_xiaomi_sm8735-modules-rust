// ===========================================================================
// LAYER 1: Module Core Logic — ftsFlash
// Source: qcom/opensource/touch-drivers/st/fts_lib/ftsFlash.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getFWdata(mut info: *mut fts_ts_info, mut pathToFile: *const u8, mut data: *mut *mut u8, mut size: *mut i32) -> i32 {
    let mut fw: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut res: i32 = 0 as i32;
    let mut from: i32 = (0 as i32);
    let mut path: *mut u8 = ((pathToFile) as *mut u8);
    logError((1 as i32), ((b"%s getFWdata starting ...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    if ((strncmp(pathToFile, ((b"NULL\0".as_ptr()) as *const u8), (((4 as i32)) as u64))) == ((0 as i32))) {
        from = (1 as i32);
        path = ((b"st_fts.ftb\0".as_ptr()) as *mut u8);
    }
    match ((from) as i128) {
        _ => '__kf_sw_1: {
            logError((1 as i32), ((b"%s Read FW from BIN file %s !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), path);
            dev = getDev(info);
            if ((dev) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device))) {
                res = request_firmware_direct((((&raw mut (fw))) as *mut *const firmware), ((path) as *const u8), dev);
                if ((res) == ((0 as i32))) {
                    (*(size)) = (((*(fw)).size) as i32);
                    (*(data)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((*(size))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((*(size))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                    if (((*(data))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                        logError((1 as i32), ((b"%s getFWdata: Impossible to allocate memory! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483649 as u32)) as i32));
                        release_firmware(fw);
                        return (((2147483649 as u32)) as i32);
                    }
                    memcpy((((*(data))) as *mut core::ffi::c_void), (((((*(fw)).data) as *mut u8)) as *const core::ffi::c_void), (((*(size))) as u64));
                    release_firmware(fw);
                } else {
                    logError((1 as i32), ((b"%s getFWdata: No File found! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483656 as u32)) as i32));
                    return (((2147483656 as u32)) as i32);
                }
            } else {
                logError((1 as i32), ((b"%s getFWdata: No device found! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483654 as u32)) as i32));
                return (((2147483654 as u32)) as i32);
            }
        },
    }
    logError((1 as i32), ((b"%s getFWdata Finished!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    return (0 as i32);
}

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn readFwFile(mut info: *mut fts_ts_info, mut path: *const u8, mut fw: *mut Firmware, mut keep_cx: i32) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut orig_size: i32 = 0 as i32;
    let mut orig_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    res = getFWdata(info, path, (((&raw mut (orig_data))) as *mut *mut u8), (((&raw mut (orig_size))) as *mut i32));
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s readFwFile: impossible retrieve FW... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147942400 as u32)) as i32));
        return ((res) | ((((2147942400 as u32)) as i32)));
    }
    res = parseBinFile(info, orig_data, orig_size, fw, keep_cx);
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s readFwFile: impossible parse ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147942400 as u32)) as i32));
        return ((res) | ((((2147942400 as u32)) as i32)));
    }
    return (0 as i32);
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flashProcedure(mut info: *mut fts_ts_info, mut path: *const u8, mut force: i32, mut keep_cx: i32) -> i32 {
    let mut fw: Firmware = core::mem::zeroed::<Firmware>();
    let mut res: i32 = 0 as i32;
    (fw).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    logError((0 as i32), ((b"%s Reading Fw file...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    res = readFwFile(info, path, (((&raw mut (fw))) as *mut Firmware), keep_cx);
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s flashProcedure: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((res) | ((((2181038080 as u32)) as i32))));
        kfree((((fw).data) as *const core::ffi::c_void));
        return ((res) | ((((2181038080 as u32)) as i32)));
    }
    logError((0 as i32), ((b"%s Fw file read COMPLETED!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    logError((0 as i32), ((b"%s Starting flashing procedure...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    res = flash_burn(info, fw, force, keep_cx);
    if ((((res) < ((0 as i32)))) && (((res) != (((-2146959348i128) as i32))))) {
        logError((1 as i32), ((b"%s flashProcedure: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2181038080 as u32)) as i32));
        kfree((((fw).data) as *const core::ffi::c_void));
        return ((res) | ((((2181038080 as u32)) as i32)));
    }
    logError((0 as i32), ((b"%s flashing procedure Finished!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    kfree((((fw).data) as *const core::ffi::c_void));
    return res;
}

// source line 234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wait_for_flash_ready(mut info: *mut fts_ts_info, mut r#type: u8) -> i32 {
    let mut cmd_reg: u8 = remap_reg((((251 as i32)) as u8), (*(getClient(info))).bus_type);
    let mut cmd: [u8; 5] = { let mut __init: [u8; 5] = core::mem::zeroed();
__init[0] = cmd_reg;
__init[1] = (((32 as i32)) as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = r#type;
__init };
    let mut readData: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut i: i32 = 0 as i32;
    let mut res: i32 = ((1 as i32)).wrapping_neg();
    logError((0 as i32), ((b"%s Waiting for flash ready ...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < ((200 as i32)))) && (((res) != ((0 as i32)))))) { break '__kf_loop_1; }
            res = fts_writeRead(info, (((&raw mut (cmd))) as *mut u8), (((5 as u64)) as i32), (((&raw mut (readData))) as *mut u8), (2 as i32));
            if ((res) < ((0 as i32))) {
                logError((1 as i32), ((b"%s wait_for_flash_ready: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483651 as u32)) as i32));
            } else {
                if (((((*(getClient(info))).bus_type) as i32)) == ((24 as i32))) {
                    res = (((((*((((&raw mut (readData))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((128 as i32)));
                } else {
                    if (((((*(getClient(info))).bus_type) as i32)) == ((28 as i32))) {
                        res = (((((*((((&raw mut (readData))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((128 as i32)));
                    }
                }
                logError((0 as i32), ((b"%s flash status = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
            }
            msleep((((50 as i32)) as u32));
        }
    }
    if ((((i) == ((200 as i32)))) && (((res) != ((0 as i32))))) {
        logError((1 as i32), ((b"%s Wait for flash TIMEOUT! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483655 as u32)) as i32));
        return (((2147483655 as u32)) as i32);
    }
    logError((0 as i32), ((b"%s Flash READY!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    return (0 as i32);
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hold_m3(mut info: *mut fts_ts_info) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cmd: [u8; 1] = { let mut __init: [u8; 1] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u8);
__init };
    logError((0 as i32), ((b"%s Command m3 hold...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    ret = fts_writeU8UX(info, (((250 as i32)) as u8), (((4 as i32)) as u32), (((536870948 as i32)) as u64), (((&raw mut (cmd))) as *mut u8), (1 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"hold_m3\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    logError((0 as i32), ((b"%s Hold M3 DONE!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    if (((((*(getClient(info))).bus_type) as i32)) == ((28 as i32))) {
        logError((0 as i32), ((b"%s Setting SPI4 mode...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((16 as i32)) as u8);
        ret = fts_writeU8UX(info, (((250 as i32)) as u8), (((4 as i32)) as u32), (((536870962 as i32)) as u64), (((&raw mut (cmd))) as *mut u8), (1 as i32));
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: can not set gpio dir ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"hold_m3\0".as_ptr()) as *const u8), ret);
            return ret;
        }
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u8);
        ret = fts_writeU8UX(info, (((250 as i32)) as u8), (((4 as i32)) as u32), (((536870964 as i32)) as u64), (((&raw mut (cmd))) as *mut u8), (1 as i32));
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: can not set gpio pull-up ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"hold_m3\0".as_ptr()) as *const u8), ret);
            return ret;
        }
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((7 as i32)) as u8);
        ret = fts_writeU8UX(info, (((250 as i32)) as u8), (((4 as i32)) as u32), (((536870974 as i32)) as u64), (((&raw mut (cmd))) as *mut u8), (1 as i32));
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: can not set gpio config ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"hold_m3\0".as_ptr()) as *const u8), ret);
            return ret;
        }
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((48 as i32)) as u8);
        ret = fts_writeU8UX(info, (((250 as i32)) as u8), (((4 as i32)) as u32), (((536870973 as i32)) as u64), (((&raw mut (cmd))) as *mut u8), (1 as i32));
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: can not set gpio config ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"hold_m3\0".as_ptr()) as *const u8), ret);
            return ret;
        }
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u8);
        ret = fts_writeU8UX(info, (((250 as i32)) as u8), (((4 as i32)) as u32), (((536870957 as i32)) as u64), (((&raw mut (cmd))) as *mut u8), (1 as i32));
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: can not set spi4 mode ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"hold_m3\0".as_ptr()) as *const u8), ret);
            return ret;
        }
        usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
    }
    return (0 as i32);
}

// source line 375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn parseBinFile(mut info: *mut fts_ts_info, mut fw_data: *mut u8, mut fw_size: i32, mut fwData: *mut Firmware, mut keep_cx: i32) -> i32 {
    let mut dimension: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut temp: u32 = 0 as u32;
    let mut res: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_END: {
        index = (0 as i32);
        if ((((fw_size) < ((68 as i32)))) || (((fw_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))))) {
            logError((1 as i32), ((b"%s parseBinFile: Read only %d instead of %d... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), fw_size, (68 as i32), (((2147483657 as u32)) as i32));
            res = (((2147483657 as u32)) as i32);
            break '__lbl_END;
        } else {
            u8ToU32(((((fw_data).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut (temp))) as *mut u32));
            if ((temp) != ((2857740885 as u32))) {
                logError((1 as i32), ((b"%s parseBinFile: Wrong Signature %08X ... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), temp, (((2147483657 as u32)) as i32));
                res = (((2147483657 as u32)) as i32);
                break '__lbl_END;
            }
            logError((0 as i32), ((b"%s parseBinFile: Fw Signature OK!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
            u8ToU32(((((fw_data).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut (temp))) as *mut u32));
            if ((temp) != ((((1 as i32)) as u32))) {
                logError((1 as i32), ((b"%s parseBinFile: Wrong ftb_version %08X ... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), temp, (((2147483657 as u32)) as i32));
                res = (((2147483657 as u32)) as i32);
                break '__lbl_END;
            }
            logError((0 as i32), ((b"%s parseBinFile: ftb_version OK!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
            if (((((((*(fw_data).wrapping_offset((index) as isize))) as i32)) != ((54 as i32)))) || ((((((*(fw_data).wrapping_offset((((index).wrapping_add((1 as i32)))) as isize))) as i32)) != ((64 as i32))))) {
                logError((1 as i32), ((b"%s parseBinFile: Wrong target %02X != %02X  %02X != %02X ... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((*(fw_data).wrapping_offset((index) as isize))) as i32), (54 as i32), (((*(fw_data).wrapping_offset((((index).wrapping_add((1 as i32)))) as isize))) as i32), (64 as i32), (((2147483657 as u32)) as i32));
                res = (((2147483657 as u32)) as i32);
                break '__lbl_END;
            }
            { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
            u8ToU32(((((fw_data).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut (temp))) as *mut u32));
            logError((1 as i32), ((b"%s parseBinFile: FILE SVN REV = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), temp);
            { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
            u8ToU32(((((fw_data).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut (temp))) as *mut u32));
            (*(fwData)).fw_ver = ((temp) as u16);
            logError((1 as i32), ((b"%s parseBinFile: FILE Fw Version = %04X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((*(fwData)).fw_ver) as i32));
            { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
            u8ToU32(((((fw_data).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut (temp))) as *mut u32));
            (*(fwData)).config_id = ((temp) as u16);
            logError((1 as i32), ((b"%s parseBinFile: FILE Config Project ID = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), temp);
            { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
            u8ToU32(((((fw_data).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut (temp))) as *mut u32));
            logError((1 as i32), ((b"%s parseBinFile: FILE Config Version = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), temp);
            { let __old = index; let __nv = __old.wrapping_add((8 as i32)); index = __nv; __nv };
            { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
            logError((1 as i32), ((b"%s parseBinFile: File External Release =  \0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
                    (*((((&raw mut (*(fwData)).externalRelease)) as *mut u8)).wrapping_offset((i) as isize)) = (*(fw_data).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
                    logError((1 as i32), ((b"%02X \0".as_ptr()) as *const u8), (((*((((&raw mut (*(fwData)).externalRelease)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                }
            }
            logError((1 as i32), ((b"\n\0".as_ptr()) as *const u8));
            u8ToU32(((((fw_data).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut (temp))) as *mut u32));
            (*(fwData)).sec0_size = temp;
            logError((1 as i32), ((b"%s parseBinFile:  sec0_size = %08X (%d bytes)\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(fwData)).sec0_size, (*(fwData)).sec0_size);
            { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
            u8ToU32(((((fw_data).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut (temp))) as *mut u32));
            (*(fwData)).sec1_size = temp;
            logError((1 as i32), ((b"%s parseBinFile:  sec1_size = %08X (%d bytes)\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(fwData)).sec1_size, (*(fwData)).sec1_size);
            { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
            u8ToU32(((((fw_data).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut (temp))) as *mut u32));
            (*(fwData)).sec2_size = temp;
            logError((1 as i32), ((b"%s parseBinFile:  sec2_size = %08X (%d bytes)\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(fwData)).sec2_size, (*(fwData)).sec2_size);
            { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
            u8ToU32(((((fw_data).wrapping_offset((index) as isize))) as *mut u8), (((&raw mut (temp))) as *mut u32));
            (*(fwData)).sec3_size = temp;
            logError((1 as i32), ((b"%s parseBinFile:  sec3_size = %08X (%d bytes)\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(fwData)).sec3_size, (*(fwData)).sec3_size);
            { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
            dimension = (((((((((*(fwData)).sec0_size).wrapping_add((*(fwData)).sec1_size))).wrapping_add((*(fwData)).sec2_size))).wrapping_add((*(fwData)).sec3_size))) as i32);
            temp = ((fw_size) as u32);
            if ((((((((dimension).wrapping_add((64 as i32)))).wrapping_add((4 as i32)))) as u32)) != (temp)) {
                logError((1 as i32), ((b"%s parseBinFile: Read only %d instead of %d... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), fw_size, ((((dimension).wrapping_add((64 as i32)))).wrapping_add((4 as i32))), (((2147483657 as u32)) as i32));
                res = (((2147483657 as u32)) as i32);
                break '__lbl_END;
            }
            (*(fwData)).data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((dimension) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((dimension) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (((*(fwData)).data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                logError((1 as i32), ((b"%s parseBinFile: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483649 as u32)) as i32));
                res = (((2147483649 as u32)) as i32);
                break '__lbl_END;
            }
            { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
            memcpy((((*(fwData)).data) as *mut core::ffi::c_void), ((((((fw_data).wrapping_offset((index) as isize))) as *mut u8)) as *const core::ffi::c_void), ((dimension) as u64));
            if (((*(fwData)).sec2_size) != ((0 as u32))) {
                u8ToU16((((((*(fwData)).data).wrapping_offset(((((((*(fwData)).sec0_size).wrapping_add((*(fwData)).sec1_size))).wrapping_add((((20 as i32)) as u32)))) as isize))) as *mut u8), (((&raw mut (*(fwData)).cx_ver)) as *mut u16));
            } else {
                logError((1 as i32), ((b"%s parseBinFile: Initialize cx_ver to default value!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                (*(fwData)).cx_ver = ((*(info)).systemInfo).u16_cxVer;
            }
            logError((1 as i32), ((b"%s parseBinFile: CX Version = %04X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((*(fwData)).cx_ver) as i32));
            (*(fwData)).data_size = dimension;
            index = (280 as i32);
            (*(fwData)).fw_code_size = (*(fw_data).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
            (*(fwData)).panel_config_size = (*(fw_data).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
            (*(fwData)).cx_area_size = (*(fw_data).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize));
            (*(fwData)).fw_config_size = (*(fw_data).wrapping_offset((index) as isize));
            logError((0 as i32), ((b"%s Code Pages: %d panel area Pages: %d cx area Pages: %d fw config Pages: %d !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((*(fwData)).fw_code_size) as i32), (((*(fwData)).panel_config_size) as i32), (((*(fwData)).cx_area_size) as i32), (((*(fwData)).fw_config_size) as i32));
            if (((((((((((*(fwData)).fw_code_size) as i32)) == ((0 as i32)))) || ((((((*(fwData)).panel_config_size) as i32)) == ((0 as i32)))))) || ((((((*(fwData)).cx_area_size) as i32)) == ((0 as i32)))))) || ((((((*(fwData)).fw_config_size) as i32)) == ((0 as i32))))) {
                logError((0 as i32), ((b"%s Using default flash Address\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                (*(fwData)).code_start_addr = (0 as u32);
                (*(fwData)).cx_start_addr = (((28672 as i32)) as u32);
                (*(fwData)).config_start_addr = (((31744 as i32)) as u32);
            } else {
                (*(fwData)).code_start_addr = (0 as u32);
                (*(fwData)).cx_start_addr = (((((0 as i32)).wrapping_add({ let __a: i32 = (((((((*(fwData)).fw_code_size) as i32)).wrapping_add((((*(fwData)).panel_config_size) as i32)))).wrapping_mul((4096 as i32))); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) as u32);
                (*(fwData)).config_start_addr = (((((0 as i32)).wrapping_add({ let __a: i32 = (((((((((*(fwData)).fw_code_size) as i32)).wrapping_add((((*(fwData)).panel_config_size) as i32)))).wrapping_add((((*(fwData)).cx_area_size) as i32)))).wrapping_mul((4096 as i32))); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) as u32);
            }
            logError((0 as i32), ((b"%s Code start addr: 0x%08X cx start addr: 0x%08X fw start addr: 0x%08X !\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(fwData)).code_start_addr, (*(fwData)).cx_start_addr, (*(fwData)).config_start_addr);
            logError((0 as i32), ((b"%s READ FW DONE %d bytes!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(fwData)).data_size);
            res = (0 as i32);
            break '__lbl_END;
        }
    } // label: END
    kfree(((fw_data) as *const core::ffi::c_void));
    return res;
    0 as i32
}

// source line 586
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flash_enable_uvlo_autopowerdown(mut info: *mut fts_ts_info) -> i32 {
    let mut cmd: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((250 as i32)) as u8);
__init[1] = (((32 as i32)) as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (((27 as i32)) as u8);
__init[5] = (((102 as i32)) as u8);
__init };
    let mut cmd1: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((250 as i32)) as u8);
__init[1] = (((32 as i32)) as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (((104 as i32)) as u8);
__init[5] = (((19 as i32)) as u8);
__init };
    logError((0 as i32), ((b"%s Command enable uvlo ...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    if ((fts_write(info, (((&raw mut (cmd))) as *mut u8), (((6 as u64)) as i32))) < ((0 as i32))) {
        logError((1 as i32), ((b"%s flash_enable_uvlo_autopowerdown: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483651 as u32)) as i32));
        return (((2147483651 as u32)) as i32);
    }
    if ((fts_write(info, (((&raw mut (cmd1))) as *mut u8), (((6 as u64)) as i32))) < ((0 as i32))) {
        logError((1 as i32), ((b"%s flash_enable_uvlo_autopowerdown: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483651 as u32)) as i32));
        return (((2147483651 as u32)) as i32);
    }
    logError((0 as i32), ((b"%s Enable uvlo and flash auto power down  DONE!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    return (0 as i32);
}

// source line 613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flash_unlock(mut info: *mut fts_ts_info) -> i32 {
    let mut cmd: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((250 as i32)) as u8);
__init[1] = (((32 as i32)) as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (((37 as i32)) as u8);
__init[5] = (((32 as i32)) as u8);
__init };
    let mut cmd1: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((250 as i32)) as u8);
__init[1] = (((32 as i32)) as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (((107 as i32)) as u8);
__init[5] = (0 as u8);
__init };
    logError((0 as i32), ((b"%s Command unlock ...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    if ((fts_write(info, (((&raw mut (cmd))) as *mut u8), (((6 as u64)) as i32))) < ((0 as i32))) {
        logError((1 as i32), ((b"%s flash_unlock: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483651 as u32)) as i32));
        return (((2147483651 as u32)) as i32);
    }
    if ((fts_write(info, (((&raw mut (cmd1))) as *mut u8), (((6 as u64)) as i32))) < ((0 as i32))) {
        logError((1 as i32), ((b"%s Command unlock: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483651 as u32)) as i32));
        return (((2147483651 as u32)) as i32);
    }
    logError((0 as i32), ((b"%s Unlock flash DONE!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    return (0 as i32);
}

// source line 641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flash_erase_unlock(mut info: *mut fts_ts_info) -> i32 {
    let mut cmd: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((250 as i32)) as u8);
__init[1] = (((32 as i32)) as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (((222 as i32)) as u8);
__init[5] = (((3 as i32)) as u8);
__init };
    logError((0 as i32), ((b"%s Try to erase unlock flash...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    logError((0 as i32), ((b"%s Command erase unlock ...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    if ((fts_write(info, (((&raw mut (cmd))) as *mut u8), (((6 as u64)) as i32))) < ((0 as i32))) {
        logError((1 as i32), ((b"%s flash_erase_unlock: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483651 as u32)) as i32));
        return (((2147483651 as u32)) as i32);
    }
    logError((0 as i32), ((b"%s Erase Unlock flash DONE!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    return (0 as i32);
}

// source line 665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flash_full_erase(mut info: *mut fts_ts_info) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut cmd1: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((250 as i32)) as u8);
__init[1] = (((32 as i32)) as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (((107 as i32)) as u8);
__init[5] = (0 as u8);
__init };
    let mut cmd: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((250 as i32)) as u8);
__init[1] = (((32 as i32)) as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (((106 as i32)) as u8);
__init[5] = (((192 as i32)) as u8);
__init };
    if ((fts_write(info, (((&raw mut (cmd1))) as *mut u8), (((6 as u64)) as i32))) < ((0 as i32))) {
        logError((1 as i32), ((b"%s flash_erase_page_by_page: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483651 as u32)) as i32));
        return (((2147483651 as u32)) as i32);
    }
    logError((0 as i32), ((b"%s Command full erase sent ...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    if ((fts_write(info, (((&raw mut (cmd))) as *mut u8), (((6 as u64)) as i32))) < ((0 as i32))) {
        logError((1 as i32), ((b"%s flash_full_erase: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483651 as u32)) as i32));
        return (((2147483651 as u32)) as i32);
    }
    status = wait_for_flash_ready(info, (((106 as i32)) as u8));
    if ((status) != ((0 as i32))) {
        logError((1 as i32), ((b"%s flash_full_erase: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147486720 as u32)) as i32));
        return ((status) | ((((2147486720 as u32)) as i32)));
    }
    logError((0 as i32), ((b"%s Full Erase flash DONE!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    return (0 as i32);
}

// source line 711
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flash_erase_page_by_page(mut info: *mut fts_ts_info, mut keep_cx: u32, mut fw: *mut Firmware) -> i32 {
    let mut status: u8 = 0 as u8;
    let mut i: u8 = (0 as u8);
    let mut flash_cx_start_page: u8 = (((28 as i32)) as u8);
    let mut flash_cx_end_page: u8 = (((30 as i32)) as u8);
    let mut flash_panel_start_page: u8 = (((26 as i32)) as u8);
    let mut flash_panel_end_page: u8 = (((27 as i32)) as u8);
    let mut cmd: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((250 as i32)) as u8);
__init[1] = (((32 as i32)) as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (((106 as i32)) as u8);
__init[5] = (((128 as i32)) as u8);
__init };
    let mut cmd2: [u8; 11] = { let mut __init: [u8; 11] = core::mem::zeroed();
__init[0] = (((250 as i32)) as u8);
__init[1] = (((32 as i32)) as u8);
__init[2] = (0 as u8);
__init[3] = (((1 as i32)) as u8);
__init[4] = (((40 as i32)) as u8);
__init[5] = (((255 as i32)) as u8);
__init[6] = (((255 as i32)) as u8);
__init[7] = (((255 as i32)) as u8);
__init[8] = (((255 as i32)) as u8);
__init[9] = (((255 as i32)) as u8);
__init[10] = (((255 as i32)) as u8);
__init };
    let mut cmd1: [u8; 9] = { let mut __init: [u8; 9] = core::mem::zeroed();
__init[0] = (((250 as i32)) as u8);
__init[1] = (((32 as i32)) as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (((107 as i32)) as u8);
__init[5] = (0 as u8);
__init[6] = (((255 as i32)) as u8);
__init[7] = (((28 as i32)) as u8);
__init[8] = (((144 as i32)) as u8);
__init };
    let mut mask: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut mask_cnt: u8 = (((6 as i32)) as u8);
    if (((((((((((*(fw)).fw_code_size) as i32)) == ((0 as i32)))) || ((((((*(fw)).panel_config_size) as i32)) == ((0 as i32)))))) || ((((((*(fw)).cx_area_size) as i32)) == ((0 as i32)))))) || ((((((*(fw)).fw_config_size) as i32)) == ((0 as i32))))) {
        logError((0 as i32), ((b"%s using default page addresses!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    } else {
        flash_panel_start_page = (*(fw)).fw_code_size;
        if (((((*(fw)).panel_config_size) as i32)) > ((1 as i32))) {
            flash_panel_end_page = ((((((flash_panel_start_page) as i32)).wrapping_add((((((*(fw)).panel_config_size) as i32)).wrapping_sub((1 as i32)))))) as u8);
        } else {
            flash_panel_end_page = flash_panel_start_page;
        }
        flash_cx_start_page = ((((((flash_panel_end_page) as i32)).wrapping_add((1 as i32)))) as u8);
        if (((((*(fw)).cx_area_size) as i32)) > ((1 as i32))) {
            flash_cx_end_page = ((((((flash_cx_start_page) as i32)).wrapping_add((((((*(fw)).cx_area_size) as i32)).wrapping_sub((1 as i32)))))) as u8);
        } else {
            flash_cx_end_page = flash_cx_start_page;
        }
    }
    logError((0 as i32), ((b"%s CX Start page: %d CX end page: %d Panel Start Page: %d Panel End page: %d!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((flash_cx_start_page) as i32), ((flash_cx_end_page) as i32), ((flash_panel_start_page) as i32), ((flash_panel_end_page) as i32));
    {
        i = flash_cx_start_page;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as i32)) <= (((flash_cx_end_page) as i32)))) && (((keep_cx) >= ((((2 as i32)) as u32)))))) { break '__kf_loop_1; }
            logError((0 as i32), ((b"%s Skipping erase CX page %d!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((i) as i32));
            fromIDtoMask(i, (((&raw mut (mask))) as *mut u8), ((mask_cnt) as i32));
        }
    }
    {
        i = flash_panel_start_page;
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as i32)) <= (((flash_panel_end_page) as i32)))) && (((keep_cx) >= ((((1 as i32)) as u32)))))) { break '__kf_loop_2; }
            logError((0 as i32), ((b"%s Skipping erase Panel Init page %d!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((i) as i32));
            fromIDtoMask(i, (((&raw mut (mask))) as *mut u8), ((mask_cnt) as i32));
        }
    }
    logError((0 as i32), ((b"%s Setting the page mask = \0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    {
        i = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((mask_cnt) as i32)))) { break '__kf_loop_3; }
            (*((((&raw mut (cmd2))) as *mut u8)).wrapping_offset(((((5 as i32)).wrapping_add(((i) as i32)))) as isize)) = (((((((*((((&raw mut (cmd2))) as *mut u8)).wrapping_offset(((((5 as i32)).wrapping_add(((i) as i32)))) as isize))) as i32)) & ((!((((*((((&raw mut (mask))) as *mut u8)).wrapping_offset((i) as isize))) as i32)))))) as u8);
            logError((0 as i32), ((b"%02X \0".as_ptr()) as *const u8), (((*((((&raw mut (cmd2))) as *mut u8)).wrapping_offset(((((5 as i32)).wrapping_add(((i) as i32)))) as isize))) as i32));
        }
    }
    logError((0 as i32), ((b"\n%s Writing page mask...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    if ((fts_write(info, (((&raw mut (cmd2))) as *mut u8), (((11 as u64)) as i32))) < ((0 as i32))) {
        logError((1 as i32), ((b"%s flash_erase_page_by_page: Page mask ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483651 as u32)) as i32));
        return (((2147483651 as u32)) as i32);
    }
    if ((fts_write(info, (((&raw mut (cmd1))) as *mut u8), (((9 as u64)) as i32))) < ((0 as i32))) {
        logError((1 as i32), ((b"%s flash_erase_page_by_page: Disable info ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483651 as u32)) as i32));
        return (((2147483651 as u32)) as i32);
    }
    logError((0 as i32), ((b"%s Command erase pages sent ...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    if ((fts_write(info, (((&raw mut (cmd))) as *mut u8), (((6 as u64)) as i32))) < ((0 as i32))) {
        logError((1 as i32), ((b"%s flash_erase_page_by_page: Erase ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483651 as u32)) as i32));
        return (((2147483651 as u32)) as i32);
    }
    status = ((wait_for_flash_ready(info, (((106 as i32)) as u8))) as u8);
    if ((((status) as i32)) != ((0 as i32))) {
        logError((1 as i32), ((b"%s flash_erase_page_by_page: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147486720 as u32)) as i32));
        return ((((status) as i32)) | ((((2147486720 as u32)) as i32)));
    }
    logError((0 as i32), ((b"%s Erase flash page by page DONE!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    return (0 as i32);
}

// source line 845
#[unsafe(no_mangle)]
pub unsafe extern "C" fn start_flash_dma(mut info: *mut fts_ts_info) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut cmd: [u8; 12] = { let mut __init: [u8; 12] = core::mem::zeroed();
__init[0] = (((250 as i32)) as u8);
__init[1] = (((32 as i32)) as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (((107 as i32)) as u8);
__init[5] = (0 as u8);
__init[6] = (((255 as i32)) as u8);
__init[7] = (((28 as i32)) as u8);
__init[8] = (((16 as i32)) as u8);
__init[9] = (0 as u8);
__init[10] = (0 as u8);
__init[11] = (((192 as i32)) as u8);
__init };
    logError((0 as i32), ((b"%s Command flash DMA ...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    if ((fts_write(info, (((&raw mut (cmd))) as *mut u8), (((12 as u64)) as i32))) < ((0 as i32))) {
        logError((1 as i32), ((b"%s start_flash_dma: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483651 as u32)) as i32));
        return (((2147483651 as u32)) as i32);
    }
    status = wait_for_flash_ready(info, (((113 as i32)) as u8));
    if ((status) != ((0 as i32))) {
        logError((1 as i32), ((b"%s start_flash_dma: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147486720 as u32)) as i32));
        return ((status) | ((((2147486720 as u32)) as i32)));
    }
    logError((0 as i32), ((b"%s flash DMA DONE!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    return (0 as i32);
}

// source line 890
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fillFlash(mut info: *mut fts_ts_info, mut address: u32, mut data: *mut u8, mut size: i32) -> i32 {
    let mut remaining: i32 = size;
    let mut index: i32 = (0 as i32);
    let mut toWrite: i32 = (0 as i32);
    let mut byteBlock: i32 = (0 as i32);
    let mut wheel: i32 = (0 as i32);
    let mut addr: u32 = (0 as u32);
    let mut res: i32 = 0 as i32;
    let mut delta: i32 = 0 as i32;
    let mut buff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buff2: [u8; 12] = { let mut __init: [u8; 12] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    buff = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((37 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((37 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((buff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        logError((1 as i32), ((b"%s fillFlash: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483649 as u32)) as i32));
        return (((2147483649 as u32)) as i32);
    }
    '__kf_loop_1: while ((remaining) > ((0 as i32))) {
        byteBlock = (0 as i32);
        addr = (((1048576 as i32)) as u32);
        '__kf_loop_2: while ((((byteBlock) < ((65536 as i32)))) && (((remaining) > ((0 as i32))))) {
            index = (0 as i32);
            if ((remaining) >= ((32 as i32))) {
                if ((((byteBlock).wrapping_add((32 as i32)))) <= ((65536 as i32))) {
                    toWrite = (32 as i32);
                    { let __old = remaining; let __nv = __old.wrapping_sub((32 as i32)); remaining = __nv; __nv };
                    { let __old = byteBlock; let __nv = __old.wrapping_add((32 as i32)); byteBlock = __nv; __nv };
                } else {
                    delta = (((65536 as i32)).wrapping_sub(byteBlock));
                    toWrite = delta;
                    { let __old = remaining; let __nv = __old.wrapping_sub(delta); remaining = __nv; __nv };
                    { let __old = byteBlock; let __nv = __old.wrapping_add(delta); byteBlock = __nv; __nv };
                }
            } else {
                if ((((byteBlock).wrapping_add(remaining))) <= ((65536 as i32))) {
                    toWrite = remaining;
                    { let __old = byteBlock; let __nv = __old.wrapping_add(remaining); byteBlock = __nv; __nv };
                    remaining = (0 as i32);
                } else {
                    delta = (((65536 as i32)).wrapping_sub(byteBlock));
                    toWrite = delta;
                    { let __old = remaining; let __nv = __old.wrapping_sub(delta); remaining = __nv; __nv };
                    { let __old = byteBlock; let __nv = __old.wrapping_add(delta); byteBlock = __nv; __nv };
                }
            }
            (*(buff).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((250 as i32)) as u8);
            (*(buff).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((((addr) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) as u8);
            (*(buff).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((((addr) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
            (*(buff).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((((addr) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
            (*(buff).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((addr) & ((((255 as i32)) as u32)))) as u8);
            memcpy(((((((buff).wrapping_offset((index) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((toWrite) as u64));
            if ((fts_write(info, buff, ((index).wrapping_add(toWrite)))) < ((0 as i32))) {
                logError((1 as i32), ((b"%s fillFlash: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483651 as u32)) as i32));
                kfree(((buff) as *const core::ffi::c_void));
                return (((2147483651 as u32)) as i32);
            }
            { let __old = addr; let __nv = __old.wrapping_add(((toWrite) as u32)); addr = __nv; __nv };
            { let __old = data; let __nv = __old.wrapping_offset((toWrite) as isize); data = __nv; __nv };
        }
        byteBlock = (({ let __a: i32 = byteBlock; let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((1 as i32)));
        index = (0 as i32);
        (*((((&raw mut (buff2))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((250 as i32)) as u8);
        (*((((&raw mut (buff2))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((32 as i32)) as u8);
        (*((((&raw mut (buff2))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u8);
        (*((((&raw mut (buff2))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u8);
        (*((((&raw mut (buff2))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (((114 as i32)) as u8);
        (*((((&raw mut (buff2))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u8);
        (*((((&raw mut (buff2))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u8);
        addr = ((address).wrapping_add((({ let __a: i32 = ((wheel).wrapping_mul((65536 as i32))); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32)));
        (*((((&raw mut (buff2))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((addr) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (buff2))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((((addr) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
        (*((((&raw mut (buff2))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((byteBlock) & ((255 as i32)))) as u8);
        (*((((&raw mut (buff2))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = ((((((byteBlock) & ((65280 as i32)))) >> (((8 as i32)) as u32))) as u8);
        (*((((&raw mut (buff2))) as *mut u8)).wrapping_offset(({ let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }) as isize)) = (0 as u8);
        logError((0 as i32), ((b"%s DMA Command = %02X , address = %02X %02X, words =  %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((*((((&raw mut (buff2))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (buff2))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as i32), (((*((((&raw mut (buff2))) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32), (((*((((&raw mut (buff2))) as *mut u8)).wrapping_offset(((10 as i32)) as isize))) as i32), (((*((((&raw mut (buff2))) as *mut u8)).wrapping_offset(((9 as i32)) as isize))) as i32));
        if ((fts_write(info, (((&raw mut (buff2))) as *mut u8), index)) < ((0 as i32))) {
            logError((1 as i32), ((b"%s   Error during filling Flash! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483651 as u32)) as i32));
            kfree(((buff) as *const core::ffi::c_void));
            return (((2147483651 as u32)) as i32);
        }
        res = start_flash_dma(info);
        if ((res) < ((0 as i32))) {
            logError((1 as i32), ((b"%s   Error during flashing DMA! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
            kfree(((buff) as *const core::ffi::c_void));
            return res;
        }
        { let __old = wheel; let __nv = (__old).wrapping_add(1); wheel = __nv; __old };
    }
    kfree(((buff) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 1033
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flash_burn(mut info: *mut fts_ts_info, mut fw: Firmware, mut force_burn: i32, mut keep_cx: i32) -> i32 {
    let mut res: i32 = 0 as i32;
    '__lbl_start: {
        if (!((force_burn) != 0)) {
            {
                res = (7 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = res; let __nv = (__old).wrapping_sub(1); res = __nv; __old }; }
                    if !(((res) >= ((0 as i32)))) { break '__kf_loop_1; }
                    if (((((*((((&raw mut (fw).externalRelease)) as *mut u8)).wrapping_offset((res) as isize))) as i32)) >= ((((*((((&raw mut ((*(info)).systemInfo).u8_releaseInfo)) as *mut u8)).wrapping_offset((res) as isize))) as i32))) {
                        break '__lbl_start;
                    }
                }
            }
            logError((1 as i32), ((b"%s flash_burn: Firmware in the chip matches(or later) the firmware to flash! NO UPDATE ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483660 as u32)) as i32));
            return ((-2146959348i128) as i32);
        } else {
            if ((((force_burn) == ((3 as i32)))) && ((((fw).sec2_size) == ((0 as u32))))) {
                {
                    res = (7 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = res; let __nv = (__old).wrapping_sub(1); res = __nv; __old }; }
                        if !(((res) >= ((0 as i32)))) { break '__kf_loop_2; }
                        if (((((*((((&raw mut (fw).externalRelease)) as *mut u8)).wrapping_offset((res) as isize))) as i32)) > ((((*((((&raw mut ((*(info)).systemInfo).u8_releaseInfo)) as *mut u8)).wrapping_offset((res) as isize))) as i32))) {
                            force_burn = (0 as i32);
                            break '__lbl_start;
                        }
                    }
                }
                logError((1 as i32), ((b"%s flash_burn: CRC in CX but fw does not contain CX data! NO UPDATE ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483660 as u32)) as i32));
                return ((-2146959348i128) as i32);
            }
        }
    } // label: start
    logError((0 as i32), ((b"%s Programming Procedure for flashing started:\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    logError((0 as i32), ((b"%s 1) SYSTEM RESET:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    res = fts_system_reset(info);
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s    system reset FAILED!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        if ((res) != (((-2147480825i128) as i32))) {
            return ((res) | ((((2148007936 as u32)) as i32)));
        }
    } else {
        logError((0 as i32), ((b"%s   system reset COMPLETED!\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    }
    msleep((((100 as i32)) as u32));
    logError((0 as i32), ((b"%s 2) HOLD M3 :\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    res = hold_m3(info);
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s    hold_m3 FAILED!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        return ((res) | ((((2148007936 as u32)) as i32)));
    } else {
        logError((0 as i32), ((b"%s    hold_m3 COMPLETED!\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    }
    logError((0 as i32), ((b"%s 3) ENABLE UVLO AND AUTO POWER DOWN MODE :\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    res = flash_enable_uvlo_autopowerdown(info);
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s    flash_enable_uvlo_autopowerdown FAILED!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        return ((res) | ((((2148007936 as u32)) as i32)));
    } else {
        logError((0 as i32), ((b"%s    flash_enable_uvlo_autopowerdown COMPLETED!\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    }
    logError((0 as i32), ((b"%s 4) FLASH UNLOCK:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    res = flash_unlock(info);
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s   flash unlock FAILED! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2148007936 as u32)) as i32));
        return ((res) | ((((2148007936 as u32)) as i32)));
    } else {
        logError((0 as i32), ((b"%s   flash unlock COMPLETED!\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    }
    logError((0 as i32), ((b"%s 5) FLASH ERASE UNLOCK:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    res = flash_erase_unlock(info);
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s   flash unlock FAILED! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2148007936 as u32)) as i32));
        return ((res) | ((((2148007936 as u32)) as i32)));
    } else {
        logError((0 as i32), ((b"%s   flash unlock COMPLETED!\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    }
    logError((0 as i32), ((b"%s 6) FLASH ERASE:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    if ((keep_cx) > ((0 as i32))) {
        if (((((fw).sec2_size) != ((0 as u32)))) && (((force_burn) == ((3 as i32))))) {
            res = flash_erase_page_by_page(info, (((1 as i32)) as u32), (((&raw mut (fw))) as *mut Firmware));
        } else {
            res = flash_erase_page_by_page(info, (((2 as i32)) as u32), (((&raw mut (fw))) as *mut Firmware));
        }
    } else {
        res = flash_erase_page_by_page(info, (((1 as i32)) as u32), (((&raw mut (fw))) as *mut Firmware));
        if (((fw).sec2_size) == ((0 as u32))) {
            logError((1 as i32), ((b"%s WARNING!!! Erasing CX memory but no CX in fw file! touch will not work right after fw update!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        }
    }
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s   flash erase FAILED! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2148007936 as u32)) as i32));
        return ((res) | ((((2148007936 as u32)) as i32)));
    } else {
        logError((0 as i32), ((b"%s   flash erase COMPLETED!\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    }
    logError((0 as i32), ((b"%s 7) LOAD PROGRAM:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    res = fillFlash(info, (fw).code_start_addr, (((((fw).data).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((fw).sec0_size) as i32));
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s   load program ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2148007936 as u32)) as i32));
        return ((res) | ((((2148007936 as u32)) as i32)));
    }
    logError((1 as i32), ((b"%s   load program DONE!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    logError((0 as i32), ((b"%s 8) LOAD CONFIG:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    res = fillFlash(info, (fw).config_start_addr, (((((fw).data).wrapping_offset(((fw).sec0_size) as isize))) as *mut u8), (((fw).sec1_size) as i32));
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s   load config ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2148007936 as u32)) as i32));
        return ((res) | ((((2148007936 as u32)) as i32)));
    }
    logError((1 as i32), ((b"%s   load config DONE!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    if (((((fw).sec2_size) != ((0 as u32)))) && (((((force_burn) == ((3 as i32)))) || (((keep_cx) <= ((0 as i32))))))) {
        logError((0 as i32), ((b"%s 8.1) LOAD CX:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        res = fillFlash(info, (fw).cx_start_addr, (((((fw).data).wrapping_offset(((((fw).sec0_size).wrapping_add((fw).sec1_size))) as isize))) as *mut u8), (((fw).sec2_size) as i32));
        if ((res) < ((0 as i32))) {
            logError((1 as i32), ((b"%s   load cx ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2148007936 as u32)) as i32));
            return ((res) | ((((2148007936 as u32)) as i32)));
        }
        logError((1 as i32), ((b"%s   load cx DONE!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    }
    logError((0 as i32), ((b"%s   Flash burn COMPLETED!\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    logError((0 as i32), ((b"%s 9) SYSTEM RESET:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    res = fts_system_reset(info);
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s    system reset FAILED! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2148007936 as u32)) as i32));
        return ((res) | ((((2148007936 as u32)) as i32)));
    }
    logError((0 as i32), ((b"%s   system reset COMPLETED!\n\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    logError((0 as i32), ((b"%s 10) FINAL CHECK:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    res = readSysInfo(info, (0 as i32));
    if ((res) < ((0 as i32))) {
        logError((1 as i32), ((b"%s flash_burn: Unable to retrieve Chip INFO! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2148007936 as u32)) as i32));
        return ((res) | ((((2148007936 as u32)) as i32)));
    }
    {
        res = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = res; let __nv = (__old).wrapping_add(1); res = __nv; __old }; }
            if !(((res) < ((8 as i32)))) { break '__kf_loop_3; }
            if (((((*((((&raw mut (fw).externalRelease)) as *mut u8)).wrapping_offset((res) as isize))) as i32)) != ((((*((((&raw mut ((*(info)).systemInfo).u8_releaseInfo)) as *mut u8)).wrapping_offset((res) as isize))) as i32))) {
                logError((1 as i32), ((b"%s  Firmware in the chip different from the one that was burn!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                return (((2148007936 as u32)) as i32);
            }
        }
    }
    logError((0 as i32), ((b"%s   Final check OK!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    return (0 as i32);
    0 as i32
}

