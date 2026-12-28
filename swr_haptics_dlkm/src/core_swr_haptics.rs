// ===========================================================================
// LAYER 1: Module Core Logic — swr_haptics
// Source: qcom/opensource/audio-kernel/asoc/codecs/swr-haptics.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut swr_hap_reg_defaults: [reg_default; 9] = unsafe { { let mut __init: [reg_default; 9] = core::mem::zeroed();
__init[0].reg = (((12296 as i32)) as u32);
__init[0].def = (((1 as i32)) as u32);
__init[1].reg = (((12297 as i32)) as u32);
__init[1].def = (((8 as i32)) as u32);
__init[2].reg = (((12298 as i32)) as u32);
__init[2].def = (((1 as i32)) as u32);
__init[3].reg = (((12299 as i32)) as u32);
__init[3].def = (0 as u32);
__init[4].reg = (((12300 as i32)) as u32);
__init[4].def = (0 as u32);
__init[5].reg = (((12301 as i32)) as u32);
__init[5].def = (0 as u32);
__init[6].reg = (((12416 as i32)) as u32);
__init[6].def = (0 as u32);
__init[7].reg = (((12417 as i32)) as u32);
__init[7].def = (((4 as i32)) as u32);
__init[8].reg = (((12418 as i32)) as u32);
__init[8].def = (0 as u32);
__init } };
    pub static vi_sense_supported: i32 = (1 as i32);
    #[unsafe(no_mangle)]
    pub static mut swr_hap_regmap_config: regmap_config = unsafe { { let mut __init: regmap_config = core::mem::zeroed();
__init.reg_bits = (16 as i32);
__init.val_bits = (8 as i32);
__init.cache_type = (((1 as i32)) as u32);
__init.reg_defaults = (((((&raw mut (swr_hap_reg_defaults))) as *mut reg_default)) as *const reg_default);
__init.num_reg_defaults = (((9 as u64)) as u32);
__init.max_register = (((12543 as i32)) as u32);
__init.volatile_reg = Some(swr_hap_volatile_register);
__init.readable_reg = Some(swr_hap_readable_register);
__init.writeable_reg = Some(swr_hap_writeable_register);
__init.reg_format_endian = (((3 as i32)) as u32);
__init.val_format_endian = (((3 as i32)) as u32);
__init.can_multi_write = ((1 as i32)) != 0;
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
    pub static hap_swr_dac_port: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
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
__init.max = (100 as i32);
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
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static haptics_snd_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 2]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 2]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Haptics Amplitude Step\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(haptics_vmax_get);
(*__p)[0].put = Some(haptics_vmax_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_1))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"Haptics VISENSE Switch\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(haptics_get_visense);
(*__p)[1].put = Some(haptics_set_visense);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_2))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static haptics_comp_dapm_widgets: [snd_soc_dapm_widget; 3] = unsafe { { let mut __init: [snd_soc_dapm_widget; 3] = core::mem::zeroed();
__init[0].id = (0 as u32);
__init[0].name = ((b"HAP_IN\0".as_ptr()) as *const u8);
__init[0].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[0].num_kcontrols = (0 as i32);
__init[0].reg = ((1 as i32)).wrapping_neg();
__init[1].id = (((5 as i32)) as u32);
__init[1].name = ((b"SWR DAC_Port\0".as_ptr()) as *const u8);
__init[1].reg = ((1 as i32)).wrapping_neg();
__init[1].mask = (((1 as i32)) as u32);
__init[1].shift = (0 as u8);
__init[1].on_val = (((1 as i32)) as u32);
__init[1].off_val = (0 as u32);
__init[1].kcontrol_news = (((((&raw const (hap_swr_dac_port))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[1].num_kcontrols = (((1 as u64)) as i32);
__init[1].event = Some(hap_enable_swr_dac_port);
__init[1].event_flags = (((15 as i32)) as u16);
__init[2].id = (((14 as i32)) as u32);
__init[2].name = ((b"HAP_OUT\0".as_ptr()) as *const u8);
__init[2].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[2].num_kcontrols = (0 as i32);
__init[2].reg = ((1 as i32)).wrapping_neg();
__init[2].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[2].event_flags = (((6 as i32)) as u16);
__init } };
    pub static haptics_comp_dapm_route: [snd_soc_dapm_route; 2] = unsafe { { let mut __init: [snd_soc_dapm_route; 2] = core::mem::zeroed();
__init[0].sink = ((b"SWR DAC_Port\0".as_ptr()) as *const u8);
__init[0].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[0].source = ((b"HAP_IN\0".as_ptr()) as *const u8);
__init[1].sink = ((b"HAP_OUT\0".as_ptr()) as *const u8);
__init[1].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[1].source = ((b"SWR DAC_Port\0".as_ptr()) as *const u8);
__init } };
    pub static swr_haptics_component: snd_soc_component_driver = unsafe { { let mut __init: snd_soc_component_driver = core::mem::zeroed();
__init.name = ((b"swr-haptics\0".as_ptr()) as *const u8);
__init.probe = Some(haptics_comp_probe);
__init.remove = Some(haptics_comp_remove);
__init.controls = (((((&raw const (haptics_snd_controls))) as *const [snd_kcontrol_new; 2])) as *const snd_kcontrol_new);
__init.num_controls = (((2 as u64)) as u32);
__init.dapm_widgets = (((&raw const (haptics_comp_dapm_widgets))) as *const snd_soc_dapm_widget);
__init.num_dapm_widgets = (((3 as u64)) as u32);
__init.dapm_routes = (((&raw const (haptics_comp_dapm_route))) as *const snd_soc_dapm_route);
__init.num_dapm_routes = (((2 as u64)) as u32);
__init } };
    pub static mut haptics_dai: [snd_soc_dai_driver; 1] = unsafe { { let mut __init: [snd_soc_dai_driver; 1] = core::mem::zeroed();
__init[0].name = ((b"swr_haptics\0".as_ptr()) as *const u8);
__init[0].playback.stream_name = ((b"HAPTICS_AIF Playback\0".as_ptr()) as *const u8);
__init[0].playback.rates = (21674 as u32);
__init[0].playback.formats = (4294968388 as u64);
__init[0].playback.rate_max = (((192000 as i32)) as u32);
__init[0].playback.rate_min = (((8000 as i32)) as u32);
__init[0].playback.channels_min = (((1 as i32)) as u32);
__init[0].playback.channels_max = (((1 as i32)) as u32);
__init } };
    pub static swr_haptics_match_table: [of_device_id; 5] = unsafe { { let mut __init: [of_device_id; 5] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 115u8;
__init[0].compatible[6] = 119u8;
__init[0].compatible[7] = 114u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 104u8;
__init[0].compatible[10] = 97u8;
__init[0].compatible[11] = 112u8;
__init[0].compatible[12] = 116u8;
__init[0].compatible[13] = 105u8;
__init[0].compatible[14] = 99u8;
__init[0].compatible[15] = 115u8;
__init[0].data = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 112u8;
__init[1].compatible[6] = 109u8;
__init[1].compatible[7] = 56u8;
__init[1].compatible[8] = 51u8;
__init[1].compatible[9] = 53u8;
__init[1].compatible[10] = 48u8;
__init[1].compatible[11] = 98u8;
__init[1].compatible[12] = 45u8;
__init[1].compatible[13] = 115u8;
__init[1].compatible[14] = 119u8;
__init[1].compatible[15] = 114u8;
__init[1].compatible[16] = 45u8;
__init[1].compatible[17] = 104u8;
__init[1].compatible[18] = 97u8;
__init[1].compatible[19] = 112u8;
__init[1].compatible[20] = 116u8;
__init[1].compatible[21] = 105u8;
__init[1].compatible[22] = 99u8;
__init[1].compatible[23] = 115u8;
__init[1].data = (((((1 as i32)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 112u8;
__init[2].compatible[6] = 109u8;
__init[2].compatible[7] = 56u8;
__init[2].compatible[8] = 53u8;
__init[2].compatible[9] = 53u8;
__init[2].compatible[10] = 48u8;
__init[2].compatible[11] = 98u8;
__init[2].compatible[12] = 45u8;
__init[2].compatible[13] = 115u8;
__init[2].compatible[14] = 119u8;
__init[2].compatible[15] = 114u8;
__init[2].compatible[16] = 45u8;
__init[2].compatible[17] = 104u8;
__init[2].compatible[18] = 97u8;
__init[2].compatible[19] = 112u8;
__init[2].compatible[20] = 116u8;
__init[2].compatible[21] = 105u8;
__init[2].compatible[22] = 99u8;
__init[2].compatible[23] = 115u8;
__init[2].data = (((((2 as i32)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init[3].compatible[0] = 113u8;
__init[3].compatible[1] = 99u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 109u8;
__init[3].compatible[4] = 44u8;
__init[3].compatible[5] = 112u8;
__init[3].compatible[6] = 109u8;
__init[3].compatible[7] = 105u8;
__init[3].compatible[8] = 104u8;
__init[3].compatible[9] = 48u8;
__init[3].compatible[10] = 49u8;
__init[3].compatible[11] = 48u8;
__init[3].compatible[12] = 120u8;
__init[3].compatible[13] = 45u8;
__init[3].compatible[14] = 115u8;
__init[3].compatible[15] = 119u8;
__init[3].compatible[16] = 114u8;
__init[3].compatible[17] = 45u8;
__init[3].compatible[18] = 104u8;
__init[3].compatible[19] = 97u8;
__init[3].compatible[20] = 112u8;
__init[3].compatible[21] = 116u8;
__init[3].compatible[22] = 105u8;
__init[3].compatible[23] = 99u8;
__init[3].compatible[24] = 115u8;
__init[3].data = (((((3 as i32)) as *mut core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static swr_haptics_id: [swr_device_id; 5] = unsafe { { let mut __init: [swr_device_id; 5] = core::mem::zeroed();
__init[0].name[0] = 115u8;
__init[0].name[1] = 119u8;
__init[0].name[2] = 114u8;
__init[0].name[3] = 45u8;
__init[0].name[4] = 104u8;
__init[0].name[5] = 97u8;
__init[0].name[6] = 112u8;
__init[0].name[7] = 116u8;
__init[0].name[8] = 105u8;
__init[0].name[9] = 99u8;
__init[0].name[10] = 115u8;
__init[0].driver_data = (0 as u64);
__init[1].name[0] = 112u8;
__init[1].name[1] = 109u8;
__init[1].name[2] = 56u8;
__init[1].name[3] = 51u8;
__init[1].name[4] = 53u8;
__init[1].name[5] = 48u8;
__init[1].name[6] = 98u8;
__init[1].name[7] = 45u8;
__init[1].name[8] = 115u8;
__init[1].name[9] = 119u8;
__init[1].name[10] = 114u8;
__init[1].name[11] = 45u8;
__init[1].name[12] = 104u8;
__init[1].name[13] = 97u8;
__init[1].name[14] = 112u8;
__init[1].name[15] = 116u8;
__init[1].name[16] = 105u8;
__init[1].name[17] = 99u8;
__init[1].name[18] = 115u8;
__init[1].driver_data = (0 as u64);
__init[2].name[0] = 112u8;
__init[2].name[1] = 109u8;
__init[2].name[2] = 56u8;
__init[2].name[3] = 53u8;
__init[2].name[4] = 53u8;
__init[2].name[5] = 48u8;
__init[2].name[6] = 98u8;
__init[2].name[7] = 45u8;
__init[2].name[8] = 115u8;
__init[2].name[9] = 119u8;
__init[2].name[10] = 114u8;
__init[2].name[11] = 45u8;
__init[2].name[12] = 104u8;
__init[2].name[13] = 97u8;
__init[2].name[14] = 112u8;
__init[2].name[15] = 116u8;
__init[2].name[16] = 105u8;
__init[2].name[17] = 99u8;
__init[2].name[18] = 115u8;
__init[2].driver_data = (0 as u64);
__init[3].name[0] = 112u8;
__init[3].name[1] = 109u8;
__init[3].name[2] = 105u8;
__init[3].name[3] = 104u8;
__init[3].name[4] = 48u8;
__init[3].name[5] = 49u8;
__init[3].name[6] = 48u8;
__init[3].name[7] = 120u8;
__init[3].name[8] = 45u8;
__init[3].name[9] = 115u8;
__init[3].name[10] = 119u8;
__init[3].name[11] = 114u8;
__init[3].name[12] = 45u8;
__init[3].name[13] = 104u8;
__init[3].name[14] = 97u8;
__init[3].name[15] = 112u8;
__init[3].name[16] = 116u8;
__init[3].name[17] = 105u8;
__init[3].name[18] = 99u8;
__init[3].name[19] = 115u8;
__init[3].driver_data = (0 as u64);
__init } };
    pub static swr_haptics_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(swr_haptics_suspend);
__init.resume = Some(swr_haptics_resume);
__init } };
    pub static mut swr_haptics_driver: swr_driver = unsafe { { let mut __init: swr_driver = core::mem::zeroed();
__init.driver.name = ((b"swr-haptics\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.pm = (((&raw const (swr_haptics_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (swr_haptics_match_table))) as *const of_device_id);
__init.probe = Some(swr_haptics_probe);
__init.remove = Some(swr_haptics_remove);
__init.id_table = (((&raw const (swr_haptics_id))) as *const swr_device_id);
__init.device_up = Some(swr_haptics_device_up);
__init.device_down = Some(swr_haptics_device_down);
__init } };
}
use __globals::swr_hap_reg_defaults;
use __globals::vi_sense_supported;
pub use __globals::swr_hap_regmap_config;
use __globals::__kforge_cl_0;
use __globals::hap_swr_dac_port;
use __globals::__kforge_cl_1;
use __globals::__kforge_cl_2;
use __globals::haptics_snd_controls;
use __globals::haptics_comp_dapm_widgets;
use __globals::haptics_comp_dapm_route;
use __globals::swr_haptics_component;
use __globals::haptics_dai;
use __globals::swr_haptics_match_table;
use __globals::swr_haptics_id;
use __globals::swr_haptics_pm_ops;
use __globals::swr_haptics_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, swr_haptics_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, swr_haptics_exit");

// source line 128
unsafe extern "C" fn swr_hap_volatile_register(mut dev: *mut device, mut reg: u32) -> bool {
    match ((reg) as i128) {
        12416 | 12417 | 12418 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 140
unsafe extern "C" fn swr_hap_readable_register(mut dev: *mut device, mut reg: u32) -> bool {
    if ((reg) <= ((((12288 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 148
unsafe extern "C" fn swr_hap_writeable_register(mut dev: *mut device, mut reg: u32) -> bool {
    if ((reg) <= ((((12288 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    match ((reg) as i128) {
        12296 | 12297 | 12298 | 12299 | 12300 | 12301 | 12416 => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
        _ => {}
    }
    return ((1 as i32)) != 0;
}

// source line 167
unsafe extern "C" fn swr_hap_enable_hpwr_vreg(mut swr_hap: *mut swr_haptics_dev) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (((((*(swr_hap)).hpwr_vreg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator)))) || (((((*(swr_hap)).hpwr_vreg_enabled) as i32)) != 0)) {
        return (0 as i32);
    }
    rc = regulator_set_voltage((*(swr_hap)).hpwr_vreg, (((((*(swr_hap)).hpwr_voltage_mv).wrapping_mul((((1000 as i32)) as u32)))) as i32), (((2147483647 as u32)) as i32));
    if ((rc) < ((0 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_hap_enable_hpwr_vreg\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: Set hpwr voltage failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"swr_hap_enable_hpwr_vreg\0".as_ptr()) as *const u8), rc);
 };
            }
        }
        return rc;
    }
    rc = regulator_enable((*(swr_hap)).hpwr_vreg);
    if ((rc) < ((0 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_hap_enable_hpwr_vreg\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: Enable hpwr failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"swr_hap_enable_hpwr_vreg\0".as_ptr()) as *const u8), rc);
 };
            }
        }
        regulator_set_voltage((*(swr_hap)).hpwr_vreg, (0 as i32), (((2147483647 as u32)) as i32));
        return rc;
    }
    { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(swr_hap)).dev) as *const device), ((b"%s: enabled hpwr_regulator\n\0".as_ptr()) as *const u8), ((b"swr_hap_enable_hpwr_vreg\0".as_ptr()) as *const u8));
 };
    (*(swr_hap)).hpwr_vreg_enabled = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 195
unsafe extern "C" fn swr_hap_disable_hpwr_vreg(mut swr_hap: *mut swr_haptics_dev) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (((((*(swr_hap)).hpwr_vreg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator)))) || ((!((*(swr_hap)).hpwr_vreg_enabled)))) {
        return (0 as i32);
    }
    rc = regulator_disable((*(swr_hap)).hpwr_vreg);
    if ((rc) < ((0 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_hap_disable_hpwr_vreg\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: Disable hpwr failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"swr_hap_disable_hpwr_vreg\0".as_ptr()) as *const u8), rc);
 };
            }
        }
        return rc;
    }
    rc = regulator_set_voltage((*(swr_hap)).hpwr_vreg, (0 as i32), (((2147483647 as u32)) as i32));
    if ((rc) < ((0 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_hap_disable_hpwr_vreg\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: Set hpwr voltage failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"swr_hap_disable_hpwr_vreg\0".as_ptr()) as *const u8), rc);
 };
            }
        }
        return rc;
    }
    { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(swr_hap)).dev) as *const device), ((b"%s: disabled hpwr_regulator\n\0".as_ptr()) as *const u8), ((b"swr_hap_disable_hpwr_vreg\0".as_ptr()) as *const u8));
 };
    (*(swr_hap)).hpwr_vreg_enabled = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 221
unsafe extern "C" fn swr_haptics_slave_enable(mut swr_hap: *mut swr_haptics_dev) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (*(swr_hap)).slave_enabled {
        return (0 as i32);
    }
    rc = regulator_enable((*(swr_hap)).slave_vdd);
    if ((rc) < ((0 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_haptics_slave_enable\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: enable swr-slave-vdd failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"swr_haptics_slave_enable\0".as_ptr()) as *const u8), rc);
 };
            }
        }
        return rc;
    }
    { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(swr_hap)).dev) as *const device), ((b"%s: enable swr-slave-vdd success\n\0".as_ptr()) as *const u8), ((b"swr_haptics_slave_enable\0".as_ptr()) as *const u8));
 };
    (*(swr_hap)).slave_enabled = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 240
unsafe extern "C" fn swr_haptics_slave_disable(mut swr_hap: *mut swr_haptics_dev) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!((*(swr_hap)).slave_enabled)) {
        return (0 as i32);
    }
    rc = regulator_disable((*(swr_hap)).slave_vdd);
    if ((rc) < ((0 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_haptics_slave_disable\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: disable swr-slave-vdd failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"swr_haptics_slave_disable\0".as_ptr()) as *const u8), rc);
 };
            }
        }
        return rc;
    }
    { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(swr_hap)).dev) as *const device), ((b"%s: disable swr-slave-vdd success\n\0".as_ptr()) as *const u8), ((b"swr_haptics_slave_disable\0".as_ptr()) as *const u8));
 };
    (*(swr_hap)).slave_enabled = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 259
unsafe extern "C" fn swr_haptics_runtime_enable(mut swr_hap: *mut swr_haptics_dev) -> i32 {
    if (!(((((((*(swr_hap)).flags) as i32)) & ((2 as i32)))) != 0)) {
        return (0 as i32);
    }
    return swr_haptics_slave_enable(swr_hap);
}

// source line 267
unsafe extern "C" fn swr_haptics_runtime_disable(mut swr_hap: *mut swr_haptics_dev) -> i32 {
    if (!(((((((*(swr_hap)).flags) as i32)) & ((2 as i32)))) != 0)) {
        return (0 as i32);
    }
    return swr_haptics_slave_disable(swr_hap);
}

// source line 294
unsafe extern "C" fn hap_enable_swr_dac_port(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut swr_hap_comp: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut swr_hap: *mut swr_haptics_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_haptics_dev);
    let mut port_id: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut ch_mask: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut num_ch: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut port_type: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut num_port: u8 = 0 as u8;
    let mut vmax: u8 = 0 as u8;
    let mut ch_rate: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut val: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    if (!(!(swr_hap_comp).is_null())) {
        { {
}
_printk(((b"\x013%s: swr_hap_component is NULL\n\0".as_ptr()) as *const u8), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    swr_hap = ((snd_soc_component_get_drvdata(swr_hap_comp)) as *mut swr_haptics_dev);
    if (!(!(swr_hap).is_null())) {
        { {
}
_printk(((b"\x013%s: get swr_haptics_dev failed\n\0".as_ptr()) as *const u8), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(swr_hap)).dev) as *const device), ((b"%s: %s event %d\n\0".as_ptr()) as *const u8), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8), (*(w)).name, event);
 };
    num_port = (((1 as i32)) as u8);
    (*((((&raw mut (port_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((*(swr_hap)).port).port_id;
    (*((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((*(swr_hap)).port).ch_mask;
    (*((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*(swr_hap)).port).ch_rate;
    (*((((&raw mut (num_ch))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((*(swr_hap)).port).num_ch;
    (*((((&raw mut (port_type))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((*(swr_hap)).port).port_type;
    if ((*(swr_hap)).visense_enable) != 0 {
        { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(swr_hap)).dev) as *const device), ((b"%s: visense enable\n\0".as_ptr()) as *const u8), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8));
 };
        (*((((&raw mut (port_id))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((*(swr_hap)).vi_port).port_id;
        (*((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((*(swr_hap)).vi_port).ch_mask;
        (*((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*(swr_hap)).vi_port).ch_rate;
        (*((((&raw mut (num_ch))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((*(swr_hap)).vi_port).num_ch;
        (*((((&raw mut (port_type))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((*(swr_hap)).vi_port).port_type;
        { let __old = num_port; let __nv = (__old).wrapping_add(1); num_port = __nv; __nv };
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            rc = swr_haptics_runtime_enable(swr_hap);
            if ((rc) < ((0 as i32))) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: enable haptics failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8), rc);
 };
                    }
                }
                return rc;
            }
            if ((((((((*(swr_hap)).flags) as i32)) & ((1 as i32)))) != 0) && (((((*(swr_hap)).ssr_recovery) as i32)) != 0)) {
                swr_haptics_slave_disable(swr_hap);
                swr_haptics_slave_enable(swr_hap);
                (*(swr_hap)).ssr_recovery = ((0 as i32)) != 0;
            }
            vmax = (*(swr_hap)).vmax;
            if (((((((*(swr_hap)).clamped_vmax) as i32)) != ((0 as i32)))) && ((((((*(swr_hap)).vmax) as i32)) > ((((*(swr_hap)).clamped_vmax) as i32))))) {
                vmax = (*(swr_hap)).clamped_vmax;
            }
            if ((*(swr_hap)).visense_enable) != 0 {
                vmax = (((170 as i32)) as u8);
            }
            rc = regmap_write((*(swr_hap)).regmap, (((12418 as i32)) as u32), ((vmax) as u32));
            if (rc) != 0 {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: SWR_VMAX update failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8), rc);
 };
                    }
                }
                return rc;
            }
            regmap_read((*(swr_hap)).regmap, (((12418 as i32)) as u32), (((&raw mut (val))) as *mut u32));
            regmap_read((*(swr_hap)).regmap, (((12416 as i32)) as u32), (((&raw mut (val))) as *mut u32));
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(swr_hap)).dev) as *const device), ((b"%s: swr_vmax is set to 0x%x\n\0".as_ptr()) as *const u8), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8), val);
 };
            swr_device_wakeup_vote((*(swr_hap)).swr_slave);
            swr_connect_port((*(swr_hap)).swr_slave, (((&raw mut (port_id))) as *mut u8), num_port, (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (ch_rate))) as *mut u32), (((&raw mut (num_ch))) as *mut u8), (((&raw mut (port_type))) as *mut u8));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            rc = swr_hap_enable_hpwr_vreg(swr_hap);
            if ((rc) < ((0 as i32))) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: Enable hpwr_vreg failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8), rc);
 };
                    }
                }
                swr_device_wakeup_unvote((*(swr_hap)).swr_slave);
                return rc;
            }
            mutex_lock((((&raw mut (*(swr_hap)).play_lock)) as *mut mutex));
            val = (((132 as u64)) as u32);
            rc = regmap_write((*(swr_hap)).regmap, (((12417 as i32)) as u32), val);
            if (rc) != 0 {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: Enable SWR_PLAY failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8), rc);
 };
                    }
                }
                swr_hap_disable_hpwr_vreg(swr_hap);
                swr_device_wakeup_unvote((*(swr_hap)).swr_slave);
                mutex_unlock((((&raw mut (*(swr_hap)).play_lock)) as *mut mutex));
                return rc;
            }
            (*(swr_hap)).in_play = ((1 as i32)) != 0;
            mutex_unlock((((&raw mut (*(swr_hap)).play_lock)) as *mut mutex));
            swr_slvdev_datapath_control((*(swr_hap)).swr_slave, (*((*(swr_hap)).swr_slave)).dev_num, ((1 as i32)) != 0);
            if ((*(swr_hap)).visense_enable) != 0 {
                rc = regmap_write((*(swr_hap)).regmap, (((12419 as i32)) as u32), (((20 as i32)) as u32));
                if (rc) != 0 {
                    { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: 0x%x reg write failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8), (12419 as i32), rc);
 };
                    rc = (0 as i32);
                }
            }
            swr_device_wakeup_unvote((*(swr_hap)).swr_slave);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            mutex_lock((((&raw mut (*(swr_hap)).play_lock)) as *mut mutex));
            if (!((*(swr_hap)).is_ssr)) {
                swr_device_wakeup_vote((*(swr_hap)).swr_slave);
                val = (((4 as i32)) as u32);
                rc = regmap_write((*(swr_hap)).regmap, (((12417 as i32)) as u32), val);
                if (rc) != 0 {
                    {
                        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: Enable SWR_PLAY failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8), rc);
 };
                        }
                    }
                    swr_device_wakeup_unvote((*(swr_hap)).swr_slave);
                    mutex_unlock((((&raw mut (*(swr_hap)).play_lock)) as *mut mutex));
                    return rc;
                }
                swr_device_wakeup_unvote((*(swr_hap)).swr_slave);
            } else {
                { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(swr_hap)).dev) as *const device), ((b"%s skip stopping swr_play during SSR\n\0".as_ptr()) as *const u8), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8));
 };
            }
            (*(swr_hap)).in_play = ((0 as i32)) != 0;
            mutex_unlock((((&raw mut (*(swr_hap)).play_lock)) as *mut mutex));
            rc = swr_hap_disable_hpwr_vreg(swr_hap);
            if ((rc) < ((0 as i32))) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: Disable hpwr_vreg failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8), rc);
 };
                    }
                }
                swr_device_wakeup_unvote((*(swr_hap)).swr_slave);
                return rc;
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            swr_disconnect_port((*(swr_hap)).swr_slave, (((&raw mut (port_id))) as *mut u8), num_port, (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (port_type))) as *mut u8));
            if (!((*(swr_hap)).is_ssr)) {
                swr_device_wakeup_vote((*(swr_hap)).swr_slave);
                swr_slvdev_datapath_control((*(swr_hap)).swr_slave, (*((*(swr_hap)).swr_slave)).dev_num, ((0 as i32)) != 0);
                swr_device_wakeup_unvote((*(swr_hap)).swr_slave);
            }
            rc = swr_haptics_runtime_disable(swr_hap);
            if ((rc) < ((0 as i32))) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: disable haptics failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hap_enable_swr_dac_port\0".as_ptr()) as *const u8), rc);
 };
                    }
                }
                return rc;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 461
unsafe extern "C" fn haptics_vmax_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut swr_hap: *mut swr_haptics_dev = ((snd_soc_component_get_drvdata(component)) as *mut swr_haptics_dev);
    { {
}
_printk(((b"\x017%s: vmax %u\n\0".as_ptr()) as *const u8), ((b"haptics_vmax_get\0".as_ptr()) as *const u8), (((*(swr_hap)).vmax) as i32)) };
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(swr_hap)).vmax) as i64);
    return (0 as i32);
}

// source line 475
unsafe extern "C" fn haptics_vmax_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut swr_hap: *mut swr_haptics_dev = ((snd_soc_component_get_drvdata(component)) as *mut swr_haptics_dev);
    (*(swr_hap)).vmax = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u8);
    { {
}
_printk(((b"\x017%s: vmax %u\n\0".as_ptr()) as *const u8), ((b"haptics_vmax_put\0".as_ptr()) as *const u8), (((*(swr_hap)).vmax) as i32)) };
    return (0 as i32);
}

// source line 489
unsafe extern "C" fn haptics_get_visense(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut swr_hap: *mut swr_haptics_dev = ((snd_soc_component_get_drvdata(component)) as *mut swr_haptics_dev);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(swr_hap)).visense_enable) as i64);
    return (0 as i32);
}

// source line 501
unsafe extern "C" fn haptics_set_visense(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut swr_hap: *mut swr_haptics_dev = ((snd_soc_component_get_drvdata(component)) as *mut swr_haptics_dev);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(component)).dev) as *const device), ((b"%s: VIsense enable current %d, new %d\n\0".as_ptr()) as *const u8), ((b"haptics_set_visense\0".as_ptr()) as *const u8), (((*(swr_hap)).visense_enable) as i32), value);
 };
    (*(swr_hap)).visense_enable = ((value) as u8);
    return (0 as i32);
}

// source line 539
unsafe extern "C" fn haptics_comp_probe(mut component: *mut snd_soc_component) -> i32 {
    let mut dapm: *mut snd_soc_dapm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dapm_context);
    let mut swr_hap: *mut swr_haptics_dev = ((snd_soc_component_get_drvdata(component)) as *mut swr_haptics_dev);
    if (!(!(swr_hap).is_null())) {
        { {
}
_printk(((b"\x013%s: get swr_haptics_dev failed\n\0".as_ptr()) as *const u8), ((b"haptics_comp_probe\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    snd_soc_component_init_regmap(component, (*(swr_hap)).regmap);
    dapm = snd_soc_component_to_dapm(component);
    if ((!(dapm).is_null()) && (!(snd_soc_dapm_to_component(dapm)).is_null())) {
        snd_soc_dapm_ignore_suspend(dapm, ((b"HAP_IN\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"HAP_OUT\0".as_ptr()) as *const u8));
    }
    return (0 as i32);
}

// source line 562
unsafe extern "C" fn haptics_comp_remove(mut component: *mut snd_soc_component) {
}

// source line 593
unsafe extern "C" fn swr_haptics_parse_port_mapping(mut sdev: *mut swr_device) -> i32 {
    let mut swr_hap: *mut swr_haptics_dev = ((swr_get_dev_data(((sdev) as *const swr_device))) as *mut swr_haptics_dev);
    let mut port_cfg: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut rc: i32 = 0 as i32;
    if (!(!(swr_hap).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(sdev)).dev)) as *mut device)) as *const device), ((b"%s: get swr_haptics_dev failed\n\0".as_ptr()) as *const u8), ((b"swr_haptics_parse_port_mapping\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = of_property_read_u32_array(((((*(sdev)).dev).of_node) as *const device_node), ((b"qcom,rx_swr_ch_map\0".as_ptr()) as *const u8), (((&raw mut (port_cfg))) as *mut u32), (((5 as i32)) as u64));
    if ((rc) < ((0 as i32))) {
        { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: Get qcom,rx_swr_ch_map failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"swr_haptics_parse_port_mapping\0".as_ptr()) as *const u8), rc);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { {
}
_dev_info((((*(swr_hap)).dev) as *const device), ((b"%s: get rx_swr_ch_map\n\0".as_ptr()) as *const u8), ((b"swr_haptics_parse_port_mapping\0".as_ptr()) as *const u8));
 };
    ((*(swr_hap)).port).port_id = (((*((((&raw mut (port_cfg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8);
    ((*(swr_hap)).port).num_ch = (((*((((&raw mut (port_cfg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u8);
    ((*(swr_hap)).port).ch_mask = (((*((((&raw mut (port_cfg))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u8);
    ((*(swr_hap)).port).ch_rate = (*((((&raw mut (port_cfg))) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
    ((*(swr_hap)).port).port_type = (((*((((&raw mut (port_cfg))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as u8);
    { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(swr_hap)).dev) as *const device), ((b"%s: port_id = %d, ch_mask = %d, ch_rate = %d, num_ch = %d, port_type = %d\n\0".as_ptr()) as *const u8), ((b"swr_haptics_parse_port_mapping\0".as_ptr()) as *const u8), ((((*(swr_hap)).port).port_id) as i32), ((((*(swr_hap)).port).ch_mask) as i32), ((*(swr_hap)).port).ch_rate, ((((*(swr_hap)).port).num_ch) as i32), ((((*(swr_hap)).port).port_type) as i32));
 };
    if (vi_sense_supported) != 0 {
        if !(of_find_property(((((*(sdev)).dev).of_node) as *const device_node), ((b"qcom,rx_swr_vi_ch_map\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            rc = of_property_read_u32_array(((((*(sdev)).dev).of_node) as *const device_node), ((b"qcom,rx_swr_vi_ch_map\0".as_ptr()) as *const u8), (((&raw mut (port_cfg))) as *mut u32), (((5 as i32)) as u64));
            if ((rc) < ((0 as i32))) {
                { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: Get qcom,rx_swr_vi_ch_map failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"swr_haptics_parse_port_mapping\0".as_ptr()) as *const u8), rc);
 };
                return ((22 as i32)).wrapping_neg();
            }
            { {
}
_dev_info((((*(swr_hap)).dev) as *const device), ((b"%s: get rx_swr_vi_ch_map\n\0".as_ptr()) as *const u8), ((b"swr_haptics_parse_port_mapping\0".as_ptr()) as *const u8));
 };
            ((*(swr_hap)).vi_port).port_id = (((*((((&raw mut (port_cfg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8);
            ((*(swr_hap)).vi_port).num_ch = (((*((((&raw mut (port_cfg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u8);
            ((*(swr_hap)).vi_port).ch_mask = (((*((((&raw mut (port_cfg))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u8);
            ((*(swr_hap)).vi_port).ch_rate = (*((((&raw mut (port_cfg))) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
            ((*(swr_hap)).vi_port).port_type = (((*((((&raw mut (port_cfg))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as u8);
            { {
}
_dev_info((((*(swr_hap)).dev) as *const device), ((b"%s: got rx_swr_vi_ch_map\n\0".as_ptr()) as *const u8), ((b"swr_haptics_parse_port_mapping\0".as_ptr()) as *const u8));
 };
        } else {
            { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: qcom,rx_swr_vi_ch_map not supported\n\0".as_ptr()) as *const u8), ((b"swr_haptics_parse_port_mapping\0".as_ptr()) as *const u8));
 };
        }
    }
    return (0 as i32);
}

// source line 652
unsafe extern "C" fn hboost_notifier(mut nb: *mut notifier_block, mut event: u64, mut val: *mut core::ffi::c_void) -> i32 {
    let mut swr_hap: *mut swr_haptics_dev = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_haptics_dev) };
    let mut vmax_mv: u32 = 0 as u32;
    match ((event) as i128) {
        0 => '__kf_sw_1: {
            vmax_mv = (*(((val) as *mut u32)));
            if ((vmax_mv) > ((((10000 as i32)) as u32))) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"hboost_notifier\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: voted Vmax (%u mv) is higher than maximum (%u mv)\n\0".as_ptr()) as *const u8), ((b"hboost_notifier\0".as_ptr()) as *const u8), vmax_mv, (10000 as i32));
 };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(swr_hap)).dev) as *const device), ((b"%s: Vmax is clamped at %u mv to support hBoost concurrency\n\0".as_ptr()) as *const u8), ((b"hboost_notifier\0".as_ptr()) as *const u8), vmax_mv);
 };
            (*(swr_hap)).clamped_vmax = (({ let __a: u32 = vmax_mv; let __b: u32 = (((50 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 677
unsafe extern "C" fn swr_haptics_slave_enumeration(mut swr_hap: *mut swr_haptics_dev) -> i32 {
    let mut sdev: *mut swr_device = (*(swr_hap)).swr_slave;
    let mut retry: i32 = (30 as i32);
    let mut rc: i32 = 0 as i32;
    let mut devnum: u8 = 0 as u8;
    usleep_range((((500 as i32)) as u64), (((510 as i32)) as u64));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            rc = swr_get_logical_dev_num(sdev, (*(sdev)).addr, (((&raw mut (devnum))) as *mut u8));
            if ((rc) < ((0 as i32))) {
                msleep((((20 as i32)) as u32));
            }
        }
        if !((((rc) != 0) && (({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __nv }) != 0))) { break '__kf_loop_1; }
    }
    if (rc) != 0 {
        { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: failed to get devnum for swr-haptics, rc=%d\n\0".as_ptr()) as *const u8), ((b"swr_haptics_slave_enumeration\0".as_ptr()) as *const u8), rc);
 };
        return ((517 as i32)).wrapping_neg();
    }
    (*(sdev)).dev_num = devnum;
    return (0 as i32);
}

// source line 706
unsafe extern "C" fn lpass_ssr_notifier(mut nb: *mut notifier_block, mut event: u64, mut val: *mut core::ffi::c_void) -> i32 {
    let mut swr_hap: *mut swr_haptics_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_haptics_dev);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        swr_hap = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_haptics_dev) };
        rc = (0 as i32);
        mutex_lock((((&raw mut (*(swr_hap)).play_lock)) as *mut mutex));
        { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(swr_hap)).dev) as *const device), ((b"%s: ssr event %lu\n\0".as_ptr()) as *const u8), ((b"lpass_ssr_notifier\0".as_ptr()) as *const u8), event);
 };
        match ((event) as i128) {
            2 => '__kf_sw_1: {
                { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(swr_hap)).dev) as *const device), ((b"%s: ssr down is_srr set to true\n\0".as_ptr()) as *const u8), ((b"lpass_ssr_notifier\0".as_ptr()) as *const u8));
 };
                (*(swr_hap)).is_ssr = ((1 as i32)) != 0;
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                (*(swr_hap)).is_ssr = ((0 as i32)) != 0;
                if (!((*(swr_hap)).in_play)) {
                    { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(swr_hap)).dev) as *const device), ((b"ignore SSR events if not in play\n\0".as_ptr()) as *const u8));
 };
                    break '__lbl_unlock;
                }
                rc = swr_haptics_slave_enumeration(swr_hap);
                if (rc) != 0 {
                    { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: SWR haptics slave enumeration failued after SSR, rc=%d\n\0".as_ptr()) as *const u8), ((b"lpass_ssr_notifier\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_unlock;
                }
                rc = regmap_write((*(swr_hap)).regmap, (((12417 as i32)) as u32), (((4 as i32)) as u32));
                if (rc) != 0 {
                    { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: Disable SWR_PLAY failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"lpass_ssr_notifier\0".as_ptr()) as *const u8), rc);
 };
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    } // label: unlock
    mutex_unlock((((&raw mut (*(swr_hap)).play_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 747
unsafe extern "C" fn swr_haptics_probe(mut sdev: *mut swr_device) -> i32 {
    let mut swr_hap: *mut swr_haptics_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_haptics_dev);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut rc: i32 = 0 as i32;
    let mut pmic_type: u32 = 0 as u32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_clean: {
        '__lbl_error: {
            node = ((*(sdev)).dev).of_node;
            swr_hap = ((devm_kzalloc((((&raw mut (*(sdev)).dev)) as *mut device), (168u64), (3264 as u32))) as *mut swr_haptics_dev);
            if (!(!(swr_hap).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (*(swr_hap)).vmax = (((100 as i32)) as u8);
            (*(swr_hap)).swr_slave = sdev;
            (*(swr_hap)).dev = (((&raw mut (*(sdev)).dev)) as *mut device);
            pmic_type = ((((of_device_get_match_data((((*(swr_hap)).dev) as *const device))) as u64)) as u32);
            if ((pmic_type) == ((((1 as i32)) as u32))) {
                { let __lp = ((&raw mut (*(swr_hap)).flags)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u8))); *__lp = __nv; __nv };
            } else {
                if ((pmic_type) == ((((3 as i32)) as u32))) {
                    { let __lp = ((&raw mut (*(swr_hap)).flags)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((6 as i32)) as u8))); *__lp = __nv; __nv };
                }
            }
            swr_set_dev_data(sdev, ((swr_hap) as *mut core::ffi::c_void));
            {
                __mutex_init((((&raw mut (*(swr_hap)).play_lock)) as *mut mutex), ((b"&swr_hap->play_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            rc = swr_haptics_parse_port_mapping(sdev);
            if ((rc) < ((0 as i32))) {
                { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: failed to parse swr port mapping, rc=%d\n\0".as_ptr()) as *const u8), ((b"swr_haptics_probe\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_clean;
            }
            (*(swr_hap)).slave_vdd = devm_regulator_get((*(swr_hap)).dev, ((b"swr-slave\0".as_ptr()) as *const u8));
            if __kforge_is_err((((*(swr_hap)).slave_vdd) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err((((*(swr_hap)).slave_vdd) as *const core::ffi::c_void))) as i32);
                if ((rc) != (((517 as i32)).wrapping_neg())) {
                    { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: get swr-slave-supply failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"swr_haptics_probe\0".as_ptr()) as *const u8), rc);
 };
                }
                break '__lbl_clean;
            }
            if !(of_find_property(((node) as *const device_node), ((b"qcom,hpwr-supply\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
                (*(swr_hap)).hpwr_vreg = devm_regulator_get((*(swr_hap)).dev, ((b"qcom,hpwr\0".as_ptr()) as *const u8));
                if __kforge_is_err((((*(swr_hap)).hpwr_vreg) as *const core::ffi::c_void)) {
                    rc = ((__kforge_ptr_err((((*(swr_hap)).hpwr_vreg) as *const core::ffi::c_void))) as i32);
                    if ((rc) != (((517 as i32)).wrapping_neg())) {
                        { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: Get qcom,hpwr-supply failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"swr_haptics_probe\0".as_ptr()) as *const u8), rc);
 };
                    }
                    break '__lbl_clean;
                }
                rc = of_property_read_u32(((node) as *const device_node), ((b"qcom,hpwr-voltage-mv\0".as_ptr()) as *const u8), (((&raw mut (*(swr_hap)).hpwr_voltage_mv)) as *mut u32));
                if ((rc) < ((0 as i32))) {
                    { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: Failed to read qcom,hpwr-voltage-mv, rc=%d\n\0".as_ptr()) as *const u8), ((b"swr_haptics_probe\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_clean;
                }
            }
            rc = swr_haptics_slave_enable(swr_hap);
            if ((rc) < ((0 as i32))) {
                { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: enable swr-slave-vdd failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"swr_haptics_probe\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_clean;
            }
            rc = swr_haptics_slave_enumeration(swr_hap);
            if ((rc) < ((0 as i32))) {
                break '__lbl_error;
            }
            (*(swr_hap)).regmap = __devm_regmap_init_swr(sdev, (((((&raw mut (swr_hap_regmap_config))) as *mut regmap_config)) as *const regmap_config), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
            if __kforge_is_err((((*(swr_hap)).regmap) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err((((*(swr_hap)).regmap) as *const core::ffi::c_void))) as i32);
                { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: init regmap failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"swr_haptics_probe\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_error;
            }
            rc = snd_soc_register_component((((&raw mut (*(sdev)).dev)) as *mut device), (((&raw const (swr_haptics_component))) as *const snd_soc_component_driver), (((&raw mut (haptics_dai))) as *mut snd_soc_dai_driver), (((1 as u64)) as i32));
            if (rc) != 0 {
                { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: register swr_haptics component failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"swr_haptics_probe\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_error;
            }
            ((*(swr_hap)).hboost_nb).notifier_call = Some(hboost_notifier);
            register_hboost_event_notifier((((&raw mut (*(swr_hap)).hboost_nb)) as *mut notifier_block));
            if ((((((*(swr_hap)).flags) as i32)) & ((4 as i32)))) != 0 {
                ((*(swr_hap)).ssr_nb).notifier_call = Some(lpass_ssr_notifier);
                (*(swr_hap)).ssr_handle = qcom_register_ssr_notifier(((b"lpass\0".as_ptr()) as *const u8), (((&raw mut (*(swr_hap)).ssr_nb)) as *mut notifier_block));
                if __kforge_is_err((((*(swr_hap)).ssr_handle) as *const core::ffi::c_void)) {
                    rc = ((__kforge_ptr_err((((*(swr_hap)).ssr_handle) as *const core::ffi::c_void))) as i32);
                    { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: register SSR notifier failed, rc:%d\n\0".as_ptr()) as *const u8), ((b"swr_haptics_probe\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_error;
                }
            }
            return swr_haptics_runtime_disable(swr_hap);
        } // label: error
        swr_haptics_slave_disable(swr_hap);
        swr_remove_device(sdev);
    } // label: clean
    mutex_destroy((((&raw mut (*(swr_hap)).play_lock)) as *mut mutex));
    swr_set_dev_data(sdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 859
unsafe extern "C" fn swr_haptics_remove(mut sdev: *mut swr_device) -> i32 {
    let mut swr_hap: *mut swr_haptics_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_haptics_dev);
    let mut rc: i32 = 0 as i32;
    '__lbl_clean: {
        rc = (0 as i32);
        swr_hap = ((swr_get_dev_data(((sdev) as *const swr_device))) as *mut swr_haptics_dev);
        if (!(!(swr_hap).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(sdev)).dev)) as *mut device)) as *const device), ((b"%s: no data for swr_hap\n\0".as_ptr()) as *const u8), ((b"swr_haptics_remove\0".as_ptr()) as *const u8));
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_clean;
        }
        if ((((((*(swr_hap)).flags) as i32)) & ((4 as i32)))) != 0 {
            qcom_unregister_ssr_notifier((*(swr_hap)).ssr_handle, (((&raw mut (*(swr_hap)).ssr_nb)) as *mut notifier_block));
        }
        unregister_hboost_event_notifier((((&raw mut (*(swr_hap)).hboost_nb)) as *mut notifier_block));
        rc = swr_haptics_slave_disable(swr_hap);
        if ((rc) < ((0 as i32))) {
            { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"%s: disable swr-slave failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"swr_haptics_remove\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_clean;
        }
    } // label: clean
    snd_soc_unregister_component_by_driver((((&raw mut (*(sdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_soc_component_driver));
    mutex_destroy((((&raw mut (*(swr_hap)).play_lock)) as *mut mutex));
    swr_set_dev_data(sdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 888
unsafe extern "C" fn swr_haptics_device_up(mut sdev: *mut swr_device) -> i32 {
    let mut swr_hap: *mut swr_haptics_dev = ((swr_get_dev_data(((sdev) as *const swr_device))) as *mut swr_haptics_dev);
    if (!(!(swr_hap).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_haptics_device_up\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(sdev)).dev)) as *mut device)) as *const device), ((b"%s: no data for swr_hap\n\0".as_ptr()) as *const u8), ((b"swr_haptics_device_up\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((19 as i32)).wrapping_neg();
    }
    if ((((((*(swr_hap)).flags) as i32)) & ((1 as i32)))) != 0 {
        (*(swr_hap)).ssr_recovery = ((1 as i32)) != 0;
    }
    return swr_haptics_slave_enable(swr_hap);
}

// source line 905
unsafe extern "C" fn swr_haptics_device_down(mut sdev: *mut swr_device) -> i32 {
    let mut swr_hap: *mut swr_haptics_dev = ((swr_get_dev_data(((sdev) as *const swr_device))) as *mut swr_haptics_dev);
    let mut rc: i32 = 0 as i32;
    if (!(!(swr_hap).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_haptics_device_down\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(sdev)).dev)) as *mut device)) as *const device), ((b"%s: no data for swr_hap\n\0".as_ptr()) as *const u8), ((b"swr_haptics_device_down\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((19 as i32)).wrapping_neg();
    }
    rc = swr_hap_disable_hpwr_vreg(swr_hap);
    if ((rc) < ((0 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_haptics_device_down\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(swr_hap)).dev) as *const device), ((b"Disable hpwr_vreg failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
 };
            }
        }
        return rc;
    }
    return swr_haptics_slave_disable(swr_hap);
}

// source line 927
unsafe extern "C" fn swr_haptics_suspend(mut dev: *mut device) -> i32 {
    let mut swr_hap: *mut swr_haptics_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_haptics_dev);
    let mut rc: i32 = (0 as i32);
    swr_hap = ((swr_get_dev_data(((to_swr_device(dev)) as *const swr_device))) as *mut swr_haptics_dev);
    if (!(!(swr_hap).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_haptics_suspend\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: no data for swr_hap\n\0".as_ptr()) as *const u8), ((b"swr_haptics_suspend\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((19 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 941
unsafe extern "C" fn swr_haptics_resume(mut dev: *mut device) -> i32 {
    let mut swr_hap: *mut swr_haptics_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_haptics_dev);
    let mut rc: i32 = (0 as i32);
    swr_hap = ((swr_get_dev_data(((to_swr_device(dev)) as *const swr_device))) as *mut swr_haptics_dev);
    if (!(!(swr_hap).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_haptics_resume\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: no data for swr_hap\n\0".as_ptr()) as *const u8), ((b"swr_haptics_resume\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((19 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1002
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn swr_haptics_init() -> i32 {
    return swr_driver_register((((&raw mut (swr_haptics_driver))) as *mut swr_driver));
}

// source line 1007
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn swr_haptics_exit() {
    swr_driver_unregister((((&raw mut (swr_haptics_driver))) as *mut swr_driver));
}

