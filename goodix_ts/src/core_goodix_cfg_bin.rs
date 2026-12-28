// ===========================================================================
// LAYER 1: Module Core Logic — goodix_cfg_bin
// Source: qcom/opensource/touch-drivers/goodix_berlin_driver/goodix_cfg_bin.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 107
unsafe extern "C" fn goodix_read_cfg_bin(mut dev: *mut device, mut cfg_name: *const u8, mut cfg_bin: *mut goodix_cfg_bin) -> i32 {
    let mut firmware: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut ret: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
        retry = (3 as i32);
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] cfg_bin_name:%s\n\0".as_ptr()) as *const u8), ((b"goodix_read_cfg_bin\0".as_ptr()) as *const u8), (114 as i32), cfg_name) };
        '__kf_loop_1: while ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
            ret = request_firmware((((&raw mut (firmware))) as *mut *const firmware), cfg_name, dev);
            if (!((ret) != 0)) {
                break '__kf_loop_1;
            }
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get cfg bin retry:[%d]\n\0".as_ptr()) as *const u8), ((b"goodix_read_cfg_bin\0".as_ptr()) as *const u8), (120 as i32), (((3 as i32)).wrapping_sub(retry))) };
            msleep((((200 as i32)) as u32));
        }
        if ((retry) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed get cfg bin[%s] error:%d\n\0".as_ptr()) as *const u8), ((b"goodix_read_cfg_bin\0".as_ptr()) as *const u8), (124 as i32), cfg_name, ret) };
            return ret;
        }
        if (((*(firmware)).size) <= ((0 as u64))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] request_firmware, cfg_bin length ERROR,len:%zu\n\0".as_ptr()) as *const u8), ((b"goodix_read_cfg_bin\0".as_ptr()) as *const u8), (130 as i32), (*(firmware)).size) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*(cfg_bin)).bin_data_len = (((*(firmware)).size) as u32);
        (*(cfg_bin)).bin_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((*(cfg_bin)).bin_data_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((*(cfg_bin)).bin_data_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!((*(cfg_bin)).bin_data).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        memcpy((((*(cfg_bin)).bin_data) as *mut core::ffi::c_void), (((*(firmware)).data) as *const core::ffi::c_void), (((*(cfg_bin)).bin_data_len) as u64));
    } // label: exit
    release_firmware(firmware);
    return ret;
    0 as i32
}

// source line 149
unsafe extern "C" fn goodix_parse_cfg_bin(mut cfg_bin: *mut goodix_cfg_bin) -> i32 {
    let mut offset1: u16 = 0 as u16;
    let mut offset2: u16 = 0 as u16;
    let mut checksum: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        if (((((*(cfg_bin)).bin_data_len) as u64)) < ((10u64))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Invalid cfg_bin size:%d\n\0".as_ptr()) as *const u8), ((b"goodix_parse_cfg_bin\0".as_ptr()) as *const u8), (157 as i32), (*(cfg_bin)).bin_data_len) };
            return ((22 as i32)).wrapping_neg();
        }
        memcpy((((((&raw mut (*(cfg_bin)).head)) as *mut goodix_cfg_bin_head)) as *mut core::ffi::c_void), (((*(cfg_bin)).bin_data) as *const core::ffi::c_void), (10u64));
        goodix_cfg_bin_head::__fld_set_bin_len((((&raw mut (*(cfg_bin)).head)) as *mut goodix_cfg_bin_head), goodix_cfg_bin_head::__fld_get_bin_len((((&raw mut (*(cfg_bin)).head)) as *const goodix_cfg_bin_head)));
        if (((*(cfg_bin)).bin_data_len) != (goodix_cfg_bin_head::__fld_get_bin_len((((&raw mut (*(cfg_bin)).head)) as *const goodix_cfg_bin_head)))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] cfg_bin len check failed,%d != %d\n\0".as_ptr()) as *const u8), ((b"goodix_parse_cfg_bin\0".as_ptr()) as *const u8), (168 as i32), goodix_cfg_bin_head::__fld_get_bin_len((((&raw mut (*(cfg_bin)).head)) as *const goodix_cfg_bin_head)), (*(cfg_bin)).bin_data_len) };
            return ((22 as i32)).wrapping_neg();
        }
        checksum = (0 as u8);
        {
            i = (5 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cfg_bin)).bin_data_len))) { break '__kf_loop_1; }
                { let __old = checksum; let __nv = __old.wrapping_add((((((*((*(cfg_bin)).bin_data).wrapping_offset((i) as isize))) as i32)) as u8)); checksum = __nv; __nv };
            }
        }
        if ((((checksum) as i32)) != (((((*(cfg_bin)).head).checksum) as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] cfg_bin checksum check filed 0x%02x != 0x%02x\n\0".as_ptr()) as *const u8), ((b"goodix_parse_cfg_bin\0".as_ptr()) as *const u8), (179 as i32), ((((*(cfg_bin)).head).checksum) as i32), ((checksum) as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        (*(cfg_bin)).cfg_pkgs = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((144u64)).wrapping_mul(((((*(cfg_bin)).head).pkg_num) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((144u64)).wrapping_mul(((((*(cfg_bin)).head).pkg_num) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut goodix_cfg_package);
        if (!(!((*(cfg_bin)).cfg_pkgs).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((((*(cfg_bin)).head).pkg_num) as i32)))) { break '__kf_loop_2; }
                if ((i) == (((((((*(cfg_bin)).head).pkg_num) as i32)).wrapping_sub((1 as i32))))) {
                    offset1 = (((((((*((*(cfg_bin)).bin_data).wrapping_offset(((((16 as u64)).wrapping_add(((((i).wrapping_mul((2 as i32)))) as u64)))) as isize))) as i32)).wrapping_add((((((*((*(cfg_bin)).bin_data).wrapping_offset(((((((16 as u64)).wrapping_add(((((i).wrapping_mul((2 as i32)))) as u64)))).wrapping_add((((1 as i32)) as u64)))) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16);
                    ((*((*(cfg_bin)).cfg_pkgs).wrapping_offset((i) as isize))).pkg_len = (((*(cfg_bin)).bin_data_len).wrapping_sub(((offset1) as u32)));
                } else {
                    offset1 = (((((((*((*(cfg_bin)).bin_data).wrapping_offset(((((16 as u64)).wrapping_add(((((i).wrapping_mul((2 as i32)))) as u64)))) as isize))) as i32)).wrapping_add((((((*((*(cfg_bin)).bin_data).wrapping_offset(((((((16 as u64)).wrapping_add(((((i).wrapping_mul((2 as i32)))) as u64)))).wrapping_add((((1 as i32)) as u64)))) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16);
                    offset2 = (((((((*((*(cfg_bin)).bin_data).wrapping_offset(((((((16 as u64)).wrapping_add(((((i).wrapping_mul((2 as i32)))) as u64)))).wrapping_add((((2 as i32)) as u64)))) as isize))) as i32)).wrapping_add((((((*((*(cfg_bin)).bin_data).wrapping_offset(((((((16 as u64)).wrapping_add(((((i).wrapping_mul((2 as i32)))) as u64)))).wrapping_add((((3 as i32)) as u64)))) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16);
                    if ((((offset2) as i32)) <= (((offset1) as i32))) {
                        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] offset error,pkg:%d, offset1:%d, offset2:%d\n\0".as_ptr()) as *const u8), ((b"goodix_parse_cfg_bin\0".as_ptr()) as *const u8), (213 as i32), i, ((offset1) as i32), ((offset2) as i32)) };
                        break '__lbl_exit;
                    }
                    ((*((*(cfg_bin)).cfg_pkgs).wrapping_offset((i) as isize))).pkg_len = ((((((offset2) as i32)).wrapping_sub(((offset1) as i32)))) as u32);
                }
                memcpy((((((&raw mut ((*((*(cfg_bin)).cfg_pkgs).wrapping_offset((i) as isize))).cnst_info)) as *mut goodix_cfg_pkg_const_info)) as *mut core::ffi::c_void), (((((((*(cfg_bin)).bin_data).wrapping_offset((offset1) as isize))) as *mut u8)) as *const core::ffi::c_void), (56u64));
                memcpy((((((&raw mut ((*((*(cfg_bin)).cfg_pkgs).wrapping_offset((i) as isize))).reg_info)) as *mut goodix_cfg_pkg_reg_info)) as *mut core::ffi::c_void), (((((((*(cfg_bin)).bin_data).wrapping_offset((((((offset1) as u64)).wrapping_add((56u64)))) as isize))) as *mut u8)) as *const core::ffi::c_void), (65u64));
                ((*((*(cfg_bin)).cfg_pkgs).wrapping_offset((i) as isize))).cfg = (((((((*(cfg_bin)).bin_data).wrapping_offset((((((offset1) as u64)).wrapping_add((121 as u64)))) as isize))) as *mut u8)) as *const u8);
            }
        }
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Driver bin info: ver %s, len %d, pkgs %d\n\0".as_ptr()) as *const u8), ((b"goodix_parse_cfg_bin\0".as_ptr()) as *const u8), (235 as i32), (((&raw mut ((*(cfg_bin)).head).bin_version)) as *mut u8), goodix_cfg_bin_head::__fld_get_bin_len((((&raw mut (*(cfg_bin)).head)) as *const goodix_cfg_bin_head)), ((((*(cfg_bin)).head).pkg_num) as i32)) };
        return (0 as i32);
    } // label: exit
    kfree((((*(cfg_bin)).cfg_pkgs) as *const core::ffi::c_void));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 243
unsafe extern "C" fn goodix_get_reg_and_cfg(mut cd: *mut goodix_ts_core, mut sensor_id: u8, mut cfg_bin: *mut goodix_cfg_bin) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut cfg_type: u8 = 0 as u8;
    let mut cfg_len: u32 = 0 as u32;
    let mut cfg_pkg: *mut goodix_cfg_package = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_cfg_package);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_out: {
        if (((!((((*(cfg_bin)).head).pkg_num) != 0))) || ((!(!((*(cfg_bin)).cfg_pkgs).is_null())))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] there is none cfg package, pkg_num:%d\n\0".as_ptr()) as *const u8), ((b"goodix_get_reg_and_cfg\0".as_ptr()) as *const u8), (253 as i32), ((((*(cfg_bin)).head).pkg_num) as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((((*(cfg_bin)).head).pkg_num) as i32)))) { break '__kf_loop_1; }
                cfg_pkg = (((((*(cfg_bin)).cfg_pkgs).wrapping_offset((i) as isize))) as *mut goodix_cfg_package);
                if ((((sensor_id) as i32)) != (((((*(cfg_pkg)).cnst_info).sensor_id) as i32))) {
                    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] pkg:%d, sensor id contrast FAILED, bin %d != %d\n\0".as_ptr()) as *const u8), ((b"goodix_get_reg_and_cfg\0".as_ptr()) as *const u8), (262 as i32), i, ((((*(cfg_pkg)).cnst_info).sensor_id) as i32), ((sensor_id) as i32)) };
                    continue '__kf_loop_1;
                }
                cfg_type = ((*(cfg_pkg)).cnst_info).cfg_type;
                if ((((cfg_type) as i32)) >= ((8 as i32))) {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] usupported config type %d\n\0".as_ptr()) as *const u8), ((b"goodix_get_reg_and_cfg\0".as_ptr()) as *const u8), (268 as i32), ((((*(cfg_pkg)).cnst_info).cfg_type) as i32)) };
                    break '__lbl_err_out;
                }
                cfg_len = (((((((((*(cfg_pkg)).pkg_len) as u64)).wrapping_sub((56u64)))).wrapping_sub((65u64)))) as u32);
                if ((cfg_len) > ((((4096 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] config len exceed limit %d > %d\n\0".as_ptr()) as *const u8), ((b"goodix_get_reg_and_cfg\0".as_ptr()) as *const u8), (276 as i32), cfg_len, (4096 as i32)) };
                    break '__lbl_err_out;
                }
                if !((*((((&raw mut (*(cd)).ic_configs)) as *mut *mut goodix_ic_config)).wrapping_offset((cfg_type) as isize))).is_null() {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] found same type config twice for sensor id %d, skiped\n\0".as_ptr()) as *const u8), ((b"goodix_get_reg_and_cfg\0".as_ptr()) as *const u8), (281 as i32), ((sensor_id) as i32)) };
                    continue '__kf_loop_1;
                }
                (*((((&raw mut (*(cd)).ic_configs)) as *mut *mut goodix_ic_config)).wrapping_offset((cfg_type) as isize)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4100u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4100u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut goodix_ic_config);
                if (!(!((*((((&raw mut (*(cd)).ic_configs)) as *mut *mut goodix_ic_config)).wrapping_offset((cfg_type) as isize))).is_null())) {
                    break '__lbl_err_out;
                }
                (*((*((((&raw mut (*(cd)).ic_configs)) as *mut *mut goodix_ic_config)).wrapping_offset((cfg_type) as isize)))).len = ((cfg_len) as i32);
                memcpy((((((&raw mut (*((*((((&raw mut (*(cd)).ic_configs)) as *mut *mut goodix_ic_config)).wrapping_offset((cfg_type) as isize)))).data)) as *mut u8)) as *mut core::ffi::c_void), (((*(cfg_pkg)).cfg) as *const core::ffi::c_void), ((cfg_len) as u64));
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get config type %d, len %d, for sensor id %d\n\0".as_ptr()) as *const u8), ((b"goodix_get_reg_and_cfg\0".as_ptr()) as *const u8), (292 as i32), ((cfg_type) as i32), cfg_len, ((sensor_id) as i32)) };
            }
        }
        return (0 as i32);
    } // label: err_out
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
            kfree((((*((((&raw mut (*(cd)).ic_configs)) as *mut *mut goodix_ic_config)).wrapping_offset((i) as isize))) as *const core::ffi::c_void));
            (*((((&raw mut (*(cd)).ic_configs)) as *mut *mut goodix_ic_config)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ic_config);
        }
    }
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 305
unsafe extern "C" fn goodix_get_config_data(mut cd: *mut goodix_ts_core, mut sensor_id: u8) -> i32 {
    let mut cfg_bin: goodix_cfg_bin = core::mem::zeroed::<goodix_cfg_bin>();
    let mut cfg_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    '__lbl_err_out: {
        cfg_bin = { let mut __init: goodix_cfg_bin = core::mem::zeroed();
__init.bin_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
        cfg_name = (((&raw mut ((*(cd)).board_data).cfg_bin_name)) as *mut u8);
        ret = goodix_read_cfg_bin((((&raw mut (*((*(cd)).pdev)).dev)) as *mut device), ((cfg_name) as *const u8), (((&raw mut (cfg_bin))) as *mut goodix_cfg_bin));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed get valid config bin data\n\0".as_ptr()) as *const u8), ((b"goodix_get_config_data\0".as_ptr()) as *const u8), (314 as i32)) };
            return ret;
        }
        ret = goodix_parse_cfg_bin((((&raw mut (cfg_bin))) as *mut goodix_cfg_bin));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed parse cfg bin\n\0".as_ptr()) as *const u8), ((b"goodix_get_config_data\0".as_ptr()) as *const u8), (321 as i32)) };
            break '__lbl_err_out;
        }
        ret = goodix_get_reg_and_cfg(cd, sensor_id, (((&raw mut (cfg_bin))) as *mut goodix_cfg_bin));
        if (!((ret) != 0)) {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] success get reg and cfg info from cfg bin\n\0".as_ptr()) as *const u8), ((b"goodix_get_config_data\0".as_ptr()) as *const u8), (328 as i32)) };
        } else {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed get cfg and reg info, update fw then retry\n\0".as_ptr()) as *const u8), ((b"goodix_get_config_data\0".as_ptr()) as *const u8), (330 as i32)) };
        }
        kfree((((cfg_bin).cfg_pkgs) as *const core::ffi::c_void));
    } // label: err_out
    kfree((((cfg_bin).bin_data) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_get_config_proc(mut cd: *mut goodix_ts_core) -> i32 {
    return goodix_get_config_data(cd, ((*(cd)).fw_version).sensor_id);
}

