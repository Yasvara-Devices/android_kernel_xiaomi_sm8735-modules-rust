// ===========================================================================
// LAYER 1: Module Core Logic — focaltech_upgrade_ft3518
// Source: qcom/opensource/touch-drivers/focaltech_touch/focaltech_flash/focaltech_upgrade_ft3518.c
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
    pub static mut upgrade_func_ft5452: upgrade_func = unsafe { { let mut __init: upgrade_func = core::mem::zeroed();
__init.ctype[0] = (((129 as i32)) as u64);
__init.fwveroff = (((270 as i32)) as u32);
__init.fwcfgoff = (((130992 as i32)) as u32);
__init.appoff = (0 as u32);
__init.pramboot_supported = ((0 as i32)) != 0;
__init.hid_supported = ((1 as i32)) != 0;
__init.upgrade = Some(fts_ft5452_upgrade);
__init } };
    #[unsafe(no_mangle)]
    pub static mut upgrade_func_ft5652: upgrade_func = unsafe { { let mut __init: upgrade_func = core::mem::zeroed();
__init.ctype[0] = (((136 as i32)) as u64);
__init.fwveroff = (((270 as i32)) as u32);
__init.fwcfgoff = (((8064 as i32)) as u32);
__init.appoff = (0 as u32);
__init.upgspec_version = (256 as i32);
__init.pramboot_supported = ((0 as i32)) != 0;
__init.hid_supported = ((1 as i32)) != 0;
__init.upgrade = Some(fts_ft5652_upgrade);
__init } };
}
pub use __globals::upgrade_func_ft5452;
pub use __globals::upgrade_func_ft5652;

// source line 43
unsafe extern "C" fn fts_ft5452_upgrade(mut buf: *mut u8, mut len: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut start_addr: u32 = 0 as u32;
    let mut cmd: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut ecc_in_host: i32 = 0 as i32;
    let mut ecc_in_tp: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut wbuf: [u8; 7] = core::mem::zeroed::<[u8; 7]>();
    let mut reg_val: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    '__lbl_fw_reset: {
        ret = (0 as i32);
        start_addr = (0 as u32);
        cmd = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        ecc_in_host = (0 as i32);
        ecc_in_tp = (0 as i32);
        i = (0 as i32);
        wbuf = { let mut __init: [u8; 7] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        reg_val = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (buf)) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:fw buf is null\n\0".as_ptr()) as *const u8), ((b"fts_ft5452_upgrade\0".as_ptr()) as *const u8)) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((((len) < ((((288 as i32)) as u32)))) || (((len) > ((((61440 as i32)) as u32))))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:fw buffer len(%x) fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5452_upgrade\0".as_ptr()) as *const u8), len) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        ret = fts_fwupg_enter_into_boot();
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:enter into pramboot/bootloader fail,ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_ft5452_upgrade\0".as_ptr()) as *const u8), ret) };
            }
            break '__lbl_fw_reset;
        }
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((9 as i32)) as u8);
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((11 as i32)) as u8);
        ret = fts_write((((&raw mut (cmd))) as *mut u8), (((2 as i32)) as u32));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:upgrade mode(09) cmd write fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5452_upgrade\0".as_ptr()) as *const u8)) };
            }
            break '__lbl_fw_reset;
        }
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((176 as i32)) as u8);
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((len) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((len) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((((len) & ((((255 as i32)) as u32)))) as u8);
        ret = fts_write((((&raw mut (cmd))) as *mut u8), (((4 as i32)) as u32));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:data len cmd write fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5452_upgrade\0".as_ptr()) as *const u8)) };
            }
            break '__lbl_fw_reset;
        }
        ret = fts_fwupg_erase((((1350 as i32)) as u32));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:erase cmd write fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5452_upgrade\0".as_ptr()) as *const u8)) };
            }
            break '__lbl_fw_reset;
        }
        start_addr = (upgrade_func_ft5452).appoff;
        ecc_in_host = fts_flash_write_buf(start_addr, buf, len, (((1 as i32)) as u32));
        if ((ecc_in_host) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:lcd initial code write fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5452_upgrade\0".as_ptr()) as *const u8)) };
            }
            break '__lbl_fw_reset;
        }
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:**********read out checksum**********\n\0".as_ptr()) as *const u8), ((b"fts_ft5452_upgrade\0".as_ptr()) as *const u8)) };
        }
        (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((100 as i32)) as u8);
        ret = fts_write((((&raw mut (wbuf))) as *mut u8), (((1 as i32)) as u32));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:ecc init cmd write fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5452_upgrade\0".as_ptr()) as *const u8)) };
            }
            return ret;
        }
        (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((101 as i32)) as u8);
        (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((start_addr) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((start_addr) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((((start_addr) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = ((((((len) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = ((((((len) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = ((((len) & ((((255 as i32)) as u32)))) as u8);
        ret = fts_write((((&raw mut (wbuf))) as *mut u8), (((7 as i32)) as u32));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:ecc calc cmd write fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5452_upgrade\0".as_ptr()) as *const u8)) };
            }
            return ret;
        }
        msleep({ let __a: u32 = len; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((106 as i32)) as u8);
                (*((((&raw mut (reg_val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = { let __lp = ((((((&raw mut (reg_val))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as *mut u8; let __v: u8 = (0 as u8); *__lp = __v; __v };
                fts_read((((&raw mut (wbuf))) as *mut u8), (((1 as i32)) as u32), (((&raw mut (reg_val))) as *mut u8), (((2 as i32)) as u32));
                if (((((240 as i32)) == ((((*((((&raw mut (reg_val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)))) && ((((85 as i32)) == ((((*((((&raw mut (reg_val))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32))))) {
                    break '__kf_loop_1;
                }
                msleep((((50 as i32)) as u32));
            }
        }
        (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((102 as i32)) as u8);
        ret = fts_read((((&raw mut (wbuf))) as *mut u8), (((1 as i32)) as u32), (((&raw mut (reg_val))) as *mut u8), (((1 as i32)) as u32));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:ecc read cmd write fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5452_upgrade\0".as_ptr()) as *const u8)) };
            }
            return ret;
        }
        ecc_in_tp = (((*((((&raw mut (reg_val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32);
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:ecc in tp:%x, host:%x\n\0".as_ptr()) as *const u8), ((b"fts_ft5452_upgrade\0".as_ptr()) as *const u8), ecc_in_tp, ecc_in_host) };
        }
        if ((ecc_in_tp) != (ecc_in_host)) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:ecc check fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5452_upgrade\0".as_ptr()) as *const u8)) };
            }
            break '__lbl_fw_reset;
        }
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:upgrade success, reset to normal boot\n\0".as_ptr()) as *const u8), ((b"fts_ft5452_upgrade\0".as_ptr()) as *const u8)) };
        }
        ret = fts_fwupg_reset_in_boot();
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:reset to normal boot fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5452_upgrade\0".as_ptr()) as *const u8)) };
            }
        }
        msleep((((200 as i32)) as u32));
        return (0 as i32);
    } // label: fw_reset
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:upgrade fail, reset to normal boot\n\0".as_ptr()) as *const u8), ((b"fts_ft5452_upgrade\0".as_ptr()) as *const u8)) };
    }
    ret = fts_fwupg_reset_in_boot();
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:reset to normal boot fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5452_upgrade\0".as_ptr()) as *const u8)) };
        }
    }
    return ((5 as i32)).wrapping_neg();
    0 as i32
}

// source line 199
unsafe extern "C" fn fts_ft5652_upgrade(mut buf: *mut u8, mut len: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut start_addr: u32 = 0 as u32;
    let mut cmd: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut delay: u32 = 0 as u32;
    let mut ecc_in_host: i32 = 0 as i32;
    let mut ecc_in_tp: i32 = 0 as i32;
    '__lbl_fw_reset: {
        ret = (0 as i32);
        start_addr = (0 as u32);
        cmd = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        delay = (0 as u32);
        ecc_in_host = (0 as i32);
        ecc_in_tp = (0 as i32);
        if ((((buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))) || (((len) < ((((288 as i32)) as u32))))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:buffer/len(%x) is invalid\n\0".as_ptr()) as *const u8), ((b"fts_ft5652_upgrade\0".as_ptr()) as *const u8), len) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        ret = fts_fwupg_enter_into_boot();
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:enter into pramboot/bootloader fail,ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_ft5652_upgrade\0".as_ptr()) as *const u8), ret) };
            }
            break '__lbl_fw_reset;
        }
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((122 as i32)) as u8);
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((len) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((len) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((((len) & ((((255 as i32)) as u32)))) as u8);
        ret = fts_write((((&raw mut (cmd))) as *mut u8), (((4 as i32)) as u32));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:data len cmd write fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5652_upgrade\0".as_ptr()) as *const u8)) };
            }
            break '__lbl_fw_reset;
        }
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((9 as i32)) as u8);
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((11 as i32)) as u8);
        ret = fts_write((((&raw mut (cmd))) as *mut u8), (((2 as i32)) as u32));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:upgrade mode(09) cmd write fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5652_upgrade\0".as_ptr()) as *const u8)) };
            }
            break '__lbl_fw_reset;
        }
        delay = (((((80 as i32)) as u32)).wrapping_mul({ let __a: u32 = len; let __b: u32 = (((2048 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
        ret = fts_fwupg_erase(delay);
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:erase cmd write fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5652_upgrade\0".as_ptr()) as *const u8)) };
            }
            break '__lbl_fw_reset;
        }
        start_addr = (upgrade_func_ft5652).appoff;
        ecc_in_host = fts_flash_write_buf(start_addr, buf, len, (((1 as i32)) as u32));
        if ((ecc_in_host) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:flash write fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5652_upgrade\0".as_ptr()) as *const u8)) };
            }
            break '__lbl_fw_reset;
        }
        ecc_in_tp = fts_fwupg_ecc_cal(start_addr, len);
        if ((ecc_in_tp) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:ecc read fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5652_upgrade\0".as_ptr()) as *const u8)) };
            }
            break '__lbl_fw_reset;
        }
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:ecc in tp:%x, host:%x\n\0".as_ptr()) as *const u8), ((b"fts_ft5652_upgrade\0".as_ptr()) as *const u8), ecc_in_tp, ecc_in_host) };
        }
        if ((ecc_in_tp) != (ecc_in_host)) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:ecc check fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5652_upgrade\0".as_ptr()) as *const u8)) };
            }
            break '__lbl_fw_reset;
        }
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:upgrade success, reset to normal boot\n\0".as_ptr()) as *const u8), ((b"fts_ft5652_upgrade\0".as_ptr()) as *const u8)) };
        }
        ret = fts_fwupg_reset_in_boot();
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:reset to normal boot fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5652_upgrade\0".as_ptr()) as *const u8)) };
        }
        msleep((((200 as i32)) as u32));
        return (0 as i32);
    } // label: fw_reset
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:upgrade fail, reset to normal boot\n\0".as_ptr()) as *const u8), ((b"fts_ft5652_upgrade\0".as_ptr()) as *const u8)) };
    }
    ret = fts_fwupg_reset_in_boot();
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[FTS_TS/E]%s:reset to normal boot fail\n\0".as_ptr()) as *const u8), ((b"fts_ft5652_upgrade\0".as_ptr()) as *const u8)) };
    }
    return ((5 as i32)).wrapping_neg();
    0 as i32
}

