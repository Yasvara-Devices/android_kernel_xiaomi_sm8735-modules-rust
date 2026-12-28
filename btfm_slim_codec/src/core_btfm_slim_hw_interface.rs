// ===========================================================================
// LAYER 1: Module Core Logic — btfm_slim_hw_interface
// Source: qcom/opensource/bt-kernel/slimbus/btfm_slim_hw_interface.c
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
    pub static mut bt_soc_enable_status: i32 = 0 as i32;
    #[unsafe(no_mangle)]
    pub static mut btfm_feedback_ch_setting: i32 = 0 as i32;
    pub static mut usecase_codec: u8 = 0 as u8;
    pub static codec_display: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((16 as u64)) as u32);
__init.texts = (((((&raw mut (codec_text))) as *mut *const u8)) as *const *const u8);
__init } };
    pub static mut codec_text: [*const u8; 16] = unsafe { { let mut __init: [*const u8; 16] = core::mem::zeroed();
__init[0] = ((b"CODEC_TYPE_SBC\0".as_ptr()) as *const u8);
__init[1] = ((b"CODEC_TYPE_AAC\0".as_ptr()) as *const u8);
__init[2] = ((b"CODEC_TYPE_LDAC\0".as_ptr()) as *const u8);
__init[3] = ((b"CODEC_TYPE_APTX\0".as_ptr()) as *const u8);
__init[4] = ((b"CODEC_TYPE_APTX_HD\0".as_ptr()) as *const u8);
__init[5] = ((b"CODEC_TYPE_APTX_AD\0".as_ptr()) as *const u8);
__init[6] = ((b"CODEC_TYPE_LC3\0".as_ptr()) as *const u8);
__init[7] = ((b"CODEC_TYPE_APTX_AD_SPEECH\0".as_ptr()) as *const u8);
__init[8] = ((b"CODEC_TYPE_LC3_VOICE\0".as_ptr()) as *const u8);
__init[9] = ((b"CODEC_TYPE_APTX_AD_QLEA\0".as_ptr()) as *const u8);
__init[10] = ((b"CODEC_TYPE_APTX_AD_R4\0".as_ptr()) as *const u8);
__init[11] = ((b"CODEC_TYPE_RVP\0".as_ptr()) as *const u8);
__init[12] = ((b"CODEC_TYPE_SSC\0".as_ptr()) as *const u8);
__init[13] = ((b"CODEC_TYPE_LHDC\0".as_ptr()) as *const u8);
__init[14] = ((b"CODEC_TYPE_MIHC\0".as_ptr()) as *const u8);
__init[15] = ((b"CODEC_TYPE_INVALID\0".as_ptr()) as *const u8);
__init } };
    pub static mut __kforge_cl_0: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (0 as i32);
__init.rreg = (0 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_1: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (0 as i32);
__init.rreg = (0 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut status_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 3]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 3]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"BT SOC status\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(btfm_soc_status_get);
(*__p)[0].put = Some(btfm_soc_status_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_0))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"BT set feedback channel\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(btfm_get_feedback_ch_setting);
(*__p)[1].put = Some(btfm_put_feedback_ch_setting);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_1))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"BT codec type\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_enum_double);
(*__p)[2].get = Some(btfm_get_codec_type);
(*__p)[2].put = Some(btfm_put_codec_type);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (codec_display))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut btfmslim_hw_dai_ops: hwep_dai_ops = unsafe { { let mut __init: hwep_dai_ops = core::mem::zeroed();
__init.hwep_startup = Some(btfm_slim_dai_startup);
__init.hwep_shutdown = Some(btfm_slim_dai_shutdown);
__init.hwep_hw_params = Some(btfm_slim_dai_hw_params);
__init.hwep_prepare = Some(btfm_slim_dai_prepare);
__init.hwep_set_channel_map = Some(btfm_slim_dai_set_channel_map);
__init.hwep_get_channel_map = Some(btfm_slim_dai_get_channel_map);
__init.hwep_get_configs = Some(btfm_slim_dai_get_configs);
__init.hwep_codectype = (((&raw mut (usecase_codec))) as *mut u8);
__init } };
    pub static mut btfmslim_dai_driver: [hwep_dai_driver; 2] = unsafe { { let mut __init: [hwep_dai_driver; 2] = core::mem::zeroed();
__init[0].dai_name = ((b"btaudio_tx\0".as_ptr()) as *const u8);
__init[0].id = (((1 as i32)) as u32);
__init[0].capture.stream_name = ((b"BT Audio Slim Tx Capture\0".as_ptr()) as *const u8);
__init[0].capture.rates = (8190 as u32);
__init[0].capture.formats = (4 as u64);
__init[0].capture.rate_max = (((192000 as i32)) as u32);
__init[0].capture.rate_min = (((8000 as i32)) as u32);
__init[0].capture.channels_min = (((1 as i32)) as u32);
__init[0].capture.channels_max = (((1 as i32)) as u32);
__init[0].dai_ops = (((&raw mut (btfmslim_hw_dai_ops))) as *mut hwep_dai_ops);
__init[1].dai_name = ((b"btaudio_rx\0".as_ptr()) as *const u8);
__init[1].id = (((2 as i32)) as u32);
__init[1].playback.stream_name = ((b"BT Audio Slim Rx Playback\0".as_ptr()) as *const u8);
__init[1].playback.rates = (8190 as u32);
__init[1].playback.formats = (4 as u64);
__init[1].playback.rate_max = (((192000 as i32)) as u32);
__init[1].playback.rate_min = (((8000 as i32)) as u32);
__init[1].playback.channels_min = (((1 as i32)) as u32);
__init[1].playback.channels_max = (((1 as i32)) as u32);
__init[1].dai_ops = (((&raw mut (btfmslim_hw_dai_ops))) as *mut hwep_dai_ops);
__init } };
    pub static mut btfmslim_hw_driver: hwep_comp_drv = unsafe { { let mut __init: hwep_comp_drv = core::mem::zeroed();
__init.hwep_probe = Some(btfm_slim_hwep_probe);
__init.hwep_remove = Some(btfm_slim_hwep_remove);
__init.hwep_read = Some(btfm_slim_hwep_read);
__init.hwep_write = Some(btfm_slim_hwep_write);
__init } };
}
use __globals::bt_soc_enable_status;
pub use __globals::btfm_feedback_ch_setting;
use __globals::usecase_codec;
use __globals::codec_display;
use __globals::codec_text;
use __globals::__kforge_cl_0;
use __globals::__kforge_cl_1;
use __globals::status_controls;
use __globals::btfmslim_hw_dai_ops;
use __globals::btfmslim_dai_driver;
use __globals::btfmslim_hw_driver;

// source line 31
unsafe extern "C" fn btfm_slim_hwep_write(mut codec: *mut snd_soc_component, mut reg: u32, mut value: u32) -> i32 {
    (0 as i32);
    return (0 as i32);
}

// source line 38
unsafe extern "C" fn btfm_slim_hwep_read(mut codec: *mut snd_soc_component, mut reg: u32) -> u32 {
    (0 as i32);
    return (0 as u32);
}

// source line 45
unsafe extern "C" fn btfm_soc_status_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    (0 as i32);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((bt_soc_enable_status) as i64);
    return (1 as i32);
}

// source line 53
unsafe extern "C" fn btfm_soc_status_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    (0 as i32);
    return (1 as i32);
}

// source line 60
unsafe extern "C" fn btfm_get_feedback_ch_setting(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    (0 as i32);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((btfm_feedback_ch_setting) as i64);
    return (1 as i32);
}

// source line 68
unsafe extern "C" fn btfm_put_feedback_ch_setting(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    (0 as i32);
    btfm_feedback_ch_setting = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    return (1 as i32);
}

// source line 76
unsafe extern "C" fn btfm_get_codec_type(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    (0 as i32);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((usecase_codec) as i64);
    return (1 as i32);
}

// source line 84
unsafe extern "C" fn btfm_put_codec_type(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    usecase_codec = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u8);
    (0 as i32);
    return (1 as i32);
}

// source line 102
unsafe extern "C" fn btfm_slim_hwep_probe(mut codec: *mut snd_soc_component) -> i32 {
    (0 as i32);
    return (0 as i32);
}

// source line 108
unsafe extern "C" fn btfm_slim_hwep_remove(mut codec: *mut snd_soc_component) {
    (0 as i32);
}

// source line 113
unsafe extern "C" fn btfm_slim_dai_startup(mut dai: *mut core::ffi::c_void) -> i32 {
    let mut hwep_info: *mut hwep_data = ((dai) as *mut hwep_data);
    let mut btfmslim: *mut btfmslim = ((dev_get_drvdata((((*(hwep_info)).dev) as *const device))) as *mut btfmslim);
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    (0 as i32);
    ret = btfm_slim_hw_init(btfmslim);
    return ret;
}

// source line 124
unsafe extern "C" fn btfm_slim_dai_shutdown(mut dai: *mut core::ffi::c_void, mut id: i32) {
    let mut hwep_info: *mut hwep_data = ((dai) as *mut hwep_data);
    let mut btfmslim: *mut btfmslim = ((dev_get_drvdata((((*(hwep_info)).dev) as *const device))) as *mut btfmslim);
    let mut ch: *mut btfmslim_ch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmslim_ch);
    let mut i: i32 = 0 as i32;
    let mut rxport: u8 = 0 as u8;
    let mut nchan: u8 = (((1 as i32)) as u8);
    (0 as i32);
    match ((id) as i128) {
        0 => '__kf_sw_1: {
            nchan = (((2 as i32)) as u8);
            ch = (*(btfmslim)).tx_chs;
            rxport = (0 as u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ch = (*(btfmslim)).tx_chs;
            rxport = (0 as u8);
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            ch = (*(btfmslim)).rx_chs;
            rxport = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: id is invalid:%d\n\0".as_ptr()) as *const u8), ((b"btfm_slim_dai_shutdown\0".as_ptr()) as *const u8), id) };
            return;
        },
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = ch; let __nv = (__old).wrapping_offset(1); ch = __nv; __old }; { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old } }; }
            if !(((((((i) < ((4 as i32)))) && ((((*(ch)).id) != ((4 as i32)))))) && ((((*(ch)).id) != (id))))) { break '__kf_loop_2; }
        }
    }
    if (((((((*(ch)).port) as i32)) == ((255 as i32)))) || ((((*(ch)).id) == ((4 as i32))))) {
        { {
}
_printk(((b"\x013%s: ch is invalid!!\n\0".as_ptr()) as *const u8), ((b"btfm_slim_dai_shutdown\0".as_ptr()) as *const u8)) };
        return;
    }
    btfm_slim_disable_ch(btfmslim, ch, rxport, nchan);
    btfm_slim_hw_deinit(btfmslim);
}

// source line 169
unsafe extern "C" fn btfm_slim_dai_hw_params(mut dai: *mut core::ffi::c_void, mut bps: u32, mut direction: u32, mut num_channels: u8) -> i32 {
    let mut hwep_info: *mut hwep_data = ((dai) as *mut hwep_data);
    let mut btfmslim: *mut btfmslim = ((dev_get_drvdata((((*(hwep_info)).dev) as *const device))) as *mut btfmslim);
    (0 as i32);
    (*(btfmslim)).bps = bps;
    (*(btfmslim)).direction = ((direction) as u16);
    return (0 as i32);
}

// source line 182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_get_sampling_rate(mut sampling_rate: *mut u32) {
    let mut codec_types_avb: u8 = (((16 as u64)) as u8);
    if ((((usecase_codec) as i32)) > (((((codec_types_avb) as i32)).wrapping_sub((1 as i32))))) {
        { {
}
_printk(((b"\x013%s: falling back to use default sampling_rate: %u\n\0".as_ptr()) as *const u8), ((b"btfm_get_sampling_rate\0".as_ptr()) as *const u8), (*(sampling_rate))) };
        return;
    }
    if (((((*(sampling_rate))) == ((((44100 as i32)) as u32)))) || ((((*(sampling_rate))) == ((((48000 as i32)) as u32))))) {
        if ((((((((usecase_codec) as i32)) == ((2 as i32)))) || (((((usecase_codec) as i32)) == ((5 as i32)))))) || (((((usecase_codec) as i32)) == ((13 as i32))))) {
            (*(sampling_rate)) = (((*(sampling_rate))).wrapping_mul((((2 as i32)) as u32)));
        }
    }
    if ((((((((((((usecase_codec) as i32)) == ((8 as i32)))) || (((((usecase_codec) as i32)) == ((7 as i32)))))) || (((((usecase_codec) as i32)) == ((6 as i32)))))) || (((((usecase_codec) as i32)) == ((10 as i32)))))) || (((((usecase_codec) as i32)) == ((11 as i32))))) {
        (*(sampling_rate)) = (((96000 as i32)) as u32);
    }
    if ((((usecase_codec) as i32)) == ((9 as i32))) {
        (*(sampling_rate)) = (((192000 as i32)) as u32);
    }
    { {
}
_printk(((b"\x016%s: current usecase codec type %s and sampling rate:%u khz\n\0".as_ptr()) as *const u8), ((b"btfm_get_sampling_rate\0".as_ptr()) as *const u8), (*((((&raw mut (codec_text))) as *mut *const u8)).wrapping_offset((usecase_codec) as isize)), (*(sampling_rate))) };
}

// source line 211
unsafe extern "C" fn btfm_slim_dai_prepare(mut dai: *mut core::ffi::c_void, mut sampling_rate: u32, mut direction: u32, mut id: i32) -> i32 {
    let mut hwep_info: *mut hwep_data = ((dai) as *mut hwep_data);
    let mut btfmslim: *mut btfmslim = ((dev_get_drvdata((((*(hwep_info)).dev) as *const device))) as *mut btfmslim);
    let mut ch: *mut btfmslim_ch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmslim_ch);
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut i: i32 = (0 as i32);
    let mut rxport: u8 = 0 as u8;
    let mut nchan: u8 = (((1 as i32)) as u8);
    (*(btfmslim)).direction = ((direction) as u16);
    bt_soc_enable_status = (0 as i32);
    btfm_get_sampling_rate((((&raw mut (sampling_rate))) as *mut u32));
    (*(btfmslim)).sample_rate = sampling_rate;
    match ((id) as i128) {
        0 => '__kf_sw_1: {
            nchan = (((2 as i32)) as u8);
            ch = (*(btfmslim)).tx_chs;
            rxport = (0 as u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ch = (*(btfmslim)).tx_chs;
            rxport = (0 as u8);
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            ch = (*(btfmslim)).rx_chs;
            rxport = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: id is invalid:%d\n\0".as_ptr()) as *const u8), ((b"btfm_slim_dai_prepare\0".as_ptr()) as *const u8), id) };
            return ret;
        },
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = ch; let __nv = (__old).wrapping_offset(1); ch = __nv; __old }; { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old } }; }
            if !(((((((i) < ((4 as i32)))) && ((((*(ch)).id) != ((4 as i32)))))) && ((((*(ch)).id) != (id))))) { break '__kf_loop_2; }
        }
    }
    if (((((((*(ch)).port) as i32)) == ((255 as i32)))) || ((((*(ch)).id) == ((4 as i32))))) {
        { {
}
_printk(((b"\x013%s: ch is invalid!!\n\0".as_ptr()) as *const u8), ((b"btfm_slim_dai_prepare\0".as_ptr()) as *const u8)) };
        return ret;
    }
    ret = btfm_slim_enable_ch(btfmslim, ch, rxport, sampling_rate, nchan);
    if ((ret) == ((0 as i32))) {
        bt_soc_enable_status = (1 as i32);
    }
    if ((ret) == (((106 as i32)).wrapping_neg())) {
        { {
}
_printk(((b"\x013%s: channel opened without closing, returning success\n\0".as_ptr()) as *const u8), ((b"btfm_slim_dai_prepare\0".as_ptr()) as *const u8)) };
        ret = (0 as i32);
    }
    return ret;
}

// source line 274
unsafe extern "C" fn btfm_slim_dai_set_channel_map(mut dai: *mut core::ffi::c_void, mut tx_num: u32, mut tx_slot: *mut u32, mut rx_num: u32, mut rx_slot: *mut u32) -> i32 {
    let mut hwep_info: *mut hwep_data = ((dai) as *mut hwep_data);
    let mut btfmslim: *mut btfmslim = ((dev_get_drvdata((((*(hwep_info)).dev) as *const device))) as *mut btfmslim);
    let mut rx_chs: *mut btfmslim_ch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmslim_ch);
    let mut tx_chs: *mut btfmslim_ch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmslim_ch);
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    (0 as i32);
    if (!(!(btfmslim).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    rx_chs = (*(btfmslim)).rx_chs;
    tx_chs = (*(btfmslim)).tx_chs;
    if (((!(!(rx_chs).is_null()))) || ((!(!(tx_chs).is_null())))) {
        return ret;
    }
    (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = rx_chs; let __nv = (__old).wrapping_offset(1); rx_chs = __nv; __old } }; }
            if !((((((((*(rx_chs)).port) as i32)) != ((255 as i32)))) && (((((i) as u32)) < (rx_num))))) { break '__kf_loop_1; }
            (*(rx_chs)).ch = (*((((rx_slot).wrapping_offset((i) as isize)) as *mut u8)));
            (0 as i32);
        }
    }
    (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = tx_chs; let __nv = (__old).wrapping_offset(1); tx_chs = __nv; __old } }; }
            if !((((((((*(tx_chs)).port) as i32)) != ((255 as i32)))) && (((((i) as u32)) < (tx_num))))) { break '__kf_loop_2; }
            (*(tx_chs)).ch = (*((((tx_slot).wrapping_offset((i) as isize)) as *mut u8)));
            (0 as i32);
        }
    }
    return ret;
}

// source line 321
unsafe extern "C" fn btfm_slim_dai_get_channel_map(mut dai: *mut core::ffi::c_void, mut tx_num: *mut u32, mut tx_slot: *mut u32, mut rx_num: *mut u32, mut rx_slot: *mut u32, mut id: i32) -> i32 {
    let mut hwep_info: *mut hwep_data = ((dai) as *mut hwep_data);
    let mut btfmslim: *mut btfmslim = ((dev_get_drvdata((((*(hwep_info)).dev) as *const device))) as *mut btfmslim);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut slot: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut j: i32 = (0 as i32);
    let mut num: i32 = (1 as i32);
    let mut ch: *mut btfmslim_ch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmslim_ch);
    (0 as i32);
    if (!(!(btfmslim).is_null())) {
        return ret;
    }
    let __kf_sw_s_1: usize = match ((id) as i128) {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        _ => 4,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            num = (2 as i32);
        }
        if __kf_sw_s_1 <= 1 {
            if (((!(!(tx_slot).is_null()))) || ((!(!(tx_num).is_null())))) {
                { {
}
_printk(((b"\x013%s: Invalid tx_slot %p or tx_num %p\n\0".as_ptr()) as *const u8), ((b"btfm_slim_dai_get_channel_map\0".as_ptr()) as *const u8), tx_slot, tx_num) };
                return ((22 as i32)).wrapping_neg();
            }
            ch = (*(btfmslim)).tx_chs;
            if (!(!(ch).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            slot = ((tx_slot) as *mut i32);
            (*(rx_slot)) = (0 as u32);
            (*(tx_num)) = ((num) as u32);
            (*(rx_num)) = (0 as u32);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 3 {
            if (((!(!(rx_slot).is_null()))) || ((!(!(rx_num).is_null())))) {
                { {
}
_printk(((b"\x013%s: Invalid rx_slot %p or rx_num %p\n\0".as_ptr()) as *const u8), ((b"btfm_slim_dai_get_channel_map\0".as_ptr()) as *const u8), rx_slot, rx_num) };
                return ((22 as i32)).wrapping_neg();
            }
            ch = (*(btfmslim)).rx_chs;
            if (!(!(ch).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            slot = ((rx_slot) as *mut i32);
            (*(tx_slot)) = (0 as u32);
            (*(tx_num)) = (0 as u32);
            (*(rx_num)) = ((num) as u32);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 4 {
            { {
}
_printk(((b"\x013%s: Unsupported DAI %d\n\0".as_ptr()) as *const u8), ((b"btfm_slim_dai_get_channel_map\0".as_ptr()) as *const u8), id) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    '__kf_loop_2: loop {
        '__kf_dw_2: {
            if (!(!(ch).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { { let __old = ch; let __nv = (__old).wrapping_offset(1); ch = __nv; __old }; { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old } }; }
                    if !(((((((i) < ((4 as i32)))) && ((((*(ch)).id) != ((4 as i32)))))) && ((((*(ch)).id) != (id))))) { break '__kf_loop_3; }
                }
            }
            if (((((*(ch)).id) == ((4 as i32)))) || (((i) == ((4 as i32))))) {
                { {
}
_printk(((b"\x013%s: No channel has been allocated for dai (%d)\n\0".as_ptr()) as *const u8), ((b"btfm_slim_dai_get_channel_map\0".as_ptr()) as *const u8), id) };
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!(slot).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            (*((slot).wrapping_offset((j) as isize))) = (((*(ch)).ch) as i32);
            (0 as i32);
            if (({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __nv }) < (num)) {
                { let __old = ch; let __nv = (__old).wrapping_offset(1); ch = __nv; __old };
            }
        }
        if !(((j) < (num))) { break '__kf_loop_2; }
    }
    return (0 as i32);
}

// source line 402
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_slim_dai_get_configs(mut dai: *mut core::ffi::c_void, mut config: *mut core::ffi::c_void, mut id: u8) -> i32 {
    let mut hwep_info: *mut hwep_data = ((dai) as *mut hwep_data);
    let mut btfmslim: *mut btfmslim = ((dev_get_drvdata((((*(hwep_info)).dev) as *const device))) as *mut btfmslim);
    let mut hwep_config: *mut master_hwep_configurations = (core::ptr::null_mut::<core::ffi::c_void>() as *mut master_hwep_configurations);
    let mut ch: *mut btfmslim_ch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmslim_ch);
    let mut i: i32 = (0 as i32);
    (0 as i32);
    hwep_config = ((config) as *mut master_hwep_configurations);
    (*(hwep_config)).stream_id = id;
    (*(hwep_config)).device_id = (((*(btfmslim)).device_id) as u32);
    (*(hwep_config)).sample_rate = (*(btfmslim)).sample_rate;
    (*(hwep_config)).bit_width = (((*(btfmslim)).bps) as u8);
    (*(hwep_config)).codectype = usecase_codec;
    (*(hwep_config)).direction = (*(btfmslim)).direction;
    match ((((id) as i32)) as i128) {
        0 | 1 => '__kf_sw_1: {
            ch = (*(btfmslim)).tx_chs;
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            ch = (*(btfmslim)).rx_chs;
            break '__kf_sw_1;
        },
        _ => {}
    }
    {
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((id) as i32)))) { break '__kf_loop_2; }
            if ((((*(ch).wrapping_offset((i) as isize))).id) == (((id) as i32))) {
                (0 as i32);
                (*(hwep_config)).num_channels = (((1 as i32)) as u8);
                (*(hwep_config)).chan_num = ((*(ch).wrapping_offset((i) as isize))).ch;
                break '__kf_loop_2;
            }
        }
    }
    return (1 as i32);
}

// source line 502
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_slim_register_hw_ep(mut btfm_slim: *mut btfmslim) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut hwep_info: *mut hwep_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_data);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        dev = (*(btfm_slim)).dev;
        ret = (0 as i32);
        { {
}
_printk(((b"\x016%s: Registering with BTFMCODEC HWEP interface\n\n\0".as_ptr()) as *const u8), ((b"btfm_slim_register_hw_ep\0".as_ptr()) as *const u8)) };
        hwep_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hwep_data);
        if (!(!(hwep_info).is_null())) {
            { {
}
_printk(((b"\x013%s: %s: failed to allocate memory\n\n\0".as_ptr()) as *const u8), ((b"btfm_slim_register_hw_ep\0".as_ptr()) as *const u8), ((b"btfm_slim_register_hw_ep\0".as_ptr()) as *const u8)) };
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(hwep_info)).dev = dev;
        sized_strscpy((((&raw mut (*(hwep_info)).driver_name)) as *mut u8), ((b"btfmslim\0".as_ptr()) as *const u8), (((64 as i32)) as u64));
        (*(hwep_info)).drv = (((&raw mut (btfmslim_hw_driver))) as *mut hwep_comp_drv);
        (*(hwep_info)).dai_drv = (((&raw mut (btfmslim_dai_driver))) as *mut hwep_dai_driver);
        (*(hwep_info)).num_dai = (((2 as u64)) as i32);
        (*(hwep_info)).num_dai = (2 as i32);
        (*(hwep_info)).num_mixer_ctrl = (((3 as u64)) as i32);
        (*(hwep_info)).mixer_ctrl = (((((&raw mut (status_controls))) as *mut [snd_kcontrol_new; 3])) as *mut snd_kcontrol_new);
        ret = btfmcodec_register_hw_ep(hwep_info);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013%s: failed to register with btfmcodec driver hw interface (%d)\n\0".as_ptr()) as *const u8), ((b"btfm_slim_register_hw_ep\0".as_ptr()) as *const u8), ret) };
            break '__lbl_end;
        }
        { {
}
_printk(((b"\x016%s: Registered succesfull with BTFMCODEC HWEP interface\n\n\0".as_ptr()) as *const u8), ((b"btfm_slim_register_hw_ep\0".as_ptr()) as *const u8)) };
        return ret;
    } // label: end
    return ret;
    0 as i32
}

// source line 539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_slim_unregister_hwep() {
    { {
}
_printk(((b"\x016%s: Unregistered with BTFMCODEC HWEP\tinterface\n\0".as_ptr()) as *const u8), ((b"btfm_slim_unregister_hwep\0".as_ptr()) as *const u8)) };
    btfmcodec_unregister_hw_ep(((b"btfmslim\0".as_ptr()) as *mut u8));
}

