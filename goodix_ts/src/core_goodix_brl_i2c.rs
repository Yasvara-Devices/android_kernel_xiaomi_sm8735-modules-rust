// ===========================================================================
// LAYER 1: Module Core Logic — goodix_brl_i2c
// Source: qcom/opensource/touch-drivers/goodix_berlin_driver/goodix_brl_i2c.c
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
    pub static mut goodix_pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    #[unsafe(no_mangle)]
    pub static mut goodix_i2c_bus: goodix_bus_interface = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static i2c_matchs: [of_device_id; 4] = unsafe { { let mut __init: [of_device_id; 4] = core::mem::zeroed();
__init[0].compatible[0] = 103u8;
__init[0].compatible[1] = 111u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 100u8;
__init[0].compatible[4] = 105u8;
__init[0].compatible[5] = 120u8;
__init[0].compatible[6] = 44u8;
__init[0].compatible[7] = 103u8;
__init[0].compatible[8] = 116u8;
__init[0].compatible[9] = 57u8;
__init[0].compatible[10] = 56u8;
__init[0].compatible[11] = 57u8;
__init[0].compatible[12] = 55u8;
__init[1].compatible[0] = 103u8;
__init[1].compatible[1] = 111u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 100u8;
__init[1].compatible[4] = 105u8;
__init[1].compatible[5] = 120u8;
__init[1].compatible[6] = 44u8;
__init[1].compatible[7] = 103u8;
__init[1].compatible[8] = 116u8;
__init[1].compatible[9] = 57u8;
__init[1].compatible[10] = 57u8;
__init[1].compatible[11] = 54u8;
__init[1].compatible[12] = 54u8;
__init[2].compatible[0] = 103u8;
__init[2].compatible[1] = 111u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 100u8;
__init[2].compatible[4] = 105u8;
__init[2].compatible[5] = 120u8;
__init[2].compatible[6] = 44u8;
__init[2].compatible[7] = 103u8;
__init[2].compatible[8] = 116u8;
__init[2].compatible[9] = 57u8;
__init[2].compatible[10] = 57u8;
__init[2].compatible[11] = 49u8;
__init[2].compatible[12] = 54u8;
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static i2c_id_table: [i2c_device_id; 2] = unsafe { { let mut __init: [i2c_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 103u8;
__init[0].name[1] = 116u8;
__init[0].name[2] = 120u8;
__init[0].name[3] = 56u8;
__init[0].name[4] = 95u8;
__init[0].name[5] = 105u8;
__init[0].name[6] = 50u8;
__init[0].name[7] = 99u8;
__init[0].driver_data = (0 as u64);
__init } };
    pub static mut goodix_i2c_driver: i2c_driver = unsafe { { let mut __init: i2c_driver = core::mem::zeroed();
__init.driver.name = ((b"gtx8_i2c\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (i2c_matchs))) as *const of_device_id);
__init.probe = Some(goodix_i2c_probe);
__init.remove = Some(goodix_i2c_remove);
__init.id_table = (((&raw const (i2c_id_table))) as *const i2c_device_id);
__init } };
}
use __globals::goodix_pdev;
pub use __globals::goodix_i2c_bus;
use __globals::i2c_matchs;
use __globals::i2c_id_table;
use __globals::goodix_i2c_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_goodix_ts__of__i2c_matchs\n.set __mod_device_table__kmod_goodix_ts__of__i2c_matchs, i2c_matchs\n.type __mod_device_table__kmod_goodix_ts__of__i2c_matchs, %object\n.size __mod_device_table__kmod_goodix_ts__of__i2c_matchs, 800");
core::arch::global_asm!(".globl __mod_device_table__kmod_goodix_ts__i2c__i2c_id_table\n.set __mod_device_table__kmod_goodix_ts__i2c__i2c_id_table, i2c_id_table\n.type __mod_device_table__kmod_goodix_ts__i2c__i2c_id_table, %object\n.size __mod_device_table__kmod_goodix_ts__i2c__i2c_id_table, 64");

// source line 32
unsafe extern "C" fn goodix_i2c_read(mut dev: *mut device, mut reg: u32, mut data: *mut u8, mut len: u32) -> i32 {
    let mut client: *mut i2c_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client);
    let mut transfer_length: u32 = 0 as u32;
    let mut pos: u32 = 0 as u32;
    let mut address: u32 = 0 as u32;
    let mut get_buf: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut addr_buf: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut retry: i32 = 0 as i32;
    let mut r: i32 = 0 as i32;
    let mut msgs: [i2c_msg; 2] = core::mem::zeroed::<[i2c_msg; 2]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_read_exit: {
        client = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_client) };
        transfer_length = (0 as u32);
        pos = (0 as u32);
        address = reg;
        r = (0 as i32);
        msgs = { let mut __init: [i2c_msg; 2] = core::mem::zeroed();
__init[0].addr = (*(client)).addr;
__init[0].flags = ((false) as u16);
__init[0].buf = (((((((&raw mut (addr_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
__init[0].len = (((4 as i32)) as u16);
__init[1].addr = (*(client)).addr;
__init[1].flags = (((1 as i32)) as u16);
__init };
        if core::hint::likely(((((len) as u64)) < ((128u64)))) {
            ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).buf = (((((((&raw mut (get_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
        } else {
            ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if ((((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                return ((12 as i32)).wrapping_neg();
            }
        }
        '__kf_loop_1: while ((pos) != (len)) {
            if core::hint::unlikely(((((len).wrapping_sub(pos))) > ((((256 as i32)) as u32)))) {
                transfer_length = (((256 as i32)) as u32);
            } else {
                transfer_length = ((len).wrapping_sub(pos));
            }
            (*(((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).buf).wrapping_offset(((0 as i32)) as isize)) = ((((((address) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*(((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).buf).wrapping_offset(((1 as i32)) as isize)) = ((((((address) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*(((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).buf).wrapping_offset(((2 as i32)) as isize)) = ((((((address) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*(((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).buf).wrapping_offset(((3 as i32)) as isize)) = ((((address) & ((((255 as i32)) as u32)))) as u8);
            ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).len = ((transfer_length) as u16);
            {
                retry = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }; }
                    if !(((retry) < ((2 as i32)))) { break '__kf_loop_2; }
                    if core::hint::likely(((i2c_transfer((*(client)).adapter, (((&raw mut (msgs))) as *mut i2c_msg), (2 as i32))) == ((2 as i32)))) {
                        memcpy(((((((data).wrapping_offset((pos) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).buf) as *const core::ffi::c_void), ((transfer_length) as u64));
                        { let __old = pos; let __nv = __old.wrapping_add(transfer_length); pos = __nv; __nv };
                        { let __old = address; let __nv = __old.wrapping_add(transfer_length); address = __nv; __nv };
                        break '__kf_loop_2;
                    }
                    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] I2c read retry[%d]:0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_i2c_read\0".as_ptr()) as *const u8), (80 as i32), ((retry).wrapping_add((1 as i32))), reg) };
                    usleep_range((((2000 as i32)) as u64), (((2100 as i32)) as u64));
                }
            }
            if core::hint::unlikely(((retry) == ((2 as i32)))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] I2c read failed,dev:%02x,reg:%04x,size:%u\n\0".as_ptr()) as *const u8), ((b"goodix_i2c_read\0".as_ptr()) as *const u8), (85 as i32), (((*(client)).addr) as i32), reg, len) };
                r = ((11 as i32)).wrapping_neg();
                break '__lbl_read_exit;
            }
        }
    } // label: read_exit
    if core::hint::unlikely(((((len) as u64)) >= ((128u64)))) {
        kfree(((((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).buf) as *const core::ffi::c_void));
    }
    return r;
    0 as i32
}

// source line 97
unsafe extern "C" fn goodix_i2c_write(mut dev: *mut device, mut reg: u32, mut data: *mut u8, mut len: u32) -> i32 {
    let mut client: *mut i2c_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client);
    let mut pos: u32 = 0 as u32;
    let mut transfer_length: u32 = 0 as u32;
    let mut address: u32 = 0 as u32;
    let mut put_buf: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut retry: i32 = 0 as i32;
    let mut r: i32 = 0 as i32;
    let mut msg: i2c_msg = core::mem::zeroed::<i2c_msg>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_write_exit: {
        client = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_client) };
        pos = (0 as u32);
        transfer_length = (0 as u32);
        address = reg;
        r = (0 as i32);
        msg = { let mut __init: i2c_msg = core::mem::zeroed();
__init.addr = (*(client)).addr;
__init.flags = ((false) as u16);
__init };
        if core::hint::likely(((((((len).wrapping_add((((4 as i32)) as u32)))) as u64)) < ((128u64)))) {
            (msg).buf = (((((((&raw mut (put_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
        } else {
            (msg).buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((len).wrapping_add((((4 as i32)) as u32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((len).wrapping_add((((4 as i32)) as u32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (((msg).buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                return ((12 as i32)).wrapping_neg();
            }
        }
        '__kf_loop_1: while ((pos) != (len)) {
            if core::hint::unlikely(((((len).wrapping_sub(pos))) > ((((252 as i32)) as u32)))) {
                transfer_length = (((252 as i32)) as u32);
            } else {
                transfer_length = ((len).wrapping_sub(pos));
            }
            (*((msg).buf).wrapping_offset(((0 as i32)) as isize)) = ((((((address) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((msg).buf).wrapping_offset(((1 as i32)) as isize)) = ((((((address) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((msg).buf).wrapping_offset(((2 as i32)) as isize)) = ((((((address) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((msg).buf).wrapping_offset(((3 as i32)) as isize)) = ((((address) & ((((255 as i32)) as u32)))) as u8);
            (msg).len = ((((transfer_length).wrapping_add((((4 as i32)) as u32)))) as u16);
            memcpy((((((((msg).buf).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((((((data).wrapping_offset((pos) as isize))) as *mut u8)) as *const core::ffi::c_void), ((transfer_length) as u64));
            {
                retry = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }; }
                    if !(((retry) < ((2 as i32)))) { break '__kf_loop_2; }
                    if core::hint::likely(((i2c_transfer((*(client)).adapter, (((&raw mut (msg))) as *mut i2c_msg), (1 as i32))) == ((1 as i32)))) {
                        { let __old = pos; let __nv = __old.wrapping_add(transfer_length); pos = __nv; __nv };
                        { let __old = address; let __nv = __old.wrapping_add(transfer_length); address = __nv; __nv };
                        break '__kf_loop_2;
                    }
                    {
                        if debug_log_flag {
                            { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] I2c write retry[%d]\n\0".as_ptr()) as *const u8), ((b"goodix_i2c_write\0".as_ptr()) as *const u8), (142 as i32), ((retry).wrapping_add((1 as i32)))) };
                        }
                    }
                    msleep((((20 as i32)) as u32));
                }
            }
            if core::hint::unlikely(((retry) == ((2 as i32)))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] I2c write failed,dev:%02x,reg:%04x,size:%u\n\0".as_ptr()) as *const u8), ((b"goodix_i2c_write\0".as_ptr()) as *const u8), (147 as i32), (((*(client)).addr) as i32), reg, len) };
                r = ((11 as i32)).wrapping_neg();
                break '__lbl_write_exit;
            }
        }
    } // label: write_exit
    if core::hint::likely(((((((len).wrapping_add((((4 as i32)) as u32)))) as u64)) >= ((128u64)))) {
        kfree((((msg).buf) as *const core::ffi::c_void));
    }
    return r;
    0 as i32
}

// source line 159
unsafe extern "C" fn goodix_pdev_release(mut dev: *mut device) {
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] goodix pdev released\n\0".as_ptr()) as *const u8), ((b"goodix_pdev_release\0".as_ptr()) as *const u8), (161 as i32)) };
    kfree(((goodix_pdev) as *const core::ffi::c_void));
}

// source line 165
unsafe extern "C" fn goodix_i2c_probe(mut client: *mut i2c_client) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_pdev: {
        ret = (0 as i32);
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] goodix i2c probe in\n\0".as_ptr()) as *const u8), ((b"goodix_i2c_probe\0".as_ptr()) as *const u8), (169 as i32)) };
        ret = ((i2c_check_functionality((*(client)).adapter, (((1 as i32)) as u32))) as i32);
        if (!((ret) != 0)) {
            return ((5 as i32)).wrapping_neg();
        }
        ret = goodix_get_ic_type(((*(client)).dev).of_node);
        if ((ret) < ((0 as i32))) {
            return ret;
        }
        (goodix_i2c_bus).ic_type = ret;
        (goodix_i2c_bus).bus_type = (0 as i32);
        (goodix_i2c_bus).dev = (((&raw mut (*(client)).dev)) as *mut device);
        (goodix_i2c_bus).read = Some(goodix_i2c_read);
        (goodix_i2c_bus).write = Some(goodix_i2c_write);
        goodix_pdev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((896u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((896u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut platform_device);
        if (!(!(goodix_pdev).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(goodix_pdev)).name = ((b"goodix_ts\0".as_ptr()) as *const u8);
        (*(goodix_pdev)).id = (0 as i32);
        (*(goodix_pdev)).num_resources = (0 as u32);
        ((*(goodix_pdev)).dev).platform_data = (((((&raw mut (goodix_i2c_bus))) as *mut goodix_bus_interface)) as *mut core::ffi::c_void);
        ((*(goodix_pdev)).dev).release = Some(goodix_pdev_release);
        ret = platform_device_register(goodix_pdev);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed register goodix platform device, %d\n\0".as_ptr()) as *const u8), ((b"goodix_i2c_probe\0".as_ptr()) as *const u8), (208 as i32), ret) };
            break '__lbl_err_pdev;
        }
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] i2c probe out\n\0".as_ptr()) as *const u8), ((b"goodix_i2c_probe\0".as_ptr()) as *const u8), (211 as i32)) };
        return ret;
    } // label: err_pdev
    kfree(((goodix_pdev) as *const core::ffi::c_void));
    goodix_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] i2c probe out, %d\n\0".as_ptr()) as *const u8), ((b"goodix_i2c_probe\0".as_ptr()) as *const u8), (217 as i32), ret) };
    return ret;
    0 as i32
}

// source line 222
unsafe extern "C" fn goodix_i2c_remove(mut client: *mut i2c_client) {
    platform_device_unregister(goodix_pdev);
}

// source line 261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_i2c_bus_init() -> i32 {
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Goodix i2c driver init\n\0".as_ptr()) as *const u8), ((b"goodix_i2c_bus_init\0".as_ptr()) as *const u8), (263 as i32)) };
    return i2c_register_driver((((&raw mut (__this_module))) as *mut module), (((&raw mut (goodix_i2c_driver))) as *mut i2c_driver));
}

// source line 267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_i2c_bus_exit() {
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Goodix i2c driver exit\n\0".as_ptr()) as *const u8), ((b"goodix_i2c_bus_exit\0".as_ptr()) as *const u8), (269 as i32)) };
    i2c_del_driver((((&raw mut (goodix_i2c_driver))) as *mut i2c_driver));
}

