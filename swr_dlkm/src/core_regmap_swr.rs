// ===========================================================================
// LAYER 1: Module Core Logic — regmap_swr
// Source: qcom/opensource/audio-kernel/soc/regmap-swr.c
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
    pub static mut swr_rw_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut regmap_swr: regmap_bus = unsafe { { let mut __init: regmap_bus = core::mem::zeroed();
__init.write = Some(regmap_swr_write);
__init.gather_write = Some(regmap_swr_gather_write);
__init.read = Some(regmap_swr_read);
__init.reg_format_endian_default = (((3 as i32)) as u32);
__init.val_format_endian_default = (((3 as i32)) as u32);
__init } };
}
use __globals::swr_rw_lock;
use __globals::regmap_swr;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___regmap_init_swr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __regmap_init_swr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___devm_regmap_init_swr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __devm_regmap_init_swr ; .previous");

// source line 29
unsafe extern "C" fn regmap_swr_reg_address_get(mut swr: *mut swr_device, mut reg_addr: *mut u16, mut reg: *const core::ffi::c_void, mut reg_size: u64) -> i32 {
    let mut scp1_val: u8 = (0 as u8);
    let mut scp2_val: u8 = (0 as u8);
    let mut temp: u32 = (0 as u32);
    let mut ret: i32 = (0 as i32);
    if ((reg_size) == ((((4 as i32)) as u64))) {
        temp = (((*(((reg) as *mut u32)))) & ((((2139095040 as i32)) as u32)));
        scp1_val = ((((temp) >> (((23 as i32)) as u32))) as u8);
        temp = (((*(((reg) as *mut u32)))) & ((((8355840 as i32)) as u32)));
        scp2_val = ((((temp) >> (((15 as i32)) as u32))) as u8);
        if (((((scp1_val) as i32)) != 0) || ((((scp2_val) as i32)) != 0)) {
            if ((((scp1_val) as i32)) != ((((*(swr)).g_scp1_val) as i32))) {
                ret = swr_write(swr, (*(swr)).dev_num, (((72 as i32)) as u16), (((((&raw mut (scp1_val))) as *mut u8)) as *const core::ffi::c_void));
                if ((ret) < ((0 as i32))) {
                    { {
}
_dev_err((((((&raw mut (*(swr)).dev)) as *mut device)) as *const device), ((b"%s: write reg scp1_address failed, err %d\n\0".as_ptr()) as *const u8), ((b"regmap_swr_reg_address_get\0".as_ptr()) as *const u8), ret);
 };
                    return ret;
                }
                (*(swr)).g_scp1_val = scp1_val;
            }
            if ((((scp2_val) as i32)) != ((((*(swr)).g_scp2_val) as i32))) {
                ret = swr_write(swr, (*(swr)).dev_num, (((73 as i32)) as u16), (((((&raw mut (scp2_val))) as *mut u8)) as *const core::ffi::c_void));
                if ((ret) < ((0 as i32))) {
                    { {
}
_dev_err((((((&raw mut (*(swr)).dev)) as *mut device)) as *const device), ((b"%s: write reg scp2_address failed, err %d\n\0".as_ptr()) as *const u8), ((b"regmap_swr_reg_address_get\0".as_ptr()) as *const u8), ret);
 };
                    return ret;
                }
                (*(swr)).g_scp2_val = scp2_val;
            }
            (*(reg_addr)) = (((((((*(((reg) as *mut u16)))) as i32)) | ((32768 as i32)))) as u16);
            {  };
        } else {
            (*(reg_addr)) = (*(((reg) as *mut u16)));
        }
    } else {
        (*(reg_addr)) = (*(((reg) as *mut u16)));
    }
    return ret;
}

// source line 76
unsafe extern "C" fn regmap_swr_gather_write(mut context: *mut core::ffi::c_void, mut reg: *const core::ffi::c_void, mut reg_size: u64, mut val: *const core::ffi::c_void, mut val_len: u64) -> i32 {
    let mut dev: *mut device = ((context) as *mut device);
    let mut swr: *mut swr_device = to_swr_device(dev);
    let mut map: *mut regmap = dev_get_regmap(dev, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut reg_addr: u16 = (0 as u16);
    let mut value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((map) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_swr_gather_write\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: regmap is NULL\n\0".as_ptr()) as *const u8), ((b"regmap_swr_gather_write\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((swr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_swr_gather_write\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: swr device is NULL\n\0".as_ptr()) as *const u8), ((b"regmap_swr_gather_write\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((reg_size) != ((((2 as i32)) as u64)))) && (((reg_size) != ((((4 as i32)) as u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_swr_gather_write\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: reg size %zd bytes not supported\n\0".as_ptr()) as *const u8), ((b"regmap_swr_gather_write\0".as_ptr()) as *const u8), reg_size);
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (swr_rw_lock))) as *mut mutex));
    ret = regmap_swr_reg_address_get(swr, (((&raw mut (reg_addr))) as *mut u16), reg, reg_size);
    if ((ret) < ((0 as i32))) {
        mutex_unlock((((&raw mut (swr_rw_lock))) as *mut mutex));
        return ret;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ({ let __a: u64 = val_len; let __b: u64 = (((1 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
            value = (((val) as *mut u8)).wrapping_offset(((((1 as i32)).wrapping_mul(i))) as isize);
            ret = swr_write(swr, (*(swr)).dev_num, ((((((reg_addr) as i32)).wrapping_add(i))) as u16), ((value) as *const core::ffi::c_void));
            if ((ret) < ((0 as i32))) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_swr_gather_write\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s: write reg 0x%x failed, err %d\n\0".as_ptr()) as *const u8), ((b"regmap_swr_gather_write\0".as_ptr()) as *const u8), ((((reg_addr) as i32)).wrapping_add(i)), ret);
 };
                    }
                }
                break '__kf_loop_1;
            }
            {  };
        }
    }
    mutex_unlock((((&raw mut (swr_rw_lock))) as *mut mutex));
    return ret;
}

// source line 126
unsafe extern "C" fn regmap_swr_raw_multi_reg_write(mut context: *mut core::ffi::c_void, mut data: *const core::ffi::c_void, mut count: u64) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut swr: *mut swr_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device);
    let mut map: *mut regmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap);
    let mut num_regs: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut reg: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut val: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__3: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_mem_fail: {
        dev = ((context) as *mut device);
        swr = to_swr_device(dev);
        map = dev_get_regmap(dev, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
        i = (0 as i32);
        ret = (0 as i32);
        if ((swr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_swr_raw_multi_reg_write\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: swr device is NULL\n\0".as_ptr()) as *const u8), ((b"regmap_swr_raw_multi_reg_write\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((map) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap))) {
            {
                if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"regmap_swr_raw_multi_reg_write\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: regmap is NULL\n\0".as_ptr()) as *const u8), ((b"regmap_swr_raw_multi_reg_write\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        num_regs = { let __a: u64 = count; let __b: u64 = (((3 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        reg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(num_regs, (2u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(num_regs, (2u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u16);
        if (!(!(reg).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        val = (({ { let mut _res__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__3: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__2 = _kmalloc_array_noprof(num_regs, (1u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__2 = _kmalloc_array_noprof(num_regs, (1u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__2 } }) as *mut u8);
        if (!(!(val).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_mem_fail;
        }
        buf = ((data) as *mut u8);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < (num_regs))) { break '__kf_loop_1; }
                (*(reg).wrapping_offset((i) as isize)) = (*(((buf) as *mut u16)));
                { let __old = buf; let __nv = __old.wrapping_offset(((2 as i32)) as isize); buf = __nv; __nv };
                (*(val).wrapping_offset((i) as isize)) = (*(buf));
                { let __old = buf; let __nv = __old.wrapping_offset(((1 as i32)) as isize); buf = __nv; __nv };
            }
        }
        ret = swr_bulk_write(swr, (*(swr)).dev_num, ((reg) as *mut core::ffi::c_void), ((val) as *const core::ffi::c_void), num_regs);
        if (ret) != 0 {
            if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"regmap_swr_raw_multi_reg_write\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: multi reg write failed\n\0".as_ptr()) as *const u8), ((b"regmap_swr_raw_multi_reg_write\0".as_ptr()) as *const u8));
 };
            }
        }
        kfree(((val) as *const core::ffi::c_void));
    } // label: mem_fail
    kfree(((reg) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 182
unsafe extern "C" fn regmap_swr_write(mut context: *mut core::ffi::c_void, mut data: *const core::ffi::c_void, mut count: u64) -> i32 {
    let mut dev: *mut device = ((context) as *mut device);
    let mut swr: *mut swr_device = to_swr_device(dev);
    let mut map: *mut regmap = dev_get_regmap(dev, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    let mut addr_bytes: i32 = (0 as i32);
    if ((map) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_swr_write\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: regmap is NULL\n\0".as_ptr()) as *const u8), ((b"regmap_swr_write\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((swr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_swr_write\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: swr is NULL\n\0".as_ptr()) as *const u8), ((b"regmap_swr_write\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    addr_bytes = (if ((((*(swr)).paging_support) as i32)) != 0 { (4 as i32) } else { (2 as i32) });
    { let mut __ret_warn_on: i32 = (((!((!(((count) < (((addr_bytes) as u64)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_swr_dlkm_regmap_swr_1();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if ((count) > (((((addr_bytes).wrapping_add((1 as i32)))) as u64))) {
        return regmap_swr_raw_multi_reg_write(context, data, count);
    } else {
        return regmap_swr_gather_write(context, data, ((addr_bytes) as u64), (((data) as *mut u8).wrapping_offset((addr_bytes) as isize) as *const core::ffi::c_void), ((count).wrapping_sub(((addr_bytes) as u64))));
    }
    0 as i32
}

// source line 211
unsafe extern "C" fn regmap_swr_read(mut context: *mut core::ffi::c_void, mut reg: *const core::ffi::c_void, mut reg_size: u64, mut val: *mut core::ffi::c_void, mut val_size: u64) -> i32 {
    let mut dev: *mut device = ((context) as *mut device);
    let mut swr: *mut swr_device = to_swr_device(dev);
    let mut map: *mut regmap = dev_get_regmap(dev, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    let mut ret: i32 = (0 as i32);
    let mut reg_addr: u16 = (0 as u16);
    if ((map) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_swr_read\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: regmap is NULL\n\0".as_ptr()) as *const u8), ((b"regmap_swr_read\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((swr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_device))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_swr_read\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: swr is NULL\n\0".as_ptr()) as *const u8), ((b"regmap_swr_read\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((reg_size) != ((((2 as i32)) as u64)))) && (((reg_size) != ((((4 as i32)) as u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_swr_read\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: reg size %zd bytes not supported\n\0".as_ptr()) as *const u8), ((b"regmap_swr_read\0".as_ptr()) as *const u8), reg_size);
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (swr_rw_lock))) as *mut mutex));
    ret = regmap_swr_reg_address_get(swr, (((&raw mut (reg_addr))) as *mut u16), reg, reg_size);
    if ((ret) < ((0 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_swr_read\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: regmap_swr_reg_address_get failed, reg: 0x%x\n\0".as_ptr()) as *const u8), ((b"regmap_swr_read\0".as_ptr()) as *const u8), (*(((reg) as *mut u32))));
 };
            }
        }
        mutex_unlock((((&raw mut (swr_rw_lock))) as *mut mutex));
        return ret;
    }
    ret = swr_read(swr, (*(swr)).dev_num, reg_addr, val, ((val_size) as u32));
    if ((ret) < ((0 as i32))) {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"regmap_swr_read\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: codec reg 0x%x read failed %d\n\0".as_ptr()) as *const u8), ((b"regmap_swr_read\0".as_ptr()) as *const u8), ((reg_addr) as i32), ret);
 };
        }
    }
    mutex_unlock((((&raw mut (swr_rw_lock))) as *mut mutex));
    return ret;
}

// source line 263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __regmap_init_swr(mut swr: *mut swr_device, mut config: *const regmap_config, mut lock_key: *mut lock_class_key, mut lock_name: *const u8) -> *mut regmap {
    return __regmap_init((((&raw mut (*(swr)).dev)) as *mut device), (((((&raw mut (regmap_swr))) as *mut regmap_bus)) as *const regmap_bus), (((((&raw mut (*(swr)).dev)) as *mut device)) as *mut core::ffi::c_void), config, lock_key, lock_name);
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __devm_regmap_init_swr(mut swr: *mut swr_device, mut config: *const regmap_config, mut lock_key: *mut lock_class_key, mut lock_name: *const u8) -> *mut regmap {
    return __devm_regmap_init((((&raw mut (*(swr)).dev)) as *mut device), (((((&raw mut (regmap_swr))) as *mut regmap_bus)) as *const regmap_bus), (((((&raw mut (*(swr)).dev)) as *mut device)) as *mut core::ffi::c_void), config, lock_key, lock_name);
}

