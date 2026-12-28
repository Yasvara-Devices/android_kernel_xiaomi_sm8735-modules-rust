// ===========================================================================
// LAYER 1: Module Core Logic — sipa_aux_dev_if
// Source: qcom/opensource/audio-kernel/asoc/codecs/sia91xx/sipa_aux_dev_if.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_soc_sia81xx_get_aux_num: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad soc_sia81xx_get_aux_num ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_soc_sia81xx_get_codec_conf_num: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad soc_sia81xx_get_codec_conf_num ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_soc_sia81xx_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad soc_sia81xx_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_soc_sia81xx_deinit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad soc_sia81xx_deinit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_soc_aux_init_only_sia81xx: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad soc_aux_init_only_sia81xx ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_soc_aux_deinit_only_sia81xx: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad soc_aux_deinit_only_sia81xx ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_soc_sia91xx_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad soc_sia91xx_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_soc_codec_conf_sia91xx: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad soc_codec_conf_sia91xx ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_soc_codec_conf_sipa: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad soc_codec_conf_sipa ; .previous");

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn soc_sia81xx_get_aux_num(mut pdev: *mut platform_device) -> u32 {
    let mut ret: i32 = (0 as i32);
    let mut max_dev_num: u32 = (0 as u32);
    let mut dev_num: u32 = (0 as u32);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device)) == (pdev)) {
        { {
}
_printk(((b"\x013[  err][%s] : NULL == pdev !!! \n\0".as_ptr()) as *const u8), ((b"soc_sia81xx_get_aux_num\0".as_ptr()) as *const u8)) };
        return (0 as u32);
    }
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)) == (((*(pdev)).dev).of_node)) {
        { {
}
_printk(((b"\x013[  err][%s] : NULL == pdev->dev.of_node !!! \n\0".as_ptr()) as *const u8), ((b"soc_sia81xx_get_aux_num\0".as_ptr()) as *const u8)) };
        return (0 as u32);
    }
    ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"si,sia81xx-max-num\0".as_ptr()) as *const u8), (((&raw mut (max_dev_num))) as *mut u32));
    if (((0 as i32)) != (ret)) {
        { {
}
_printk(((b"\x013[  err][%s] : of_property_read_u32 ret = %d !!! \n\0".as_ptr()) as *const u8), ((b"soc_sia81xx_get_aux_num\0".as_ptr()) as *const u8), ret) };
        return (0 as u32);
    }
    if (((0 as u32)) == (max_dev_num)) {
        { {
}
_printk(((b"\x014[ warn][%s] : max_dev_num = %u !!! \n\0".as_ptr()) as *const u8), ((b"soc_sia81xx_get_aux_num\0".as_ptr()) as *const u8), max_dev_num) };
        return (0 as u32);
    }
    dev_num = ((of_count_phandle_with_args(((((*(pdev)).dev).of_node) as *const device_node), ((b"si,sia81xx-aux-devs\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) as u32);
    if (((0 as u32)) >= (dev_num)) {
        { {
}
_printk(((b"\x014[ warn][%s] : dev_num = %u !!! \n\0".as_ptr()) as *const u8), ((b"soc_sia81xx_get_aux_num\0".as_ptr()) as *const u8), dev_num) };
        return (0 as u32);
    }
    if ((dev_num) > (max_dev_num)) {
        dev_num = max_dev_num;
    }
    return dev_num;
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn soc_sia81xx_get_codec_conf_num(mut pdev: *mut platform_device) -> u32 {
    return soc_sia81xx_get_aux_num(pdev);
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn soc_sia81xx_init(mut pdev: *mut platform_device, mut aux_dev: *mut snd_soc_aux_dev, mut aux_num: u32, mut codec_conf: *mut snd_soc_codec_conf, mut conf_num: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dev_num: u32 = (0 as u32);
    let mut prefix_num: u32 = (0 as u32);
    let mut dev_of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut dev_name_prefix: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut aux_dev_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sia81xx: *mut sipa_dev_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    if (((((0 as u32)) == (aux_num))) || ((((0 as u32)) == (conf_num)))) {
        { {
}
_printk(((b"\x013[  err][%s] : aux_num = %u, config_num= %u \n\0".as_ptr()) as *const u8), ((b"soc_sia81xx_init\0".as_ptr()) as *const u8), aux_num, conf_num) };
        return ((22 as i32)).wrapping_neg();
    }
    dev_num = soc_sia81xx_get_aux_num(pdev);
    if ((((aux_num) != (dev_num))) || (((conf_num) != (dev_num)))) {
        { {
}
_printk(((b"\x013[  err][%s] : aux_num = %u, config_num= %u, dev_num = %u !!! \n\0".as_ptr()) as *const u8), ((b"soc_sia81xx_init\0".as_ptr()) as *const u8), aux_num, conf_num, dev_num) };
        return ((22 as i32)).wrapping_neg();
    }
    prefix_num = ((of_property_count_strings(((((*(pdev)).dev).of_node) as *const device_node), ((b"si,sia81xx-aux-devs-prefix\0".as_ptr()) as *const u8))) as u32);
    if ((dev_num) > (prefix_num)) {
        { {
}
_printk(((b"\x013[  err][%s] : dev_num = %u, prefix_num = %u !!! \n\0".as_ptr()) as *const u8), ((b"soc_sia81xx_init\0".as_ptr()) as *const u8), dev_num, prefix_num) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (dev_num))) { break '__kf_loop_1; }
            dev_of_node = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"si,sia81xx-aux-devs\0".as_ptr()) as *const u8), i);
            if core::hint::unlikely((((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)) == (dev_of_node))) {
                { {
}
_printk(((b"\x014[ warn][%s]: sia81xx dev %d parse error !!! \n\0".as_ptr()) as *const u8), ((b"soc_sia81xx_init\0".as_ptr()) as *const u8), i) };
                return ((22 as i32)).wrapping_neg();
            }
            ret = of_property_read_string_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"si,sia81xx-aux-devs-prefix\0".as_ptr()) as *const u8), i, (((&raw mut (dev_name_prefix))) as *mut *const u8));
            if (((0 as i32)) != (ret)) {
                { {
}
_printk(((b"\x014[ warn][%s] : sia81xx dev %d parse prefix ret = %d !!! \n\0".as_ptr()) as *const u8), ((b"soc_sia81xx_init\0".as_ptr()) as *const u8), i, ret) };
                return ret;
            }
            sia81xx = find_sipa_dev(dev_of_node);
            if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (sia81xx)) {
                { {
}
_printk(((b"\x013[  err][%s] %s: sia81xx_dev not find\n\0".as_ptr()) as *const u8), ((b"sipa_aux\0".as_ptr()) as *mut u8), ((b"soc_sia81xx_init\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            aux_dev_name = devm_kstrdup((((&raw mut (*(pdev)).dev)) as *mut device), dev_name((((((&raw mut (*((*(sia81xx)).pdev)).dev)) as *mut device)) as *const device)), (3264 as u32));
            (((*(aux_dev).wrapping_offset((i) as isize))).dlc).name = ((aux_dev_name) as *const u8);
            (((*(aux_dev).wrapping_offset((i) as isize))).dlc).dai_name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
            (((*(aux_dev).wrapping_offset((i) as isize))).dlc).of_node = dev_of_node;
            ((*(aux_dev).wrapping_offset((i) as isize))).init = (Option::<unsafe extern "C" fn(*mut snd_soc_component) -> i32>::None);
            (((*(codec_conf).wrapping_offset((i) as isize))).dlc).name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
            (((*(codec_conf).wrapping_offset((i) as isize))).dlc).of_node = dev_of_node;
            ((*(codec_conf).wrapping_offset((i) as isize))).name_prefix = dev_name_prefix;
            (0 as i32);
        }
    }
    return (0 as i32);
}

// source line 194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn soc_sia81xx_deinit(mut pdev: *mut platform_device, mut aux_dev: *mut snd_soc_aux_dev, mut aux_num: u32, mut codec_conf: *mut snd_soc_codec_conf, mut conf_num: u32) -> i32 {
    let mut i: i32 = (0 as i32);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device)) == (pdev)) {
        { {
}
_printk(((b"\x013[  err][%s] : NULL == pdev \n\0".as_ptr()) as *const u8), ((b"soc_sia81xx_deinit\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_aux_dev)) != (aux_dev))) && (((aux_num) > ((0 as u32))))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (aux_num))) { break '__kf_loop_1; }
                if (((core::ptr::null_mut::<core::ffi::c_void>() as *const u8)) != ((((*(aux_dev).wrapping_offset((i) as isize))).dlc).name)) {
                    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), (((((((*(aux_dev).wrapping_offset((i) as isize))).dlc).name) as *mut u8)) as *const core::ffi::c_void));
                    (((*(aux_dev).wrapping_offset((i) as isize))).dlc).name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn soc_aux_init_only_sia81xx(mut pdev: *mut platform_device, mut card: *mut snd_soc_card) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut aux_num: u32 = (0 as u32);
    let mut conf_num: u32 = (0 as u32);
    let mut aux_dev: *mut snd_soc_aux_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_aux_dev);
    let mut codec_conf: *mut snd_soc_codec_conf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_codec_conf);
    aux_num = soc_sia81xx_get_aux_num(pdev);
    conf_num = soc_sia81xx_get_codec_conf_num(pdev);
    if ((((((aux_num) != (conf_num))) || ((((0 as u32)) == (aux_num))))) || ((((core::ptr::null_mut::<core::ffi::c_void>() as *mut device)) == ((*(card)).dev)))) {
        { {
}
_printk(((b"\x013[  err][%s] : aux_num = %u, conf_num= %u !!! \n\0".as_ptr()) as *const u8), ((b"soc_aux_init_only_sia81xx\0".as_ptr()) as *const u8), aux_num, conf_num) };
        return ((22 as i32)).wrapping_neg();
    }
    aux_dev = ((devm_kzalloc((*(card)).dev, ((((aux_num) as u64)).wrapping_mul((48u64))), (3264 as u32))) as *mut snd_soc_aux_dev);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_aux_dev)) == (aux_dev)) {
        return ((12 as i32)).wrapping_neg();
    }
    codec_conf = ((devm_kzalloc((*(card)).dev, ((((conf_num) as u64)).wrapping_mul((48u64))), (3264 as u32))) as *mut snd_soc_codec_conf);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_codec_conf)) == (codec_conf)) {
        return ((12 as i32)).wrapping_neg();
    }
    ret = soc_sia81xx_init(pdev, aux_dev, aux_num, codec_conf, conf_num);
    if (((0 as i32)) != (ret)) {
        { {
}
_printk(((b"\x013[  err][%s] : soc_sia81xx_init ret = %d !!! \n\0".as_ptr()) as *const u8), ((b"soc_aux_init_only_sia81xx\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    (*(card)).aux_dev = aux_dev;
    (*(card)).codec_conf = codec_conf;
    (*(card)).num_aux_devs = ((aux_num) as i32);
    (*(card)).num_configs = ((conf_num) as i32);
    return (0 as i32);
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn soc_aux_deinit_only_sia81xx(mut pdev: *mut platform_device, mut card: *mut snd_soc_card) -> i32 {
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device)) == (pdev)) {
        { {
}
_printk(((b"\x013[  err][%s] : NULL == pdev \n\0".as_ptr()) as *const u8), ((b"soc_aux_deinit_only_sia81xx\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_card)) == (card)) {
        { {
}
_printk(((b"\x013[  err][%s] : NULL == card \n\0".as_ptr()) as *const u8), ((b"soc_aux_deinit_only_sia81xx\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    soc_sia81xx_deinit(pdev, (*(card)).aux_dev, (((*(card)).num_aux_devs) as u32), (*(card)).codec_conf, (((*(card)).num_configs) as u32));
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_aux_dev)) != ((*(card)).aux_dev)) {
        devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), (((*(card)).aux_dev) as *const core::ffi::c_void));
        (*(card)).aux_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_aux_dev);
    }
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_codec_conf)) != ((*(card)).codec_conf)) {
        devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), (((*(card)).codec_conf) as *const core::ffi::c_void));
        (*(card)).codec_conf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_codec_conf);
    }
    (*(card)).num_aux_devs = (0 as i32);
    (*(card)).num_configs = (0 as i32);
    return (0 as i32);
}

// source line 306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn soc_sia91xx_init(mut pdev: *mut platform_device, mut codec_conf: *mut snd_soc_codec_conf, mut conf_num: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dev_num: u32 = (0 as u32);
    let mut prefix_num: u32 = (0 as u32);
    let mut dev_of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut dev_name_prefix: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    if (((0 as u32)) == (conf_num)) {
        { {
}
_printk(((b"\x013[  err][%s] : config_num= %u \n\0".as_ptr()) as *const u8), ((b"soc_sia91xx_init\0".as_ptr()) as *const u8), conf_num) };
        return ((22 as i32)).wrapping_neg();
    }
    dev_num = soc_sia81xx_get_aux_num(pdev);
    if ((conf_num) != (dev_num)) {
        { {
}
_printk(((b"\x013[  err][%s] : config_num= %u,dev_num = %u !!! \n\0".as_ptr()) as *const u8), ((b"soc_sia91xx_init\0".as_ptr()) as *const u8), conf_num, dev_num) };
        return ((22 as i32)).wrapping_neg();
    }
    prefix_num = ((of_property_count_strings(((((*(pdev)).dev).of_node) as *const device_node), ((b"si,sia81xx-aux-devs-prefix\0".as_ptr()) as *const u8))) as u32);
    if ((dev_num) > (prefix_num)) {
        { {
}
_printk(((b"\x013[  err][%s] : dev_num = %u, prefix_num = %u !!! \n\0".as_ptr()) as *const u8), ((b"soc_sia91xx_init\0".as_ptr()) as *const u8), dev_num, prefix_num) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (dev_num))) { break '__kf_loop_1; }
            dev_of_node = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"si,sia81xx-aux-devs\0".as_ptr()) as *const u8), i);
            if core::hint::unlikely((((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)) == (dev_of_node))) {
                { {
}
_printk(((b"\x014[ warn][%s]: sia81xx dev %d parse error !!! \n\0".as_ptr()) as *const u8), ((b"soc_sia91xx_init\0".as_ptr()) as *const u8), i) };
                return ((22 as i32)).wrapping_neg();
            }
            ret = of_property_read_string_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"si,sia81xx-aux-devs-prefix\0".as_ptr()) as *const u8), i, (((&raw mut (dev_name_prefix))) as *mut *const u8));
            if (((0 as i32)) != (ret)) {
                { {
}
_printk(((b"\x014[ warn][%s] : sia81xx dev %d parse prefix ret = %d !!! \n\0".as_ptr()) as *const u8), ((b"soc_sia91xx_init\0".as_ptr()) as *const u8), i, ret) };
                return ret;
            }
            (((*(codec_conf).wrapping_offset((i) as isize))).dlc).name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
            (((*(codec_conf).wrapping_offset((i) as isize))).dlc).of_node = dev_of_node;
            ((*(codec_conf).wrapping_offset((i) as isize))).name_prefix = dev_name_prefix;
        }
    }
    return (0 as i32);
}

// source line 367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn soc_codec_conf_sia91xx(mut pdev: *mut platform_device, mut card: *mut snd_soc_card) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut conf_num: u32 = (0 as u32);
    let mut codec_conf: *mut snd_soc_codec_conf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_codec_conf);
    conf_num = soc_sia81xx_get_codec_conf_num(pdev);
    codec_conf = ((devm_kzalloc((*(card)).dev, ((((conf_num) as u64)).wrapping_mul((48u64))), (3264 as u32))) as *mut snd_soc_codec_conf);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_codec_conf)) == (codec_conf)) {
        return ((12 as i32)).wrapping_neg();
    }
    ret = soc_sia91xx_init(pdev, codec_conf, conf_num);
    if (((0 as i32)) != (ret)) {
        { {
}
_printk(((b"\x013[  err][%s] : soc_sia91xx_init ret = %d !!! \n\0".as_ptr()) as *const u8), ((b"soc_codec_conf_sia91xx\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    (*(card)).codec_conf = codec_conf;
    (*(card)).num_configs = ((conf_num) as i32);
    return (0 as i32);
}

// source line 396
#[unsafe(no_mangle)]
pub unsafe extern "C" fn soc_codec_conf_sipa(mut pdev: *mut platform_device, mut card: *mut snd_soc_card) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut is_digital_pa: u32 = (0 as u32);
    ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"si,is_digital_pa\0".as_ptr()) as *const u8), (((&raw mut (is_digital_pa))) as *mut u32));
    if (((0 as i32)) != (ret)) {
        { {
}
_printk(((b"\x016[ info][%s] : node is not exist. ret = %d !!! \n\0".as_ptr()) as *const u8), ((b"soc_codec_conf_sipa\0".as_ptr()) as *const u8), ret) };
    }
    if (is_digital_pa) != 0 {
        ret = soc_codec_conf_sia91xx(pdev, card);
    } else {
        ret = soc_aux_init_only_sia81xx(pdev, card);
    }
    return ret;
}

