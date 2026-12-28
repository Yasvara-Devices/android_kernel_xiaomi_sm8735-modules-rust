// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum dma_data_direction
pub const DMA_BIDIRECTIONAL: u32 = 0 as u32;
pub const DMA_TO_DEVICE: u32 = 1 as u32;
pub const DMA_FROM_DEVICE: u32 = 2 as u32;
pub const DMA_NONE: u32 = 3 as u32;

// enum qce_cipher_alg_enum
pub const CIPHER_ALG_DES: u32 = 0 as u32;
pub const CIPHER_ALG_3DES: u32 = 1 as u32;
pub const CIPHER_ALG_AES: u32 = 2 as u32;
pub const CIPHER_ALG_LAST: u32 = 3 as u32;

// enum qce_cipher_dir_enum
pub const QCE_ENCRYPT: u32 = 0 as u32;
pub const QCE_DECRYPT: u32 = 1 as u32;
pub const QCE_CIPHER_DIR_LAST: u32 = 2 as u32;

// enum qce_cipher_mode_enum
pub const QCE_MODE_CBC: u32 = 0 as u32;
pub const QCE_MODE_ECB: u32 = 1 as u32;
pub const QCE_MODE_CTR: u32 = 2 as u32;
pub const QCE_MODE_XTS: u32 = 3 as u32;
pub const QCE_MODE_CCM: u32 = 4 as u32;
pub const QCE_CIPHER_MODE_LAST: u32 = 5 as u32;

// enum qce_hash_alg_enum
pub const QCE_HASH_SHA1: u32 = 0 as u32;
pub const QCE_HASH_SHA256: u32 = 1 as u32;
pub const QCE_HASH_SHA1_HMAC: u32 = 2 as u32;
pub const QCE_HASH_SHA256_HMAC: u32 = 3 as u32;
pub const QCE_HASH_AES_CMAC: u32 = 4 as u32;
pub const QCE_HASH_LAST: u32 = 5 as u32;

// enum qce_offload_op_enum
pub const QCE_OFFLOAD_NONE: u32 = 0 as u32;
pub const QCE_OFFLOAD_HLOS_HLOS: u32 = 1 as u32;
pub const QCE_OFFLOAD_HLOS_HLOS_1: u32 = 2 as u32;
pub const QCE_OFFLOAD_HLOS_CPB: u32 = 3 as u32;
pub const QCE_OFFLOAD_HLOS_CPB_1: u32 = 4 as u32;
pub const QCE_OFFLOAD_CPB_HLOS: u32 = 5 as u32;
pub const QCE_OFFLOAD_OPER_LAST: u32 = 6 as u32;

// enum qce_req_op_enum
pub const QCE_REQ_ABLK_CIPHER: u32 = 0 as u32;
pub const QCE_REQ_ABLK_CIPHER_NO_KEY: u32 = 1 as u32;
pub const QCE_REQ_AEAD: u32 = 2 as u32;
pub const QCE_REQ_LAST: u32 = 3 as u32;

// enum qcedev_cipher_alg_enum
pub const QCEDEV_ALG_DES: u32 = 0 as u32;
pub const QCEDEV_ALG_3DES: u32 = 1 as u32;
pub const QCEDEV_ALG_AES: u32 = 2 as u32;
pub const QCEDEV_ALG_LAST: u32 = 3 as u32;

// enum qcedev_cipher_mode_enum
pub const QCEDEV_AES_MODE_CBC: u32 = 0 as u32;
pub const QCEDEV_AES_MODE_ECB: u32 = 1 as u32;
pub const QCEDEV_AES_MODE_CTR: u32 = 2 as u32;
pub const QCEDEV_AES_MODE_XTS: u32 = 3 as u32;
pub const QCEDEV_AES_MODE_CCM: u32 = 4 as u32;
pub const QCEDEV_DES_MODE_CBC: u32 = 5 as u32;
pub const QCEDEV_DES_MODE_ECB: u32 = 6 as u32;
pub const QCEDEV_AES_DES_MODE_LAST: u32 = 7 as u32;

// enum qcedev_crypto_oper_type
pub const QCEDEV_CRYPTO_OPER_CIPHER: u32 = 0 as u32;
pub const QCEDEV_CRYPTO_OPER_SHA: u32 = 1 as u32;
pub const QCEDEV_CRYPTO_OPER_OFFLOAD_CIPHER: u32 = 2 as u32;
pub const QCEDEV_CRYPTO_OPER_LAST: u32 = 3 as u32;

// enum qcedev_mem_type
pub const MEM_ION: u32 = 0 as u32;

// enum qcedev_offload_err_enum
pub const QCEDEV_OFFLOAD_NO_ERROR: u32 = 0 as u32;
pub const QCEDEV_OFFLOAD_GENERIC_ERROR: u32 = 1 as u32;
pub const QCEDEV_OFFLOAD_KEY_TIMER_EXPIRED_ERROR: u32 = 2 as u32;
pub const QCEDEV_OFFLOAD_KEY_PAUSE_ERROR: u32 = 3 as u32;

// enum qcedev_offload_oper_enum
pub const QCEDEV_OFFLOAD_HLOS_HLOS: u32 = 1 as u32;
pub const QCEDEV_OFFLOAD_HLOS_HLOS_1: u32 = 2 as u32;
pub const QCEDEV_OFFLOAD_HLOS_CPB: u32 = 3 as u32;
pub const QCEDEV_OFFLOAD_HLOS_CPB_1: u32 = 4 as u32;
pub const QCEDEV_OFFLOAD_CPB_HLOS: u32 = 5 as u32;
pub const QCEDEV_OFFLOAD_OPER_LAST: u32 = 6 as u32;

// enum qcedev_oper_enum
pub const QCEDEV_OPER_DEC: u32 = 0 as u32;
pub const QCEDEV_OPER_ENC: u32 = 1 as u32;
pub const QCEDEV_OPER_DEC_NO_KEY: u32 = 2 as u32;
pub const QCEDEV_OPER_ENC_NO_KEY: u32 = 3 as u32;
pub const QCEDEV_OPER_LAST: u32 = 4 as u32;

// enum qcedev_req_status
pub const QCEDEV_REQ_CURRENT: u32 = 0 as u32;
pub const QCEDEV_REQ_WAITING: u32 = 1 as u32;
pub const QCEDEV_REQ_SUBMITTED: u32 = 2 as u32;
pub const QCEDEV_REQ_DONE: u32 = 3 as u32;

// enum qcedev_sha_alg_enum
pub const QCEDEV_ALG_SHA1: u32 = 0 as u32;
pub const QCEDEV_ALG_SHA256: u32 = 1 as u32;
pub const QCEDEV_ALG_SHA1_HMAC: u32 = 2 as u32;
pub const QCEDEV_ALG_SHA256_HMAC: u32 = 3 as u32;
pub const QCEDEV_ALG_AES_CMAC: u32 = 4 as u32;
pub const QCEDEV_ALG_SHA_ALG_LAST: u32 = 5 as u32;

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
pub union __anon_rec_efd52644ded6 {
    pub rlock: raw_spinlock,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_efd52644ded6 {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_efd52644ded6>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_efd52644ded6>()];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ahash_request {
    _pad_0: [u8; 48],
    pub nbytes: u32, // offset=48
    _pad_1: [u8; 4],
    pub src: *mut scatterlist, // offset=56
    _pad_2: [u8; 88],
}
unsafe impl Sync for ahash_request {}
const _: [(); 152] = [(); core::mem::size_of::<ahash_request>()];
const _: [(); 8] = [(); core::mem::align_of::<ahash_request>()];
const _: [(); 48] = [(); core::mem::offset_of!(ahash_request, nbytes)];
const _: [(); 56] = [(); core::mem::offset_of!(ahash_request, src)];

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
pub struct buf_info {
    pub vaddr: *mut u8, // offset=0
    pub len: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for buf_info {}
const _: [(); 16] = [(); core::mem::size_of::<buf_info>()];
const _: [(); 8] = [(); core::mem::align_of::<buf_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(buf_info, vaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(buf_info, len)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdev {
    _pad_0: [u8; 64],
    pub owner: *mut module, // offset=64
    _pad_1: [u8; 32],
}
unsafe impl Sync for cdev {}
const _: [(); 104] = [(); core::mem::size_of::<cdev>()];
const _: [(); 8] = [(); core::mem::align_of::<cdev>()];
const _: [(); 64] = [(); core::mem::offset_of!(cdev, owner)];

// module-local | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ce_hw_support {
    pub sha1_hmac_20: bool, // offset=0
    pub sha1_hmac: bool, // offset=1
    pub sha256_hmac: bool, // offset=2
    pub sha_hmac: bool, // offset=3
    pub cmac: bool, // offset=4
    pub aes_key_192: bool, // offset=5
    pub aes_xts: bool, // offset=6
    pub aes_ccm: bool, // offset=7
    pub ota: bool, // offset=8
    pub aligned_only: bool, // offset=9
    pub bam: bool, // offset=10
    pub is_shared: bool, // offset=11
    pub hw_key: bool, // offset=12
    pub use_sw_aes_cbc_ecb_ctr_algo: bool, // offset=13
    pub use_sw_aead_algo: bool, // offset=14
    pub use_sw_aes_xts_algo: bool, // offset=15
    pub use_sw_ahash_algo: bool, // offset=16
    pub use_sw_hmac_algo: bool, // offset=17
    pub use_sw_aes_ccm_algo: bool, // offset=18
    pub clk_mgmt_sus_res: bool, // offset=19
    pub req_bw_before_clk: bool, // offset=20
    _pad_0: [u8; 3],
    pub ce_device: u32, // offset=24
    pub ce_hw_instance: u32, // offset=28
    pub max_request: u32, // offset=32
}
unsafe impl Sync for ce_hw_support {}
const _: [(); 36] = [(); core::mem::size_of::<ce_hw_support>()];
const _: [(); 4] = [(); core::mem::align_of::<ce_hw_support>()];
const _: [(); 0] = [(); core::mem::offset_of!(ce_hw_support, sha1_hmac_20)];
const _: [(); 1] = [(); core::mem::offset_of!(ce_hw_support, sha1_hmac)];
const _: [(); 2] = [(); core::mem::offset_of!(ce_hw_support, sha256_hmac)];
const _: [(); 3] = [(); core::mem::offset_of!(ce_hw_support, sha_hmac)];
const _: [(); 4] = [(); core::mem::offset_of!(ce_hw_support, cmac)];
const _: [(); 5] = [(); core::mem::offset_of!(ce_hw_support, aes_key_192)];
const _: [(); 6] = [(); core::mem::offset_of!(ce_hw_support, aes_xts)];
const _: [(); 7] = [(); core::mem::offset_of!(ce_hw_support, aes_ccm)];
const _: [(); 8] = [(); core::mem::offset_of!(ce_hw_support, ota)];
const _: [(); 9] = [(); core::mem::offset_of!(ce_hw_support, aligned_only)];
const _: [(); 10] = [(); core::mem::offset_of!(ce_hw_support, bam)];
const _: [(); 11] = [(); core::mem::offset_of!(ce_hw_support, is_shared)];
const _: [(); 12] = [(); core::mem::offset_of!(ce_hw_support, hw_key)];
const _: [(); 13] = [(); core::mem::offset_of!(ce_hw_support, use_sw_aes_cbc_ecb_ctr_algo)];
const _: [(); 14] = [(); core::mem::offset_of!(ce_hw_support, use_sw_aead_algo)];
const _: [(); 15] = [(); core::mem::offset_of!(ce_hw_support, use_sw_aes_xts_algo)];
const _: [(); 16] = [(); core::mem::offset_of!(ce_hw_support, use_sw_ahash_algo)];
const _: [(); 17] = [(); core::mem::offset_of!(ce_hw_support, use_sw_hmac_algo)];
const _: [(); 18] = [(); core::mem::offset_of!(ce_hw_support, use_sw_aes_ccm_algo)];
const _: [(); 19] = [(); core::mem::offset_of!(ce_hw_support, clk_mgmt_sus_res)];
const _: [(); 20] = [(); core::mem::offset_of!(ce_hw_support, req_bw_before_clk)];
const _: [(); 24] = [(); core::mem::offset_of!(ce_hw_support, ce_device)];
const _: [(); 28] = [(); core::mem::offset_of!(ce_hw_support, ce_hw_instance)];
const _: [(); 32] = [(); core::mem::offset_of!(ce_hw_support, max_request)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct class {
    _pad_0: [u8; 96],
}
unsafe impl Sync for class {}
const _: [(); 96] = [(); core::mem::size_of::<class>()];
const _: [(); 8] = [(); core::mem::align_of::<class>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct context_bank_info {
    pub list: list_head, // offset=0
    pub name: *const u8, // offset=16
    pub buffer_type: u32, // offset=24
    pub start_addr: u32, // offset=28
    pub size: u32, // offset=32
    pub is_secure: bool, // offset=36
    _pad_0: [u8; 3],
    pub dev: *mut device, // offset=40
    pub mapping: *mut dma_iommu_mapping, // offset=48
}
unsafe impl Sync for context_bank_info {}
const _: [(); 56] = [(); core::mem::size_of::<context_bank_info>()];
const _: [(); 8] = [(); core::mem::align_of::<context_bank_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(context_bank_info, list)];
const _: [(); 16] = [(); core::mem::offset_of!(context_bank_info, name)];
const _: [(); 24] = [(); core::mem::offset_of!(context_bank_info, buffer_type)];
const _: [(); 28] = [(); core::mem::offset_of!(context_bank_info, start_addr)];
const _: [(); 32] = [(); core::mem::offset_of!(context_bank_info, size)];
const _: [(); 36] = [(); core::mem::offset_of!(context_bank_info, is_secure)];
const _: [(); 40] = [(); core::mem::offset_of!(context_bank_info, dev)];
const _: [(); 48] = [(); core::mem::offset_of!(context_bank_info, mapping)];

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
    _pad_0: [u8; 64],
    pub parent: *mut device, // offset=64
    _pad_1: [u8; 40],
    pub platform_data: *mut core::ffi::c_void, // offset=112
    _pad_2: [u8; 520],
    pub dma_parms: *mut device_dma_parameters, // offset=640
    _pad_3: [u8; 64],
    pub of_node: *mut device_node, // offset=712
    _pad_4: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 64] = [(); core::mem::offset_of!(device, parent)];
const _: [(); 112] = [(); core::mem::offset_of!(device, platform_data)];
const _: [(); 640] = [(); core::mem::offset_of!(device, dma_parms)];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_dma_parameters {
    _pad_0: [u8; 16],
}
unsafe impl Sync for device_dma_parameters {}
const _: [(); 16] = [(); core::mem::size_of::<device_dma_parameters>()];
const _: [(); 8] = [(); core::mem::align_of::<device_dma_parameters>()];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 32],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_1: [u8; 104],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dma_buf {
    _pad_0: [u8; 232],
}
unsafe impl Sync for dma_buf {}
const _: [(); 232] = [(); core::mem::size_of::<dma_buf>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf>()];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_buf_attachment {
    _pad_0: [u8; 64],
    pub dma_map_attrs: u64, // offset=64
}
unsafe impl Sync for dma_buf_attachment {}
const _: [(); 72] = [(); core::mem::size_of::<dma_buf_attachment>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf_attachment>()];
const _: [(); 64] = [(); core::mem::offset_of!(dma_buf_attachment, dma_map_attrs)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_iommu_mapping { _opaque: [u8; 0] }
unsafe impl Sync for dma_iommu_mapping {}

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_mapping_info {
    pub dev: *mut device, // offset=0
    pub mapping: *mut dma_iommu_mapping, // offset=8
    pub table: *mut sg_table, // offset=16
    pub attach: *mut dma_buf_attachment, // offset=24
    pub buf: *mut dma_buf, // offset=32
}
unsafe impl Sync for dma_mapping_info {}
const _: [(); 40] = [(); core::mem::size_of::<dma_mapping_info>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_mapping_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_mapping_info, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(dma_mapping_info, mapping)];
const _: [(); 16] = [(); core::mem::offset_of!(dma_mapping_info, table)];
const _: [(); 24] = [(); core::mem::offset_of!(dma_mapping_info, attach)];
const _: [(); 32] = [(); core::mem::offset_of!(dma_mapping_info, buf)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 24],
    pub private_data: *mut core::ffi::c_void, // offset=24
    _pad_1: [u8; 144],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 24] = [(); core::mem::offset_of!(file, private_data)];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    pub owner: *mut module, // offset=0
    _pad_0: [u8; 16],
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 40],
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=80
    _pad_2: [u8; 16],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_3: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=120
    _pad_4: [u8; 152],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_operations, owner)];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icc_path { _opaque: [u8; 0] }
unsafe impl Sync for icc_path {}

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 76],
    pub i_rdev: u32, // offset=76
    _pad_1: [u8; 480],
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];
const _: [(); 76] = [(); core::mem::offset_of!(inode, i_rdev)];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct list_head {
    pub next: *mut list_head, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(list_head, next)];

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

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ce_hw_support {
    pub ce_shared: u32, // offset=0
    pub shared_ce_resource: u32, // offset=4
    pub hw_key_support: u32, // offset=8
    pub sha_hmac: u32, // offset=12
}
unsafe impl Sync for msm_ce_hw_support {}
const _: [(); 16] = [(); core::mem::size_of::<msm_ce_hw_support>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_ce_hw_support>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ce_hw_support, ce_shared)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_ce_hw_support, shared_ce_resource)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_ce_hw_support, hw_key_support)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_ce_hw_support, sha_hmac)];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_dev_auxdata {
    _pad_0: [u8; 32],
}
unsafe impl Sync for of_dev_auxdata {}
const _: [(); 32] = [(); core::mem::size_of::<of_dev_auxdata>()];
const _: [(); 8] = [(); core::mem::align_of::<of_dev_auxdata>()];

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

// kernel-abi | clang sizeof=3 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pattern_info {
    pub patt_sz: u8, // offset=0
    pub proc_data_sz: u8, // offset=1
    pub patt_offset: u8, // offset=2
}
unsafe impl Sync for pattern_info {}
const _: [(); 3] = [(); core::mem::size_of::<pattern_info>()];
const _: [(); 1] = [(); core::mem::align_of::<pattern_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(pattern_info, patt_sz)];
const _: [(); 1] = [(); core::mem::offset_of!(pattern_info, proc_data_sz)];
const _: [(); 2] = [(); core::mem::offset_of!(pattern_info, patt_offset)];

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
    _pad_0: [u8; 8],
    pub suspend: Option<unsafe extern "C" fn(*mut platform_device, pm_message) -> i32>, // offset=24
    pub resume: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=32
    pub driver: device_driver, // offset=40
    _pad_1: [u8; 16],
}
unsafe impl Sync for platform_driver {}
const _: [(); 208] = [(); core::mem::size_of::<platform_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_driver, remove)];
const _: [(); 24] = [(); core::mem::offset_of!(platform_driver, suspend)];
const _: [(); 32] = [(); core::mem::offset_of!(platform_driver, resume)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_driver, driver)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct pm_message {
    _pad_0: [u8; 4],
}
unsafe impl Sync for pm_message {}
const _: [(); 4] = [(); core::mem::size_of::<pm_message>()];
const _: [(); 4] = [(); core::mem::align_of::<pm_message>()];

// module-local | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qce_error {
    pub no_error: bool, // offset=0
    pub timer_error: bool, // offset=1
    pub key_paused: bool, // offset=2
    pub generic_error: bool, // offset=3
}
unsafe impl Sync for qce_error {}
const _: [(); 4] = [(); core::mem::size_of::<qce_error>()];
const _: [(); 1] = [(); core::mem::align_of::<qce_error>()];
const _: [(); 0] = [(); core::mem::offset_of!(qce_error, no_error)];
const _: [(); 1] = [(); core::mem::offset_of!(qce_error, timer_error)];
const _: [(); 2] = [(); core::mem::offset_of!(qce_error, key_paused)];
const _: [(); 3] = [(); core::mem::offset_of!(qce_error, generic_error)];

// module-local | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qce_req {
    pub op: u32, // offset=0
    _pad_0: [u8; 4],
    pub qce_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)>, // offset=8
    pub areq: *mut core::ffi::c_void, // offset=16
    pub alg: u32, // offset=24
    pub dir: u32, // offset=28
    pub mode: u32, // offset=32
    pub auth_alg: u32, // offset=36
    pub authkey: *mut u8, // offset=40
    pub authklen: u32, // offset=48
    pub authsize: u32, // offset=52
    pub nonce: [u8; 16], // offset=56
    pub assoc: *mut u8, // offset=72
    pub assoclen: u32, // offset=80
    _pad_1: [u8; 4],
    pub asg: *mut scatterlist, // offset=88
    pub enckey: *mut u8, // offset=96
    pub encklen: u32, // offset=104
    _pad_2: [u8; 4],
    pub iv: *mut u8, // offset=112
    pub ivsize: u32, // offset=120
    pub iv_ctr_size: u32, // offset=124
    pub cryptlen: u32, // offset=128
    pub use_pmem: u32, // offset=132
    pub pmem: *mut qcedev_pmem_info, // offset=136
    pub flags: u32, // offset=144
    pub offload_op: u32, // offset=148
    pub is_pattern_valid: bool, // offset=152
    _pad_3: [u8; 3],
    pub pattern_info: u32, // offset=156
    pub block_offset: u32, // offset=160
    pub is_copy_op: bool, // offset=164
    _pad_4: [u8; 3],
    pub current_req_info: i32, // offset=168
    _pad_5: [u8; 4],
}
unsafe impl Sync for qce_req {}
const _: [(); 176] = [(); core::mem::size_of::<qce_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qce_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qce_req, op)];
const _: [(); 8] = [(); core::mem::offset_of!(qce_req, qce_cb)];
const _: [(); 16] = [(); core::mem::offset_of!(qce_req, areq)];
const _: [(); 24] = [(); core::mem::offset_of!(qce_req, alg)];
const _: [(); 28] = [(); core::mem::offset_of!(qce_req, dir)];
const _: [(); 32] = [(); core::mem::offset_of!(qce_req, mode)];
const _: [(); 36] = [(); core::mem::offset_of!(qce_req, auth_alg)];
const _: [(); 40] = [(); core::mem::offset_of!(qce_req, authkey)];
const _: [(); 48] = [(); core::mem::offset_of!(qce_req, authklen)];
const _: [(); 52] = [(); core::mem::offset_of!(qce_req, authsize)];
const _: [(); 56] = [(); core::mem::offset_of!(qce_req, nonce)];
const _: [(); 72] = [(); core::mem::offset_of!(qce_req, assoc)];
const _: [(); 80] = [(); core::mem::offset_of!(qce_req, assoclen)];
const _: [(); 88] = [(); core::mem::offset_of!(qce_req, asg)];
const _: [(); 96] = [(); core::mem::offset_of!(qce_req, enckey)];
const _: [(); 104] = [(); core::mem::offset_of!(qce_req, encklen)];
const _: [(); 112] = [(); core::mem::offset_of!(qce_req, iv)];
const _: [(); 120] = [(); core::mem::offset_of!(qce_req, ivsize)];
const _: [(); 124] = [(); core::mem::offset_of!(qce_req, iv_ctr_size)];
const _: [(); 128] = [(); core::mem::offset_of!(qce_req, cryptlen)];
const _: [(); 132] = [(); core::mem::offset_of!(qce_req, use_pmem)];
const _: [(); 136] = [(); core::mem::offset_of!(qce_req, pmem)];
const _: [(); 144] = [(); core::mem::offset_of!(qce_req, flags)];
const _: [(); 148] = [(); core::mem::offset_of!(qce_req, offload_op)];
const _: [(); 152] = [(); core::mem::offset_of!(qce_req, is_pattern_valid)];
const _: [(); 156] = [(); core::mem::offset_of!(qce_req, pattern_info)];
const _: [(); 160] = [(); core::mem::offset_of!(qce_req, block_offset)];
const _: [(); 164] = [(); core::mem::offset_of!(qce_req, is_copy_op)];
const _: [(); 168] = [(); core::mem::offset_of!(qce_req, current_req_info)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qce_sha_req {
    pub qce_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)>, // offset=0
    pub alg: u32, // offset=8
    _pad_0: [u8; 4],
    pub digest: *mut u8, // offset=16
    pub src: *mut scatterlist, // offset=24
    pub auth_data: [u32; 4], // offset=32
    pub authkey: *mut u8, // offset=48
    pub authklen: u32, // offset=56
    pub first_blk: bool, // offset=60
    pub last_blk: bool, // offset=61
    _pad_1: [u8; 2],
    pub size: u32, // offset=64
    _pad_2: [u8; 4],
    pub areq: *mut core::ffi::c_void, // offset=72
    pub flags: u32, // offset=80
    pub current_req_info: i32, // offset=84
}
unsafe impl Sync for qce_sha_req {}
const _: [(); 88] = [(); core::mem::size_of::<qce_sha_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qce_sha_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qce_sha_req, qce_cb)];
const _: [(); 8] = [(); core::mem::offset_of!(qce_sha_req, alg)];
const _: [(); 16] = [(); core::mem::offset_of!(qce_sha_req, digest)];
const _: [(); 24] = [(); core::mem::offset_of!(qce_sha_req, src)];
const _: [(); 32] = [(); core::mem::offset_of!(qce_sha_req, auth_data)];
const _: [(); 48] = [(); core::mem::offset_of!(qce_sha_req, authkey)];
const _: [(); 56] = [(); core::mem::offset_of!(qce_sha_req, authklen)];
const _: [(); 60] = [(); core::mem::offset_of!(qce_sha_req, first_blk)];
const _: [(); 61] = [(); core::mem::offset_of!(qce_sha_req, last_blk)];
const _: [(); 64] = [(); core::mem::offset_of!(qce_sha_req, size)];
const _: [(); 72] = [(); core::mem::offset_of!(qce_sha_req, areq)];
const _: [(); 80] = [(); core::mem::offset_of!(qce_sha_req, flags)];
const _: [(); 84] = [(); core::mem::offset_of!(qce_sha_req, current_req_info)];

// module-local | clang sizeof=936 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_async_req {
    pub list: list_head, // offset=0
    pub complete: completion, // offset=16
    pub op_type: u32, // offset=48
    _pad_0: [u8; 4],
    pub cipher_op_req: qcedev_cipher_op_req, // offset=56
    pub cipher_req: qcedev_cipher_req, // offset=728
    _pad_1: [u8; 72],
    pub handle: *mut qcedev_handle, // offset=888
    pub err: i32, // offset=896
    _pad_2: [u8; 4],
    pub wait_q: wait_queue_head, // offset=904
    pub state: u16, // offset=928
    pub timed_out: bool, // offset=930
    _pad_3: [u8; 5],
}
unsafe impl Sync for qcedev_async_req {}
impl qcedev_async_req {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_offload_cipher_op_req(this: *mut Self) -> *mut qcedev_offload_cipher_op_req {
        (this as *mut u8).add(56) as *mut qcedev_offload_cipher_op_req
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_offload_cipher_op_req(this: *const Self) -> qcedev_offload_cipher_op_req {
        core::ptr::read_unaligned((this as *const u8).add(56) as *const qcedev_offload_cipher_op_req)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_offload_cipher_op_req(this: *mut Self, __val: qcedev_offload_cipher_op_req) {
        core::ptr::write_unaligned((this as *mut u8).add(56) as *mut qcedev_offload_cipher_op_req, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_sha_op_req(this: *mut Self) -> *mut qcedev_sha_op_req {
        (this as *mut u8).add(56) as *mut qcedev_sha_op_req
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_sha_op_req(this: *const Self) -> qcedev_sha_op_req {
        core::ptr::read_unaligned((this as *const u8).add(56) as *const qcedev_sha_op_req)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_sha_op_req(this: *mut Self, __val: qcedev_sha_op_req) {
        core::ptr::write_unaligned((this as *mut u8).add(56) as *mut qcedev_sha_op_req, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_sha_req(this: *mut Self) -> *mut qcedev_sha_req {
        (this as *mut u8).add(728) as *mut qcedev_sha_req
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_sha_req(this: *const Self) -> qcedev_sha_req {
        core::ptr::read_unaligned((this as *const u8).add(728) as *const qcedev_sha_req)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_sha_req(this: *mut Self, __val: qcedev_sha_req) {
        core::ptr::write_unaligned((this as *mut u8).add(728) as *mut qcedev_sha_req, __val);
    }
}
const _: [(); 936] = [(); core::mem::size_of::<qcedev_async_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qcedev_async_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcedev_async_req, list)];
const _: [(); 16] = [(); core::mem::offset_of!(qcedev_async_req, complete)];
const _: [(); 48] = [(); core::mem::offset_of!(qcedev_async_req, op_type)];
const _: [(); 56] = [(); core::mem::offset_of!(qcedev_async_req, cipher_op_req)];
const _: [(); 728] = [(); core::mem::offset_of!(qcedev_async_req, cipher_req)];
const _: [(); 888] = [(); core::mem::offset_of!(qcedev_async_req, handle)];
const _: [(); 896] = [(); core::mem::offset_of!(qcedev_async_req, err)];
const _: [(); 904] = [(); core::mem::offset_of!(qcedev_async_req, wait_q)];
const _: [(); 928] = [(); core::mem::offset_of!(qcedev_async_req, state)];
const _: [(); 930] = [(); core::mem::offset_of!(qcedev_async_req, timed_out)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_buffer_list {
    pub list: list_head, // offset=0
    pub lock: mutex, // offset=16
}
unsafe impl Sync for qcedev_buffer_list {}
const _: [(); 40] = [(); core::mem::size_of::<qcedev_buffer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<qcedev_buffer_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcedev_buffer_list, list)];
const _: [(); 16] = [(); core::mem::offset_of!(qcedev_buffer_list, lock)];

// kernel-abi | clang sizeof=672 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_cipher_op_req {
    pub use_pmem: u8, // offset=0
    _pad_0: [u8; 7],
    pub vbuf: qcedev_vbuf_info, // offset=8
    _pad_1: [u8; 16],
    pub entries: u32, // offset=536
    pub data_len: u32, // offset=540
    _pad_2: [u8; 1],
    pub enckey: [u8; 64], // offset=545
    _pad_3: [u8; 3],
    pub encklen: u32, // offset=612
    pub iv: [u8; 32], // offset=616
    pub ivlen: u32, // offset=648
    pub byteoffset: u32, // offset=652
    pub alg: u32, // offset=656
    pub mode: u32, // offset=660
    pub op: u32, // offset=664
    _pad_4: [u8; 4],
}
unsafe impl Sync for qcedev_cipher_op_req {}
const _: [(); 672] = [(); core::mem::size_of::<qcedev_cipher_op_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qcedev_cipher_op_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcedev_cipher_op_req, use_pmem)];
const _: [(); 8] = [(); core::mem::offset_of!(qcedev_cipher_op_req, vbuf)];
const _: [(); 536] = [(); core::mem::offset_of!(qcedev_cipher_op_req, entries)];
const _: [(); 540] = [(); core::mem::offset_of!(qcedev_cipher_op_req, data_len)];
const _: [(); 545] = [(); core::mem::offset_of!(qcedev_cipher_op_req, enckey)];
const _: [(); 612] = [(); core::mem::offset_of!(qcedev_cipher_op_req, encklen)];
const _: [(); 616] = [(); core::mem::offset_of!(qcedev_cipher_op_req, iv)];
const _: [(); 648] = [(); core::mem::offset_of!(qcedev_cipher_op_req, ivlen)];
const _: [(); 652] = [(); core::mem::offset_of!(qcedev_cipher_op_req, byteoffset)];
const _: [(); 656] = [(); core::mem::offset_of!(qcedev_cipher_op_req, alg)];
const _: [(); 660] = [(); core::mem::offset_of!(qcedev_cipher_op_req, mode)];
const _: [(); 664] = [(); core::mem::offset_of!(qcedev_cipher_op_req, op)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_cipher_req {
    pub creq: skcipher_request, // offset=0
    pub cookie: *mut core::ffi::c_void, // offset=80
}
unsafe impl Sync for qcedev_cipher_req {}
const _: [(); 88] = [(); core::mem::size_of::<qcedev_cipher_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qcedev_cipher_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcedev_cipher_req, creq)];
const _: [(); 80] = [(); core::mem::offset_of!(qcedev_cipher_req, cookie)];

// module-local | clang sizeof=312 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_control {
    pub platform_support: msm_ce_hw_support, // offset=0
    pub ce_lock_count: u32, // offset=16
    pub high_bw_req_count: u32, // offset=20
    pub ce_support: ce_hw_support, // offset=24
    _pad_0: [u8; 4],
    pub icc_path: *mut icc_path, // offset=64
    pub icc_avg_bw: u32, // offset=72
    pub icc_peak_bw: u32, // offset=76
    pub cdev: cdev, // offset=80
    pub minor: i32, // offset=184
    _pad_1: [u8; 4],
    pub qce: *mut core::ffi::c_void, // offset=192
    pub pdev: *mut platform_device, // offset=200
    pub magic: u32, // offset=208
    _pad_2: [u8; 4],
    pub ready_commands: list_head, // offset=216
    pub active_command: *mut qcedev_async_req, // offset=232
    pub lock: spinlock, // offset=240
    _pad_3: [u8; 4],
    pub done_tasklet: tasklet_struct, // offset=248
    pub context_banks: list_head, // offset=288
    pub mem_client: *mut qcedev_mem_client, // offset=304
}
unsafe impl Sync for qcedev_control {}
const _: [(); 312] = [(); core::mem::size_of::<qcedev_control>()];
const _: [(); 8] = [(); core::mem::align_of::<qcedev_control>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcedev_control, platform_support)];
const _: [(); 16] = [(); core::mem::offset_of!(qcedev_control, ce_lock_count)];
const _: [(); 20] = [(); core::mem::offset_of!(qcedev_control, high_bw_req_count)];
const _: [(); 24] = [(); core::mem::offset_of!(qcedev_control, ce_support)];
const _: [(); 64] = [(); core::mem::offset_of!(qcedev_control, icc_path)];
const _: [(); 72] = [(); core::mem::offset_of!(qcedev_control, icc_avg_bw)];
const _: [(); 76] = [(); core::mem::offset_of!(qcedev_control, icc_peak_bw)];
const _: [(); 80] = [(); core::mem::offset_of!(qcedev_control, cdev)];
const _: [(); 184] = [(); core::mem::offset_of!(qcedev_control, minor)];
const _: [(); 192] = [(); core::mem::offset_of!(qcedev_control, qce)];
const _: [(); 200] = [(); core::mem::offset_of!(qcedev_control, pdev)];
const _: [(); 208] = [(); core::mem::offset_of!(qcedev_control, magic)];
const _: [(); 216] = [(); core::mem::offset_of!(qcedev_control, ready_commands)];
const _: [(); 232] = [(); core::mem::offset_of!(qcedev_control, active_command)];
const _: [(); 240] = [(); core::mem::offset_of!(qcedev_control, lock)];
const _: [(); 248] = [(); core::mem::offset_of!(qcedev_control, done_tasklet)];
const _: [(); 288] = [(); core::mem::offset_of!(qcedev_control, context_banks)];
const _: [(); 304] = [(); core::mem::offset_of!(qcedev_control, mem_client)];

// module-local | clang sizeof=240 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_handle {
    pub cntl: *mut qcedev_control, // offset=0
    pub sha_ctxt: qcedev_sha_ctxt, // offset=8
    _pad_0: [u8; 4],
    pub registeredbufs: qcedev_buffer_list, // offset=200
}
unsafe impl Sync for qcedev_handle {}
const _: [(); 240] = [(); core::mem::size_of::<qcedev_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<qcedev_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcedev_handle, cntl)];
const _: [(); 8] = [(); core::mem::offset_of!(qcedev_handle, sha_ctxt)];
const _: [(); 200] = [(); core::mem::offset_of!(qcedev_handle, registeredbufs)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_ion_buf_info {
    pub mapping_info: dma_mapping_info, // offset=0
    pub iova: u64, // offset=40
    pub mapped_buf_size: u64, // offset=48
    pub ion_fd: i32, // offset=56
    _pad_0: [u8; 4],
}
unsafe impl Sync for qcedev_ion_buf_info {}
const _: [(); 64] = [(); core::mem::size_of::<qcedev_ion_buf_info>()];
const _: [(); 8] = [(); core::mem::align_of::<qcedev_ion_buf_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcedev_ion_buf_info, mapping_info)];
const _: [(); 40] = [(); core::mem::offset_of!(qcedev_ion_buf_info, iova)];
const _: [(); 48] = [(); core::mem::offset_of!(qcedev_ion_buf_info, mapped_buf_size)];
const _: [(); 56] = [(); core::mem::offset_of!(qcedev_ion_buf_info, ion_fd)];

// kernel-abi | clang sizeof=328 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_map_buf_req {
    pub fd: [i32; 16], // offset=0
    pub num_fds: u32, // offset=64
    pub fd_size: [u32; 16], // offset=68
    pub fd_offset: [u32; 16], // offset=132
    _pad_0: [u8; 4],
    pub buf_vaddr: [u64; 16], // offset=200
}
unsafe impl Sync for qcedev_map_buf_req {}
const _: [(); 328] = [(); core::mem::size_of::<qcedev_map_buf_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qcedev_map_buf_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcedev_map_buf_req, fd)];
const _: [(); 64] = [(); core::mem::offset_of!(qcedev_map_buf_req, num_fds)];
const _: [(); 68] = [(); core::mem::offset_of!(qcedev_map_buf_req, fd_size)];
const _: [(); 132] = [(); core::mem::offset_of!(qcedev_map_buf_req, fd_offset)];
const _: [(); 200] = [(); core::mem::offset_of!(qcedev_map_buf_req, buf_vaddr)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_mem_client {
    pub mtype: u32, // offset=0
}
unsafe impl Sync for qcedev_mem_client {}
const _: [(); 4] = [(); core::mem::size_of::<qcedev_mem_client>()];
const _: [(); 4] = [(); core::mem::align_of::<qcedev_mem_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcedev_mem_client, mtype)];

// kernel-abi | clang sizeof=600 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_offload_cipher_op_req {
    pub vbuf: qcedev_vbuf_info, // offset=0
    pub entries: u32, // offset=512
    pub data_len: u32, // offset=516
    _pad_0: [u8; 4],
    pub encklen: u32, // offset=524
    pub iv: [u8; 32], // offset=528
    pub ivlen: u32, // offset=560
    pub iv_ctr_size: u32, // offset=564
    pub byteoffset: u32, // offset=568
    pub block_offset: u8, // offset=572
    pub is_pattern_valid: u8, // offset=573
    pub is_copy_op: u8, // offset=574
    pub encrypt: u8, // offset=575
    pub pattern_info: pattern_info, // offset=576
    _pad_1: [u8; 1],
    pub alg: u32, // offset=580
    pub mode: u32, // offset=584
    pub op: u32, // offset=588
    pub err: u32, // offset=592
    _pad_2: [u8; 4],
}
unsafe impl Sync for qcedev_offload_cipher_op_req {}
const _: [(); 600] = [(); core::mem::size_of::<qcedev_offload_cipher_op_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qcedev_offload_cipher_op_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcedev_offload_cipher_op_req, vbuf)];
const _: [(); 512] = [(); core::mem::offset_of!(qcedev_offload_cipher_op_req, entries)];
const _: [(); 516] = [(); core::mem::offset_of!(qcedev_offload_cipher_op_req, data_len)];
const _: [(); 524] = [(); core::mem::offset_of!(qcedev_offload_cipher_op_req, encklen)];
const _: [(); 528] = [(); core::mem::offset_of!(qcedev_offload_cipher_op_req, iv)];
const _: [(); 560] = [(); core::mem::offset_of!(qcedev_offload_cipher_op_req, ivlen)];
const _: [(); 564] = [(); core::mem::offset_of!(qcedev_offload_cipher_op_req, iv_ctr_size)];
const _: [(); 568] = [(); core::mem::offset_of!(qcedev_offload_cipher_op_req, byteoffset)];
const _: [(); 572] = [(); core::mem::offset_of!(qcedev_offload_cipher_op_req, block_offset)];
const _: [(); 573] = [(); core::mem::offset_of!(qcedev_offload_cipher_op_req, is_pattern_valid)];
const _: [(); 574] = [(); core::mem::offset_of!(qcedev_offload_cipher_op_req, is_copy_op)];
const _: [(); 575] = [(); core::mem::offset_of!(qcedev_offload_cipher_op_req, encrypt)];
const _: [(); 576] = [(); core::mem::offset_of!(qcedev_offload_cipher_op_req, pattern_info)];
const _: [(); 580] = [(); core::mem::offset_of!(qcedev_offload_cipher_op_req, alg)];
const _: [(); 584] = [(); core::mem::offset_of!(qcedev_offload_cipher_op_req, mode)];
const _: [(); 588] = [(); core::mem::offset_of!(qcedev_offload_cipher_op_req, op)];
const _: [(); 592] = [(); core::mem::offset_of!(qcedev_offload_cipher_op_req, err)];

// kernel-abi | clang sizeof=528 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qcedev_pmem_info {
    _pad_0: [u8; 528],
}
unsafe impl Sync for qcedev_pmem_info {}
const _: [(); 528] = [(); core::mem::size_of::<qcedev_pmem_info>()];
const _: [(); 8] = [(); core::mem::align_of::<qcedev_pmem_info>()];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_reg_buf_info {
    pub list: list_head, // offset=0
    pub ion_buf: qcedev_ion_buf_info, // offset=16
    pub ref_count: atomic_t, // offset=80
    _pad_0: [u8; 4],
}
unsafe impl Sync for qcedev_reg_buf_info {}
const _: [(); 88] = [(); core::mem::size_of::<qcedev_reg_buf_info>()];
const _: [(); 8] = [(); core::mem::align_of::<qcedev_reg_buf_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcedev_reg_buf_info, list)];
const _: [(); 16] = [(); core::mem::offset_of!(qcedev_reg_buf_info, ion_buf)];
const _: [(); 80] = [(); core::mem::offset_of!(qcedev_reg_buf_info, ref_count)];

// module-local | clang sizeof=188 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_sha_ctxt {
    pub auth_data: [u32; 4], // offset=0
    pub digest: [u8; 32], // offset=16
    pub diglen: u32, // offset=48
    pub trailing_buf: [u8; 64], // offset=52
    pub trailing_buf_len: u32, // offset=116
    pub first_blk: u8, // offset=120
    pub last_blk: u8, // offset=121
    pub authkey: [u8; 64], // offset=122
    pub init_done: bool, // offset=186
    _pad_0: [u8; 1],
}
unsafe impl Sync for qcedev_sha_ctxt {}
const _: [(); 188] = [(); core::mem::size_of::<qcedev_sha_ctxt>()];
const _: [(); 4] = [(); core::mem::align_of::<qcedev_sha_ctxt>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcedev_sha_ctxt, auth_data)];
const _: [(); 16] = [(); core::mem::offset_of!(qcedev_sha_ctxt, digest)];
const _: [(); 48] = [(); core::mem::offset_of!(qcedev_sha_ctxt, diglen)];
const _: [(); 52] = [(); core::mem::offset_of!(qcedev_sha_ctxt, trailing_buf)];
const _: [(); 116] = [(); core::mem::offset_of!(qcedev_sha_ctxt, trailing_buf_len)];
const _: [(); 120] = [(); core::mem::offset_of!(qcedev_sha_ctxt, first_blk)];
const _: [(); 121] = [(); core::mem::offset_of!(qcedev_sha_ctxt, last_blk)];
const _: [(); 122] = [(); core::mem::offset_of!(qcedev_sha_ctxt, authkey)];
const _: [(); 186] = [(); core::mem::offset_of!(qcedev_sha_ctxt, init_done)];

// kernel-abi | clang sizeof=320 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_sha_op_req {
    pub data: [buf_info; 16], // offset=0
    pub entries: u32, // offset=256
    pub data_len: u32, // offset=260
    pub digest: [u8; 32], // offset=264
    pub diglen: u32, // offset=296
    _pad_0: [u8; 4],
    pub authkey: *mut u8, // offset=304
    pub authklen: u32, // offset=312
    pub alg: u32, // offset=316
}
unsafe impl Sync for qcedev_sha_op_req {}
const _: [(); 320] = [(); core::mem::size_of::<qcedev_sha_op_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qcedev_sha_op_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcedev_sha_op_req, data)];
const _: [(); 256] = [(); core::mem::offset_of!(qcedev_sha_op_req, entries)];
const _: [(); 260] = [(); core::mem::offset_of!(qcedev_sha_op_req, data_len)];
const _: [(); 264] = [(); core::mem::offset_of!(qcedev_sha_op_req, digest)];
const _: [(); 296] = [(); core::mem::offset_of!(qcedev_sha_op_req, diglen)];
const _: [(); 304] = [(); core::mem::offset_of!(qcedev_sha_op_req, authkey)];
const _: [(); 312] = [(); core::mem::offset_of!(qcedev_sha_op_req, authklen)];
const _: [(); 316] = [(); core::mem::offset_of!(qcedev_sha_op_req, alg)];

// module-local | clang sizeof=160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_sha_req {
    pub sreq: ahash_request, // offset=0
    pub cookie: *mut core::ffi::c_void, // offset=152
}
unsafe impl Sync for qcedev_sha_req {}
const _: [(); 160] = [(); core::mem::size_of::<qcedev_sha_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qcedev_sha_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcedev_sha_req, sreq)];
const _: [(); 152] = [(); core::mem::offset_of!(qcedev_sha_req, cookie)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_stat {
    pub qcedev_dec_success: u32, // offset=0
    pub qcedev_dec_fail: u32, // offset=4
    pub qcedev_enc_success: u32, // offset=8
    pub qcedev_enc_fail: u32, // offset=12
    pub qcedev_sha_success: u32, // offset=16
    pub qcedev_sha_fail: u32, // offset=20
}
unsafe impl Sync for qcedev_stat {}
const _: [(); 24] = [(); core::mem::size_of::<qcedev_stat>()];
const _: [(); 4] = [(); core::mem::align_of::<qcedev_stat>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcedev_stat, qcedev_dec_success)];
const _: [(); 4] = [(); core::mem::offset_of!(qcedev_stat, qcedev_dec_fail)];
const _: [(); 8] = [(); core::mem::offset_of!(qcedev_stat, qcedev_enc_success)];
const _: [(); 12] = [(); core::mem::offset_of!(qcedev_stat, qcedev_enc_fail)];
const _: [(); 16] = [(); core::mem::offset_of!(qcedev_stat, qcedev_sha_success)];
const _: [(); 20] = [(); core::mem::offset_of!(qcedev_stat, qcedev_sha_fail)];

// kernel-abi | clang sizeof=68 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_unmap_buf_req {
    pub fd: [i32; 16], // offset=0
    pub num_fds: u32, // offset=64
}
unsafe impl Sync for qcedev_unmap_buf_req {}
const _: [(); 68] = [(); core::mem::size_of::<qcedev_unmap_buf_req>()];
const _: [(); 4] = [(); core::mem::align_of::<qcedev_unmap_buf_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcedev_unmap_buf_req, fd)];
const _: [(); 64] = [(); core::mem::offset_of!(qcedev_unmap_buf_req, num_fds)];

// kernel-abi | clang sizeof=512 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_vbuf_info {
    pub src: [buf_info; 16], // offset=0
    pub dst: [buf_info; 16], // offset=256
}
unsafe impl Sync for qcedev_vbuf_info {}
const _: [(); 512] = [(); core::mem::size_of::<qcedev_vbuf_info>()];
const _: [(); 8] = [(); core::mem::align_of::<qcedev_vbuf_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcedev_vbuf_info, src)];
const _: [(); 256] = [(); core::mem::offset_of!(qcedev_vbuf_info, dst)];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scatterlist {
    _pad_0: [u8; 12],
    pub length: u32, // offset=12
    pub dma_address: u64, // offset=16
    pub dma_length: u32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for scatterlist {}
const _: [(); 32] = [(); core::mem::size_of::<scatterlist>()];
const _: [(); 8] = [(); core::mem::align_of::<scatterlist>()];
const _: [(); 12] = [(); core::mem::offset_of!(scatterlist, length)];
const _: [(); 16] = [(); core::mem::offset_of!(scatterlist, dma_address)];
const _: [(); 24] = [(); core::mem::offset_of!(scatterlist, dma_length)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sg_table {
    pub sgl: *mut scatterlist, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for sg_table {}
const _: [(); 16] = [(); core::mem::size_of::<sg_table>()];
const _: [(); 8] = [(); core::mem::align_of::<sg_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(sg_table, sgl)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct skcipher_request {
    pub cryptlen: u32, // offset=0
    _pad_0: [u8; 4],
    pub iv: *mut u8, // offset=8
    pub src: *mut scatterlist, // offset=16
    pub dst: *mut scatterlist, // offset=24
    _pad_1: [u8; 48],
}
unsafe impl Sync for skcipher_request {}
const _: [(); 80] = [(); core::mem::size_of::<skcipher_request>()];
const _: [(); 8] = [(); core::mem::align_of::<skcipher_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(skcipher_request, cryptlen)];
const _: [(); 8] = [(); core::mem::offset_of!(skcipher_request, iv)];
const _: [(); 16] = [(); core::mem::offset_of!(skcipher_request, src)];
const _: [(); 24] = [(); core::mem::offset_of!(skcipher_request, dst)];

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
pub struct tasklet_struct {
    _pad_0: [u8; 40],
}
unsafe impl Sync for tasklet_struct {}
const _: [(); 40] = [(); core::mem::size_of::<tasklet_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<tasklet_struct>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_entry {
    _pad_0: [u8; 40],
}
unsafe impl Sync for wait_queue_entry {}
const _: [(); 40] = [(); core::mem::size_of::<wait_queue_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_entry>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_head {
    _pad_0: [u8; 24],
}
unsafe impl Sync for wait_queue_head {}
const _: [(); 24] = [(); core::mem::size_of::<wait_queue_head>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_head>()];

