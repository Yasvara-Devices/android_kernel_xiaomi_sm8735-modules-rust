// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_regmap
// Source: qcom/opensource/graphics-kernel/kgsl_regmap.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t10_trace_kgsl_regwrite"]
    fn trace_kgsl_regwrite(offset: u32, value: u32);
}

// source line 16
unsafe extern "C" fn kgsl_regmap_init_region(mut regmap: *mut kgsl_regmap, mut pdev: *mut platform_device, mut region: *mut kgsl_regmap_region, mut res: *mut resource, mut ops: *const kgsl_regmap_ops, mut r#priv: *mut core::ffi::c_void) -> i32 {
    let mut ptr: *mut core::ffi::c_void = devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), (*(res)).start, resource_size(((res) as *const resource)));
    if (!(!(ptr).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(region)).virt = ptr;
    (*(region)).offset = (((((((*(res)).start).wrapping_sub((*((*(regmap)).base)).start))) >> (((2 as i32)) as u32))) as u32);
    (*(region)).size = ((((resource_size(((res) as *const resource))) >> (((2 as i32)) as u32))) as u32);
    (*(region)).ops = ops;
    (*(region)).r#priv = r#priv;
    return (0 as i32);
}

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_regmap_init(mut pdev: *mut platform_device, mut regmap: *mut kgsl_regmap, mut name: *const u8, mut ops: *const kgsl_regmap_ops, mut r#priv: *mut core::ffi::c_void) -> i32 {
    let mut region: *mut kgsl_regmap_region = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_regmap_region);
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut ret: i32 = 0 as i32;
    res = platform_get_resource_byname(pdev, (((512 as i32)) as u32), name);
    if (!(!(res).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    (*(regmap)).base = res;
    region = (((((((&raw mut (*(regmap)).region)) as *mut kgsl_regmap_region)).wrapping_offset(((0 as i32)) as isize))) as *mut kgsl_regmap_region);
    ret = kgsl_regmap_init_region(regmap, pdev, region, res, ops, r#priv);
    if (!((ret) != 0)) {
        (*(regmap)).count = (1 as i32);
    }
    return ret;
}

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_regmap_add_region(mut regmap: *mut kgsl_regmap, mut pdev: *mut platform_device, mut name: *const u8, mut ops: *const kgsl_regmap_ops, mut r#priv: *mut core::ffi::c_void) -> i32 {
    let mut region: *mut kgsl_regmap_region = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_regmap_region);
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut ret: i32 = 0 as i32;
    res = platform_get_resource_byname(pdev, (((512 as i32)) as u32), name);
    if (!(!(res).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!((((((*(regmap)).count) as u64)) >= ((5 as u64)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_regmap_25();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((19 as i32)).wrapping_neg();
    }
    region = (((((((&raw mut (*(regmap)).region)) as *mut kgsl_regmap_region)).wrapping_offset(((*(regmap)).count) as isize))) as *mut kgsl_regmap_region);
    ret = kgsl_regmap_init_region(regmap, pdev, region, res, ops, r#priv);
    if (!((ret) != 0)) {
        { let __lp = ((&raw mut (*(regmap)).count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return ret;
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_regmap_get_region(mut regmap: *mut kgsl_regmap, mut offset: u32) -> *mut kgsl_regmap_region {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(regmap)).count))) { break '__kf_loop_1; }
            let mut region: *mut kgsl_regmap_region = (((((((&raw mut (*(regmap)).region)) as *mut kgsl_regmap_region)).wrapping_offset((i) as isize))) as *mut kgsl_regmap_region);
            if ((((offset) >= ((*(region)).offset))) && (((offset) < ((((*(region)).offset).wrapping_add((*(region)).size)))))) {
                return region;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_regmap_region);
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_regmap_valid_offset(mut regmap: *mut kgsl_regmap, mut offset: u32) -> bool {
    if !(kgsl_regmap_get_region(regmap, offset)).is_null() {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_regmap_read(mut regmap: *mut kgsl_regmap, mut offset: u32) -> u32 {
    let mut region: *mut kgsl_regmap_region = kgsl_regmap_get_region(regmap, offset);
    let mut val: u32 = 0 as u32;
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(!(region).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Out of bounds register read offset: 0x%x\n\0".as_ptr()) as *const u8), offset);
    __kabi_asm_msm_kgsl_kgsl_regmap_26();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return (0 as u32);
    }
    if ((!((*(region)).ops).is_null()) && (((*((*(region)).ops)).preaccess).is_some())) {
        (((*((*(region)).ops)).preaccess).unwrap_unchecked())(region);
    }
    if (*(regmap)).use_relaxed {
        val = readl_relaxed(((((((*(region)).virt) as *mut u8).wrapping_offset((((((offset).wrapping_sub((*(region)).offset))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb ld", options(nostack));
        }
    } else {
        val = readl(((((((*(region)).virt) as *mut u8).wrapping_offset((((((offset).wrapping_sub((*(region)).offset))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    }
    return val;
}

// source line 134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_regmap_write(mut regmap: *mut kgsl_regmap, mut value: u32, mut offset: u32) {
    let mut region: *mut kgsl_regmap_region = kgsl_regmap_get_region(regmap, offset);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(!(region).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Out of bounds register write offset: 0x%x\n\0".as_ptr()) as *const u8), offset);
    __kabi_asm_msm_kgsl_kgsl_regmap_27();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    if ((!((*(region)).ops).is_null()) && (((*((*(region)).ops)).preaccess).is_some())) {
        (((*((*(region)).ops)).preaccess).unwrap_unchecked())(region);
    }
    if (*(regmap)).use_relaxed {
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        writel_relaxed(value, ((((((*(region)).virt) as *mut u8).wrapping_offset((((((offset).wrapping_sub((*(region)).offset))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        writel(value, ((((((*(region)).virt) as *mut u8).wrapping_offset((((((offset).wrapping_sub((*(region)).offset))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    trace_kgsl_regwrite(offset, value);
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_regmap_multi_write(mut regmap: *mut kgsl_regmap, mut list: *const kgsl_regmap_list, mut count: i32) {
    let mut region: *mut kgsl_regmap_region = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_regmap_region);
    let mut prev: *mut kgsl_regmap_region = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_regmap_region);
    let mut i: i32 = 0 as i32;
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            region = kgsl_regmap_get_region(regmap, ((*(list).wrapping_offset((i) as isize))).offset);
            if ({ let mut __ret_warn_on: i32 = (((!((!((!(!(region).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Out of bounds register write offset: 0x%x\n\0".as_ptr()) as *const u8), ((*(list).wrapping_offset((i) as isize))).offset);
    __kabi_asm_msm_kgsl_kgsl_regmap_28();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
                continue '__kf_loop_1;
            }
            if ((((((region) != (prev))) && (!((*(region)).ops).is_null()))) && (((*((*(region)).ops)).preaccess).is_some())) {
                (((*((*(region)).ops)).preaccess).unwrap_unchecked())(region);
            }
            prev = region;
            writel_relaxed(((*(list).wrapping_offset((i) as isize))).val, ((((((*(region)).virt) as *mut u8).wrapping_offset((((((((*(list).wrapping_offset((i) as isize))).offset).wrapping_sub((*(region)).offset))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            trace_kgsl_regwrite(((*(list).wrapping_offset((i) as isize))).offset, ((*(list).wrapping_offset((i) as isize))).val);
        }
    }
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_regmap_rmw(mut regmap: *mut kgsl_regmap, mut offset: u32, mut mask: u32, mut or: u32) {
    let mut region: *mut kgsl_regmap_region = kgsl_regmap_get_region(regmap, offset);
    let mut val: u32 = 0 as u32;
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(!(region).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Out of bounds register read-modify-write offset: 0x%x\n\0".as_ptr()) as *const u8), offset);
    __kabi_asm_msm_kgsl_kgsl_regmap_29();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    if ((!((*(region)).ops).is_null()) && (((*((*(region)).ops)).preaccess).is_some())) {
        (((*((*(region)).ops)).preaccess).unwrap_unchecked())(region);
    }
    if (*(regmap)).use_relaxed {
        val = readl_relaxed(((((((*(region)).virt) as *mut u8).wrapping_offset((((((offset).wrapping_sub((*(region)).offset))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb sy", options(nostack));
        }
        writel_relaxed(((((val) & ((!(mask))))) | (or)), ((((((*(region)).virt) as *mut u8).wrapping_offset((((((offset).wrapping_sub((*(region)).offset))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        val = readl(((((((*(region)).virt) as *mut u8).wrapping_offset((((((offset).wrapping_sub((*(region)).offset))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb sy", options(nostack));
        }
        writel(((((val) & ((!(mask))))) | (or)), ((((((*(region)).virt) as *mut u8).wrapping_offset((((((offset).wrapping_sub((*(region)).offset))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    trace_kgsl_regwrite(offset, ((((val) & ((!(mask))))) | (or)));
}

// source line 220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_regmap_bulk_write(mut regmap: *mut kgsl_regmap, mut offset: u32, mut data: *const core::ffi::c_void, mut dwords: i32) {
    let mut region: *mut kgsl_regmap_region = kgsl_regmap_get_region(regmap, offset);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(!(region).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Out of bounds register bulk write offset: 0x%x\n\0".as_ptr()) as *const u8), offset);
    __kabi_asm_msm_kgsl_kgsl_regmap_30();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    if ((!((*(region)).ops).is_null()) && (((*((*(region)).ops)).preaccess).is_some())) {
        (((*((*(region)).ops)).preaccess).unwrap_unchecked())(region);
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((((offset).wrapping_sub((*(region)).offset))).wrapping_add(((dwords) as u32)))) > ((*(region)).size))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"OUt of bounds bulk write size: 0x%x\n\0".as_ptr()) as *const u8), ((offset).wrapping_add(((dwords) as u32))));
    __kabi_asm_msm_kgsl_kgsl_regmap_31();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    memcpy_toio(((((((*(region)).virt) as *mut u8).wrapping_offset((((((offset).wrapping_sub((*(region)).offset))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void), data, ((((dwords) << (((2 as i32)) as u32))) as u64));
}

// source line 244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_regmap_bulk_read(mut regmap: *mut kgsl_regmap, mut offset: u32, mut data: *const core::ffi::c_void, mut dwords: i32) {
    let mut region: *mut kgsl_regmap_region = kgsl_regmap_get_region(regmap, offset);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(!(region).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Out of bounds register bulk read offset: 0x%x\n\0".as_ptr()) as *const u8), offset);
    __kabi_asm_msm_kgsl_kgsl_regmap_32();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    if ((!((*(region)).ops).is_null()) && (((*((*(region)).ops)).preaccess).is_some())) {
        (((*((*(region)).ops)).preaccess).unwrap_unchecked())(region);
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((((offset).wrapping_sub((*(region)).offset))).wrapping_add(((dwords) as u32)))) > ((*(region)).size))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Out of bounds bulk read size: 0x%x\n\0".as_ptr()) as *const u8), ((offset).wrapping_add(((dwords) as u32))));
    __kabi_asm_msm_kgsl_kgsl_regmap_33();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    memcpy_fromio(((((*(region)).virt) as *mut u8).wrapping_offset((((((offset).wrapping_sub((*(region)).offset))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((((dwords) << (((2 as i32)) as u32))) as u64));
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
}

// source line 269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_regmap_virt(mut regmap: *mut kgsl_regmap, mut offset: u32) -> *mut core::ffi::c_void {
    let mut region: *mut kgsl_regmap_region = kgsl_regmap_get_region(regmap, offset);
    if !(region).is_null() {
        return ((((*(region)).virt) as *mut u8).wrapping_offset((((((offset).wrapping_sub((*(region)).offset))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_regmap_read_indexed(mut regmap: *mut kgsl_regmap, mut addr: u32, mut data: u32, mut dest: *mut u32, mut count: i32) {
    let mut region: *mut kgsl_regmap_region = kgsl_regmap_get_region(regmap, addr);
    let mut i: i32 = 0 as i32;
    if (!(!(region).is_null())) {
        return;
    }
    if ((kgsl_regmap_get_region(regmap, data)) != (region)) {
        return;
    }
    if ((!((*(region)).ops).is_null()) && (((*((*(region)).ops)).preaccess).is_some())) {
        (((*((*(region)).ops)).preaccess).unwrap_unchecked())(region);
    }
    writel_relaxed((0 as u32), ((((((*(region)).virt) as *mut u8).wrapping_offset((((((addr).wrapping_sub((*(region)).offset))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            (*(dest).wrapping_offset((i) as isize)) = readl_relaxed(((((((*(region)).virt) as *mut u8).wrapping_offset((((((data).wrapping_sub((*(region)).offset))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        }
    }
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
}

// source line 308
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_regmap_read_indexed_interleaved(mut regmap: *mut kgsl_regmap, mut addr: u32, mut data: u32, mut dest: *mut u32, mut start: u32, mut count: i32) {
    let mut region: *mut kgsl_regmap_region = kgsl_regmap_get_region(regmap, addr);
    let mut i: i32 = 0 as i32;
    if (!(!(region).is_null())) {
        return;
    }
    if ((kgsl_regmap_get_region(regmap, data)) != (region)) {
        return;
    }
    if ((!((*(region)).ops).is_null()) && (((*((*(region)).ops)).preaccess).is_some())) {
        (((*((*(region)).ops)).preaccess).unwrap_unchecked())(region);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            writel_relaxed(((start).wrapping_add(((i) as u32))), ((((((*(region)).virt) as *mut u8).wrapping_offset((((((addr).wrapping_sub((*(region)).offset))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            {
                {
                }
                core::arch::asm!("dsb st", options(nostack));
            }
            (*(dest).wrapping_offset((i) as isize)) = readl_relaxed(((((((*(region)).virt) as *mut u8).wrapping_offset((((((data).wrapping_sub((*(region)).offset))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            {
                {
                }
                core::arch::asm!("dsb ld", options(nostack));
            }
        }
    }
}

// source line 337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_regmap_poll_read(mut region: *mut kgsl_regmap_region, mut offset: u32, mut val: *mut u32) -> i32 {
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(!(region).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Out of bounds poll read: 0x%x\n\0".as_ptr()) as *const u8), offset);
    __kabi_asm_msm_kgsl_kgsl_regmap_34();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((19 as i32)).wrapping_neg();
    }
    (*(val)) = readl_relaxed(((((((*(region)).virt) as *mut u8).wrapping_offset((((((offset).wrapping_sub((*(region)).offset))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
    return (0 as i32);
}

