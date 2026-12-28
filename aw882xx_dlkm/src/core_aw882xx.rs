// ===========================================================================
// LAYER 1: Module Core Logic — aw882xx
// Source: qcom/opensource/audio-kernel/asoc/codecs/aw882xx/aw882xx.c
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
    pub static mut g_aw882xx_dev_cnt: u32 = 0 as u32;
    pub static mut g_print_dbg: u32 = 0 as u32;
    pub static mut g_algo_rx_en: u32 = (((1 as i32)) as u32);
    pub static mut g_algo_tx_en: u32 = (((1 as i32)) as u32);
    pub static mut g_algo_copp_en: u32 = (((1 as i32)) as u32);
    pub static mut g_iv_output: u32 = 0 as u32;
    pub static mut g_aw882xx_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    #[unsafe(no_mangle)]
    pub static mut g_awinic_cfg: *mut aw_container = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_container);
    pub static mut aw882xx_switch: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"Disable\0".as_ptr()) as *const u8);
__init[1] = ((b"Enable\0".as_ptr()) as *const u8);
__init } };
    pub static mut aw882xx_spin: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"spin_0\0".as_ptr()) as *const u8);
__init[1] = ((b"spin_90\0".as_ptr()) as *const u8);
__init[2] = ((b"spin_180\0".as_ptr()) as *const u8);
__init[3] = ((b"spin_270\0".as_ptr()) as *const u8);
__init } };
    pub static mut aw_componet_codec_ops: aw_componet_codec_ops = unsafe { { let mut __init: aw_componet_codec_ops = core::mem::zeroed();
__init.kcontrol_codec = Some(aw_kcontrol_component);
__init.codec_get_drvdata = Some(snd_soc_component_get_drvdata);
__init.add_codec_controls = Some(snd_soc_component_add_controls);
__init.unregister_codec = Some(aw_unregister_component);
__init.register_codec = Some(snd_soc_register_component);
__init } };
    pub static aw882xx_dai_ops: snd_soc_dai_ops = unsafe { { let mut __init: snd_soc_dai_ops = core::mem::zeroed();
__init.startup = Some(aw882xx_startup);
__init.set_fmt = Some(aw882xx_set_fmt);
__init.set_sysclk = Some(aw882xx_set_dai_sysclk);
__init.hw_params = Some(aw882xx_hw_params);
__init.mute_stream = Some(aw882xx_mute);
__init.shutdown = Some(aw882xx_shutdown);
__init } };
    pub static aw882xx_snd_enum: [soc_enum; 2] = unsafe { { let mut __init: [soc_enum; 2] = core::mem::zeroed();
__init[0].items = (((2 as u64)) as u32);
__init[0].texts = (((&raw mut (aw882xx_switch))) as *const *const u8);
__init[1].items = (((4 as u64)) as u32);
__init[1].texts = (((&raw mut (aw882xx_spin))) as *const *const u8);
__init } };
    pub static mut __kforge_cl_0: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (0 as i32);
__init.rreg = (0 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1000000 as i32);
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
__init.max = (1000000 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_2: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (0 as i32);
__init.rreg = (0 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (100000 as i32);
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
__init.max = (3 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut aw882xx_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 7]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 7]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"aw882xx_rx_switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_enum_double);
(*__p)[0].get = Some(aw882xx_get_rx_en);
(*__p)[0].put = Some(aw882xx_set_rx_en);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((((((&raw const (aw882xx_snd_enum))) as *const soc_enum)).wrapping_offset(((0 as i32)) as isize))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"aw882xx_tx_switch\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_enum_double);
(*__p)[1].get = Some(aw882xx_get_tx_en);
(*__p)[1].put = Some(aw882xx_set_tx_en);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((((((&raw const (aw882xx_snd_enum))) as *const soc_enum)).wrapping_offset(((0 as i32)) as isize))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"aw882xx_copp_switch\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_enum_double);
(*__p)[2].get = Some(aw882xx_get_copp_en);
(*__p)[2].put = Some(aw882xx_set_copp_en);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((((((&raw const (aw882xx_snd_enum))) as *const soc_enum)).wrapping_offset(((0 as i32)) as isize))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"aw882xx_fadein_us\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(snd_soc_info_volsw);
(*__p)[3].get = Some(aw882xx_get_fade_in_time);
(*__p)[3].put = Some(aw882xx_set_fade_in_time);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_0))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"aw882xx_fadeout_us\0".as_ptr()) as *const u8);
(*__p)[4].info = Some(snd_soc_info_volsw);
(*__p)[4].get = Some(aw882xx_get_fade_out_time);
(*__p)[4].put = Some(aw882xx_set_fade_out_time);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_1))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[5].iface = (2 as i32);
(*__p)[5].name = ((b"aw882xx_hal_monitor_time\0".as_ptr()) as *const u8);
(*__p)[5].info = Some(snd_soc_info_volsw);
(*__p)[5].get = Some(aw882xx_hal_get_monitor_time);
(*__p)[5].put = Some(aw882xx_hal_set_monitor_time);
*((&raw mut (*__p)[5].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_2))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[6].iface = (2 as i32);
(*__p)[6].name = ((b"aw882xx_spk_sw_gpio_switch\0".as_ptr()) as *const u8);
(*__p)[6].info = Some(snd_soc_info_volsw);
(*__p)[6].get = Some(aw882xx_spksw_gpio_get);
(*__p)[6].put = Some(aw882xx_spksw_gpio_put);
*((&raw mut (*__p)[6].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_3))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut aw882xx_spin_control: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"aw882xx_spin_switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_enum_double);
(*__p)[0].get = Some(aw882xx_get_spin);
(*__p)[0].put = Some(aw882xx_set_spin);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((((((&raw const (aw882xx_snd_enum))) as *const soc_enum)).wrapping_offset(((1 as i32)) as isize))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut aw882xx_dai: [snd_soc_dai_driver; 1] = unsafe { { let mut __init: [snd_soc_dai_driver; 1] = core::mem::zeroed();
__init[0].name = ((b"aw882xx-aif\0".as_ptr()) as *const u8);
__init[0].id = (((1 as i32)) as u32);
__init[0].playback.stream_name = ((b"Speaker_Playback\0".as_ptr()) as *const u8);
__init[0].playback.channels_min = (((1 as i32)) as u32);
__init[0].playback.channels_max = (((2 as i32)) as u32);
__init[0].playback.rates = (1278 as u32);
__init[0].playback.formats = (1092 as u64);
__init[0].capture.stream_name = ((b"Speaker_Capture\0".as_ptr()) as *const u8);
__init[0].capture.channels_min = (((1 as i32)) as u32);
__init[0].capture.channels_max = (((2 as i32)) as u32);
__init[0].capture.rates = (1278 as u32);
__init[0].capture.formats = (1092 as u64);
__init[0].ops = (((&raw const (aw882xx_dai_ops))) as *const snd_soc_dai_ops);
__init } };
    pub static soc_codec_dev_aw882xx: snd_soc_component_driver = unsafe { { let mut __init: snd_soc_component_driver = core::mem::zeroed();
__init.probe = Some(aw882xx_codec_probe);
__init.remove = Some(aw882xx_codec_remove);
__init } };
    pub static mut dev_attr_reg: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"reg\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(reg_show);
__init.store = Some(reg_store);
__init } };
    pub static mut dev_attr_rw: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"rw\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(rw_show);
__init.store = Some(rw_store);
__init } };
    pub static mut dev_attr_awrw: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"awrw\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(awrw_show);
__init.store = Some(awrw_store);
__init } };
    pub static mut dev_attr_drv_ver: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"drv_ver\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(drv_ver_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_dsp_re: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"dsp_re\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(dsp_re_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_fade_step: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fade_step\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(fade_step_show);
__init.store = Some(fade_step_store);
__init } };
    pub static mut dev_attr_dbg_prof: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"dbg_prof\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(dbg_prof_show);
__init.store = Some(dbg_prof_store);
__init } };
    pub static mut dev_attr_phase_sync: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"phase_sync\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(phase_sync_show);
__init.store = Some(phase_sync_store);
__init } };
    pub static mut dev_attr_print_dbg: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"print_dbg\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(print_dbg_show);
__init.store = Some(print_dbg_store);
__init } };
    pub static mut dev_attr_algo_ver: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"algo_ver\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(algo_ver_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_vol_offset: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"vol_offset\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(vol_offset_show);
__init.store = Some(vol_offset_store);
__init } };
    pub static mut aw882xx_attributes: [*mut attribute; 12] = unsafe { { let mut __init: [*mut attribute; 12] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_reg).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_rw).attr)) as *mut attribute);
__init[2] = (((&raw mut (dev_attr_awrw).attr)) as *mut attribute);
__init[3] = (((&raw mut (dev_attr_drv_ver).attr)) as *mut attribute);
__init[4] = (((&raw mut (dev_attr_fade_step).attr)) as *mut attribute);
__init[5] = (((&raw mut (dev_attr_dbg_prof).attr)) as *mut attribute);
__init[6] = (((&raw mut (dev_attr_dsp_re).attr)) as *mut attribute);
__init[7] = (((&raw mut (dev_attr_phase_sync).attr)) as *mut attribute);
__init[8] = (((&raw mut (dev_attr_print_dbg).attr)) as *mut attribute);
__init[9] = (((&raw mut (dev_attr_algo_ver).attr)) as *mut attribute);
__init[10] = (((&raw mut (dev_attr_vol_offset).attr)) as *mut attribute);
__init[11] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut aw882xx_attribute_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (aw882xx_attributes))) as *mut *mut attribute);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static aw882xx_i2c_id: [i2c_device_id; 2] = unsafe { { let mut __init: [i2c_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 97u8;
__init[0].name[1] = 119u8;
__init[0].name[2] = 56u8;
__init[0].name[3] = 56u8;
__init[0].name[4] = 50u8;
__init[0].name[5] = 120u8;
__init[0].name[6] = 120u8;
__init[0].name[7] = 95u8;
__init[0].name[8] = 115u8;
__init[0].name[9] = 109u8;
__init[0].name[10] = 97u8;
__init[0].name[11] = 114u8;
__init[0].name[12] = 116u8;
__init[0].name[13] = 112u8;
__init[0].name[14] = 97u8;
__init[0].driver_data = (0 as u64);
__init } };
    pub static aw882xx_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 97u8;
__init[0].compatible[1] = 119u8;
__init[0].compatible[2] = 105u8;
__init[0].compatible[3] = 110u8;
__init[0].compatible[4] = 105u8;
__init[0].compatible[5] = 99u8;
__init[0].compatible[6] = 44u8;
__init[0].compatible[7] = 97u8;
__init[0].compatible[8] = 119u8;
__init[0].compatible[9] = 56u8;
__init[0].compatible[10] = 56u8;
__init[0].compatible[11] = 50u8;
__init[0].compatible[12] = 120u8;
__init[0].compatible[13] = 120u8;
__init[0].compatible[14] = 95u8;
__init[0].compatible[15] = 115u8;
__init[0].compatible[16] = 109u8;
__init[0].compatible[17] = 97u8;
__init[0].compatible[18] = 114u8;
__init[0].compatible[19] = 116u8;
__init[0].compatible[20] = 112u8;
__init[0].compatible[21] = 97u8;
__init } };
    pub static mut aw882xx_i2c_driver: i2c_driver = unsafe { { let mut __init: i2c_driver = core::mem::zeroed();
__init.driver.name = ((b"aw882xx_smartpa\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (aw882xx_dt_match))) as *const of_device_id);
__init.probe = Some(aw882xx_i2c_probe);
__init.remove = Some(aw882xx_i2c_remove);
__init.shutdown = Some(aw882xx_i2c_shutdown);
__init.id_table = (((&raw const (aw882xx_i2c_id))) as *const i2c_device_id);
__init } };
}
use __globals::g_aw882xx_dev_cnt;
use __globals::g_print_dbg;
use __globals::g_algo_rx_en;
use __globals::g_algo_tx_en;
use __globals::g_algo_copp_en;
use __globals::g_iv_output;
use __globals::g_aw882xx_lock;
pub use __globals::g_awinic_cfg;
use __globals::aw882xx_switch;
use __globals::aw882xx_spin;
use __globals::aw_componet_codec_ops;
use __globals::aw882xx_dai_ops;
use __globals::aw882xx_snd_enum;
use __globals::__kforge_cl_0;
use __globals::__kforge_cl_1;
use __globals::__kforge_cl_2;
use __globals::__kforge_cl_3;
use __globals::aw882xx_controls;
use __globals::aw882xx_spin_control;
use __globals::aw882xx_dai;
use __globals::soc_codec_dev_aw882xx;
use __globals::dev_attr_reg;
use __globals::dev_attr_rw;
use __globals::dev_attr_awrw;
use __globals::dev_attr_drv_ver;
use __globals::dev_attr_dsp_re;
use __globals::dev_attr_fade_step;
use __globals::dev_attr_dbg_prof;
use __globals::dev_attr_phase_sync;
use __globals::dev_attr_print_dbg;
use __globals::dev_attr_algo_ver;
use __globals::dev_attr_vol_offset;
use __globals::aw882xx_attributes;
use __globals::aw882xx_attribute_group;
use __globals::aw882xx_i2c_id;
use __globals::aw882xx_dt_match;
use __globals::aw882xx_i2c_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_aw882xx_dlkm__i2c__aw882xx_i2c_id\n.set __mod_device_table__kmod_aw882xx_dlkm__i2c__aw882xx_i2c_id, aw882xx_i2c_id\n.type __mod_device_table__kmod_aw882xx_dlkm__i2c__aw882xx_i2c_id, %object\n.size __mod_device_table__kmod_aw882xx_dlkm__i2c__aw882xx_i2c_id, 64");
core::arch::global_asm!(".globl init_module\n.set init_module, aw882xx_i2c_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, aw882xx_i2c_exit");

// source line 74
unsafe extern "C" fn aw_kcontrol_component(mut kcontrol: *mut snd_kcontrol) -> *mut snd_soc_component {
    return (((*(kcontrol)).private_data) as *mut snd_soc_component);
}

// source line 79
unsafe extern "C" fn aw_unregister_component(mut dev: *mut device) {
    snd_soc_unregister_component_by_driver(dev, (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_soc_component_driver));
}

// source line 101
unsafe extern "C" fn aw_get_codec(mut dai: *mut snd_soc_dai) -> *mut snd_soc_component {
    return (*(dai)).component;
}

// source line 115
unsafe extern "C" fn aw882xx_get_version(mut buf: *mut u8, mut size: i32) -> i32 {
    if ((((size) as u64)) > (strlen(((b"v2.0.0\0".as_ptr()) as *const u8)))) {
        memcpy(((buf) as *mut core::ffi::c_void), ((b"v2.0.0\0".as_ptr()) as *const core::ffi::c_void), strlen(((b"v2.0.0\0".as_ptr()) as *const u8)));
        return ((strlen(((b"v2.0.0\0".as_ptr()) as *const u8))) as i32);
    } else {
        return ((12 as i32)).wrapping_neg();
    }
    0 as i32
}

// source line 126
unsafe extern "C" fn aw882xx_get_dev_num() -> i32 {
    return ((g_aw882xx_dev_cnt) as i32);
}

// source line 131
unsafe extern "C" fn aw882xx_i2c_writes(mut i2c: *mut i2c_client, mut reg_addr: u8, mut buf: *mut u8, mut len: u32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((len).wrapping_add((((1 as i32)) as u32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((len).wrapping_add((((1 as i32)) as u32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(data).wrapping_offset(((0 as i32)) as isize)) = reg_addr;
    memcpy(((((((data).wrapping_offset(((1 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64));
    ret = i2c_master_send(((i2c) as *const i2c_client), ((data) as *const u8), ((((len).wrapping_add((((1 as i32)) as u32)))) as i32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: i2c master send error\n\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(i2c)).dev)) as *mut device)) as *const device)), ((b"aw882xx_i2c_writes\0".as_ptr()) as *const u8)) };
    }
    kfree(((data) as *const core::ffi::c_void));
    return ret;
}

// source line 153
unsafe extern "C" fn aw882xx_i2c_reads(mut i2c: *mut i2c_client, mut reg_addr: u8, mut data_buf: *mut u8, mut data_len: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut msg: [i2c_msg; 2] = { let mut __init: [i2c_msg; 2] = core::mem::zeroed();
__init[0].addr = (*(i2c)).addr;
__init[0].flags = (0 as u16);
__init[0].len = (((1u64)) as u16);
__init[0].buf = (((&raw mut (reg_addr))) as *mut u8);
__init[1].addr = (*(i2c)).addr;
__init[1].flags = (((1 as i32)) as u16);
__init[1].len = ((data_len) as u16);
__init[1].buf = data_buf;
__init };
    ret = i2c_transfer((*(i2c)).adapter, (((&raw mut (msg))) as *mut i2c_msg), (((2 as u64)) as i32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: transfer failed.\n\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(i2c)).dev)) as *mut device)) as *const device)), ((b"aw882xx_i2c_reads\0".as_ptr()) as *const u8)) };
        return ret;
    } else {
        if ((ret) != ((2 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: transfer failed(size error).\n\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(i2c)).dev)) as *mut device)) as *const device)), ((b"aw882xx_i2c_reads\0".as_ptr()) as *const u8)) };
            return ((6 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 184
unsafe extern "C" fn aw882xx_i2c_write(mut i2c: *mut i2c_client, mut reg_addr: u8, mut reg_data: u32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut cnt: u8 = (0 as u8);
    let mut buf: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((((reg_data) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((((reg_data) & ((((255 as i32)) as u32)))) as u8);
    '__kf_loop_1: while ((((cnt) as i32)) < ((5 as i32))) {
        ret = aw882xx_i2c_writes(i2c, reg_addr, (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: i2c_write cnt=%d error=%d\n\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(i2c)).dev)) as *mut device)) as *const device)), ((b"aw882xx_i2c_write\0".as_ptr()) as *const u8), ((cnt) as i32), ret) };
        } else {
            if (g_print_dbg) != 0 {
                (0 as i32);
            }
            break '__kf_loop_1;
        }
        { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
    }
    return ret;
}

// source line 213
unsafe extern "C" fn aw882xx_i2c_read(mut i2c: *mut i2c_client, mut reg_addr: u8, mut reg_data: *mut u32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut cnt: u8 = (0 as u8);
    let mut buf: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    '__kf_loop_1: while ((((cnt) as i32)) < ((5 as i32))) {
        ret = aw882xx_i2c_reads(i2c, reg_addr, (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: i2c_read cnt=%d error=%d\n\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(i2c)).dev)) as *mut device)) as *const device)), ((b"aw882xx_i2c_read\0".as_ptr()) as *const u8), ((cnt) as i32), ret) };
        } else {
            (*(reg_data)) = (((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u32);
            if (g_print_dbg) != 0 {
                (0 as i32);
            }
            break '__kf_loop_1;
        }
        { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
    }
    return ret;
}

// source line 241
unsafe extern "C" fn aw882xx_i2c_write_bits(mut i2c: *mut i2c_client, mut reg_addr: u8, mut mask: u32, mut reg_data: u32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut reg_val: u32 = (0 as u32);
    ret = aw882xx_i2c_read(i2c, reg_addr, (((&raw mut (reg_val))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: i2c read error, ret=%d\n\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(i2c)).dev)) as *mut device)) as *const device)), ((b"aw882xx_i2c_write_bits\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    { let __old = reg_val; let __nv = (__old & (mask)); reg_val = __nv; __nv };
    { let __old = reg_val; let __nv = (__old | (((reg_data) & ((!(mask)))))); reg_val = __nv; __nv };
    ret = aw882xx_i2c_write(i2c, reg_addr, reg_val);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: i2c read error, ret=%d\n\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(i2c)).dev)) as *mut device)) as *const device)), ((b"aw882xx_i2c_write_bits\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    return (0 as i32);
}

// source line 264
unsafe extern "C" fn aw882xx_devm_kstrdup(mut dev: *mut device, mut buf: *mut u8) -> *mut core::ffi::c_void {
    let mut str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    str = ((devm_kzalloc(dev, ((strlen(((buf) as *const u8))).wrapping_add((((1 as i32)) as u64))), (3264 as u32))) as *mut u8);
    if (!(!(str).is_null())) {
        return ((str) as *mut core::ffi::c_void);
    }
    memcpy(((str) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), strlen(((buf) as *const u8)));
    return ((str) as *mut core::ffi::c_void);
}

// source line 281
unsafe extern "C" fn aw882xx_startup(mut substream: *mut snd_pcm_substream, mut dai: *mut snd_soc_dai) -> i32 {
    let mut codec: *mut snd_soc_component = aw_get_codec(dai);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    if (((*(substream)).stream) == ((0 as i32))) {
        (0 as i32);
        aw882xx_dev_init_cali_re((*(aw882xx)).aw_pa);
    } else {
        (0 as i32);
    }
    return (0 as i32);
}

// source line 298
unsafe extern "C" fn aw882xx_set_fmt(mut dai: *mut snd_soc_dai, mut fmt: u32) -> i32 {
    let mut codec: *mut snd_soc_component = aw_get_codec(dai);
    (0 as i32);
    return (0 as i32);
}

// source line 308
unsafe extern "C" fn aw882xx_set_dai_sysclk(mut dai: *mut snd_soc_dai, mut clk_id: i32, mut freq: u32, mut dir: i32) -> i32 {
    let mut codec: *mut snd_soc_component = aw_get_codec(dai);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    (0 as i32);
    (*(aw882xx)).sysclk = ((freq) as i32);
    return (0 as i32);
}

// source line 321
unsafe extern "C" fn aw882xx_hw_params(mut substream: *mut snd_pcm_substream, mut params: *mut snd_pcm_hw_params, mut dai: *mut snd_soc_dai) -> i32 {
    let mut codec: *mut snd_soc_component = aw_get_codec(dai);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    if (((*(substream)).stream) == ((1 as i32))) {
        (0 as i32);
    }
    if (((*(substream)).stream) == ((0 as i32))) {
        (0 as i32);
    }
    return (0 as i32);
}

// source line 346
unsafe extern "C" fn aw882xx_shutdown(mut substream: *mut snd_pcm_substream, mut dai: *mut snd_soc_dai) {
    let mut codec: *mut snd_soc_component = aw_get_codec(dai);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    if (((*(substream)).stream) == ((0 as i32))) {
        (*(aw882xx)).rate = (0 as i32);
        (0 as i32);
    } else {
        (0 as i32);
    }
}

// source line 361
unsafe extern "C" fn aw882xx_start_pa(mut aw882xx: *mut aw882xx) {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    (0 as i32);
    if (((((*(aw882xx)).fw_status) as i32)) == ((1 as i32))) {
        if (((((*(aw882xx)).allow_pw) as i32)) == ((0 as i32))) {
            (0 as i32);
            return;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
                if ((*((*(aw882xx)).aw_pa)).status) != 0 {
                    (0 as i32);
                    return;
                }
                ret = aw882xx_dev_reg_update((*(aw882xx)).aw_pa, ((*(aw882xx)).phase_sync) != 0);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: fw update failed, cnt:%d\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_start_pa\0".as_ptr()) as *const u8), i) };
                    continue '__kf_loop_1;
                }
                ret = aw882xx_device_start((*(aw882xx)).aw_pa);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[Awinic][%s]%s: start failed, cnt:%d[TF-NOSOUND][AW]\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_start_pa\0".as_ptr()) as *const u8), i) };
                    mievent_report((((906001354 as i32)) as u32), ((b"PA data exception\0".as_ptr()) as *const u8), (*(aw882xx)).dev);
                    continue '__kf_loop_1;
                } else {
                    if ((*(aw882xx)).dc_flag) != 0 {
                        queue_delayed_work((*(aw882xx)).work_queue, (((&raw mut (*(aw882xx)).dc_work)) as *mut delayed_work), msecs_to_jiffies((((1000 as i32)) as u32)));
                    }
                    (0 as i32);
                    break '__kf_loop_1;
                }
            }
        }
    } else {
        (0 as i32);
    }
}

// source line 416
unsafe extern "C" fn aw882xx_mute(mut dai: *mut snd_soc_dai, mut mute: i32, mut stream: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut codec: *mut snd_soc_component = aw_get_codec(dai);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    (0 as i32);
    if ((stream) != ((0 as i32))) {
        (0 as i32);
        return (0 as i32);
    }
    if (mute) != 0 {
        (*(aw882xx)).pstream = (0 as i32);
        cancel_delayed_work_sync((((&raw mut (*(aw882xx)).dc_work)) as *mut delayed_work));
        cancel_delayed_work_sync((((&raw mut (*(aw882xx)).start_work)) as *mut delayed_work));
        mutex_lock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
        g_algo_auth_st = (0 as i32);
        aw882xx_device_stop((*(aw882xx)).aw_pa);
        mutex_unlock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
    } else {
        if (((((*(aw882xx)).fw_status) as i32)) == ((0 as i32))) {
            (0 as i32);
            return (0 as i32);
        }
        (*(aw882xx)).pstream = (1 as i32);
        mutex_lock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
        queue_delayed_work((*(aw882xx)).work_queue, (((&raw mut (*(aw882xx)).start_work)) as *mut delayed_work), (0 as u64));
        if (((*((*(aw882xx)).aw_pa)).channel) == ((0 as u32))) {
            ret = aw882xx_spin_set_record_val((*(aw882xx)).aw_pa);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: set spin error, ret=%d\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_mute\0".as_ptr()) as *const u8), ret) };
            }
        }
        mutex_unlock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
    }
    return ret;
}

// source line 476
unsafe extern "C" fn aw882xx_profile_info(mut kcontrol: *mut snd_kcontrol, mut uinfo: *mut snd_ctl_elem_info) -> i32 {
    let mut count: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut res: i32 = (0 as i32);
    let mut name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    (*(uinfo)).r#type = (3 as i32);
    (*(uinfo)).count = (((1 as i32)) as u32);
    count = aw882xx_dev_get_profile_count((*(aw882xx)).aw_pa);
    if ((count) <= ((0 as i32))) {
        (((*(uinfo)).value).enumerated).items = (0 as u32);
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get count[%d] failed \n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_profile_info\0".as_ptr()) as *const u8), count) };
        return (0 as i32);
    }
    (((*(uinfo)).value).enumerated).items = ((count) as u32);
    if (((((*(uinfo)).value).enumerated).item) >= (((count) as u32))) {
        (((*(uinfo)).value).enumerated).item = ((((count).wrapping_sub((1 as i32)))) as u32);
    }
    name = (((&raw mut (((*(uinfo)).value).enumerated).name)) as *mut u8);
    count = (((((*(uinfo)).value).enumerated).item) as i32);
    ret = aw88xx_dev_get_profile_name((*(aw882xx)).aw_pa, name, count);
    if (ret) != 0 {
        res = ((sized_strscpy((((&raw mut (((*(uinfo)).value).enumerated).name)) as *mut u8), ((b"null\0".as_ptr()) as *const u8), ((strlen(((b"null\0".as_ptr()) as *const u8))).wrapping_add((((1 as i32)) as u64))))) as i32);
        if ((res) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: copy enumerated name failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_profile_info\0".as_ptr()) as *const u8)) };
        }
    }
    return (0 as i32);
}

// source line 515
unsafe extern "C" fn aw882xx_profile_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((aw882xx_dev_get_profile_index((*(aw882xx)).aw_pa)) as i64);
    (0 as i32);
    return (0 as i32);
}

// source line 530
unsafe extern "C" fn aw882xx_profile_set(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    let mut cur_index: i32 = 0 as i32;
    if (((((*(aw882xx)).dbg_en_prof) as i32)) == ((0 as i32))) {
        (0 as i32);
        return (0 as i32);
    }
    ret = aw882xx_dev_check_profile_index((*(aw882xx)).aw_pa, (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32));
    if (ret) != 0 {
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    cur_index = aw882xx_dev_get_profile_index((*(aw882xx)).aw_pa);
    if ((((cur_index) as i64)) == ((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)))) {
        (0 as i32);
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
    aw882xx_dev_set_profile_index((*(aw882xx)).aw_pa, (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32));
    if ((((*(aw882xx)).pstream) != 0) && (((((*(aw882xx)).allow_pw) as i32)) != 0)) {
        aw882xx_device_stop((*(aw882xx)).aw_pa);
        aw882xx_start_pa(aw882xx);
    }
    mutex_unlock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
    (0 as i32);
    return (1 as i32);
}

// source line 576
unsafe extern "C" fn aw882xx_switch_info(mut kcontrol: *mut snd_kcontrol, mut uinfo: *mut snd_ctl_elem_info) -> i32 {
    let mut count: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    (*(uinfo)).r#type = (3 as i32);
    (*(uinfo)).count = (((1 as i32)) as u32);
    count = (2 as i32);
    (((*(uinfo)).value).enumerated).items = ((count) as u32);
    if (((((*(uinfo)).value).enumerated).item) >= (((count) as u32))) {
        (((*(uinfo)).value).enumerated).item = ((((count).wrapping_sub((1 as i32)))) as u32);
    }
    ret = ((sized_strscpy((((&raw mut (((*(uinfo)).value).enumerated).name)) as *mut u8), (*((((&raw mut (aw882xx_switch))) as *const *const u8)).wrapping_offset(((((*(uinfo)).value).enumerated).item) as isize)), ((strlen((*((((&raw mut (aw882xx_switch))) as *const *const u8)).wrapping_offset(((((*(uinfo)).value).enumerated).item) as isize)))).wrapping_add((((1 as i32)) as u64))))) as i32);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic]%s: copy switch name failed\n\0".as_ptr()) as *const u8), ((b"aw882xx_switch_info\0".as_ptr()) as *const u8)) };
    }
    return (0 as i32);
}

// source line 600
unsafe extern "C" fn aw882xx_switch_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(aw882xx)).allow_pw) as i64);
    return (0 as i32);
}

// source line 613
unsafe extern "C" fn aw882xx_switch_set(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    if ((*(aw882xx)).pstream) != 0 {
        if (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) == ((0 as i64))) {
            cancel_delayed_work_sync((((&raw mut (*(aw882xx)).dc_work)) as *mut delayed_work));
            cancel_delayed_work_sync((((&raw mut (*(aw882xx)).start_work)) as *mut delayed_work));
            mutex_lock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
            aw882xx_device_stop((*(aw882xx)).aw_pa);
            (*(aw882xx)).allow_pw = (0 as u8);
            mutex_unlock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
            (0 as i32);
        } else {
            cancel_delayed_work_sync((((&raw mut (*(aw882xx)).start_work)) as *mut delayed_work));
            mutex_lock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
            (*(aw882xx)).allow_pw = (((1 as i32)) as u8);
            if (((((*(aw882xx)).fw_status) as i32)) == ((1 as i32))) {
                aw882xx_start_pa(aw882xx);
            } else {
                (0 as i32);
            }
            mutex_unlock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
        }
    } else {
        mutex_lock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
        if ((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) != 0 {
            (*(aw882xx)).allow_pw = (((1 as i32)) as u8);
        } else {
            (*(aw882xx)).allow_pw = (0 as u8);
        }
        mutex_unlock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
    }
    return (0 as i32);
}

// source line 653
unsafe extern "C" fn aw882xx_monitor_info(mut kcontrol: *mut snd_kcontrol, mut uinfo: *mut snd_ctl_elem_info) -> i32 {
    let mut count: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    (*(uinfo)).r#type = (3 as i32);
    (*(uinfo)).count = (((1 as i32)) as u32);
    count = (2 as i32);
    (((*(uinfo)).value).enumerated).items = ((count) as u32);
    if (((((*(uinfo)).value).enumerated).item) >= (((count) as u32))) {
        (((*(uinfo)).value).enumerated).item = ((((count).wrapping_sub((1 as i32)))) as u32);
    }
    ret = ((sized_strscpy((((&raw mut (((*(uinfo)).value).enumerated).name)) as *mut u8), (*((((&raw mut (aw882xx_switch))) as *const *const u8)).wrapping_offset(((((*(uinfo)).value).enumerated).item) as isize)), ((strlen((*((((&raw mut (aw882xx_switch))) as *const *const u8)).wrapping_offset(((((*(uinfo)).value).enumerated).item) as isize)))).wrapping_add((((1 as i32)) as u64))))) as i32);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic]%s: copy switch name failed\n\0".as_ptr()) as *const u8), ((b"aw882xx_monitor_info\0".as_ptr()) as *const u8)) };
    }
    return (0 as i32);
}

// source line 677
unsafe extern "C" fn aw882xx_monitor_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    let mut aw_dev: *mut aw_device = (*(aw882xx)).aw_pa;
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((((*(aw_dev)).monitor_desc).monitor_cfg).monitor_switch) as i64);
    (0 as i32);
    return (0 as i32);
}

// source line 694
unsafe extern "C" fn aw882xx_monitor_set(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    let mut aw_dev: *mut aw_device = (*(aw882xx)).aw_pa;
    let mut ctrl_value: u32 = (0 as u32);
    ctrl_value = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u32);
    (0 as i32);
    if (((((*(aw_dev)).monitor_desc).monitor_cfg).monitor_switch) == (ctrl_value)) {
        return (0 as i32);
    }
    (((*(aw_dev)).monitor_desc).monitor_cfg).monitor_switch = ctrl_value;
    if (ctrl_value) != 0 {
        aw882xx_monitor_start((((&raw mut (*(aw_dev)).monitor_desc)) as *mut aw_monitor_desc));
    }
    return (1 as i32);
}

// source line 718
unsafe extern "C" fn aw882xx_hal_monitor_work_info(mut kcontrol: *mut snd_kcontrol, mut uinfo: *mut snd_ctl_elem_info) -> i32 {
    (*(uinfo)).r#type = (2 as i32);
    (*(uinfo)).count = (((1 as i32)) as u32);
    (((*(uinfo)).value).integer).min = ((((-2147483648i128) as i32)) as i64);
    (((*(uinfo)).value).integer).max = (0 as i64);
    return (0 as i32);
}

// source line 729
unsafe extern "C" fn aw882xx_hal_monitor_work_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    let mut aw_dev: *mut aw_device = (*(aw882xx)).aw_pa;
    let mut vmax: u32 = (0 as u32);
    mutex_lock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
    aw882xx_dev_monitor_hal_work(aw_dev, (((&raw mut (vmax))) as *mut u32));
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((vmax) as i64);
    mutex_unlock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
    (0 as i32);
    return (0 as i32);
}

// source line 749
unsafe extern "C" fn aw882xx_volume_info(mut kcontrol: *mut snd_kcontrol, mut uinfo: *mut snd_ctl_elem_info) -> i32 {
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    let mut vol_desc: *mut aw_volume_desc = (((&raw mut (*((*(aw882xx)).aw_pa)).volume_desc)) as *mut aw_volume_desc);
    (*(uinfo)).r#type = (2 as i32);
    (*(uinfo)).count = (((1 as i32)) as u32);
    (((*(uinfo)).value).integer).min = (0 as i64);
    (((*(uinfo)).value).integer).max = (((*(vol_desc)).mute_volume) as i64);
    return (0 as i32);
}

// source line 767
unsafe extern "C" fn aw882xx_volume_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    let mut vol_desc: *mut aw_volume_desc = (((&raw mut (*((*(aw882xx)).aw_pa)).volume_desc)) as *mut aw_volume_desc);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(vol_desc)).ctl_volume) as i64);
    (0 as i32);
    return (0 as i32);
}

// source line 784
unsafe extern "C" fn aw882xx_volume_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut value: i32 = (0 as i32);
    let mut compared_vol: i32 = (0 as i32);
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    let mut vol_desc: *mut aw_volume_desc = (((&raw mut (*((*(aw882xx)).aw_pa)).volume_desc)) as *mut aw_volume_desc);
    value = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    if ((((value) > ((*(vol_desc)).mute_volume))) || (((value) < ((0 as i32))))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: value over range\n\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_volume_put\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    if (((*(vol_desc)).ctl_volume) == (value)) {
        return (0 as i32);
    }
    (*(vol_desc)).ctl_volume = value;
    compared_vol = (if (((*(vol_desc)).ctl_volume) > ((*(vol_desc)).monitor_volume)) { (*(vol_desc)).ctl_volume } else { (*(vol_desc)).monitor_volume });
    aw882xx_dev_set_volume((*(aw882xx)).aw_pa, ((compared_vol) as u32));
    return (1 as i32);
}

// source line 815
unsafe extern "C" fn aw882xx_algo_auth_info(mut kcontrol: *mut snd_kcontrol, mut uinfo: *mut snd_ctl_elem_info) -> i32 {
    (*(uinfo)).r#type = (4 as i32);
    (*(uinfo)).count = (((20u64)) as u32);
    return (0 as i32);
}

// source line 824
unsafe extern "C" fn aw882xx_algo_auth_tlv_rw(mut kcontrol: *mut snd_kcontrol, mut op_flag: i32, mut size: u32, mut tlv: *mut u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    let mut algo_data: algo_auth_data = core::mem::zeroed::<algo_auth_data>();
    (0 as i32);
    if (!(!(tlv).is_null())) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: tlv is NULL\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_algo_auth_tlv_rw\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((size) as u64)) != ((20u64))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: size != algo_auth_data\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_algo_auth_tlv_rw\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    match ((op_flag) as i128) {
        0 => '__kf_sw_1: {
            (0 as i32);
            memset((((((&raw mut (algo_data))) as *mut algo_auth_data)) as *mut core::ffi::c_void), (0 as i32), (20u64));
            aw882xx_dev_algo_auth_get((*(aw882xx)).aw_pa, (((&raw mut (algo_data))) as *mut algo_auth_data));
            if (copy_to_user(((tlv) as *mut core::ffi::c_void), (((((((&raw mut (algo_data))) as *mut algo_auth_data)) as *mut u8)) as *const core::ffi::c_void), ((size) as u64))) != 0 {
                ret = ((14 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (0 as i32);
            if (copy_from_user((((((&raw mut (algo_data))) as *mut algo_auth_data)) as *mut core::ffi::c_void), ((((tlv) as *mut core::ffi::c_void)) as *const core::ffi::c_void), ((size) as u64))) != 0 {
                ret = ((14 as i32)).wrapping_neg();
            }
            aw882xx_dev_algo_auth_set((*(aw882xx)).aw_pa, (((&raw mut (algo_data))) as *mut algo_auth_data));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (0 as i32);
            return ((22 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 872
unsafe extern "C" fn aw882xx_voltage_offset_info(mut kcontrol: *mut snd_kcontrol, mut uinfo: *mut snd_ctl_elem_info) -> i32 {
    (*(uinfo)).r#type = (2 as i32);
    (*(uinfo)).count = (((1 as i32)) as u32);
    (((*(uinfo)).value).integer).min = ((((255 as i32)).wrapping_neg()) as i64);
    (((*(uinfo)).value).integer).max = (((65535 as i32)) as i64);
    return (0 as i32);
}

// source line 884
unsafe extern "C" fn aw882xx_voltage_offset_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut offset: i32 = ((1 as i32)).wrapping_neg();
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    let mut aw_dev: *mut aw_device = (*(aw882xx)).aw_pa;
    if (((*(aw_dev)).ops).aw_get_voltage_offset).is_some() {
        ((((*(aw_dev)).ops).aw_get_voltage_offset).unwrap_unchecked())(aw_dev, (((&raw mut (offset))) as *mut i32));
    } else {
        (0 as i32);
        offset = (65535 as i32);
    }
    if ((*(aw_dev)).voltage_offset_debug) != 0 {
        offset = (*(aw_dev)).voltage_offset;
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((offset) as i64);
    (0 as i32);
    return (0 as i32);
}

// source line 913
unsafe extern "C" fn aw882xx_iv_output_info(mut kcontrol: *mut snd_kcontrol, mut uinfo: *mut snd_ctl_elem_info) -> i32 {
    let mut count: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    (*(uinfo)).r#type = (3 as i32);
    (*(uinfo)).count = (((1 as i32)) as u32);
    count = (2 as i32);
    (((*(uinfo)).value).enumerated).items = ((count) as u32);
    if (((((*(uinfo)).value).enumerated).item) >= (((count) as u32))) {
        (((*(uinfo)).value).enumerated).item = ((((count).wrapping_sub((1 as i32)))) as u32);
    }
    ret = ((sized_strscpy((((&raw mut (((*(uinfo)).value).enumerated).name)) as *mut u8), (*((((&raw mut (aw882xx_switch))) as *const *const u8)).wrapping_offset(((((*(uinfo)).value).enumerated).item) as isize)), ((strlen((*((((&raw mut (aw882xx_switch))) as *const *const u8)).wrapping_offset(((((*(uinfo)).value).enumerated).item) as isize)))).wrapping_add((((1 as i32)) as u64))))) as i32);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic]%s: copy switch name failed\n\0".as_ptr()) as *const u8), ((b"aw882xx_iv_output_info\0".as_ptr()) as *const u8)) };
    }
    return (0 as i32);
}

// source line 937
unsafe extern "C" fn aw882xx_iv_output_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((g_iv_output) as i64);
    return (0 as i32);
}

// source line 945
unsafe extern "C" fn aw882xx_iv_output_set(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    if ((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) != 0 {
        g_iv_output = (0 as u32);
    } else {
        g_iv_output = (((1 as i32)) as u32);
    }
    aw882xx_dev_iv_forbidden_output((*(aw882xx)).aw_pa, (g_iv_output) != 0);
    return (0 as i32);
}

// source line 963
unsafe extern "C" fn aw882xx_dynamic_create_controls(mut aw882xx: *mut aw882xx) -> i32 {
    let mut aw882xx_dev_control: *mut snd_kcontrol_new = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_kcontrol_new);
    let mut kctl_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    aw882xx_dev_control = ((devm_kzalloc((*((*(aw882xx)).codec)).dev, (560 as u64), (3264 as u32))) as *mut snd_kcontrol_new);
    if ((aw882xx_dev_control) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_kcontrol_new))) {
        return ((12 as i32)).wrapping_neg();
    }
    kctl_name = ((devm_kzalloc((*((*(aw882xx)).codec)).dev, (((50 as i32)) as u64), (3264 as u32))) as *mut u8);
    if (!(!(kctl_name).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    snprintf(kctl_name, (((50 as i32)) as u64), ((b"aw_dev_%d_prof\0".as_ptr()) as *const u8), (*((*(aw882xx)).aw_pa)).channel);
    ((*(aw882xx_dev_control).wrapping_offset(((0 as i32)) as isize))).name = ((kctl_name) as *const u8);
    ((*(aw882xx_dev_control).wrapping_offset(((0 as i32)) as isize))).iface = (2 as i32);
    ((*(aw882xx_dev_control).wrapping_offset(((0 as i32)) as isize))).info = Some(aw882xx_profile_info);
    ((*(aw882xx_dev_control).wrapping_offset(((0 as i32)) as isize))).get = Some(aw882xx_profile_get);
    ((*(aw882xx_dev_control).wrapping_offset(((0 as i32)) as isize))).put = Some(aw882xx_profile_set);
    kctl_name = ((devm_kzalloc((*((*(aw882xx)).codec)).dev, (((50 as i32)) as u64), (3264 as u32))) as *mut u8);
    if (!(!(kctl_name).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    snprintf(kctl_name, (((50 as i32)) as u64), ((b"aw_dev_%d_switch\0".as_ptr()) as *const u8), (*((*(aw882xx)).aw_pa)).channel);
    ((*(aw882xx_dev_control).wrapping_offset(((1 as i32)) as isize))).name = ((kctl_name) as *const u8);
    ((*(aw882xx_dev_control).wrapping_offset(((1 as i32)) as isize))).iface = (2 as i32);
    ((*(aw882xx_dev_control).wrapping_offset(((1 as i32)) as isize))).info = Some(aw882xx_switch_info);
    ((*(aw882xx_dev_control).wrapping_offset(((1 as i32)) as isize))).get = Some(aw882xx_switch_get);
    ((*(aw882xx_dev_control).wrapping_offset(((1 as i32)) as isize))).put = Some(aw882xx_switch_set);
    kctl_name = ((devm_kzalloc((*((*(aw882xx)).codec)).dev, (((50 as i32)) as u64), (3264 as u32))) as *mut u8);
    if (!(!(kctl_name).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    snprintf(kctl_name, (((50 as i32)) as u64), ((b"aw_dev_%d_monitor\0".as_ptr()) as *const u8), (*((*(aw882xx)).aw_pa)).channel);
    ((*(aw882xx_dev_control).wrapping_offset(((2 as i32)) as isize))).name = ((kctl_name) as *const u8);
    ((*(aw882xx_dev_control).wrapping_offset(((2 as i32)) as isize))).iface = (2 as i32);
    ((*(aw882xx_dev_control).wrapping_offset(((2 as i32)) as isize))).info = Some(aw882xx_monitor_info);
    ((*(aw882xx_dev_control).wrapping_offset(((2 as i32)) as isize))).get = Some(aw882xx_monitor_get);
    ((*(aw882xx_dev_control).wrapping_offset(((2 as i32)) as isize))).put = Some(aw882xx_monitor_set);
    kctl_name = ((devm_kzalloc((*((*(aw882xx)).codec)).dev, (((50 as i32)) as u64), (3264 as u32))) as *mut u8);
    if (!(!(kctl_name).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    snprintf(kctl_name, (((50 as i32)) as u64), ((b"aw_dev_%d_volume\0".as_ptr()) as *const u8), (*((*(aw882xx)).aw_pa)).channel);
    ((*(aw882xx_dev_control).wrapping_offset(((3 as i32)) as isize))).name = ((kctl_name) as *const u8);
    ((*(aw882xx_dev_control).wrapping_offset(((3 as i32)) as isize))).iface = (2 as i32);
    ((*(aw882xx_dev_control).wrapping_offset(((3 as i32)) as isize))).info = Some(aw882xx_volume_info);
    ((*(aw882xx_dev_control).wrapping_offset(((3 as i32)) as isize))).get = Some(aw882xx_volume_get);
    ((*(aw882xx_dev_control).wrapping_offset(((3 as i32)) as isize))).put = Some(aw882xx_volume_put);
    kctl_name = ((devm_kzalloc((*((*(aw882xx)).codec)).dev, (((50 as i32)) as u64), (3264 as u32))) as *mut u8);
    if (!(!(kctl_name).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    snprintf(kctl_name, (((50 as i32)) as u64), ((b"aw_dev_%d_hal_mon_work\0".as_ptr()) as *const u8), (*((*(aw882xx)).aw_pa)).channel);
    ((*(aw882xx_dev_control).wrapping_offset(((4 as i32)) as isize))).name = ((kctl_name) as *const u8);
    ((*(aw882xx_dev_control).wrapping_offset(((4 as i32)) as isize))).iface = (2 as i32);
    ((*(aw882xx_dev_control).wrapping_offset(((4 as i32)) as isize))).access = (((1 as i32)) as u32);
    ((*(aw882xx_dev_control).wrapping_offset(((4 as i32)) as isize))).info = Some(aw882xx_hal_monitor_work_info);
    ((*(aw882xx_dev_control).wrapping_offset(((4 as i32)) as isize))).get = Some(aw882xx_hal_monitor_work_get);
    kctl_name = ((devm_kzalloc((*((*(aw882xx)).codec)).dev, (((50 as i32)) as u64), (3264 as u32))) as *mut u8);
    if (!(!(kctl_name).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    snprintf(kctl_name, (((50 as i32)) as u64), ((b"aw_dev_%d_offset\0".as_ptr()) as *const u8), (*((*(aw882xx)).aw_pa)).channel);
    ((*(aw882xx_dev_control).wrapping_offset(((5 as i32)) as isize))).name = ((kctl_name) as *const u8);
    ((*(aw882xx_dev_control).wrapping_offset(((5 as i32)) as isize))).iface = (2 as i32);
    ((*(aw882xx_dev_control).wrapping_offset(((5 as i32)) as isize))).info = Some(aw882xx_voltage_offset_info);
    ((*(aw882xx_dev_control).wrapping_offset(((5 as i32)) as isize))).get = Some(aw882xx_voltage_offset_get);
    kctl_name = ((devm_kzalloc((*((*(aw882xx)).codec)).dev, (((50 as i32)) as u64), (3264 as u32))) as *mut u8);
    if (!(!(kctl_name).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    snprintf(kctl_name, (((50 as i32)) as u64), ((b"aw_dev_%d_iv_output\0".as_ptr()) as *const u8), (*((*(aw882xx)).aw_pa)).channel);
    ((*(aw882xx_dev_control).wrapping_offset(((6 as i32)) as isize))).name = ((kctl_name) as *const u8);
    ((*(aw882xx_dev_control).wrapping_offset(((6 as i32)) as isize))).iface = (2 as i32);
    ((*(aw882xx_dev_control).wrapping_offset(((6 as i32)) as isize))).info = Some(aw882xx_iv_output_info);
    ((*(aw882xx_dev_control).wrapping_offset(((6 as i32)) as isize))).put = Some(aw882xx_iv_output_set);
    ((*(aw882xx_dev_control).wrapping_offset(((6 as i32)) as isize))).get = Some(aw882xx_iv_output_get);
    (((aw_componet_codec_ops).add_codec_controls).unwrap_unchecked())((*(aw882xx)).codec, ((aw882xx_dev_control) as *const snd_kcontrol_new), (((7 as i32)) as u32));
    return (0 as i32);
}

// source line 1089
unsafe extern "C" fn aw882xx_request_firmware(mut work: *mut work_struct) {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut aw882xx: *mut aw882xx = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((384 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw882xx) };
    let mut cont: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut aw_cfg: *mut aw_container = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_container);
    (*(aw882xx)).fw_status = (0 as u8);
    ret = request_firmware((((&raw mut (cont))) as *mut *const firmware), ((b"aw882xx_acf.bin\0".as_ptr()) as *const u8), (*(aw882xx)).dev);
    if (((ret) != 0) || ((!(!(cont).is_null())))) {
        (0 as i32);
        if (((((*(aw882xx)).fw_retry_cnt) as i32)) == ((5 as i32))) {
            (*(aw882xx)).fw_retry_cnt = (0 as u8);
        } else {
            { let __lp = ((&raw mut (*(aw882xx)).fw_retry_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            msleep((((1000 as i32)) as u32));
            (0 as i32);
            aw882xx_request_firmware(work);
        }
        return;
    }
    (0 as i32);
    mutex_lock((((&raw mut (g_aw882xx_lock))) as *mut mutex));
    if ((g_awinic_cfg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_container))) {
        aw_cfg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((((*(cont)).size).wrapping_add((4u64))));
    {
    }
} else {
    _res = vzalloc_noprof((((*(cont)).size).wrapping_add((4u64))));
}
_res } }) as *mut aw_container);
        if ((aw_cfg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_container))) {
            release_firmware(cont);
            { {
}
_printk(((b"\x013[Awinic][%s]%s: malloc failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_request_firmware\0".as_ptr()) as *const u8)) };
            mutex_unlock((((&raw mut (g_aw882xx_lock))) as *mut mutex));
            return;
        }
        (*(aw_cfg)).len = (((*(cont)).size) as u32);
        memcpy((((((&raw mut (*(aw_cfg)).data)) as *mut u8)) as *mut core::ffi::c_void), (((*(cont)).data) as *const core::ffi::c_void), (*(cont)).size);
        release_firmware(cont);
        ret = aw882xx_dev_parse_check_acf(aw_cfg);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: Load [%s] failed ....!\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_request_firmware\0".as_ptr()) as *const u8), ((b"aw882xx_acf.bin\0".as_ptr()) as *mut u8)) };
            vfree(((aw_cfg) as *const core::ffi::c_void));
            aw_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_container);
            mutex_unlock((((&raw mut (g_aw882xx_lock))) as *mut mutex));
            return;
        }
        g_awinic_cfg = aw_cfg;
    } else {
        aw_cfg = g_awinic_cfg;
        release_firmware(cont);
        (0 as i32);
    }
    mutex_unlock((((&raw mut (g_aw882xx_lock))) as *mut mutex));
    mutex_lock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
    ret = aw882xx_dev_init((*(aw882xx)).aw_pa, aw_cfg);
    if ((ret) < ((0 as i32))) {
        (0 as i32);
        mutex_unlock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
        return;
    }
    aw882xx_dynamic_create_controls(aw882xx);
    (0 as i32);
    (*(aw882xx)).fw_status = (((1 as i32)) as u8);
    (*(aw882xx)).fw_retry_cnt = (0 as u8);
    mutex_unlock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
}

// source line 1166
unsafe extern "C" fn aw882xx_startup_work(mut work: *mut work_struct) {
    let mut aw882xx: *mut aw882xx = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((120 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw882xx) };
    (0 as i32);
    mutex_lock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
    aw882xx_start_pa(aw882xx);
    mutex_unlock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
}

// source line 1178
unsafe extern "C" fn aw882xx_dc_prot_work(mut work: *mut work_struct) {
    let mut aw882xx: *mut aw882xx = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((296 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw882xx) };
    let mut dc_status: i32 = ((1 as i32)).wrapping_neg();
    let mut dev_status: i32 = aw882xx_dev_status((*(aw882xx)).aw_pa);
    if ((*(aw882xx)).dc_flag) != 0 {
        if (dev_status) != 0 {
            dc_status = aw882xx_dev_dc_status((*(aw882xx)).aw_pa);
            if ((dc_status) > ((0 as i32))) {
                cancel_delayed_work_sync((((&raw mut (*(aw882xx)).start_work)) as *mut delayed_work));
                mutex_lock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
                aw882xx_device_stop((*(aw882xx)).aw_pa);
                mutex_unlock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
            } else {
                queue_delayed_work((*(aw882xx)).work_queue, (((&raw mut (*(aw882xx)).dc_work)) as *mut delayed_work), msecs_to_jiffies((((1000 as i32)) as u32)));
            }
        }
    }
}

// source line 1276
unsafe extern "C" fn aw882xx_interrupt_work(mut work: *mut work_struct) {
    let mut aw882xx: *mut aw882xx = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((208 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut aw882xx) };
    let mut aw_dev: *mut aw_device = (*(aw882xx)).aw_pa;
    let mut reg_value: u32 = (0 as u32);
    aw882xx_i2c_read((*(aw882xx)).i2c, ((((*(aw_dev)).sysst_desc).reg) as u8), (((&raw mut (reg_value))) as *mut u32));
    (0 as i32);
    aw882xx_i2c_read((*(aw882xx)).i2c, ((((*(aw_dev)).int_desc).st_reg) as u8), (((&raw mut (reg_value))) as *mut u32));
    (0 as i32);
    aw882xx_dev_set_intmask((*(aw882xx)).aw_pa, ((1 as i32)) != 0);
}

// source line 1294
unsafe extern "C" fn aw882xx_set_rx_en(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut ctrl_value: u32 = (0 as u32);
    let mut aw_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    (0 as i32);
    aw_dev = (*(aw882xx)).aw_pa;
    ctrl_value = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u32);
    if ((*(aw882xx)).pstream) != 0 {
        ret = aw882xx_dsp_set_afe_module_en((0 as i32), ((ctrl_value) as i32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: dsp_msg error, ret=%d\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_set_rx_en\0".as_ptr()) as *const u8), ret) };
        }
    } else {
        (0 as i32);
    }
    g_algo_rx_en = ctrl_value;
    (0 as i32);
    return (0 as i32);
}

// source line 1324
unsafe extern "C" fn aw882xx_get_rx_en(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut ctrl_value: u32 = (0 as u32);
    let mut aw_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    aw_dev = (*(aw882xx)).aw_pa;
    if ((*(aw882xx)).pstream) != 0 {
        ret = aw882xx_dsp_get_afe_module_en((0 as i32), (((((&raw mut (ctrl_value))) as *mut u32)) as *mut i32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: dsp_msg error, ret=%d\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_get_rx_en\0".as_ptr()) as *const u8), ret) };
        }
        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((ctrl_value) as i64);
    } else {
        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((g_algo_rx_en) as i64);
        (0 as i32);
    }
    (0 as i32);
    return (0 as i32);
}

// source line 1354
unsafe extern "C" fn aw882xx_set_tx_en(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut ctrl_value: u32 = (0 as u32);
    let mut aw_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    (0 as i32);
    aw_dev = (*(aw882xx)).aw_pa;
    ctrl_value = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u32);
    if ((*(aw882xx)).pstream) != 0 {
        ret = aw882xx_dsp_set_afe_module_en((1 as i32), ((ctrl_value) as i32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: dsp_msg error, ret=%d\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_set_tx_en\0".as_ptr()) as *const u8), ret) };
        }
    } else {
        (0 as i32);
    }
    g_algo_tx_en = ctrl_value;
    (0 as i32);
    return (0 as i32);
}

// source line 1384
unsafe extern "C" fn aw882xx_get_tx_en(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut ctrl_value: u32 = (0 as u32);
    let mut aw_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    aw_dev = (*(aw882xx)).aw_pa;
    if ((*(aw882xx)).pstream) != 0 {
        ret = aw882xx_dsp_get_afe_module_en((1 as i32), (((((&raw mut (ctrl_value))) as *mut u32)) as *mut i32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: dsp_msg error, ret=%d\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_get_tx_en\0".as_ptr()) as *const u8), ret) };
            ctrl_value = (0 as u32);
        }
        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((ctrl_value) as i64);
    } else {
        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((g_algo_tx_en) as i64);
        (0 as i32);
    }
    (0 as i32);
    return (0 as i32);
}

// source line 1414
unsafe extern "C" fn aw882xx_set_copp_en(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut ctrl_value: u32 = (0 as u32);
    let mut aw_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    (0 as i32);
    aw_dev = (*(aw882xx)).aw_pa;
    ctrl_value = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u32);
    if ((*(aw882xx)).pstream) != 0 {
        ret = aw882xx_dsp_set_copp_module_en((ctrl_value) != 0);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: dsp_msg error, ret=%d\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_set_copp_en\0".as_ptr()) as *const u8), ret) };
        }
    } else {
        (0 as i32);
    }
    g_algo_copp_en = ctrl_value;
    (0 as i32);
    return (0 as i32);
}

// source line 1445
unsafe extern "C" fn aw882xx_get_copp_en(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((g_algo_copp_en) as i64);
    (0 as i32);
    return (0 as i32);
}

// source line 1459
unsafe extern "C" fn aw882xx_set_spin(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut ctrl_value: u32 = (0 as u32);
    let mut aw_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    (0 as i32);
    aw_dev = (*(aw882xx)).aw_pa;
    ctrl_value = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u32);
    if ((((ctrl_value) as u64)) >= ((4 as u64))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: spin value %d is unsupport\n\0".as_ptr()) as *const u8), dev_name((((*(aw_dev)).dev) as *const device)), ((b"aw882xx_set_spin\0".as_ptr()) as *const u8), ctrl_value) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = aw882xx_spin_value_set(aw_dev, ctrl_value, ((*(aw882xx)).pstream) != 0);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: set spin error, ret = %d\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_set_spin\0".as_ptr()) as *const u8), ret) };
    }
    return ret;
}

// source line 1487
unsafe extern "C" fn aw882xx_get_spin(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut aw_dev: *mut aw_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device);
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    let mut ctrl_value: u32 = (0 as u32);
    aw_dev = (*(aw882xx)).aw_pa;
    ret = aw882xx_spin_value_get(aw_dev, (((&raw mut (ctrl_value))) as *mut u32), ((*(aw882xx)).pstream) != 0);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: get spin failed!, ret = %d\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_get_spin\0".as_ptr()) as *const u8), ret) };
        ctrl_value = (0 as u32);
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((ctrl_value) as i64);
    (0 as i32);
    return (0 as i32);
}

// source line 1510
unsafe extern "C" fn aw882xx_get_fade_in_time(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut time: u32 = 0 as u32;
    aw882xx_dev_get_fade_time((((&raw mut (time))) as *mut u32), ((1 as i32)) != 0);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((time) as i64);
    (0 as i32);
    return (0 as i32);
}

// source line 1523
unsafe extern "C" fn aw882xx_set_fade_in_time(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut mc: *mut soc_mixer_control = (((*(kcontrol)).private_value) as *mut soc_mixer_control);
    if (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) > ((((*(mc)).max) as i64))) {
        (0 as i32);
        return (0 as i32);
    }
    aw882xx_dev_set_fade_time((((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u32), ((1 as i32)) != 0);
    (0 as i32);
    return (0 as i32);
}

// source line 1540
unsafe extern "C" fn aw882xx_get_fade_out_time(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut time: u32 = 0 as u32;
    aw882xx_dev_get_fade_time((((&raw mut (time))) as *mut u32), ((0 as i32)) != 0);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((time) as i64);
    (0 as i32);
    return (0 as i32);
}

// source line 1553
unsafe extern "C" fn aw882xx_set_fade_out_time(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut mc: *mut soc_mixer_control = (((*(kcontrol)).private_value) as *mut soc_mixer_control);
    if (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) > ((((*(mc)).max) as i64))) {
        (0 as i32);
        return (0 as i32);
    }
    aw882xx_dev_set_fade_time((((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u32), ((0 as i32)) != 0);
    (0 as i32);
    return (0 as i32);
}

// source line 1572
unsafe extern "C" fn aw882xx_spksw_gpio_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut aw882xx: *mut aw882xx = ((snd_soc_component_get_drvdata(component)) as *mut aw882xx);
    let mut current_level: i32 = gpio_get_value_cansleep((((*(aw882xx)).spksw_gpio) as u32));
    { {
}
_dev_info((((*(aw882xx)).dev) as *const device), ((b"spksw level cached = %d, actual = %d\n\0".as_ptr()) as *const u8), (*(aw882xx)).spksw_level, current_level);
 };
    if ((current_level) < ((0 as i32))) {
        (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((*(aw882xx)).spksw_level) as u32);
    } else {
        (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((current_level) as u32);
        (*(aw882xx)).spksw_level = current_level;
    }
    return (0 as i32);
}

// source line 1594
unsafe extern "C" fn aw882xx_spksw_gpio_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut aw882xx: *mut aw882xx = ((snd_soc_component_get_drvdata(component)) as *mut aw882xx);
    let mut spksw_gpio: i32 = (((*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    { {
}
_dev_info((((*(aw882xx)).dev) as *const device), ((b"spksw = %d\n\0".as_ptr()) as *const u8), spksw_gpio);
 };
    gpio_set_value_cansleep((((*(aw882xx)).spksw_gpio) as u32), (((!((!((spksw_gpio) != 0))))) as i32));
    return (0 as i32);
}

// source line 1609
unsafe extern "C" fn aw882xx_hal_get_monitor_time(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut time: u32 = 0 as u32;
    let mut codec: *mut snd_soc_component = (((aw_componet_codec_ops).kcontrol_codec).unwrap_unchecked())(kcontrol);
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(codec)) as *mut aw882xx);
    aw882xx_dev_monitor_hal_get_time((*(aw882xx)).aw_pa, (((&raw mut (time))) as *mut u32));
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((time) as i64);
    (0 as i32);
    return (0 as i32);
}

// source line 1626
unsafe extern "C" fn aw882xx_hal_set_monitor_time(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    return (0 as i32);
}

// source line 1660
unsafe extern "C" fn aw882xx_add_codec_controls(mut aw882xx: *mut aw882xx) {
    let mut aw882xx_dev_control: *mut snd_kcontrol_new = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_kcontrol_new);
    let mut kctl_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (0 as i32);
    aw882xx_dev_control = ((devm_kzalloc((*((*(aw882xx)).codec)).dev, (80u64), (3264 as u32))) as *mut snd_kcontrol_new);
    if ((aw882xx_dev_control) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_kcontrol_new))) {
        return;
    }
    kctl_name = ((devm_kzalloc((*((*(aw882xx)).codec)).dev, (((50 as i32)) as u64), (3264 as u32))) as *mut u8);
    if (!(!(kctl_name).is_null())) {
        return;
    }
    snprintf(kctl_name, (((50 as i32)) as u64), ((b"aw_algo_auth\0".as_ptr()) as *const u8));
    ((*(aw882xx_dev_control).wrapping_offset(((0 as i32)) as isize))).name = ((kctl_name) as *const u8);
    ((*(aw882xx_dev_control).wrapping_offset(((0 as i32)) as isize))).iface = (2 as i32);
    ((*(aw882xx_dev_control).wrapping_offset(((0 as i32)) as isize))).access = (((268435504 as i32)) as u32);
    ((*(aw882xx_dev_control).wrapping_offset(((0 as i32)) as isize))).info = Some(aw882xx_algo_auth_info);
    (((*(aw882xx_dev_control).wrapping_offset(((0 as i32)) as isize))).tlv).c = Some(aw882xx_algo_auth_tlv_rw);
    (((aw_componet_codec_ops).add_codec_controls).unwrap_unchecked())((*(aw882xx)).codec, ((aw882xx_dev_control) as *const snd_kcontrol_new), (((1 as i32)) as u32));
    (((aw_componet_codec_ops).add_codec_controls).unwrap_unchecked())((*(aw882xx)).codec, (((((((((((&raw mut (aw882xx_controls))) as *mut [snd_kcontrol_new; 7])) as *mut snd_kcontrol_new)).wrapping_offset(((0 as i32)) as isize))) as *mut snd_kcontrol_new)) as *const snd_kcontrol_new), (((7 as u64)) as u32));
    if ((((*((*(aw882xx)).aw_pa)).spin_desc).aw_spin_kcontrol_st) == ((1 as i32))) {
        (((aw_componet_codec_ops).add_codec_controls).unwrap_unchecked())((*(aw882xx)).codec, (((((((&raw mut (aw882xx_spin_control))) as *mut [snd_kcontrol_new; 1])) as *mut snd_kcontrol_new)) as *const snd_kcontrol_new), (((1 as u64)) as u32));
    }
}

// source line 1702
unsafe extern "C" fn aw882xx_append_i2c_suffix(mut format: *mut u8, mut name: *mut *const u8, mut aw882xx: *mut aw882xx) -> i32 {
    let mut buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut i2cbus: i32 = (*((*((*(aw882xx)).i2c)).adapter)).nr;
    let mut i2caddr: i32 = (((*((*(aw882xx)).i2c)).addr) as i32);
    snprintf((((&raw mut (buf))) as *mut u8), (64u64), ((format) as *const u8), (*(name)), i2cbus, i2caddr);
    (*(name)) = ((aw882xx_devm_kstrdup((*(aw882xx)).dev, (((&raw mut (buf))) as *mut u8))) as *const u8);
    if (!(!((*(name))).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (0 as i32);
    return (0 as i32);
}

// source line 1718
unsafe extern "C" fn aw882xx_append_channel_suffix(mut format: *mut u8, mut name: *mut *const u8, mut aw882xx: *mut aw882xx) -> i32 {
    let mut buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut channel: i32 = (((*((*(aw882xx)).aw_pa)).channel) as i32);
    snprintf((((&raw mut (buf))) as *mut u8), (64u64), ((format) as *const u8), (*(name)), channel);
    (*(name)) = ((aw882xx_devm_kstrdup((*(aw882xx)).dev, (((&raw mut (buf))) as *mut u8))) as *const u8);
    if (!(!((*(name))).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (0 as i32);
    return (0 as i32);
}

// source line 1759
unsafe extern "C" fn aw882xx_add_widgets(mut aw882xx: *mut aw882xx) {
}

// source line 1905
unsafe extern "C" fn aw882xx_load_fw(mut aw882xx: *mut aw882xx) {
    if ((*(aw882xx)).sync_load) != 0 {
        aw882xx_request_firmware((((&raw mut ((*(aw882xx)).fw_work).work)) as *mut work_struct));
    } else {
        queue_delayed_work((*(aw882xx)).work_queue, (((&raw mut (*(aw882xx)).fw_work)) as *mut delayed_work), msecs_to_jiffies((0 as u32)));
    }
}

// source line 1916
unsafe extern "C" fn aw882xx_codec_probe(mut aw_codec: *mut snd_soc_component) -> i32 {
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(aw_codec)) as *mut aw882xx);
    (0 as i32);
    (*(aw882xx)).work_queue = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"aw882xx\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"aw882xx\0".as_ptr()) as *mut u8));
}
_res } };
    if (!(!((*(aw882xx)).work_queue).is_null())) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: create workqueue failed !\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_codec_probe\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*((*(aw882xx)).aw_pa)).work_queue = (*(aw882xx)).work_queue;
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(aw882xx)).start_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(aw882xx)).start_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(aw882xx)).start_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(aw882xx)).start_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(aw882xx_startup_work);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(aw882xx)).start_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(aw882xx)).interrupt_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(aw882xx)).interrupt_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(aw882xx)).interrupt_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(aw882xx)).interrupt_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(aw882xx_interrupt_work);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(aw882xx)).interrupt_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(aw882xx)).dc_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(aw882xx)).dc_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(aw882xx)).dc_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(aw882xx)).dc_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(aw882xx_dc_prot_work);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(aw882xx)).dc_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(aw882xx)).fw_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(aw882xx)).fw_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(aw882xx)).fw_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(aw882xx)).fw_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(aw882xx_request_firmware);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(aw882xx)).fw_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    (*(aw882xx)).codec = aw_codec;
    if (((*((*(aw882xx)).aw_pa)).channel) == ((0 as u32))) {
        aw882xx_add_codec_controls(aw882xx);
    }
    aw882xx_add_widgets(aw882xx);
    aw882xx_load_fw(aw882xx);
    aw882xx_dev_init_cali_re((*(aw882xx)).aw_pa);
    return (0 as i32);
}

// source line 1951
unsafe extern "C" fn aw882xx_codec_remove(mut aw_codec: *mut snd_soc_component) {
    let mut aw882xx: *mut aw882xx = (((((aw_componet_codec_ops).codec_get_drvdata).unwrap_unchecked())(aw_codec)) as *mut aw882xx);
    (0 as i32);
    aw882xx_dev_deinit((*(aw882xx)).aw_pa);
    destroy_workqueue((*(aw882xx)).work_queue);
    (*(aw882xx)).work_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
}

// source line 1974
unsafe extern "C" fn aw882xx_dai_drv_append_suffix(mut aw882xx: *mut aw882xx, mut dai_drv: *mut snd_soc_dai_driver, mut num_dai: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if ((((dai_drv) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_driver)))) && (((num_dai) > ((0 as i32))))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_dai))) { break '__kf_loop_1; }
                if (((*(aw882xx)).rename_flag) == ((((1 as i32)) as u32))) {
                    ret = aw882xx_append_channel_suffix(((b"%s-%d\0".as_ptr()) as *mut u8), (((&raw mut (*(dai_drv)).name)) as *mut *const u8), aw882xx);
                    if ((ret) < ((0 as i32))) {
                        return ret;
                    }
                    ret = aw882xx_append_channel_suffix(((b"%s_%d\0".as_ptr()) as *mut u8), (((&raw mut ((*(dai_drv)).playback).stream_name)) as *mut *const u8), aw882xx);
                    if ((ret) < ((0 as i32))) {
                        return ret;
                    }
                    ret = aw882xx_append_channel_suffix(((b"%s_%d\0".as_ptr()) as *mut u8), (((&raw mut ((*(dai_drv)).capture).stream_name)) as *mut *const u8), aw882xx);
                    if ((ret) < ((0 as i32))) {
                        return ret;
                    }
                    dev_set_name((*(aw882xx)).dev, ((b"%s_%d\0".as_ptr()) as *const u8), ((b"aw882xx_smartpa\0".as_ptr()) as *mut u8), (*((*(aw882xx)).aw_pa)).channel);
                    (0 as i32);
                } else {
                    ret = aw882xx_append_i2c_suffix(((b"%s-%d-%x\0".as_ptr()) as *mut u8), (((&raw mut (*(dai_drv)).name)) as *mut *const u8), aw882xx);
                    if ((ret) < ((0 as i32))) {
                        return ret;
                    }
                    ret = aw882xx_append_i2c_suffix(((b"%s_%d_%x\0".as_ptr()) as *mut u8), (((&raw mut ((*(dai_drv)).playback).stream_name)) as *mut *const u8), aw882xx);
                    if ((ret) < ((0 as i32))) {
                        return ret;
                    }
                    ret = aw882xx_append_i2c_suffix(((b"%s_%d_%x\0".as_ptr()) as *mut u8), (((&raw mut ((*(dai_drv)).capture).stream_name)) as *mut *const u8), aw882xx);
                    if ((ret) < ((0 as i32))) {
                        return ret;
                    }
                }
                (0 as i32);
                (0 as i32);
                (0 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 2098
unsafe extern "C" fn aw_componet_codec_register(mut aw882xx: *mut aw882xx) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut dai_drv: *mut snd_soc_dai_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_driver);
    dai_drv = ((devm_kzalloc((*(aw882xx)).dev, (208u64), (3264 as u32))) as *mut snd_soc_dai_driver);
    if ((dai_drv) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_driver))) {
        return ((12 as i32)).wrapping_neg();
    }
    memcpy(((dai_drv) as *mut core::ffi::c_void), (((((&raw mut (aw882xx_dai))) as *mut snd_soc_dai_driver)) as *const core::ffi::c_void), (208u64));
    aw882xx_dai_drv_append_suffix(aw882xx, dai_drv, (((1 as u64)) as i32));
    ret = (((*((*(aw882xx)).codec_ops)).register_codec).unwrap_unchecked())((*(aw882xx)).dev, (((&raw const (soc_codec_dev_aw882xx))) as *const snd_soc_component_driver), dai_drv, (((1 as u64)) as i32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: failed to register aw882xx: %d\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw_componet_codec_register\0".as_ptr()) as *const u8), ret) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(aw882xx)).rename_flag) == ((((1 as i32)) as u32))) {
        dev_set_name((*(aw882xx)).dev, ((b"%d-00%x\0".as_ptr()) as *const u8), (*((*((*(aw882xx)).i2c)).adapter)).nr, (((*((*(aw882xx)).i2c)).addr) as i32));
        (0 as i32);
    }
    set_smartpa_codec((*(aw882xx)).dev, ((*(dai_drv).wrapping_offset(((0 as i32)) as isize))).name);
    return (0 as i32);
}

// source line 2137
unsafe extern "C" fn aw882xx_parse_gpio_dt(mut aw882xx: *mut aw882xx, mut np: *mut device_node) -> i32 {
    if (!(!(np).is_null())) {
        (*(aw882xx)).reset_gpio = ((1 as i32)).wrapping_neg();
        (*(aw882xx)).irq_gpio = ((1 as i32)).wrapping_neg();
        (*(aw882xx)).spksw_gpio = ((1 as i32)).wrapping_neg();
        return ((22 as i32)).wrapping_neg();
    }
    (*(aw882xx)).reset_gpio = of_get_named_gpio(((np) as *const device_node), ((b"reset-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if (((*(aw882xx)).reset_gpio) < ((0 as i32))) {
        (0 as i32);
    } else {
        (0 as i32);
    }
    (*(aw882xx)).irq_gpio = of_get_named_gpio(((np) as *const device_node), ((b"irq-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if (((*(aw882xx)).irq_gpio) < ((0 as i32))) {
        (0 as i32);
    } else {
        (0 as i32);
    }
    (*(aw882xx)).spksw_gpio = of_get_named_gpio(((np) as *const device_node), ((b"spksw-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if (((*(aw882xx)).spksw_gpio) < ((0 as i32))) {
        (0 as i32);
    } else {
        (0 as i32);
    }
    return (0 as i32);
}

// source line 2169
unsafe extern "C" fn aw882xx_malloc_init(mut i2c: *mut i2c_client) -> *mut aw882xx {
    let mut aw882xx: *mut aw882xx = ((devm_kzalloc((((&raw mut (*(i2c)).dev)) as *mut device), (496u64), (3264 as u32))) as *mut aw882xx);
    if ((aw882xx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw882xx))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw882xx);
    }
    (*(aw882xx)).dev = (((&raw mut (*(i2c)).dev)) as *mut device);
    (*(aw882xx)).i2c = i2c;
    (*(aw882xx)).codec = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    (*(aw882xx)).codec_ops = (((&raw mut (aw_componet_codec_ops))) as *mut aw_componet_codec_ops);
    (*(aw882xx)).fw_status = (0 as u8);
    (*(aw882xx)).fw_retry_cnt = (0 as u8);
    (*(aw882xx)).dbg_en_prof = (((1 as i32)) as u8);
    (*(aw882xx)).allow_pw = (((1 as i32)) as u8);
    (*(aw882xx)).work_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(aw882xx)).lock)) as *mut mutex), ((b"&aw882xx->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*(aw882xx)).aw_pa = ((devm_kzalloc((((&raw mut (*(i2c)).dev)) as *mut device), (1168u64), (3264 as u32))) as *mut aw_device);
    if (((*(aw882xx)).aw_pa) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_device))) {
        devm_kfree((((&raw mut (*(i2c)).dev)) as *mut device), ((aw882xx) as *const core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw882xx);
    }
    ((*((*(aw882xx)).aw_pa)).ops).aw_get_version = Some(aw882xx_get_version);
    ((*((*(aw882xx)).aw_pa)).ops).aw_get_dev_num = Some(aw882xx_get_dev_num);
    ((*((*(aw882xx)).aw_pa)).ops).aw_i2c_read = Some(aw882xx_i2c_read);
    ((*((*(aw882xx)).aw_pa)).ops).aw_i2c_write = Some(aw882xx_i2c_write);
    ((*((*(aw882xx)).aw_pa)).ops).aw_i2c_write_bits = Some(aw882xx_i2c_write_bits);
    (*((*(aw882xx)).aw_pa)).dev = (((&raw mut (*(i2c)).dev)) as *mut device);
    (*((*(aw882xx)).aw_pa)).i2c = i2c;
    return aw882xx;
}

// source line 2207
unsafe extern "C" fn aw882xx_gpio_request(mut aw882xx: *mut aw882xx) -> i32 {
    let mut ret: i32 = (0 as i32);
    if gpio_is_valid((*(aw882xx)).reset_gpio) {
        ret = devm_gpio_request_one((*(aw882xx)).dev, (((*(aw882xx)).reset_gpio) as u32), (0 as u64), ((b"aw882xx_rst\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: rst request failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_gpio_request\0".as_ptr()) as *const u8)) };
            return ret;
        }
    }
    if gpio_is_valid((*(aw882xx)).irq_gpio) {
        ret = devm_gpio_request_one((*(aw882xx)).dev, (((*(aw882xx)).irq_gpio) as u32), (((1 as i32)) as u64), ((b"aw882xx_int\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: int request failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_gpio_request\0".as_ptr()) as *const u8)) };
            return ret;
        }
    }
    if gpio_is_valid((*(aw882xx)).spksw_gpio) {
        ret = devm_gpio_request_one((*(aw882xx)).dev, (((*(aw882xx)).spksw_gpio) as u32), (0 as u64), ((b"aw882xx_spksw\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: spksw request failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_gpio_request\0".as_ptr()) as *const u8)) };
            return ret;
        }
    }
    return (0 as i32);
}

// source line 2242
unsafe extern "C" fn aw882xx_parse_rename_flag_dt(mut aw882xx: *mut aw882xx) {
    let mut ret: i32 = 0 as i32;
    let mut rename_enable: u32 = (0 as u32);
    let mut np: *mut device_node = (*((*(aw882xx)).dev)).of_node;
    ret = of_property_read_u32(((np) as *const device_node), ((b"rename-flag\0".as_ptr()) as *const u8), (((&raw mut (rename_enable))) as *mut u32));
    if (ret) != 0 {
        (0 as i32);
    } else {
        (0 as i32);
    }
    (*(aw882xx)).rename_flag = rename_enable;
}

// source line 2258
unsafe extern "C" fn aw882xx_parse_sync_load_dt(mut aw882xx: *mut aw882xx) {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut sync_load: i32 = (0 as i32);
    let mut np: *mut device_node = (*((*(aw882xx)).dev)).of_node;
    ret = of_property_read_u32(((np) as *const device_node), ((b"sync-load\0".as_ptr()) as *const u8), (((((&raw mut (sync_load))) as *mut i32)) as *mut u32));
    if ((ret) < ((0 as i32))) {
        (0 as i32);
        sync_load = (0 as i32);
    } else {
        (0 as i32);
    }
    (*(aw882xx)).sync_load = ((sync_load) as u8);
}

// source line 2276
unsafe extern "C" fn aw882xx_parse_dt(mut dev: *mut device, mut aw882xx: *mut aw882xx, mut np: *mut device_node) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dc_enable: i32 = (0 as i32);
    let mut sync_enable: i32 = (0 as i32);
    ret = aw882xx_parse_gpio_dt(aw882xx, np);
    if (ret) != 0 {
        return ret;
    }
    ret = of_property_read_u32(((np) as *const device_node), ((b"dc-flag\0".as_ptr()) as *const u8), (((((&raw mut (dc_enable))) as *mut i32)) as *mut u32));
    if (ret) != 0 {
        dc_enable = (0 as i32);
        (0 as i32);
    } else {
        (0 as i32);
    }
    (*(aw882xx)).dc_flag = ((dc_enable) as u8);
    ret = of_property_read_u32(((np) as *const device_node), ((b"sync-flag\0".as_ptr()) as *const u8), (((((&raw mut (sync_enable))) as *mut i32)) as *mut u32));
    if ((ret) < ((0 as i32))) {
        (0 as i32);
        sync_enable = (0 as i32);
    } else {
        (0 as i32);
    }
    (*(aw882xx)).phase_sync = ((sync_enable) as u8);
    aw882xx_parse_rename_flag_dt(aw882xx);
    aw882xx_parse_sync_load_dt(aw882xx);
    return (0 as i32);
}

// source line 2315
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aw882xx_hw_reset(mut aw882xx: *mut aw882xx) -> i32 {
    (0 as i32);
    if gpio_is_valid((*(aw882xx)).reset_gpio) {
        gpio_set_value_cansleep((((*(aw882xx)).reset_gpio) as u32), (0 as i32));
        udelay((((1000 as i32)) as u64));
        gpio_set_value_cansleep((((*(aw882xx)).reset_gpio) as u32), (1 as i32));
        udelay((((2000 as i32)) as u64));
    } else {
        (0 as i32);
    }
    return (0 as i32);
}

// source line 2330
unsafe extern "C" fn aw882xx_read_chipid(mut aw882xx: *mut aw882xx) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut cnt: u32 = (0 as u32);
    let mut reg_value: u32 = (0 as u32);
    '__kf_loop_1: while ((cnt) < ((((5 as i32)) as u32))) {
        ret = aw882xx_i2c_read((*(aw882xx)).i2c, (0 as u8), (((&raw mut (reg_value))) as *mut u32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: failed to read REG_ID: %d\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_read_chipid\0".as_ptr()) as *const u8), ret) };
            return ((5 as i32)).wrapping_neg();
        }
        match ((reg_value) as i128) {
            6226 => '__kf_sw_2: {
                {
                    (0 as i32);
                    (*((*(aw882xx)).aw_pa)).chip_id = reg_value;
                    return (0 as i32);
                }
            },
            8211 => '__kf_sw_2: {
                {
                    (0 as i32);
                    (*((*(aw882xx)).aw_pa)).chip_id = reg_value;
                    return (0 as i32);
                }
            },
            8242 => '__kf_sw_2: {
                {
                    (0 as i32);
                    (*((*(aw882xx)).aw_pa)).chip_id = reg_value;
                    return (0 as i32);
                }
            },
            8277 => '__kf_sw_2: {
                {
                    (0 as i32);
                    (*((*(aw882xx)).aw_pa)).chip_id = reg_value;
                    return (0 as i32);
                }
            },
            8305 => '__kf_sw_2: {
                {
                    (0 as i32);
                    (*((*(aw882xx)).aw_pa)).chip_id = reg_value;
                    return (0 as i32);
                }
            },
            8467 => '__kf_sw_2: {
                {
                    (0 as i32);
                    (*((*(aw882xx)).aw_pa)).chip_id = reg_value;
                    return (0 as i32);
                }
            },
            8470 => '__kf_sw_2: {
                {
                    (0 as i32);
                    (*((*(aw882xx)).aw_pa)).chip_id = reg_value;
                    return (0 as i32);
                }
            },
            8968 => '__kf_sw_2: {
                {
                    (0 as i32);
                    (*((*(aw882xx)).aw_pa)).chip_id = reg_value;
                    return (0 as i32);
                }
            },
            _ => '__kf_sw_2: {
                (0 as i32);
                break '__kf_sw_2;
            },
        }
        { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
        msleep((((5 as i32)) as u32));
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 2399
unsafe extern "C" fn aw882xx_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut aw882xx: *mut aw882xx = ((data) as *mut aw882xx);
    if (!(!(aw882xx).is_null())) {
        { {
}
_printk(((b"\x013[Awinic]%s: pointer is NULL\n\0".as_ptr()) as *const u8), ((b"aw882xx_irq\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    (0 as i32);
    aw882xx_dev_set_intmask((*(aw882xx)).aw_pa, ((0 as i32)) != 0);
    if !((*(aw882xx)).work_queue).is_null() {
        queue_delayed_work((*(aw882xx)).work_queue, (((&raw mut (*(aw882xx)).interrupt_work)) as *mut delayed_work), (0 as u64));
    }
    return (((1 as i32)) as u32);
}

// source line 2420
unsafe extern "C" fn aw882xx_interrupt_init(mut aw882xx: *mut aw882xx) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut irq_flags: i32 = 0 as i32;
    if gpio_is_valid((*(aw882xx)).irq_gpio) {
        irq_flags = (8194 as i32);
        ret = devm_request_threaded_irq((*(aw882xx)).dev, ((gpio_to_irq((((*(aw882xx)).irq_gpio) as u32))) as u32), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), Some(aw882xx_irq), ((irq_flags) as u64), ((b"aw882xx\0".as_ptr()) as *const u8), ((aw882xx) as *mut core::ffi::c_void));
        if ((ret) != ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: Failed to request IRQ %d: %d\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_interrupt_init\0".as_ptr()) as *const u8), gpio_to_irq((((*(aw882xx)).irq_gpio) as u32)), ret) };
            return ret;
        }
    } else {
        (0 as i32);
    }
    return (0 as i32);
}

// source line 2444
unsafe extern "C" fn reg_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut databuf: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    if ((sscanf(buf, ((b"%x %x\0".as_ptr()) as *const u8), (((((((&raw mut (databuf))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (databuf))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32))) == ((2 as i32))) {
        aw882xx_i2c_write((*(aw882xx)).i2c, (((*((((&raw mut (databuf))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8), (*((((&raw mut (databuf))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    }
    return ((count) as i64);
}

// source line 2456
unsafe extern "C" fn reg_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut len: i64 = (0 as i64);
    let mut i: u8 = (0 as u8);
    let mut reg_val: u32 = (0 as u32);
    let mut reg_num: i32 = (*((*(aw882xx)).aw_pa)).reg_num;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (reg_num))) { break '__kf_loop_1; }
            aw882xx_i2c_read((*(aw882xx)).i2c, i, (((&raw mut (reg_val))) as *mut u32));
            { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"reg:0x%02x=0x%04x\n\0".as_ptr()) as *const u8), ((i) as i32), reg_val)) as i64)); len = __nv; __nv };
        }
    }
    return len;
}

// source line 2474
unsafe extern "C" fn rw_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut databuf: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    if ((sscanf(buf, ((b"%x %x\0".as_ptr()) as *const u8), (((((((&raw mut (databuf))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (databuf))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32))) == ((2 as i32))) {
        (*(aw882xx)).rw_reg_addr = (((*((((&raw mut (databuf))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8);
        aw882xx_i2c_write((*(aw882xx)).i2c, (((*((((&raw mut (databuf))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8), (*((((&raw mut (databuf))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    } else {
        if ((kstrtouint(buf, (((16 as i32)) as u32), (((((((&raw mut (databuf))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32))) == ((0 as i32))) {
            (*(aw882xx)).rw_reg_addr = (((*((((&raw mut (databuf))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8);
        }
    }
    return ((count) as i64);
}

// source line 2491
unsafe extern "C" fn rw_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut len: i64 = (0 as i64);
    let mut reg_val: u32 = (0 as u32);
    aw882xx_i2c_read((*(aw882xx)).i2c, (*(aw882xx)).rw_reg_addr, (((&raw mut (reg_val))) as *mut u32));
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"reg:0x%02x=0x%04x\n\0".as_ptr()) as *const u8), (((*(aw882xx)).rw_reg_addr) as i32), reg_val)) as i64)); len = __nv; __nv };
    return len;
}

// source line 2505
unsafe extern "C" fn aw882xx_awrw_write(mut aw882xx: *mut aw882xx, mut buf: *const u8, mut count: u64) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut data_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut str_len: i32 = 0 as i32;
    let mut data_len: i32 = 0 as i32;
    let mut temp_data: i32 = 0 as i32;
    let mut reg_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut packet: *mut aw882xx_i2c_packet = (((&raw mut (*(aw882xx)).i2c_packet)) as *mut aw882xx_i2c_packet);
    (0 as i32);
    data_len = (((((((2 as i32)) as u32)).wrapping_mul((*(packet)).reg_num))) as i32);
    str_len = ((((((count).wrapping_sub((((24 as i32)) as u64)))).wrapping_sub((((1 as i32)) as u64)))) as i32);
    if ((((((data_len).wrapping_mul((5 as i32)))).wrapping_sub((1 as i32)))) > (str_len)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: data_str_len [%d], requeset len [%d]\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_awrw_write\0".as_ptr()) as *const u8), str_len, ((((data_len).wrapping_mul((5 as i32)))).wrapping_sub((1 as i32)))) };
        return ((22 as i32)).wrapping_neg();
    }
    data_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((data_len).wrapping_add((1 as i32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((data_len).wrapping_add((1 as i32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((data_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(data_buf).wrapping_offset(((0 as i32)) as isize)) = (((*(packet)).reg_addr) as u8);
    reg_data = (data_buf).wrapping_offset(((1 as i32)) as isize);
    (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (data_len))) { break '__kf_loop_1; }
            if ((sscanf((((buf).wrapping_offset(((24 as i32)) as isize)).wrapping_offset(((1 as i32)) as isize)).wrapping_offset((((i).wrapping_mul((5 as i32)))) as isize), ((b"0x%02x\0".as_ptr()) as *const u8), (((&raw mut (temp_data))) as *mut i32))) == ((1 as i32))) {
                (*(reg_data).wrapping_offset((i) as isize)) = ((temp_data) as u8);
                (0 as i32);
            } else {
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    ret = i2c_master_send((((*(aw882xx)).i2c) as *const i2c_client), ((data_buf) as *const u8), ((data_len).wrapping_add((1 as i32))));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: write failed\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_awrw_write\0".as_ptr()) as *const u8)) };
        kfree(((data_buf) as *const core::ffi::c_void));
        data_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        return ((14 as i32)).wrapping_neg();
    }
    kfree(((data_buf) as *const core::ffi::c_void));
    data_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (0 as i32);
    return (0 as i32);
}

// source line 2562
unsafe extern "C" fn aw882xx_awrw_data_check(mut aw882xx: *mut aw882xx, mut data: *mut i32) -> i32 {
    let mut reg_num_max: i32 = (*((*(aw882xx)).aw_pa)).reg_num;
    if (((((*(data).wrapping_offset(((1 as i32)) as isize))) != ((1 as i32)))) || ((((*(data).wrapping_offset(((2 as i32)) as isize))) != ((2 as i32))))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: addr_bytes [%d] or data_bytes [%d] unsupport\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_awrw_data_check\0".as_ptr()) as *const u8), (*(data).wrapping_offset(((1 as i32)) as isize)), (*(data).wrapping_offset(((2 as i32)) as isize))) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(data).wrapping_offset(((4 as i32)) as isize))) >= (reg_num_max)) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: reg_addr[%d] > reg_max[%d]\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_awrw_data_check\0".as_ptr()) as *const u8), (*(data).wrapping_offset(((4 as i32)) as isize)), reg_num_max) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2585
unsafe extern "C" fn aw882xx_awrw_parse_buf(mut aw882xx: *mut aw882xx, mut buf: *const u8, mut count: u64) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut data: [i32; 5] = { let mut __init: [i32; 5] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    let mut packet: *mut aw882xx_i2c_packet = (((&raw mut (*(aw882xx)).i2c_packet)) as *mut aw882xx_i2c_packet);
    if ((sscanf(buf, ((b"0x%02x 0x%02x 0x%02x 0x%02x 0x%02x\0".as_ptr()) as *const u8), (((((((&raw mut (data))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as *mut i32), (((((((&raw mut (data))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as *mut i32), (((((((&raw mut (data))) as *mut i32)).wrapping_offset(((2 as i32)) as isize))) as *mut i32), (((((((&raw mut (data))) as *mut i32)).wrapping_offset(((3 as i32)) as isize))) as *mut i32), (((((((&raw mut (data))) as *mut i32)).wrapping_offset(((4 as i32)) as isize))) as *mut i32))) == ((5 as i32))) {
        ret = aw882xx_awrw_data_check(aw882xx, (((&raw mut (data))) as *mut i32));
        if ((ret) < ((0 as i32))) {
            return ret;
        }
        (*(packet)).reg_addr = (((*((((&raw mut (data))) as *mut i32)).wrapping_offset(((4 as i32)) as isize))) as u32);
        (*(packet)).reg_num = (((*((((&raw mut (data))) as *mut i32)).wrapping_offset(((3 as i32)) as isize))) as u32);
        match (((*((((&raw mut (data))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as i128) {
            0 => '__kf_sw_1: {
                return aw882xx_awrw_write(aw882xx, buf, count);
            },
            1 => '__kf_sw_1: {
                (*(packet)).status = (((1 as i32)) as u8);
                (0 as i32);
                return (0 as i32);
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013[Awinic][%s]%s: please check str format, unsupport flag %d\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_awrw_parse_buf\0".as_ptr()) as *const u8), (*((((&raw mut (data))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) };
                return ((22 as i32)).wrapping_neg();
            },
        }
    }
    { {
}
_printk(((b"\x013[Awinic][%s]%s: can not parse string\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_awrw_parse_buf\0".as_ptr()) as *const u8)) };
    return ((22 as i32)).wrapping_neg();
}

// source line 2625
unsafe extern "C" fn awrw_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    if ((count) < ((((24 as i32)) as u64))) {
        { {
}
_printk(((b"\x013[Awinic][%s]%s: data count too smaller, please check write format\n\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)), ((b"awrw_store\0".as_ptr()) as *const u8)) };
        { {
}
_printk(((b"\x013[Awinic][%s]%s: string %s\n\0".as_ptr()) as *const u8), dev_name(((dev) as *const device)), ((b"awrw_store\0".as_ptr()) as *const u8), buf) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = aw882xx_awrw_parse_buf(aw882xx, buf, count);
    if (ret) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return ((count) as i64);
}

// source line 2645
unsafe extern "C" fn awrw_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut aw882xx: *mut aw882xx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw882xx);
    let mut packet: *mut aw882xx_i2c_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw882xx_i2c_packet);
    let mut data_len: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut reg_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
        packet = (((&raw mut (*(aw882xx)).i2c_packet)) as *mut aw882xx_i2c_packet);
        len = (0 as i32);
        reg_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        if (((((*(packet)).status) as i32)) != ((1 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: please write read cmd first\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"awrw_show\0".as_ptr()) as *const u8)) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        data_len = (((((((2 as i32)) as u32)).wrapping_mul((*(packet)).reg_num))) as i32);
        reg_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((data_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((data_len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if ((reg_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        ret = aw882xx_i2c_reads((*(aw882xx)).i2c, (((*(packet)).reg_addr) as u8), reg_data, ((data_len) as u32));
        if ((ret) < ((0 as i32))) {
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (data_len))) { break '__kf_loop_1; }
                { let __old = len; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"0x%02x,\0".as_ptr()) as *const u8), (((*(reg_data).wrapping_offset((i) as isize))) as i32))); len = __nv; __nv };
                (0 as i32);
            }
        }
        ret = len;
    } // label: exit
    kfree(((reg_data) as *const core::ffi::c_void));
    reg_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(packet)).status = (0 as u8);
    return ((ret) as i64);
    0 as i64
}

// source line 2690
unsafe extern "C" fn drv_ver_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut len: i64 = (0 as i64);
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"driver_ver: %s\n\0".as_ptr()) as *const u8), ((b"v2.0.0\0".as_ptr()) as *mut u8))) as i64)); len = __nv; __nv };
    return len;
}

// source line 2701
unsafe extern "C" fn dsp_re_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut len: i64 = (0 as i64);
    let mut cali_re: i32 = 0 as i32;
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    ret = aw882xx_dev_get_cali_re((*(aw882xx)).aw_pa, (((&raw mut (cali_re))) as *mut i32));
    if (ret) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"read dsp_re failed!\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
        return len;
    }
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"%d\n\0".as_ptr()) as *const u8), cali_re)) as i64)); len = __nv; __nv };
    return len;
}

// source line 2721
unsafe extern "C" fn fade_step_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut databuf: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    if ((kstrtouint(buf, (((10 as i32)) as u32), (((((((&raw mut (databuf))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32))) == ((0 as i32))) {
        if (((*((((&raw mut (databuf))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) > (((((*((*(aw882xx)).aw_pa)).volume_desc).mute_volume) as u32))) {
            (0 as i32);
            return ((count) as i64);
        }
        aw882xx_dev_set_fade_vol_step((*(aw882xx)).aw_pa, (*((((&raw mut (databuf))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
    }
    (0 as i32);
    return ((count) as i64);
}

// source line 2742
unsafe extern "C" fn fade_step_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut len: i64 = (0 as i64);
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"step: %d\n\0".as_ptr()) as *const u8), aw882xx_dev_get_fade_vol_step((*(aw882xx)).aw_pa))) as i64)); len = __nv; __nv };
    return len;
}

// source line 2754
unsafe extern "C" fn dbg_prof_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut databuf: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    if ((kstrtouint(buf, (((10 as i32)) as u32), (((((((&raw mut (databuf))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32))) == ((0 as i32))) {
        if ((*((((&raw mut (databuf))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
            (*(aw882xx)).dbg_en_prof = (((1 as i32)) as u8);
        } else {
            (*(aw882xx)).dbg_en_prof = (0 as u8);
        }
    }
    (0 as i32);
    return ((count) as i64);
}

// source line 2772
unsafe extern "C" fn dbg_prof_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut len: i64 = (0 as i64);
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b" %d\n\0".as_ptr()) as *const u8), (((*(aw882xx)).dbg_en_prof) as i32))) as i64)); len = __nv; __nv };
    return len;
}

// source line 2784
unsafe extern "C" fn phase_sync_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut flag: u32 = (0 as u32);
    ret = kstrtouint(buf, (((10 as i32)) as u32), (((&raw mut (flag))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        return ((ret) as i64);
    }
    flag = (((if ((flag) == ((0 as u32))) { (0 as i32) } else { (1 as i32) })) as u32);
    (0 as i32);
    (*(aw882xx)).phase_sync = ((flag) as u8);
    return ((count) as i64);
}

// source line 2805
unsafe extern "C" fn phase_sync_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut len: i64 = (0 as i64);
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"sync flag : %d\n\0".as_ptr()) as *const u8), (((*(aw882xx)).phase_sync) as i32))) as i64)); len = __nv; __nv };
    return len;
}

// source line 2817
unsafe extern "C" fn print_dbg_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    ret = kstrtouint(buf, (0 as u32), (((&raw mut (g_print_dbg))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        return ((ret) as i64);
    }
    g_print_dbg = (((if ((g_print_dbg) == ((0 as u32))) { (0 as i32) } else { (1 as i32) })) as u32);
    (0 as i32);
    return ((count) as i64);
}

// source line 2835
unsafe extern "C" fn print_dbg_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut len: i64 = (0 as i64);
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"g_print_dbg : %d\n\0".as_ptr()) as *const u8), g_print_dbg)) as i64)); len = __nv; __nv };
    return len;
}

// source line 2846
unsafe extern "C" fn algo_ver_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut len: i64 = (0 as i64);
    let mut algo_ver_buf: [u8; 80] = { let mut __init: [u8; 80] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    ret = aw882xx_dsp_algo_ver((*(aw882xx)).aw_pa, (((&raw mut (algo_ver_buf))) as *mut u8));
    if ((ret) < ((0 as i32))) {
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"read algo version failed!\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
        return len;
    }
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (algo_ver_buf))) as *mut u8))) as i64)); len = __nv; __nv };
    return len;
}

// source line 2865
unsafe extern "C" fn vol_offset_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    let mut databuf: [i32; 2] = { let mut __init: [i32; 2] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    if ((sscanf(buf, ((b"%d %d\0".as_ptr()) as *const u8), (((((((&raw mut (databuf))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as *mut i32), (((((((&raw mut (databuf))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as *mut i32))) == ((2 as i32))) {
        if ((*((((&raw mut (databuf))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
            aw882xx_dsp_write_vol_offset((*(aw882xx)).aw_pa, (*((((&raw mut (databuf))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)));
        }
        (*((*(aw882xx)).aw_pa)).voltage_offset_debug = (*((((&raw mut (databuf))) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
        (*((*(aw882xx)).aw_pa)).voltage_offset = (*((((&raw mut (databuf))) as *mut i32)).wrapping_offset(((1 as i32)) as isize));
    }
    (0 as i32);
    return ((count) as i64);
}

// source line 2887
unsafe extern "C" fn vol_offset_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut len: i64 = (0 as i64);
    let mut offset: i32 = (0 as i32);
    let mut aw882xx: *mut aw882xx = ((dev_get_drvdata(((dev) as *const device))) as *mut aw882xx);
    aw882xx_dsp_read_vol_offset((*(aw882xx)).aw_pa, (((&raw mut (offset))) as *mut i32));
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((4096 as u64)).wrapping_sub(((len) as u64))), ((b"voltage offset: %d\n\0".as_ptr()) as *const u8), offset)) as i64)); len = __nv; __nv };
    return len;
}

// source line 2928
unsafe extern "C" fn aw882xx_i2c_probe(mut i2c: *mut i2c_client) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut aw882xx: *mut aw882xx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw882xx);
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    '__lbl_err_sysfs: {
        aw882xx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw882xx);
        np = ((*(i2c)).dev).of_node;
        (0 as i32);
        if (!(check_smartpa_type(((b"aw882xx\0".as_ptr()) as *const u8)))) {
            (0 as i32);
            return ((19 as i32)).wrapping_neg();
        }
        if (!(i2c_check_functionality((*(i2c)).adapter, (((1 as i32)) as u32)))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: check_functionality failed\n\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(i2c)).dev)) as *mut device)) as *const device)), ((b"aw882xx_i2c_probe\0".as_ptr()) as *const u8)) };
            return ((5 as i32)).wrapping_neg();
        }
        aw882xx = aw882xx_malloc_init(i2c);
        if ((aw882xx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut aw882xx))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: malloc aw882xx failed\n\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(i2c)).dev)) as *mut device)) as *const device)), ((b"aw882xx_i2c_probe\0".as_ptr()) as *const u8)) };
            return ((12 as i32)).wrapping_neg();
        }
        i2c_set_clientdata(i2c, ((aw882xx) as *mut core::ffi::c_void));
        ret = aw882xx_parse_dt((((&raw mut (*(i2c)).dev)) as *mut device), aw882xx, np);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: failed to parse device tree node\n\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(i2c)).dev)) as *mut device)) as *const device)), ((b"aw882xx_i2c_probe\0".as_ptr()) as *const u8)) };
            return ret;
        }
        ret = aw882xx_gpio_request(aw882xx);
        if ((ret) == (((16 as i32)).wrapping_neg())) {
            return ((517 as i32)).wrapping_neg();
        }
        aw882xx_hw_reset(aw882xx);
        ret = aw882xx_read_chipid(aw882xx);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: aw882xx_read_chipid failed ret=%d\n\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(i2c)).dev)) as *mut device)) as *const device)), ((b"aw882xx_i2c_probe\0".as_ptr()) as *const u8), ret) };
            return ret;
        }
        set_smartpa_type(((b"aw882xx\0".as_ptr()) as *const u8), (((8u64)) as u32));
        ret = aw882xx_init((*(aw882xx)).aw_pa);
        if (ret) != 0 {
            return ret;
        }
        aw882xx_interrupt_init(aw882xx);
        ret = aw_componet_codec_register(aw882xx);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: codec register failde\n\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(i2c)).dev)) as *mut device)) as *const device)), ((b"aw882xx_i2c_probe\0".as_ptr()) as *const u8)) };
            return ret;
        }
        ret = sysfs_create_group((((&raw mut ((*(i2c)).dev).kobj)) as *mut kobject), (((((&raw mut (aw882xx_attribute_group))) as *mut attribute_group)) as *const attribute_group));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[Awinic][%s]%s: error creating sysfs attr files\n\0".as_ptr()) as *const u8), dev_name((((*(aw882xx)).dev) as *const device)), ((b"aw882xx_i2c_probe\0".as_ptr()) as *const u8)) };
            break '__lbl_err_sysfs;
        }
        dev_set_drvdata((((&raw mut (*(i2c)).dev)) as *mut device), ((aw882xx) as *mut core::ffi::c_void));
        ((*(aw882xx)).i2c_packet).status = (0 as u8);
        ((*(aw882xx)).i2c_packet).reg_num = (0 as u32);
        ((*(aw882xx)).i2c_packet).reg_addr = (((255 as i32)) as u32);
        ((*(aw882xx)).i2c_packet).reg_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        mutex_lock((((&raw mut (g_aw882xx_lock))) as *mut mutex));
        { let __old = g_aw882xx_dev_cnt; let __nv = (__old).wrapping_add(1); g_aw882xx_dev_cnt = __nv; __old };
        mutex_unlock((((&raw mut (g_aw882xx_lock))) as *mut mutex));
        (0 as i32);
        return ret;
    } // label: err_sysfs
    (((aw_componet_codec_ops).unregister_codec).unwrap_unchecked())((((&raw mut (*(i2c)).dev)) as *mut device));
    return ret;
    0 as i32
}

// source line 3058
unsafe extern "C" fn aw882xx_i2c_remove(mut i2c: *mut i2c_client) {
    let mut aw882xx: *mut aw882xx = ((i2c_get_clientdata(((i2c) as *const i2c_client))) as *mut aw882xx);
    (0 as i32);
    if (gpio_to_irq((((*(aw882xx)).irq_gpio) as u32))) != 0 {
        devm_free_irq((((&raw mut (*(i2c)).dev)) as *mut device), ((gpio_to_irq((((*(aw882xx)).irq_gpio) as u32))) as u32), ((aw882xx) as *mut core::ffi::c_void));
    }
    if gpio_is_valid((*(aw882xx)).irq_gpio) {
        gpio_free((((*(aw882xx)).irq_gpio) as u32));
    }
    if gpio_is_valid((*(aw882xx)).reset_gpio) {
        gpio_free((((*(aw882xx)).reset_gpio) as u32));
    }
    if gpio_is_valid((*(aw882xx)).spksw_gpio) {
        gpio_free((((*(aw882xx)).spksw_gpio) as u32));
    }
    sysfs_remove_group((((&raw mut ((*(i2c)).dev).kobj)) as *mut kobject), (((((&raw mut (aw882xx_attribute_group))) as *mut attribute_group)) as *const attribute_group));
    aw882xx_dev_remove((*(aw882xx)).aw_pa);
    (((*((*(aw882xx)).codec_ops)).unregister_codec).unwrap_unchecked())((((&raw mut (*(i2c)).dev)) as *mut device));
    mutex_lock((((&raw mut (g_aw882xx_lock))) as *mut mutex));
    { let __old = g_aw882xx_dev_cnt; let __nv = (__old).wrapping_sub(1); g_aw882xx_dev_cnt = __nv; __old };
    if ((g_aw882xx_dev_cnt) == ((0 as u32))) {
        if !(g_awinic_cfg).is_null() {
            vfree(((g_awinic_cfg) as *const core::ffi::c_void));
            g_awinic_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut aw_container);
        }
    }
    mutex_unlock((((&raw mut (g_aw882xx_lock))) as *mut mutex));
}

// source line 3106
unsafe extern "C" fn aw882xx_i2c_shutdown(mut i2c: *mut i2c_client) {
    let mut aw882xx: *mut aw882xx = ((i2c_get_clientdata(((i2c) as *const i2c_client))) as *mut aw882xx);
    (0 as i32);
    mutex_lock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
    aw882xx_device_stop((*(aw882xx)).aw_pa);
    mutex_unlock((((&raw mut (*(aw882xx)).lock)) as *mut mutex));
}

// source line 3138
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn aw882xx_i2c_init() -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    (0 as i32);
    ret = i2c_register_driver((((&raw mut (__this_module))) as *mut module), (((&raw mut (aw882xx_i2c_driver))) as *mut i2c_driver));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[Awinic]%s: fail to add aw882xx device into i2c\n\0".as_ptr()) as *const u8), ((b"aw882xx_i2c_init\0".as_ptr()) as *const u8)) };
    }
    return ret;
}

// source line 3152
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn aw882xx_i2c_exit() {
    i2c_del_driver((((&raw mut (aw882xx_i2c_driver))) as *mut i2c_driver));
}

// source line 3158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mievent_report(mut eventid: u32, mut value: *const u8, mut dev: *mut device) -> i32 {
    let mut mievent: *mut misight_mievent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut misight_mievent);
    let mut i2c_info: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    sprintf((((&raw mut (i2c_info))) as *mut u8), ((b"%s\0".as_ptr()) as *const u8), ((*(dev)).kobj).name);
    { {
}
_dev_info(((dev) as *const device), ((b"%s: reg = %s, KeyWord = %s DFS report\n\0".as_ptr()) as *const u8), ((b"mievent_report\0".as_ptr()) as *const u8), (((&raw mut (i2c_info))) as *mut u8), value);
 };
    mievent = cdev_tevent_alloc(eventid);
    cdev_tevent_add_str(mievent, ((b"I2cAddress\0".as_ptr()) as *const u8), (((((&raw mut (i2c_info))) as *mut u8)) as *const u8));
    cdev_tevent_add_str(mievent, ((b"Keyword\0".as_ptr()) as *const u8), value);
    cdev_tevent_write(mievent);
    cdev_tevent_destroy(mievent);
    return (0 as i32);
}

