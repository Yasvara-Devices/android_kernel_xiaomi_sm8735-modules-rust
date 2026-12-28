// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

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

// enum qcrypto_alg_type
pub const QCRYPTO_ALG_CIPHER: u32 = 0 as u32;
pub const QCRYPTO_ALG_SHA: u32 = 1 as u32;
pub const QCRYPTO_ALG_AEAD: u32 = 2 as u32;
pub const QCRYPTO_ALG_LAST: u32 = 3 as u32;

// enum qcrypto_bus_state
pub const BUS_NO_BANDWIDTH: u32 = 0 as u32;
pub const BUS_HAS_BANDWIDTH: u32 = 1 as u32;
pub const BUS_BANDWIDTH_RELEASING: u32 = 2 as u32;
pub const BUS_BANDWIDTH_ALLOCATING: u32 = 3 as u32;
pub const BUS_SUSPENDED: u32 = 4 as u32;
pub const BUS_SUSPENDING: u32 = 5 as u32;

// enum req_processing_sts
pub const STOPPED: u32 = 0 as u32;
pub const IN_PROGRESS: u32 = 1 as u32;

// enum resp_workq_sts
pub const NOT_SCHEDULED: u32 = 0 as u32;
pub const IS_SCHEDULED: u32 = 1 as u32;
pub const SCHEDULE_AGAIN: u32 = 2 as u32;

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_7fa7a4d65d66 {
    pub count: u64,
    pub state: [u32; 8],
    pub _kforge_size_pad: [u8; 40],
}
unsafe impl Sync for __anon_rec_7fa7a4d65d66 {}
const _: [(); 40] = [(); core::mem::size_of::<__anon_rec_7fa7a4d65d66>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_7fa7a4d65d66>()];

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

// kernel-abi | clang sizeof=416 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_c987dbdae09e {
    pub base: crypto_alg,
    pub _kforge_size_pad: [u8; 416],
}
unsafe impl Sync for __anon_rec_c987dbdae09e {}
const _: [(); 416] = [(); core::mem::size_of::<__anon_rec_c987dbdae09e>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_c987dbdae09e>()];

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

// kernel-abi | clang sizeof=456 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aead_alg {
    pub setkey: Option<unsafe extern "C" fn(*mut crypto_aead, *const u8, u32) -> i32>, // offset=0
    pub setauthsize: Option<unsafe extern "C" fn(*mut crypto_aead, u32) -> i32>, // offset=8
    pub encrypt: Option<unsafe extern "C" fn(*mut aead_request) -> i32>, // offset=16
    pub decrypt: Option<unsafe extern "C" fn(*mut aead_request) -> i32>, // offset=24
    pub init: Option<unsafe extern "C" fn(*mut crypto_aead) -> i32>, // offset=32
    pub exit: Option<unsafe extern "C" fn(*mut crypto_aead)>, // offset=40
    pub ivsize: u32, // offset=48
    pub maxauthsize: u32, // offset=52
    _pad_0: [u8; 8],
    pub base: crypto_alg, // offset=64
}
unsafe impl Sync for aead_alg {}
const _: [(); 456] = [(); core::mem::size_of::<aead_alg>()];
const _: [(); 8] = [(); core::mem::align_of::<aead_alg>()];
const _: [(); 0] = [(); core::mem::offset_of!(aead_alg, setkey)];
const _: [(); 8] = [(); core::mem::offset_of!(aead_alg, setauthsize)];
const _: [(); 16] = [(); core::mem::offset_of!(aead_alg, encrypt)];
const _: [(); 24] = [(); core::mem::offset_of!(aead_alg, decrypt)];
const _: [(); 32] = [(); core::mem::offset_of!(aead_alg, init)];
const _: [(); 40] = [(); core::mem::offset_of!(aead_alg, exit)];
const _: [(); 48] = [(); core::mem::offset_of!(aead_alg, ivsize)];
const _: [(); 52] = [(); core::mem::offset_of!(aead_alg, maxauthsize)];
const _: [(); 64] = [(); core::mem::offset_of!(aead_alg, base)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aead_request {
    pub base: crypto_async_request, // offset=0
    pub assoclen: u32, // offset=48
    pub cryptlen: u32, // offset=52
    pub iv: *mut u8, // offset=56
    pub src: *mut scatterlist, // offset=64
    pub dst: *mut scatterlist, // offset=72
}
unsafe impl Sync for aead_request {}
const _: [(); 80] = [(); core::mem::size_of::<aead_request>()];
const _: [(); 8] = [(); core::mem::align_of::<aead_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(aead_request, base)];
const _: [(); 48] = [(); core::mem::offset_of!(aead_request, assoclen)];
const _: [(); 52] = [(); core::mem::offset_of!(aead_request, cryptlen)];
const _: [(); 56] = [(); core::mem::offset_of!(aead_request, iv)];
const _: [(); 64] = [(); core::mem::offset_of!(aead_request, src)];
const _: [(); 72] = [(); core::mem::offset_of!(aead_request, dst)];

// kernel-abi | clang sizeof=496 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ahash_alg {
    pub init: Option<unsafe extern "C" fn(*mut ahash_request) -> i32>, // offset=0
    pub update: Option<unsafe extern "C" fn(*mut ahash_request) -> i32>, // offset=8
    pub r#final: Option<unsafe extern "C" fn(*mut ahash_request) -> i32>, // offset=16
    _pad_0: [u8; 8],
    pub digest: Option<unsafe extern "C" fn(*mut ahash_request) -> i32>, // offset=32
    pub export: Option<unsafe extern "C" fn(*mut ahash_request, *mut core::ffi::c_void) -> i32>, // offset=40
    pub import: Option<unsafe extern "C" fn(*mut ahash_request, *const core::ffi::c_void) -> i32>, // offset=48
    _pad_1: [u8; 16],
    pub setkey: Option<unsafe extern "C" fn(*mut crypto_ahash, *const u8, u32) -> i32>, // offset=72
    _pad_2: [u8; 16],
    pub halg: hash_alg_common, // offset=96
}
unsafe impl Sync for ahash_alg {}
const _: [(); 496] = [(); core::mem::size_of::<ahash_alg>()];
const _: [(); 8] = [(); core::mem::align_of::<ahash_alg>()];
const _: [(); 0] = [(); core::mem::offset_of!(ahash_alg, init)];
const _: [(); 8] = [(); core::mem::offset_of!(ahash_alg, update)];
const _: [(); 16] = [(); core::mem::offset_of!(ahash_alg, r#final)];
const _: [(); 32] = [(); core::mem::offset_of!(ahash_alg, digest)];
const _: [(); 40] = [(); core::mem::offset_of!(ahash_alg, export)];
const _: [(); 48] = [(); core::mem::offset_of!(ahash_alg, import)];
const _: [(); 72] = [(); core::mem::offset_of!(ahash_alg, setkey)];
const _: [(); 96] = [(); core::mem::offset_of!(ahash_alg, halg)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ahash_request {
    pub base: crypto_async_request, // offset=0
    pub nbytes: u32, // offset=48
    _pad_0: [u8; 4],
    pub src: *mut scatterlist, // offset=56
    pub result: *mut u8, // offset=64
    _pad_1: [u8; 80],
}
unsafe impl Sync for ahash_request {}
const _: [(); 152] = [(); core::mem::size_of::<ahash_request>()];
const _: [(); 8] = [(); core::mem::align_of::<ahash_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(ahash_request, base)];
const _: [(); 48] = [(); core::mem::offset_of!(ahash_request, nbytes)];
const _: [(); 56] = [(); core::mem::offset_of!(ahash_request, src)];
const _: [(); 64] = [(); core::mem::offset_of!(ahash_request, result)];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct crypto_aead {
    _pad_0: [u8; 40],
}
unsafe impl Sync for crypto_aead {}
const _: [(); 40] = [(); core::mem::size_of::<crypto_aead>()];
const _: [(); 8] = [(); core::mem::align_of::<crypto_aead>()];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct crypto_ahash {
    _pad_0: [u8; 16],
    pub base: crypto_tfm, // offset=16
}
unsafe impl Sync for crypto_ahash {}
const _: [(); 48] = [(); core::mem::size_of::<crypto_ahash>()];
const _: [(); 8] = [(); core::mem::align_of::<crypto_ahash>()];
const _: [(); 16] = [(); core::mem::offset_of!(crypto_ahash, base)];

// kernel-abi | clang sizeof=392 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct crypto_alg {
    _pad_0: [u8; 32],
    pub cra_flags: u32, // offset=32
    pub cra_blocksize: u32, // offset=36
    pub cra_ctxsize: u32, // offset=40
    pub cra_alignmask: u32, // offset=44
    _pad_1: [u8; 4],
    pub cra_priority: i32, // offset=52
    _pad_2: [u8; 4],
    pub cra_name: [u8; 128], // offset=60
    pub cra_driver_name: [u8; 128], // offset=188
    _pad_3: [u8; 44],
    pub cra_init: Option<unsafe extern "C" fn(*mut crypto_tfm) -> i32>, // offset=360
    pub cra_exit: Option<unsafe extern "C" fn(*mut crypto_tfm)>, // offset=368
    _pad_4: [u8; 8],
    pub cra_module: *mut module, // offset=384
}
unsafe impl Sync for crypto_alg {}
const _: [(); 392] = [(); core::mem::size_of::<crypto_alg>()];
const _: [(); 8] = [(); core::mem::align_of::<crypto_alg>()];
const _: [(); 32] = [(); core::mem::offset_of!(crypto_alg, cra_flags)];
const _: [(); 36] = [(); core::mem::offset_of!(crypto_alg, cra_blocksize)];
const _: [(); 40] = [(); core::mem::offset_of!(crypto_alg, cra_ctxsize)];
const _: [(); 44] = [(); core::mem::offset_of!(crypto_alg, cra_alignmask)];
const _: [(); 52] = [(); core::mem::offset_of!(crypto_alg, cra_priority)];
const _: [(); 60] = [(); core::mem::offset_of!(crypto_alg, cra_name)];
const _: [(); 188] = [(); core::mem::offset_of!(crypto_alg, cra_driver_name)];
const _: [(); 360] = [(); core::mem::offset_of!(crypto_alg, cra_init)];
const _: [(); 368] = [(); core::mem::offset_of!(crypto_alg, cra_exit)];
const _: [(); 384] = [(); core::mem::offset_of!(crypto_alg, cra_module)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct crypto_async_request {
    _pad_0: [u8; 16],
    pub complete: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32)>, // offset=16
    _pad_1: [u8; 8],
    pub tfm: *mut crypto_tfm, // offset=32
    pub flags: u32, // offset=40
    _pad_2: [u8; 4],
}
unsafe impl Sync for crypto_async_request {}
const _: [(); 48] = [(); core::mem::size_of::<crypto_async_request>()];
const _: [(); 8] = [(); core::mem::align_of::<crypto_async_request>()];
const _: [(); 16] = [(); core::mem::offset_of!(crypto_async_request, complete)];
const _: [(); 32] = [(); core::mem::offset_of!(crypto_async_request, tfm)];
const _: [(); 40] = [(); core::mem::offset_of!(crypto_async_request, flags)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct crypto_authenc_key_param {
    pub enckeylen: u32, // offset=0
}
unsafe impl Sync for crypto_authenc_key_param {}
const _: [(); 4] = [(); core::mem::size_of::<crypto_authenc_key_param>()];
const _: [(); 4] = [(); core::mem::align_of::<crypto_authenc_key_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(crypto_authenc_key_param, enckeylen)];

// module-local | clang sizeof=264 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct crypto_engine {
    pub elist: list_head, // offset=0
    pub qce: *mut core::ffi::c_void, // offset=16
    pub pdev: *mut platform_device, // offset=24
    pub pcp: *mut crypto_priv, // offset=32
    pub icc_path: *mut icc_path, // offset=40
    pub req_queue: crypto_queue, // offset=48
    pub total_req: u64, // offset=80
    pub err_req: u64, // offset=88
    pub unit: u32, // offset=96
    pub ce_device: u32, // offset=100
    pub ce_hw_instance: u32, // offset=104
    pub signature: u32, // offset=108
    pub bw_state: u32, // offset=112
    pub high_bw_req: bool, // offset=116
    _pad_0: [u8; 3],
    pub bw_reaper_timer: timer_list, // offset=120
    pub bw_reaper_ws: work_struct, // offset=160
    pub bw_allocate_ws: work_struct, // offset=192
    pub active_seq: u32, // offset=224
    pub last_active_seq: u32, // offset=228
    pub check_flag: bool, // offset=232
    _pad_1: [u8; 3],
    pub max_req: u32, // offset=236
    pub preq_pool: *mut qcrypto_req_control, // offset=240
    pub req_count: atomic_t, // offset=248
    pub issue_req: bool, // offset=252
    pub first_engine: bool, // offset=253
    _pad_2: [u8; 2],
    pub irq_cpu: u32, // offset=256
    pub max_req_used: u32, // offset=260
}
unsafe impl Sync for crypto_engine {}
const _: [(); 264] = [(); core::mem::size_of::<crypto_engine>()];
const _: [(); 8] = [(); core::mem::align_of::<crypto_engine>()];
const _: [(); 0] = [(); core::mem::offset_of!(crypto_engine, elist)];
const _: [(); 16] = [(); core::mem::offset_of!(crypto_engine, qce)];
const _: [(); 24] = [(); core::mem::offset_of!(crypto_engine, pdev)];
const _: [(); 32] = [(); core::mem::offset_of!(crypto_engine, pcp)];
const _: [(); 40] = [(); core::mem::offset_of!(crypto_engine, icc_path)];
const _: [(); 48] = [(); core::mem::offset_of!(crypto_engine, req_queue)];
const _: [(); 80] = [(); core::mem::offset_of!(crypto_engine, total_req)];
const _: [(); 88] = [(); core::mem::offset_of!(crypto_engine, err_req)];
const _: [(); 96] = [(); core::mem::offset_of!(crypto_engine, unit)];
const _: [(); 100] = [(); core::mem::offset_of!(crypto_engine, ce_device)];
const _: [(); 104] = [(); core::mem::offset_of!(crypto_engine, ce_hw_instance)];
const _: [(); 108] = [(); core::mem::offset_of!(crypto_engine, signature)];
const _: [(); 112] = [(); core::mem::offset_of!(crypto_engine, bw_state)];
const _: [(); 116] = [(); core::mem::offset_of!(crypto_engine, high_bw_req)];
const _: [(); 120] = [(); core::mem::offset_of!(crypto_engine, bw_reaper_timer)];
const _: [(); 160] = [(); core::mem::offset_of!(crypto_engine, bw_reaper_ws)];
const _: [(); 192] = [(); core::mem::offset_of!(crypto_engine, bw_allocate_ws)];
const _: [(); 224] = [(); core::mem::offset_of!(crypto_engine, active_seq)];
const _: [(); 228] = [(); core::mem::offset_of!(crypto_engine, last_active_seq)];
const _: [(); 232] = [(); core::mem::offset_of!(crypto_engine, check_flag)];
const _: [(); 236] = [(); core::mem::offset_of!(crypto_engine, max_req)];
const _: [(); 240] = [(); core::mem::offset_of!(crypto_engine, preq_pool)];
const _: [(); 248] = [(); core::mem::offset_of!(crypto_engine, req_count)];
const _: [(); 252] = [(); core::mem::offset_of!(crypto_engine, issue_req)];
const _: [(); 253] = [(); core::mem::offset_of!(crypto_engine, first_engine)];
const _: [(); 256] = [(); core::mem::offset_of!(crypto_engine, irq_cpu)];
const _: [(); 260] = [(); core::mem::offset_of!(crypto_engine, max_req_used)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct crypto_engine_entry {
    pub hw_instance: u32, // offset=0
    pub ce_device: u32, // offset=4
    pub shared: i32, // offset=8
}
unsafe impl Sync for crypto_engine_entry {}
const _: [(); 12] = [(); core::mem::size_of::<crypto_engine_entry>()];
const _: [(); 4] = [(); core::mem::align_of::<crypto_engine_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(crypto_engine_entry, hw_instance)];
const _: [(); 4] = [(); core::mem::offset_of!(crypto_engine_entry, ce_device)];
const _: [(); 8] = [(); core::mem::offset_of!(crypto_engine_entry, shared)];

// module-local | clang sizeof=360 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct crypto_priv {
    pub platform_support: msm_ce_hw_support, // offset=0
    pub ce_support: ce_hw_support, // offset=16
    pub lock: spinlock, // offset=52
    pub alg_list: list_head, // offset=56
    pub req: *mut crypto_async_request, // offset=72
    pub unlock_ce_ws: work_struct, // offset=80
    pub engine_list: list_head, // offset=112
    pub total_units: i32, // offset=128
    _pad_0: [u8; 4],
    pub engine_lock: mutex, // offset=136
    pub next_engine: *mut crypto_engine, // offset=160
    pub req_queue: crypto_queue, // offset=168
    pub ordered_resp_list: llist_head, // offset=200
    pub resp_cnt: atomic_t, // offset=208
    _pad_1: [u8; 4],
    pub resp_wq: *mut workqueue_struct, // offset=216
    pub resp_work: work_struct, // offset=224
    pub sched_resp_workq_status: u32, // offset=256
    pub ce_req_proc_sts: u32, // offset=260
    pub cpu_getting_irqs_frm_first_ce: i32, // offset=264
    _pad_2: [u8; 4],
    pub first_engine: *mut crypto_engine, // offset=272
    pub scheduled_eng: *mut crypto_engine, // offset=280
    pub no_avail: u32, // offset=288
    pub resp_stop: u32, // offset=292
    pub resp_start: u32, // offset=296
    pub max_qlen: u32, // offset=300
    pub queue_work_eng3: u32, // offset=304
    pub queue_work_not_eng3: u32, // offset=308
    pub queue_work_not_eng3_nz: u32, // offset=312
    pub max_resp_qlen: u32, // offset=316
    pub max_reorder_cnt: u32, // offset=320
    pub cpu_req: [u32; 9], // offset=324
}
unsafe impl Sync for crypto_priv {}
const _: [(); 360] = [(); core::mem::size_of::<crypto_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<crypto_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(crypto_priv, platform_support)];
const _: [(); 16] = [(); core::mem::offset_of!(crypto_priv, ce_support)];
const _: [(); 52] = [(); core::mem::offset_of!(crypto_priv, lock)];
const _: [(); 56] = [(); core::mem::offset_of!(crypto_priv, alg_list)];
const _: [(); 72] = [(); core::mem::offset_of!(crypto_priv, req)];
const _: [(); 80] = [(); core::mem::offset_of!(crypto_priv, unlock_ce_ws)];
const _: [(); 112] = [(); core::mem::offset_of!(crypto_priv, engine_list)];
const _: [(); 128] = [(); core::mem::offset_of!(crypto_priv, total_units)];
const _: [(); 136] = [(); core::mem::offset_of!(crypto_priv, engine_lock)];
const _: [(); 160] = [(); core::mem::offset_of!(crypto_priv, next_engine)];
const _: [(); 168] = [(); core::mem::offset_of!(crypto_priv, req_queue)];
const _: [(); 200] = [(); core::mem::offset_of!(crypto_priv, ordered_resp_list)];
const _: [(); 208] = [(); core::mem::offset_of!(crypto_priv, resp_cnt)];
const _: [(); 216] = [(); core::mem::offset_of!(crypto_priv, resp_wq)];
const _: [(); 224] = [(); core::mem::offset_of!(crypto_priv, resp_work)];
const _: [(); 256] = [(); core::mem::offset_of!(crypto_priv, sched_resp_workq_status)];
const _: [(); 260] = [(); core::mem::offset_of!(crypto_priv, ce_req_proc_sts)];
const _: [(); 264] = [(); core::mem::offset_of!(crypto_priv, cpu_getting_irqs_frm_first_ce)];
const _: [(); 272] = [(); core::mem::offset_of!(crypto_priv, first_engine)];
const _: [(); 280] = [(); core::mem::offset_of!(crypto_priv, scheduled_eng)];
const _: [(); 288] = [(); core::mem::offset_of!(crypto_priv, no_avail)];
const _: [(); 292] = [(); core::mem::offset_of!(crypto_priv, resp_stop)];
const _: [(); 296] = [(); core::mem::offset_of!(crypto_priv, resp_start)];
const _: [(); 300] = [(); core::mem::offset_of!(crypto_priv, max_qlen)];
const _: [(); 304] = [(); core::mem::offset_of!(crypto_priv, queue_work_eng3)];
const _: [(); 308] = [(); core::mem::offset_of!(crypto_priv, queue_work_not_eng3)];
const _: [(); 312] = [(); core::mem::offset_of!(crypto_priv, queue_work_not_eng3_nz)];
const _: [(); 316] = [(); core::mem::offset_of!(crypto_priv, max_resp_qlen)];
const _: [(); 320] = [(); core::mem::offset_of!(crypto_priv, max_reorder_cnt)];
const _: [(); 324] = [(); core::mem::offset_of!(crypto_priv, cpu_req)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct crypto_queue {
    _pad_0: [u8; 24],
    pub qlen: u32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for crypto_queue {}
const _: [(); 32] = [(); core::mem::size_of::<crypto_queue>()];
const _: [(); 8] = [(); core::mem::align_of::<crypto_queue>()];
const _: [(); 24] = [(); core::mem::offset_of!(crypto_queue, qlen)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct crypto_skcipher {
    _pad_0: [u8; 8],
    pub base: crypto_tfm, // offset=8
}
unsafe impl Sync for crypto_skcipher {}
const _: [(); 40] = [(); core::mem::size_of::<crypto_skcipher>()];
const _: [(); 8] = [(); core::mem::align_of::<crypto_skcipher>()];
const _: [(); 8] = [(); core::mem::offset_of!(crypto_skcipher, base)];

// module-local | clang sizeof=264 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct crypto_stat {
    pub aead_sha1_aes_enc: u64, // offset=0
    pub aead_sha1_aes_dec: u64, // offset=8
    pub aead_sha1_des_enc: u64, // offset=16
    pub aead_sha1_des_dec: u64, // offset=24
    pub aead_sha1_3des_enc: u64, // offset=32
    pub aead_sha1_3des_dec: u64, // offset=40
    pub aead_sha256_aes_enc: u64, // offset=48
    pub aead_sha256_aes_dec: u64, // offset=56
    pub aead_sha256_des_enc: u64, // offset=64
    pub aead_sha256_des_dec: u64, // offset=72
    pub aead_sha256_3des_enc: u64, // offset=80
    pub aead_sha256_3des_dec: u64, // offset=88
    pub aead_ccm_aes_enc: u64, // offset=96
    pub aead_ccm_aes_dec: u64, // offset=104
    pub aead_rfc4309_ccm_aes_enc: u64, // offset=112
    pub aead_rfc4309_ccm_aes_dec: u64, // offset=120
    pub aead_op_success: u64, // offset=128
    pub aead_op_fail: u64, // offset=136
    pub aead_bad_msg: u64, // offset=144
    pub sk_cipher_aes_enc: u64, // offset=152
    pub sk_cipher_aes_dec: u64, // offset=160
    pub sk_cipher_des_enc: u64, // offset=168
    pub sk_cipher_des_dec: u64, // offset=176
    pub sk_cipher_3des_enc: u64, // offset=184
    pub sk_cipher_3des_dec: u64, // offset=192
    pub sk_cipher_op_success: u64, // offset=200
    pub sk_cipher_op_fail: u64, // offset=208
    pub sha1_digest: u64, // offset=216
    pub sha256_digest: u64, // offset=224
    pub sha1_hmac_digest: u64, // offset=232
    pub sha256_hmac_digest: u64, // offset=240
    pub ahash_op_success: u64, // offset=248
    pub ahash_op_fail: u64, // offset=256
}
unsafe impl Sync for crypto_stat {}
const _: [(); 264] = [(); core::mem::size_of::<crypto_stat>()];
const _: [(); 8] = [(); core::mem::align_of::<crypto_stat>()];
const _: [(); 0] = [(); core::mem::offset_of!(crypto_stat, aead_sha1_aes_enc)];
const _: [(); 8] = [(); core::mem::offset_of!(crypto_stat, aead_sha1_aes_dec)];
const _: [(); 16] = [(); core::mem::offset_of!(crypto_stat, aead_sha1_des_enc)];
const _: [(); 24] = [(); core::mem::offset_of!(crypto_stat, aead_sha1_des_dec)];
const _: [(); 32] = [(); core::mem::offset_of!(crypto_stat, aead_sha1_3des_enc)];
const _: [(); 40] = [(); core::mem::offset_of!(crypto_stat, aead_sha1_3des_dec)];
const _: [(); 48] = [(); core::mem::offset_of!(crypto_stat, aead_sha256_aes_enc)];
const _: [(); 56] = [(); core::mem::offset_of!(crypto_stat, aead_sha256_aes_dec)];
const _: [(); 64] = [(); core::mem::offset_of!(crypto_stat, aead_sha256_des_enc)];
const _: [(); 72] = [(); core::mem::offset_of!(crypto_stat, aead_sha256_des_dec)];
const _: [(); 80] = [(); core::mem::offset_of!(crypto_stat, aead_sha256_3des_enc)];
const _: [(); 88] = [(); core::mem::offset_of!(crypto_stat, aead_sha256_3des_dec)];
const _: [(); 96] = [(); core::mem::offset_of!(crypto_stat, aead_ccm_aes_enc)];
const _: [(); 104] = [(); core::mem::offset_of!(crypto_stat, aead_ccm_aes_dec)];
const _: [(); 112] = [(); core::mem::offset_of!(crypto_stat, aead_rfc4309_ccm_aes_enc)];
const _: [(); 120] = [(); core::mem::offset_of!(crypto_stat, aead_rfc4309_ccm_aes_dec)];
const _: [(); 128] = [(); core::mem::offset_of!(crypto_stat, aead_op_success)];
const _: [(); 136] = [(); core::mem::offset_of!(crypto_stat, aead_op_fail)];
const _: [(); 144] = [(); core::mem::offset_of!(crypto_stat, aead_bad_msg)];
const _: [(); 152] = [(); core::mem::offset_of!(crypto_stat, sk_cipher_aes_enc)];
const _: [(); 160] = [(); core::mem::offset_of!(crypto_stat, sk_cipher_aes_dec)];
const _: [(); 168] = [(); core::mem::offset_of!(crypto_stat, sk_cipher_des_enc)];
const _: [(); 176] = [(); core::mem::offset_of!(crypto_stat, sk_cipher_des_dec)];
const _: [(); 184] = [(); core::mem::offset_of!(crypto_stat, sk_cipher_3des_enc)];
const _: [(); 192] = [(); core::mem::offset_of!(crypto_stat, sk_cipher_3des_dec)];
const _: [(); 200] = [(); core::mem::offset_of!(crypto_stat, sk_cipher_op_success)];
const _: [(); 208] = [(); core::mem::offset_of!(crypto_stat, sk_cipher_op_fail)];
const _: [(); 216] = [(); core::mem::offset_of!(crypto_stat, sha1_digest)];
const _: [(); 224] = [(); core::mem::offset_of!(crypto_stat, sha256_digest)];
const _: [(); 232] = [(); core::mem::offset_of!(crypto_stat, sha1_hmac_digest)];
const _: [(); 240] = [(); core::mem::offset_of!(crypto_stat, sha256_hmac_digest)];
const _: [(); 248] = [(); core::mem::offset_of!(crypto_stat, ahash_op_success)];
const _: [(); 256] = [(); core::mem::offset_of!(crypto_stat, ahash_op_fail)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct crypto_sync_skcipher {
    pub base: crypto_skcipher, // offset=0
}
unsafe impl Sync for crypto_sync_skcipher {}
const _: [(); 40] = [(); core::mem::size_of::<crypto_sync_skcipher>()];
const _: [(); 8] = [(); core::mem::align_of::<crypto_sync_skcipher>()];
const _: [(); 0] = [(); core::mem::offset_of!(crypto_sync_skcipher, base)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct crypto_tfm {
    _pad_0: [u8; 32],
}
unsafe impl Sync for crypto_tfm {}
const _: [(); 32] = [(); core::mem::size_of::<crypto_tfm>()];
const _: [(); 8] = [(); core::mem::align_of::<crypto_tfm>()];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 192],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];

// kernel-abi | clang sizeof=128 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct des_ctx {
    _pad_0: [u8; 128],
}
unsafe impl Sync for des_ctx {}
const _: [(); 128] = [(); core::mem::size_of::<des_ctx>()];
const _: [(); 4] = [(); core::mem::align_of::<des_ctx>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 112],
    pub platform_data: *mut core::ffi::c_void, // offset=112
    _pad_1: [u8; 704],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 112] = [(); core::mem::offset_of!(device, platform_data)];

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
    _pad_0: [u8; 24],
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 64],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_2: [u8; 168],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];

// kernel-abi | clang sizeof=400 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hash_alg_common {
    pub digestsize: u32, // offset=0
    pub statesize: u32, // offset=4
    pub base: crypto_alg, // offset=8
}
unsafe impl Sync for hash_alg_common {}
const _: [(); 400] = [(); core::mem::size_of::<hash_alg_common>()];
const _: [(); 8] = [(); core::mem::align_of::<hash_alg_common>()];
const _: [(); 0] = [(); core::mem::offset_of!(hash_alg_common, digestsize)];
const _: [(); 4] = [(); core::mem::offset_of!(hash_alg_common, statesize)];
const _: [(); 8] = [(); core::mem::offset_of!(hash_alg_common, base)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icc_path { _opaque: [u8; 0] }
unsafe impl Sync for icc_path {}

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

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct llist_head {
    _pad_0: [u8; 8],
}
unsafe impl Sync for llist_head {}
const _: [(); 8] = [(); core::mem::size_of::<llist_head>()];
const _: [(); 8] = [(); core::mem::align_of::<llist_head>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct llist_node {
    pub next: *mut llist_node, // offset=0
}
unsafe impl Sync for llist_node {}
const _: [(); 8] = [(); core::mem::size_of::<llist_node>()];
const _: [(); 8] = [(); core::mem::align_of::<llist_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(llist_node, next)];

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

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qce_pm_table {
    pub suspend: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=0
    pub resume: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=8
}
unsafe impl Sync for qce_pm_table {}
const _: [(); 16] = [(); core::mem::size_of::<qce_pm_table>()];
const _: [(); 8] = [(); core::mem::align_of::<qce_pm_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(qce_pm_table, suspend)];
const _: [(); 8] = [(); core::mem::offset_of!(qce_pm_table, resume)];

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

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_pmem_info { _opaque: [u8; 0] }
unsafe impl Sync for qcedev_pmem_info {}

// module-local | clang sizeof=1464 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcrypto_alg {
    pub entry: list_head, // offset=0
    pub cipher_alg: skcipher_alg, // offset=16
    pub sha_alg: ahash_alg, // offset=496
    pub aead_alg: aead_alg, // offset=992
    pub alg_type: u32, // offset=1448
    _pad_0: [u8; 4],
    pub cp: *mut crypto_priv, // offset=1456
}
unsafe impl Sync for qcrypto_alg {}
const _: [(); 1464] = [(); core::mem::size_of::<qcrypto_alg>()];
const _: [(); 8] = [(); core::mem::align_of::<qcrypto_alg>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcrypto_alg, entry)];
const _: [(); 16] = [(); core::mem::offset_of!(qcrypto_alg, cipher_alg)];
const _: [(); 496] = [(); core::mem::offset_of!(qcrypto_alg, sha_alg)];
const _: [(); 992] = [(); core::mem::offset_of!(qcrypto_alg, aead_alg)];
const _: [(); 1448] = [(); core::mem::offset_of!(qcrypto_alg, alg_type)];
const _: [(); 1456] = [(); core::mem::offset_of!(qcrypto_alg, cp)];

// module-local | clang sizeof=216 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcrypto_cipher_ctx {
    pub rsp_queue: list_head, // offset=0
    pub pengine: *mut crypto_engine, // offset=16
    pub cp: *mut crypto_priv, // offset=24
    pub flags: u32, // offset=32
    pub auth_alg: u32, // offset=36
    pub auth_key: [u8; 64], // offset=40
    pub iv: [u8; 16], // offset=104
    pub enc_key: [u8; 64], // offset=120
    pub enc_key_len: u32, // offset=184
    pub authsize: u32, // offset=188
    pub auth_key_len: u32, // offset=192
    pub ccm4309_nonce: [u8; 3], // offset=196
    _pad_0: [u8; 1],
    pub cipher_aes192_fb: *mut crypto_sync_skcipher, // offset=200
    pub ahash_aead_aes192_fb: *mut crypto_ahash, // offset=208
}
unsafe impl Sync for qcrypto_cipher_ctx {}
const _: [(); 216] = [(); core::mem::size_of::<qcrypto_cipher_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<qcrypto_cipher_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcrypto_cipher_ctx, rsp_queue)];
const _: [(); 16] = [(); core::mem::offset_of!(qcrypto_cipher_ctx, pengine)];
const _: [(); 24] = [(); core::mem::offset_of!(qcrypto_cipher_ctx, cp)];
const _: [(); 32] = [(); core::mem::offset_of!(qcrypto_cipher_ctx, flags)];
const _: [(); 36] = [(); core::mem::offset_of!(qcrypto_cipher_ctx, auth_alg)];
const _: [(); 40] = [(); core::mem::offset_of!(qcrypto_cipher_ctx, auth_key)];
const _: [(); 104] = [(); core::mem::offset_of!(qcrypto_cipher_ctx, iv)];
const _: [(); 120] = [(); core::mem::offset_of!(qcrypto_cipher_ctx, enc_key)];
const _: [(); 184] = [(); core::mem::offset_of!(qcrypto_cipher_ctx, enc_key_len)];
const _: [(); 188] = [(); core::mem::offset_of!(qcrypto_cipher_ctx, authsize)];
const _: [(); 192] = [(); core::mem::offset_of!(qcrypto_cipher_ctx, auth_key_len)];
const _: [(); 196] = [(); core::mem::offset_of!(qcrypto_cipher_ctx, ccm4309_nonce)];
const _: [(); 200] = [(); core::mem::offset_of!(qcrypto_cipher_ctx, cipher_aes192_fb)];
const _: [(); 208] = [(); core::mem::offset_of!(qcrypto_cipher_ctx, ahash_aead_aes192_fb)];

// module-local | clang sizeof=456 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcrypto_cipher_req_ctx {
    pub rsp_entry: qcrypto_resp_ctx, // offset=0
    pub pengine: *mut crypto_engine, // offset=40
    pub iv: *mut u8, // offset=48
    pub rfc4309_iv: [u8; 16], // offset=56
    pub ivsize: u32, // offset=72
    pub aead: i32, // offset=76
    pub ccmtype: i32, // offset=80
    _pad_0: [u8; 4],
    pub asg: scatterlist, // offset=88
    pub adata: *mut u8, // offset=120
    pub alg: u32, // offset=128
    pub dir: u32, // offset=132
    pub mode: u32, // offset=136
    _pad_1: [u8; 4],
    pub orig_src: *mut scatterlist, // offset=144
    pub orig_dst: *mut scatterlist, // offset=152
    pub dsg: scatterlist, // offset=160
    pub ssg: scatterlist, // offset=192
    pub data: *mut u8, // offset=224
    pub aead_req: *mut aead_request, // offset=232
    pub fb_hash_req: *mut ahash_request, // offset=240
    pub fb_ahash_digest: [u8; 32], // offset=248
    pub fb_ablkcipher_src_sg: [scatterlist; 2], // offset=280
    pub fb_ablkcipher_dst_sg: [scatterlist; 2], // offset=344
    pub fb_aes_iv: *mut u8, // offset=408
    pub fb_ahash_length: u32, // offset=416
    _pad_2: [u8; 4],
    pub fb_aes_req: *mut skcipher_request, // offset=424
    pub fb_aes_src: *mut scatterlist, // offset=432
    pub fb_aes_dst: *mut scatterlist, // offset=440
    pub fb_aes_cryptlen: u32, // offset=448
    _pad_3: [u8; 4],
}
unsafe impl Sync for qcrypto_cipher_req_ctx {}
const _: [(); 456] = [(); core::mem::size_of::<qcrypto_cipher_req_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<qcrypto_cipher_req_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, rsp_entry)];
const _: [(); 40] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, pengine)];
const _: [(); 48] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, iv)];
const _: [(); 56] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, rfc4309_iv)];
const _: [(); 72] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, ivsize)];
const _: [(); 76] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, aead)];
const _: [(); 80] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, ccmtype)];
const _: [(); 88] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, asg)];
const _: [(); 120] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, adata)];
const _: [(); 128] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, alg)];
const _: [(); 132] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, dir)];
const _: [(); 136] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, mode)];
const _: [(); 144] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, orig_src)];
const _: [(); 152] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, orig_dst)];
const _: [(); 160] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, dsg)];
const _: [(); 192] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, ssg)];
const _: [(); 224] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, data)];
const _: [(); 232] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, aead_req)];
const _: [(); 240] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, fb_hash_req)];
const _: [(); 248] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, fb_ahash_digest)];
const _: [(); 280] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, fb_ablkcipher_src_sg)];
const _: [(); 344] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, fb_ablkcipher_dst_sg)];
const _: [(); 408] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, fb_aes_iv)];
const _: [(); 416] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, fb_ahash_length)];
const _: [(); 424] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, fb_aes_req)];
const _: [(); 432] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, fb_aes_src)];
const _: [(); 440] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, fb_aes_dst)];
const _: [(); 448] = [(); core::mem::offset_of!(qcrypto_cipher_req_ctx, fb_aes_cryptlen)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcrypto_req_control {
    pub index: u32, // offset=0
    pub in_use: bool, // offset=4
    _pad_0: [u8; 3],
    pub pce: *mut crypto_engine, // offset=8
    pub req: *mut crypto_async_request, // offset=16
    pub arsp: *mut qcrypto_resp_ctx, // offset=24
    pub res: i32, // offset=32
    _pad_1: [u8; 4],
}
unsafe impl Sync for qcrypto_req_control {}
const _: [(); 40] = [(); core::mem::size_of::<qcrypto_req_control>()];
const _: [(); 8] = [(); core::mem::align_of::<qcrypto_req_control>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcrypto_req_control, index)];
const _: [(); 4] = [(); core::mem::offset_of!(qcrypto_req_control, in_use)];
const _: [(); 8] = [(); core::mem::offset_of!(qcrypto_req_control, pce)];
const _: [(); 16] = [(); core::mem::offset_of!(qcrypto_req_control, req)];
const _: [(); 24] = [(); core::mem::offset_of!(qcrypto_req_control, arsp)];
const _: [(); 32] = [(); core::mem::offset_of!(qcrypto_req_control, res)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcrypto_resp_ctx {
    pub list: list_head, // offset=0
    pub llist: llist_node, // offset=16
    pub async_req: *mut crypto_async_request, // offset=24
    pub res: i32, // offset=32
    _pad_0: [u8; 4],
}
unsafe impl Sync for qcrypto_resp_ctx {}
const _: [(); 40] = [(); core::mem::size_of::<qcrypto_resp_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<qcrypto_resp_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcrypto_resp_ctx, list)];
const _: [(); 16] = [(); core::mem::offset_of!(qcrypto_resp_ctx, llist)];
const _: [(); 24] = [(); core::mem::offset_of!(qcrypto_resp_ctx, async_req)];
const _: [(); 32] = [(); core::mem::offset_of!(qcrypto_resp_ctx, res)];

// module-local | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcrypto_sha_ctx {
    pub rsp_queue: list_head, // offset=0
    pub pengine: *mut crypto_engine, // offset=16
    pub cp: *mut crypto_priv, // offset=24
    pub flags: u32, // offset=32
    pub alg: u32, // offset=36
    pub diglen: u32, // offset=40
    pub authkey_in_len: u32, // offset=44
    pub authkey: [u8; 64], // offset=48
    pub ahash_req: *mut ahash_request, // offset=112
    pub ahash_req_complete: completion, // offset=120
}
unsafe impl Sync for qcrypto_sha_ctx {}
const _: [(); 152] = [(); core::mem::size_of::<qcrypto_sha_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<qcrypto_sha_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcrypto_sha_ctx, rsp_queue)];
const _: [(); 16] = [(); core::mem::offset_of!(qcrypto_sha_ctx, pengine)];
const _: [(); 24] = [(); core::mem::offset_of!(qcrypto_sha_ctx, cp)];
const _: [(); 32] = [(); core::mem::offset_of!(qcrypto_sha_ctx, flags)];
const _: [(); 36] = [(); core::mem::offset_of!(qcrypto_sha_ctx, alg)];
const _: [(); 40] = [(); core::mem::offset_of!(qcrypto_sha_ctx, diglen)];
const _: [(); 44] = [(); core::mem::offset_of!(qcrypto_sha_ctx, authkey_in_len)];
const _: [(); 48] = [(); core::mem::offset_of!(qcrypto_sha_ctx, authkey)];
const _: [(); 112] = [(); core::mem::offset_of!(qcrypto_sha_ctx, ahash_req)];
const _: [(); 120] = [(); core::mem::offset_of!(qcrypto_sha_ctx, ahash_req_complete)];

// module-local | clang sizeof=472 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcrypto_sha_req_ctx {
    pub rsp_entry: qcrypto_resp_ctx, // offset=0
    pub pengine: *mut crypto_engine, // offset=40
    pub src: *mut scatterlist, // offset=48
    pub nbytes: u32, // offset=56
    _pad_0: [u8; 4],
    pub orig_src: *mut scatterlist, // offset=64
    pub dsg: scatterlist, // offset=72
    pub data: *mut u8, // offset=104
    pub data2: *mut u8, // offset=112
    pub byte_count: [u32; 4], // offset=120
    pub count: u64, // offset=136
    pub first_blk: u8, // offset=144
    pub last_blk: u8, // offset=145
    pub trailing_buf: [u8; 64], // offset=146
    _pad_1: [u8; 2],
    pub trailing_buf_len: u32, // offset=212
    pub staging_dmabuf: [u8; 160], // offset=216
    pub digest: [u8; 32], // offset=376
    pub sg: [scatterlist; 2], // offset=408
}
unsafe impl Sync for qcrypto_sha_req_ctx {}
const _: [(); 472] = [(); core::mem::size_of::<qcrypto_sha_req_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<qcrypto_sha_req_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcrypto_sha_req_ctx, rsp_entry)];
const _: [(); 40] = [(); core::mem::offset_of!(qcrypto_sha_req_ctx, pengine)];
const _: [(); 48] = [(); core::mem::offset_of!(qcrypto_sha_req_ctx, src)];
const _: [(); 56] = [(); core::mem::offset_of!(qcrypto_sha_req_ctx, nbytes)];
const _: [(); 64] = [(); core::mem::offset_of!(qcrypto_sha_req_ctx, orig_src)];
const _: [(); 72] = [(); core::mem::offset_of!(qcrypto_sha_req_ctx, dsg)];
const _: [(); 104] = [(); core::mem::offset_of!(qcrypto_sha_req_ctx, data)];
const _: [(); 112] = [(); core::mem::offset_of!(qcrypto_sha_req_ctx, data2)];
const _: [(); 120] = [(); core::mem::offset_of!(qcrypto_sha_req_ctx, byte_count)];
const _: [(); 136] = [(); core::mem::offset_of!(qcrypto_sha_req_ctx, count)];
const _: [(); 144] = [(); core::mem::offset_of!(qcrypto_sha_req_ctx, first_blk)];
const _: [(); 145] = [(); core::mem::offset_of!(qcrypto_sha_req_ctx, last_blk)];
const _: [(); 146] = [(); core::mem::offset_of!(qcrypto_sha_req_ctx, trailing_buf)];
const _: [(); 212] = [(); core::mem::offset_of!(qcrypto_sha_req_ctx, trailing_buf_len)];
const _: [(); 216] = [(); core::mem::offset_of!(qcrypto_sha_req_ctx, staging_dmabuf)];
const _: [(); 376] = [(); core::mem::offset_of!(qcrypto_sha_req_ctx, digest)];
const _: [(); 408] = [(); core::mem::offset_of!(qcrypto_sha_req_ctx, sg)];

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

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rtattr {
    pub rta_len: u16, // offset=0
    pub rta_type: u16, // offset=2
}
unsafe impl Sync for rtattr {}
const _: [(); 4] = [(); core::mem::size_of::<rtattr>()];
const _: [(); 2] = [(); core::mem::align_of::<rtattr>()];
const _: [(); 0] = [(); core::mem::offset_of!(rtattr, rta_len)];
const _: [(); 2] = [(); core::mem::offset_of!(rtattr, rta_type)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scatterlist {
    pub page_link: u64, // offset=0
    _pad_0: [u8; 4],
    pub length: u32, // offset=12
    _pad_1: [u8; 16],
}
unsafe impl Sync for scatterlist {}
const _: [(); 32] = [(); core::mem::size_of::<scatterlist>()];
const _: [(); 8] = [(); core::mem::align_of::<scatterlist>()];
const _: [(); 0] = [(); core::mem::offset_of!(scatterlist, page_link)];
const _: [(); 12] = [(); core::mem::offset_of!(scatterlist, length)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sha1_state {
    pub state: [u32; 5], // offset=0
    _pad_0: [u8; 4],
    pub count: u64, // offset=24
    pub buffer: [u8; 64], // offset=32
}
unsafe impl Sync for sha1_state {}
const _: [(); 96] = [(); core::mem::size_of::<sha1_state>()];
const _: [(); 8] = [(); core::mem::align_of::<sha1_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(sha1_state, state)];
const _: [(); 24] = [(); core::mem::offset_of!(sha1_state, count)];
const _: [(); 32] = [(); core::mem::offset_of!(sha1_state, buffer)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sha256_state {
    pub state: [u32; 8], // offset=0
    pub count: u64, // offset=32
    pub buf: [u8; 64], // offset=40
}
unsafe impl Sync for sha256_state {}
const _: [(); 104] = [(); core::mem::size_of::<sha256_state>()];
const _: [(); 8] = [(); core::mem::align_of::<sha256_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(sha256_state, state)];
const _: [(); 32] = [(); core::mem::offset_of!(sha256_state, count)];
const _: [(); 40] = [(); core::mem::offset_of!(sha256_state, buf)];

// kernel-abi | clang sizeof=480 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct skcipher_alg {
    pub setkey: Option<unsafe extern "C" fn(*mut crypto_skcipher, *const u8, u32) -> i32>, // offset=0
    pub encrypt: Option<unsafe extern "C" fn(*mut skcipher_request) -> i32>, // offset=8
    pub decrypt: Option<unsafe extern "C" fn(*mut skcipher_request) -> i32>, // offset=16
    _pad_0: [u8; 16],
    pub init: Option<unsafe extern "C" fn(*mut crypto_skcipher) -> i32>, // offset=40
    pub exit: Option<unsafe extern "C" fn(*mut crypto_skcipher)>, // offset=48
    _pad_1: [u8; 8],
    pub min_keysize: u32, // offset=64
    pub max_keysize: u32, // offset=68
    pub ivsize: u32, // offset=72
    _pad_2: [u8; 12],
    pub base: crypto_alg, // offset=88
}
unsafe impl Sync for skcipher_alg {}
const _: [(); 480] = [(); core::mem::size_of::<skcipher_alg>()];
const _: [(); 8] = [(); core::mem::align_of::<skcipher_alg>()];
const _: [(); 0] = [(); core::mem::offset_of!(skcipher_alg, setkey)];
const _: [(); 8] = [(); core::mem::offset_of!(skcipher_alg, encrypt)];
const _: [(); 16] = [(); core::mem::offset_of!(skcipher_alg, decrypt)];
const _: [(); 40] = [(); core::mem::offset_of!(skcipher_alg, init)];
const _: [(); 48] = [(); core::mem::offset_of!(skcipher_alg, exit)];
const _: [(); 64] = [(); core::mem::offset_of!(skcipher_alg, min_keysize)];
const _: [(); 68] = [(); core::mem::offset_of!(skcipher_alg, max_keysize)];
const _: [(); 72] = [(); core::mem::offset_of!(skcipher_alg, ivsize)];
const _: [(); 88] = [(); core::mem::offset_of!(skcipher_alg, base)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct skcipher_request {
    pub cryptlen: u32, // offset=0
    _pad_0: [u8; 4],
    pub iv: *mut u8, // offset=8
    pub src: *mut scatterlist, // offset=16
    pub dst: *mut scatterlist, // offset=24
    pub base: crypto_async_request, // offset=32
}
unsafe impl Sync for skcipher_request {}
const _: [(); 80] = [(); core::mem::size_of::<skcipher_request>()];
const _: [(); 8] = [(); core::mem::align_of::<skcipher_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(skcipher_request, cryptlen)];
const _: [(); 8] = [(); core::mem::offset_of!(skcipher_request, iv)];
const _: [(); 16] = [(); core::mem::offset_of!(skcipher_request, src)];
const _: [(); 24] = [(); core::mem::offset_of!(skcipher_request, dst)];
const _: [(); 32] = [(); core::mem::offset_of!(skcipher_request, base)];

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

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 3968],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct thread_info {
    _pad_0: [u8; 16],
    pub cpu: u32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for thread_info {}
const _: [(); 24] = [(); core::mem::size_of::<thread_info>()];
const _: [(); 8] = [(); core::mem::align_of::<thread_info>()];
const _: [(); 16] = [(); core::mem::offset_of!(thread_info, cpu)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct timer_list {
    _pad_0: [u8; 16],
    pub expires: u64, // offset=16
    _pad_1: [u8; 16],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];
const _: [(); 16] = [(); core::mem::offset_of!(timer_list, expires)];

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

