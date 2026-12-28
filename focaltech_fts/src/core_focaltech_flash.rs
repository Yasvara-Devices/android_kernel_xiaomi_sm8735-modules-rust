// ===========================================================================
// LAYER 1: Module Core Logic — focaltech_flash
// Source: qcom/opensource/touch-drivers/focaltech_touch/focaltech_flash.c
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
    pub static mut fw_file: [u8; 1] = unsafe { { let mut __init: [u8; 1] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut module_list: [upgrade_module; 2] = unsafe { { let mut __init: [upgrade_module; 2] = core::mem::zeroed();
__init[0].id = (0 as i32);
__init[0].vendor_name[0] = 103u8;
__init[0].vendor_name[1] = 118u8;
__init[0].vendor_name[2] = 111u8;
__init[0].fw_file = (((&raw mut (fw_file))) as *mut u8);
__init[0].fw_len = (((1u64)) as u32);
__init[1].id = (54630 as i32);
__init[1].vendor_name[0] = 106u8;
__init[1].vendor_name[1] = 100u8;
__init[1].vendor_name[2] = 105u8;
__init[1].fw_file = (((&raw mut (fw_file))) as *mut u8);
__init[1].fw_len = (((1u64)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut upgrade_func_ft8720: upgrade_func = unsafe { { let mut __init: upgrade_func = core::mem::zeroed();
__init.ctype[0] = (((28 as i32)) as u64);
__init.fwveroff = (((8462 as i32)) as u32);
__init.fwcfgoff = (((4096 as i32)) as u32);
__init.appoff = (((8192 as i32)) as u32);
__init.licoff = (0 as u32);
__init.appoff_handle_in_ic = ((1 as i32)) != 0;
__init.pramboot_supported = ((0 as i32)) != 0;
__init.new_return_value_from_ic = ((1 as i32)) != 0;
__init.hid_supported = ((0 as i32)) != 0;
__init } };
    #[unsafe(no_mangle)]
    pub static mut upgrade_func_list: [*mut upgrade_func; 3] = unsafe { { let mut __init: [*mut upgrade_func; 3] = core::mem::zeroed();
__init[0] = (((&raw mut (upgrade_func_ft5452))) as *mut upgrade_func);
__init[1] = (((&raw mut (upgrade_func_ft5652))) as *mut upgrade_func);
__init[2] = (((&raw mut (upgrade_func_ft8720))) as *mut upgrade_func);
__init } };
    #[unsafe(no_mangle)]
    pub static mut fwupgrade: *mut fts_upgrade = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_upgrade);
}
pub use __globals::fw_file;
pub use __globals::module_list;
pub use __globals::upgrade_func_ft8720;
pub use __globals::upgrade_func_list;
pub use __globals::fwupgrade;

// source line 91
unsafe extern "C" fn fts_fwupg_get_boot_state(mut upg: *mut fts_upgrade, mut fw_sts: *mut u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut cmd: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut cmd_len: u32 = (0 as u32);
    let mut val: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ids: *mut ft_chip_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ft_chip_t);
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:**********read boot id**********\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_boot_state\0".as_ptr()) as *const u8)) };
    }
    if (((((((!(!(upg).is_null()))) || ((!(!((*(upg)).func).is_null()))))) || ((!(!((*(upg)).ts_data).is_null()))))) || ((!(!(fw_sts).is_null())))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upg/func/ts_data/fw_sts is null\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_boot_state\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (*((*(upg)).func)).hid_supported {
        fts_hid2std();
    }
    (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((85 as i32)) as u8);
    (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((170 as i32)) as u8);
    if (((*((*(upg)).func)).upgspec_version) >= ((256 as i32))) {
        cmd_len = (((1 as i32)) as u32);
    } else {
        cmd_len = (((2 as i32)) as u32);
    }
    ret = fts_write((((&raw mut (cmd))) as *mut u8), cmd_len);
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:write 55 cmd fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_boot_state\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    msleep((((12 as i32)) as u32));
    (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((144 as i32)) as u8);
    (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = { let __lp = ((((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8; let __v: u8 = { let __lp = ((((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8; let __v: u8 = (0 as u8); *__lp = __v; __v }; *__lp = __v; __v };
    if (((((((*(fts_data)).ic_info).is_incell) as i32)) != 0) || ((((*((*(upg)).func)).upgspec_version) >= ((256 as i32))))) {
        cmd_len = (((1 as i32)) as u32);
    } else {
        cmd_len = (((4 as i32)) as u32);
    }
    ret = fts_read((((&raw mut (cmd))) as *mut u8), cmd_len, (((&raw mut (val))) as *mut u8), (((2 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:write 90 cmd fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_boot_state\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:read boot id:0x%02x%02x\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_boot_state\0".as_ptr()) as *const u8), (((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
    }
    ids = (((&raw mut ((*((*(upg)).ts_data)).ic_info).ids)) as *mut ft_chip_t);
    if (((((((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((((*(ids)).rom_idh) as i32)))) && ((((((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((((*(ids)).rom_idl) as i32))))) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:tp run in romboot\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_boot_state\0".as_ptr()) as *const u8)) };
        }
        (*(fw_sts)) = (((2 as i32)) as u32);
    } else {
        if (((((((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((((*(ids)).pb_idh) as i32)))) && ((((((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((((*(ids)).pb_idl) as i32))))) {
            {
                { {
}
_printk(((b"\x016[FTS_TS/I]%s:tp run in pramboot\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_boot_state\0".as_ptr()) as *const u8)) };
            }
            (*(fw_sts)) = (((3 as i32)) as u32);
        } else {
            if (((((((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((((*(ids)).bl_idh) as i32)))) && ((((((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((((*(ids)).bl_idl) as i32))))) {
                {
                    { {
}
_printk(((b"\x016[FTS_TS/I]%s:tp run in bootloader\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_boot_state\0".as_ptr()) as *const u8)) };
                }
                (*(fw_sts)) = (((4 as i32)) as u32);
            }
        }
    }
    return (0 as i32);
}

// source line 152
unsafe extern "C" fn fts_fwupg_reset_to_boot(mut upg: *mut fts_upgrade) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut reg: u8 = (((252 as i32)) as u8);
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:send 0xAA and 0x55 to FW, reset to boot environment\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_reset_to_boot\0".as_ptr()) as *const u8)) };
    }
    if ((((!(upg).is_null()) && (!((*(upg)).func).is_null()))) && (((((*((*(upg)).func)).is_reset_register_BC) as i32)) != 0)) {
        reg = (((188 as i32)) as u8);
    }
    ret = fts_write_reg(reg, (((170 as i32)) as u8));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:write FC=0xAA fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_reset_to_boot\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    msleep((((10 as i32)) as u32));
    ret = fts_write_reg(reg, (((85 as i32)) as u8));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:write FC=0x55 fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_reset_to_boot\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    msleep((((80 as i32)) as u32));
    return (0 as i32);
}

// source line 186
unsafe extern "C" fn fts_fwupg_reset_to_romboot(mut upg: *mut fts_upgrade) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut cmd: u8 = (((7 as i32)) as u8);
    let mut state: u32 = (0 as u32);
    ret = fts_write((((&raw mut (cmd))) as *mut u8), (((1 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:pram/rom/bootloader reset cmd write fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_reset_to_romboot\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    { let mut __ms: u64 = (((10 as i32)) as u64);
'__kf_loop_101: while ({ let __old = __ms; let __nv = (__old).wrapping_sub(1); __ms = __nv; __old }) != 0 {
    udelay((((1000 as i32)) as u64));
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((30 as i32)))) { break '__kf_loop_1; }
            ret = fts_fwupg_get_boot_state(upg, (((&raw mut (state))) as *mut u32));
            if (((((2 as i32)) as u32)) == (state)) {
                break '__kf_loop_1;
            }
            udelay((((5000 as i32)) as u64));
        }
    }
    if ((i) >= ((30 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:reset to romboot fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_reset_to_romboot\0".as_ptr()) as *const u8)) };
        }
        return ((5 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 214
unsafe extern "C" fn fts_crc16_calc_host(mut pbuf: *mut u8, mut length: u32) -> u16 {
    let mut ecc: u16 = (0 as u16);
    let mut i: u32 = (0 as u32);
    let mut j: u32 = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u32)); i = __nv; __nv }; }
            if !(((i) < (length))) { break '__kf_loop_1; }
            { let __old = ecc; let __nv = (__old ^ ((((((((((*(pbuf).wrapping_offset((i) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*(pbuf).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as i32)))) as u16))); ecc = __nv; __nv };
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((16 as i32)) as u32)))) { break '__kf_loop_2; }
                    if (((((ecc) as i32)) & ((1 as i32)))) != 0 {
                        ecc = ((((((((ecc) as i32)) >> (((1 as i32)) as u32))) ^ ((33800 as i32)))) as u16);
                    } else {
                        { let __old = ecc; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u16); ecc = __nv; __nv };
                    }
                }
            }
        }
    }
    return ecc;
}

// source line 233
unsafe extern "C" fn fts_pram_ecc_calc_host(mut pbuf: *mut u8, mut length: u32) -> u16 {
    return fts_crc16_calc_host(pbuf, length);
}

// source line 238
unsafe extern "C" fn fts_pram_ecc_cal_algo(mut upg: *mut fts_upgrade, mut start_addr: u32, mut ecc_length: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut ecc: i32 = (0 as i32);
    let mut val: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut tmp: u8 = (0 as u8);
    let mut cmd: [u8; 7] = { let mut __init: [u8; 7] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:read out pramboot checksum\n\0".as_ptr()) as *const u8), ((b"fts_pram_ecc_cal_algo\0".as_ptr()) as *const u8)) };
    }
    if (((!(!(upg).is_null()))) || ((!(!((*(upg)).func).is_null())))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upg/func is null\n\0".as_ptr()) as *const u8), ((b"fts_pram_ecc_cal_algo\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((204 as i32)) as u8);
    (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((start_addr) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((start_addr) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((((start_addr) & ((((255 as i32)) as u32)))) as u8);
    (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = ((((((ecc_length) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = ((((((ecc_length) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = ((((ecc_length) & ((((255 as i32)) as u32)))) as u8);
    ret = fts_write((((&raw mut (cmd))) as *mut u8), (((7 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:write pramboot ecc cal cmd fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_ecc_cal_algo\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((206 as i32)) as u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((100 as i32)))) { break '__kf_loop_1; }
            msleep((((1 as i32)) as u32));
            ret = fts_read((((&raw mut (cmd))) as *mut u8), (((1 as i32)) as u32), (((&raw mut (val))) as *mut u8), (((1 as i32)) as u32));
            if ((ret) < ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:ecc_finish read cmd fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_ecc_cal_algo\0".as_ptr()) as *const u8)) };
                }
                return ret;
            }
            if ((((((*((*(upg)).func)).new_return_value_from_ic) as i32)) != 0) || ((((*((*(upg)).func)).upgspec_version) >= ((256 as i32))))) {
                tmp = (((165 as i32)) as u8);
            } else {
                tmp = (0 as u8);
            }
            if ((((tmp) as i32)) == ((((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) >= ((100 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:wait ecc finish fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_ecc_cal_algo\0".as_ptr()) as *const u8)) };
        }
        return ((5 as i32)).wrapping_neg();
    }
    (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((205 as i32)) as u8);
    ret = fts_read((((&raw mut (cmd))) as *mut u8), (((1 as i32)) as u32), (((&raw mut (val))) as *mut u8), (((2 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:read pramboot ecc fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_ecc_cal_algo\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    ecc = (((((((((((((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) as u16)) as i32)).wrapping_add((((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)))) & ((65535 as i32)));
    return ecc;
}

// source line 302
unsafe extern "C" fn fts_pram_ecc_cal_xor() -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut reg_val: u8 = (0 as u8);
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:read out pramboot checksum\n\0".as_ptr()) as *const u8), ((b"fts_pram_ecc_cal_xor\0".as_ptr()) as *const u8)) };
    }
    ret = fts_read_reg((((204 as i32)) as u8), (((&raw mut (reg_val))) as *mut u8));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:read pramboot ecc fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_ecc_cal_xor\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    return ((reg_val) as i32);
}

// source line 318
unsafe extern "C" fn fts_pram_ecc_cal(mut upg: *mut fts_upgrade, mut saddr: u32, mut len: u32) -> i32 {
    if (((!(!(upg).is_null()))) || ((!(!((*(upg)).func).is_null())))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upg/func is null\n\0".as_ptr()) as *const u8), ((b"fts_pram_ecc_cal\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*((*(upg)).func)).pram_ecc_check_mode) == ((1 as i32)))) || ((((*((*(upg)).func)).upgspec_version) >= ((256 as i32))))) {
        return fts_pram_ecc_cal_algo(upg, saddr, len);
    }
    return fts_pram_ecc_cal_xor();
}

// source line 332
unsafe extern "C" fn fts_pram_write_buf(mut upg: *mut fts_upgrade, mut buf: *mut u8, mut len: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: u32 = (0 as u32);
    let mut j: u32 = (0 as u32);
    let mut offset: u32 = (0 as u32);
    let mut remainder: u32 = (0 as u32);
    let mut packet_number: u32 = 0 as u32;
    let mut packet_len: u32 = (0 as u32);
    let mut packet_buf: [u8; 38] = { let mut __init: [u8; 38] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ecc_tmp: u8 = (0 as u8);
    let mut ecc_in_host: i32 = (0 as i32);
    let mut cmdlen: u32 = (0 as u32);
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:write pramboot to pram\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_buf\0".as_ptr()) as *const u8)) };
    }
    if (((((!(!(upg).is_null()))) || ((!(!((*(upg)).func).is_null()))))) || ((!(!(buf).is_null())))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upg/func/buf is null\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_buf\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:pramboot len=%d\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_buf\0".as_ptr()) as *const u8), len) };
    }
    if ((((len) < ((((288 as i32)) as u32)))) || (((len) > ((((65536 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:pramboot length(%d) fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_buf\0".as_ptr()) as *const u8), len) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    packet_number = { let __a: u32 = len; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    remainder = { let __a: u32 = len; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    if ((remainder) > ((0 as u32))) {
        { let __old = packet_number; let __nv = (__old).wrapping_add(1); packet_number = __nv; __old };
    }
    packet_len = (((32 as i32)) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (packet_number))) { break '__kf_loop_1; }
            offset = ((i).wrapping_mul((((32 as i32)) as u32)));
            if ((((i) == (((packet_number).wrapping_sub((((1 as i32)) as u32)))))) && ((remainder) != 0)) {
                packet_len = remainder;
            }
            if (((*((*(upg)).ts_data)).bus_type) == ((3 as i32))) {
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((173 as i32)) as u8);
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((offset) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((offset) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((((offset) & ((((255 as i32)) as u32)))) as u8);
                ret = fts_write((((&raw mut (packet_buf))) as *mut u8), (((4 as i32)) as u32));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:pramboot set write address(%d) fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_buf\0".as_ptr()) as *const u8), i) };
                    }
                    return ret;
                }
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((174 as i32)) as u8);
                cmdlen = (((1 as i32)) as u32);
            } else {
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((174 as i32)) as u8);
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((offset) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((offset) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((((offset) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = ((((((packet_len) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = ((((packet_len) & ((((255 as i32)) as u32)))) as u8);
                cmdlen = (((6 as i32)) as u32);
            }
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (packet_len))) { break '__kf_loop_2; }
                    (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset((((cmdlen).wrapping_add(j))) as isize)) = (*(buf).wrapping_offset((((offset).wrapping_add(j))) as isize));
                    if (((*((*(upg)).func)).pram_ecc_check_mode) == ((0 as i32))) {
                        { let __old = ecc_tmp; let __nv = (__old ^ ((((((*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset((((cmdlen).wrapping_add(j))) as isize))) as i32)) as u8))); ecc_tmp = __nv; __nv };
                    }
                }
            }
            ret = fts_write((((&raw mut (packet_buf))) as *mut u8), ((packet_len).wrapping_add(cmdlen)));
            if ((ret) < ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:pramboot write data(%d) fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_buf\0".as_ptr()) as *const u8), i) };
                }
                return ret;
            }
        }
    }
    if (((((*((*(upg)).func)).pram_ecc_check_mode) == ((1 as i32)))) || ((((*((*(upg)).func)).upgspec_version) >= ((256 as i32))))) {
        ecc_in_host = ((fts_pram_ecc_calc_host(buf, len)) as i32);
    } else {
        ecc_in_host = ((ecc_tmp) as i32);
    }
    return ecc_in_host;
}

// source line 417
unsafe extern "C" fn fts_pram_start() -> i32 {
    let mut cmd: u8 = (((8 as i32)) as u8);
    let mut ret: i32 = (0 as i32);
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:remap to start pramboot\n\0".as_ptr()) as *const u8), ((b"fts_pram_start\0".as_ptr()) as *const u8)) };
    }
    ret = fts_write((((&raw mut (cmd))) as *mut u8), (((1 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:write start pram cmd fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_start\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    msleep((((100 as i32)) as u32));
    return (0 as i32);
}

// source line 434
unsafe extern "C" fn fts_pram_write_remap(mut upg: *mut fts_upgrade) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut ecc_in_host: i32 = (0 as i32);
    let mut ecc_in_tp: i32 = (0 as i32);
    let mut pb_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pb_len: u32 = (0 as u32);
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:write pram and remap\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_remap\0".as_ptr()) as *const u8)) };
    }
    if (((((!(!(upg).is_null()))) || ((!(!((*(upg)).func).is_null()))))) || ((!(!((*((*(upg)).func)).pramboot).is_null())))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upg/func/pramboot is null\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_remap\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((*(upg)).func)).pb_length) < ((((288 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:pramboot length(%d) fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_remap\0".as_ptr()) as *const u8), (*((*(upg)).func)).pb_length) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    pb_buf = (*((*(upg)).func)).pramboot;
    pb_len = (*((*(upg)).func)).pb_length;
    ecc_in_host = fts_pram_write_buf(upg, pb_buf, pb_len);
    if ((ecc_in_host) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:write pramboot fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_remap\0".as_ptr()) as *const u8)) };
        }
        return ecc_in_host;
    }
    ecc_in_tp = fts_pram_ecc_cal(upg, (0 as u32), pb_len);
    if ((ecc_in_tp) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:read pramboot ecc fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_remap\0".as_ptr()) as *const u8)) };
        }
        return ecc_in_tp;
    }
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:pram ecc in tp:%x, host:%x\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_remap\0".as_ptr()) as *const u8), ecc_in_tp, ecc_in_host) };
    }
    if ((ecc_in_host) != (ecc_in_tp)) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:pramboot ecc check fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_remap\0".as_ptr()) as *const u8)) };
        }
        return ((5 as i32)).wrapping_neg();
    }
    ret = fts_pram_start();
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:pram start fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_remap\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    return (0 as i32);
}

// source line 487
unsafe extern "C" fn fts_pram_init() -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut reg_val: u8 = (0 as u8);
    let mut wbuf: [u8; 3] = { let mut __init: [u8; 3] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:pramboot initialization\n\0".as_ptr()) as *const u8), ((b"fts_pram_init\0".as_ptr()) as *const u8)) };
    }
    (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((5 as i32)) as u8);
    ret = fts_read((((&raw mut (wbuf))) as *mut u8), (((1 as i32)) as u32), (((&raw mut (reg_val))) as *mut u8), (((1 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:read flash type fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_init\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((5 as i32)) as u8);
    (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = reg_val;
    (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
    ret = fts_write((((&raw mut (wbuf))) as *mut u8), (((3 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:write flash type fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_init\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    return (0 as i32);
}

// source line 516
unsafe extern "C" fn fts_pram_write_init(mut upg: *mut fts_upgrade) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut state: bool = ((0 as i32)) != 0;
    let mut status: u32 = (0 as u32);
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:**********pram write and init**********\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_init\0".as_ptr()) as *const u8)) };
    }
    if (((((core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_upgrade)) == (upg))) || ((((core::ptr::null_mut::<core::ffi::c_void>() as *mut upgrade_func)) == ((*(upg)).func)))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upgrade/func is null\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_init\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*((*(upg)).func)).pramboot_supported)) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:ic not support pram\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_init\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = fts_fwupg_get_boot_state(upg, (((&raw mut (status))) as *mut u32));
    if ((status) != ((((2 as i32)) as u32))) {
        if (((((3 as i32)) as u32)) == (status)) {
            {
                { {
}
_printk(((b"\x016[FTS_TS/I]%s:tp is in pramboot, need send reset cmd before upgrade\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_init\0".as_ptr()) as *const u8)) };
            }
            ret = fts_pram_init();
            if ((ret) < ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:pramboot(before) init fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_init\0".as_ptr()) as *const u8)) };
                }
                return ret;
            }
        }
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:tp isn't in romboot, need send reset to romboot\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_init\0".as_ptr()) as *const u8)) };
        }
        ret = fts_fwupg_reset_to_romboot(upg);
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:reset to romboot fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_init\0".as_ptr()) as *const u8)) };
            }
            return ret;
        }
    }
    ret = fts_pram_write_remap(upg);
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:pram write fail, ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_init\0".as_ptr()) as *const u8), ret) };
        }
        return ret;
    }
    state = fts_fwupg_check_state(upg, (((3 as i32)) as u32));
    if (!(state)) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:not in pramboot\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_init\0".as_ptr()) as *const u8)) };
        }
        return ((5 as i32)).wrapping_neg();
    }
    ret = fts_pram_init();
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:pramboot init fail\n\0".as_ptr()) as *const u8), ((b"fts_pram_write_init\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    return (0 as i32);
}

// source line 577
unsafe extern "C" fn fts_fwupg_check_fw_valid() -> bool {
    let mut ret: i32 = (0 as i32);
    ret = fts_wait_tp_to_valid();
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:tp fw invaild\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_check_fw_valid\0".as_ptr()) as *const u8)) };
        }
        return ((0 as i32)) != 0;
    }
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:tp fw vaild\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_check_fw_valid\0".as_ptr()) as *const u8)) };
    }
    return ((1 as i32)) != 0;
}

// source line 598
unsafe extern "C" fn fts_fwupg_check_state(mut upg: *mut fts_upgrade, mut rstate: u32) -> bool {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut cstate: u32 = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((30 as i32)))) { break '__kf_loop_1; }
            ret = fts_fwupg_get_boot_state(upg, (((&raw mut (cstate))) as *mut u32));
            if ((cstate) == (rstate)) {
                return ((1 as i32)) != 0;
            }
            msleep((((20 as i32)) as u32));
        }
    }
    return ((0 as i32)) != 0;
}

// source line 623
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_fwupg_reset_in_boot() -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut cmd: u8 = (((7 as i32)) as u8);
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:reset in boot environment\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_reset_in_boot\0".as_ptr()) as *const u8)) };
    }
    ret = fts_write((((&raw mut (cmd))) as *mut u8), (((1 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:pram/rom/bootloader reset cmd write fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_reset_in_boot\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    msleep((((80 as i32)) as u32));
    return (0 as i32);
}

// source line 639
unsafe extern "C" fn fts_fwupg_enter_into_boot_old(mut upg: *mut fts_upgrade) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut fwvalid: bool = ((0 as i32)) != 0;
    let mut state: bool = ((0 as i32)) != 0;
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:***********enter into pramboot/bootloader***********\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_enter_into_boot_old\0".as_ptr()) as *const u8)) };
    }
    if (((!(!(upg).is_null()))) || ((((core::ptr::null_mut::<core::ffi::c_void>() as *mut upgrade_func)) == ((*(upg)).func)))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upgrade/func is null\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_enter_into_boot_old\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    fwvalid = fts_fwupg_check_fw_valid();
    if fwvalid {
        ret = fts_fwupg_reset_to_boot(upg);
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:enter into romboot/bootloader fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_enter_into_boot_old\0".as_ptr()) as *const u8)) };
            }
            return ret;
        }
    } else {
        if (*((*(upg)).func)).read_boot_id_need_reset {
            ret = fts_fwupg_reset_in_boot();
            if ((ret) < ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:reset before read boot id when fw invalid fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_enter_into_boot_old\0".as_ptr()) as *const u8)) };
                }
                return ret;
            }
        }
    }
    if (*((*(upg)).func)).pramboot_supported {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:pram supported, write pramboot and init\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_enter_into_boot_old\0".as_ptr()) as *const u8)) };
        }
        ret = fts_pram_write_init(upg);
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:pram write_init fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_enter_into_boot_old\0".as_ptr()) as *const u8)) };
            }
            return ret;
        }
    } else {
        state = fts_fwupg_check_state(upg, (((4 as i32)) as u32));
        if (!(state)) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:fw not in bootloader, fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_enter_into_boot_old\0".as_ptr()) as *const u8)) };
            }
            return ((5 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 687
unsafe extern "C" fn fts_hardware_reset_to_boot() -> i32 {
    let mut cmd: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut i: i32 = (0 as i32);
    let mut chip_id: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut id_cmd: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = (0 as i32);
    fts_reset_proc((0 as i32));
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:reset finish!!\n\0".as_ptr()) as *const u8), ((b"fts_hardware_reset_to_boot\0".as_ptr()) as *const u8)) };
    }
    usleep_range((((10000 as i32)) as u64), (((11000 as i32)) as u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((20 as i32)))) { break '__kf_loop_1; }
            {
                { {
}
_printk(((b"\x016[FTS_TS/I]%s:start send 55 AA\n\0".as_ptr()) as *const u8), ((b"fts_hardware_reset_to_boot\0".as_ptr()) as *const u8)) };
            }
            (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((85 as i32)) as u8);
            (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((170 as i32)) as u8);
            ret = fts_write((((&raw mut (cmd))) as *mut u8), (((2 as i32)) as u32));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:send 55 AA cmd fail\n\0".as_ptr()) as *const u8), ((b"fts_hardware_reset_to_boot\0".as_ptr()) as *const u8)) };
            }
            usleep_range((((8000 as i32)) as u64), (((9000 as i32)) as u64));
            {
                { {
}
_printk(((b"\x016[FTS_TS/I]%s:start send 90 00 00 00\n\0".as_ptr()) as *const u8), ((b"fts_hardware_reset_to_boot\0".as_ptr()) as *const u8)) };
            }
            (*((((&raw mut (id_cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((144 as i32)) as u8);
            (*((((&raw mut (id_cmd))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = { let __lp = ((((((&raw mut (id_cmd))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8; let __v: u8 = { let __lp = ((((((&raw mut (id_cmd))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8; let __v: u8 = (0 as u8); *__lp = __v; __v }; *__lp = __v; __v };
            ret = fts_read((((&raw mut (id_cmd))) as *mut u8), (((1 as i32)) as u32), (((&raw mut (chip_id))) as *mut u8), (((2 as i32)) as u32));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:send 90 cmd fail\n\0".as_ptr()) as *const u8), ((b"fts_hardware_reset_to_boot\0".as_ptr()) as *const u8)) };
            }
            {
                { {
}
_printk(((b"\x016[FTS_TS/I]%s:read boot id = %x--%x\n\0".as_ptr()) as *const u8), ((b"fts_hardware_reset_to_boot\0".as_ptr()) as *const u8), (((*((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
            }
            if (((((*((((&raw mut (chip_id))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((178 as i32))) {
                break '__kf_loop_1;
            }
            usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
            if ((i) == ((10 as i32))) {
                fts_reset_proc((0 as i32));
                {
                    { {
}
_printk(((b"\x016[FTS_TS/I]%s:reset again finish!!\n\0".as_ptr()) as *const u8), ((b"fts_hardware_reset_to_boot\0".as_ptr()) as *const u8)) };
                }
                usleep_range((((10000 as i32)) as u64), (((11000 as i32)) as u64));
            }
        }
    }
    if ((i) >= ((20 as i32))) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:enter into romboot fail\n\0".as_ptr()) as *const u8), ((b"fts_hardware_reset_to_boot\0".as_ptr()) as *const u8)) };
        }
        return ((5 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 737
unsafe extern "C" fn fts_fwupg_enter_into_boot_new(mut upg: *mut fts_upgrade) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut state: bool = ((0 as i32)) != 0;
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:***********enter into pramboot/bootloader***********\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_enter_into_boot_new\0".as_ptr()) as *const u8)) };
    }
    if (((!(!(upg).is_null()))) || ((((*(upg)).func) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut upgrade_func))))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upgrade/func is null\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_enter_into_boot_new\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = fts_hardware_reset_to_boot();
    if (!((ret) != 0)) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:tp run in bootloader success\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_enter_into_boot_new\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    if (*((*(upg)).func)).pramboot_supported {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:pram supported, write pramboot and init\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_enter_into_boot_new\0".as_ptr()) as *const u8)) };
        }
        if ((*((*(upg)).func)).write_pramboot_private).is_some() {
            ret = (((*((*(upg)).func)).write_pramboot_private).unwrap_unchecked())();
        } else {
            ret = fts_pram_write_init(upg);
        }
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:pram write_init fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_enter_into_boot_new\0".as_ptr()) as *const u8)) };
            }
            return ret;
        }
    } else {
        state = fts_fwupg_check_state(upg, (((4 as i32)) as u32));
        if (!(state)) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:fw not in bootloader, fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_enter_into_boot_new\0".as_ptr()) as *const u8)) };
            }
            return ((5 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 779
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_fwupg_enter_into_boot() -> i32 {
    let mut upg: *mut fts_upgrade = fwupgrade;
    if (((*((*(upg)).func)).upgspec_version) >= ((256 as i32))) {
        return fts_fwupg_enter_into_boot_new(upg);
    }
    return fts_fwupg_enter_into_boot_old(upg);
}

// source line 798
unsafe extern "C" fn fts_fwupg_check_flash_status(mut flash_status: u16, mut retries: i32, mut retries_delay: i32) -> bool {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut cmd: u8 = (0 as u8);
    let mut val: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut read_status: u16 = (0 as u16);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (retries))) { break '__kf_loop_1; }
            cmd = (((106 as i32)) as u8);
            ret = fts_read((((&raw mut (cmd))) as *mut u8), (((1 as i32)) as u32), (((&raw mut (val))) as *mut u8), (((2 as i32)) as u32));
            read_status = (((((((((((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u16)) as i32)) << (((8 as i32)) as u32))).wrapping_add((((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u16);
            if ((((flash_status) as i32)) == (((read_status) as i32))) {
                return ((1 as i32)) != 0;
            }
            msleep(((retries_delay) as u32));
        }
    }
    return ((0 as i32)) != 0;
}

// source line 831
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_fwupg_erase(mut delay: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut cmd: u8 = (0 as u8);
    let mut flag: bool = ((0 as i32)) != 0;
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:**********erase now**********\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_erase\0".as_ptr()) as *const u8)) };
    }
    cmd = (((97 as i32)) as u8);
    ret = fts_write((((&raw mut (cmd))) as *mut u8), (((1 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:erase cmd fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_erase\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    msleep(delay);
    flag = fts_fwupg_check_flash_status((((61610 as i32)) as u16), (50 as i32), (400 as i32));
    if (!(flag)) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:ecc flash status check fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_erase\0".as_ptr()) as *const u8)) };
        }
        return ((5 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 868
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_fwupg_ecc_cal(mut saddr: u32, mut len: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: u32 = (0 as u32);
    let mut cmdlen: u32 = (((7 as i32)) as u32);
    let mut wbuf: [u8; 7] = { let mut __init: [u8; 7] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut val: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ecc: i32 = (0 as i32);
    let mut ecc_len: i32 = (0 as i32);
    let mut packet_num: u32 = (0 as u32);
    let mut packet_len: u32 = (0 as u32);
    let mut remainder: u32 = (0 as u32);
    let mut addr: u32 = (0 as u32);
    let mut offset: u32 = (0 as u32);
    let mut bflag: bool = ((0 as i32)) != 0;
    let mut upg: *mut fts_upgrade = fwupgrade;
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:**********read out checksum**********\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_ecc_cal\0".as_ptr()) as *const u8)) };
    }
    if (((((core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_upgrade)) == (upg))) || ((((core::ptr::null_mut::<core::ffi::c_void>() as *mut upgrade_func)) == ((*(upg)).func)))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upgrade/func is null\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_ecc_cal\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((100 as i32)) as u8);
    ret = fts_write((((&raw mut (wbuf))) as *mut u8), (((1 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:ecc init cmd write fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_ecc_cal\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    if (((*((*(upg)).func)).upgspec_version) >= ((256 as i32))) {
        packet_num = (((1 as i32)) as u32);
        remainder = (0 as u32);
        packet_len = len;
    } else {
        packet_num = { let __a: u32 = len; let __b: u32 = (((65534 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        remainder = { let __a: u32 = len; let __b: u32 = (((65534 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        if (remainder) != 0 {
            { let __old = packet_num; let __nv = (__old).wrapping_add(1); packet_num = __nv; __old };
        }
        packet_len = (((65534 as i32)) as u32);
    }
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:ecc calc num:%d, remainder:%d\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_ecc_cal\0".as_ptr()) as *const u8), packet_num, remainder) };
    }
    (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((101 as i32)) as u8);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (packet_num))) { break '__kf_loop_1; }
            offset = (((((65534 as i32)) as u32)).wrapping_mul(i));
            addr = ((saddr).wrapping_add(offset));
            (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((addr) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((addr) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((((addr) & ((((255 as i32)) as u32)))) as u8);
            if (((*((*(upg)).func)).upgspec_version) >= ((256 as i32))) {
                (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = ((((((packet_len) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = ((((((packet_len) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = ((((packet_len) & ((((255 as i32)) as u32)))) as u8);
                cmdlen = (((7 as i32)) as u32);
            } else {
                if ((((i) == (((packet_num).wrapping_sub((((1 as i32)) as u32)))))) && ((remainder) != 0)) {
                    packet_len = remainder;
                }
                (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = ((((((packet_len) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = ((((packet_len) & ((((255 as i32)) as u32)))) as u8);
                cmdlen = (((6 as i32)) as u32);
            }
            ret = fts_write((((&raw mut (wbuf))) as *mut u8), cmdlen);
            if ((ret) < ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:ecc calc cmd write fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_ecc_cal\0".as_ptr()) as *const u8)) };
                }
                return ret;
            }
            msleep({ let __a: u32 = packet_len; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
            bflag = fts_fwupg_check_flash_status((((61525 as i32)) as u16), (10 as i32), (50 as i32));
            if (!(bflag)) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:ecc flash status read fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_ecc_cal\0".as_ptr()) as *const u8)) };
                }
                return ((5 as i32)).wrapping_neg();
            }
        }
    }
    ecc_len = (1 as i32);
    if (((((*((*(upg)).func)).fw_ecc_check_mode) == ((1 as i32)))) || ((((*((*(upg)).func)).upgspec_version) >= ((256 as i32))))) {
        ecc_len = (2 as i32);
    }
    (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((102 as i32)) as u8);
    ret = fts_read((((&raw mut (wbuf))) as *mut u8), (((1 as i32)) as u32), (((&raw mut (val))) as *mut u8), ((ecc_len) as u32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:ecc read cmd write fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_ecc_cal\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    if (((((*((*(upg)).func)).fw_ecc_check_mode) == ((1 as i32)))) || ((((*((*(upg)).func)).upgspec_version) >= ((256 as i32))))) {
        ecc = (((((((((((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) as u16)) as i32)).wrapping_add((((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)));
    } else {
        ecc = (((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32);
    }
    return ecc;
}

// source line 985
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_flash_write_buf(mut saddr: u32, mut buf: *mut u8, mut len: u32, mut delay: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: u32 = (0 as u32);
    let mut j: u32 = (0 as u32);
    let mut packet_number: u32 = (0 as u32);
    let mut packet_len: u32 = (0 as u32);
    let mut addr: u32 = (0 as u32);
    let mut offset: u32 = (0 as u32);
    let mut remainder: u32 = (0 as u32);
    let mut cmdlen: u32 = (0 as u32);
    let mut packet_buf: [u8; 38] = { let mut __init: [u8; 38] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ecc_tmp: u8 = (0 as u8);
    let mut ecc_in_host: i32 = (0 as i32);
    let mut cmd: u8 = (0 as u8);
    let mut val: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut read_status: u16 = (0 as u16);
    let mut wr_ok: u16 = (0 as u16);
    let mut upg: *mut fts_upgrade = fwupgrade;
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:**********write data to flash**********\n\0".as_ptr()) as *const u8), ((b"fts_flash_write_buf\0".as_ptr()) as *const u8)) };
    }
    if (((!(!(upg).is_null()))) || ((((((!(!((*(upg)).func).is_null()))) || ((!(!(buf).is_null()))))) || ((!((len) != 0)))))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upgrade/func/buf/len is invalid\n\0".as_ptr()) as *const u8), ((b"fts_flash_write_buf\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:data buf start addr=0x%x, len=0x%x\n\0".as_ptr()) as *const u8), ((b"fts_flash_write_buf\0".as_ptr()) as *const u8), saddr, len) };
    }
    packet_number = { let __a: u32 = len; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    remainder = { let __a: u32 = len; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    if ((remainder) > ((0 as u32))) {
        { let __old = packet_number; let __nv = (__old).wrapping_add(1); packet_number = __nv; __old };
    }
    packet_len = (((32 as i32)) as u32);
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:write data, num:%d remainder:%d\n\0".as_ptr()) as *const u8), ((b"fts_flash_write_buf\0".as_ptr()) as *const u8), packet_number, remainder) };
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (packet_number))) { break '__kf_loop_1; }
            offset = ((i).wrapping_mul((((32 as i32)) as u32)));
            addr = ((saddr).wrapping_add(offset));
            if ((((i) == (((packet_number).wrapping_sub((((1 as i32)) as u32)))))) && ((remainder) != 0)) {
                packet_len = remainder;
            }
            if (((*((*(upg)).ts_data)).bus_type) == ((3 as i32))) {
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((171 as i32)) as u8);
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((addr) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((addr) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((((addr) & ((((255 as i32)) as u32)))) as u8);
                ret = fts_write((((&raw mut (packet_buf))) as *mut u8), (((4 as i32)) as u32));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:set flash address fail\n\0".as_ptr()) as *const u8), ((b"fts_flash_write_buf\0".as_ptr()) as *const u8)) };
                    }
                    return ret;
                }
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((191 as i32)) as u8);
                cmdlen = (((1 as i32)) as u32);
            } else {
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((191 as i32)) as u8);
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((addr) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((addr) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((((addr) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = ((((((packet_len) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = ((((packet_len) & ((((255 as i32)) as u32)))) as u8);
                cmdlen = (((6 as i32)) as u32);
            }
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (packet_len))) { break '__kf_loop_2; }
                    (*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset((((cmdlen).wrapping_add(j))) as isize)) = (*(buf).wrapping_offset((((offset).wrapping_add(j))) as isize));
                    { let __old = ecc_tmp; let __nv = (__old ^ ((((((*((((&raw mut (packet_buf))) as *mut u8)).wrapping_offset((((cmdlen).wrapping_add(j))) as isize))) as i32)) as u8))); ecc_tmp = __nv; __nv };
                }
            }
            ret = fts_write((((&raw mut (packet_buf))) as *mut u8), ((packet_len).wrapping_add(cmdlen)));
            if ((ret) < ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:app write fail\n\0".as_ptr()) as *const u8), ((b"fts_flash_write_buf\0".as_ptr()) as *const u8)) };
                }
                return ret;
            }
            { let mut __ms: u64 = ((delay) as u64);
'__kf_loop_103: while ({ let __old = __ms; let __nv = (__old).wrapping_sub(1); __ms = __nv; __old }) != 0 {
    udelay((((1000 as i32)) as u64));
}
 };
            wr_ok = (((((((4096 as i32)) as u32)).wrapping_add({ let __a: u32 = addr; let __b: u32 = packet_len; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u16);
            {
                j = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((100 as i32)) as u32)))) { break '__kf_loop_3; }
                    cmd = (((106 as i32)) as u8);
                    ret = fts_read((((&raw mut (cmd))) as *mut u8), (((1 as i32)) as u32), (((&raw mut (val))) as *mut u8), (((2 as i32)) as u32));
                    read_status = (((((((((((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u16)) as i32)) << (((8 as i32)) as u32))).wrapping_add((((*((((&raw mut (val))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u16);
                    if ((((read_status) as i32)) == (((wr_ok) as i32))) {
                        break '__kf_loop_3;
                    }
                    udelay((((1000 as i32)) as u64));
                }
            }
        }
    }
    ecc_in_host = ((ecc_tmp) as i32);
    if (((((*((*(upg)).func)).fw_ecc_check_mode) == ((1 as i32)))) || ((((*((*(upg)).func)).upgspec_version) >= ((256 as i32))))) {
        ecc_in_host = ((fts_crc16_calc_host(buf, len)) as i32);
    }
    return ecc_in_host;
}

// source line 1099
unsafe extern "C" fn fts_flash_read_buf(mut saddr: u32, mut buf: *mut u8, mut len: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: u32 = (0 as u32);
    let mut packet_number: u32 = (0 as u32);
    let mut packet_len: u32 = (0 as u32);
    let mut addr: u32 = (0 as u32);
    let mut offset: u32 = (0 as u32);
    let mut remainder: u32 = (0 as u32);
    let mut wbuf: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut upg: *mut fts_upgrade = fwupgrade;
    if (((((!(!(upg).is_null()))) || ((!(!(buf).is_null()))))) || ((!((len) != 0)))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upgrade/buf is NULL or len is 0\n\0".as_ptr()) as *const u8), ((b"fts_flash_read_buf\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    packet_number = { let __a: u32 = len; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    remainder = { let __a: u32 = len; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    if ((remainder) > ((0 as u32))) {
        { let __old = packet_number; let __nv = (__old).wrapping_add(1); packet_number = __nv; __old };
    }
    packet_len = (((32 as i32)) as u32);
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:read packet_number:%d, remainder:%d\n\0".as_ptr()) as *const u8), ((b"fts_flash_read_buf\0".as_ptr()) as *const u8), packet_number, remainder) };
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (packet_number))) { break '__kf_loop_1; }
            offset = ((i).wrapping_mul((((32 as i32)) as u32)));
            addr = ((saddr).wrapping_add(offset));
            if ((((i) == (((packet_number).wrapping_sub((((1 as i32)) as u32)))))) && ((remainder) != 0)) {
                packet_len = remainder;
            }
            if (((*((*(upg)).ts_data)).bus_type) == ((1 as i32))) {
                (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((3 as i32)) as u8);
                (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((addr) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((addr) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((((addr) & ((((255 as i32)) as u32)))) as u8);
                ret = fts_write((((&raw mut (wbuf))) as *mut u8), (((4 as i32)) as u32));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:pram/bootloader write 03 command fail\n\0".as_ptr()) as *const u8), ((b"fts_flash_read_buf\0".as_ptr()) as *const u8)) };
                    }
                    return ret;
                }
                msleep((((1 as i32)) as u32));
                ret = fts_read((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as u32), (buf).wrapping_offset((offset) as isize), packet_len);
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:pram/bootloader read 03 command fail\n\0".as_ptr()) as *const u8), ((b"fts_flash_read_buf\0".as_ptr()) as *const u8)) };
                    }
                    return ret;
                }
            } else {
                if (((*((*(upg)).ts_data)).bus_type) == ((3 as i32))) {
                    (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((172 as i32)) as u8);
                    (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((addr) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((addr) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                    (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((((addr) & ((((255 as i32)) as u32)))) as u8);
                    ret = fts_write((((&raw mut (wbuf))) as *mut u8), (((4 as i32)) as u32));
                    if ((ret) < ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:set flash address fail\n\0".as_ptr()) as *const u8), ((b"fts_flash_read_buf\0".as_ptr()) as *const u8)) };
                        }
                        return ret;
                    }
                    msleep((((1 as i32)) as u32));
                    (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((3 as i32)) as u8);
                    ret = fts_read((((&raw mut (wbuf))) as *mut u8), (((1 as i32)) as u32), (buf).wrapping_offset((offset) as isize), packet_len);
                    if ((ret) < ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x013[FTS_TS/E]%s:pram/bootloader read 03(SPI_V2) command fail\n\0".as_ptr()) as *const u8), ((b"fts_flash_read_buf\0".as_ptr()) as *const u8)) };
                        }
                        return ret;
                    }
                } else {
                    if (((*((*(upg)).ts_data)).bus_type) == ((2 as i32))) {
                        (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((3 as i32)) as u8);
                        (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((((addr) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                        (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((((((addr) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                        (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = ((((addr) & ((((255 as i32)) as u32)))) as u8);
                        (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = ((((((packet_len) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                        (*((((&raw mut (wbuf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = ((((packet_len) & ((((255 as i32)) as u32)))) as u8);
                        ret = fts_read((((&raw mut (wbuf))) as *mut u8), (((6 as i32)) as u32), (buf).wrapping_offset((offset) as isize), packet_len);
                        if ((ret) < ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x013[FTS_TS/E]%s:pram/bootloader read 03(SPI) command fail\n\0".as_ptr()) as *const u8), ((b"fts_flash_read_buf\0".as_ptr()) as *const u8)) };
                            }
                            return ret;
                        }
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1194
unsafe extern "C" fn fts_flash_read(mut addr: u32, mut buf: *mut u8, mut len: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_read_flash_err: {
        ret = (0 as i32);
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:***********read flash***********\n\0".as_ptr()) as *const u8), ((b"fts_flash_read\0".as_ptr()) as *const u8)) };
        }
        if (((((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (buf))) || ((((0 as u32)) == (len)))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:buf is NULL or len is 0\n\0".as_ptr()) as *const u8), ((b"fts_flash_read\0".as_ptr()) as *const u8)) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        ret = fts_fwupg_enter_into_boot();
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:enter into pramboot/bootloader fail\n\0".as_ptr()) as *const u8), ((b"fts_flash_read\0".as_ptr()) as *const u8)) };
            }
            break '__lbl_read_flash_err;
        }
        ret = fts_flash_read_buf(addr, buf, len);
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:read flash fail\n\0".as_ptr()) as *const u8), ((b"fts_flash_read\0".as_ptr()) as *const u8)) };
            }
            break '__lbl_read_flash_err;
        }
    } // label: read_flash_err
    ret = fts_fwupg_reset_in_boot();
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[FTS_TS/E]%s:reset to normal boot fail\n\0".as_ptr()) as *const u8), ((b"fts_flash_read\0".as_ptr()) as *const u8)) };
    }
    return ret;
    0 as i32
}

// source line 1225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_enter_test_environment(mut test_state: bool) -> i32 {
    return (0 as i32);
}

// source line 1413
unsafe extern "C" fn fts_param_get_ver_in_tp(mut ver: *mut u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (ver)) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:ver is NULL\n\0".as_ptr()) as *const u8), ((b"fts_param_get_ver_in_tp\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = fts_read_reg((((181 as i32)) as u8), ver);
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:read fw param ver from tp fail\n\0".as_ptr()) as *const u8), ((b"fts_param_get_ver_in_tp\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    if (((((0 as i32)) == ((((*(ver))) as i32)))) || ((((255 as i32)) == ((((*(ver))) as i32))))) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:param version in tp invalid\n\0".as_ptr()) as *const u8), ((b"fts_param_get_ver_in_tp\0".as_ptr()) as *const u8)) };
        }
        return ((5 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1436
unsafe extern "C" fn fts_param_get_ver_in_host(mut upg: *mut fts_upgrade, mut ver: *mut u8) -> i32 {
    if (((((((!(!(upg).is_null()))) || ((!(!((*(upg)).func).is_null()))))) || ((!(!((*(upg)).fw).is_null()))))) || ((!(!(ver).is_null())))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:fts_data/upgrade/func/fw/ver is NULL\n\0".as_ptr()) as *const u8), ((b"fts_param_get_ver_in_host\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(upg)).fw_length) < ((*((*(upg)).func)).paramcfgveroff)) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:fw len(%x) < paramcfg ver offset(%x)\n\0".as_ptr()) as *const u8), ((b"fts_param_get_ver_in_host\0".as_ptr()) as *const u8), (*(upg)).fw_length, (*((*(upg)).func)).paramcfgveroff) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw paramcfg version offset:%x\n\0".as_ptr()) as *const u8), ((b"fts_param_get_ver_in_host\0".as_ptr()) as *const u8), (*((*(upg)).func)).paramcfgveroff) };
    }
    (*(ver)) = (*((*(upg)).fw).wrapping_offset(((*((*(upg)).func)).paramcfgveroff) as isize));
    if (((((0 as i32)) == ((((*(ver))) as i32)))) || ((((255 as i32)) == ((((*(ver))) as i32))))) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:param version in host invalid\n\0".as_ptr()) as *const u8), ((b"fts_param_get_ver_in_host\0".as_ptr()) as *const u8)) };
        }
        return ((5 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1465
unsafe extern "C" fn fts_param_ide_in_host(mut upg: *mut fts_upgrade) -> i32 {
    let mut off: u32 = (0 as u32);
    if (((((!(!(upg).is_null()))) || ((!(!((*(upg)).func).is_null()))))) || ((!(!((*(upg)).fw).is_null())))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:fts_data/upgrade/func/fw is NULL\n\0".as_ptr()) as *const u8), ((b"fts_param_ide_in_host\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(upg)).fw_length) < ((((*((*(upg)).func)).paramcfgoff).wrapping_add((((4 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw len(%x) < paramcfg offset(%x), no IDE\n\0".as_ptr()) as *const u8), ((b"fts_param_ide_in_host\0".as_ptr()) as *const u8), (*(upg)).fw_length, (((*((*(upg)).func)).paramcfgoff).wrapping_add((((4 as i32)) as u32)))) };
        }
        return (0 as i32);
    }
    off = (*((*(upg)).func)).paramcfgoff;
    if (((0 as i32)) == (memcmp((((((((*(upg)).fw).wrapping_offset((off) as isize))) as *mut u8)) as *const core::ffi::c_void), ((b"IDE_\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64)))) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw in host is IDE version\n\0".as_ptr()) as *const u8), ((b"fts_param_ide_in_host\0".as_ptr()) as *const u8)) };
        }
        return (1 as i32);
    }
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw in host isn't IDE version\n\0".as_ptr()) as *const u8), ((b"fts_param_ide_in_host\0".as_ptr()) as *const u8)) };
    }
    return (0 as i32);
}

// source line 1495
unsafe extern "C" fn fts_param_ide_in_tp(mut val: *mut u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = fts_read_reg((((182 as i32)) as u8), val);
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:read IDE PARAM STATUS in tp fail\n\0".as_ptr()) as *const u8), ((b"fts_param_ide_in_tp\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    if (((((((*(val))) as i32)) != ((255 as i32)))) && ((((((((*(val))) as i32)) & ((128 as i32)))) == ((128 as i32))))) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw in tp is IDE version\n\0".as_ptr()) as *const u8), ((b"fts_param_ide_in_tp\0".as_ptr()) as *const u8)) };
        }
        return (1 as i32);
    }
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw in tp isn't IDE version\n\0".as_ptr()) as *const u8), ((b"fts_param_ide_in_tp\0".as_ptr()) as *const u8)) };
    }
    return (0 as i32);
}

// source line 1522
unsafe extern "C" fn fts_param_need_upgrade(mut upg: *mut fts_upgrade) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut val: u8 = (0 as u8);
    let mut ide_in_host: i32 = (0 as i32);
    let mut ide_in_tp: i32 = (0 as i32);
    let mut ver_in_host: u8 = (0 as u8);
    let mut ver_in_tp: u8 = (0 as u8);
    let mut fwvalid: bool = ((0 as i32)) != 0;
    fwvalid = fts_fwupg_check_fw_valid();
    if (!(fwvalid)) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw is invalid, upgrade app+param\n\0".as_ptr()) as *const u8), ((b"fts_param_need_upgrade\0".as_ptr()) as *const u8)) };
        }
        return (1 as i32);
    }
    ide_in_host = fts_param_ide_in_host(upg);
    if ((ide_in_host) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:fts_param_ide_in_host fail\n\0".as_ptr()) as *const u8), ((b"fts_param_need_upgrade\0".as_ptr()) as *const u8)) };
        }
        return ide_in_host;
    }
    ide_in_tp = fts_param_ide_in_tp((((&raw mut (val))) as *mut u8));
    if ((ide_in_tp) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:fts_param_ide_in_tp fail\n\0".as_ptr()) as *const u8), ((b"fts_param_need_upgrade\0".as_ptr()) as *const u8)) };
        }
        return ide_in_tp;
    }
    if (((((0 as i32)) == (ide_in_host))) && ((((0 as i32)) == (ide_in_tp)))) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw in host&tp are both no ide\n\0".as_ptr()) as *const u8), ((b"fts_param_need_upgrade\0".as_ptr()) as *const u8)) };
        }
        return (0 as i32);
    } else {
        if ((ide_in_host) != (ide_in_tp)) {
            {
                { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw in host&tp not equal, need upgrade app+param\n\0".as_ptr()) as *const u8), ((b"fts_param_need_upgrade\0".as_ptr()) as *const u8)) };
            }
            return (1 as i32);
        } else {
            if (((((1 as i32)) == (ide_in_host))) && ((((1 as i32)) == (ide_in_tp)))) {
                {
                    { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw in host&tp are both ide\n\0".as_ptr()) as *const u8), ((b"fts_param_need_upgrade\0".as_ptr()) as *const u8)) };
                }
                if ((((((val) as i32)) & ((127 as i32)))) != ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[FTS_TS/I]%s:param invalid, need upgrade param\n\0".as_ptr()) as *const u8), ((b"fts_param_need_upgrade\0".as_ptr()) as *const u8)) };
                    }
                    return (2 as i32);
                }
                ret = fts_param_get_ver_in_host(upg, (((&raw mut (ver_in_host))) as *mut u8));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:param version in host invalid\n\0".as_ptr()) as *const u8), ((b"fts_param_need_upgrade\0".as_ptr()) as *const u8)) };
                    }
                    return ret;
                }
                ret = fts_param_get_ver_in_tp((((&raw mut (ver_in_tp))) as *mut u8));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:get IDE param ver in tp fail\n\0".as_ptr()) as *const u8), ((b"fts_param_need_upgrade\0".as_ptr()) as *const u8)) };
                    }
                    return ret;
                }
                {
                    { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw paramcfg version in tp:%x, host:%x\n\0".as_ptr()) as *const u8), ((b"fts_param_need_upgrade\0".as_ptr()) as *const u8), ((ver_in_tp) as i32), ((ver_in_host) as i32)) };
                }
                if ((((ver_in_tp) as i32)) != (((ver_in_host) as i32))) {
                    return (2 as i32);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1585
unsafe extern "C" fn fts_fwupg_get_ver_in_tp(mut ver: *mut u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (ver)) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:ver is NULL\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_ver_in_tp\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = fts_read_reg((((166 as i32)) as u8), ver);
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:read fw ver from tp fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_ver_in_tp\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    return (0 as i32);
}

// source line 1603
unsafe extern "C" fn fts_fwupg_get_ver_in_host(mut upg: *mut fts_upgrade, mut ver: *mut u8) -> i32 {
    if (((((((!(!(upg).is_null()))) || ((!(!((*(upg)).func).is_null()))))) || ((!(!((*(upg)).fw).is_null()))))) || ((!(!(ver).is_null())))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:fts_data/upgrade/func/fw/ver is NULL\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_ver_in_host\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(upg)).fw_length) < ((*((*(upg)).func)).fwveroff)) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:fw len(0x%0x) < fw ver offset(0x%x)\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_ver_in_host\0".as_ptr()) as *const u8), (*(upg)).fw_length, (*((*(upg)).func)).fwveroff) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw version offset:0x%x\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_ver_in_host\0".as_ptr()) as *const u8), (*((*(upg)).func)).fwveroff) };
    }
    (*(ver)) = (*((*(upg)).fw).wrapping_offset(((*((*(upg)).func)).fwveroff) as isize));
    return (0 as i32);
}

// source line 1621
unsafe extern "C" fn fts_fwupg_need_upgrade(mut upg: *mut fts_upgrade) -> bool {
    let mut ret: i32 = (0 as i32);
    let mut fwvalid: bool = ((0 as i32)) != 0;
    let mut fw_ver_in_host: u8 = (0 as u8);
    let mut fw_ver_in_tp: u8 = (0 as u8);
    fwvalid = fts_fwupg_check_fw_valid();
    if fwvalid {
        ret = fts_fwupg_get_ver_in_host(upg, (((&raw mut (fw_ver_in_host))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:get fw ver in host fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_need_upgrade\0".as_ptr()) as *const u8)) };
            }
            return ((0 as i32)) != 0;
        }
        ret = fts_fwupg_get_ver_in_tp((((&raw mut (fw_ver_in_tp))) as *mut u8));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:get fw ver in tp fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_need_upgrade\0".as_ptr()) as *const u8)) };
            }
            return ((0 as i32)) != 0;
        }
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw version in tp:%x, host:%x\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_need_upgrade\0".as_ptr()) as *const u8), ((fw_ver_in_tp) as i32), ((fw_ver_in_host) as i32)) };
        }
        if ((((fw_ver_in_tp) as i32)) != (((fw_ver_in_host) as i32))) {
            return ((1 as i32)) != 0;
        }
    } else {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw invalid, need upgrade fw\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_need_upgrade\0".as_ptr()) as *const u8)) };
        }
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_fwupg_upgrade(mut upg: *mut fts_upgrade) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut upgrade_flag: bool = ((0 as i32)) != 0;
    let mut upgrade_count: i32 = (0 as i32);
    let mut ver: u8 = (0 as u8);
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw auto upgrade function\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_upgrade\0".as_ptr()) as *const u8)) };
    }
    if (((((core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_upgrade)) == (upg))) || ((((core::ptr::null_mut::<core::ffi::c_void>() as *mut upgrade_func)) == ((*(upg)).func)))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upg/upg->func is null\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_upgrade\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    upgrade_flag = fts_fwupg_need_upgrade(upg);
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw upgrade flag:%d\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_upgrade\0".as_ptr()) as *const u8), ((upgrade_flag) as i32)) };
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            { let __old = upgrade_count; let __nv = (__old).wrapping_add(1); upgrade_count = __nv; __old };
            if upgrade_flag {
                {
                    { {
}
_printk(((b"\x016[FTS_TS/I]%s:upgrade fw app(times:%d)\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_upgrade\0".as_ptr()) as *const u8), upgrade_count) };
                }
                if ((*((*(upg)).func)).upgrade).is_some() {
                    ret = (((*((*(upg)).func)).upgrade).unwrap_unchecked())((*(upg)).fw, (*(upg)).fw_length);
                    if ((ret) < ((0 as i32))) {
                        fts_fwupg_reset_in_boot();
                    } else {
                        fts_fwupg_get_ver_in_tp((((&raw mut (ver))) as *mut u8));
                        {
                            { {
}
_printk(((b"\x016[FTS_TS/I]%s:success upgrade to fw version %02x\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_upgrade\0".as_ptr()) as *const u8), ((ver) as i32)) };
                        }
                        break '__kf_loop_1;
                    }
                } else {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:upgrade func/upgrade is null, return immediately\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_upgrade\0".as_ptr()) as *const u8)) };
                    }
                    ret = ((61 as i32)).wrapping_neg();
                    break '__kf_loop_1;
                }
            } else {
                if ((*((*(upg)).func)).param_upgrade).is_some() {
                    ret = fts_param_need_upgrade(upg);
                    if ((ret) <= ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[FTS_TS/I]%s:param don't need upgrade\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_upgrade\0".as_ptr()) as *const u8)) };
                        }
                        break '__kf_loop_1;
                    } else {
                        if (((1 as i32)) == (ret)) {
                            {
                                { {
}
_printk(((b"\x016[FTS_TS/I]%s:force upgrade fw app(times:%d)\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_upgrade\0".as_ptr()) as *const u8), upgrade_count) };
                            }
                            if ((*((*(upg)).func)).upgrade).is_some() {
                                ret = (((*((*(upg)).func)).upgrade).unwrap_unchecked())((*(upg)).fw, (*(upg)).fw_length);
                                if ((ret) < ((0 as i32))) {
                                    fts_fwupg_reset_in_boot();
                                } else {
                                    break '__kf_loop_1;
                                }
                            }
                        } else {
                            if (((2 as i32)) == (ret)) {
                                {
                                    { {
}
_printk(((b"\x016[FTS_TS/I]%s:upgrade param area(times:%d)\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_upgrade\0".as_ptr()) as *const u8), upgrade_count) };
                                }
                                ret = (((*((*(upg)).func)).param_upgrade).unwrap_unchecked())((*(upg)).fw, (*(upg)).fw_length);
                                if ((ret) < ((0 as i32))) {
                                    fts_fwupg_reset_in_boot();
                                } else {
                                    fts_param_get_ver_in_tp((((&raw mut (ver))) as *mut u8));
                                    {
                                        { {
}
_printk(((b"\x016[FTS_TS/I]%s:success upgrade to fw param version %02x\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_upgrade\0".as_ptr()) as *const u8), ((ver) as i32)) };
                                    }
                                    break '__kf_loop_1;
                                }
                            } else {
                                break '__kf_loop_1;
                            }
                        }
                    }
                } else {
                    break '__kf_loop_1;
                }
            }
        }
        if !(((upgrade_count) < ((2 as i32)))) { break '__kf_loop_1; }
    }
    return ret;
}

// source line 1740
unsafe extern "C" fn fts_fwupg_auto_upgrade(mut upg: *mut fts_upgrade) {
    let mut ret: i32 = (0 as i32);
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:********************FTS enter upgrade********************\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_auto_upgrade\0".as_ptr()) as *const u8)) };
    }
    if (((!(!(upg).is_null()))) || ((!(!((*(upg)).ts_data).is_null())))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upg/ts_data is null\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_auto_upgrade\0".as_ptr()) as *const u8)) };
        }
        return;
    }
    ret = fts_fwupg_upgrade(upg);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[FTS_TS/E]%s:**********tp fw(app/param) upgrade failed**********\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_auto_upgrade\0".as_ptr()) as *const u8)) };
    } else {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:**********tp fw(app/param) no upgrade/upgrade success**********\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_auto_upgrade\0".as_ptr()) as *const u8)) };
    }
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:********************FTS exit upgrade********************\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_auto_upgrade\0".as_ptr()) as *const u8)) };
    }
}

// source line 1767
unsafe extern "C" fn fts_fwupg_get_vendorid(mut upg: *mut fts_upgrade, mut vid: *mut i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut fwvalid: bool = ((0 as i32)) != 0;
    let mut vendor_id: u8 = (0 as u8);
    let mut module_id: u8 = (0 as u8);
    let mut fwcfg_addr: u32 = (0 as u32);
    let mut cmd: u8 = (0 as u8);
    let mut cfgbuf: [u8; 32] = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:read vendor id from tp\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_vendorid\0".as_ptr()) as *const u8)) };
    }
    if (((((((!(!(upg).is_null()))) || ((!(!((*(upg)).func).is_null()))))) || ((!(!((*(upg)).ts_data).is_null()))))) || ((!(!(vid).is_null())))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upgrade/func/ts_data/vid is null\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_vendorid\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    fwvalid = fts_fwupg_check_fw_valid();
    if fwvalid {
        ret = fts_read_reg((((168 as i32)) as u8), (((&raw mut (vendor_id))) as *mut u8));
        if ((*((*(upg)).ts_data)).ic_info).is_incell {
            ret = fts_read_reg((((227 as i32)) as u8), (((&raw mut (module_id))) as *mut u8));
        }
    } else {
        if (((*((*(upg)).func)).upgspec_version) >= ((256 as i32))) {
            cmd = (((168 as i32)) as u8);
            ret = fts_read((((&raw mut (cmd))) as *mut u8), (((1 as i32)) as u32), (((&raw mut (cfgbuf))) as *mut u8), (((32 as i32)) as u32));
        } else {
            fwcfg_addr = (*((*(upg)).func)).fwcfgoff;
            ret = fts_flash_read(fwcfg_addr, (((&raw mut (cfgbuf))) as *mut u8), (((32 as i32)) as u32));
        }
        if (((((((*((((&raw mut (cfgbuf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)).wrapping_add((((*((((&raw mut (cfgbuf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)))) == ((255 as i32))) {
            vendor_id = (*((((&raw mut (cfgbuf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize));
        }
        if ((*((*(upg)).ts_data)).ic_info).is_incell {
            if (((((((*((((&raw mut (cfgbuf))) as *mut u8)).wrapping_offset(((30 as i32)) as isize))) as i32)).wrapping_add((((*((((&raw mut (cfgbuf))) as *mut u8)).wrapping_offset(((31 as i32)) as isize))) as i32)))) == ((255 as i32))) {
                module_id = (*((((&raw mut (cfgbuf))) as *mut u8)).wrapping_offset(((30 as i32)) as isize));
            }
        }
    }
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:fail to get vendor id from tp\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_vendorid\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    (*(vid)) = ((((((module_id) as i32)) << (((8 as i32)) as u32))).wrapping_add(((vendor_id) as i32)));
    return (0 as i32);
}

// source line 1816
unsafe extern "C" fn fts_fwupg_get_module_info(mut upg: *mut fts_upgrade) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut info: *mut upgrade_module = (((((((&raw mut (module_list))) as *mut upgrade_module)).wrapping_offset(((0 as i32)) as isize))) as *mut upgrade_module);
    if (((!(!(upg).is_null()))) || ((!(!((*(upg)).ts_data).is_null())))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upg/ts_data is null\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_module_info\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        ret = fts_fwupg_get_vendorid(upg, (((&raw mut (*(upg)).module_id)) as *mut i32));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:get vendor id failed\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_module_info\0".as_ptr()) as *const u8)) };
            }
            return ret;
        }
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:module id:%04x\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_module_info\0".as_ptr()) as *const u8), (*(upg)).module_id) };
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                info = (((((((&raw mut (module_list))) as *mut upgrade_module)).wrapping_offset((i) as isize))) as *mut upgrade_module);
                if (((*(upg)).module_id) == ((*(info)).id)) {
                    {
                        { {
}
_printk(((b"\x016[FTS_TS/I]%s:module id match, get module info pass\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_module_info\0".as_ptr()) as *const u8)) };
                    }
                    break '__kf_loop_1;
                }
            }
        }
        if ((i) >= ((2 as i32))) {
            info = (((((((&raw mut (module_list))) as *mut upgrade_module)).wrapping_offset(((0 as i32)) as isize))) as *mut upgrade_module);
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:no module id match, default to use first module\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_module_info\0".as_ptr()) as *const u8)) };
            }
        }
    }
    (*(upg)).module_info = info;
    return (0 as i32);
}

// source line 1852
unsafe extern "C" fn fts_get_fw_file_via_request_firmware(mut upg: *mut fts_upgrade) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut fw: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut tmpbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut fwname: [u8; 128] = { let mut __init: [u8; 128] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (((((!(!(upg).is_null()))) || ((!(!((*(upg)).ts_data).is_null()))))) || ((!(!((*((*(upg)).ts_data)).dev).is_null())))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upg/ts_data/dev is null\n\0".as_ptr()) as *const u8), ((b"fts_get_fw_file_via_request_firmware\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((*((*(upg)).ts_data)).pdata)).r#type) == ((((911791240 as i32)) as u32))) {
        snprintf((((&raw mut (fwname))) as *mut u8), (((128 as i32)) as u64), ((b"%s%s_ft3658.bin\0".as_ptr()) as *const u8), ((b"focaltech_ts_fw_\0".as_ptr()) as *mut u8), (((&raw mut (*((*(upg)).module_info)).vendor_name)) as *mut u8));
    } else {
        snprintf((((&raw mut (fwname))) as *mut u8), (((128 as i32)) as u64), ((b"%s%s.bin\0".as_ptr()) as *const u8), ((b"focaltech_ts_fw_\0".as_ptr()) as *mut u8), (((&raw mut (*((*(upg)).module_info)).vendor_name)) as *mut u8));
    }
    ret = request_firmware((((&raw mut (fw))) as *mut *const firmware), (((((&raw mut (fwname))) as *mut u8)) as *const u8), (*((*(upg)).ts_data)).dev);
    if ((ret) == ((0 as i32))) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:firmware(%s) request successfully\n\0".as_ptr()) as *const u8), ((b"fts_get_fw_file_via_request_firmware\0".as_ptr()) as *const u8), (((&raw mut (fwname))) as *mut u8)) };
        }
        tmpbuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof((*(fw)).size);
    {
    }
} else {
    _res = vmalloc_noprof((*(fw)).size);
}
_res } }) as *mut u8);
        if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (tmpbuf)) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:fw buffer vmalloc fail\n\0".as_ptr()) as *const u8), ((b"fts_get_fw_file_via_request_firmware\0".as_ptr()) as *const u8)) };
            }
            ret = ((12 as i32)).wrapping_neg();
        } else {
            memcpy(((tmpbuf) as *mut core::ffi::c_void), (((*(fw)).data) as *const core::ffi::c_void), (*(fw)).size);
            (*(upg)).fw = tmpbuf;
            (*(upg)).fw_length = (((*(fw)).size) as u32);
            (*(upg)).fw_from_request = ((1 as i32)) != 0;
        }
    } else {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:firmware(%s) request fail,ret=%d\n\0".as_ptr()) as *const u8), ((b"fts_get_fw_file_via_request_firmware\0".as_ptr()) as *const u8), (((&raw mut (fwname))) as *mut u8), ret) };
        }
    }
    if ((fw) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const firmware))) {
        release_firmware(fw);
        fw = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    }
    return ret;
}

// source line 1898
unsafe extern "C" fn fts_get_fw_file_via_i(mut upg: *mut fts_upgrade) -> i32 {
    (*(upg)).fw = (*((*(upg)).module_info)).fw_file;
    (*(upg)).fw_length = (*((*(upg)).module_info)).fw_len;
    (*(upg)).fw_from_request = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 1924
unsafe extern "C" fn fts_fwupg_get_fw_file(mut upg: *mut fts_upgrade) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut get_fw_i_flag: bool = ((0 as i32)) != 0;
    if (((!(!(upg).is_null()))) || ((!(!((*(upg)).ts_data).is_null())))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upg/ts_data is null\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_fw_file\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = fts_fwupg_get_module_info(upg);
    if ((((ret) < ((0 as i32)))) || ((!(!((*(upg)).module_info).is_null())))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:get module info fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_fw_file\0".as_ptr()) as *const u8)) };
        }
        return ret;
    }
    {
        ret = fts_get_fw_file_via_request_firmware(upg);
        if ((ret) != ((0 as i32))) {
            get_fw_i_flag = ((1 as i32)) != 0;
        }
    }
    if get_fw_i_flag {
        ret = fts_get_fw_file_via_i(upg);
    }
    (*(upg)).lic = (*(upg)).fw;
    (*(upg)).lic_length = (*(upg)).fw_length;
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:upgrade fw file len:%d\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_fw_file\0".as_ptr()) as *const u8), (*(upg)).fw_length) };
    }
    if (((((*(upg)).fw_length) < ((((288 as i32)) as u32)))) || ((((*(upg)).fw_length) > ((((131072 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:fw file len(%d) fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_get_fw_file\0".as_ptr()) as *const u8), (*(upg)).fw_length) };
        }
        return ((61 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 1967
unsafe extern "C" fn fts_fwupg_init_ic_detail(mut upg: *mut fts_upgrade) {
    if ((((!(upg).is_null()) && (!((*(upg)).func).is_null()))) && (((*((*(upg)).func)).init).is_some())) {
        (((*((*(upg)).func)).init).unwrap_unchecked())((*(upg)).fw, (*(upg)).fw_length);
    }
}

// source line 1983
unsafe extern "C" fn fts_fwupg_work(mut work: *mut work_struct) {
    let mut ret: i32 = (0 as i32);
    let mut upg: *mut fts_upgrade = fwupgrade;
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw upgrade work function\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_work\0".as_ptr()) as *const u8)) };
    }
    if (((!(!(upg).is_null()))) || ((!(!((*(upg)).ts_data).is_null())))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:upg/ts_data is null\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_work\0".as_ptr()) as *const u8)) };
        }
        return;
    }
    (*((*(upg)).ts_data)).fw_loading = ((1 as i32)) != 0;
    fts_irq_disable();
    ret = fts_fwupg_get_fw_file(upg);
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:get file fail, can't upgrade\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_work\0".as_ptr()) as *const u8)) };
        }
    } else {
        fts_fwupg_init_ic_detail(upg);
        fts_fwupg_auto_upgrade(upg);
    }
    fts_irq_enable();
    (*((*(upg)).ts_data)).fw_loading = ((0 as i32)) != 0;
}

// source line 2023
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_fwupg_init(mut ts_data: *mut fts_ts_data) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut ic_stype: i32 = (0 as i32);
    let mut func: *mut upgrade_func = (*((((&raw mut (upgrade_func_list))) as *mut *mut upgrade_func)).wrapping_offset(((0 as i32)) as isize));
    let mut func_count: i32 = (((3 as u64)) as i32);
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:fw upgrade init function\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_init\0".as_ptr()) as *const u8)) };
    }
    if (((!(!(ts_data).is_null()))) || ((!(!((*(ts_data)).ts_workqueue).is_null())))) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:ts_data/workqueue is NULL, can't run upgrade function\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_init\0".as_ptr()) as *const u8)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((0 as i32)) == (func_count)) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:no upgrade function in tp driver\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_init\0".as_ptr()) as *const u8)) };
        }
        return ((61 as i32)).wrapping_neg();
    }
    fwupgrade = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fts_upgrade);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_upgrade)) == (fwupgrade)) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:malloc memory for upgrade fail\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_init\0".as_ptr()) as *const u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    ic_stype = (((((*(ts_data)).ic_info).ids).r#type) as i32);
    if (((1 as i32)) == (func_count)) {
        (*(fwupgrade)).func = func;
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (func_count))) { break '__kf_loop_1; }
                func = (*((((&raw mut (upgrade_func_list))) as *mut *mut upgrade_func)).wrapping_offset((i) as isize));
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((4 as i32)))) { break '__kf_loop_2; }
                        if (((0 as u64)) == ((*((((&raw mut (*(func)).ctype)) as *mut u64)).wrapping_offset((j) as isize)))) {
                            break '__kf_loop_2;
                        } else {
                            if (((*((((&raw mut (*(func)).ctype)) as *mut u64)).wrapping_offset((j) as isize))) == (((ic_stype) as u64))) {
                                {
                                    { {
}
_printk(((b"\x016[FTS_TS/I]%s:match upgrade function,type:%x\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_init\0".as_ptr()) as *const u8), (((*((((&raw mut (*(func)).ctype)) as *mut u64)).wrapping_offset((j) as isize))) as i32)) };
                                }
                                (*(fwupgrade)).func = func;
                            }
                        }
                    }
                }
            }
        }
    }
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut upgrade_func)) == ((*(fwupgrade)).func)) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:no upgrade function match, can't upgrade\n\0".as_ptr()) as *const u8), ((b"fts_fwupg_init\0".as_ptr()) as *const u8)) };
        }
        kfree(((fwupgrade) as *const core::ffi::c_void));
        fwupgrade = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_upgrade);
        return ((61 as i32)).wrapping_neg();
    }
    (*(fwupgrade)).ts_data = ts_data;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(ts_data)).fwupg_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(ts_data)).fwupg_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(ts_data)).fwupg_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(ts_data)).fwupg_work)) as *mut work_struct))).func = Some(fts_fwupg_work);
        }
    }
    queue_work((*(ts_data)).ts_workqueue, (((&raw mut (*(ts_data)).fwupg_work)) as *mut work_struct));
    return (0 as i32);
}

// source line 2080
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_fwupg_exit(mut ts_data: *mut fts_ts_data) -> i32 {
    if !(fwupgrade).is_null() {
        if (*(fwupgrade)).fw_from_request {
            vfree((((*(fwupgrade)).fw) as *const core::ffi::c_void));
            (*(fwupgrade)).fw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        kfree(((fwupgrade) as *const core::ffi::c_void));
        fwupgrade = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_upgrade);
    }
    return (0 as i32);
}

