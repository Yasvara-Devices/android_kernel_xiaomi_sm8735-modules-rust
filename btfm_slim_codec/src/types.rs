// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum slim_device_status
pub const SLIM_DEVICE_STATUS_DOWN: u32 = 0 as u32;
pub const SLIM_DEVICE_STATUS_UP: u32 = 1 as u32;
pub const SLIM_DEVICE_STATUS_RESERVED: u32 = 2 as u32;

// kernel-abi | clang sizeof=1024 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_22061f50012e {
    pub integer: __anon_rec_6006e692aa3f,
    pub _kforge_size_pad: [u8; 1024],
}
unsafe impl Sync for __anon_rec_22061f50012e {}
const _: [(); 1024] = [(); core::mem::size_of::<__anon_rec_22061f50012e>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_22061f50012e>()];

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

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct btfm_slim_codec_dai_data {
    pub sconfig: slim_stream_config, // offset=0
    pub sruntime: *mut slim_stream_runtime, // offset=40
}
unsafe impl Sync for btfm_slim_codec_dai_data {}
const _: [(); 48] = [(); core::mem::size_of::<btfm_slim_codec_dai_data>()];
const _: [(); 8] = [(); core::mem::align_of::<btfm_slim_codec_dai_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(btfm_slim_codec_dai_data, sconfig)];
const _: [(); 40] = [(); core::mem::offset_of!(btfm_slim_codec_dai_data, sruntime)];

// module-local | clang sizeof=1000 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct btfmslim {
    pub dev: *mut device, // offset=0
    pub slim_pgd: *mut slim_device, // offset=8
    pub slim_ifd: slim_device, // offset=16
    pub io_lock: mutex, // offset=888
    pub xfer_lock: mutex, // offset=912
    pub enabled: u8, // offset=936
    _pad_0: [u8; 3],
    pub num_rx_port: u32, // offset=940
    pub num_tx_port: u32, // offset=944
    pub sample_rate: u32, // offset=948
    pub bps: u32, // offset=952
    pub direction: u16, // offset=956
    _pad_1: [u8; 2],
    pub rx_chs: *mut btfmslim_ch, // offset=960
    pub tx_chs: *mut btfmslim_ch, // offset=968
    pub vendor_init: Option<unsafe extern "C" fn(*mut btfmslim) -> i32>, // offset=976
    pub vendor_port_en: Option<unsafe extern "C" fn(*mut btfmslim, u8, u8, u8) -> i32>, // offset=984
    pub device_id: i32, // offset=992
    _pad_2: [u8; 4],
}
unsafe impl Sync for btfmslim {}
const _: [(); 1000] = [(); core::mem::size_of::<btfmslim>()];
const _: [(); 8] = [(); core::mem::align_of::<btfmslim>()];
const _: [(); 0] = [(); core::mem::offset_of!(btfmslim, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(btfmslim, slim_pgd)];
const _: [(); 16] = [(); core::mem::offset_of!(btfmslim, slim_ifd)];
const _: [(); 888] = [(); core::mem::offset_of!(btfmslim, io_lock)];
const _: [(); 912] = [(); core::mem::offset_of!(btfmslim, xfer_lock)];
const _: [(); 936] = [(); core::mem::offset_of!(btfmslim, enabled)];
const _: [(); 940] = [(); core::mem::offset_of!(btfmslim, num_rx_port)];
const _: [(); 944] = [(); core::mem::offset_of!(btfmslim, num_tx_port)];
const _: [(); 948] = [(); core::mem::offset_of!(btfmslim, sample_rate)];
const _: [(); 952] = [(); core::mem::offset_of!(btfmslim, bps)];
const _: [(); 956] = [(); core::mem::offset_of!(btfmslim, direction)];
const _: [(); 960] = [(); core::mem::offset_of!(btfmslim, rx_chs)];
const _: [(); 968] = [(); core::mem::offset_of!(btfmslim, tx_chs)];
const _: [(); 976] = [(); core::mem::offset_of!(btfmslim, vendor_init)];
const _: [(); 984] = [(); core::mem::offset_of!(btfmslim, vendor_port_en)];
const _: [(); 992] = [(); core::mem::offset_of!(btfmslim, device_id)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct btfmslim_ch {
    pub id: i32, // offset=0
    _pad_0: [u8; 4],
    pub name: *mut u8, // offset=8
    pub port: u16, // offset=16
    pub ch: u8, // offset=18
    _pad_1: [u8; 5],
    pub dai: btfm_slim_codec_dai_data, // offset=24
}
unsafe impl Sync for btfmslim_ch {}
const _: [(); 72] = [(); core::mem::size_of::<btfmslim_ch>()];
const _: [(); 8] = [(); core::mem::align_of::<btfmslim_ch>()];
const _: [(); 0] = [(); core::mem::offset_of!(btfmslim_ch, id)];
const _: [(); 8] = [(); core::mem::offset_of!(btfmslim_ch, name)];
const _: [(); 16] = [(); core::mem::offset_of!(btfmslim_ch, port)];
const _: [(); 18] = [(); core::mem::offset_of!(btfmslim_ch, ch)];
const _: [(); 24] = [(); core::mem::offset_of!(btfmslim_ch, dai)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct class {
    _pad_0: [u8; 96],
}
unsafe impl Sync for class {}
const _: [(); 96] = [(); core::mem::size_of::<class>()];
const _: [(); 8] = [(); core::mem::align_of::<class>()];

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
    _pad_1: [u8; 128],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 16] = [(); core::mem::offset_of!(device_driver, owner)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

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
    _pad_0: [u8; 80],
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=80
    pub compat_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=88
    _pad_1: [u8; 184],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 88] = [(); core::mem::offset_of!(file_operations, compat_ioctl)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hwep_comp_drv {
    pub hwep_probe: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=0
    pub hwep_remove: Option<unsafe extern "C" fn(*mut snd_soc_component)>, // offset=8
    pub hwep_read: Option<unsafe extern "C" fn(*mut snd_soc_component, u32) -> u32>, // offset=16
    pub hwep_write: Option<unsafe extern "C" fn(*mut snd_soc_component, u32, u32) -> i32>, // offset=24
}
unsafe impl Sync for hwep_comp_drv {}
const _: [(); 32] = [(); core::mem::size_of::<hwep_comp_drv>()];
const _: [(); 8] = [(); core::mem::align_of::<hwep_comp_drv>()];
const _: [(); 0] = [(); core::mem::offset_of!(hwep_comp_drv, hwep_probe)];
const _: [(); 8] = [(); core::mem::offset_of!(hwep_comp_drv, hwep_remove)];
const _: [(); 16] = [(); core::mem::offset_of!(hwep_comp_drv, hwep_read)];
const _: [(); 24] = [(); core::mem::offset_of!(hwep_comp_drv, hwep_write)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hwep_dai_driver {
    pub dai_name: *const u8, // offset=0
    pub id: u32, // offset=8
    _pad_0: [u8; 4],
    pub capture: snd_soc_pcm_stream, // offset=16
    pub playback: snd_soc_pcm_stream, // offset=64
    pub dai_ops: *mut hwep_dai_ops, // offset=112
}
unsafe impl Sync for hwep_dai_driver {}
const _: [(); 120] = [(); core::mem::size_of::<hwep_dai_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<hwep_dai_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(hwep_dai_driver, dai_name)];
const _: [(); 8] = [(); core::mem::offset_of!(hwep_dai_driver, id)];
const _: [(); 16] = [(); core::mem::offset_of!(hwep_dai_driver, capture)];
const _: [(); 64] = [(); core::mem::offset_of!(hwep_dai_driver, playback)];
const _: [(); 112] = [(); core::mem::offset_of!(hwep_dai_driver, dai_ops)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hwep_dai_ops {
    pub hwep_startup: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=0
    pub hwep_shutdown: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32)>, // offset=8
    pub hwep_hw_params: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, u8) -> i32>, // offset=16
    pub hwep_prepare: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, i32) -> i32>, // offset=24
    pub hwep_set_channel_map: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut u32, u32, *mut u32) -> i32>, // offset=32
    pub hwep_get_channel_map: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u32, *mut u32, *mut u32, *mut u32, i32) -> i32>, // offset=40
    pub hwep_get_configs: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, u8) -> i32>, // offset=48
    pub hwep_codectype: *mut u8, // offset=56
}
unsafe impl Sync for hwep_dai_ops {}
const _: [(); 64] = [(); core::mem::size_of::<hwep_dai_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<hwep_dai_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(hwep_dai_ops, hwep_startup)];
const _: [(); 8] = [(); core::mem::offset_of!(hwep_dai_ops, hwep_shutdown)];
const _: [(); 16] = [(); core::mem::offset_of!(hwep_dai_ops, hwep_hw_params)];
const _: [(); 24] = [(); core::mem::offset_of!(hwep_dai_ops, hwep_prepare)];
const _: [(); 32] = [(); core::mem::offset_of!(hwep_dai_ops, hwep_set_channel_map)];
const _: [(); 40] = [(); core::mem::offset_of!(hwep_dai_ops, hwep_get_channel_map)];
const _: [(); 48] = [(); core::mem::offset_of!(hwep_dai_ops, hwep_get_configs)];
const _: [(); 56] = [(); core::mem::offset_of!(hwep_dai_ops, hwep_codectype)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hwep_data {
    pub dev: *mut device, // offset=0
    pub driver_name: [u8; 64], // offset=8
    pub drv: *mut hwep_comp_drv, // offset=72
    pub dai_drv: *mut hwep_dai_driver, // offset=80
    pub mixer_ctrl: *mut snd_kcontrol_new, // offset=88
    pub num_dai: i32, // offset=96
    pub num_mixer_ctrl: i32, // offset=100
    _pad_0: [u8; 8],
}
unsafe impl Sync for hwep_data {}
const _: [(); 112] = [(); core::mem::size_of::<hwep_data>()];
const _: [(); 8] = [(); core::mem::align_of::<hwep_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(hwep_data, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(hwep_data, driver_name)];
const _: [(); 72] = [(); core::mem::offset_of!(hwep_data, drv)];
const _: [(); 80] = [(); core::mem::offset_of!(hwep_data, dai_drv)];
const _: [(); 88] = [(); core::mem::offset_of!(hwep_data, mixer_ctrl)];
const _: [(); 96] = [(); core::mem::offset_of!(hwep_data, num_dai)];
const _: [(); 100] = [(); core::mem::offset_of!(hwep_data, num_mixer_ctrl)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct master_hwep_configurations {
    pub stream_id: u8, // offset=0
    _pad_0: [u8; 3],
    pub device_id: u32, // offset=4
    pub sample_rate: u32, // offset=8
    pub bit_width: u8, // offset=12
    pub num_channels: u8, // offset=13
    pub chan_num: u8, // offset=14
    pub codectype: u8, // offset=15
    pub direction: u16, // offset=16
    _pad_1: [u8; 2],
}
unsafe impl Sync for master_hwep_configurations {}
const _: [(); 20] = [(); core::mem::size_of::<master_hwep_configurations>()];
const _: [(); 4] = [(); core::mem::align_of::<master_hwep_configurations>()];
const _: [(); 0] = [(); core::mem::offset_of!(master_hwep_configurations, stream_id)];
const _: [(); 4] = [(); core::mem::offset_of!(master_hwep_configurations, device_id)];
const _: [(); 8] = [(); core::mem::offset_of!(master_hwep_configurations, sample_rate)];
const _: [(); 12] = [(); core::mem::offset_of!(master_hwep_configurations, bit_width)];
const _: [(); 13] = [(); core::mem::offset_of!(master_hwep_configurations, num_channels)];
const _: [(); 14] = [(); core::mem::offset_of!(master_hwep_configurations, chan_num)];
const _: [(); 15] = [(); core::mem::offset_of!(master_hwep_configurations, codectype)];
const _: [(); 16] = [(); core::mem::offset_of!(master_hwep_configurations, direction)];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct slim_controller { _opaque: [u8; 0] }
unsafe impl Sync for slim_controller {}

// kernel-abi | clang sizeof=872 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct slim_device {
    pub dev: device, // offset=0
    pub e_addr: slim_eaddr, // offset=824
    _pad_0: [u8; 2],
    pub ctrl: *mut slim_controller, // offset=832
    _pad_1: [u8; 4],
    pub laddr: u8, // offset=844
    pub is_laddr_valid: bool, // offset=845
    _pad_2: [u8; 26],
}
unsafe impl Sync for slim_device {}
const _: [(); 872] = [(); core::mem::size_of::<slim_device>()];
const _: [(); 8] = [(); core::mem::align_of::<slim_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(slim_device, dev)];
const _: [(); 824] = [(); core::mem::offset_of!(slim_device, e_addr)];
const _: [(); 832] = [(); core::mem::offset_of!(slim_device, ctrl)];
const _: [(); 844] = [(); core::mem::offset_of!(slim_device, laddr)];
const _: [(); 845] = [(); core::mem::offset_of!(slim_device, is_laddr_valid)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct slim_device_id {
    pub manf_id: u16, // offset=0
    pub prod_code: u16, // offset=2
    pub dev_index: u16, // offset=4
    pub instance: u16, // offset=6
    _pad_0: [u8; 8],
}
unsafe impl Sync for slim_device_id {}
const _: [(); 16] = [(); core::mem::size_of::<slim_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<slim_device_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(slim_device_id, manf_id)];
const _: [(); 2] = [(); core::mem::offset_of!(slim_device_id, prod_code)];
const _: [(); 4] = [(); core::mem::offset_of!(slim_device_id, dev_index)];
const _: [(); 6] = [(); core::mem::offset_of!(slim_device_id, instance)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct slim_driver {
    pub probe: Option<unsafe extern "C" fn(*mut slim_device) -> i32>, // offset=0
    pub remove: Option<unsafe extern "C" fn(*mut slim_device)>, // offset=8
    _pad_0: [u8; 8],
    pub device_status: Option<unsafe extern "C" fn(*mut slim_device, u32) -> i32>, // offset=24
    pub driver: device_driver, // offset=32
    pub id_table: *const slim_device_id, // offset=184
}
unsafe impl Sync for slim_driver {}
const _: [(); 192] = [(); core::mem::size_of::<slim_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<slim_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(slim_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(slim_driver, remove)];
const _: [(); 24] = [(); core::mem::offset_of!(slim_driver, device_status)];
const _: [(); 32] = [(); core::mem::offset_of!(slim_driver, driver)];
const _: [(); 184] = [(); core::mem::offset_of!(slim_driver, id_table)];

// kernel-abi | clang sizeof=6 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct slim_eaddr {
    pub instance: u8, // offset=0
    pub dev_index: u8, // offset=1
    pub prod_code: u16, // offset=2
    pub manf_id: u16, // offset=4
}
unsafe impl Sync for slim_eaddr {}
const _: [(); 6] = [(); core::mem::size_of::<slim_eaddr>()];
const _: [(); 1] = [(); core::mem::align_of::<slim_eaddr>()];
const _: [(); 0] = [(); core::mem::offset_of!(slim_eaddr, instance)];
const _: [(); 1] = [(); core::mem::offset_of!(slim_eaddr, dev_index)];
const _: [(); 2] = [(); core::mem::offset_of!(slim_eaddr, prod_code)];
const _: [(); 4] = [(); core::mem::offset_of!(slim_eaddr, manf_id)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct slim_stream_config {
    pub rate: u32, // offset=0
    pub bps: u32, // offset=4
    pub ch_count: u32, // offset=8
    _pad_0: [u8; 4],
    pub chs: *mut u32, // offset=16
    pub port_mask: u64, // offset=24
    pub direction: i32, // offset=32
    _pad_1: [u8; 4],
}
unsafe impl Sync for slim_stream_config {}
const _: [(); 40] = [(); core::mem::size_of::<slim_stream_config>()];
const _: [(); 8] = [(); core::mem::align_of::<slim_stream_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(slim_stream_config, rate)];
const _: [(); 4] = [(); core::mem::offset_of!(slim_stream_config, bps)];
const _: [(); 8] = [(); core::mem::offset_of!(slim_stream_config, ch_count)];
const _: [(); 16] = [(); core::mem::offset_of!(slim_stream_config, chs)];
const _: [(); 24] = [(); core::mem::offset_of!(slim_stream_config, port_mask)];
const _: [(); 32] = [(); core::mem::offset_of!(slim_stream_config, direction)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct slim_stream_runtime { _opaque: [u8; 0] }
unsafe impl Sync for slim_stream_runtime {}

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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_kcontrol {
    _pad_0: [u8; 144],
}
unsafe impl Sync for snd_kcontrol {}
const _: [(); 144] = [(); core::mem::size_of::<snd_kcontrol>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_kcontrol>()];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_kcontrol_new {
    pub iface: i32, // offset=0
    _pad_0: [u8; 12],
    pub name: *const u8, // offset=16
    _pad_1: [u8; 16],
    pub info: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_info) -> i32>, // offset=40
    pub get: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>, // offset=48
    pub put: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>, // offset=56
    _pad_2: [u8; 8],
    pub private_value: u64, // offset=72
}
unsafe impl Sync for snd_kcontrol_new {}
const _: [(); 80] = [(); core::mem::size_of::<snd_kcontrol_new>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_kcontrol_new>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_kcontrol_new, iface)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_kcontrol_new, name)];
const _: [(); 40] = [(); core::mem::offset_of!(snd_kcontrol_new, info)];
const _: [(); 48] = [(); core::mem::offset_of!(snd_kcontrol_new, get)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_kcontrol_new, put)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_kcontrol_new, private_value)];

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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_soc_component_driver {
    _pad_0: [u8; 392],
}
unsafe impl Sync for snd_soc_component_driver {}
const _: [(); 392] = [(); core::mem::size_of::<snd_soc_component_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_component_driver>()];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_pcm_stream {
    pub stream_name: *const u8, // offset=0
    pub formats: u64, // offset=8
    _pad_0: [u8; 4],
    pub rates: u32, // offset=20
    pub rate_min: u32, // offset=24
    pub rate_max: u32, // offset=28
    pub channels_min: u32, // offset=32
    pub channels_max: u32, // offset=36
    _pad_1: [u8; 8],
}
unsafe impl Sync for snd_soc_pcm_stream {}
const _: [(); 48] = [(); core::mem::size_of::<snd_soc_pcm_stream>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_pcm_stream>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_pcm_stream, stream_name)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_pcm_stream, formats)];
const _: [(); 20] = [(); core::mem::offset_of!(snd_soc_pcm_stream, rates)];
const _: [(); 24] = [(); core::mem::offset_of!(snd_soc_pcm_stream, rate_min)];
const _: [(); 28] = [(); core::mem::offset_of!(snd_soc_pcm_stream, rate_max)];
const _: [(); 32] = [(); core::mem::offset_of!(snd_soc_pcm_stream, channels_min)];
const _: [(); 36] = [(); core::mem::offset_of!(snd_soc_pcm_stream, channels_max)];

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

