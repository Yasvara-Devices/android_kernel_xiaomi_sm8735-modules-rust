// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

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

// kernel-abi | clang sizeof=1024 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_22061f50012e {
    pub integer: __anon_rec_6006e692aa3f,
    pub enumerated: __anon_rec_7eac1c1fad43,
    pub _kforge_size_pad: [u8; 1024],
}
unsafe impl Sync for __anon_rec_22061f50012e {}
const _: [(); 1024] = [(); core::mem::size_of::<__anon_rec_22061f50012e>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_22061f50012e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_332cec4e29fc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_332cec4e29fc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_332cec4e29fc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_332cec4e29fc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_425ac0ac77d9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_425ac0ac77d9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_425ac0ac77d9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_425ac0ac77d9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_425ac0b44987 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_425ac0b44987 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_425ac0b44987>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_425ac0b44987>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_425ac0b4cc5e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_425ac0b4cc5e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_425ac0b4cc5e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_425ac0b4cc5e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4f76699c8089 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4f76699c8089 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4f76699c8089>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4f76699c8089>()];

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
pub struct __anon_rec_6b5ac5ddde2d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6b5ac5ddde2d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6b5ac5ddde2d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6b5ac5ddde2d>()];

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
pub struct __anon_rec_ae2cfa4e463b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ae2cfa4e463b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ae2cfa4e463b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ae2cfa4e463b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_de763db8b0b4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_de763db8b0b4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_de763db8b0b4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_de763db8b0b4>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_ef5477240c90 {
    pub c: Option<unsafe extern "C" fn(*mut snd_kcontrol, i32, u32, *mut u32) -> i32>,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_ef5477240c90 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_ef5477240c90>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_ef5477240c90>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_efd52644ded6 {
    pub rlock: raw_spinlock,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_efd52644ded6 {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_efd52644ded6>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_efd52644ded6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f3230ad0bcf8 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f3230ad0bcf8 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f3230ad0bcf8>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f3230ad0bcf8>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f3230ad88ea6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f3230ad88ea6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f3230ad88ea6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f3230ad88ea6>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fb6366b0ca6c {
    pub chips: *const u32, // offset=0
    pub num: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for __anon_rec_fb6366b0ca6c {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_fb6366b0ca6c>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_fb6366b0ca6c>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_fb6366b0ca6c, chips)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_fb6366b0ca6c, num)];

// module-local | clang sizeof=192 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __sipa_chip_cfg {
    pub chip_type: u32, // offset=0
    pub reg_addr_width: u32, // offset=4
    pub reg_val_width: u32, // offset=8
    pub chip_id_addr: u32, // offset=12
    pub chip_id_ranges: __sipa_param_list, // offset=16
    pub owi_mode: [u32; 6], // offset=28
    pub chip_en: __sipa_reg, // offset=52
    pub init: __sipa_param_list, // offset=64
    pub startup: __sipa_param_list, // offset=76
    pub shutdown: __sipa_param_list, // offset=88
    pub trim_regs: __sipa_trim_regs, // offset=100
    pub pvdd_limit: __sipa_func0_to_reg, // offset=140
    pub sram_ops: __sipa_sram_ops, // offset=164
    pub en_dyn_ud_vdd: u32, // offset=184
    pub en_dyn_ud_pvdd: u32, // offset=188
}
unsafe impl Sync for __sipa_chip_cfg {}
const _: [(); 192] = [(); core::mem::size_of::<__sipa_chip_cfg>()];
const _: [(); 1] = [(); core::mem::align_of::<__sipa_chip_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(__sipa_chip_cfg, chip_type)];
const _: [(); 4] = [(); core::mem::offset_of!(__sipa_chip_cfg, reg_addr_width)];
const _: [(); 8] = [(); core::mem::offset_of!(__sipa_chip_cfg, reg_val_width)];
const _: [(); 12] = [(); core::mem::offset_of!(__sipa_chip_cfg, chip_id_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(__sipa_chip_cfg, chip_id_ranges)];
const _: [(); 28] = [(); core::mem::offset_of!(__sipa_chip_cfg, owi_mode)];
const _: [(); 52] = [(); core::mem::offset_of!(__sipa_chip_cfg, chip_en)];
const _: [(); 64] = [(); core::mem::offset_of!(__sipa_chip_cfg, init)];
const _: [(); 76] = [(); core::mem::offset_of!(__sipa_chip_cfg, startup)];
const _: [(); 88] = [(); core::mem::offset_of!(__sipa_chip_cfg, shutdown)];
const _: [(); 100] = [(); core::mem::offset_of!(__sipa_chip_cfg, trim_regs)];
const _: [(); 140] = [(); core::mem::offset_of!(__sipa_chip_cfg, pvdd_limit)];
const _: [(); 164] = [(); core::mem::offset_of!(__sipa_chip_cfg, sram_ops)];
const _: [(); 184] = [(); core::mem::offset_of!(__sipa_chip_cfg, en_dyn_ud_vdd)];
const _: [(); 188] = [(); core::mem::offset_of!(__sipa_chip_cfg, en_dyn_ud_pvdd)];

// module-local | clang sizeof=28 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __sipa_extra_cfg {
    pub spk_min_r0: i32, // offset=0
    pub spk_max_r0: i32, // offset=4
    pub spk_max_delta_r0: i32, // offset=8
    pub timer_task_hdl: u32, // offset=12
    pub dyn_ud_vdd_port: u32, // offset=16
    pub spk_model_flag: u32, // offset=20
    pub en_spk_cal_dl: u32, // offset=24
}
unsafe impl Sync for __sipa_extra_cfg {}
const _: [(); 28] = [(); core::mem::size_of::<__sipa_extra_cfg>()];
const _: [(); 1] = [(); core::mem::align_of::<__sipa_extra_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(__sipa_extra_cfg, spk_min_r0)];
const _: [(); 4] = [(); core::mem::offset_of!(__sipa_extra_cfg, spk_max_r0)];
const _: [(); 8] = [(); core::mem::offset_of!(__sipa_extra_cfg, spk_max_delta_r0)];
const _: [(); 12] = [(); core::mem::offset_of!(__sipa_extra_cfg, timer_task_hdl)];
const _: [(); 16] = [(); core::mem::offset_of!(__sipa_extra_cfg, dyn_ud_vdd_port)];
const _: [(); 20] = [(); core::mem::offset_of!(__sipa_extra_cfg, spk_model_flag)];
const _: [(); 24] = [(); core::mem::offset_of!(__sipa_extra_cfg, en_spk_cal_dl)];

// module-local | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __sipa_func0_to_reg {
    pub valid_range: __sipa_val_range, // offset=0
    pub bit_offset: u32, // offset=8
    pub reg: __sipa_reg, // offset=12
}
unsafe impl Sync for __sipa_func0_to_reg {}
const _: [(); 24] = [(); core::mem::size_of::<__sipa_func0_to_reg>()];
const _: [(); 1] = [(); core::mem::align_of::<__sipa_func0_to_reg>()];
const _: [(); 0] = [(); core::mem::offset_of!(__sipa_func0_to_reg, valid_range)];
const _: [(); 8] = [(); core::mem::offset_of!(__sipa_func0_to_reg, bit_offset)];
const _: [(); 12] = [(); core::mem::offset_of!(__sipa_func0_to_reg, reg)];

// module-local | clang sizeof=324 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __sipa_param {
    pub writeable: __sipa_param_writeable, // offset=0
    pub fw: __sipa_param_fw, // offset=136
}
unsafe impl Sync for __sipa_param {}
const _: [(); 324] = [(); core::mem::size_of::<__sipa_param>()];
const _: [(); 1] = [(); core::mem::align_of::<__sipa_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(__sipa_param, writeable)];
const _: [(); 136] = [(); core::mem::offset_of!(__sipa_param, fw)];

// module-local | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __sipa_param_cal_spk {
    pub cal_ok: u32, // offset=0
    pub r0: i32, // offset=4
    pub t0: i32, // offset=8
    pub wire_r0: i32, // offset=12
    pub a: i32, // offset=16
}
unsafe impl Sync for __sipa_param_cal_spk {}
const _: [(); 20] = [(); core::mem::size_of::<__sipa_param_cal_spk>()];
const _: [(); 1] = [(); core::mem::align_of::<__sipa_param_cal_spk>()];
const _: [(); 0] = [(); core::mem::offset_of!(__sipa_param_cal_spk, cal_ok)];
const _: [(); 4] = [(); core::mem::offset_of!(__sipa_param_cal_spk, r0)];
const _: [(); 8] = [(); core::mem::offset_of!(__sipa_param_cal_spk, t0)];
const _: [(); 12] = [(); core::mem::offset_of!(__sipa_param_cal_spk, wire_r0)];
const _: [(); 16] = [(); core::mem::offset_of!(__sipa_param_cal_spk, a)];

// module-local | clang sizeof=188 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __sipa_param_fw {
    pub crc: u32, // offset=0
    pub version: u32, // offset=4
    pub ch_en: [u32; 4], // offset=8
    pub chip_cfg: [__sipa_param_list; 4], // offset=24
    pub extra_cfg: [__sipa_extra_cfg; 4], // offset=72
    pub data_size: u32, // offset=184
    pub data: [u8; 0], // offset=188
}
unsafe impl Sync for __sipa_param_fw {}
const _: [(); 188] = [(); core::mem::size_of::<__sipa_param_fw>()];
const _: [(); 1] = [(); core::mem::align_of::<__sipa_param_fw>()];
const _: [(); 0] = [(); core::mem::offset_of!(__sipa_param_fw, crc)];
const _: [(); 4] = [(); core::mem::offset_of!(__sipa_param_fw, version)];
const _: [(); 8] = [(); core::mem::offset_of!(__sipa_param_fw, ch_en)];
const _: [(); 24] = [(); core::mem::offset_of!(__sipa_param_fw, chip_cfg)];
const _: [(); 72] = [(); core::mem::offset_of!(__sipa_param_fw, extra_cfg)];
const _: [(); 184] = [(); core::mem::offset_of!(__sipa_param_fw, data_size)];
const _: [(); 188] = [(); core::mem::offset_of!(__sipa_param_fw, data)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __sipa_param_list {
    pub offset: u32, // offset=0
    pub num: u32, // offset=4
    pub node_size: u32, // offset=8
}
unsafe impl Sync for __sipa_param_list {}
const _: [(); 12] = [(); core::mem::size_of::<__sipa_param_list>()];
const _: [(); 1] = [(); core::mem::align_of::<__sipa_param_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(__sipa_param_list, offset)];
const _: [(); 4] = [(); core::mem::offset_of!(__sipa_param_list, num)];
const _: [(); 8] = [(); core::mem::offset_of!(__sipa_param_list, node_size)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __sipa_param_lp_protection_param {
    pub f0: i32, // offset=0
    pub lpx: i32, // offset=4
    pub re: i32, // offset=8
}
unsafe impl Sync for __sipa_param_lp_protection_param {}
const _: [(); 12] = [(); core::mem::size_of::<__sipa_param_lp_protection_param>()];
const _: [(); 1] = [(); core::mem::align_of::<__sipa_param_lp_protection_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(__sipa_param_lp_protection_param, f0)];
const _: [(); 4] = [(); core::mem::offset_of!(__sipa_param_lp_protection_param, lpx)];
const _: [(); 8] = [(); core::mem::offset_of!(__sipa_param_lp_protection_param, re)];

// module-local | clang sizeof=136 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __sipa_param_writeable {
    pub crc: u32, // offset=0
    pub version: u32, // offset=4
    pub cal_spk: [__sipa_param_cal_spk; 4], // offset=8
    pub lp_protect: [__sipa_param_lp_protection_param; 4], // offset=88
}
unsafe impl Sync for __sipa_param_writeable {}
const _: [(); 136] = [(); core::mem::size_of::<__sipa_param_writeable>()];
const _: [(); 1] = [(); core::mem::align_of::<__sipa_param_writeable>()];
const _: [(); 0] = [(); core::mem::offset_of!(__sipa_param_writeable, crc)];
const _: [(); 4] = [(); core::mem::offset_of!(__sipa_param_writeable, version)];
const _: [(); 8] = [(); core::mem::offset_of!(__sipa_param_writeable, cal_spk)];
const _: [(); 88] = [(); core::mem::offset_of!(__sipa_param_writeable, lp_protect)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __sipa_reg {
    pub addr: u32, // offset=0
    pub mask: u32, // offset=4
    pub val: u32, // offset=8
}
unsafe impl Sync for __sipa_reg {}
const _: [(); 12] = [(); core::mem::size_of::<__sipa_reg>()];
const _: [(); 1] = [(); core::mem::align_of::<__sipa_reg>()];
const _: [(); 0] = [(); core::mem::offset_of!(__sipa_reg, addr)];
const _: [(); 4] = [(); core::mem::offset_of!(__sipa_reg, mask)];
const _: [(); 8] = [(); core::mem::offset_of!(__sipa_reg, val)];

// module-local | clang sizeof=32 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __sipa_reg_common {
    pub addr: u32, // offset=0
    pub visible: u32, // offset=4
    pub val: [u32; 6], // offset=8
}
unsafe impl Sync for __sipa_reg_common {}
const _: [(); 32] = [(); core::mem::size_of::<__sipa_reg_common>()];
const _: [(); 1] = [(); core::mem::align_of::<__sipa_reg_common>()];
const _: [(); 0] = [(); core::mem::offset_of!(__sipa_reg_common, addr)];
const _: [(); 4] = [(); core::mem::offset_of!(__sipa_reg_common, visible)];
const _: [(); 8] = [(); core::mem::offset_of!(__sipa_reg_common, val)];

// module-local | clang sizeof=44 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __sipa_reg_proc {
    pub addr: u32, // offset=0
    pub mask: u32, // offset=4
    pub action: u32, // offset=8
    pub visible: u32, // offset=12
    pub delay: u32, // offset=16
    pub val: [u32; 6], // offset=20
}
unsafe impl Sync for __sipa_reg_proc {}
const _: [(); 44] = [(); core::mem::size_of::<__sipa_reg_proc>()];
const _: [(); 1] = [(); core::mem::align_of::<__sipa_reg_proc>()];
const _: [(); 0] = [(); core::mem::offset_of!(__sipa_reg_proc, addr)];
const _: [(); 4] = [(); core::mem::offset_of!(__sipa_reg_proc, mask)];
const _: [(); 8] = [(); core::mem::offset_of!(__sipa_reg_proc, action)];
const _: [(); 12] = [(); core::mem::offset_of!(__sipa_reg_proc, visible)];
const _: [(); 16] = [(); core::mem::offset_of!(__sipa_reg_proc, delay)];
const _: [(); 20] = [(); core::mem::offset_of!(__sipa_reg_proc, val)];

// module-local | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __sipa_sram_ops {
    pub cfg_addr: u32, // offset=0
    pub data_addr: u32, // offset=4
    pub sram: __sipa_param_list, // offset=8
}
unsafe impl Sync for __sipa_sram_ops {}
const _: [(); 20] = [(); core::mem::size_of::<__sipa_sram_ops>()];
const _: [(); 1] = [(); core::mem::align_of::<__sipa_sram_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(__sipa_sram_ops, cfg_addr)];
const _: [(); 4] = [(); core::mem::offset_of!(__sipa_sram_ops, data_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(__sipa_sram_ops, sram)];

// module-local | clang sizeof=40 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __sipa_trim_regs {
    pub crc_width: u32, // offset=0
    pub efuse: __sipa_param_list, // offset=4
    pub crc: __sipa_param_list, // offset=16
    pub default_set: __sipa_param_list, // offset=28
}
unsafe impl Sync for __sipa_trim_regs {}
const _: [(); 40] = [(); core::mem::size_of::<__sipa_trim_regs>()];
const _: [(); 1] = [(); core::mem::align_of::<__sipa_trim_regs>()];
const _: [(); 0] = [(); core::mem::offset_of!(__sipa_trim_regs, crc_width)];
const _: [(); 4] = [(); core::mem::offset_of!(__sipa_trim_regs, efuse)];
const _: [(); 16] = [(); core::mem::offset_of!(__sipa_trim_regs, crc)];
const _: [(); 28] = [(); core::mem::offset_of!(__sipa_trim_regs, default_set)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __sipa_val_range {
    pub begin: u32, // offset=0
    pub end: u32, // offset=4
}
unsafe impl Sync for __sipa_val_range {}
const _: [(); 8] = [(); core::mem::size_of::<__sipa_val_range>()];
const _: [(); 1] = [(); core::mem::align_of::<__sipa_val_range>()];
const _: [(); 0] = [(); core::mem::offset_of!(__sipa_val_range, begin)];
const _: [(); 4] = [(); core::mem::offset_of!(__sipa_val_range, end)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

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

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dev_pm_ops {
    _pad_0: [u8; 16],
    pub suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=16
    pub resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=24
    pub freeze: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=32
    pub thaw: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=40
    pub poweroff: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=48
    pub restore: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=56
    _pad_1: [u8; 120],
}
unsafe impl Sync for dev_pm_ops {}
const _: [(); 184] = [(); core::mem::size_of::<dev_pm_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(dev_pm_ops, suspend)];
const _: [(); 24] = [(); core::mem::offset_of!(dev_pm_ops, resume)];
const _: [(); 32] = [(); core::mem::offset_of!(dev_pm_ops, freeze)];
const _: [(); 40] = [(); core::mem::offset_of!(dev_pm_ops, thaw)];
const _: [(); 48] = [(); core::mem::offset_of!(dev_pm_ops, poweroff)];
const _: [(); 56] = [(); core::mem::offset_of!(dev_pm_ops, restore)];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 80],
    pub init_name: *const u8, // offset=80
    _pad_1: [u8; 624],
    pub of_node: *mut device_node, // offset=712
    _pad_2: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 80] = [(); core::mem::offset_of!(device, init_name)];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_attribute {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>, // offset=24
}
unsafe impl Sync for device_attribute {}
const _: [(); 32] = [(); core::mem::size_of::<device_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<device_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(device_attribute, show)];
const _: [(); 24] = [(); core::mem::offset_of!(device_attribute, store)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 8],
    pub owner: *mut module, // offset=16
    _pad_1: [u8; 16],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_2: [u8; 72],
    pub pm: *const dev_pm_ops, // offset=120
    _pad_3: [u8; 24],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 16] = [(); core::mem::offset_of!(device_driver, owner)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];
const _: [(); 120] = [(); core::mem::offset_of!(device_driver, pm)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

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

// kernel-abi | clang sizeof=1128 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct i2c_adapter {
    _pad_0: [u8; 944],
    pub nr: i32, // offset=944
    _pad_1: [u8; 180],
}
unsafe impl Sync for i2c_adapter {}
const _: [(); 1128] = [(); core::mem::size_of::<i2c_adapter>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_adapter>()];
const _: [(); 944] = [(); core::mem::offset_of!(i2c_adapter, nr)];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_client {
    _pad_0: [u8; 2],
    pub addr: u16, // offset=2
    _pad_1: [u8; 20],
    pub adapter: *mut i2c_adapter, // offset=24
    pub dev: device, // offset=32
    _pad_2: [u8; 40],
}
unsafe impl Sync for i2c_client {}
const _: [(); 896] = [(); core::mem::size_of::<i2c_client>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_client>()];
const _: [(); 2] = [(); core::mem::offset_of!(i2c_client, addr)];
const _: [(); 24] = [(); core::mem::offset_of!(i2c_client, adapter)];
const _: [(); 32] = [(); core::mem::offset_of!(i2c_client, dev)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_device_id {
    pub name: [u8; 20], // offset=0
    _pad_0: [u8; 4],
    pub driver_data: u64, // offset=24
}
unsafe impl Sync for i2c_device_id {}
const _: [(); 32] = [(); core::mem::size_of::<i2c_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_device_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(i2c_device_id, name)];
const _: [(); 24] = [(); core::mem::offset_of!(i2c_device_id, driver_data)];

// kernel-abi | clang sizeof=248 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct i2c_driver {
    _pad_0: [u8; 8],
    pub probe: Option<unsafe extern "C" fn(*mut i2c_client) -> i32>, // offset=8
    pub remove: Option<unsafe extern "C" fn(*mut i2c_client)>, // offset=16
    pub shutdown: Option<unsafe extern "C" fn(*mut i2c_client)>, // offset=24
    _pad_1: [u8; 16],
    pub driver: device_driver, // offset=48
    pub id_table: *const i2c_device_id, // offset=200
    _pad_2: [u8; 40],
}
unsafe impl Sync for i2c_driver {}
const _: [(); 248] = [(); core::mem::size_of::<i2c_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<i2c_driver>()];
const _: [(); 8] = [(); core::mem::offset_of!(i2c_driver, probe)];
const _: [(); 16] = [(); core::mem::offset_of!(i2c_driver, remove)];
const _: [(); 24] = [(); core::mem::offset_of!(i2c_driver, shutdown)];
const _: [(); 48] = [(); core::mem::offset_of!(i2c_driver, driver)];
const _: [(); 200] = [(); core::mem::offset_of!(i2c_driver, id_table)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mutex {
    pub owner: atomic64_t, // offset=0
    pub wait_lock: raw_spinlock, // offset=8
    _pad_0: [u8; 4],
    pub first_waiter: *mut mutex_waiter, // offset=16
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];
const _: [(); 0] = [(); core::mem::offset_of!(mutex, owner)];
const _: [(); 8] = [(); core::mem::offset_of!(mutex, wait_lock)];
const _: [(); 16] = [(); core::mem::offset_of!(mutex, first_waiter)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mutex_waiter { _opaque: [u8; 0] }
unsafe impl Sync for mutex_waiter {}

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_device_id {
    _pad_0: [u8; 64],
    pub compatible: [u8; 128], // offset=64
    _pad_1: [u8; 8],
}
unsafe impl Sync for of_device_id {}
const _: [(); 200] = [(); core::mem::size_of::<of_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<of_device_id>()];
const _: [(); 64] = [(); core::mem::offset_of!(of_device_id, compatible)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl { _opaque: [u8; 0] }
unsafe impl Sync for pinctrl {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl_state { _opaque: [u8; 0] }
unsafe impl Sync for pinctrl_state {}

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
    pub shutdown: Option<unsafe extern "C" fn(*mut platform_device)>, // offset=16
    _pad_0: [u8; 16],
    pub driver: device_driver, // offset=40
    _pad_1: [u8; 16],
}
unsafe impl Sync for platform_driver {}
const _: [(); 208] = [(); core::mem::size_of::<platform_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_driver, remove)];
const _: [(); 16] = [(); core::mem::offset_of!(platform_driver, shutdown)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_driver, driver)];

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

// module-local | clang sizeof=52 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct reg_map_info {
    pub chip_type: u32, // offset=0
    pub reg_addr_width: u32, // offset=4
    pub reg_val_width: u32, // offset=8
    pub chip_id_addr: u32, // offset=12
    pub chip_id_ranges: [__sipa_val_range; 4], // offset=16
    pub chip_id_range_num: u32, // offset=48
}
unsafe impl Sync for reg_map_info {}
const _: [(); 52] = [(); core::mem::size_of::<reg_map_info>()];
const _: [(); 4] = [(); core::mem::align_of::<reg_map_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(reg_map_info, chip_type)];
const _: [(); 4] = [(); core::mem::offset_of!(reg_map_info, reg_addr_width)];
const _: [(); 8] = [(); core::mem::offset_of!(reg_map_info, reg_val_width)];
const _: [(); 12] = [(); core::mem::offset_of!(reg_map_info, chip_id_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(reg_map_info, chip_id_ranges)];
const _: [(); 48] = [(); core::mem::offset_of!(reg_map_info, chip_id_range_num)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regmap { _opaque: [u8; 0] }
unsafe impl Sync for regmap {}

// kernel-abi | clang sizeof=328 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regmap_config {
    pub name: *const u8, // offset=0
    pub reg_bits: i32, // offset=8
    _pad_0: [u8; 16],
    pub val_bits: i32, // offset=28
    pub writeable_reg: Option<unsafe extern "C" fn(*mut device, u32) -> bool>, // offset=32
    pub readable_reg: Option<unsafe extern "C" fn(*mut device, u32) -> bool>, // offset=40
    pub volatile_reg: Option<unsafe extern "C" fn(*mut device, u32) -> bool>, // offset=48
    _pad_1: [u8; 112],
    pub max_register: u32, // offset=168
    _pad_2: [u8; 156],
}
unsafe impl Sync for regmap_config {}
const _: [(); 328] = [(); core::mem::size_of::<regmap_config>()];
const _: [(); 8] = [(); core::mem::align_of::<regmap_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(regmap_config, name)];
const _: [(); 8] = [(); core::mem::offset_of!(regmap_config, reg_bits)];
const _: [(); 28] = [(); core::mem::offset_of!(regmap_config, val_bits)];
const _: [(); 32] = [(); core::mem::offset_of!(regmap_config, writeable_reg)];
const _: [(); 40] = [(); core::mem::offset_of!(regmap_config, readable_reg)];
const _: [(); 48] = [(); core::mem::offset_of!(regmap_config, volatile_reg)];
const _: [(); 168] = [(); core::mem::offset_of!(regmap_config, max_register)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sia91xx_irq_desc {
    pub index: u32, // offset=0
    _pad_0: [u8; 4],
    pub desc: *mut u8, // offset=8
}
unsafe impl Sync for sia91xx_irq_desc {}
const _: [(); 16] = [(); core::mem::size_of::<sia91xx_irq_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<sia91xx_irq_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(sia91xx_irq_desc, index)];
const _: [(); 8] = [(); core::mem::offset_of!(sia91xx_irq_desc, desc)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sipa_chip_compat {
    pub sub_type: u32, // offset=0
    _pad_0: [u8; 4],
    pub chips: *const u32, // offset=8
    pub num: u32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for sipa_chip_compat {}
const _: [(); 24] = [(); core::mem::size_of::<sipa_chip_compat>()];
const _: [(); 8] = [(); core::mem::align_of::<sipa_chip_compat>()];
const _: [(); 0] = [(); core::mem::offset_of!(sipa_chip_compat, sub_type)];
const _: [(); 8] = [(); core::mem::offset_of!(sipa_chip_compat, chips)];
const _: [(); 16] = [(); core::mem::offset_of!(sipa_chip_compat, num)];

// module-local | clang sizeof=536 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sipa_dev_s {
    pub name: [u8; 32], // offset=0
    pub chip_type: u32, // offset=32
    _pad_0: [u8; 4],
    pub pdev: *mut platform_device, // offset=40
    pub client: *mut i2c_client, // offset=48
    pub sipa_wq: *mut workqueue_struct, // offset=56
    pub interrupt_work: delayed_work, // offset=64
    pub monitor_work: delayed_work, // offset=152
    pub fw_load_work: delayed_work, // offset=240
    pub disable_pin: i32, // offset=328
    pub rst_pin: i32, // offset=332
    pub owi_pin: i32, // offset=336
    pub irq_pin: i32, // offset=340
    pub boost_pin: i32, // offset=344
    pub id_pin: i32, // offset=348
    pub owi_delay_us: u32, // offset=352
    pub owi_cur_mode: [u32; 6], // offset=356
    pub owi_polarity: u32, // offset=380
    pub rst_lock: spinlock, // offset=384
    pub owi_lock: spinlock, // offset=388
    pub regmap: *mut regmap, // offset=392
    pub scene: u32, // offset=400
    pub channel_num: u32, // offset=404
    pub en_compatible_type: u32, // offset=408
    pub dyn_ud_vdd_port: u32, // offset=412
    pub en_dyn_id: u32, // offset=416
    pub pa_status: u8, // offset=420
    pub fw_load_count: u8, // offset=421
    _pad_1: [u8; 2],
    pub codec: *mut snd_soc_codec, // offset=424
    pub pstream: i32, // offset=432
    pub cstream: i32, // offset=436
    pub mute: bool, // offset=440
    _pad_2: [u8; 7],
    pub err_info: sipa_err, // offset=448
    pub power_mode: bool, // offset=520
    _pad_3: [u8; 3],
    pub spksw_gpio: i32, // offset=524
    pub spksw_level: i32, // offset=528
    _pad_4: [u8; 4],
}
unsafe impl Sync for sipa_dev_s {}
const _: [(); 536] = [(); core::mem::size_of::<sipa_dev_s>()];
const _: [(); 8] = [(); core::mem::align_of::<sipa_dev_s>()];
const _: [(); 0] = [(); core::mem::offset_of!(sipa_dev_s, name)];
const _: [(); 32] = [(); core::mem::offset_of!(sipa_dev_s, chip_type)];
const _: [(); 40] = [(); core::mem::offset_of!(sipa_dev_s, pdev)];
const _: [(); 48] = [(); core::mem::offset_of!(sipa_dev_s, client)];
const _: [(); 56] = [(); core::mem::offset_of!(sipa_dev_s, sipa_wq)];
const _: [(); 64] = [(); core::mem::offset_of!(sipa_dev_s, interrupt_work)];
const _: [(); 152] = [(); core::mem::offset_of!(sipa_dev_s, monitor_work)];
const _: [(); 240] = [(); core::mem::offset_of!(sipa_dev_s, fw_load_work)];
const _: [(); 328] = [(); core::mem::offset_of!(sipa_dev_s, disable_pin)];
const _: [(); 332] = [(); core::mem::offset_of!(sipa_dev_s, rst_pin)];
const _: [(); 336] = [(); core::mem::offset_of!(sipa_dev_s, owi_pin)];
const _: [(); 340] = [(); core::mem::offset_of!(sipa_dev_s, irq_pin)];
const _: [(); 344] = [(); core::mem::offset_of!(sipa_dev_s, boost_pin)];
const _: [(); 348] = [(); core::mem::offset_of!(sipa_dev_s, id_pin)];
const _: [(); 352] = [(); core::mem::offset_of!(sipa_dev_s, owi_delay_us)];
const _: [(); 356] = [(); core::mem::offset_of!(sipa_dev_s, owi_cur_mode)];
const _: [(); 380] = [(); core::mem::offset_of!(sipa_dev_s, owi_polarity)];
const _: [(); 384] = [(); core::mem::offset_of!(sipa_dev_s, rst_lock)];
const _: [(); 388] = [(); core::mem::offset_of!(sipa_dev_s, owi_lock)];
const _: [(); 392] = [(); core::mem::offset_of!(sipa_dev_s, regmap)];
const _: [(); 400] = [(); core::mem::offset_of!(sipa_dev_s, scene)];
const _: [(); 404] = [(); core::mem::offset_of!(sipa_dev_s, channel_num)];
const _: [(); 408] = [(); core::mem::offset_of!(sipa_dev_s, en_compatible_type)];
const _: [(); 412] = [(); core::mem::offset_of!(sipa_dev_s, dyn_ud_vdd_port)];
const _: [(); 416] = [(); core::mem::offset_of!(sipa_dev_s, en_dyn_id)];
const _: [(); 420] = [(); core::mem::offset_of!(sipa_dev_s, pa_status)];
const _: [(); 421] = [(); core::mem::offset_of!(sipa_dev_s, fw_load_count)];
const _: [(); 424] = [(); core::mem::offset_of!(sipa_dev_s, codec)];
const _: [(); 432] = [(); core::mem::offset_of!(sipa_dev_s, pstream)];
const _: [(); 436] = [(); core::mem::offset_of!(sipa_dev_s, cstream)];
const _: [(); 440] = [(); core::mem::offset_of!(sipa_dev_s, mute)];
const _: [(); 448] = [(); core::mem::offset_of!(sipa_dev_s, err_info)];
const _: [(); 520] = [(); core::mem::offset_of!(sipa_dev_s, power_mode)];
const _: [(); 524] = [(); core::mem::offset_of!(sipa_dev_s, spksw_gpio)];
const _: [(); 528] = [(); core::mem::offset_of!(sipa_dev_s, spksw_level)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sipa_err {
    pub owi_set_mode_cnt: u64, // offset=0
    pub owi_set_mode_err_cnt: u64, // offset=8
    pub owi_write_err_cnt: u64, // offset=16
    pub owi_polarity_err_cnt: u64, // offset=24
    pub owi_max_retry_cnt: u64, // offset=32
    pub owi_max_gap: u64, // offset=40
    pub owi_max_deviation: u64, // offset=48
    pub owi_write_data_err_cnt: u64, // offset=56
    pub owi_write_data_cnt: u64, // offset=64
}
unsafe impl Sync for sipa_err {}
const _: [(); 72] = [(); core::mem::size_of::<sipa_err>()];
const _: [(); 8] = [(); core::mem::align_of::<sipa_err>()];
const _: [(); 0] = [(); core::mem::offset_of!(sipa_err, owi_set_mode_cnt)];
const _: [(); 8] = [(); core::mem::offset_of!(sipa_err, owi_set_mode_err_cnt)];
const _: [(); 16] = [(); core::mem::offset_of!(sipa_err, owi_write_err_cnt)];
const _: [(); 24] = [(); core::mem::offset_of!(sipa_err, owi_polarity_err_cnt)];
const _: [(); 32] = [(); core::mem::offset_of!(sipa_err, owi_max_retry_cnt)];
const _: [(); 40] = [(); core::mem::offset_of!(sipa_err, owi_max_gap)];
const _: [(); 48] = [(); core::mem::offset_of!(sipa_err, owi_max_deviation)];
const _: [(); 56] = [(); core::mem::offset_of!(sipa_err, owi_write_data_err_cnt)];
const _: [(); 64] = [(); core::mem::offset_of!(sipa_err, owi_write_data_cnt)];

// kernel-abi | clang sizeof=272 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_ctl_elem_info {
    _pad_0: [u8; 272],
}
unsafe impl Sync for snd_ctl_elem_info {}
const _: [(); 272] = [(); core::mem::size_of::<snd_ctl_elem_info>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_ctl_elem_info>()];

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
    pub tlv: __anon_rec_ef5477240c90, // offset=64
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
const _: [(); 64] = [(); core::mem::offset_of!(snd_kcontrol_new, tlv)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_kcontrol_new, private_value)];

// kernel-abi | clang sizeof=608 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_pcm_hw_params {
    _pad_0: [u8; 608],
}
unsafe impl Sync for snd_pcm_hw_params {}
const _: [(); 608] = [(); core::mem::size_of::<snd_pcm_hw_params>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_pcm_hw_params>()];

// kernel-abi | clang sizeof=352 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_pcm_substream {
    _pad_0: [u8; 28],
    pub name: [u8; 32], // offset=28
    pub stream: i32, // offset=60
    _pad_1: [u8; 288],
}
unsafe impl Sync for snd_pcm_substream {}
const _: [(); 352] = [(); core::mem::size_of::<snd_pcm_substream>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_pcm_substream>()];
const _: [(); 28] = [(); core::mem::offset_of!(snd_pcm_substream, name)];
const _: [(); 60] = [(); core::mem::offset_of!(snd_pcm_substream, stream)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_aux_dev {
    pub dlc: snd_soc_dai_link_component, // offset=0
    pub init: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=40
}
unsafe impl Sync for snd_soc_aux_dev {}
const _: [(); 48] = [(); core::mem::size_of::<snd_soc_aux_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_aux_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_aux_dev, dlc)];
const _: [(); 40] = [(); core::mem::offset_of!(snd_soc_aux_dev, init)];

// kernel-abi | clang sizeof=624 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_card {
    _pad_0: [u8; 48],
    pub dev: *mut device, // offset=48
    _pad_1: [u8; 224],
    pub codec_conf: *mut snd_soc_codec_conf, // offset=280
    pub num_configs: i32, // offset=288
    _pad_2: [u8; 4],
    pub aux_dev: *mut snd_soc_aux_dev, // offset=296
    pub num_aux_devs: i32, // offset=304
    _pad_3: [u8; 316],
}
unsafe impl Sync for snd_soc_card {}
const _: [(); 624] = [(); core::mem::size_of::<snd_soc_card>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_card>()];
const _: [(); 48] = [(); core::mem::offset_of!(snd_soc_card, dev)];
const _: [(); 280] = [(); core::mem::offset_of!(snd_soc_card, codec_conf)];
const _: [(); 288] = [(); core::mem::offset_of!(snd_soc_card, num_configs)];
const _: [(); 296] = [(); core::mem::offset_of!(snd_soc_card, aux_dev)];
const _: [(); 304] = [(); core::mem::offset_of!(snd_soc_card, num_aux_devs)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_codec { _opaque: [u8; 0] }
unsafe impl Sync for snd_soc_codec {}

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_codec_conf {
    pub dlc: snd_soc_dai_link_component, // offset=0
    pub name_prefix: *const u8, // offset=40
}
unsafe impl Sync for snd_soc_codec_conf {}
const _: [(); 48] = [(); core::mem::size_of::<snd_soc_codec_conf>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_codec_conf>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_codec_conf, dlc)];
const _: [(); 40] = [(); core::mem::offset_of!(snd_soc_codec_conf, name_prefix)];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_soc_component {
    _pad_0: [u8; 256],
}
unsafe impl Sync for snd_soc_component {}
const _: [(); 256] = [(); core::mem::size_of::<snd_soc_component>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_component>()];

// kernel-abi | clang sizeof=392 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_component_driver {
    _pad_0: [u8; 8],
    pub controls: *const snd_kcontrol_new, // offset=8
    pub num_controls: u32, // offset=16
    _pad_1: [u8; 4],
    pub dapm_widgets: *const snd_soc_dapm_widget, // offset=24
    pub num_dapm_widgets: u32, // offset=32
    _pad_2: [u8; 4],
    pub dapm_routes: *const snd_soc_dapm_route, // offset=40
    pub num_dapm_routes: u32, // offset=48
    _pad_3: [u8; 4],
    pub probe: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=56
    _pad_4: [u8; 8],
    pub remove: Option<unsafe extern "C" fn(*mut snd_soc_component)>, // offset=72
    _pad_5: [u8; 16],
    pub read: Option<unsafe extern "C" fn(*mut snd_soc_component, u32) -> u32>, // offset=96
    pub write: Option<unsafe extern "C" fn(*mut snd_soc_component, u32, u32) -> i32>, // offset=104
    _pad_6: [u8; 280],
}
unsafe impl Sync for snd_soc_component_driver {}
const _: [(); 392] = [(); core::mem::size_of::<snd_soc_component_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_component_driver>()];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_component_driver, controls)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_component_driver, num_controls)];
const _: [(); 24] = [(); core::mem::offset_of!(snd_soc_component_driver, dapm_widgets)];
const _: [(); 32] = [(); core::mem::offset_of!(snd_soc_component_driver, num_dapm_widgets)];
const _: [(); 40] = [(); core::mem::offset_of!(snd_soc_component_driver, dapm_routes)];
const _: [(); 48] = [(); core::mem::offset_of!(snd_soc_component_driver, num_dapm_routes)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_soc_component_driver, probe)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_soc_component_driver, remove)];
const _: [(); 96] = [(); core::mem::offset_of!(snd_soc_component_driver, read)];
const _: [(); 104] = [(); core::mem::offset_of!(snd_soc_component_driver, write)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 104],
    pub component: *mut snd_soc_component, // offset=112
    _pad_1: [u8; 64],
}
unsafe impl Sync for snd_soc_dai {}
const _: [(); 184] = [(); core::mem::size_of::<snd_soc_dai>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dai, name)];
const _: [(); 112] = [(); core::mem::offset_of!(snd_soc_dai, component)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai_driver {
    pub name: *const u8, // offset=0
    pub id: u32, // offset=8
    _pad_0: [u8; 76],
    pub ops: *const snd_soc_dai_ops, // offset=88
    _pad_1: [u8; 8],
    pub capture: snd_soc_pcm_stream, // offset=104
    pub playback: snd_soc_pcm_stream, // offset=152
    _pad_2: [u8; 8],
}
unsafe impl Sync for snd_soc_dai_driver {}
const _: [(); 208] = [(); core::mem::size_of::<snd_soc_dai_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dai_driver, name)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_dai_driver, id)];
const _: [(); 88] = [(); core::mem::offset_of!(snd_soc_dai_driver, ops)];
const _: [(); 104] = [(); core::mem::offset_of!(snd_soc_dai_driver, capture)];
const _: [(); 152] = [(); core::mem::offset_of!(snd_soc_dai_driver, playback)];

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

// kernel-abi | clang sizeof=224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai_ops {
    _pad_0: [u8; 64],
    pub set_fmt: Option<unsafe extern "C" fn(*mut snd_soc_dai, u32) -> i32>, // offset=64
    _pad_1: [u8; 64],
    pub mute_stream: Option<unsafe extern "C" fn(*mut snd_soc_dai, i32, i32) -> i32>, // offset=136
    pub startup: Option<unsafe extern "C" fn(*mut snd_pcm_substream, *mut snd_soc_dai) -> i32>, // offset=144
    _pad_2: [u8; 8],
    pub hw_params: Option<unsafe extern "C" fn(*mut snd_pcm_substream, *mut snd_pcm_hw_params, *mut snd_soc_dai) -> i32>, // offset=160
    _pad_3: [u8; 56],
}
unsafe impl Sync for snd_soc_dai_ops {}
const _: [(); 224] = [(); core::mem::size_of::<snd_soc_dai_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai_ops>()];
const _: [(); 64] = [(); core::mem::offset_of!(snd_soc_dai_ops, set_fmt)];
const _: [(); 136] = [(); core::mem::offset_of!(snd_soc_dai_ops, mute_stream)];
const _: [(); 144] = [(); core::mem::offset_of!(snd_soc_dai_ops, startup)];
const _: [(); 160] = [(); core::mem::offset_of!(snd_soc_dai_ops, hw_params)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dapm_context { _opaque: [u8; 0] }
unsafe impl Sync for snd_soc_dapm_context {}

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dapm_route {
    pub sink: *const u8, // offset=0
    pub control: *const u8, // offset=8
    pub source: *const u8, // offset=16
    _pad_0: [u8; 72],
}
unsafe impl Sync for snd_soc_dapm_route {}
const _: [(); 96] = [(); core::mem::size_of::<snd_soc_dapm_route>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dapm_route>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dapm_route, sink)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_dapm_route, control)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_dapm_route, source)];

// kernel-abi | clang sizeof=320 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dapm_widget {
    pub id: u32, // offset=0
    _pad_0: [u8; 4],
    pub name: *const u8, // offset=8
    pub sname: *const u8, // offset=16
    _pad_1: [u8; 16],
    pub dapm: *mut snd_soc_dapm_context, // offset=40
    _pad_2: [u8; 24],
    pub reg: i32, // offset=72
    pub shift: u8, // offset=76
    _pad_3: [u8; 3],
    pub mask: u32, // offset=80
    pub on_val: u32, // offset=84
    pub off_val: u32, // offset=88
    _pad_4: [u8; 20],
    pub event_flags: u16, // offset=112
    _pad_5: [u8; 6],
    pub event: Option<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>, // offset=120
    pub num_kcontrols: i32, // offset=128
    _pad_6: [u8; 4],
    pub kcontrol_news: *const snd_kcontrol_new, // offset=136
    _pad_7: [u8; 168],
    pub channel: i32, // offset=312
    _pad_8: [u8; 4],
}
unsafe impl Sync for snd_soc_dapm_widget {}
const _: [(); 320] = [(); core::mem::size_of::<snd_soc_dapm_widget>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dapm_widget>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dapm_widget, id)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_dapm_widget, name)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_dapm_widget, sname)];
const _: [(); 40] = [(); core::mem::offset_of!(snd_soc_dapm_widget, dapm)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_soc_dapm_widget, reg)];
const _: [(); 76] = [(); core::mem::offset_of!(snd_soc_dapm_widget, shift)];
const _: [(); 80] = [(); core::mem::offset_of!(snd_soc_dapm_widget, mask)];
const _: [(); 84] = [(); core::mem::offset_of!(snd_soc_dapm_widget, on_val)];
const _: [(); 88] = [(); core::mem::offset_of!(snd_soc_dapm_widget, off_val)];
const _: [(); 112] = [(); core::mem::offset_of!(snd_soc_dapm_widget, event_flags)];
const _: [(); 120] = [(); core::mem::offset_of!(snd_soc_dapm_widget, event)];
const _: [(); 128] = [(); core::mem::offset_of!(snd_soc_dapm_widget, num_kcontrols)];
const _: [(); 136] = [(); core::mem::offset_of!(snd_soc_dapm_widget, kcontrol_news)];
const _: [(); 312] = [(); core::mem::offset_of!(snd_soc_dapm_widget, channel)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_pcm_stream {
    pub stream_name: *const u8, // offset=0
    pub formats: u64, // offset=8
    _pad_0: [u8; 4],
    pub rates: u32, // offset=20
    _pad_1: [u8; 8],
    pub channels_min: u32, // offset=32
    pub channels_max: u32, // offset=36
    _pad_2: [u8; 8],
}
unsafe impl Sync for snd_soc_pcm_stream {}
const _: [(); 48] = [(); core::mem::size_of::<snd_soc_pcm_stream>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_pcm_stream>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_pcm_stream, stream_name)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_pcm_stream, formats)];
const _: [(); 20] = [(); core::mem::offset_of!(snd_soc_pcm_stream, rates)];
const _: [(); 32] = [(); core::mem::offset_of!(snd_soc_pcm_stream, channels_min)];
const _: [(); 36] = [(); core::mem::offset_of!(snd_soc_pcm_stream, channels_max)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct soc_bytes_ext {
    pub max: i32, // offset=0
    _pad_0: [u8; 68],
    pub get: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut u32, u32) -> i32>, // offset=72
    pub put: Option<unsafe extern "C" fn(*mut snd_kcontrol, *const u32, u32) -> i32>, // offset=80
}
unsafe impl Sync for soc_bytes_ext {}
const _: [(); 88] = [(); core::mem::size_of::<soc_bytes_ext>()];
const _: [(); 8] = [(); core::mem::align_of::<soc_bytes_ext>()];
const _: [(); 0] = [(); core::mem::offset_of!(soc_bytes_ext, max)];
const _: [(); 72] = [(); core::mem::offset_of!(soc_bytes_ext, get)];
const _: [(); 80] = [(); core::mem::offset_of!(soc_bytes_ext, put)];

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

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spinlock {
    pub rlock: raw_spinlock, // offset=0
}
unsafe impl Sync for spinlock {}
const _: [(); 4] = [(); core::mem::size_of::<spinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<spinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(spinlock, rlock)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct timer_list {
    _pad_0: [u8; 40],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct timespec64 {
    _pad_0: [u8; 16],
}
unsafe impl Sync for timespec64 {}
const _: [(); 16] = [(); core::mem::size_of::<timespec64>()];
const _: [(); 8] = [(); core::mem::align_of::<timespec64>()];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct workqueue_struct { _opaque: [u8; 0] }
unsafe impl Sync for workqueue_struct {}

