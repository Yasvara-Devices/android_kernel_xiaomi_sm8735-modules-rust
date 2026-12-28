// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum backend_id
pub const SLIM: u32 = 1 as u32;
pub const CODEC_DMA: u32 = 2 as u32;

// enum dev_pm_qos_req_type
pub const DEV_PM_QOS_RESUME_LATENCY: u32 = 1 as u32;
pub const DEV_PM_QOS_LATENCY_TOLERANCE: u32 = 2 as u32;
pub const DEV_PM_QOS_MIN_FREQUENCY: u32 = 3 as u32;
pub const DEV_PM_QOS_MAX_FREQUENCY: u32 = 4 as u32;
pub const DEV_PM_QOS_FLAGS: u32 = 5 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_sun_c_129_1_
pub const WCD937X_DEV_INDEX: u32 = 0 as u32;
pub const WCD939X_DEV_INDEX: u32 = 1 as u32;
pub const WCD9378_DEV_INDEX: u32 = 2 as u32;

// enum fsa_function
pub const FSA_MIC_GND_SWAP: u32 = 0 as u32;
pub const FSA_USBC_ORIENTATION_CC1: u32 = 1 as u32;
pub const FSA_USBC_ORIENTATION_CC2: u32 = 2 as u32;
pub const FSA_USBC_DISPLAYPORT_DISCONNECTED: u32 = 3 as u32;
pub const FSA_USBC_SBU_LPD_SENSE: u32 = 4 as u32;
pub const FSA_USBC_SBU_LPD_ISOLATE: u32 = 5 as u32;
pub const FSA_EVENT_MAX: u32 = 6 as u32;

// enum snd_card_status_t
pub const SND_CARD_STATUS_OFFLINE: u32 = 0 as u32;
pub const SND_CARD_STATUS_ONLINE: u32 = 1 as u32;

// enum snd_soc_dapm_type
pub const snd_soc_dapm_input: u32 = 0 as u32;
pub const snd_soc_dapm_output: u32 = 1 as u32;
pub const snd_soc_dapm_mux: u32 = 2 as u32;
pub const snd_soc_dapm_mux_named_ctl: u32 = 3 as u32;
pub const snd_soc_dapm_demux: u32 = 4 as u32;
pub const snd_soc_dapm_mixer: u32 = 5 as u32;
pub const snd_soc_dapm_mixer_named_ctl: u32 = 6 as u32;
pub const snd_soc_dapm_pga: u32 = 7 as u32;
pub const snd_soc_dapm_out_drv: u32 = 8 as u32;
pub const snd_soc_dapm_adc: u32 = 9 as u32;
pub const snd_soc_dapm_dac: u32 = 10 as u32;
pub const snd_soc_dapm_micbias: u32 = 11 as u32;
pub const snd_soc_dapm_mic: u32 = 12 as u32;
pub const snd_soc_dapm_hp: u32 = 13 as u32;
pub const snd_soc_dapm_spk: u32 = 14 as u32;
pub const snd_soc_dapm_line: u32 = 15 as u32;
pub const snd_soc_dapm_switch: u32 = 16 as u32;
pub const snd_soc_dapm_vmid: u32 = 17 as u32;
pub const snd_soc_dapm_pre: u32 = 18 as u32;
pub const snd_soc_dapm_post: u32 = 19 as u32;
pub const snd_soc_dapm_supply: u32 = 20 as u32;
pub const snd_soc_dapm_pinctrl: u32 = 21 as u32;
pub const snd_soc_dapm_regulator_supply: u32 = 22 as u32;
pub const snd_soc_dapm_clock_supply: u32 = 23 as u32;
pub const snd_soc_dapm_aif_in: u32 = 24 as u32;
pub const snd_soc_dapm_aif_out: u32 = 25 as u32;
pub const snd_soc_dapm_siggen: u32 = 26 as u32;
pub const snd_soc_dapm_sink: u32 = 27 as u32;
pub const snd_soc_dapm_dai_in: u32 = 28 as u32;
pub const snd_soc_dapm_dai_out: u32 = 29 as u32;
pub const snd_soc_dapm_dai_link: u32 = 30 as u32;
pub const snd_soc_dapm_kcontrol: u32 = 31 as u32;
pub const snd_soc_dapm_buffer: u32 = 32 as u32;
pub const snd_soc_dapm_scheduler: u32 = 33 as u32;
pub const snd_soc_dapm_effect: u32 = 34 as u32;
pub const snd_soc_dapm_src: u32 = 35 as u32;
pub const snd_soc_dapm_asrc: u32 = 36 as u32;
pub const snd_soc_dapm_encoder: u32 = 37 as u32;
pub const snd_soc_dapm_decoder: u32 = 38 as u32;
pub const SND_SOC_DAPM_TYPE_COUNT: u32 = 39 as u32;

// enum snd_soc_dpcm_trigger
pub const SND_SOC_DPCM_TRIGGER_PRE: u32 = 0 as u32;
pub const SND_SOC_DPCM_TRIGGER_POST: u32 = 1 as u32;

// enum subset_part_type
pub const PART_UNKNOWN: u32 = 0 as u32;
pub const PART_GPU: u32 = 1 as u32;
pub const PART_VIDEO: u32 = 2 as u32;
pub const PART_CAMERA: u32 = 3 as u32;
pub const PART_DISPLAY: u32 = 4 as u32;
pub const PART_AUDIO: u32 = 5 as u32;
pub const PART_MODEM: u32 = 6 as u32;
pub const PART_WLAN: u32 = 7 as u32;
pub const PART_COMP: u32 = 8 as u32;
pub const PART_SENSORS: u32 = 9 as u32;
pub const PART_NPU: u32 = 10 as u32;
pub const PART_SPSS: u32 = 11 as u32;
pub const PART_NAV: u32 = 12 as u32;
pub const PART_COMP1: u32 = 13 as u32;
pub const PART_DISPLAY1: u32 = 14 as u32;
pub const PART_NSP: u32 = 15 as u32;
pub const PART_EVA: u32 = 16 as u32;
pub const PART_PCIE: u32 = 17 as u32;
pub const PART_CPU: u32 = 18 as u32;
pub const PART_DDR: u32 = 19 as u32;
pub const PART_SLC: u32 = 20 as u32;
pub const NUM_PARTS_MAX: u32 = 21 as u32;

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

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0581ca078066 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0581ca078066 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0581ca078066>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0581ca078066>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_06ff70515c76 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_06ff70515c76 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_06ff70515c76>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_06ff70515c76>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0bf68b61bfa5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0bf68b61bfa5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0bf68b61bfa5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0bf68b61bfa5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0e63c7d85559 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0e63c7d85559 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0e63c7d85559>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0e63c7d85559>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_10ff5282bd98 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_10ff5282bd98 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_10ff5282bd98>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_10ff5282bd98>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1396483a9a86 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1396483a9a86 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1396483a9a86>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1396483a9a86>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_15f66dab18a8 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_15f66dab18a8 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_15f66dab18a8>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_15f66dab18a8>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_188d63469207 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_188d63469207 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_188d63469207>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_188d63469207>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1e7e980c4e41 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1e7e980c4e41 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1e7e980c4e41>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1e7e980c4e41>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1e84f927716e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1e84f927716e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1e84f927716e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1e84f927716e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1f8ad1dabeda {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1f8ad1dabeda {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1f8ad1dabeda>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1f8ad1dabeda>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1ff64fd42545 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1ff64fd42545 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1ff64fd42545>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1ff64fd42545>()];

// kernel-abi | clang sizeof=1024 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_22061f50012e {
    pub bytes: __anon_rec_4b8cbdca8623,
    pub enumerated: __anon_rec_7eac1c1fad43,
    pub integer: __anon_rec_6006e692aa3f,
    pub _kforge_size_pad: [u8; 1024],
}
unsafe impl Sync for __anon_rec_22061f50012e {}
const _: [(); 1024] = [(); core::mem::size_of::<__anon_rec_22061f50012e>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_22061f50012e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2499f9f69394 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2499f9f69394 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2499f9f69394>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2499f9f69394>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_287e7a2817d4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_287e7a2817d4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_287e7a2817d4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_287e7a2817d4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_298ab417da81 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_298ab417da81 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_298ab417da81>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_298ab417da81>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2e81cf34fde3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2e81cf34fde3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2e81cf34fde3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2e81cf34fde3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_39ff57b423ec {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_39ff57b423ec {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_39ff57b423ec>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_39ff57b423ec>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3c964d4f1a74 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3c964d4f1a74 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3c964d4f1a74>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3c964d4f1a74>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3ef672d4ad4e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3ef672d4ad4e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3ef672d4ad4e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3ef672d4ad4e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4163af6c9516 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4163af6c9516 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4163af6c9516>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4163af6c9516>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_418d688c8a3c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_418d688c8a3c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_418d688c8a3c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_418d688c8a3c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_477e9d317739 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_477e9d317739 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_477e9d317739>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_477e9d317739>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4784fe510614 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4784fe510614 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4784fe510614>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4784fe510614>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_488ad6d6c410 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_488ad6d6c410 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_488ad6d6c410>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_488ad6d6c410>()];

// kernel-abi | clang sizeof=512 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union __anon_rec_4b8cbdca8623 {
    pub data: [u8; 512],
    pub _kforge_size_pad: [u8; 512],
}
unsafe impl Sync for __anon_rec_4b8cbdca8623 {}
const _: [(); 512] = [(); core::mem::size_of::<__anon_rec_4b8cbdca8623>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_4b8cbdca8623>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5184e0928d69 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5184e0928d69 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5184e0928d69>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5184e0928d69>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_528ab95a6cb6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_528ab95a6cb6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_528ab95a6cb6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_528ab95a6cb6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5781d46a4d0e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5781d46a4d0e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5781d46a4d0e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5781d46a4d0e>()];

// kernel-abi | clang sizeof=1024 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_6006e692aa3f {
    pub value: [i64; 128],
    pub _kforge_size_pad: [u8; 1024],
}
unsafe impl Sync for __anon_rec_6006e692aa3f {}
const _: [(); 1024] = [(); core::mem::size_of::<__anon_rec_6006e692aa3f>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_6006e692aa3f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_608d8a11f917 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_608d8a11f917 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_608d8a11f917>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_608d8a11f917>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_62ff5cc0d22c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_62ff5cc0d22c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_62ff5cc0d22c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_62ff5cc0d22c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_659651327433 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_659651327433 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_659651327433>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_659651327433>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6a63b47d2c2d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6a63b47d2c2d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6a63b47d2c2d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6a63b47d2c2d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6a8d6dcab0c3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6a8d6dcab0c3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6a8d6dcab0c3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6a8d6dcab0c3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6cff3f2afa6c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6cff3f2afa6c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6cff3f2afa6c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6cff3f2afa6c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_708503931572 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_708503931572 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_708503931572>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_708503931572>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_745d3560ec2d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_745d3560ec2d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_745d3560ec2d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_745d3560ec2d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_745d3564d504 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_745d3564d504 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_745d3564d504>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_745d3564d504>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_745d356557db {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_745d356557db {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_745d356557db>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_745d356557db>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_745d356940b2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_745d356940b2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_745d356940b2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_745d356940b2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_745d356d2989 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_745d356d2989 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_745d356d2989>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_745d356d2989>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_745d356dac60 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_745d356dac60 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_745d356dac60>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_745d356dac60>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_745d35719537 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_745d35719537 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_745d35719537>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_745d35719537>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_745d35757e0e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_745d35757e0e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_745d35757e0e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_745d35757e0e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_745d357600e5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_745d357600e5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_745d357600e5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_745d357600e5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_745d3579e9bc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_745d3579e9bc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_745d3579e9bc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_745d3579e9bc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_760b8e7eabcb {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_760b8e7eabcb {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_760b8e7eabcb>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_760b8e7eabcb>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7a84e5d49cc7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7a84e5d49cc7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7a84e5d49cc7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7a84e5d49cc7>()];

// kernel-abi | clang sizeof=512 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union __anon_rec_7eac1c1fad43 {
    pub item: [u32; 128],
    pub _kforge_size_pad: [u8; 512],
}
unsafe impl Sync for __anon_rec_7eac1c1fad43 {}
const _: [(); 512] = [(); core::mem::size_of::<__anon_rec_7eac1c1fad43>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_7eac1c1fad43>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8081d98338aa {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8081d98338aa {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8081d98338aa>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8081d98338aa>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_847e66ea57e5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_847e66ea57e5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_847e66ea57e5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_847e66ea57e5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_858aa0875037 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_858aa0875037 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_858aa0875037>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_858aa0875037>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8963d61efe97 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8963d61efe97 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8963d61efe97>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8963d61efe97>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8963d622e76e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8963d622e76e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8963d622e76e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8963d622e76e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8963d6339078 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8963d6339078 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8963d6339078>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8963d6339078>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_898d8f2a61dc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_898d8f2a61dc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_898d8f2a61dc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_898d8f2a61dc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8a81bba7d999 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8a81bba7d999 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8a81bba7d999>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8a81bba7d999>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8bff6086c2ae {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8bff6086c2ae {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8bff6086c2ae>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8bff6086c2ae>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8e96566cb1e3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8e96566cb1e3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8e96566cb1e3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8e96566cb1e3>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_8edb91cd69fe {
    pub val: atomic_t,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_8edb91cd69fe {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_8edb91cd69fe>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_8edb91cd69fe>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_90f67d0a6d5d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_90f67d0a6d5d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_90f67d0a6d5d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_90f67d0a6d5d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9363b9e08d9f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9363b9e08d9f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9363b9e08d9f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9363b9e08d9f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_938d718d3b45 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_938d718d3b45 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_938d718d3b45>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_938d718d3b45>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_998508ddfc2c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_998508ddfc2c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_998508ddfc2c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_998508ddfc2c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9d5d3a9f12b4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9d5d3a9f12b4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9d5d3a9f12b4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9d5d3a9f12b4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9d5d3aa2fb8b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9d5d3aa2fb8b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9d5d3aa2fb8b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9d5d3aa2fb8b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9d5d3aa37e62 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9d5d3aa37e62 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9d5d3aa37e62>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9d5d3aa37e62>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a37e89b8e4d0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a37e89b8e4d0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a37e89b8e4d0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a37e89b8e4d0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a384eb1f00aa {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a384eb1f00aa {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a384eb1f00aa>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a384eb1f00aa>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a48ac2102512 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a48ac2102512 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a48ac2102512>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a48ac2102512>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ad7e6c2c6743 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ad7e6c2c6743 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ad7e6c2c6743>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ad7e6c2c6743>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b263db1f6f7b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b263db1f6f7b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b263db1f6f7b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b263db1f6f7b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b381c0e9e8f7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b381c0e9e8f7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b381c0e9e8f7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b381c0e9e8f7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b4ff65b8abd9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b4ff65b8abd9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b4ff65b8abd9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b4ff65b8abd9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b7965b6c9ff0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b7965b6c9ff0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b7965b6c9ff0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b7965b6c9ff0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b9f680d9353b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b9f680d9353b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b9f680d9353b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b9f680d9353b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bc63bda700f8 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bc63bda700f8 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bc63bda700f8>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bc63bda700f8>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bc8d769966ae {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bc8d769966ae {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bc8d769966ae>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bc8d769966ae>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c1963dae2745 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c1963dae2745 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c1963dae2745>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c1963dae2745>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c2850cb0ace1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c2850cb0ace1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c2850cb0ace1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c2850cb0ace1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c68d5a3a2679 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c68d5a3a2679 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c68d5a3a2679>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c68d5a3a2679>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cc7e8d77867b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cc7e8d77867b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cc7e8d77867b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cc7e8d77867b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cc84f0593e5a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cc84f0593e5a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cc84f0593e5a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cc84f0593e5a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d175aa13abe2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d175aa13abe2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d175aa13abe2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d175aa13abe2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d175aa1c0067 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d175aa1c0067 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d175aa1c0067>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d175aa1c0067>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d281e287d28a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d281e287d28a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d281e287d28a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d281e287d28a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d6967e8a0e5f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d6967e8a0e5f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d6967e8a0e5f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d6967e8a0e5f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_dc81c6137d9d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_dc81c6137d9d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_dc81c6137d9d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_dc81c6137d9d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ddff6b0ae16a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ddff6b0ae16a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ddff6b0ae16a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ddff6b0ae16a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e09660a271f2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e09660a271f2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e09660a271f2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e09660a271f2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e2f68633bf51 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e2f68633bf51 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e2f68633bf51>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e2f68633bf51>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e563c29a2ed2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e563c29a2ed2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e563c29a2ed2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e563c29a2ed2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e58d7bcacd02 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e58d7bcacd02 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e58d7bcacd02>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e58d7bcacd02>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e682b2142bc1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e682b2142bc1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e682b2142bc1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e682b2142bc1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e682b21c8046 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e682b21c8046 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e682b21c8046>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e682b21c8046>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e7ff4d2344fd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e7ff4d2344fd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e7ff4d2344fd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e7ff4d2344fd>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ea9642df8d99 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ea9642df8d99 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ea9642df8d99>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ea9642df8d99>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ecf6686cf221 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ecf6686cf221 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ecf6686cf221>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ecf6686cf221>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ef63a63aee9d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ef63a63aee9d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ef63a63aee9d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ef63a63aee9d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ef8d5e0c5457 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ef8d5e0c5457 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ef8d5e0c5457>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ef8d5e0c5457>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f57e92b14154 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f57e92b14154 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f57e92b14154>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f57e92b14154>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fa75adde0812 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fa75adde0812 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fa75adde0812>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fa75adde0812>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fb81e7ce4d96 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fb81e7ce4d96 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fb81e7ce4d96>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fb81e7ce4d96>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fb99f4c03ebb {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fb99f4c03ebb {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fb99f4c03ebb>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fb99f4c03ebb>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct atomic_t {
    pub counter: i32, // offset=0
}
unsafe impl Sync for atomic_t {}
const _: [(); 4] = [(); core::mem::size_of::<atomic_t>()];
const _: [(); 4] = [(); core::mem::align_of::<atomic_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(atomic_t, counter)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct attribute {
    pub name: *const u8, // offset=0
    pub mode: u16, // offset=8
    _pad_0: [u8; 6],
}
unsafe impl Sync for attribute {}
const _: [(); 16] = [(); core::mem::size_of::<attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(attribute, name)];
const _: [(); 8] = [(); core::mem::offset_of!(attribute, mode)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct chmap_pdata {
    pub id: i32, // offset=0
    pub num_codec_dai: u32, // offset=4
    pub dai: [*mut snd_soc_dai; 8], // offset=8
}
unsafe impl Sync for chmap_pdata {}
const _: [(); 72] = [(); core::mem::size_of::<chmap_pdata>()];
const _: [(); 8] = [(); core::mem::align_of::<chmap_pdata>()];
const _: [(); 0] = [(); core::mem::offset_of!(chmap_pdata, id)];
const _: [(); 4] = [(); core::mem::offset_of!(chmap_pdata, num_codec_dai)];
const _: [(); 8] = [(); core::mem::offset_of!(chmap_pdata, dai)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk_cfg {
    pub clk_id: u32, // offset=0
    pub clk_freq_in_hz: u32, // offset=4
    pub clk_attri: u32, // offset=8
    pub clk_root: u32, // offset=12
}
unsafe impl Sync for clk_cfg {}
const _: [(); 16] = [(); core::mem::size_of::<clk_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<clk_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(clk_cfg, clk_id)];
const _: [(); 4] = [(); core::mem::offset_of!(clk_cfg, clk_freq_in_hz)];
const _: [(); 8] = [(); core::mem::offset_of!(clk_cfg, clk_attri)];
const _: [(); 12] = [(); core::mem::offset_of!(clk_cfg, clk_root)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cpu_topology {
    _pad_0: [u8; 8],
    pub cluster_id: i32, // offset=8
    _pad_1: [u8; 12],
    pub core_sibling: cpumask, // offset=24
    _pad_2: [u8; 16],
}
unsafe impl Sync for cpu_topology {}
const _: [(); 48] = [(); core::mem::size_of::<cpu_topology>()];
const _: [(); 8] = [(); core::mem::align_of::<cpu_topology>()];
const _: [(); 8] = [(); core::mem::offset_of!(cpu_topology, cluster_id)];
const _: [(); 24] = [(); core::mem::offset_of!(cpu_topology, core_sibling)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cpumask {
    pub bits: [u64; 1], // offset=0
}
unsafe impl Sync for cpumask {}
const _: [(); 8] = [(); core::mem::size_of::<cpumask>()];
const _: [(); 8] = [(); core::mem::align_of::<cpumask>()];
const _: [(); 0] = [(); core::mem::offset_of!(cpumask, bits)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dev_pm_ops {
    _pad_0: [u8; 184],
}
unsafe impl Sync for dev_pm_ops {}
const _: [(); 184] = [(); core::mem::size_of::<dev_pm_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_ops>()];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dev_pm_qos_request {
    _pad_0: [u8; 72],
}
unsafe impl Sync for dev_pm_qos_request {}
const _: [(); 72] = [(); core::mem::size_of::<dev_pm_qos_request>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_qos_request>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 104],
    pub driver: *mut device_driver, // offset=104
    _pad_1: [u8; 600],
    pub of_node: *mut device_node, // offset=712
    _pad_2: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 104] = [(); core::mem::offset_of!(device, driver)];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 8],
    pub owner: *mut module, // offset=16
    _pad_1: [u8; 8],
    pub suppress_bind_attrs: bool, // offset=32
    _pad_2: [u8; 7],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_3: [u8; 72],
    pub pm: *const dev_pm_ops, // offset=120
    _pad_4: [u8; 24],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 16] = [(); core::mem::offset_of!(device_driver, owner)];
const _: [(); 32] = [(); core::mem::offset_of!(device_driver, suppress_bind_attrs)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];
const _: [(); 120] = [(); core::mem::offset_of!(device_driver, pm)];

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

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kobj_attribute {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>, // offset=24
}
unsafe impl Sync for kobj_attribute {}
const _: [(); 32] = [(); core::mem::size_of::<kobj_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<kobj_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(kobj_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(kobj_attribute, show)];
const _: [(); 24] = [(); core::mem::offset_of!(kobj_attribute, store)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kobj_type {
    _pad_0: [u8; 8],
    pub sysfs_ops: *const sysfs_ops, // offset=8
    _pad_1: [u8; 32],
}
unsafe impl Sync for kobj_type {}
const _: [(); 48] = [(); core::mem::size_of::<kobj_type>()];
const _: [(); 8] = [(); core::mem::align_of::<kobj_type>()];
const _: [(); 8] = [(); core::mem::offset_of!(kobj_type, sysfs_ops)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kobject {
    _pad_0: [u8; 64],
}
unsafe impl Sync for kobject {}
const _: [(); 64] = [(); core::mem::size_of::<kobject>()];
const _: [(); 8] = [(); core::mem::align_of::<kobject>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct lpass_swr_ear_pa_dep_cfg_t {
    pub ear_pa_enable_pkd_reg_addr: u32, // offset=0
    pub ear_pa_disable_pkd_reg_addr: u32, // offset=4
}
unsafe impl Sync for lpass_swr_ear_pa_dep_cfg_t {}
const _: [(); 8] = [(); core::mem::size_of::<lpass_swr_ear_pa_dep_cfg_t>()];
const _: [(); 1] = [(); core::mem::align_of::<lpass_swr_ear_pa_dep_cfg_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpass_swr_ear_pa_dep_cfg_t, ear_pa_enable_pkd_reg_addr)];
const _: [(); 4] = [(); core::mem::offset_of!(lpass_swr_ear_pa_dep_cfg_t, ear_pa_disable_pkd_reg_addr)];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct lpass_swr_ear_pa_reg_cfg_t {
    pub lpass_cdc_rx0_rx_path_ctl_phy_addr: u32, // offset=0
    pub lpass_wr_fifo_reg_phy_addr: u32, // offset=4
}
unsafe impl Sync for lpass_swr_ear_pa_reg_cfg_t {}
const _: [(); 8] = [(); core::mem::size_of::<lpass_swr_ear_pa_reg_cfg_t>()];
const _: [(); 1] = [(); core::mem::align_of::<lpass_swr_ear_pa_reg_cfg_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpass_swr_ear_pa_reg_cfg_t, lpass_cdc_rx0_rx_path_ctl_phy_addr)];
const _: [(); 4] = [(); core::mem::offset_of!(lpass_swr_ear_pa_reg_cfg_t, lpass_wr_fifo_reg_phy_addr)];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

// module-local | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_asoc_mach_data {
    pub codec_root: *mut snd_info_entry, // offset=0
    pub common_pdata: *mut msm_common_pdata, // offset=8
    pub usbc_en2_gpio: i32, // offset=16
    _pad_0: [u8; 4],
    pub dmic01_gpio_p: *mut device_node, // offset=24
    pub dmic23_gpio_p: *mut device_node, // offset=32
    pub dmic45_gpio_p: *mut device_node, // offset=40
    pub dmic67_gpio_p: *mut device_node, // offset=48
    pub dmic_enable_gpio: *mut device_node, // offset=56
    pub usbc_en2_gpio_p: *mut pinctrl, // offset=64
    pub is_afe_config_done: bool, // offset=72
    _pad_1: [u8; 7],
    pub fsa_handle: *mut device_node, // offset=80
    pub wcd_usbss_handle: *mut device_node, // offset=88
    pub lpass_audio_hw_vote: *mut clk, // offset=96
    pub core_audio_vote_count: i32, // offset=104
    pub wsa_max_devs: u32, // offset=108
    pub wcd_disabled: i32, // offset=112
    _pad_2: [u8; 4],
    pub get_dev_num: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=120
    pub backend_used: i32, // offset=128
    pub upd_config: prm_earpa_hw_intf_config, // offset=132
    pub dedicated_wsa2: bool, // offset=160
    _pad_3: [u8; 3],
    pub wcd_used: i32, // offset=164
}
unsafe impl Sync for msm_asoc_mach_data {}
const _: [(); 168] = [(); core::mem::size_of::<msm_asoc_mach_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_asoc_mach_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_asoc_mach_data, codec_root)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_asoc_mach_data, common_pdata)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_asoc_mach_data, usbc_en2_gpio)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_asoc_mach_data, dmic01_gpio_p)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_asoc_mach_data, dmic23_gpio_p)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_asoc_mach_data, dmic45_gpio_p)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_asoc_mach_data, dmic67_gpio_p)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_asoc_mach_data, dmic_enable_gpio)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_asoc_mach_data, usbc_en2_gpio_p)];
const _: [(); 72] = [(); core::mem::offset_of!(msm_asoc_mach_data, is_afe_config_done)];
const _: [(); 80] = [(); core::mem::offset_of!(msm_asoc_mach_data, fsa_handle)];
const _: [(); 88] = [(); core::mem::offset_of!(msm_asoc_mach_data, wcd_usbss_handle)];
const _: [(); 96] = [(); core::mem::offset_of!(msm_asoc_mach_data, lpass_audio_hw_vote)];
const _: [(); 104] = [(); core::mem::offset_of!(msm_asoc_mach_data, core_audio_vote_count)];
const _: [(); 108] = [(); core::mem::offset_of!(msm_asoc_mach_data, wsa_max_devs)];
const _: [(); 112] = [(); core::mem::offset_of!(msm_asoc_mach_data, wcd_disabled)];
const _: [(); 120] = [(); core::mem::offset_of!(msm_asoc_mach_data, get_dev_num)];
const _: [(); 128] = [(); core::mem::offset_of!(msm_asoc_mach_data, backend_used)];
const _: [(); 132] = [(); core::mem::offset_of!(msm_asoc_mach_data, upd_config)];
const _: [(); 160] = [(); core::mem::offset_of!(msm_asoc_mach_data, dedicated_wsa2)];
const _: [(); 164] = [(); core::mem::offset_of!(msm_asoc_mach_data, wcd_used)];

// module-local | clang sizeof=488 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_common_pdata {
    pub aud_dev_state: *mut u8, // offset=0
    pub aud_dev_kobj: kobject, // offset=8
    pub aud_dev_lock: mutex, // offset=72
    pub num_aud_devs: u32, // offset=96
    _pad_0: [u8; 4],
    pub mi2s_gpio_p: [*mut device_node; 7], // offset=104
    pub lock: [mutex; 7], // offset=160
    pub tdm_max_slots: u32, // offset=328
    pub mi2s_gpio_ref_cnt: [atomic_t; 7], // offset=332
    pub lpass_intf_clk_ref_cnt: [atomic_t; 7], // offset=360
    pub lpass_audio_hw_vote_ref_cnt: atomic_t, // offset=388
    pub lpass_audio_hw_vote: *mut clk, // offset=392
    pub is_audio_hw_vote_required: [u32; 7], // offset=400
    pub tdm_clk_attribute: [u32; 7], // offset=428
    pub mi2s_clk_attribute: [u32; 7], // offset=456
    _pad_1: [u8; 4],
}
unsafe impl Sync for msm_common_pdata {}
const _: [(); 488] = [(); core::mem::size_of::<msm_common_pdata>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_common_pdata>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_common_pdata, aud_dev_state)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_common_pdata, aud_dev_kobj)];
const _: [(); 72] = [(); core::mem::offset_of!(msm_common_pdata, aud_dev_lock)];
const _: [(); 96] = [(); core::mem::offset_of!(msm_common_pdata, num_aud_devs)];
const _: [(); 104] = [(); core::mem::offset_of!(msm_common_pdata, mi2s_gpio_p)];
const _: [(); 160] = [(); core::mem::offset_of!(msm_common_pdata, lock)];
const _: [(); 328] = [(); core::mem::offset_of!(msm_common_pdata, tdm_max_slots)];
const _: [(); 332] = [(); core::mem::offset_of!(msm_common_pdata, mi2s_gpio_ref_cnt)];
const _: [(); 360] = [(); core::mem::offset_of!(msm_common_pdata, lpass_intf_clk_ref_cnt)];
const _: [(); 388] = [(); core::mem::offset_of!(msm_common_pdata, lpass_audio_hw_vote_ref_cnt)];
const _: [(); 392] = [(); core::mem::offset_of!(msm_common_pdata, lpass_audio_hw_vote)];
const _: [(); 400] = [(); core::mem::offset_of!(msm_common_pdata, is_audio_hw_vote_required)];
const _: [(); 428] = [(); core::mem::offset_of!(msm_common_pdata, tdm_clk_attribute)];
const _: [(); 456] = [(); core::mem::offset_of!(msm_common_pdata, mi2s_clk_attribute)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mutex {
    _pad_0: [u8; 24],
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct of_device_id {
    _pad_0: [u8; 64],
    pub compatible: [u8; 128], // offset=64
    pub data: *const core::ffi::c_void, // offset=192
}
unsafe impl Sync for of_device_id {}
const _: [(); 200] = [(); core::mem::size_of::<of_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<of_device_id>()];
const _: [(); 64] = [(); core::mem::offset_of!(of_device_id, compatible)];
const _: [(); 192] = [(); core::mem::offset_of!(of_device_id, data)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl { _opaque: [u8; 0] }
unsafe impl Sync for pinctrl {}

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_device {
    _pad_0: [u8; 16],
    pub dev: device, // offset=16
    _pad_1: [u8; 56],
}
unsafe impl Sync for platform_device {}
const _: [(); 896] = [(); core::mem::size_of::<platform_device>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_device>()];
const _: [(); 16] = [(); core::mem::offset_of!(platform_device, dev)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_driver {
    pub probe: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=0
    pub remove: Option<unsafe extern "C" fn(*mut platform_device)>, // offset=8
    _pad_0: [u8; 24],
    pub driver: device_driver, // offset=40
    _pad_1: [u8; 16],
}
unsafe impl Sync for platform_driver {}
const _: [(); 208] = [(); core::mem::size_of::<platform_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_driver, remove)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_driver, driver)];

// kernel-abi | clang sizeof=12 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct port_params {
    pub si: u16, // offset=0
    pub off1: u8, // offset=2
    pub off2: u8, // offset=3
    pub hstart: u8, // offset=4
    pub hstop: u8, // offset=5
    pub wd_len: u8, // offset=6
    pub bp_mode: u8, // offset=7
    pub bgp_ctrl: u8, // offset=8
    pub lane_ctrl: u8, // offset=9
    pub dir: u8, // offset=10
    pub stream_type: u8, // offset=11
}
unsafe impl Sync for port_params {}
const _: [(); 12] = [(); core::mem::size_of::<port_params>()];
const _: [(); 2] = [(); core::mem::align_of::<port_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(port_params, si)];
const _: [(); 2] = [(); core::mem::offset_of!(port_params, off1)];
const _: [(); 3] = [(); core::mem::offset_of!(port_params, off2)];
const _: [(); 4] = [(); core::mem::offset_of!(port_params, hstart)];
const _: [(); 5] = [(); core::mem::offset_of!(port_params, hstop)];
const _: [(); 6] = [(); core::mem::offset_of!(port_params, wd_len)];
const _: [(); 7] = [(); core::mem::offset_of!(port_params, bp_mode)];
const _: [(); 8] = [(); core::mem::offset_of!(port_params, bgp_ctrl)];
const _: [(); 9] = [(); core::mem::offset_of!(port_params, lane_ctrl)];
const _: [(); 10] = [(); core::mem::offset_of!(port_params, dir)];
const _: [(); 11] = [(); core::mem::offset_of!(port_params, stream_type)];

// kernel-abi | clang sizeof=28 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct prm_earpa_hw_intf_config {
    pub ear_pa_hw_reg_cfg: lpass_swr_ear_pa_reg_cfg_t, // offset=0
    pub ear_pa_pkd_cfg: lpass_swr_ear_pa_dep_cfg_t, // offset=8
    pub ear_pa_pkd_reg_addr: u32, // offset=16
    pub backend_used: *const u8, // offset=20
}
unsafe impl Sync for prm_earpa_hw_intf_config {}
const _: [(); 28] = [(); core::mem::size_of::<prm_earpa_hw_intf_config>()];
const _: [(); 1] = [(); core::mem::align_of::<prm_earpa_hw_intf_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(prm_earpa_hw_intf_config, ear_pa_hw_reg_cfg)];
const _: [(); 8] = [(); core::mem::offset_of!(prm_earpa_hw_intf_config, ear_pa_pkd_cfg)];
const _: [(); 16] = [(); core::mem::offset_of!(prm_earpa_hw_intf_config, ear_pa_pkd_reg_addr)];
const _: [(); 20] = [(); core::mem::offset_of!(prm_earpa_hw_intf_config, backend_used)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct property {
    _pad_0: [u8; 104],
}
unsafe impl Sync for property {}
const _: [(); 104] = [(); core::mem::size_of::<property>()];
const _: [(); 8] = [(); core::mem::align_of::<property>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qspinlock {
    pub val: atomic_t, // offset=0
}
unsafe impl Sync for qspinlock {}
const _: [(); 4] = [(); core::mem::size_of::<qspinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<qspinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(qspinlock, val)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct ratelimit_state {
    pub lock: raw_spinlock, // offset=0
    pub interval: i32, // offset=4
    pub burst: i32, // offset=8
    _pad_0: [u8; 8],
    pub flags: u32, // offset=20
    _pad_1: [u8; 8],
}
unsafe impl Sync for ratelimit_state {}
const _: [(); 32] = [(); core::mem::size_of::<ratelimit_state>()];
const _: [(); 8] = [(); core::mem::align_of::<ratelimit_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(ratelimit_state, lock)];
const _: [(); 4] = [(); core::mem::offset_of!(ratelimit_state, interval)];
const _: [(); 8] = [(); core::mem::offset_of!(ratelimit_state, burst)];
const _: [(); 20] = [(); core::mem::offset_of!(ratelimit_state, flags)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct raw_spinlock {
    pub raw_lock: qspinlock, // offset=0
}
unsafe impl Sync for raw_spinlock {}
const _: [(); 4] = [(); core::mem::size_of::<raw_spinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<raw_spinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(raw_spinlock, raw_lock)];

// kernel-abi | clang sizeof=1520 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_card {
    _pad_0: [u8; 280],
    pub module: *mut module, // offset=280
    _pad_1: [u8; 176],
    pub proc_root: *mut snd_info_entry, // offset=464
    _pad_2: [u8; 1048],
}
unsafe impl Sync for snd_card {}
const _: [(); 1520] = [(); core::mem::size_of::<snd_card>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_card>()];
const _: [(); 280] = [(); core::mem::offset_of!(snd_card, module)];
const _: [(); 464] = [(); core::mem::offset_of!(snd_card, proc_root)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_card_pdata {
    pub snd_card_kobj: kobject, // offset=0
    pub card_status: i32, // offset=64
    _pad_0: [u8; 4],
}
unsafe impl Sync for snd_card_pdata {}
const _: [(); 72] = [(); core::mem::size_of::<snd_card_pdata>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_card_pdata>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_card_pdata, snd_card_kobj)];
const _: [(); 64] = [(); core::mem::offset_of!(snd_card_pdata, card_status)];

// kernel-abi | clang sizeof=272 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_ctl_elem_info {
    _pad_0: [u8; 64],
    pub r#type: i32, // offset=64
    _pad_1: [u8; 4],
    pub count: u32, // offset=72
    _pad_2: [u8; 196],
}
unsafe impl Sync for snd_ctl_elem_info {}
const _: [(); 272] = [(); core::mem::size_of::<snd_ctl_elem_info>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_ctl_elem_info>()];
const _: [(); 64] = [(); core::mem::offset_of!(snd_ctl_elem_info, r#type)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_ctl_elem_info, count)];

// kernel-abi | clang sizeof=1224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_ctl_elem_value {
    _pad_0: [u8; 72],
    pub value: __anon_rec_22061f50012e, // offset=72
    _pad_1: [u8; 128],
}
unsafe impl Sync for snd_ctl_elem_value {}
const _: [(); 1224] = [(); core::mem::size_of::<snd_ctl_elem_value>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_ctl_elem_value>()];
const _: [(); 72] = [(); core::mem::offset_of!(snd_ctl_elem_value, value)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_event_clients { _opaque: [u8; 0] }
unsafe impl Sync for snd_event_clients {}

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_event_ops {
    pub enable: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void) -> i32>, // offset=0
    pub disable: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void)>, // offset=8
}
unsafe impl Sync for snd_event_ops {}
const _: [(); 16] = [(); core::mem::size_of::<snd_event_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_event_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_event_ops, enable)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_event_ops, disable)];

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_info_entry {
    _pad_0: [u8; 8],
    pub mode: u16, // offset=8
    _pad_1: [u8; 134],
}
unsafe impl Sync for snd_info_entry {}
const _: [(); 144] = [(); core::mem::size_of::<snd_info_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_info_entry>()];
const _: [(); 8] = [(); core::mem::offset_of!(snd_info_entry, mode)];

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_kcontrol {
    _pad_0: [u8; 128],
    pub private_data: *mut core::ffi::c_void, // offset=128
    _pad_1: [u8; 8],
}
unsafe impl Sync for snd_kcontrol {}
const _: [(); 144] = [(); core::mem::size_of::<snd_kcontrol>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_kcontrol>()];
const _: [(); 128] = [(); core::mem::offset_of!(snd_kcontrol, private_data)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_kcontrol_new {
    pub iface: i32, // offset=0
    _pad_0: [u8; 12],
    pub name: *const u8, // offset=16
    _pad_1: [u8; 4],
    pub access: u32, // offset=28
    _pad_2: [u8; 8],
    pub info: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_info) -> i32>, // offset=40
    pub get: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>, // offset=48
    pub put: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>, // offset=56
    _pad_3: [u8; 8],
    pub private_value: u64, // offset=72
}
unsafe impl Sync for snd_kcontrol_new {}
const _: [(); 80] = [(); core::mem::size_of::<snd_kcontrol_new>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_kcontrol_new>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_kcontrol_new, iface)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_kcontrol_new, name)];
const _: [(); 28] = [(); core::mem::offset_of!(snd_kcontrol_new, access)];
const _: [(); 40] = [(); core::mem::offset_of!(snd_kcontrol_new, info)];
const _: [(); 48] = [(); core::mem::offset_of!(snd_kcontrol_new, get)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_kcontrol_new, put)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_kcontrol_new, private_value)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_pcm_hardware {
    pub info: u32, // offset=0
    _pad_0: [u8; 36],
    pub buffer_bytes_max: u64, // offset=40
    pub period_bytes_min: u64, // offset=48
    pub period_bytes_max: u64, // offset=56
    pub periods_min: u32, // offset=64
    pub periods_max: u32, // offset=68
    _pad_1: [u8; 8],
}
unsafe impl Sync for snd_pcm_hardware {}
const _: [(); 80] = [(); core::mem::size_of::<snd_pcm_hardware>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_pcm_hardware>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_pcm_hardware, info)];
const _: [(); 40] = [(); core::mem::offset_of!(snd_pcm_hardware, buffer_bytes_max)];
const _: [(); 48] = [(); core::mem::offset_of!(snd_pcm_hardware, period_bytes_min)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_pcm_hardware, period_bytes_max)];
const _: [(); 64] = [(); core::mem::offset_of!(snd_pcm_hardware, periods_min)];
const _: [(); 68] = [(); core::mem::offset_of!(snd_pcm_hardware, periods_max)];

// kernel-abi | clang sizeof=608 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_pcm_hw_params {
    _pad_0: [u8; 608],
}
unsafe impl Sync for snd_pcm_hw_params {}
const _: [(); 608] = [(); core::mem::size_of::<snd_pcm_hw_params>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_pcm_hw_params>()];

// kernel-abi | clang sizeof=840 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_pcm_runtime {
    _pad_0: [u8; 108],
    pub rate: u32, // offset=108
    _pad_1: [u8; 728],
}
unsafe impl Sync for snd_pcm_runtime {}
const _: [(); 840] = [(); core::mem::size_of::<snd_pcm_runtime>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_pcm_runtime>()];
const _: [(); 108] = [(); core::mem::offset_of!(snd_pcm_runtime, rate)];

// kernel-abi | clang sizeof=352 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_pcm_substream {
    _pad_0: [u8; 16],
    pub private_data: *mut core::ffi::c_void, // offset=16
    _pad_1: [u8; 4],
    pub name: [u8; 32], // offset=28
    pub stream: i32, // offset=60
    _pad_2: [u8; 128],
    pub runtime: *mut snd_pcm_runtime, // offset=192
    _pad_3: [u8; 152],
}
unsafe impl Sync for snd_pcm_substream {}
const _: [(); 352] = [(); core::mem::size_of::<snd_pcm_substream>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_pcm_substream>()];
const _: [(); 16] = [(); core::mem::offset_of!(snd_pcm_substream, private_data)];
const _: [(); 28] = [(); core::mem::offset_of!(snd_pcm_substream, name)];
const _: [(); 60] = [(); core::mem::offset_of!(snd_pcm_substream, stream)];
const _: [(); 192] = [(); core::mem::offset_of!(snd_pcm_substream, runtime)];

// kernel-abi | clang sizeof=624 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_card {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 40],
    pub dev: *mut device, // offset=48
    pub snd_card: *mut snd_card, // offset=56
    _pad_1: [u8; 88],
    pub late_probe: Option<unsafe extern "C" fn(*mut snd_soc_card) -> i32>, // offset=152
    _pad_2: [u8; 80],
    pub dai_link: *mut snd_soc_dai_link, // offset=240
    pub num_links: i32, // offset=248
    _pad_3: [u8; 372],
}
unsafe impl Sync for snd_soc_card {}
const _: [(); 624] = [(); core::mem::size_of::<snd_soc_card>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_card>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_card, name)];
const _: [(); 48] = [(); core::mem::offset_of!(snd_soc_card, dev)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_soc_card, snd_card)];
const _: [(); 152] = [(); core::mem::offset_of!(snd_soc_card, late_probe)];
const _: [(); 240] = [(); core::mem::offset_of!(snd_soc_card, dai_link)];
const _: [(); 248] = [(); core::mem::offset_of!(snd_soc_card, num_links)];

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

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai {
    _pad_0: [u8; 112],
    pub component: *mut snd_soc_component, // offset=112
    _pad_1: [u8; 64],
}
unsafe impl Sync for snd_soc_dai {}
const _: [(); 184] = [(); core::mem::size_of::<snd_soc_dai>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai>()];
const _: [(); 112] = [(); core::mem::offset_of!(snd_soc_dai, component)];

// kernel-abi | clang sizeof=216 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai_link {
    pub name: *const u8, // offset=0
    pub stream_name: *const u8, // offset=8
    pub cpus: *mut snd_soc_dai_link_component, // offset=16
    pub num_cpus: u32, // offset=24
    _pad_0: [u8; 4],
    pub codecs: *mut snd_soc_dai_link_component, // offset=32
    pub num_codecs: u32, // offset=40
    _pad_1: [u8; 12],
    pub platforms: *mut snd_soc_dai_link_component, // offset=56
    pub num_platforms: u32, // offset=64
    _pad_2: [u8; 20],
    pub trigger: [u32; 2], // offset=88
    pub init: Option<unsafe extern "C" fn(*mut snd_soc_pcm_runtime) -> i32>, // offset=96
    _pad_3: [u8; 16],
    pub ops: *const snd_soc_ops, // offset=120
    _pad_4: [u8; 88],
}
unsafe impl Sync for snd_soc_dai_link {}
impl snd_soc_dai_link {
    #[inline(always)]
    pub const unsafe fn __bf_get_capture_only(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(144);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_capture_only(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(144);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_ignore_pmdown_time(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(145);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ignore_pmdown_time(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(145);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_ignore_suspend(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(144);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ignore_suspend(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(144);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_no_pcm(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(144);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_no_pcm(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(144);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_playback_only(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(144);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_playback_only(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(144);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 216] = [(); core::mem::size_of::<snd_soc_dai_link>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai_link>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dai_link, name)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_dai_link, stream_name)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_dai_link, cpus)];
const _: [(); 24] = [(); core::mem::offset_of!(snd_soc_dai_link, num_cpus)];
const _: [(); 32] = [(); core::mem::offset_of!(snd_soc_dai_link, codecs)];
const _: [(); 40] = [(); core::mem::offset_of!(snd_soc_dai_link, num_codecs)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_soc_dai_link, platforms)];
const _: [(); 64] = [(); core::mem::offset_of!(snd_soc_dai_link, num_platforms)];
const _: [(); 88] = [(); core::mem::offset_of!(snd_soc_dai_link, trigger)];
const _: [(); 96] = [(); core::mem::offset_of!(snd_soc_dai_link, init)];
const _: [(); 120] = [(); core::mem::offset_of!(snd_soc_dai_link, ops)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai_link_component {
    pub name: *const u8, // offset=0
    pub of_node: *mut device_node, // offset=8
    pub dai_name: *const u8, // offset=16
    _pad_0: [u8; 16],
}
unsafe impl Sync for snd_soc_dai_link_component {}
const _: [(); 40] = [(); core::mem::size_of::<snd_soc_dai_link_component>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai_link_component>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dai_link_component, name)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_dai_link_component, of_node)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_dai_link_component, dai_name)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dapm_context { _opaque: [u8; 0] }
unsafe impl Sync for snd_soc_dapm_context {}

// kernel-abi | clang sizeof=320 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dapm_widget {
    pub id: u32, // offset=0
    _pad_0: [u8; 4],
    pub name: *const u8, // offset=8
    _pad_1: [u8; 24],
    pub dapm: *mut snd_soc_dapm_context, // offset=40
    _pad_2: [u8; 24],
    pub reg: i32, // offset=72
    _pad_3: [u8; 36],
    pub event_flags: u16, // offset=112
    _pad_4: [u8; 6],
    pub event: Option<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>, // offset=120
    pub num_kcontrols: i32, // offset=128
    _pad_5: [u8; 4],
    pub kcontrol_news: *const snd_kcontrol_new, // offset=136
    _pad_6: [u8; 176],
}
unsafe impl Sync for snd_soc_dapm_widget {}
const _: [(); 320] = [(); core::mem::size_of::<snd_soc_dapm_widget>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dapm_widget>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dapm_widget, id)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_dapm_widget, name)];
const _: [(); 40] = [(); core::mem::offset_of!(snd_soc_dapm_widget, dapm)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_soc_dapm_widget, reg)];
const _: [(); 112] = [(); core::mem::offset_of!(snd_soc_dapm_widget, event_flags)];
const _: [(); 120] = [(); core::mem::offset_of!(snd_soc_dapm_widget, event)];
const _: [(); 128] = [(); core::mem::offset_of!(snd_soc_dapm_widget, num_kcontrols)];
const _: [(); 136] = [(); core::mem::offset_of!(snd_soc_dapm_widget, kcontrol_news)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_ops {
    pub startup: Option<unsafe extern "C" fn(*mut snd_pcm_substream) -> i32>, // offset=0
    pub shutdown: Option<unsafe extern "C" fn(*mut snd_pcm_substream)>, // offset=8
    pub hw_params: Option<unsafe extern "C" fn(*mut snd_pcm_substream, *mut snd_pcm_hw_params) -> i32>, // offset=16
    _pad_0: [u8; 24],
}
unsafe impl Sync for snd_soc_ops {}
const _: [(); 48] = [(); core::mem::size_of::<snd_soc_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_ops, startup)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_ops, shutdown)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_ops, hw_params)];

// kernel-abi | clang sizeof=1712 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_pcm_runtime {
    _pad_0: [u8; 8],
    pub card: *mut snd_soc_card, // offset=8
    pub dai_link: *mut snd_soc_dai_link, // offset=16
    _pad_1: [u8; 1512],
    pub dais: *mut *mut snd_soc_dai, // offset=1536
    _pad_2: [u8; 168],
}
unsafe impl Sync for snd_soc_pcm_runtime {}
const _: [(); 1712] = [(); core::mem::size_of::<snd_soc_pcm_runtime>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_pcm_runtime>()];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_pcm_runtime, card)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_pcm_runtime, dai_link)];
const _: [(); 1536] = [(); core::mem::offset_of!(snd_soc_pcm_runtime, dais)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct soc_enum {
    _pad_0: [u8; 8],
    pub items: u32, // offset=8
    _pad_1: [u8; 4],
    pub texts: *const *const u8, // offset=16
    _pad_2: [u8; 80],
}
unsafe impl Sync for soc_enum {}
const _: [(); 104] = [(); core::mem::size_of::<soc_enum>()];
const _: [(); 8] = [(); core::mem::align_of::<soc_enum>()];
const _: [(); 8] = [(); core::mem::offset_of!(soc_enum, items)];
const _: [(); 16] = [(); core::mem::offset_of!(soc_enum, texts)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct soc_mixer_control {
    pub min: i32, // offset=0
    pub max: i32, // offset=4
    _pad_0: [u8; 4],
    pub reg: i32, // offset=12
    pub rreg: i32, // offset=16
    pub shift: u32, // offset=20
    pub rshift: u32, // offset=24
    _pad_1: [u8; 4],
    pub sign_bit: u32, // offset=32
    _pad_2: [u8; 68],
}
unsafe impl Sync for soc_mixer_control {}
impl soc_mixer_control {
    #[inline(always)]
    pub const unsafe fn __bf_get_autodisable(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(36);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_autodisable(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(36);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_invert(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(36);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_invert(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(36);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 104] = [(); core::mem::size_of::<soc_mixer_control>()];
const _: [(); 8] = [(); core::mem::align_of::<soc_mixer_control>()];
const _: [(); 0] = [(); core::mem::offset_of!(soc_mixer_control, min)];
const _: [(); 4] = [(); core::mem::offset_of!(soc_mixer_control, max)];
const _: [(); 12] = [(); core::mem::offset_of!(soc_mixer_control, reg)];
const _: [(); 16] = [(); core::mem::offset_of!(soc_mixer_control, rreg)];
const _: [(); 20] = [(); core::mem::offset_of!(soc_mixer_control, shift)];
const _: [(); 24] = [(); core::mem::offset_of!(soc_mixer_control, rshift)];
const _: [(); 32] = [(); core::mem::offset_of!(soc_mixer_control, sign_bit)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_mstr_port_map {
    pub id: u32, // offset=0
    pub uc: u32, // offset=4
    pub swr_port_params: *mut port_params, // offset=8
}
unsafe impl Sync for swr_mstr_port_map {}
const _: [(); 16] = [(); core::mem::size_of::<swr_mstr_port_map>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_mstr_port_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_mstr_port_map, id)];
const _: [(); 4] = [(); core::mem::offset_of!(swr_mstr_port_map, uc)];
const _: [(); 8] = [(); core::mem::offset_of!(swr_mstr_port_map, swr_port_params)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sysfs_ops {
    pub show: Option<unsafe extern "C" fn(*mut kobject, *mut attribute, *mut u8) -> i64>, // offset=0
    pub store: Option<unsafe extern "C" fn(*mut kobject, *mut attribute, *const u8, u64) -> i64>, // offset=8
}
unsafe impl Sync for sysfs_ops {}
const _: [(); 16] = [(); core::mem::size_of::<sysfs_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<sysfs_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(sysfs_ops, show)];
const _: [(); 8] = [(); core::mem::offset_of!(sysfs_ops, store)];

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

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd_mbhc_config {
    pub read_fw_bin: bool, // offset=0
    _pad_0: [u8; 7],
    pub calibration: *mut core::ffi::c_void, // offset=8
    pub detect_extn_cable: bool, // offset=16
    pub mono_stero_detection: bool, // offset=17
    _pad_1: [u8; 6],
    pub swap_gnd_mic: Option<unsafe extern "C" fn(*mut snd_soc_component, bool) -> bool>, // offset=24
    pub hs_ext_micbias: bool, // offset=32
    _pad_2: [u8; 3],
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
    pub usbss_hsj_connect_enable: bool, // offset=93
    _pad_5: [u8; 18],
    pub flip_switch: bool, // offset=112
    _pad_6: [u8; 7],
}
unsafe impl Sync for wcd_mbhc_config {}
const _: [(); 120] = [(); core::mem::size_of::<wcd_mbhc_config>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd_mbhc_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd_mbhc_config, read_fw_bin)];
const _: [(); 8] = [(); core::mem::offset_of!(wcd_mbhc_config, calibration)];
const _: [(); 16] = [(); core::mem::offset_of!(wcd_mbhc_config, detect_extn_cable)];
const _: [(); 17] = [(); core::mem::offset_of!(wcd_mbhc_config, mono_stero_detection)];
const _: [(); 24] = [(); core::mem::offset_of!(wcd_mbhc_config, swap_gnd_mic)];
const _: [(); 32] = [(); core::mem::offset_of!(wcd_mbhc_config, hs_ext_micbias)];
const _: [(); 36] = [(); core::mem::offset_of!(wcd_mbhc_config, key_code)];
const _: [(); 68] = [(); core::mem::offset_of!(wcd_mbhc_config, linein_th)];
const _: [(); 72] = [(); core::mem::offset_of!(wcd_mbhc_config, moisture_en)];
const _: [(); 76] = [(); core::mem::offset_of!(wcd_mbhc_config, mbhc_micbias)];
const _: [(); 80] = [(); core::mem::offset_of!(wcd_mbhc_config, anc_micbias)];
const _: [(); 84] = [(); core::mem::offset_of!(wcd_mbhc_config, enable_anc_mic_detect)];
const _: [(); 88] = [(); core::mem::offset_of!(wcd_mbhc_config, enable_usbc_analog)];
const _: [(); 92] = [(); core::mem::offset_of!(wcd_mbhc_config, moisture_duty_cycle_en)];
const _: [(); 93] = [(); core::mem::offset_of!(wcd_mbhc_config, usbss_hsj_connect_enable)];
const _: [(); 112] = [(); core::mem::offset_of!(wcd_mbhc_config, flip_switch)];

// kernel-abi | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct wcd_mbhc_general_cfg {
    _pad_0: [u8; 16],
}
unsafe impl Sync for wcd_mbhc_general_cfg {}
const _: [(); 16] = [(); core::mem::size_of::<wcd_mbhc_general_cfg>()];
const _: [(); 1] = [(); core::mem::align_of::<wcd_mbhc_general_cfg>()];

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

