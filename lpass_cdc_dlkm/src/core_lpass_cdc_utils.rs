// ===========================================================================
// LAYER 1: Module Core Logic — lpass_cdc_utils
// Source: qcom/opensource/audio-kernel/asoc/codecs/lpass-cdc/lpass-cdc-utils.c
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
    pub static macro_id_base_offset: [u16; 5] = unsafe { { let mut __init: [u16; 5] = core::mem::zeroed();
__init[0] = (0 as u16);
__init[1] = (((4096 as i32)) as u16);
__init[2] = (((8192 as i32)) as u16);
__init[3] = (((12288 as i32)) as u16);
__init[4] = (((16384 as i32)) as u16);
__init } };
    pub static mut regmap_bus_config: regmap_bus = unsafe { { let mut __init: regmap_bus = core::mem::zeroed();
__init.write = Some(regmap_bus_write);
__init.gather_write = Some(regmap_bus_gather_write);
__init.read = Some(regmap_bus_read);
__init.reg_format_endian_default = (((3 as i32)) as u32);
__init.val_format_endian_default = (((3 as i32)) as u32);
__init } };
}
pub use __globals::macro_id_base_offset;
use __globals::regmap_bus_config;

// source line 22
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_get_macro_id(mut va_no_dec_flag: bool, mut reg: u16) -> i32 {
    if ((((((reg) as i32)) >= ((0 as i32)))) && (((((reg) as i32)) <= ((1960 as i32))))) {
        return (0 as i32);
    }
    if ((((((reg) as i32)) >= ((4096 as i32)))) && (((((reg) as i32)) <= ((8076 as i32))))) {
        return (1 as i32);
    }
    if ((((((reg) as i32)) >= ((8192 as i32)))) && (((((reg) as i32)) <= ((11236 as i32))))) {
        return (2 as i32);
    }
    if ((((((reg) as i32)) >= ((16384 as i32)))) && (((((reg) as i32)) <= ((19428 as i32))))) {
        return (4 as i32);
    }
    if ((((((reg) as i32)) >= ((12288 as i32)))) && (((((reg) as i32)) <= ((13736 as i32))))) {
        return (3 as i32);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 43
unsafe extern "C" fn regmap_bus_read(mut context: *mut core::ffi::c_void, mut reg: *const core::ffi::c_void, mut reg_size: u64, mut val: *mut core::ffi::c_void, mut val_size: u64) -> i32 {
    let mut dev: *mut device = ((context) as *mut device);
    let mut r#priv: *mut lpass_cdc_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut lpass_cdc_priv);
    let mut reg_p: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut __reg: u16 = 0 as u16;
    let mut macro_id: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut temp: u8 = (0 as u8);
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    if (!(!(r#priv).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_bus_read\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: priv is NULL\n\0".as_ptr()) as *const u8), ((b"regmap_bus_read\0".as_ptr()) as *const u8));
 };
            }
        }
        return ret;
    }
    if (((!(!(reg).is_null()))) || ((!(!(val).is_null())))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_bus_read\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: reg or val is NULL\n\0".as_ptr()) as *const u8), ((b"regmap_bus_read\0".as_ptr()) as *const u8));
 };
            }
        }
        return ret;
    }
    if ((reg_size) != ((((2 as i32)) as u64))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_bus_read\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: register size %zd bytes, not supported\n\0".as_ptr()) as *const u8), ((b"regmap_bus_read\0".as_ptr()) as *const u8), reg_size);
 };
            }
        }
        return ret;
    }
    reg_p = ((reg) as *mut u16);
    macro_id = lpass_cdc_get_macro_id((*(r#priv)).va_without_decimation, (*(reg_p).wrapping_offset(((0 as i32)) as isize)));
    if ((((macro_id) < ((0 as i32)))) || ((!((*((((&raw mut (*(r#priv)).macros_supported)) as *mut bool)).wrapping_offset((macro_id) as isize)))))) {
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(r#priv)).io_lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < (val_size))) { break '__kf_loop_1; }
            __reg = (((((((((*(reg_p).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))).wrapping_sub((((*((((&raw const (macro_id_base_offset))) as *const u16)).wrapping_offset((macro_id) as isize))) as i32)))) as u16);
            ret = (((*(r#priv)).read_dev).unwrap_unchecked())(r#priv, ((macro_id) as u16), __reg, (((&raw mut (temp))) as *mut u8));
            if ((ret) < ((0 as i32))) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_bus_read\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s: Codec read failed (%d), reg: 0x%x, size:%zd\n\0".as_ptr()) as *const u8), ((b"regmap_bus_read\0".as_ptr()) as *const u8), ret, (((((*(reg_p).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_add(((i).wrapping_mul((4 as i32))))), val_size);
 };
                    }
                }
                break '__kf_loop_1;
            }
            (*(((val) as *mut u8)).wrapping_offset((i) as isize)) = temp;
            {  };
        }
    }
    mutex_unlock((((&raw mut (*(r#priv)).io_lock)) as *mut mutex));
    return ret;
}

// source line 93
unsafe extern "C" fn regmap_bus_gather_write(mut context: *mut core::ffi::c_void, mut reg: *const core::ffi::c_void, mut reg_size: u64, mut val: *const core::ffi::c_void, mut val_size: u64) -> i32 {
    let mut dev: *mut device = ((context) as *mut device);
    let mut r#priv: *mut lpass_cdc_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut lpass_cdc_priv);
    let mut reg_p: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut __reg: u16 = 0 as u16;
    let mut macro_id: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    if (!(!(r#priv).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_bus_gather_write\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: priv is NULL\n\0".as_ptr()) as *const u8), ((b"regmap_bus_gather_write\0".as_ptr()) as *const u8));
 };
            }
        }
        return ret;
    }
    if (((!(!(reg).is_null()))) || ((!(!(val).is_null())))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_bus_gather_write\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: reg or val is NULL\n\0".as_ptr()) as *const u8), ((b"regmap_bus_gather_write\0".as_ptr()) as *const u8));
 };
            }
        }
        return ret;
    }
    if ((reg_size) != ((((2 as i32)) as u64))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_bus_gather_write\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: register size %zd bytes, not supported\n\0".as_ptr()) as *const u8), ((b"regmap_bus_gather_write\0".as_ptr()) as *const u8), reg_size);
 };
            }
        }
        return ret;
    }
    reg_p = ((reg) as *mut u16);
    macro_id = lpass_cdc_get_macro_id((*(r#priv)).va_without_decimation, (*(reg_p).wrapping_offset(((0 as i32)) as isize)));
    if ((((macro_id) < ((0 as i32)))) || ((!((*((((&raw mut (*(r#priv)).macros_supported)) as *mut bool)).wrapping_offset((macro_id) as isize)))))) {
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(r#priv)).io_lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < (val_size))) { break '__kf_loop_1; }
            __reg = (((((((((*(reg_p).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))).wrapping_sub((((*((((&raw const (macro_id_base_offset))) as *const u16)).wrapping_offset((macro_id) as isize))) as i32)))) as u16);
            ret = (((*(r#priv)).write_dev).unwrap_unchecked())(r#priv, ((macro_id) as u16), __reg, (*(((val) as *mut u8)).wrapping_offset((i) as isize)));
            if ((ret) < ((0 as i32))) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_bus_gather_write\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s: Codec write failed (%d), reg:0x%x, size:%zd\n\0".as_ptr()) as *const u8), ((b"regmap_bus_gather_write\0".as_ptr()) as *const u8), ret, (((((*(reg_p).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_add(((i).wrapping_mul((4 as i32))))), val_size);
 };
                    }
                }
                break '__kf_loop_1;
            }
            {  };
        }
    }
    mutex_unlock((((&raw mut (*(r#priv)).io_lock)) as *mut mutex));
    return ret;
}

// source line 141
unsafe extern "C" fn regmap_bus_write(mut context: *mut core::ffi::c_void, mut data: *const core::ffi::c_void, mut count: u64) -> i32 {
    let mut dev: *mut device = ((context) as *mut device);
    let mut r#priv: *mut lpass_cdc_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut lpass_cdc_priv);
    if (!(!(r#priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((count) < ((((2 as i32)) as u64))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_bus_write\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: count %zd bytes < %d, not supported\n\0".as_ptr()) as *const u8), ((b"regmap_bus_write\0".as_ptr()) as *const u8), count, (2 as i32));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return regmap_bus_gather_write(context, data, (((2 as i32)) as u64), (((data) as *mut u8).wrapping_offset(((2 as i32)) as isize) as *const core::ffi::c_void), ((count).wrapping_sub((((2 as i32)) as u64))));
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_regmap_init(mut dev: *mut device, mut config: *const regmap_config) -> *mut regmap {
    return __devm_regmap_init(dev, (((((&raw mut (regmap_bus_config))) as *mut regmap_bus)) as *const regmap_bus), ((dev) as *mut core::ffi::c_void), config, (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
}

