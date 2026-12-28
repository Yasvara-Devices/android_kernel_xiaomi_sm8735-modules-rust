// ===========================================================================
// LAYER 1: Module Core Logic — qmp_dmic
// Source: qcom/opensource/audio-kernel/asoc/codecs/qmp1000/qmp-dmic.c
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
    pub static mut qmp_master_channel_map: [i32; 15] = unsafe { { let mut __init: [i32; 15] = core::mem::zeroed();
__init[0] = (0 as i32);
__init[1] = (45 as i32);
__init[2] = (46 as i32);
__init[3] = (47 as i32);
__init[4] = (48 as i32);
__init[5] = (49 as i32);
__init[6] = (50 as i32);
__init[7] = (51 as i32);
__init[8] = (52 as i32);
__init[9] = (53 as i32);
__init[10] = (54 as i32);
__init[11] = (55 as i32);
__init[12] = (56 as i32);
__init[13] = (57 as i32);
__init[14] = (58 as i32);
__init } };
    pub static mut device_state_attr: attribute = unsafe { { let mut __init: attribute = core::mem::zeroed();
__init.name = ((b"state\0".as_ptr()) as *const u8);
__init.mode = (((432 as i32)) as u16);
__init } };
    pub static qmp_sdca_dmic_reg_defaults: [reg_default; 19] = unsafe { { let mut __init: [reg_default; 19] = core::mem::zeroed();
__init[0].reg = (((1075316144 as u64)) as u32);
__init[0].def = (((1 as i32)) as u32);
__init[1].reg = (((1075316145 as u64)) as u32);
__init[1].def = (0 as u32);
__init[2].reg = (((1075316146 as u64)) as u32);
__init[2].def = (((1 as i32)) as u32);
__init[3].reg = (((1075316147 as u64)) as u32);
__init[3].def = (0 as u32);
__init[4].reg = (((1075316152 as u64)) as u32);
__init[4].def = (0 as u32);
__init[5].reg = (((1077936288 as u64)) as u32);
__init[5].def = (((1 as i32)) as u32);
__init[6].reg = (((1077936392 as u64)) as u32);
__init[6].def = (((3 as i32)) as u32);
__init[7].reg = (((1078460416 as u64)) as u32);
__init[7].def = (((103 as i32)) as u32);
__init[8].reg = (((1078460424 as u64)) as u32);
__init[8].def = (0 as u32);
__init[9].reg = (((1078460672 as u64)) as u32);
__init[9].def = (((3 as i32)) as u32);
__init[10].reg = (((1077936528 as u64)) as u32);
__init[10].def = (0 as u32);
__init[11].reg = (((1082130592 as u64)) as u32);
__init[11].def = (((1 as i32)) as u32);
__init[12].reg = (((1082130696 as u64)) as u32);
__init[12].def = (((3 as i32)) as u32);
__init[13].reg = (((1082654720 as u64)) as u32);
__init[13].def = (((103 as i32)) as u32);
__init[14].reg = (((1082654728 as u64)) as u32);
__init[14].def = (0 as u32);
__init[15].reg = (((1082655744 as u64)) as u32);
__init[15].def = (0 as u32);
__init[16].reg = (((1082655752 as u64)) as u32);
__init[16].def = (0 as u32);
__init[17].reg = (((1082654976 as u64)) as u32);
__init[17].def = (((3 as i32)) as u32);
__init[18].reg = (((1082130832 as u64)) as u32);
__init[18].def = (0 as u32);
__init } };
    pub static qmp_sdca_dmic_regmap: regmap_config = unsafe { { let mut __init: regmap_config = core::mem::zeroed();
__init.reg_bits = (32 as i32);
__init.val_bits = (8 as i32);
__init.readable_reg = Some(qmp_sdca_dmic_readable_register);
__init.volatile_reg = Some(qmp_sdca_dmic_volatile_register);
__init.writeable_reg = Some(qmp_sdca_dmic_writeable_register);
__init.max_register = (((1083179120 as i32)) as u32);
__init.reg_defaults = (((&raw const (qmp_sdca_dmic_reg_defaults))) as *const reg_default);
__init.num_reg_defaults = (((19 as u64)) as u32);
__init.cache_type = (((1 as i32)) as u32);
__init.use_single_read = ((1 as i32)) != 0;
__init.use_single_write = ((1 as i32)) != 0;
__init } };
    pub static qmp_sdca_dmic_dai_ops: snd_soc_dai_ops = unsafe { { let mut __init: snd_soc_dai_ops = core::mem::zeroed();
__init.startup = Some(qmp_sdca_dmic_startup);
__init.hw_params = Some(qmp_sdca_dmic_hw_params);
__init.prepare = Some(qmp_sdca_dmic_prepare);
__init.shutdown = Some(qmp_sdca_dmic_shutdown);
__init.hw_free = Some(qmp_sdca_dmic_hw_free);
__init } };
    pub static mut qmp_dmic_dai: [snd_soc_dai_driver; 3] = unsafe { { let mut __init: [snd_soc_dai_driver; 3] = core::mem::zeroed();
__init[0].name = ((b"\0".as_ptr()) as *const u8);
__init[0].id = (0 as u32);
__init[0].capture.stream_name = ((b"\0".as_ptr()) as *const u8);
__init[0].capture.rates = (5290 as u32);
__init[0].capture.formats = (1092 as u64);
__init[0].capture.rate_max = (((192000 as i32)) as u32);
__init[0].capture.rate_min = (((8000 as i32)) as u32);
__init[0].capture.channels_min = (((1 as i32)) as u32);
__init[0].capture.channels_max = (((2 as i32)) as u32);
__init[0].ops = (((&raw const (qmp_sdca_dmic_dai_ops))) as *const snd_soc_dai_ops);
__init[1].name = ((b"\0".as_ptr()) as *const u8);
__init[1].id = (((1 as i32)) as u32);
__init[1].capture.stream_name = ((b"\0".as_ptr()) as *const u8);
__init[1].capture.rates = (5290 as u32);
__init[1].capture.formats = (1092 as u64);
__init[1].capture.rate_max = (((192000 as i32)) as u32);
__init[1].capture.rate_min = (((8000 as i32)) as u32);
__init[1].capture.channels_min = (((1 as i32)) as u32);
__init[1].capture.channels_max = (((2 as i32)) as u32);
__init[1].ops = (((&raw const (qmp_sdca_dmic_dai_ops))) as *const snd_soc_dai_ops);
__init[2].name = ((b"\0".as_ptr()) as *const u8);
__init[2].id = (((2 as i32)) as u32);
__init[2].capture.stream_name = ((b"\0".as_ptr()) as *const u8);
__init[2].capture.rates = (5290 as u32);
__init[2].capture.formats = (1092 as u64);
__init[2].capture.rate_max = (((192000 as i32)) as u32);
__init[2].capture.rate_min = (((8000 as i32)) as u32);
__init[2].capture.channels_min = (((1 as i32)) as u32);
__init[2].capture.channels_max = (((2 as i32)) as u32);
__init[2].ops = (((&raw const (qmp_sdca_dmic_dai_ops))) as *const snd_soc_dai_ops);
__init } };
    pub static mut tx_master_port_text: [*const u8; 15] = unsafe { { let mut __init: [*const u8; 15] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"SWRM_PCM_OUT\0".as_ptr()) as *const u8);
__init[2] = ((b"SWRM_TX1_CH1\0".as_ptr()) as *const u8);
__init[3] = ((b"SWRM_TX1_CH2\0".as_ptr()) as *const u8);
__init[4] = ((b"SWRM_TX1_CH3\0".as_ptr()) as *const u8);
__init[5] = ((b"SWRM_TX1_CH4\0".as_ptr()) as *const u8);
__init[6] = ((b"SWRM_TX2_CH1\0".as_ptr()) as *const u8);
__init[7] = ((b"SWRM_TX2_CH2\0".as_ptr()) as *const u8);
__init[8] = ((b"SWRM_TX2_CH3\0".as_ptr()) as *const u8);
__init[9] = ((b"SWRM_TX2_CH4\0".as_ptr()) as *const u8);
__init[10] = ((b"SWRM_TX3_CH1\0".as_ptr()) as *const u8);
__init[11] = ((b"SWRM_TX3_CH2\0".as_ptr()) as *const u8);
__init[12] = ((b"SWRM_TX3_CH3\0".as_ptr()) as *const u8);
__init[13] = ((b"SWRM_TX3_CH4\0".as_ptr()) as *const u8);
__init[14] = ((b"SWRM_PCM_IN\0".as_ptr()) as *const u8);
__init } };
    pub static tx_master_port_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((15 as u64)) as u32);
__init.texts = (((&raw mut (tx_master_port_text))) as *const *const u8);
__init } };
    pub static mut fu1_usage_modes_text: [*const u8; 33] = unsafe { { let mut __init: [*const u8; 33] = core::mem::zeroed();
__init[0] = ((b"UNDEF0\0".as_ptr()) as *const u8);
__init[1] = ((b"NORMAL_DIV_4\0".as_ptr()) as *const u8);
__init[2] = ((b"NORMAL_DIV_3\0".as_ptr()) as *const u8);
__init[3] = ((b"NORMAL_DIV_2\0".as_ptr()) as *const u8);
__init[4] = ((b"UNDEF4\0".as_ptr()) as *const u8);
__init[5] = ((b"UNDEF5\0".as_ptr()) as *const u8);
__init[6] = ((b"UNDEF6\0".as_ptr()) as *const u8);
__init[7] = ((b"UNDEF7\0".as_ptr()) as *const u8);
__init[8] = ((b"RSVD1_DIV_4\0".as_ptr()) as *const u8);
__init[9] = ((b"RSVD1_DIV_3\0".as_ptr()) as *const u8);
__init[10] = ((b"RSVD1_DIV_2\0".as_ptr()) as *const u8);
__init[11] = ((b"UNDEF11\0".as_ptr()) as *const u8);
__init[12] = ((b"UNDEF12\0".as_ptr()) as *const u8);
__init[13] = ((b"UNDEF13\0".as_ptr()) as *const u8);
__init[14] = ((b"UNDEF14\0".as_ptr()) as *const u8);
__init[15] = ((b"UNDEF15\0".as_ptr()) as *const u8);
__init[16] = ((b"RSVD2_DIV_6\0".as_ptr()) as *const u8);
__init[17] = ((b"RSVD2_DIV_8\0".as_ptr()) as *const u8);
__init[18] = ((b"RSVD2_DIV_4\0".as_ptr()) as *const u8);
__init[19] = ((b"RSVD2_DIV_3\0".as_ptr()) as *const u8);
__init[20] = ((b"RSVD2_DIV_2\0".as_ptr()) as *const u8);
__init[21] = ((b"UNDEF21\0".as_ptr()) as *const u8);
__init[22] = ((b"UNDEF22\0".as_ptr()) as *const u8);
__init[23] = ((b"UNDEF23\0".as_ptr()) as *const u8);
__init[24] = ((b"RSVD3_DIV_4\0".as_ptr()) as *const u8);
__init[25] = ((b"RSVD3_DIV_3\0".as_ptr()) as *const u8);
__init[26] = ((b"RSVD3_DIV_2\0".as_ptr()) as *const u8);
__init[27] = ((b"UNDEF27\0".as_ptr()) as *const u8);
__init[28] = ((b"UNDEF28\0".as_ptr()) as *const u8);
__init[29] = ((b"UNDEF29\0".as_ptr()) as *const u8);
__init[30] = ((b"UNDEF30\0".as_ptr()) as *const u8);
__init[31] = ((b"UNDEF31\0".as_ptr()) as *const u8);
__init[32] = ((b"LP_DIV_16\0".as_ptr()) as *const u8);
__init } };
    pub static mut fu2_usage_modes_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"UNDEF0\0".as_ptr()) as *const u8);
__init[1] = ((b"LP_DIV_16\0".as_ptr()) as *const u8);
__init } };
    pub static fu1_usage_modes_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((33 as u64)) as u32);
__init.texts = (((&raw mut (fu1_usage_modes_text))) as *const *const u8);
__init } };
    pub static fu2_usage_modes_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (fu2_usage_modes_text))) as *const *const u8);
__init } };
    pub static qmp_dmic_snd_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 5]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 5]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Normal PortMap\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_enum_double);
(*__p)[0].get = Some(qmp_dmic_tx_master_port_get);
(*__p)[0].put = Some(qmp_dmic_tx_master_port_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_port_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"VA Normal PortMap\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_enum_double);
(*__p)[1].get = Some(qmp_dmic_tx_master_port_get);
(*__p)[1].put = Some(qmp_dmic_tx_master_port_put);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_port_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"LP PortMap\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_enum_double);
(*__p)[2].get = Some(qmp_dmic_tx_master_port_get);
(*__p)[2].put = Some(qmp_dmic_tx_master_port_put);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_port_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"FU1 IT11 Usage Mode\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(snd_soc_info_enum_double);
(*__p)[3].get = Some(qmp_fu1_usage_modes_get);
(*__p)[3].put = Some(qmp_fu1_usage_modes_put);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (fu1_usage_modes_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"FU2 IT11 Usage Mode\0".as_ptr()) as *const u8);
(*__p)[4].info = Some(snd_soc_info_enum_double);
(*__p)[4].get = Some(qmp_fu2_usage_modes_get);
(*__p)[4].put = Some(qmp_fu2_usage_modes_put);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (fu2_usage_modes_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_0: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static qmp_dmic_normal_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Enable\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_0))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_1: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static qmp_dmic_va_normal_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Enable\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_1))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_2: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static qmp_dmic_lp_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Enable\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_2))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static qmp_dmic_dapm_widgets: [snd_soc_dapm_widget; 11] = unsafe { { let mut __init: [snd_soc_dapm_widget; 11] = core::mem::zeroed();
__init[0].id = (0 as u32);
__init[0].name = ((b"QMP_DMIC VA Function1\0".as_ptr()) as *const u8);
__init[0].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[0].num_kcontrols = (0 as i32);
__init[0].reg = ((1 as i32)).wrapping_neg();
__init[1].id = (0 as u32);
__init[1].name = ((b"QMP_DMIC Function1\0".as_ptr()) as *const u8);
__init[1].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[1].num_kcontrols = (0 as i32);
__init[1].reg = ((1 as i32)).wrapping_neg();
__init[2].id = (0 as u32);
__init[2].name = ((b"QMP_DMIC Function2\0".as_ptr()) as *const u8);
__init[2].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[2].num_kcontrols = (0 as i32);
__init[2].reg = ((1 as i32)).wrapping_neg();
__init[3].id = (((5 as i32)) as u32);
__init[3].name = ((b"FU1 PDE11\0".as_ptr()) as *const u8);
__init[3].reg = ((1 as i32)).wrapping_neg();
__init[3].mask = (((1 as i32)) as u32);
__init[3].shift = (0 as u8);
__init[3].on_val = (((1 as i32)) as u32);
__init[3].off_val = (0 as u32);
__init[3].kcontrol_news = (((((&raw const (qmp_dmic_normal_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[3].num_kcontrols = (((1 as u64)) as i32);
__init[3].event = Some(qmp_dmic_pde11_event);
__init[3].event_flags = (((9 as i32)) as u16);
__init[4].id = (((5 as i32)) as u32);
__init[4].name = ((b"FU1 PDE11 VA\0".as_ptr()) as *const u8);
__init[4].reg = ((1 as i32)).wrapping_neg();
__init[4].mask = (((1 as i32)) as u32);
__init[4].shift = (0 as u8);
__init[4].on_val = (((1 as i32)) as u32);
__init[4].off_val = (0 as u32);
__init[4].kcontrol_news = (((((&raw const (qmp_dmic_va_normal_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[4].num_kcontrols = (((1 as u64)) as i32);
__init[4].event = Some(qmp_dmic_pde11_event);
__init[4].event_flags = (((9 as i32)) as u16);
__init[5].id = (((5 as i32)) as u32);
__init[5].name = ((b"FU2 PDE11\0".as_ptr()) as *const u8);
__init[5].reg = ((1 as i32)).wrapping_neg();
__init[5].mask = (((1 as i32)) as u32);
__init[5].shift = (((1 as i32)) as u8);
__init[5].on_val = (((1 as i32)) as u32);
__init[5].off_val = (0 as u32);
__init[5].kcontrol_news = (((((&raw const (qmp_dmic_lp_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[5].num_kcontrols = (((1 as u64)) as i32);
__init[5].event = Some(qmp_dmic_pde11_event);
__init[5].event_flags = (((9 as i32)) as u16);
__init[6].id = (((1 as i32)) as u32);
__init[6].name = ((b"NORMAL_OUTPUT\0".as_ptr()) as *const u8);
__init[6].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[6].num_kcontrols = (0 as i32);
__init[6].reg = ((1 as i32)).wrapping_neg();
__init[7].id = (((1 as i32)) as u32);
__init[7].name = ((b"VA_NORMAL_OUTPUT\0".as_ptr()) as *const u8);
__init[7].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[7].num_kcontrols = (0 as i32);
__init[7].reg = ((1 as i32)).wrapping_neg();
__init[8].id = (((1 as i32)) as u32);
__init[8].name = ((b"LP_OUTPUT\0".as_ptr()) as *const u8);
__init[8].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[8].num_kcontrols = (0 as i32);
__init[8].reg = ((1 as i32)).wrapping_neg();
__init[9].id = (((12 as i32)) as u32);
__init[9].name = ((b"QMP Digital Mic\0".as_ptr()) as *const u8);
__init[9].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[9].num_kcontrols = (0 as i32);
__init[9].reg = ((1 as i32)).wrapping_neg();
__init[9].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[9].event_flags = (((9 as i32)) as u16);
__init[10].id = (((12 as i32)) as u32);
__init[10].name = ((b"QMP VA Digital Mic\0".as_ptr()) as *const u8);
__init[10].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[10].num_kcontrols = (0 as i32);
__init[10].reg = ((1 as i32)).wrapping_neg();
__init[10].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[10].event_flags = (((9 as i32)) as u16);
__init } };
    pub static qmp_dmic_audio_map: [snd_soc_dapm_route; 9] = unsafe { { let mut __init: [snd_soc_dapm_route; 9] = core::mem::zeroed();
__init[0].sink = ((b"QMP_DMIC VA Function1\0".as_ptr()) as *const u8);
__init[0].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[0].source = ((b"QMP VA Digital Mic\0".as_ptr()) as *const u8);
__init[1].sink = ((b"QMP_DMIC Function1\0".as_ptr()) as *const u8);
__init[1].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[1].source = ((b"QMP Digital Mic\0".as_ptr()) as *const u8);
__init[2].sink = ((b"QMP_DMIC Function2\0".as_ptr()) as *const u8);
__init[2].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[2].source = ((b"QMP Digital Mic\0".as_ptr()) as *const u8);
__init[3].sink = ((b"FU1 PDE11\0".as_ptr()) as *const u8);
__init[3].control = ((b"Enable\0".as_ptr()) as *const u8);
__init[3].source = ((b"QMP_DMIC Function1\0".as_ptr()) as *const u8);
__init[4].sink = ((b"FU1 PDE11 VA\0".as_ptr()) as *const u8);
__init[4].control = ((b"Enable\0".as_ptr()) as *const u8);
__init[4].source = ((b"QMP_DMIC VA Function1\0".as_ptr()) as *const u8);
__init[5].sink = ((b"NORMAL_OUTPUT\0".as_ptr()) as *const u8);
__init[5].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[5].source = ((b"FU1 PDE11\0".as_ptr()) as *const u8);
__init[6].sink = ((b"VA_NORMAL_OUTPUT\0".as_ptr()) as *const u8);
__init[6].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[6].source = ((b"FU1 PDE11 VA\0".as_ptr()) as *const u8);
__init[7].sink = ((b"FU2 PDE11\0".as_ptr()) as *const u8);
__init[7].control = ((b"Enable\0".as_ptr()) as *const u8);
__init[7].source = ((b"QMP_DMIC Function2\0".as_ptr()) as *const u8);
__init[8].sink = ((b"LP_OUTPUT\0".as_ptr()) as *const u8);
__init[8].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[8].source = ((b"FU2 PDE11\0".as_ptr()) as *const u8);
__init } };
    pub static soc_codec_dev_qmp_dmic: snd_soc_component_driver = unsafe { { let mut __init: snd_soc_component_driver = core::mem::zeroed();
__init.name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init.probe = Some(qmp_dmic_component_probe);
__init.remove = Some(qmp_dmic_component_remove);
__init.controls = (((((&raw const (qmp_dmic_snd_controls))) as *const [snd_kcontrol_new; 5])) as *const snd_kcontrol_new);
__init.num_controls = (((5 as u64)) as u32);
__init.dapm_widgets = (((&raw const (qmp_dmic_dapm_widgets))) as *const snd_soc_dapm_widget);
__init.num_dapm_widgets = (((11 as u64)) as u32);
__init.dapm_routes = (((&raw const (qmp_dmic_audio_map))) as *const snd_soc_dapm_route);
__init.num_dapm_routes = (((9 as u64)) as u32);
__init } };
    pub static qmp_sysfs_ops: sysfs_ops = unsafe { { let mut __init: sysfs_ops = core::mem::zeroed();
__init.show = Some(qmp_sysfs_show);
__init.store = Some(qmp_sysfs_store);
__init } };
    pub static mut qmp_ktype: kobj_type = unsafe { { let mut __init: kobj_type = core::mem::zeroed();
__init.sysfs_ops = (((&raw const (qmp_sysfs_ops))) as *const sysfs_ops);
__init } };
    pub static qmp_sdca_dmic_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(qmp_sdca_dmic_suspend);
__init.resume = Some(qmp_sdca_dmic_resume);
__init.freeze = Some(qmp_sdca_dmic_suspend);
__init.thaw = Some(qmp_sdca_dmic_resume);
__init.poweroff = Some(qmp_sdca_dmic_suspend);
__init.restore = Some(qmp_sdca_dmic_resume);
__init } };
    pub static qmp_sdca_dmic_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 113u8;
__init[0].compatible[6] = 109u8;
__init[0].compatible[7] = 112u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 115u8;
__init[0].compatible[10] = 100u8;
__init[0].compatible[11] = 99u8;
__init[0].compatible[12] = 97u8;
__init[0].compatible[13] = 45u8;
__init[0].compatible[14] = 100u8;
__init[0].compatible[15] = 109u8;
__init[0].compatible[16] = 105u8;
__init[0].compatible[17] = 99u8;
__init } };
    pub static qmp_sdca_dmic_id: [swr_device_id; 2] = unsafe { { let mut __init: [swr_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 113u8;
__init[0].name[1] = 109u8;
__init[0].name[2] = 112u8;
__init[0].name[3] = 45u8;
__init[0].name[4] = 115u8;
__init[0].name[5] = 100u8;
__init[0].name[6] = 99u8;
__init[0].name[7] = 97u8;
__init[0].name[8] = 45u8;
__init[0].name[9] = 100u8;
__init[0].name[10] = 109u8;
__init[0].name[11] = 105u8;
__init[0].name[12] = 99u8;
__init[0].driver_data = (0 as u64);
__init } };
    pub static mut qmp_sdca_dmic_driver: swr_driver = unsafe { { let mut __init: swr_driver = core::mem::zeroed();
__init.driver.name = ((b"qmp-sdca-dmic\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.pm = (((&raw const (qmp_sdca_dmic_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (qmp_sdca_dmic_dt_match))) as *const of_device_id);
__init.probe = Some(qmp_sdca_dmic_probe);
__init.remove = Some(qmp_sdca_dmic_remove);
__init.id_table = (((&raw const (qmp_sdca_dmic_id))) as *const swr_device_id);
__init } };
}
use __globals::qmp_master_channel_map;
use __globals::device_state_attr;
use __globals::qmp_sdca_dmic_reg_defaults;
use __globals::qmp_sdca_dmic_regmap;
use __globals::qmp_sdca_dmic_dai_ops;
use __globals::qmp_dmic_dai;
use __globals::tx_master_port_text;
use __globals::tx_master_port_enum;
use __globals::fu1_usage_modes_text;
use __globals::fu2_usage_modes_text;
use __globals::fu1_usage_modes_enum;
use __globals::fu2_usage_modes_enum;
use __globals::qmp_dmic_snd_controls;
use __globals::__kforge_cl_0;
use __globals::qmp_dmic_normal_switch;
use __globals::__kforge_cl_1;
use __globals::qmp_dmic_va_normal_switch;
use __globals::__kforge_cl_2;
use __globals::qmp_dmic_lp_switch;
use __globals::qmp_dmic_dapm_widgets;
use __globals::qmp_dmic_audio_map;
use __globals::soc_codec_dev_qmp_dmic;
use __globals::qmp_sysfs_ops;
use __globals::qmp_ktype;
use __globals::qmp_sdca_dmic_pm_ops;
use __globals::qmp_sdca_dmic_dt_match;
use __globals::qmp_sdca_dmic_id;
use __globals::qmp_sdca_dmic_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, qmp_sdca_dmic_swr_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, qmp_sdca_dmic_swr_exit");

// source line 115
unsafe extern "C" fn qmp_sdca_dmic_readable_register(mut dev: *mut device, mut reg: u32) -> bool {
    match ((reg) as i128) {
        1075316144 | 1075316145 | 1075316146 | 1075316147 | 1075316152 | 1077936288 | 1077936392 | 1078460416 | 1078460424 | 1078460672 | 1077936528 | 1082130592 | 1082130696 | 1082654720 | 1082654728 | 1082655744 | 1082655752 | 1082654976 | 1082130832 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 162
unsafe extern "C" fn qmp_sdca_dmic_writeable_register(mut dev: *mut device, mut reg: u32) -> bool {
    match ((reg) as i128) {
        1075316144 | 1075316145 | 1075316146 | 1075316147 | 1075316152 | 1077936288 | 1077936392 | 1078460416 | 1078460424 | 1082130592 | 1082130696 | 1082654720 | 1082654728 | 1082655744 | 1082655752 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 201
unsafe extern "C" fn qmp_sdca_dmic_volatile_register(mut dev: *mut device, mut reg: u32) -> bool {
    match ((reg) as i128) {
        1078460672 | 1082654976 | 1077936528 | 1082130832 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 232
unsafe extern "C" fn qmp_update_offset1(mut qmp_priv: *mut core::ffi::c_void, mut s_dp: u8, mut s_offset1: u8) {
    let mut qmp: *mut qmp_sdca_dmic_priv = ((qmp_priv) as *mut qmp_sdca_dmic_priv);
    if ((((s_dp) as i32)) >= ((2 as i32))) {
        return;
    }
    {
        let mut i: i32 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            ((*((((((((&raw mut (*(qmp)).tx_port_params)) as *mut [swr_port_params; 2])).wrapping_offset((i) as isize))) as *mut swr_port_params)).wrapping_offset((s_dp) as isize))).offset1 = ((s_offset1) as u32);
        }
    }
    swr_init_port_params((*(qmp)).swr_slave, (((2 as i32)) as u32), (((&raw mut (*(qmp)).swr_tx_port_params)) as *mut swr_dev_frame_config));
}

// source line 247
unsafe extern "C" fn qmp_enable_regulator(mut qmp: *mut qmp_sdca_dmic_priv) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((*(qmp)).slave_vdd) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = regulator_enable((*(qmp)).slave_vdd);
    if (rc) != 0 {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"qmp_enable_regulator\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(qmp)).dev) as *const device), ((b"qmp regulator enable failed %d\0".as_ptr()) as *const u8), rc);
 };
            }
        }
        return rc;
    }
    {  };
    return (0 as i32);
}

// source line 263
unsafe extern "C" fn qmp_disable_regulator(mut qmp: *mut qmp_sdca_dmic_priv) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((*(qmp)).slave_vdd) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = regulator_disable((*(qmp)).slave_vdd);
    if (rc) != 0 {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"qmp_disable_regulator\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(qmp)).dev) as *const device), ((b"qmp regulator disable failed %d\0".as_ptr()) as *const u8), rc);
 };
            }
        }
        return rc;
    }
    {  };
    return (0 as i32);
}

// source line 279
unsafe extern "C" fn qmp_get_channel_rate(mut qmp: *mut qmp_sdca_dmic_priv, mut slv_port_id: u8) -> u64 {
    if ((((slv_port_id) as i32)) == ((1 as i32))) {
        return (*(qmp)).fu2_channel_rate;
    }
    if ((((slv_port_id) as i32)) == ((0 as i32))) {
        return (*(qmp)).fu1_channel_rate;
    }
    return { let __a: u64 = (*(qmp)).clk_freq; let __b: u64 = (((4 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
}

// source line 291
unsafe extern "C" fn master_port_type_to_str(mut port_type: i32) -> *const u8 {
    match ((port_type) as i128) {
        46 => '__kf_sw_1: {
            return ((b"SWRM_TX1_CH1\0".as_ptr()) as *const u8);
        },
        47 => '__kf_sw_1: {
            return ((b"SWRM_TX1_CH2\0".as_ptr()) as *const u8);
        },
        48 => '__kf_sw_1: {
            return ((b"SWRM_TX1_CH3\0".as_ptr()) as *const u8);
        },
        49 => '__kf_sw_1: {
            return ((b"SWRM_TX1_CH4\0".as_ptr()) as *const u8);
        },
        50 => '__kf_sw_1: {
            return ((b"SWRM_TX2_CH1\0".as_ptr()) as *const u8);
        },
        51 => '__kf_sw_1: {
            return ((b"SWRM_TX2_CH2\0".as_ptr()) as *const u8);
        },
        52 => '__kf_sw_1: {
            return ((b"SWRM_TX2_CH3\0".as_ptr()) as *const u8);
        },
        53 => '__kf_sw_1: {
            return ((b"SWRM_TX2_CH4\0".as_ptr()) as *const u8);
        },
        54 => '__kf_sw_1: {
            return ((b"SWRM_TX3_CH1\0".as_ptr()) as *const u8);
        },
        55 => '__kf_sw_1: {
            return ((b"SWRM_TX3_CH2\0".as_ptr()) as *const u8);
        },
        56 => '__kf_sw_1: {
            return ((b"SWRM_TX3_CH3\0".as_ptr()) as *const u8);
        },
        57 => '__kf_sw_1: {
            return ((b"SWRM_TX3_CH4\0".as_ptr()) as *const u8);
        },
        0 => '__kf_sw_1: {
            return ((b"ZERO\0".as_ptr()) as *const u8);
        },
        45 => '__kf_sw_1: {
            return ((b"TX_PCM_OUT\0".as_ptr()) as *const u8);
        },
        58 => '__kf_sw_1: {
            return ((b"TX_PCM_IN\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNDEFINED\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 329
unsafe extern "C" fn dai_id_to_port_id(mut dai_id: i32) -> i32 {
    if ((dai_id) == ((1 as i32))) {
        return (1 as i32);
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 337
unsafe extern "C" fn qmp_init(mut qmp: *mut qmp_sdca_dmic_priv) -> i32 {
    let mut reg_values: [u32; 64] = core::mem::zeroed::<[u32; 64]>();
    let mut num_regs: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if ((*(qmp)).initialized) != 0 {
        return (0 as i32);
    }
    rc = of_property_read_variable_u32_array((((*((*(qmp)).dev)).of_node) as *const device_node), ((b"reg-values\0".as_ptr()) as *const u8), (((&raw mut (reg_values))) as *mut u32), (0 as u64), (64 as u64));
    if ((rc) == (((75 as i32)).wrapping_neg())) {
        { {
}
_dev_err((((*(qmp)).dev) as *const device), ((b"num of DT entries exceed expected\n\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((rc) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    num_regs = rc;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((2 as i32)); i = __nv; __nv }; }
            if !(((i) < (num_regs))) { break '__kf_loop_1; }
            regmap_write((*(qmp)).regmap, (*((((&raw mut (reg_values))) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (reg_values))) as *mut u32)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize)));
        }
    }
    (*(qmp)).initialized = (((1 as i32)) as u8);
    return (0 as i32);
}

// source line 364
unsafe extern "C" fn qmp_sdca_dmic_startup(mut substream: *mut snd_pcm_substream, mut dai: *mut snd_soc_dai) -> i32 {
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut qmp: *mut qmp_sdca_dmic_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmp_sdca_dmic_priv);
    let mut ret: i32 = 0 as i32;
    let mut dev_num: u8 = 0 as u8;
    '__lbl_err: {
        component = (*(dai)).component;
        qmp = ((snd_soc_component_get_drvdata(component)) as *mut qmp_sdca_dmic_priv);
        ret = (0 as i32);
        if (!(!((*(qmp)).swr_slave).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*((((&raw mut (*(qmp)).tx_master_port_map)) as *mut u8)).wrapping_offset(((*(dai)).id) as isize))) as i32)) == ((0 as i32))) {
            {  };
            return (0 as i32);
        }
        {  };
        if (qmp_enable_regulator(qmp)) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        usleep_range((((5000 as i32)) as u64), (((5500 as i32)) as u64));
        ret = swr_get_logical_dev_num((*(qmp)).swr_slave, (*((*(qmp)).swr_slave)).addr, (((&raw mut (dev_num))) as *mut u8));
        if (ret) != 0 {
            { {
}
_dev_err((((*(qmp)).dev) as *const device), ((b"error while getting logical device number\n\0".as_ptr()) as *const u8));
 };
            break '__lbl_err;
        }
        (*((*(qmp)).swr_slave)).dev_num = dev_num;
        (*((*(qmp)).swr_slave)).g_scp1_val = (0 as u8);
        (*((*(qmp)).swr_slave)).g_scp2_val = (0 as u8);
        ret = qmp_init(qmp);
        if (ret) != 0 {
            { {
}
_dev_err((((*(qmp)).dev) as *const device), ((b"failed to set qmp initialization blob\n\0".as_ptr()) as *const u8));
 };
        }
        swr_init_port_params((*(qmp)).swr_slave, (((2 as i32)) as u32), (((&raw mut (*(qmp)).swr_tx_port_params)) as *mut swr_dev_frame_config));
        { let __lp = ((&raw mut (*(qmp)).dai_status_mask)) as *mut i32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << (((*(dai)).id) as u32))) as i32))); *__lp = __nv; __nv };
        (*((((&raw mut (*(qmp)).master_port_map_cached)) as *mut u8)).wrapping_offset(((*(dai)).id) as isize)) = (*((((&raw mut (*(qmp)).tx_master_port_map)) as *mut u8)).wrapping_offset(((*(dai)).id) as isize));
        update_ch_per_substream((*(qmp)).dai_status_mask, ((substream) as *mut core::ffi::c_void));
    } // label: err
    return (0 as i32);
    0 as i32
}

// source line 418
unsafe extern "C" fn qmp_sdca_dmic_hw_params(mut substream: *mut snd_pcm_substream, mut params: *mut snd_pcm_hw_params, mut dai: *mut snd_soc_dai) -> i32 {
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut qmp: *mut qmp_sdca_dmic_priv = ((snd_soc_component_get_drvdata(component)) as *mut qmp_sdca_dmic_priv);
    let mut port_type: u8 = (0 as u8);
    let mut ch_rate: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    if (!(!((*(qmp)).swr_slave).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((((*(qmp)).dai_status_mask) as u64)) & ((((1 as u64)) << (((*(dai)).id) as u32))))) != 0)) {
        {  };
        return (0 as i32);
    }
    {  };
    port_type = (*((((&raw mut (*(qmp)).master_port_map_cached)) as *mut u8)).wrapping_offset(((*(dai)).id) as isize));
    ch_rate = ((qmp_get_channel_rate(qmp, ((dai_id_to_port_id((*(dai)).id)) as u8))) as u32);
    rc = stream_agg_add_channel(((substream) as *mut core::ffi::c_void), params_channels(((params) as *const snd_pcm_hw_params)), ch_rate, port_type, ((dai_id_to_port_id((*(dai)).id)) as u8), (*((*(qmp)).swr_slave)).dev_num, ((qmp) as *mut core::ffi::c_void), (*(qmp)).swr_slave, Some(qmp_update_offset1));
    if (rc) != 0 {
        { {
}
_dev_err((((*(qmp)).dev) as *const device), ((b"dai_name:%s, add channel %s failed\n\0".as_ptr()) as *const u8), (*(dai)).name, master_port_type_to_str(((port_type) as i32)));
 };
    } else {
        {  };
    }
    return rc;
}

// source line 454
unsafe extern "C" fn qmp_sdca_dmic_prepare(mut substream: *mut snd_pcm_substream, mut dai: *mut snd_soc_dai) -> i32 {
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut qmp: *mut qmp_sdca_dmic_priv = ((snd_soc_component_get_drvdata(component)) as *mut qmp_sdca_dmic_priv);
    let mut ret: i32 = (0 as i32);
    let mut slv_port_id: u8 = ((dai_id_to_port_id((*(dai)).id)) as u8);
    let mut port_type: u8 = (0 as u8);
    if (!(!((*(qmp)).swr_slave).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((((*(qmp)).dai_status_mask) as u64)) & ((((1 as u64)) << (((*(dai)).id) as u32))))) != 0)) {
        {  };
        return (0 as i32);
    }
    {  };
    port_type = (*((((&raw mut (*(qmp)).master_port_map_cached)) as *mut u8)).wrapping_offset(((*(dai)).id) as isize));
    {  };
    ret = stream_agg_prepare_channel(((substream) as *mut core::ffi::c_void), port_type, ((dai_id_to_port_id((*(dai)).id)) as u8), (*((*(qmp)).swr_slave)).dev_num);
    return ret;
}

// source line 485
unsafe extern "C" fn qmp_sdca_dmic_shutdown(mut substream: *mut snd_pcm_substream, mut dai: *mut snd_soc_dai) {
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut qmp: *mut qmp_sdca_dmic_priv = ((snd_soc_component_get_drvdata(component)) as *mut qmp_sdca_dmic_priv);
    if (!(!((*(qmp)).swr_slave).is_null())) {
        return;
    }
    if (!(((((((*(qmp)).dai_status_mask) as u64)) & ((((1 as u64)) << (((*(dai)).id) as u32))))) != 0)) {
        {  };
        return;
    }
    {  };
    qmp_disable_regulator(qmp);
    { let __lp = ((&raw mut (*(qmp)).dai_status_mask)) as *mut i32; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << (((*(dai)).id) as u32))))) as i32))); *__lp = __nv; __nv };
    if (!(((*(qmp)).dai_status_mask) != 0)) {
        (*((*(qmp)).swr_slave)).dev_num = (0 as u8);
        (*((*(qmp)).swr_slave)).clk_scale_initialized = ((0 as i32)) != 0;
        {  };
        (*((((&raw mut (*(qmp)).master_port_map_cached)) as *mut u8)).wrapping_offset(((*(dai)).id) as isize)) = (0 as u8);
        (*(qmp)).initialized = (0 as u8);
    }
}

// source line 515
unsafe extern "C" fn qmp_sdca_dmic_hw_free(mut substream: *mut snd_pcm_substream, mut dai: *mut snd_soc_dai) -> i32 {
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut qmp: *mut qmp_sdca_dmic_priv = ((snd_soc_component_get_drvdata(component)) as *mut qmp_sdca_dmic_priv);
    let mut port_type: u8 = (0 as u8);
    let mut ret: i32 = 0 as i32;
    if (!(!((*(qmp)).swr_slave).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((((*(qmp)).dai_status_mask) as u64)) & ((((1 as u64)) << (((*(dai)).id) as u32))))) != 0)) {
        {  };
        return (0 as i32);
    }
    {  };
    port_type = (*((((&raw mut (*(qmp)).master_port_map_cached)) as *mut u8)).wrapping_offset(((*(dai)).id) as isize));
    ret = stream_agg_remove_channel(((substream) as *mut core::ffi::c_void), port_type, ((dai_id_to_port_id((*(dai)).id)) as u8), (*((*(qmp)).swr_slave)).dev_num);
    return (0 as i32);
}

// source line 605
unsafe extern "C" fn get_dai_driver(mut dev: *mut device, mut dev_index: i32) -> *mut snd_soc_dai_driver {
    let mut dai_drv: *mut snd_soc_dai_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_driver);
    dai_drv = ((devm_kzalloc(dev, (624 as u64), (3264 as u32))) as *mut snd_soc_dai_driver);
    if (!(!(dai_drv).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_driver);
    }
    memcpy(((dai_drv) as *mut core::ffi::c_void), (((((&raw mut (qmp_dmic_dai))) as *mut snd_soc_dai_driver)) as *const core::ffi::c_void), (624 as u64));
    ((*(dai_drv).wrapping_offset(((0 as i32)) as isize))).name = ((devm_kasprintf(dev, (3264 as u32), ((b"qmp_dmic_normal_tx%d\0".as_ptr()) as *const u8), dev_index)) as *const u8);
    ((*(dai_drv).wrapping_offset(((1 as i32)) as isize))).name = ((devm_kasprintf(dev, (3264 as u32), ((b"qmp_dmic_lp_tx%d\0".as_ptr()) as *const u8), dev_index)) as *const u8);
    ((*(dai_drv).wrapping_offset(((2 as i32)) as isize))).name = ((devm_kasprintf(dev, (3264 as u32), ((b"qmp_dmic_va_normal_tx%d\0".as_ptr()) as *const u8), dev_index)) as *const u8);
    if (((((!(!(((*(dai_drv).wrapping_offset(((0 as i32)) as isize))).name).is_null()))) || ((!(!(((*(dai_drv).wrapping_offset(((1 as i32)) as isize))).name).is_null()))))) || ((!(!(((*(dai_drv).wrapping_offset(((2 as i32)) as isize))).name).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_driver);
    }
    (((*(dai_drv).wrapping_offset(((0 as i32)) as isize))).capture).stream_name = ((devm_kasprintf(dev, (3264 as u32), ((b"QMP_DMIC AIF%d Normal Capture\0".as_ptr()) as *const u8), dev_index)) as *const u8);
    (((*(dai_drv).wrapping_offset(((1 as i32)) as isize))).capture).stream_name = ((devm_kasprintf(dev, (3264 as u32), ((b"QMP_DMIC AIF%d LP Capture\0".as_ptr()) as *const u8), dev_index)) as *const u8);
    (((*(dai_drv).wrapping_offset(((2 as i32)) as isize))).capture).stream_name = ((devm_kasprintf(dev, (3264 as u32), ((b"QMP_DMIC AIF%d VA Normal Capture\0".as_ptr()) as *const u8), dev_index)) as *const u8);
    if (((((!(!((((*(dai_drv).wrapping_offset(((0 as i32)) as isize))).capture).stream_name).is_null()))) || ((!(!((((*(dai_drv).wrapping_offset(((1 as i32)) as isize))).capture).stream_name).is_null()))))) || ((!(!((((*(dai_drv).wrapping_offset(((2 as i32)) as isize))).capture).stream_name).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_driver);
    }
    return dai_drv;
}

// source line 639
unsafe extern "C" fn qmp_fu2_usage_modes_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut qmp: *mut qmp_sdca_dmic_priv = ((snd_soc_component_get_drvdata(component)) as *mut qmp_sdca_dmic_priv);
    (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((*(qmp)).fu2_usage_mode) as u32);
    return (0 as i32);
}

// source line 650
unsafe extern "C" fn qmp_fu2_usage_modes_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut qmp: *mut qmp_sdca_dmic_priv = ((snd_soc_component_get_drvdata(component)) as *mut qmp_sdca_dmic_priv);
    (*(qmp)).fu2_usage_mode = (((*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    match (((*(qmp)).fu2_usage_mode) as i128) {
        1 => '__kf_sw_1: {
            (*(qmp)).fu2_channel_rate = { let __a: u64 = (*(qmp)).clk_freq; let __b: u64 = (((16 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(qmp)).fu2_channel_rate = { let __a: u64 = (*(qmp)).clk_freq; let __b: u64 = (((16 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            break '__kf_sw_1;
        },
    }
    {  };
    return (0 as i32);
}

// source line 672
unsafe extern "C" fn qmp_fu1_usage_modes_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut qmp: *mut qmp_sdca_dmic_priv = ((snd_soc_component_get_drvdata(component)) as *mut qmp_sdca_dmic_priv);
    (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((*(qmp)).fu1_usage_mode) as u32);
    return (0 as i32);
}

// source line 683
unsafe extern "C" fn qmp_fu1_usage_modes_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut qmp: *mut qmp_sdca_dmic_priv = ((snd_soc_component_get_drvdata(component)) as *mut qmp_sdca_dmic_priv);
    (*(qmp)).fu1_usage_mode = (((*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    match (((*(qmp)).fu1_usage_mode) as i128) {
        1 | 8 | 18 | 24 => '__kf_sw_1: {
            (*(qmp)).fu1_channel_rate = { let __a: u64 = (*(qmp)).clk_freq; let __b: u64 = (((4 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            break '__kf_sw_1;
        },
        2 | 9 | 19 | 25 => '__kf_sw_1: {
            (*(qmp)).fu1_channel_rate = { let __a: u64 = (*(qmp)).clk_freq; let __b: u64 = (((3 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            break '__kf_sw_1;
        },
        3 | 10 | 20 | 26 => '__kf_sw_1: {
            (*(qmp)).fu1_channel_rate = { let __a: u64 = (*(qmp)).clk_freq; let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            if (((*(qmp)).clk_freq) == ((((12288000 as i32)) as u64))) {
                { {
}
_dev_info((((*(component)).dev) as *const device), ((b"div6 unsupported for MCLK 12.288MHz, setting to div4\n\0".as_ptr()) as *const u8));
 };
                (*(qmp)).fu1_channel_rate = { let __a: u64 = (*(qmp)).clk_freq; let __b: u64 = (((4 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            } else {
                (*(qmp)).fu1_channel_rate = { let __a: u64 = (*(qmp)).clk_freq; let __b: u64 = (((6 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            }
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            if (((*(qmp)).clk_freq) == ((((9600000 as i32)) as u64))) {
                { {
}
_dev_info((((*(component)).dev) as *const device), ((b"div8 unsupported for MCLK 9.288MHz, setting to div4\n\0".as_ptr()) as *const u8));
 };
                (*(qmp)).fu1_channel_rate = { let __a: u64 = (*(qmp)).clk_freq; let __b: u64 = (((4 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            } else {
                (*(qmp)).fu1_channel_rate = { let __a: u64 = (*(qmp)).clk_freq; let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            }
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            (*(qmp)).fu1_channel_rate = { let __a: u64 = (*(qmp)).clk_freq; let __b: u64 = (((16 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(qmp)).fu1_channel_rate = { let __a: u64 = (*(qmp)).clk_freq; let __b: u64 = (((4 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            break '__kf_sw_1;
        },
    }
    {  };
    return (0 as i32);
}

// source line 739
#[inline(always)]
unsafe extern "C" fn qmp_dmic_get_master_port_val(mut mport_idx: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u64)) < ((15 as u64)))) { break '__kf_loop_1; }
            if ((mport_idx) == ((*((((&raw mut (qmp_master_channel_map))) as *mut i32)).wrapping_offset((i) as isize)))) {
                return i;
            }
        }
    }
    return (0 as i32);
}

// source line 750
unsafe extern "C" fn qmp_dmic_tx_master_port_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut qmp: *mut qmp_sdca_dmic_priv = ((snd_soc_component_get_drvdata(component)) as *mut qmp_sdca_dmic_priv);
    let mut dai_id_port_map: u8 = (0 as u8);
    if !(strnstr((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), ((b"VA\0".as_ptr()) as *const u8), strlen((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8)))).is_null() {
        dai_id_port_map = (((2 as i32)) as u8);
    } else {
        if !(strnstr((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), ((b"Normal\0".as_ptr()) as *const u8), strlen((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8)))).is_null() {
            dai_id_port_map = (0 as u8);
        } else {
            if !(strnstr((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), ((b"LP\0".as_ptr()) as *const u8), strlen((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8)))).is_null() {
                dai_id_port_map = (((1 as i32)) as u8);
            }
        }
    }
    (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((qmp_dmic_get_master_port_val((((*((((&raw mut (*(qmp)).tx_master_port_map)) as *mut u8)).wrapping_offset((dai_id_port_map) as isize))) as i32))) as u32);
    {  };
    return (0 as i32);
}

// source line 773
unsafe extern "C" fn qmp_dmic_tx_master_port_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut qmp: *mut qmp_sdca_dmic_priv = ((snd_soc_component_get_drvdata(component)) as *mut qmp_sdca_dmic_priv);
    let mut dai_id_port_map: u8 = (0 as u8);
    let mut mport_idx: u32 = (0 as u32);
    if !(strnstr((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), ((b"VA\0".as_ptr()) as *const u8), strlen((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8)))).is_null() {
        dai_id_port_map = (((2 as i32)) as u8);
    } else {
        if !(strnstr((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), ((b"Normal\0".as_ptr()) as *const u8), strlen((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8)))).is_null() {
            dai_id_port_map = (0 as u8);
        } else {
            if !(strnstr((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), ((b"LP\0".as_ptr()) as *const u8), strlen((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8)))).is_null() {
                dai_id_port_map = (((1 as i32)) as u8);
            }
        }
    }
    mport_idx = (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    if ((((mport_idx) < ((0 as u32)))) || (((((mport_idx) as u64)) >= ((15 as u64))))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(qmp)).tx_master_port_map)) as *mut u8)).wrapping_offset((dai_id_port_map) as isize)) = (((*((((&raw mut (qmp_master_channel_map))) as *mut i32)).wrapping_offset((mport_idx) as isize))) as u8);
    {  };
    return (0 as i32);
}

// source line 853
unsafe extern "C" fn qmp_get_function_number(mut slv_port_id: i32) -> i32 {
    if ((slv_port_id) == ((0 as i32))) {
        return (1 as i32);
    } else {
        if ((slv_port_id) == ((1 as i32))) {
            return (2 as i32);
        }
    }
    return (1 as i32);
}

// source line 863
unsafe extern "C" fn qmp_get_usage_mode(mut qmp: *mut qmp_sdca_dmic_priv, mut function_number: i32) -> i32 {
    if ((function_number) == ((1 as i32))) {
        return (*(qmp)).fu1_usage_mode;
    }
    if ((function_number) == ((2 as i32))) {
        return (*(qmp)).fu2_usage_mode;
    }
    return (*(qmp)).fu1_usage_mode;
}

// source line 875
unsafe extern "C" fn wait_for_pde_state(mut qmp: *mut qmp_sdca_dmic_priv, mut ps: i32, mut func_num: i32) -> i32 {
    let mut act_ps: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    let mut clock_valid: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            usleep_range((((1000 as i32)) as u64), (((1500 as i32)) as u64));
            rc = regmap_read((*(qmp)).regmap, (((((((((1073741824 as u64)) | (((((((func_num) as u64)) & ((7 as u64)))) << (((22 as i32)) as u32))))) | ((256 as u64)))) | ((524288 as u64)))) as u32), (((((&raw mut (act_ps))) as *mut i32)) as *mut u32));
            if ((((rc) == ((0 as i32)))) && (((act_ps) == (ps)))) {
                return rc;
            }
        }
        if !((({ let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }) < ((5 as i32)))) { break '__kf_loop_1; }
    }
    regmap_read((*(qmp)).regmap, (((((((((1073741824 as u64)) | (((((((func_num) as u64)) & ((7 as u64)))) << (((22 as i32)) as u32))))) | ((384 as u64)))) | ((16 as u64)))) as u32), (((((&raw mut (clock_valid))) as *mut i32)) as *mut u32));
    { {
}
_dev_err((((*(qmp)).dev) as *const device), ((b"qmp ps%d request failed, func num %d act_ps %d, cs_valid:%d\n\0".as_ptr()) as *const u8), ps, func_num, act_ps, clock_valid);
 };
    return ((22 as i32)).wrapping_neg();
}

// source line 903
unsafe extern "C" fn qmp_dmic_pde11_event(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut qmp: *mut qmp_sdca_dmic_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmp_sdca_dmic_priv);
    let mut ret: i32 = 0 as i32;
    let mut slv_port_id: u8 = 0 as u8;
    let mut ps0: u8 = 0 as u8;
    let mut ps3: u8 = 0 as u8;
    let mut function_number: i32 = 0 as i32;
    let mut usage_mode: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_exit: {
        component = snd_soc_dapm_to_component((*(w)).dapm);
        qmp = ((snd_soc_component_get_drvdata(component)) as *mut qmp_sdca_dmic_priv);
        ret = (0 as i32);
        slv_port_id = (*(w)).shift;
        ps0 = (0 as u8);
        ps3 = (((3 as i32)) as u8);
        if ((((slv_port_id) as i32)) >= ((2 as i32))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"qmp_dmic_pde11_event\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"invalid slv port id: %d\n\0".as_ptr()) as *const u8), ((slv_port_id) as i32));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        function_number = qmp_get_function_number(((slv_port_id) as i32));
        {  };
        match ((event) as i128) {
            1 => '__kf_sw_1: {
                if ((function_number) == ((1 as i32))) {
                    { let __lp = ((&raw mut (*(qmp)).fu1_pde11_en_ref_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    {  };
                    if (((*(qmp)).fu1_pde11_en_ref_count) > ((1 as i32))) {
                        break '__lbl_exit;
                    }
                }
                usage_mode = qmp_get_usage_mode(qmp, function_number);
                if (!((((*(qmp)).reg_set).reg) != 0)) {
                    regmap_write((*(qmp)).regmap, (((((((((1073741824 as u64)) | (((((((function_number) as u64)) & ((7 as u64)))) << (((22 as i32)) as u32))))) | ((128 as u64)))) | ((32 as u64)))) as u32), ((usage_mode) as u32));
                } else {
                    ret = regmap_write((*(qmp)).regmap, ((((*(qmp)).reg_set).reg) as u32), ((((*(qmp)).reg_set).value) as u32));
                    if (ret) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"failed to set QMP usage mode\n\0".as_ptr()) as *const u8));
 };
                    }
                    ((*(qmp)).reg_set).reg = (0 as i32);
                    ((*(qmp)).reg_set).value = (0 as i32);
                }
                regmap_write((*(qmp)).regmap, (((((((((1073741824 as u64)) | (((((((function_number) as u64)) & ((7 as u64)))) << (((22 as i32)) as u32))))) | ((256 as u64)))) | ((8 as u64)))) as u32), ((ps0) as u32));
                ret = wait_for_pde_state(qmp, ((ps0) as i32), function_number);
                if (!((ret) != 0)) {
                    {  };
                }
                break '__kf_sw_1;
            },
            8 => '__kf_sw_1: {
                if ((function_number) == ((1 as i32))) {
                    { let __lp = ((&raw mut (*(qmp)).fu1_pde11_en_ref_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    if (((*(qmp)).fu1_pde11_en_ref_count) < ((0 as i32))) {
                        (*(qmp)).fu1_pde11_en_ref_count = (0 as i32);
                    }
                    {  };
                    if (((*(qmp)).fu1_pde11_en_ref_count) > ((0 as i32))) {
                        break '__lbl_exit;
                    }
                }
                regmap_write((*(qmp)).regmap, (((((((((1073741824 as u64)) | (((((((function_number) as u64)) & ((7 as u64)))) << (((22 as i32)) as u32))))) | ((256 as u64)))) | ((8 as u64)))) as u32), ((ps3) as u32));
                ret = wait_for_pde_state(qmp, ((ps3) as i32), function_number);
                if (!((ret) != 0)) {
                    {  };
                }
                break '__kf_sw_1;
            },
            _ => {}
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 1018
unsafe extern "C" fn qmp_dmic_component_probe(mut component: *mut snd_soc_component) -> i32 {
    let mut qmp_dmic: *mut qmp_sdca_dmic_priv = ((snd_soc_component_get_drvdata(component)) as *mut qmp_sdca_dmic_priv);
    qmp_dmic = ((snd_soc_component_get_drvdata(component)) as *mut qmp_sdca_dmic_priv);
    if (!(!(qmp_dmic).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(qmp_dmic)).component = component;
    snd_soc_component_init_regmap(component, (*(qmp_dmic)).regmap);
    devm_regmap_qti_debugfs_register((*(qmp_dmic)).dev, (*(qmp_dmic)).regmap);
    return (0 as i32);
}

// source line 1040
unsafe extern "C" fn qmp_dmic_component_remove(mut component: *mut snd_soc_component) {
    let mut qmp_dmic: *mut qmp_sdca_dmic_priv = ((snd_soc_component_get_drvdata(component)) as *mut qmp_sdca_dmic_priv);
    if (!(!(qmp_dmic).is_null())) {
        return;
    }
    devm_regmap_qti_debugfs_unregister((*(qmp_dmic)).regmap);
    snd_soc_component_exit_regmap(component);
}

// source line 1068
unsafe extern "C" fn qmp_sdca_dmic_parse_port_params(mut dev: *mut device, mut prop: *mut u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut dt_array: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut map_size: u32 = 0 as u32;
    let mut max_uc: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut cnt: u32 = 0 as u32;
    let mut map: *mut [[swr_port_params; 2]; 4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[swr_port_params; 2]; 4]);
    let mut map_uc: *mut [swr_dev_frame_config; 4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [swr_dev_frame_config; 4]);
    let mut r#priv: *mut qmp_sdca_dmic_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmp_sdca_dmic_priv);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_port_map: {
        '__lbl_err_alloc: {
            '__lbl_err_pdata_fail: {
                ret = (0 as i32);
                cnt = (0 as u32);
                r#priv = ((dev_get_drvdata(((dev) as *const device))) as *mut qmp_sdca_dmic_priv);
                map = (((&raw mut (*(r#priv)).tx_port_params)) as *mut [[swr_port_params; 2]; 4]);
                map_uc = (((&raw mut (*(r#priv)).swr_tx_port_params)) as *mut [swr_dev_frame_config; 4]);
                if (!(!(of_find_property((((*(dev)).of_node) as *const device_node), ((prop) as *const u8), (((((&raw mut (map_size))) as *mut u32)) as *mut i32))).is_null())) {
                    { {
}
_dev_err(((dev) as *const device), ((b"missing port mapping property %s\n\0".as_ptr()) as *const u8), prop);
 };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_err_port_map;
                }
                max_uc = (({ let __a: u64 = ((map_size) as u64); let __b: u64 = (16 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                if ((max_uc) != ((((4 as i32)) as u32))) {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s:port params not provided for all usecases\n\0".as_ptr()) as *const u8), ((b"qmp_sdca_dmic_parse_port_params\0".as_ptr()) as *const u8));
 };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_err_port_map;
                }
                dt_array = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((map_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((map_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
                if (!(!(dt_array).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_err_alloc;
                }
                ret = of_property_read_u32_array((((*(dev)).of_node) as *const device_node), ((prop) as *const u8), dt_array, (((((((4 as i32)) as u32)).wrapping_mul(max_uc))) as u64));
                if (ret) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"Failed to read port mapping from prop %s\n\0".as_ptr()) as *const u8), prop);
 };
                    break '__lbl_err_pdata_fail;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < (max_uc))) { break '__kf_loop_1; }
                        {
                            j = (0 as i32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((j) < ((2 as i32)))) { break '__kf_loop_2; }
                                cnt = ((((((((i).wrapping_mul((2 as i32)))).wrapping_add(j))).wrapping_mul((2 as i32)))) as u32);
                                ((*(((((((map) as *mut [swr_port_params; 2])).wrapping_offset((i) as isize))) as *mut swr_port_params)).wrapping_offset((j) as isize))).offset1 = (*(dt_array).wrapping_offset((cnt) as isize));
                                ((*(((((((map) as *mut [swr_port_params; 2])).wrapping_offset((i) as isize))) as *mut swr_port_params)).wrapping_offset((j) as isize))).lane_ctrl = (*(dt_array).wrapping_offset((((cnt).wrapping_add((((1 as i32)) as u32)))) as isize));
                            }
                        }
                        ((*(((map_uc) as *mut swr_dev_frame_config)).wrapping_offset((i) as isize))).pp = ((((((((((map) as *mut [swr_port_params; 2])).wrapping_offset((i) as isize))) as *mut swr_port_params)).wrapping_offset(((0 as i32)) as isize))) as *mut swr_port_params);
                    }
                }
                kfree(((dt_array) as *const core::ffi::c_void));
                return (0 as i32);
            } // label: err_pdata_fail
            kfree(((dt_array) as *const core::ffi::c_void));
        } // label: err_alloc
    } // label: err_port_map
    return ret;
    0 as i32
}

// source line 1125
unsafe extern "C" fn qmp_sysfs_show(mut kobj: *mut kobject, mut attr: *mut attribute, mut buf: *mut u8) -> i64 {
    let mut pdata: *mut qmp_sdca_dmic_priv = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((208 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qmp_sdca_dmic_priv) };
    return ((scnprintf(buf, (((32 as i32)) as u64), ((b"%d\0".as_ptr()) as *const u8), ((*(pdata)).reg_set).reg)) as i64);
}

// source line 1133
unsafe extern "C" fn qmp_sysfs_store(mut kobj: *mut kobject, mut attr: *mut attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut pdata: *mut qmp_sdca_dmic_priv = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((208 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qmp_sdca_dmic_priv) };
    let mut ptr: *mut qmp_regval = ((buf) as *mut qmp_regval);
    ((*(pdata)).reg_set).reg = (*(ptr)).reg;
    ((*(pdata)).reg_set).value = (*(ptr)).value;
    return (((*(ptr)).reg) as i64);
}

// source line 1153
unsafe extern "C" fn qmp_sysfs_init(mut qmp_dmic: *mut qmp_sdca_dmic_priv, mut name: *const u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dir: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_fail_create_file: {
        ret = (0 as i32);
        dir = name;
        ret = kobject_init_and_add((((&raw mut (*(qmp_dmic)).qmp_kobj)) as *mut kobject), (((((&raw mut (qmp_ktype))) as *mut kobj_type)) as *const kobj_type), kernel_kobj, dir);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s: Failed to add qmp kobject %s, err = %d\n\0".as_ptr()) as *const u8), ((b"qmp_sysfs_init\0".as_ptr()) as *const u8), dir, ret) };
            break '__lbl_fail_create_file;
        }
        ret = sysfs_create_file((((&raw mut (*(qmp_dmic)).qmp_kobj)) as *mut kobject), (((((&raw mut (device_state_attr))) as *mut attribute)) as *const attribute));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s: Failed to add wdsp_boot sysfs entry to %s\n\0".as_ptr()) as *const u8), ((b"qmp_sysfs_init\0".as_ptr()) as *const u8), dir) };
            break '__lbl_fail_create_file;
        }
        return ret;
    } // label: fail_create_file
    kobject_put((((&raw mut (*(qmp_dmic)).qmp_kobj)) as *mut kobject));
    return ret;
    0 as i32
}

// source line 1181
unsafe extern "C" fn qmp_sdca_dmic_init(mut dev: *mut device, mut regmap: *mut regmap, mut peripheral: *mut swr_device) -> i32 {
    let mut qmp_dmic: *mut qmp_sdca_dmic_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmp_sdca_dmic_priv);
    let mut ret: i32 = 0 as i32;
    let mut qmp_dmic_codec_name_of: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut dev_index: i32 = 0 as i32;
    let mut component_drv: *mut snd_soc_component_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component_driver);
    '__lbl_err: {
        qmp_dmic_codec_name_of = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        dev_index = ((1 as i32)).wrapping_neg();
        component_drv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component_driver);
        qmp_dmic = ((devm_kzalloc(dev, (280u64), (3264 as u32))) as *mut qmp_sdca_dmic_priv);
        if (!(!(qmp_dmic).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        dev_set_drvdata(dev, ((qmp_dmic) as *mut core::ffi::c_void));
        (*(qmp_dmic)).swr_slave = peripheral;
        (*(qmp_dmic)).regmap = regmap;
        (*(qmp_dmic)).dev = dev;
        (*(qmp_dmic)).clk_freq = (((9600000 as i32)) as u64);
        ((*(qmp_dmic)).reg_set).reg = (0 as i32);
        ((*(qmp_dmic)).reg_set).value = (0 as i32);
        (*(qmp_dmic)).slave_vdd = devm_regulator_get(dev, ((b"qmp-vdd\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(qmp_dmic)).slave_vdd) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err((((*(qmp_dmic)).slave_vdd) as *const core::ffi::c_void))) as i32);
            if ((ret) != (((517 as i32)).wrapping_neg())) {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: get qmp-vdd-supply failed, ret=%d\n\0".as_ptr()) as *const u8), ((b"qmp_sdca_dmic_init\0".as_ptr()) as *const u8), ret);
 };
            }
            break '__lbl_err;
        }
        ret = of_property_read_string((((*(dev)).of_node) as *const device_node), ((b"qcom,codec-name\0".as_ptr()) as *const u8), (((&raw mut (qmp_dmic_codec_name_of))) as *mut *const u8));
        if (ret) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"Looking up %s property in node %s failed\n\0".as_ptr()) as *const u8), ((b"qcom,codec-name\0".as_ptr()) as *mut u8), (*((*(dev)).of_node)).full_name);
 };
            break '__lbl_err;
        }
        ret = qmp_sdca_dmic_parse_port_params(dev, ((b"qcom,swr-tx-port-params\0".as_ptr()) as *mut u8));
        if (ret) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"Parsing %s failed in node %s\n\0".as_ptr()) as *const u8), ((b"qcom,swr-tx-port-params\0".as_ptr()) as *mut u8), (*((*(dev)).of_node)).full_name);
 };
            break '__lbl_err;
        }
        component_drv = ((devm_kzalloc(dev, (392u64), (3264 as u32))) as *mut snd_soc_component_driver);
        if (!(!(component_drv).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        memcpy(((component_drv) as *mut core::ffi::c_void), (((((&raw const (soc_codec_dev_qmp_dmic))) as *const snd_soc_component_driver)) as *const core::ffi::c_void), (392u64));
        (*(component_drv)).name = ((devm_kstrdup(dev, qmp_dmic_codec_name_of, (3264 as u32))) as *const u8);
        if (!(!((*(component_drv)).name).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        (*(qmp_dmic)).driver = ((component_drv) as *const snd_soc_component_driver);
        ret = sscanf((*((*(qmp_dmic)).driver)).name, ((b"qmp-dmic.%02d\0".as_ptr()) as *const u8), (((&raw mut (dev_index))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            ret = ((22 as i32)).wrapping_neg();
            { {
}
_dev_err(((dev) as *const device), ((b"name parsing for dev_index failed:%s\n\0".as_ptr()) as *const u8), (*((*(qmp_dmic)).driver)).name);
 };
            break '__lbl_err;
        }
        (*(qmp_dmic)).dai_driver = get_dai_driver(dev, dev_index);
        if (!(!((*(qmp_dmic)).dai_driver).is_null())) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        ret = devm_snd_soc_register_component(dev, (*(qmp_dmic)).driver, (*(qmp_dmic)).dai_driver, (((3 as u64)) as i32));
        if (ret) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"Codec component %s registration failed\n\0".as_ptr()) as *const u8), (*((*(qmp_dmic)).driver)).name);
 };
        } else {
            {  };
            {  };
        }
        qmp_sysfs_init(qmp_dmic, (*(component_drv)).name);
    } // label: err
    return ret;
    0 as i32
}

// source line 1266
unsafe extern "C" fn qmp_sdca_dmic_suspend(mut dev: *mut device) -> i32 {
    {  };
    return (0 as i32);
}

// source line 1272
unsafe extern "C" fn qmp_sdca_dmic_resume(mut dev: *mut device) -> i32 {
    let mut qmp_priv: *mut qmp_sdca_dmic_priv = ((swr_get_dev_data(((to_swr_device(dev)) as *const swr_device))) as *mut qmp_sdca_dmic_priv);
    if (!(!(qmp_priv).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"qmp_sdca_dmic_resume\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: qmp private data is NULL\n\0".as_ptr()) as *const u8), ((b"qmp_sdca_dmic_resume\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    return (0 as i32);
}

// source line 1284
unsafe extern "C" fn qmp_sdca_dmic_probe(mut peripheral: *mut swr_device) -> i32 {
    let mut regmap: *mut regmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap);
    (*(peripheral)).paging_support = ((1 as i32)) != 0;
    regmap = __devm_regmap_init_swr(peripheral, (((&raw const (qmp_sdca_dmic_regmap))) as *const regmap_config), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    if __kforge_is_err(((regmap) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((regmap) as *const core::ffi::c_void))) as i32);
    }
    return qmp_sdca_dmic_init((((&raw mut (*(peripheral)).dev)) as *mut device), regmap, peripheral);
}

// source line 1297
unsafe extern "C" fn qmp_sdca_dmic_remove(mut pdev: *mut swr_device) -> i32 {
    return (0 as i32);
}

// source line 1331
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn qmp_sdca_dmic_swr_init() -> i32 {
    return swr_driver_register((((&raw mut (qmp_sdca_dmic_driver))) as *mut swr_driver));
}

// source line 1336
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn qmp_sdca_dmic_swr_exit() {
    swr_driver_unregister((((&raw mut (qmp_sdca_dmic_driver))) as *mut swr_driver));
}

