// ===========================================================================
// LAYER 1: Module Core Logic — sipa
// Source: qcom/opensource/audio-kernel/asoc/codecs/sia91xx/sipa.c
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
    pub static mut dev_attr_sipa_cmd: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"sipa_cmd\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(sipa_cmd_show);
__init.store = Some(sipa_cmd_store);
__init } };
    pub static mut dev_attr_sipa_device: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"sipa_device\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(sipa_device_show);
__init.store = Some(sipa_device_store);
__init } };
    pub static mut sipa_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut g_sipa_dev: [*mut sipa_dev_s; 4] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s); 4];
    pub static mut support_chip_type_name_table: [*const u8; 26] = unsafe { { let mut __init: [*const u8; 26] = core::mem::zeroed();
__init[0] = ((b"sia8101\0".as_ptr()) as *const u8);
__init[1] = ((b"sia8109\0".as_ptr()) as *const u8);
__init[2] = ((b"sia8152\0".as_ptr()) as *const u8);
__init[3] = ((b"sia8152s\0".as_ptr()) as *const u8);
__init[13] = ((b"sia8100x\0".as_ptr()) as *const u8);
__init[9] = ((b"sia8001\0".as_ptr()) as *const u8);
__init[10] = ((b"sia8102\0".as_ptr()) as *const u8);
__init[4] = ((b"sia8159\0".as_ptr()) as *const u8);
__init[5] = ((b"sia8159a\0".as_ptr()) as *const u8);
__init[14] = ((b"sia81x9\0".as_ptr()) as *const u8);
__init[15] = ((b"sia8152x\0".as_ptr()) as *const u8);
__init[6] = ((b"sia9195\0".as_ptr()) as *const u8);
__init[7] = ((b"sia9196\0".as_ptr()) as *const u8);
__init[8] = ((b"sia9175\0".as_ptr()) as *const u8);
__init[11] = ((b"sia9177\0".as_ptr()) as *const u8);
__init[12] = ((b"sia9255\0".as_ptr()) as *const u8);
__init[16] = ((b"sia917x\0".as_ptr()) as *const u8);
__init[17] = ((b"sia8150\0".as_ptr()) as *const u8);
__init[18] = ((b"sia815T\0".as_ptr()) as *const u8);
__init[19] = ((b"sia9187\0".as_ptr()) as *const u8);
__init[20] = ((b"sia5118\0".as_ptr()) as *const u8);
__init[21] = ((b"sia9197x\0".as_ptr()) as *const u8);
__init[22] = ((b"sia8132\0".as_ptr()) as *const u8);
__init[23] = ((b"sia5118s\0".as_ptr()) as *const u8);
__init[24] = ((b"sia5118x\0".as_ptr()) as *const u8);
__init[25] = ((b"sia9306\0".as_ptr()) as *const u8);
__init } };
    pub static mut g_default_sia_dev: *mut sipa_dev_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    #[unsafe(no_mangle)]
    pub static mut g_dyn_ud_vdd_port: u32 = 0 as u32;
    pub static mut sipa_dump_addr: [u8; 76] = unsafe { { let mut __init: [u8; 76] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((4 as i32)) as u8);
__init[5] = (((5 as i32)) as u8);
__init[6] = (((6 as i32)) as u8);
__init[7] = (((7 as i32)) as u8);
__init[8] = (((8 as i32)) as u8);
__init[9] = (((9 as i32)) as u8);
__init[10] = (((10 as i32)) as u8);
__init[11] = (((17 as i32)) as u8);
__init[12] = (((18 as i32)) as u8);
__init[13] = (((19 as i32)) as u8);
__init[14] = (((20 as i32)) as u8);
__init[15] = (((21 as i32)) as u8);
__init[16] = (((22 as i32)) as u8);
__init[17] = (((23 as i32)) as u8);
__init[18] = (((24 as i32)) as u8);
__init[19] = (((25 as i32)) as u8);
__init[20] = (((26 as i32)) as u8);
__init[21] = (((27 as i32)) as u8);
__init[22] = (((28 as i32)) as u8);
__init[23] = (((29 as i32)) as u8);
__init[24] = (((30 as i32)) as u8);
__init[25] = (((31 as i32)) as u8);
__init[26] = (((32 as i32)) as u8);
__init[27] = (((33 as i32)) as u8);
__init[28] = (((34 as i32)) as u8);
__init[29] = (((35 as i32)) as u8);
__init[30] = (((36 as i32)) as u8);
__init[31] = (((37 as i32)) as u8);
__init[32] = (((38 as i32)) as u8);
__init[33] = (((39 as i32)) as u8);
__init[34] = (((40 as i32)) as u8);
__init[35] = (((41 as i32)) as u8);
__init[36] = (((42 as i32)) as u8);
__init[37] = (((43 as i32)) as u8);
__init[38] = (((44 as i32)) as u8);
__init[39] = (((45 as i32)) as u8);
__init[40] = (((46 as i32)) as u8);
__init[41] = (((47 as i32)) as u8);
__init[42] = (((48 as i32)) as u8);
__init[43] = (((49 as i32)) as u8);
__init[44] = (((50 as i32)) as u8);
__init[45] = (((51 as i32)) as u8);
__init[46] = (((52 as i32)) as u8);
__init[47] = (((53 as i32)) as u8);
__init[48] = (((54 as i32)) as u8);
__init[49] = (((55 as i32)) as u8);
__init[50] = (((56 as i32)) as u8);
__init[51] = (((57 as i32)) as u8);
__init[52] = (((58 as i32)) as u8);
__init[53] = (((59 as i32)) as u8);
__init[54] = (((60 as i32)) as u8);
__init[55] = (((61 as i32)) as u8);
__init[56] = (((62 as i32)) as u8);
__init[57] = (((63 as i32)) as u8);
__init[58] = (((64 as i32)) as u8);
__init[59] = (((65 as i32)) as u8);
__init[60] = (((80 as i32)) as u8);
__init[61] = (((81 as i32)) as u8);
__init[62] = (((82 as i32)) as u8);
__init[63] = (((83 as i32)) as u8);
__init[64] = (((84 as i32)) as u8);
__init[65] = (((85 as i32)) as u8);
__init[66] = (((86 as i32)) as u8);
__init[67] = (((87 as i32)) as u8);
__init[68] = (((89 as i32)) as u8);
__init[69] = (((90 as i32)) as u8);
__init[70] = (((110 as i32)) as u8);
__init[71] = (((111 as i32)) as u8);
__init[72] = (((112 as i32)) as u8);
__init[73] = (((113 as i32)) as u8);
__init[74] = (((114 as i32)) as u8);
__init[75] = (((119 as i32)) as u8);
__init } };
    pub static mut power_function: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"Off\0".as_ptr()) as *const u8);
__init[1] = ((b"On\0".as_ptr()) as *const u8);
__init } };
    pub static mut audio_scene: [*const u8; 6] = unsafe { { let mut __init: [*const u8; 6] = core::mem::zeroed();
__init[0] = ((b"Playback\0".as_ptr()) as *const u8);
__init[1] = ((b"Voice\0".as_ptr()) as *const u8);
__init[2] = ((b"Voip\0".as_ptr()) as *const u8);
__init[3] = ((b"Receiver\0".as_ptr()) as *const u8);
__init[4] = ((b"Factory\0".as_ptr()) as *const u8);
__init[5] = ((b"FM\0".as_ptr()) as *const u8);
__init } };
    pub static power_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (power_function))) as *const *const u8);
__init } };
    pub static audio_scene_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((6 as u64)) as u32);
__init.texts = (((&raw mut (audio_scene))) as *const *const u8);
__init } };
    pub static mut __kforge_cl_0: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (5000000 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_1: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (255 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_2: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (100 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_3: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_4: soc_bytes_ext = unsafe { { let mut __init: soc_bytes_ext = core::mem::zeroed();
__init.max = (4 as i32);
__init.get = Some(sipa_reg_get);
__init.put = Some(sipa_reg_set);
__init } };
    pub static mut __kforge_cl_5: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (3 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static sipa_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 8]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 8]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Sipa Power\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_enum_double);
(*__p)[0].get = Some(sipa_power_get);
(*__p)[0].put = Some(sipa_power_set);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (power_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"Sipa Audio Scene\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_enum_double);
(*__p)[1].get = Some(sipa_audio_scene_get);
(*__p)[1].put = Some(sipa_audio_scene_set);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (audio_scene_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"Sipa Pvdd Limit\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_volsw);
(*__p)[2].get = Some(sipa_pvdd_limit_get);
(*__p)[2].put = Some(sipa_pvdd_limit_set);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_0))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"Sipa Status\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(snd_soc_info_volsw);
(*__p)[3].get = Some(sipa_status_get);
(*__p)[3].put = Some(sipa_status_set);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_1))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"Sipa Type\0".as_ptr()) as *const u8);
(*__p)[4].info = Some(snd_soc_info_volsw);
(*__p)[4].get = Some(sipa_chip_type_get);
(*__p)[4].put = Some(sipa_chip_type_set);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_2))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[5].iface = (2 as i32);
(*__p)[5].name = ((b"Sipa Mute\0".as_ptr()) as *const u8);
(*__p)[5].info = Some(snd_soc_info_volsw);
(*__p)[5].get = Some(sipa_mute_get);
(*__p)[5].put = Some(sipa_mute_set);
*((&raw mut (*__p)[5].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_3))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[6].iface = (2 as i32);
(*__p)[6].name = ((b"Sipa reg\0".as_ptr()) as *const u8);
(*__p)[6].access = (((268435504 as i32)) as u32);
(*__p)[6].tlv.c = Some(snd_soc_bytes_tlv_callback);
(*__p)[6].info = Some(snd_soc_bytes_info_ext);
*((&raw mut (*__p)[6].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_4))) as *mut soc_bytes_ext)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[7].iface = (2 as i32);
(*__p)[7].name = ((b"sia91xx_spk_sw_gpio_switch\0".as_ptr()) as *const u8);
(*__p)[7].info = Some(snd_soc_info_volsw);
(*__p)[7].get = Some(sia91xx_spksw_gpio_get);
(*__p)[7].put = Some(sia91xx_spksw_gpio_put);
*((&raw mut (*__p)[7].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_5))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static sia91xx_dai_ops: snd_soc_dai_ops = unsafe { { let mut __init: snd_soc_dai_ops = core::mem::zeroed();
__init.startup = Some(sia91xx_startup);
__init.set_fmt = Some(sia91xx_set_fmt);
__init.hw_params = Some(sia91xx_hw_params);
__init.mute_stream = Some(sia91xx_mute);
__init } };
    pub static mut sia91xx_dai: [snd_soc_dai_driver; 1] = unsafe { { let mut __init: [snd_soc_dai_driver; 1] = core::mem::zeroed();
__init[0].name = ((b"sia91xx-aif\0".as_ptr()) as *const u8);
__init[0].id = (((1 as i32)) as u32);
__init[0].playback.stream_name = ((b"AIF Playback\0".as_ptr()) as *const u8);
__init[0].playback.channels_min = (((1 as i32)) as u32);
__init[0].playback.channels_max = (((4 as i32)) as u32);
__init[0].playback.rates = (2046 as u32);
__init[0].playback.formats = (1092 as u64);
__init[0].capture.stream_name = ((b"AIF Capture\0".as_ptr()) as *const u8);
__init[0].capture.channels_min = (((1 as i32)) as u32);
__init[0].capture.channels_max = (((4 as i32)) as u32);
__init[0].capture.rates = (2046 as u32);
__init[0].capture.formats = (1092 as u64);
__init[0].ops = (((&raw const (sia91xx_dai_ops))) as *const snd_soc_dai_ops);
__init } };
    pub static sipa_dapm_widgets: [snd_soc_dapm_widget; 3] = unsafe { { let mut __init: [snd_soc_dapm_widget; 3] = core::mem::zeroed();
__init[0].id = (0 as u32);
__init[0].name = ((b"IN\0".as_ptr()) as *const u8);
__init[0].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[0].num_kcontrols = (0 as i32);
__init[0].reg = ((1 as i32)).wrapping_neg();
__init[1].id = (((8 as i32)) as u32);
__init[1].name = ((b"SPKR DRV\0".as_ptr()) as *const u8);
__init[1].reg = (0 as i32);
__init[1].mask = (((1 as i32)) as u32);
__init[1].shift = (0 as u8);
__init[1].on_val = (((1 as i32)) as u32);
__init[1].off_val = (0 as u32);
__init[1].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[1].num_kcontrols = (0 as i32);
__init[1].event = Some(sipa_spkr_pa_event);
__init[1].event_flags = (((6 as i32)) as u16);
__init[2].id = (((1 as i32)) as u32);
__init[2].name = ((b"SPKR\0".as_ptr()) as *const u8);
__init[2].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[2].num_kcontrols = (0 as i32);
__init[2].reg = ((1 as i32)).wrapping_neg();
__init } };
    pub static mut soc_component_dev_sipa: snd_soc_component_driver = unsafe { { let mut __init: snd_soc_component_driver = core::mem::zeroed();
__init.probe = Some(sipa_component_probe);
__init.remove = Some(sipa_component_remove);
__init.controls = (((((&raw const (sipa_controls))) as *const [snd_kcontrol_new; 8])) as *const snd_kcontrol_new);
__init.num_controls = (((8 as u64)) as u32);
__init.dapm_widgets = (((&raw const (sipa_dapm_widgets))) as *const snd_soc_dapm_widget);
__init.num_dapm_widgets = (((3 as u64)) as u32);
__init.dapm_routes = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_soc_dapm_route);
__init.num_dapm_routes = (0 as u32);
__init.write = Some(sipa_component_write);
__init.read = Some(sipa_component_read);
__init } };
    pub static sia81x9_list: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((18 as i32)) as u32);
__init[1] = (((4 as i32)) as u32);
__init[2] = (((5 as i32)) as u32);
__init[3] = (((1 as i32)) as u32);
__init } };
    pub static sia8152x_list: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((3 as i32)) as u32);
__init[1] = (((2 as i32)) as u32);
__init[2] = (((17 as i32)) as u32);
__init[3] = (((22 as i32)) as u32);
__init } };
    pub static sia917x_list: [u32; 2] = unsafe { { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (((8 as i32)) as u32);
__init[1] = (((11 as i32)) as u32);
__init } };
    pub static sia5118x_list: [u32; 2] = unsafe { { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (((20 as i32)) as u32);
__init[1] = (((23 as i32)) as u32);
__init } };
    pub static sipa_compat_table: [sipa_chip_compat; 4] = unsafe { { let mut __init: [sipa_chip_compat; 4] = core::mem::zeroed();
__init[0].sub_type = (((14 as i32)) as u32);
__init[0].chips = (((&raw const (sia81x9_list))) as *const u32);
__init[0].num = (((4 as u64)) as u32);
__init[1].sub_type = (((15 as i32)) as u32);
__init[1].chips = (((&raw const (sia8152x_list))) as *const u32);
__init[1].num = (((4 as u64)) as u32);
__init[2].sub_type = (((16 as i32)) as u32);
__init[2].chips = (((&raw const (sia917x_list))) as *const u32);
__init[2].num = (((2 as u64)) as u32);
__init[3].sub_type = (((24 as i32)) as u32);
__init[3].chips = (((&raw const (sia5118x_list))) as *const u32);
__init[3].num = (((2 as u64)) as u32);
__init } };
    pub static si_sipa_i2c_id: [i2c_device_id; 2] = unsafe { { let mut __init: [i2c_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 115u8;
__init[0].name[1] = 105u8;
__init[0].name[2] = 112u8;
__init[0].name[3] = 97u8;
__init[0].driver_data = (0 as u64);
__init } };
    pub static si_sipa_i2c_match: [of_device_id; 11] = unsafe { { let mut __init: [of_device_id; 11] = core::mem::zeroed();
__init[0].compatible[0] = 115u8;
__init[0].compatible[1] = 105u8;
__init[0].compatible[2] = 44u8;
__init[0].compatible[3] = 115u8;
__init[0].compatible[4] = 105u8;
__init[0].compatible[5] = 97u8;
__init[0].compatible[6] = 56u8;
__init[0].compatible[7] = 49u8;
__init[0].compatible[8] = 120u8;
__init[0].compatible[9] = 120u8;
__init[0].compatible[10] = 45u8;
__init[0].compatible[11] = 105u8;
__init[0].compatible[12] = 50u8;
__init[0].compatible[13] = 99u8;
__init[1].compatible[0] = 115u8;
__init[1].compatible[1] = 105u8;
__init[1].compatible[2] = 44u8;
__init[1].compatible[3] = 115u8;
__init[1].compatible[4] = 105u8;
__init[1].compatible[5] = 97u8;
__init[1].compatible[6] = 56u8;
__init[1].compatible[7] = 49u8;
__init[1].compatible[8] = 48u8;
__init[1].compatible[9] = 49u8;
__init[1].compatible[10] = 45u8;
__init[1].compatible[11] = 105u8;
__init[1].compatible[12] = 50u8;
__init[1].compatible[13] = 99u8;
__init[2].compatible[0] = 115u8;
__init[2].compatible[1] = 105u8;
__init[2].compatible[2] = 44u8;
__init[2].compatible[3] = 115u8;
__init[2].compatible[4] = 105u8;
__init[2].compatible[5] = 97u8;
__init[2].compatible[6] = 56u8;
__init[2].compatible[7] = 49u8;
__init[2].compatible[8] = 48u8;
__init[2].compatible[9] = 57u8;
__init[2].compatible[10] = 45u8;
__init[2].compatible[11] = 105u8;
__init[2].compatible[12] = 50u8;
__init[2].compatible[13] = 99u8;
__init[3].compatible[0] = 115u8;
__init[3].compatible[1] = 105u8;
__init[3].compatible[2] = 44u8;
__init[3].compatible[3] = 115u8;
__init[3].compatible[4] = 105u8;
__init[3].compatible[5] = 97u8;
__init[3].compatible[6] = 56u8;
__init[3].compatible[7] = 49u8;
__init[3].compatible[8] = 53u8;
__init[3].compatible[9] = 50u8;
__init[3].compatible[10] = 45u8;
__init[3].compatible[11] = 105u8;
__init[3].compatible[12] = 50u8;
__init[3].compatible[13] = 99u8;
__init[4].compatible[0] = 115u8;
__init[4].compatible[1] = 105u8;
__init[4].compatible[2] = 44u8;
__init[4].compatible[3] = 115u8;
__init[4].compatible[4] = 105u8;
__init[4].compatible[5] = 97u8;
__init[4].compatible[6] = 56u8;
__init[4].compatible[7] = 49u8;
__init[4].compatible[8] = 53u8;
__init[4].compatible[9] = 50u8;
__init[4].compatible[10] = 115u8;
__init[4].compatible[11] = 45u8;
__init[4].compatible[12] = 105u8;
__init[4].compatible[13] = 50u8;
__init[4].compatible[14] = 99u8;
__init[5].compatible[0] = 115u8;
__init[5].compatible[1] = 105u8;
__init[5].compatible[2] = 44u8;
__init[5].compatible[3] = 115u8;
__init[5].compatible[4] = 105u8;
__init[5].compatible[5] = 97u8;
__init[5].compatible[6] = 56u8;
__init[5].compatible[7] = 49u8;
__init[5].compatible[8] = 53u8;
__init[5].compatible[9] = 57u8;
__init[5].compatible[10] = 45u8;
__init[5].compatible[11] = 105u8;
__init[5].compatible[12] = 50u8;
__init[5].compatible[13] = 99u8;
__init[6].compatible[0] = 115u8;
__init[6].compatible[1] = 105u8;
__init[6].compatible[2] = 44u8;
__init[6].compatible[3] = 115u8;
__init[6].compatible[4] = 105u8;
__init[6].compatible[5] = 97u8;
__init[6].compatible[6] = 56u8;
__init[6].compatible[7] = 49u8;
__init[6].compatible[8] = 120u8;
__init[6].compatible[9] = 57u8;
__init[6].compatible[10] = 45u8;
__init[6].compatible[11] = 105u8;
__init[6].compatible[12] = 50u8;
__init[6].compatible[13] = 99u8;
__init[7].compatible[0] = 115u8;
__init[7].compatible[1] = 105u8;
__init[7].compatible[2] = 44u8;
__init[7].compatible[3] = 115u8;
__init[7].compatible[4] = 105u8;
__init[7].compatible[5] = 97u8;
__init[7].compatible[6] = 56u8;
__init[7].compatible[7] = 49u8;
__init[7].compatible[8] = 53u8;
__init[7].compatible[9] = 50u8;
__init[7].compatible[10] = 120u8;
__init[7].compatible[11] = 45u8;
__init[7].compatible[12] = 105u8;
__init[7].compatible[13] = 50u8;
__init[7].compatible[14] = 99u8;
__init[8].compatible[0] = 115u8;
__init[8].compatible[1] = 105u8;
__init[8].compatible[2] = 44u8;
__init[8].compatible[3] = 115u8;
__init[8].compatible[4] = 105u8;
__init[8].compatible[5] = 97u8;
__init[8].compatible[6] = 57u8;
__init[8].compatible[7] = 49u8;
__init[8].compatible[8] = 120u8;
__init[8].compatible[9] = 120u8;
__init[8].compatible[10] = 45u8;
__init[8].compatible[11] = 105u8;
__init[8].compatible[12] = 50u8;
__init[8].compatible[13] = 99u8;
__init[9].compatible[0] = 115u8;
__init[9].compatible[1] = 105u8;
__init[9].compatible[2] = 44u8;
__init[9].compatible[3] = 115u8;
__init[9].compatible[4] = 105u8;
__init[9].compatible[5] = 97u8;
__init[9].compatible[6] = 56u8;
__init[9].compatible[7] = 49u8;
__init[9].compatible[8] = 51u8;
__init[9].compatible[9] = 50u8;
__init[9].compatible[10] = 45u8;
__init[9].compatible[11] = 105u8;
__init[9].compatible[12] = 50u8;
__init[9].compatible[13] = 99u8;
__init } };
    pub static mut si_sipa_i2c_driver: i2c_driver = unsafe { { let mut __init: i2c_driver = core::mem::zeroed();
__init.driver.name = ((b"sipa\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (si_sipa_i2c_match))) as *const of_device_id);
__init.probe = Some(sipa_i2c_probe);
__init.remove = Some(sipa_i2c_remove);
__init.shutdown = Some(sipa_i2c_shutdown);
__init.id_table = (((&raw const (si_sipa_i2c_id))) as *const i2c_device_id);
__init } };
    pub static si_sipa_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(sipa_pm_suspend);
__init.resume = Some(sipa_pm_resume);
__init.freeze = Some(sipa_pm_suspend);
__init.thaw = Some(sipa_pm_resume);
__init.poweroff = Some(sipa_pm_suspend);
__init.restore = Some(sipa_pm_resume);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static si_sipa_dt_match: [of_device_id; 13] = unsafe { { let mut __init: [of_device_id; 13] = core::mem::zeroed();
__init[0].compatible[0] = 115u8;
__init[0].compatible[1] = 105u8;
__init[0].compatible[2] = 44u8;
__init[0].compatible[3] = 115u8;
__init[0].compatible[4] = 105u8;
__init[0].compatible[5] = 97u8;
__init[0].compatible[6] = 56u8;
__init[0].compatible[7] = 49u8;
__init[0].compatible[8] = 120u8;
__init[0].compatible[9] = 120u8;
__init[1].compatible[0] = 115u8;
__init[1].compatible[1] = 105u8;
__init[1].compatible[2] = 44u8;
__init[1].compatible[3] = 115u8;
__init[1].compatible[4] = 105u8;
__init[1].compatible[5] = 97u8;
__init[1].compatible[6] = 56u8;
__init[1].compatible[7] = 49u8;
__init[1].compatible[8] = 48u8;
__init[1].compatible[9] = 48u8;
__init[2].compatible[0] = 115u8;
__init[2].compatible[1] = 105u8;
__init[2].compatible[2] = 44u8;
__init[2].compatible[3] = 115u8;
__init[2].compatible[4] = 105u8;
__init[2].compatible[5] = 97u8;
__init[2].compatible[6] = 56u8;
__init[2].compatible[7] = 49u8;
__init[2].compatible[8] = 48u8;
__init[2].compatible[9] = 49u8;
__init[3].compatible[0] = 115u8;
__init[3].compatible[1] = 105u8;
__init[3].compatible[2] = 44u8;
__init[3].compatible[3] = 115u8;
__init[3].compatible[4] = 105u8;
__init[3].compatible[5] = 97u8;
__init[3].compatible[6] = 56u8;
__init[3].compatible[7] = 49u8;
__init[3].compatible[8] = 48u8;
__init[3].compatible[9] = 57u8;
__init[4].compatible[0] = 115u8;
__init[4].compatible[1] = 105u8;
__init[4].compatible[2] = 44u8;
__init[4].compatible[3] = 115u8;
__init[4].compatible[4] = 105u8;
__init[4].compatible[5] = 97u8;
__init[4].compatible[6] = 56u8;
__init[4].compatible[7] = 49u8;
__init[4].compatible[8] = 53u8;
__init[4].compatible[9] = 50u8;
__init[5].compatible[0] = 115u8;
__init[5].compatible[1] = 105u8;
__init[5].compatible[2] = 44u8;
__init[5].compatible[3] = 115u8;
__init[5].compatible[4] = 105u8;
__init[5].compatible[5] = 97u8;
__init[5].compatible[6] = 56u8;
__init[5].compatible[7] = 49u8;
__init[5].compatible[8] = 53u8;
__init[5].compatible[9] = 50u8;
__init[5].compatible[10] = 115u8;
__init[6].compatible[0] = 115u8;
__init[6].compatible[1] = 105u8;
__init[6].compatible[2] = 44u8;
__init[6].compatible[3] = 115u8;
__init[6].compatible[4] = 105u8;
__init[6].compatible[5] = 97u8;
__init[6].compatible[6] = 56u8;
__init[6].compatible[7] = 49u8;
__init[6].compatible[8] = 53u8;
__init[6].compatible[9] = 57u8;
__init[7].compatible[0] = 115u8;
__init[7].compatible[1] = 105u8;
__init[7].compatible[2] = 44u8;
__init[7].compatible[3] = 115u8;
__init[7].compatible[4] = 105u8;
__init[7].compatible[5] = 97u8;
__init[7].compatible[6] = 56u8;
__init[7].compatible[7] = 49u8;
__init[7].compatible[8] = 120u8;
__init[7].compatible[9] = 57u8;
__init[8].compatible[0] = 115u8;
__init[8].compatible[1] = 105u8;
__init[8].compatible[2] = 44u8;
__init[8].compatible[3] = 115u8;
__init[8].compatible[4] = 105u8;
__init[8].compatible[5] = 97u8;
__init[8].compatible[6] = 56u8;
__init[8].compatible[7] = 49u8;
__init[8].compatible[8] = 53u8;
__init[8].compatible[9] = 50u8;
__init[8].compatible[10] = 120u8;
__init[9].compatible[0] = 115u8;
__init[9].compatible[1] = 105u8;
__init[9].compatible[2] = 44u8;
__init[9].compatible[3] = 115u8;
__init[9].compatible[4] = 105u8;
__init[9].compatible[5] = 97u8;
__init[9].compatible[6] = 57u8;
__init[9].compatible[7] = 49u8;
__init[9].compatible[8] = 120u8;
__init[9].compatible[9] = 120u8;
__init[10].compatible[0] = 115u8;
__init[10].compatible[1] = 105u8;
__init[10].compatible[2] = 44u8;
__init[10].compatible[3] = 115u8;
__init[10].compatible[4] = 105u8;
__init[10].compatible[5] = 97u8;
__init[10].compatible[6] = 56u8;
__init[10].compatible[7] = 49u8;
__init[10].compatible[8] = 51u8;
__init[10].compatible[9] = 50u8;
__init[11].compatible[0] = 115u8;
__init[11].compatible[1] = 105u8;
__init[11].compatible[2] = 44u8;
__init[11].compatible[3] = 115u8;
__init[11].compatible[4] = 105u8;
__init[11].compatible[5] = 97u8;
__init[11].compatible[6] = 53u8;
__init[11].compatible[7] = 49u8;
__init[11].compatible[8] = 120u8;
__init[11].compatible[9] = 120u8;
__init } };
    pub static mut si_sipa_dev_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(sipa_probe);
__init.remove = Some(sipa_remove);
__init.shutdown = Some(sipa_shutdown);
__init.driver.name = ((b"sipa\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.pm = (((&raw const (si_sipa_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (si_sipa_dt_match))) as *const of_device_id);
__init } };
}
use __globals::dev_attr_sipa_cmd;
use __globals::dev_attr_sipa_device;
use __globals::sipa_mutex;
use __globals::g_sipa_dev;
use __globals::support_chip_type_name_table;
use __globals::g_default_sia_dev;
pub use __globals::g_dyn_ud_vdd_port;
use __globals::sipa_dump_addr;
use __globals::power_function;
use __globals::audio_scene;
use __globals::power_enum;
use __globals::audio_scene_enum;
use __globals::__kforge_cl_0;
use __globals::__kforge_cl_1;
use __globals::__kforge_cl_2;
use __globals::__kforge_cl_3;
use __globals::__kforge_cl_4;
use __globals::__kforge_cl_5;
use __globals::sipa_controls;
use __globals::sia91xx_dai_ops;
use __globals::sia91xx_dai;
use __globals::sipa_dapm_widgets;
use __globals::soc_component_dev_sipa;
use __globals::sia81x9_list;
use __globals::sia8152x_list;
use __globals::sia917x_list;
use __globals::sia5118x_list;
use __globals::sipa_compat_table;
use __globals::si_sipa_i2c_id;
use __globals::si_sipa_i2c_match;
use __globals::si_sipa_i2c_driver;
use __globals::si_sipa_pm_ops;
use __globals::si_sipa_dt_match;
use __globals::si_sipa_dev_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_sia91xx_dlkm__of__si_sipa_dt_match\n.set __mod_device_table__kmod_sia91xx_dlkm__of__si_sipa_dt_match, si_sipa_dt_match\n.type __mod_device_table__kmod_sia91xx_dlkm__of__si_sipa_dt_match, %object\n.size __mod_device_table__kmod_sia91xx_dlkm__of__si_sipa_dt_match, 2600");
core::arch::global_asm!(".globl init_module\n.set init_module, sipa_pa_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, sipa_pa_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_sipa_multi_channel_load_fw: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad sipa_multi_channel_load_fw ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_sipa_multi_channel_power_on_and_set_scene: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad sipa_multi_channel_power_on_and_set_scene ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_sipa_multi_channel_power_off: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad sipa_multi_channel_power_off ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_sipa_get_channels: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad sipa_get_channels ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_sipa_multi_channel_reg_dump: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad sipa_multi_channel_reg_dump ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_sipa_i2c_probe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad sipa_i2c_probe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_sipa_i2c_remove: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad sipa_i2c_remove ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_sipa_i2c_shutdown: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad sipa_i2c_shutdown ; .previous");

// source line 150
unsafe extern "C" fn sipa_multi_91xx_reg_dump(mut si_pa: *mut sipa_dev_s) -> i32 {
    let mut sia91_rdonly: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((4 as i32)) as u8);
__init[5] = (((5 as i32)) as u8);
__init[6] = (((6 as i32)) as u8);
__init[7] = (((7 as i32)) as u8);
__init };
    let mut reg: [i32; 8] = { let mut __init: [i32; 8] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut size: i32 = (((8 as u64)) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            ret = regmap_read((*(si_pa)).regmap, (((*((((&raw mut (sia91_rdonly))) as *mut u8)).wrapping_offset((i) as isize))) as u32), (((((((((&raw mut (reg))) as *mut i32)).wrapping_offset((i) as isize))) as *mut i32)) as *mut u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x016%s: read fail: reg addr = %02x, ret = %d\n\0".as_ptr()) as *const u8), ((b"sipa_multi_91xx_reg_dump\0".as_ptr()) as *const u8), (((*((((&raw mut (sia91_rdonly))) as *mut u8)).wrapping_offset((i) as isize))) as i32), ret) };
            }
        }
    }
    { {
}
_printk(((b"\x016%s: ch:%d i2caddr:0x%x 0x00=0x%x 0x01=0x%x 0x02=0x%x 0x03=0x%x 0x04=0x%x 0x05=0x%x 0x06=0x%x 0x07=0x%x\n\0".as_ptr()) as *const u8), ((b"sipa_multi_91xx_reg_dump\0".as_ptr()) as *const u8), (*(si_pa)).channel_num, (((*((*(si_pa)).client)).addr) as i32), (*((((&raw mut (reg))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (reg))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (reg))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (reg))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (reg))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)), (*((((&raw mut (reg))) as *mut i32)).wrapping_offset(((5 as i32)) as isize)), (*((((&raw mut (reg))) as *mut i32)).wrapping_offset(((6 as i32)) as isize)), (*((((&raw mut (reg))) as *mut i32)).wrapping_offset(((7 as i32)) as isize))) };
    return (0 as i32);
}

// source line 181
unsafe extern "C" fn sipa_91xx_reg_dump(mut si_pa: *mut sipa_dev_s, mut buff: *mut u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut arrSize: i32 = 0 as i32;
    let mut off: i32 = (0 as i32);
    let mut reg: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut regAddr: *mut u8 = (((&raw mut (sipa_dump_addr))) as *mut u8);
    arrSize = (((76 as u64)) as i32);
    { let __old = off; let __nv = __old.wrapping_add(snprintf((buff).wrapping_offset((off) as isize), (((40 as i32)) as u64), ((b"channel_num = %d \n\0".as_ptr()) as *const u8), (*(si_pa)).channel_num)); off = __nv; __nv };
    if ((if (((((((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        if (((0 as i32)) == (gpio_get_value((((*(si_pa)).rst_pin) as u32)))) {
            gpio_set_value((((*(si_pa)).rst_pin) as u32), (1 as i32));
            usleep_range((((10000 as i32)) as u64), (((12000 as i32)) as u64));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (arrSize))) { break '__kf_loop_1; }
            ret = sipa_read_reg((*(si_pa)).regmap, (*(regAddr).wrapping_offset((i) as isize)), (((((&raw mut (reg))) as *mut i32)) as *mut u32));
            if ((ret) == ((0 as i32))) {
                { let __old = off; let __nv = __old.wrapping_add(snprintf((buff).wrapping_offset((off) as isize), (((33 as i32)) as u64), ((b"reg addr = %02x, value = 0x%x \n\0".as_ptr()) as *const u8), (((*(regAddr).wrapping_offset((i) as isize))) as i32), reg)); off = __nv; __nv };
                reg = (0 as i32);
            } else {
                { let __old = off; let __nv = __old.wrapping_add(snprintf((buff).wrapping_offset((off) as isize), (((40 as i32)) as u64), ((b"reg addr = %02x, value = XXXXXX \n\0".as_ptr()) as *const u8), (((*(regAddr).wrapping_offset((i) as isize))) as i32))); off = __nv; __nv };
            }
        }
    }
    if ((if (((((((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        if (((0 as i32)) == (((sipa_regmap_get_chip_en(si_pa)) as i32))) {
            gpio_set_value((((*(si_pa)).rst_pin) as u32), (0 as i32));
        }
    }
    return (0 as i32);
}

// source line 226
#[inline(always)]
unsafe extern "C" fn gpio_flipping(mut pin: i32, mut intervel_ns: *mut i64) {
    static mut cur_time: timespec64 = unsafe { core::mem::zeroed() };
    static mut last_time: timespec64 = unsafe { core::mem::zeroed() };
    static mut temp_time: timespec64 = unsafe { core::mem::zeroed() };
    gpio_set_value(((pin) as u32), (((!((gpio_get_value(((pin) as u32))) != 0))) as i32));
    ktime_get_real_ts64((((&raw mut (cur_time))) as *mut timespec64));
    temp_time = timespec64_sub(cur_time, last_time);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut i64)) != (intervel_ns)) {
        (*(intervel_ns)) = timespec64_to_ns((((((&raw mut (temp_time))) as *mut timespec64)) as *const timespec64));
    }
    last_time = cur_time;
}

// source line 243
#[inline(always)]
unsafe extern "C" fn gpio_produce_one_pulse(mut pin: i32, mut polarity: i32, mut width_us: u32, mut real_duty_ns: *mut i64, mut real_idle_ns: *mut i64) -> i32 {
    if ((polarity) != (gpio_get_value(((pin) as u32)))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: EPOLAR \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"gpio_produce_one_pulse\0".as_ptr()) as *const u8)) };
        return ((101 as i32)).wrapping_neg();
    }
    gpio_flipping(pin, real_idle_ns);
    udelay(((width_us) as u64));
    gpio_flipping(pin, real_duty_ns);
    return (0 as i32);
}

// source line 259
#[inline(always)]
unsafe extern "C" fn __gpio_produce_one_pulse_cycle(mut pin: i32, mut polarity: i32, mut duty_time_us: u32, mut idle_time_us: u32, mut real_duty_ns: *mut i64, mut real_idle_ns: *mut i64) -> i32 {
    let mut ret: i32 = gpio_produce_one_pulse(pin, polarity, duty_time_us, real_duty_ns, real_idle_ns);
    if (((0 as i32)) == (ret)) {
        udelay(((idle_time_us) as u64));
    }
    return ret;
}

// source line 273
#[inline(always)]
unsafe extern "C" fn gpio_produce_one_pulse_cycle(mut pin: i32, mut polarity: i32, mut delay_us: u32, mut real_duty_ns: *mut i64, mut real_idle_ns: *mut i64) -> i32 {
    return __gpio_produce_one_pulse_cycle(pin, polarity, delay_us, delay_us, real_duty_ns, real_idle_ns);
}

// source line 282
#[inline(always)]
unsafe extern "C" fn gpio_produce_pulse_cycles(mut pin: i32, mut polarity: i32, mut delay_us: u32, mut cycles: u32, mut max_real_delay_ns: *mut i64) -> i32 {
    let mut real_duty_ns: i64 = (0 as i64);
    let mut real_idle_ns: i64 = (0 as i64);
    let mut max_pulse_time: i64 = (0 as i64);
    let mut is_fst_pulse: bool = ((1 as i32)) != 0;
    let mut ret: i32 = (0 as i32);
    if (((0 as i32)) == (pin)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: 0 == pin \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"gpio_produce_pulse_cycles\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    '__kf_loop_1: while (cycles) != 0 {
        { let __old = cycles; let __nv = (__old).wrapping_sub(1); cycles = __nv; __old };
        ret = gpio_produce_one_pulse_cycle(pin, polarity, delay_us, (((&raw mut (real_duty_ns))) as *mut i64), (((&raw mut (real_idle_ns))) as *mut i64));
        if (((0 as i32)) != (ret)) {
            break '__kf_loop_1;
        }
        if (((0 as i32)) == (((is_fst_pulse) as i32))) {
            max_pulse_time = (if ((max_pulse_time) > (real_idle_ns)) { max_pulse_time } else { real_idle_ns });
        }
        max_pulse_time = (if ((max_pulse_time) > (real_duty_ns)) { max_pulse_time } else { real_duty_ns });
        is_fst_pulse = ((0 as i32)) != 0;
    }
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut i64)) != (max_real_delay_ns)) {
        (*(max_real_delay_ns)) = max_pulse_time;
    }
    return ret;
}

// source line 559
unsafe extern "C" fn sia81xx_set_owi_polarity(mut si_pa: *mut sipa_dev_s) {
    gpio_set_value((((*(si_pa)).owi_pin) as u32), (((*(si_pa)).owi_polarity) as i32));
}

// source line 564
unsafe extern "C" fn __sipa_owi_write_mode(mut si_pa: *mut sipa_dev_s, mut cycles: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut max_flipping_ns: i64 = (0 as i64);
    let mut last_flipping_ns: i64 = (0 as i64);
    let mut flags: u64 = 0 as u64;
    sia81xx_set_owi_polarity(si_pa);
    usleep_range((((5000 as i32)) as u64), (((6000 as i32)) as u64));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(si_pa)).owi_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    ret = gpio_produce_pulse_cycles((*(si_pa)).owi_pin, (((*(si_pa)).owi_polarity) as i32), (*(si_pa)).owi_delay_us, ((cycles).wrapping_sub((((1 as i32)) as u32))), (((&raw mut (max_flipping_ns))) as *mut i64));
    gpio_flipping((*(si_pa)).owi_pin, (((&raw mut (last_flipping_ns))) as *mut i64));
    spin_unlock_irqrestore((((&raw mut (*(si_pa)).owi_lock)) as *mut spinlock), flags);
    if (((0 as i32)) != (ret)) {
        if ((((101 as i32)).wrapping_neg()) == (ret)) {
            { let __lp = ((&raw mut ((*(si_pa)).err_info).owi_polarity_err_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            { let __lp = ((&raw mut ((*(si_pa)).err_info).owi_write_err_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        return ret;
    }
    if (((0 as u32)) == (((cycles).wrapping_sub((((1 as i32)) as u32))))) {
        return (0 as i32);
    }
    max_flipping_ns = (if ((max_flipping_ns) > (last_flipping_ns)) { max_flipping_ns } else { last_flipping_ns });
    ((*(si_pa)).err_info).owi_max_gap = (if ((((*(si_pa)).err_info).owi_max_gap) > (((max_flipping_ns) as u64))) { ((*(si_pa)).err_info).owi_max_gap } else { ((max_flipping_ns) as u64) });
    if (((160000 as i64)) <= (max_flipping_ns)) {
        { let __lp = ((&raw mut ((*(si_pa)).err_info).owi_write_err_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((100 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 617
unsafe extern "C" fn sipa_owi_write_mode(mut si_pa: *mut sipa_dev_s, mut mode: u32) -> i32 {
    let mut retry: u32 = (0 as u32);
    if (((((((35 as i32)) as u32)) < (mode))) || ((((((1 as i32)) as u32)) > (mode)))) {
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut ((*(si_pa)).err_info).owi_set_mode_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    '__kf_loop_1: while ((retry) < ((((10 as i32)) as u32))) {
        if (((0 as i32)) == (__sipa_owi_write_mode(si_pa, mode))) {
            break '__kf_loop_1;
        }
        usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
        { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
    }
    ((*(si_pa)).err_info).owi_max_retry_cnt = (if ((((*(si_pa)).err_info).owi_max_retry_cnt) > (((retry) as u64))) { ((*(si_pa)).err_info).owi_max_retry_cnt } else { ((retry) as u64) });
    if ((retry) >= ((((10 as i32)) as u32))) {
        { let __lp = ((&raw mut ((*(si_pa)).err_info).owi_set_mode_err_cnt)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return ((100 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 650
unsafe extern "C" fn sipa_owi_init(mut si_pa: *mut sipa_dev_s, mut cfg_mode: *mut u32) -> i32 {
    let mut owi_mode: u32 = (((6 as i32)) as u32);
    let mut i: i32 = (0 as i32);
    (*(si_pa)).owi_delay_us = (((10 as i32)) as u32);
    (*(si_pa)).owi_polarity = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            owi_mode = (*(cfg_mode).wrapping_offset((i) as isize));
            if ((((owi_mode) >= ((((1 as i32)) as u32)))) && (((owi_mode) <= ((((35 as i32)) as u32))))) {
                (*((((&raw mut (*(si_pa)).owi_cur_mode)) as *mut u32)).wrapping_offset((i) as isize)) = owi_mode;
            } else {
                (*((((&raw mut (*(si_pa)).owi_cur_mode)) as *mut u32)).wrapping_offset((i) as isize)) = (((6 as i32)) as u32);
            }
        }
    }
    return (0 as i32);
}

// source line 675
unsafe extern "C" fn is_chip_type_supported(mut chip_type: u32) -> bool {
    if ((((chip_type) as u64)) >= ((26 as u64))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 683
unsafe extern "C" fn sipa_is_chip_en(mut si_pa: *mut sipa_dev_s) -> bool {
    if (((0 as i32)) == ((*(si_pa)).disable_pin)) {
        if ((if (((((((((((((((((((((((((*(si_pa)).chip_type) == ((((6 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((7 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((8 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((12 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((11 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((19 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((16 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((25 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
            if sipa_regmap_get_chip_en(si_pa) {
                return ((1 as i32)) != 0;
            }
        } else {
            if (((((((*(si_pa)).chip_type) == ((((18 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((4 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((5 as i32)) as u32))))) {
                if (((((1 as i32)) == (gpio_get_value((((*(si_pa)).rst_pin) as u32))))) && ((((sipa_regmap_get_chip_en(si_pa)) as i32)) != 0)) {
                    return ((1 as i32)) != 0;
                }
            } else {
                if (((1 as i32)) == (gpio_get_value((((*(si_pa)).rst_pin) as u32)))) {
                    return ((1 as i32)) != 0;
                }
            }
        }
    } else {
        if sipa_regmap_get_chip_en(si_pa) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_reg_init(mut si_pa: *mut sipa_dev_s) -> i32 {
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client)) == ((*(si_pa)).client)) {
        return (0 as i32);
    }
    if (((((0 as u32)) == ((*(si_pa)).chip_type))) && ((((0 as u32)) != ((*(si_pa)).channel_num)))) {
        sipa_regmap_defaults((*(g_default_sia_dev)).regmap, (*(si_pa)).chip_type, (*(si_pa)).scene, (*(si_pa)).channel_num);
    } else {
        sipa_regmap_defaults((*(si_pa)).regmap, (*(si_pa)).chip_type, (*(si_pa)).scene, (*(si_pa)).channel_num);
    }
    usleep_range((((100 as i32)) as u64), (((200 as i32)) as u64));
    if (((0 as i32)) != (sipa_regmap_check_chip_id((*(si_pa)).regmap, (*(si_pa)).channel_num, (*(si_pa)).chip_type))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: sipa_regmap_check_chip_id error !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_reg_init\0".as_ptr()) as *const u8)) };
    }
    return (0 as i32);
}

// source line 733
unsafe extern "C" fn sipa_resume(mut si_pa: *mut sipa_dev_s) -> i32 {
    let mut default_sia_is_open: i32 = 0 as i32;
    let mut rst_pin_val: i32 = 0 as i32;
    '__lbl_err_sipa_resume: {
        default_sia_is_open = (0 as i32);
        if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
            { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_resume\0".as_ptr()) as *const u8)) };
            return ((19 as i32)).wrapping_neg();
        }
        (0 as i32);
        if (((((is_chip_type_supported((*(si_pa)).chip_type)) as i32)) != 0) && ((!(sipa_is_chip_en(si_pa))))) {
            if (((0 as i32)) == ((*(si_pa)).disable_pin)) {
                if (((((0 as u32)) == ((*(si_pa)).chip_type))) && ((((0 as u32)) != ((*(si_pa)).channel_num)))) {
                    if core::hint::likely((((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) != (g_default_sia_dev))) {
                        default_sia_is_open = gpio_get_value((((*(g_default_sia_dev)).rst_pin) as u32));
                        if (((1 as i32)) == (default_sia_is_open)) {
                            sipa_suspend(g_default_sia_dev);
                        }
                    } else {
                        { {
}
_printk(((b"\x013[  err][%s] %s: g_default_sia_dev == NULL !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_resume\0".as_ptr()) as *const u8)) };
                        break '__lbl_err_sipa_resume;
                    }
                }
                if ((if (((((((*(si_pa)).chip_type) == ((((9 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((10 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((13 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
                    if (((0 as i32)) != (sipa_owi_write_mode(si_pa, (*((((&raw mut (*(si_pa)).owi_cur_mode)) as *mut u32)).wrapping_offset(((*(si_pa)).scene) as isize))))) {
                        break '__lbl_err_sipa_resume;
                    }
                }
                if ((if (((((((((((((((((((((((((*(si_pa)).chip_type) == ((((6 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((7 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((8 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((12 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((11 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((19 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((16 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((25 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
                    gpio_set_value((((*(si_pa)).rst_pin) as u32), (0 as i32));
                } else {
                    gpio_set_value((((*(si_pa)).rst_pin) as u32), (1 as i32));
                }
                usleep_range((((1000 as i32)) as u64), (((1200 as i32)) as u64));
                if (((((((1 as i32)) as u32)) == ((*(si_pa)).chip_type))) || ((((((14 as i32)) as u32)) == ((*(si_pa)).chip_type)))) {
                    msleep((((39 as i32)) as u32));
                }
                rst_pin_val = gpio_get_value((((*(si_pa)).rst_pin) as u32));
                (0 as i32);
            }
            if (((*(si_pa)).chip_type) == ((((20 as i32)) as u32))) {
                gpio_set_value((((*(si_pa)).boost_pin) as u32), (1 as i32));
            }
            sipa_reg_init(si_pa);
            if sipa_regmap_set_chip_on(si_pa) {
                (*(si_pa)).power_mode = ((1 as i32)) != 0;
            }
            sipa_regmap_check_trimming(si_pa);
            if (((0 as i32)) == ((*(si_pa)).disable_pin)) {
                if (((((0 as u32)) == ((*(si_pa)).chip_type))) && ((((0 as u32)) != ((*(si_pa)).channel_num)))) {
                    if (((1 as i32)) == (default_sia_is_open)) {
                        sipa_resume(g_default_sia_dev);
                    }
                }
            }
        }
        return (0 as i32);
    } // label: err_sipa_resume
    { {
}
_printk(((b"\x013[  err][%s] %s: error !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_resume\0".as_ptr()) as *const u8)) };
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 822
unsafe extern "C" fn sipa_suspend(mut si_pa: *mut sipa_dev_s) -> i32 {
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_suspend\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    (0 as i32);
    if (((((is_chip_type_supported((*(si_pa)).chip_type)) as i32)) != 0) && ((((sipa_is_chip_en(si_pa)) as i32)) != 0)) {
        (*(si_pa)).power_mode = ((0 as i32)) != 0;
        if ((if (((!(sipa_regmap_set_chip_off(si_pa)))) && ((((((((((((((((((((((((((*(si_pa)).chip_type) == ((((6 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((7 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((8 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((12 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((11 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((19 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((16 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((25 as i32)) as u32))))))) { (1 as i32) } else { (0 as i32) })) != 0 {
            if ((if (((((((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
                gpio_set_value((((*(si_pa)).rst_pin) as u32), (0 as i32));
            } else {
                gpio_set_value((((*(si_pa)).rst_pin) as u32), (1 as i32));
            }
            usleep_range((((5000 as i32)) as u64), (((6000 as i32)) as u64));
        }
        if ((if (!((((((((((((((((((((((((((*(si_pa)).chip_type) == ((((6 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((7 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((8 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((12 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((11 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((19 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((16 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((25 as i32)) as u32))))))) { (1 as i32) } else { (0 as i32) })) != 0 {
            if (((0 as i32)) == ((*(si_pa)).disable_pin)) {
                gpio_set_value((((*(si_pa)).rst_pin) as u32), (0 as i32));
                usleep_range((((5000 as i32)) as u64), (((6000 as i32)) as u64));
            }
        }
        if (((*(si_pa)).chip_type) == ((((20 as i32)) as u32))) {
            gpio_set_value((((*(si_pa)).boost_pin) as u32), (0 as i32));
        }
    }
    return (0 as i32);
}

// source line 867
unsafe extern "C" fn sipa_reboot(mut si_pa: *mut sipa_dev_s) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = sipa_suspend(si_pa);
    if (((0 as i32)) != (ret)) {
        return ret;
    }
    usleep_range((((5000 as i32)) as u64), (((6000 as i32)) as u64));
    return sipa_resume(si_pa);
}

// source line 880
unsafe extern "C" fn sipa_set_mode(mut si_pa: *mut sipa_dev_s, mut mode: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((if (!((((((((*(si_pa)).chip_type) == ((((9 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((10 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((13 as i32)) as u32))))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        { {
}
_printk(((b"\x016[ info][%s] %s: needn't set mode \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_set_mode\0".as_ptr()) as *const u8)) };
        return ret;
    }
    if (((((((35 as i32)) as u32)) < (mode))) || ((((((1 as i32)) as u32)) > (mode)))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: error mode = %u !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_set_mode\0".as_ptr()) as *const u8), mode) };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(si_pa)).owi_cur_mode)) as *mut u32)).wrapping_offset(((*(si_pa)).scene) as isize)) = mode;
    ret = sipa_reboot(si_pa);
    return ret;
}

// source line 902
unsafe extern "C" fn sipa_scene_set(mut si_pa: *mut sipa_dev_s, mut scene: u32) -> i32 {
    if ((si_pa) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_scene_set\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((6 as i32)) as u32)) <= (scene)) {
        (*(si_pa)).scene = (0 as u32);
        { {
}
_printk(((b"\x013[  err][%s] %s: set audio scene val = %u !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_scene_set\0".as_ptr()) as *const u8), scene) };
    } else {
        (*(si_pa)).scene = scene;
    }
    if ((if (((((((((((((((((((((((((*(si_pa)).chip_type) == ((((6 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((7 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((8 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((12 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((11 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((19 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((16 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((25 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        if (((((*(si_pa)).power_mode) as i32)) == ((1 as i32))) {
            sia91xx_smartpa_soft_mute(si_pa);
            sipa_reg_init(si_pa);
            sia91xx_smartpa_start(si_pa, (0 as i32));
        }
    } else {
        if sipa_is_chip_en(si_pa) {
            sipa_reboot(si_pa);
        }
    }
    return (0 as i32);
}

// source line 935
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_multi_channel_load_fw(mut fwname: *mut u8) -> i32 {
    let mut i: i32 = (0 as i32);
    (0 as i32);
    mutex_lock((((&raw mut (sipa_mutex))) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (g_sipa_dev))) as *mut *mut sipa_dev_s)).wrapping_offset((i) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s))) {
                sipa_param_load_fw((((&raw mut (*((*((*((((&raw mut (g_sipa_dev))) as *mut *mut sipa_dev_s)).wrapping_offset((i) as isize)))).pdev)).dev)) as *mut device), fwname);
            }
        }
    }
    mutex_unlock((((&raw mut (sipa_mutex))) as *mut mutex));
    return (0 as i32);
}

// source line 953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_multi_channel_power_on_and_set_scene(mut scene: u32, mut pa_idx: u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut sipa: *mut sipa_dev_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    (0 as i32);
    mutex_lock((((&raw mut (sipa_mutex))) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            sipa = (*((((&raw mut (g_sipa_dev))) as *mut *mut sipa_dev_s)).wrapping_offset((i) as isize));
            if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (sipa)) {
                continue '__kf_loop_1;
            }
            if (((((pa_idx) as i32)) & ((((1 as i32)) << (((*(sipa)).channel_num) as u32))))) != 0 {
                ret = sipa_scene_set(sipa, scene);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[ err] %s: paidx:%d set scene fail, ret:0x%x\n\0".as_ptr()) as *const u8), ((b"sipa_multi_channel_power_on_and_set_scene\0".as_ptr()) as *const u8), i, ret) };
                    continue '__kf_loop_1;
                }
                sipa_resume(sipa);
            }
        }
    }
    mutex_unlock((((&raw mut (sipa_mutex))) as *mut mutex));
    return (0 as i32);
}

// source line 984
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_multi_channel_power_off(mut pa_idx: u8) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut sipa: *mut sipa_dev_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    (0 as i32);
    mutex_lock((((&raw mut (sipa_mutex))) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            sipa = (*((((&raw mut (g_sipa_dev))) as *mut *mut sipa_dev_s)).wrapping_offset((i) as isize));
            if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (sipa)) {
                continue '__kf_loop_1;
            }
            if (((((pa_idx) as i32)) & ((((1 as i32)) << (((*(sipa)).channel_num) as u32))))) != 0 {
                sipa_suspend(sipa);
            }
        }
    }
    mutex_unlock((((&raw mut (sipa_mutex))) as *mut mutex));
    return (0 as i32);
}

// source line 1005
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_get_channels() -> i32 {
    let mut i: i32 = (0 as i32);
    let mut count: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) != ((*((((&raw mut (g_sipa_dev))) as *mut *mut sipa_dev_s)).wrapping_offset((i) as isize)))) {
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    }
    return count;
}

// source line 1018
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_multi_channel_reg_dump() -> i32 {
    let mut i: i32 = (0 as i32);
    (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (g_sipa_dev))) as *mut *mut sipa_dev_s)).wrapping_offset((i) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s))) {
                sipa_multi_91xx_reg_dump((*((((&raw mut (g_sipa_dev))) as *mut *mut sipa_dev_s)).wrapping_offset((i) as isize)));
            }
        }
    }
    return (0 as i32);
}

// source line 1036
unsafe extern "C" fn sipa_device_show(mut cd: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return (0 as i64);
}

// source line 1042
unsafe extern "C" fn sipa_device_store(mut cd: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut len: u64) -> i64 {
    return (0 as i64);
}

// source line 1050
unsafe extern "C" fn sipa_cmd_show(mut cd: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut si_pa: *mut sipa_dev_s = ((dev_get_drvdata(((cd) as *const device))) as *mut sipa_dev_s);
    let mut chip_id: u8 = (0 as u8);
    let mut vals: [u8; 100] = core::mem::zeroed::<[u8; 100]>();
    let mut owi_pin_val: i32 = (0 as i32);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_cmd_show\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (buf)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: buf is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_cmd_show\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((if (((((((*(si_pa)).chip_type) == ((((9 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((10 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((13 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        owi_pin_val = gpio_get_value((((*(si_pa)).owi_pin) as u32));
        snprintf(buf, (((1024 as i32)) as u64), ((b"sipa_cmd_show : \nchannel_num = %u\nrst_pin = %d,\nowi_pin = %d,\nowi_mode = %u, delay = %u,\n\0".as_ptr()) as *const u8), (*(si_pa)).channel_num, (*(si_pa)).rst_pin, (*(si_pa)).owi_pin, (*((((&raw mut (*(si_pa)).owi_cur_mode)) as *mut u32)).wrapping_offset(((*(si_pa)).scene) as isize)), (*(si_pa)).owi_delay_us);
        return ((strlen(((buf) as *const u8))) as i64);
    }
    if (((*(si_pa)).regmap) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: regmap is NULL !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_cmd_show\0".as_ptr()) as *const u8)) };
        return ((((1 as i32)).wrapping_neg()) as i64);
    }
    if ((if (((((((((((((((((((((((((*(si_pa)).chip_type) == ((((6 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((7 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((8 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((12 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((11 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((19 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((16 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((25 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        sipa_91xx_reg_dump(si_pa, buf);
        return ((strlen(((buf) as *const u8))) as i64);
    }
    match (((*(si_pa)).chip_type) as i128) {
        1 => '__kf_sw_1: {
            sipa_regmap_read((*(si_pa)).regmap, (*(si_pa)).chip_type, (((65 as i32)) as u32), (((1 as i32)) as u32), (((((&raw mut (chip_id))) as *mut u8)) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            sipa_regmap_read((*(si_pa)).regmap, (*(si_pa)).chip_type, (0 as u32), (((1 as i32)) as u32), (((((&raw mut (chip_id))) as *mut u8)) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
    }
    memset((((((&raw mut (vals))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (100u64));
    sipa_regmap_read((*(si_pa)).regmap, (*(si_pa)).chip_type, (0 as u32), (((48 as i32)) as u32), (((((&raw mut (vals))) as *mut u8)) as *mut core::ffi::c_void));
    snprintf(buf, (((2048 as i32)) as u64), ((b"sipa_cmd_show : \nchannel_num = %u, chip id = 0x%02x \n      0  1  2  3  4  5  6  7  8  9  a  b  c  d  e  f\n00:  %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x\n01:  %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x\n02:  %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x\nrst_pin = %d, \nsi_pa_disable_pin = %d,  \ndynamic_updata_vdd_port = 0x%x \n\0".as_ptr()) as *const u8), (*(si_pa)).channel_num, ((chip_id) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((9 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((10 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((11 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((12 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((13 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((14 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((15 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((16 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((17 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((18 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((19 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((20 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((21 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((22 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((23 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((24 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((25 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((26 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((27 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((28 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((29 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((30 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((31 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((32 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((33 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((34 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((35 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((36 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((37 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((38 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((39 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((40 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((41 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((42 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((43 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((44 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((45 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((46 as i32)) as isize))) as i32), (((*((((&raw mut (vals))) as *mut u8)).wrapping_offset(((47 as i32)) as isize))) as i32), (*(si_pa)).rst_pin, (*(si_pa)).disable_pin, (*(si_pa)).dyn_ud_vdd_port);
    return ((strlen(((buf) as *const u8))) as i64);
}

// source line 1133
unsafe extern "C" fn sipa_cmd_store(mut cd: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut len: u64) -> i64 {
    let mut split_symb: *const u8 = ((b",\0".as_ptr()) as *const u8);
    let mut cur: *mut u8 = ((buf) as *mut u8);
    let mut after: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut si_pa: *mut sipa_dev_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    if ((cur) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: Command format is error !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_cmd_store\0".as_ptr()) as *const u8)) };
        return ((((515 as i32)).wrapping_neg()) as i64);
    }
    si_pa = ((dev_get_drvdata(((cd) as *const device))) as *mut sipa_dev_s);
    if ((si_pa) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s))) {
        return ((((515 as i32)).wrapping_neg()) as i64);
    }
    match ((simple_strtoul(((strsep((((&raw mut (cur))) as *mut *mut u8), split_symb)) as *const u8), (((&raw mut (after))) as *mut *mut u8), (((10 as i32)) as u32))) as i128) {
        1 => '__kf_sw_1: {
            sipa_resume(si_pa);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            sipa_suspend(si_pa);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                (0 as i32);
                break '__kf_sw_1;
            }
        },
        4 => '__kf_sw_1: {
            {
                if ((cur) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    { {
}
_printk(((b"\x013[  err][%s] %s: Command format is error !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_cmd_store\0".as_ptr()) as *const u8)) };
                    return ((((515 as i32)).wrapping_neg()) as i64);
                }
                sipa_set_mode(si_pa, ((simple_strtoul(((strsep((((&raw mut (cur))) as *mut *mut u8), split_symb)) as *const u8), (((&raw mut (after))) as *mut *mut u8), (((10 as i32)) as u32))) as u32));
                break '__kf_sw_1;
            }
        },
        5 => '__kf_sw_1: {
            {
                let mut addr: u8 = 0 as u8;
                let mut val: u32 = 0 as u32;
                if ((cur) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    { {
}
_printk(((b"\x013[  err][%s] %s: Command format is error !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_cmd_store\0".as_ptr()) as *const u8)) };
                    return ((((515 as i32)).wrapping_neg()) as i64);
                }
                if (((*(si_pa)).regmap) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap))) {
                    { {
}
_printk(((b"\x013[  err][%s] %s: regmap is NULL !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_cmd_store\0".as_ptr()) as *const u8)) };
                    return ((((515 as i32)).wrapping_neg()) as i64);
                }
                addr = ((simple_strtoul(((strsep((((&raw mut (cur))) as *mut *mut u8), split_symb)) as *const u8), (((&raw mut (after))) as *mut *mut u8), (((16 as i32)) as u32))) as u8);
                if (((0 as i32)) != (regmap_read((*(si_pa)).regmap, ((addr) as u32), (((&raw mut (val))) as *mut u32)))) {
                    (0 as i32);
                } else {
                    (0 as i32);
                }
                break '__kf_sw_1;
            }
        },
        6 => '__kf_sw_1: {
            {
                let mut addr: u8 = 0 as u8;
                let mut val: u32 = 0 as u32;
                if ((cur) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    { {
}
_printk(((b"\x013[  err][%s] %s: Command format is error !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_cmd_store\0".as_ptr()) as *const u8)) };
                    return ((((515 as i32)).wrapping_neg()) as i64);
                }
                if (((*(si_pa)).regmap) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap))) {
                    { {
}
_printk(((b"\x013[  err][%s] %s: regmap is NULL !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_cmd_store\0".as_ptr()) as *const u8)) };
                    return ((((515 as i32)).wrapping_neg()) as i64);
                }
                addr = ((simple_strtoul(((strsep((((&raw mut (cur))) as *mut *mut u8), split_symb)) as *const u8), (((&raw mut (after))) as *mut *mut u8), (((16 as i32)) as u32))) as u8);
                if ((cur) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    { {
}
_printk(((b"\x013[  err][%s] %s: Command format is error !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_cmd_store\0".as_ptr()) as *const u8)) };
                    return ((((515 as i32)).wrapping_neg()) as i64);
                }
                val = ((simple_strtoul(((strsep((((&raw mut (cur))) as *mut *mut u8), split_symb)) as *const u8), (((&raw mut (after))) as *mut *mut u8), (((16 as i32)) as u32))) as u32);
                { {
}
_printk(((b"\x016[ info][%s] %s: addr:0x%x, val:0x%x !!\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_cmd_store\0".as_ptr()) as *const u8), ((addr) as i32), val) };
                if (((0 as i32)) != (regmap_write((*(si_pa)).regmap, ((addr) as u32), val))) {
                    { {
}
_printk(((b"\x013[  err][%s] %s: err regmap_write \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_cmd_store\0".as_ptr()) as *const u8)) };
                }
                break '__kf_sw_1;
            }
        },
        101 => '__kf_sw_1: {
            {
                let mut temp_us: u32 = 0 as u32;
                if ((cur) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    { {
}
_printk(((b"\x013[  err][%s] %s: Command format is error !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_cmd_store\0".as_ptr()) as *const u8)) };
                    return ((((515 as i32)).wrapping_neg()) as i64);
                }
                temp_us = ((simple_strtoul(((strsep((((&raw mut (cur))) as *mut *mut u8), split_symb)) as *const u8), (((&raw mut (after))) as *mut *mut u8), (((10 as i32)) as u32))) as u32);
                if ((temp_us) < ((((160 as i32)) as u32))) {
                    (*(si_pa)).owi_delay_us = temp_us;
                } else {
                    (*(si_pa)).owi_delay_us = (((160 as i32)) as u32);
                }
                break '__kf_sw_1;
            }
        },
        200 => '__kf_sw_1: {
            {
                memset((((((&raw mut (*(si_pa)).err_info)) as *mut sipa_err)) as *mut core::ffi::c_void), (0 as i32), (72u64));
                break '__kf_sw_1;
            }
        },
        100 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x016[ info][%s] %s: the option OWI_SUPPORT_WRITE_DATA unsupport!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_cmd_store\0".as_ptr()) as *const u8)) };
                break '__kf_sw_1;
            }
        },
        612 => '__kf_sw_1: {
            {
                if (((0 as i32)) == ((*(si_pa)).disable_pin)) {
                    let mut gpio_value: u32 = (((255 as i32)) as u32);
                    gpio_value = ((gpio_get_value((((*(si_pa)).rst_pin) as u32))) as u32);
                    (0 as i32);
                }
                break '__kf_sw_1;
            }
        },
        613 => '__kf_sw_1: {
            {
                let mut value: u8 = 0 as u8;
                if ((cur) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    { {
}
_printk(((b"\x013[  err][%s] %s: Command format is error !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_cmd_store\0".as_ptr()) as *const u8)) };
                    return ((((515 as i32)).wrapping_neg()) as i64);
                }
                if (((0 as i32)) == ((*(si_pa)).disable_pin)) {
                    value = ((((simple_strtoul(((strsep((((&raw mut (cur))) as *mut *mut u8), split_symb)) as *const u8), (((&raw mut (after))) as *mut *mut u8), (((16 as i32)) as u32))) as u32)) as u8);
                    gpio_set_value((((*(si_pa)).rst_pin) as u32), ((value) as i32));
                    usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
                    (0 as i32);
                }
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            return ((((515 as i32)).wrapping_neg()) as i64);
        },
    }
    return ((len) as i64);
}

// source line 1324
unsafe extern "C" fn sipa_power_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut si_pa: *mut sipa_dev_s = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_power_get\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(si_pa)).power_mode) as i64);
    (0 as i32);
    return (0 as i32);
}

// source line 1349
unsafe extern "C" fn sipa_power_set(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut si_pa: *mut sipa_dev_s = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_power_set\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    if (((((1 as i32)) as i64)) == ((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)))) {
        sipa_resume(si_pa);
    } else {
        sipa_suspend(si_pa);
    }
    return (0 as i32);
}

// source line 1379
unsafe extern "C" fn sipa_audio_scene_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut si_pa: *mut sipa_dev_s = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_audio_scene_get\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(si_pa)).scene) as i64);
    (0 as i32);
    return (0 as i32);
}

// source line 1404
unsafe extern "C" fn sipa_audio_scene_set(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut si_pa: *mut sipa_dev_s = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    let mut scene: u32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u32);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_audio_scene_set\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    sipa_scene_set(si_pa, scene);
    return (0 as i32);
}

// source line 1427
unsafe extern "C" fn sipa_pvdd_limit_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (0 as i64);
    return (0 as i32);
}

// source line 1435
unsafe extern "C" fn sipa_pvdd_limit_set(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut si_pa: *mut sipa_dev_s = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_pvdd_limit_set\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    sipa_regmap_set_pvdd_limit((*(si_pa)).regmap, (*(si_pa)).chip_type, (*(si_pa)).channel_num, (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u32));
    return (0 as i32);
}

// source line 1462
unsafe extern "C" fn sipa_status_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut si_pa: *mut sipa_dev_s = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_status_get\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(si_pa)).pa_status) as i64);
    (0 as i32);
    return (0 as i32);
}

// source line 1487
unsafe extern "C" fn sipa_status_set(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    return (0 as i32);
}

// source line 1493
unsafe extern "C" fn sipa_chip_type_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut si_pa: *mut sipa_dev_s = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_chip_type_get\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(si_pa)).chip_type) as i64);
    (0 as i32);
    return (0 as i32);
}

// source line 1518
unsafe extern "C" fn sipa_chip_type_set(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    return (0 as i32);
}

// source line 1524
unsafe extern "C" fn sipa_mute_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut si_pa: *mut sipa_dev_s = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_mute_get\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(si_pa)).mute) as i64);
    (0 as i32);
    return (0 as i32);
}

// source line 1549
unsafe extern "C" fn sipa_mute_set(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut si_pa: *mut sipa_dev_s = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_mute_set\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    if (((((*(si_pa)).power_mode) as i32)) == ((0 as i32))) {
        if (((((1 as i32)) as i64)) == ((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)))) {
            (*(si_pa)).mute = ((1 as i32)) != 0;
        } else {
            (*(si_pa)).mute = ((0 as i32)) != 0;
        }
    }
    return (0 as i32);
}

// source line 1583
unsafe extern "C" fn sipa_reg_get(mut kcontrol: *mut snd_kcontrol, mut data: *mut u32, mut size: u32) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut si_pa: *mut sipa_dev_s = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    let mut regval: [u8; 12] = core::mem::zeroed::<[u8; 12]>();
    let mut tlv: *mut u32 = (((((&raw mut (regval))) as *mut u8)) as *mut u32);
    let mut ret: i32 = (0 as i32);
    let mut addr: u32 = (0 as u32);
    let mut value: u32 = (0 as u32);
    if ((((si_pa) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)))) || ((((*(si_pa)).regmap) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap))))) {
        { {
}
_printk(((b"\x013[  err][%s] pa or i2c not init\n\0".as_ptr()) as *const u8), ((b"sipa_reg_get\0".as_ptr()) as *const u8)) };
        return ((14 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (regval))) as *mut u8)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), (12 as u64))) != 0 {
        { {
}
_printk(((b"\x013[  err][%s] ,Fail copy to user Ptr:%p\n\0".as_ptr()) as *const u8), ((b"sipa_reg_get\0".as_ptr()) as *const u8), data) };
        return ((14 as i32)).wrapping_neg();
    }
    addr = (((((((((*((((&raw mut (regval))) as *mut u8)).wrapping_offset(((8 as u64)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (regval))) as *mut u8)).wrapping_offset(((9 as u64)) as isize))) as i32)))) as u32);
    regmap_read((*(si_pa)).regmap, addr, (((&raw mut (value))) as *mut u32));
    (*((((&raw mut (regval))) as *mut u8)).wrapping_offset(((10 as u64)) as isize)) = ((((((value) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    (*((((&raw mut (regval))) as *mut u8)).wrapping_offset(((11 as u64)) as isize)) = ((((value) & ((((255 as i32)) as u32)))) as u8);
    (0 as i32);
    if (copy_to_user(((data) as *mut core::ffi::c_void), (((((&raw mut (regval))) as *mut u8)) as *const core::ffi::c_void), (12 as u64))) != 0 {
        { {
}
_printk(((b"\x013[  err][%s] ,Fail copy to user Ptr:%p\n\0".as_ptr()) as *const u8), ((b"sipa_reg_get\0".as_ptr()) as *const u8), data) };
        ret = ((14 as i32)).wrapping_neg();
    }
    (0 as i32);
    return ret;
}

// source line 1632
unsafe extern "C" fn sipa_reg_set(mut kcontrol: *mut snd_kcontrol, mut data: *const u32, mut size: u32) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut si_pa: *mut sipa_dev_s = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    let mut regval: [u8; 12] = core::mem::zeroed::<[u8; 12]>();
    let mut tlv: *mut u32 = (((((&raw mut (regval))) as *mut u8)) as *mut u32);
    let mut addr: u32 = (0 as u32);
    let mut value: u32 = (0 as u32);
    if ((((si_pa) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)))) || ((((*(si_pa)).regmap) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap))))) {
        { {
}
_printk(((b"\x013[  err][%s] pa or i2c not init\n\0".as_ptr()) as *const u8), ((b"sipa_reg_set\0".as_ptr()) as *const u8)) };
        return ((14 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (regval))) as *mut u8)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), (12 as u64))) != 0 {
        { {
}
_printk(((b"\x013[  err][%s] ,Fail copy to user Ptr:%p\n\0".as_ptr()) as *const u8), ((b"sipa_reg_set\0".as_ptr()) as *const u8), data) };
        return ((14 as i32)).wrapping_neg();
    }
    addr = (((((((((*((((&raw mut (regval))) as *mut u8)).wrapping_offset(((8 as u64)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (regval))) as *mut u8)).wrapping_offset(((9 as u64)) as isize))) as i32)))) as u32);
    value = (((((((((*((((&raw mut (regval))) as *mut u8)).wrapping_offset(((10 as u64)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (regval))) as *mut u8)).wrapping_offset(((11 as u64)) as isize))) as i32)))) as u32);
    (0 as i32);
    regmap_write((*(si_pa)).regmap, addr, value);
    return (0 as i32);
}

// source line 1682
unsafe extern "C" fn sia91xx_spksw_gpio_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut si_pa: *mut sipa_dev_s = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    let mut current_level: i32 = gpio_get_value_cansleep((((*(si_pa)).spksw_gpio) as u32));
    { {
}
_dev_info((((((&raw mut (*((*(si_pa)).client)).dev)) as *mut device)) as *const device), ((b"spksw level cached = %d, actual = %d\n\0".as_ptr()) as *const u8), (*(si_pa)).spksw_level, current_level);
 };
    if ((current_level) < ((0 as i32))) {
        (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((*(si_pa)).spksw_level) as u32);
    } else {
        (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((current_level) as u32);
        (*(si_pa)).spksw_level = current_level;
    }
    return (0 as i32);
}

// source line 1704
unsafe extern "C" fn sia91xx_spksw_gpio_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut si_pa: *mut sipa_dev_s = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    let mut spksw_gpio: i32 = (((*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    { {
}
_dev_info((((((&raw mut (*((*(si_pa)).client)).dev)) as *mut device)) as *const device), ((b"spksw = %d\n\0".as_ptr()) as *const u8), spksw_gpio);
 };
    gpio_set_value_cansleep((((*(si_pa)).spksw_gpio) as u32), (((!((!((spksw_gpio) != 0))))) as i32));
    return (0 as i32);
}

// source line 1773
unsafe extern "C" fn sipa_spkr_pa_event(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut si_pa: *mut sipa_dev_s = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_spkr_pa_event\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    match ((event) as i128) {
        2 => '__kf_sw_1: {
            sipa_resume(si_pa);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            sipa_suspend(si_pa);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[  err][%s] %s: msg = %d \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_spkr_pa_event\0".as_ptr()) as *const u8), event) };
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 1822
unsafe extern "C" fn sipa_component_probe(mut component: *mut snd_soc_component) -> i32 {
    let mut si_pa: *mut sipa_dev_s = ((snd_soc_component_get_drvdata(component)) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_component_probe\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x016[debug][%s] %s: running \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_component_probe\0".as_ptr()) as *const u8)) };
    if ((if (((((((((((((((((((((((((*(si_pa)).chip_type) == ((((6 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((7 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((8 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((12 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((11 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((19 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((16 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((25 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        sia91xx_component_probe(component);
    }
    return (0 as i32);
}

// source line 1836
unsafe extern "C" fn sipa_component_remove(mut component: *mut snd_soc_component) {
    { {
}
_printk(((b"\x016[debug][%s] %s: running \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_component_remove\0".as_ptr()) as *const u8)) };
    return;
}

// source line 1869
unsafe extern "C" fn sipa_component_write(mut component: *mut snd_soc_component, mut reg: u32, mut val: u32) -> i32 {
    return (0 as i32);
}

// source line 1875
unsafe extern "C" fn sipa_component_read(mut component: *mut snd_soc_component, mut reg: u32) -> u32 {
    return (0 as u32);
}

// source line 1926
#[unsafe(no_mangle)]
pub unsafe extern "C" fn find_sipa_dev(mut of_node: *mut device_node) -> *mut sipa_dev_s {
    let mut si_pa: *mut sipa_dev_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    let mut find: *mut sipa_dev_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    let mut i: i32 = (0 as i32);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)) == (of_node)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: NULL == input parameter \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"find_sipa_dev\0".as_ptr()) as *const u8)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    }
    mutex_lock((((&raw mut (sipa_mutex))) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            si_pa = (*((((&raw mut (g_sipa_dev))) as *mut *mut sipa_dev_s)).wrapping_offset((i) as isize));
            if ((si_pa) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s))) {
                continue '__kf_loop_1;
            }
            if (((((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)) != (of_node))) && ((((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device)) != ((*(si_pa)).pdev)))) {
                if ((of_node) == (((*((*(si_pa)).pdev)).dev).of_node)) {
                    find = si_pa;
                    break '__kf_loop_1;
                }
            }
        }
    }
    mutex_unlock((((&raw mut (sipa_mutex))) as *mut mutex));
    return find;
}

// source line 1959
unsafe extern "C" fn create_sipa_dev(mut dev: *mut device) -> *mut sipa_dev_s {
    let mut si_pa: *mut sipa_dev_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    let mut i: i32 = (0 as i32);
    si_pa = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((536u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((536u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: dev[%s] cannot create memory for si_pa\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"create_sipa_dev\0".as_ptr()) as *const u8), (*(dev)).init_name) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    }
    mutex_lock((((&raw mut (sipa_mutex))) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == ((*((((&raw mut (g_sipa_dev))) as *mut *mut sipa_dev_s)).wrapping_offset((i) as isize)))) {
                (*((((&raw mut (g_sipa_dev))) as *mut *mut sipa_dev_s)).wrapping_offset((i) as isize)) = si_pa;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (sipa_mutex))) as *mut mutex));
    if ((((i) as u64)) >= ((4 as u64))) {
        kfree(((si_pa) as *const core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    }
    snprintf((((&raw mut (*(si_pa)).name)) as *mut u8), strlen(((b"sipa-spk.%u\0".as_ptr()) as *const u8)), ((b"sipa-spk.%u\0".as_ptr()) as *const u8), i);
    (0 as i32);
    return si_pa;
}

// source line 1993
unsafe extern "C" fn put_sipa_dev(mut si_pa: *mut sipa_dev_s) {
    let mut i: i32 = (0 as i32);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: NULL == si_pa \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"put_sipa_dev\0".as_ptr()) as *const u8)) };
        return;
    }
    (0 as i32);
    if (((((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device)) != ((*(si_pa)).pdev))) || ((((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client)) != ((*(si_pa)).client)))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            if ((si_pa) == ((*((((&raw mut (g_sipa_dev))) as *mut *mut sipa_dev_s)).wrapping_offset((i) as isize)))) {
                kfree(((si_pa) as *const core::ffi::c_void));
                (*((((&raw mut (g_sipa_dev))) as *mut *mut sipa_dev_s)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as u64)) >= ((4 as u64))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: dev[%s] cannot find in device array\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"put_sipa_dev\0".as_ptr()) as *const u8), (((&raw mut (*(si_pa)).name)) as *mut u8)) };
    }
}

// source line 2022
unsafe extern "C" fn get_chip_type(mut name: *const u8) -> u32 {
    let mut i: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *const u8)) == (name)) {
        return (((200 as i32)) as u32);
    }
    { {
}
_printk(((b"\x016[ info][%s] %s: chip : %s \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"get_chip_type\0".as_ptr()) as *const u8), name) };
    len = ((strlen(name)) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((26 as u64)))) { break '__kf_loop_1; }
            if ((((strlen((*((((&raw mut (support_chip_type_name_table))) as *mut *const u8)).wrapping_offset((i) as isize)))) == (((len) as u64)))) && ((((0 as i32)) == (memcmp((((*((((&raw mut (support_chip_type_name_table))) as *mut *const u8)).wrapping_offset((i) as isize))) as *const core::ffi::c_void), ((name) as *const core::ffi::c_void), ((len) as u64)))))) {
                { {
}
_printk(((b"\x016[ info][%s] %s: chip_type = %d\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"get_chip_type\0".as_ptr()) as *const u8), i) };
                return ((i) as u32);
            }
        }
    }
    return (((200 as i32)) as u32);
}

// source line 2075
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_one_available_chip_type(mut chip_type: u32) -> u32 {
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            if ((chip_type) == (((*((((&raw const (sipa_compat_table))) as *const sipa_chip_compat)).wrapping_offset((i) as isize))).sub_type)) {
                if (((0 as u32)) < (((*((((&raw const (sipa_compat_table))) as *const sipa_chip_compat)).wrapping_offset((i) as isize))).num)) {
                    return (*(((*((((&raw const (sipa_compat_table))) as *const sipa_chip_compat)).wrapping_offset((i) as isize))).chips).wrapping_offset(((0 as i32)) as isize));
                }
            }
        }
    }
    return chip_type;
}

// source line 2091
unsafe extern "C" fn sipa_set_rst(mut si_pa: *mut sipa_dev_s, mut value: i32) {
    if ((if (((((0 as i32)) == ((*(si_pa)).disable_pin))) && ((((((((((((((((*(si_pa)).chip_type) == ((((14 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((1 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((18 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32))))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        gpio_set_value((((*(si_pa)).rst_pin) as u32), value);
        usleep_range((((1000 as i32)) as u64), (((1200 as i32)) as u64));
    }
}

// source line 2101
unsafe extern "C" fn check_sipa_status(mut si_pa: *mut sipa_dev_s) -> i32 {
    let mut ret: i32 = (0 as i32);
    sipa_set_rst(si_pa, (1 as i32));
    if (((((1 as i32)) as u32)) == ((*(si_pa)).en_dyn_id)) {
        ret = gpio_get_value((((*(si_pa)).id_pin) as u32));
        { {
}
_printk(((b"\x016[ info][%s] ch %d id_pin_val = %d\n\0".as_ptr()) as *const u8), ((b"check_sipa_status\0".as_ptr()) as *const u8), (*(si_pa)).channel_num, ret) };
    } else {
        ret = sipa_regmap_check_chip_id((*(si_pa)).regmap, (*(si_pa)).channel_num, (*(si_pa)).chip_type);
    }
    sipa_set_rst(si_pa, (0 as i32));
    return ret;
}

// source line 2122
unsafe extern "C" fn distinguish_chip_type(mut si_pa: *mut sipa_dev_s) {
    if (((((200 as i32)) as u32)) == ((*(si_pa)).chip_type)) {
        { {
}
_printk(((b"\x016[ info][%s] %s: there is no si_pa device \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"distinguish_chip_type\0".as_ptr()) as *const u8)) };
    } else {
        if (((((1 as i32)) as u32)) == ((*(si_pa)).en_dyn_id)) {
            if (((1 as i32)) == (check_sipa_status(si_pa))) {
                (*(si_pa)).chip_type = (((9 as i32)) as u32);
            } else {
                if (((0 as i32)) == (check_sipa_status(si_pa))) {
                    (*(si_pa)).chip_type = (((10 as i32)) as u32);
                }
            }
            device_create_file((((&raw mut (*((*(si_pa)).pdev)).dev)) as *mut device), (((((&raw mut (dev_attr_sipa_device))) as *mut device_attribute)) as *const device_attribute));
            { {
}
_printk(((b"\x016[ info][%s] %s: sipa device is available, chip_type = %d .\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"distinguish_chip_type\0".as_ptr()) as *const u8), (*(si_pa)).chip_type) };
        } else {
            if (((0 as i32)) != (check_sipa_status(si_pa))) {
                { {
}
_printk(((b"\x016[ info][%s] %s:  failed to check_sipa_status\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"distinguish_chip_type\0".as_ptr()) as *const u8)) };
            } else {
                device_create_file((((&raw mut (*((*(si_pa)).pdev)).dev)) as *mut device), (((((&raw mut (dev_attr_sipa_device))) as *mut device_attribute)) as *const device_attribute));
                { {
}
_printk(((b"\x016[ info][%s] %s: sipa device is available, chip_type = %d .\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"distinguish_chip_type\0".as_ptr()) as *const u8), (*(si_pa)).chip_type) };
            }
        }
    }
}

// source line 2156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_compatible_chips_adapt(mut si_pa: *mut sipa_dev_s) {
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            if (((*(si_pa)).chip_type) == (((*((((&raw const (sipa_compat_table))) as *const sipa_chip_compat)).wrapping_offset((i) as isize))).sub_type)) {
                sipa_set_rst(si_pa, (1 as i32));
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < (((*((((&raw const (sipa_compat_table))) as *const sipa_chip_compat)).wrapping_offset((i) as isize))).num))) { break '__kf_loop_2; }
                        if (((((core::ptr::null_mut::<core::ffi::c_void>() as *const u32)) != (((*((((&raw const (sipa_compat_table))) as *const sipa_chip_compat)).wrapping_offset((i) as isize))).chips))) && ((((0 as i32)) == (sipa_regmap_check_chip_id((*(si_pa)).regmap, (*(si_pa)).channel_num, (*(((*((((&raw const (sipa_compat_table))) as *const sipa_chip_compat)).wrapping_offset((i) as isize))).chips).wrapping_offset((j) as isize))))))) {
                            (*(si_pa)).chip_type = (*(((*((((&raw const (sipa_compat_table))) as *const sipa_chip_compat)).wrapping_offset((i) as isize))).chips).wrapping_offset((j) as isize));
                            break '__kf_loop_2;
                        }
                    }
                }
                sipa_set_rst(si_pa, (0 as i32));
                if ((((j) as u32)) >= (((*((((&raw const (sipa_compat_table))) as *const sipa_chip_compat)).wrapping_offset((i) as isize))).num)) {
                    (*(si_pa)).chip_type = (((200 as i32)) as u32);
                }
                { {
}
_printk(((b"\x016[ info][%s] %s: chip_type = %u \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_compatible_chips_adapt\0".as_ptr()) as *const u8), (*(si_pa)).chip_type) };
                break '__kf_loop_1;
            }
        }
    }
    distinguish_chip_type(si_pa);
}

// source line 2197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_pending_actions(mut si_pa: *mut sipa_dev_s) -> i32 {
    let mut chip_cfg: __sipa_chip_cfg = core::mem::zeroed::<__sipa_chip_cfg>();
    let mut extra_cfg: __sipa_extra_cfg = core::mem::zeroed::<__sipa_extra_cfg>();
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) == (sipa_param_read_chip_cfg((*(si_pa)).channel_num, (*(si_pa)).chip_type, (((&raw mut (chip_cfg))) as *mut __sipa_chip_cfg)))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: read_chip_cfg return NULL \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_pending_actions\0".as_ptr()) as *const u8)) };
        return ((14 as i32)).wrapping_neg();
    }
    if (((0 as i32)) != (sipa_param_read_extra_cfg((*(si_pa)).channel_num, (((&raw mut (extra_cfg))) as *mut __sipa_extra_cfg)))) {
        return ((14 as i32)).wrapping_neg();
    }
    (*(si_pa)).dyn_ud_vdd_port = core::ptr::read_unaligned(((&raw mut (extra_cfg).dyn_ud_vdd_port)) as *const u32);
    g_dyn_ud_vdd_port = core::ptr::read_unaligned(((&raw mut (extra_cfg).dyn_ud_vdd_port)) as *const u32);
    if ((if (((((((*(si_pa)).chip_type) == ((((9 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((10 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((13 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        sipa_owi_init(si_pa, (((&raw mut (chip_cfg).owi_mode)) as *mut u32));
    }
    if ((if (!((((((((((((((((((((((((((*(si_pa)).chip_type) == ((((6 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((7 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((8 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((12 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((11 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((19 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((16 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((25 as i32)) as u32))))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        sipa_suspend(si_pa);
    }
    { {
}
_printk(((b"\x016[ info][%s] %s: sipa %d driver init done \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_pending_actions\0".as_ptr()) as *const u8), (*(si_pa)).channel_num) };
    return (0 as i32);
}

// source line 2238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_i2c_probe(mut client: *mut i2c_client) -> i32 {
    let mut si_pa: *mut sipa_dev_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    let mut sipa_of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut sipa_fw_name: *mut u8 = ((b"sipa.bin\0".as_ptr()) as *mut u8);
    let mut ret: i32 = (0 as i32);
    let mut addr_offset: i32 = (0 as i32);
    let mut dai: *mut snd_soc_dai_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_driver);
    let mut value: u32 = 0 as u32;
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client)) == (client)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: client is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_probe\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x016[ info][%s] %s: i2c addr = 0x%02x \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_probe\0".as_ptr()) as *const u8), (((*(client)).addr) as i32)) };
    if (!(check_smartpa_type(((b"sia91xx\0".as_ptr()) as *const u8)))) {
        { {
}
_printk(((b"\x014[ warn][%s] %s: smartpa type %d already probed, abort\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_probe\0".as_ptr()) as *const u8), get_smartpa_type()) };
        return ((19 as i32)).wrapping_neg();
    }
    if (!(i2c_check_functionality((*(client)).adapter, (((1 as i32)) as u32)))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: i2c_check_functionality return -ENODEV \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_probe\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    sipa_of_node = of_parse_phandle(((((*(client)).dev).of_node) as *const device_node), ((b"si,sipa-dev\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(sipa_of_node).is_null())) {
        { {
}
_printk(((b"\x013[  err][%s] %s: failed to get si,sipa-dev !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_probe\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    si_pa = find_sipa_dev(sipa_of_node);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: can't find si_pa\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_probe\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    if (((((200 as i32)) as u32)) == ((*(si_pa)).chip_type)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: CHIP_TYPE_UNKNOWN == chip_type !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_probe\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    ret = of_property_read_s32(((((*(client)).dev).of_node) as *const device_node), ((b"si,sipa-addr_offset\0".as_ptr()) as *const u8), (((&raw mut (addr_offset))) as *mut i32));
    if (((0 as i32)) != (ret)) {
        { {
}
_printk(((b"\x016[ info][%s] %s: addr_offset default value!!!\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_probe\0".as_ptr()) as *const u8)) };
        addr_offset = (0 as i32);
    }
    { let __lp = ((&raw mut (*(client)).addr)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((addr_offset) as u16)); *__lp = __nv; __nv };
    if (((((*(client)).addr) as i32)) > ((127 as i32))) {
        { {
}
_printk(((b"\x013[ err][%s] %s: client addr error!\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_probe\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    (*(si_pa)).regmap = sipa_regmap_init(client, (*(si_pa)).channel_num, get_one_available_chip_type((*(si_pa)).chip_type));
    if __kforge_is_err((((*(si_pa)).regmap) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: regmap_init_i2c error [TF-NOSOUND]!!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_probe\0".as_ptr()) as *const u8)) };
        return ((__kforge_ptr_err((((*(si_pa)).regmap) as *const core::ffi::c_void))) as i32);
    }
    if (((*(si_pa)).chip_type) == ((((15 as i32)) as u32))) {
        ret = regmap_read((*(si_pa)).regmap, (0 as u32), (((&raw mut (value))) as *mut u32));
        if ((ret) < ((0 as i32))) {
            sipa_regmap_remove(si_pa);
            { let __lp = ((&raw mut (*(client)).addr)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_sub((((48 as i32)) as u16)); *__lp = __nv; __nv };
            (*(si_pa)).regmap = sipa_regmap_init(client, (*(si_pa)).channel_num, get_one_available_chip_type((*(si_pa)).chip_type));
            if __kforge_is_err((((*(si_pa)).regmap) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013[  err][%s] %s: regmap_init_i2c error !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_probe\0".as_ptr()) as *const u8)) };
                return ((__kforge_ptr_err((((*(si_pa)).regmap) as *const core::ffi::c_void))) as i32);
            }
            ret = regmap_read((*(si_pa)).regmap, (0 as u32), (((&raw mut (value))) as *mut u32));
        }
        { {
}
_printk(((b"\x016[ info][%s] %s: read chip id = 0x%x !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_probe\0".as_ptr()) as *const u8), value) };
    }
    (*(si_pa)).client = client;
    dev_set_drvdata((((&raw mut (*(client)).dev)) as *mut device), ((si_pa) as *mut core::ffi::c_void));
    if (((((0 as u32)) == ((*(si_pa)).chip_type))) && ((((0 as u32)) == ((*(si_pa)).channel_num)))) {
        g_default_sia_dev = si_pa;
    }
    if gpio_is_valid((*(si_pa)).rst_pin) {
        ret = devm_gpio_request_one((((&raw mut (*(client)).dev)) as *mut device), (((*(si_pa)).rst_pin) as u32), (0 as u64), ((b"SIA91XX_RST\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[ err][%s] %s: rst gpio request failed!\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_probe\0".as_ptr()) as *const u8)) };
            if ((ret) == (((16 as i32)).wrapping_neg())) {
                return ((517 as i32)).wrapping_neg();
            }
        }
    }
    if ((*(si_pa)).en_compatible_type) != 0 {
        sipa_compatible_chips_adapt(si_pa);
    }
    if ((if (((((((((((((((((((((((((*(si_pa)).chip_type) == ((((6 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((7 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((8 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((12 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((11 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((19 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((16 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((25 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        ret = sia91xx_detect_chip(si_pa);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[  err][%s] %s: sia91xx detect fail !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_probe\0".as_ptr()) as *const u8)) };
            return ret;
        }
        set_smartpa_type(((b"sia91xx\0".as_ptr()) as *const u8), (((8u64)) as u32));
        if gpio_is_valid((*(si_pa)).spksw_gpio) {
            ret = devm_gpio_request_one((((&raw mut (*(client)).dev)) as *mut device), (((*(si_pa)).spksw_gpio) as u32), (0 as u64), ((b"sia91xx_spksw\0".as_ptr()) as *const u8));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[  err][%s] %s: spksw gpio request failed!\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_probe\0".as_ptr()) as *const u8)) };
                return ret;
            }
        }
        dai = ((devm_kzalloc((((&raw mut (*(client)).dev)) as *mut device), (208u64), (3264 as u32))) as *mut snd_soc_dai_driver);
        if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_driver)) == (dai)) {
            return ((12 as i32)).wrapping_neg();
        }
        memcpy(((dai) as *mut core::ffi::c_void), (((((&raw mut (sia91xx_dai))) as *mut snd_soc_dai_driver)) as *const core::ffi::c_void), (208u64));
        sia91xx_append_i2c_address((((&raw mut (*(client)).dev)) as *mut device), client, (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dapm_widget), (0 as i32), dai, (((1 as u64)) as i32));
        ret = devm_snd_soc_register_component((((&raw mut (*(client)).dev)) as *mut device), (((((&raw mut (soc_component_dev_sipa))) as *mut snd_soc_component_driver)) as *const snd_soc_component_driver), dai, (((1 as u64)) as i32));
        if ((ret) < ((0 as i32))) {
            { {
}
_dev_err((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"Failed to register sia91xx: %d [TF-NOSOUND]\n\0".as_ptr()) as *const u8), ret);
 };
            return ret;
        }
        { {
}
_printk(((b"\x016[info][%s] snd_soc_register_codec ret = %d !\n\0".as_ptr()) as *const u8), ((b"sipa_i2c_probe\0".as_ptr()) as *const u8), ret) };
        set_smartpa_codec((((&raw mut (*(client)).dev)) as *mut device), ((*(dai).wrapping_offset(((0 as i32)) as isize))).name);
    }
    if ((if (((((((200 as i32)) as u32)) != ((*(si_pa)).chip_type))) && ((!((((((((*(si_pa)).chip_type) == ((((9 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((10 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((13 as i32)) as u32))))))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        device_create_file((((&raw mut (*((*(si_pa)).pdev)).dev)) as *mut device), (((((&raw mut (dev_attr_sipa_cmd))) as *mut device_attribute)) as *const device_attribute));
        sipa_param_load_fw((((&raw mut (*(client)).dev)) as *mut device), sipa_fw_name);
    }
    { {
}
_printk(((b"\x016[ info][%s] %s: finish i2c addr = 0x%02x, name:%s, channel:%d\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_probe\0".as_ptr()) as *const u8), (((*(client)).addr) as i32), (((&raw mut (*(si_pa)).name)) as *mut u8), (*(si_pa)).channel_num) };
    return (0 as i32);
}

// source line 2460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_i2c_remove(mut client: *mut i2c_client) {
    let mut si_pa: *mut sipa_dev_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client)) == (client)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: client is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_remove\0".as_ptr()) as *const u8)) };
        return;
    }
    { {
}
_printk(((b"\x016[ info][%s] %s: remove \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_remove\0".as_ptr()) as *const u8)) };
    si_pa = ((dev_get_drvdata((((((&raw mut (*(client)).dev)) as *mut device)) as *const device))) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_remove\0".as_ptr()) as *const u8)) };
        return;
    }
    if ((if (((((((((((((((((((((((((*(si_pa)).chip_type) == ((((6 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((7 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((8 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((12 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((11 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((19 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((16 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((25 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        if gpio_is_valid((*(si_pa)).irq_pin) {
            cancel_delayed_work_sync((((&raw mut (*(si_pa)).interrupt_work)) as *mut delayed_work));
        }
    }
    (*(si_pa)).regmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap);
    (*(si_pa)).client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client);
    put_sipa_dev(si_pa);
    return;
}

// source line 2494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_i2c_shutdown(mut client: *mut i2c_client) {
    let mut si_pa: *mut sipa_dev_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    { {
}
_printk(((b"\x016[ info][%s] %s: running \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_shutdown\0".as_ptr()) as *const u8)) };
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client)) == (client)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: client is NULL\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_shutdown\0".as_ptr()) as *const u8)) };
        return;
    }
    si_pa = ((dev_get_drvdata((((((&raw mut (*(client)).dev)) as *mut device)) as *const device))) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_i2c_shutdown\0".as_ptr()) as *const u8)) };
        return;
    }
    if ((if (!((((((((*(si_pa)).chip_type) == ((((9 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((10 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((13 as i32)) as u32))))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        sipa_suspend(si_pa);
    }
    return;
}

// source line 2559
unsafe extern "C" fn sipa_pm_suspend(mut dev: *mut device) -> i32 {
    (0 as i32);
    return (0 as i32);
}

// source line 2576
unsafe extern "C" fn sipa_pm_resume(mut dev: *mut device) -> i32 {
    (0 as i32);
    return (0 as i32);
}

// source line 2596
unsafe extern "C" fn sipa_property_init(mut sipa_of_node: *mut device_node, mut si_pa: *mut sipa_dev_s) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut chip_type_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut chip_type: u32 = (((200 as i32)) as u32);
    let mut disable_pin: i32 = (0 as i32);
    let mut channel_num: i32 = (0 as i32);
    let mut en_compatible_type: i32 = (0 as i32);
    let mut en_dyn_id: i32 = (0 as i32);
    let mut rst_pin: i32 = (0 as i32);
    let mut boost_pin: i32 = (0 as i32);
    let mut id_pin: i32 = (0 as i32);
    let mut irq_pin: i32 = (0 as i32);
    let mut spksw_gpio: i32 = (0 as i32);
    let mut en_irq_pin: i32 = (0 as i32);
    let mut owi_pin: i32 = (0 as i32);
    ret = of_property_read_string_index(((sipa_of_node) as *const device_node), ((b"si,si_pa_type\0".as_ptr()) as *const u8), (0 as i32), (((&raw mut (chip_type_name))) as *mut *const u8));
    if (((0 as i32)) != (ret)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: get si,si_pa_type return %d !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_property_init\0".as_ptr()) as *const u8), ret) };
        return ((19 as i32)).wrapping_neg();
    }
    chip_type = get_chip_type(chip_type_name);
    if (((((200 as i32)) as u32)) == (chip_type)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: CHIP_TYPE_UNKNOWN == chip_type !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_property_init\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    ret = of_property_read_u32(((sipa_of_node) as *const device_node), ((b"si,si_pa_disable_pin\0".as_ptr()) as *const u8), (((((&raw mut (disable_pin))) as *mut i32)) as *mut u32));
    if (((0 as i32)) != (ret)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: get si,si_pa_disable_pin return %d !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_property_init\0".as_ptr()) as *const u8), ret) };
        return ((19 as i32)).wrapping_neg();
    }
    ret = of_property_read_u32(((sipa_of_node) as *const device_node), ((b"channel_num\0".as_ptr()) as *const u8), (((((&raw mut (channel_num))) as *mut i32)) as *mut u32));
    if (((0 as i32)) != (ret)) {
        channel_num = (0 as i32);
    }
    ret = of_property_read_u32(((sipa_of_node) as *const device_node), ((b"en_compatible_type_func\0".as_ptr()) as *const u8), (((((&raw mut (en_compatible_type))) as *mut i32)) as *mut u32));
    if (((0 as i32)) != (ret)) {
        en_compatible_type = (0 as i32);
    }
    ret = of_property_read_u32(((sipa_of_node) as *const device_node), ((b"en_dynamic_id\0".as_ptr()) as *const u8), (((((&raw mut (en_dyn_id))) as *mut i32)) as *mut u32));
    if (((((0 as i32)) != (ret))) || ((((1 as i32)) != (en_dyn_id)))) {
        en_dyn_id = (0 as i32);
    }
    (*(si_pa)).en_dyn_id = ((en_dyn_id) as u32);
    memset((((((&raw mut (*(si_pa)).err_info)) as *mut sipa_err)) as *mut core::ffi::c_void), (0 as i32), (72u64));
    (*(si_pa)).channel_num = ((channel_num) as u32);
    (*(si_pa)).en_compatible_type = ((en_compatible_type) as u32);
    (*(si_pa)).scene = (0 as u32);
    (*(si_pa)).chip_type = chip_type;
    (*(si_pa)).disable_pin = disable_pin;
    (*(si_pa)).pa_status = (0 as u8);
    (0 as i32);
    if (((0 as i32)) == ((*(si_pa)).disable_pin)) {
        rst_pin = of_get_named_gpio(((sipa_of_node) as *const device_node), ((b"si,si_pa_reset\0".as_ptr()) as *const u8), (0 as i32));
        if ((rst_pin) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[  err][%s] %s: rst_pin < 0 !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_property_init\0".as_ptr()) as *const u8)) };
            return ((19 as i32)).wrapping_neg();
        }
        (0 as i32);
        if ((if (((((((((((((((((((((((((*(si_pa)).chip_type) == ((((6 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((7 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((8 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((12 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((11 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((19 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((16 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((25 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
            if (((*(si_pa)).chip_type) == ((((20 as i32)) as u32))) {
                boost_pin = of_get_named_gpio(((sipa_of_node) as *const device_node), ((b"si,si_pa_boost\0".as_ptr()) as *const u8), (0 as i32));
                if ((boost_pin) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[  err][%s] %s: boost_pin < 0 !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_property_init\0".as_ptr()) as *const u8)) };
                    return ((19 as i32)).wrapping_neg();
                }
                (*(si_pa)).boost_pin = boost_pin;
            }
            ret = of_property_read_u32(((sipa_of_node) as *const device_node), ((b"en_irq_func\0".as_ptr()) as *const u8), (((((&raw mut (en_irq_pin))) as *mut i32)) as *mut u32));
            if (((((0 as i32)) != (ret))) || ((((1 as i32)) != (en_irq_pin)))) {
                (*(si_pa)).irq_pin = ((1 as i32)).wrapping_neg();
                { {
}
_printk(((b"\x014[ warn] %s: No IRQ GPIO provided !\n\0".as_ptr()) as *const u8), ((b"sipa_property_init\0".as_ptr()) as *const u8)) };
            } else {
                irq_pin = of_get_named_gpio(((sipa_of_node) as *const device_node), ((b"si,si_pa_irq\0".as_ptr()) as *const u8), (0 as i32));
                if ((irq_pin) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[  err][%s] %s: irq_pin < 0 !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_property_init\0".as_ptr()) as *const u8)) };
                    return ((19 as i32)).wrapping_neg();
                }
                (*(si_pa)).irq_pin = irq_pin;
            }
        }
        if ((if (((((((((((((((((((((((((*(si_pa)).chip_type) == ((((6 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((7 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((8 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((12 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((11 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((19 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((16 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((25 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
            spksw_gpio = of_get_named_gpio(((sipa_of_node) as *const device_node), ((b"spksw-gpio\0".as_ptr()) as *const u8), (0 as i32));
            if ((spksw_gpio) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[  err][%s] %s: spksw_gpio < 0 !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_property_init\0".as_ptr()) as *const u8)) };
            }
            (*(si_pa)).spksw_gpio = spksw_gpio;
            { {
}
_printk(((b"\x016[  info][%s] %s: spksw_gpio = %d \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_property_init\0".as_ptr()) as *const u8), (*(si_pa)).spksw_gpio) };
        }
        if ((if (((((((*(si_pa)).chip_type) == ((((9 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((10 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((13 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
            owi_pin = of_get_named_gpio(((sipa_of_node) as *const device_node), ((b"si,si_pa_owi\0".as_ptr()) as *const u8), (0 as i32));
            if ((owi_pin) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[  err][%s] %s: owi_pin < 0 !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_property_init\0".as_ptr()) as *const u8)) };
                return ((19 as i32)).wrapping_neg();
            }
            (0 as i32);
        }
        if (((((1 as i32)) as u32)) == ((*(si_pa)).en_dyn_id)) {
            id_pin = of_get_named_gpio(((sipa_of_node) as *const device_node), ((b"si,si_pa_id\0".as_ptr()) as *const u8), (0 as i32));
            if ((id_pin) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[  err][%s] %s: id_pin < 0 !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_property_init\0".as_ptr()) as *const u8)) };
                return ((19 as i32)).wrapping_neg();
            }
            (*(si_pa)).id_pin = id_pin;
            (0 as i32);
        }
    }
    (*(si_pa)).rst_pin = rst_pin;
    (*(si_pa)).owi_pin = owi_pin;
    return (0 as i32);
}

// source line 2760
unsafe extern "C" fn sipa_pinctrl_select(mut pdev: *mut platform_device, mut si_pa: *mut sipa_dev_s) -> i32 {
    let mut si_pa_pinctrl: *mut pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
    let mut pinctrl_state: *mut pinctrl_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        si_pa_pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
        pinctrl_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
        ret = (0 as i32);
        if (((0 as i32)) == ((*(si_pa)).disable_pin)) {
            si_pa_pinctrl = devm_pinctrl_get((((&raw mut (*(pdev)).dev)) as *mut device));
            if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl)) == (si_pa_pinctrl)) {
                { {
}
_printk(((b"\x013[  err][%s] %s: NULL == pinctrl !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_pinctrl_select\0".as_ptr()) as *const u8)) };
                return ((19 as i32)).wrapping_neg();
            }
            pinctrl_state = pinctrl_lookup_state(si_pa_pinctrl, ((b"si_pa_gpio\0".as_ptr()) as *const u8));
            if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state)) == (pinctrl_state)) {
                { {
}
_printk(((b"\x013[  err][%s] %s: NULL == pinctrl_state !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_pinctrl_select\0".as_ptr()) as *const u8)) };
                ret = ((19 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            ret = pinctrl_select_state(si_pa_pinctrl, pinctrl_state);
            if (((0 as i32)) != (ret)) {
                { {
}
_printk(((b"\x013[  err][%s] %s: error pinctrl_select_state return %d \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_pinctrl_select\0".as_ptr()) as *const u8), ret) };
                ret = ((19 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            if ((if (((((((((((((((((((((((((*(si_pa)).chip_type) == ((((6 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((7 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((8 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((12 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((11 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((19 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((16 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((25 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
                if (((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))) && ((((*(si_pa)).boost_pin) > ((0 as i32))))) {
                    pinctrl_state = pinctrl_lookup_state(si_pa_pinctrl, ((b"si_pa_boost\0".as_ptr()) as *const u8));
                    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state)) == (pinctrl_state)) {
                        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa_boost NULL == pinctrl_state !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_pinctrl_select\0".as_ptr()) as *const u8)) };
                        ret = ((19 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    ret = pinctrl_select_state(si_pa_pinctrl, pinctrl_state);
                    if (((0 as i32)) != (ret)) {
                        { {
}
_printk(((b"\x013[  err][%s] %s: error si_pa_boost pinctrl_select_state return %d \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_pinctrl_select\0".as_ptr()) as *const u8), ret) };
                        ret = ((19 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    if gpio_is_valid((*(si_pa)).boost_pin) {
                        gpio_direction_output((((*(si_pa)).boost_pin) as u32), (0 as i32));
                    }
                }
                if (((*(si_pa)).irq_pin) > ((0 as i32))) {
                    pinctrl_state = pinctrl_lookup_state(si_pa_pinctrl, ((b"si_pa_irq\0".as_ptr()) as *const u8));
                    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state)) == (pinctrl_state)) {
                        { {
}
_printk(((b"\x013[  err][%s] %s: NULL == pinctrl_state !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_pinctrl_select\0".as_ptr()) as *const u8)) };
                        ret = ((19 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    ret = pinctrl_select_state(si_pa_pinctrl, pinctrl_state);
                    if (((0 as i32)) != (ret)) {
                        { {
}
_printk(((b"\x013[  err][%s] %s: error pinctrl_select_state return %d \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_pinctrl_select\0".as_ptr()) as *const u8), ret) };
                        ret = ((19 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                }
            }
            if (((((1 as i32)) as u32)) == ((*(si_pa)).en_dyn_id)) {
                pinctrl_state = pinctrl_lookup_state(si_pa_pinctrl, ((b"si_pa_id\0".as_ptr()) as *const u8));
                if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state)) == (pinctrl_state)) {
                    { {
}
_printk(((b"\x013[  err][%s] %s: NULL == pinctrl_state !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_pinctrl_select\0".as_ptr()) as *const u8)) };
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                ret = pinctrl_select_state(si_pa_pinctrl, pinctrl_state);
                if (((0 as i32)) != (ret)) {
                    { {
}
_printk(((b"\x013[  err][%s] %s: error pinctrl_select_state return %d \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_pinctrl_select\0".as_ptr()) as *const u8), ret) };
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                gpio_direction_input((((*(si_pa)).id_pin) as u32));
            }
            if ((if (((((((((((((((((((((((((*(si_pa)).chip_type) == ((((6 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((7 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((8 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((12 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((11 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((19 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((16 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((25 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
                if gpio_is_valid((*(si_pa)).irq_pin) {
                    ret = devm_gpio_request_one((((&raw mut (*(pdev)).dev)) as *mut device), (((*(si_pa)).irq_pin) as u32), (((1 as i32)) as u64), ((b"SIA91XX_INT\0".as_ptr()) as *const u8));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013%s: fail to request irq gpio %d\0".as_ptr()) as *const u8), ((b"sipa_pinctrl_select\0".as_ptr()) as *const u8), ret) };
                        return ret;
                    }
                }
            }
            if ((if (((((((*(si_pa)).chip_type) == ((((9 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((10 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((13 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
                gpio_direction_output((((*(si_pa)).owi_pin) as u32), (0 as i32));
            }
        }
    } // label: err
    if (((0 as i32)) == ((*(si_pa)).disable_pin)) {
        devm_pinctrl_put(si_pa_pinctrl);
    }
    return ret;
    0 as i32
}

// source line 2896
unsafe extern "C" fn sipa_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut si_pa: *mut sipa_dev_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    let mut work_name: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    let mut sipa_fw_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out0: {
        ret = (0 as i32);
        si_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
        sipa_fw_name = ((b"sipa.bin\0".as_ptr()) as *mut u8);
        if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device)) == (pdev)) {
            { {
}
_printk(((b"\x013[  err][%s] %s: pdev is NULL !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_probe\0".as_ptr()) as *const u8)) };
            return ((19 as i32)).wrapping_neg();
        }
        { {
}
_printk(((b"\x016[ info][%s] %s: probe \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_probe\0".as_ptr()) as *const u8)) };
        if (!(check_smartpa_type(((b"sia91xx\0".as_ptr()) as *const u8)))) {
            { {
}
_printk(((b"\x014[ warn][%s] %s: smartpa type %d already probed, abort\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_probe\0".as_ptr()) as *const u8), get_smartpa_type()) };
            return ((19 as i32)).wrapping_neg();
        }
        si_pa = create_sipa_dev((((&raw mut (*(pdev)).dev)) as *mut device));
        if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
            { {
}
_printk(((b"\x013[  err][%s] %s: get_si_pa_dev error !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_probe\0".as_ptr()) as *const u8)) };
            return ((19 as i32)).wrapping_neg();
        }
        if (sipa_property_init(((*(pdev)).dev).of_node, si_pa)) != 0 {
            { {
}
_printk(((b"\x013[  err][%s] %s: sipa_property_init error !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_probe\0".as_ptr()) as *const u8)) };
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out0;
        }
        if (sipa_pinctrl_select(pdev, si_pa)) != 0 {
            { {
}
_printk(((b"\x013[  err][%s] %s: sipa_pinctrl_select error !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_probe\0".as_ptr()) as *const u8)) };
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out0;
        }
        {
            spinlock_check((((&raw mut (*(si_pa)).owi_lock)) as *mut spinlock));
            (*((((&raw mut (*(si_pa)).owi_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        if ((if (!((((((((((((((((((((((((((*(si_pa)).chip_type) == ((((6 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((7 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((8 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((12 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((11 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((19 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((20 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((23 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((24 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((21 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((16 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((25 as i32)) as u32))))))) { (1 as i32) } else { (0 as i32) })) != 0 {
            ret = devm_snd_soc_register_component((((&raw mut (*(pdev)).dev)) as *mut device), (((((&raw mut (soc_component_dev_sipa))) as *mut snd_soc_component_driver)) as *const snd_soc_component_driver), (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_driver), (0 as i32));
            if (((0 as i32)) != (ret)) {
                { {
}
_printk(((b"\x013[  err][%s] %s: snd_soc_register_codec fail \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_probe\0".as_ptr()) as *const u8)) };
                break '__lbl_out0;
            }
        }
        (*(si_pa)).pdev = pdev;
        dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), ((si_pa) as *mut core::ffi::c_void));
        if (((((1 as i32)) as u32)) == ((*(si_pa)).en_dyn_id)) {
            distinguish_chip_type(si_pa);
        }
        snprintf((((&raw mut (work_name))) as *mut u8), (((20 as i32)) as u64), ((b"sipa_%d\0".as_ptr()) as *const u8), (*(si_pa)).channel_num);
        (*(si_pa)).sipa_wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), (((&raw mut (work_name))) as *mut u8));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), (((&raw mut (work_name))) as *mut u8));
}
_res } };
        if (((*(si_pa)).sipa_wq) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct))) {
            { {
}
_printk(((b"\x013[  err][%s] %s: create singlethread fail \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_probe\0".as_ptr()) as *const u8)) };
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out0;
        }
        if ((if (((((((*(si_pa)).chip_type) == ((((9 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((10 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((13 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
            device_create_file((((&raw mut (*(pdev)).dev)) as *mut device), (((((&raw mut (dev_attr_sipa_cmd))) as *mut device_attribute)) as *const device_attribute));
            sipa_param_load_fw((((&raw mut (*(pdev)).dev)) as *mut device), sipa_fw_name);
        }
        { {
}
_printk(((b"\x016[ info][%s] %s: finish, channel:%d\n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_probe\0".as_ptr()) as *const u8), (*(si_pa)).channel_num) };
        return (0 as i32);
    } // label: out0
    put_sipa_dev(si_pa);
    return ret;
    0 as i32
}

// source line 2989
unsafe extern "C" fn sipa_remove(mut pdev: *mut platform_device) {
    let mut ret: i32 = (0 as i32);
    let mut si_pa: *mut sipa_dev_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device)) == (pdev)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: pdev is NULL !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_remove\0".as_ptr()) as *const u8)) };
        return;
    }
    (0 as i32);
    si_pa = ((dev_get_drvdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_remove\0".as_ptr()) as *const u8)) };
        return;
    }
    ret = sipa_suspend(si_pa);
    if (((0 as i32)) != (ret)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa_dev_remove return : %d \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_remove\0".as_ptr()) as *const u8), ret) };
    }
    sipa_param_release();
    cancel_delayed_work_sync((((&raw mut (*(si_pa)).fw_load_work)) as *mut delayed_work));
    if (((*(si_pa)).sipa_wq) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct))) {
        destroy_workqueue((*(si_pa)).sipa_wq);
    }
    (*(si_pa)).pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    put_sipa_dev(si_pa);
}

// source line 3025
unsafe extern "C" fn sipa_shutdown(mut pdev: *mut platform_device) {
    let mut si_pa: *mut sipa_dev_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s);
    (0 as i32);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device)) == (pdev)) {
        return;
    }
    si_pa = ((dev_get_drvdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut sipa_dev_s);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is NULL \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_shutdown\0".as_ptr()) as *const u8)) };
        return;
    }
    if ((if (((((((*(si_pa)).chip_type) == ((((9 as i32)) as u32)))) || ((((*(si_pa)).chip_type) == ((((10 as i32)) as u32)))))) || ((((*(si_pa)).chip_type) == ((((13 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
        sipa_suspend(si_pa);
    }
}

// source line 3082
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn sipa_pa_init() -> i32 {
    let mut ret: i32 = (0 as i32);
    { {
}
_printk(((b"\x016[ info][%s] %s: si_pa driver version : %s \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_pa_init\0".as_ptr()) as *const u8), ((b"3.1.11-250528\0".as_ptr()) as *mut u8)) };
    ret = __platform_driver_register((((&raw mut (si_sipa_dev_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"sia91xx_dlkm\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_sipa_dev error, ret = %d !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_pa_init\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    ret = i2c_register_driver((((&raw mut (__this_module))) as *mut module), (((&raw mut (si_sipa_i2c_driver))) as *mut i2c_driver));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[  err][%s] %s: i2c_add_driver error, ret = %d !!! \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_pa_init\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    return (0 as i32);
}

// source line 3106
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn sipa_pa_exit() {
    { {
}
_printk(((b"\x016[ info][%s] %s: running \n\0".as_ptr()) as *const u8), ((b"sipa_driver\0".as_ptr()) as *mut u8), ((b"sipa_pa_exit\0".as_ptr()) as *const u8)) };
    i2c_del_driver((((&raw mut (si_sipa_i2c_driver))) as *mut i2c_driver));
    platform_driver_unregister((((&raw mut (si_sipa_dev_driver))) as *mut platform_driver));
}

