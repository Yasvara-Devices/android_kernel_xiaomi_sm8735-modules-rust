// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// enum mbhc_hs_pullup_iref
pub const I_DEFAULT: i32 = -1 as i32;
pub const I_OFF: i32 = 0 as i32;
pub const I_1P0_UA: i32 = 1 as i32;
pub const I_2P0_UA: i32 = 2 as i32;
pub const I_3P0_UA: i32 = 3 as i32;

// enum snd_jack_types
pub const SND_JACK_HEADPHONE: u32 = 1 as u32;
pub const SND_JACK_MICROPHONE: u32 = 2 as u32;
pub const SND_JACK_HEADSET: u32 = 3 as u32;
pub const SND_JACK_LINEOUT: u32 = 4 as u32;
pub const SND_JACK_MECHANICAL: u32 = 8 as u32;
pub const SND_JACK_VIDEOOUT: u32 = 16 as u32;
pub const SND_JACK_AVOUT: u32 = 20 as u32;
pub const SND_JACK_LINEIN: u32 = 32 as u32;
pub const SND_JACK_USB: u32 = 64 as u32;
pub const SND_JACK_BTN_0: u32 = 16384 as u32;
pub const SND_JACK_BTN_1: u32 = 8192 as u32;
pub const SND_JACK_BTN_2: u32 = 4096 as u32;
pub const SND_JACK_BTN_3: u32 = 2048 as u32;
pub const SND_JACK_BTN_4: u32 = 1024 as u32;
pub const SND_JACK_BTN_5: u32 = 512 as u32;

// enum wcd_cal_type
pub const WCD9XXX_MIN_CAL: u32 = 0 as u32;
pub const WCD9XXX_ANC_CAL: u32 = 0 as u32;
pub const WCD9XXX_MAD_CAL: u32 = 1 as u32;
pub const WCD9XXX_MBHC_CAL: u32 = 2 as u32;
pub const WCD9XXX_VBAT_CAL: u32 = 3 as u32;
pub const WCD9XXX_MAX_CAL: u32 = 4 as u32;

// enum wcd_mbhc_cs_mb_en_flag
pub const WCD_MBHC_EN_CS: u32 = 0 as u32;
pub const WCD_MBHC_EN_MB: u32 = 1 as u32;
pub const WCD_MBHC_EN_PULLUP: u32 = 2 as u32;
pub const WCD_MBHC_EN_NONE: u32 = 3 as u32;

// enum wcd_mbhc_hph_type
pub const WCD_MBHC_HPH_NONE: u32 = 0 as u32;
pub const WCD_MBHC_HPH_MONO: u32 = 1 as u32;
pub const WCD_MBHC_HPH_STEREO: u32 = 2 as u32;

// enum wcd_mbhc_plug_type
pub const MBHC_PLUG_TYPE_INVALID: i32 = -1 as i32;
pub const MBHC_PLUG_TYPE_NONE: i32 = 0 as i32;
pub const MBHC_PLUG_TYPE_HEADSET: i32 = 1 as i32;
pub const MBHC_PLUG_TYPE_HEADPHONE: i32 = 2 as i32;
pub const MBHC_PLUG_TYPE_HIGH_HPH: i32 = 3 as i32;
pub const MBHC_PLUG_TYPE_GND_MIC_SWAP: i32 = 4 as i32;
pub const MBHC_PLUG_TYPE_ANC_HEADPHONE: i32 = 5 as i32;

// enum wcd_notify_event
pub const WCD_EVENT_INVALID: u32 = 0 as u32;
pub const WCD_EVENT_PRE_MICBIAS_2_OFF: u32 = 1 as u32;
pub const WCD_EVENT_POST_MICBIAS_2_OFF: u32 = 2 as u32;
pub const WCD_EVENT_PRE_MICBIAS_2_ON: u32 = 3 as u32;
pub const WCD_EVENT_POST_MICBIAS_2_ON: u32 = 4 as u32;
pub const WCD_EVENT_PRE_DAPM_MICBIAS_2_OFF: u32 = 5 as u32;
pub const WCD_EVENT_POST_DAPM_MICBIAS_2_OFF: u32 = 6 as u32;
pub const WCD_EVENT_PRE_DAPM_MICBIAS_2_ON: u32 = 7 as u32;
pub const WCD_EVENT_POST_DAPM_MICBIAS_2_ON: u32 = 8 as u32;
pub const WCD_EVENT_PRE_HPHL_PA_ON: u32 = 9 as u32;
pub const WCD_EVENT_POST_HPHL_PA_OFF: u32 = 10 as u32;
pub const WCD_EVENT_PRE_HPHR_PA_ON: u32 = 11 as u32;
pub const WCD_EVENT_POST_HPHR_PA_OFF: u32 = 12 as u32;
pub const WCD_EVENT_PRE_HPHL_PA_OFF: u32 = 13 as u32;
pub const WCD_EVENT_PRE_HPHR_PA_OFF: u32 = 14 as u32;
pub const WCD_EVENT_OCP_OFF: u32 = 15 as u32;
pub const WCD_EVENT_OCP_ON: u32 = 16 as u32;
pub const WCD_EVENT_LAST: u32 = 17 as u32;

// enum wcd_usbss_cable_status
pub const WCD_USBSS_CABLE_DISCONNECT: u32 = 0 as u32;
pub const WCD_USBSS_CABLE_CONNECT: u32 = 1 as u32;

// enum wcd_usbss_cable_types
pub const WCD_USBSS_USB: u32 = 0 as u32;
pub const WCD_USBSS_DP_AUX_CC1: u32 = 1 as u32;
pub const WCD_USBSS_DP_AUX_CC2: u32 = 2 as u32;
pub const WCD_USBSS_AATC: u32 = 3 as u32;
pub const WCD_USBSS_GND_MIC_SWAP_AATC: u32 = 4 as u32;
pub const WCD_USBSS_HSJ_CONNECT: u32 = 5 as u32;
pub const WCD_USBSS_CHARGER: u32 = 6 as u32;
pub const WCD_USBSS_GND_MIC_SWAP_HSJ: u32 = 7 as u32;
pub const WCD_USBSS_CABLE_TYPE_MAX: u32 = 8 as u32;

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct atomic64_t {
    pub counter: i64, // offset=0
}
unsafe impl Sync for atomic64_t {}
const _: [(); 8] = [(); core::mem::size_of::<atomic64_t>()];
const _: [(); 8] = [(); core::mem::align_of::<atomic64_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(atomic64_t, counter)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct delayed_work {
    pub work: work_struct, // offset=0
    pub timer: timer_list, // offset=32
    _pad_0: [u8; 16],
}
unsafe impl Sync for delayed_work {}
const _: [(); 88] = [(); core::mem::size_of::<delayed_work>()];
const _: [(); 8] = [(); core::mem::align_of::<delayed_work>()];
const _: [(); 0] = [(); core::mem::offset_of!(delayed_work, work)];
const _: [(); 32] = [(); core::mem::offset_of!(delayed_work, timer)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 192],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 712],
    pub of_node: *mut device_node, // offset=712
    _pad_1: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 16],
    pub full_name: *const u8, // offset=16
    _pad_1: [u8; 184],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];
const _: [(); 16] = [(); core::mem::offset_of!(device_node, full_name)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct extcon_dev { _opaque: [u8; 0] }
unsafe impl Sync for extcon_dev {}

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 176],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    pub owner: *mut module, // offset=0
    _pad_0: [u8; 16],
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 240],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_operations, owner)];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct firmware {
    pub size: u64, // offset=0
    pub data: *const u8, // offset=8
    _pad_0: [u8; 8],
}
unsafe impl Sync for firmware {}
const _: [(); 24] = [(); core::mem::size_of::<firmware>()];
const _: [(); 8] = [(); core::mem::align_of::<firmware>()];
const _: [(); 0] = [(); core::mem::offset_of!(firmware, size)];
const _: [(); 8] = [(); core::mem::offset_of!(firmware, data)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct firmware_cal {
    pub data: *mut u8, // offset=0
    pub size: u64, // offset=8
}
unsafe impl Sync for firmware_cal {}
const _: [(); 16] = [(); core::mem::size_of::<firmware_cal>()];
const _: [(); 8] = [(); core::mem::align_of::<firmware_cal>()];
const _: [(); 0] = [(); core::mem::offset_of!(firmware_cal, data)];
const _: [(); 8] = [(); core::mem::offset_of!(firmware_cal, size)];

// kernel-abi | clang sizeof=1448 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct input_dev {
    _pad_0: [u8; 1448],
}
unsafe impl Sync for input_dev {}
const _: [(); 1448] = [(); core::mem::size_of::<input_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<input_dev>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct list_head {
    _pad_0: [u8; 16],
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mutex {
    _pad_0: [u8; 24],
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct notifier_block {
    pub notifier_call: Option<unsafe extern "C" fn(*mut notifier_block, u64, *mut core::ffi::c_void) -> i32>, // offset=0
    _pad_0: [u8; 8],
    pub priority: i32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(notifier_block, notifier_call)];
const _: [(); 16] = [(); core::mem::offset_of!(notifier_block, priority)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct property {
    _pad_0: [u8; 104],
}
unsafe impl Sync for property {}
const _: [(); 104] = [(); core::mem::size_of::<property>()];
const _: [(); 8] = [(); core::mem::align_of::<property>()];

// kernel-abi | clang sizeof=224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_jack {
    _pad_0: [u8; 40],
    pub input_dev: *mut input_dev, // offset=40
    _pad_1: [u8; 176],
}
unsafe impl Sync for snd_jack {}
const _: [(); 224] = [(); core::mem::size_of::<snd_jack>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_jack>()];
const _: [(); 40] = [(); core::mem::offset_of!(snd_jack, input_dev)];

// kernel-abi | clang sizeof=624 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_card {
    _pad_0: [u8; 48],
    pub dev: *mut device, // offset=48
    _pad_1: [u8; 568],
}
unsafe impl Sync for snd_soc_card {}
const _: [(); 624] = [(); core::mem::size_of::<snd_soc_card>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_card>()];
const _: [(); 48] = [(); core::mem::offset_of!(snd_soc_card, dev)];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_component {
    _pad_0: [u8; 16],
    pub dev: *mut device, // offset=16
    pub card: *mut snd_soc_card, // offset=24
    _pad_1: [u8; 224],
}
unsafe impl Sync for snd_soc_component {}
const _: [(); 256] = [(); core::mem::size_of::<snd_soc_component>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_component>()];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_component, dev)];
const _: [(); 24] = [(); core::mem::offset_of!(snd_soc_component, card)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_jack {
    _pad_0: [u8; 24],
    pub jack: *mut snd_jack, // offset=24
    _pad_1: [u8; 24],
    pub status: i32, // offset=56
    _pad_2: [u8; 60],
}
unsafe impl Sync for snd_soc_jack {}
const _: [(); 120] = [(); core::mem::size_of::<snd_soc_jack>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_jack>()];
const _: [(); 24] = [(); core::mem::offset_of!(snd_soc_jack, jack)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_soc_jack, status)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct timer_list {
    _pad_0: [u8; 40],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_head {
    _pad_0: [u8; 24],
}
unsafe impl Sync for wait_queue_head {}
const _: [(); 24] = [(); core::mem::size_of::<wait_queue_head>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_head>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd_mbhc {
    pub mbhc_btn_dwork: delayed_work, // offset=0
    pub buttons_pressed: i32, // offset=88
    _pad_0: [u8; 4],
    pub mbhc_cfg: *mut wcd_mbhc_config, // offset=96
    pub mbhc_cb: *const wcd_mbhc_cb, // offset=104
    pub hph_status: u32, // offset=112
    pub hphlocp_cnt: u8, // offset=116
    pub hphrocp_cnt: u8, // offset=117
    _pad_1: [u8; 2],
    pub wait_btn_press: wait_queue_head, // offset=120
    pub is_btn_press: bool, // offset=144
    pub current_plug: u8, // offset=145
    pub in_swch_irq_handler: bool, // offset=146
    pub hphl_swh: bool, // offset=147
    pub gnd_swh: bool, // offset=148
    _pad_2: [u8; 3],
    pub hs_thr: u32, // offset=152
    pub hph_thr: u32, // offset=156
    pub micb_mv: u32, // offset=160
    pub swap_thr: u32, // offset=164
    pub moist_vref: u32, // offset=168
    pub moist_iref: u32, // offset=172
    pub moist_rref: u32, // offset=176
    pub hphl_cross_conn_thr: u32, // offset=180
    pub hphr_cross_conn_thr: u32, // offset=184
    _pad_3: [u8; 2],
    pub hs_detect_work_stop: bool, // offset=190
    pub micbias_enable: bool, // offset=191
    pub btn_press_intr: bool, // offset=192
    pub is_hs_recording: bool, // offset=193
    pub is_extn_cable: bool, // offset=194
    _pad_4: [u8; 1],
    pub is_btn_already_regd: bool, // offset=196
    pub extn_cable_hph_rem: bool, // offset=197
    _pad_5: [u8; 2],
    pub component: *mut snd_soc_component, // offset=200
    pub mbhc_firmware_dwork: delayed_work, // offset=208
    pub mbhc_fw: *const firmware, // offset=296
    pub mbhc_cal: *mut firmware_cal, // offset=304
    pub hph_pa_dac_state: u64, // offset=312
    pub hph_anc_state: u64, // offset=320
    pub event_state: u64, // offset=328
    pub jiffies_atreport: u64, // offset=336
    pub zl: u32, // offset=344
    pub zr: u32, // offset=348
    pub impedance_detect: bool, // offset=352
    _pad_6: [u8; 3],
    pub hph_type: u32, // offset=356
    pub headset_jack: snd_soc_jack, // offset=360
    pub button_jack: snd_soc_jack, // offset=480
    pub codec_resource_lock: mutex, // offset=600
    pub intr_ids: *const wcd_mbhc_intr, // offset=624
    pub correct_plug_swch: work_struct, // offset=632
    pub nblock: notifier_block, // offset=664
    pub wcd_mbhc_regs: *mut wcd_mbhc_register, // offset=688
    pub btn_press_compl: completion, // offset=696
    pub deinit_in_progress: bool, // offset=728
    _pad_7: [u8; 3],
    pub mbhc_detection_logic: u32, // offset=732
    pub intr_status: u64, // offset=736
    pub is_hph_ocp_pending: bool, // offset=744
    _pad_8: [u8; 7],
    pub mbhc_fn: *mut wcd_mbhc_fn, // offset=752
    pub force_linein: bool, // offset=760
    _pad_9: [u8; 7],
    pub wcd_usbss_aatc_dev_np: *mut device_node, // offset=768
    pub fsa_aatc_dev_np: *mut device_node, // offset=776
    _pad_10: [u8; 8],
    pub aatc_dev_nb: notifier_block, // offset=792
    pub extdev: *mut extcon_dev, // offset=816
}
unsafe impl Sync for wcd_mbhc {}
const _: [(); 824] = [(); core::mem::size_of::<wcd_mbhc>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd_mbhc>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd_mbhc, mbhc_btn_dwork)];
const _: [(); 88] = [(); core::mem::offset_of!(wcd_mbhc, buttons_pressed)];
const _: [(); 96] = [(); core::mem::offset_of!(wcd_mbhc, mbhc_cfg)];
const _: [(); 104] = [(); core::mem::offset_of!(wcd_mbhc, mbhc_cb)];
const _: [(); 112] = [(); core::mem::offset_of!(wcd_mbhc, hph_status)];
const _: [(); 116] = [(); core::mem::offset_of!(wcd_mbhc, hphlocp_cnt)];
const _: [(); 117] = [(); core::mem::offset_of!(wcd_mbhc, hphrocp_cnt)];
const _: [(); 120] = [(); core::mem::offset_of!(wcd_mbhc, wait_btn_press)];
const _: [(); 144] = [(); core::mem::offset_of!(wcd_mbhc, is_btn_press)];
const _: [(); 145] = [(); core::mem::offset_of!(wcd_mbhc, current_plug)];
const _: [(); 146] = [(); core::mem::offset_of!(wcd_mbhc, in_swch_irq_handler)];
const _: [(); 147] = [(); core::mem::offset_of!(wcd_mbhc, hphl_swh)];
const _: [(); 148] = [(); core::mem::offset_of!(wcd_mbhc, gnd_swh)];
const _: [(); 152] = [(); core::mem::offset_of!(wcd_mbhc, hs_thr)];
const _: [(); 156] = [(); core::mem::offset_of!(wcd_mbhc, hph_thr)];
const _: [(); 160] = [(); core::mem::offset_of!(wcd_mbhc, micb_mv)];
const _: [(); 164] = [(); core::mem::offset_of!(wcd_mbhc, swap_thr)];
const _: [(); 168] = [(); core::mem::offset_of!(wcd_mbhc, moist_vref)];
const _: [(); 172] = [(); core::mem::offset_of!(wcd_mbhc, moist_iref)];
const _: [(); 176] = [(); core::mem::offset_of!(wcd_mbhc, moist_rref)];
const _: [(); 180] = [(); core::mem::offset_of!(wcd_mbhc, hphl_cross_conn_thr)];
const _: [(); 184] = [(); core::mem::offset_of!(wcd_mbhc, hphr_cross_conn_thr)];
const _: [(); 190] = [(); core::mem::offset_of!(wcd_mbhc, hs_detect_work_stop)];
const _: [(); 191] = [(); core::mem::offset_of!(wcd_mbhc, micbias_enable)];
const _: [(); 192] = [(); core::mem::offset_of!(wcd_mbhc, btn_press_intr)];
const _: [(); 193] = [(); core::mem::offset_of!(wcd_mbhc, is_hs_recording)];
const _: [(); 194] = [(); core::mem::offset_of!(wcd_mbhc, is_extn_cable)];
const _: [(); 196] = [(); core::mem::offset_of!(wcd_mbhc, is_btn_already_regd)];
const _: [(); 197] = [(); core::mem::offset_of!(wcd_mbhc, extn_cable_hph_rem)];
const _: [(); 200] = [(); core::mem::offset_of!(wcd_mbhc, component)];
const _: [(); 208] = [(); core::mem::offset_of!(wcd_mbhc, mbhc_firmware_dwork)];
const _: [(); 296] = [(); core::mem::offset_of!(wcd_mbhc, mbhc_fw)];
const _: [(); 304] = [(); core::mem::offset_of!(wcd_mbhc, mbhc_cal)];
const _: [(); 312] = [(); core::mem::offset_of!(wcd_mbhc, hph_pa_dac_state)];
const _: [(); 320] = [(); core::mem::offset_of!(wcd_mbhc, hph_anc_state)];
const _: [(); 328] = [(); core::mem::offset_of!(wcd_mbhc, event_state)];
const _: [(); 336] = [(); core::mem::offset_of!(wcd_mbhc, jiffies_atreport)];
const _: [(); 344] = [(); core::mem::offset_of!(wcd_mbhc, zl)];
const _: [(); 348] = [(); core::mem::offset_of!(wcd_mbhc, zr)];
const _: [(); 352] = [(); core::mem::offset_of!(wcd_mbhc, impedance_detect)];
const _: [(); 356] = [(); core::mem::offset_of!(wcd_mbhc, hph_type)];
const _: [(); 360] = [(); core::mem::offset_of!(wcd_mbhc, headset_jack)];
const _: [(); 480] = [(); core::mem::offset_of!(wcd_mbhc, button_jack)];
const _: [(); 600] = [(); core::mem::offset_of!(wcd_mbhc, codec_resource_lock)];
const _: [(); 624] = [(); core::mem::offset_of!(wcd_mbhc, intr_ids)];
const _: [(); 632] = [(); core::mem::offset_of!(wcd_mbhc, correct_plug_swch)];
const _: [(); 664] = [(); core::mem::offset_of!(wcd_mbhc, nblock)];
const _: [(); 688] = [(); core::mem::offset_of!(wcd_mbhc, wcd_mbhc_regs)];
const _: [(); 696] = [(); core::mem::offset_of!(wcd_mbhc, btn_press_compl)];
const _: [(); 728] = [(); core::mem::offset_of!(wcd_mbhc, deinit_in_progress)];
const _: [(); 732] = [(); core::mem::offset_of!(wcd_mbhc, mbhc_detection_logic)];
const _: [(); 736] = [(); core::mem::offset_of!(wcd_mbhc, intr_status)];
const _: [(); 744] = [(); core::mem::offset_of!(wcd_mbhc, is_hph_ocp_pending)];
const _: [(); 752] = [(); core::mem::offset_of!(wcd_mbhc, mbhc_fn)];
const _: [(); 760] = [(); core::mem::offset_of!(wcd_mbhc, force_linein)];
const _: [(); 768] = [(); core::mem::offset_of!(wcd_mbhc, wcd_usbss_aatc_dev_np)];
const _: [(); 776] = [(); core::mem::offset_of!(wcd_mbhc, fsa_aatc_dev_np)];
const _: [(); 792] = [(); core::mem::offset_of!(wcd_mbhc, aatc_dev_nb)];
const _: [(); 816] = [(); core::mem::offset_of!(wcd_mbhc, extdev)];

// kernel-abi | clang sizeof=34 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct wcd_mbhc_btn_detect_cfg {
    _pad_0: [u8; 13],
    pub num_btn: u8, // offset=13
    _pad_1: [u8; 14],
    pub _v_btn_low: [i16; 0], // offset=28
    _pad_2: [u8; 6],
}
unsafe impl Sync for wcd_mbhc_btn_detect_cfg {}
const _: [(); 34] = [(); core::mem::size_of::<wcd_mbhc_btn_detect_cfg>()];
const _: [(); 1] = [(); core::mem::align_of::<wcd_mbhc_btn_detect_cfg>()];
const _: [(); 13] = [(); core::mem::offset_of!(wcd_mbhc_btn_detect_cfg, num_btn)];
const _: [(); 28] = [(); core::mem::offset_of!(wcd_mbhc_btn_detect_cfg, _v_btn_low)];

// kernel-abi | clang sizeof=360 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd_mbhc_cb {
    pub update_cross_conn_thr: Option<unsafe extern "C" fn(*mut wcd_mbhc)>, // offset=0
    pub mbhc_surge_ctl: Option<unsafe extern "C" fn(*mut wcd_mbhc, bool)>, // offset=8
    pub mbhc_comp_autozero_control: Option<unsafe extern "C" fn(*mut wcd_mbhc, bool)>, // offset=16
    pub get_micbias_val: Option<unsafe extern "C" fn(*mut wcd_mbhc, *mut i32)>, // offset=24
    pub bcs_enable: Option<unsafe extern "C" fn(*mut wcd_mbhc, bool)>, // offset=32
    pub enable_mb_source: Option<unsafe extern "C" fn(*mut wcd_mbhc, bool) -> i32>, // offset=40
    pub trim_btn_reg: Option<unsafe extern "C" fn(*mut snd_soc_component)>, // offset=48
    pub compute_impedance: Option<unsafe extern "C" fn(*mut wcd_mbhc, *mut u32, *mut u32)>, // offset=56
    pub set_micbias_value: Option<unsafe extern "C" fn(*mut snd_soc_component)>, // offset=64
    pub set_auto_zeroing: Option<unsafe extern "C" fn(*mut snd_soc_component, bool)>, // offset=72
    pub get_hwdep_fw_cal: Option<unsafe extern "C" fn(*mut wcd_mbhc, u32) -> *mut firmware_cal>, // offset=80
    pub set_cap_mode: Option<unsafe extern "C" fn(*mut snd_soc_component, bool, bool)>, // offset=88
    pub register_notifier: Option<unsafe extern "C" fn(*mut wcd_mbhc, *mut notifier_block, bool) -> i32>, // offset=96
    pub request_irq: Option<unsafe extern "C" fn(*mut snd_soc_component, i32, Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, *const u8, *mut core::ffi::c_void) -> i32>, // offset=104
    pub irq_control: Option<unsafe extern "C" fn(*mut snd_soc_component, i32, bool)>, // offset=112
    pub free_irq: Option<unsafe extern "C" fn(*mut snd_soc_component, i32, *mut core::ffi::c_void) -> i32>, // offset=120
    pub clk_setup: Option<unsafe extern "C" fn(*mut snd_soc_component, bool)>, // offset=128
    pub map_btn_code_to_num: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=136
    pub lock_sleep: Option<unsafe extern "C" fn(*mut wcd_mbhc, bool) -> bool>, // offset=144
    pub micbias_enable_status: Option<unsafe extern "C" fn(*mut wcd_mbhc, i32) -> bool>, // offset=152
    pub mbhc_bias: Option<unsafe extern "C" fn(*mut snd_soc_component, bool)>, // offset=160
    pub mbhc_common_micb_ctrl: Option<unsafe extern "C" fn(*mut snd_soc_component, i32, bool)>, // offset=168
    pub micb_internal: Option<unsafe extern "C" fn(*mut snd_soc_component, i32, bool)>, // offset=176
    pub hph_pa_on_status: Option<unsafe extern "C" fn(*mut snd_soc_component) -> bool>, // offset=184
    pub set_btn_thr: Option<unsafe extern "C" fn(*mut snd_soc_component, *mut i16, *mut i16, i32, bool)>, // offset=192
    pub hph_pull_up_control: Option<unsafe extern "C" fn(*mut snd_soc_component, i32)>, // offset=200
    pub mbhc_micbias_control: Option<unsafe extern "C" fn(*mut snd_soc_component, i32, i32) -> i32>, // offset=208
    pub mbhc_micb_ramp_control: Option<unsafe extern "C" fn(*mut snd_soc_component, bool)>, // offset=216
    pub skip_imped_detect: Option<unsafe extern "C" fn(*mut snd_soc_component)>, // offset=224
    _pad_0: [u8; 8],
    pub mbhc_micb_ctrl_thr_mic: Option<unsafe extern "C" fn(*mut snd_soc_component, i32, bool) -> i32>, // offset=240
    pub mbhc_gnd_det_ctrl: Option<unsafe extern "C" fn(*mut snd_soc_component, bool)>, // offset=248
    pub hph_pull_down_ctrl: Option<unsafe extern "C" fn(*mut snd_soc_component, bool)>, // offset=256
    pub mbhc_moisture_config: Option<unsafe extern "C" fn(*mut wcd_mbhc)>, // offset=264
    pub hph_register_recovery: Option<unsafe extern "C" fn(*mut wcd_mbhc) -> bool>, // offset=272
    pub update_anc_state: Option<unsafe extern "C" fn(*mut snd_soc_component, bool, i32)>, // offset=280
    pub is_anc_on: Option<unsafe extern "C" fn(*mut wcd_mbhc) -> bool>, // offset=288
    pub hph_pull_up_control_v2: Option<unsafe extern "C" fn(*mut snd_soc_component, i32)>, // offset=296
    pub mbhc_get_moisture_status: Option<unsafe extern "C" fn(*mut wcd_mbhc) -> bool>, // offset=304
    pub mbhc_moisture_polling_ctrl: Option<unsafe extern "C" fn(*mut wcd_mbhc, bool)>, // offset=312
    pub mbhc_moisture_detect_en: Option<unsafe extern "C" fn(*mut wcd_mbhc, bool)>, // offset=320
    pub surge_reset_routine: Option<unsafe extern "C" fn(*mut wcd_mbhc)>, // offset=328
    pub zdet_leakage_resistance: Option<unsafe extern "C" fn(*mut wcd_mbhc, bool)>, // offset=336
    pub mbhc_button_debounce_set: Option<unsafe extern "C" fn(*mut snd_soc_component)>, // offset=344
    pub mbhc_force_micbias_disable: Option<unsafe extern "C" fn(*mut snd_soc_component, i32) -> i32>, // offset=352
}
unsafe impl Sync for wcd_mbhc_cb {}
const _: [(); 360] = [(); core::mem::size_of::<wcd_mbhc_cb>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd_mbhc_cb>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd_mbhc_cb, update_cross_conn_thr)];
const _: [(); 8] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_surge_ctl)];
const _: [(); 16] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_comp_autozero_control)];
const _: [(); 24] = [(); core::mem::offset_of!(wcd_mbhc_cb, get_micbias_val)];
const _: [(); 32] = [(); core::mem::offset_of!(wcd_mbhc_cb, bcs_enable)];
const _: [(); 40] = [(); core::mem::offset_of!(wcd_mbhc_cb, enable_mb_source)];
const _: [(); 48] = [(); core::mem::offset_of!(wcd_mbhc_cb, trim_btn_reg)];
const _: [(); 56] = [(); core::mem::offset_of!(wcd_mbhc_cb, compute_impedance)];
const _: [(); 64] = [(); core::mem::offset_of!(wcd_mbhc_cb, set_micbias_value)];
const _: [(); 72] = [(); core::mem::offset_of!(wcd_mbhc_cb, set_auto_zeroing)];
const _: [(); 80] = [(); core::mem::offset_of!(wcd_mbhc_cb, get_hwdep_fw_cal)];
const _: [(); 88] = [(); core::mem::offset_of!(wcd_mbhc_cb, set_cap_mode)];
const _: [(); 96] = [(); core::mem::offset_of!(wcd_mbhc_cb, register_notifier)];
const _: [(); 104] = [(); core::mem::offset_of!(wcd_mbhc_cb, request_irq)];
const _: [(); 112] = [(); core::mem::offset_of!(wcd_mbhc_cb, irq_control)];
const _: [(); 120] = [(); core::mem::offset_of!(wcd_mbhc_cb, free_irq)];
const _: [(); 128] = [(); core::mem::offset_of!(wcd_mbhc_cb, clk_setup)];
const _: [(); 136] = [(); core::mem::offset_of!(wcd_mbhc_cb, map_btn_code_to_num)];
const _: [(); 144] = [(); core::mem::offset_of!(wcd_mbhc_cb, lock_sleep)];
const _: [(); 152] = [(); core::mem::offset_of!(wcd_mbhc_cb, micbias_enable_status)];
const _: [(); 160] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_bias)];
const _: [(); 168] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_common_micb_ctrl)];
const _: [(); 176] = [(); core::mem::offset_of!(wcd_mbhc_cb, micb_internal)];
const _: [(); 184] = [(); core::mem::offset_of!(wcd_mbhc_cb, hph_pa_on_status)];
const _: [(); 192] = [(); core::mem::offset_of!(wcd_mbhc_cb, set_btn_thr)];
const _: [(); 200] = [(); core::mem::offset_of!(wcd_mbhc_cb, hph_pull_up_control)];
const _: [(); 208] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_micbias_control)];
const _: [(); 216] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_micb_ramp_control)];
const _: [(); 224] = [(); core::mem::offset_of!(wcd_mbhc_cb, skip_imped_detect)];
const _: [(); 240] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_micb_ctrl_thr_mic)];
const _: [(); 248] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_gnd_det_ctrl)];
const _: [(); 256] = [(); core::mem::offset_of!(wcd_mbhc_cb, hph_pull_down_ctrl)];
const _: [(); 264] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_moisture_config)];
const _: [(); 272] = [(); core::mem::offset_of!(wcd_mbhc_cb, hph_register_recovery)];
const _: [(); 280] = [(); core::mem::offset_of!(wcd_mbhc_cb, update_anc_state)];
const _: [(); 288] = [(); core::mem::offset_of!(wcd_mbhc_cb, is_anc_on)];
const _: [(); 296] = [(); core::mem::offset_of!(wcd_mbhc_cb, hph_pull_up_control_v2)];
const _: [(); 304] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_get_moisture_status)];
const _: [(); 312] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_moisture_polling_ctrl)];
const _: [(); 320] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_moisture_detect_en)];
const _: [(); 328] = [(); core::mem::offset_of!(wcd_mbhc_cb, surge_reset_routine)];
const _: [(); 336] = [(); core::mem::offset_of!(wcd_mbhc_cb, zdet_leakage_resistance)];
const _: [(); 344] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_button_debounce_set)];
const _: [(); 352] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_force_micbias_disable)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd_mbhc_config {
    pub read_fw_bin: bool, // offset=0
    _pad_0: [u8; 7],
    pub calibration: *mut core::ffi::c_void, // offset=8
    pub detect_extn_cable: bool, // offset=16
    _pad_1: [u8; 7],
    pub swap_gnd_mic: Option<unsafe extern "C" fn(*mut snd_soc_component, bool) -> bool>, // offset=24
    pub hs_ext_micbias: bool, // offset=32
    pub gnd_det_en: bool, // offset=33
    _pad_2: [u8; 2],
    pub key_code: [i32; 8], // offset=36
    pub linein_th: u32, // offset=68
    pub moisture_en: bool, // offset=72
    _pad_3: [u8; 3],
    pub mbhc_micbias: i32, // offset=76
    pub anc_micbias: i32, // offset=80
    pub enable_anc_mic_detect: bool, // offset=84
    _pad_4: [u8; 3],
    pub enable_usbc_analog: u32, // offset=88
    pub moisture_duty_cycle_en: bool, // offset=92
    _pad_5: [u8; 3],
    pub uart_audio_switch_gpio: i32, // offset=96
    _pad_6: [u8; 4],
    pub uart_audio_switch_gpio_p: *mut device_node, // offset=104
    pub flip_switch: bool, // offset=112
    _pad_7: [u8; 7],
}
unsafe impl Sync for wcd_mbhc_config {}
const _: [(); 120] = [(); core::mem::size_of::<wcd_mbhc_config>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd_mbhc_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd_mbhc_config, read_fw_bin)];
const _: [(); 8] = [(); core::mem::offset_of!(wcd_mbhc_config, calibration)];
const _: [(); 16] = [(); core::mem::offset_of!(wcd_mbhc_config, detect_extn_cable)];
const _: [(); 24] = [(); core::mem::offset_of!(wcd_mbhc_config, swap_gnd_mic)];
const _: [(); 32] = [(); core::mem::offset_of!(wcd_mbhc_config, hs_ext_micbias)];
const _: [(); 33] = [(); core::mem::offset_of!(wcd_mbhc_config, gnd_det_en)];
const _: [(); 36] = [(); core::mem::offset_of!(wcd_mbhc_config, key_code)];
const _: [(); 68] = [(); core::mem::offset_of!(wcd_mbhc_config, linein_th)];
const _: [(); 72] = [(); core::mem::offset_of!(wcd_mbhc_config, moisture_en)];
const _: [(); 76] = [(); core::mem::offset_of!(wcd_mbhc_config, mbhc_micbias)];
const _: [(); 80] = [(); core::mem::offset_of!(wcd_mbhc_config, anc_micbias)];
const _: [(); 84] = [(); core::mem::offset_of!(wcd_mbhc_config, enable_anc_mic_detect)];
const _: [(); 88] = [(); core::mem::offset_of!(wcd_mbhc_config, enable_usbc_analog)];
const _: [(); 92] = [(); core::mem::offset_of!(wcd_mbhc_config, moisture_duty_cycle_en)];
const _: [(); 96] = [(); core::mem::offset_of!(wcd_mbhc_config, uart_audio_switch_gpio)];
const _: [(); 104] = [(); core::mem::offset_of!(wcd_mbhc_config, uart_audio_switch_gpio_p)];
const _: [(); 112] = [(); core::mem::offset_of!(wcd_mbhc_config, flip_switch)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd_mbhc_fn {
    pub wcd_mbhc_hs_ins_irq: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, // offset=0
    pub wcd_mbhc_hs_rem_irq: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, // offset=8
    pub wcd_mbhc_detect_plug_type: Option<unsafe extern "C" fn(*mut wcd_mbhc)>, // offset=16
    pub wcd_mbhc_detect_anc_plug_type: Option<unsafe extern "C" fn(*mut wcd_mbhc) -> bool>, // offset=24
    pub wcd_cancel_hs_detect_plug: Option<unsafe extern "C" fn(*mut wcd_mbhc, *mut work_struct)>, // offset=32
}
unsafe impl Sync for wcd_mbhc_fn {}
const _: [(); 40] = [(); core::mem::size_of::<wcd_mbhc_fn>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd_mbhc_fn>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd_mbhc_fn, wcd_mbhc_hs_ins_irq)];
const _: [(); 8] = [(); core::mem::offset_of!(wcd_mbhc_fn, wcd_mbhc_hs_rem_irq)];
const _: [(); 16] = [(); core::mem::offset_of!(wcd_mbhc_fn, wcd_mbhc_detect_plug_type)];
const _: [(); 24] = [(); core::mem::offset_of!(wcd_mbhc_fn, wcd_mbhc_detect_anc_plug_type)];
const _: [(); 32] = [(); core::mem::offset_of!(wcd_mbhc_fn, wcd_cancel_hs_detect_plug)];

// kernel-abi | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct wcd_mbhc_general_cfg {
    _pad_0: [u8; 16],
}
unsafe impl Sync for wcd_mbhc_general_cfg {}
const _: [(); 16] = [(); core::mem::size_of::<wcd_mbhc_general_cfg>()];
const _: [(); 1] = [(); core::mem::align_of::<wcd_mbhc_general_cfg>()];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd_mbhc_intr {
    pub mbhc_sw_intr: i32, // offset=0
    pub mbhc_btn_press_intr: i32, // offset=4
    pub mbhc_btn_release_intr: i32, // offset=8
    pub mbhc_hs_ins_intr: i32, // offset=12
    pub mbhc_hs_rem_intr: i32, // offset=16
    pub hph_left_ocp: i32, // offset=20
    pub hph_right_ocp: i32, // offset=24
}
unsafe impl Sync for wcd_mbhc_intr {}
const _: [(); 28] = [(); core::mem::size_of::<wcd_mbhc_intr>()];
const _: [(); 4] = [(); core::mem::align_of::<wcd_mbhc_intr>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd_mbhc_intr, mbhc_sw_intr)];
const _: [(); 4] = [(); core::mem::offset_of!(wcd_mbhc_intr, mbhc_btn_press_intr)];
const _: [(); 8] = [(); core::mem::offset_of!(wcd_mbhc_intr, mbhc_btn_release_intr)];
const _: [(); 12] = [(); core::mem::offset_of!(wcd_mbhc_intr, mbhc_hs_ins_intr)];
const _: [(); 16] = [(); core::mem::offset_of!(wcd_mbhc_intr, mbhc_hs_rem_intr)];
const _: [(); 20] = [(); core::mem::offset_of!(wcd_mbhc_intr, hph_left_ocp)];
const _: [(); 24] = [(); core::mem::offset_of!(wcd_mbhc_intr, hph_right_ocp)];

// kernel-abi | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct wcd_mbhc_plug_detect_cfg {
    _pad_0: [u8; 20],
}
unsafe impl Sync for wcd_mbhc_plug_detect_cfg {}
const _: [(); 20] = [(); core::mem::size_of::<wcd_mbhc_plug_detect_cfg>()];
const _: [(); 1] = [(); core::mem::align_of::<wcd_mbhc_plug_detect_cfg>()];

// kernel-abi | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct wcd_mbhc_plug_type_cfg {
    _pad_0: [u8; 12],
    pub v_hs_max: i16, // offset=12
    _pad_1: [u8; 2],
}
unsafe impl Sync for wcd_mbhc_plug_type_cfg {}
const _: [(); 16] = [(); core::mem::size_of::<wcd_mbhc_plug_type_cfg>()];
const _: [(); 1] = [(); core::mem::align_of::<wcd_mbhc_plug_type_cfg>()];
const _: [(); 12] = [(); core::mem::offset_of!(wcd_mbhc_plug_type_cfg, v_hs_max)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wcd_mbhc_register {
    _pad_0: [u8; 8],
    pub reg: i32, // offset=8
    pub mask: u8, // offset=12
    pub offset: u8, // offset=13
    _pad_1: [u8; 2],
}
unsafe impl Sync for wcd_mbhc_register {}
const _: [(); 16] = [(); core::mem::size_of::<wcd_mbhc_register>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd_mbhc_register>()];
const _: [(); 8] = [(); core::mem::offset_of!(wcd_mbhc_register, reg)];
const _: [(); 12] = [(); core::mem::offset_of!(wcd_mbhc_register, mask)];
const _: [(); 13] = [(); core::mem::offset_of!(wcd_mbhc_register, offset)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct work_struct {
    pub data: atomic64_t, // offset=0
    pub entry: list_head, // offset=8
    pub func: Option<unsafe extern "C" fn(*mut work_struct)>, // offset=24
}
unsafe impl Sync for work_struct {}
const _: [(); 32] = [(); core::mem::size_of::<work_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<work_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(work_struct, data)];
const _: [(); 8] = [(); core::mem::offset_of!(work_struct, entry)];
const _: [(); 24] = [(); core::mem::offset_of!(work_struct, func)];

