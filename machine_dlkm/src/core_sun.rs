// ===========================================================================
// LAYER 1: Module Core Logic — sun
// Source: qcom/opensource/audio-kernel/asoc/sun.c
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
    pub static mut probe_cout: i32 = (0 as i32);
    pub static mut smartpa_num: u8 = (0 as u8);
    pub static mut smartpa_type: [u8; 24] = [110u8, 111u8, 110u8, 101u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
    pub static tdm_rx0_id: i32 = (5 as i32);
    pub static tdm_rx1_id: i32 = (6 as i32);
    pub static tdm_tx_id: i32 = (5 as i32);
    pub static mut smartpa_cust_name: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"none\0".as_ptr()) as *const u8);
__init[1] = ((b"fs19xx\0".as_ptr()) as *const u8);
__init[2] = ((b"sia91xx\0".as_ptr()) as *const u8);
__init[3] = ((b"aw882xx\0".as_ptr()) as *const u8);
__init } };
    pub static mut tdm_rx_dailink_name: [*const u8; 8] = unsafe { { let mut __init: [*const u8; 8] = core::mem::zeroed();
__init[0] = ((b"TDM-LPAIF-RX-PRIMARY\0".as_ptr()) as *const u8);
__init[1] = ((b"TDM-LPAIF-RX-SECONDARY\0".as_ptr()) as *const u8);
__init[2] = ((b"TDM-LPAIF_AUD-RX-SECONDARY\0".as_ptr()) as *const u8);
__init[3] = ((b"TDM-LPAIF_WSA-RX-PRIMARY\0".as_ptr()) as *const u8);
__init[4] = ((b"TDM-LPAIF_RXTX-RX-PRIMARY\0".as_ptr()) as *const u8);
__init[5] = ((b"TDM-LPAIF_VA-RX-PRIMARY\0".as_ptr()) as *const u8);
__init[6] = ((b"TDM-LPAIF_VA-RX-PRIMARY-VIRT-2\0".as_ptr()) as *const u8);
__init[7] = ((b"TDM-LPAIF_AUD-RX-PRIMARY\0".as_ptr()) as *const u8);
__init } };
    pub static mut tdm_tx_dailink_name: [*const u8; 7] = unsafe { { let mut __init: [*const u8; 7] = core::mem::zeroed();
__init[0] = ((b"TDM-LPAIF-TX-PRIMARY\0".as_ptr()) as *const u8);
__init[1] = ((b"TDM-LPAIF-TX-SECONDARY\0".as_ptr()) as *const u8);
__init[2] = ((b"TDM-LPAIF_AUD-TX-SECONDARY\0".as_ptr()) as *const u8);
__init[3] = ((b"TDM-LPAIF_WSA-TX-PRIMARY\0".as_ptr()) as *const u8);
__init[4] = ((b"TDM-LPAIF_RXTX-TX-PRIMARY\0".as_ptr()) as *const u8);
__init[5] = ((b"TDM-LPAIF_VA-TX-PRIMARY\0".as_ptr()) as *const u8);
__init[6] = ((b"TDM-LPAIF_AUD-TX-PRIMARY\0".as_ptr()) as *const u8);
__init } };
    pub static mut smartpa_count: i32 = (0 as i32);
    #[unsafe(no_mangle)]
    pub static mut smartpa_dails: [snd_soc_dai_link_component; 4] = unsafe { { let mut __init: [snd_soc_dai_link_component; 4] = core::mem::zeroed();
__init } };
    pub static mut is_initial_boot: bool = false;
    pub static mut codec_reg_done: bool = false;
    pub static mut snd_soc_card_sun_msm: snd_soc_card = unsafe { core::mem::zeroed() };
    pub static mut dmic_0_1_gpio_cnt: i32 = 0 as i32;
    pub static mut dmic_2_3_gpio_cnt: i32 = 0 as i32;
    pub static mut dmic_4_5_gpio_cnt: i32 = 0 as i32;
    pub static mut dmic_6_7_gpio_cnt: i32 = 0 as i32;
    pub static mut wcd_mbhc_cfg: wcd_mbhc_config = unsafe { { let mut __init: wcd_mbhc_config = core::mem::zeroed();
__init.read_fw_bin = ((0 as i32)) != 0;
__init.calibration = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init.detect_extn_cable = ((1 as i32)) != 0;
__init.mono_stero_detection = ((0 as i32)) != 0;
__init.swap_gnd_mic = (Option::<unsafe extern "C" fn(*mut snd_soc_component, bool) -> bool>::None);
__init.hs_ext_micbias = ((1 as i32)) != 0;
__init.key_code[0] = (226 as i32);
__init.key_code[1] = (257 as i32);
__init.key_code[2] = (258 as i32);
__init.key_code[3] = (0 as i32);
__init.key_code[4] = (0 as i32);
__init.key_code[5] = (0 as i32);
__init.key_code[6] = (0 as i32);
__init.key_code[7] = (0 as i32);
__init.linein_th = (((5000 as i32)) as u32);
__init.moisture_en = ((0 as i32)) != 0;
__init.mbhc_micbias = (2 as i32);
__init.anc_micbias = (2 as i32);
__init.enable_anc_mic_detect = ((0 as i32)) != 0;
__init.moisture_duty_cycle_en = ((1 as i32)) != 0;
__init } };
    pub static mut __kforge_cl_0: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (0 as i32);
__init.rreg = (0 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (((!((0 as u32)))) as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static msm_common_snd_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"USB Headset Direction\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(usbhs_direction_get);
(*__p)[0].put = (Option::<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>::None);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_0))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut msm_common_be_ops: snd_soc_ops = unsafe { { let mut __init: snd_soc_ops = core::mem::zeroed();
__init.hw_params = Some(msm_common_snd_hw_params);
__init.startup = Some(msm_common_snd_startup);
__init.shutdown = Some(msm_common_snd_shutdown);
__init } };
    pub static msm_int_dapm_widgets: [snd_soc_dapm_widget; 13] = unsafe { { let mut __init: [snd_soc_dapm_widget; 13] = core::mem::zeroed();
__init[0].id = (((12 as i32)) as u32);
__init[0].name = ((b"Analog Mic1\0".as_ptr()) as *const u8);
__init[0].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[0].num_kcontrols = (0 as i32);
__init[0].reg = ((1 as i32)).wrapping_neg();
__init[0].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[0].event_flags = (((9 as i32)) as u16);
__init[1].id = (((12 as i32)) as u32);
__init[1].name = ((b"Analog Mic2\0".as_ptr()) as *const u8);
__init[1].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[1].num_kcontrols = (0 as i32);
__init[1].reg = ((1 as i32)).wrapping_neg();
__init[1].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[1].event_flags = (((9 as i32)) as u16);
__init[2].id = (((12 as i32)) as u32);
__init[2].name = ((b"Analog Mic3\0".as_ptr()) as *const u8);
__init[2].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[2].num_kcontrols = (0 as i32);
__init[2].reg = ((1 as i32)).wrapping_neg();
__init[2].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[2].event_flags = (((9 as i32)) as u16);
__init[3].id = (((12 as i32)) as u32);
__init[3].name = ((b"Analog Mic4\0".as_ptr()) as *const u8);
__init[3].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[3].num_kcontrols = (0 as i32);
__init[3].reg = ((1 as i32)).wrapping_neg();
__init[3].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[3].event_flags = (((9 as i32)) as u16);
__init[4].id = (((12 as i32)) as u32);
__init[4].name = ((b"Analog Mic5\0".as_ptr()) as *const u8);
__init[4].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[4].num_kcontrols = (0 as i32);
__init[4].reg = ((1 as i32)).wrapping_neg();
__init[4].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[4].event_flags = (((9 as i32)) as u16);
__init[5].id = (((12 as i32)) as u32);
__init[5].name = ((b"Digital Mic0\0".as_ptr()) as *const u8);
__init[5].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[5].num_kcontrols = (0 as i32);
__init[5].reg = ((1 as i32)).wrapping_neg();
__init[5].event = Some(msm_dmic_event);
__init[5].event_flags = (((9 as i32)) as u16);
__init[6].id = (((12 as i32)) as u32);
__init[6].name = ((b"Digital Mic1\0".as_ptr()) as *const u8);
__init[6].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[6].num_kcontrols = (0 as i32);
__init[6].reg = ((1 as i32)).wrapping_neg();
__init[6].event = Some(msm_dmic_event);
__init[6].event_flags = (((9 as i32)) as u16);
__init[7].id = (((12 as i32)) as u32);
__init[7].name = ((b"Digital Mic2\0".as_ptr()) as *const u8);
__init[7].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[7].num_kcontrols = (0 as i32);
__init[7].reg = ((1 as i32)).wrapping_neg();
__init[7].event = Some(msm_dmic_event);
__init[7].event_flags = (((9 as i32)) as u16);
__init[8].id = (((12 as i32)) as u32);
__init[8].name = ((b"Digital Mic3\0".as_ptr()) as *const u8);
__init[8].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[8].num_kcontrols = (0 as i32);
__init[8].reg = ((1 as i32)).wrapping_neg();
__init[8].event = Some(msm_dmic_event);
__init[8].event_flags = (((9 as i32)) as u16);
__init[9].id = (((12 as i32)) as u32);
__init[9].name = ((b"Digital Mic4\0".as_ptr()) as *const u8);
__init[9].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[9].num_kcontrols = (0 as i32);
__init[9].reg = ((1 as i32)).wrapping_neg();
__init[9].event = Some(msm_dmic_event);
__init[9].event_flags = (((9 as i32)) as u16);
__init[10].id = (((12 as i32)) as u32);
__init[10].name = ((b"Digital Mic5\0".as_ptr()) as *const u8);
__init[10].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[10].num_kcontrols = (0 as i32);
__init[10].reg = ((1 as i32)).wrapping_neg();
__init[10].event = Some(msm_dmic_event);
__init[10].event_flags = (((9 as i32)) as u16);
__init[11].id = (((12 as i32)) as u32);
__init[11].name = ((b"Digital Mic6\0".as_ptr()) as *const u8);
__init[11].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[11].num_kcontrols = (0 as i32);
__init[11].reg = ((1 as i32)).wrapping_neg();
__init[11].event = Some(msm_dmic_event);
__init[11].event_flags = (((9 as i32)) as u16);
__init[12].id = (((12 as i32)) as u32);
__init[12].name = ((b"Digital Mic7\0".as_ptr()) as *const u8);
__init[12].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[12].num_kcontrols = (0 as i32);
__init[12].reg = ((1 as i32)).wrapping_neg();
__init[12].event = Some(msm_dmic_event);
__init[12].event_flags = (((9 as i32)) as u16);
__init } };
    pub static mut proxy_tx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut proxy_tx_codecs: [snd_soc_dai_link_component; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut proxy_tx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut proxy_tx2_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut proxy_tx2_codecs: [snd_soc_dai_link_component; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut proxy_tx2_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut proxy_rx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut proxy_rx_codecs: [snd_soc_dai_link_component; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut proxy_rx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut usb_audio_rx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut usb_audio_rx_codecs: [snd_soc_dai_link_component; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut usb_audio_rx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut proxy_rx2_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut proxy_rx2_codecs: [snd_soc_dai_link_component; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut proxy_rx2_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut usb_audio_tx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut usb_audio_tx_codecs: [snd_soc_dai_link_component; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut usb_audio_tx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut pcm_dummy_tx0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut pcm_dummy_tx0_codecs: [snd_soc_dai_link_component; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut pcm_dummy_tx0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut pcm_dummy_rx0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut pcm_dummy_rx0_codecs: [snd_soc_dai_link_component; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut pcm_dummy_rx0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut pcm_dummy_tx1_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut pcm_dummy_tx1_codecs: [snd_soc_dai_link_component; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut pcm_dummy_tx1_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_common_be_dai_links: [snd_soc_dai_link; 9] = unsafe { { let mut __init: [snd_soc_dai_link; 9] = core::mem::zeroed();
__init[0].name = ((b"PCM_RT_PROXY-TX-1\0".as_ptr()) as *const u8);
__init[0].stream_name = ((b"PCM_RT_PROXY-TX-1\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].trigger[0] = (((1 as i32)) as u32);
__init[0].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[0].cpus = (((&raw mut (proxy_tx_cpus))) as *mut snd_soc_dai_link_component);
__init[0].num_cpus = (((1 as u64)) as u32);
__init[0].codecs = (((&raw mut (proxy_tx_codecs))) as *mut snd_soc_dai_link_component);
__init[0].num_codecs = (0 as u32);
__init[0].platforms = (((&raw mut (proxy_tx_platforms))) as *mut snd_soc_dai_link_component);
__init[0].num_platforms = (((1 as u64)) as u32);
__init[1].name = ((b"PCM_RT_PROXY-TX-2\0".as_ptr()) as *const u8);
__init[1].stream_name = ((b"PCM_RT_PROXY-TX-2\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].trigger[0] = (((1 as i32)) as u32);
__init[1].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[1].cpus = (((&raw mut (proxy_tx2_cpus))) as *mut snd_soc_dai_link_component);
__init[1].num_cpus = (((1 as u64)) as u32);
__init[1].codecs = (((&raw mut (proxy_tx2_codecs))) as *mut snd_soc_dai_link_component);
__init[1].num_codecs = (0 as u32);
__init[1].platforms = (((&raw mut (proxy_tx2_platforms))) as *mut snd_soc_dai_link_component);
__init[1].num_platforms = (((1 as u64)) as u32);
__init[2].name = ((b"PCM_RT_PROXY-RX-1\0".as_ptr()) as *const u8);
__init[2].stream_name = ((b"PCM_RT_PROXY-RX-1\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[2], (((1 as i32)) as u32));
__init[2].trigger[0] = (((1 as i32)) as u32);
__init[2].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[2], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[2], (((1 as i32)) as u32));
__init[2].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[2].cpus = (((&raw mut (proxy_rx_cpus))) as *mut snd_soc_dai_link_component);
__init[2].num_cpus = (((1 as u64)) as u32);
__init[2].codecs = (((&raw mut (proxy_rx_codecs))) as *mut snd_soc_dai_link_component);
__init[2].num_codecs = (0 as u32);
__init[2].platforms = (((&raw mut (proxy_rx_platforms))) as *mut snd_soc_dai_link_component);
__init[2].num_platforms = (((1 as u64)) as u32);
__init[3].name = ((b"USB_AUDIO-RX\0".as_ptr()) as *const u8);
__init[3].stream_name = ((b"USB_AUDIO-RX\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[3], (((1 as i32)) as u32));
__init[3].trigger[0] = (((1 as i32)) as u32);
__init[3].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[3], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[3], (((1 as i32)) as u32));
__init[3].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[3].cpus = (((&raw mut (usb_audio_rx_cpus))) as *mut snd_soc_dai_link_component);
__init[3].num_cpus = (((1 as u64)) as u32);
__init[3].codecs = (((&raw mut (usb_audio_rx_codecs))) as *mut snd_soc_dai_link_component);
__init[3].num_codecs = (0 as u32);
__init[3].platforms = (((&raw mut (usb_audio_rx_platforms))) as *mut snd_soc_dai_link_component);
__init[3].num_platforms = (((1 as u64)) as u32);
__init[4].name = ((b"PCM_RT_PROXY-RX-2\0".as_ptr()) as *const u8);
__init[4].stream_name = ((b"PCM_RT_PROXY-RX-2\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[4], (((1 as i32)) as u32));
__init[4].trigger[0] = (((1 as i32)) as u32);
__init[4].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[4], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[4], (((1 as i32)) as u32));
__init[4].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[4].cpus = (((&raw mut (proxy_rx2_cpus))) as *mut snd_soc_dai_link_component);
__init[4].num_cpus = (((1 as u64)) as u32);
__init[4].codecs = (((&raw mut (proxy_rx2_codecs))) as *mut snd_soc_dai_link_component);
__init[4].num_codecs = (0 as u32);
__init[4].platforms = (((&raw mut (proxy_rx2_platforms))) as *mut snd_soc_dai_link_component);
__init[4].num_platforms = (((1 as u64)) as u32);
__init[5].name = ((b"USB_AUDIO-TX\0".as_ptr()) as *const u8);
__init[5].stream_name = ((b"USB_AUDIO-TX\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[5], (((1 as i32)) as u32));
__init[5].trigger[0] = (((1 as i32)) as u32);
__init[5].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[5], (((1 as i32)) as u32));
__init[5].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[5].cpus = (((&raw mut (usb_audio_tx_cpus))) as *mut snd_soc_dai_link_component);
__init[5].num_cpus = (((1 as u64)) as u32);
__init[5].codecs = (((&raw mut (usb_audio_tx_codecs))) as *mut snd_soc_dai_link_component);
__init[5].num_codecs = (0 as u32);
__init[5].platforms = (((&raw mut (usb_audio_tx_platforms))) as *mut snd_soc_dai_link_component);
__init[5].num_platforms = (((1 as u64)) as u32);
__init[6].name = ((b"PCM_DUMMY-TX-0\0".as_ptr()) as *const u8);
__init[6].stream_name = ((b"PCM_DUMMY-TX-0\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[6], (((1 as i32)) as u32));
__init[6].trigger[0] = (((1 as i32)) as u32);
__init[6].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[6], (((1 as i32)) as u32));
__init[6].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[6].cpus = (((&raw mut (pcm_dummy_tx0_cpus))) as *mut snd_soc_dai_link_component);
__init[6].num_cpus = (((1 as u64)) as u32);
__init[6].codecs = (((&raw mut (pcm_dummy_tx0_codecs))) as *mut snd_soc_dai_link_component);
__init[6].num_codecs = (0 as u32);
__init[6].platforms = (((&raw mut (pcm_dummy_tx0_platforms))) as *mut snd_soc_dai_link_component);
__init[6].num_platforms = (((1 as u64)) as u32);
__init[7].name = ((b"PCM_DUMMY-RX-0\0".as_ptr()) as *const u8);
__init[7].stream_name = ((b"PCM_DUMMY-RX-0\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[7], (((1 as i32)) as u32));
__init[7].trigger[0] = (((1 as i32)) as u32);
__init[7].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[7], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[7], (((1 as i32)) as u32));
__init[7].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[7].cpus = (((&raw mut (pcm_dummy_rx0_cpus))) as *mut snd_soc_dai_link_component);
__init[7].num_cpus = (((1 as u64)) as u32);
__init[7].codecs = (((&raw mut (pcm_dummy_rx0_codecs))) as *mut snd_soc_dai_link_component);
__init[7].num_codecs = (0 as u32);
__init[7].platforms = (((&raw mut (pcm_dummy_rx0_platforms))) as *mut snd_soc_dai_link_component);
__init[7].num_platforms = (((1 as u64)) as u32);
__init[8].name = ((b"PCM_DUMMY-TX-1\0".as_ptr()) as *const u8);
__init[8].stream_name = ((b"PCM_DUMMY-TX-1\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[8], (((1 as i32)) as u32));
__init[8].trigger[0] = (((1 as i32)) as u32);
__init[8].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[8], (((1 as i32)) as u32));
__init[8].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[8].cpus = (((&raw mut (pcm_dummy_tx1_cpus))) as *mut snd_soc_dai_link_component);
__init[8].num_cpus = (((1 as u64)) as u32);
__init[8].codecs = (((&raw mut (pcm_dummy_tx1_codecs))) as *mut snd_soc_dai_link_component);
__init[8].num_codecs = (0 as u32);
__init[8].platforms = (((&raw mut (pcm_dummy_tx1_platforms))) as *mut snd_soc_dai_link_component);
__init[8].num_platforms = (((1 as u64)) as u32);
__init } };
    pub static mut rx_dma_rx6_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_dma_rx6_codecs: [snd_soc_dai_link_component; 2] = unsafe { { let mut __init: [snd_soc_dai_link_component; 2] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"rx_macro_rx6\0".as_ptr()) as *const u8);
__init[1].name = ((b"swr-haptics\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"swr_haptics\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_dma_rx6_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_dma_rx4_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_dma_rx4_codecs: [snd_soc_dai_link_component; 2] = unsafe { { let mut __init: [snd_soc_dai_link_component; 2] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"wsa_macro_rx4\0".as_ptr()) as *const u8);
__init[1].name = ((b"swr-haptics\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"swr_haptics\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_dma_rx4_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_swr_haptics_be_dai_links: [snd_soc_dai_link; 2] = unsafe { { let mut __init: [snd_soc_dai_link; 2] = core::mem::zeroed();
__init[0].name = ((b"CODEC_DMA-LPAIF_RXTX-RX-6\0".as_ptr()) as *const u8);
__init[0].stream_name = ((b"CODEC_DMA-LPAIF_RXTX-RX-6\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].trigger[0] = (((1 as i32)) as u32);
__init[0].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[0], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[0].cpus = (((&raw mut (rx_dma_rx6_cpus))) as *mut snd_soc_dai_link_component);
__init[0].num_cpus = (((1 as u64)) as u32);
__init[0].codecs = (((&raw mut (rx_dma_rx6_codecs))) as *mut snd_soc_dai_link_component);
__init[0].num_codecs = (((2 as u64)) as u32);
__init[0].platforms = (((&raw mut (rx_dma_rx6_platforms))) as *mut snd_soc_dai_link_component);
__init[0].num_platforms = (((1 as u64)) as u32);
__init[1].name = ((b"CODEC_DMA-LPAIF_WSA-RX-4\0".as_ptr()) as *const u8);
__init[1].stream_name = ((b"CODEC_DMA-LPAIF_WSA-RX-4\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].trigger[0] = (((1 as i32)) as u32);
__init[1].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[1], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[1].cpus = (((&raw mut (wsa_dma_rx4_cpus))) as *mut snd_soc_dai_link_component);
__init[1].num_cpus = (((1 as u64)) as u32);
__init[1].codecs = (((&raw mut (wsa_dma_rx4_codecs))) as *mut snd_soc_dai_link_component);
__init[1].num_codecs = (((2 as u64)) as u32);
__init[1].platforms = (((&raw mut (wsa_dma_rx4_platforms))) as *mut snd_soc_dai_link_component);
__init[1].num_platforms = (((1 as u64)) as u32);
__init } };
    pub static mut btfm_0_rx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut btfm_0_rx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"btfmcodec_dev\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"btaudio_rx\0".as_ptr()) as *const u8);
__init } };
    pub static mut btfm_0_rx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut btfm_0_tx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut btfm_0_tx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"btfmcodec_dev\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"btaudio_tx\0".as_ptr()) as *const u8);
__init } };
    pub static mut btfm_0_tx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_wcn_be_dai_links: [snd_soc_dai_link; 2] = unsafe { { let mut __init: [snd_soc_dai_link; 2] = core::mem::zeroed();
__init[0].name = ((b"BTFM_PROXY-RX-0\0".as_ptr()) as *const u8);
__init[0].stream_name = ((b"BTFM_PROXY-RX-0\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].trigger[0] = (((1 as i32)) as u32);
__init[0].trigger[1] = (((1 as i32)) as u32);
__init[0].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[0], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].cpus = (((&raw mut (btfm_0_rx_cpus))) as *mut snd_soc_dai_link_component);
__init[0].num_cpus = (((1 as u64)) as u32);
__init[0].codecs = (((&raw mut (btfm_0_rx_codecs))) as *mut snd_soc_dai_link_component);
__init[0].num_codecs = (((1 as u64)) as u32);
__init[0].platforms = (((&raw mut (btfm_0_rx_platforms))) as *mut snd_soc_dai_link_component);
__init[0].num_platforms = (((1 as u64)) as u32);
__init[1].name = ((b"BTFM_PROXY-TX-0\0".as_ptr()) as *const u8);
__init[1].stream_name = ((b"BTFM_PROXY-TX-0\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].trigger[0] = (((1 as i32)) as u32);
__init[1].trigger[1] = (((1 as i32)) as u32);
__init[1].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].cpus = (((&raw mut (btfm_0_tx_cpus))) as *mut snd_soc_dai_link_component);
__init[1].num_cpus = (((1 as u64)) as u32);
__init[1].codecs = (((&raw mut (btfm_0_tx_codecs))) as *mut snd_soc_dai_link_component);
__init[1].num_codecs = (((1 as u64)) as u32);
__init[1].platforms = (((&raw mut (btfm_0_tx_platforms))) as *mut snd_soc_dai_link_component);
__init[1].num_platforms = (((1 as u64)) as u32);
__init } };
    pub static mut btfm_1_rx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut btfm_1_rx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"btfmcodec_dev\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"btaudio_rx2\0".as_ptr()) as *const u8);
__init } };
    pub static mut btfm_1_rx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut btfm_1_tx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut btfm_1_tx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"btfmcodec_dev\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"btaudio_tx2\0".as_ptr()) as *const u8);
__init } };
    pub static mut btfm_1_tx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_wcn_be_dai_links_ext: [snd_soc_dai_link; 2] = unsafe { { let mut __init: [snd_soc_dai_link; 2] = core::mem::zeroed();
__init[0].name = ((b"BTFM_PROXY-RX-1\0".as_ptr()) as *const u8);
__init[0].stream_name = ((b"BTFM_PROXY-RX-1\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].trigger[0] = (((1 as i32)) as u32);
__init[0].trigger[1] = (((1 as i32)) as u32);
__init[0].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[0], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].cpus = (((&raw mut (btfm_1_rx_cpus))) as *mut snd_soc_dai_link_component);
__init[0].num_cpus = (((1 as u64)) as u32);
__init[0].codecs = (((&raw mut (btfm_1_rx_codecs))) as *mut snd_soc_dai_link_component);
__init[0].num_codecs = (((1 as u64)) as u32);
__init[0].platforms = (((&raw mut (btfm_1_rx_platforms))) as *mut snd_soc_dai_link_component);
__init[0].num_platforms = (((1 as u64)) as u32);
__init[1].name = ((b"BTFM_PROXY-TX-1\0".as_ptr()) as *const u8);
__init[1].stream_name = ((b"BTFM_PROXY-TX-1\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].trigger[0] = (((1 as i32)) as u32);
__init[1].trigger[1] = (((1 as i32)) as u32);
__init[1].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].cpus = (((&raw mut (btfm_1_tx_cpus))) as *mut snd_soc_dai_link_component);
__init[1].num_cpus = (((1 as u64)) as u32);
__init[1].codecs = (((&raw mut (btfm_1_tx_codecs))) as *mut snd_soc_dai_link_component);
__init[1].num_codecs = (((1 as u64)) as u32);
__init[1].platforms = (((&raw mut (btfm_1_tx_platforms))) as *mut snd_soc_dai_link_component);
__init[1].num_platforms = (((1 as u64)) as u32);
__init } };
    pub static mut display_port_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut display_port_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"soc:qcom,msm-ext-disp:qcom,msm-ext-disp-audio-codec-rx\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm_dp_audio_codec_rx_dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut display_port_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut display_port1_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut display_port1_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"soc:qcom,msm-ext-disp:qcom,msm-ext-disp-audio-codec-rx\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm_dp_audio_codec_rx1_dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut display_port1_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut ext_disp_be_dai_link: [snd_soc_dai_link; 2] = unsafe { { let mut __init: [snd_soc_dai_link; 2] = core::mem::zeroed();
__init[0].name = ((b"DISPLAY_PORT-RX-0\0".as_ptr()) as *const u8);
__init[0].stream_name = ((b"DISPLAY_PORT-RX-0\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].trigger[0] = (((1 as i32)) as u32);
__init[0].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[0], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].cpus = (((&raw mut (display_port_cpus))) as *mut snd_soc_dai_link_component);
__init[0].num_cpus = (((1 as u64)) as u32);
__init[0].codecs = (((&raw mut (display_port_codecs))) as *mut snd_soc_dai_link_component);
__init[0].num_codecs = (((1 as u64)) as u32);
__init[0].platforms = (((&raw mut (display_port_platforms))) as *mut snd_soc_dai_link_component);
__init[0].num_platforms = (((1 as u64)) as u32);
__init[1].name = ((b"DISPLAY_PORT-RX-1\0".as_ptr()) as *const u8);
__init[1].stream_name = ((b"DISPLAY_PORT-RX-1\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].trigger[0] = (((1 as i32)) as u32);
__init[1].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[1], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].cpus = (((&raw mut (display_port1_cpus))) as *mut snd_soc_dai_link_component);
__init[1].num_cpus = (((1 as u64)) as u32);
__init[1].codecs = (((&raw mut (display_port1_codecs))) as *mut snd_soc_dai_link_component);
__init[1].num_codecs = (((1 as u64)) as u32);
__init[1].platforms = (((&raw mut (display_port1_platforms))) as *mut snd_soc_dai_link_component);
__init[1].num_platforms = (((1 as u64)) as u32);
__init } };
    pub static mut hdmi_rx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut hdmi_rx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"soc:qcom,msm-ext-disp:qcom,msm-ext-disp-audio-codec-rx\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm_hdmi_audio_codec_rx_dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut hdmi_rx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut ext_hdmi_be_dai_link: [snd_soc_dai_link; 1] = unsafe { { let mut __init: [snd_soc_dai_link; 1] = core::mem::zeroed();
__init[0].name = ((b"DISPLAY_PORT-RX-2\0".as_ptr()) as *const u8);
__init[0].stream_name = ((b"DISPLAY_PORT-RX-2\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].trigger[0] = (((1 as i32)) as u32);
__init[0].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[0], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].cpus = (((&raw mut (hdmi_rx_cpus))) as *mut snd_soc_dai_link_component);
__init[0].num_cpus = (((1 as u64)) as u32);
__init[0].codecs = (((&raw mut (hdmi_rx_codecs))) as *mut snd_soc_dai_link_component);
__init[0].num_codecs = (((1 as u64)) as u32);
__init[0].platforms = (((&raw mut (hdmi_rx_platforms))) as *mut snd_soc_dai_link_component);
__init[0].num_platforms = (((1 as u64)) as u32);
__init } };
    pub static mut wsa_dma_rx0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_dma_rx0_codecs: [snd_soc_dai_link_component; 3] = unsafe { { let mut __init: [snd_soc_dai_link_component; 3] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"wsa_macro_rx1\0".as_ptr()) as *const u8);
__init[1].name = ((b"wsa-codec1\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"wsa_rx1\0".as_ptr()) as *const u8);
__init[2].name = ((b"wsa-codec2\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"wsa_rx2\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_dma_rx0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_dma_rx1_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_dma_rx1_codecs: [snd_soc_dai_link_component; 3] = unsafe { { let mut __init: [snd_soc_dai_link_component; 3] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"wsa_macro_rx_mix\0".as_ptr()) as *const u8);
__init[1].name = ((b"wsa-codec1\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"wsa_rx1\0".as_ptr()) as *const u8);
__init[2].name = ((b"wsa-codec2\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"wsa_rx2\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_dma_rx1_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_dma_tx1_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_dma_tx1_codecs: [snd_soc_dai_link_component; 3] = unsafe { { let mut __init: [snd_soc_dai_link_component; 3] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"wsa_macro_echo\0".as_ptr()) as *const u8);
__init[1].name = ((b"wsa-codec1\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"wsa_rx1\0".as_ptr()) as *const u8);
__init[2].name = ((b"wsa-codec2\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"wsa_rx2\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_dma_tx1_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut vi_feedback_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut vi_feedback_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"wsa_macro_vifeedback\0".as_ptr()) as *const u8);
__init } };
    pub static mut vi_feedback_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut cps_feedback_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut cps_feedback_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"wsa_macro_cpsfeedback\0".as_ptr()) as *const u8);
__init } };
    pub static mut cps_feedback_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_wsa_cdc_dma_be_dai_links: [snd_soc_dai_link; 6] = unsafe { { let mut __init: [snd_soc_dai_link; 6] = core::mem::zeroed();
__init[0].name = ((b"CODEC_DMA-LPAIF_WSA-RX-0\0".as_ptr()) as *const u8);
__init[0].stream_name = ((b"CODEC_DMA-LPAIF_WSA-RX-0\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].trigger[0] = (((1 as i32)) as u32);
__init[0].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[0], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[0].cpus = (((&raw mut (wsa_dma_rx0_cpus))) as *mut snd_soc_dai_link_component);
__init[0].num_cpus = (((1 as u64)) as u32);
__init[0].codecs = (((&raw mut (wsa_dma_rx0_codecs))) as *mut snd_soc_dai_link_component);
__init[0].num_codecs = (((3 as u64)) as u32);
__init[0].platforms = (((&raw mut (wsa_dma_rx0_platforms))) as *mut snd_soc_dai_link_component);
__init[0].num_platforms = (((1 as u64)) as u32);
__init[0].init = Some(msm_int_wsa_init);
__init[1].name = ((b"CODEC_DMA-LPAIF_WSA-RX-1\0".as_ptr()) as *const u8);
__init[1].stream_name = ((b"CODEC_DMA-LPAIF_WSA-RX-1\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].trigger[0] = (((1 as i32)) as u32);
__init[1].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[1], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[1].cpus = (((&raw mut (wsa_dma_rx1_cpus))) as *mut snd_soc_dai_link_component);
__init[1].num_cpus = (((1 as u64)) as u32);
__init[1].codecs = (((&raw mut (wsa_dma_rx1_codecs))) as *mut snd_soc_dai_link_component);
__init[1].num_codecs = (((3 as u64)) as u32);
__init[1].platforms = (((&raw mut (wsa_dma_rx1_platforms))) as *mut snd_soc_dai_link_component);
__init[1].num_platforms = (((1 as u64)) as u32);
__init[2].name = ((b"CODEC_DMA-LPAIF_WSA-TX-1\0".as_ptr()) as *const u8);
__init[2].stream_name = ((b"CODEC_DMA-LPAIF_WSA-TX-1\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[2], (((1 as i32)) as u32));
__init[2].trigger[0] = (((1 as i32)) as u32);
__init[2].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[2], (((1 as i32)) as u32));
__init[2].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[2].cpus = (((&raw mut (wsa_dma_tx1_cpus))) as *mut snd_soc_dai_link_component);
__init[2].num_cpus = (((1 as u64)) as u32);
__init[2].codecs = (((&raw mut (wsa_dma_tx1_codecs))) as *mut snd_soc_dai_link_component);
__init[2].num_codecs = (((3 as u64)) as u32);
__init[2].platforms = (((&raw mut (wsa_dma_tx1_platforms))) as *mut snd_soc_dai_link_component);
__init[2].num_platforms = (((1 as u64)) as u32);
__init[3].name = ((b"CODEC_DMA-LPAIF_WSA-TX-0\0".as_ptr()) as *const u8);
__init[3].stream_name = ((b"CODEC_DMA-LPAIF_WSA-TX-0\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[3], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[3], (((1 as i32)) as u32));
__init[3].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[3].cpus = (((&raw mut (vi_feedback_cpus))) as *mut snd_soc_dai_link_component);
__init[3].num_cpus = (((1 as u64)) as u32);
__init[3].codecs = (((&raw mut (vi_feedback_codecs))) as *mut snd_soc_dai_link_component);
__init[3].num_codecs = (((1 as u64)) as u32);
__init[3].platforms = (((&raw mut (vi_feedback_platforms))) as *mut snd_soc_dai_link_component);
__init[3].num_platforms = (((1 as u64)) as u32);
__init[4].name = ((b"CODEC_DMA-LPAIF_WSA-TX-2\0".as_ptr()) as *const u8);
__init[4].stream_name = ((b"CODEC_DMA-LPAIF_WSA-TX-2\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[4], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[4], (((1 as i32)) as u32));
__init[4].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[4].cpus = (((&raw mut (cps_feedback_cpus))) as *mut snd_soc_dai_link_component);
__init[4].num_cpus = (((1 as u64)) as u32);
__init[4].codecs = (((&raw mut (cps_feedback_codecs))) as *mut snd_soc_dai_link_component);
__init[4].num_codecs = (((1 as u64)) as u32);
__init[4].platforms = (((&raw mut (cps_feedback_platforms))) as *mut snd_soc_dai_link_component);
__init[4].num_platforms = (((1 as u64)) as u32);
__init[5].name = ((b"CODEC_DMA-LPAIF_WSA-RX-0-VIRT-2\0".as_ptr()) as *const u8);
__init[5].stream_name = ((b"CODEC_DMA-LPAIF_WSA-RX-0-VIRT-2\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[5], (((1 as i32)) as u32));
__init[5].trigger[0] = (((1 as i32)) as u32);
__init[5].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[5], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[5], (((1 as i32)) as u32));
__init[5].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[5].cpus = (((&raw mut (wsa_dma_rx0_cpus))) as *mut snd_soc_dai_link_component);
__init[5].num_cpus = (((1 as u64)) as u32);
__init[5].codecs = (((&raw mut (wsa_dma_rx0_codecs))) as *mut snd_soc_dai_link_component);
__init[5].num_codecs = (((3 as u64)) as u32);
__init[5].platforms = (((&raw mut (wsa_dma_rx0_platforms))) as *mut snd_soc_dai_link_component);
__init[5].num_platforms = (((1 as u64)) as u32);
__init[5].init = Some(msm_int_wsa_init);
__init } };
    pub static mut wsa2_dma_rx0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa2_dma_rx0_codecs: [snd_soc_dai_link_component; 3] = unsafe { { let mut __init: [snd_soc_dai_link_component; 3] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"wsa2_macro_rx1\0".as_ptr()) as *const u8);
__init[1].name = ((b"wsa-codec3\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"wsa_rx3\0".as_ptr()) as *const u8);
__init[2].name = ((b"wsa-codec4\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"wsa_rx4\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa2_dma_rx0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa2_dma_rx1_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa2_dma_rx1_codecs: [snd_soc_dai_link_component; 2] = unsafe { { let mut __init: [snd_soc_dai_link_component; 2] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"wsa2_macro_pcm_rx1\0".as_ptr()) as *const u8);
__init[1].name = ((b"swr-haptics\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"swr_haptics\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa2_dma_rx1_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa2_dma_tx1_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa2_dma_tx1_codecs: [snd_soc_dai_link_component; 3] = unsafe { { let mut __init: [snd_soc_dai_link_component; 3] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"wsa2_macro_echo\0".as_ptr()) as *const u8);
__init[1].name = ((b"wsa-codec3\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"wsa_rx3\0".as_ptr()) as *const u8);
__init[2].name = ((b"wsa-codec4\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"wsa_rx4\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa2_dma_tx1_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa2_vi_feedback_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa2_vi_feedback_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"wsa2_macro_vifeedback\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa2_vi_feedback_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa2_cps_feedback_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa2_cps_feedback_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"wsa2_macro_cpsfeedback\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa2_cps_feedback_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_wsa2_cdc_dma_be_dai_links: [snd_soc_dai_link; 5] = unsafe { { let mut __init: [snd_soc_dai_link; 5] = core::mem::zeroed();
__init[0].name = ((b"CODEC_DMA-LPAIF_WSA2-RX-0\0".as_ptr()) as *const u8);
__init[0].stream_name = ((b"CODEC_DMA-LPAIF_WSA2-RX-0\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].trigger[0] = (((1 as i32)) as u32);
__init[0].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[0], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[0].cpus = (((&raw mut (wsa2_dma_rx0_cpus))) as *mut snd_soc_dai_link_component);
__init[0].num_cpus = (((1 as u64)) as u32);
__init[0].codecs = (((&raw mut (wsa2_dma_rx0_codecs))) as *mut snd_soc_dai_link_component);
__init[0].num_codecs = (((3 as u64)) as u32);
__init[0].platforms = (((&raw mut (wsa2_dma_rx0_platforms))) as *mut snd_soc_dai_link_component);
__init[0].num_platforms = (((1 as u64)) as u32);
__init[0].init = Some(msm_int_wsa2_init);
__init[1].name = ((b"CODEC_DMA-LPAIF_WSA2-RX-1\0".as_ptr()) as *const u8);
__init[1].stream_name = ((b"CODEC_DMA-LPAIF_WSA2-RX-1\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].trigger[0] = (((1 as i32)) as u32);
__init[1].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[1], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[1].cpus = (((&raw mut (wsa2_dma_rx1_cpus))) as *mut snd_soc_dai_link_component);
__init[1].num_cpus = (((1 as u64)) as u32);
__init[1].codecs = (((&raw mut (wsa2_dma_rx1_codecs))) as *mut snd_soc_dai_link_component);
__init[1].num_codecs = (((2 as u64)) as u32);
__init[1].platforms = (((&raw mut (wsa2_dma_rx1_platforms))) as *mut snd_soc_dai_link_component);
__init[1].num_platforms = (((1 as u64)) as u32);
__init[2].name = ((b"CODEC_DMA-LPAIF_WSA2-TX-1\0".as_ptr()) as *const u8);
__init[2].stream_name = ((b"CODEC_DMA-LPAIF_WSA2-TX-1\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[2], (((1 as i32)) as u32));
__init[2].trigger[0] = (((1 as i32)) as u32);
__init[2].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[2], (((1 as i32)) as u32));
__init[2].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[2].cpus = (((&raw mut (wsa2_dma_tx1_cpus))) as *mut snd_soc_dai_link_component);
__init[2].num_cpus = (((1 as u64)) as u32);
__init[2].codecs = (((&raw mut (wsa2_dma_tx1_codecs))) as *mut snd_soc_dai_link_component);
__init[2].num_codecs = (((3 as u64)) as u32);
__init[2].platforms = (((&raw mut (wsa2_dma_tx1_platforms))) as *mut snd_soc_dai_link_component);
__init[2].num_platforms = (((1 as u64)) as u32);
__init[3].name = ((b"CODEC_DMA-LPAIF_WSA2-TX-0\0".as_ptr()) as *const u8);
__init[3].stream_name = ((b"CODEC_DMA-LPAIF_WSA2-TX-0\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[3], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[3], (((1 as i32)) as u32));
__init[3].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[3].cpus = (((&raw mut (wsa2_vi_feedback_cpus))) as *mut snd_soc_dai_link_component);
__init[3].num_cpus = (((1 as u64)) as u32);
__init[3].codecs = (((&raw mut (wsa2_vi_feedback_codecs))) as *mut snd_soc_dai_link_component);
__init[3].num_codecs = (((1 as u64)) as u32);
__init[3].platforms = (((&raw mut (wsa2_vi_feedback_platforms))) as *mut snd_soc_dai_link_component);
__init[3].num_platforms = (((1 as u64)) as u32);
__init[4].name = ((b"CODEC_DMA-LPAIF_WSA2-TX-2\0".as_ptr()) as *const u8);
__init[4].stream_name = ((b"CODEC_DMA-LPAIF_WSA2-TX-2\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[4], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[4], (((1 as i32)) as u32));
__init[4].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[4].cpus = (((&raw mut (wsa2_cps_feedback_cpus))) as *mut snd_soc_dai_link_component);
__init[4].num_cpus = (((1 as u64)) as u32);
__init[4].codecs = (((&raw mut (wsa2_cps_feedback_codecs))) as *mut snd_soc_dai_link_component);
__init[4].num_codecs = (((1 as u64)) as u32);
__init[4].platforms = (((&raw mut (wsa2_cps_feedback_platforms))) as *mut snd_soc_dai_link_component);
__init[4].num_platforms = (((1 as u64)) as u32);
__init } };
    pub static mut wsa_wsa2_dma_rx0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_wsa2_dma_rx0_codecs: [snd_soc_dai_link_component; 6] = unsafe { { let mut __init: [snd_soc_dai_link_component; 6] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"wsa_macro_rx1\0".as_ptr()) as *const u8);
__init[1].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"wsa2_macro_rx1\0".as_ptr()) as *const u8);
__init[2].name = ((b"wsa-codec1\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"wsa_rx1\0".as_ptr()) as *const u8);
__init[3].name = ((b"wsa-codec2\0".as_ptr()) as *const u8);
__init[3].dai_name = ((b"wsa_rx2\0".as_ptr()) as *const u8);
__init[4].name = ((b"wsa-codec3\0".as_ptr()) as *const u8);
__init[4].dai_name = ((b"wsa_rx3\0".as_ptr()) as *const u8);
__init[5].name = ((b"wsa-codec4\0".as_ptr()) as *const u8);
__init[5].dai_name = ((b"wsa_rx4\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_wsa2_dma_rx0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_wsa2_dma_rx1_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_wsa2_dma_rx1_codecs: [snd_soc_dai_link_component; 6] = unsafe { { let mut __init: [snd_soc_dai_link_component; 6] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"wsa_macro_rx_mix\0".as_ptr()) as *const u8);
__init[1].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"wsa2_macro_rx_mix\0".as_ptr()) as *const u8);
__init[2].name = ((b"wsa-codec1\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"wsa_rx1\0".as_ptr()) as *const u8);
__init[3].name = ((b"wsa-codec2\0".as_ptr()) as *const u8);
__init[3].dai_name = ((b"wsa_rx2\0".as_ptr()) as *const u8);
__init[4].name = ((b"wsa-codec3\0".as_ptr()) as *const u8);
__init[4].dai_name = ((b"wsa_rx3\0".as_ptr()) as *const u8);
__init[5].name = ((b"wsa-codec4\0".as_ptr()) as *const u8);
__init[5].dai_name = ((b"wsa_rx4\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_wsa2_dma_rx1_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_wsa2_dma_tx1_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_wsa2_dma_tx1_codecs: [snd_soc_dai_link_component; 6] = unsafe { { let mut __init: [snd_soc_dai_link_component; 6] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"wsa_macro_echo\0".as_ptr()) as *const u8);
__init[1].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"wsa2_macro_echo\0".as_ptr()) as *const u8);
__init[2].name = ((b"wsa-codec1\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"wsa_rx1\0".as_ptr()) as *const u8);
__init[3].name = ((b"wsa-codec2\0".as_ptr()) as *const u8);
__init[3].dai_name = ((b"wsa_rx2\0".as_ptr()) as *const u8);
__init[4].name = ((b"wsa-codec3\0".as_ptr()) as *const u8);
__init[4].dai_name = ((b"wsa_rx3\0".as_ptr()) as *const u8);
__init[5].name = ((b"wsa-codec4\0".as_ptr()) as *const u8);
__init[5].dai_name = ((b"wsa_rx4\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_wsa2_dma_tx1_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_wsa2_vi_feedback_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_wsa2_vi_feedback_codecs: [snd_soc_dai_link_component; 2] = unsafe { { let mut __init: [snd_soc_dai_link_component; 2] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"wsa_macro_vifeedback\0".as_ptr()) as *const u8);
__init[1].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"wsa2_macro_vifeedback\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_wsa2_vi_feedback_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_wsa2_cps_feedback_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_wsa2_cps_feedback_codecs: [snd_soc_dai_link_component; 2] = unsafe { { let mut __init: [snd_soc_dai_link_component; 2] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"wsa_macro_cpsfeedback\0".as_ptr()) as *const u8);
__init[1].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"wsa2_macro_cpsfeedback\0".as_ptr()) as *const u8);
__init } };
    pub static mut wsa_wsa2_cps_feedback_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_wsa_wsa2_cdc_dma_be_dai_links: [snd_soc_dai_link; 5] = unsafe { { let mut __init: [snd_soc_dai_link; 5] = core::mem::zeroed();
__init[0].name = ((b"CODEC_DMA-LPAIF_WSA-RX-0\0".as_ptr()) as *const u8);
__init[0].stream_name = ((b"CODEC_DMA-LPAIF_WSA-RX-0\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].trigger[0] = (((1 as i32)) as u32);
__init[0].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[0], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[0].cpus = (((&raw mut (wsa_wsa2_dma_rx0_cpus))) as *mut snd_soc_dai_link_component);
__init[0].num_cpus = (((1 as u64)) as u32);
__init[0].codecs = (((&raw mut (wsa_wsa2_dma_rx0_codecs))) as *mut snd_soc_dai_link_component);
__init[0].num_codecs = (((6 as u64)) as u32);
__init[0].platforms = (((&raw mut (wsa_wsa2_dma_rx0_platforms))) as *mut snd_soc_dai_link_component);
__init[0].num_platforms = (((1 as u64)) as u32);
__init[0].init = Some(msm_int_wsa_init);
__init[1].name = ((b"CODEC_DMA-LPAIF_WSA-RX-1\0".as_ptr()) as *const u8);
__init[1].stream_name = ((b"CODEC_DMA-LPAIF_WSA-RX-1\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].trigger[0] = (((1 as i32)) as u32);
__init[1].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[1], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[1].cpus = (((&raw mut (wsa_wsa2_dma_rx1_cpus))) as *mut snd_soc_dai_link_component);
__init[1].num_cpus = (((1 as u64)) as u32);
__init[1].codecs = (((&raw mut (wsa_wsa2_dma_rx1_codecs))) as *mut snd_soc_dai_link_component);
__init[1].num_codecs = (((6 as u64)) as u32);
__init[1].platforms = (((&raw mut (wsa_wsa2_dma_rx1_platforms))) as *mut snd_soc_dai_link_component);
__init[1].num_platforms = (((1 as u64)) as u32);
__init[2].name = ((b"CODEC_DMA-LPAIF_WSA-TX-1\0".as_ptr()) as *const u8);
__init[2].stream_name = ((b"CODEC_DMA-LPAIF_WSA-TX-1\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[2], (((1 as i32)) as u32));
__init[2].trigger[0] = (((1 as i32)) as u32);
__init[2].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[2], (((1 as i32)) as u32));
__init[2].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[2].cpus = (((&raw mut (wsa_wsa2_dma_tx1_cpus))) as *mut snd_soc_dai_link_component);
__init[2].num_cpus = (((1 as u64)) as u32);
__init[2].codecs = (((&raw mut (wsa_wsa2_dma_tx1_codecs))) as *mut snd_soc_dai_link_component);
__init[2].num_codecs = (((6 as u64)) as u32);
__init[2].platforms = (((&raw mut (wsa_wsa2_dma_tx1_platforms))) as *mut snd_soc_dai_link_component);
__init[2].num_platforms = (((1 as u64)) as u32);
__init[3].name = ((b"CODEC_DMA-LPAIF_WSA-TX-0\0".as_ptr()) as *const u8);
__init[3].stream_name = ((b"CODEC_DMA-LPAIF_WSA-TX-0\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[3], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[3], (((1 as i32)) as u32));
__init[3].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[3].cpus = (((&raw mut (wsa_wsa2_vi_feedback_cpus))) as *mut snd_soc_dai_link_component);
__init[3].num_cpus = (((1 as u64)) as u32);
__init[3].codecs = (((&raw mut (wsa_wsa2_vi_feedback_codecs))) as *mut snd_soc_dai_link_component);
__init[3].num_codecs = (((2 as u64)) as u32);
__init[3].platforms = (((&raw mut (wsa_wsa2_vi_feedback_platforms))) as *mut snd_soc_dai_link_component);
__init[3].num_platforms = (((1 as u64)) as u32);
__init[4].name = ((b"CODEC_DMA-LPAIF_WSA-TX-2\0".as_ptr()) as *const u8);
__init[4].stream_name = ((b"CODEC_DMA-LPAIF_WSA-TX-2\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[4], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[4], (((1 as i32)) as u32));
__init[4].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[4].cpus = (((&raw mut (wsa_wsa2_cps_feedback_cpus))) as *mut snd_soc_dai_link_component);
__init[4].num_cpus = (((1 as u64)) as u32);
__init[4].codecs = (((&raw mut (wsa_wsa2_cps_feedback_codecs))) as *mut snd_soc_dai_link_component);
__init[4].num_codecs = (((2 as u64)) as u32);
__init[4].platforms = (((&raw mut (wsa_wsa2_cps_feedback_platforms))) as *mut snd_soc_dai_link_component);
__init[4].num_platforms = (((1 as u64)) as u32);
__init } };
    pub static mut rx_dma_rx0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_dma_rx0_codecs: [snd_soc_dai_link_component; 3] = unsafe { { let mut __init: [snd_soc_dai_link_component; 3] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"rx_macro_rx1\0".as_ptr()) as *const u8);
__init[1].name = ((b"wcd939x_codec\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"wcd939x_cdc\0".as_ptr()) as *const u8);
__init[2].name = ((b"wcd9378_codec\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"wcd9378_cdc\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_dma_rx0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_dma_rx1_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_dma_rx1_codecs: [snd_soc_dai_link_component; 3] = unsafe { { let mut __init: [snd_soc_dai_link_component; 3] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"rx_macro_rx2\0".as_ptr()) as *const u8);
__init[1].name = ((b"wcd939x_codec\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"wcd939x_cdc\0".as_ptr()) as *const u8);
__init[2].name = ((b"wcd9378_codec\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"wcd9378_cdc\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_dma_rx1_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_dma_rx2_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_dma_rx2_codecs: [snd_soc_dai_link_component; 3] = unsafe { { let mut __init: [snd_soc_dai_link_component; 3] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"rx_macro_rx3\0".as_ptr()) as *const u8);
__init[1].name = ((b"wcd939x_codec\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"wcd939x_cdc\0".as_ptr()) as *const u8);
__init[2].name = ((b"wcd9378_codec\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"wcd9378_cdc\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_dma_rx2_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_dma_rx3_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_dma_rx3_codecs: [snd_soc_dai_link_component; 3] = unsafe { { let mut __init: [snd_soc_dai_link_component; 3] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"rx_macro_rx4\0".as_ptr()) as *const u8);
__init[1].name = ((b"wcd939x_codec\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"wcd939x_cdc\0".as_ptr()) as *const u8);
__init[2].name = ((b"wcd9378_codec\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"wcd9378_cdc\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_dma_rx3_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_dma_rx5_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_dma_rx5_codecs: [snd_soc_dai_link_component; 3] = unsafe { { let mut __init: [snd_soc_dai_link_component; 3] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"rx_macro_rx5\0".as_ptr()) as *const u8);
__init[1].name = ((b"wcd939x_codec\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"wcd939x_cdc\0".as_ptr()) as *const u8);
__init[2].name = ((b"wcd9378_codec\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"wcd9378_cdc\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_dma_rx5_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_rx_cdc_dma_be_dai_links: [snd_soc_dai_link; 5] = unsafe { { let mut __init: [snd_soc_dai_link; 5] = core::mem::zeroed();
__init[0].name = ((b"CODEC_DMA-LPAIF_RXTX-RX-0\0".as_ptr()) as *const u8);
__init[0].stream_name = ((b"CODEC_DMA-LPAIF_RXTX-RX-0\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].trigger[0] = (((1 as i32)) as u32);
__init[0].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[0], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[0].cpus = (((&raw mut (rx_dma_rx0_cpus))) as *mut snd_soc_dai_link_component);
__init[0].num_cpus = (((1 as u64)) as u32);
__init[0].codecs = (((&raw mut (rx_dma_rx0_codecs))) as *mut snd_soc_dai_link_component);
__init[0].num_codecs = (((3 as u64)) as u32);
__init[0].platforms = (((&raw mut (rx_dma_rx0_platforms))) as *mut snd_soc_dai_link_component);
__init[0].num_platforms = (((1 as u64)) as u32);
__init[0].init = Some(msm_rx_tx_codec_init);
__init[1].name = ((b"CODEC_DMA-LPAIF_RXTX-RX-1\0".as_ptr()) as *const u8);
__init[1].stream_name = ((b"CODEC_DMA-LPAIF_RXTX-RX-1\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].trigger[0] = (((1 as i32)) as u32);
__init[1].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[1], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[1].cpus = (((&raw mut (rx_dma_rx1_cpus))) as *mut snd_soc_dai_link_component);
__init[1].num_cpus = (((1 as u64)) as u32);
__init[1].codecs = (((&raw mut (rx_dma_rx1_codecs))) as *mut snd_soc_dai_link_component);
__init[1].num_codecs = (((3 as u64)) as u32);
__init[1].platforms = (((&raw mut (rx_dma_rx1_platforms))) as *mut snd_soc_dai_link_component);
__init[1].num_platforms = (((1 as u64)) as u32);
__init[2].name = ((b"CODEC_DMA-LPAIF_RXTX-RX-2\0".as_ptr()) as *const u8);
__init[2].stream_name = ((b"CODEC_DMA-LPAIF_RXTX-RX-2\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[2], (((1 as i32)) as u32));
__init[2].trigger[0] = (((1 as i32)) as u32);
__init[2].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[2], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[2], (((1 as i32)) as u32));
__init[2].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[2].cpus = (((&raw mut (rx_dma_rx2_cpus))) as *mut snd_soc_dai_link_component);
__init[2].num_cpus = (((1 as u64)) as u32);
__init[2].codecs = (((&raw mut (rx_dma_rx2_codecs))) as *mut snd_soc_dai_link_component);
__init[2].num_codecs = (((3 as u64)) as u32);
__init[2].platforms = (((&raw mut (rx_dma_rx2_platforms))) as *mut snd_soc_dai_link_component);
__init[2].num_platforms = (((1 as u64)) as u32);
__init[3].name = ((b"CODEC_DMA-LPAIF_RXTX-RX-3\0".as_ptr()) as *const u8);
__init[3].stream_name = ((b"CODEC_DMA-LPAIF_RXTX-RX-3\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[3], (((1 as i32)) as u32));
__init[3].trigger[0] = (((1 as i32)) as u32);
__init[3].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[3], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[3], (((1 as i32)) as u32));
__init[3].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[3].cpus = (((&raw mut (rx_dma_rx3_cpus))) as *mut snd_soc_dai_link_component);
__init[3].num_cpus = (((1 as u64)) as u32);
__init[3].codecs = (((&raw mut (rx_dma_rx3_codecs))) as *mut snd_soc_dai_link_component);
__init[3].num_codecs = (((3 as u64)) as u32);
__init[3].platforms = (((&raw mut (rx_dma_rx3_platforms))) as *mut snd_soc_dai_link_component);
__init[3].num_platforms = (((1 as u64)) as u32);
__init[4].name = ((b"CODEC_DMA-LPAIF_RXTX-RX-5\0".as_ptr()) as *const u8);
__init[4].stream_name = ((b"CODEC_DMA-LPAIF_RXTX-RX-5\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[4], (((1 as i32)) as u32));
__init[4].trigger[0] = (((1 as i32)) as u32);
__init[4].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[4], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[4], (((1 as i32)) as u32));
__init[4].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[4].cpus = (((&raw mut (rx_dma_rx5_cpus))) as *mut snd_soc_dai_link_component);
__init[4].num_cpus = (((1 as u64)) as u32);
__init[4].codecs = (((&raw mut (rx_dma_rx5_codecs))) as *mut snd_soc_dai_link_component);
__init[4].num_codecs = (((3 as u64)) as u32);
__init[4].platforms = (((&raw mut (rx_dma_rx5_platforms))) as *mut snd_soc_dai_link_component);
__init[4].num_platforms = (((1 as u64)) as u32);
__init } };
    pub static mut tx_dma_tx4_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut tx_dma_tx4_codecs: [snd_soc_dai_link_component; 7] = unsafe { { let mut __init: [snd_soc_dai_link_component; 7] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"tx_macro_tx2\0".as_ptr()) as *const u8);
__init[1].name = ((b"wcd939x_codec\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"wcd939x_cdc\0".as_ptr()) as *const u8);
__init[2].name = ((b"wcd9378_codec\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"wcd9378_cdc\0".as_ptr()) as *const u8);
__init[3].name = ((b"swr-dmic.01\0".as_ptr()) as *const u8);
__init[3].dai_name = ((b"swr_dmic_tx0\0".as_ptr()) as *const u8);
__init[4].name = ((b"swr-dmic.02\0".as_ptr()) as *const u8);
__init[4].dai_name = ((b"swr_dmic_tx1\0".as_ptr()) as *const u8);
__init[5].name = ((b"swr-dmic.03\0".as_ptr()) as *const u8);
__init[5].dai_name = ((b"swr_dmic_tx2\0".as_ptr()) as *const u8);
__init[6].name = ((b"swr-dmic.04\0".as_ptr()) as *const u8);
__init[6].dai_name = ((b"swr_dmic_tx3\0".as_ptr()) as *const u8);
__init } };
    pub static mut tx_dma_tx4_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_tx_cdc_dma_be_dai_links: [snd_soc_dai_link; 1] = unsafe { { let mut __init: [snd_soc_dai_link; 1] = core::mem::zeroed();
__init[0].name = ((b"CODEC_DMA-LPAIF_RXTX-TX-4\0".as_ptr()) as *const u8);
__init[0].stream_name = ((b"CODEC_DMA-LPAIF_RXTX-TX-4\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].trigger[0] = (((1 as i32)) as u32);
__init[0].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[0].cpus = (((&raw mut (tx_dma_tx4_cpus))) as *mut snd_soc_dai_link_component);
__init[0].num_cpus = (((1 as u64)) as u32);
__init[0].codecs = (((&raw mut (tx_dma_tx4_codecs))) as *mut snd_soc_dai_link_component);
__init[0].num_codecs = (((7 as u64)) as u32);
__init[0].platforms = (((&raw mut (tx_dma_tx4_platforms))) as *mut snd_soc_dai_link_component);
__init[0].num_platforms = (((1 as u64)) as u32);
__init } };
    pub static mut tx_dma_tx3_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut tx_dma_tx3_codecs: [snd_soc_dai_link_component; 3] = unsafe { { let mut __init: [snd_soc_dai_link_component; 3] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"tx_macro_tx1\0".as_ptr()) as *const u8);
__init[1].name = ((b"wcd939x_codec\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"wcd939x_cdc\0".as_ptr()) as *const u8);
__init[2].name = ((b"wcd9378_codec\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"wcd9378_cdc\0".as_ptr()) as *const u8);
__init } };
    pub static mut tx_dma_tx3_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut va_dma_tx0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut va_dma_tx0_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"va_macro_tx1\0".as_ptr()) as *const u8);
__init } };
    pub static mut va_dma_tx0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_cdc_tx_va_dma_be_dai_links: [snd_soc_dai_link; 2] = unsafe { { let mut __init: [snd_soc_dai_link; 2] = core::mem::zeroed();
__init[0].name = ((b"CODEC_DMA-LPAIF_RXTX-TX-3\0".as_ptr()) as *const u8);
__init[0].stream_name = ((b"CODEC_DMA-LPAIF_RXTX-TX-3\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].trigger[0] = (((1 as i32)) as u32);
__init[0].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[0].cpus = (((&raw mut (tx_dma_tx3_cpus))) as *mut snd_soc_dai_link_component);
__init[0].num_cpus = (((1 as u64)) as u32);
__init[0].codecs = (((&raw mut (tx_dma_tx3_codecs))) as *mut snd_soc_dai_link_component);
__init[0].num_codecs = (((3 as u64)) as u32);
__init[0].platforms = (((&raw mut (tx_dma_tx3_platforms))) as *mut snd_soc_dai_link_component);
__init[0].num_platforms = (((1 as u64)) as u32);
__init[1].name = ((b"CODEC_DMA-LPAIF_VA-TX-0\0".as_ptr()) as *const u8);
__init[1].stream_name = ((b"CODEC_DMA-LPAIF_VA-TX-0\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].trigger[0] = (((1 as i32)) as u32);
__init[1].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[1].cpus = (((&raw mut (va_dma_tx0_cpus))) as *mut snd_soc_dai_link_component);
__init[1].num_cpus = (((1 as u64)) as u32);
__init[1].codecs = (((&raw mut (va_dma_tx0_codecs))) as *mut snd_soc_dai_link_component);
__init[1].num_codecs = (((1 as u64)) as u32);
__init[1].platforms = (((&raw mut (va_dma_tx0_platforms))) as *mut snd_soc_dai_link_component);
__init[1].num_platforms = (((1 as u64)) as u32);
__init } };
    pub static mut tx_dma_qmp_normal_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut tx_dma_qmp_normal_codecs: [snd_soc_dai_link_component; 5] = unsafe { { let mut __init: [snd_soc_dai_link_component; 5] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"tx_macro_tx1\0".as_ptr()) as *const u8);
__init[1].name = ((b"qmp-dmic.01\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"qmp_dmic_normal_tx1\0".as_ptr()) as *const u8);
__init[2].name = ((b"qmp-dmic.02\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"qmp_dmic_normal_tx2\0".as_ptr()) as *const u8);
__init[3].name = ((b"qmp-dmic.03\0".as_ptr()) as *const u8);
__init[3].dai_name = ((b"qmp_dmic_normal_tx3\0".as_ptr()) as *const u8);
__init[4].name = ((b"qmp-dmic.04\0".as_ptr()) as *const u8);
__init[4].dai_name = ((b"qmp_dmic_normal_tx4\0".as_ptr()) as *const u8);
__init } };
    pub static mut tx_dma_qmp_normal_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut va_dma_qmp_normal_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut va_dma_qmp_normal_codecs: [snd_soc_dai_link_component; 5] = unsafe { { let mut __init: [snd_soc_dai_link_component; 5] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"va_macro_tx1\0".as_ptr()) as *const u8);
__init[1].name = ((b"qmp-dmic.01\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"qmp_dmic_va_normal_tx1\0".as_ptr()) as *const u8);
__init[2].name = ((b"qmp-dmic.02\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"qmp_dmic_va_normal_tx2\0".as_ptr()) as *const u8);
__init[3].name = ((b"qmp-dmic.03\0".as_ptr()) as *const u8);
__init[3].dai_name = ((b"qmp_dmic_va_normal_tx3\0".as_ptr()) as *const u8);
__init[4].name = ((b"qmp-dmic.04\0".as_ptr()) as *const u8);
__init[4].dai_name = ((b"qmp_dmic_va_normal_tx4\0".as_ptr()) as *const u8);
__init } };
    pub static mut va_dma_qmp_normal_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut va_dma_qmp_lp_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut va_dma_qmp_lp_codecs: [snd_soc_dai_link_component; 5] = unsafe { { let mut __init: [snd_soc_dai_link_component; 5] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"va_macro_tx2\0".as_ptr()) as *const u8);
__init[1].name = ((b"qmp-dmic.01\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"qmp_dmic_lp_tx1\0".as_ptr()) as *const u8);
__init[2].name = ((b"qmp-dmic.02\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"qmp_dmic_lp_tx2\0".as_ptr()) as *const u8);
__init[3].name = ((b"qmp-dmic.03\0".as_ptr()) as *const u8);
__init[3].dai_name = ((b"qmp_dmic_lp_tx3\0".as_ptr()) as *const u8);
__init[4].name = ((b"qmp-dmic.04\0".as_ptr()) as *const u8);
__init[4].dai_name = ((b"qmp_dmic_lp_tx4\0".as_ptr()) as *const u8);
__init } };
    pub static mut va_dma_qmp_lp_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut tx_dma_qmp_tx4_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut tx_dma_qmp_tx4_codecs: [snd_soc_dai_link_component; 5] = unsafe { { let mut __init: [snd_soc_dai_link_component; 5] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"tx_macro_tx2\0".as_ptr()) as *const u8);
__init[1].name = ((b"qmp-dmic.01\0".as_ptr()) as *const u8);
__init[1].dai_name = ((b"qmp_dmic_normal_tx1\0".as_ptr()) as *const u8);
__init[2].name = ((b"qmp-dmic.02\0".as_ptr()) as *const u8);
__init[2].dai_name = ((b"qmp_dmic_normal_tx2\0".as_ptr()) as *const u8);
__init[3].name = ((b"qmp-dmic.03\0".as_ptr()) as *const u8);
__init[3].dai_name = ((b"qmp_dmic_normal_tx3\0".as_ptr()) as *const u8);
__init[4].name = ((b"qmp-dmic.04\0".as_ptr()) as *const u8);
__init[4].dai_name = ((b"qmp_dmic_normal_tx4\0".as_ptr()) as *const u8);
__init } };
    pub static mut tx_dma_qmp_tx4_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_cdc_qmp_dma_be_dai_links: [snd_soc_dai_link; 4] = unsafe { { let mut __init: [snd_soc_dai_link; 4] = core::mem::zeroed();
__init[0].name = ((b"CODEC_DMA-LPAIF_RXTX-TX-3\0".as_ptr()) as *const u8);
__init[0].stream_name = ((b"CODEC_DMA-LPAIF_RXTX-TX-3\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].trigger[0] = (((1 as i32)) as u32);
__init[0].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[0].cpus = (((&raw mut (tx_dma_qmp_normal_cpus))) as *mut snd_soc_dai_link_component);
__init[0].num_cpus = (((1 as u64)) as u32);
__init[0].codecs = (((&raw mut (tx_dma_qmp_normal_codecs))) as *mut snd_soc_dai_link_component);
__init[0].num_codecs = (((5 as u64)) as u32);
__init[0].platforms = (((&raw mut (tx_dma_qmp_normal_platforms))) as *mut snd_soc_dai_link_component);
__init[0].num_platforms = (((1 as u64)) as u32);
__init[1].name = ((b"CODEC_DMA-LPAIF_VA-TX-0\0".as_ptr()) as *const u8);
__init[1].stream_name = ((b"CODEC_DMA-LPAIF_VA-TX-0\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].trigger[0] = (((1 as i32)) as u32);
__init[1].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[1].cpus = (((&raw mut (va_dma_qmp_normal_cpus))) as *mut snd_soc_dai_link_component);
__init[1].num_cpus = (((1 as u64)) as u32);
__init[1].codecs = (((&raw mut (va_dma_qmp_normal_codecs))) as *mut snd_soc_dai_link_component);
__init[1].num_codecs = (((5 as u64)) as u32);
__init[1].platforms = (((&raw mut (va_dma_qmp_normal_platforms))) as *mut snd_soc_dai_link_component);
__init[1].num_platforms = (((1 as u64)) as u32);
__init[2].name = ((b"CODEC_DMA-LPAIF_VA-TX-1\0".as_ptr()) as *const u8);
__init[2].stream_name = ((b"CODEC_DMA-LPAIF_VA-TX-1\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[2], (((1 as i32)) as u32));
__init[2].trigger[0] = (((1 as i32)) as u32);
__init[2].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[2], (((1 as i32)) as u32));
__init[2].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[2].cpus = (((&raw mut (va_dma_qmp_lp_cpus))) as *mut snd_soc_dai_link_component);
__init[2].num_cpus = (((1 as u64)) as u32);
__init[2].codecs = (((&raw mut (va_dma_qmp_lp_codecs))) as *mut snd_soc_dai_link_component);
__init[2].num_codecs = (((5 as u64)) as u32);
__init[2].platforms = (((&raw mut (va_dma_qmp_lp_platforms))) as *mut snd_soc_dai_link_component);
__init[2].num_platforms = (((1 as u64)) as u32);
__init[3].name = ((b"CODEC_DMA-LPAIF_RXTX-TX-4\0".as_ptr()) as *const u8);
__init[3].stream_name = ((b"CODEC_DMA-LPAIF_RXTX-TX-4\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[3], (((1 as i32)) as u32));
__init[3].trigger[0] = (((1 as i32)) as u32);
__init[3].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[3], (((1 as i32)) as u32));
__init[3].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[3].cpus = (((&raw mut (tx_dma_qmp_tx4_cpus))) as *mut snd_soc_dai_link_component);
__init[3].num_cpus = (((1 as u64)) as u32);
__init[3].codecs = (((&raw mut (tx_dma_qmp_tx4_codecs))) as *mut snd_soc_dai_link_component);
__init[3].num_codecs = (((5 as u64)) as u32);
__init[3].platforms = (((&raw mut (tx_dma_qmp_tx4_platforms))) as *mut snd_soc_dai_link_component);
__init[3].num_platforms = (((1 as u64)) as u32);
__init } };
    pub static mut va_dma_tx1_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut va_dma_tx1_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"va_macro_tx2\0".as_ptr()) as *const u8);
__init } };
    pub static mut va_dma_tx1_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut va_dma_tx2_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut va_dma_tx2_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"lpass-cdc\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"va_macro_tx3\0".as_ptr()) as *const u8);
__init } };
    pub static mut va_dma_tx2_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_va_cdc_dma_be_dai_links: [snd_soc_dai_link; 2] = unsafe { { let mut __init: [snd_soc_dai_link; 2] = core::mem::zeroed();
__init[0].name = ((b"CODEC_DMA-LPAIF_VA-TX-1\0".as_ptr()) as *const u8);
__init[0].stream_name = ((b"CODEC_DMA-LPAIF_VA-TX-1\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].trigger[0] = (((1 as i32)) as u32);
__init[0].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[0].cpus = (((&raw mut (va_dma_tx1_cpus))) as *mut snd_soc_dai_link_component);
__init[0].num_cpus = (((1 as u64)) as u32);
__init[0].codecs = (((&raw mut (va_dma_tx1_codecs))) as *mut snd_soc_dai_link_component);
__init[0].num_codecs = (((1 as u64)) as u32);
__init[0].platforms = (((&raw mut (va_dma_tx1_platforms))) as *mut snd_soc_dai_link_component);
__init[0].num_platforms = (((1 as u64)) as u32);
__init[1].name = ((b"CODEC_DMA-LPAIF_VA-TX-2\0".as_ptr()) as *const u8);
__init[1].stream_name = ((b"CODEC_DMA-LPAIF_VA-TX-2\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].trigger[0] = (((1 as i32)) as u32);
__init[1].trigger[1] = (((1 as i32)) as u32);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[1].cpus = (((&raw mut (va_dma_tx2_cpus))) as *mut snd_soc_dai_link_component);
__init[1].num_cpus = (((1 as u64)) as u32);
__init[1].codecs = (((&raw mut (va_dma_tx2_codecs))) as *mut snd_soc_dai_link_component);
__init[1].num_codecs = (((1 as u64)) as u32);
__init[1].platforms = (((&raw mut (va_dma_tx2_platforms))) as *mut snd_soc_dai_link_component);
__init[1].num_platforms = (((1 as u64)) as u32);
__init } };
    pub static mut pri_mi2s_rx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut pri_mi2s_rx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-rx\0".as_ptr()) as *const u8);
__init } };
    pub static mut pri_mi2s_rx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut pri_mi2s_tx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut pri_mi2s_tx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-tx\0".as_ptr()) as *const u8);
__init } };
    pub static mut pri_mi2s_tx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut sec_mi2s_rx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut sec_mi2s_rx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-rx\0".as_ptr()) as *const u8);
__init } };
    pub static mut sec_mi2s_rx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut sec_mi2s_tx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut sec_mi2s_tx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-tx\0".as_ptr()) as *const u8);
__init } };
    pub static mut sec_mi2s_tx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut tert_mi2s_rx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut tert_mi2s_rx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-rx\0".as_ptr()) as *const u8);
__init } };
    pub static mut tert_mi2s_rx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut tert_mi2s_tx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut tert_mi2s_tx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-tx\0".as_ptr()) as *const u8);
__init } };
    pub static mut tert_mi2s_tx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut quat_mi2s_rx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut quat_mi2s_rx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-rx\0".as_ptr()) as *const u8);
__init } };
    pub static mut quat_mi2s_rx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut quat_mi2s_tx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut quat_mi2s_tx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-tx\0".as_ptr()) as *const u8);
__init } };
    pub static mut quat_mi2s_tx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut quin_mi2s_rx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut quin_mi2s_rx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-rx\0".as_ptr()) as *const u8);
__init } };
    pub static mut quin_mi2s_rx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut quin_mi2s_tx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut quin_mi2s_tx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-tx\0".as_ptr()) as *const u8);
__init } };
    pub static mut quin_mi2s_tx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut sen_mi2s_rx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut sen_mi2s_rx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-rx\0".as_ptr()) as *const u8);
__init } };
    pub static mut sen_mi2s_rx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut sen_mi2s_tx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut sen_mi2s_tx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-tx\0".as_ptr()) as *const u8);
__init } };
    pub static mut sen_mi2s_tx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut sep_mi2s_rx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut sep_mi2s_rx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-rx\0".as_ptr()) as *const u8);
__init } };
    pub static mut sep_mi2s_rx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut sep_mi2s_tx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut sep_mi2s_tx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-tx\0".as_ptr()) as *const u8);
__init } };
    pub static mut sep_mi2s_tx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_mi2s_dai_links: [snd_soc_dai_link; 14] = unsafe { { let mut __init: [snd_soc_dai_link; 14] = core::mem::zeroed();
__init[0].name = ((b"MI2S-LPAIF-RX-PRIMARY\0".as_ptr()) as *const u8);
__init[0].stream_name = ((b"MI2S-LPAIF-RX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].trigger[0] = (((1 as i32)) as u32);
__init[0].trigger[1] = (((1 as i32)) as u32);
__init[0].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[0], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].cpus = (((&raw mut (pri_mi2s_rx_cpus))) as *mut snd_soc_dai_link_component);
__init[0].num_cpus = (((1 as u64)) as u32);
__init[0].codecs = (((&raw mut (pri_mi2s_rx_codecs))) as *mut snd_soc_dai_link_component);
__init[0].num_codecs = (((1 as u64)) as u32);
__init[0].platforms = (((&raw mut (pri_mi2s_rx_platforms))) as *mut snd_soc_dai_link_component);
__init[0].num_platforms = (((1 as u64)) as u32);
__init[1].name = ((b"MI2S-LPAIF-TX-PRIMARY\0".as_ptr()) as *const u8);
__init[1].stream_name = ((b"MI2S-LPAIF-TX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].trigger[0] = (((1 as i32)) as u32);
__init[1].trigger[1] = (((1 as i32)) as u32);
__init[1].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].cpus = (((&raw mut (pri_mi2s_tx_cpus))) as *mut snd_soc_dai_link_component);
__init[1].num_cpus = (((1 as u64)) as u32);
__init[1].codecs = (((&raw mut (pri_mi2s_tx_codecs))) as *mut snd_soc_dai_link_component);
__init[1].num_codecs = (((1 as u64)) as u32);
__init[1].platforms = (((&raw mut (pri_mi2s_tx_platforms))) as *mut snd_soc_dai_link_component);
__init[1].num_platforms = (((1 as u64)) as u32);
__init[2].name = ((b"MI2S-LPAIF-RX-SECONDARY\0".as_ptr()) as *const u8);
__init[2].stream_name = ((b"MI2S-LPAIF-RX-SECONDARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[2], (((1 as i32)) as u32));
__init[2].trigger[0] = (((1 as i32)) as u32);
__init[2].trigger[1] = (((1 as i32)) as u32);
__init[2].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[2], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[2], (((1 as i32)) as u32));
__init[2].cpus = (((&raw mut (sec_mi2s_rx_cpus))) as *mut snd_soc_dai_link_component);
__init[2].num_cpus = (((1 as u64)) as u32);
__init[2].codecs = (((&raw mut (sec_mi2s_rx_codecs))) as *mut snd_soc_dai_link_component);
__init[2].num_codecs = (((1 as u64)) as u32);
__init[2].platforms = (((&raw mut (sec_mi2s_rx_platforms))) as *mut snd_soc_dai_link_component);
__init[2].num_platforms = (((1 as u64)) as u32);
__init[3].name = ((b"MI2S-LPAIF-TX-SECONDARY\0".as_ptr()) as *const u8);
__init[3].stream_name = ((b"MI2S-LPAIF-TX-SECONDARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[3], (((1 as i32)) as u32));
__init[3].trigger[0] = (((1 as i32)) as u32);
__init[3].trigger[1] = (((1 as i32)) as u32);
__init[3].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[3], (((1 as i32)) as u32));
__init[3].cpus = (((&raw mut (sec_mi2s_tx_cpus))) as *mut snd_soc_dai_link_component);
__init[3].num_cpus = (((1 as u64)) as u32);
__init[3].codecs = (((&raw mut (sec_mi2s_tx_codecs))) as *mut snd_soc_dai_link_component);
__init[3].num_codecs = (((1 as u64)) as u32);
__init[3].platforms = (((&raw mut (sec_mi2s_tx_platforms))) as *mut snd_soc_dai_link_component);
__init[3].num_platforms = (((1 as u64)) as u32);
__init[4].name = ((b"MI2S-LPAIF_AUD-RX-SECONDARY\0".as_ptr()) as *const u8);
__init[4].stream_name = ((b"MI2S-LPAIF_AUD-RX-SECONDARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[4], (((1 as i32)) as u32));
__init[4].trigger[0] = (((1 as i32)) as u32);
__init[4].trigger[1] = (((1 as i32)) as u32);
__init[4].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[4], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[4], (((1 as i32)) as u32));
__init[4].cpus = (((&raw mut (tert_mi2s_rx_cpus))) as *mut snd_soc_dai_link_component);
__init[4].num_cpus = (((1 as u64)) as u32);
__init[4].codecs = (((&raw mut (tert_mi2s_rx_codecs))) as *mut snd_soc_dai_link_component);
__init[4].num_codecs = (((1 as u64)) as u32);
__init[4].platforms = (((&raw mut (tert_mi2s_rx_platforms))) as *mut snd_soc_dai_link_component);
__init[4].num_platforms = (((1 as u64)) as u32);
__init[5].name = ((b"MI2S-LPAIF_AUD-TX-SECONDARY\0".as_ptr()) as *const u8);
__init[5].stream_name = ((b"MI2S-LPAIF_AUD-TX-SECONDARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[5], (((1 as i32)) as u32));
__init[5].trigger[0] = (((1 as i32)) as u32);
__init[5].trigger[1] = (((1 as i32)) as u32);
__init[5].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[5], (((1 as i32)) as u32));
__init[5].cpus = (((&raw mut (tert_mi2s_tx_cpus))) as *mut snd_soc_dai_link_component);
__init[5].num_cpus = (((1 as u64)) as u32);
__init[5].codecs = (((&raw mut (tert_mi2s_tx_codecs))) as *mut snd_soc_dai_link_component);
__init[5].num_codecs = (((1 as u64)) as u32);
__init[5].platforms = (((&raw mut (tert_mi2s_tx_platforms))) as *mut snd_soc_dai_link_component);
__init[5].num_platforms = (((1 as u64)) as u32);
__init[6].name = ((b"MI2S-LPAIF_RXTX-RX-PRIMARY\0".as_ptr()) as *const u8);
__init[6].stream_name = ((b"MI2S-LPAIF_RXTX-RX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[6], (((1 as i32)) as u32));
__init[6].trigger[0] = (((1 as i32)) as u32);
__init[6].trigger[1] = (((1 as i32)) as u32);
__init[6].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[6], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[6], (((1 as i32)) as u32));
__init[6].cpus = (((&raw mut (quat_mi2s_rx_cpus))) as *mut snd_soc_dai_link_component);
__init[6].num_cpus = (((1 as u64)) as u32);
__init[6].codecs = (((&raw mut (quat_mi2s_rx_codecs))) as *mut snd_soc_dai_link_component);
__init[6].num_codecs = (((1 as u64)) as u32);
__init[6].platforms = (((&raw mut (quat_mi2s_rx_platforms))) as *mut snd_soc_dai_link_component);
__init[6].num_platforms = (((1 as u64)) as u32);
__init[7].name = ((b"MI2S-LPAIF_RXTX-TX-PRIMARY\0".as_ptr()) as *const u8);
__init[7].stream_name = ((b"MI2S-LPAIF_RXTX-TX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[7], (((1 as i32)) as u32));
__init[7].trigger[0] = (((1 as i32)) as u32);
__init[7].trigger[1] = (((1 as i32)) as u32);
__init[7].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[7], (((1 as i32)) as u32));
__init[7].cpus = (((&raw mut (quat_mi2s_tx_cpus))) as *mut snd_soc_dai_link_component);
__init[7].num_cpus = (((1 as u64)) as u32);
__init[7].codecs = (((&raw mut (quat_mi2s_tx_codecs))) as *mut snd_soc_dai_link_component);
__init[7].num_codecs = (((1 as u64)) as u32);
__init[7].platforms = (((&raw mut (quat_mi2s_tx_platforms))) as *mut snd_soc_dai_link_component);
__init[7].num_platforms = (((1 as u64)) as u32);
__init[8].name = ((b"MI2S-LPAIF_VA-RX-PRIMARY\0".as_ptr()) as *const u8);
__init[8].stream_name = ((b"MI2S-LPAIF_VA-RX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[8], (((1 as i32)) as u32));
__init[8].trigger[0] = (((1 as i32)) as u32);
__init[8].trigger[1] = (((1 as i32)) as u32);
__init[8].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[8], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[8], (((1 as i32)) as u32));
__init[8].cpus = (((&raw mut (quin_mi2s_rx_cpus))) as *mut snd_soc_dai_link_component);
__init[8].num_cpus = (((1 as u64)) as u32);
__init[8].codecs = (((&raw mut (quin_mi2s_rx_codecs))) as *mut snd_soc_dai_link_component);
__init[8].num_codecs = (((1 as u64)) as u32);
__init[8].platforms = (((&raw mut (quin_mi2s_rx_platforms))) as *mut snd_soc_dai_link_component);
__init[8].num_platforms = (((1 as u64)) as u32);
__init[9].name = ((b"MI2S-LPAIF_VA-TX-PRIMARY\0".as_ptr()) as *const u8);
__init[9].stream_name = ((b"MI2S-LPAIF_VA-TX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[9], (((1 as i32)) as u32));
__init[9].trigger[0] = (((1 as i32)) as u32);
__init[9].trigger[1] = (((1 as i32)) as u32);
__init[9].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[9], (((1 as i32)) as u32));
__init[9].cpus = (((&raw mut (quin_mi2s_tx_cpus))) as *mut snd_soc_dai_link_component);
__init[9].num_cpus = (((1 as u64)) as u32);
__init[9].codecs = (((&raw mut (quin_mi2s_tx_codecs))) as *mut snd_soc_dai_link_component);
__init[9].num_codecs = (((1 as u64)) as u32);
__init[9].platforms = (((&raw mut (quin_mi2s_tx_platforms))) as *mut snd_soc_dai_link_component);
__init[9].num_platforms = (((1 as u64)) as u32);
__init[10].name = ((b"MI2S-LPAIF_WSA-RX-PRIMARY\0".as_ptr()) as *const u8);
__init[10].stream_name = ((b"MI2S-LPAIF_WSA-RX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[10], (((1 as i32)) as u32));
__init[10].trigger[0] = (((1 as i32)) as u32);
__init[10].trigger[1] = (((1 as i32)) as u32);
__init[10].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[10], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[10], (((1 as i32)) as u32));
__init[10].cpus = (((&raw mut (sen_mi2s_rx_cpus))) as *mut snd_soc_dai_link_component);
__init[10].num_cpus = (((1 as u64)) as u32);
__init[10].codecs = (((&raw mut (sen_mi2s_rx_codecs))) as *mut snd_soc_dai_link_component);
__init[10].num_codecs = (((1 as u64)) as u32);
__init[10].platforms = (((&raw mut (sen_mi2s_rx_platforms))) as *mut snd_soc_dai_link_component);
__init[10].num_platforms = (((1 as u64)) as u32);
__init[11].name = ((b"MI2S-LPAIF_WSA-TX-PRIMARY\0".as_ptr()) as *const u8);
__init[11].stream_name = ((b"MI2S-LPAIF_WSA-TX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[11], (((1 as i32)) as u32));
__init[11].trigger[0] = (((1 as i32)) as u32);
__init[11].trigger[1] = (((1 as i32)) as u32);
__init[11].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[11], (((1 as i32)) as u32));
__init[11].cpus = (((&raw mut (sen_mi2s_tx_cpus))) as *mut snd_soc_dai_link_component);
__init[11].num_cpus = (((1 as u64)) as u32);
__init[11].codecs = (((&raw mut (sen_mi2s_tx_codecs))) as *mut snd_soc_dai_link_component);
__init[11].num_codecs = (((1 as u64)) as u32);
__init[11].platforms = (((&raw mut (sen_mi2s_tx_platforms))) as *mut snd_soc_dai_link_component);
__init[11].num_platforms = (((1 as u64)) as u32);
__init[12].name = ((b"MI2S-LPAIF_AUD-RX-PRIMARY\0".as_ptr()) as *const u8);
__init[12].stream_name = ((b"MI2S-LPAIF_AUD-RX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[12], (((1 as i32)) as u32));
__init[12].trigger[0] = (((1 as i32)) as u32);
__init[12].trigger[1] = (((1 as i32)) as u32);
__init[12].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[12], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[12], (((1 as i32)) as u32));
__init[12].cpus = (((&raw mut (sep_mi2s_rx_cpus))) as *mut snd_soc_dai_link_component);
__init[12].num_cpus = (((1 as u64)) as u32);
__init[12].codecs = (((&raw mut (sep_mi2s_rx_codecs))) as *mut snd_soc_dai_link_component);
__init[12].num_codecs = (((1 as u64)) as u32);
__init[12].platforms = (((&raw mut (sep_mi2s_rx_platforms))) as *mut snd_soc_dai_link_component);
__init[12].num_platforms = (((1 as u64)) as u32);
__init[13].name = ((b"MI2S-LPAIF_AUD-TX-PRIMARY\0".as_ptr()) as *const u8);
__init[13].stream_name = ((b"MI2S-LPAIF_AUD-TX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[13], (((1 as i32)) as u32));
__init[13].trigger[0] = (((1 as i32)) as u32);
__init[13].trigger[1] = (((1 as i32)) as u32);
__init[13].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[13], (((1 as i32)) as u32));
__init[13].cpus = (((&raw mut (sep_mi2s_tx_cpus))) as *mut snd_soc_dai_link_component);
__init[13].num_cpus = (((1 as u64)) as u32);
__init[13].codecs = (((&raw mut (sep_mi2s_tx_codecs))) as *mut snd_soc_dai_link_component);
__init[13].num_codecs = (((1 as u64)) as u32);
__init[13].platforms = (((&raw mut (sep_mi2s_tx_platforms))) as *mut snd_soc_dai_link_component);
__init[13].num_platforms = (((1 as u64)) as u32);
__init } };
    pub static mut pri_tdm_rx_0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut pri_tdm_rx_0_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-rx\0".as_ptr()) as *const u8);
__init } };
    pub static mut pri_tdm_rx_0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut pri_tdm_tx_0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut pri_tdm_tx_0_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-tx\0".as_ptr()) as *const u8);
__init } };
    pub static mut pri_tdm_tx_0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut sec_tdm_rx_0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut sec_tdm_rx_0_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-rx\0".as_ptr()) as *const u8);
__init } };
    pub static mut sec_tdm_rx_0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut sec_tdm_tx_0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut sec_tdm_tx_0_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-tx\0".as_ptr()) as *const u8);
__init } };
    pub static mut sec_tdm_tx_0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut tert_tdm_rx_0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut tert_tdm_rx_0_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-rx\0".as_ptr()) as *const u8);
__init } };
    pub static mut tert_tdm_rx_0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut tert_tdm_tx_0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut tert_tdm_tx_0_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-tx\0".as_ptr()) as *const u8);
__init } };
    pub static mut tert_tdm_tx_0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut quat_tdm_rx_0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut quat_tdm_rx_0_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-rx\0".as_ptr()) as *const u8);
__init } };
    pub static mut quat_tdm_rx_0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut quat_tdm_tx_0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut quat_tdm_tx_0_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-tx\0".as_ptr()) as *const u8);
__init } };
    pub static mut quat_tdm_tx_0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut quin_tdm_rx_0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut quin_tdm_rx_0_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-rx\0".as_ptr()) as *const u8);
__init } };
    pub static mut quin_tdm_rx_0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut quin_tdm_tx_0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut quin_tdm_tx_0_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-tx\0".as_ptr()) as *const u8);
__init } };
    pub static mut quin_tdm_tx_0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut sen_tdm_rx_0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut sen_tdm_rx_0_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-rx\0".as_ptr()) as *const u8);
__init } };
    pub static mut sen_tdm_rx_0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut sen_tdm_tx_0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut sen_tdm_tx_0_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-tx\0".as_ptr()) as *const u8);
__init } };
    pub static mut sen_tdm_tx_0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut sep_tdm_rx_0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut sep_tdm_rx_0_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-rx\0".as_ptr()) as *const u8);
__init } };
    pub static mut sep_tdm_rx_0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut sep_tdm_tx_0_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut sep_tdm_tx_0_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-tx\0".as_ptr()) as *const u8);
__init } };
    pub static mut sep_tdm_tx_0_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_tdm_dai_links: [snd_soc_dai_link; 17] = unsafe { { let mut __init: [snd_soc_dai_link; 17] = core::mem::zeroed();
__init[0].name = ((b"TDM-LPAIF-RX-PRIMARY\0".as_ptr()) as *const u8);
__init[0].stream_name = ((b"TDM-LPAIF-RX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].trigger[0] = (((1 as i32)) as u32);
__init[0].trigger[1] = (((1 as i32)) as u32);
__init[0].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[0], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].cpus = (((&raw mut (pri_tdm_rx_0_cpus))) as *mut snd_soc_dai_link_component);
__init[0].num_cpus = (((1 as u64)) as u32);
__init[0].codecs = (((&raw mut (pri_tdm_rx_0_codecs))) as *mut snd_soc_dai_link_component);
__init[0].num_codecs = (((1 as u64)) as u32);
__init[0].platforms = (((&raw mut (pri_tdm_rx_0_platforms))) as *mut snd_soc_dai_link_component);
__init[0].num_platforms = (((1 as u64)) as u32);
__init[1].name = ((b"TDM-LPAIF-RX-PRIMARY-VIRT-2\0".as_ptr()) as *const u8);
__init[1].stream_name = ((b"TDM-LPAIF-RX-PRIMARY-VIRT-2\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].trigger[0] = (((1 as i32)) as u32);
__init[1].trigger[1] = (((1 as i32)) as u32);
__init[1].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[1], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].cpus = (((&raw mut (pri_tdm_rx_0_cpus))) as *mut snd_soc_dai_link_component);
__init[1].num_cpus = (((1 as u64)) as u32);
__init[1].codecs = (((&raw mut (pri_tdm_rx_0_codecs))) as *mut snd_soc_dai_link_component);
__init[1].num_codecs = (((1 as u64)) as u32);
__init[1].platforms = (((&raw mut (pri_tdm_rx_0_platforms))) as *mut snd_soc_dai_link_component);
__init[1].num_platforms = (((1 as u64)) as u32);
__init[2].name = ((b"TDM-LPAIF-TX-PRIMARY\0".as_ptr()) as *const u8);
__init[2].stream_name = ((b"TDM-LPAIF-TX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[2], (((1 as i32)) as u32));
__init[2].trigger[0] = (((1 as i32)) as u32);
__init[2].trigger[1] = (((1 as i32)) as u32);
__init[2].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[2], (((1 as i32)) as u32));
__init[2].cpus = (((&raw mut (pri_tdm_tx_0_cpus))) as *mut snd_soc_dai_link_component);
__init[2].num_cpus = (((1 as u64)) as u32);
__init[2].codecs = (((&raw mut (pri_tdm_tx_0_codecs))) as *mut snd_soc_dai_link_component);
__init[2].num_codecs = (((1 as u64)) as u32);
__init[2].platforms = (((&raw mut (pri_tdm_tx_0_platforms))) as *mut snd_soc_dai_link_component);
__init[2].num_platforms = (((1 as u64)) as u32);
__init[3].name = ((b"TDM-LPAIF-RX-SECONDARY\0".as_ptr()) as *const u8);
__init[3].stream_name = ((b"TDM-LPAIF-RX-SECONDARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[3], (((1 as i32)) as u32));
__init[3].trigger[0] = (((1 as i32)) as u32);
__init[3].trigger[1] = (((1 as i32)) as u32);
__init[3].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[3], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[3], (((1 as i32)) as u32));
__init[3].cpus = (((&raw mut (sec_tdm_rx_0_cpus))) as *mut snd_soc_dai_link_component);
__init[3].num_cpus = (((1 as u64)) as u32);
__init[3].codecs = (((&raw mut (sec_tdm_rx_0_codecs))) as *mut snd_soc_dai_link_component);
__init[3].num_codecs = (((1 as u64)) as u32);
__init[3].platforms = (((&raw mut (sec_tdm_rx_0_platforms))) as *mut snd_soc_dai_link_component);
__init[3].num_platforms = (((1 as u64)) as u32);
__init[4].name = ((b"TDM-LPAIF-TX-SECONDARY\0".as_ptr()) as *const u8);
__init[4].stream_name = ((b"TDM-LPAIF-TX-SECONDARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[4], (((1 as i32)) as u32));
__init[4].trigger[0] = (((1 as i32)) as u32);
__init[4].trigger[1] = (((1 as i32)) as u32);
__init[4].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[4], (((1 as i32)) as u32));
__init[4].cpus = (((&raw mut (sec_tdm_tx_0_cpus))) as *mut snd_soc_dai_link_component);
__init[4].num_cpus = (((1 as u64)) as u32);
__init[4].codecs = (((&raw mut (sec_tdm_tx_0_codecs))) as *mut snd_soc_dai_link_component);
__init[4].num_codecs = (((1 as u64)) as u32);
__init[4].platforms = (((&raw mut (sec_tdm_tx_0_platforms))) as *mut snd_soc_dai_link_component);
__init[4].num_platforms = (((1 as u64)) as u32);
__init[5].name = ((b"TDM-LPAIF_AUD-RX-SECONDARY\0".as_ptr()) as *const u8);
__init[5].stream_name = ((b"TDM-LPAIF_AUD-RX-SECONDARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[5], (((1 as i32)) as u32));
__init[5].trigger[0] = (((1 as i32)) as u32);
__init[5].trigger[1] = (((1 as i32)) as u32);
__init[5].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[5], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[5], (((1 as i32)) as u32));
__init[5].cpus = (((&raw mut (tert_tdm_rx_0_cpus))) as *mut snd_soc_dai_link_component);
__init[5].num_cpus = (((1 as u64)) as u32);
__init[5].codecs = (((&raw mut (tert_tdm_rx_0_codecs))) as *mut snd_soc_dai_link_component);
__init[5].num_codecs = (((1 as u64)) as u32);
__init[5].platforms = (((&raw mut (tert_tdm_rx_0_platforms))) as *mut snd_soc_dai_link_component);
__init[5].num_platforms = (((1 as u64)) as u32);
__init[6].name = ((b"TDM-LPAIF-RX-SECONDARY-VIRT-2\0".as_ptr()) as *const u8);
__init[6].stream_name = ((b"TDM-LPAIF-RX-SECONDARY-VIRT-2\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[6], (((1 as i32)) as u32));
__init[6].trigger[0] = (((1 as i32)) as u32);
__init[6].trigger[1] = (((1 as i32)) as u32);
__init[6].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[6], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[6], (((1 as i32)) as u32));
__init[6].cpus = (((&raw mut (sec_tdm_rx_0_cpus))) as *mut snd_soc_dai_link_component);
__init[6].num_cpus = (((1 as u64)) as u32);
__init[6].codecs = (((&raw mut (sec_tdm_rx_0_codecs))) as *mut snd_soc_dai_link_component);
__init[6].num_codecs = (((1 as u64)) as u32);
__init[6].platforms = (((&raw mut (sec_tdm_rx_0_platforms))) as *mut snd_soc_dai_link_component);
__init[6].num_platforms = (((1 as u64)) as u32);
__init[7].name = ((b"TDM-LPAIF_AUD-TX-SECONDARY\0".as_ptr()) as *const u8);
__init[7].stream_name = ((b"TDM-LPAIF_AUD-TX-SECONDARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[7], (((1 as i32)) as u32));
__init[7].trigger[0] = (((1 as i32)) as u32);
__init[7].trigger[1] = (((1 as i32)) as u32);
__init[7].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[7], (((1 as i32)) as u32));
__init[7].cpus = (((&raw mut (tert_tdm_tx_0_cpus))) as *mut snd_soc_dai_link_component);
__init[7].num_cpus = (((1 as u64)) as u32);
__init[7].codecs = (((&raw mut (tert_tdm_tx_0_codecs))) as *mut snd_soc_dai_link_component);
__init[7].num_codecs = (((1 as u64)) as u32);
__init[7].platforms = (((&raw mut (tert_tdm_tx_0_platforms))) as *mut snd_soc_dai_link_component);
__init[7].num_platforms = (((1 as u64)) as u32);
__init[8].name = ((b"TDM-LPAIF_RXTX-RX-PRIMARY\0".as_ptr()) as *const u8);
__init[8].stream_name = ((b"TDM-LPAIF_RXTX-RX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[8], (((1 as i32)) as u32));
__init[8].trigger[0] = (((1 as i32)) as u32);
__init[8].trigger[1] = (((1 as i32)) as u32);
__init[8].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[8], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[8], (((1 as i32)) as u32));
__init[8].cpus = (((&raw mut (quat_tdm_rx_0_cpus))) as *mut snd_soc_dai_link_component);
__init[8].num_cpus = (((1 as u64)) as u32);
__init[8].codecs = (((&raw mut (quat_tdm_rx_0_codecs))) as *mut snd_soc_dai_link_component);
__init[8].num_codecs = (((1 as u64)) as u32);
__init[8].platforms = (((&raw mut (quat_tdm_rx_0_platforms))) as *mut snd_soc_dai_link_component);
__init[8].num_platforms = (((1 as u64)) as u32);
__init[9].name = ((b"TDM-LPAIF_RXTX-TX-PRIMARY\0".as_ptr()) as *const u8);
__init[9].stream_name = ((b"TDM-LPAIF_RXTX-TX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[9], (((1 as i32)) as u32));
__init[9].trigger[0] = (((1 as i32)) as u32);
__init[9].trigger[1] = (((1 as i32)) as u32);
__init[9].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[9], (((1 as i32)) as u32));
__init[9].cpus = (((&raw mut (quat_tdm_tx_0_cpus))) as *mut snd_soc_dai_link_component);
__init[9].num_cpus = (((1 as u64)) as u32);
__init[9].codecs = (((&raw mut (quat_tdm_tx_0_codecs))) as *mut snd_soc_dai_link_component);
__init[9].num_codecs = (((1 as u64)) as u32);
__init[9].platforms = (((&raw mut (quat_tdm_tx_0_platforms))) as *mut snd_soc_dai_link_component);
__init[9].num_platforms = (((1 as u64)) as u32);
__init[10].name = ((b"TDM-LPAIF_VA-RX-PRIMARY\0".as_ptr()) as *const u8);
__init[10].stream_name = ((b"TDM-LPAIF_VA-RX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[10], (((1 as i32)) as u32));
__init[10].trigger[0] = (((1 as i32)) as u32);
__init[10].trigger[1] = (((1 as i32)) as u32);
__init[10].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[10], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[10], (((1 as i32)) as u32));
__init[10].cpus = (((&raw mut (quin_tdm_rx_0_cpus))) as *mut snd_soc_dai_link_component);
__init[10].num_cpus = (((1 as u64)) as u32);
__init[10].codecs = (((&raw mut (quin_tdm_rx_0_codecs))) as *mut snd_soc_dai_link_component);
__init[10].num_codecs = (((1 as u64)) as u32);
__init[10].platforms = (((&raw mut (quin_tdm_rx_0_platforms))) as *mut snd_soc_dai_link_component);
__init[10].num_platforms = (((1 as u64)) as u32);
__init[11].name = ((b"TDM-LPAIF_VA-RX-PRIMARY-VIRT-2\0".as_ptr()) as *const u8);
__init[11].stream_name = ((b"TDM-LPAIF_VA-RX-PRIMARY-VIRT-2\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[11], (((1 as i32)) as u32));
__init[11].trigger[0] = (((1 as i32)) as u32);
__init[11].trigger[1] = (((1 as i32)) as u32);
__init[11].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[11], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[11], (((1 as i32)) as u32));
__init[11].cpus = (((&raw mut (quin_tdm_rx_0_cpus))) as *mut snd_soc_dai_link_component);
__init[11].num_cpus = (((1 as u64)) as u32);
__init[11].codecs = (((&raw mut (quin_tdm_rx_0_codecs))) as *mut snd_soc_dai_link_component);
__init[11].num_codecs = (((1 as u64)) as u32);
__init[11].platforms = (((&raw mut (quin_tdm_rx_0_platforms))) as *mut snd_soc_dai_link_component);
__init[11].num_platforms = (((1 as u64)) as u32);
__init[12].name = ((b"TDM-LPAIF_VA-TX-PRIMARY\0".as_ptr()) as *const u8);
__init[12].stream_name = ((b"TDM-LPAIF_VA-TX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[12], (((1 as i32)) as u32));
__init[12].trigger[0] = (((1 as i32)) as u32);
__init[12].trigger[1] = (((1 as i32)) as u32);
__init[12].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[12], (((1 as i32)) as u32));
__init[12].cpus = (((&raw mut (quin_tdm_tx_0_cpus))) as *mut snd_soc_dai_link_component);
__init[12].num_cpus = (((1 as u64)) as u32);
__init[12].codecs = (((&raw mut (quin_tdm_tx_0_codecs))) as *mut snd_soc_dai_link_component);
__init[12].num_codecs = (((1 as u64)) as u32);
__init[12].platforms = (((&raw mut (quin_tdm_tx_0_platforms))) as *mut snd_soc_dai_link_component);
__init[12].num_platforms = (((1 as u64)) as u32);
__init[13].name = ((b"TDM-LPAIF_WSA-RX-PRIMARY\0".as_ptr()) as *const u8);
__init[13].stream_name = ((b"TDM-LPAIF_WSA-RX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[13], (((1 as i32)) as u32));
__init[13].trigger[0] = (((1 as i32)) as u32);
__init[13].trigger[1] = (((1 as i32)) as u32);
__init[13].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[13], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[13], (((1 as i32)) as u32));
__init[13].cpus = (((&raw mut (sen_tdm_rx_0_cpus))) as *mut snd_soc_dai_link_component);
__init[13].num_cpus = (((1 as u64)) as u32);
__init[13].codecs = (((&raw mut (sen_tdm_rx_0_codecs))) as *mut snd_soc_dai_link_component);
__init[13].num_codecs = (((1 as u64)) as u32);
__init[13].platforms = (((&raw mut (sen_tdm_rx_0_platforms))) as *mut snd_soc_dai_link_component);
__init[13].num_platforms = (((1 as u64)) as u32);
__init[14].name = ((b"TDM-LPAIF_WSA-TX-PRIMARY\0".as_ptr()) as *const u8);
__init[14].stream_name = ((b"TDM-LPAIF_WSA-TX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[14], (((1 as i32)) as u32));
__init[14].trigger[0] = (((1 as i32)) as u32);
__init[14].trigger[1] = (((1 as i32)) as u32);
__init[14].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[14], (((1 as i32)) as u32));
__init[14].cpus = (((&raw mut (sen_tdm_tx_0_cpus))) as *mut snd_soc_dai_link_component);
__init[14].num_cpus = (((1 as u64)) as u32);
__init[14].codecs = (((&raw mut (sen_tdm_tx_0_codecs))) as *mut snd_soc_dai_link_component);
__init[14].num_codecs = (((1 as u64)) as u32);
__init[14].platforms = (((&raw mut (sen_tdm_tx_0_platforms))) as *mut snd_soc_dai_link_component);
__init[14].num_platforms = (((1 as u64)) as u32);
__init[15].name = ((b"TDM-LPAIF_AUD-RX-PRIMARY\0".as_ptr()) as *const u8);
__init[15].stream_name = ((b"TDM-LPAIF_AUD-RX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[15], (((1 as i32)) as u32));
__init[15].trigger[0] = (((1 as i32)) as u32);
__init[15].trigger[1] = (((1 as i32)) as u32);
__init[15].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[15], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[15], (((1 as i32)) as u32));
__init[15].cpus = (((&raw mut (sep_tdm_rx_0_cpus))) as *mut snd_soc_dai_link_component);
__init[15].num_cpus = (((1 as u64)) as u32);
__init[15].codecs = (((&raw mut (sep_tdm_rx_0_codecs))) as *mut snd_soc_dai_link_component);
__init[15].num_codecs = (((1 as u64)) as u32);
__init[15].platforms = (((&raw mut (sep_tdm_rx_0_platforms))) as *mut snd_soc_dai_link_component);
__init[15].num_platforms = (((1 as u64)) as u32);
__init[16].name = ((b"TDM-LPAIF_AUD-TX-PRIMARY\0".as_ptr()) as *const u8);
__init[16].stream_name = ((b"TDM-LPAIF_AUD-TX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[16], (((1 as i32)) as u32));
__init[16].trigger[0] = (((1 as i32)) as u32);
__init[16].trigger[1] = (((1 as i32)) as u32);
__init[16].ops = (((((&raw mut (msm_common_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[16], (((1 as i32)) as u32));
__init[16].cpus = (((&raw mut (sep_tdm_tx_0_cpus))) as *mut snd_soc_dai_link_component);
__init[16].num_cpus = (((1 as u64)) as u32);
__init[16].codecs = (((&raw mut (sep_tdm_tx_0_codecs))) as *mut snd_soc_dai_link_component);
__init[16].num_codecs = (((1 as u64)) as u32);
__init[16].platforms = (((&raw mut (sep_tdm_tx_0_platforms))) as *mut snd_soc_dai_link_component);
__init[16].num_platforms = (((1 as u64)) as u32);
__init } };
    pub static mut msm_sun_dai_links: [snd_soc_dai_link; 77] = [unsafe { core::mem::zeroed() }; 77];
    pub static mut msm_stub_be_ops: snd_soc_ops = unsafe { { let mut __init: snd_soc_ops = core::mem::zeroed();
__init.hw_params = Some(msm_snd_stub_hw_params);
__init } };
    #[unsafe(no_mangle)]
    pub static mut snd_soc_card_stub_msm: snd_soc_card = unsafe { { let mut __init: snd_soc_card = core::mem::zeroed();
__init.name = ((b"sun-stub-snd-card\0".as_ptr()) as *const u8);
__init } };
    pub static mut auxpcm_rx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut auxpcm_rx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-rx\0".as_ptr()) as *const u8);
__init } };
    pub static mut auxpcm_rx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut auxpcm_tx_cpus: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].dai_name = ((b"snd-soc-dummy-dai\0".as_ptr()) as *const u8);
__init } };
    pub static mut auxpcm_tx_codecs: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"msm-stub-codec.1\0".as_ptr()) as *const u8);
__init[0].dai_name = ((b"msm-stub-tx\0".as_ptr()) as *const u8);
__init } };
    pub static mut auxpcm_tx_platforms: [snd_soc_dai_link_component; 1] = unsafe { { let mut __init: [snd_soc_dai_link_component; 1] = core::mem::zeroed();
__init[0].name = ((b"snd-soc-dummy\0".as_ptr()) as *const u8);
__init } };
    pub static mut msm_stub_be_dai_links: [snd_soc_dai_link; 2] = unsafe { { let mut __init: [snd_soc_dai_link; 2] = core::mem::zeroed();
__init[0].name = ((b"AUXPCM-LPAIF-RX-PRIMARY\0".as_ptr()) as *const u8);
__init[0].stream_name = ((b"AUXPCM-LPAIF-RX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_playback_only(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].init = Some(msm_audrx_stub_init);
snd_soc_dai_link::__bf_set_ignore_pmdown_time(&raw mut __init[0], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[0], (((1 as i32)) as u32));
__init[0].ops = (((((&raw mut (msm_stub_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[0].cpus = (((&raw mut (auxpcm_rx_cpus))) as *mut snd_soc_dai_link_component);
__init[0].num_cpus = (((1 as u64)) as u32);
__init[0].codecs = (((&raw mut (auxpcm_rx_codecs))) as *mut snd_soc_dai_link_component);
__init[0].num_codecs = (((1 as u64)) as u32);
__init[0].platforms = (((&raw mut (auxpcm_rx_platforms))) as *mut snd_soc_dai_link_component);
__init[0].num_platforms = (((1 as u64)) as u32);
__init[1].name = ((b"AUXPCM-LPAIF-TX-PRIMARY\0".as_ptr()) as *const u8);
__init[1].stream_name = ((b"AUXPCM-LPAIF-TX-PRIMARY\0".as_ptr()) as *const u8);
snd_soc_dai_link::__bf_set_capture_only(&raw mut __init[1], (((1 as i32)) as u32));
snd_soc_dai_link::__bf_set_ignore_suspend(&raw mut __init[1], (((1 as i32)) as u32));
__init[1].ops = (((((&raw mut (msm_stub_be_ops))) as *mut snd_soc_ops)) as *const snd_soc_ops);
__init[1].cpus = (((&raw mut (auxpcm_tx_cpus))) as *mut snd_soc_dai_link_component);
__init[1].num_cpus = (((1 as u64)) as u32);
__init[1].codecs = (((&raw mut (auxpcm_tx_codecs))) as *mut snd_soc_dai_link_component);
__init[1].num_codecs = (((1 as u64)) as u32);
__init[1].platforms = (((&raw mut (auxpcm_tx_platforms))) as *mut snd_soc_dai_link_component);
__init[1].num_platforms = (((1 as u64)) as u32);
__init } };
    pub static mut msm_stub_dai_links: [snd_soc_dai_link; 2] = [unsafe { core::mem::zeroed() }; 2];
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static sun_asoc_machine_of_match: [of_device_id; 3] = unsafe { { let mut __init: [of_device_id; 3] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 115u8;
__init[0].compatible[6] = 117u8;
__init[0].compatible[7] = 110u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 97u8;
__init[0].compatible[10] = 115u8;
__init[0].compatible[11] = 111u8;
__init[0].compatible[12] = 99u8;
__init[0].compatible[13] = 45u8;
__init[0].compatible[14] = 115u8;
__init[0].compatible[15] = 110u8;
__init[0].compatible[16] = 100u8;
__init[0].data = ((b"codec\0".as_ptr()) as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 115u8;
__init[1].compatible[6] = 117u8;
__init[1].compatible[7] = 110u8;
__init[1].compatible[8] = 45u8;
__init[1].compatible[9] = 97u8;
__init[1].compatible[10] = 115u8;
__init[1].compatible[11] = 111u8;
__init[1].compatible[12] = 99u8;
__init[1].compatible[13] = 45u8;
__init[1].compatible[14] = 115u8;
__init[1].compatible[15] = 110u8;
__init[1].compatible[16] = 100u8;
__init[1].compatible[17] = 45u8;
__init[1].compatible[18] = 115u8;
__init[1].compatible[19] = 116u8;
__init[1].compatible[20] = 117u8;
__init[1].compatible[21] = 98u8;
__init[1].data = ((b"stub_codec\0".as_ptr()) as *const core::ffi::c_void);
__init } };
    pub static mut sm_port_map: [swr_mstr_port_map; 7] = unsafe { { let mut __init: [swr_mstr_port_map; 7] = core::mem::zeroed();
__init[0].id = (((1 as i32)) as u32);
__init[0].uc = (0 as u32);
__init[0].swr_port_params = (((&raw mut (rx_frame_params_default))) as *mut port_params);
__init[1].id = (((1 as i32)) as u32);
__init[1].uc = (((1 as i32)) as u32);
__init[1].swr_port_params = (((&raw mut (rx_frame_params_dsd))) as *mut port_params);
__init[2].id = (((1 as i32)) as u32);
__init[2].uc = (((2 as i32)) as u32);
__init[2].swr_port_params = (((&raw mut (rx_frame_params_44p1KHz))) as *mut port_params);
__init[3].id = (((2 as i32)) as u32);
__init[3].uc = (0 as u32);
__init[3].swr_port_params = (((&raw mut (wsa_frame_params_default))) as *mut port_params);
__init[4].id = (((2 as i32)) as u32);
__init[4].uc = (((1 as i32)) as u32);
__init[4].swr_port_params = (((&raw mut (wsa_frame_params_receiver))) as *mut port_params);
__init[5].id = (((4 as i32)) as u32);
__init[5].uc = (0 as u32);
__init[5].swr_port_params = (((&raw mut (wsa_frame_params_default))) as *mut port_params);
__init[6].id = (((4 as i32)) as u32);
__init[6].uc = (((1 as i32)) as u32);
__init[6].swr_port_params = (((&raw mut (wsa_frame_params_receiver))) as *mut port_params);
__init } };
    pub static mut rx_frame_params_default: [port_params; 13] = unsafe { { let mut __init: [port_params; 13] = core::mem::zeroed();
__init[0].si = (((3 as i32)) as u16);
__init[0].off1 = (0 as u8);
__init[0].off2 = (0 as u8);
__init[0].hstart = (((255 as i32)) as u8);
__init[0].hstop = (((255 as i32)) as u8);
__init[0].wd_len = (((1 as i32)) as u8);
__init[0].bp_mode = (((255 as i32)) as u8);
__init[0].bgp_ctrl = (((255 as i32)) as u8);
__init[0].lane_ctrl = (((1 as i32)) as u8);
__init[0].dir = (0 as u8);
__init[0].stream_type = (0 as u8);
__init[1].si = (((63 as i32)) as u16);
__init[1].off1 = (0 as u8);
__init[1].off2 = (0 as u8);
__init[1].hstart = (((3 as i32)) as u8);
__init[1].hstop = (((6 as i32)) as u8);
__init[1].wd_len = (((7 as i32)) as u8);
__init[1].bp_mode = (0 as u8);
__init[1].bgp_ctrl = (((255 as i32)) as u8);
__init[1].lane_ctrl = (0 as u8);
__init[1].dir = (0 as u8);
__init[1].stream_type = (((2 as i32)) as u8);
__init[2].si = (((31 as i32)) as u16);
__init[2].off1 = (((11 as i32)) as u8);
__init[2].off2 = (((11 as i32)) as u8);
__init[2].hstart = (((255 as i32)) as u8);
__init[2].hstop = (((255 as i32)) as u8);
__init[2].wd_len = (((4 as i32)) as u8);
__init[2].bp_mode = (((1 as i32)) as u8);
__init[2].bgp_ctrl = (((255 as i32)) as u8);
__init[2].lane_ctrl = (0 as u8);
__init[2].dir = (0 as u8);
__init[2].stream_type = (((2 as i32)) as u8);
__init[3].si = (((7 as i32)) as u16);
__init[3].off1 = (((1 as i32)) as u8);
__init[3].off2 = (0 as u8);
__init[3].hstart = (((255 as i32)) as u8);
__init[3].hstop = (((255 as i32)) as u8);
__init[3].wd_len = (((255 as i32)) as u8);
__init[3].bp_mode = (((255 as i32)) as u8);
__init[3].bgp_ctrl = (((255 as i32)) as u8);
__init[3].lane_ctrl = (0 as u8);
__init[3].dir = (0 as u8);
__init[3].stream_type = (0 as u8);
__init[4].si = (0 as u16);
__init[4].off1 = (0 as u8);
__init[4].off2 = (0 as u8);
__init[4].hstart = (((255 as i32)) as u8);
__init[4].hstop = (((255 as i32)) as u8);
__init[4].wd_len = (((255 as i32)) as u8);
__init[4].bp_mode = (((255 as i32)) as u8);
__init[4].bgp_ctrl = (0 as u8);
__init[4].lane_ctrl = (0 as u8);
__init[4].dir = (0 as u8);
__init[4].stream_type = (0 as u8);
__init[5].si = (((399 as i32)) as u16);
__init[5].off1 = (0 as u8);
__init[5].off2 = (0 as u8);
__init[5].hstart = (((8 as i32)) as u8);
__init[5].hstop = (((8 as i32)) as u8);
__init[5].wd_len = (((15 as i32)) as u8);
__init[5].bp_mode = (0 as u8);
__init[5].bgp_ctrl = (0 as u8);
__init[5].lane_ctrl = (0 as u8);
__init[5].dir = (0 as u8);
__init[5].stream_type = (((1 as i32)) as u8);
__init[6].si = (((255 as i32)) as u16);
__init[6].off1 = (((255 as i32)) as u8);
__init[6].off2 = (((255 as i32)) as u8);
__init[6].hstart = (((255 as i32)) as u8);
__init[6].hstop = (((255 as i32)) as u8);
__init[6].wd_len = (((255 as i32)) as u8);
__init[6].bp_mode = (((255 as i32)) as u8);
__init[6].bgp_ctrl = (((255 as i32)) as u8);
__init[6].lane_ctrl = (((255 as i32)) as u8);
__init[6].dir = (((255 as i32)) as u8);
__init[6].stream_type = (((255 as i32)) as u8);
__init[7].si = (((255 as i32)) as u16);
__init[7].off1 = (((255 as i32)) as u8);
__init[7].off2 = (((255 as i32)) as u8);
__init[7].hstart = (((255 as i32)) as u8);
__init[7].hstop = (((255 as i32)) as u8);
__init[7].wd_len = (((255 as i32)) as u8);
__init[7].bp_mode = (((255 as i32)) as u8);
__init[7].bgp_ctrl = (((255 as i32)) as u8);
__init[7].lane_ctrl = (((255 as i32)) as u8);
__init[7].dir = (((255 as i32)) as u8);
__init[7].stream_type = (((255 as i32)) as u8);
__init[8].si = (((49 as i32)) as u16);
__init[8].off1 = (0 as u8);
__init[8].off2 = (0 as u8);
__init[8].hstart = (0 as u8);
__init[8].hstop = (((15 as i32)) as u8);
__init[8].wd_len = (((24 as i32)) as u8);
__init[8].bp_mode = (((1 as i32)) as u8);
__init[8].bgp_ctrl = (0 as u8);
__init[8].lane_ctrl = (((1 as i32)) as u8);
__init[8].dir = (0 as u8);
__init[8].stream_type = (((1 as i32)) as u8);
__init[9].si = (((255 as i32)) as u16);
__init[9].off1 = (((255 as i32)) as u8);
__init[9].off2 = (((255 as i32)) as u8);
__init[9].hstart = (((255 as i32)) as u8);
__init[9].hstop = (((255 as i32)) as u8);
__init[9].wd_len = (((255 as i32)) as u8);
__init[9].bp_mode = (((255 as i32)) as u8);
__init[9].bgp_ctrl = (((255 as i32)) as u8);
__init[9].lane_ctrl = (((255 as i32)) as u8);
__init[9].dir = (((255 as i32)) as u8);
__init[9].stream_type = (((255 as i32)) as u8);
__init[10].si = (((255 as i32)) as u16);
__init[10].off1 = (((255 as i32)) as u8);
__init[10].off2 = (((255 as i32)) as u8);
__init[10].hstart = (((255 as i32)) as u8);
__init[10].hstop = (((255 as i32)) as u8);
__init[10].wd_len = (((255 as i32)) as u8);
__init[10].bp_mode = (((255 as i32)) as u8);
__init[10].bgp_ctrl = (((255 as i32)) as u8);
__init[10].lane_ctrl = (((255 as i32)) as u8);
__init[10].dir = (((255 as i32)) as u8);
__init[10].stream_type = (((255 as i32)) as u8);
__init[11].si = (((255 as i32)) as u16);
__init[11].off1 = (((255 as i32)) as u8);
__init[11].off2 = (((255 as i32)) as u8);
__init[11].hstart = (((255 as i32)) as u8);
__init[11].hstop = (((255 as i32)) as u8);
__init[11].wd_len = (((255 as i32)) as u8);
__init[11].bp_mode = (((255 as i32)) as u8);
__init[11].bgp_ctrl = (((255 as i32)) as u8);
__init[11].lane_ctrl = (((255 as i32)) as u8);
__init[11].dir = (((255 as i32)) as u8);
__init[11].stream_type = (((255 as i32)) as u8);
__init } };
    pub static mut rx_frame_params_dsd: [port_params; 13] = unsafe { { let mut __init: [port_params; 13] = core::mem::zeroed();
__init[0].si = (((3 as i32)) as u16);
__init[0].off1 = (0 as u8);
__init[0].off2 = (0 as u8);
__init[0].hstart = (((255 as i32)) as u8);
__init[0].hstop = (((255 as i32)) as u8);
__init[0].wd_len = (((1 as i32)) as u8);
__init[0].bp_mode = (((255 as i32)) as u8);
__init[0].bgp_ctrl = (((255 as i32)) as u8);
__init[0].lane_ctrl = (((1 as i32)) as u8);
__init[0].dir = (0 as u8);
__init[0].stream_type = (0 as u8);
__init[1].si = (((31 as i32)) as u16);
__init[1].off1 = (0 as u8);
__init[1].off2 = (0 as u8);
__init[1].hstart = (((3 as i32)) as u8);
__init[1].hstop = (((6 as i32)) as u8);
__init[1].wd_len = (((7 as i32)) as u8);
__init[1].bp_mode = (0 as u8);
__init[1].bgp_ctrl = (((255 as i32)) as u8);
__init[1].lane_ctrl = (0 as u8);
__init[1].dir = (0 as u8);
__init[1].stream_type = (((2 as i32)) as u8);
__init[2].si = (((31 as i32)) as u16);
__init[2].off1 = (((11 as i32)) as u8);
__init[2].off2 = (((11 as i32)) as u8);
__init[2].hstart = (((255 as i32)) as u8);
__init[2].hstop = (((255 as i32)) as u8);
__init[2].wd_len = (((4 as i32)) as u8);
__init[2].bp_mode = (((1 as i32)) as u8);
__init[2].bgp_ctrl = (((255 as i32)) as u8);
__init[2].lane_ctrl = (0 as u8);
__init[2].dir = (0 as u8);
__init[2].stream_type = (((2 as i32)) as u8);
__init[3].si = (((7 as i32)) as u16);
__init[3].off1 = (((9 as i32)) as u8);
__init[3].off2 = (0 as u8);
__init[3].hstart = (((255 as i32)) as u8);
__init[3].hstop = (((255 as i32)) as u8);
__init[3].wd_len = (((255 as i32)) as u8);
__init[3].bp_mode = (((255 as i32)) as u8);
__init[3].bgp_ctrl = (((1 as i32)) as u8);
__init[3].lane_ctrl = (0 as u8);
__init[3].dir = (0 as u8);
__init[3].stream_type = (0 as u8);
__init[4].si = (((3 as i32)) as u16);
__init[4].off1 = (((1 as i32)) as u8);
__init[4].off2 = (0 as u8);
__init[4].hstart = (((255 as i32)) as u8);
__init[4].hstop = (((255 as i32)) as u8);
__init[4].wd_len = (((255 as i32)) as u8);
__init[4].bp_mode = (((255 as i32)) as u8);
__init[4].bgp_ctrl = (((3 as i32)) as u8);
__init[4].lane_ctrl = (0 as u8);
__init[4].dir = (0 as u8);
__init[4].stream_type = (0 as u8);
__init[5].si = (((255 as i32)) as u16);
__init[5].off1 = (((255 as i32)) as u8);
__init[5].off2 = (((255 as i32)) as u8);
__init[5].hstart = (((255 as i32)) as u8);
__init[5].hstop = (((255 as i32)) as u8);
__init[5].wd_len = (((255 as i32)) as u8);
__init[5].bp_mode = (((255 as i32)) as u8);
__init[5].bgp_ctrl = (((255 as i32)) as u8);
__init[5].lane_ctrl = (((255 as i32)) as u8);
__init[5].dir = (((255 as i32)) as u8);
__init[5].stream_type = (((255 as i32)) as u8);
__init[6].si = (((255 as i32)) as u16);
__init[6].off1 = (((255 as i32)) as u8);
__init[6].off2 = (((255 as i32)) as u8);
__init[6].hstart = (((255 as i32)) as u8);
__init[6].hstop = (((255 as i32)) as u8);
__init[6].wd_len = (((255 as i32)) as u8);
__init[6].bp_mode = (((255 as i32)) as u8);
__init[6].bgp_ctrl = (((255 as i32)) as u8);
__init[6].lane_ctrl = (((255 as i32)) as u8);
__init[6].dir = (((255 as i32)) as u8);
__init[6].stream_type = (((255 as i32)) as u8);
__init[7].si = (((49 as i32)) as u16);
__init[7].off1 = (0 as u8);
__init[7].off2 = (0 as u8);
__init[7].hstart = (0 as u8);
__init[7].hstop = (((15 as i32)) as u8);
__init[7].wd_len = (((24 as i32)) as u8);
__init[7].bp_mode = (((1 as i32)) as u8);
__init[7].bgp_ctrl = (0 as u8);
__init[7].lane_ctrl = (((1 as i32)) as u8);
__init[7].dir = (0 as u8);
__init[7].stream_type = (((1 as i32)) as u8);
__init[8].si = (((255 as i32)) as u16);
__init[8].off1 = (((255 as i32)) as u8);
__init[8].off2 = (((255 as i32)) as u8);
__init[8].hstart = (((255 as i32)) as u8);
__init[8].hstop = (((255 as i32)) as u8);
__init[8].wd_len = (((255 as i32)) as u8);
__init[8].bp_mode = (((255 as i32)) as u8);
__init[8].bgp_ctrl = (((255 as i32)) as u8);
__init[8].lane_ctrl = (((255 as i32)) as u8);
__init[8].dir = (((255 as i32)) as u8);
__init[8].stream_type = (((255 as i32)) as u8);
__init[9].si = (((255 as i32)) as u16);
__init[9].off1 = (((255 as i32)) as u8);
__init[9].off2 = (((255 as i32)) as u8);
__init[9].hstart = (((255 as i32)) as u8);
__init[9].hstop = (((255 as i32)) as u8);
__init[9].wd_len = (((255 as i32)) as u8);
__init[9].bp_mode = (((255 as i32)) as u8);
__init[9].bgp_ctrl = (((255 as i32)) as u8);
__init[9].lane_ctrl = (((255 as i32)) as u8);
__init[9].dir = (((255 as i32)) as u8);
__init[9].stream_type = (((255 as i32)) as u8);
__init[10].si = (((255 as i32)) as u16);
__init[10].off1 = (((255 as i32)) as u8);
__init[10].off2 = (((255 as i32)) as u8);
__init[10].hstart = (((255 as i32)) as u8);
__init[10].hstop = (((255 as i32)) as u8);
__init[10].wd_len = (((255 as i32)) as u8);
__init[10].bp_mode = (((255 as i32)) as u8);
__init[10].bgp_ctrl = (((255 as i32)) as u8);
__init[10].lane_ctrl = (((255 as i32)) as u8);
__init[10].dir = (((255 as i32)) as u8);
__init[10].stream_type = (((255 as i32)) as u8);
__init } };
    pub static mut rx_frame_params_44p1KHz: [port_params; 13] = unsafe { { let mut __init: [port_params; 13] = core::mem::zeroed();
__init[0].si = (((3 as i32)) as u16);
__init[0].off1 = (0 as u8);
__init[0].off2 = (0 as u8);
__init[0].hstart = (((255 as i32)) as u8);
__init[0].hstop = (((255 as i32)) as u8);
__init[0].wd_len = (((1 as i32)) as u8);
__init[0].bp_mode = (((255 as i32)) as u8);
__init[0].bgp_ctrl = (((255 as i32)) as u8);
__init[0].lane_ctrl = (((1 as i32)) as u8);
__init[0].dir = (0 as u8);
__init[0].stream_type = (0 as u8);
__init[1].si = (((63 as i32)) as u16);
__init[1].off1 = (0 as u8);
__init[1].off2 = (0 as u8);
__init[1].hstart = (((3 as i32)) as u8);
__init[1].hstop = (((6 as i32)) as u8);
__init[1].wd_len = (((7 as i32)) as u8);
__init[1].bp_mode = (0 as u8);
__init[1].bgp_ctrl = (((255 as i32)) as u8);
__init[1].lane_ctrl = (0 as u8);
__init[1].dir = (0 as u8);
__init[1].stream_type = (((2 as i32)) as u8);
__init[2].si = (((31 as i32)) as u16);
__init[2].off1 = (((11 as i32)) as u8);
__init[2].off2 = (((11 as i32)) as u8);
__init[2].hstart = (((255 as i32)) as u8);
__init[2].hstop = (((255 as i32)) as u8);
__init[2].wd_len = (((4 as i32)) as u8);
__init[2].bp_mode = (((1 as i32)) as u8);
__init[2].bgp_ctrl = (((255 as i32)) as u8);
__init[2].lane_ctrl = (0 as u8);
__init[2].dir = (0 as u8);
__init[2].stream_type = (((2 as i32)) as u8);
__init[3].si = (((3 as i32)) as u16);
__init[3].off1 = (((1 as i32)) as u8);
__init[3].off2 = (0 as u8);
__init[3].hstart = (((255 as i32)) as u8);
__init[3].hstop = (((255 as i32)) as u8);
__init[3].wd_len = (((255 as i32)) as u8);
__init[3].bp_mode = (((255 as i32)) as u8);
__init[3].bgp_ctrl = (((1 as i32)) as u8);
__init[3].lane_ctrl = (0 as u8);
__init[3].dir = (0 as u8);
__init[3].stream_type = (0 as u8);
__init[4].si = (0 as u16);
__init[4].off1 = (0 as u8);
__init[4].off2 = (0 as u8);
__init[4].hstart = (((255 as i32)) as u8);
__init[4].hstop = (((255 as i32)) as u8);
__init[4].wd_len = (((255 as i32)) as u8);
__init[4].bp_mode = (((255 as i32)) as u8);
__init[4].bgp_ctrl = (0 as u8);
__init[4].lane_ctrl = (0 as u8);
__init[4].dir = (0 as u8);
__init[4].stream_type = (0 as u8);
__init[5].si = (((511 as i32)) as u16);
__init[5].off1 = (0 as u8);
__init[5].off2 = (0 as u8);
__init[5].hstart = (((8 as i32)) as u8);
__init[5].hstop = (((8 as i32)) as u8);
__init[5].wd_len = (((15 as i32)) as u8);
__init[5].bp_mode = (0 as u8);
__init[5].bgp_ctrl = (0 as u8);
__init[5].lane_ctrl = (0 as u8);
__init[5].dir = (0 as u8);
__init[5].stream_type = (((1 as i32)) as u8);
__init[6].si = (((255 as i32)) as u16);
__init[6].off1 = (((255 as i32)) as u8);
__init[6].off2 = (((255 as i32)) as u8);
__init[6].hstart = (((255 as i32)) as u8);
__init[6].hstop = (((255 as i32)) as u8);
__init[6].wd_len = (((255 as i32)) as u8);
__init[6].bp_mode = (((255 as i32)) as u8);
__init[6].bgp_ctrl = (((255 as i32)) as u8);
__init[6].lane_ctrl = (((255 as i32)) as u8);
__init[6].dir = (((255 as i32)) as u8);
__init[6].stream_type = (((255 as i32)) as u8);
__init[7].si = (((255 as i32)) as u16);
__init[7].off1 = (((255 as i32)) as u8);
__init[7].off2 = (((255 as i32)) as u8);
__init[7].hstart = (((255 as i32)) as u8);
__init[7].hstop = (((255 as i32)) as u8);
__init[7].wd_len = (((255 as i32)) as u8);
__init[7].bp_mode = (((255 as i32)) as u8);
__init[7].bgp_ctrl = (((255 as i32)) as u8);
__init[7].lane_ctrl = (((255 as i32)) as u8);
__init[7].dir = (((255 as i32)) as u8);
__init[7].stream_type = (((255 as i32)) as u8);
__init[8].si = (((63 as i32)) as u16);
__init[8].off1 = (0 as u8);
__init[8].off2 = (0 as u8);
__init[8].hstart = (0 as u8);
__init[8].hstop = (((15 as i32)) as u8);
__init[8].wd_len = (((31 as i32)) as u8);
__init[8].bp_mode = (((1 as i32)) as u8);
__init[8].bgp_ctrl = (0 as u8);
__init[8].lane_ctrl = (((1 as i32)) as u8);
__init[8].dir = (0 as u8);
__init[8].stream_type = (((1 as i32)) as u8);
__init[9].si = (((255 as i32)) as u16);
__init[9].off1 = (((255 as i32)) as u8);
__init[9].off2 = (((255 as i32)) as u8);
__init[9].hstart = (((255 as i32)) as u8);
__init[9].hstop = (((255 as i32)) as u8);
__init[9].wd_len = (((255 as i32)) as u8);
__init[9].bp_mode = (((255 as i32)) as u8);
__init[9].bgp_ctrl = (((255 as i32)) as u8);
__init[9].lane_ctrl = (((255 as i32)) as u8);
__init[9].dir = (((255 as i32)) as u8);
__init[9].stream_type = (((255 as i32)) as u8);
__init[10].si = (((255 as i32)) as u16);
__init[10].off1 = (((255 as i32)) as u8);
__init[10].off2 = (((255 as i32)) as u8);
__init[10].hstart = (((255 as i32)) as u8);
__init[10].hstop = (((255 as i32)) as u8);
__init[10].wd_len = (((255 as i32)) as u8);
__init[10].bp_mode = (((255 as i32)) as u8);
__init[10].bgp_ctrl = (((255 as i32)) as u8);
__init[10].lane_ctrl = (((255 as i32)) as u8);
__init[10].dir = (((255 as i32)) as u8);
__init[10].stream_type = (((255 as i32)) as u8);
__init[11].si = (((255 as i32)) as u16);
__init[11].off1 = (((255 as i32)) as u8);
__init[11].off2 = (((255 as i32)) as u8);
__init[11].hstart = (((255 as i32)) as u8);
__init[11].hstop = (((255 as i32)) as u8);
__init[11].wd_len = (((255 as i32)) as u8);
__init[11].bp_mode = (((255 as i32)) as u8);
__init[11].bgp_ctrl = (((255 as i32)) as u8);
__init[11].lane_ctrl = (((255 as i32)) as u8);
__init[11].dir = (((255 as i32)) as u8);
__init[11].stream_type = (((255 as i32)) as u8);
__init } };
    pub static mut wsa_frame_params_default: [port_params; 13] = unsafe { { let mut __init: [port_params; 13] = core::mem::zeroed();
__init[0].si = (((7 as i32)) as u16);
__init[0].off1 = (((1 as i32)) as u8);
__init[0].off2 = (((255 as i32)) as u8);
__init[0].hstart = (((255 as i32)) as u8);
__init[0].hstop = (((255 as i32)) as u8);
__init[0].wd_len = (((255 as i32)) as u8);
__init[0].bp_mode = (0 as u8);
__init[0].bgp_ctrl = (((255 as i32)) as u8);
__init[0].lane_ctrl = (((255 as i32)) as u8);
__init[0].dir = (0 as u8);
__init[0].stream_type = (0 as u8);
__init[1].si = (((31 as i32)) as u16);
__init[1].off1 = (((3 as i32)) as u8);
__init[1].off2 = (((7 as i32)) as u8);
__init[1].hstart = (((255 as i32)) as u8);
__init[1].hstop = (((255 as i32)) as u8);
__init[1].wd_len = (((255 as i32)) as u8);
__init[1].bp_mode = (((1 as i32)) as u8);
__init[1].bgp_ctrl = (((255 as i32)) as u8);
__init[1].lane_ctrl = (((255 as i32)) as u8);
__init[1].dir = (0 as u8);
__init[1].stream_type = (0 as u8);
__init[2].si = (((63 as i32)) as u16);
__init[2].off1 = (((5 as i32)) as u8);
__init[2].off2 = (((31 as i32)) as u8);
__init[2].hstart = (((255 as i32)) as u8);
__init[2].hstop = (((255 as i32)) as u8);
__init[2].wd_len = (((255 as i32)) as u8);
__init[2].bp_mode = (((1 as i32)) as u8);
__init[2].bgp_ctrl = (((255 as i32)) as u8);
__init[2].lane_ctrl = (((255 as i32)) as u8);
__init[2].dir = (0 as u8);
__init[2].stream_type = (0 as u8);
__init[3].si = (((7 as i32)) as u16);
__init[3].off1 = (((2 as i32)) as u8);
__init[3].off2 = (((255 as i32)) as u8);
__init[3].hstart = (((255 as i32)) as u8);
__init[3].hstop = (((255 as i32)) as u8);
__init[3].wd_len = (((255 as i32)) as u8);
__init[3].bp_mode = (0 as u8);
__init[3].bgp_ctrl = (((255 as i32)) as u8);
__init[3].lane_ctrl = (((255 as i32)) as u8);
__init[3].dir = (0 as u8);
__init[3].stream_type = (0 as u8);
__init[4].si = (((31 as i32)) as u16);
__init[4].off1 = (((4 as i32)) as u8);
__init[4].off2 = (((7 as i32)) as u8);
__init[4].hstart = (((255 as i32)) as u8);
__init[4].hstop = (((255 as i32)) as u8);
__init[4].wd_len = (((255 as i32)) as u8);
__init[4].bp_mode = (((1 as i32)) as u8);
__init[4].bgp_ctrl = (((255 as i32)) as u8);
__init[4].lane_ctrl = (((255 as i32)) as u8);
__init[4].dir = (0 as u8);
__init[4].stream_type = (0 as u8);
__init[5].si = (((63 as i32)) as u16);
__init[5].off1 = (((21 as i32)) as u8);
__init[5].off2 = (((31 as i32)) as u8);
__init[5].hstart = (((255 as i32)) as u8);
__init[5].hstop = (((255 as i32)) as u8);
__init[5].wd_len = (((255 as i32)) as u8);
__init[5].bp_mode = (((1 as i32)) as u8);
__init[5].bgp_ctrl = (((255 as i32)) as u8);
__init[5].lane_ctrl = (((255 as i32)) as u8);
__init[5].dir = (0 as u8);
__init[5].stream_type = (0 as u8);
__init[6].si = (((399 as i32)) as u16);
__init[6].off1 = (0 as u8);
__init[6].off2 = (((255 as i32)) as u8);
__init[6].hstart = (((8 as i32)) as u8);
__init[6].hstop = (((8 as i32)) as u8);
__init[6].wd_len = (((8 as i32)) as u8);
__init[6].bp_mode = (0 as u8);
__init[6].bgp_ctrl = (((255 as i32)) as u8);
__init[6].lane_ctrl = (((255 as i32)) as u8);
__init[6].dir = (0 as u8);
__init[6].stream_type = (((1 as i32)) as u8);
__init[7].si = (((399 as i32)) as u16);
__init[7].off1 = (0 as u8);
__init[7].off2 = (((255 as i32)) as u8);
__init[7].hstart = (((14 as i32)) as u8);
__init[7].hstop = (((14 as i32)) as u8);
__init[7].wd_len = (((15 as i32)) as u8);
__init[7].bp_mode = (((1 as i32)) as u8);
__init[7].bgp_ctrl = (0 as u8);
__init[7].lane_ctrl = (0 as u8);
__init[7].dir = (0 as u8);
__init[7].stream_type = (((1 as i32)) as u8);
__init[8].si = (((399 as i32)) as u16);
__init[8].off1 = (0 as u8);
__init[8].off2 = (((255 as i32)) as u8);
__init[8].hstart = (((14 as i32)) as u8);
__init[8].hstop = (((14 as i32)) as u8);
__init[8].wd_len = (((15 as i32)) as u8);
__init[8].bp_mode = (((1 as i32)) as u8);
__init[8].bgp_ctrl = (0 as u8);
__init[8].lane_ctrl = (0 as u8);
__init[8].dir = (0 as u8);
__init[8].stream_type = (((1 as i32)) as u8);
__init[9].si = (((15 as i32)) as u16);
__init[9].off1 = (((6 as i32)) as u8);
__init[9].off2 = (((255 as i32)) as u8);
__init[9].hstart = (((255 as i32)) as u8);
__init[9].hstop = (((255 as i32)) as u8);
__init[9].wd_len = (0 as u8);
__init[9].bp_mode = (((1 as i32)) as u8);
__init[9].bgp_ctrl = (((255 as i32)) as u8);
__init[9].lane_ctrl = (((255 as i32)) as u8);
__init[9].dir = (((1 as i32)) as u8);
__init[9].stream_type = (0 as u8);
__init[10].si = (((15 as i32)) as u16);
__init[10].off1 = (((13 as i32)) as u8);
__init[10].off2 = (((255 as i32)) as u8);
__init[10].hstart = (((255 as i32)) as u8);
__init[10].hstop = (((255 as i32)) as u8);
__init[10].wd_len = (((255 as i32)) as u8);
__init[10].bp_mode = (((1 as i32)) as u8);
__init[10].bgp_ctrl = (((255 as i32)) as u8);
__init[10].lane_ctrl = (((255 as i32)) as u8);
__init[10].dir = (((1 as i32)) as u8);
__init[10].stream_type = (0 as u8);
__init[11].si = (((255 as i32)) as u16);
__init[11].off1 = (((255 as i32)) as u8);
__init[11].off2 = (((255 as i32)) as u8);
__init[11].hstart = (((255 as i32)) as u8);
__init[11].hstop = (((255 as i32)) as u8);
__init[11].wd_len = (((255 as i32)) as u8);
__init[11].bp_mode = (0 as u8);
__init[11].bgp_ctrl = (((255 as i32)) as u8);
__init[11].lane_ctrl = (((255 as i32)) as u8);
__init[11].dir = (((1 as i32)) as u8);
__init[11].stream_type = (((1 as i32)) as u8);
__init[12].si = (((799 as i32)) as u16);
__init[12].off1 = (0 as u8);
__init[12].off2 = (((255 as i32)) as u8);
__init[12].hstart = (((15 as i32)) as u8);
__init[12].hstop = (((15 as i32)) as u8);
__init[12].wd_len = (((24 as i32)) as u8);
__init[12].bp_mode = (0 as u8);
__init[12].bgp_ctrl = (((255 as i32)) as u8);
__init[12].lane_ctrl = (((255 as i32)) as u8);
__init[12].dir = (((1 as i32)) as u8);
__init[12].stream_type = (((1 as i32)) as u8);
__init } };
    pub static mut wsa_frame_params_receiver: [port_params; 13] = unsafe { { let mut __init: [port_params; 13] = core::mem::zeroed();
__init[0].si = (((3 as i32)) as u16);
__init[0].off1 = (((1 as i32)) as u8);
__init[0].off2 = (((255 as i32)) as u8);
__init[0].hstart = (((255 as i32)) as u8);
__init[0].hstop = (((255 as i32)) as u8);
__init[0].wd_len = (((255 as i32)) as u8);
__init[0].bp_mode = (0 as u8);
__init[0].bgp_ctrl = (((255 as i32)) as u8);
__init[0].lane_ctrl = (((255 as i32)) as u8);
__init[0].dir = (0 as u8);
__init[0].stream_type = (0 as u8);
__init[1].si = (((31 as i32)) as u16);
__init[1].off1 = (((3 as i32)) as u8);
__init[1].off2 = (((7 as i32)) as u8);
__init[1].hstart = (((255 as i32)) as u8);
__init[1].hstop = (((255 as i32)) as u8);
__init[1].wd_len = (((255 as i32)) as u8);
__init[1].bp_mode = (((1 as i32)) as u8);
__init[1].bgp_ctrl = (((255 as i32)) as u8);
__init[1].lane_ctrl = (((255 as i32)) as u8);
__init[1].dir = (0 as u8);
__init[1].stream_type = (0 as u8);
__init[2].si = (((63 as i32)) as u16);
__init[2].off1 = (((5 as i32)) as u8);
__init[2].off2 = (((31 as i32)) as u8);
__init[2].hstart = (((255 as i32)) as u8);
__init[2].hstop = (((255 as i32)) as u8);
__init[2].wd_len = (((255 as i32)) as u8);
__init[2].bp_mode = (((1 as i32)) as u8);
__init[2].bgp_ctrl = (((255 as i32)) as u8);
__init[2].lane_ctrl = (((255 as i32)) as u8);
__init[2].dir = (0 as u8);
__init[2].stream_type = (0 as u8);
__init[3].si = (((3 as i32)) as u16);
__init[3].off1 = (((2 as i32)) as u8);
__init[3].off2 = (((255 as i32)) as u8);
__init[3].hstart = (((255 as i32)) as u8);
__init[3].hstop = (((255 as i32)) as u8);
__init[3].wd_len = (((255 as i32)) as u8);
__init[3].bp_mode = (0 as u8);
__init[3].bgp_ctrl = (((255 as i32)) as u8);
__init[3].lane_ctrl = (((255 as i32)) as u8);
__init[3].dir = (0 as u8);
__init[3].stream_type = (0 as u8);
__init[4].si = (((31 as i32)) as u16);
__init[4].off1 = (((4 as i32)) as u8);
__init[4].off2 = (((7 as i32)) as u8);
__init[4].hstart = (((255 as i32)) as u8);
__init[4].hstop = (((255 as i32)) as u8);
__init[4].wd_len = (((255 as i32)) as u8);
__init[4].bp_mode = (((1 as i32)) as u8);
__init[4].bgp_ctrl = (((255 as i32)) as u8);
__init[4].lane_ctrl = (((255 as i32)) as u8);
__init[4].dir = (0 as u8);
__init[4].stream_type = (0 as u8);
__init[5].si = (((63 as i32)) as u16);
__init[5].off1 = (((21 as i32)) as u8);
__init[5].off2 = (((31 as i32)) as u8);
__init[5].hstart = (((255 as i32)) as u8);
__init[5].hstop = (((255 as i32)) as u8);
__init[5].wd_len = (((255 as i32)) as u8);
__init[5].bp_mode = (((1 as i32)) as u8);
__init[5].bgp_ctrl = (((255 as i32)) as u8);
__init[5].lane_ctrl = (((255 as i32)) as u8);
__init[5].dir = (0 as u8);
__init[5].stream_type = (0 as u8);
__init[6].si = (((399 as i32)) as u16);
__init[6].off1 = (((255 as i32)) as u8);
__init[6].off2 = (((255 as i32)) as u8);
__init[6].hstart = (((8 as i32)) as u8);
__init[6].hstop = (((8 as i32)) as u8);
__init[6].wd_len = (((8 as i32)) as u8);
__init[6].bp_mode = (0 as u8);
__init[6].bgp_ctrl = (((255 as i32)) as u8);
__init[6].lane_ctrl = (((255 as i32)) as u8);
__init[6].dir = (0 as u8);
__init[6].stream_type = (((1 as i32)) as u8);
__init[7].si = (((399 as i32)) as u16);
__init[7].off1 = (0 as u8);
__init[7].off2 = (((255 as i32)) as u8);
__init[7].hstart = (((14 as i32)) as u8);
__init[7].hstop = (((14 as i32)) as u8);
__init[7].wd_len = (((15 as i32)) as u8);
__init[7].bp_mode = (((1 as i32)) as u8);
__init[7].bgp_ctrl = (0 as u8);
__init[7].lane_ctrl = (0 as u8);
__init[7].dir = (0 as u8);
__init[7].stream_type = (((1 as i32)) as u8);
__init[8].si = (((399 as i32)) as u16);
__init[8].off1 = (0 as u8);
__init[8].off2 = (((255 as i32)) as u8);
__init[8].hstart = (((14 as i32)) as u8);
__init[8].hstop = (((14 as i32)) as u8);
__init[8].wd_len = (((15 as i32)) as u8);
__init[8].bp_mode = (((1 as i32)) as u8);
__init[8].bgp_ctrl = (0 as u8);
__init[8].lane_ctrl = (0 as u8);
__init[8].dir = (0 as u8);
__init[8].stream_type = (((1 as i32)) as u8);
__init[9].si = (((15 as i32)) as u16);
__init[9].off1 = (((6 as i32)) as u8);
__init[9].off2 = (((255 as i32)) as u8);
__init[9].hstart = (((255 as i32)) as u8);
__init[9].hstop = (((255 as i32)) as u8);
__init[9].wd_len = (0 as u8);
__init[9].bp_mode = (((1 as i32)) as u8);
__init[9].bgp_ctrl = (((255 as i32)) as u8);
__init[9].lane_ctrl = (((255 as i32)) as u8);
__init[9].dir = (((1 as i32)) as u8);
__init[9].stream_type = (0 as u8);
__init[10].si = (((15 as i32)) as u16);
__init[10].off1 = (((13 as i32)) as u8);
__init[10].off2 = (((255 as i32)) as u8);
__init[10].hstart = (((255 as i32)) as u8);
__init[10].hstop = (((255 as i32)) as u8);
__init[10].wd_len = (((255 as i32)) as u8);
__init[10].bp_mode = (((1 as i32)) as u8);
__init[10].bgp_ctrl = (((255 as i32)) as u8);
__init[10].lane_ctrl = (((255 as i32)) as u8);
__init[10].dir = (((1 as i32)) as u8);
__init[10].stream_type = (0 as u8);
__init[11].si = (((255 as i32)) as u16);
__init[11].off1 = (((255 as i32)) as u8);
__init[11].off2 = (((255 as i32)) as u8);
__init[11].hstart = (((255 as i32)) as u8);
__init[11].hstop = (((255 as i32)) as u8);
__init[11].wd_len = (((255 as i32)) as u8);
__init[11].bp_mode = (0 as u8);
__init[11].bgp_ctrl = (((255 as i32)) as u8);
__init[11].lane_ctrl = (((255 as i32)) as u8);
__init[11].dir = (((1 as i32)) as u8);
__init[11].stream_type = (((1 as i32)) as u8);
__init[12].si = (((799 as i32)) as u16);
__init[12].off1 = (((255 as i32)) as u8);
__init[12].off2 = (((255 as i32)) as u8);
__init[12].hstart = (((15 as i32)) as u8);
__init[12].hstop = (((15 as i32)) as u8);
__init[12].wd_len = (((24 as i32)) as u8);
__init[12].bp_mode = (0 as u8);
__init[12].bgp_ctrl = (((255 as i32)) as u8);
__init[12].lane_ctrl = (((255 as i32)) as u8);
__init[12].dir = (((1 as i32)) as u8);
__init[12].stream_type = (((1 as i32)) as u8);
__init } };
    pub static sun_ssr_ops: snd_event_ops = unsafe { { let mut __init: snd_event_ops = core::mem::zeroed();
__init.enable = Some(sun_ssr_enable);
__init.disable = Some(sun_ssr_disable);
__init } };
    pub static mut smartpa_type_attr: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"smartpa_type\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(smartpa_type_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
    pub static mut sun_asoc_machine_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"sun-asoc-snd\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.pm = (((&raw const (snd_soc_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (sun_asoc_machine_of_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.probe = Some(msm_asoc_machine_probe);
__init.remove = Some(msm_asoc_machine_remove);
__init } };
}
use __globals::probe_cout;
use __globals::smartpa_num;
use __globals::smartpa_type;
use __globals::tdm_rx0_id;
use __globals::tdm_rx1_id;
use __globals::tdm_tx_id;
use __globals::smartpa_cust_name;
use __globals::tdm_rx_dailink_name;
use __globals::tdm_tx_dailink_name;
use __globals::smartpa_count;
pub use __globals::smartpa_dails;
use __globals::is_initial_boot;
use __globals::codec_reg_done;
use __globals::snd_soc_card_sun_msm;
use __globals::dmic_0_1_gpio_cnt;
use __globals::dmic_2_3_gpio_cnt;
use __globals::dmic_4_5_gpio_cnt;
use __globals::dmic_6_7_gpio_cnt;
use __globals::wcd_mbhc_cfg;
use __globals::__kforge_cl_0;
use __globals::msm_common_snd_controls;
use __globals::msm_common_be_ops;
use __globals::msm_int_dapm_widgets;
use __globals::proxy_tx_cpus;
use __globals::proxy_tx_codecs;
use __globals::proxy_tx_platforms;
use __globals::proxy_tx2_cpus;
use __globals::proxy_tx2_codecs;
use __globals::proxy_tx2_platforms;
use __globals::proxy_rx_cpus;
use __globals::proxy_rx_codecs;
use __globals::proxy_rx_platforms;
use __globals::usb_audio_rx_cpus;
use __globals::usb_audio_rx_codecs;
use __globals::usb_audio_rx_platforms;
use __globals::proxy_rx2_cpus;
use __globals::proxy_rx2_codecs;
use __globals::proxy_rx2_platforms;
use __globals::usb_audio_tx_cpus;
use __globals::usb_audio_tx_codecs;
use __globals::usb_audio_tx_platforms;
use __globals::pcm_dummy_tx0_cpus;
use __globals::pcm_dummy_tx0_codecs;
use __globals::pcm_dummy_tx0_platforms;
use __globals::pcm_dummy_rx0_cpus;
use __globals::pcm_dummy_rx0_codecs;
use __globals::pcm_dummy_rx0_platforms;
use __globals::pcm_dummy_tx1_cpus;
use __globals::pcm_dummy_tx1_codecs;
use __globals::pcm_dummy_tx1_platforms;
use __globals::msm_common_be_dai_links;
use __globals::rx_dma_rx6_cpus;
use __globals::rx_dma_rx6_codecs;
use __globals::rx_dma_rx6_platforms;
use __globals::wsa_dma_rx4_cpus;
use __globals::wsa_dma_rx4_codecs;
use __globals::wsa_dma_rx4_platforms;
use __globals::msm_swr_haptics_be_dai_links;
use __globals::btfm_0_rx_cpus;
use __globals::btfm_0_rx_codecs;
use __globals::btfm_0_rx_platforms;
use __globals::btfm_0_tx_cpus;
use __globals::btfm_0_tx_codecs;
use __globals::btfm_0_tx_platforms;
use __globals::msm_wcn_be_dai_links;
use __globals::btfm_1_rx_cpus;
use __globals::btfm_1_rx_codecs;
use __globals::btfm_1_rx_platforms;
use __globals::btfm_1_tx_cpus;
use __globals::btfm_1_tx_codecs;
use __globals::btfm_1_tx_platforms;
use __globals::msm_wcn_be_dai_links_ext;
use __globals::display_port_cpus;
use __globals::display_port_codecs;
use __globals::display_port_platforms;
use __globals::display_port1_cpus;
use __globals::display_port1_codecs;
use __globals::display_port1_platforms;
use __globals::ext_disp_be_dai_link;
use __globals::hdmi_rx_cpus;
use __globals::hdmi_rx_codecs;
use __globals::hdmi_rx_platforms;
use __globals::ext_hdmi_be_dai_link;
use __globals::wsa_dma_rx0_cpus;
use __globals::wsa_dma_rx0_codecs;
use __globals::wsa_dma_rx0_platforms;
use __globals::wsa_dma_rx1_cpus;
use __globals::wsa_dma_rx1_codecs;
use __globals::wsa_dma_rx1_platforms;
use __globals::wsa_dma_tx1_cpus;
use __globals::wsa_dma_tx1_codecs;
use __globals::wsa_dma_tx1_platforms;
use __globals::vi_feedback_cpus;
use __globals::vi_feedback_codecs;
use __globals::vi_feedback_platforms;
use __globals::cps_feedback_cpus;
use __globals::cps_feedback_codecs;
use __globals::cps_feedback_platforms;
use __globals::msm_wsa_cdc_dma_be_dai_links;
use __globals::wsa2_dma_rx0_cpus;
use __globals::wsa2_dma_rx0_codecs;
use __globals::wsa2_dma_rx0_platforms;
use __globals::wsa2_dma_rx1_cpus;
use __globals::wsa2_dma_rx1_codecs;
use __globals::wsa2_dma_rx1_platforms;
use __globals::wsa2_dma_tx1_cpus;
use __globals::wsa2_dma_tx1_codecs;
use __globals::wsa2_dma_tx1_platforms;
use __globals::wsa2_vi_feedback_cpus;
use __globals::wsa2_vi_feedback_codecs;
use __globals::wsa2_vi_feedback_platforms;
use __globals::wsa2_cps_feedback_cpus;
use __globals::wsa2_cps_feedback_codecs;
use __globals::wsa2_cps_feedback_platforms;
use __globals::msm_wsa2_cdc_dma_be_dai_links;
use __globals::wsa_wsa2_dma_rx0_cpus;
use __globals::wsa_wsa2_dma_rx0_codecs;
use __globals::wsa_wsa2_dma_rx0_platforms;
use __globals::wsa_wsa2_dma_rx1_cpus;
use __globals::wsa_wsa2_dma_rx1_codecs;
use __globals::wsa_wsa2_dma_rx1_platforms;
use __globals::wsa_wsa2_dma_tx1_cpus;
use __globals::wsa_wsa2_dma_tx1_codecs;
use __globals::wsa_wsa2_dma_tx1_platforms;
use __globals::wsa_wsa2_vi_feedback_cpus;
use __globals::wsa_wsa2_vi_feedback_codecs;
use __globals::wsa_wsa2_vi_feedback_platforms;
use __globals::wsa_wsa2_cps_feedback_cpus;
use __globals::wsa_wsa2_cps_feedback_codecs;
use __globals::wsa_wsa2_cps_feedback_platforms;
use __globals::msm_wsa_wsa2_cdc_dma_be_dai_links;
use __globals::rx_dma_rx0_cpus;
use __globals::rx_dma_rx0_codecs;
use __globals::rx_dma_rx0_platforms;
use __globals::rx_dma_rx1_cpus;
use __globals::rx_dma_rx1_codecs;
use __globals::rx_dma_rx1_platforms;
use __globals::rx_dma_rx2_cpus;
use __globals::rx_dma_rx2_codecs;
use __globals::rx_dma_rx2_platforms;
use __globals::rx_dma_rx3_cpus;
use __globals::rx_dma_rx3_codecs;
use __globals::rx_dma_rx3_platforms;
use __globals::rx_dma_rx5_cpus;
use __globals::rx_dma_rx5_codecs;
use __globals::rx_dma_rx5_platforms;
use __globals::msm_rx_cdc_dma_be_dai_links;
use __globals::tx_dma_tx4_cpus;
use __globals::tx_dma_tx4_codecs;
use __globals::tx_dma_tx4_platforms;
use __globals::msm_tx_cdc_dma_be_dai_links;
use __globals::tx_dma_tx3_cpus;
use __globals::tx_dma_tx3_codecs;
use __globals::tx_dma_tx3_platforms;
use __globals::va_dma_tx0_cpus;
use __globals::va_dma_tx0_codecs;
use __globals::va_dma_tx0_platforms;
use __globals::msm_cdc_tx_va_dma_be_dai_links;
use __globals::tx_dma_qmp_normal_cpus;
use __globals::tx_dma_qmp_normal_codecs;
use __globals::tx_dma_qmp_normal_platforms;
use __globals::va_dma_qmp_normal_cpus;
use __globals::va_dma_qmp_normal_codecs;
use __globals::va_dma_qmp_normal_platforms;
use __globals::va_dma_qmp_lp_cpus;
use __globals::va_dma_qmp_lp_codecs;
use __globals::va_dma_qmp_lp_platforms;
use __globals::tx_dma_qmp_tx4_cpus;
use __globals::tx_dma_qmp_tx4_codecs;
use __globals::tx_dma_qmp_tx4_platforms;
use __globals::msm_cdc_qmp_dma_be_dai_links;
use __globals::va_dma_tx1_cpus;
use __globals::va_dma_tx1_codecs;
use __globals::va_dma_tx1_platforms;
use __globals::va_dma_tx2_cpus;
use __globals::va_dma_tx2_codecs;
use __globals::va_dma_tx2_platforms;
use __globals::msm_va_cdc_dma_be_dai_links;
use __globals::pri_mi2s_rx_cpus;
use __globals::pri_mi2s_rx_codecs;
use __globals::pri_mi2s_rx_platforms;
use __globals::pri_mi2s_tx_cpus;
use __globals::pri_mi2s_tx_codecs;
use __globals::pri_mi2s_tx_platforms;
use __globals::sec_mi2s_rx_cpus;
use __globals::sec_mi2s_rx_codecs;
use __globals::sec_mi2s_rx_platforms;
use __globals::sec_mi2s_tx_cpus;
use __globals::sec_mi2s_tx_codecs;
use __globals::sec_mi2s_tx_platforms;
use __globals::tert_mi2s_rx_cpus;
use __globals::tert_mi2s_rx_codecs;
use __globals::tert_mi2s_rx_platforms;
use __globals::tert_mi2s_tx_cpus;
use __globals::tert_mi2s_tx_codecs;
use __globals::tert_mi2s_tx_platforms;
use __globals::quat_mi2s_rx_cpus;
use __globals::quat_mi2s_rx_codecs;
use __globals::quat_mi2s_rx_platforms;
use __globals::quat_mi2s_tx_cpus;
use __globals::quat_mi2s_tx_codecs;
use __globals::quat_mi2s_tx_platforms;
use __globals::quin_mi2s_rx_cpus;
use __globals::quin_mi2s_rx_codecs;
use __globals::quin_mi2s_rx_platforms;
use __globals::quin_mi2s_tx_cpus;
use __globals::quin_mi2s_tx_codecs;
use __globals::quin_mi2s_tx_platforms;
use __globals::sen_mi2s_rx_cpus;
use __globals::sen_mi2s_rx_codecs;
use __globals::sen_mi2s_rx_platforms;
use __globals::sen_mi2s_tx_cpus;
use __globals::sen_mi2s_tx_codecs;
use __globals::sen_mi2s_tx_platforms;
use __globals::sep_mi2s_rx_cpus;
use __globals::sep_mi2s_rx_codecs;
use __globals::sep_mi2s_rx_platforms;
use __globals::sep_mi2s_tx_cpus;
use __globals::sep_mi2s_tx_codecs;
use __globals::sep_mi2s_tx_platforms;
use __globals::msm_mi2s_dai_links;
use __globals::pri_tdm_rx_0_cpus;
use __globals::pri_tdm_rx_0_codecs;
use __globals::pri_tdm_rx_0_platforms;
use __globals::pri_tdm_tx_0_cpus;
use __globals::pri_tdm_tx_0_codecs;
use __globals::pri_tdm_tx_0_platforms;
use __globals::sec_tdm_rx_0_cpus;
use __globals::sec_tdm_rx_0_codecs;
use __globals::sec_tdm_rx_0_platforms;
use __globals::sec_tdm_tx_0_cpus;
use __globals::sec_tdm_tx_0_codecs;
use __globals::sec_tdm_tx_0_platforms;
use __globals::tert_tdm_rx_0_cpus;
use __globals::tert_tdm_rx_0_codecs;
use __globals::tert_tdm_rx_0_platforms;
use __globals::tert_tdm_tx_0_cpus;
use __globals::tert_tdm_tx_0_codecs;
use __globals::tert_tdm_tx_0_platforms;
use __globals::quat_tdm_rx_0_cpus;
use __globals::quat_tdm_rx_0_codecs;
use __globals::quat_tdm_rx_0_platforms;
use __globals::quat_tdm_tx_0_cpus;
use __globals::quat_tdm_tx_0_codecs;
use __globals::quat_tdm_tx_0_platforms;
use __globals::quin_tdm_rx_0_cpus;
use __globals::quin_tdm_rx_0_codecs;
use __globals::quin_tdm_rx_0_platforms;
use __globals::quin_tdm_tx_0_cpus;
use __globals::quin_tdm_tx_0_codecs;
use __globals::quin_tdm_tx_0_platforms;
use __globals::sen_tdm_rx_0_cpus;
use __globals::sen_tdm_rx_0_codecs;
use __globals::sen_tdm_rx_0_platforms;
use __globals::sen_tdm_tx_0_cpus;
use __globals::sen_tdm_tx_0_codecs;
use __globals::sen_tdm_tx_0_platforms;
use __globals::sep_tdm_rx_0_cpus;
use __globals::sep_tdm_rx_0_codecs;
use __globals::sep_tdm_rx_0_platforms;
use __globals::sep_tdm_tx_0_cpus;
use __globals::sep_tdm_tx_0_codecs;
use __globals::sep_tdm_tx_0_platforms;
use __globals::msm_tdm_dai_links;
use __globals::msm_sun_dai_links;
use __globals::msm_stub_be_ops;
pub use __globals::snd_soc_card_stub_msm;
use __globals::auxpcm_rx_cpus;
use __globals::auxpcm_rx_codecs;
use __globals::auxpcm_rx_platforms;
use __globals::auxpcm_tx_cpus;
use __globals::auxpcm_tx_codecs;
use __globals::auxpcm_tx_platforms;
use __globals::msm_stub_be_dai_links;
use __globals::msm_stub_dai_links;
use __globals::sun_asoc_machine_of_match;
use __globals::sm_port_map;
use __globals::rx_frame_params_default;
use __globals::rx_frame_params_dsd;
use __globals::rx_frame_params_44p1KHz;
use __globals::wsa_frame_params_default;
use __globals::wsa_frame_params_receiver;
use __globals::sun_ssr_ops;
use __globals::smartpa_type_attr;
use __globals::sun_asoc_machine_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, msm_asoc_machine_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, msm_asoc_machine_exit");
core::arch::global_asm!(".globl __mod_device_table__kmod_machine_dlkm__of__sun_asoc_machine_of_match\n.set __mod_device_table__kmod_machine_dlkm__of__sun_asoc_machine_of_match, sun_asoc_machine_of_match\n.type __mod_device_table__kmod_machine_dlkm__of__sun_asoc_machine_of_match, %object\n.size __mod_device_table__kmod_machine_dlkm__of__sun_asoc_machine_of_match, 600");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_check_smartpa_type: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad check_smartpa_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_get_smartpa_type: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad get_smartpa_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_set_smartpa_type: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad set_smartpa_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_set_smartpa_codec: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad set_smartpa_codec ; .previous");

// source line 204
unsafe extern "C" fn usbhs_direction_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    if (wcd_mbhc_cfg).flip_switch {
        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as i64);
    } else {
        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (0 as i64);
    }
    return (0 as i32);
}

// source line 218
unsafe extern "C" fn msm_usbc_swap_gnd_mic(mut component: *mut snd_soc_component, mut active: bool) -> bool {
    let mut ret: i32 = (0 as i32);
    let mut card: *mut snd_soc_card = (*(component)).card;
    let mut pdata: *mut msm_asoc_mach_data = ((snd_soc_card_get_drvdata(card)) as *mut msm_asoc_mach_data);
    if (((!(!((*(pdata)).wcd_usbss_handle).is_null()))) && ((!(!((*(pdata)).fsa_handle).is_null())))) {
        return ((0 as i32)) != 0;
    }
    (wcd_mbhc_cfg).flip_switch = ((1 as i32)) != 0;
    if !((*(pdata)).fsa_handle).is_null() {
        ret = fsa4480_switch_event((*(pdata)).fsa_handle, (0 as u32));
    } else {
        if (wcd_mbhc_cfg).usbss_hsj_connect_enable {
            ret = wcd_usbss_switch_update((((7 as i32)) as u32), (((1 as i32)) as u32));
        } else {
            if ((wcd_mbhc_cfg).enable_usbc_analog) != 0 {
                ret = wcd_usbss_switch_update((((4 as i32)) as u32), (((1 as i32)) as u32));
            }
        }
    }
    if ((ret) == ((0 as i32))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 246
unsafe extern "C" fn msm_parse_upd_configuration(mut pdev: *mut platform_device, mut pdata: *mut msm_asoc_mach_data) {
    let mut ret: i32 = (0 as i32);
    let mut dt_values: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    if (((!(!(pdev).is_null()))) || ((!(!(pdata).is_null())))) {
        return;
    }
    ret = of_property_read_string(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,upd_backends_used\0".as_ptr()) as *const u8), (((&raw mut ((*(pdata)).upd_config).backend_used)) as *mut *const u8));
    if (ret) != 0 {
        { {
}
_printk(((b"\x017%s:could not find %s entry in dt\n\0".as_ptr()) as *const u8), ((b"msm_parse_upd_configuration\0".as_ptr()) as *const u8), ((b"qcom,upd_backends_used\0".as_ptr()) as *mut u8)) };
        return;
    }
    ret = of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,upd_lpass_reg_addr\0".as_ptr()) as *const u8), (((&raw mut (dt_values))) as *mut u32), (((2 as i32)) as u64));
    if (ret) != 0 {
        { {
}
_printk(((b"\x017%s: could not find %s entry in dt\n\0".as_ptr()) as *const u8), ((b"msm_parse_upd_configuration\0".as_ptr()) as *const u8), ((b"qcom,upd_lpass_reg_addr\0".as_ptr()) as *mut u8)) };
        return;
    } else {
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*(pdata)).upd_config).ear_pa_hw_reg_cfg)) as *mut lpass_swr_ear_pa_reg_cfg_t)).lpass_cdc_rx0_rx_path_ctl_phy_addr)) as *mut u32, (*((((&raw mut (dt_values))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*(pdata)).upd_config).ear_pa_hw_reg_cfg)) as *mut lpass_swr_ear_pa_reg_cfg_t)).lpass_wr_fifo_reg_phy_addr)) as *mut u32, (*((((&raw mut (dt_values))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    }
    ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,upd_ear_pa_reg_addr\0".as_ptr()) as *const u8), (((&raw mut ((*(pdata)).upd_config).ear_pa_pkd_reg_addr)) as *mut u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x017%s: could not find %s entry in dt\n\0".as_ptr()) as *const u8), ((b"msm_parse_upd_configuration\0".as_ptr()) as *const u8), ((b"qcom,upd_ear_pa_reg_addr\0".as_ptr()) as *mut u8)) };
    }
}

// source line 284
unsafe extern "C" fn msm_set_upd_config(mut rtd: *mut snd_soc_pcm_runtime) {
    let mut val1: i32 = (0 as i32);
    let mut val2: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut dev_num: u8 = (0 as u8);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut pdata: *mut msm_asoc_mach_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_asoc_mach_data);
    let mut wcd_name: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    if (!(!(rtd).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_set_upd_config\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: rtd is NULL\n\0".as_ptr()) as *const u8), ((b"msm_set_upd_config\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    pdata = ((snd_soc_card_get_drvdata((*(rtd)).card)) as *mut msm_asoc_mach_data);
    if (!(!(pdata).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_set_upd_config\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: pdata is NULL\n\0".as_ptr()) as *const u8), ((b"msm_set_upd_config\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    if (((((!((core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*(pdata)).upd_config).ear_pa_hw_reg_cfg)) as *mut lpass_swr_ear_pa_reg_cfg_t)).lpass_cdc_rx0_rx_path_ctl_phy_addr)) as *const u32)) != 0))) || ((!((core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*(pdata)).upd_config).ear_pa_hw_reg_cfg)) as *mut lpass_swr_ear_pa_reg_cfg_t)).lpass_wr_fifo_reg_phy_addr)) as *const u32)) != 0))))) || ((!((core::ptr::read_unaligned(((&raw mut ((*(pdata)).upd_config).ear_pa_pkd_reg_addr)) as *const u32)) != 0)))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_set_upd_config\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: upd static configuration is not set\n\0".as_ptr()) as *const u8), ((b"msm_set_upd_config\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    if (!((strcmp(core::ptr::read_unaligned(((&raw mut ((*(pdata)).upd_config).backend_used)) as *const *const u8), ((b"wsa\0".as_ptr()) as *const u8))) != 0)) {
        if (((*(pdata)).wsa_max_devs) > ((0 as u32))) {
            component = snd_soc_rtdcom_lookup(rtd, ((b"wsa-codec.1\0".as_ptr()) as *const u8));
            if (!(!(component).is_null())) {
                { {
}
_printk(((b"\x013%s: %s component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_set_upd_config\0".as_ptr()) as *const u8), ((b"wsa-codec.1\0".as_ptr()) as *mut u8)) };
                return;
            }
        } else {
            { {
}
_printk(((b"\x013%s wsa_max_devs are NULL\n\0".as_ptr()) as *const u8), ((b"msm_set_upd_config\0".as_ptr()) as *const u8)) };
            return;
        }
    } else {
        if (((*(pdata)).wcd_used) == ((2 as i32))) {
            sized_strscpy((((&raw mut (wcd_name))) as *mut u8), ((b"wcd9378_codec\0".as_ptr()) as *const u8), (14 as u64));
        } else {
            sized_strscpy((((&raw mut (wcd_name))) as *mut u8), ((b"wcd939x_codec\0".as_ptr()) as *const u8), (14 as u64));
        }
        component = snd_soc_rtdcom_lookup(rtd, (((((&raw mut (wcd_name))) as *mut u8)) as *const u8));
        if (!(!(component).is_null())) {
            { {
}
_printk(((b"\x013%s component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_set_upd_config\0".as_ptr()) as *const u8)) };
            return;
        }
    }
    if (!((strcmp(core::ptr::read_unaligned(((&raw mut ((*(pdata)).upd_config).backend_used)) as *const *const u8), ((b"wsa\0".as_ptr()) as *const u8))) != 0)) {
        if !(strstr((*((*(rtd)).card)).name, ((b"wsa883x\0".as_ptr()) as *const u8))).is_null() {
            (*(pdata)).get_dev_num = Some(wsa883x_codec_get_dev_num);
        } else {
            (*(pdata)).get_dev_num = Some(wsa884x_codec_get_dev_num);
        }
    } else {
        if (((*(pdata)).wcd_used) == ((2 as i32))) {
            (*(pdata)).get_dev_num = Some(wcd9378_codec_get_dev_num);
        } else {
            (*(pdata)).get_dev_num = Some(wcd939x_codec_get_dev_num);
        }
    }
    if (!(((*(pdata)).get_dev_num).is_some())) {
        { {
}
_printk(((b"\x013%s: get_dev_num is NULL\n\0".as_ptr()) as *const u8), ((b"msm_set_upd_config\0".as_ptr()) as *const u8)) };
        return;
    }
    dev_num = (((((*(pdata)).get_dev_num).unwrap_unchecked())(component)) as u8);
    if ((((((dev_num) as i32)) < ((0 as i32)))) || (((((dev_num) as i32)) > ((6 as i32))))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_set_upd_config\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: invalid slave dev num : %d\n\0".as_ptr()) as *const u8), ((b"msm_set_upd_config\0".as_ptr()) as *const u8), ((dev_num) as i32)) };
}
 };
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*(pdata)).upd_config).ear_pa_pkd_cfg)) as *mut lpass_swr_ear_pa_dep_cfg_t)).ear_pa_enable_pkd_reg_addr)) as *mut u32, ((core::ptr::read_unaligned(((&raw mut ((*(pdata)).upd_config).ear_pa_pkd_reg_addr)) as *const u32)) & ((((65535 as i32)) as u32))));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*(pdata)).upd_config).ear_pa_pkd_cfg)) as *mut lpass_swr_ear_pa_dep_cfg_t)).ear_pa_disable_pkd_reg_addr)) as *mut u32, ((core::ptr::read_unaligned(((&raw mut ((*(pdata)).upd_config).ear_pa_pkd_reg_addr)) as *const u32)) & ((((65535 as i32)) as u32))));
    val1 = { let __v: i32 = (0 as i32); val2 = __v; __v };
    { let __old = val1; let __nv = (__old | ((65536 as i32))); val1 = __nv; __nv };
    { let __old = val1; let __nv = (__old | (((((dev_num) as i32)) << (((20 as i32)) as u32)))); val1 = __nv; __nv };
    val2 = val1;
    if (!((strcmp(core::ptr::read_unaligned(((&raw mut ((*(pdata)).upd_config).backend_used)) as *const *const u8), ((b"wsa\0".as_ptr()) as *const u8))) != 0)) {
        { let __old = val1; let __nv = (__old | ((16777216 as i32))); val1 = __nv; __nv };
    } else {
        { let __old = val1; let __nv = (__old | (((-2147483648i128) as i32))); val1 = __nv; __nv };
    }
    { let __up = ((&raw mut (*(((&raw mut ((*(pdata)).upd_config).ear_pa_pkd_cfg)) as *mut lpass_swr_ear_pa_dep_cfg_t)).ear_pa_enable_pkd_reg_addr)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((val1) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    { let __up = ((&raw mut (*(((&raw mut ((*(pdata)).upd_config).ear_pa_pkd_cfg)) as *mut lpass_swr_ear_pa_dep_cfg_t)).ear_pa_disable_pkd_reg_addr)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (((val2) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    ret = audio_prm_set_cdc_earpa_duty_cycling_req((((&raw mut (*(pdata)).upd_config)) as *mut prm_earpa_hw_intf_config), (((1 as i32)) as u32));
    if ((ret) < ((0 as i32))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_set_upd_config\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: upd cdc duty cycling registration failed\n\0".as_ptr()) as *const u8), ((b"msm_set_upd_config\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    { {
}
_printk(((b"\x017%s: upd cdc duty cycling registration done successfully!\n\0".as_ptr()) as *const u8), ((b"msm_set_upd_config\0".as_ptr()) as *const u8)) };
}

// source line 402
unsafe extern "C" fn msm_dmic_event(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut pdata: *mut msm_asoc_mach_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_asoc_mach_data);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut ret: i32 = (0 as i32);
    let mut dmic_idx: u32 = 0 as u32;
    let mut dmic_gpio_cnt: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut dmic_gpio: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut wname: *mut u8 = strpbrk((*(w)).name, ((b"01234567\0".as_ptr()) as *const u8));
    if (!(!(wname).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_dmic_event\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: widget not found\n\0".as_ptr()) as *const u8), ((b"msm_dmic_event\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = kstrtouint(((wname) as *const u8), (((10 as i32)) as u32), (((&raw mut (dmic_idx))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_dmic_event\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid DMIC line on the codec\n\0".as_ptr()) as *const u8), ((b"msm_dmic_event\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    pdata = ((snd_soc_card_get_drvdata((*(component)).card)) as *mut msm_asoc_mach_data);
    match ((dmic_idx) as i128) {
        0 | 1 => '__kf_sw_1: {
            dmic_gpio_cnt = (((&raw mut (dmic_0_1_gpio_cnt))) as *mut i32);
            dmic_gpio = (*(pdata)).dmic01_gpio_p;
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            dmic_gpio_cnt = (((&raw mut (dmic_2_3_gpio_cnt))) as *mut i32);
            dmic_gpio = (*(pdata)).dmic23_gpio_p;
            break '__kf_sw_1;
        },
        4 | 5 => '__kf_sw_1: {
            dmic_gpio_cnt = (((&raw mut (dmic_4_5_gpio_cnt))) as *mut i32);
            dmic_gpio = (*(pdata)).dmic45_gpio_p;
            break '__kf_sw_1;
        },
        6 | 7 => '__kf_sw_1: {
            dmic_gpio_cnt = (((&raw mut (dmic_6_7_gpio_cnt))) as *mut i32);
            dmic_gpio = (*(pdata)).dmic67_gpio_p;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_dmic_event\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid DMIC Selection\n\0".as_ptr()) as *const u8), ((b"msm_dmic_event\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(component)).dev) as *const device), ((b"%s: event %d DMIC%d dmic_gpio_cnt %d\n\0".as_ptr()) as *const u8), ((b"msm_dmic_event\0".as_ptr()) as *const u8), event, dmic_idx, (*(dmic_gpio_cnt)));
 };
    match ((event) as i128) {
        1 => '__kf_sw_2: {
            { let __lp = (dmic_gpio_cnt) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((*(dmic_gpio_cnt))) == ((1 as i32))) {
                ret = msm_cdc_pinctrl_select_active_state(dmic_gpio);
                if ((ret) < ((0 as i32))) {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_dmic_event\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: gpio set cannot be activated %sd\0".as_ptr()) as *const u8), ((b"msm_dmic_event\0".as_ptr()) as *const u8), ((b"dmic_gpio\0".as_ptr()) as *mut u8)) };
}
 };
                    return ret;
                }
            }
            break '__kf_sw_2;
        },
        8 => '__kf_sw_2: {
            { let __lp = (dmic_gpio_cnt) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (((*(dmic_gpio_cnt))) == ((0 as i32))) {
                ret = msm_cdc_pinctrl_select_sleep_state(dmic_gpio);
                if ((ret) < ((0 as i32))) {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_dmic_event\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: gpio set cannot be de-activated %sd\0".as_ptr()) as *const u8), ((b"msm_dmic_event\0".as_ptr()) as *const u8), ((b"dmic_gpio\0".as_ptr()) as *mut u8)) };
}
 };
                    return ret;
                }
            }
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_dmic_event\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: invalid DAPM event %d\n\0".as_ptr()) as *const u8), ((b"msm_dmic_event\0".as_ptr()) as *const u8), event) };
}
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 525
unsafe extern "C" fn msm_snd_info_create_subdir(mut r#mod: *mut module, mut name: *const u8, mut parent: *mut snd_info_entry) -> *mut snd_info_entry {
    let mut entry: *mut snd_info_entry = snd_info_create_module_entry(r#mod, name, parent);
    if (!(!(entry).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_info_entry);
    }
    (*(entry)).mode = (((16749 as i32)) as u16);
    if ((snd_info_register(entry)) < ((0 as i32))) {
        snd_info_free_entry(entry);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_info_entry);
    }
    return entry;
}

// source line 542
unsafe extern "C" fn def_wcd_mbhc_cal() -> *mut core::ffi::c_void {
    let mut wcd_mbhc_cal: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut btn_cfg: *mut wcd_mbhc_btn_detect_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc_btn_detect_cfg);
    let mut btn_high: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    wcd_mbhc_cal = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((154 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((154 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
    if (!(!(wcd_mbhc_cal).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    core::ptr::write_unaligned(((&raw mut (*(((((((((((((((wcd_mbhc_cal) as *mut wcd_mbhc_general_cfg)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd_mbhc_general_cfg)) as *mut wcd_mbhc_plug_detect_cfg)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd_mbhc_plug_detect_cfg)) as *mut wcd_mbhc_plug_type_cfg))).v_hs_max)) as *mut i16, (((1700 as i32)) as i16));
    core::ptr::write_unaligned(((&raw mut (*(((((((((((((((((((((wcd_mbhc_cal) as *mut wcd_mbhc_general_cfg)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd_mbhc_general_cfg)) as *mut wcd_mbhc_plug_detect_cfg)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd_mbhc_plug_detect_cfg)) as *mut wcd_mbhc_plug_type_cfg)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd_mbhc_plug_type_cfg)) as *mut wcd_mbhc_btn_detect_cfg))).num_btn)) as *mut u8, (((8 as i32)) as u8));
    btn_cfg = ((((((((((((((((((((wcd_mbhc_cal) as *mut wcd_mbhc_general_cfg)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd_mbhc_general_cfg)) as *mut wcd_mbhc_plug_detect_cfg)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd_mbhc_plug_detect_cfg)) as *mut wcd_mbhc_plug_type_cfg)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd_mbhc_plug_type_cfg)) as *mut wcd_mbhc_btn_detect_cfg);
    btn_high = ((((((((((&raw mut (*(btn_cfg))._v_btn_low)) as *mut [i16; 0])) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((2u64)).wrapping_mul(((core::ptr::read_unaligned(((&raw mut (*(btn_cfg)).num_btn)) as *const u8)) as u64)))) as isize) as *mut core::ffi::c_void)) as *mut u16);
    (*(btn_high).wrapping_offset(((0 as i32)) as isize)) = (((75 as i32)) as u16);
    (*(btn_high).wrapping_offset(((1 as i32)) as isize)) = (((260 as i32)) as u16);
    (*(btn_high).wrapping_offset(((2 as i32)) as isize)) = (((500 as i32)) as u16);
    (*(btn_high).wrapping_offset(((3 as i32)) as isize)) = (((500 as i32)) as u16);
    (*(btn_high).wrapping_offset(((4 as i32)) as isize)) = (((500 as i32)) as u16);
    (*(btn_high).wrapping_offset(((5 as i32)) as isize)) = (((500 as i32)) as u16);
    (*(btn_high).wrapping_offset(((6 as i32)) as isize)) = (((500 as i32)) as u16);
    (*(btn_high).wrapping_offset(((7 as i32)) as isize)) = (((500 as i32)) as u16);
    return wcd_mbhc_cal;
}

// source line 1515
unsafe extern "C" fn msm_populate_dai_link_component_of_node(mut card: *mut snd_soc_card) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut cdev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut dai_link: *mut snd_soc_dai_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_link);
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut codecs_enabled: i32 = 0 as i32;
    let mut codecs_comp: *mut snd_soc_dai_link_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_link_component);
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
        ret = (0 as i32);
        cdev = (*(card)).dev;
        dai_link = (*(card)).dai_link;
        np = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        codecs_enabled = (0 as i32);
        codecs_comp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_link_component);
        if (!(!(cdev).is_null())) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_populate_dai_link_component_of_node\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((cdev) as *const device), ((b"%s: Sound card device memory NULL\n\0".as_ptr()) as *const u8), ((b"msm_populate_dai_link_component_of_node\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((19 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(card)).num_links))) { break '__kf_loop_1; }
                if ((((match (((*(dai_link).wrapping_offset((i) as isize))).init) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
                    ((*(dai_link).wrapping_offset((i) as isize))).init = Some(msm_common_dai_link_init);
                }
                if ((((*(dai_link).wrapping_offset((i) as isize))).num_codecs) > ((0 as u32))) {
                    {
                        j = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as u32)) < (((*(dai_link).wrapping_offset((i) as isize))).num_codecs))) { break '__kf_loop_2; }
                            if ((!(((*(((*(dai_link).wrapping_offset((i) as isize))).codecs).wrapping_offset((j) as isize))).of_node).is_null()) || ((!(!(((*(((*(dai_link).wrapping_offset((i) as isize))).codecs).wrapping_offset((j) as isize))).name).is_null())))) {
                                continue '__kf_loop_2;
                            }
                            index = of_property_match_string((((*(cdev)).of_node) as *const device_node), ((b"asoc-codec-names\0".as_ptr()) as *const u8), ((*(((*(dai_link).wrapping_offset((i) as isize))).codecs).wrapping_offset((j) as isize))).name);
                            if ((index) < ((0 as i32))) {
                                continue '__kf_loop_2;
                            }
                            np = of_parse_phandle((((*(cdev)).of_node) as *const device_node), ((b"asoc-codec\0".as_ptr()) as *const u8), index);
                            if (!(!(np).is_null())) {
                                {
                                    if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"msm_populate_dai_link_component_of_node\0".as_ptr()) as *const u8))) != 0 {
                                        { {
}
_dev_err(((cdev) as *const device), ((b"%s: retrieving phandle for codec %s failed\n\0".as_ptr()) as *const u8), ((b"msm_populate_dai_link_component_of_node\0".as_ptr()) as *const u8), ((*(((*(dai_link).wrapping_offset((i) as isize))).codecs).wrapping_offset((j) as isize))).name);
 };
                                    }
                                }
                                ret = ((19 as i32)).wrapping_neg();
                                break '__lbl_err;
                            }
                            ((*(((*(dai_link).wrapping_offset((i) as isize))).codecs).wrapping_offset((j) as isize))).of_node = np;
                            ((*(((*(dai_link).wrapping_offset((i) as isize))).codecs).wrapping_offset((j) as isize))).name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                        }
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(card)).num_links))) { break '__kf_loop_3; }
                codecs_enabled = (0 as i32);
                if ((((*(dai_link).wrapping_offset((i) as isize))).num_codecs) > ((((1 as i32)) as u32))) {
                    {
                        j = (0 as i32);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as u32)) < (((*(dai_link).wrapping_offset((i) as isize))).num_codecs))) { break '__kf_loop_4; }
                            if (!(!(((*(((*(dai_link).wrapping_offset((i) as isize))).codecs).wrapping_offset((j) as isize))).of_node).is_null())) {
                                continue '__kf_loop_4;
                            }
                            np = ((*(((*(dai_link).wrapping_offset((i) as isize))).codecs).wrapping_offset((j) as isize))).of_node;
                            if (!(of_device_is_available(((np) as *const device_node)))) {
                                {
                                    if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"msm_populate_dai_link_component_of_node\0".as_ptr()) as *const u8))) != 0 {
                                        { {
}
_dev_err(((cdev) as *const device), ((b"%s: codec is disabled: %s\n\0".as_ptr()) as *const u8), ((b"msm_populate_dai_link_component_of_node\0".as_ptr()) as *const u8), (*(np)).full_name);
 };
                                    }
                                }
                                ((*(((*(dai_link).wrapping_offset((i) as isize))).codecs).wrapping_offset((j) as isize))).of_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
                                continue '__kf_loop_4;
                            }
                            { let __old = codecs_enabled; let __nv = (__old).wrapping_add(1); codecs_enabled = __nv; __old };
                        }
                    }
                    if ((((codecs_enabled) > ((0 as i32)))) && (((((codecs_enabled) as u32)) < (((*(dai_link).wrapping_offset((i) as isize))).num_codecs)))) {
                        codecs_comp = ((devm_kzalloc(cdev, (((40u64)).wrapping_mul(((codecs_enabled) as u64))), (3264 as u32))) as *mut snd_soc_dai_link_component);
                        if (!(!(codecs_comp).is_null())) {
                            {
                                if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"msm_populate_dai_link_component_of_node\0".as_ptr()) as *const u8))) != 0 {
                                    { {
}
_dev_err(((cdev) as *const device), ((b"%s: %s dailink codec component alloc failed\n\0".as_ptr()) as *const u8), ((b"msm_populate_dai_link_component_of_node\0".as_ptr()) as *const u8), ((*(dai_link).wrapping_offset((i) as isize))).name);
 };
                                }
                            }
                            ret = ((12 as i32)).wrapping_neg();
                            break '__lbl_err;
                        }
                        index = (0 as i32);
                        {
                            j = (0 as i32);
                            let mut __kf_first_5: bool = true;
                            '__kf_loop_5: loop {
                                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((((j) as u32)) < (((*(dai_link).wrapping_offset((i) as isize))).num_codecs))) { break '__kf_loop_5; }
                                if !(((*(((*(dai_link).wrapping_offset((i) as isize))).codecs).wrapping_offset((j) as isize))).of_node).is_null() {
                                    ((*(codecs_comp).wrapping_offset((index) as isize))).of_node = ((*(((*(dai_link).wrapping_offset((i) as isize))).codecs).wrapping_offset((j) as isize))).of_node;
                                    ((*(codecs_comp).wrapping_offset((index) as isize))).dai_name = ((*(((*(dai_link).wrapping_offset((i) as isize))).codecs).wrapping_offset((j) as isize))).dai_name;
                                    ((*(codecs_comp).wrapping_offset((index) as isize))).name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                                    { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                                }
                            }
                        }
                        ((*(dai_link).wrapping_offset((i) as isize))).codecs = codecs_comp;
                        ((*(dai_link).wrapping_offset((i) as isize))).num_codecs = ((codecs_enabled) as u32);
                    }
                }
            }
        }
    } // label: err
    return ret;
    0 as i32
}

// source line 1615
unsafe extern "C" fn msm_audrx_stub_init(mut rtd: *mut snd_soc_pcm_runtime) -> i32 {
    return (0 as i32);
}

// source line 1620
unsafe extern "C" fn msm_snd_stub_hw_params(mut substream: *mut snd_pcm_substream, mut params: *mut snd_pcm_hw_params) -> i32 {
    return (0 as i32);
}

// source line 1667
unsafe extern "C" fn msm_snd_card_late_probe(mut card: *mut snd_soc_card) -> i32 {
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut rtd: *mut snd_soc_pcm_runtime = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_pcm_runtime);
    let mut pdata: *mut msm_asoc_mach_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_asoc_mach_data);
    let mut ret: i32 = 0 as i32;
    let mut mbhc_calibration: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut wcd_name: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    '__lbl_err_hs_detect: {
        component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
        ret = (0 as i32);
        pdata = ((snd_soc_card_get_drvdata(card)) as *mut msm_asoc_mach_data);
        if (!(!(pdata).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((*(pdata)).wcd_disabled) != 0 {
            return (0 as i32);
        }
        rtd = snd_soc_get_pcm_runtime(card, (((((*(card)).dai_link).wrapping_offset(((0 as i32)) as isize))) as *mut snd_soc_dai_link));
        if (!(!(rtd).is_null())) {
            { {
}
_dev_err((((*(card)).dev) as *const device), ((b"%s: snd_soc_get_pcm_runtime for %s failed!\n\0".as_ptr()) as *const u8), ((b"msm_snd_card_late_probe\0".as_ptr()) as *const u8), ((*((*(card)).dai_link).wrapping_offset(((0 as i32)) as isize))).name);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(pdata)).wcd_used) == ((2 as i32))) {
            sized_strscpy((((&raw mut (wcd_name))) as *mut u8), ((b"wcd9378_codec\0".as_ptr()) as *const u8), (14 as u64));
        } else {
            sized_strscpy((((&raw mut (wcd_name))) as *mut u8), ((b"wcd939x_codec\0".as_ptr()) as *const u8), (14 as u64));
        }
        component = snd_soc_rtdcom_lookup(rtd, (((((&raw mut (wcd_name))) as *mut u8)) as *const u8));
        if (!(!(component).is_null())) {
            { {
}
_printk(((b"\x013%s component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_snd_card_late_probe\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        mbhc_calibration = def_wcd_mbhc_cal();
        if (!(!(mbhc_calibration).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (wcd_mbhc_cfg).calibration = mbhc_calibration;
        if !(of_find_property((((*((*(card)).dev)).of_node) as *const device_node), ((b"qcom,usbss-hsj-connect-enabled\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            (wcd_mbhc_cfg).usbss_hsj_connect_enable = ((1 as i32)) != 0;
        }
        match (((*(pdata)).wcd_used) as i128) {
            2 => '__kf_sw_1: {
                ret = wcd9378_mbhc_hs_detect(component, (((&raw mut (wcd_mbhc_cfg))) as *mut wcd_mbhc_config));
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                ret = wcd939x_mbhc_hs_detect(component, (((&raw mut (wcd_mbhc_cfg))) as *mut wcd_mbhc_config));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                return ((22 as i32)).wrapping_neg();
            },
        }
        if (ret) != 0 {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: mbhc hs detect failed, err:%d\n\0".as_ptr()) as *const u8), ((b"msm_snd_card_late_probe\0".as_ptr()) as *const u8), ret);
 };
            break '__lbl_err_hs_detect;
        }
        return (0 as i32);
    } // label: err_hs_detect
    kfree(((mbhc_calibration) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1734
unsafe extern "C" fn populate_snd_card_dailinks(mut dev: *mut device, mut wsa_max_devs: i32) -> *mut snd_soc_card {
    let mut card: *mut snd_soc_card = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_card);
    let mut dailink: *mut snd_soc_dai_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dai_link);
    let mut total_links: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut val: u32 = (0 as u32);
    let mut r#match: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut platform_id: u32 = 0 as u32;
    let mut build_minor: u32 = 0 as u32;
    let mut hw_id: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    r#match = of_match_node((((&raw const (sun_asoc_machine_of_match))) as *const of_device_id), (((*(dev)).of_node) as *const device_node));
    if (!(!(r#match).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"populate_snd_card_dailinks\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: No DT match found for sound card\n\0".as_ptr()) as *const u8), ((b"populate_snd_card_dailinks\0".as_ptr()) as *const u8));
 };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_card);
    }
    if (!((strcmp((((*(r#match)).data) as *const u8), ((b"codec\0".as_ptr()) as *const u8))) != 0)) {
        card = (((&raw mut (snd_soc_card_sun_msm))) as *mut snd_soc_card);
        memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (msm_rx_cdc_dma_be_dai_links))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (1080u64));
        { let __old = total_links; let __nv = __old.wrapping_add((((5 as u64)) as i32)); total_links = __nv; __nv };
        match ((wsa_max_devs) as i128) {
            1 | 2 => '__kf_sw_1: {
                memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (msm_wsa_cdc_dma_be_dai_links))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (1296u64));
                { let __old = total_links; let __nv = __old.wrapping_add((((6 as u64)) as i32)); total_links = __nv; __nv };
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,dedicated-wsa2\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
                    memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (msm_wsa_cdc_dma_be_dai_links))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (1296u64));
                    { let __old = total_links; let __nv = __old.wrapping_add((((6 as u64)) as i32)); total_links = __nv; __nv };
                    memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (msm_wsa2_cdc_dma_be_dai_links))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (1080u64));
                    { let __old = total_links; let __nv = __old.wrapping_add((((5 as u64)) as i32)); total_links = __nv; __nv };
                } else {
                    memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (msm_wsa2_cdc_dma_be_dai_links))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (1080u64));
                    { let __old = total_links; let __nv = __old.wrapping_add((((5 as u64)) as i32)); total_links = __nv; __nv };
                    memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (msm_wsa_wsa2_cdc_dma_be_dai_links))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (1080u64));
                    { let __old = total_links; let __nv = __old.wrapping_add((((5 as u64)) as i32)); total_links = __nv; __nv };
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), ((dev) as *const device), ((b"%s: Unexpected number of WSAs, wsa_max_devs: %d\n\0".as_ptr()) as *const u8), ((b"populate_snd_card_dailinks\0".as_ptr()) as *const u8), wsa_max_devs);
 };
                break '__kf_sw_1;
            },
        }
        memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (msm_common_be_dai_links))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (1944u64));
        { let __old = total_links; let __nv = __old.wrapping_add((((9 as u64)) as i32)); total_links = __nv; __nv };
        rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,mi2s-audio-intf\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (((!((rc) != 0))) && ((val) != 0)) {
            memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (msm_mi2s_dai_links))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (3024u64));
            { let __old = total_links; let __nv = __old.wrapping_add((((14 as u64)) as i32)); total_links = __nv; __nv };
        }
        rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,tdm-audio-intf\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (((!((rc) != 0))) && ((val) != 0)) {
            memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (msm_tdm_dai_links))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (3672u64));
            { let __old = total_links; let __nv = __old.wrapping_add((((17 as u64)) as i32)); total_links = __nv; __nv };
        }
        rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,ext-disp-audio-rx\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (((!((rc) != 0))) && ((val) != 0)) {
            if (!(socinfo_get_part_info((((4 as i32)) as u32)))) {
                { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), ((dev) as *const device), ((b"%s(): ext disp audio support present\n\0".as_ptr()) as *const u8), ((b"populate_snd_card_dailinks\0".as_ptr()) as *const u8));
 };
                memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (ext_disp_be_dai_link))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (432u64));
                { let __old = total_links; let __nv = __old.wrapping_add((((2 as u64)) as i32)); total_links = __nv; __nv };
            }
        }
        rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,ext-hdmi-audio-rx\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (((!((rc) != 0))) && ((val) != 0)) {
            if (!(socinfo_get_part_info((((4 as i32)) as u32)))) {
                { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), ((dev) as *const device), ((b"%s(): ext hdmi audio support present\n\0".as_ptr()) as *const u8), ((b"populate_snd_card_dailinks\0".as_ptr()) as *const u8));
 };
                memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (ext_hdmi_be_dai_link))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (216u64));
                { let __old = total_links; let __nv = __old.wrapping_add((((1 as u64)) as i32)); total_links = __nv; __nv };
            }
        }
        rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,wcn-bt\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (((!((rc) != 0))) && ((val) != 0)) {
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), ((dev) as *const device), ((b"%s(): WCN BT support present\n\0".as_ptr()) as *const u8), ((b"populate_snd_card_dailinks\0".as_ptr()) as *const u8));
 };
            memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (msm_wcn_be_dai_links))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (432u64));
            { let __old = total_links; let __nv = __old.wrapping_add((((2 as u64)) as i32)); total_links = __nv; __nv };
        }
        rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,wcn-bt-ext\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (((!((rc) != 0))) && ((val) != 0)) {
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), ((dev) as *const device), ((b"%s(): WCN BT EXT support present\n\0".as_ptr()) as *const u8), ((b"populate_snd_card_dailinks\0".as_ptr()) as *const u8));
 };
            memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (msm_wcn_be_dai_links_ext))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (432u64));
            { let __old = total_links; let __nv = __old.wrapping_add((((2 as u64)) as i32)); total_links = __nv; __nv };
        }
        rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,qmp-mic\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        if (((!((rc) != 0))) && ((val) != 0)) {
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), ((dev) as *const device), ((b"%s(): QMP MIC support present\n\0".as_ptr()) as *const u8), ((b"populate_snd_card_dailinks\0".as_ptr()) as *const u8));
 };
            memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (msm_cdc_qmp_dma_be_dai_links))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (864u64));
            { let __old = total_links; let __nv = __old.wrapping_add((((4 as u64)) as i32)); total_links = __nv; __nv };
        } else {
            memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (msm_cdc_tx_va_dma_be_dai_links))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (432u64));
            { let __old = total_links; let __nv = __old.wrapping_add((((2 as u64)) as i32)); total_links = __nv; __nv };
            memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (msm_tx_cdc_dma_be_dai_links))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (216u64));
            { let __old = total_links; let __nv = __old.wrapping_add((((1 as u64)) as i32)); total_links = __nv; __nv };
            memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (msm_va_cdc_dma_be_dai_links))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (432u64));
            { let __old = total_links; let __nv = __old.wrapping_add((((2 as u64)) as i32)); total_links = __nv; __nv };
        }
        if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"swr-haptics-unsupported\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), ((dev) as *const device), ((b"%s(): swr haptics support not present\n\0".as_ptr()) as *const u8), ((b"populate_snd_card_dailinks\0".as_ptr()) as *const u8));
 };
        } else {
            memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (msm_swr_haptics_be_dai_links))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (432u64));
            { let __old = total_links; let __nv = __old.wrapping_add((((2 as u64)) as i32)); total_links = __nv; __nv };
            if ((wsa_max_devs) != ((4 as i32))) {
                if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,dedicated-wsa2\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
                    memcpy(((((((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link)).wrapping_offset((total_links) as isize)) as *mut core::ffi::c_void), (((((&raw mut (msm_wsa2_cdc_dma_be_dai_links))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (1080u64));
                    { let __old = total_links; let __nv = __old.wrapping_add((((5 as u64)) as i32)); total_links = __nv; __nv };
                } else {
                    {
                        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"populate_snd_card_dailinks\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err(((dev) as *const device), ((b"%s:Unable to active haptics path\n\0".as_ptr()) as *const u8), ((b"populate_snd_card_dailinks\0".as_ptr()) as *const u8));
 };
                        }
                    }
                }
            }
        }
        dailink = (((&raw mut (msm_sun_dai_links))) as *mut snd_soc_dai_link);
    } else {
        if (!((strcmp((((*(r#match)).data) as *const u8), ((b"stub_codec\0".as_ptr()) as *const u8))) != 0)) {
            card = (((&raw mut (snd_soc_card_stub_msm))) as *mut snd_soc_card);
            memcpy((((((&raw mut (msm_stub_dai_links))) as *mut snd_soc_dai_link)) as *mut core::ffi::c_void), (((((&raw mut (msm_stub_be_dai_links))) as *mut snd_soc_dai_link)) as *const core::ffi::c_void), (432u64));
            dailink = (((&raw mut (msm_stub_dai_links))) as *mut snd_soc_dai_link);
            total_links = (((2 as u64)) as i32);
        }
    }
    platform_id = get_hw_version_platform();
    build_minor = get_hw_version_minor();
    hw_id = get_hw_id_value();
    if ((((((platform_id) == ((((1 as i32)) as u32)))) && (((build_minor) == ((0 as u32)))))) && (((hw_id) == ((0 as u32))))) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (total_links))) { break '__kf_loop_2; }
                if ((((*(dailink).wrapping_offset((i) as isize))).num_codecs) > ((0 as u32))) {
                    {
                        j = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as u32)) < (((*(dailink).wrapping_offset((i) as isize))).num_codecs))) { break '__kf_loop_3; }
                            if (!(!(((*(((*(dailink).wrapping_offset((i) as isize))).codecs).wrapping_offset((j) as isize))).name).is_null())) {
                                continue '__kf_loop_3;
                            }
                            if (!((strcmp(((*(((*(dailink).wrapping_offset((i) as isize))).codecs).wrapping_offset((j) as isize))).name, ((b"cs35l43.0-0040\0".as_ptr()) as *const u8))) != 0)) {
                                { let __lp = ((&raw mut ((*(dailink).wrapping_offset((i) as isize))).num_codecs)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); *__lp = __nv; __nv };
                                { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), ((dev) as *const device), ((b"%s(): codec dai : %s, num_codecs: %d \n\0".as_ptr()) as *const u8), ((b"populate_snd_card_dailinks\0".as_ptr()) as *const u8), ((*(((*(dailink).wrapping_offset((i) as isize))).codecs).wrapping_offset((j) as isize))).name, ((*(dailink).wrapping_offset((i) as isize))).num_codecs);
 };
                                break '__kf_loop_3;
                            }
                        }
                    }
                }
            }
        }
    }
    if !(card).is_null() {
        (*(card)).dai_link = dailink;
        (*(card)).num_links = total_links;
        if (!((strcmp((((*(r#match)).data) as *const u8), ((b"codec\0".as_ptr()) as *const u8))) != 0)) {
            (*(card)).late_probe = Some(msm_snd_card_late_probe);
        }
    }
    return card;
}

// source line 1959
unsafe extern "C" fn msm_int_wsa883x_init(mut rtd: *mut snd_soc_pcm_runtime) -> i32 {
    let mut spkleft_ports: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init };
    let mut spkright_ports: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init };
    let mut spkleft_port_types: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u8);
__init[1] = (((2 as i32)) as u8);
__init[2] = (((3 as i32)) as u8);
__init[3] = (((10 as i32)) as u8);
__init };
    let mut spkright_port_types: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (((4 as i32)) as u8);
__init[1] = (((5 as i32)) as u8);
__init[2] = (((6 as i32)) as u8);
__init[3] = (((11 as i32)) as u8);
__init };
    let mut ch_rate: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((2400000 as i32)) as u32);
__init[1] = (((600000 as i32)) as u32);
__init[2] = (((300000 as i32)) as u32);
__init[3] = (((1200000 as i32)) as u32);
__init };
    let mut ch_mask: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u32);
__init[1] = (((15 as i32)) as u32);
__init[2] = (((3 as i32)) as u32);
__init[3] = (((3 as i32)) as u32);
__init };
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut pdata: *mut msm_asoc_mach_data = ((snd_soc_card_get_drvdata((*(rtd)).card)) as *mut msm_asoc_mach_data);
    if (((*(pdata)).wsa_max_devs) > ((0 as u32))) {
        component = snd_soc_rtdcom_lookup(rtd, ((b"wsa-codec.1\0".as_ptr()) as *const u8));
        if (!(!(component).is_null())) {
            { {
}
_printk(((b"\x013%s: wsa-codec.1 component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_int_wsa883x_init\0".as_ptr()) as *const u8)) };
            component = snd_soc_rtdcom_lookup(rtd, ((b"wsa-codec.2\0".as_ptr()) as *const u8));
            if (!(!(component).is_null())) {
                { {
}
_printk(((b"\x013%s: wsa-codec.2 component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_int_wsa883x_init\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            wsa883x_set_channel_map(component, (((((((&raw mut (spkright_ports))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((4 as i32)) as u8), (((((((&raw mut (ch_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (spkright_port_types))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            wsa883x_codec_info_create_codec_entry((*(pdata)).codec_root, component);
        } else {
            wsa883x_set_channel_map(component, (((((((&raw mut (spkleft_ports))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((4 as i32)) as u8), (((((((&raw mut (ch_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (spkleft_port_types))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            wsa883x_codec_info_create_codec_entry((*(pdata)).codec_root, component);
        }
    }
    if (((*(pdata)).wsa_max_devs) > ((((1 as i32)) as u32))) {
        component = snd_soc_rtdcom_lookup(rtd, ((b"wsa-codec.2\0".as_ptr()) as *const u8));
        if (!(!(component).is_null())) {
            { {
}
_printk(((b"\x013%s: wsa-codec.2 component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_int_wsa883x_init\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        wsa883x_set_channel_map(component, (((((((&raw mut (spkright_ports))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((4 as i32)) as u8), (((((((&raw mut (ch_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (spkright_port_types))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
        wsa883x_codec_info_create_codec_entry((*(pdata)).codec_root, component);
    }
    if (!((*(pdata)).dedicated_wsa2)) {
        if (((*(pdata)).wsa_max_devs) > ((((2 as i32)) as u32))) {
            component = snd_soc_rtdcom_lookup(rtd, ((b"wsa-codec.3\0".as_ptr()) as *const u8));
            if (!(!(component).is_null())) {
                { {
}
_printk(((b"\x013%s: wsa-codec.3 component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_int_wsa883x_init\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            wsa883x_set_channel_map(component, (((((((&raw mut (spkleft_ports))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((4 as i32)) as u8), (((((((&raw mut (ch_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (spkleft_port_types))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            wsa883x_codec_info_create_codec_entry((*(pdata)).codec_root, component);
        }
        if (((*(pdata)).wsa_max_devs) > ((((3 as i32)) as u32))) {
            component = snd_soc_rtdcom_lookup(rtd, ((b"wsa-codec.4\0".as_ptr()) as *const u8));
            if (!(!(component).is_null())) {
                { {
}
_printk(((b"\x013%s: wsa-codec.4 component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_int_wsa883x_init\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            wsa883x_set_channel_map(component, (((((((&raw mut (spkright_ports))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((4 as i32)) as u8), (((((((&raw mut (ch_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (spkright_port_types))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            wsa883x_codec_info_create_codec_entry((*(pdata)).codec_root, component);
        }
    }
    msm_common_dai_link_init(rtd);
    return (0 as i32);
}

// source line 2052
unsafe extern "C" fn msm_int_wsa884x_init(mut rtd: *mut snd_soc_pcm_runtime) -> i32 {
    let mut spkleft_ports: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((4 as i32)) as u8);
__init[5] = (((5 as i32)) as u8);
__init };
    let mut spkright_ports: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((4 as i32)) as u8);
__init[5] = (((5 as i32)) as u8);
__init };
    let mut spkleft_port_types: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u8);
__init[1] = (((2 as i32)) as u8);
__init[2] = (((3 as i32)) as u8);
__init[3] = (((7 as i32)) as u8);
__init[4] = (((10 as i32)) as u8);
__init[5] = (((13 as i32)) as u8);
__init };
    let mut spkright_port_types: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((4 as i32)) as u8);
__init[1] = (((5 as i32)) as u8);
__init[2] = (((6 as i32)) as u8);
__init[3] = (((7 as i32)) as u8);
__init[4] = (((11 as i32)) as u8);
__init[5] = (((13 as i32)) as u8);
__init };
    let mut ch_rate: [u32; 6] = { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((2400000 as i32)) as u32);
__init[1] = (((600000 as i32)) as u32);
__init[2] = (((300000 as i32)) as u32);
__init[3] = (((48000 as i32)) as u32);
__init[4] = (((1200000 as i32)) as u32);
__init[5] = (((24000 as i32)) as u32);
__init };
    let mut ch_mask: [u32; 6] = { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u32);
__init[1] = (((15 as i32)) as u32);
__init[2] = (((3 as i32)) as u32);
__init[3] = (((1 as i32)) as u32);
__init[4] = (((3 as i32)) as u32);
__init[5] = (((3 as i32)) as u32);
__init };
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut pdata: *mut msm_asoc_mach_data = ((snd_soc_card_get_drvdata((*(rtd)).card)) as *mut msm_asoc_mach_data);
    if (((*(pdata)).wsa_max_devs) > ((0 as u32))) {
        component = snd_soc_rtdcom_lookup(rtd, ((b"wsa-codec.1\0".as_ptr()) as *const u8));
        if (!(!(component).is_null())) {
            { {
}
_printk(((b"\x013%s: wsa-codec.1 component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_int_wsa884x_init\0".as_ptr()) as *const u8)) };
            component = snd_soc_rtdcom_lookup(rtd, ((b"wsa-codec.2\0".as_ptr()) as *const u8));
            if (!(!(component).is_null())) {
                { {
}
_printk(((b"\x013%s: wsa-codec.2 component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_int_wsa884x_init\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            wsa884x_set_channel_map(component, (((((((&raw mut (spkright_ports))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((6 as i32)) as u8), (((((((&raw mut (ch_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (spkright_port_types))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            wsa884x_codec_info_create_codec_entry((*(pdata)).codec_root, component);
        } else {
            wsa884x_set_channel_map(component, (((((((&raw mut (spkleft_ports))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((6 as i32)) as u8), (((((((&raw mut (ch_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (spkleft_port_types))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            wsa884x_codec_info_create_codec_entry((*(pdata)).codec_root, component);
        }
    }
    if (((*(pdata)).wsa_max_devs) > ((((1 as i32)) as u32))) {
        component = snd_soc_rtdcom_lookup(rtd, ((b"wsa-codec.2\0".as_ptr()) as *const u8));
        if (!(!(component).is_null())) {
            { {
}
_printk(((b"\x013%s: wsa-codec.2 component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_int_wsa884x_init\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        wsa884x_set_channel_map(component, (((((((&raw mut (spkright_ports))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((6 as i32)) as u8), (((((((&raw mut (ch_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (spkright_port_types))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
        wsa884x_codec_info_create_codec_entry((*(pdata)).codec_root, component);
    }
    if (!((*(pdata)).dedicated_wsa2)) {
        if (((*(pdata)).wsa_max_devs) > ((((2 as i32)) as u32))) {
            component = snd_soc_rtdcom_lookup(rtd, ((b"wsa-codec.3\0".as_ptr()) as *const u8));
            if (!(!(component).is_null())) {
                { {
}
_printk(((b"\x013%s: wsa-codec.3 component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_int_wsa884x_init\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            wsa884x_set_channel_map(component, (((((((&raw mut (spkleft_ports))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((6 as i32)) as u8), (((((((&raw mut (ch_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (spkleft_port_types))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            wsa884x_codec_info_create_codec_entry((*(pdata)).codec_root, component);
        }
        if (((*(pdata)).wsa_max_devs) > ((((3 as i32)) as u32))) {
            component = snd_soc_rtdcom_lookup(rtd, ((b"wsa-codec.4\0".as_ptr()) as *const u8));
            if (!(!(component).is_null())) {
                { {
}
_printk(((b"\x013%s: wsa-codec.4 component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_int_wsa884x_init\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            wsa884x_set_channel_map(component, (((((((&raw mut (spkright_ports))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((6 as i32)) as u8), (((((((&raw mut (ch_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (spkright_port_types))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            wsa884x_codec_info_create_codec_entry((*(pdata)).codec_root, component);
        }
    }
    msm_common_dai_link_init(rtd);
    return (0 as i32);
}

// source line 2148
unsafe extern "C" fn msm_int_wsa_init(mut rtd: *mut snd_soc_pcm_runtime) -> i32 {
    if !(strstr((*((*(rtd)).card)).name, ((b"wsa883x\0".as_ptr()) as *const u8))).is_null() {
        return msm_int_wsa883x_init(rtd);
    }
    return msm_int_wsa884x_init(rtd);
}

// source line 2156
unsafe extern "C" fn msm_int_wsa883x_2_init(mut rtd: *mut snd_soc_pcm_runtime) -> i32 {
    let mut spkleft_ports: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init };
    let mut spkright_ports: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init };
    let mut spkleft_port_types: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u8);
__init[1] = (((2 as i32)) as u8);
__init[2] = (((3 as i32)) as u8);
__init[3] = (((10 as i32)) as u8);
__init };
    let mut spkright_port_types: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (((4 as i32)) as u8);
__init[1] = (((5 as i32)) as u8);
__init[2] = (((6 as i32)) as u8);
__init[3] = (((11 as i32)) as u8);
__init };
    let mut ch_rate: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((2400000 as i32)) as u32);
__init[1] = (((600000 as i32)) as u32);
__init[2] = (((300000 as i32)) as u32);
__init[3] = (((1200000 as i32)) as u32);
__init };
    let mut ch_mask: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u32);
__init[1] = (((15 as i32)) as u32);
__init[2] = (((3 as i32)) as u32);
__init[3] = (((3 as i32)) as u32);
__init };
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut pdata: *mut msm_asoc_mach_data = ((snd_soc_card_get_drvdata((*(rtd)).card)) as *mut msm_asoc_mach_data);
    if (*(pdata)).dedicated_wsa2 {
        if (((*(pdata)).wsa_max_devs) > ((((2 as i32)) as u32))) {
            component = snd_soc_rtdcom_lookup(rtd, ((b"wsa-codec.3\0".as_ptr()) as *const u8));
            if (!(!(component).is_null())) {
                { {
}
_printk(((b"\x013%s: wsa-codec.3 component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_int_wsa883x_2_init\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            wsa883x_set_channel_map(component, (((((((&raw mut (spkleft_ports))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((4 as i32)) as u8), (((((((&raw mut (ch_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (spkleft_port_types))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            wsa883x_codec_info_create_codec_entry((*(pdata)).codec_root, component);
        }
        if (((*(pdata)).wsa_max_devs) > ((((3 as i32)) as u32))) {
            component = snd_soc_rtdcom_lookup(rtd, ((b"wsa-codec.4\0".as_ptr()) as *const u8));
            if (!(!(component).is_null())) {
                { {
}
_printk(((b"\x013%s: wsa-codec.4 component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_int_wsa883x_2_init\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            wsa883x_set_channel_map(component, (((((((&raw mut (spkright_ports))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((4 as i32)) as u8), (((((((&raw mut (ch_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (spkright_port_types))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            wsa883x_codec_info_create_codec_entry((*(pdata)).codec_root, component);
        }
        msm_common_dai_link_init(rtd);
    }
    return (0 as i32);
}

// source line 2208
unsafe extern "C" fn msm_int_wsa884x_2_init(mut rtd: *mut snd_soc_pcm_runtime) -> i32 {
    let mut spkleft_ports: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((4 as i32)) as u8);
__init[5] = (((5 as i32)) as u8);
__init };
    let mut spkright_ports: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((3 as i32)) as u8);
__init[4] = (((4 as i32)) as u8);
__init[5] = (((5 as i32)) as u8);
__init };
    let mut spkleft_port_types: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u8);
__init[1] = (((2 as i32)) as u8);
__init[2] = (((3 as i32)) as u8);
__init[3] = (((7 as i32)) as u8);
__init[4] = (((10 as i32)) as u8);
__init[5] = (((13 as i32)) as u8);
__init };
    let mut spkright_port_types: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((4 as i32)) as u8);
__init[1] = (((5 as i32)) as u8);
__init[2] = (((6 as i32)) as u8);
__init[3] = (((7 as i32)) as u8);
__init[4] = (((11 as i32)) as u8);
__init[5] = (((13 as i32)) as u8);
__init };
    let mut ch_rate: [u32; 6] = { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((2400000 as i32)) as u32);
__init[1] = (((600000 as i32)) as u32);
__init[2] = (((300000 as i32)) as u32);
__init[3] = (((48000 as i32)) as u32);
__init[4] = (((1200000 as i32)) as u32);
__init[5] = (((24000 as i32)) as u32);
__init };
    let mut ch_mask: [u32; 6] = { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u32);
__init[1] = (((15 as i32)) as u32);
__init[2] = (((3 as i32)) as u32);
__init[3] = (((1 as i32)) as u32);
__init[4] = (((3 as i32)) as u32);
__init[5] = (((3 as i32)) as u32);
__init };
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut pdata: *mut msm_asoc_mach_data = ((snd_soc_card_get_drvdata((*(rtd)).card)) as *mut msm_asoc_mach_data);
    if (*(pdata)).dedicated_wsa2 {
        if (((*(pdata)).wsa_max_devs) > ((((2 as i32)) as u32))) {
            component = snd_soc_rtdcom_lookup(rtd, ((b"wsa-codec.3\0".as_ptr()) as *const u8));
            if (!(!(component).is_null())) {
                { {
}
_printk(((b"\x013%s: wsa-codec.3 component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_int_wsa884x_2_init\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            wsa884x_set_channel_map(component, (((((((&raw mut (spkleft_ports))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((6 as i32)) as u8), (((((((&raw mut (ch_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (spkleft_port_types))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            wsa884x_codec_info_create_codec_entry((*(pdata)).codec_root, component);
        }
        if (((*(pdata)).wsa_max_devs) > ((((3 as i32)) as u32))) {
            component = snd_soc_rtdcom_lookup(rtd, ((b"wsa-codec.4\0".as_ptr()) as *const u8));
            if (!(!(component).is_null())) {
                { {
}
_printk(((b"\x013%s: wsa-codec.4 component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_int_wsa884x_2_init\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            wsa884x_set_channel_map(component, (((((((&raw mut (spkright_ports))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((6 as i32)) as u8), (((((((&raw mut (ch_mask))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (spkright_port_types))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            wsa884x_codec_info_create_codec_entry((*(pdata)).codec_root, component);
        }
        msm_common_dai_link_init(rtd);
    }
    return (0 as i32);
}

// source line 2263
unsafe extern "C" fn msm_int_wsa2_init(mut rtd: *mut snd_soc_pcm_runtime) -> i32 {
    if !(strstr((*((*(rtd)).card)).name, ((b"wsa883x\0".as_ptr()) as *const u8))).is_null() {
        return msm_int_wsa883x_2_init(rtd);
    }
    return msm_int_wsa884x_2_init(rtd);
}

// source line 2271
unsafe extern "C" fn msm_rx_tx_codec_init(mut rtd: *mut snd_soc_pcm_runtime) -> i32 {
    let mut codec_variant: i32 = 0 as i32;
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut lpass_cdc_component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut dapm: *mut snd_soc_dapm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dapm_context);
    let mut entry: *mut snd_info_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_info_entry);
    let mut card: *mut snd_card = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_card);
    let mut pdata: *mut msm_asoc_mach_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_asoc_mach_data);
    let mut ret: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_done: {
        codec_variant = ((1 as i32)).wrapping_neg();
        component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
        lpass_cdc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
        dapm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dapm_context);
        entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_info_entry);
        card = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_card);
        pdata = ((snd_soc_card_get_drvdata((*(rtd)).card)) as *mut msm_asoc_mach_data);
        ret = (0 as i32);
        lpass_cdc_component = snd_soc_rtdcom_lookup(rtd, ((b"lpass-cdc\0".as_ptr()) as *const u8));
        if (!(!(lpass_cdc_component).is_null())) {
            { {
}
_printk(((b"\x013%s: could not find component for lpass-cdc\n\0".as_ptr()) as *const u8), ((b"msm_rx_tx_codec_init\0".as_ptr()) as *const u8)) };
            return ret;
        }
        ret = snd_soc_component_add_controls(lpass_cdc_component, (((((&raw const (msm_common_snd_controls))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new), (((1 as u64)) as u32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s: add common snd controls failed: %d\n\0".as_ptr()) as *const u8), ((b"msm_rx_tx_codec_init\0".as_ptr()) as *const u8), ret) };
            return ret;
        }
        dapm = snd_soc_component_to_dapm(lpass_cdc_component);
        snd_soc_dapm_new_controls(dapm, (((&raw const (msm_int_dapm_widgets))) as *const snd_soc_dapm_widget), (((13 as u64)) as u32));
        snd_soc_dapm_ignore_suspend(dapm, ((b"Digital Mic0\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"Digital Mic1\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"Digital Mic2\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"Digital Mic3\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"Digital Mic4\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"Digital Mic5\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"Digital Mic6\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"Digital Mic7\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"Analog Mic1\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"Analog Mic2\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"Analog Mic3\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"Analog Mic4\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"Analog Mic5\0".as_ptr()) as *const u8));
        lpass_cdc_set_port_map(lpass_cdc_component, (((7 as u64)) as u32), (((((&raw mut (sm_port_map))) as *mut swr_mstr_port_map)) as *mut core::ffi::c_void));
        card = (*((*(rtd)).card)).snd_card;
        if (!(!((*(pdata)).codec_root).is_null())) {
            entry = msm_snd_info_create_subdir((*(card)).module, ((b"codecs\0".as_ptr()) as *const u8), (*(card)).proc_root);
            if (!(!(entry).is_null())) {
                { {
}
_printk(((b"\x017%s: Cannot create codecs module entry\n\0".as_ptr()) as *const u8), ((b"msm_rx_tx_codec_init\0".as_ptr()) as *const u8)) };
                return ret;
            }
            (*(pdata)).codec_root = entry;
        }
        lpass_cdc_info_create_codec_entry((*(pdata)).codec_root, lpass_cdc_component);
        lpass_cdc_register_wake_irq(lpass_cdc_component, (0 as u32));
        if ((*(pdata)).wcd_disabled) != 0 {
            break '__lbl_done;
        }
        component = snd_soc_rtdcom_lookup(rtd, ((b"wcd939x_codec\0".as_ptr()) as *const u8));
        if (!(!(component).is_null())) {
            { {
}
_printk(((b"\x013%s could not find component for %s\n\0".as_ptr()) as *const u8), ((b"msm_rx_tx_codec_init\0".as_ptr()) as *const u8), ((b"wcd939x_codec\0".as_ptr()) as *mut u8)) };
            component = snd_soc_rtdcom_lookup(rtd, ((b"wcd9378_codec\0".as_ptr()) as *const u8));
            if (!(!(component).is_null())) {
                { {
}
_printk(((b"\x013%s component is NULL\n\0".as_ptr()) as *const u8), ((b"msm_rx_tx_codec_init\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            (*(pdata)).wcd_used = (2 as i32);
        } else {
            (*(pdata)).wcd_used = (1 as i32);
        }
        dapm = snd_soc_component_to_dapm(component);
        card = (*((*(component)).card)).snd_card;
        snd_soc_dapm_ignore_suspend(dapm, ((b"EAR\0".as_ptr()) as *const u8));
        if (((*(pdata)).wcd_used) != ((1 as i32))) {
            snd_soc_dapm_ignore_suspend(dapm, ((b"AUX\0".as_ptr()) as *const u8));
        }
        snd_soc_dapm_ignore_suspend(dapm, ((b"HPHL\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"HPHR\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"AMIC1\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"AMIC2\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"AMIC3\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"AMIC4\0".as_ptr()) as *const u8));
        snd_soc_dapm_sync(dapm);
        pdata = ((snd_soc_card_get_drvdata((*(component)).card)) as *mut msm_asoc_mach_data);
        if (!(!((*(pdata)).codec_root).is_null())) {
            entry = msm_snd_info_create_subdir((*(card)).module, ((b"codecs\0".as_ptr()) as *const u8), (*(card)).proc_root);
            if (!(!(entry).is_null())) {
                { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(component)).dev) as *const device), ((b"%s: Cannot create codecs module entry\n\0".as_ptr()) as *const u8), ((b"msm_rx_tx_codec_init\0".as_ptr()) as *const u8));
 };
                return (0 as i32);
            }
            (*(pdata)).codec_root = entry;
        }
        if (((*(pdata)).wcd_used) == ((2 as i32))) {
            wcd9378_info_create_codec_entry((*(pdata)).codec_root, component);
        } else {
            wcd939x_info_create_codec_entry((*(pdata)).codec_root, component);
            codec_variant = wcd939x_get_codec_variant(component);
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((*(component)).dev) as *const device), ((b"%s: variant %d\n\0".as_ptr()) as *const u8), ((b"msm_rx_tx_codec_init\0".as_ptr()) as *const u8), codec_variant);
 };
        }
        if ((codec_variant) == ((5 as i32))) {
            ret = lpass_cdc_rx_set_fir_capability(lpass_cdc_component, ((1 as i32)) != 0);
        } else {
            ret = lpass_cdc_rx_set_fir_capability(lpass_cdc_component, ((0 as i32)) != 0);
        }
        if ((ret) < ((0 as i32))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_rx_tx_codec_init\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: set fir capability failed: %d\n\0".as_ptr()) as *const u8), ((b"msm_rx_tx_codec_init\0".as_ptr()) as *const u8), ret);
 };
                }
            }
            return ret;
        }
    } // label: done
    codec_reg_done = ((1 as i32)) != 0;
    msm_common_dai_link_init(rtd);
    return ret;
    0 as i32
}

// source line 2398
unsafe extern "C" fn sun_ssr_enable(mut dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut card: *mut snd_soc_card = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_card);
    let mut rtd: *mut snd_soc_pcm_runtime = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_pcm_runtime);
    let mut rtd_wcd: *mut snd_soc_pcm_runtime = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_pcm_runtime);
    let mut rtd_wsa: *mut snd_soc_pcm_runtime = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_pcm_runtime);
    let mut pdata: *mut msm_asoc_mach_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_asoc_mach_data);
    let mut ret: i32 = 0 as i32;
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
    '__lbl_err: {
        pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
        card = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut snd_soc_card);
        rtd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_pcm_runtime);
        rtd_wcd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_pcm_runtime);
        rtd_wsa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_pcm_runtime);
        pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_asoc_mach_data);
        ret = (0 as i32);
        if (!(!(card).is_null())) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"sun_ssr_enable\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: card is NULL\n\0".as_ptr()) as *const u8), ((b"sun_ssr_enable\0".as_ptr()) as *const u8));
 };
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        if (!((strcmp((*(card)).name, ((b"sun-stub-snd-card\0".as_ptr()) as *const u8))) != 0)) {
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), ((dev) as *const device), ((b"%s: TODO \n\0".as_ptr()) as *const u8), ((b"sun_ssr_enable\0".as_ptr()) as *const u8));
 };
        }
        snd_card_notify_user((((1 as i32)) as u32));
        { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), ((dev) as *const device), ((b"%s: setting snd_card to ONLINE\n\0".as_ptr()) as *const u8), ((b"sun_ssr_enable\0".as_ptr()) as *const u8));
 };
        pdata = ((snd_soc_card_get_drvdata(card)) as *mut msm_asoc_mach_data);
        if (!(!(pdata).is_null())) {
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), ((dev) as *const device), ((b"%s: pdata is NULL \n\0".as_ptr()) as *const u8), ((b"sun_ssr_enable\0".as_ptr()) as *const u8));
 };
            break '__lbl_err;
        }
        rtd_wcd = snd_soc_get_pcm_runtime(card, (((((*(card)).dai_link).wrapping_offset(((0 as i32)) as isize))) as *mut snd_soc_dai_link));
        if (!(!(rtd_wcd).is_null())) {
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), ((dev) as *const device), ((b"%s: snd_soc_get_pcm_runtime for %s failed!\n\0".as_ptr()) as *const u8), ((b"sun_ssr_enable\0".as_ptr()) as *const u8), ((*((*(card)).dai_link).wrapping_offset(((0 as i32)) as isize))).name);
 };
        }
        if (((*(pdata)).wsa_max_devs) > ((0 as u32))) {
            rtd_wsa = snd_soc_get_pcm_runtime(card, (((((*(card)).dai_link).wrapping_offset(((4 as u64)) as isize))) as *mut snd_soc_dai_link));
            if (!(!(rtd_wsa).is_null())) {
                { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), ((dev) as *const device), ((b"%s: snd_soc_get_pcm_runtime for %s failed!\n\0".as_ptr()) as *const u8), ((b"sun_ssr_enable\0".as_ptr()) as *const u8), ((*((*(card)).dai_link).wrapping_offset(((4 as u64)) as isize))).name);
 };
            }
        }
        if (!(!(core::ptr::read_unaligned(((&raw mut ((*(pdata)).upd_config).backend_used)) as *const *const u8)).is_null())) {
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), ((dev) as *const device), ((b"%s: upd- backend_used is NULL\n\0".as_ptr()) as *const u8), ((b"sun_ssr_enable\0".as_ptr()) as *const u8));
 };
            break '__lbl_err;
        }
        if (!((strcmp(core::ptr::read_unaligned(((&raw mut ((*(pdata)).upd_config).backend_used)) as *const *const u8), ((b"wsa\0".as_ptr()) as *const u8))) != 0)) {
            if (!(!(rtd_wsa).is_null())) {
                break '__lbl_err;
            } else {
                rtd = rtd_wsa;
            }
        } else {
            if (!((strcmp(core::ptr::read_unaligned(((&raw mut ((*(pdata)).upd_config).backend_used)) as *const *const u8), ((b"wcd\0".as_ptr()) as *const u8))) != 0)) {
                if (((!(!(rtd_wcd).is_null()))) && ((!(((*(pdata)).wcd_disabled) != 0)))) {
                    break '__lbl_err;
                } else {
                    rtd = rtd_wcd;
                }
            } else {
                {
                    if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"sun_ssr_enable\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(card)).dev) as *const device), ((b"%s: Invalid backend to set UPD config\n\0".as_ptr()) as *const u8), ((b"sun_ssr_enable\0".as_ptr()) as *const u8));
 };
                    }
                }
                break '__lbl_err;
            }
        }
        msm_set_upd_config(rtd);
    } // label: err
    return ret;
    0 as i32
}

// source line 2469
unsafe extern "C" fn sun_ssr_disable(mut dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut card: *mut snd_soc_card = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut snd_soc_card);
    if (!(!(card).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"sun_ssr_disable\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: card is NULL\n\0".as_ptr()) as *const u8), ((b"sun_ssr_disable\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), ((dev) as *const device), ((b"%s: setting snd_card to OFFLINE\n\0".as_ptr()) as *const u8), ((b"sun_ssr_disable\0".as_ptr()) as *const u8));
 };
    snd_card_notify_user((0 as u32));
    if (!((strcmp((*(card)).name, ((b"sun-stub-snd-card\0".as_ptr()) as *const u8))) != 0)) {
        { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), ((dev) as *const device), ((b"%s: TODO \n\0".as_ptr()) as *const u8), ((b"sun_ssr_disable\0".as_ptr()) as *const u8));
 };
    }
}

// source line 2493
unsafe extern "C" fn msm_audio_ssr_compare(mut dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut node: *mut device_node = ((data) as *mut device_node);
    { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), ((dev) as *const device), ((b"%s: dev->of_node = 0x%p, node = 0x%p\n\0".as_ptr()) as *const u8), ((b"msm_audio_ssr_compare\0".as_ptr()) as *const u8), (*(dev)).of_node, node);
 };
    return ((((!((*(dev)).of_node).is_null()) && ((((*(dev)).of_node) == (node))))) as i32);
}

// source line 2502
unsafe extern "C" fn msm_audio_ssr_register(mut dev: *mut device) -> i32 {
    let mut np: *mut device_node = (*(dev)).of_node;
    let mut ssr_clients: *mut snd_event_clients = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_event_clients);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            node = of_parse_phandle(((np) as *const device_node), ((b"qcom,msm_audio_ssr_devs\0".as_ptr()) as *const u8), i);
            if (!(!(node).is_null())) {
                break '__kf_loop_1;
            }
            snd_event_mstr_add_client((((&raw mut (ssr_clients))) as *mut *mut snd_event_clients), Some(msm_audio_ssr_compare), ((node) as *mut core::ffi::c_void));
        }
    }
    ret = snd_event_master_register(dev, (((&raw const (sun_ssr_ops))) as *const snd_event_ops), ssr_clients, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (!((ret) != 0)) {
        snd_event_notify(dev, (((1 as i32)) as u32));
    }
    return ret;
}

// source line 2526
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_common_get_pdata(mut card: *mut snd_soc_card) -> *mut msm_common_pdata {
    let mut pdata: *mut msm_asoc_mach_data = ((snd_soc_card_get_drvdata(card)) as *mut msm_asoc_mach_data);
    if (!(!(pdata).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_common_pdata);
    }
    return (*(pdata)).common_pdata;
}

// source line 2536
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_common_set_pdata(mut card: *mut snd_soc_card, mut common_pdata: *mut msm_common_pdata) {
    let mut pdata: *mut msm_asoc_mach_data = ((snd_soc_card_get_drvdata(card)) as *mut msm_asoc_mach_data);
    if (!(!(pdata).is_null())) {
        return;
    }
    (*(pdata)).common_pdata = common_pdata;
}

// source line 2548
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_smartpa_type(mut name: *const u8) -> bool {
    { {
}
_printk(((b"\x017%s smartpa_type: %s \n\0".as_ptr()) as *const u8), ((b"check_smartpa_type\0".as_ptr()) as *const u8), (((&raw mut (smartpa_type))) as *mut u8)) };
    if (((!((strcmp((((((&raw mut (smartpa_type))) as *mut u8)) as *const u8), ((b"none\0".as_ptr()) as *const u8))) != 0))) || ((!((strcmp((((((&raw mut (smartpa_type))) as *mut u8)) as *const u8), name)) != 0)))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 2559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_smartpa_type() -> i32 {
    { {
}
_printk(((b"\x017%s smartpa_num: %d \n\0".as_ptr()) as *const u8), ((b"get_smartpa_type\0".as_ptr()) as *const u8), ((smartpa_num) as i32)) };
    return ((smartpa_num) as i32);
}

// source line 2566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_smartpa_type(mut name: *const u8, mut size: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    if ((size) > ((((24 as i32)) as u32))) {
        { {
}
_printk(((b"\x013%s size[%d] > %d too large \n\0".as_ptr()) as *const u8), ((b"set_smartpa_type\0".as_ptr()) as *const u8), size, (24 as i32)) };
        return ((1 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if (!((strncmp(name, (*((((&raw mut (smartpa_cust_name))) as *mut *const u8)).wrapping_offset((i) as isize)), ((size) as u64))) != 0)) {
                { {
}
_printk(((b"\x017%s find: %s \n\0".as_ptr()) as *const u8), ((b"set_smartpa_type\0".as_ptr()) as *const u8), (*((((&raw mut (smartpa_cust_name))) as *mut *const u8)).wrapping_offset((i) as isize))) };
                smartpa_num = ((i) as u8);
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == ((4 as i32))) {
        { {
}
_printk(((b"\x013%s find: %s failed\n\0".as_ptr()) as *const u8), ((b"set_smartpa_type\0".as_ptr()) as *const u8), name) };
        return ((1 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut (smartpa_type))) as *mut u8)) as *mut core::ffi::c_void), ((name) as *const core::ffi::c_void), ((size) as u64));
    { {
}
_printk(((b"\x016%s smartpa_type: %s \n\0".as_ptr()) as *const u8), ((b"set_smartpa_type\0".as_ptr()) as *const u8), (((&raw mut (smartpa_type))) as *mut u8)) };
    return (0 as i32);
}

// source line 2596
unsafe extern "C" fn fmt_single_name(mut dev: *mut device, mut id: *mut i32) -> *mut u8 {
    let mut found: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut id1: u32 = 0 as u32;
    let mut id2: u32 = 0 as u32;
    if ((dev_name(((dev) as *const device))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    sized_strscpy((((&raw mut (name))) as *mut u8), dev_name(((dev) as *const device)), (((32 as i32)) as u64));
    found = strstr((((((&raw mut (name))) as *mut u8)) as *const u8), (*((*(dev)).driver)).name);
    if !(found).is_null() {
        if ((sscanf(((((((found).wrapping_offset((strlen((*((*(dev)).driver)).name)) as isize))) as *mut u8)) as *const u8), ((b".%d\0".as_ptr()) as *const u8), id)) == ((1 as i32))) {
            if (((*(id))) == (((1 as i32)).wrapping_neg())) {
                (*(found).wrapping_offset((strlen((*((*(dev)).driver)).name)) as isize)) = (0 as u8);
            }
        }
    } else {
        if ((sscanf((((((&raw mut (name))) as *mut u8)) as *const u8), ((b"%x-%x\0".as_ptr()) as *const u8), (((&raw mut (id1))) as *mut u32), (((&raw mut (id2))) as *mut u32))) == ((2 as i32))) {
            let mut tmp: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
            (*(id)) = ((((((((id1) & ((((65535 as i32)) as u32)))) << (((16 as i32)) as u32))).wrapping_add(id2))) as i32);
            snprintf((((&raw mut (tmp))) as *mut u8), (((32 as i32)) as u64), ((b"%s.%s\0".as_ptr()) as *const u8), (*((*(dev)).driver)).name, (((&raw mut (name))) as *mut u8));
            sized_strscpy((((&raw mut (name))) as *mut u8), (((((&raw mut (tmp))) as *mut u8)) as *const u8), (((32 as i32)) as u64));
        } else {
            (*(id)) = (0 as i32);
        }
    }
    return kstrdup((((((&raw mut (name))) as *mut u8)) as *const u8), (3264 as u32));
}

// source line 2635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_smartpa_codec(mut dev: *mut device, mut dai_name: *const u8) {
    let mut id: i32 = 0 as i32;
    if ((((((dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device)))) || (((dai_name) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8)))))) || (((smartpa_count) >= ((4 as i32))))) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s dev or dai_name is NULL, or count > MAX!\n\0".as_ptr()) as *const u8), ((b"set_smartpa_codec\0".as_ptr()) as *const u8));
 };
        return;
    }
    ((*((((&raw mut (smartpa_dails))) as *mut snd_soc_dai_link_component)).wrapping_offset((smartpa_count) as isize))).of_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    ((*((((&raw mut (smartpa_dails))) as *mut snd_soc_dai_link_component)).wrapping_offset((smartpa_count) as isize))).name = ((fmt_single_name(dev, (((&raw mut (id))) as *mut i32))) as *const u8);
    ((*((((&raw mut (smartpa_dails))) as *mut snd_soc_dai_link_component)).wrapping_offset((smartpa_count) as isize))).dai_name = dai_name;
    { {
}
_dev_info(((dev) as *const device), ((b"%s smartpa_dails name:%s  dai_name:%s \n\0".as_ptr()) as *const u8), ((b"set_smartpa_codec\0".as_ptr()) as *const u8), ((*((((&raw mut (smartpa_dails))) as *mut snd_soc_dai_link_component)).wrapping_offset((smartpa_count) as isize))).name, ((*((((&raw mut (smartpa_dails))) as *mut snd_soc_dai_link_component)).wrapping_offset((smartpa_count) as isize))).dai_name);
 };
    { let __old = smartpa_count; let __nv = (__old).wrapping_add(1); smartpa_count = __nv; __old };
}

// source line 2656
unsafe extern "C" fn smartpa_dail_cmp(mut a: *const core::ffi::c_void, mut b: *const core::ffi::c_void) -> i32 {
    let mut l: *const snd_soc_dai_link_component = ((a) as *const snd_soc_dai_link_component);
    let mut r: *const snd_soc_dai_link_component = ((b) as *const snd_soc_dai_link_component);
    return strcmp((*(l)).name, (*(r)).name);
}

// source line 2663
unsafe extern "C" fn smartpa_dai_link_select() {
    let mut dailink: *mut snd_soc_dai_link = (((&raw mut (msm_tdm_dai_links))) as *mut snd_soc_dai_link);
    let mut size: i32 = (((17 as u64)) as i32);
    let mut i: i32 = (0 as i32);
    if ((smartpa_count) == ((0 as i32))) {
        { {
}
_printk(((b"\x013%s smartpa_count:%d return \n\0".as_ptr()) as *const u8), ((b"smartpa_dai_link_select\0".as_ptr()) as *const u8), smartpa_count) };
        return;
    }
    sort((((((&raw mut (smartpa_dails))) as *mut snd_soc_dai_link_component)) as *mut core::ffi::c_void), ((smartpa_count) as u64), (40u64), Some(smartpa_dail_cmp), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>::None));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            if (((((!((strncmp(((*(dailink).wrapping_offset((i) as isize))).name, (*((((&raw mut (tdm_rx_dailink_name))) as *mut *const u8)).wrapping_offset((tdm_rx0_id) as isize)), strlen(((*(dailink).wrapping_offset((i) as isize))).name))) != 0))) || ((!((strncmp(((*(dailink).wrapping_offset((i) as isize))).name, (*((((&raw mut (tdm_rx_dailink_name))) as *mut *const u8)).wrapping_offset((tdm_rx1_id) as isize)), strlen(((*(dailink).wrapping_offset((i) as isize))).name))) != 0))))) || ((!((strncmp(((*(dailink).wrapping_offset((i) as isize))).name, (*((((&raw mut (tdm_tx_dailink_name))) as *mut *const u8)).wrapping_offset((tdm_tx_id) as isize)), strlen(((*(dailink).wrapping_offset((i) as isize))).name))) != 0)))) {
                ((*(dailink).wrapping_offset((i) as isize))).codecs = (((&raw mut (smartpa_dails))) as *mut snd_soc_dai_link_component);
                ((*(dailink).wrapping_offset((i) as isize))).num_codecs = ((smartpa_count) as u32);
                { {
}
_printk(((b"\x016%s dailink:%s codec_name: %s codec_dai: %s \n\0".as_ptr()) as *const u8), ((b"smartpa_dai_link_select\0".as_ptr()) as *const u8), ((*(dailink).wrapping_offset((i) as isize))).name, ((*((((&raw mut (smartpa_dails))) as *mut snd_soc_dai_link_component)).wrapping_offset(((0 as i32)) as isize))).name, ((*((((&raw mut (smartpa_dails))) as *mut snd_soc_dai_link_component)).wrapping_offset(((0 as i32)) as isize))).dai_name) };
            }
        }
    }
}

// source line 2690
unsafe extern "C" fn smartpa_type_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buff: *mut u8) -> i64 {
    return ((sprintf(buff, ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (smartpa_type))) as *mut u8))) as i64);
}

// source line 2699
unsafe extern "C" fn smartpa_sysfs_init() -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    static mut ext_debug_kobj: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    if !(ext_debug_kobj).is_null() {
        return (0 as i32);
    }
    ext_debug_kobj = kobject_create_and_add(((b"smartpa\0".as_ptr()) as *const u8), kernel_kobj);
    if ((ext_debug_kobj) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject))) {
        ret = ((12 as i32)).wrapping_neg();
        { {
}
_printk(((b"\x013register sysfs failed. ret = %d\n\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    ret = sysfs_create_file(ext_debug_kobj, (((((&raw mut (smartpa_type_attr).attr)) as *mut attribute)) as *const attribute));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013create sysfs failed. ret = %d\n\0".as_ptr()) as *const u8), ret) };
    }
    return ret;
}

// source line 2722
unsafe extern "C" fn msm_asoc_machine_probe(mut pdev: *mut platform_device) -> i32 {
    let mut card: *mut snd_soc_card = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_card);
    let mut pdata: *mut msm_asoc_mach_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_asoc_mach_data);
    let mut ret: i32 = 0 as i32;
    let mut lpass_audio_hw_vote: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut r#match: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    '__lbl_err: {
        card = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_card);
        pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_asoc_mach_data);
        ret = (0 as i32);
        lpass_audio_hw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        if (!(!(((*(pdev)).dev).of_node).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: No platform supplied from device tree\n\0".as_ptr()) as *const u8), ((b"msm_asoc_machine_probe\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        pdata = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (168u64), (3264 as u32))) as *mut msm_asoc_mach_data);
        if (!(!(pdata).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,wcd-disabled\0".as_ptr()) as *const u8), (((((&raw mut (*(pdata)).wcd_disabled)) as *mut i32)) as *mut u32));
        ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,wsa-max-devs\0".as_ptr()) as *const u8), (((&raw mut (*(pdata)).wsa_max_devs)) as *mut u32));
        if (ret) != 0 {
            { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: wsa-max-devs property missing in DT %s, ret = %d\n\0".as_ptr()) as *const u8), ((b"msm_asoc_machine_probe\0".as_ptr()) as *const u8), (*(((*(pdev)).dev).of_node)).full_name, ret);
 };
            (*(pdata)).wsa_max_devs = (0 as u32);
        }
        (*(pdata)).dedicated_wsa2 = !(of_find_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,dedicated-wsa2\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null();
        if ((probe_cout) == ((0 as i32))) {
            smartpa_dai_link_select();
            smartpa_sysfs_init();
        }
        { let __old = probe_cout; let __nv = (__old).wrapping_add(1); probe_cout = __nv; __old };
        card = populate_snd_card_dailinks((((&raw mut (*(pdev)).dev)) as *mut device), (((*(pdata)).wsa_max_devs) as i32));
        if (!(!(card).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Card uninitialized\n\0".as_ptr()) as *const u8), ((b"msm_asoc_machine_probe\0".as_ptr()) as *const u8));
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        r#match = of_match_node((((&raw const (sun_asoc_machine_of_match))) as *const of_device_id), ((((*(pdev)).dev).of_node) as *const device_node));
        if (!(!(r#match).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: No DT match found for sound card\n\0".as_ptr()) as *const u8), ((b"msm_asoc_machine_probe\0".as_ptr()) as *const u8));
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        (*(card)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
        platform_set_drvdata(pdev, ((card) as *mut core::ffi::c_void));
        snd_soc_card_set_drvdata(card, ((pdata) as *mut core::ffi::c_void));
        ret = snd_soc_of_parse_card_name(card, ((b"qcom,model\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: parse card name failed, err:%d\n\0".as_ptr()) as *const u8), ((b"msm_asoc_machine_probe\0".as_ptr()) as *const u8), ret);
 };
            break '__lbl_err;
        }
        if (!((strcmp((((*(r#match)).data) as *const u8), ((b"codec\0".as_ptr()) as *const u8))) != 0)) {
            ret = snd_soc_of_parse_audio_routing(card, ((b"qcom,audio-routing\0".as_ptr()) as *const u8));
            if (ret) != 0 {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: parse audio routing failed, err:%d\n\0".as_ptr()) as *const u8), ((b"msm_asoc_machine_probe\0".as_ptr()) as *const u8), ret);
 };
                break '__lbl_err;
            }
        }
        ret = msm_populate_dai_link_component_of_node(card);
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s:%d err:%d\n\0".as_ptr()) as *const u8), ((b"msm_asoc_machine_probe\0".as_ptr()) as *const u8), (2802 as i32), ret);
 };
            ret = ((517 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        msm_parse_upd_configuration(pdev, pdata);
        (*(pdata)).fsa_handle = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"fsa4480-i2c-handle\0".as_ptr()) as *const u8), (0 as i32));
        if (!(!((*(pdata)).fsa_handle).is_null())) {
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"property %s not detected in node %s\n\0".as_ptr()) as *const u8), ((b"fsa4480-i2c-handle\0".as_ptr()) as *mut u8), (*(((*(pdev)).dev).of_node)).full_name);
 };
        }
        (*(pdata)).wcd_usbss_handle = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"wcd939x-i2c-handle\0".as_ptr()) as *const u8), (0 as i32));
        if (!(!((*(pdata)).wcd_usbss_handle).is_null())) {
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"property %s not detected in node %s\n\0".as_ptr()) as *const u8), ((b"wcd939x-i2c-handle\0".as_ptr()) as *mut u8), (*(((*(pdev)).dev).of_node)).full_name);
 };
        }
        ret = devm_snd_soc_register_card((((&raw mut (*(pdev)).dev)) as *mut device), card);
        if ((ret) == (((517 as i32)).wrapping_neg())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s:%d err:%d\n\0".as_ptr()) as *const u8), ((b"msm_asoc_machine_probe\0".as_ptr()) as *const u8), (2827 as i32), ret);
 };
            if codec_reg_done {
                ret = ((22 as i32)).wrapping_neg();
            }
            break '__lbl_err;
        } else {
            if (ret) != 0 {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: snd_soc_register_card failed (%d)\n\0".as_ptr()) as *const u8), ((b"msm_asoc_machine_probe\0".as_ptr()) as *const u8), ret);
 };
                break '__lbl_err;
            }
        }
        { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Sound card %s registered\n\0".as_ptr()) as *const u8), ((b"msm_asoc_machine_probe\0".as_ptr()) as *const u8), (*(card)).name);
 };
        if ((wcd_mbhc_cfg).enable_usbc_analog) != 0 {
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: get swap_gnd_mic \n\0".as_ptr()) as *const u8), ((b"msm_asoc_machine_probe\0".as_ptr()) as *const u8));
 };
            (wcd_mbhc_cfg).swap_gnd_mic = Some(msm_usbc_swap_gnd_mic);
        }
        (*(pdata)).dmic01_gpio_p = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,cdc-dmic01-gpios\0".as_ptr()) as *const u8), (0 as i32));
        (*(pdata)).dmic23_gpio_p = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,cdc-dmic23-gpios\0".as_ptr()) as *const u8), (0 as i32));
        (*(pdata)).dmic45_gpio_p = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,cdc-dmic45-gpios\0".as_ptr()) as *const u8), (0 as i32));
        (*(pdata)).dmic67_gpio_p = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,cdc-dmic67-gpios\0".as_ptr()) as *const u8), (0 as i32));
        if ((*(pdata)).wcd_disabled) != 0 {
            (*(pdata)).dmic_enable_gpio = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,cdc-dmic-enable-gpios\0".as_ptr()) as *const u8), (0 as i32));
            ret = msm_cdc_pinctrl_select_active_state((*(pdata)).dmic_enable_gpio);
            if (ret) != 0 {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s:%d dmicenable_gpio set failed, err:%d\n\0".as_ptr()) as *const u8), ((b"msm_asoc_machine_probe\0".as_ptr()) as *const u8), (2863 as i32), ret);
 };
            }
        }
        if !((*(pdata)).dmic01_gpio_p).is_null() {
            msm_cdc_pinctrl_set_wakeup_capable((*(pdata)).dmic01_gpio_p, ((0 as i32)) != 0);
        }
        if !((*(pdata)).dmic23_gpio_p).is_null() {
            msm_cdc_pinctrl_set_wakeup_capable((*(pdata)).dmic23_gpio_p, ((0 as i32)) != 0);
        }
        if !((*(pdata)).dmic45_gpio_p).is_null() {
            msm_cdc_pinctrl_set_wakeup_capable((*(pdata)).dmic45_gpio_p, ((0 as i32)) != 0);
        }
        if !((*(pdata)).dmic67_gpio_p).is_null() {
            msm_cdc_pinctrl_set_wakeup_capable((*(pdata)).dmic67_gpio_p, ((0 as i32)) != 0);
        }
        msm_common_snd_init(pdev, card);
        lpass_audio_hw_vote = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"lpass_audio_hw_vote\0".as_ptr()) as *const u8));
        if __kforge_is_err(((lpass_audio_hw_vote) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((lpass_audio_hw_vote) as *const core::ffi::c_void))) as i32);
            { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: clk get %s failed %d\n\0".as_ptr()) as *const u8), ((b"msm_asoc_machine_probe\0".as_ptr()) as *const u8), ((b"lpass_audio_hw_vote\0".as_ptr()) as *mut u8), ret);
 };
            lpass_audio_hw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
            ret = (0 as i32);
        }
        (*(pdata)).lpass_audio_hw_vote = lpass_audio_hw_vote;
        (*(pdata)).core_audio_vote_count = (0 as i32);
        ret = msm_audio_ssr_register((((&raw mut (*(pdev)).dev)) as *mut device));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013%s: Registration with SND event FWK failed ret = %d\n\0".as_ptr()) as *const u8), ((b"msm_asoc_machine_probe\0".as_ptr()) as *const u8), ret) };
        }
        is_initial_boot = ((1 as i32)) != 0;
        { {
}
_dev_printk(((b"\x017\0".as_ptr()) as *const u8), (((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: setting snd_card to ONLINE\n\0".as_ptr()) as *const u8), ((b"msm_asoc_machine_probe\0".as_ptr()) as *const u8));
 };
        snd_card_set_card_status((((1 as i32)) as u32));
        return (0 as i32);
    } // label: err
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((pdata) as *const core::ffi::c_void));
    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s:%d err:%d\n\0".as_ptr()) as *const u8), ((b"msm_asoc_machine_probe\0".as_ptr()) as *const u8), (2902 as i32), ret);
 };
    return ret;
    0 as i32
}

// source line 2906
unsafe extern "C" fn msm_asoc_machine_remove(mut pdev: *mut platform_device) {
    let mut card: *mut snd_soc_card = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut snd_soc_card);
    let mut pdata: *mut msm_asoc_mach_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_asoc_mach_data);
    let mut common_pdata: *mut msm_common_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_common_pdata);
    if !(card).is_null() {
        pdata = ((snd_soc_card_get_drvdata(card)) as *mut msm_asoc_mach_data);
    }
    if !(pdata).is_null() {
        common_pdata = (*(pdata)).common_pdata;
    }
    msm_common_snd_deinit(common_pdata);
    snd_event_master_deregister((((&raw mut (*(pdev)).dev)) as *mut device));
    snd_soc_unregister_card(card);
}

// source line 2936
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn msm_asoc_machine_init() -> i32 {
    snd_card_sysfs_init();
    return __platform_driver_register((((&raw mut (sun_asoc_machine_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"machine_dlkm\0".as_ptr()) as *const u8));
}

// source line 2943
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn msm_asoc_machine_exit() {
    platform_driver_unregister((((&raw mut (sun_asoc_machine_driver))) as *mut platform_driver));
}

