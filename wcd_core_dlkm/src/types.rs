// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdc_regulator {
    pub name: *const u8, // offset=0
    pub min_uV: i32, // offset=8
    pub max_uV: i32, // offset=12
    pub optimum_uA: i32, // offset=16
    pub ondemand: bool, // offset=20
    pub lpm_supported: bool, // offset=21
    pub rem_supported: bool, // offset=22
    pub vote: bool, // offset=23
    pub regulator: *mut regulator, // offset=24
}
unsafe impl Sync for cdc_regulator {}
const _: [(); 32] = [(); core::mem::size_of::<cdc_regulator>()];
const _: [(); 8] = [(); core::mem::align_of::<cdc_regulator>()];
const _: [(); 0] = [(); core::mem::offset_of!(cdc_regulator, name)];
const _: [(); 8] = [(); core::mem::offset_of!(cdc_regulator, min_uV)];
const _: [(); 12] = [(); core::mem::offset_of!(cdc_regulator, max_uV)];
const _: [(); 16] = [(); core::mem::offset_of!(cdc_regulator, optimum_uA)];
const _: [(); 20] = [(); core::mem::offset_of!(cdc_regulator, ondemand)];
const _: [(); 21] = [(); core::mem::offset_of!(cdc_regulator, lpm_supported)];
const _: [(); 22] = [(); core::mem::offset_of!(cdc_regulator, rem_supported)];
const _: [(); 23] = [(); core::mem::offset_of!(cdc_regulator, vote)];
const _: [(); 24] = [(); core::mem::offset_of!(cdc_regulator, regulator)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdc_wcd_supply {
    pub name: *const u8, // offset=0
    pub dev: *mut device, // offset=8
    pub component: *mut snd_soc_component, // offset=16
}
unsafe impl Sync for cdc_wcd_supply {}
const _: [(); 24] = [(); core::mem::size_of::<cdc_wcd_supply>()];
const _: [(); 8] = [(); core::mem::align_of::<cdc_wcd_supply>()];
const _: [(); 0] = [(); core::mem::offset_of!(cdc_wcd_supply, name)];
const _: [(); 8] = [(); core::mem::offset_of!(cdc_wcd_supply, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(cdc_wcd_supply, component)];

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
    _pad_0: [u8; 16],
    pub full_name: *const u8, // offset=16
    _pad_1: [u8; 184],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];
const _: [(); 16] = [(); core::mem::offset_of!(device_node, full_name)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct fwnode_handle {
    _pad_0: [u8; 64],
}
unsafe impl Sync for fwnode_handle {}
const _: [(); 64] = [(); core::mem::size_of::<fwnode_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<fwnode_handle>()];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct irq_chip {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 16],
    pub irq_enable: Option<unsafe extern "C" fn(*mut irq_data)>, // offset=24
    pub irq_disable: Option<unsafe extern "C" fn(*mut irq_data)>, // offset=32
    _pad_1: [u8; 240],
}
unsafe impl Sync for irq_chip {}
const _: [(); 280] = [(); core::mem::size_of::<irq_chip>()];
const _: [(); 8] = [(); core::mem::align_of::<irq_chip>()];
const _: [(); 0] = [(); core::mem::offset_of!(irq_chip, name)];
const _: [(); 24] = [(); core::mem::offset_of!(irq_chip, irq_enable)];
const _: [(); 32] = [(); core::mem::offset_of!(irq_chip, irq_disable)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct irq_data {
    _pad_0: [u8; 56],
}
unsafe impl Sync for irq_data {}
const _: [(); 56] = [(); core::mem::size_of::<irq_data>()];
const _: [(); 8] = [(); core::mem::align_of::<irq_data>()];

// kernel-abi | clang sizeof=512 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct irq_desc {
    _pad_0: [u8; 512],
}
unsafe impl Sync for irq_desc {}
const _: [(); 512] = [(); core::mem::size_of::<irq_desc>()];
const _: [(); 64] = [(); core::mem::align_of::<irq_desc>()];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct irq_domain {
    _pad_0: [u8; 176],
}
unsafe impl Sync for irq_domain {}
const _: [(); 176] = [(); core::mem::size_of::<irq_domain>()];
const _: [(); 8] = [(); core::mem::align_of::<irq_domain>()];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct irq_domain_ops {
    _pad_0: [u8; 16],
    pub map: Option<unsafe extern "C" fn(*mut irq_domain, u32, u64) -> i32>, // offset=16
    _pad_1: [u8; 64],
}
unsafe impl Sync for irq_domain_ops {}
const _: [(); 88] = [(); core::mem::size_of::<irq_domain_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<irq_domain_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(irq_domain_ops, map)];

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

// module-local | clang sizeof=312 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cdc_pinctrl_info {
    pub pinctrl: *mut pinctrl, // offset=0
    pub pinctrl_active: *mut pinctrl_state, // offset=8
    pub pinctrl_sleep: *mut pinctrl_state, // offset=16
    pub pinctrl_alt_active: *mut pinctrl_state, // offset=24
    pub gpio: i32, // offset=32
    pub state: bool, // offset=36
    _pad_0: [u8; 3],
    pub tlmm_gpio: [u32; 16], // offset=40
    pub chip_wakeup_register: [*mut u8; 16], // offset=104
    pub chip_wakeup_maskbit: [u32; 16], // offset=232
    pub count: u32, // offset=296
    pub wakeup_reg_count: u32, // offset=300
    pub wakeup_capable: bool, // offset=304
    pub chip_wakeup_reg: bool, // offset=305
    _pad_1: [u8; 6],
}
unsafe impl Sync for msm_cdc_pinctrl_info {}
const _: [(); 312] = [(); core::mem::size_of::<msm_cdc_pinctrl_info>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_cdc_pinctrl_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cdc_pinctrl_info, pinctrl)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_cdc_pinctrl_info, pinctrl_active)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_cdc_pinctrl_info, pinctrl_sleep)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_cdc_pinctrl_info, pinctrl_alt_active)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_cdc_pinctrl_info, gpio)];
const _: [(); 36] = [(); core::mem::offset_of!(msm_cdc_pinctrl_info, state)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_cdc_pinctrl_info, tlmm_gpio)];
const _: [(); 104] = [(); core::mem::offset_of!(msm_cdc_pinctrl_info, chip_wakeup_register)];
const _: [(); 232] = [(); core::mem::offset_of!(msm_cdc_pinctrl_info, chip_wakeup_maskbit)];
const _: [(); 296] = [(); core::mem::offset_of!(msm_cdc_pinctrl_info, count)];
const _: [(); 300] = [(); core::mem::offset_of!(msm_cdc_pinctrl_info, wakeup_reg_count)];
const _: [(); 304] = [(); core::mem::offset_of!(msm_cdc_pinctrl_info, wakeup_capable)];
const _: [(); 305] = [(); core::mem::offset_of!(msm_cdc_pinctrl_info, chip_wakeup_reg)];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regmap { _opaque: [u8; 0] }
unsafe impl Sync for regmap {}

// kernel-abi | clang sizeof=168 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct regmap_irq_chip {
    _pad_0: [u8; 168],
}
unsafe impl Sync for regmap_irq_chip {}
const _: [(); 168] = [(); core::mem::size_of::<regmap_irq_chip>()];
const _: [(); 8] = [(); core::mem::align_of::<regmap_irq_chip>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regmap_irq_chip_data { _opaque: [u8; 0] }
unsafe impl Sync for regmap_irq_chip_data {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator { _opaque: [u8; 0] }
unsafe impl Sync for regulator {}

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator_bulk_data {
    pub supply: *const u8, // offset=0
    pub consumer: *mut regulator, // offset=8
    _pad_0: [u8; 8],
}
unsafe impl Sync for regulator_bulk_data {}
const _: [(); 24] = [(); core::mem::size_of::<regulator_bulk_data>()];
const _: [(); 8] = [(); core::mem::align_of::<regulator_bulk_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(regulator_bulk_data, supply)];
const _: [(); 8] = [(); core::mem::offset_of!(regulator_bulk_data, consumer)];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_component {
    _pad_0: [u8; 16],
    pub dev: *mut device, // offset=16
    _pad_1: [u8; 232],
}
unsafe impl Sync for snd_soc_component {}
const _: [(); 256] = [(); core::mem::size_of::<snd_soc_component>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_component>()];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_component, dev)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dapm_context { _opaque: [u8; 0] }
unsafe impl Sync for snd_soc_dapm_context {}

// kernel-abi | clang sizeof=272 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wcd9xxx_core_resource {
    _pad_0: [u8; 272],
}
unsafe impl Sync for wcd9xxx_core_resource {}
const _: [(); 272] = [(); core::mem::size_of::<wcd9xxx_core_resource>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd9xxx_core_resource>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd_irq_info {
    pub wcd_regmap_irq_chip: *mut regmap_irq_chip, // offset=0
    pub codec_name: *mut u8, // offset=8
    pub regmap: *mut regmap, // offset=16
    pub irq_chip: *mut regmap_irq_chip_data, // offset=24
    pub dev: *mut device, // offset=32
}
unsafe impl Sync for wcd_irq_info {}
const _: [(); 40] = [(); core::mem::size_of::<wcd_irq_info>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd_irq_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd_irq_info, wcd_regmap_irq_chip)];
const _: [(); 8] = [(); core::mem::offset_of!(wcd_irq_info, codec_name)];
const _: [(); 16] = [(); core::mem::offset_of!(wcd_irq_info, regmap)];
const _: [(); 24] = [(); core::mem::offset_of!(wcd_irq_info, irq_chip)];
const _: [(); 32] = [(); core::mem::offset_of!(wcd_irq_info, dev)];

