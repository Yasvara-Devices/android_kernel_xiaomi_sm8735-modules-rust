// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum lpi_gpio_func_index
pub const LPI_GPIO_FUNC_INDEX_GPIO: u32 = 0 as u32;
pub const LPI_GPIO_FUNC_INDEX_FUNC1: u32 = 1 as u32;
pub const LPI_GPIO_FUNC_INDEX_FUNC2: u32 = 2 as u32;
pub const LPI_GPIO_FUNC_INDEX_FUNC3: u32 = 3 as u32;
pub const LPI_GPIO_FUNC_INDEX_FUNC4: u32 = 4 as u32;
pub const LPI_GPIO_FUNC_INDEX_FUNC5: u32 = 5 as u32;

// enum pin_config_param
pub const PIN_CONFIG_BIAS_BUS_HOLD: u32 = 0 as u32;
pub const PIN_CONFIG_BIAS_DISABLE: u32 = 1 as u32;
pub const PIN_CONFIG_BIAS_HIGH_IMPEDANCE: u32 = 2 as u32;
pub const PIN_CONFIG_BIAS_PULL_DOWN: u32 = 3 as u32;
pub const PIN_CONFIG_BIAS_PULL_PIN_DEFAULT: u32 = 4 as u32;
pub const PIN_CONFIG_BIAS_PULL_UP: u32 = 5 as u32;
pub const PIN_CONFIG_DRIVE_OPEN_DRAIN: u32 = 6 as u32;
pub const PIN_CONFIG_DRIVE_OPEN_SOURCE: u32 = 7 as u32;
pub const PIN_CONFIG_DRIVE_PUSH_PULL: u32 = 8 as u32;
pub const PIN_CONFIG_DRIVE_STRENGTH: u32 = 9 as u32;
pub const PIN_CONFIG_DRIVE_STRENGTH_UA: u32 = 10 as u32;
pub const PIN_CONFIG_INPUT_DEBOUNCE: u32 = 11 as u32;
pub const PIN_CONFIG_INPUT_DEBOUNCE_NS: u32 = 12 as u32;
pub const PIN_CONFIG_INPUT_ENABLE: u32 = 13 as u32;
pub const PIN_CONFIG_INPUT_SCHMITT: u32 = 14 as u32;
pub const PIN_CONFIG_INPUT_SCHMITT_ENABLE: u32 = 15 as u32;
pub const PIN_CONFIG_INPUT_SCHMITT_UV: u32 = 16 as u32;
pub const PIN_CONFIG_INPUT_VOLTAGE_UV: u32 = 17 as u32;
pub const PIN_CONFIG_MODE_LOW_POWER: u32 = 18 as u32;
pub const PIN_CONFIG_MODE_PWM: u32 = 19 as u32;
pub const PIN_CONFIG_LEVEL: u32 = 20 as u32;
pub const PIN_CONFIG_OUTPUT_ENABLE: u32 = 21 as u32;
pub const PIN_CONFIG_OUTPUT_IMPEDANCE_OHMS: u32 = 22 as u32;
pub const PIN_CONFIG_PERSIST_STATE: u32 = 23 as u32;
pub const PIN_CONFIG_POWER_SOURCE: u32 = 24 as u32;
pub const PIN_CONFIG_SKEW_DELAY: u32 = 25 as u32;
pub const PIN_CONFIG_SKEW_DELAY_INPUT_PS: u32 = 26 as u32;
pub const PIN_CONFIG_SKEW_DELAY_OUTPUT_PS: u32 = 27 as u32;
pub const PIN_CONFIG_SLEEP_HARDWARE_STATE: u32 = 28 as u32;
pub const PIN_CONFIG_SLEW_RATE: u32 = 29 as u32;
pub const PIN_CONFIG_END: u32 = 127 as u32;
pub const PIN_CONFIG_MAX: u32 = 255 as u32;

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 192],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];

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
    _pad_1: [u8; 96],
    pub runtime_suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=160
    pub runtime_resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=168
    pub runtime_idle: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=176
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
const _: [(); 160] = [(); core::mem::offset_of!(dev_pm_ops, runtime_suspend)];
const _: [(); 168] = [(); core::mem::offset_of!(dev_pm_ops, runtime_resume)];
const _: [(); 176] = [(); core::mem::offset_of!(dev_pm_ops, runtime_idle)];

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
    _pad_0: [u8; 24],
    pub suppress_bind_attrs: bool, // offset=32
    _pad_1: [u8; 7],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_2: [u8; 72],
    pub pm: *const dev_pm_ops, // offset=120
    _pad_3: [u8; 24],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 32] = [(); core::mem::offset_of!(device_driver, suppress_bind_attrs)];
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

// kernel-abi | clang sizeof=512 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpio_chip {
    pub label: *const u8, // offset=0
    _pad_0: [u8; 8],
    pub parent: *mut device, // offset=16
    _pad_1: [u8; 16],
    pub request: Option<unsafe extern "C" fn(*mut gpio_chip, u32) -> i32>, // offset=40
    pub free: Option<unsafe extern "C" fn(*mut gpio_chip, u32)>, // offset=48
    _pad_2: [u8; 8],
    pub direction_input: Option<unsafe extern "C" fn(*mut gpio_chip, u32) -> i32>, // offset=64
    pub direction_output: Option<unsafe extern "C" fn(*mut gpio_chip, u32, i32) -> i32>, // offset=72
    pub get: Option<unsafe extern "C" fn(*mut gpio_chip, u32) -> i32>, // offset=80
    _pad_3: [u8; 8],
    pub set: Option<unsafe extern "C" fn(*mut gpio_chip, u32, i32) -> i32>, // offset=96
    _pad_4: [u8; 32],
    pub dbg_show: Option<unsafe extern "C" fn(*mut seq_file, *mut gpio_chip)>, // offset=136
    _pad_5: [u8; 32],
    pub base: i32, // offset=176
    pub ngpio: u16, // offset=180
    _pad_6: [u8; 10],
    pub can_sleep: bool, // offset=192
    _pad_7: [u8; 295],
    pub of_gpio_n_cells: u32, // offset=488
    _pad_8: [u8; 20],
}
unsafe impl Sync for gpio_chip {}
const _: [(); 512] = [(); core::mem::size_of::<gpio_chip>()];
const _: [(); 8] = [(); core::mem::align_of::<gpio_chip>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpio_chip, label)];
const _: [(); 16] = [(); core::mem::offset_of!(gpio_chip, parent)];
const _: [(); 40] = [(); core::mem::offset_of!(gpio_chip, request)];
const _: [(); 48] = [(); core::mem::offset_of!(gpio_chip, free)];
const _: [(); 64] = [(); core::mem::offset_of!(gpio_chip, direction_input)];
const _: [(); 72] = [(); core::mem::offset_of!(gpio_chip, direction_output)];
const _: [(); 80] = [(); core::mem::offset_of!(gpio_chip, get)];
const _: [(); 96] = [(); core::mem::offset_of!(gpio_chip, set)];
const _: [(); 136] = [(); core::mem::offset_of!(gpio_chip, dbg_show)];
const _: [(); 176] = [(); core::mem::offset_of!(gpio_chip, base)];
const _: [(); 180] = [(); core::mem::offset_of!(gpio_chip, ngpio)];
const _: [(); 192] = [(); core::mem::offset_of!(gpio_chip, can_sleep)];
const _: [(); 488] = [(); core::mem::offset_of!(gpio_chip, of_gpio_n_cells)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct kref {
    _pad_0: [u8; 4],
}
unsafe impl Sync for kref {}
const _: [(); 4] = [(); core::mem::size_of::<kref>()];
const _: [(); 4] = [(); core::mem::align_of::<kref>()];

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

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lpi_gpio_pad {
    pub offset: u32, // offset=0
    pub gpio_offset: u32, // offset=4
    pub slew_offset: u32, // offset=8
    pub output_enabled: bool, // offset=12
    pub value: bool, // offset=13
    _pad_0: [u8; 2],
    pub base: *mut u8, // offset=16
    pub gpio_base: *mut u8, // offset=24
    pub slew_base: *mut u8, // offset=32
    pub lpi_slew_reg: *mut u8, // offset=40
    pub pullup: u32, // offset=48
    pub strength: u32, // offset=52
    pub function: u32, // offset=56
    _pad_1: [u8; 4],
}
unsafe impl Sync for lpi_gpio_pad {}
const _: [(); 64] = [(); core::mem::size_of::<lpi_gpio_pad>()];
const _: [(); 8] = [(); core::mem::align_of::<lpi_gpio_pad>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpi_gpio_pad, offset)];
const _: [(); 4] = [(); core::mem::offset_of!(lpi_gpio_pad, gpio_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(lpi_gpio_pad, slew_offset)];
const _: [(); 12] = [(); core::mem::offset_of!(lpi_gpio_pad, output_enabled)];
const _: [(); 13] = [(); core::mem::offset_of!(lpi_gpio_pad, value)];
const _: [(); 16] = [(); core::mem::offset_of!(lpi_gpio_pad, base)];
const _: [(); 24] = [(); core::mem::offset_of!(lpi_gpio_pad, gpio_base)];
const _: [(); 32] = [(); core::mem::offset_of!(lpi_gpio_pad, slew_base)];
const _: [(); 40] = [(); core::mem::offset_of!(lpi_gpio_pad, lpi_slew_reg)];
const _: [(); 48] = [(); core::mem::offset_of!(lpi_gpio_pad, pullup)];
const _: [(); 52] = [(); core::mem::offset_of!(lpi_gpio_pad, strength)];
const _: [(); 56] = [(); core::mem::offset_of!(lpi_gpio_pad, function)];

// module-local | clang sizeof=608 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lpi_gpio_state {
    pub dev: *mut device, // offset=0
    pub ctrl: *mut pinctrl_dev, // offset=8
    pub chip: gpio_chip, // offset=16
    pub base: *mut u8, // offset=528
    pub lpass_core_hw_vote: *mut clk, // offset=536
    pub lpass_audio_hw_vote: *mut clk, // offset=544
    pub slew_access_lock: mutex, // offset=552
    pub core_hw_vote_status: bool, // offset=576
    _pad_0: [u8; 7],
    pub core_hw_vote_lock: mutex, // offset=584
}
unsafe impl Sync for lpi_gpio_state {}
const _: [(); 608] = [(); core::mem::size_of::<lpi_gpio_state>()];
const _: [(); 8] = [(); core::mem::align_of::<lpi_gpio_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpi_gpio_state, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(lpi_gpio_state, ctrl)];
const _: [(); 16] = [(); core::mem::offset_of!(lpi_gpio_state, chip)];
const _: [(); 528] = [(); core::mem::offset_of!(lpi_gpio_state, base)];
const _: [(); 536] = [(); core::mem::offset_of!(lpi_gpio_state, lpass_core_hw_vote)];
const _: [(); 544] = [(); core::mem::offset_of!(lpi_gpio_state, lpass_audio_hw_vote)];
const _: [(); 552] = [(); core::mem::offset_of!(lpi_gpio_state, slew_access_lock)];
const _: [(); 576] = [(); core::mem::offset_of!(lpi_gpio_state, core_hw_vote_status)];
const _: [(); 584] = [(); core::mem::offset_of!(lpi_gpio_state, core_hw_vote_lock)];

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

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinconf_ops {
    pub is_generic: bool, // offset=0
    _pad_0: [u8; 23],
    pub pin_config_group_get: Option<unsafe extern "C" fn(*mut pinctrl_dev, u32, *mut u64) -> i32>, // offset=24
    pub pin_config_group_set: Option<unsafe extern "C" fn(*mut pinctrl_dev, u32, *mut u64, u32) -> i32>, // offset=32
    _pad_1: [u8; 24],
}
unsafe impl Sync for pinconf_ops {}
const _: [(); 64] = [(); core::mem::size_of::<pinconf_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<pinconf_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(pinconf_ops, is_generic)];
const _: [(); 24] = [(); core::mem::offset_of!(pinconf_ops, pin_config_group_get)];
const _: [(); 32] = [(); core::mem::offset_of!(pinconf_ops, pin_config_group_set)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl {
    pub node: list_head, // offset=0
    pub dev: *mut device, // offset=16
    pub states: list_head, // offset=24
    pub state: *mut pinctrl_state, // offset=40
    pub dt_maps: list_head, // offset=48
    pub users: kref, // offset=64
    _pad_0: [u8; 4],
}
unsafe impl Sync for pinctrl {}
const _: [(); 72] = [(); core::mem::size_of::<pinctrl>()];
const _: [(); 8] = [(); core::mem::align_of::<pinctrl>()];
const _: [(); 0] = [(); core::mem::offset_of!(pinctrl, node)];
const _: [(); 16] = [(); core::mem::offset_of!(pinctrl, dev)];
const _: [(); 24] = [(); core::mem::offset_of!(pinctrl, states)];
const _: [(); 40] = [(); core::mem::offset_of!(pinctrl, state)];
const _: [(); 48] = [(); core::mem::offset_of!(pinctrl, dt_maps)];
const _: [(); 64] = [(); core::mem::offset_of!(pinctrl, users)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl_desc {
    pub name: *const u8, // offset=0
    pub pins: *const pinctrl_pin_desc, // offset=8
    pub npins: u32, // offset=16
    _pad_0: [u8; 4],
    pub pctlops: *const pinctrl_ops, // offset=24
    pub pmxops: *const pinmux_ops, // offset=32
    pub confops: *const pinconf_ops, // offset=40
    pub owner: *mut module, // offset=48
    _pad_1: [u8; 32],
}
unsafe impl Sync for pinctrl_desc {}
const _: [(); 88] = [(); core::mem::size_of::<pinctrl_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<pinctrl_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(pinctrl_desc, name)];
const _: [(); 8] = [(); core::mem::offset_of!(pinctrl_desc, pins)];
const _: [(); 16] = [(); core::mem::offset_of!(pinctrl_desc, npins)];
const _: [(); 24] = [(); core::mem::offset_of!(pinctrl_desc, pctlops)];
const _: [(); 32] = [(); core::mem::offset_of!(pinctrl_desc, pmxops)];
const _: [(); 40] = [(); core::mem::offset_of!(pinctrl_desc, confops)];
const _: [(); 48] = [(); core::mem::offset_of!(pinctrl_desc, owner)];

// module-local | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl_dev {
    pub node: list_head, // offset=0
    pub desc: *mut pinctrl_desc, // offset=16
    pub pin_desc_tree: xarray, // offset=24
    pub pin_group_tree: xarray, // offset=40
    pub num_groups: u32, // offset=56
    _pad_0: [u8; 4],
    pub pin_function_tree: xarray, // offset=64
    pub num_functions: u32, // offset=80
    _pad_1: [u8; 4],
    pub gpio_ranges: list_head, // offset=88
    pub dev: *mut device, // offset=104
    pub owner: *mut module, // offset=112
    pub driver_data: *mut core::ffi::c_void, // offset=120
    pub p: *mut pinctrl, // offset=128
    pub hog_default: *mut pinctrl_state, // offset=136
    pub hog_sleep: *mut pinctrl_state, // offset=144
    pub mutex: mutex, // offset=152
    pub device_root: *mut dentry, // offset=176
}
unsafe impl Sync for pinctrl_dev {}
const _: [(); 184] = [(); core::mem::size_of::<pinctrl_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<pinctrl_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(pinctrl_dev, node)];
const _: [(); 16] = [(); core::mem::offset_of!(pinctrl_dev, desc)];
const _: [(); 24] = [(); core::mem::offset_of!(pinctrl_dev, pin_desc_tree)];
const _: [(); 40] = [(); core::mem::offset_of!(pinctrl_dev, pin_group_tree)];
const _: [(); 56] = [(); core::mem::offset_of!(pinctrl_dev, num_groups)];
const _: [(); 64] = [(); core::mem::offset_of!(pinctrl_dev, pin_function_tree)];
const _: [(); 80] = [(); core::mem::offset_of!(pinctrl_dev, num_functions)];
const _: [(); 88] = [(); core::mem::offset_of!(pinctrl_dev, gpio_ranges)];
const _: [(); 104] = [(); core::mem::offset_of!(pinctrl_dev, dev)];
const _: [(); 112] = [(); core::mem::offset_of!(pinctrl_dev, owner)];
const _: [(); 120] = [(); core::mem::offset_of!(pinctrl_dev, driver_data)];
const _: [(); 128] = [(); core::mem::offset_of!(pinctrl_dev, p)];
const _: [(); 136] = [(); core::mem::offset_of!(pinctrl_dev, hog_default)];
const _: [(); 144] = [(); core::mem::offset_of!(pinctrl_dev, hog_sleep)];
const _: [(); 152] = [(); core::mem::offset_of!(pinctrl_dev, mutex)];
const _: [(); 176] = [(); core::mem::offset_of!(pinctrl_dev, device_root)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct pinctrl_map {
    _pad_0: [u8; 56],
}
unsafe impl Sync for pinctrl_map {}
const _: [(); 56] = [(); core::mem::size_of::<pinctrl_map>()];
const _: [(); 8] = [(); core::mem::align_of::<pinctrl_map>()];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl_ops {
    pub get_groups_count: Option<unsafe extern "C" fn(*mut pinctrl_dev) -> i32>, // offset=0
    pub get_group_name: Option<unsafe extern "C" fn(*mut pinctrl_dev, u32) -> *const u8>, // offset=8
    pub get_group_pins: Option<unsafe extern "C" fn(*mut pinctrl_dev, u32, *mut *const u32, *mut u32) -> i32>, // offset=16
    _pad_0: [u8; 8],
    pub dt_node_to_map: Option<unsafe extern "C" fn(*mut pinctrl_dev, *mut device_node, *mut *mut pinctrl_map, *mut u32) -> i32>, // offset=32
    pub dt_free_map: Option<unsafe extern "C" fn(*mut pinctrl_dev, *mut pinctrl_map, u32)>, // offset=40
}
unsafe impl Sync for pinctrl_ops {}
const _: [(); 48] = [(); core::mem::size_of::<pinctrl_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<pinctrl_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(pinctrl_ops, get_groups_count)];
const _: [(); 8] = [(); core::mem::offset_of!(pinctrl_ops, get_group_name)];
const _: [(); 16] = [(); core::mem::offset_of!(pinctrl_ops, get_group_pins)];
const _: [(); 32] = [(); core::mem::offset_of!(pinctrl_ops, dt_node_to_map)];
const _: [(); 40] = [(); core::mem::offset_of!(pinctrl_ops, dt_free_map)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl_pin_desc {
    pub number: u32, // offset=0
    _pad_0: [u8; 4],
    pub name: *const u8, // offset=8
    pub drv_data: *mut core::ffi::c_void, // offset=16
}
unsafe impl Sync for pinctrl_pin_desc {}
const _: [(); 24] = [(); core::mem::size_of::<pinctrl_pin_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<pinctrl_pin_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(pinctrl_pin_desc, number)];
const _: [(); 8] = [(); core::mem::offset_of!(pinctrl_pin_desc, name)];
const _: [(); 16] = [(); core::mem::offset_of!(pinctrl_pin_desc, drv_data)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl_state {
    pub node: list_head, // offset=0
    pub name: *const u8, // offset=16
    pub settings: list_head, // offset=24
}
unsafe impl Sync for pinctrl_state {}
const _: [(); 40] = [(); core::mem::size_of::<pinctrl_state>()];
const _: [(); 8] = [(); core::mem::align_of::<pinctrl_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(pinctrl_state, node)];
const _: [(); 16] = [(); core::mem::offset_of!(pinctrl_state, name)];
const _: [(); 24] = [(); core::mem::offset_of!(pinctrl_state, settings)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinmux_ops {
    _pad_0: [u8; 16],
    pub get_functions_count: Option<unsafe extern "C" fn(*mut pinctrl_dev) -> i32>, // offset=16
    pub get_function_name: Option<unsafe extern "C" fn(*mut pinctrl_dev, u32) -> *const u8>, // offset=24
    pub get_function_groups: Option<unsafe extern "C" fn(*mut pinctrl_dev, u32, *mut *const *const u8, *mut u32) -> i32>, // offset=32
    _pad_1: [u8; 8],
    pub set_mux: Option<unsafe extern "C" fn(*mut pinctrl_dev, u32, u32) -> i32>, // offset=48
    _pad_2: [u8; 40],
}
unsafe impl Sync for pinmux_ops {}
const _: [(); 96] = [(); core::mem::size_of::<pinmux_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<pinmux_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(pinmux_ops, get_functions_count)];
const _: [(); 24] = [(); core::mem::offset_of!(pinmux_ops, get_function_name)];
const _: [(); 32] = [(); core::mem::offset_of!(pinmux_ops, get_function_groups)];
const _: [(); 48] = [(); core::mem::offset_of!(pinmux_ops, set_mux)];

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

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct seq_file {
    _pad_0: [u8; 112],
}
unsafe impl Sync for seq_file {}
const _: [(); 112] = [(); core::mem::size_of::<seq_file>()];
const _: [(); 8] = [(); core::mem::align_of::<seq_file>()];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct xarray {
    _pad_0: [u8; 16],
}
unsafe impl Sync for xarray {}
const _: [(); 16] = [(); core::mem::size_of::<xarray>()];
const _: [(); 8] = [(); core::mem::align_of::<xarray>()];

