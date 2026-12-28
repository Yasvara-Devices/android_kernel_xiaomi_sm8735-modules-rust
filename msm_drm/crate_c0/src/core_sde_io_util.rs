// ===========================================================================
// LAYER 1: Module Core Logic — sde_io_util
// Source: qcom/opensource/display-drivers/msm/sde_io_util.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dss_reg_w: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dss_reg_w ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dss_reg_r: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dss_reg_r ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_dss_reg_dump: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad dss_reg_dump ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_ioremap_byname: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_ioremap_byname ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_iounmap: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_iounmap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_get_gpio_io_mem: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_get_gpio_io_mem ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_get_pmic_io_mem: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_get_pmic_io_mem ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_get_io_mem: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_get_io_mem ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_clean_io_mem: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_clean_io_mem ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_get_io_irq: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_get_io_irq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_clean_io_irq: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_clean_io_irq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_get_vreg: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_get_vreg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_enable_vreg: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_enable_vreg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_enable_gpio: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_enable_gpio ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_put_clk: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_put_clk ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_get_clk: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_get_clk ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_mmrm_register: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_mmrm_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_mmrm_deregister: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_mmrm_deregister ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_single_clk_set_rate: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_single_clk_set_rate ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_clk_set_rate: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_clk_set_rate ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_dss_enable_clk: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_dss_enable_clk ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_sde_i2c_byte_read: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad sde_i2c_byte_read ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_sde_i2c_byte_write: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad sde_i2c_byte_write ; .previous");

// source line 21
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dss_reg_w(mut io: *mut dss_io_data, mut offset: u32, mut value: u32, mut debug: u32) {
    let mut in_val: u32 = 0 as u32;
    if (((!(!(io).is_null()))) || ((!(!((*(io)).base).is_null())))) {
        { {
}
_printk(((b"\x013%pS->%s: invalid input\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"dss_reg_w\0".as_ptr()) as *const u8)) };
        return;
    }
    if ((offset) > ((*(io)).len)) {
        { {
}
_printk(((b"\x013%pS->%s: offset out of range\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"dss_reg_w\0".as_ptr()) as *const u8)) };
        return;
    }
    writel_relaxed(value, ((((((*(io)).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    if (debug) != 0 {
        in_val = readl_relaxed(((((((*(io)).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        (0 as i32);
    }
    sde_reglog_log((((33 as i32)) as u8), value, offset);
}

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dss_reg_r(mut io: *mut dss_io_data, mut offset: u32, mut debug: u32) -> u32 {
    let mut value: u32 = 0 as u32;
    if (((!(!(io).is_null()))) || ((!(!((*(io)).base).is_null())))) {
        { {
}
_printk(((b"\x013%pS->%s: invalid input\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"dss_reg_r\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    if ((offset) > ((*(io)).len)) {
        { {
}
_printk(((b"\x013%pS->%s: offset out of range\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"dss_reg_r\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    value = readl_relaxed(((((((*(io)).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (debug) != 0 {
        (0 as i32);
    }
    return value;
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dss_reg_dump(mut base: *mut core::ffi::c_void, mut length: u32, mut prefix: *const u8, mut debug: u32) {
    if (debug) != 0 {
        print_hex_dump(((b"\x016\0".as_ptr()) as *const u8), prefix, (2 as i32), (32 as i32), (4 as i32), ((base) as *const core::ffi::c_void), ((length) as u64), ((0 as i32)) != 0);
    }
}

// source line 82
unsafe extern "C" fn msm_dss_get_res_byname(mut pdev: *mut platform_device, mut r#type: u32, mut name: *const u8) -> *mut resource {
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    res = platform_get_resource_byname(pdev, r#type, name);
    if (!(!(res).is_null())) {
        { {
}
_printk(((b"\x013%s: '%s' resource not found\n\0".as_ptr()) as *const u8), ((b"msm_dss_get_res_byname\0".as_ptr()) as *const u8), name) };
    }
    return res;
}

// source line 94
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_ioremap_byname(mut pdev: *mut platform_device, mut io_data: *mut dss_io_data, mut name: *const u8) -> i32 {
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    if (((!(!(pdev).is_null()))) || ((!(!(io_data).is_null())))) {
        { {
}
_printk(((b"\x013%pS->%s: invalid input\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"msm_dss_ioremap_byname\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    res = msm_dss_get_res_byname(pdev, (((512 as i32)) as u32), name);
    if (!(!(res).is_null())) {
        { {
}
_printk(((b"\x013%pS->%s: '%s' msm_dss_get_res_byname failed\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"msm_dss_ioremap_byname\0".as_ptr()) as *const u8), name) };
        return ((19 as i32)).wrapping_neg();
    }
    (*(io_data)).len = ((resource_size(((res) as *const resource))) as u32);
    (*(io_data)).base = __ioremap_prot((*(res)).start, (((*(io_data)).len) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
    if (!(!((*(io_data)).base).is_null())) {
        { {
}
_printk(((b"\x013%pS->%s: '%s' ioremap failed\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"msm_dss_ioremap_byname\0".as_ptr()) as *const u8), name) };
        return ((5 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_iounmap(mut io_data: *mut dss_io_data) {
    if (!(!(io_data).is_null())) {
        { {
}
_printk(((b"\x013%pS->%s: invalid input\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"msm_dss_iounmap\0".as_ptr()) as *const u8)) };
        return;
    }
    if !((*(io_data)).base).is_null() {
        iounmap((((*(io_data)).base) as *mut core::ffi::c_void));
        (*(io_data)).base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    (*(io_data)).len = (0 as u32);
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_get_gpio_io_mem(mut gpio_pin: i32, mut mem_list: *mut list_head) -> i32 {
    let mut io_mem: *mut msm_io_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_io_mem_entry);
    let mut res: resource = core::mem::zeroed::<resource>();
    let mut gpio_pin_status: bool = false;
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_parse_fail: {
        gpio_pin_status = ((0 as i32)) != 0;
        rc = (0 as i32);
        if (!(gpio_is_valid(gpio_pin))) {
            return ((22 as i32)).wrapping_neg();
        }
        io_mem = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_io_mem_entry);
        if (!(!(io_mem).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        gpio_pin_status = msm_gpio_get_pin_address(((gpio_pin) as u32), (((&raw mut (res))) as *mut resource));
        if (!(gpio_pin_status)) {
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_parse_fail;
        }
        (*(io_mem)).base = (res).start;
        (*(io_mem)).size = resource_size((((((&raw mut (res))) as *mut resource)) as *const resource));
        list_add((((&raw mut (*(io_mem)).list)) as *mut list_head), mem_list);
        return (0 as i32);
    } // label: parse_fail
    kfree(((io_mem) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_get_pmic_io_mem(mut pdev: *mut platform_device, mut mem_list: *mut list_head) -> i32 {
    let mut temp_head: list_head = core::mem::zeroed::<list_head>();
    let mut io_mem: *mut msm_io_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_io_mem_entry);
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut rc: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _it: __anon_rec_e799ef3759a7 = core::mem::zeroed::<__anon_rec_e799ef3759a7>();
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_parse_fail: {
            res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
            rc = (0 as i32);
            INIT_LIST_HEAD((((&raw mut (temp_head))) as *mut list_head));
            res = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut resource);
            if (!(!(res).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            {
                _it = { let mut __init: __anon_rec_e799ef3759a7 = core::mem::zeroed();
__init.prop = ((of_find_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,pmic-arb-address\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const property);
__init.item = of_prop_next_u32((_it).prop, (core::ptr::null_mut::<core::ffi::c_void>() as *const u32), (((&raw mut (val))) as *mut u32));
__init };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __lp = ((&raw mut (_it).item)) as *mut *const u32; let __v: *const u32 = of_prop_next_u32((_it).prop, (_it).item, (((&raw mut (val))) as *mut u32)); *__lp = __v; __v }; }
                    if !(!((_it).item).is_null()) { break '__kf_loop_1; }
                    rc = spmi_pmic_arb_map_address((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), val, res);
                    if ((rc) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013%pS - failed to map pmic address, rc:%d\n\0".as_ptr()) as *const u8), ((b"msm_dss_get_pmic_io_mem\0".as_ptr()) as *const u8), rc) };
                        break '__lbl_parse_fail;
                    }
                    io_mem = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut msm_io_mem_entry);
                    if (!(!(io_mem).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_parse_fail;
                    }
                    (*(io_mem)).base = (*(res)).start;
                    (*(io_mem)).size = resource_size(((res) as *const resource));
                    list_add((((&raw mut (*(io_mem)).list)) as *mut list_head), (((&raw mut (temp_head))) as *mut list_head));
                }
            }
            list_splice((((((&raw mut (temp_head))) as *mut list_head)) as *const list_head), mem_list);
            break '__lbl_end;
        } // label: parse_fail
        msm_dss_clean_io_mem((((&raw mut (temp_head))) as *mut list_head));
    } // label: end
    kfree(((res) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_get_io_mem(mut pdev: *mut platform_device, mut mem_list: *mut list_head) -> i32 {
    let mut temp_head: list_head = core::mem::zeroed::<list_head>();
    let mut io_mem: *mut msm_io_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_io_mem_entry);
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut reg_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut exclude_reg_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut num_entry: i32 = 0 as i32;
    let mut num_exclude_entry: i32 = 0 as i32;
    let mut exclude: bool = false;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_parse_fail: {
        res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
        rc = (0 as i32);
        INIT_LIST_HEAD((((&raw mut (temp_head))) as *mut list_head));
        num_entry = of_property_count_strings(((((*(pdev)).dev).of_node) as *const device_node), ((b"reg-names\0".as_ptr()) as *const u8));
        if ((num_entry) < ((0 as i32))) {
            num_entry = (0 as i32);
        }
        num_exclude_entry = of_property_count_strings(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,sde-vm-exclude-reg-names\0".as_ptr()) as *const u8));
        if ((num_exclude_entry) < ((0 as i32))) {
            num_exclude_entry = (0 as i32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_entry))) { break '__kf_loop_1; }
                exclude = ((0 as i32)) != 0;
                of_property_read_string_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"reg-names\0".as_ptr()) as *const u8), i, (((&raw mut (reg_name))) as *mut *const u8));
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (num_exclude_entry))) { break '__kf_loop_2; }
                        of_property_read_string_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,sde-vm-exclude-reg-names\0".as_ptr()) as *const u8), j, (((&raw mut (exclude_reg_name))) as *mut *const u8));
                        if (!((strcmp(reg_name, exclude_reg_name)) != 0)) {
                            exclude = ((1 as i32)) != 0;
                            break '__kf_loop_2;
                        }
                    }
                }
                if exclude {
                    continue '__kf_loop_1;
                }
                res = platform_get_resource_byname(pdev, (((512 as i32)) as u32), reg_name);
                if (!(!(res).is_null())) {
                    break '__kf_loop_1;
                }
                io_mem = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_io_mem_entry);
                if (!(!(io_mem).is_null())) {
                    msm_dss_clean_io_mem((((&raw mut (temp_head))) as *mut list_head));
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_parse_fail;
                }
                (*(io_mem)).base = (*(res)).start;
                (*(io_mem)).size = resource_size(((res) as *const resource));
                list_add((((&raw mut (*(io_mem)).list)) as *mut list_head), (((&raw mut (temp_head))) as *mut list_head));
            }
        }
        list_splice((((((&raw mut (temp_head))) as *mut list_head)) as *const list_head), mem_list);
        return (0 as i32);
    } // label: parse_fail
    msm_dss_clean_io_mem((((&raw mut (temp_head))) as *mut list_head));
    return rc;
    0 as i32
}

// source line 304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_clean_io_mem(mut mem_list: *mut list_head) {
    let mut pos: *mut msm_io_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_io_mem_entry);
    let mut tmp: *mut msm_io_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_io_mem_entry);
    {
        { { let __v: *mut msm_io_mem_entry = { {
}
((((((((*(mem_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_mem_entry) }; pos = __v; __v }; { let __v: *mut msm_io_mem_entry = { {
}
(((((((((*(pos)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_mem_entry) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_io_mem_entry = tmp; pos = __v; __v }; { let __v: *mut msm_io_mem_entry = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_mem_entry) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(pos)).list)) as *mut list_head)) as *const list_head), ((mem_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(pos)).list)) as *mut list_head));
            kfree(((pos) as *const core::ffi::c_void));
        }
    }
}

// source line 315
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_get_io_irq(mut pdev: *mut platform_device, mut irq_list: *mut list_head, mut label: u32) -> i32 {
    let mut io_irq: *mut msm_io_irq_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_io_irq_entry);
    let mut irq: i32 = platform_get_irq(pdev, (0 as u32));
    if ((irq) < ((0 as i32))) {
        { {
}
_printk(((b"\x013invalid IRQ\n\0".as_ptr()) as *const u8)) };
        return irq;
    }
    io_irq = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_io_irq_entry);
    if (!(!(io_irq).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(io_irq)).label = label;
    (*(io_irq)).irq_num = ((irq) as u32);
    list_add((((&raw mut (*(io_irq)).list)) as *mut list_head), irq_list);
    return (0 as i32);
}

// source line 340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_clean_io_irq(mut irq_list: *mut list_head) {
    let mut pos: *mut msm_io_irq_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_io_irq_entry);
    let mut tmp: *mut msm_io_irq_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_io_irq_entry);
    {
        { { let __v: *mut msm_io_irq_entry = { {
}
((((((((*(irq_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_irq_entry) }; pos = __v; __v }; { let __v: *mut msm_io_irq_entry = { {
}
(((((((((*(pos)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_irq_entry) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_io_irq_entry = tmp; pos = __v; __v }; { let __v: *mut msm_io_irq_entry = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_io_irq_entry) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(pos)).list)) as *mut list_head)) as *const list_head), ((irq_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(pos)).list)) as *mut list_head));
            kfree(((pos) as *const core::ffi::c_void));
        }
    }
}

// source line 351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_get_vreg(mut dev: *mut device, mut in_vreg: *mut dss_vreg, mut num_vreg: i32, mut enable: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut curr_vreg: *mut dss_vreg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_vreg);
    '__lbl_vreg_get_fail: {
        i = (0 as i32);
        rc = (0 as i32);
        curr_vreg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_vreg);
        if (((!(!(in_vreg).is_null()))) || ((!((num_vreg) != 0)))) {
            return rc;
        }
        if (enable) != 0 {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_vreg))) { break '__kf_loop_1; }
                    curr_vreg = ((((in_vreg).wrapping_offset((i) as isize))) as *mut dss_vreg);
                    (*(curr_vreg)).vreg = regulator_get(dev, (((((&raw mut (*(curr_vreg)).vreg_name)) as *mut u8)) as *const u8));
                    rc = PTR_ERR_OR_ZERO((((*(curr_vreg)).vreg) as *const core::ffi::c_void));
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013%pS->%s: %s get failed. rc=%d\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"msm_dss_get_vreg\0".as_ptr()) as *const u8), (((&raw mut (*(curr_vreg)).vreg_name)) as *mut u8), rc) };
                        (*(curr_vreg)).vreg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
                        break '__lbl_vreg_get_fail;
                    }
                }
            }
        } else {
            {
                i = ((num_vreg).wrapping_sub((1 as i32)));
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                    if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                    curr_vreg = ((((in_vreg).wrapping_offset((i) as isize))) as *mut dss_vreg);
                    if !((*(curr_vreg)).vreg).is_null() {
                        regulator_put((*(curr_vreg)).vreg);
                        (*(curr_vreg)).vreg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
                    }
                }
            }
        }
        return (0 as i32);
    } // label: vreg_get_fail
    {
        { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_3; }
            curr_vreg = ((((in_vreg).wrapping_offset((i) as isize))) as *mut dss_vreg);
            regulator_set_load((*(curr_vreg)).vreg, (0 as i32));
            regulator_put((*(curr_vreg)).vreg);
            (*(curr_vreg)).vreg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
        }
    }
    return rc;
    0 as i32
}

// source line 396
unsafe extern "C" fn msm_dss_is_hw_controlled(mut in_vreg: dss_vreg) -> bool {
    let mut mode: u32 = (0 as u32);
    let mut regulator_gdsc: *const u8 = ((b"gdsc\0".as_ptr()) as *const u8);
    mode = regulator_get_mode((in_vreg).vreg);
    if (((!((strcmp(regulator_gdsc, (((((&raw mut (in_vreg).vreg_name)) as *mut u8)) as *const u8))) != 0))) && (((mode) == ((((1 as i32)) as u32))))) {
        (0 as i32);
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_enable_vreg(mut in_vreg: *mut dss_vreg, mut num_vreg: i32, mut enable: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut need_sleep: bool = false;
    '__lbl_vreg_set_opt_mode_fail: {
        '__lbl_disable_vreg: {
            i = (0 as i32);
            rc = (0 as i32);
            if (enable) != 0 {
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (num_vreg))) { break '__kf_loop_1; }
                        rc = PTR_ERR_OR_ZERO(((((*(in_vreg).wrapping_offset((i) as isize))).vreg) as *const core::ffi::c_void));
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013%pS->%s: %s regulator error. rc=%d\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"msm_dss_enable_vreg\0".as_ptr()) as *const u8), (((&raw mut ((*(in_vreg).wrapping_offset((i) as isize))).vreg_name)) as *mut u8), rc) };
                            break '__lbl_vreg_set_opt_mode_fail;
                        }
                        if msm_dss_is_hw_controlled((*(in_vreg).wrapping_offset((i) as isize))) {
                            continue '__kf_loop_1;
                        }
                        need_sleep = (!((regulator_is_enabled(((*(in_vreg).wrapping_offset((i) as isize))).vreg)) != 0));
                        if (((((*(in_vreg).wrapping_offset((i) as isize))).pre_on_sleep) != 0) && ((((need_sleep) as i32)) != 0)) {
                            usleep_range(((((((*(in_vreg).wrapping_offset((i) as isize))).pre_on_sleep).wrapping_mul((1000 as i32)))) as u64), ((((((((*(in_vreg).wrapping_offset((i) as isize))).pre_on_sleep).wrapping_mul((1000 as i32)))).wrapping_add((10 as i32)))) as u64));
                        }
                        rc = regulator_set_load(((*(in_vreg).wrapping_offset((i) as isize))).vreg, ((*(in_vreg).wrapping_offset((i) as isize))).enable_load);
                        if ((rc) < ((0 as i32))) {
                            { {
}
_printk(((b"\x013%pS->%s: %s set opt m fail\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"msm_dss_enable_vreg\0".as_ptr()) as *const u8), (((&raw mut ((*(in_vreg).wrapping_offset((i) as isize))).vreg_name)) as *mut u8)) };
                            break '__lbl_vreg_set_opt_mode_fail;
                        }
                        if ((regulator_count_voltages(((*(in_vreg).wrapping_offset((i) as isize))).vreg)) > ((0 as i32))) {
                            regulator_set_voltage(((*(in_vreg).wrapping_offset((i) as isize))).vreg, ((*(in_vreg).wrapping_offset((i) as isize))).min_voltage, ((*(in_vreg).wrapping_offset((i) as isize))).max_voltage);
                        }
                        rc = regulator_enable(((*(in_vreg).wrapping_offset((i) as isize))).vreg);
                        if (((((*(in_vreg).wrapping_offset((i) as isize))).post_on_sleep) != 0) && ((((need_sleep) as i32)) != 0)) {
                            usleep_range(((((((*(in_vreg).wrapping_offset((i) as isize))).post_on_sleep).wrapping_mul((1000 as i32)))) as u64), ((((((((*(in_vreg).wrapping_offset((i) as isize))).post_on_sleep).wrapping_mul((1000 as i32)))).wrapping_add((10 as i32)))) as u64));
                        }
                        if ((rc) < ((0 as i32))) {
                            { {
}
_printk(((b"\x013%pS->%s: %s enable failed\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"msm_dss_enable_vreg\0".as_ptr()) as *const u8), (((&raw mut ((*(in_vreg).wrapping_offset((i) as isize))).vreg_name)) as *mut u8)) };
                            break '__lbl_disable_vreg;
                        }
                    }
                }
            } else {
                {
                    i = ((num_vreg).wrapping_sub((1 as i32)));
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                        if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                        if msm_dss_is_hw_controlled((*(in_vreg).wrapping_offset((i) as isize))) {
                            continue '__kf_loop_2;
                        }
                        if (((*(in_vreg).wrapping_offset((i) as isize))).pre_off_sleep) != 0 {
                            usleep_range(((((((*(in_vreg).wrapping_offset((i) as isize))).pre_off_sleep).wrapping_mul((1000 as i32)))) as u64), ((((((((*(in_vreg).wrapping_offset((i) as isize))).pre_off_sleep).wrapping_mul((1000 as i32)))).wrapping_add((10 as i32)))) as u64));
                        }
                        regulator_disable(((*(in_vreg).wrapping_offset((i) as isize))).vreg);
                        if (((*(in_vreg).wrapping_offset((i) as isize))).post_off_sleep) != 0 {
                            usleep_range(((((((*(in_vreg).wrapping_offset((i) as isize))).post_off_sleep).wrapping_mul((1000 as i32)))) as u64), ((((((((*(in_vreg).wrapping_offset((i) as isize))).post_off_sleep).wrapping_mul((1000 as i32)))).wrapping_add((10 as i32)))) as u64));
                        }
                        regulator_set_load(((*(in_vreg).wrapping_offset((i) as isize))).vreg, ((*(in_vreg).wrapping_offset((i) as isize))).disable_load);
                        if ((regulator_count_voltages(((*(in_vreg).wrapping_offset((i) as isize))).vreg)) > ((0 as i32))) {
                            regulator_set_voltage(((*(in_vreg).wrapping_offset((i) as isize))).vreg, (0 as i32), ((*(in_vreg).wrapping_offset((i) as isize))).max_voltage);
                        }
                    }
                }
            }
            return rc;
        } // label: disable_vreg
        regulator_set_load(((*(in_vreg).wrapping_offset((i) as isize))).vreg, ((*(in_vreg).wrapping_offset((i) as isize))).disable_load);
    } // label: vreg_set_opt_mode_fail
    {
        { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_3; }
            if (((*(in_vreg).wrapping_offset((i) as isize))).pre_off_sleep) != 0 {
                usleep_range(((((((*(in_vreg).wrapping_offset((i) as isize))).pre_off_sleep).wrapping_mul((1000 as i32)))) as u64), ((((((((*(in_vreg).wrapping_offset((i) as isize))).pre_off_sleep).wrapping_mul((1000 as i32)))).wrapping_add((10 as i32)))) as u64));
            }
            regulator_disable(((*(in_vreg).wrapping_offset((i) as isize))).vreg);
            if (((*(in_vreg).wrapping_offset((i) as isize))).post_off_sleep) != 0 {
                usleep_range(((((((*(in_vreg).wrapping_offset((i) as isize))).post_off_sleep).wrapping_mul((1000 as i32)))) as u64), ((((((((*(in_vreg).wrapping_offset((i) as isize))).post_off_sleep).wrapping_mul((1000 as i32)))).wrapping_add((10 as i32)))) as u64));
            }
            regulator_set_load(((*(in_vreg).wrapping_offset((i) as isize))).vreg, ((*(in_vreg).wrapping_offset((i) as isize))).disable_load);
        }
    }
    return rc;
    0 as i32
}

// source line 502
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_enable_gpio(mut in_gpio: *mut dss_gpio, mut num_gpio: i32, mut enable: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_disable_gpio: {
        i = (0 as i32);
        rc = (0 as i32);
        if (enable) != 0 {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_gpio))) { break '__kf_loop_1; }
                    (0 as i32);
                    rc = gpio_request(((*(in_gpio).wrapping_offset((i) as isize))).gpio, (((((&raw mut ((*(in_gpio).wrapping_offset((i) as isize))).gpio_name)) as *mut u8)) as *const u8));
                    if ((rc) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013%pS->%s: %s enable failed\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"msm_dss_enable_gpio\0".as_ptr()) as *const u8), (((&raw mut ((*(in_gpio).wrapping_offset((i) as isize))).gpio_name)) as *mut u8)) };
                        break '__lbl_disable_gpio;
                    }
                    gpio_set_value(((*(in_gpio).wrapping_offset((i) as isize))).gpio, ((((*(in_gpio).wrapping_offset((i) as isize))).value) as i32));
                }
            }
        } else {
            {
                i = ((num_gpio).wrapping_sub((1 as i32)));
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                    if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                    (0 as i32);
                    if (((*(in_gpio).wrapping_offset((i) as isize))).gpio) != 0 {
                        gpio_free(((*(in_gpio).wrapping_offset((i) as isize))).gpio);
                    }
                }
            }
        }
        return rc;
    } // label: disable_gpio
    {
        { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_3; }
            if (((*(in_gpio).wrapping_offset((i) as isize))).gpio) != 0 {
                gpio_free(((*(in_gpio).wrapping_offset((i) as isize))).gpio);
            }
        }
    }
    return rc;
    0 as i32
}

// source line 542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_put_clk(mut clk_arry: *mut dss_clk, mut num_clk: i32) {
    let mut i: i32 = 0 as i32;
    {
        i = ((num_clk).wrapping_sub((1 as i32)));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
            if !(((*(clk_arry).wrapping_offset((i) as isize))).clk).is_null() {
                clk_put(((*(clk_arry).wrapping_offset((i) as isize))).clk);
            }
            ((*(clk_arry).wrapping_offset((i) as isize))).clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        }
    }
}

// source line 554
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_get_clk(mut dev: *mut device, mut clk_arry: *mut dss_clk, mut num_clk: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_clk))) { break '__kf_loop_1; }
                ((*(clk_arry).wrapping_offset((i) as isize))).clk = clk_get(dev, (((((&raw mut ((*(clk_arry).wrapping_offset((i) as isize))).clk_name)) as *mut u8)) as *const u8));
                rc = PTR_ERR_OR_ZERO(((((*(clk_arry).wrapping_offset((i) as isize))).clk) as *const core::ffi::c_void));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013%pS->%s: '%s' get failed. rc=%d\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"msm_dss_get_clk\0".as_ptr()) as *const u8), (((&raw mut ((*(clk_arry).wrapping_offset((i) as isize))).clk_name)) as *mut u8), rc) };
                    break '__lbl_error;
                }
            }
        }
        return rc;
    } // label: error
    {
        { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            if !(((*(clk_arry).wrapping_offset((i) as isize))).clk).is_null() {
                clk_put(((*(clk_arry).wrapping_offset((i) as isize))).clk);
            }
            ((*(clk_arry).wrapping_offset((i) as isize))).clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        }
    }
    return rc;
    0 as i32
}

// source line 582
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_mmrm_register(mut dev: *mut device, mut mp: *mut dss_module_power, mut cb_fnc: Option<unsafe extern "C" fn(*mut mmrm_client_notifier_data) -> i32>, mut phandle: *mut core::ffi::c_void, mut mmrm_enable: *mut bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut clk_array: *mut dss_clk = (*(mp)).clk_config;
    let mut num_clk: i32 = (((*(mp)).num_clk) as i32);
    (*(mmrm_enable)) = ((0 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_clk))) { break '__kf_loop_1; }
            let mut desc: mmrm_client_desc = core::mem::zeroed::<mmrm_client_desc>();
            let mut name: *mut u8 = (((((&raw mut (((desc).client_info).desc).name)) as *const u8)) as *mut u8);
            let mut mmrm_cb_data: *mut dss_clk_mmrm_cb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_clk_mmrm_cb);
            if ((((*(clk_array).wrapping_offset((i) as isize))).r#type) != ((((2 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            (desc).client_type = (0 as u32);
            (((desc).client_info).desc).client_domain = (((3 as i32)) as u32);
            (((desc).client_info).desc).client_id = (((*(clk_array).wrapping_offset((i) as isize))).mmrm).clk_id;
            sized_strscpy(name, (((((&raw mut ((*(clk_array).wrapping_offset((i) as isize))).clk_name)) as *mut u8)) as *const u8), (128 as u64));
            (((desc).client_info).desc).clk = ((*(clk_array).wrapping_offset((i) as isize))).clk;
            (desc).priority = (((2 as i32)) as u32);
            {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                __init_waitqueue_head((((&raw mut (((*(clk_array).wrapping_offset((i) as isize))).mmrm).mmrm_cb_wq)) as *mut wait_queue_head), ((b"&clk_array[i].mmrm.mmrm_cb_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            mmrm_cb_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dss_clk_mmrm_cb);
            if (!(!(mmrm_cb_data).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (*(mmrm_cb_data)).phandle = phandle;
            (*(mmrm_cb_data)).clk = ((((clk_array).wrapping_offset((i) as isize))) as *mut dss_clk);
            (((*(clk_array).wrapping_offset((i) as isize))).mmrm).mmrm_cb_data = mmrm_cb_data;
            (desc).pvt_data = ((mmrm_cb_data) as *mut core::ffi::c_void);
            (desc).notifier_callback_fn = cb_fnc;
            (((*(clk_array).wrapping_offset((i) as isize))).mmrm).mmrm_client = mmrm_client_register((((&raw mut (desc))) as *mut mmrm_client_desc));
            if (!(!((((*(clk_array).wrapping_offset((i) as isize))).mmrm).mmrm_client).is_null())) {
                { {
}
_printk(((b"\x013mmrm register error\n\0".as_ptr()) as *const u8)) };
                { {
}
_printk(((b"\x013clk[%d] type:%d id:%d name:%s\n\0".as_ptr()) as *const u8), i, (desc).client_type, (((desc).client_info).desc).client_id, (((&raw mut (((desc).client_info).desc).name)) as *const u8)) };
                rc = ((22 as i32)).wrapping_neg();
            } else {
                (*(mmrm_enable)) = ((1 as i32)) != 0;
                (0 as i32);
            }
        }
    }
    return rc;
}

// source line 648
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_mmrm_deregister(mut dev: *mut device, mut mp: *mut dss_module_power) {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut clk_array: *mut dss_clk = (*(mp)).clk_config;
    let mut num_clk: i32 = (((*(mp)).num_clk) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_clk))) { break '__kf_loop_1; }
            if ((((*(clk_array).wrapping_offset((i) as isize))).r#type) != ((((2 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            ret = mmrm_client_deregister((((*(clk_array).wrapping_offset((i) as isize))).mmrm).mmrm_client);
            if (ret) != 0 {
                (0 as i32);
                continue '__kf_loop_1;
            }
            kfree((((((*(clk_array).wrapping_offset((i) as isize))).mmrm).mmrm_cb_data) as *const core::ffi::c_void));
            (0 as i32);
        }
    }
}

// source line 678
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_single_clk_set_rate(mut clk: *mut dss_clk) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(clk).is_null())) {
        { {
}
_printk(((b"\x013invalid clk struct\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    if (!((strcmp((((((&raw mut (*(clk)).clk_name)) as *mut u8)) as *const u8), ((b"branch_clk\0".as_ptr()) as *const u8))) != 0)) {
        return (0 as i32);
    }
    if (((((((*(clk)).r#type) != ((0 as u32)))) && ((((*(clk)).r#type) != ((((2 as i32)) as u32)))))) && ((!((((*(clk)).mmrm).flags) != 0)))) {
        rc = clk_set_rate((*(clk)).clk, (*(clk)).rate);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013%pS->%s: %s failed. rc=%d\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"msm_dss_single_clk_set_rate\0".as_ptr()) as *const u8), (((&raw mut (*(clk)).clk_name)) as *mut u8), rc) };
        }
    } else {
        if (((*(clk)).r#type) == ((((2 as i32)) as u32))) {
            let mut client_data: mmrm_client_data = core::mem::zeroed::<mmrm_client_data>();
            memset((((((&raw mut (client_data))) as *mut mmrm_client_data)) as *mut core::ffi::c_void), (0 as i32), (20u64));
            (client_data).num_hw_blocks = (((1 as i32)) as u32);
            (client_data).flags = ((*(clk)).mmrm).flags;
            rc = mmrm_client_set_value(((*(clk)).mmrm).mmrm_client, (((&raw mut (client_data))) as *mut mmrm_client_data), (*(clk)).rate);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013%pS->%s: %s mmrm setval fail rc:%d\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"msm_dss_single_clk_set_rate\0".as_ptr()) as *const u8), (((&raw mut (*(clk)).clk_name)) as *mut u8), rc) };
            } else {
                if (((((*(clk)).mmrm).mmrm_requested_clk) != 0) && ((((*(clk)).rate) <= (((*(clk)).mmrm).mmrm_requested_clk)))) {
                    ((*(clk)).mmrm).mmrm_requested_clk = (0 as u64);
                    __wake_up((((&raw mut ((*(clk)).mmrm).mmrm_cb_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                }
            }
        }
    }
    return rc;
}

// source line 743
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_clk_set_rate(mut clk_arry: *mut dss_clk, mut num_clk: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_clk))) { break '__kf_loop_1; }
            if !(((*(clk_arry).wrapping_offset((i) as isize))).clk).is_null() {
                rc = msm_dss_single_clk_set_rate(((((clk_arry).wrapping_offset((i) as isize))) as *mut dss_clk));
                if (rc) != 0 {
                    break '__kf_loop_1;
                }
            } else {
                { {
}
_printk(((b"\x013%pS->%s: '%s' is not available\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"msm_dss_clk_set_rate\0".as_ptr()) as *const u8), (((&raw mut ((*(clk_arry).wrapping_offset((i) as isize))).clk_name)) as *mut u8)) };
                rc = ((1 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 765
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_dss_enable_clk(mut clk_arry: *mut dss_clk, mut num_clk: i32, mut enable: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (enable) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_clk))) { break '__kf_loop_1; }
                (0 as i32);
                if !(((*(clk_arry).wrapping_offset((i) as isize))).clk).is_null() {
                    rc = clk_prepare_enable(((*(clk_arry).wrapping_offset((i) as isize))).clk);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013%pS->%s: %s en fail. rc=%d\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"msm_dss_enable_clk\0".as_ptr()) as *const u8), (((&raw mut ((*(clk_arry).wrapping_offset((i) as isize))).clk_name)) as *mut u8), rc) };
                    }
                } else {
                    { {
}
_printk(((b"\x013%pS->%s: '%s' is not available\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"msm_dss_enable_clk\0".as_ptr()) as *const u8), (((&raw mut ((*(clk_arry).wrapping_offset((i) as isize))).clk_name)) as *mut u8)) };
                    rc = ((1 as i32)).wrapping_neg();
                }
                if (rc) != 0 {
                    msm_dss_enable_clk(clk_arry, i, (0 as i32));
                    break '__kf_loop_1;
                }
            }
        }
    } else {
        {
            i = ((num_clk).wrapping_sub((1 as i32)));
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                (0 as i32);
                if !(((*(clk_arry).wrapping_offset((i) as isize))).clk).is_null() {
                    clk_disable_unprepare(((*(clk_arry).wrapping_offset((i) as isize))).clk);
                } else {
                    { {
}
_printk(((b"\x013%pS->%s: '%s' is not available\n\0".as_ptr()) as *const u8), core::ptr::null_mut::<core::ffi::c_void>(), ((b"msm_dss_enable_clk\0".as_ptr()) as *const u8), (((&raw mut ((*(clk_arry).wrapping_offset((i) as isize))).clk_name)) as *mut u8)) };
                }
            }
        }
    }
    return rc;
}

// source line 813
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_i2c_byte_read(mut client: *mut i2c_client, mut slave_addr: u8, mut reg_offset: u8, mut read_buf: *mut u8) -> i32 {
    let mut msgs: [i2c_msg; 2] = core::mem::zeroed::<[i2c_msg; 2]>();
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    (0 as i32);
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).addr = ((((((slave_addr) as i32)) >> (((1 as i32)) as u32))) as u16);
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).flags = (0 as u16);
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).buf = (((&raw mut (reg_offset))) as *mut u8);
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).len = (((1 as i32)) as u16);
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).addr = ((((((slave_addr) as i32)) >> (((1 as i32)) as u32))) as u16);
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).flags = (((1 as i32)) as u16);
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).buf = read_buf;
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).len = (((1 as i32)) as u16);
    ret = i2c_transfer((*(client)).adapter, (((&raw mut (msgs))) as *mut i2c_msg), (2 as i32));
    if ((ret) < ((1 as i32))) {
        { {
}
_printk(((b"\x013%s: I2C READ FAILED=[%d]\n\0".as_ptr()) as *const u8), ((b"sde_i2c_byte_read\0".as_ptr()) as *const u8), ret) };
        return ((13 as i32)).wrapping_neg();
    }
    (0 as i32);
    return (0 as i32);
}

// source line 842
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_i2c_byte_write(mut client: *mut i2c_client, mut slave_addr: u8, mut reg_offset: u8, mut value: *mut u8) -> i32 {
    let mut msgs: [i2c_msg; 1] = core::mem::zeroed::<[i2c_msg; 1]>();
    let mut data: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut status: i32 = ((13 as i32)).wrapping_neg();
    (0 as i32);
    (*((((&raw mut (data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = reg_offset;
    (*((((&raw mut (data))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*(value));
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).addr = ((((((slave_addr) as i32)) >> (((1 as i32)) as u32))) as u16);
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).flags = (0 as u16);
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).len = (((2 as i32)) as u16);
    ((*((((&raw mut (msgs))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).buf = (((&raw mut (data))) as *mut u8);
    status = i2c_transfer((*(client)).adapter, (((&raw mut (msgs))) as *mut i2c_msg), (1 as i32));
    if ((status) < ((1 as i32))) {
        { {
}
_printk(((b"\x013I2C WRITE FAILED=[%d]\n\0".as_ptr()) as *const u8), status) };
        return ((13 as i32)).wrapping_neg();
    }
    (0 as i32);
    return status;
}

