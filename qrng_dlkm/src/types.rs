// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cdev {
    _pad_0: [u8; 104],
}
unsafe impl Sync for cdev {}
const _: [(); 104] = [(); core::mem::size_of::<cdev>()];
const _: [(); 8] = [(); core::mem::align_of::<cdev>()];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct class {
    _pad_0: [u8; 96],
}
unsafe impl Sync for class {}
const _: [(); 96] = [(); core::mem::size_of::<class>()];
const _: [(); 8] = [(); core::mem::align_of::<class>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

// kernel-abi | clang sizeof=392 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct crypto_alg {
    _pad_0: [u8; 40],
    pub cra_ctxsize: u32, // offset=40
    _pad_1: [u8; 8],
    pub cra_priority: i32, // offset=52
    _pad_2: [u8; 4],
    pub cra_name: [u8; 128], // offset=60
    pub cra_driver_name: [u8; 128], // offset=188
    _pad_3: [u8; 68],
    pub cra_module: *mut module, // offset=384
}
unsafe impl Sync for crypto_alg {}
const _: [(); 392] = [(); core::mem::size_of::<crypto_alg>()];
const _: [(); 8] = [(); core::mem::align_of::<crypto_alg>()];
const _: [(); 40] = [(); core::mem::offset_of!(crypto_alg, cra_ctxsize)];
const _: [(); 52] = [(); core::mem::offset_of!(crypto_alg, cra_priority)];
const _: [(); 60] = [(); core::mem::offset_of!(crypto_alg, cra_name)];
const _: [(); 188] = [(); core::mem::offset_of!(crypto_alg, cra_driver_name)];
const _: [(); 384] = [(); core::mem::offset_of!(crypto_alg, cra_module)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct crypto_rng {
    _pad_0: [u8; 32],
}
unsafe impl Sync for crypto_rng {}
const _: [(); 32] = [(); core::mem::size_of::<crypto_rng>()];
const _: [(); 8] = [(); core::mem::align_of::<crypto_rng>()];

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
    _pad_0: [u8; 32],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_1: [u8; 72],
    pub pm: *const dev_pm_ops, // offset=120
    _pad_2: [u8; 24],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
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
    _pad_1: [u8; 192],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hwrng {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 32],
    pub read: Option<unsafe extern "C" fn(*mut hwrng, *mut core::ffi::c_void, u64, bool) -> i32>, // offset=40
    pub r#priv: u64, // offset=48
    pub quality: u16, // offset=56
    _pad_1: [u8; 126],
}
unsafe impl Sync for hwrng {}
const _: [(); 184] = [(); core::mem::size_of::<hwrng>()];
const _: [(); 8] = [(); core::mem::align_of::<hwrng>()];
const _: [(); 0] = [(); core::mem::offset_of!(hwrng, name)];
const _: [(); 40] = [(); core::mem::offset_of!(hwrng, read)];
const _: [(); 48] = [(); core::mem::offset_of!(hwrng, r#priv)];
const _: [(); 56] = [(); core::mem::offset_of!(hwrng, quality)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icc_path { _opaque: [u8; 0] }
unsafe impl Sync for icc_path {}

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

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_rng_device {
    pub pdev: *mut platform_device, // offset=0
    pub base: *mut core::ffi::c_void, // offset=8
    pub prng_clk: *mut clk, // offset=16
    pub rng_lock: mutex, // offset=24
    pub icc_path: *mut icc_path, // offset=48
    pub suspended: bool, // offset=56
    _pad_0: [u8; 7],
}
unsafe impl Sync for msm_rng_device {}
const _: [(); 64] = [(); core::mem::size_of::<msm_rng_device>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_rng_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_rng_device, pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_rng_device, base)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_rng_device, prng_clk)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_rng_device, rng_lock)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_rng_device, icc_path)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_rng_device, suspended)];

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

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pgprot_t {
    pub pgprot: u64, // offset=0
}
unsafe impl Sync for pgprot_t {}
const _: [(); 8] = [(); core::mem::size_of::<pgprot_t>()];
const _: [(); 8] = [(); core::mem::align_of::<pgprot_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(pgprot_t, pgprot)];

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

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct resource {
    pub start: u64, // offset=0
    _pad_0: [u8; 56],
}
unsafe impl Sync for resource {}
const _: [(); 64] = [(); core::mem::size_of::<resource>()];
const _: [(); 8] = [(); core::mem::align_of::<resource>()];
const _: [(); 0] = [(); core::mem::offset_of!(resource, start)];

// kernel-abi | clang sizeof=424 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rng_alg {
    pub generate: Option<unsafe extern "C" fn(*mut crypto_rng, *const u8, u32, *mut u8, u32) -> i32>, // offset=0
    pub seed: Option<unsafe extern "C" fn(*mut crypto_rng, *const u8, u32) -> i32>, // offset=8
    _pad_0: [u8; 8],
    pub seedsize: u32, // offset=24
    _pad_1: [u8; 4],
    pub base: crypto_alg, // offset=32
}
unsafe impl Sync for rng_alg {}
const _: [(); 424] = [(); core::mem::size_of::<rng_alg>()];
const _: [(); 8] = [(); core::mem::align_of::<rng_alg>()];
const _: [(); 0] = [(); core::mem::offset_of!(rng_alg, generate)];
const _: [(); 8] = [(); core::mem::offset_of!(rng_alg, seed)];
const _: [(); 24] = [(); core::mem::offset_of!(rng_alg, seedsize)];
const _: [(); 32] = [(); core::mem::offset_of!(rng_alg, base)];

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 3968],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];

