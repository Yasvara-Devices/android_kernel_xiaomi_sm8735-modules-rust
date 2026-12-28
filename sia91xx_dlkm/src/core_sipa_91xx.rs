// ===========================================================================
// LAYER 1: Module Core Logic — sipa_91xx
// Source: qcom/opensource/audio-kernel/asoc/codecs/sia91xx/sipa_91xx.c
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
    pub static mut sia91xx_dapm_widgets_common: [snd_soc_dapm_widget; 4] = unsafe { { let mut __init: [snd_soc_dapm_widget; 4] = core::mem::zeroed();
__init[0].id = (((24 as i32)) as u32);
__init[0].name = ((b"AIF IN\0".as_ptr()) as *const u8);
__init[0].sname = ((b"AIF Playback\0".as_ptr()) as *const u8);
__init[0].channel = (0 as i32);
__init[0].reg = ((1 as i32)).wrapping_neg();
__init[0].mask = (((1 as i32)) as u32);
__init[0].shift = (0 as u8);
__init[0].on_val = (((1 as i32)) as u32);
__init[0].off_val = (0 as u32);
__init[1].id = (((25 as i32)) as u32);
__init[1].name = ((b"AIF OUT\0".as_ptr()) as *const u8);
__init[1].sname = ((b"AIF Capture\0".as_ptr()) as *const u8);
__init[1].channel = (0 as i32);
__init[1].reg = ((1 as i32)).wrapping_neg();
__init[1].mask = (((1 as i32)) as u32);
__init[1].shift = (0 as u8);
__init[1].on_val = (((1 as i32)) as u32);
__init[1].off_val = (0 as u32);
__init[2].id = (((1 as i32)) as u32);
__init[2].name = ((b"OUTL\0".as_ptr()) as *const u8);
__init[2].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[2].num_kcontrols = (0 as i32);
__init[2].reg = ((1 as i32)).wrapping_neg();
__init[3].id = (0 as u32);
__init[3].name = ((b"AEC Loopback\0".as_ptr()) as *const u8);
__init[3].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[3].num_kcontrols = (0 as i32);
__init[3].reg = ((1 as i32)).wrapping_neg();
__init } };
    pub static sia91xx_dapm_routes_common: [snd_soc_dapm_route; 2] = unsafe { { let mut __init: [snd_soc_dapm_route; 2] = core::mem::zeroed();
__init[0].sink = ((b"OUTL\0".as_ptr()) as *const u8);
__init[0].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[0].source = ((b"AIF IN\0".as_ptr()) as *const u8);
__init[1].sink = ((b"AIF OUT\0".as_ptr()) as *const u8);
__init[1].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[1].source = ((b"AEC Loopback\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static irq_range: [sia91xx_irq_desc; 6] = unsafe { { let mut __init: [sia91xx_irq_desc; 6] = core::mem::zeroed();
__init[0].index = (((1 as i32)) as u32);
__init[0].desc = ((b"PORI\0".as_ptr()) as *mut u8);
__init[1].index = (((4 as i32)) as u32);
__init[1].desc = ((b"NOCLK\0".as_ptr()) as *mut u8);
__init[2].index = (((8 as i32)) as u32);
__init[2].desc = ((b"OTPI\0".as_ptr()) as *mut u8);
__init[3].index = (((32 as i32)) as u32);
__init[3].desc = ((b"UVPI\0".as_ptr()) as *mut u8);
__init[4].index = (((64 as i32)) as u32);
__init[4].desc = ((b"OCPI\0".as_ptr()) as *mut u8);
__init[5].index = (((128 as i32)) as u32);
__init[5].desc = ((b"TDMERR\0".as_ptr()) as *mut u8);
__init } };
}
use __globals::sia91xx_dapm_widgets_common;
use __globals::sia91xx_dapm_routes_common;
pub use __globals::irq_range;

// source line 65
unsafe extern "C" fn sia91xx_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut si_pa: *mut sipa_dev_s = ((data) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL !!! \n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_irq\0".as_ptr()) as *const u8)) };
        return (((1 as i32)) as u32);
    }
    queue_delayed_work((*(si_pa)).sipa_wq, (((&raw mut (*(si_pa)).interrupt_work)) as *mut delayed_work), (0 as u64));
    return (((1 as i32)) as u32);
}

// source line 78
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sia91xx_register_interrupt(mut si_pa: *mut sipa_dev_s) {
    let mut irq_flags: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if gpio_is_valid((*(si_pa)).irq_pin) {
        irq_flags = (1 as i32);
        if (((*(si_pa)).channel_num) == ((0 as u32))) {
            ret = request_irq(((gpio_to_irq((((*(si_pa)).irq_pin) as u32))) as u32), Some(sia91xx_irq), ((irq_flags) as u64), ((b"sia91xx_L\0".as_ptr()) as *const u8), ((si_pa) as *mut core::ffi::c_void));
        } else {
            ret = request_irq(((gpio_to_irq((((*(si_pa)).irq_pin) as u32))) as u32), Some(sia91xx_irq), ((irq_flags) as u64), ((b"sia91xx_R\0".as_ptr()) as *const u8), ((si_pa) as *mut core::ffi::c_void));
        }
    } else {
        { {
}
_printk(((b"\x013[  err][%s] %s: irq pin error !!! \n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_register_interrupt\0".as_ptr()) as *const u8)) };
    }
}

// source line 118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sia91xx_interrupt(mut work: *mut work_struct) {
    let mut si_pa: *mut sipa_dev_s = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sipa_dev_s) };
    let mut IntReg: u32 = 0 as u32;
    let mut IntEn: u32 = 0 as u32;
    let mut IntVal: u32 = 0 as u32;
    let mut regVal: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    sipa_read_reg((*(si_pa)).regmap, (((10 as i32)) as u8), (((&raw mut (IntReg))) as *mut u32));
    sipa_read_reg((*(si_pa)).regmap, (((17 as i32)) as u8), (((&raw mut (IntEn))) as *mut u32));
    if (((0 as u32)) == (((IntEn) & (IntReg)))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: interrupt source error !!! \n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_interrupt\0".as_ptr()) as *const u8)) };
        return;
    }
    IntVal = ((IntReg) & ((((65535 as i32)) as u32)));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((6 as u64)))) { break '__kf_loop_1; }
            if ((IntVal) == (((*((((&raw const (irq_range))) as *const sia91xx_irq_desc)).wrapping_offset((i) as isize))).index)) {
                break '__kf_loop_1;
            }
        }
    }
    sipa_read_reg((*(si_pa)).regmap, (((8 as i32)) as u8), (((&raw mut (regVal))) as *mut u32));
    usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
    sipa_write_reg((*(si_pa)).regmap, (((9 as i32)) as u8), IntVal);
}

// source line 166
unsafe extern "C" fn sia91xx_ext_reset(mut si_pa: *mut sipa_dev_s) -> i32 {
    if ((!(si_pa).is_null()) && ((((gpio_is_valid((*(si_pa)).rst_pin)) as i32)) != 0)) {
        if ((if (((((((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
            gpio_set_value_cansleep((((*(si_pa)).rst_pin) as u32), (1 as i32));
            usleep_range((((10000 as i32)) as u64), (((12000 as i32)) as u64));
        } else {
            gpio_set_value_cansleep((((*(si_pa)).rst_pin) as u32), (1 as i32));
            usleep_range((((5000 as i32)) as u64), (((6000 as i32)) as u64));
            gpio_set_value_cansleep((((*(si_pa)).rst_pin) as u32), (0 as i32));
            usleep_range((((5000 as i32)) as u64), (((6000 as i32)) as u64));
        }
    }
    return (0 as i32);
}

// source line 186
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sia91xx_devm_kstrdup(mut dev: *mut device, mut buf: *mut u8) -> *mut core::ffi::c_void {
    let mut str: *mut u8 = ((devm_kzalloc(dev, ((strlen(((buf) as *const u8))).wrapping_add((((1 as i32)) as u64))), (3264 as u32))) as *mut u8);
    if (!(!(str).is_null())) {
        return ((str) as *mut core::ffi::c_void);
    }
    memcpy(((str) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), strlen(((buf) as *const u8)));
    return ((str) as *mut core::ffi::c_void);
}

// source line 196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sia91xx_append_i2c_address(mut dev: *mut device, mut i2c: *mut i2c_client, mut widgets: *mut snd_soc_dapm_widget, mut num_widgets: i32, mut dai_drv: *mut snd_soc_dai_driver, mut num_dai: i32) -> i32 {
    let mut buf: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    let mut i: i32 = 0 as i32;
    let mut i2cbus: i32 = (*((*(i2c)).adapter)).nr;
    let mut addr: i32 = (((*(i2c)).addr) as i32);
    if ((!(dai_drv).is_null()) && (((num_dai) > ((0 as i32))))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_dai))) { break '__kf_loop_1; }
                snprintf((((&raw mut (buf))) as *mut u8), (((50 as i32)) as u64), ((b"%s-%x-%x\0".as_ptr()) as *const u8), ((*(dai_drv).wrapping_offset((i) as isize))).name, i2cbus, addr);
                ((*(dai_drv).wrapping_offset((i) as isize))).name = ((sia91xx_devm_kstrdup(dev, (((&raw mut (buf))) as *mut u8))) as *const u8);
                snprintf((((&raw mut (buf))) as *mut u8), (((50 as i32)) as u64), ((b"%s-%x-%x\0".as_ptr()) as *const u8), (((*(dai_drv).wrapping_offset((i) as isize))).playback).stream_name, i2cbus, addr);
                (((*(dai_drv).wrapping_offset((i) as isize))).playback).stream_name = ((sia91xx_devm_kstrdup(dev, (((&raw mut (buf))) as *mut u8))) as *const u8);
                snprintf((((&raw mut (buf))) as *mut u8), (((50 as i32)) as u64), ((b"%s-%x-%x\0".as_ptr()) as *const u8), (((*(dai_drv).wrapping_offset((i) as isize))).capture).stream_name, i2cbus, addr);
                (((*(dai_drv).wrapping_offset((i) as isize))).capture).stream_name = ((sia91xx_devm_kstrdup(dev, (((&raw mut (buf))) as *mut u8))) as *const u8);
            }
        }
    }
    if ((!(widgets).is_null()) && (((num_widgets) > ((0 as i32))))) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_widgets))) { break '__kf_loop_2; }
                if (!(!(((*(widgets).wrapping_offset((i) as isize))).sname).is_null())) {
                    continue '__kf_loop_2;
                }
                if ((((((*(widgets).wrapping_offset((i) as isize))).id) == ((((24 as i32)) as u32)))) || (((((*(widgets).wrapping_offset((i) as isize))).id) == ((((25 as i32)) as u32))))) {
                    snprintf((((&raw mut (buf))) as *mut u8), (((50 as i32)) as u64), ((b"%s-%x-%x\0".as_ptr()) as *const u8), ((*(widgets).wrapping_offset((i) as isize))).sname, i2cbus, addr);
                    ((*(widgets).wrapping_offset((i) as isize))).sname = ((sia91xx_devm_kstrdup(dev, (((&raw mut (buf))) as *mut u8))) as *const u8);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sia91xx_detect_chip(mut si_pa: *mut sipa_dev_s) -> i32 {
    let mut ret: i32 = 0 as i32;
    sia91xx_ext_reset(si_pa);
    ret = sipa_regmap_check_chip_id((*(si_pa)).regmap, (*(si_pa)).channel_num, (*(si_pa)).chip_type);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: Failed to read Revision register: %d \n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_detect_chip\0".as_ptr()) as *const u8), ret) };
        return ((5 as i32)).wrapping_neg();
    }
    if ((if (((((((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        gpio_set_value((((*(si_pa)).rst_pin) as u32), (0 as i32));
    }
    return (0 as i32);
}

// source line 263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sia91xx_hw_params(mut substream: *mut snd_pcm_substream, mut params: *mut snd_pcm_hw_params, mut dai: *mut snd_soc_dai) -> i32 {
    let mut rate: u32 = 0 as u32;
    let mut width: u32 = 0 as u32;
    let mut channels: u32 = 0 as u32;
    if (((1 as i32)) == ((*(substream)).stream)) {
        return (0 as i32);
    }
    rate = params_rate(((params) as *const snd_pcm_hw_params));
    { {
}
_printk(((b"\x016[ info][%s] %s: dai:%s %s i2s rate: %u !!! \n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_hw_params\0".as_ptr()) as *const u8), (*(dai)).name, (((&raw mut (*(substream)).name)) as *mut u8), rate) };
    channels = params_channels(((params) as *const snd_pcm_hw_params));
    { {
}
_printk(((b"\x016[ info][%s] %s: i2s channel: %u !!! \n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_hw_params\0".as_ptr()) as *const u8), channels) };
    if ((((channels) < ((((1 as i32)) as u32)))) || (((channels) > ((((8 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: i2s channel not match !!! \n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_hw_params\0".as_ptr()) as *const u8)) };
        return ((5 as i32)).wrapping_neg();
    }
    width = ((snd_pcm_format_physical_width(params_format(((params) as *const snd_pcm_hw_params)))) as u32);
    { {
}
_printk(((b"\x016[ info][%s] %s: i2s width: %u !!! \n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_hw_params\0".as_ptr()) as *const u8), width) };
    (0 as i32);
    return (0 as i32);
}

// source line 300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sia91xx_startup(mut substream: *mut snd_pcm_substream, mut dai: *mut snd_soc_dai) -> i32 {
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut si_pa: *mut sipa_dev_s = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_startup\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((1 as i32)) == ((*(substream)).stream)) {
        return (0 as i32);
    }
    (0 as i32);
    if ((if (((((((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        gpio_set_value((((*(si_pa)).rst_pin) as u32), (1 as i32));
        usleep_range((((5000 as i32)) as u64), (((6000 as i32)) as u64));
    } else {
        if (((1 as i32)) == (gpio_get_value((((*(si_pa)).rst_pin) as u32)))) {
            gpio_set_value((((*(si_pa)).rst_pin) as u32), (0 as i32));
            usleep_range((((5000 as i32)) as u64), (((6000 as i32)) as u64));
        }
    }
    if (((((*(si_pa)).mute) as i32)) == ((1 as i32))) {
        { {
}
_printk(((b"\x016[debug][%s] %s: pa is mute on, direct return!\n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_startup\0".as_ptr()) as *const u8)) };
        return (0 as i32);
    }
    if (((((*(si_pa)).power_mode) as i32)) == ((1 as i32))) {
        { {
}
_printk(((b"\x016[debug][%s] %s: si_pa->power_mode is true, direct return!\n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_startup\0".as_ptr()) as *const u8)) };
        return (0 as i32);
    }
    if (((*(si_pa)).chip_type) == ((((20 as i32)) as u32))) {
        gpio_set_value((((*(si_pa)).boost_pin) as u32), (1 as i32));
    }
    sipa_reg_init(si_pa);
    sipa_regmap_write_sram(si_pa);
    if (sia91xx_smartpa_start(si_pa, (*(substream)).stream)) != 0 {
        { {
}
_printk(((b"\x013[  err][%s] %s: sia91xx_smartpa_start failed \n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_startup\0".as_ptr()) as *const u8)) };
        if (((*(si_pa)).chip_type) == ((((20 as i32)) as u32))) {
            gpio_set_value((((*(si_pa)).boost_pin) as u32), (0 as i32));
        }
        return ((6 as i32)).wrapping_neg();
    }
    sipa_regmap_check_trimming(si_pa);
    (*(si_pa)).power_mode = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sia91xx_set_fmt(mut dai: *mut snd_soc_dai, mut fmt: u32) -> i32 {
    (0 as i32);
    match ((((fmt) & ((((15 as i32)) as u32)))) as i128) {
        1 => '__kf_sw_1: {
            if ((((fmt) & ((((61440 as i32)) as u32)))) != ((((16384 as i32)) as u32))) {
                { {
}
_printk(((b"\x013[  err][%s] %s: Invalid Codec master mode\n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_set_fmt\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[  err][%s] %s: Unsupported DAI format %d \n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_set_fmt\0".as_ptr()) as *const u8), ((fmt) & ((((15 as i32)) as u32)))) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 385
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sia91xx_smartpa_soft_mute(mut si_pa: *mut sipa_dev_s) -> i32 {
    if sipa_regmap_set_chip_off(si_pa) {
        return (0 as i32);
    }
    return ((1 as i32)).wrapping_neg();
}

// source line 393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sia91xx_smartpa_start(mut si_pa: *mut sipa_dev_s, mut stream: i32) -> i32 {
    let mut start_count: u8 = (0 as u8);
    '__kf_loop_1: while ((((start_count) as i32)) < ((5 as i32))) {
        if ((((stream) == ((0 as i32)))) && ((((sipa_regmap_set_chip_on(si_pa)) as i32)) != 0)) {
            break '__kf_loop_1;
        }
        { let __old = start_count; let __nv = (__old).wrapping_add(1); start_count = __nv; __old };
    }
    if ((((((start_count) as i32)) >= ((5 as i32)))) && (((stream) == ((0 as i32))))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: Failed starting device \n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_smartpa_start\0".as_ptr()) as *const u8)) };
        return ((7 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    return (0 as i32);
}

// source line 423
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sia91xx_mute(mut dai: *mut snd_soc_dai, mut mute: i32, mut stream: i32) -> i32 {
    let mut boost_pin_val: i32 = (0 as i32);
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut si_pa: *mut sipa_dev_s = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_mute\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    if (((((*(si_pa)).mute) as i32)) == ((1 as i32))) {
        { {
}
_printk(((b"\x016[debug][%s] %s: pa is mute on, direct return!\n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_mute\0".as_ptr()) as *const u8)) };
        return (0 as i32);
    }
    if ((stream) == ((0 as i32))) {
        if (mute) != 0 {
            if (((((*(si_pa)).power_mode) as i32)) == ((0 as i32))) {
                { {
}
_printk(((b"\x016[debug][%s] %s: si_pa->power_mode is false, direct return!\n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_mute\0".as_ptr()) as *const u8)) };
                return (0 as i32);
            }
            (*(si_pa)).power_mode = ((0 as i32)) != 0;
            if (sia91xx_smartpa_soft_mute(si_pa)) != 0 {
                if ((if (((((((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
                    gpio_set_value((((*(si_pa)).rst_pin) as u32), (0 as i32));
                } else {
                    gpio_set_value((((*(si_pa)).rst_pin) as u32), (1 as i32));
                }
                usleep_range((((5000 as i32)) as u64), (((6000 as i32)) as u64));
                { {
}
_printk(((b"\x013[  err][%s] %s: sia91xx_smartpa_soft_mute failed \n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_mute\0".as_ptr()) as *const u8)) };
                return ((6 as i32)).wrapping_neg();
            }
            (0 as i32);
        } else {
        }
        if (((*(si_pa)).chip_type) == ((((20 as i32)) as u32))) {
            boost_pin_val = gpio_get_value((((*(si_pa)).boost_pin) as u32));
            (0 as i32);
        }
    }
    return (0 as i32);
}

// source line 518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sia91xx_component_probe(mut component: *mut snd_soc_component) -> i32 {
    let mut widgets: *mut snd_soc_dapm_widget = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dapm_widget);
    let mut dapm: *mut snd_soc_dapm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dapm_context);
    let mut num_dapm_widgets: u32 = (((4 as u64)) as u32);
    let mut si_pa: *mut sipa_dev_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component)) == (component)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: component is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_component_probe\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    si_pa = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_91xx\0".as_ptr()) as *mut u8), ((b"sia91xx_component_probe\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    dapm = snd_soc_component_to_dapm(component);
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(si_pa)).interrupt_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(si_pa)).interrupt_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(si_pa)).interrupt_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(si_pa)).interrupt_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(sia91xx_interrupt);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(si_pa)).interrupt_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    sia91xx_register_interrupt(si_pa);
    widgets = ((devm_kzalloc((((&raw mut (*((*(si_pa)).client)).dev)) as *mut device), (1280 as u64), (3264 as u32))) as *mut snd_soc_dapm_widget);
    if (!(!(widgets).is_null())) {
        return (0 as i32);
    }
    memcpy(((widgets) as *mut core::ffi::c_void), (((((&raw mut (sia91xx_dapm_widgets_common))) as *mut snd_soc_dapm_widget)) as *const core::ffi::c_void), (1280 as u64));
    sia91xx_append_i2c_address((((&raw mut (*((*(si_pa)).client)).dev)) as *mut device), (*(si_pa)).client, widgets, ((num_dapm_widgets) as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_driver), (0 as i32));
    snd_soc_dapm_new_controls(dapm, ((widgets) as *const snd_soc_dapm_widget), (((4 as u64)) as u32));
    snd_soc_dapm_add_routes(dapm, (((&raw const (sia91xx_dapm_routes_common))) as *const snd_soc_dapm_route), (((2 as u64)) as i32));
    return (0 as i32);
}

