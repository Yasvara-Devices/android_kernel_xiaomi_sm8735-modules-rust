// ===========================================================================
// LAYER 1: Module Core Logic — nt36xxx_fw_update
// Source: qcom/opensource/touch-drivers/nt36xxx/nt36xxx_fw_update.c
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
    pub static mut fw_entry: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    pub static mut fw_need_write_size: u64 = (0 as u64);
}
pub use __globals::fw_entry;
use __globals::fw_need_write_size;

// source line 42
unsafe extern "C" fn nvt_get_fw_need_write_size(mut __loc_fw_entry: *const firmware) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut total_sectors_to_check: i32 = (0 as i32);
    total_sectors_to_check = (({ let __a: u64 = (*(__loc_fw_entry)).size; let __b: u64 = (((4096 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    {
        i = total_sectors_to_check;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) > ((0 as i32)))) { break '__kf_loop_1; }
            if ((((memcmp((((((((*(__loc_fw_entry)).data).wrapping_offset((((((i).wrapping_mul((4096 as i32)))).wrapping_sub((3 as i32)))) as isize))) as *const u8)) as *const core::ffi::c_void), ((b"NVT\0".as_ptr()) as *const core::ffi::c_void), (((3 as i32)) as u64))) == ((0 as i32)))) || (((memcmp((((((((*(__loc_fw_entry)).data).wrapping_offset((((((i).wrapping_mul((4096 as i32)))).wrapping_sub((3 as i32)))) as isize))) as *const u8)) as *const core::ffi::c_void), ((b"MOD\0".as_ptr()) as *const core::ffi::c_void), (((3 as i32)) as u64))) == ((0 as i32))))) {
                fw_need_write_size = ((((i).wrapping_mul((4096 as i32)))) as u64);
                { {
}
_printk(((b"\x013[%s] %s %d: fw_need_write_size = %zu(0x%zx)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_get_fw_need_write_size\0".as_ptr()) as *const u8), (58 as i32), fw_need_write_size, fw_need_write_size) };
                return (0 as i32);
            }
        }
    }
    { {
}
_printk(((b"\x013[%s] %s %d: end flag \"NVT\" not found!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_get_fw_need_write_size\0".as_ptr()) as *const u8), (63 as i32)) };
    return ((1 as i32)).wrapping_neg();
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn update_firmware_request(mut filename: *mut u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (filename)) {
        return ((1 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x013[%s] %s %d: filename is %s\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"update_firmware_request\0".as_ptr()) as *const u8), (82 as i32), filename) };
    ret = request_firmware((((&raw mut (fw_entry))) as *mut *const firmware), ((filename) as *const u8), (((&raw mut (*((*(ts)).client)).dev)) as *mut device));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[%s] %s %d: firmware load failed, ret=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"update_firmware_request\0".as_ptr()) as *const u8), (86 as i32), ret) };
        return ret;
    }
    if (nvt_get_fw_need_write_size(fw_entry)) != 0 {
        { {
}
_printk(((b"\x013[%s] %s %d: get fw need to write size fail!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"update_firmware_request\0".as_ptr()) as *const u8), (92 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(((*(fw_entry)).data).wrapping_offset((((fw_need_write_size).wrapping_sub((((4096 as i32)) as u64)))) as isize)))) as i32)).wrapping_add((((*(((*(fw_entry)).data).wrapping_offset((((((fw_need_write_size).wrapping_sub((((4096 as i32)) as u64)))).wrapping_add((((1 as i32)) as u64)))) as isize)))) as i32)))) != ((255 as i32))) {
        { {
}
_printk(((b"\x013[%s] %s %d: bin file FW_VER + FW_VER_BAR should be 0xFF!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"update_firmware_request\0".as_ptr()) as *const u8), (98 as i32)) };
        { {
}
_printk(((b"\x013[%s] %s %d: FW_VER=0x%02X, FW_VER_BAR=0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"update_firmware_request\0".as_ptr()) as *const u8), (99 as i32), (((*(((*(fw_entry)).data).wrapping_offset((((fw_need_write_size).wrapping_sub((((4096 as i32)) as u64)))) as isize)))) as i32), (((*(((*(fw_entry)).data).wrapping_offset((((((fw_need_write_size).wrapping_sub((((4096 as i32)) as u64)))).wrapping_add((((1 as i32)) as u64)))) as isize)))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn update_firmware_release() {
    if !(fw_entry).is_null() {
        release_firmware(fw_entry);
    }
    fw_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
}

// source line 129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Check_FW_Ver() -> i32 {
    let mut buf: [u8; 16] = { let mut __init: [u8; 16] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = (0 as i32);
    ret = nvt_set_page((((1 as i32)) as u16), (((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((120 as i32)) as u32))));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[%s] %s %d: i2c write error!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Check_FW_Ver\0".as_ptr()) as *const u8), (137 as i32), ret) };
        return ret;
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((120 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
    ret = CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((3 as i32)) as u16));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[%s] %s %d: i2c read error!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Check_FW_Ver\0".as_ptr()) as *const u8), (147 as i32), ret) };
        return ret;
    }
    { {
}
_printk(((b"\x013[%s] %s %d: IC FW Ver = 0x%02X, FW Ver Bar = 0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Check_FW_Ver\0".as_ptr()) as *const u8), (151 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) };
    { {
}
_printk(((b"\x013[%s] %s %d: Bin FW Ver = 0x%02X, FW ver Bar = 0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Check_FW_Ver\0".as_ptr()) as *const u8), (153 as i32), (((*((*(fw_entry)).data).wrapping_offset((((fw_need_write_size).wrapping_sub((((4096 as i32)) as u64)))) as isize))) as i32), (((*((*(fw_entry)).data).wrapping_offset((((((fw_need_write_size).wrapping_sub((((4096 as i32)) as u64)))).wrapping_add((((1 as i32)) as u64)))) as isize))) as i32)) };
    if (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)))) != ((255 as i32))) {
        { {
}
_printk(((b"\x013[%s] %s %d: IC FW_VER + FW_VER_BAR not equals to 0xFF!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Check_FW_Ver\0".as_ptr()) as *const u8), (157 as i32)) };
        return (0 as i32);
    }
    if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) > ((((*((*(fw_entry)).data).wrapping_offset((((fw_need_write_size).wrapping_sub((((4096 as i32)) as u64)))) as isize))) as i32))) {
        return (1 as i32);
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Resume_PD() -> i32 {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = (0 as i32);
    let mut retry: i32 = (0 as i32);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((171 as i32)) as u8);
    ret = CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[%s] %s %d: Write Enable error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Resume_PD\0".as_ptr()) as *const u8), (186 as i32), ret) };
        return ret;
    }
    retry = (0 as i32);
    '__kf_loop_1: while ((1 as i32)) != 0 {
        msleep((((1 as i32)) as u32));
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        ret = CTP_I2C_READ((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Resume Command) error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Resume_PD\0".as_ptr()) as *const u8), (198 as i32), ret) };
            return ret;
        }
        if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((170 as i32))) {
            break '__kf_loop_1;
        }
        { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
        if core::hint::unlikely(((retry) > ((20 as i32)))) {
            { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Resume Command) error!! status=0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Resume_PD\0".as_ptr()) as *const u8), (206 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
            return ((1 as i32)).wrapping_neg();
        }
    }
    msleep((((10 as i32)) as u32));
    { {
}
_printk(((b"\x013[%s] %s %d: Resume PD OK\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Resume_PD\0".as_ptr()) as *const u8), (212 as i32)) };
    return (0 as i32);
}

// source line 224
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Check_CheckSum() -> i32 {
    let mut buf: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut XDATA_Addr: u32 = (*((*(ts)).mmap)).READ_FLASH_CHECKSUM_ADDR;
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut k: i32 = (0 as i32);
    let mut WR_Filechksum: [u16; 4] = { let mut __init: [u16; 4] = core::mem::zeroed();
__init[0] = (0 as u16);
__init };
    let mut RD_Filechksum: [u16; 4] = { let mut __init: [u16; 4] = core::mem::zeroed();
__init[0] = (0 as u16);
__init };
    let mut len_in_blk: u64 = (0 as u64);
    let mut retry: i32 = (0 as i32);
    if (Resume_PD()) != 0 {
        { {
}
_printk(((b"\x013[%s] %s %d: Resume PD error!!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Check_CheckSum\0".as_ptr()) as *const u8), (237 as i32)) };
        return ((1 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if ((fw_need_write_size) > (((((i).wrapping_mul((65536 as i32)))) as u64))) {
                len_in_blk = { let mut __UNIQUE_ID_x__666: u64 = ((fw_need_write_size).wrapping_sub(((((i).wrapping_mul((65536 as i32)))) as u64)));
let mut __UNIQUE_ID_y__667: u64 = (((65536 as i32)) as u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__666) < (__UNIQUE_ID_y__667)) { __UNIQUE_ID_x__666 } else { __UNIQUE_ID_y__667 }) };
                (*((((&raw mut (WR_Filechksum))) as *mut u16)).wrapping_offset((i) as isize)) = ((((((((i) as u64)).wrapping_add(((((((len_in_blk).wrapping_sub((((1 as i32)) as u64)))) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u64)))))).wrapping_add(((((len_in_blk).wrapping_sub((((1 as i32)) as u64)))) & ((((255 as i32)) as u64)))))) as u16);
                {
                    k = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                        if !(((((k) as u64)) < (len_in_blk))) { break '__kf_loop_2; }
                        { let __lp = ((((((&raw mut (WR_Filechksum))) as *mut u16)).wrapping_offset((i) as isize))) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((((*((*(fw_entry)).data).wrapping_offset((((k).wrapping_add(((i).wrapping_mul((65536 as i32)))))) as isize))) as i32)) as u16)); *__lp = __nv; __nv };
                    }
                }
                (*((((&raw mut (WR_Filechksum))) as *mut u16)).wrapping_offset((i) as isize)) = (((((((65535 as i32)).wrapping_sub((((*((((&raw mut (WR_Filechksum))) as *mut u16)).wrapping_offset((i) as isize))) as i32)))).wrapping_add((1 as i32)))) as u16);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((7 as i32)) as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((i) as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = ((((((((len_in_blk).wrapping_sub((((1 as i32)) as u64)))) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u64)))) as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = ((((((len_in_blk).wrapping_sub((((1 as i32)) as u64)))) & ((((255 as i32)) as u64)))) as u8);
                ret = CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((7 as i32)) as u16));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Fast Read Command error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Check_CheckSum\0".as_ptr()) as *const u8), (261 as i32), ret) };
                    return ret;
                }
                retry = (0 as i32);
                '__kf_loop_3: while ((1 as i32)) != 0 {
                    msleep((((80 as i32)) as u32));
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                    ret = CTP_I2C_READ((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Fast Read Command) error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Check_CheckSum\0".as_ptr()) as *const u8), (272 as i32), ret) };
                        return ret;
                    }
                    if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((170 as i32))) {
                        break '__kf_loop_3;
                    }
                    { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
                    if core::hint::unlikely(((retry) > ((5 as i32)))) {
                        { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Fast Read Command) failed, buf[1]=0x%02X, retry=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Check_CheckSum\0".as_ptr()) as *const u8), (280 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), retry) };
                        return ((1 as i32)).wrapping_neg();
                    }
                }
                ret = nvt_set_page((((1 as i32)) as u16), XDATA_Addr);
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Read Checksum (write addr high byte & middle byte) error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Check_CheckSum\0".as_ptr()) as *const u8), (287 as i32), ret) };
                    return ret;
                }
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((XDATA_Addr) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
                ret = CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((3 as i32)) as u16));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Read Checksum error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Check_CheckSum\0".as_ptr()) as *const u8), (296 as i32), ret) };
                    return ret;
                }
                (*((((&raw mut (RD_Filechksum))) as *mut u16)).wrapping_offset((i) as isize)) = (((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u16);
                if (((((*((((&raw mut (WR_Filechksum))) as *mut u16)).wrapping_offset((i) as isize))) as i32)) != ((((*((((&raw mut (RD_Filechksum))) as *mut u16)).wrapping_offset((i) as isize))) as i32))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: RD_Filechksum[%d]=0x%04X, WR_Filechksum[%d]=0x%04X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Check_CheckSum\0".as_ptr()) as *const u8), (302 as i32), i, (((*((((&raw mut (RD_Filechksum))) as *mut u16)).wrapping_offset((i) as isize))) as i32), i, (((*((((&raw mut (WR_Filechksum))) as *mut u16)).wrapping_offset((i) as isize))) as i32)) };
                    { {
}
_printk(((b"\x013[%s] %s %d: firmware checksum not match!!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Check_CheckSum\0".as_ptr()) as *const u8), (303 as i32)) };
                    return (0 as i32);
                }
            }
        }
    }
    { {
}
_printk(((b"\x013[%s] %s %d: firmware checksum match\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Check_CheckSum\0".as_ptr()) as *const u8), (309 as i32)) };
    return (1 as i32);
}

// source line 321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Init_BootLoader() -> i32 {
    let mut buf: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = (0 as i32);
    let mut retry: i32 = (0 as i32);
    nvt_sw_reset_idle();
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((1 as i32)) as u8);
    ret = CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((3 as i32)) as u16));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[%s] %s %d: Inittial Flash Block error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Init_BootLoader\0".as_ptr()) as *const u8), (336 as i32), ret) };
        return ret;
    }
    retry = (0 as i32);
    '__kf_loop_1: while ((1 as i32)) != 0 {
        msleep((((1 as i32)) as u32));
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        ret = CTP_I2C_READ((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Inittial Flash Block) error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Init_BootLoader\0".as_ptr()) as *const u8), (348 as i32), ret) };
            return ret;
        }
        if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((170 as i32))) {
            break '__kf_loop_1;
        }
        { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
        if core::hint::unlikely(((retry) > ((20 as i32)))) {
            { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Inittial Flash Block) error!! status=0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Init_BootLoader\0".as_ptr()) as *const u8), (356 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
            return ((1 as i32)).wrapping_neg();
        }
    }
    { {
}
_printk(((b"\x013[%s] %s %d: Init OK \n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Init_BootLoader\0".as_ptr()) as *const u8), (361 as i32)) };
    msleep((((20 as i32)) as u32));
    return (0 as i32);
}

// source line 374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Erase_Flash() -> i32 {
    let mut buf: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = (0 as i32);
    let mut count: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut Flash_Address: i32 = (0 as i32);
    let mut retry: i32 = (0 as i32);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((6 as i32)) as u8);
    ret = CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[%s] %s %d: Write Enable (for Write Status Register) error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (388 as i32), ret) };
        return ret;
    }
    retry = (0 as i32);
    '__kf_loop_1: while ((1 as i32)) != 0 {
        msleep((((1 as i32)) as u32));
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        ret = CTP_I2C_READ((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Write Enable for Write Status Register) error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (399 as i32), ret) };
            return ret;
        }
        if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((170 as i32))) {
            break '__kf_loop_1;
        }
        { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
        if core::hint::unlikely(((retry) > ((20 as i32)))) {
            { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Write Enable for Write Status Register) error!! status=0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (407 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
            return ((1 as i32)).wrapping_neg();
        }
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
    ret = CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((3 as i32)) as u16));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[%s] %s %d: Write Status Register error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (418 as i32), ret) };
        return ret;
    }
    retry = (0 as i32);
    '__kf_loop_2: while ((1 as i32)) != 0 {
        msleep((((1 as i32)) as u32));
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        ret = CTP_I2C_READ((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Write Status Register) error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (429 as i32), ret) };
            return ret;
        }
        if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((170 as i32))) {
            break '__kf_loop_2;
        }
        { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
        if core::hint::unlikely(((retry) > ((20 as i32)))) {
            { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Write Status Register) error!! status=0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (437 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
            return ((1 as i32)).wrapping_neg();
        }
    }
    retry = (0 as i32);
    '__kf_loop_3: while ((1 as i32)) != 0 {
        msleep((((5 as i32)) as u32));
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((5 as i32)) as u8);
        ret = CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[%s] %s %d: Read Status (for Write Status Register) error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (450 as i32), ret) };
            return ret;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
        ret = CTP_I2C_READ((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((3 as i32)) as u16));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Read Status for Write Status Register) error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (460 as i32), ret) };
            return ret;
        }
        if (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((170 as i32)))) && ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))))) {
            break '__kf_loop_3;
        }
        { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
        if core::hint::unlikely(((retry) > ((100 as i32)))) {
            { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Read Status for Write Status Register) failed, buf[1]=0x%02X, buf[2]=0x%02X, retry=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (468 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), retry) };
            return ((1 as i32)).wrapping_neg();
        }
    }
    if ({ let __a: u64 = fw_need_write_size; let __b: u64 = (((4096 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
        count = (((({ let __a: u64 = fw_need_write_size; let __b: u64 = (((4096 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((1 as i32)) as u64)))) as i32);
    } else {
        count = (({ let __a: u64 = fw_need_write_size; let __b: u64 = (((4096 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_4; }
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((6 as i32)) as u8);
            ret = CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[%s] %s %d: Write Enable error!!(%d,%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (484 as i32), ret, i) };
                return ret;
            }
            retry = (0 as i32);
            '__kf_loop_5: while ((1 as i32)) != 0 {
                msleep((((1 as i32)) as u32));
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                ret = CTP_I2C_READ((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Write Enable) error!!(%d,%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (495 as i32), ret, i) };
                    return ret;
                }
                if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((170 as i32))) {
                    break '__kf_loop_5;
                }
                { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
                if core::hint::unlikely(((retry) > ((20 as i32)))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Write Enable) error!! status=0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (503 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
                    return ((1 as i32)).wrapping_neg();
                }
            }
            Flash_Address = ((i).wrapping_mul((4096 as i32)));
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((32 as i32)) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((Flash_Address) >> (((16 as i32)) as u32))) & ((255 as i32)))) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((((((Flash_Address) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = ((((Flash_Address) & ((255 as i32)))) as u8);
            ret = CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((5 as i32)) as u16));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[%s] %s %d: Sector Erase error!!(%d,%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (518 as i32), ret, i) };
                return ret;
            }
            retry = (0 as i32);
            '__kf_loop_6: while ((1 as i32)) != 0 {
                msleep((((1 as i32)) as u32));
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                ret = CTP_I2C_READ((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Sector Erase) error!!(%d,%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (529 as i32), ret, i) };
                    return ret;
                }
                if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((170 as i32))) {
                    break '__kf_loop_6;
                }
                { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
                if core::hint::unlikely(((retry) > ((20 as i32)))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Sector Erase) failed, buf[1]=0x%02X, retry=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (537 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), retry) };
                    return ((1 as i32)).wrapping_neg();
                }
            }
            retry = (0 as i32);
            '__kf_loop_7: while ((1 as i32)) != 0 {
                msleep((((5 as i32)) as u32));
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((5 as i32)) as u8);
                ret = CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Read Status error!!(%d,%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (550 as i32), ret, i) };
                    return ret;
                }
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
                ret = CTP_I2C_READ((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((3 as i32)) as u16));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Read Status) error!!(%d,%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (560 as i32), ret, i) };
                    return ret;
                }
                if (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((170 as i32)))) && ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))))) {
                    break '__kf_loop_7;
                }
                { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
                if core::hint::unlikely(((retry) > ((100 as i32)))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Read Status) failed, buf[1]=0x%02X, buf[2]=0x%02X, retry=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (568 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), retry) };
                    return ((1 as i32)).wrapping_neg();
                }
            }
        }
    }
    { {
}
_printk(((b"\x013[%s] %s %d: Erase OK \n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Erase_Flash\0".as_ptr()) as *const u8), (574 as i32)) };
    return (0 as i32);
}

// source line 585
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Write_Flash() -> i32 {
    let mut buf: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut XDATA_Addr: u32 = (*((*(ts)).mmap)).RW_FLASH_DATA_ADDR;
    let mut Flash_Address: u32 = (0 as u32);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut k: i32 = (0 as i32);
    let mut tmpvalue: u8 = (0 as u8);
    let mut count: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut retry: i32 = (0 as i32);
    let mut percent: i32 = (0 as i32);
    let mut previous_percent: i32 = ((1 as i32)).wrapping_neg();
    ret = nvt_set_page((((1 as i32)) as u16), XDATA_Addr);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[%s] %s %d: change I2C buffer index error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Write_Flash\0".as_ptr()) as *const u8), (601 as i32), ret) };
        return ret;
    }
    if ({ let __a: u64 = fw_need_write_size; let __b: u64 = (((256 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
        count = (((({ let __a: u64 = fw_need_write_size; let __b: u64 = (((256 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((1 as i32)) as u64)))) as i32);
    } else {
        count = (({ let __a: u64 = fw_need_write_size; let __b: u64 = (((256 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            Flash_Address = ((((i).wrapping_mul((256 as i32)))) as u32);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((6 as i32)) as u8);
            ret = CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[%s] %s %d: Write Enable error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Write_Flash\0".as_ptr()) as *const u8), (618 as i32), ret) };
                return ret;
            }
            retry = (0 as i32);
            '__kf_loop_2: while ((1 as i32)) != 0 {
                udelay((((100 as i32)) as u64));
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                ret = CTP_I2C_READ((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Write Enable) error!!(%d,%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Write_Flash\0".as_ptr()) as *const u8), (629 as i32), ret, i) };
                    return ret;
                }
                if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((170 as i32))) {
                    break '__kf_loop_2;
                }
                { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
                if core::hint::unlikely(((retry) > ((20 as i32)))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Write Enable) error!! status=0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Write_Flash\0".as_ptr()) as *const u8), (637 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
                    return ((1 as i32)).wrapping_neg();
                }
            }
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = __old.wrapping_add((32 as i32)); j = __nv; __nv }; }
                    if !(((((j) as u64)) < ({ let mut __UNIQUE_ID_x__669: u64 = ((fw_need_write_size).wrapping_sub(((((i).wrapping_mul((256 as i32)))) as u64)));
let mut __UNIQUE_ID_y__670: u64 = (((256 as i32)) as u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__669) < (__UNIQUE_ID_y__670)) { __UNIQUE_ID_x__669 } else { __UNIQUE_ID_y__670 }) }))) { break '__kf_loop_3; }
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((((XDATA_Addr).wrapping_add(((j) as u32)))) & ((((255 as i32)) as u32)))) as u8);
                    {
                        k = (0 as i32);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                            if !(((k) < ((32 as i32)))) { break '__kf_loop_4; }
                            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((((1 as i32)).wrapping_add(k))) as isize)) = (*((*(fw_entry)).data).wrapping_offset((((((Flash_Address).wrapping_add(((j) as u32)))).wrapping_add(((k) as u32)))) as isize));
                        }
                    }
                    ret = CTP_I2C_WRITE((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((33 as i32)) as u16));
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013[%s] %s %d: Write Page error!!(%d), j=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Write_Flash\0".as_ptr()) as *const u8), (650 as i32), ret, j) };
                        return ret;
                    }
                }
            }
            if ((((fw_need_write_size).wrapping_sub(((Flash_Address) as u64)))) >= ((((256 as i32)) as u64))) {
                tmpvalue = ((((((((((Flash_Address) >> (((16 as i32)) as u32))).wrapping_add(((((Flash_Address) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))))).wrapping_add(((Flash_Address) & ((((255 as i32)) as u32)))))).wrapping_add((((255 as i32)) as u32)))) as u8);
            } else {
                tmpvalue = ((((((((((((Flash_Address) >> (((16 as i32)) as u32))).wrapping_add(((((Flash_Address) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))))).wrapping_add(((Flash_Address) & ((((255 as i32)) as u32)))))) as u64)).wrapping_add(((((fw_need_write_size).wrapping_sub(((Flash_Address) as u64)))).wrapping_sub((((1 as i32)) as u64)))))) as u8);
            }
            {
                k = (0 as i32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                    if !(((((k) as u64)) < ({ let mut __UNIQUE_ID_x__672: u64 = ((fw_need_write_size).wrapping_sub(((Flash_Address) as u64)));
let mut __UNIQUE_ID_y__673: u64 = (((256 as i32)) as u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__672) < (__UNIQUE_ID_y__673)) { __UNIQUE_ID_x__672 } else { __UNIQUE_ID_y__673 }) }))) { break '__kf_loop_5; }
                    { let __old = tmpvalue; let __nv = __old.wrapping_add((((((*((*(fw_entry)).data).wrapping_offset((((Flash_Address).wrapping_add(((k) as u32)))) as isize))) as i32)) as u8)); tmpvalue = __nv; __nv };
                }
            }
            tmpvalue = (((((((255 as i32)).wrapping_sub(((tmpvalue) as i32)))).wrapping_add((1 as i32)))) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((2 as i32)) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((Flash_Address) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((((((Flash_Address) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = ((((Flash_Address) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (0 as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = (((({ let mut __UNIQUE_ID_x__675: u64 = ((fw_need_write_size).wrapping_sub(((Flash_Address) as u64)));
let mut __UNIQUE_ID_y__676: u64 = (((256 as i32)) as u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__675) < (__UNIQUE_ID_y__676)) { __UNIQUE_ID_x__675 } else { __UNIQUE_ID_y__676 }) }).wrapping_sub((((1 as i32)) as u64)))) as u8);
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((7 as i32)) as isize)) = tmpvalue;
            ret = CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((8 as i32)) as u16));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[%s] %s %d: Page Program error!!(%d), i=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Write_Flash\0".as_ptr()) as *const u8), (675 as i32), ret, i) };
                return ret;
            }
            retry = (0 as i32);
            '__kf_loop_6: while ((1 as i32)) != 0 {
                msleep((((1 as i32)) as u32));
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                ret = CTP_I2C_READ((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Page Program error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Write_Flash\0".as_ptr()) as *const u8), (686 as i32), ret) };
                    return ret;
                }
                if (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((170 as i32)))) || ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((234 as i32))))) {
                    break '__kf_loop_6;
                }
                { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
                if core::hint::unlikely(((retry) > ((20 as i32)))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Page Program) failed, buf[1]=0x%02X, retry=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Write_Flash\0".as_ptr()) as *const u8), (694 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), retry) };
                    return ((1 as i32)).wrapping_neg();
                }
            }
            if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((234 as i32))) {
                { {
}
_printk(((b"\x013[%s] %s %d: Page Program error!! i=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Write_Flash\0".as_ptr()) as *const u8), (699 as i32), i) };
                return ((3 as i32)).wrapping_neg();
            }
            retry = (0 as i32);
            '__kf_loop_7: while ((1 as i32)) != 0 {
                msleep((((5 as i32)) as u32));
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((5 as i32)) as u8);
                ret = CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Read Status error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Write_Flash\0".as_ptr()) as *const u8), (711 as i32), ret) };
                    return ret;
                }
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
                ret = CTP_I2C_READ((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((3 as i32)) as u16));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Read Status) error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Write_Flash\0".as_ptr()) as *const u8), (721 as i32), ret) };
                    return ret;
                }
                if (((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((170 as i32)))) && ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32)))))) || ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((234 as i32))))) {
                    break '__kf_loop_7;
                }
                { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
                if core::hint::unlikely(((retry) > ((100 as i32)))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Read Status) failed, buf[1]=0x%02X, buf[2]=0x%02X, retry=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Write_Flash\0".as_ptr()) as *const u8), (729 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), retry) };
                    return ((1 as i32)).wrapping_neg();
                }
            }
            if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((234 as i32))) {
                { {
}
_printk(((b"\x013[%s] %s %d: Page Program error!! i=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Write_Flash\0".as_ptr()) as *const u8), (734 as i32), i) };
                return ((4 as i32)).wrapping_neg();
            }
            percent = { let __a: i32 = ((((i).wrapping_add((1 as i32)))).wrapping_mul((100 as i32))); let __b: i32 = count; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
            if (((({ let __a: i32 = percent; let __b: i32 = (10 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32)))) && (((percent) != (previous_percent)))) {
                { {
}
_printk(((b"\x013[%s] %s %d: Programming...%2d%%\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Write_Flash\0".as_ptr()) as *const u8), (740 as i32), percent) };
                previous_percent = percent;
            }
        }
    }
    { {
}
_printk(((b"\x013[%s] %s %d: Program OK         \n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Write_Flash\0".as_ptr()) as *const u8), (745 as i32)) };
    return (0 as i32);
}

// source line 757
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Verify_Flash() -> i32 {
    let mut buf: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut XDATA_Addr: u32 = (*((*(ts)).mmap)).READ_FLASH_CHECKSUM_ADDR;
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut k: i32 = (0 as i32);
    let mut WR_Filechksum: [u16; 4] = { let mut __init: [u16; 4] = core::mem::zeroed();
__init[0] = (0 as u16);
__init };
    let mut RD_Filechksum: [u16; 4] = { let mut __init: [u16; 4] = core::mem::zeroed();
__init[0] = (0 as u16);
__init };
    let mut len_in_blk: u64 = (0 as u64);
    let mut retry: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if ((fw_need_write_size) > (((((i).wrapping_mul((65536 as i32)))) as u64))) {
                len_in_blk = { let mut __UNIQUE_ID_x__678: u64 = ((fw_need_write_size).wrapping_sub(((((i).wrapping_mul((65536 as i32)))) as u64)));
let mut __UNIQUE_ID_y__679: u64 = (((65536 as i32)) as u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__678) < (__UNIQUE_ID_y__679)) { __UNIQUE_ID_x__678 } else { __UNIQUE_ID_y__679 }) };
                (*((((&raw mut (WR_Filechksum))) as *mut u16)).wrapping_offset((i) as isize)) = ((((((((i) as u64)).wrapping_add(((((((len_in_blk).wrapping_sub((((1 as i32)) as u64)))) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u64)))))).wrapping_add(((((len_in_blk).wrapping_sub((((1 as i32)) as u64)))) & ((((255 as i32)) as u64)))))) as u16);
                {
                    k = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                        if !(((((k) as u64)) < (len_in_blk))) { break '__kf_loop_2; }
                        { let __lp = ((((((&raw mut (WR_Filechksum))) as *mut u16)).wrapping_offset((i) as isize))) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((((*((*(fw_entry)).data).wrapping_offset((((k).wrapping_add(((i).wrapping_mul((65536 as i32)))))) as isize))) as i32)) as u16)); *__lp = __nv; __nv };
                    }
                }
                (*((((&raw mut (WR_Filechksum))) as *mut u16)).wrapping_offset((i) as isize)) = (((((((65535 as i32)).wrapping_sub((((*((((&raw mut (WR_Filechksum))) as *mut u16)).wrapping_offset((i) as isize))) as i32)))).wrapping_add((1 as i32)))) as u16);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((7 as i32)) as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((i) as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = ((((((((len_in_blk).wrapping_sub((((1 as i32)) as u64)))) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u64)))) as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = ((((((len_in_blk).wrapping_sub((((1 as i32)) as u64)))) & ((((255 as i32)) as u64)))) as u8);
                ret = CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((7 as i32)) as u16));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Fast Read Command error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Verify_Flash\0".as_ptr()) as *const u8), (789 as i32), ret) };
                    return ret;
                }
                retry = (0 as i32);
                '__kf_loop_3: while ((1 as i32)) != 0 {
                    msleep((((80 as i32)) as u32));
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                    ret = CTP_I2C_READ((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Fast Read Command) error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Verify_Flash\0".as_ptr()) as *const u8), (800 as i32), ret) };
                        return ret;
                    }
                    if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((170 as i32))) {
                        break '__kf_loop_3;
                    }
                    { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
                    if core::hint::unlikely(((retry) > ((5 as i32)))) {
                        { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Fast Read Command) failed, buf[1]=0x%02X, retry=%d\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Verify_Flash\0".as_ptr()) as *const u8), (808 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), retry) };
                        return ((1 as i32)).wrapping_neg();
                    }
                }
                ret = nvt_set_page((((1 as i32)) as u16), XDATA_Addr);
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Read Checksum (write addr high byte & middle byte) error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Verify_Flash\0".as_ptr()) as *const u8), (815 as i32), ret) };
                    return ret;
                }
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((XDATA_Addr) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
                ret = CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((3 as i32)) as u16));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Read Checksum error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Verify_Flash\0".as_ptr()) as *const u8), (824 as i32), ret) };
                    return ret;
                }
                (*((((&raw mut (RD_Filechksum))) as *mut u16)).wrapping_offset((i) as isize)) = (((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u16);
                if (((((*((((&raw mut (WR_Filechksum))) as *mut u16)).wrapping_offset((i) as isize))) as i32)) != ((((*((((&raw mut (RD_Filechksum))) as *mut u16)).wrapping_offset((i) as isize))) as i32))) {
                    { {
}
_printk(((b"\x013[%s] %s %d: Verify Fail%d!!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Verify_Flash\0".as_ptr()) as *const u8), (830 as i32), i) };
                    { {
}
_printk(((b"\x013[%s] %s %d: RD_Filechksum[%d]=0x%04X, WR_Filechksum[%d]=0x%04X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Verify_Flash\0".as_ptr()) as *const u8), (831 as i32), i, (((*((((&raw mut (RD_Filechksum))) as *mut u16)).wrapping_offset((i) as isize))) as i32), i, (((*((((&raw mut (WR_Filechksum))) as *mut u16)).wrapping_offset((i) as isize))) as i32)) };
                    return ((1 as i32)).wrapping_neg();
                }
            }
        }
    }
    { {
}
_printk(((b"\x013[%s] %s %d: Verify OK \n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Verify_Flash\0".as_ptr()) as *const u8), (837 as i32)) };
    return (0 as i32);
}

// source line 848
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Update_Firmware() -> i32 {
    let mut ret: i32 = (0 as i32);
    nvt_stop_crc_reboot();
    ret = Init_BootLoader();
    if (ret) != 0 {
        return ret;
    }
    ret = Resume_PD();
    if (ret) != 0 {
        return ret;
    }
    ret = Erase_Flash();
    if (ret) != 0 {
        return ret;
    }
    ret = Write_Flash();
    if (ret) != 0 {
        return ret;
    }
    ret = Verify_Flash();
    if (ret) != 0 {
        return ret;
    }
    nvt_bootloader_reset();
    nvt_check_fw_reset_state((((160 as i32)) as u32));
    nvt_get_fw_info();
    return ret;
}

// source line 900
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_check_flash_end_flag() -> i32 {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut nvt_end_flag: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = (0 as i32);
    ret = Init_BootLoader();
    if (ret) != 0 {
        return ret;
    }
    ret = Resume_PD();
    if (ret) != 0 {
        return ret;
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((53 as i32)) as u8);
    ret = CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[%s] %s %d: write unlock error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_flash_end_flag\0".as_ptr()) as *const u8), (923 as i32), ret) };
        return ret;
    }
    msleep((((10 as i32)) as u32));
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((3 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((((fw_need_write_size).wrapping_sub((((3 as i32)) as u64)))) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u64)))) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((((((((fw_need_write_size).wrapping_sub((((3 as i32)) as u64)))) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u64)))) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = ((((((fw_need_write_size).wrapping_sub((((3 as i32)) as u64)))) & ((((255 as i32)) as u64)))) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = (((3 as i32)) as u8);
    ret = CTP_I2C_WRITE((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((7 as i32)) as u16));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[%s] %s %d: write Read Command error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_flash_end_flag\0".as_ptr()) as *const u8), (938 as i32), ret) };
        return ret;
    }
    msleep((((10 as i32)) as u32));
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
    ret = CTP_I2C_READ((*(ts)).client, (((98 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Read Command) error!!(%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_flash_end_flag\0".as_ptr()) as *const u8), (948 as i32), ret) };
        return ret;
    }
    if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) != ((170 as i32))) {
        { {
}
_printk(((b"\x013[%s] %s %d: Check 0xAA (Read Command) error!! status=0x%02X\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_flash_end_flag\0".as_ptr()) as *const u8), (952 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
        return ((1 as i32)).wrapping_neg();
    }
    msleep((((10 as i32)) as u32));
    ret = nvt_set_page((((1 as i32)) as u16), (*((*(ts)).mmap)).READ_FLASH_CHECKSUM_ADDR);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[%s] %s %d: change index error!! (%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_flash_end_flag\0".as_ptr()) as *const u8), (961 as i32), ret) };
        return ret;
    }
    msleep((((10 as i32)) as u32));
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((*(ts)).mmap)).READ_FLASH_CHECKSUM_ADDR) & ((((255 as i32)) as u32)))) as u8);
    ret = CTP_I2C_READ((*(ts)).client, (((1 as i32)) as u16), (((&raw mut (buf))) as *mut u8), (((6 as i32)) as u16));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[%s] %s %d: Read Back error!! (%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_flash_end_flag\0".as_ptr()) as *const u8), (970 as i32), ret) };
        return ret;
    }
    sized_strscpy((((&raw mut (nvt_end_flag))) as *mut u8), (((((((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *const u8), (4 as u64));
    { {
}
_printk(((b"\x013[%s] %s %d: nvt_end_flag=%s (%02X %02X %02X)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_flash_end_flag\0".as_ptr()) as *const u8), (976 as i32), (((&raw mut (nvt_end_flag))) as *mut u8), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) };
    if ((((memcmp((((((&raw mut (nvt_end_flag))) as *mut u8)) as *const core::ffi::c_void), ((b"NVT\0".as_ptr()) as *const core::ffi::c_void), (((3 as i32)) as u64))) == ((0 as i32)))) || (((memcmp((((((&raw mut (nvt_end_flag))) as *mut u8)) as *const core::ffi::c_void), ((b"MOD\0".as_ptr()) as *const core::ffi::c_void), (((3 as i32)) as u64))) == ((0 as i32))))) {
        return (0 as i32);
    } else {
        { {
}
_printk(((b"\x013[%s] %s %d: \"NVT\" end flag not found!\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_check_flash_end_flag\0".as_ptr()) as *const u8), (982 as i32)) };
        return (1 as i32);
    }
    0 as i32
}

// source line 995
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Boot_Update_Firmware(mut work: *mut work_struct) {
    let mut ret: i32 = (0 as i32);
    let mut firmware_name: [u8; 256] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
    snprintf((((&raw mut (firmware_name))) as *mut u8), (256u64), ((b"novatek_ts_fw.bin\0".as_ptr()) as *const u8));
    if (((((*(ts)).nvt_pid) as i32)) == ((23307 as i32))) {
        { {
}
_printk(((b"\x013[%s] %s %d: Skip Firmware Update\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Boot_Update_Firmware\0".as_ptr()) as *const u8), (1005 as i32)) };
        return;
    }
    ret = update_firmware_request((((&raw mut (firmware_name))) as *mut u8));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[%s] %s %d: update_firmware_request failed. (%d)\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Boot_Update_Firmware\0".as_ptr()) as *const u8), (1011 as i32), ret) };
        return;
    }
    mutex_lock((((&raw mut (*(ts)).lock)) as *mut mutex));
    nvt_sw_reset_idle();
    ret = Check_CheckSum();
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[%s] %s %d: read firmware checksum failed\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Boot_Update_Firmware\0".as_ptr()) as *const u8), (1026 as i32)) };
        Update_Firmware();
    } else {
        if ((((ret) == ((0 as i32)))) && (((Check_FW_Ver()) == ((0 as i32))))) {
            { {
}
_printk(((b"\x013[%s] %s %d: firmware version not match\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Boot_Update_Firmware\0".as_ptr()) as *const u8), (1029 as i32)) };
            Update_Firmware();
        } else {
            if (nvt_check_flash_end_flag()) != 0 {
                { {
}
_printk(((b"\x013[%s] %s %d: check flash end flag failed\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Boot_Update_Firmware\0".as_ptr()) as *const u8), (1032 as i32)) };
                Update_Firmware();
            } else {
                nvt_bootloader_reset();
                ret = nvt_check_fw_reset_state((((160 as i32)) as u32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[%s] %s %d: check fw reset state failed\n\0".as_ptr()) as *const u8), ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"Boot_Update_Firmware\0".as_ptr()) as *const u8), (1039 as i32)) };
                    Update_Firmware();
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    update_firmware_release();
}

