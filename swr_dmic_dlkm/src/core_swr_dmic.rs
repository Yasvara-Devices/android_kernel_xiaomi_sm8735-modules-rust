// ===========================================================================
// LAYER 1: Module Core Logic — swr_dmic
// Source: qcom/opensource/audio-kernel/asoc/codecs/swr-dmic.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut swr_master_channel_map: [i32; 15] = unsafe { { let mut __init: [i32; 15] = core::mem::zeroed();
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
    #[unsafe(no_mangle)]
    pub static mut codec_name_list: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"swr-dmic.01\0".as_ptr()) as *const u8);
__init[1] = ((b"swr-dmic.02\0".as_ptr()) as *const u8);
__init[2] = ((b"swr-dmic.03\0".as_ptr()) as *const u8);
__init[3] = ((b"swr-dmic.04\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut dai_name_list: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"swr_dmic_tx0\0".as_ptr()) as *const u8);
__init[1] = ((b"swr_dmic_tx1\0".as_ptr()) as *const u8);
__init[2] = ((b"swr_dmic_tx2\0".as_ptr()) as *const u8);
__init[3] = ((b"swr_dmic_tx3\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut aif_name_list: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"SWR_DMIC_AIF0 Capture\0".as_ptr()) as *const u8);
__init[1] = ((b"SWR_DMIC_AIF1 Capture\0".as_ptr()) as *const u8);
__init[2] = ((b"SWR_DMIC_AIF2 Capture\0".as_ptr()) as *const u8);
__init[3] = ((b"SWR_DMIC_AIF3 Capture\0".as_ptr()) as *const u8);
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
    pub static swr_dmic_snd_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 2]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 2]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"HIFI PortMap\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_enum_double);
(*__p)[0].get = Some(swr_dmic_tx_master_port_get);
(*__p)[0].put = Some(swr_dmic_tx_master_port_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_port_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"LP PortMap\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_enum_double);
(*__p)[1].get = Some(swr_dmic_tx_master_port_get);
(*__p)[1].put = Some(swr_dmic_tx_master_port_put);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_port_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static dmic_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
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
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static va_dmic_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_1))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static swr_dmic_dapm_widgets: [snd_soc_dapm_widget; 8] = unsafe { { let mut __init: [snd_soc_dapm_widget; 8] = core::mem::zeroed();
__init[0].id = (((5 as i32)) as u32);
__init[0].name = ((b"SWR_DMIC_MIXER\0".as_ptr()) as *const u8);
__init[0].reg = ((1 as i32)).wrapping_neg();
__init[0].mask = (((1 as i32)) as u32);
__init[0].shift = (0 as u8);
__init[0].on_val = (((1 as i32)) as u32);
__init[0].off_val = (0 as u32);
__init[0].kcontrol_news = (((((&raw const (dmic_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[0].num_kcontrols = (((1 as u64)) as i32);
__init[0].event = Some(dmic_swr_ctrl);
__init[0].event_flags = (((9 as i32)) as u16);
__init[1].id = (((5 as i32)) as u32);
__init[1].name = ((b"SWR_DMIC_VA_MIXER\0".as_ptr()) as *const u8);
__init[1].reg = ((1 as i32)).wrapping_neg();
__init[1].mask = (((1 as i32)) as u32);
__init[1].shift = (((1 as i32)) as u8);
__init[1].on_val = (((1 as i32)) as u32);
__init[1].off_val = (0 as u32);
__init[1].kcontrol_news = (((((&raw const (va_dmic_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[1].num_kcontrols = (((1 as u64)) as i32);
__init[1].event = Some(dmic_swr_ctrl);
__init[1].event_flags = (((9 as i32)) as u16);
__init[2].id = (0 as u32);
__init[2].name = ((b"SWR_DMIC\0".as_ptr()) as *const u8);
__init[2].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[2].num_kcontrols = (0 as i32);
__init[2].reg = ((1 as i32)).wrapping_neg();
__init[3].id = (0 as u32);
__init[3].name = ((b"VA_SWR_DMIC\0".as_ptr()) as *const u8);
__init[3].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[3].num_kcontrols = (0 as i32);
__init[3].reg = ((1 as i32)).wrapping_neg();
__init[4].id = (((8 as i32)) as u32);
__init[4].name = ((b"SMIC_PORT_EN\0".as_ptr()) as *const u8);
__init[4].reg = ((1 as i32)).wrapping_neg();
__init[4].mask = (((1 as i32)) as u32);
__init[4].shift = (0 as u8);
__init[4].on_val = (((1 as i32)) as u32);
__init[4].off_val = (0 as u32);
__init[4].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[4].num_kcontrols = (0 as i32);
__init[4].event = Some(swr_dmic_port_enable);
__init[4].event_flags = (((6 as i32)) as u16);
__init[5].id = (((8 as i32)) as u32);
__init[5].name = ((b"SMIC_VA_PORT_EN\0".as_ptr()) as *const u8);
__init[5].reg = ((1 as i32)).wrapping_neg();
__init[5].mask = (((1 as i32)) as u32);
__init[5].shift = (((1 as i32)) as u8);
__init[5].on_val = (((1 as i32)) as u32);
__init[5].off_val = (0 as u32);
__init[5].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[5].num_kcontrols = (0 as i32);
__init[5].event = Some(swr_dmic_port_enable);
__init[5].event_flags = (((6 as i32)) as u16);
__init[6].id = (((1 as i32)) as u32);
__init[6].name = ((b"SWR_DMIC_OUTPUT\0".as_ptr()) as *const u8);
__init[6].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[6].num_kcontrols = (0 as i32);
__init[6].reg = ((1 as i32)).wrapping_neg();
__init[7].id = (((1 as i32)) as u32);
__init[7].name = ((b"SWR_DMIC_VA_OUTPUT\0".as_ptr()) as *const u8);
__init[7].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[7].num_kcontrols = (0 as i32);
__init[7].reg = ((1 as i32)).wrapping_neg();
__init } };
    pub static swr_dmic_audio_map: [snd_soc_dapm_route; 6] = unsafe { { let mut __init: [snd_soc_dapm_route; 6] = core::mem::zeroed();
__init[0].sink = ((b"SWR_DMIC_MIXER\0".as_ptr()) as *const u8);
__init[0].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[0].source = ((b"SWR_DMIC\0".as_ptr()) as *const u8);
__init[1].sink = ((b"SMIC_PORT_EN\0".as_ptr()) as *const u8);
__init[1].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[1].source = ((b"SWR_DMIC_MIXER\0".as_ptr()) as *const u8);
__init[2].sink = ((b"SWR_DMIC_OUTPUT\0".as_ptr()) as *const u8);
__init[2].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[2].source = ((b"SMIC_PORT_EN\0".as_ptr()) as *const u8);
__init[3].sink = ((b"SWR_DMIC_VA_MIXER\0".as_ptr()) as *const u8);
__init[3].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[3].source = ((b"VA_SWR_DMIC\0".as_ptr()) as *const u8);
__init[4].sink = ((b"SMIC_VA_PORT_EN\0".as_ptr()) as *const u8);
__init[4].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[4].source = ((b"SWR_DMIC_VA_MIXER\0".as_ptr()) as *const u8);
__init[5].sink = ((b"SWR_DMIC_VA_OUTPUT\0".as_ptr()) as *const u8);
__init[5].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[5].source = ((b"SMIC_VA_PORT_EN\0".as_ptr()) as *const u8);
__init } };
    pub static soc_codec_dev_swr_dmic: snd_soc_component_driver = unsafe { { let mut __init: snd_soc_component_driver = core::mem::zeroed();
__init.name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init.probe = Some(swr_dmic_codec_probe);
__init.remove = Some(swr_dmic_codec_remove);
__init.controls = (((((&raw const (swr_dmic_snd_controls))) as *const [snd_kcontrol_new; 2])) as *const snd_kcontrol_new);
__init.num_controls = (((2 as u64)) as u32);
__init.dapm_widgets = (((&raw const (swr_dmic_dapm_widgets))) as *const snd_soc_dapm_widget);
__init.num_dapm_widgets = (((8 as u64)) as u32);
__init.dapm_routes = (((&raw const (swr_dmic_audio_map))) as *const snd_soc_dapm_route);
__init.num_dapm_routes = (((6 as u64)) as u32);
__init } };
    pub static mut swr_dmic_dai: [snd_soc_dai_driver; 1] = unsafe { { let mut __init: [snd_soc_dai_driver; 1] = core::mem::zeroed();
__init[0].name = ((b"\0".as_ptr()) as *const u8);
__init[0].id = (0 as u32);
__init[0].capture.stream_name = ((b"\0".as_ptr()) as *const u8);
__init[0].capture.rates = (5290 as u32);
__init[0].capture.formats = (1092 as u64);
__init[0].capture.rate_max = (((192000 as i32)) as u32);
__init[0].capture.rate_min = (((8000 as i32)) as u32);
__init[0].capture.channels_min = (((1 as i32)) as u32);
__init[0].capture.channels_max = (((2 as i32)) as u32);
__init } };
    pub static swr_dmic_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(swr_dmic_suspend);
__init.resume = Some(swr_dmic_resume);
__init.freeze = Some(swr_dmic_suspend);
__init.thaw = Some(swr_dmic_resume);
__init.poweroff = Some(swr_dmic_suspend);
__init.restore = Some(swr_dmic_resume);
__init } };
    pub static swr_dmic_id: [swr_device_id; 2] = unsafe { { let mut __init: [swr_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 115u8;
__init[0].name[1] = 119u8;
__init[0].name[2] = 114u8;
__init[0].name[3] = 45u8;
__init[0].name[4] = 100u8;
__init[0].name[5] = 109u8;
__init[0].name[6] = 105u8;
__init[0].name[7] = 99u8;
__init[0].driver_data = (0 as u64);
__init } };
    pub static swr_dmic_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 115u8;
__init[0].compatible[6] = 119u8;
__init[0].compatible[7] = 114u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 100u8;
__init[0].compatible[10] = 109u8;
__init[0].compatible[11] = 105u8;
__init[0].compatible[12] = 99u8;
__init } };
    pub static mut swr_dmic_driver: swr_driver = unsafe { { let mut __init: swr_driver = core::mem::zeroed();
__init.driver.name = ((b"swr-dmic\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.pm = (((&raw const (swr_dmic_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (swr_dmic_dt_match))) as *const of_device_id);
__init.probe = Some(swr_dmic_probe);
__init.remove = Some(swr_dmic_remove);
__init.id_table = (((&raw const (swr_dmic_id))) as *const swr_device_id);
__init } };
}
use __globals::swr_master_channel_map;
pub use __globals::codec_name_list;
pub use __globals::dai_name_list;
pub use __globals::aif_name_list;
use __globals::tx_master_port_text;
use __globals::tx_master_port_enum;
use __globals::swr_dmic_snd_controls;
use __globals::__kforge_cl_0;
use __globals::dmic_switch;
use __globals::__kforge_cl_1;
use __globals::va_dmic_switch;
use __globals::swr_dmic_dapm_widgets;
use __globals::swr_dmic_audio_map;
use __globals::soc_codec_dev_swr_dmic;
use __globals::swr_dmic_dai;
use __globals::swr_dmic_pm_ops;
use __globals::swr_dmic_id;
use __globals::swr_dmic_dt_match;
use __globals::swr_dmic_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, swr_dmic_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, swr_dmic_exit");

// source line 110
#[inline(always)]
unsafe extern "C" fn swr_dmic_tx_get_slave_port_type_idx(mut wname: *const u8, mut port_idx: *mut u32) -> i32 {
    let mut port_type: u8 = 0 as u8;
    if !(strnstr(wname, ((b"HIFI\0".as_ptr()) as *const u8), strlen(wname))).is_null() {
        port_type = (0 as u8);
    } else {
        if !(strnstr(wname, ((b"LP\0".as_ptr()) as *const u8), strlen(wname))).is_null() {
            port_type = (((1 as i32)) as u8);
        } else {
            return ((22 as i32)).wrapping_neg();
        }
    }
    (*(port_idx)) = ((port_type) as u32);
    return (0 as i32);
}

// source line 126
#[inline(always)]
unsafe extern "C" fn swr_dmic_get_master_port_val(mut port: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((15 as u64)))) { break '__kf_loop_1; }
            if ((port) == ((*((((&raw mut (swr_master_channel_map))) as *mut i32)).wrapping_offset((i) as isize)))) {
                return i;
            }
        }
    }
    return (0 as i32);
}

// source line 136
unsafe extern "C" fn swr_dmic_tx_master_port_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut swr_dmic: *mut swr_dmic_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_dmic_priv);
    let mut ret: i32 = (0 as i32);
    let mut slave_port_idx: u32 = (((2 as i32)) as u32);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component)) == (component)) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_dmic_tx_master_port_get\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: swr dmic component is NULL\n\0".as_ptr()) as *const u8), ((b"swr_dmic_tx_master_port_get\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    swr_dmic = ((snd_soc_component_get_drvdata(component)) as *mut swr_dmic_priv);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_dmic_priv)) == (swr_dmic)) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_dmic_tx_master_port_get\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: swr_dmic_priv is NULL\n\0".as_ptr()) as *const u8), ((b"swr_dmic_tx_master_port_get\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    ret = swr_dmic_tx_get_slave_port_type_idx((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), (((&raw mut (slave_port_idx))) as *mut u32));
    if (ret) != 0 {
        {  };
        return ret;
    }
    if ((slave_port_idx) >= ((((2 as i32)) as u32))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_dmic_tx_master_port_get\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: invalid slave port id\n\0".as_ptr()) as *const u8), ((b"swr_dmic_tx_master_port_get\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((swr_dmic_get_master_port_val((((*((((&raw mut (*(swr_dmic)).tx_master_port_map)) as *mut u8)).wrapping_offset((slave_port_idx) as isize))) as i32))) as i64);
    {  };
    return (0 as i32);
}

// source line 178
unsafe extern "C" fn swr_dmic_tx_master_port_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut swr_dmic: *mut swr_dmic_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_dmic_priv);
    let mut ret: i32 = (0 as i32);
    let mut slave_port_idx: u32 = (((2 as i32)) as u32);
    let mut idx: u32 = (0 as u32);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component)) == (component)) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_dmic_tx_master_port_put\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: swr dmic component is NULL\n\0".as_ptr()) as *const u8), ((b"swr_dmic_tx_master_port_put\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    swr_dmic = ((snd_soc_component_get_drvdata(component)) as *mut swr_dmic_priv);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_dmic_priv)) == (swr_dmic)) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_dmic_tx_master_port_put\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: swr_dmic_priv is NULL\n\0".as_ptr()) as *const u8), ((b"swr_dmic_tx_master_port_put\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    ret = swr_dmic_tx_get_slave_port_type_idx((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), (((&raw mut (slave_port_idx))) as *mut u32));
    if (ret) != 0 {
        {  };
        return ret;
    }
    if ((slave_port_idx) >= ((((2 as i32)) as u32))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_dmic_tx_master_port_put\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: invalid slave port id\n\0".as_ptr()) as *const u8), ((b"swr_dmic_tx_master_port_put\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    idx = (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    if ((((idx) < ((0 as u32)))) || (((((idx) as u64)) >= ((15 as u64))))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(swr_dmic)).tx_master_port_map)) as *mut u8)).wrapping_offset((slave_port_idx) as isize)) = (((*((((&raw mut (swr_master_channel_map))) as *mut i32)).wrapping_offset((idx) as isize))) as u8);
    {  };
    return (0 as i32);
}

// source line 224
unsafe extern "C" fn swr_dmic_port_enable(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut swr_dmic: *mut swr_dmic_priv = ((snd_soc_component_get_drvdata(component)) as *mut swr_dmic_priv);
    let mut ch_mask: u8 = (((1 as i32)) as u8);
    let mut num_port: u8 = (((1 as i32)) as u8);
    let mut port_id: u8 = (*(w)).shift;
    let mut port_type: u8 = (*((((&raw mut (*(swr_dmic)).tx_master_port_map)) as *mut u8)).wrapping_offset((port_id) as isize));
    match ((event) as i128) {
        2 => '__kf_sw_1: {
            ret = swr_slvdev_datapath_control((*(swr_dmic)).swr_slave, (*((*(swr_dmic)).swr_slave)).dev_num, ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = swr_disconnect_port((*(swr_dmic)).swr_slave, (((&raw mut (port_id))) as *mut u8), num_port, (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (port_type))) as *mut u8));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ret;
}

// source line 252
unsafe extern "C" fn dmic_swr_ctrl(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut swr_dmic: *mut swr_dmic_priv = ((snd_soc_component_get_drvdata(component)) as *mut swr_dmic_priv);
    let mut num_ch: u8 = (((1 as i32)) as u8);
    let mut ch_mask: u8 = (((1 as i32)) as u8);
    let mut ch_rate: u32 = (((4800000 as i32)) as u32);
    let mut num_port: u8 = (((1 as i32)) as u8);
    let mut port_type: u8 = (0 as u8);
    let mut port_id: u8 = (*(w)).shift;
    if ((((port_id) as i32)) >= ((2 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"dmic_swr_ctrl\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: invalid port id: %d\n\0".as_ptr()) as *const u8), ((b"dmic_swr_ctrl\0".as_ptr()) as *const u8), ((port_id) as i32));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((port_id) as i32)) == ((0 as i32))) {
        ch_rate = (((2400000 as i32)) as u32);
    } else {
        ch_rate = (((600000 as i32)) as u32);
    }
    port_type = (*((((&raw mut (*(swr_dmic)).tx_master_port_map)) as *mut u8)).wrapping_offset((port_id) as isize));
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            ret = swr_connect_port((*(swr_dmic)).swr_slave, (((&raw mut (port_id))) as *mut u8), num_port, (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (ch_rate))) as *mut u32), (((&raw mut (num_ch))) as *mut u8), (((&raw mut (port_type))) as *mut u8));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            ret = swr_slvdev_datapath_control((*(swr_dmic)).swr_slave, (*((*(swr_dmic)).swr_slave)).dev_num, ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ret;
}

// source line 308
unsafe extern "C" fn swr_dmic_parse_port_params(mut dev: *mut device, mut prop: *mut u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut dt_array: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut map_size: u32 = 0 as u32;
    let mut max_uc: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut cnt: u32 = 0 as u32;
    let mut map: *mut [[swr_port_params; 2]; 4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[swr_port_params; 2]; 4]);
    let mut map_uc: *mut [swr_dev_frame_config; 4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [swr_dev_frame_config; 4]);
    let mut swr_dmic: *mut swr_dmic_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_dmic_priv);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_port_map: {
        '__lbl_err_alloc: {
            '__lbl_err_pdata_fail: {
                ret = (0 as i32);
                cnt = (0 as u32);
                swr_dmic = ((dev_get_drvdata(((dev) as *const device))) as *mut swr_dmic_priv);
                map = (((&raw mut (*(swr_dmic)).tx_port_params)) as *mut [[swr_port_params; 2]; 4]);
                map_uc = (((&raw mut (*(swr_dmic)).swr_tx_port_params)) as *mut [swr_dev_frame_config; 4]);
                if (!(!(of_find_property((((*(dev)).of_node) as *const device_node), ((prop) as *const u8), (((((&raw mut (map_size))) as *mut u32)) as *mut i32))).is_null())) {
                    { {
}
_dev_err(((dev) as *const device), ((b"missing port mapping prop %s\n\0".as_ptr()) as *const u8), prop);
 };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_err_port_map;
                }
                max_uc = (({ let __a: u64 = ((map_size) as u64); let __b: u64 = (16 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                if ((max_uc) != ((((4 as i32)) as u32))) {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s:port params not provided for all usecases\n\0".as_ptr()) as *const u8), ((b"swr_dmic_parse_port_params\0".as_ptr()) as *const u8));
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
_dev_err(((dev) as *const device), ((b"%s: Failed to read  port mapping from prop %s\n\0".as_ptr()) as *const u8), ((b"swr_dmic_parse_port_params\0".as_ptr()) as *const u8), prop);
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
                                { {
}
_dev_err(((dev) as *const device), ((b"%s: port %d, uc: %d, offset1:%d, lane: %d\n\0".as_ptr()) as *const u8), ((b"swr_dmic_parse_port_params\0".as_ptr()) as *const u8), j, i, (*(dt_array).wrapping_offset((cnt) as isize)), (*(dt_array).wrapping_offset((((cnt).wrapping_add((((1 as i32)) as u32)))) as isize)));
 };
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

// source line 435
unsafe extern "C" fn swr_dmic_codec_probe(mut component: *mut snd_soc_component) -> i32 {
    let mut swr_dmic: *mut swr_dmic_priv = ((snd_soc_component_get_drvdata(component)) as *mut swr_dmic_priv);
    let mut dapm: *mut snd_soc_dapm_context = snd_soc_component_to_dapm(component);
    let mut w_name: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    if (!(!(swr_dmic).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(swr_dmic)).component = component;
    if (!(!((*(component)).name_prefix).is_null())) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: component prefix is NULL\n\0".as_ptr()) as *const u8), ((b"swr_dmic_codec_probe\0".as_ptr()) as *const u8));
 };
        return ((517 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (w_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    sized_strscpy((((&raw mut (w_name))) as *mut u8), (*(component)).name_prefix, (40 as u64));
    strlcat((((&raw mut (w_name))) as *mut u8), ((b" \0".as_ptr()) as *const u8), (40u64));
    strlcat((((&raw mut (w_name))) as *mut u8), ((*((*(swr_dmic)).dai_driver)).capture).stream_name, (40u64));
    snd_soc_dapm_ignore_suspend(dapm, (((((&raw mut (w_name))) as *mut u8)) as *const u8));
    memset((((((&raw mut (w_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    sized_strscpy((((&raw mut (w_name))) as *mut u8), (*(component)).name_prefix, (40 as u64));
    strlcat((((&raw mut (w_name))) as *mut u8), ((b" SWR_DMIC\0".as_ptr()) as *const u8), (40u64));
    snd_soc_dapm_ignore_suspend(dapm, (((((&raw mut (w_name))) as *mut u8)) as *const u8));
    memset((((((&raw mut (w_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    sized_strscpy((((&raw mut (w_name))) as *mut u8), (*(component)).name_prefix, (40 as u64));
    strlcat((((&raw mut (w_name))) as *mut u8), ((b" SMIC_PORT_EN\0".as_ptr()) as *const u8), (40u64));
    snd_soc_dapm_ignore_suspend(dapm, (((((&raw mut (w_name))) as *mut u8)) as *const u8));
    memset((((((&raw mut (w_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    sized_strscpy((((&raw mut (w_name))) as *mut u8), (*(component)).name_prefix, (40 as u64));
    strlcat((((&raw mut (w_name))) as *mut u8), ((b" SWR_DMIC_OUTPUT\0".as_ptr()) as *const u8), (40u64));
    snd_soc_dapm_ignore_suspend(dapm, (((((&raw mut (w_name))) as *mut u8)) as *const u8));
    memset((((((&raw mut (w_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    sized_strscpy((((&raw mut (w_name))) as *mut u8), (*(component)).name_prefix, (40 as u64));
    strlcat((((&raw mut (w_name))) as *mut u8), ((b" VA_SWR_DMIC\0".as_ptr()) as *const u8), (40u64));
    snd_soc_dapm_ignore_suspend(dapm, (((((&raw mut (w_name))) as *mut u8)) as *const u8));
    memset((((((&raw mut (w_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    sized_strscpy((((&raw mut (w_name))) as *mut u8), (*(component)).name_prefix, (40 as u64));
    strlcat((((&raw mut (w_name))) as *mut u8), ((b" SMIC_VA_PORT_EN\0".as_ptr()) as *const u8), (40u64));
    snd_soc_dapm_ignore_suspend(dapm, (((((&raw mut (w_name))) as *mut u8)) as *const u8));
    memset((((((&raw mut (w_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    sized_strscpy((((&raw mut (w_name))) as *mut u8), (*(component)).name_prefix, (40 as u64));
    strlcat((((&raw mut (w_name))) as *mut u8), ((b" SWR_DMIC_VA_OUTPUT\0".as_ptr()) as *const u8), (40u64));
    snd_soc_dapm_ignore_suspend(dapm, (((((&raw mut (w_name))) as *mut u8)) as *const u8));
    snd_soc_dapm_sync(dapm);
    ((*(swr_dmic)).nblock).notifier_call = Some(swr_dmic_event_notify);
    wcd939x_swr_dmic_register_notifier((*(swr_dmic)).supply_component, (((&raw mut (*(swr_dmic)).nblock)) as *mut notifier_block), ((1 as i32)) != 0);
    return (0 as i32);
}

// source line 503
unsafe extern "C" fn swr_dmic_codec_remove(mut component: *mut snd_soc_component) {
    let mut swr_dmic: *mut swr_dmic_priv = ((snd_soc_component_get_drvdata(component)) as *mut swr_dmic_priv);
    (*(swr_dmic)).component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    return;
}

// source line 524
unsafe extern "C" fn enable_wcd_codec_supply(mut swr_dmic: *mut swr_dmic_priv, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut micb_num: i32 = (((*(swr_dmic)).micb_num) as i32);
    let mut component: *mut snd_soc_component = (*(swr_dmic)).supply_component;
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"enable_wcd_codec_supply\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"enable_wcd_codec_supply\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    if enable {
        rc = wcd939x_codec_force_enable_micbias_v2(component, (1 as i32), micb_num);
    } else {
        rc = wcd939x_codec_force_enable_micbias_v2(component, (8 as i32), micb_num);
    }
    return rc;
}

// source line 556
unsafe extern "C" fn swr_dmic_parse_supply(mut np: *mut device_node, mut swr_dmic: *mut swr_dmic_priv) -> i32 {
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    if (((!(!(np).is_null()))) || ((!(!(swr_dmic).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    pdev = of_find_device_by_node(np);
    if (!(!(pdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(swr_dmic)).supply_component = snd_soc_component_lookup((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    return (0 as i32);
}

// source line 593
unsafe extern "C" fn swr_dmic_event_notify(mut block: *mut notifier_block, mut val: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut event: u16 = ((((val) & ((((65535 as i32)) as u64)))) as u16);
    let mut ret: i32 = (0 as i32);
    let mut swr_dmic: *mut swr_dmic_priv = { {
}
(((((((block) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((176 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut swr_dmic_priv) };
    match ((((event) as i32)) as i128) {
        0 => '__kf_sw_1: {
            ret = swr_dmic_down((*(swr_dmic)).swr_slave);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = swr_dmic_up((*(swr_dmic)).swr_slave);
            if (!((ret) != 0)) {
                ret = swr_dmic_reset((*(swr_dmic)).swr_slave);
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ret;
}

// source line 624
unsafe extern "C" fn swr_dmic_probe(mut pdev: *mut swr_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut swr_devnum: u8 = 0 as u8;
    let mut dev_index: i32 = 0 as i32;
    let mut swr_dmic: *mut swr_dmic_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_dmic_priv);
    let mut swr_dmic_codec_name_of: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut num_retry: i32 = 0 as i32;
    '__lbl_err: {
        '__lbl_dev_err: {
            ret = (0 as i32);
            i = (0 as i32);
            swr_devnum = (0 as u8);
            dev_index = ((1 as i32)).wrapping_neg();
            swr_dmic = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_dmic_priv);
            swr_dmic_codec_name_of = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
            component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
            num_retry = (5 as i32);
            swr_dmic = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (200u64), (3264 as u32))) as *mut swr_dmic_priv);
            if (!(!(swr_dmic).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,swr-dmic-supply\0".as_ptr()) as *const u8), (((&raw mut (*(swr_dmic)).micb_num)) as *mut u32));
            if (ret) != 0 {
                {  };
                break '__lbl_err;
            }
            (*(swr_dmic)).wcd_handle = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,wcd-handle\0".as_ptr()) as *const u8), (0 as i32));
            if (!(!((*(swr_dmic)).wcd_handle).is_null())) {
                {  };
                (*(swr_dmic)).is_wcd_supply = ((0 as i32)) != 0;
            } else {
                swr_dmic_parse_supply((*(swr_dmic)).wcd_handle, swr_dmic);
                (*(swr_dmic)).is_wcd_supply = ((1 as i32)) != 0;
            }
            if (*(swr_dmic)).is_wcd_supply {
                ret = enable_wcd_codec_supply(swr_dmic, ((1 as i32)) != 0);
                if (ret) != 0 {
                    ret = ((517 as i32)).wrapping_neg();
                    (*(swr_dmic)).is_wcd_supply = ((0 as i32)) != 0;
                    (*(swr_dmic)).wcd_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
                    break '__lbl_err;
                }
                { let __lp = ((&raw mut (*(swr_dmic)).is_en_supply)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            }
            swr_set_dev_data(pdev, ((swr_dmic) as *mut core::ffi::c_void));
            (*(swr_dmic)).swr_slave = pdev;
            ret = of_property_read_string(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,codec-name\0".as_ptr()) as *const u8), (((&raw mut (swr_dmic_codec_name_of))) as *mut *const u8));
            if (ret) != 0 {
                {  };
                break '__lbl_dev_err;
            }
            ret = swr_dmic_parse_port_params((((&raw mut (*(pdev)).dev)) as *mut device), ((b"qcom,swr-tx-port-params\0".as_ptr()) as *mut u8));
            if (ret) != 0 {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Parsing %s failed in node %s\n\0".as_ptr()) as *const u8), ((b"swr_dmic_probe\0".as_ptr()) as *const u8), ((b"qcom,swr-tx-port-params\0".as_ptr()) as *mut u8), (*(((*(pdev)).dev).of_node)).full_name);
 };
                break '__lbl_dev_err;
            }
            usleep_range((((5000 as i32)) as u64), (((5010 as i32)) as u64));
            '__kf_loop_1: loop {
                '__kf_dw_1: {
                    usleep_range((((100 as i32)) as u64), (((110 as i32)) as u64));
                    ret = swr_get_logical_dev_num(pdev, (*(pdev)).addr, (((&raw mut (swr_devnum))) as *mut u8));
                }
                if !((((ret) != 0) && (({ let __old = num_retry; let __nv = (__old).wrapping_sub(1); num_retry = __nv; __nv }) != 0))) { break '__kf_loop_1; }
            }
            if (ret) != 0 {
                { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s get devnum %d for dev addr %llx failed\n\0".as_ptr()) as *const u8), ((b"swr_dmic_probe\0".as_ptr()) as *const u8), ((swr_devnum) as i32), (*(pdev)).addr);
 };
                ret = ((517 as i32)).wrapping_neg();
                if (((*(swr_dmic)).is_en_supply) == ((1 as i32))) {
                    enable_wcd_codec_supply(swr_dmic, ((0 as i32)) != 0);
                    { let __lp = ((&raw mut (*(swr_dmic)).is_en_supply)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
                }
                (*(swr_dmic)).is_wcd_supply = ((0 as i32)) != 0;
                (*(swr_dmic)).wcd_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
                break '__lbl_err;
            }
            (*(pdev)).dev_num = swr_devnum;
            swr_init_port_params(pdev, (((2 as i32)) as u32), (((&raw mut (*(swr_dmic)).swr_tx_port_params)) as *mut swr_dev_frame_config));
            (*(swr_dmic)).driver = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (392u64), (3264 as u32))) as *mut snd_soc_component_driver);
            if (!(!((*(swr_dmic)).driver).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_dev_err;
            }
            memcpy((((*(swr_dmic)).driver) as *mut core::ffi::c_void), (((((&raw const (soc_codec_dev_swr_dmic))) as *const snd_soc_component_driver)) as *const core::ffi::c_void), (392u64));
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_2; }
                    if (!((strcmp(swr_dmic_codec_name_of, (*((((&raw mut (codec_name_list))) as *mut *const u8)).wrapping_offset((i) as isize)))) != 0)) {
                        dev_index = i;
                        break '__kf_loop_2;
                    }
                }
            }
            if ((dev_index) < ((0 as i32))) {
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_dev_err;
            }
            (*((*(swr_dmic)).driver)).name = (*((((&raw mut (codec_name_list))) as *mut *const u8)).wrapping_offset((dev_index) as isize));
            (*(swr_dmic)).dai_driver = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (208u64), (3264 as u32))) as *mut snd_soc_dai_driver);
            if (!(!((*(swr_dmic)).dai_driver).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_dev_err;
            }
            memcpy((((*(swr_dmic)).dai_driver) as *mut core::ffi::c_void), (((((&raw mut (swr_dmic_dai))) as *mut snd_soc_dai_driver)) as *const core::ffi::c_void), (208u64));
            (*((*(swr_dmic)).dai_driver)).id = ((dev_index) as u32);
            (*((*(swr_dmic)).dai_driver)).name = (*((((&raw mut (dai_name_list))) as *mut *const u8)).wrapping_offset((dev_index) as isize));
            ((*((*(swr_dmic)).dai_driver)).capture).stream_name = (*((((&raw mut (aif_name_list))) as *mut *const u8)).wrapping_offset((dev_index) as isize));
            ret = snd_soc_register_component((((&raw mut (*(pdev)).dev)) as *mut device), (((*(swr_dmic)).driver) as *const snd_soc_component_driver), (*(swr_dmic)).dai_driver, (1 as i32));
            if (ret) != 0 {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Codec registration failed\n\0".as_ptr()) as *const u8), ((b"swr_dmic_probe\0".as_ptr()) as *const u8));
 };
                break '__lbl_dev_err;
            }
            component = snd_soc_component_lookup((((&raw mut (*(pdev)).dev)) as *mut device), (*((*(swr_dmic)).driver)).name);
            if (!(!(component).is_null())) {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: could not find swr_dmic component\n\0".as_ptr()) as *const u8), ((b"swr_dmic_probe\0".as_ptr()) as *const u8));
 };
                break '__lbl_dev_err;
            }
            (*(swr_dmic)).component = component;
            return (0 as i32);
        } // label: dev_err
        if (((*(swr_dmic)).is_en_supply) == ((1 as i32))) {
            enable_wcd_codec_supply(swr_dmic, ((0 as i32)) != 0);
            { let __lp = ((&raw mut (*(swr_dmic)).is_en_supply)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
        }
        (*(swr_dmic)).is_wcd_supply = ((0 as i32)) != 0;
        (*(swr_dmic)).wcd_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        swr_remove_device(pdev);
    } // label: err
    return ret;
    0 as i32
}

// source line 790
unsafe extern "C" fn swr_dmic_remove(mut pdev: *mut swr_device) -> i32 {
    let mut swr_dmic: *mut swr_dmic_priv = ((swr_get_dev_data(((pdev) as *const swr_device))) as *mut swr_dmic_priv);
    if (!(!(swr_dmic).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: swr_dmic is NULL\n\0".as_ptr()) as *const u8), ((b"swr_dmic_remove\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(swr_dmic)).is_en_supply) == ((1 as i32))) {
        enable_wcd_codec_supply(swr_dmic, ((0 as i32)) != 0);
        { let __lp = ((&raw mut (*(swr_dmic)).is_en_supply)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
    }
    snd_soc_unregister_component_by_driver((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_soc_component_driver));
    swr_set_dev_data(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 808
unsafe extern "C" fn swr_dmic_up(mut pdev: *mut swr_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut swr_dmic: *mut swr_dmic_priv = ((swr_get_dev_data(((pdev) as *const swr_device))) as *mut swr_dmic_priv);
    if (!(!(swr_dmic).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_dmic_up\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: swr_dmic is NULL\n\0".as_ptr()) as *const u8), ((b"swr_dmic_up\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(swr_dmic)).is_en_supply)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    if (((*(swr_dmic)).is_en_supply) == ((1 as i32))) {
        ret = enable_wcd_codec_supply(swr_dmic, ((1 as i32)) != 0);
    }
    return ret;
}

// source line 826
unsafe extern "C" fn swr_dmic_down(mut pdev: *mut swr_device) -> i32 {
    let mut swr_dmic: *mut swr_dmic_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_dmic_priv);
    let mut ret: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_done: {
        ret = (0 as i32);
        swr_dmic = ((swr_get_dev_data(((pdev) as *const swr_device))) as *mut swr_dmic_priv);
        if (!(!(swr_dmic).is_null())) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_dmic_down\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: swr_dmic is NULL\n\0".as_ptr()) as *const u8), ((b"swr_dmic_down\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {  };
        { let __lp = ((&raw mut (*(swr_dmic)).is_en_supply)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
        if (((*(swr_dmic)).is_en_supply) < ((0 as i32))) {
            { {
}
_dev_warn((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: mismatch in supply count %d\n\0".as_ptr()) as *const u8), ((b"swr_dmic_down\0".as_ptr()) as *const u8), (*(swr_dmic)).is_en_supply);
 };
            (*(swr_dmic)).is_en_supply = (0 as i32);
            break '__lbl_done;
        }
        if (!(((*(swr_dmic)).is_en_supply) != 0)) {
            enable_wcd_codec_supply(swr_dmic, ((0 as i32)) != 0);
        }
    } // label: done
    return ret;
    0 as i32
}

// source line 853
unsafe extern "C" fn swr_dmic_reset(mut pdev: *mut swr_device) -> i32 {
    let mut swr_dmic: *mut swr_dmic_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut swr_dmic_priv);
    let mut retry: u8 = (((5 as i32)) as u8);
    let mut devnum: u8 = (0 as u8);
    swr_dmic = ((swr_get_dev_data(((pdev) as *const swr_device))) as *mut swr_dmic_priv);
    if (!(!(swr_dmic).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_dmic_reset\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: swr_dmic is NULL\n\0".as_ptr()) as *const u8), ((b"swr_dmic_reset\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    '__kf_loop_1: while (((swr_get_logical_dev_num(pdev, (*(pdev)).addr, (((&raw mut (devnum))) as *mut u8))) != 0) && (((({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) as i32)) != 0)) {
        usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
    }
    (*(pdev)).dev_num = devnum;
    {  };
    return (0 as i32);
}

// source line 876
unsafe extern "C" fn swr_dmic_suspend(mut dev: *mut device) -> i32 {
    {  };
    return (0 as i32);
}

// source line 882
unsafe extern "C" fn swr_dmic_resume(mut dev: *mut device) -> i32 {
    let mut swr_dmic: *mut swr_dmic_priv = ((swr_get_dev_data(((to_swr_device(dev)) as *const swr_device))) as *mut swr_dmic_priv);
    if (!(!(swr_dmic).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"swr_dmic_resume\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: swr_dmic private data is NULL\n\0".as_ptr()) as *const u8), ((b"swr_dmic_resume\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    return (0 as i32);
}

// source line 923
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn swr_dmic_init() -> i32 {
    return swr_driver_register((((&raw mut (swr_dmic_driver))) as *mut swr_driver));
}

// source line 928
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn swr_dmic_exit() {
    swr_driver_unregister((((&raw mut (swr_dmic_driver))) as *mut swr_driver));
}

