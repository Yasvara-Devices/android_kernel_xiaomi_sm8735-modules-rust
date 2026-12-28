// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum regcache_type
pub const REGCACHE_NONE: u32 = 0 as u32;
pub const REGCACHE_RBTREE: u32 = 1 as u32;
pub const REGCACHE_FLAT: u32 = 2 as u32;
pub const REGCACHE_MAPLE: u32 = 3 as u32;
pub const REGCACHE_FLAT_S: u32 = 4 as u32;

// enum regmap_endian
pub const REGMAP_ENDIAN_DEFAULT: u32 = 0 as u32;
pub const REGMAP_ENDIAN_BIG: u32 = 1 as u32;
pub const REGMAP_ENDIAN_LITTLE: u32 = 2 as u32;
pub const REGMAP_ENDIAN_NATIVE: u32 = 3 as u32;

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0f1f3c4878d6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0f1f3c4878d6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0f1f3c4878d6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0f1f3c4878d6>()];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_e44448789352 {
    pub ops: *const snd_info_entry_ops,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_e44448789352 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_e44448789352>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_e44448789352>()];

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

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct blocking_notifier_head {
    pub rwsem: rw_semaphore, // offset=0
    pub head: *mut notifier_block, // offset=32
}
unsafe impl Sync for blocking_notifier_head {}
const _: [(); 40] = [(); core::mem::size_of::<blocking_notifier_head>()];
const _: [(); 8] = [(); core::mem::align_of::<blocking_notifier_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(blocking_notifier_head, rwsem)];
const _: [(); 32] = [(); core::mem::offset_of!(blocking_notifier_head, head)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

// module-local | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct comp_coeff_val {
    pub lsb: u8, // offset=0
    pub msb: u8, // offset=1
}
unsafe impl Sync for comp_coeff_val {}
const _: [(); 2] = [(); core::mem::size_of::<comp_coeff_val>()];
const _: [(); 1] = [(); core::mem::align_of::<comp_coeff_val>()];
const _: [(); 0] = [(); core::mem::offset_of!(comp_coeff_val, lsb)];
const _: [(); 1] = [(); core::mem::offset_of!(comp_coeff_val, msb)];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 64],
    pub parent: *mut device, // offset=64
    _pad_1: [u8; 40],
    pub platform_data: *mut core::ffi::c_void, // offset=112
    _pad_2: [u8; 592],
    pub of_node: *mut device_node, // offset=712
    _pad_3: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 64] = [(); core::mem::offset_of!(device, parent)];
const _: [(); 112] = [(); core::mem::offset_of!(device, platform_data)];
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
    _pad_3: [u8; 104],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 16] = [(); core::mem::offset_of!(device_driver, owner)];
const _: [(); 32] = [(); core::mem::offset_of!(device_driver, suppress_bind_attrs)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_node {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 200],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_node, name)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 176],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 560],
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];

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

// module-local | clang sizeof=240 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lpass_cdc_clk_rsc {
    pub dev: *mut device, // offset=0
    pub rsc_clk_lock: mutex, // offset=8
    pub fs_gen_lock: mutex, // offset=32
    pub clk: [*mut clk; 8], // offset=56
    pub clk_cnt: [i32; 8], // offset=120
    pub reg_seq_en_cnt: i32, // offset=152
    pub va_tx_clk_cnt: i32, // offset=156
    pub dev_up: bool, // offset=160
    pub dev_up_gfmux: bool, // offset=161
    _pad_0: [u8; 2],
    pub num_fs_reg: u32, // offset=164
    pub fs_gen_seq: *mut u32, // offset=168
    pub default_clk_id: [i32; 8], // offset=176
    pub regmap: *mut regmap, // offset=208
    pub rx_clk_muxsel: *mut u8, // offset=216
    pub wsa_clk_muxsel: *mut u8, // offset=224
    pub va_clk_muxsel: *mut u8, // offset=232
}
unsafe impl Sync for lpass_cdc_clk_rsc {}
const _: [(); 240] = [(); core::mem::size_of::<lpass_cdc_clk_rsc>()];
const _: [(); 8] = [(); core::mem::align_of::<lpass_cdc_clk_rsc>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpass_cdc_clk_rsc, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(lpass_cdc_clk_rsc, rsc_clk_lock)];
const _: [(); 32] = [(); core::mem::offset_of!(lpass_cdc_clk_rsc, fs_gen_lock)];
const _: [(); 56] = [(); core::mem::offset_of!(lpass_cdc_clk_rsc, clk)];
const _: [(); 120] = [(); core::mem::offset_of!(lpass_cdc_clk_rsc, clk_cnt)];
const _: [(); 152] = [(); core::mem::offset_of!(lpass_cdc_clk_rsc, reg_seq_en_cnt)];
const _: [(); 156] = [(); core::mem::offset_of!(lpass_cdc_clk_rsc, va_tx_clk_cnt)];
const _: [(); 160] = [(); core::mem::offset_of!(lpass_cdc_clk_rsc, dev_up)];
const _: [(); 161] = [(); core::mem::offset_of!(lpass_cdc_clk_rsc, dev_up_gfmux)];
const _: [(); 164] = [(); core::mem::offset_of!(lpass_cdc_clk_rsc, num_fs_reg)];
const _: [(); 168] = [(); core::mem::offset_of!(lpass_cdc_clk_rsc, fs_gen_seq)];
const _: [(); 176] = [(); core::mem::offset_of!(lpass_cdc_clk_rsc, default_clk_id)];
const _: [(); 208] = [(); core::mem::offset_of!(lpass_cdc_clk_rsc, regmap)];
const _: [(); 216] = [(); core::mem::offset_of!(lpass_cdc_clk_rsc, rx_clk_muxsel)];
const _: [(); 224] = [(); core::mem::offset_of!(lpass_cdc_clk_rsc, wsa_clk_muxsel)];
const _: [(); 232] = [(); core::mem::offset_of!(lpass_cdc_clk_rsc, va_clk_muxsel)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lpass_cdc_comp_setting {
    pub upper_gain_int: i32, // offset=0
    pub lower_gain_int: i32, // offset=4
    pub ana_addr_map: i32, // offset=8
}
unsafe impl Sync for lpass_cdc_comp_setting {}
const _: [(); 12] = [(); core::mem::size_of::<lpass_cdc_comp_setting>()];
const _: [(); 4] = [(); core::mem::align_of::<lpass_cdc_comp_setting>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpass_cdc_comp_setting, upper_gain_int)];
const _: [(); 4] = [(); core::mem::offset_of!(lpass_cdc_comp_setting, lower_gain_int)];
const _: [(); 8] = [(); core::mem::offset_of!(lpass_cdc_comp_setting, ana_addr_map)];

// module-local | clang sizeof=1016 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lpass_cdc_priv {
    pub dev: *mut device, // offset=0
    pub component: *mut snd_soc_component, // offset=8
    pub regmap: *mut regmap, // offset=16
    pub macro_lock: mutex, // offset=24
    pub io_lock: mutex, // offset=48
    pub clk_lock: mutex, // offset=72
    pub vote_lock: mutex, // offset=96
    pub va_without_decimation: bool, // offset=120
    pub macros_supported: [bool; 5], // offset=121
    pub dev_up: bool, // offset=126
    pub pre_dev_up: bool, // offset=127
    pub initial_boot: bool, // offset=128
    _pad_0: [u8; 7],
    pub macro_params: [macro_ops; 5], // offset=136
    pub lpass_cdc_dais: *mut snd_soc_dai_driver, // offset=696
    pub num_dais: u16, // offset=704
    pub num_macros_registered: u16, // offset=706
    pub num_macros: u16, // offset=708
    pub current_mclk_mux_macro: [u16; 5], // offset=710
    pub lpass_cdc_add_child_devices_work: work_struct, // offset=720
    pub version: u32, // offset=752
    _pad_1: [u8; 4],
    pub lpass_core_hw_vote: *mut clk, // offset=760
    pub lpass_audio_hw_vote: *mut clk, // offset=768
    pub core_hw_vote_count: i32, // offset=776
    pub core_audio_vote_count: i32, // offset=780
    pub core_clk_vote_count: i32, // offset=784
    _pad_2: [u8; 4],
    pub entry: *mut snd_info_entry, // offset=792
    pub version_entry: *mut snd_info_entry, // offset=800
    pub read_dev: Option<unsafe extern "C" fn(*mut lpass_cdc_priv, u16, u16, *mut u8) -> i32>, // offset=808
    pub write_dev: Option<unsafe extern "C" fn(*mut lpass_cdc_priv, u16, u16, u8) -> i32>, // offset=816
    pub pdev_child_devices: [*mut platform_device; 6], // offset=824
    pub child_count: u16, // offset=872
    _pad_3: [u8; 6],
    pub plat_data: wcd_ctrl_platform_data, // offset=880
    pub wcd_dev: *mut device, // offset=904
    pub notifier: blocking_notifier_head, // offset=912
    pub clk_dev: *mut device, // offset=952
    pub rsc_clk_cb: Option<unsafe extern "C" fn(*mut device, u16) -> i32>, // offset=960
    pub dmic_0_1_tx_clk_cnt: i32, // offset=968
    pub dmic_2_3_tx_clk_cnt: i32, // offset=972
    pub dmic_4_5_tx_clk_cnt: i32, // offset=976
    pub dmic_6_7_tx_clk_cnt: i32, // offset=980
    pub dmic_0_1_va_clk_cnt: i32, // offset=984
    pub dmic_2_3_va_clk_cnt: i32, // offset=988
    pub dmic_4_5_va_clk_cnt: i32, // offset=992
    pub dmic_6_7_va_clk_cnt: i32, // offset=996
    pub dmic_0_1_clk_div: u8, // offset=1000
    pub dmic_2_3_clk_div: u8, // offset=1001
    pub dmic_4_5_clk_div: u8, // offset=1002
    pub dmic_6_7_clk_div: u8, // offset=1003
    _pad_4: [u8; 4],
    pub lpass_cdc_proc_entry: *mut proc_dir_entry, // offset=1008
}
unsafe impl Sync for lpass_cdc_priv {}
const _: [(); 1016] = [(); core::mem::size_of::<lpass_cdc_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<lpass_cdc_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpass_cdc_priv, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(lpass_cdc_priv, component)];
const _: [(); 16] = [(); core::mem::offset_of!(lpass_cdc_priv, regmap)];
const _: [(); 24] = [(); core::mem::offset_of!(lpass_cdc_priv, macro_lock)];
const _: [(); 48] = [(); core::mem::offset_of!(lpass_cdc_priv, io_lock)];
const _: [(); 72] = [(); core::mem::offset_of!(lpass_cdc_priv, clk_lock)];
const _: [(); 96] = [(); core::mem::offset_of!(lpass_cdc_priv, vote_lock)];
const _: [(); 120] = [(); core::mem::offset_of!(lpass_cdc_priv, va_without_decimation)];
const _: [(); 121] = [(); core::mem::offset_of!(lpass_cdc_priv, macros_supported)];
const _: [(); 126] = [(); core::mem::offset_of!(lpass_cdc_priv, dev_up)];
const _: [(); 127] = [(); core::mem::offset_of!(lpass_cdc_priv, pre_dev_up)];
const _: [(); 128] = [(); core::mem::offset_of!(lpass_cdc_priv, initial_boot)];
const _: [(); 136] = [(); core::mem::offset_of!(lpass_cdc_priv, macro_params)];
const _: [(); 696] = [(); core::mem::offset_of!(lpass_cdc_priv, lpass_cdc_dais)];
const _: [(); 704] = [(); core::mem::offset_of!(lpass_cdc_priv, num_dais)];
const _: [(); 706] = [(); core::mem::offset_of!(lpass_cdc_priv, num_macros_registered)];
const _: [(); 708] = [(); core::mem::offset_of!(lpass_cdc_priv, num_macros)];
const _: [(); 710] = [(); core::mem::offset_of!(lpass_cdc_priv, current_mclk_mux_macro)];
const _: [(); 720] = [(); core::mem::offset_of!(lpass_cdc_priv, lpass_cdc_add_child_devices_work)];
const _: [(); 752] = [(); core::mem::offset_of!(lpass_cdc_priv, version)];
const _: [(); 760] = [(); core::mem::offset_of!(lpass_cdc_priv, lpass_core_hw_vote)];
const _: [(); 768] = [(); core::mem::offset_of!(lpass_cdc_priv, lpass_audio_hw_vote)];
const _: [(); 776] = [(); core::mem::offset_of!(lpass_cdc_priv, core_hw_vote_count)];
const _: [(); 780] = [(); core::mem::offset_of!(lpass_cdc_priv, core_audio_vote_count)];
const _: [(); 784] = [(); core::mem::offset_of!(lpass_cdc_priv, core_clk_vote_count)];
const _: [(); 792] = [(); core::mem::offset_of!(lpass_cdc_priv, entry)];
const _: [(); 800] = [(); core::mem::offset_of!(lpass_cdc_priv, version_entry)];
const _: [(); 808] = [(); core::mem::offset_of!(lpass_cdc_priv, read_dev)];
const _: [(); 816] = [(); core::mem::offset_of!(lpass_cdc_priv, write_dev)];
const _: [(); 824] = [(); core::mem::offset_of!(lpass_cdc_priv, pdev_child_devices)];
const _: [(); 872] = [(); core::mem::offset_of!(lpass_cdc_priv, child_count)];
const _: [(); 880] = [(); core::mem::offset_of!(lpass_cdc_priv, plat_data)];
const _: [(); 904] = [(); core::mem::offset_of!(lpass_cdc_priv, wcd_dev)];
const _: [(); 912] = [(); core::mem::offset_of!(lpass_cdc_priv, notifier)];
const _: [(); 952] = [(); core::mem::offset_of!(lpass_cdc_priv, clk_dev)];
const _: [(); 960] = [(); core::mem::offset_of!(lpass_cdc_priv, rsc_clk_cb)];
const _: [(); 968] = [(); core::mem::offset_of!(lpass_cdc_priv, dmic_0_1_tx_clk_cnt)];
const _: [(); 972] = [(); core::mem::offset_of!(lpass_cdc_priv, dmic_2_3_tx_clk_cnt)];
const _: [(); 976] = [(); core::mem::offset_of!(lpass_cdc_priv, dmic_4_5_tx_clk_cnt)];
const _: [(); 980] = [(); core::mem::offset_of!(lpass_cdc_priv, dmic_6_7_tx_clk_cnt)];
const _: [(); 984] = [(); core::mem::offset_of!(lpass_cdc_priv, dmic_0_1_va_clk_cnt)];
const _: [(); 988] = [(); core::mem::offset_of!(lpass_cdc_priv, dmic_2_3_va_clk_cnt)];
const _: [(); 992] = [(); core::mem::offset_of!(lpass_cdc_priv, dmic_4_5_va_clk_cnt)];
const _: [(); 996] = [(); core::mem::offset_of!(lpass_cdc_priv, dmic_6_7_va_clk_cnt)];
const _: [(); 1000] = [(); core::mem::offset_of!(lpass_cdc_priv, dmic_0_1_clk_div)];
const _: [(); 1001] = [(); core::mem::offset_of!(lpass_cdc_priv, dmic_2_3_clk_div)];
const _: [(); 1002] = [(); core::mem::offset_of!(lpass_cdc_priv, dmic_4_5_clk_div)];
const _: [(); 1003] = [(); core::mem::offset_of!(lpass_cdc_priv, dmic_6_7_clk_div)];
const _: [(); 1008] = [(); core::mem::offset_of!(lpass_cdc_priv, lpass_cdc_proc_entry)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct macro_ops {
    pub init: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=0
    pub exit: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=8
    pub num_dais: u16, // offset=16
    _pad_0: [u8; 6],
    pub dev: *mut device, // offset=24
    pub dai_ptr: *mut snd_soc_dai_driver, // offset=32
    pub mclk_fn: Option<unsafe extern "C" fn(*mut device, bool) -> i32>, // offset=40
    pub event_handler: Option<unsafe extern "C" fn(*mut snd_soc_component, u16, u32) -> i32>, // offset=48
    pub reg_wake_irq: Option<unsafe extern "C" fn(*mut snd_soc_component, u32) -> i32>, // offset=56
    pub set_port_map: Option<unsafe extern "C" fn(*mut snd_soc_component, u32, u32, *mut core::ffi::c_void) -> i32>, // offset=64
    pub clk_div_get: Option<unsafe extern "C" fn(*mut snd_soc_component, u32) -> i32>, // offset=72
    pub reg_evt_listener: Option<unsafe extern "C" fn(*mut snd_soc_component, bool) -> i32>, // offset=80
    pub clk_enable: Option<unsafe extern "C" fn(*mut snd_soc_component, bool) -> i32>, // offset=88
    pub io_base: *mut u8, // offset=96
    pub clk_id_req: u16, // offset=104
    pub default_clk_id: u16, // offset=106
    _pad_1: [u8; 4],
}
unsafe impl Sync for macro_ops {}
const _: [(); 112] = [(); core::mem::size_of::<macro_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<macro_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(macro_ops, init)];
const _: [(); 8] = [(); core::mem::offset_of!(macro_ops, exit)];
const _: [(); 16] = [(); core::mem::offset_of!(macro_ops, num_dais)];
const _: [(); 24] = [(); core::mem::offset_of!(macro_ops, dev)];
const _: [(); 32] = [(); core::mem::offset_of!(macro_ops, dai_ptr)];
const _: [(); 40] = [(); core::mem::offset_of!(macro_ops, mclk_fn)];
const _: [(); 48] = [(); core::mem::offset_of!(macro_ops, event_handler)];
const _: [(); 56] = [(); core::mem::offset_of!(macro_ops, reg_wake_irq)];
const _: [(); 64] = [(); core::mem::offset_of!(macro_ops, set_port_map)];
const _: [(); 72] = [(); core::mem::offset_of!(macro_ops, clk_div_get)];
const _: [(); 80] = [(); core::mem::offset_of!(macro_ops, reg_evt_listener)];
const _: [(); 88] = [(); core::mem::offset_of!(macro_ops, clk_enable)];
const _: [(); 96] = [(); core::mem::offset_of!(macro_ops, io_base)];
const _: [(); 104] = [(); core::mem::offset_of!(macro_ops, clk_id_req)];
const _: [(); 106] = [(); core::mem::offset_of!(macro_ops, default_clk_id)];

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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct notifier_block {
    _pad_0: [u8; 24],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];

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
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct port_params {
    _pad_0: [u8; 12],
}
unsafe impl Sync for port_params {}
const _: [(); 12] = [(); core::mem::size_of::<port_params>()];
const _: [(); 2] = [(); core::mem::align_of::<port_params>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct proc_dir_entry { _opaque: [u8; 0] }
unsafe impl Sync for proc_dir_entry {}

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct proc_ops {
    _pad_0: [u8; 16],
    pub proc_read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=16
    _pad_1: [u8; 64],
}
unsafe impl Sync for proc_ops {}
const _: [(); 88] = [(); core::mem::size_of::<proc_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<proc_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(proc_ops, proc_read)];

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

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct reg_default {
    pub reg: u32, // offset=0
    pub def: u32, // offset=4
}
unsafe impl Sync for reg_default {}
const _: [(); 8] = [(); core::mem::size_of::<reg_default>()];
const _: [(); 4] = [(); core::mem::align_of::<reg_default>()];
const _: [(); 0] = [(); core::mem::offset_of!(reg_default, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(reg_default, def)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regmap { _opaque: [u8; 0] }
unsafe impl Sync for regmap {}

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regmap_bus {
    _pad_0: [u8; 8],
    pub write: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_void, u64) -> i32>, // offset=8
    pub gather_write: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_void, u64, *const core::ffi::c_void, u64) -> i32>, // offset=16
    _pad_1: [u8; 32],
    pub read: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const core::ffi::c_void, u64, *mut core::ffi::c_void, u64) -> i32>, // offset=56
    _pad_2: [u8; 36],
    pub reg_format_endian_default: u32, // offset=100
    pub val_format_endian_default: u32, // offset=104
    _pad_3: [u8; 20],
}
unsafe impl Sync for regmap_bus {}
const _: [(); 128] = [(); core::mem::size_of::<regmap_bus>()];
const _: [(); 8] = [(); core::mem::align_of::<regmap_bus>()];
const _: [(); 8] = [(); core::mem::offset_of!(regmap_bus, write)];
const _: [(); 16] = [(); core::mem::offset_of!(regmap_bus, gather_write)];
const _: [(); 56] = [(); core::mem::offset_of!(regmap_bus, read)];
const _: [(); 100] = [(); core::mem::offset_of!(regmap_bus, reg_format_endian_default)];
const _: [(); 104] = [(); core::mem::offset_of!(regmap_bus, val_format_endian_default)];

// kernel-abi | clang sizeof=328 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regmap_config {
    _pad_0: [u8; 8],
    pub reg_bits: i32, // offset=8
    pub reg_stride: i32, // offset=12
    _pad_1: [u8; 12],
    pub val_bits: i32, // offset=28
    pub writeable_reg: Option<unsafe extern "C" fn(*mut device, u32) -> bool>, // offset=32
    pub readable_reg: Option<unsafe extern "C" fn(*mut device, u32) -> bool>, // offset=40
    pub volatile_reg: Option<unsafe extern "C" fn(*mut device, u32) -> bool>, // offset=48
    _pad_2: [u8; 112],
    pub max_register: u32, // offset=168
    _pad_3: [u8; 52],
    pub reg_defaults: *const reg_default, // offset=224
    pub num_reg_defaults: u32, // offset=232
    _pad_4: [u8; 12],
    pub cache_type: u32, // offset=248
    _pad_5: [u8; 76],
}
unsafe impl Sync for regmap_config {}
const _: [(); 328] = [(); core::mem::size_of::<regmap_config>()];
const _: [(); 8] = [(); core::mem::align_of::<regmap_config>()];
const _: [(); 8] = [(); core::mem::offset_of!(regmap_config, reg_bits)];
const _: [(); 12] = [(); core::mem::offset_of!(regmap_config, reg_stride)];
const _: [(); 28] = [(); core::mem::offset_of!(regmap_config, val_bits)];
const _: [(); 32] = [(); core::mem::offset_of!(regmap_config, writeable_reg)];
const _: [(); 40] = [(); core::mem::offset_of!(regmap_config, readable_reg)];
const _: [(); 48] = [(); core::mem::offset_of!(regmap_config, volatile_reg)];
const _: [(); 168] = [(); core::mem::offset_of!(regmap_config, max_register)];
const _: [(); 224] = [(); core::mem::offset_of!(regmap_config, reg_defaults)];
const _: [(); 232] = [(); core::mem::offset_of!(regmap_config, num_reg_defaults)];
const _: [(); 248] = [(); core::mem::offset_of!(regmap_config, cache_type)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rw_semaphore {
    _pad_0: [u8; 32],
}
unsafe impl Sync for rw_semaphore {}
const _: [(); 32] = [(); core::mem::size_of::<rw_semaphore>()];
const _: [(); 8] = [(); core::mem::align_of::<rw_semaphore>()];

// kernel-abi | clang sizeof=1520 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_card {
    _pad_0: [u8; 1520],
}
unsafe impl Sync for snd_card {}
const _: [(); 1520] = [(); core::mem::size_of::<snd_card>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_card>()];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_info_entry {
    _pad_0: [u8; 8],
    pub mode: u16, // offset=8
    _pad_1: [u8; 6],
    pub size: i64, // offset=16
    pub content: u16, // offset=24
    _pad_2: [u8; 6],
    pub c: __anon_rec_e44448789352, // offset=32
    _pad_3: [u8; 8],
    pub module: *mut module, // offset=56
    pub private_data: *mut core::ffi::c_void, // offset=64
    _pad_4: [u8; 72],
}
unsafe impl Sync for snd_info_entry {}
const _: [(); 144] = [(); core::mem::size_of::<snd_info_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_info_entry>()];
const _: [(); 8] = [(); core::mem::offset_of!(snd_info_entry, mode)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_info_entry, size)];
const _: [(); 24] = [(); core::mem::offset_of!(snd_info_entry, content)];
const _: [(); 32] = [(); core::mem::offset_of!(snd_info_entry, c)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_info_entry, module)];
const _: [(); 64] = [(); core::mem::offset_of!(snd_info_entry, private_data)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_info_entry_ops {
    _pad_0: [u8; 16],
    pub read: Option<unsafe extern "C" fn(*mut snd_info_entry, *mut core::ffi::c_void, *mut file, *mut u8, u64, i64) -> i64>, // offset=16
    _pad_1: [u8; 40],
}
unsafe impl Sync for snd_info_entry_ops {}
const _: [(); 64] = [(); core::mem::size_of::<snd_info_entry_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_info_entry_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(snd_info_entry_ops, read)];

// kernel-abi | clang sizeof=624 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_card {
    _pad_0: [u8; 48],
    pub dev: *mut device, // offset=48
    pub snd_card: *mut snd_card, // offset=56
    _pad_1: [u8; 560],
}
unsafe impl Sync for snd_soc_card {}
const _: [(); 624] = [(); core::mem::size_of::<snd_soc_card>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_card>()];
const _: [(); 48] = [(); core::mem::offset_of!(snd_soc_card, dev)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_soc_card, snd_card)];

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

// kernel-abi | clang sizeof=392 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_component_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 48],
    pub probe: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=56
    _pad_1: [u8; 8],
    pub remove: Option<unsafe extern "C" fn(*mut snd_soc_component)>, // offset=72
    _pad_2: [u8; 312],
}
unsafe impl Sync for snd_soc_component_driver {}
const _: [(); 392] = [(); core::mem::size_of::<snd_soc_component_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_component_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_component_driver, name)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_soc_component_driver, probe)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_soc_component_driver, remove)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_soc_dai_driver {
    _pad_0: [u8; 208],
}
unsafe impl Sync for snd_soc_dai_driver {}
const _: [(); 208] = [(); core::mem::size_of::<snd_soc_dai_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai_driver>()];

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

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd_ctrl_platform_data {
    pub handle: *mut core::ffi::c_void, // offset=0
    pub update_wcd_event: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, u32) -> i32>, // offset=8
    pub register_notifier: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut notifier_block, bool) -> i32>, // offset=16
}
unsafe impl Sync for wcd_ctrl_platform_data {}
const _: [(); 24] = [(); core::mem::size_of::<wcd_ctrl_platform_data>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd_ctrl_platform_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd_ctrl_platform_data, handle)];
const _: [(); 8] = [(); core::mem::offset_of!(wcd_ctrl_platform_data, update_wcd_event)];
const _: [(); 16] = [(); core::mem::offset_of!(wcd_ctrl_platform_data, register_notifier)];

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

