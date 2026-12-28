// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_variant
// Source: qcom/opensource/video-driver/driver/variant/common/src/msm_vidc_variant.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 18
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __write_register(mut core: *mut msm_vidc_core, mut reg: u32, mut value: u32) -> i32 {
    let mut hwiosymaddr: u32 = reg;
    let mut base_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = (0 as i32);
    rc = __strict_check(core, ((b"__write_register\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    if (!(is_core_sub_state(core, (((1 as i32)) as u32)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: HFI Write register failed : Power is OFF\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    base_addr = (*(core)).register_base_addr;
    {
        if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: regwrite(%pK + %#x) = %#x\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), base_addr, hwiosymaddr, value) };
        }
    }
    { let __old = base_addr; let __nv = __old.wrapping_offset((hwiosymaddr) as isize); base_addr = __nv; __nv };
    writel_relaxed(value, ((base_addr) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return rc;
}

// source line 49
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __write_register_masked(mut core: *mut msm_vidc_core, mut reg: u32, mut value: u32, mut mask: u32) -> i32 {
    let mut prev_val: u32 = 0 as u32;
    let mut new_val: u32 = 0 as u32;
    let mut base_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = (0 as i32);
    rc = __strict_check(core, ((b"__write_register_masked\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    if (!(is_core_sub_state(core, (((1 as i32)) as u32)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: register write failed, power is off\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__write_register_masked\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    base_addr = (*(core)).register_base_addr;
    { let __old = base_addr; let __nv = __old.wrapping_offset((reg) as isize); base_addr = __nv; __nv };
    prev_val = readl_relaxed(((base_addr) as *const core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
    new_val = ((((prev_val) & ((!(mask))))) | (((value) & (mask))));
    {
        if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Base addr: %pK, writing to: %#x, previous-value: %#x, value: %#x, mask: %#x, new-value: %#x...\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), base_addr, reg, prev_val, value, mask, new_val) };
        }
    }
    writel_relaxed(new_val, ((base_addr) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return rc;
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __read_register(mut core: *mut msm_vidc_core, mut reg: u32, mut value: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut base_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(is_core_sub_state(core, (((1 as i32)) as u32)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: HFI Read register failed : Power is OFF\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    base_addr = (*(core)).register_base_addr;
    (*(value)) = readl_relaxed((((base_addr).wrapping_offset((reg) as isize)) as *const core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
    {
        if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: regread(%pK + %#x) = %#x\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), base_addr, reg, (*(value))) };
        }
    }
    return rc;
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __read_register_with_poll_timeout(mut core: *mut msm_vidc_core, mut reg: u32, mut mask: u32, mut exp_val: u32, mut sleep_us: u32, mut timeout_us: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut val: u32 = (0 as u32);
    let mut addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(is_core_sub_state(core, (((1 as i32)) as u32)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s failed: Power is OFF\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__read_register_with_poll_timeout\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    addr = ((*(core)).register_base_addr).wrapping_offset((reg) as isize);
    rc = { let mut __timeout_us: u64 = ((timeout_us) as u64);
let mut __sleep_us: u64 = ((sleep_us) as u64);
let mut __timeout: i64 = ktime_add_us(ktime_get(), __timeout_us);
let mut ___ret: i32 = 0 as i32;
{
    if ((__sleep_us) != ((0 as u64))) {
        {
        }
    }
}
{
    '__kf_loop_101: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((ktime_compare(ktime_get(), __timeout)) > ((0 as i32)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        val = readl_relaxed(((addr) as *const core::ffi::c_void));
        if ((((val) & (mask))) == (exp_val)) {
            ___ret = (0 as i32);
            break '__kf_loop_101;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_101;
        }
        if (__sleep_us) != 0 {
            usleep_range(((((__sleep_us) >> (((2 as i32)) as u32))).wrapping_add((((1 as i32)) as u64))), __sleep_us);
        }
        cpu_relax();
    }
}
___ret };
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
    {
        if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: regread(%pK + %#x) = %#x. rc %d, mask %#x, exp_val %#x, cond %u, sleep %u, timeout %u\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(core)).register_base_addr, reg, val, rc, mask, exp_val, ((((((val) & (mask))) == (exp_val))) as i32), sleep_us, timeout_us) };
        }
    }
    return rc;
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __set_registers(mut core: *mut msm_vidc_core) -> i32 {
    let mut reg_prst: *const reg_preset_table = (core::ptr::null_mut::<core::ffi::c_void>() as *const reg_preset_table);
    let mut prst_count: u32 = 0 as u32;
    let mut cnt: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    reg_prst = ((*((*(core)).platform)).data).reg_prst_tbl;
    prst_count = ((*((*(core)).platform)).data).reg_prst_tbl_size;
    if (((!(!(reg_prst).is_null()))) || ((!((prst_count) != 0)))) {
        return (0 as i32);
    }
    {
        cnt = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((((cnt) as u32)) < (prst_count))) { break '__kf_loop_1; }
            rc = __write_register_masked(core, ((*(reg_prst).wrapping_offset((cnt) as isize))).reg, ((*(reg_prst).wrapping_offset((cnt) as isize))).value, ((*(reg_prst).wrapping_offset((cnt) as isize))).mask);
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return rc;
}

