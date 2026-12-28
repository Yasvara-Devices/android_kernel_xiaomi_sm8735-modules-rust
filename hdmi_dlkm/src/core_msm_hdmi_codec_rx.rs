// ===========================================================================
// LAYER 1: Module Core Logic — msm_hdmi_codec_rx
// Source: qcom/opensource/audio-kernel/asoc/codecs/msm_hdmi_codec_rx.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut ext_disp_audio_type_text: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"None\0".as_ptr()) as *const u8);
__init[1] = ((b"HDMI\0".as_ptr()) as *const u8);
__init[2] = ((b"DP\0".as_ptr()) as *const u8);
__init } };
    pub static mut ext_disp_audio_ack_text: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"Disconnect\0".as_ptr()) as *const u8);
__init[1] = ((b"Connect\0".as_ptr()) as *const u8);
__init[2] = ((b"Ack_Enable\0".as_ptr()) as *const u8);
__init } };
    pub static dummy_dma_hardware: snd_pcm_hardware = unsafe { { let mut __init: snd_pcm_hardware = core::mem::zeroed();
__init.info = (((65792 as i32)) as u32);
__init.buffer_bytes_max = (((131072 as i32)) as u64);
__init.period_bytes_min = (4096 as u64);
__init.period_bytes_max = (8192 as u64);
__init.periods_min = (((2 as i32)) as u32);
__init.periods_max = (((128 as i32)) as u32);
__init } };
    pub static ext_disp_audio_type1: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (((1 as i32)) as u8);
__init.shift_r = (((1 as i32)) as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (ext_disp_audio_type_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static ext_disp_audio_ack_state1: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (((1 as i32)) as u8);
__init.shift_r = (((1 as i32)) as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (ext_disp_audio_ack_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static ext_disp_audio_type2: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (((2 as i32)) as u8);
__init.shift_r = (((2 as i32)) as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (ext_disp_audio_type_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static ext_disp_audio_ack_state2: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (((2 as i32)) as u8);
__init.shift_r = (((2 as i32)) as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (ext_disp_audio_ack_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static ext_disp_audio_type3: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (((3 as i32)) as u8);
__init.shift_r = (((3 as i32)) as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (ext_disp_audio_type_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static ext_disp_audio_ack_state3: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (((3 as i32)) as u8);
__init.shift_r = (((3 as i32)) as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (ext_disp_audio_ack_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static mut __kforge_cl_0: msm_ext_disp_device_mxr_ctl = unsafe { { let mut __init: msm_ext_disp_device_mxr_ctl = core::mem::zeroed();
__init.dai_idx = (((1 as i32)) as u32);
__init.bytes_ext.max = (((16 as u64)) as i32);
__init } };
    pub static mut __kforge_cl_1: msm_ext_disp_device_mxr_ctl = unsafe { { let mut __init: msm_ext_disp_device_mxr_ctl = core::mem::zeroed();
__init.dai_idx = (((2 as i32)) as u32);
__init.bytes_ext.max = (((16 as u64)) as i32);
__init } };
    pub static mut __kforge_cl_2: msm_ext_disp_device_mxr_ctl = unsafe { { let mut __init: msm_ext_disp_device_mxr_ctl = core::mem::zeroed();
__init.dai_idx = (((3 as i32)) as u32);
__init.bytes_ext.max = (((16 as u64)) as i32);
__init } };
    pub static mut __kforge_cl_3: msm_ext_disp_device_mxr_ctl = unsafe { { let mut __init: msm_ext_disp_device_mxr_ctl = core::mem::zeroed();
__init.dai_idx = (((4 as i32)) as u32);
__init.bytes_ext.max = (((16 as u64)) as i32);
__init } };
    pub static msm_ext_disp_codec_rx_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 14]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 14]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].access = (((5 as i32)) as u32);
(*__p)[0].iface = (3 as i32);
(*__p)[0].name = ((b"HDMI EDID\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(msm_ext_disp_edid_ctl_info);
(*__p)[0].get = Some(msm_ext_disp_edid_get);
(*__p)[0].private_value = (((3 as i32)) as u64);
(*__p)[1].access = (((5 as i32)) as u32);
(*__p)[1].iface = (3 as i32);
(*__p)[1].name = ((b"HDMI MS EDID\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(msm_ext_disp_edid_ctl_info);
(*__p)[1].get = Some(msm_ext_disp_edid_get);
(*__p)[1].private_value = (((4 as i32)) as u64);
(*__p)[2].access = (((5 as i32)) as u32);
(*__p)[2].iface = (3 as i32);
(*__p)[2].name = ((b"Display Port EDID\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(msm_ext_disp_edid_ctl_info);
(*__p)[2].get = Some(msm_ext_disp_edid_get);
(*__p)[2].private_value = (((1 as i32)) as u64);
(*__p)[3].access = (((5 as i32)) as u32);
(*__p)[3].iface = (3 as i32);
(*__p)[3].name = ((b"Display Port1 EDID\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(msm_ext_disp_edid_ctl_info);
(*__p)[3].get = Some(msm_ext_disp_edid_get);
(*__p)[3].private_value = (((2 as i32)) as u64);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"External Display Type\0".as_ptr()) as *const u8);
(*__p)[4].info = Some(snd_soc_info_enum_double);
(*__p)[4].get = Some(msm_ext_disp_audio_type_get);
(*__p)[4].put = (Option::<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>::None);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (ext_disp_audio_type1))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[5].iface = (2 as i32);
(*__p)[5].name = ((b"External Display1 Type\0".as_ptr()) as *const u8);
(*__p)[5].info = Some(snd_soc_info_enum_double);
(*__p)[5].get = Some(msm_ext_disp_audio_type_get);
(*__p)[5].put = (Option::<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>::None);
*((&raw mut (*__p)[5].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (ext_disp_audio_type2))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[6].iface = (2 as i32);
(*__p)[6].name = ((b"External HDMI Type\0".as_ptr()) as *const u8);
(*__p)[6].info = Some(snd_soc_info_enum_double);
(*__p)[6].get = Some(msm_ext_disp_audio_type_get);
(*__p)[6].put = (Option::<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>::None);
*((&raw mut (*__p)[6].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (ext_disp_audio_type3))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[7].iface = (2 as i32);
(*__p)[7].name = ((b"External Display Audio Ack\0".as_ptr()) as *const u8);
(*__p)[7].info = Some(snd_soc_info_enum_double);
(*__p)[7].get = (Option::<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>::None);
(*__p)[7].put = Some(msm_ext_disp_audio_ack_set);
*((&raw mut (*__p)[7].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (ext_disp_audio_ack_state1))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[8].iface = (2 as i32);
(*__p)[8].name = ((b"External Display1 Audio Ack\0".as_ptr()) as *const u8);
(*__p)[8].info = Some(snd_soc_info_enum_double);
(*__p)[8].get = (Option::<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>::None);
(*__p)[8].put = Some(msm_ext_disp_audio_ack_set);
*((&raw mut (*__p)[8].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (ext_disp_audio_ack_state2))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[9].iface = (2 as i32);
(*__p)[9].name = ((b"External HDMI Audio Ack\0".as_ptr()) as *const u8);
(*__p)[9].info = Some(snd_soc_info_enum_double);
(*__p)[9].get = (Option::<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>::None);
(*__p)[9].put = Some(msm_ext_disp_audio_ack_set);
*((&raw mut (*__p)[9].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (ext_disp_audio_ack_state3))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[10].iface = (2 as i32);
(*__p)[10].name = ((b"External Display Audio Device\0".as_ptr()) as *const u8);
(*__p)[10].info = Some(msm_ext_disp_device_ctl_info);
(*__p)[10].get = Some(msm_ext_disp_audio_device_get);
(*__p)[10].put = Some(msm_ext_disp_audio_device_set);
*((&raw mut (*__p)[10].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_0))) as *mut msm_ext_disp_device_mxr_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[11].iface = (2 as i32);
(*__p)[11].name = ((b"External Display1 Audio Device\0".as_ptr()) as *const u8);
(*__p)[11].info = Some(msm_ext_disp_device_ctl_info);
(*__p)[11].get = Some(msm_ext_disp_audio_device_get);
(*__p)[11].put = Some(msm_ext_disp_audio_device_set);
*((&raw mut (*__p)[11].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_1))) as *mut msm_ext_disp_device_mxr_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[12].iface = (2 as i32);
(*__p)[12].name = ((b"External HDMI Audio Device\0".as_ptr()) as *const u8);
(*__p)[12].info = Some(msm_ext_disp_device_ctl_info);
(*__p)[12].get = Some(msm_ext_disp_audio_device_get);
(*__p)[12].put = Some(msm_ext_disp_audio_device_set);
*((&raw mut (*__p)[12].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_2))) as *mut msm_ext_disp_device_mxr_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[13].iface = (2 as i32);
(*__p)[13].name = ((b"External HDMI MS Audio Device\0".as_ptr()) as *const u8);
(*__p)[13].info = Some(msm_ext_disp_device_ctl_info);
(*__p)[13].get = Some(msm_ext_disp_audio_device_get);
(*__p)[13].put = Some(msm_ext_disp_audio_device_set);
*((&raw mut (*__p)[13].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_3))) as *mut msm_ext_disp_device_mxr_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut msm_ext_disp_audio_codec_rx_dai_ops: snd_soc_dai_ops = unsafe { { let mut __init: snd_soc_dai_ops = core::mem::zeroed();
__init.startup = Some(msm_ext_disp_audio_codec_rx_dai_startup);
__init.hw_params = Some(msm_ext_disp_audio_codec_rx_dai_hw_params);
__init.shutdown = Some(msm_ext_disp_audio_codec_rx_dai_shutdown);
__init } };
    pub static mut msm_ext_disp_audio_codec_rx_dais: [snd_soc_dai_driver; 4] = unsafe { { let mut __init: [snd_soc_dai_driver; 4] = core::mem::zeroed();
__init[0].name = ((b"msm_hdmi_audio_codec_rx_dai\0".as_ptr()) as *const u8);
__init[0].id = (((3 as i32)) as u32);
__init[0].playback.stream_name = ((b"HDMI Playback\0".as_ptr()) as *const u8);
__init[0].playback.channels_min = (((1 as i32)) as u32);
__init[0].playback.channels_max = (((8 as i32)) as u32);
__init[0].playback.rate_min = (((48000 as i32)) as u32);
__init[0].playback.rate_max = (((48000 as i32)) as u32);
__init[0].playback.rates = (128 as u32);
__init[0].playback.formats = (4 as u64);
__init[0].ops = (((((&raw mut (msm_ext_disp_audio_codec_rx_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[1].name = ((b"msm_hdmi_ms_audio_codec_rx_dai\0".as_ptr()) as *const u8);
__init[1].id = (((4 as i32)) as u32);
__init[1].playback.stream_name = ((b"HDMI MS Playback\0".as_ptr()) as *const u8);
__init[1].playback.channels_min = (((1 as i32)) as u32);
__init[1].playback.channels_max = (((8 as i32)) as u32);
__init[1].playback.rate_min = (((48000 as i32)) as u32);
__init[1].playback.rate_max = (((48000 as i32)) as u32);
__init[1].playback.rates = (128 as u32);
__init[1].playback.formats = (4 as u64);
__init[1].ops = (((((&raw mut (msm_ext_disp_audio_codec_rx_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[2].name = ((b"msm_dp_audio_codec_rx_dai\0".as_ptr()) as *const u8);
__init[2].id = (((1 as i32)) as u32);
__init[2].playback.stream_name = ((b"Display Port Playback\0".as_ptr()) as *const u8);
__init[2].playback.channels_min = (((1 as i32)) as u32);
__init[2].playback.channels_max = (((8 as i32)) as u32);
__init[2].playback.rate_min = (((32000 as i32)) as u32);
__init[2].playback.rate_max = (((192000 as i32)) as u32);
__init[2].playback.rates = (7904 as u32);
__init[2].playback.formats = (4294967364 as u64);
__init[2].ops = (((((&raw mut (msm_ext_disp_audio_codec_rx_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[3].name = ((b"msm_dp_audio_codec_rx1_dai\0".as_ptr()) as *const u8);
__init[3].id = (((2 as i32)) as u32);
__init[3].playback.stream_name = ((b"Display Port1 Playback\0".as_ptr()) as *const u8);
__init[3].playback.channels_min = (((1 as i32)) as u32);
__init[3].playback.channels_max = (((8 as i32)) as u32);
__init[3].playback.rate_min = (((32000 as i32)) as u32);
__init[3].playback.rate_max = (((192000 as i32)) as u32);
__init[3].playback.rates = (7904 as u32);
__init[3].playback.formats = (4294967364 as u64);
__init[3].ops = (((((&raw mut (msm_ext_disp_audio_codec_rx_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init } };
    pub static msm_ext_disp_codec_rx_driver: snd_soc_component_driver = unsafe { { let mut __init: snd_soc_component_driver = core::mem::zeroed();
__init.name = ((b"HDMI_codec\0".as_ptr()) as *const u8);
__init.probe = Some(msm_ext_disp_audio_codec_rx_probe);
__init.remove = Some(msm_ext_disp_audio_codec_rx_remove);
__init.controls = (((((&raw const (msm_ext_disp_codec_rx_controls))) as *const [snd_kcontrol_new; 14])) as *const snd_kcontrol_new);
__init.num_controls = (((14 as u64)) as u32);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static msm_ext_disp_audio_codec_rx_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 109u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 101u8;
__init[0].compatible[10] = 120u8;
__init[0].compatible[11] = 116u8;
__init[0].compatible[12] = 45u8;
__init[0].compatible[13] = 100u8;
__init[0].compatible[14] = 105u8;
__init[0].compatible[15] = 115u8;
__init[0].compatible[16] = 112u8;
__init[0].compatible[17] = 45u8;
__init[0].compatible[18] = 97u8;
__init[0].compatible[19] = 117u8;
__init[0].compatible[20] = 100u8;
__init[0].compatible[21] = 105u8;
__init[0].compatible[22] = 111u8;
__init[0].compatible[23] = 45u8;
__init[0].compatible[24] = 99u8;
__init[0].compatible[25] = 111u8;
__init[0].compatible[26] = 100u8;
__init[0].compatible[27] = 101u8;
__init[0].compatible[28] = 99u8;
__init[0].compatible[29] = 45u8;
__init[0].compatible[30] = 114u8;
__init[0].compatible[31] = 120u8;
__init } };
    pub static mut msm_ext_disp_audio_codec_rx_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"msm-ext-disp-audio-codec-rx\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (msm_ext_disp_audio_codec_rx_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.probe = Some(msm_ext_disp_audio_codec_rx_plat_probe);
__init.remove = Some(msm_ext_disp_audio_codec_rx_plat_remove);
__init } };
}
use __globals::ext_disp_audio_type_text;
use __globals::ext_disp_audio_ack_text;
use __globals::dummy_dma_hardware;
use __globals::ext_disp_audio_type1;
use __globals::ext_disp_audio_ack_state1;
use __globals::ext_disp_audio_type2;
use __globals::ext_disp_audio_ack_state2;
use __globals::ext_disp_audio_type3;
use __globals::ext_disp_audio_ack_state3;
use __globals::__kforge_cl_0;
use __globals::__kforge_cl_1;
use __globals::__kforge_cl_2;
use __globals::__kforge_cl_3;
use __globals::msm_ext_disp_codec_rx_controls;
use __globals::msm_ext_disp_audio_codec_rx_dai_ops;
use __globals::msm_ext_disp_audio_codec_rx_dais;
use __globals::msm_ext_disp_codec_rx_driver;
use __globals::msm_ext_disp_audio_codec_rx_dt_match;
use __globals::msm_ext_disp_audio_codec_rx_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_hdmi_dlkm__of__msm_ext_disp_audio_codec_rx_dt_match\n.set __mod_device_table__kmod_hdmi_dlkm__of__msm_ext_disp_audio_codec_rx_dt_match, msm_ext_disp_audio_codec_rx_dt_match\n.type __mod_device_table__kmod_hdmi_dlkm__of__msm_ext_disp_audio_codec_rx_dt_match, %object\n.size __mod_device_table__kmod_hdmi_dlkm__of__msm_ext_disp_audio_codec_rx_dt_match, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, msm_ext_disp_audio_codec_rx_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, msm_ext_disp_audio_codec_rx_exit");

// source line 110
unsafe extern "C" fn msm_ext_disp_edid_ctl_info(mut kcontrol: *mut snd_kcontrol, mut uinfo: *mut snd_ctl_elem_info) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut codec_data: *mut msm_ext_disp_audio_codec_rx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_audio_codec_rx_data);
    let mut edid_blk: msm_ext_disp_audio_edid_blk = core::mem::zeroed::<msm_ext_disp_audio_edid_blk>();
    let mut rc: i32 = (0 as i32);
    let mut codec_info: msm_ext_disp_codec_id = core::mem::zeroed::<msm_ext_disp_codec_id>();
    let mut dai_id: i32 = (((*(kcontrol)).private_value) as i32);
    let mut r#type: i32 = 0 as i32;
    codec_data = ((snd_soc_component_get_drvdata(component)) as *mut msm_ext_disp_audio_codec_rx_data);
    if (!(!(codec_data).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_ext_disp_edid_ctl_info\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: codec_data is NULL\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_edid_ctl_info\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    mutex_lock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
    if ((((dai_id) == ((3 as i32)))) || (((dai_id) == ((4 as i32))))) {
        r#type = (((40 as u32)) as i32);
    } else {
        r#type = (((44 as u32)) as i32);
    }
    (codec_info).r#type = ((r#type) as u32);
    (codec_info).ctrl_id = (*((((&raw mut (*(codec_data)).ctl)) as *mut i32)).wrapping_offset((dai_id) as isize));
    (codec_info).stream_id = (*((((&raw mut (*(codec_data)).stream)) as *mut i32)).wrapping_offset((dai_id) as isize));
    rc = msm_ext_disp_select_audio_codec((*(codec_data)).ext_disp_core_pdev, (((&raw mut (codec_info))) as *mut msm_ext_disp_codec_id));
    if (((!((((*(codec_data)).ext_disp_ops).get_audio_edid_blk).is_some()))) || ((rc) != 0)) {
        {  };
        (*(uinfo)).r#type = (4 as i32);
        (*(uinfo)).count = (0 as u32);
        mutex_unlock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
        return (0 as i32);
    }
    rc = ((((*(codec_data)).ext_disp_ops).get_audio_edid_blk).unwrap_unchecked())((*(codec_data)).ext_disp_core_pdev, (((&raw mut (edid_blk))) as *mut msm_ext_disp_audio_edid_blk));
    mutex_unlock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
    if ((rc) >= ((0 as i32))) {
        (*(uinfo)).r#type = (4 as i32);
        (*(uinfo)).count = (((edid_blk).audio_data_blk_size).wrapping_add((edid_blk).spk_alloc_data_blk_size));
    }
    {  };
    return rc;
}

// source line 162
unsafe extern "C" fn msm_ext_disp_edid_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut codec_data: *mut msm_ext_disp_audio_codec_rx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_audio_codec_rx_data);
    let mut edid_blk: msm_ext_disp_audio_edid_blk = core::mem::zeroed::<msm_ext_disp_audio_edid_blk>();
    let mut codec_info: msm_ext_disp_codec_id = core::mem::zeroed::<msm_ext_disp_codec_id>();
    let mut rc: i32 = (0 as i32);
    let mut dai_id: i32 = (((*(kcontrol)).private_value) as i32);
    let mut r#type: i32 = 0 as i32;
    codec_data = ((snd_soc_component_get_drvdata(component)) as *mut msm_ext_disp_audio_codec_rx_data);
    if (!(!(codec_data).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_ext_disp_edid_get\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: codec_data is NULL\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_edid_get\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    mutex_lock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
    if ((((dai_id) == ((3 as i32)))) || (((dai_id) == ((4 as i32))))) {
        r#type = (((40 as u32)) as i32);
    } else {
        r#type = (((44 as u32)) as i32);
    }
    (codec_info).r#type = ((r#type) as u32);
    (codec_info).ctrl_id = (*((((&raw mut (*(codec_data)).ctl)) as *mut i32)).wrapping_offset((dai_id) as isize));
    (codec_info).stream_id = (*((((&raw mut (*(codec_data)).stream)) as *mut i32)).wrapping_offset((dai_id) as isize));
    rc = msm_ext_disp_select_audio_codec((*(codec_data)).ext_disp_core_pdev, (((&raw mut (codec_info))) as *mut msm_ext_disp_codec_id));
    if (((!((((*(codec_data)).ext_disp_ops).get_audio_edid_blk).is_some()))) || ((rc) != 0)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_ext_disp_edid_get\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: codec_data or get_audio_edid_blk() is NULL\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_edid_get\0".as_ptr()) as *const u8));
 };
            }
        }
        mutex_unlock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    rc = ((((*(codec_data)).ext_disp_ops).get_audio_edid_blk).unwrap_unchecked())((*(codec_data)).ext_disp_core_pdev, (((&raw mut (edid_blk))) as *mut msm_ext_disp_audio_edid_blk));
    mutex_unlock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
    if ((rc) >= ((0 as i32))) {
        if (((512u64)) < ((((((edid_blk).audio_data_blk_size).wrapping_add((edid_blk).spk_alloc_data_blk_size))) as u64))) {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_ext_disp_edid_get\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Not enough memory to copy EDID data\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_edid_get\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        memcpy((((((&raw mut (((*(ucontrol)).value).bytes).data)) as *mut u8)) as *mut core::ffi::c_void), (((edid_blk).audio_data_blk) as *const core::ffi::c_void), (((edid_blk).audio_data_blk_size) as u64));
        memcpy(((((((&raw mut (((*(ucontrol)).value).bytes).data)) as *mut u8)).wrapping_offset(((edid_blk).audio_data_blk_size) as isize)) as *mut core::ffi::c_void), (((edid_blk).spk_alloc_data_blk) as *const core::ffi::c_void), (((edid_blk).spk_alloc_data_blk_size) as u64));
        {  };
    }
    return rc;
}

// source line 227
unsafe extern "C" fn msm_ext_disp_audio_type_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut codec_data: *mut msm_ext_disp_audio_codec_rx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_audio_codec_rx_data);
    let mut cable_state: u32 = 0 as u32;
    let mut disp_type: u32 = 0 as u32;
    let mut codec_info: msm_ext_disp_codec_id = core::mem::zeroed::<msm_ext_disp_codec_id>();
    let mut rc: i32 = 0 as i32;
    let mut dai_id: i32 = 0 as i32;
    let mut r#type: i32 = 0 as i32;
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
    static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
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
    static mut _rs__5: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_done: {
        '__lbl_cable_err: {
            component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
            rc = (0 as i32);
            dai_id = (((*((((*(kcontrol)).private_value) as *mut soc_enum))).shift_l) as i32);
            codec_data = ((snd_soc_component_get_drvdata(component)) as *mut msm_ext_disp_audio_codec_rx_data);
            if (!(!(codec_data).is_null())) {
                {
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_type_get\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: codec_data is NULL\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_type_get\0".as_ptr()) as *const u8));
 };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            {  };
            mutex_lock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
            if ((((dai_id) == ((3 as i32)))) || (((dai_id) == ((4 as i32))))) {
                r#type = (((40 as u32)) as i32);
            } else {
                r#type = (((44 as u32)) as i32);
            }
            (codec_info).r#type = ((r#type) as u32);
            (codec_info).ctrl_id = (*((((&raw mut (*(codec_data)).ctl)) as *mut i32)).wrapping_offset((dai_id) as isize));
            (codec_info).stream_id = (*((((&raw mut (*(codec_data)).stream)) as *mut i32)).wrapping_offset((dai_id) as isize));
            rc = msm_ext_disp_select_audio_codec((*(codec_data)).ext_disp_core_pdev, (((&raw mut (codec_info))) as *mut msm_ext_disp_codec_id));
            if (((((!((((*(codec_data)).ext_disp_ops).get_audio_edid_blk).is_some()))) || ((!((((*(codec_data)).ext_disp_ops).get_intf_id).is_some()))))) || ((rc) != 0)) {
                {
                    if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_type_get\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: get_audio_edid_blk() or get_intf_id is NULL\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_type_get\0".as_ptr()) as *const u8));
 };
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_cable_err;
            }
            cable_state = ((((((*(codec_data)).ext_disp_ops).cable_status).unwrap_unchecked())((*(codec_data)).ext_disp_core_pdev, (((1 as i32)) as u32))) as u32);
            if ((cable_state) < ((0 as u32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_type_get\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Error retrieving cable state from ext_disp, err:%d\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_type_get\0".as_ptr()) as *const u8), cable_state);
 };
                    }
                }
                rc = ((cable_state) as i32);
                break '__lbl_cable_err;
            }
            (*((((&raw mut (*(codec_data)).cable_status)) as *mut i32)).wrapping_offset((dai_id) as isize)) = ((cable_state) as i32);
            if ((cable_state) == ((0 as u32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_type_get\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Display cable disconnected\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_type_get\0".as_ptr()) as *const u8));
 };
                    }
                }
                (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (0 as i64);
                rc = (0 as i32);
                break '__lbl_cable_err;
            }
            disp_type = ((((((*(codec_data)).ext_disp_ops).get_intf_id).unwrap_unchecked())((*(codec_data)).ext_disp_core_pdev)) as u32);
            mutex_unlock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
            if ((disp_type) >= ((0 as u32))) {
                match ((disp_type) as i128) {
                    44 => '__kf_sw_1: {
                        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as i64);
                        rc = (0 as i32);
                        break '__kf_sw_1;
                    },
                    40 => '__kf_sw_1: {
                        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as i64);
                        rc = (0 as i32);
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        rc = ((22 as i32)).wrapping_neg();
                        {
                            if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_type_get\0".as_ptr()) as *const u8))) != 0 {
                                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid disp_type:%d\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_type_get\0".as_ptr()) as *const u8), disp_type);
 };
                            }
                        }
                        break '__lbl_done;
                    },
                }
                {  };
            } else {
                {
                    if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_type_get\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Error retrieving disp_type from ext_disp, err:%d\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_type_get\0".as_ptr()) as *const u8), disp_type);
 };
                    }
                }
                rc = ((disp_type) as i32);
            }
            return rc;
        } // label: cable_err
        mutex_unlock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
    } // label: done
    return rc;
    0 as i32
}

// source line 319
unsafe extern "C" fn msm_ext_disp_audio_ack_set(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut codec_data: *mut msm_ext_disp_audio_codec_rx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_audio_codec_rx_data);
    let mut ack_state: u32 = 0 as u32;
    let mut codec_info: msm_ext_disp_codec_id = core::mem::zeroed::<msm_ext_disp_codec_id>();
    let mut rc: i32 = 0 as i32;
    let mut dai_id: i32 = 0 as i32;
    let mut r#type: i32 = 0 as i32;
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
    static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_err: {
        component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
        ack_state = (0 as u32);
        rc = (0 as i32);
        dai_id = (((*((((*(kcontrol)).private_value) as *mut soc_enum))).shift_l) as i32);
        codec_data = ((snd_soc_component_get_drvdata(component)) as *mut msm_ext_disp_audio_codec_rx_data);
        if (!(!(codec_data).is_null())) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_ack_set\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: codec_data is NULL\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_ack_set\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {  };
        mutex_lock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
        if ((((dai_id) == ((3 as i32)))) || (((dai_id) == ((4 as i32))))) {
            r#type = (((40 as u32)) as i32);
        } else {
            r#type = (((44 as u32)) as i32);
        }
        (codec_info).r#type = ((r#type) as u32);
        (codec_info).ctrl_id = (*((((&raw mut (*(codec_data)).ctl)) as *mut i32)).wrapping_offset((dai_id) as isize));
        (codec_info).stream_id = (*((((&raw mut (*(codec_data)).stream)) as *mut i32)).wrapping_offset((dai_id) as isize));
        rc = msm_ext_disp_select_audio_codec((*(codec_data)).ext_disp_core_pdev, (((&raw mut (codec_info))) as *mut msm_ext_disp_codec_id));
        if (((!((((*(codec_data)).ext_disp_ops).acknowledge).is_some()))) || ((rc) != 0)) {
            {
                if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_ack_set\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: codec_data ops acknowledge() is NULL\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_ack_set\0".as_ptr()) as *const u8));
 };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        match (((*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i128) {
            0 => '__kf_sw_1: {
                ack_state = (0 as u32);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                ack_state = (((1 as u64)) as u32);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                ack_state = (((48 as u64)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                rc = ((22 as i32)).wrapping_neg();
                {
                    if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_ack_set\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: invalid value %d for mixer ctl\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_ack_set\0".as_ptr()) as *const u8), (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
                    }
                }
                break '__lbl_err;
            },
        }
        {  };
        rc = ((((*(codec_data)).ext_disp_ops).acknowledge).unwrap_unchecked())((*(codec_data)).ext_disp_core_pdev, ack_state);
        mutex_unlock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
        if ((rc) < ((0 as i32))) {
            {
                if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_ack_set\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: error from acknowledge(), err:%d\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_ack_set\0".as_ptr()) as *const u8), rc);
 };
                }
            }
        }
        return rc;
    } // label: err
    mutex_unlock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 393
unsafe extern "C" fn msm_ext_disp_device_ctl_info(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_info) -> i32 {
    (*(ucontrol)).r#type = (2 as i32);
    (*(ucontrol)).count = (((2 as i32)) as u32);
    return (0 as i32);
}

// source line 402
unsafe extern "C" fn msm_ext_disp_audio_device_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut ctl: *mut msm_ext_disp_device_mxr_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_device_mxr_ctl);
    let mut codec_data: *mut msm_ext_disp_audio_codec_rx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_audio_codec_rx_data);
    let mut rc: i32 = 0 as i32;
    let mut dai_id: i32 = 0 as i32;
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
    '__lbl_done: {
        component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
        ctl = (((*(kcontrol)).private_value) as *mut msm_ext_disp_device_mxr_ctl);
        rc = (0 as i32);
        dai_id = (((*(ctl)).dai_idx) as i32);
        if ((((dai_id) < ((0 as i32)))) || (((dai_id) >= ((5 as i32))))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_device_get\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: invalid dai id: %d\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_device_get\0".as_ptr()) as *const u8), dai_id);
 };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        codec_data = ((snd_soc_component_get_drvdata(component)) as *mut msm_ext_disp_audio_codec_rx_data);
        if (!(!(codec_data).is_null())) {
            {
                if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_device_get\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: codec_data or ops acknowledge() is NULL\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_device_get\0".as_ptr()) as *const u8));
 };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(codec_data)).ctl)) as *mut i32)).wrapping_offset((dai_id) as isize))) as i64);
        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((1 as i32)) as isize)) = (((*((((&raw mut (*(codec_data)).stream)) as *mut i32)).wrapping_offset((dai_id) as isize))) as i64);
    } // label: done
    return rc;
    0 as i32
}

// source line 435
unsafe extern "C" fn msm_ext_disp_audio_device_set(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut codec_data: *mut msm_ext_disp_audio_codec_rx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_audio_codec_rx_data);
    let mut rc: i32 = 0 as i32;
    let mut ctl: *mut msm_ext_disp_device_mxr_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_device_mxr_ctl);
    let mut dai_id: i32 = 0 as i32;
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
    static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_done: {
        component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
        rc = (0 as i32);
        ctl = (((*(kcontrol)).private_value) as *mut msm_ext_disp_device_mxr_ctl);
        dai_id = (((*(ctl)).dai_idx) as i32);
        if ((((dai_id) < ((0 as i32)))) || (((dai_id) > ((5 as i32))))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_device_set\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: invalid dai id: %d\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_device_set\0".as_ptr()) as *const u8), dai_id);
 };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        codec_data = ((snd_soc_component_get_drvdata(component)) as *mut msm_ext_disp_audio_codec_rx_data);
        if (!(!(codec_data).is_null())) {
            {
                if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_device_set\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: codec_data or ops acknowledge() is NULL\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_device_set\0".as_ptr()) as *const u8));
 };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        if (((((((((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) > ((((1 as i32)) as i64)))) || ((((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((1 as i32)) as isize))) > ((((2 as i32)) as i64)))))) || ((((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) < ((0 as i64)))))) || ((((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((1 as i32)) as isize))) < ((0 as i64))))) {
            {
                if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_device_set\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: DP audio control index invalid\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_device_set\0".as_ptr()) as *const u8));
 };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        mutex_lock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
        (*((((&raw mut (*(codec_data)).ctl)) as *mut i32)).wrapping_offset((dai_id) as isize)) = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
        (*((((&raw mut (*(codec_data)).stream)) as *mut i32)).wrapping_offset((dai_id) as isize)) = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((1 as i32)) as isize))) as i32);
        mutex_unlock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
    } // label: done
    return rc;
    0 as i32
}

// source line 545
unsafe extern "C" fn msm_ext_disp_audio_codec_rx_dai_startup(mut substream: *mut snd_pcm_substream, mut dai: *mut snd_soc_dai) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut codec_info: msm_ext_disp_codec_id = core::mem::zeroed::<msm_ext_disp_codec_id>();
    let mut codec_data: *mut msm_ext_disp_audio_codec_rx_data = ((dev_get_drvdata((((*((*(dai)).component)).dev) as *const device))) as *mut msm_ext_disp_audio_codec_rx_data);
    let mut r#type: i32 = 0 as i32;
    let mut rtd: *mut snd_soc_pcm_runtime = snd_soc_substream_to_rtd(((substream) as *const snd_pcm_substream));
    if (!(!(codec_data).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_codec_rx_dai_startup\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(dai)).dev) as *const device), ((b"%s() codec_data is null\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_codec_rx_dai_startup\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!((snd_soc_dai_link::__bf_get_no_pcm((((*(rtd)).dai_link) as *const snd_soc_dai_link))) != 0)) {
        snd_soc_set_runtime_hwparams(substream, (((&raw const (dummy_dma_hardware))) as *const snd_pcm_hardware));
    }
    {  };
    mutex_lock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
    if (((((*(dai)).id) == ((3 as i32)))) || ((((*(dai)).id) == ((4 as i32))))) {
        r#type = (((40 as u32)) as i32);
    } else {
        r#type = (((44 as u32)) as i32);
    }
    (codec_info).r#type = ((r#type) as u32);
    (codec_info).ctrl_id = (*((((&raw mut (*(codec_data)).ctl)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize));
    (codec_info).stream_id = (*((((&raw mut (*(codec_data)).stream)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize));
    rc = msm_ext_disp_select_audio_codec((*(codec_data)).ext_disp_core_pdev, (((&raw mut (codec_info))) as *mut msm_ext_disp_codec_id));
    if (((!((((*(codec_data)).ext_disp_ops).cable_status).is_some()))) || ((rc) != 0)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_codec_rx_dai_startup\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(dai)).dev) as *const device), ((b"%s() cable_status is null\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_codec_rx_dai_startup\0".as_ptr()) as *const u8));
 };
            }
        }
        mutex_unlock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(codec_data)).cable_status)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize)) = ((((*(codec_data)).ext_disp_ops).cable_status).unwrap_unchecked())((*(codec_data)).ext_disp_core_pdev, (((1 as i32)) as u32));
    mutex_unlock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
    if (((*((((&raw mut (*(codec_data)).cable_status)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize))) < ((0 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_codec_rx_dai_startup\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(dai)).dev) as *const device), ((b"%s() ext disp core is not ready (ret val = %d)\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_codec_rx_dai_startup\0".as_ptr()) as *const u8), (*((((&raw mut (*(codec_data)).cable_status)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize)));
 };
            }
        }
        ret = (*((((&raw mut (*(codec_data)).cable_status)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize));
    } else {
        if (!(((*((((&raw mut (*(codec_data)).cable_status)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize))) != 0)) {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_codec_rx_dai_startup\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(dai)).dev) as *const device), ((b"%s() ext disp cable is not connected (ret val = %d)\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_codec_rx_dai_startup\0".as_ptr()) as *const u8), (*((((&raw mut (*(codec_data)).cable_status)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize)));
 };
                }
            }
            ret = ((19 as i32)).wrapping_neg();
        }
    }
    return ret;
}

// source line 608
unsafe extern "C" fn msm_ext_disp_audio_codec_rx_dai_hw_params(mut substream: *mut snd_pcm_substream, mut params: *mut snd_pcm_hw_params, mut dai: *mut snd_soc_dai) -> i32 {
    let mut channel_allocation: u32 = 0 as u32;
    let mut level_shift: u32 = 0 as u32;
    let mut down_mix: bool = false;
    let mut num_channels: u32 = 0 as u32;
    let mut codec_info: msm_ext_disp_codec_id = core::mem::zeroed::<msm_ext_disp_codec_id>();
    let mut rc: i32 = 0 as i32;
    let mut audio_setup_params: msm_ext_disp_audio_setup_params = core::mem::zeroed::<msm_ext_disp_audio_setup_params>();
    let mut r#type: i32 = 0 as i32;
    let mut codec_data: *mut msm_ext_disp_audio_codec_rx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_audio_codec_rx_data);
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
    static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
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
    static mut _rs__5: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_end: {
        channel_allocation = (0 as u32);
        level_shift = (0 as u32);
        down_mix = ((0 as i32)) != 0;
        num_channels = params_channels(((params) as *const snd_pcm_hw_params));
        rc = (0 as i32);
        audio_setup_params = { let mut __init: msm_ext_disp_audio_setup_params = core::mem::zeroed();
__init.sample_rate_hz = (0 as u32);
__init };
        codec_data = ((dev_get_drvdata((((*((*(dai)).component)).dev) as *const device))) as *mut msm_ext_disp_audio_codec_rx_data);
        if (!(!(codec_data).is_null())) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_codec_rx_dai_hw_params\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(dai)).dev) as *const device), ((b"%s() codec_data is null\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_codec_rx_dai_hw_params\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {  };
        mutex_lock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
        if (((((*(dai)).id) == ((3 as i32)))) || ((((*(dai)).id) == ((4 as i32))))) {
            r#type = (((40 as u32)) as i32);
        } else {
            r#type = (((44 as u32)) as i32);
        }
        (codec_info).r#type = ((r#type) as u32);
        (codec_info).ctrl_id = (*((((&raw mut (*(codec_data)).ctl)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize));
        (codec_info).stream_id = (*((((&raw mut (*(codec_data)).stream)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize));
        rc = msm_ext_disp_select_audio_codec((*(codec_data)).ext_disp_core_pdev, (((&raw mut (codec_info))) as *mut msm_ext_disp_codec_id));
        if (((!((((*(codec_data)).ext_disp_ops).audio_info_setup).is_some()))) || ((rc) != 0)) {
            {
                if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_codec_rx_dai_hw_params\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(dai)).dev) as *const device), ((b"%s: audio_info_setup is null\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_codec_rx_dai_hw_params\0".as_ptr()) as *const u8));
 };
                }
            }
            mutex_unlock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_unlock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
        if (((*((((&raw mut (*(codec_data)).cable_status)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize))) < ((0 as i32))) {
            {
                if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_codec_rx_dai_hw_params\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(dai)).dev) as *const device), ((b"%s() ext disp core is not ready (ret val = %d)\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_codec_rx_dai_hw_params\0".as_ptr()) as *const u8), (*((((&raw mut (*(codec_data)).cable_status)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize)));
 };
                }
            }
            return (*((((&raw mut (*(codec_data)).cable_status)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize));
        } else {
            if (!(((*((((&raw mut (*(codec_data)).cable_status)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize))) != 0)) {
                {
                    if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_codec_rx_dai_hw_params\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(dai)).dev) as *const device), ((b"%s() ext disp cable is not connected (ret val = %d)\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_codec_rx_dai_hw_params\0".as_ptr()) as *const u8), (*((((&raw mut (*(codec_data)).cable_status)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize)));
 };
                    }
                }
                return ((19 as i32)).wrapping_neg();
            }
        }
        match ((num_channels) as i128) {
            2 => '__kf_sw_1: {
                channel_allocation = (0 as u32);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                channel_allocation = (((2 as i32)) as u32);
                (audio_setup_params).sample_present = (((3 as i32)) as u32);
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                channel_allocation = (((6 as i32)) as u32);
                (audio_setup_params).sample_present = (((7 as i32)) as u32);
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                channel_allocation = (((10 as i32)) as u32);
                (audio_setup_params).sample_present = (((7 as i32)) as u32);
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                channel_allocation = (((11 as i32)) as u32);
                (audio_setup_params).sample_present = (((7 as i32)) as u32);
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                channel_allocation = (((18 as i32)) as u32);
                (audio_setup_params).sample_present = (((15 as i32)) as u32);
                break '__kf_sw_1;
            },
            8 => '__kf_sw_1: {
                channel_allocation = (((19 as i32)) as u32);
                (audio_setup_params).sample_present = (((15 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_codec_rx_dai_hw_params\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(dai)).dev) as *const device), ((b"invalid Channels = %u\n\0".as_ptr()) as *const u8), num_channels);
 };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            },
        }
        {  };
        (audio_setup_params).sample_rate_hz = params_rate(((params) as *const snd_pcm_hw_params));
        (audio_setup_params).num_of_channels = num_channels;
        (audio_setup_params).channel_allocation = channel_allocation;
        (audio_setup_params).level_shift = level_shift;
        (audio_setup_params).down_mix = down_mix;
        mutex_lock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
        (codec_info).r#type = ((r#type) as u32);
        (codec_info).ctrl_id = (*((((&raw mut (*(codec_data)).ctl)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize));
        (codec_info).stream_id = (*((((&raw mut (*(codec_data)).stream)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize));
        rc = msm_ext_disp_select_audio_codec((*(codec_data)).ext_disp_core_pdev, (((&raw mut (codec_info))) as *mut msm_ext_disp_codec_id));
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = ((((*(codec_data)).ext_disp_ops).audio_info_setup).unwrap_unchecked())((*(codec_data)).ext_disp_core_pdev, (((&raw mut (audio_setup_params))) as *mut msm_ext_disp_audio_setup_params));
    } // label: end
    mutex_unlock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
    if ((rc) < ((0 as i32))) {
        {
            if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_codec_rx_dai_hw_params\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(dai)).dev) as *const device), ((b"%s() ext disp core is not ready, rc: %d\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_codec_rx_dai_hw_params\0".as_ptr()) as *const u8), rc);
 };
            }
        }
    }
    return rc;
    0 as i32
}

// source line 727
unsafe extern "C" fn msm_ext_disp_audio_codec_rx_dai_shutdown(mut substream: *mut snd_pcm_substream, mut dai: *mut snd_soc_dai) {
    let mut rc: i32 = (0 as i32);
    let mut codec_info: msm_ext_disp_codec_id = core::mem::zeroed::<msm_ext_disp_codec_id>();
    let mut codec_data: *mut msm_ext_disp_audio_codec_rx_data = ((dev_get_drvdata((((*((*(dai)).component)).dev) as *const device))) as *mut msm_ext_disp_audio_codec_rx_data);
    let mut r#type: i32 = 0 as i32;
    if (!(!(codec_data).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_codec_rx_dai_shutdown\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(dai)).dev) as *const device), ((b"%s() codec_data is null\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_codec_rx_dai_shutdown\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    {  };
    mutex_lock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
    if (((((*(dai)).id) == ((3 as i32)))) || ((((*(dai)).id) == ((4 as i32))))) {
        r#type = (((40 as u32)) as i32);
    } else {
        r#type = (((44 as u32)) as i32);
    }
    (codec_info).r#type = ((r#type) as u32);
    (codec_info).ctrl_id = (*((((&raw mut (*(codec_data)).ctl)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize));
    (codec_info).stream_id = (*((((&raw mut (*(codec_data)).stream)) as *mut i32)).wrapping_offset(((*(dai)).id) as isize));
    rc = msm_ext_disp_select_audio_codec((*(codec_data)).ext_disp_core_pdev, (((&raw mut (codec_info))) as *mut msm_ext_disp_codec_id));
    if (((((!((((*(codec_data)).ext_disp_ops).teardown_done).is_some()))) || ((!((((*(codec_data)).ext_disp_ops).cable_status).is_some()))))) || ((rc) != 0)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_codec_rx_dai_shutdown\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(dai)).dev) as *const device), ((b"%s: teardown_done or cable_status is null\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_codec_rx_dai_shutdown\0".as_ptr()) as *const u8));
 };
            }
        }
        mutex_unlock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
        return;
    }
    rc = ((((*(codec_data)).ext_disp_ops).cable_status).unwrap_unchecked())((*(codec_data)).ext_disp_core_pdev, (0 as u32));
    if ((rc) < ((0 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_ext_disp_audio_codec_rx_dai_shutdown\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(dai)).dev) as *const device), ((b"%s: ext disp core had problems releasing audio flag\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_codec_rx_dai_shutdown\0".as_ptr()) as *const u8));
 };
            }
        }
    }
    ((((*(codec_data)).ext_disp_ops).teardown_done).unwrap_unchecked())((*(codec_data)).ext_disp_core_pdev);
    mutex_unlock((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
}

// source line 778
unsafe extern "C" fn msm_ext_disp_audio_codec_rx_probe(mut component: *mut snd_soc_component) -> i32 {
    let mut codec_data: *mut msm_ext_disp_audio_codec_rx_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_ext_disp_audio_codec_rx_data);
    let mut of_node_parent: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    codec_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((152u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((152u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_ext_disp_audio_codec_rx_data);
    if (!(!(codec_data).is_null())) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s(): fail to allocate dai data\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_codec_rx_probe\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    of_node_parent = of_get_parent((((*((*(component)).dev)).of_node) as *const device_node));
    if (!(!(of_node_parent).is_null())) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s(): Parent device tree node not found\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_codec_rx_probe\0".as_ptr()) as *const u8));
 };
        kfree(((codec_data) as *const core::ffi::c_void));
        return ((19 as i32)).wrapping_neg();
    }
    (*(codec_data)).ext_disp_core_pdev = of_find_device_by_node(of_node_parent);
    if (!(!((*(codec_data)).ext_disp_core_pdev).is_null())) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s(): can't get parent pdev\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_codec_rx_probe\0".as_ptr()) as *const u8));
 };
        kfree(((codec_data) as *const core::ffi::c_void));
        return ((19 as i32)).wrapping_neg();
    }
    if (msm_ext_disp_register_audio_codec((*(codec_data)).ext_disp_core_pdev, (((&raw mut (*(codec_data)).ext_disp_ops)) as *mut msm_ext_disp_audio_codec_ops))) != 0 {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s(): can't register with ext disp core\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_codec_rx_probe\0".as_ptr()) as *const u8));
 };
        kfree(((codec_data) as *const core::ffi::c_void));
        return ((19 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex), ((b"&codec_data->dp_ops_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    dev_set_drvdata((*(component)).dev, ((codec_data) as *mut core::ffi::c_void));
    {  };
    return (0 as i32);
}

// source line 826
unsafe extern "C" fn msm_ext_disp_audio_codec_rx_remove(mut component: *mut snd_soc_component) {
    let mut codec_data: *mut msm_ext_disp_audio_codec_rx_data = ((dev_get_drvdata((((*(component)).dev) as *const device))) as *mut msm_ext_disp_audio_codec_rx_data);
    mutex_destroy((((&raw mut (*(codec_data)).dp_ops_lock)) as *mut mutex));
    kfree(((codec_data) as *const core::ffi::c_void));
    return;
}

// source line 920
unsafe extern "C" fn msm_ext_disp_audio_codec_rx_plat_probe(mut pdev: *mut platform_device) -> i32 {
    {  };
    return snd_soc_register_component((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (msm_ext_disp_codec_rx_driver))) as *const snd_soc_component_driver), (((&raw mut (msm_ext_disp_audio_codec_rx_dais))) as *mut snd_soc_dai_driver), (((4 as u64)) as i32));
}

// source line 932
unsafe extern "C" fn msm_ext_disp_audio_codec_rx_plat_remove(mut pdev: *mut platform_device) {
    snd_soc_unregister_component_by_driver((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_soc_component_driver));
}

// source line 954
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn msm_ext_disp_audio_codec_rx_init() -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = __platform_driver_register((((&raw mut (msm_ext_disp_audio_codec_rx_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"hdmi_dlkm\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013%s: failed to register ext disp codec driver err:%d\n\0".as_ptr()) as *const u8), ((b"msm_ext_disp_audio_codec_rx_init\0".as_ptr()) as *const u8), rc) };
    }
    return rc;
}

// source line 968
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn msm_ext_disp_audio_codec_rx_exit() {
    platform_driver_unregister((((&raw mut (msm_ext_disp_audio_codec_rx_driver))) as *mut platform_driver));
}

