// ===========================================================================
// LAYER 1: Module Core Logic — btfm_swr_hw_interface
// Source: qcom/opensource/bt-kernel/soundwire/btfm_swr_hw_interface.c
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
__init.texts = (((&raw mut (codec_text))) as *const *const u8);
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
    pub static mut btfmswr_hw_dai_ops: hwep_dai_ops = unsafe { { let mut __init: hwep_dai_ops = core::mem::zeroed();
__init.hwep_startup = Some(btfm_swr_dai_startup);
__init.hwep_shutdown = Some(btfm_swr_dai_shutdown);
__init.hwep_hw_params = Some(btfm_swr_dai_hw_params);
__init.hwep_prepare = Some(btfm_swr_dai_prepare);
__init.hwep_set_channel_map = Some(btfm_swr_dai_set_channel_map);
__init.hwep_get_channel_map = Some(btfm_swr_dai_get_channel_map);
__init.hwep_get_configs = Some(btfm_swr_dai_get_configs);
__init.hwep_codectype = (((&raw mut (usecase_codec))) as *mut u8);
__init } };
    pub static mut btfmswr_dai_driver: [hwep_dai_driver; 5] = unsafe { { let mut __init: [hwep_dai_driver; 5] = core::mem::zeroed();
__init[0].dai_name = ((b"btaudio_fm_tx\0".as_ptr()) as *const u8);
__init[0].id = (0 as u32);
__init[0].capture.stream_name = ((b"FM SWR TX Capture\0".as_ptr()) as *const u8);
__init[0].capture.rates = (128 as u32);
__init[0].capture.formats = (4 as u64);
__init[0].capture.rate_max = (((48000 as i32)) as u32);
__init[0].capture.rate_min = (((48000 as i32)) as u32);
__init[0].capture.channels_min = (((1 as i32)) as u32);
__init[0].capture.channels_max = (((2 as i32)) as u32);
__init[0].dai_ops = (((&raw mut (btfmswr_hw_dai_ops))) as *mut hwep_dai_ops);
__init[1].dai_name = ((b"btaudio_tx\0".as_ptr()) as *const u8);
__init[1].id = (((1 as i32)) as u32);
__init[1].capture.stream_name = ((b"BT Audio SWR Tx Capture\0".as_ptr()) as *const u8);
__init[1].capture.rates = (8190 as u32);
__init[1].capture.formats = (1092 as u64);
__init[1].capture.rate_max = (((192000 as i32)) as u32);
__init[1].capture.rate_min = (((8000 as i32)) as u32);
__init[1].capture.channels_min = (((1 as i32)) as u32);
__init[1].capture.channels_max = (((2 as i32)) as u32);
__init[1].dai_ops = (((&raw mut (btfmswr_hw_dai_ops))) as *mut hwep_dai_ops);
__init[2].dai_name = ((b"btaudio_rx\0".as_ptr()) as *const u8);
__init[2].id = (((2 as i32)) as u32);
__init[2].playback.stream_name = ((b"BT Audio SWR Rx Playback\0".as_ptr()) as *const u8);
__init[2].playback.rates = (8190 as u32);
__init[2].playback.formats = (1092 as u64);
__init[2].playback.rate_max = (((192000 as i32)) as u32);
__init[2].playback.rate_min = (((8000 as i32)) as u32);
__init[2].playback.channels_min = (((1 as i32)) as u32);
__init[2].playback.channels_max = (((2 as i32)) as u32);
__init[2].dai_ops = (((&raw mut (btfmswr_hw_dai_ops))) as *mut hwep_dai_ops);
__init[3].dai_name = ((b"btaudio_tx2\0".as_ptr()) as *const u8);
__init[3].id = (((4 as i32)) as u32);
__init[3].capture.stream_name = ((b"BT Audio SWR Tx2 Capture\0".as_ptr()) as *const u8);
__init[3].capture.rates = (8190 as u32);
__init[3].capture.formats = (1092 as u64);
__init[3].capture.rate_max = (((192000 as i32)) as u32);
__init[3].capture.rate_min = (((8000 as i32)) as u32);
__init[3].capture.channels_min = (((1 as i32)) as u32);
__init[3].capture.channels_max = (((2 as i32)) as u32);
__init[3].dai_ops = (((&raw mut (btfmswr_hw_dai_ops))) as *mut hwep_dai_ops);
__init[4].dai_name = ((b"btaudio_rx2\0".as_ptr()) as *const u8);
__init[4].id = (((3 as i32)) as u32);
__init[4].playback.stream_name = ((b"BT Audio SWR Rx2 Playback\0".as_ptr()) as *const u8);
__init[4].playback.rates = (8190 as u32);
__init[4].playback.formats = (1092 as u64);
__init[4].playback.rate_max = (((192000 as i32)) as u32);
__init[4].playback.rate_min = (((8000 as i32)) as u32);
__init[4].playback.channels_min = (((1 as i32)) as u32);
__init[4].playback.channels_max = (((2 as i32)) as u32);
__init[4].dai_ops = (((&raw mut (btfmswr_hw_dai_ops))) as *mut hwep_dai_ops);
__init } };
    pub static mut btfmswr_hw_driver: hwep_comp_drv = unsafe { { let mut __init: hwep_comp_drv = core::mem::zeroed();
__init.hwep_probe = Some(btfm_swr_hwep_probe);
__init.hwep_remove = Some(btfm_swr_hwep_remove);
__init.hwep_read = Some(btfm_swr_hwep_read);
__init.hwep_write = Some(btfm_swr_hwep_write);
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
use __globals::btfmswr_hw_dai_ops;
use __globals::btfmswr_dai_driver;
use __globals::btfmswr_hw_driver;

// source line 22
unsafe extern "C" fn btfm_swr_hwep_write(mut codec: *mut snd_soc_component, mut reg: u32, mut value: u32) -> i32 {
    (0 as i32);
    return (0 as i32);
}

// source line 29
unsafe extern "C" fn btfm_swr_hwep_read(mut codec: *mut snd_soc_component, mut reg: u32) -> u32 {
    (0 as i32);
    return (0 as u32);
}

// source line 36
unsafe extern "C" fn btfm_soc_status_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    (0 as i32);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((bt_soc_enable_status) as i64);
    return (1 as i32);
}

// source line 44
unsafe extern "C" fn btfm_soc_status_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    (0 as i32);
    return (1 as i32);
}

// source line 51
unsafe extern "C" fn btfm_get_feedback_ch_setting(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    (0 as i32);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((btfm_feedback_ch_setting) as i64);
    return (1 as i32);
}

// source line 59
unsafe extern "C" fn btfm_put_feedback_ch_setting(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    (0 as i32);
    btfm_feedback_ch_setting = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    return (1 as i32);
}

// source line 67
unsafe extern "C" fn btfm_get_codec_type(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    (0 as i32);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((usecase_codec) as i64);
    return (1 as i32);
}

// source line 75
unsafe extern "C" fn btfm_put_codec_type(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    usecase_codec = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u8);
    (0 as i32);
    return (1 as i32);
}

// source line 94
unsafe extern "C" fn btfm_swr_hwep_probe(mut codec: *mut snd_soc_component) -> i32 {
    (0 as i32);
    return (0 as i32);
}

// source line 100
unsafe extern "C" fn btfm_swr_hwep_remove(mut codec: *mut snd_soc_component) {
    (0 as i32);
}

// source line 105
unsafe extern "C" fn btfm_swr_dai_startup(mut dai: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    (0 as i32);
    ret = btfm_swr_hw_init();
    return ret;
}

// source line 116
unsafe extern "C" fn btfm_swr_dai_shutdown(mut dai: *mut core::ffi::c_void, mut id: i32) {
    let mut hwep_info: *mut hwep_data = ((dai) as *mut hwep_data);
    let mut btfmswr: *mut btfmswr = ((dev_get_drvdata((((*(hwep_info)).dev) as *const device))) as *mut btfmswr);
    let mut ret: i32 = (0 as i32);
    let mut port_type: u8 = 0 as u8;
    { {
}
_printk(((b"\x016%s: \n\0".as_ptr()) as *const u8), ((b"btfm_swr_dai_shutdown\0".as_ptr()) as *const u8)) };
    if ((((btfmswr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmswr)))) || ((((*(btfmswr)).p_dai_port) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut soc_port_mapping))))) {
        { {
}
_printk(((b"\x016%s: port shutdown might have called with out open\n\n\0".as_ptr()) as *const u8), ((b"btfm_swr_dai_shutdown\0".as_ptr()) as *const u8)) };
        return;
    }
    match ((id) as i128) {
        0 => '__kf_sw_1: {
            port_type = (((107 as i32)) as u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            port_type = (((102 as i32)) as u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            port_type = (((101 as i32)) as u8);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            port_type = (((104 as i32)) as u8);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            port_type = (((103 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: dai->id is invalid:%d\n\0".as_ptr()) as *const u8), ((b"btfm_swr_dai_shutdown\0".as_ptr()) as *const u8), id) };
            return;
        },
    }
    ret = btfm_swr_disable_port(((*((((&raw mut (*((*(btfmswr)).p_dai_port)).port_info)) as *mut btfmswr_dai_port_info)).wrapping_offset((id) as isize))).port, (*(btfmswr)).num_channels, port_type);
}

// source line 156
unsafe extern "C" fn btfm_swr_dai_hw_params(mut dai: *mut core::ffi::c_void, mut bps: u32, mut direction: u32, mut num_channels: u8) -> i32 {
    let mut hwep_info: *mut hwep_data = ((dai) as *mut hwep_data);
    let mut btfmswr: *mut btfmswr = ((dev_get_drvdata((((*(hwep_info)).dev) as *const device))) as *mut btfmswr);
    (0 as i32);
    (*(btfmswr)).bps = bps;
    (*(btfmswr)).direction = ((direction) as u16);
    (*(btfmswr)).num_channels = num_channels;
    return (0 as i32);
}

// source line 170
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
        if ((((((((((((((((usecase_codec) as i32)) == ((2 as i32)))) || (((((usecase_codec) as i32)) == ((5 as i32)))))) || (((((usecase_codec) as i32)) == ((13 as i32)))))) || (((((usecase_codec) as i32)) == ((4 as i32)))))) || (((((usecase_codec) as i32)) == ((3 as i32)))))) || (((((usecase_codec) as i32)) == ((12 as i32)))))) || (((((usecase_codec) as i32)) == ((14 as i32))))) {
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
_printk(((b"\x016%s: current usecase codec type %s and sampling rate:%u khz\n\0".as_ptr()) as *const u8), ((b"btfm_get_sampling_rate\0".as_ptr()) as *const u8), (*((((&raw mut (codec_text))) as *const *const u8)).wrapping_offset((usecase_codec) as isize)), (*(sampling_rate))) };
}

// source line 204
unsafe extern "C" fn btfm_swr_dai_prepare(mut dai: *mut core::ffi::c_void, mut sampling_rate: u32, mut direction: u32, mut id: i32) -> i32 {
    let mut hwep_info: *mut hwep_data = ((dai) as *mut hwep_data);
    let mut btfmswr: *mut btfmswr = ((dev_get_drvdata((((*(hwep_info)).dev) as *const device))) as *mut btfmswr);
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut port_type: u8 = 0 as u8;
    bt_soc_enable_status = (0 as i32);
    { {
}
_printk(((b"\x016%s: dai->id: %d, dai->rate: %d direction: %d\n\0".as_ptr()) as *const u8), ((b"btfm_swr_dai_prepare\0".as_ptr()) as *const u8), id, sampling_rate, direction) };
    if ((((btfmswr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmswr)))) || ((((*(btfmswr)).p_dai_port) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut soc_port_mapping))))) {
        { {
}
_printk(((b"\x016%s: port open might have called without hw_init\n\n\0".as_ptr()) as *const u8), ((b"btfm_swr_dai_prepare\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    btfm_get_sampling_rate((((&raw mut (sampling_rate))) as *mut u32));
    (*(btfmswr)).sample_rate = sampling_rate;
    match ((id) as i128) {
        0 => '__kf_sw_1: {
            port_type = (((107 as i32)) as u8);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            port_type = (((102 as i32)) as u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            port_type = (((101 as i32)) as u8);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            port_type = (((104 as i32)) as u8);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            port_type = (((103 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: dai->id is invalid:%d\n\0".as_ptr()) as *const u8), ((b"btfm_swr_dai_prepare\0".as_ptr()) as *const u8), id) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    ret = btfm_swr_enable_port(((*((((&raw mut (*((*(btfmswr)).p_dai_port)).port_info)) as *mut btfmswr_dai_port_info)).wrapping_offset((id) as isize))).port, (*(btfmswr)).num_channels, sampling_rate, port_type);
    if ((ret) == ((0 as i32))) {
        bt_soc_enable_status = (1 as i32);
    }
    if ((ret) == (((106 as i32)).wrapping_neg())) {
        { {
}
_printk(((b"\x013%s: channel opened without closing, returning success\n\0".as_ptr()) as *const u8), ((b"btfm_swr_dai_prepare\0".as_ptr()) as *const u8)) };
        ret = (0 as i32);
    }
    return ret;
}

// source line 260
unsafe extern "C" fn btfm_swr_dai_set_channel_map(mut dai: *mut core::ffi::c_void, mut tx_num: u32, mut tx_slot: *mut u32, mut rx_num: u32, mut rx_slot: *mut u32) -> i32 {
    (0 as i32);
    return (0 as i32);
}

// source line 268
unsafe extern "C" fn btfm_swr_dai_get_channel_map(mut dai: *mut core::ffi::c_void, mut tx_num: *mut u32, mut tx_slot: *mut u32, mut rx_num: *mut u32, mut rx_slot: *mut u32, mut id: i32) -> i32 {
    let mut hwep_info: *mut hwep_data = ((dai) as *mut hwep_data);
    let mut btfmswr: *mut btfmswr = ((dev_get_drvdata((((*(hwep_info)).dev) as *const device))) as *mut btfmswr);
    (*(rx_slot)) = (0 as u32);
    (*(tx_slot)) = (0 as u32);
    (*(rx_num)) = (0 as u32);
    (*(tx_num)) = (0 as u32);
    match ((id) as i128) {
        0 | 1 | 4 => '__kf_sw_1: {
            (*(tx_num)) = (((*(btfmswr)).num_channels) as u32);
            (*(tx_slot)) = (((if (((((*(btfmswr)).num_channels) as i32)) == ((2 as i32))) { (3 as i32) } else { (1 as i32) })) as u32);
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            (*(rx_num)) = (((*(btfmswr)).num_channels) as u32);
            (*(rx_slot)) = (((if (((((*(btfmswr)).num_channels) as i32)) == ((2 as i32))) { (3 as i32) } else { (1 as i32) })) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: Unsupported DAI %d\n\0".as_ptr()) as *const u8), ((b"btfm_swr_dai_get_channel_map\0".as_ptr()) as *const u8), id) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_swr_dai_get_configs(mut dai: *mut core::ffi::c_void, mut config: *mut core::ffi::c_void, mut id: u8) -> i32 {
    let mut hwep_info: *mut hwep_data = ((dai) as *mut hwep_data);
    let mut btfmswr: *mut btfmswr = ((dev_get_drvdata((((*(hwep_info)).dev) as *const device))) as *mut btfmswr);
    let mut hwep_config: *mut hwep_dma_configurations = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_dma_configurations);
    { {
}
_printk(((b"\x016%s: DAI id %u\n\0".as_ptr()) as *const u8), ((b"btfm_swr_dai_get_configs\0".as_ptr()) as *const u8), ((id) as i32)) };
    hwep_config = ((config) as *mut hwep_dma_configurations);
    (*(hwep_config)).stream_id = id;
    (*(hwep_config)).sample_rate = (*(btfmswr)).sample_rate;
    (*(hwep_config)).bit_width = (((*(btfmswr)).bps) as u8);
    (*(hwep_config)).codectype = usecase_codec;
    (*(hwep_config)).num_channels = (*(btfmswr)).num_channels;
    (*(hwep_config)).active_channel_mask = (((if (((((*(btfmswr)).num_channels) as i32)) == ((2 as i32))) { (3 as i32) } else { (1 as i32) })) as u8);
    (*(hwep_config)).lpaif = (((5 as i32)) as u8);
    if ((((((id) as i32)) == ((3 as i32)))) || (((((id) as i32)) == ((4 as i32))))) {
        { {
}
_printk(((b"\x016%s: using interface index 2 for DAI id %u\n\0".as_ptr()) as *const u8), ((b"btfm_swr_dai_get_configs\0".as_ptr()) as *const u8), ((id) as i32)) };
        (*(hwep_config)).inf_index = (((2 as i32)) as u8);
    } else {
        { {
}
_printk(((b"\x016%s: using interface index 1 for DAI id %u\n\0".as_ptr()) as *const u8), ((b"btfm_swr_dai_get_configs\0".as_ptr()) as *const u8), ((id) as i32)) };
        (*(hwep_config)).inf_index = (((1 as i32)) as u8);
    }
    return (1 as i32);
}

// source line 450
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_swr_register_hw_ep(mut btfm_swr: *mut btfmswr) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut hwep_info: *mut hwep_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hwep_data);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        dev = (*(btfm_swr)).dev;
        ret = (0 as i32);
        { {
}
_printk(((b"\x016%s: Registering with BTFMCODEC HWEP interface\n\n\0".as_ptr()) as *const u8), ((b"btfm_swr_register_hw_ep\0".as_ptr()) as *const u8)) };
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
_printk(((b"\x013%s: %s: failed to allocate memory\n\n\0".as_ptr()) as *const u8), ((b"btfm_swr_register_hw_ep\0".as_ptr()) as *const u8), ((b"btfm_swr_register_hw_ep\0".as_ptr()) as *const u8)) };
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(hwep_info)).dev = dev;
        sized_strscpy((((&raw mut (*(hwep_info)).driver_name)) as *mut u8), ((b"btfmswr_slave\0".as_ptr()) as *const u8), (((64 as i32)) as u64));
        (*(hwep_info)).drv = (((&raw mut (btfmswr_hw_driver))) as *mut hwep_comp_drv);
        (*(hwep_info)).dai_drv = (((&raw mut (btfmswr_dai_driver))) as *mut hwep_dai_driver);
        (*(hwep_info)).num_dai = (((5 as u64)) as i32);
        { {
}
_printk(((b"\x016%s: num_dai is: %lu\n\0".as_ptr()) as *const u8), ((b"btfm_swr_register_hw_ep\0".as_ptr()) as *const u8), (5 as u64)) };
        (*(hwep_info)).num_mixer_ctrl = (((3 as u64)) as i32);
        (*(hwep_info)).mixer_ctrl = (((((&raw mut (status_controls))) as *mut [snd_kcontrol_new; 3])) as *mut snd_kcontrol_new);
        ret = btfmcodec_register_hw_ep(hwep_info);
        kfree(((hwep_info) as *const core::ffi::c_void));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013%s: failed to register with btfmcodec driver hw interface (%d)\n\0".as_ptr()) as *const u8), ((b"btfm_swr_register_hw_ep\0".as_ptr()) as *const u8), ret) };
            break '__lbl_end;
        }
        { {
}
_printk(((b"\x016%s: Registered succesfull with BTFMCODEC HWEP interface\n\n\0".as_ptr()) as *const u8), ((b"btfm_swr_register_hw_ep\0".as_ptr()) as *const u8)) };
        return ret;
    } // label: end
    return ret;
    0 as i32
}

// source line 488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_swr_unregister_hwep() {
    { {
}
_printk(((b"\x016%s: Unregistered with BTFMCODEC HWEP\tinterface\n\0".as_ptr()) as *const u8), ((b"btfm_swr_unregister_hwep\0".as_ptr()) as *const u8)) };
    btfmcodec_unregister_hw_ep(((b"btfmswr_slave\0".as_ptr()) as *mut u8));
}

