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

// enum qce_ota_algo_enum
pub const QCE_OTA_ALGO_KASUMI: u32 = 0 as u32;
pub const QCE_OTA_ALGO_SNOW3G: u32 = 1 as u32;
pub const QCE_OTA_ALGO_LAST: u32 = 2 as u32;

// enum qce_ota_dir_enum
pub const QCE_OTA_DIR_UPLINK: u32 = 0 as u32;
pub const QCE_OTA_DIR_DOWNLINK: u32 = 1 as u32;
pub const QCE_OTA_DIR_LAST: u32 = 2 as u32;

// enum qce_owner
pub const QCE_OWNER_NONE: u32 = 0 as u32;
pub const QCE_OWNER_CLIENT: u32 = 1 as u32;
pub const QCE_OWNER_TIMEOUT: u32 = 2 as u32;

// enum qce_pipe_st_enum
pub const QCE_PIPE_STATE_IDLE: u32 = 0 as u32;
pub const QCE_PIPE_STATE_IN_PROG: u32 = 1 as u32;
pub const QCE_PIPE_STATE_COMP: u32 = 2 as u32;
pub const QCE_PIPE_STATE_LAST: u32 = 3 as u32;

// enum qce_req_op_enum
pub const QCE_REQ_ABLK_CIPHER: u32 = 0 as u32;
pub const QCE_REQ_ABLK_CIPHER_NO_KEY: u32 = 1 as u32;
pub const QCE_REQ_AEAD: u32 = 2 as u32;
pub const QCE_REQ_LAST: u32 = 3 as u32;

// enum qce_xfer_type_enum
pub const QCE_XFER_HASHING: u32 = 0 as u32;
pub const QCE_XFER_CIPHERING: u32 = 1 as u32;
pub const QCE_XFER_AEAD: u32 = 2 as u32;
pub const QCE_XFER_F8: u32 = 3 as u32;
pub const QCE_XFER_F9: u32 = 4 as u32;
pub const QCE_XFER_TYPE_LAST: u32 = 5 as u32;

// enum sps_mode
pub const SPS_MODE_SRC: u32 = 0 as u32;
pub const SPS_MODE_DEST: u32 = 1 as u32;

// enum sps_option
pub const SPS_O_DESC_DONE: u32 = 1 as u32;
pub const SPS_O_INACTIVE: u32 = 2 as u32;
pub const SPS_O_WAKEUP: u32 = 4 as u32;
pub const SPS_O_OUT_OF_DESC: u32 = 8 as u32;
pub const SPS_O_ERROR: u32 = 16 as u32;
pub const SPS_O_EOT: u32 = 32 as u32;
pub const SPS_O_RST_ERROR: u32 = 64 as u32;
pub const SPS_O_HRESP_ERROR: u32 = 128 as u32;
pub const SPS_O_STREAMING: u32 = 65536 as u32;
pub const SPS_O_IRQ_MTI: u32 = 131072 as u32;
pub const SPS_O_WRITE_NWD: u32 = 262144 as u32;
pub const SPS_O_LATE_EOT: u32 = 524288 as u32;
pub const SPS_O_NO_DISABLE: u32 = 8388608 as u32;
pub const SPS_O_POLL: u32 = 16777216 as u32;
pub const SPS_O_NO_Q: u32 = 33554432 as u32;
pub const SPS_O_FLOWOFF: u32 = 67108864 as u32;
pub const SPS_O_WAKEUP_IS_ONESHOT: u32 = 134217728 as u32;
pub const SPS_O_ACK_TRANSFERS: u32 = 268435456 as u32;
pub const SPS_O_AUTO_ENABLE: u32 = 536870912 as u32;
pub const SPS_O_NO_EP_SYNC: u32 = 1073741824 as u32;
pub const SPS_O_HYBRID: u32 = 2147483648 as u32;
pub const SPS_O_DUMMY_PEER: u32 = 1024 as u32;

// enum sps_trigger
pub const SPS_TRIGGER_CALLBACK: u32 = 0 as u32;
pub const SPS_TRIGGER_WAIT: u32 = 1 as u32;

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
pub union __anon_rec_c6e5e7639efa {
    pub transfer: __anon_rec_e19e5f211a43,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_c6e5e7639efa {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_c6e5e7639efa>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_c6e5e7639efa>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e19e5f211a43 {
    pub iovec: sps_iovec, // offset=0
    pub user: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for __anon_rec_e19e5f211a43 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_e19e5f211a43>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_e19e5f211a43>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_e19e5f211a43, iovec)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_e19e5f211a43, user)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aead_request {
    _pad_0: [u8; 48],
    pub assoclen: u32, // offset=48
    pub cryptlen: u32, // offset=52
    _pad_1: [u8; 8],
    pub src: *mut scatterlist, // offset=64
    pub dst: *mut scatterlist, // offset=72
}
unsafe impl Sync for aead_request {}
const _: [(); 80] = [(); core::mem::size_of::<aead_request>()];
const _: [(); 8] = [(); core::mem::align_of::<aead_request>()];
const _: [(); 48] = [(); core::mem::offset_of!(aead_request, assoclen)];
const _: [(); 52] = [(); core::mem::offset_of!(aead_request, cryptlen)];
const _: [(); 64] = [(); core::mem::offset_of!(aead_request, src)];
const _: [(); 72] = [(); core::mem::offset_of!(aead_request, dst)];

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

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bam_registration_info {
    pub qlist: list_head, // offset=0
    pub handle: u64, // offset=16
    pub cnt: u32, // offset=24
    pub bam_mem: u32, // offset=28
    pub bam_iobase: *mut core::ffi::c_void, // offset=32
    pub support_cmd_dscr: bool, // offset=40
    _pad_0: [u8; 7],
}
unsafe impl Sync for bam_registration_info {}
const _: [(); 48] = [(); core::mem::size_of::<bam_registration_info>()];
const _: [(); 8] = [(); core::mem::align_of::<bam_registration_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(bam_registration_info, qlist)];
const _: [(); 16] = [(); core::mem::offset_of!(bam_registration_info, handle)];
const _: [(); 24] = [(); core::mem::offset_of!(bam_registration_info, cnt)];
const _: [(); 28] = [(); core::mem::offset_of!(bam_registration_info, bam_mem)];
const _: [(); 32] = [(); core::mem::offset_of!(bam_registration_info, bam_iobase)];
const _: [(); 40] = [(); core::mem::offset_of!(bam_registration_info, support_cmd_dscr)];

// module-local | clang sizeof=2336 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ce_bam_info {
    pub bam_irq: u32, // offset=0
    pub bam_mem: u32, // offset=4
    pub bam_iobase: *mut core::ffi::c_void, // offset=8
    pub ce_device: u32, // offset=16
    pub ce_hw_instance: u32, // offset=20
    pub bam_ee: u32, // offset=24
    pub pipe_pair_index: [u32; 6], // offset=28
    pub src_pipe_index: [u32; 6], // offset=52
    pub dest_pipe_index: [u32; 6], // offset=76
    _pad_0: [u8; 4],
    pub bam_handle: u64, // offset=104
    pub ce_burst_size: i32, // offset=112
    pub minor_version: u32, // offset=116
    pub major_version: u32, // offset=120
    _pad_1: [u8; 4],
    pub producer: [qce_sps_ep_conn_data; 6], // offset=128
    pub consumer: [qce_sps_ep_conn_data; 6], // offset=1232
}
unsafe impl Sync for ce_bam_info {}
const _: [(); 2336] = [(); core::mem::size_of::<ce_bam_info>()];
const _: [(); 8] = [(); core::mem::align_of::<ce_bam_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ce_bam_info, bam_irq)];
const _: [(); 4] = [(); core::mem::offset_of!(ce_bam_info, bam_mem)];
const _: [(); 8] = [(); core::mem::offset_of!(ce_bam_info, bam_iobase)];
const _: [(); 16] = [(); core::mem::offset_of!(ce_bam_info, ce_device)];
const _: [(); 20] = [(); core::mem::offset_of!(ce_bam_info, ce_hw_instance)];
const _: [(); 24] = [(); core::mem::offset_of!(ce_bam_info, bam_ee)];
const _: [(); 28] = [(); core::mem::offset_of!(ce_bam_info, pipe_pair_index)];
const _: [(); 52] = [(); core::mem::offset_of!(ce_bam_info, src_pipe_index)];
const _: [(); 76] = [(); core::mem::offset_of!(ce_bam_info, dest_pipe_index)];
const _: [(); 104] = [(); core::mem::offset_of!(ce_bam_info, bam_handle)];
const _: [(); 112] = [(); core::mem::offset_of!(ce_bam_info, ce_burst_size)];
const _: [(); 116] = [(); core::mem::offset_of!(ce_bam_info, minor_version)];
const _: [(); 120] = [(); core::mem::offset_of!(ce_bam_info, major_version)];
const _: [(); 128] = [(); core::mem::offset_of!(ce_bam_info, producer)];
const _: [(); 1232] = [(); core::mem::offset_of!(ce_bam_info, consumer)];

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

// module-local | clang sizeof=7160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ce_request_info {
    pub in_use: atomic_t, // offset=0
    pub in_prog: bool, // offset=4
    _pad_0: [u8; 3],
    pub xfer_type: u32, // offset=8
    _pad_1: [u8; 4],
    pub ce_sps: ce_sps_data, // offset=16
    pub qce_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u8, *mut u8, i32)>, // offset=7048
    pub user: *mut core::ffi::c_void, // offset=7056
    pub areq: *mut core::ffi::c_void, // offset=7064
    pub assoc_nents: i32, // offset=7072
    _pad_2: [u8; 4],
    pub asg: *mut scatterlist, // offset=7080
    pub src_nents: i32, // offset=7088
    pub dst_nents: i32, // offset=7092
    pub phy_iv_in: u64, // offset=7096
    pub dec_iv: [u8; 16], // offset=7104
    pub dir: i32, // offset=7120
    pub mode: u32, // offset=7124
    pub phy_ota_src: u64, // offset=7128
    pub phy_ota_dst: u64, // offset=7136
    pub ota_size: u32, // offset=7144
    pub req_len: u32, // offset=7148
    pub offload_op: u32, // offset=7152
    _pad_3: [u8; 4],
}
unsafe impl Sync for ce_request_info {}
const _: [(); 7160] = [(); core::mem::size_of::<ce_request_info>()];
const _: [(); 8] = [(); core::mem::align_of::<ce_request_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ce_request_info, in_use)];
const _: [(); 4] = [(); core::mem::offset_of!(ce_request_info, in_prog)];
const _: [(); 8] = [(); core::mem::offset_of!(ce_request_info, xfer_type)];
const _: [(); 16] = [(); core::mem::offset_of!(ce_request_info, ce_sps)];
const _: [(); 7048] = [(); core::mem::offset_of!(ce_request_info, qce_cb)];
const _: [(); 7056] = [(); core::mem::offset_of!(ce_request_info, user)];
const _: [(); 7064] = [(); core::mem::offset_of!(ce_request_info, areq)];
const _: [(); 7072] = [(); core::mem::offset_of!(ce_request_info, assoc_nents)];
const _: [(); 7080] = [(); core::mem::offset_of!(ce_request_info, asg)];
const _: [(); 7088] = [(); core::mem::offset_of!(ce_request_info, src_nents)];
const _: [(); 7092] = [(); core::mem::offset_of!(ce_request_info, dst_nents)];
const _: [(); 7096] = [(); core::mem::offset_of!(ce_request_info, phy_iv_in)];
const _: [(); 7104] = [(); core::mem::offset_of!(ce_request_info, dec_iv)];
const _: [(); 7120] = [(); core::mem::offset_of!(ce_request_info, dir)];
const _: [(); 7124] = [(); core::mem::offset_of!(ce_request_info, mode)];
const _: [(); 7128] = [(); core::mem::offset_of!(ce_request_info, phy_ota_src)];
const _: [(); 7136] = [(); core::mem::offset_of!(ce_request_info, phy_ota_dst)];
const _: [(); 7144] = [(); core::mem::offset_of!(ce_request_info, ota_size)];
const _: [(); 7148] = [(); core::mem::offset_of!(ce_request_info, req_len)];
const _: [(); 7152] = [(); core::mem::offset_of!(ce_request_info, offload_op)];

// module-local | clang sizeof=104 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ce_result_dump_format {
    pub auth_iv: [u32; 16], // offset=0
    pub auth_byte_count: [u32; 4], // offset=64
    pub encr_cntr_iv: [u32; 4], // offset=80
    pub status: u32, // offset=96
    pub status2: u32, // offset=100
}
unsafe impl Sync for ce_result_dump_format {}
const _: [(); 104] = [(); core::mem::size_of::<ce_result_dump_format>()];
const _: [(); 4] = [(); core::mem::align_of::<ce_result_dump_format>()];
const _: [(); 0] = [(); core::mem::offset_of!(ce_result_dump_format, auth_iv)];
const _: [(); 64] = [(); core::mem::offset_of!(ce_result_dump_format, auth_byte_count)];
const _: [(); 80] = [(); core::mem::offset_of!(ce_result_dump_format, encr_cntr_iv)];
const _: [(); 96] = [(); core::mem::offset_of!(ce_result_dump_format, status)];
const _: [(); 100] = [(); core::mem::offset_of!(ce_result_dump_format, status2)];

// module-local | clang sizeof=7032 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ce_sps_data {
    pub producer_state: u32, // offset=0
    pub consumer_status: i32, // offset=4
    pub producer_status: i32, // offset=8
    _pad_0: [u8; 4],
    pub in_transfer: sps_transfer, // offset=16
    pub out_transfer: sps_transfer, // offset=48
    pub cmdlistptr: qce_cmdlistptr_ops, // offset=80
    pub result_dump: u32, // offset=6992
    pub result_dump_null: u32, // offset=6996
    pub result_dump_phy: u32, // offset=7000
    pub result_dump_null_phy: u32, // offset=7004
    pub ignore_buffer: u32, // offset=7008
    _pad_1: [u8; 4],
    pub result: *mut ce_result_dump_format, // offset=7016
    pub result_null: *mut ce_result_dump_format, // offset=7024
}
unsafe impl Sync for ce_sps_data {}
const _: [(); 7032] = [(); core::mem::size_of::<ce_sps_data>()];
const _: [(); 8] = [(); core::mem::align_of::<ce_sps_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(ce_sps_data, producer_state)];
const _: [(); 4] = [(); core::mem::offset_of!(ce_sps_data, consumer_status)];
const _: [(); 8] = [(); core::mem::offset_of!(ce_sps_data, producer_status)];
const _: [(); 16] = [(); core::mem::offset_of!(ce_sps_data, in_transfer)];
const _: [(); 48] = [(); core::mem::offset_of!(ce_sps_data, out_transfer)];
const _: [(); 80] = [(); core::mem::offset_of!(ce_sps_data, cmdlistptr)];
const _: [(); 6992] = [(); core::mem::offset_of!(ce_sps_data, result_dump)];
const _: [(); 6996] = [(); core::mem::offset_of!(ce_sps_data, result_dump_null)];
const _: [(); 7000] = [(); core::mem::offset_of!(ce_sps_data, result_dump_phy)];
const _: [(); 7004] = [(); core::mem::offset_of!(ce_sps_data, result_dump_null_phy)];
const _: [(); 7008] = [(); core::mem::offset_of!(ce_sps_data, ignore_buffer)];
const _: [(); 7016] = [(); core::mem::offset_of!(ce_sps_data, result)];
const _: [(); 7024] = [(); core::mem::offset_of!(ce_sps_data, result_null)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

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

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 640],
    pub dma_parms: *mut device_dma_parameters, // offset=640
    _pad_1: [u8; 64],
    pub of_node: *mut device_node, // offset=712
    _pad_2: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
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

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_iommu_mapping { _opaque: [u8; 0] }
unsafe impl Sync for dma_iommu_mapping {}

// module-local | clang sizeof=272 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dummy_request {
    pub sreq: qce_sha_req, // offset=0
    pub sg: scatterlist, // offset=88
    pub areq: ahash_request, // offset=120
}
unsafe impl Sync for dummy_request {}
const _: [(); 272] = [(); core::mem::size_of::<dummy_request>()];
const _: [(); 8] = [(); core::mem::align_of::<dummy_request>()];
const _: [(); 0] = [(); core::mem::offset_of!(dummy_request, sreq)];
const _: [(); 88] = [(); core::mem::offset_of!(dummy_request, sg)];
const _: [(); 120] = [(); core::mem::offset_of!(dummy_request, areq)];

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
    pub prev: *mut list_head, // offset=8
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(list_head, next)];
const _: [(); 8] = [(); core::mem::offset_of!(list_head, prev)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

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

// module-local | clang sizeof=136 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qce_ce_cfg_reg_setting {
    pub crypto_cfg_be: u32, // offset=0
    pub crypto_cfg_le: u32, // offset=4
    pub encr_cfg_aes_cbc_128: u32, // offset=8
    pub encr_cfg_aes_cbc_256: u32, // offset=12
    pub encr_cfg_aes_ecb_128: u32, // offset=16
    pub encr_cfg_aes_ecb_256: u32, // offset=20
    pub encr_cfg_aes_xts_128: u32, // offset=24
    pub encr_cfg_aes_xts_256: u32, // offset=28
    pub encr_cfg_aes_ctr_128: u32, // offset=32
    pub encr_cfg_aes_ctr_256: u32, // offset=36
    pub encr_cfg_aes_ccm_128: u32, // offset=40
    pub encr_cfg_aes_ccm_256: u32, // offset=44
    pub encr_cfg_des_cbc: u32, // offset=48
    pub encr_cfg_des_ecb: u32, // offset=52
    pub encr_cfg_3des_cbc: u32, // offset=56
    pub encr_cfg_3des_ecb: u32, // offset=60
    pub encr_cfg_kasumi: u32, // offset=64
    pub encr_cfg_snow3g: u32, // offset=68
    pub auth_cfg_cmac_128: u32, // offset=72
    pub auth_cfg_cmac_256: u32, // offset=76
    pub auth_cfg_sha1: u32, // offset=80
    pub auth_cfg_sha256: u32, // offset=84
    pub auth_cfg_hmac_sha1: u32, // offset=88
    pub auth_cfg_hmac_sha256: u32, // offset=92
    pub auth_cfg_aes_ccm_128: u32, // offset=96
    pub auth_cfg_aes_ccm_256: u32, // offset=100
    pub auth_cfg_aead_sha1_hmac: u32, // offset=104
    pub auth_cfg_aead_sha256_hmac: u32, // offset=108
    pub auth_cfg_kasumi: u32, // offset=112
    pub auth_cfg_snow3g: u32, // offset=116
    pub encr_cntr_mask_0: u32, // offset=120
    pub encr_cntr_mask_1: u32, // offset=124
    pub encr_cntr_mask_2: u32, // offset=128
    pub encr_cntr_mask_3: u32, // offset=132
}
unsafe impl Sync for qce_ce_cfg_reg_setting {}
const _: [(); 136] = [(); core::mem::size_of::<qce_ce_cfg_reg_setting>()];
const _: [(); 4] = [(); core::mem::align_of::<qce_ce_cfg_reg_setting>()];
const _: [(); 0] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, crypto_cfg_be)];
const _: [(); 4] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, crypto_cfg_le)];
const _: [(); 8] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cfg_aes_cbc_128)];
const _: [(); 12] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cfg_aes_cbc_256)];
const _: [(); 16] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cfg_aes_ecb_128)];
const _: [(); 20] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cfg_aes_ecb_256)];
const _: [(); 24] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cfg_aes_xts_128)];
const _: [(); 28] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cfg_aes_xts_256)];
const _: [(); 32] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cfg_aes_ctr_128)];
const _: [(); 36] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cfg_aes_ctr_256)];
const _: [(); 40] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cfg_aes_ccm_128)];
const _: [(); 44] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cfg_aes_ccm_256)];
const _: [(); 48] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cfg_des_cbc)];
const _: [(); 52] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cfg_des_ecb)];
const _: [(); 56] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cfg_3des_cbc)];
const _: [(); 60] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cfg_3des_ecb)];
const _: [(); 64] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cfg_kasumi)];
const _: [(); 68] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cfg_snow3g)];
const _: [(); 72] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, auth_cfg_cmac_128)];
const _: [(); 76] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, auth_cfg_cmac_256)];
const _: [(); 80] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, auth_cfg_sha1)];
const _: [(); 84] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, auth_cfg_sha256)];
const _: [(); 88] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, auth_cfg_hmac_sha1)];
const _: [(); 92] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, auth_cfg_hmac_sha256)];
const _: [(); 96] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, auth_cfg_aes_ccm_128)];
const _: [(); 100] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, auth_cfg_aes_ccm_256)];
const _: [(); 104] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, auth_cfg_aead_sha1_hmac)];
const _: [(); 108] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, auth_cfg_aead_sha256_hmac)];
const _: [(); 112] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, auth_cfg_kasumi)];
const _: [(); 116] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, auth_cfg_snow3g)];
const _: [(); 120] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cntr_mask_0)];
const _: [(); 124] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cntr_mask_1)];
const _: [(); 128] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cntr_mask_2)];
const _: [(); 132] = [(); core::mem::offset_of!(qce_ce_cfg_reg_setting, encr_cntr_mask_3)];

// module-local | clang sizeof=216 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qce_cmdlist_info {
    pub cmdlist: u64, // offset=0
    pub crypto_cfg: *mut sps_command_element, // offset=8
    pub crypto_cfg_le: *mut sps_command_element, // offset=16
    pub encr_seg_cfg: *mut sps_command_element, // offset=24
    pub encr_seg_size: *mut sps_command_element, // offset=32
    pub encr_seg_start: *mut sps_command_element, // offset=40
    pub encr_key: *mut sps_command_element, // offset=48
    pub encr_xts_key: *mut sps_command_element, // offset=56
    pub encr_cntr_iv: *mut sps_command_element, // offset=64
    pub encr_ccm_cntr_iv: *mut sps_command_element, // offset=72
    pub encr_mask_0: *mut sps_command_element, // offset=80
    pub encr_mask_1: *mut sps_command_element, // offset=88
    pub encr_mask_2: *mut sps_command_element, // offset=96
    pub encr_mask_3: *mut sps_command_element, // offset=104
    pub encr_xts_du_size: *mut sps_command_element, // offset=112
    pub pattern_info: *mut sps_command_element, // offset=120
    pub block_offset: *mut sps_command_element, // offset=128
    pub auth_seg_cfg: *mut sps_command_element, // offset=136
    pub auth_seg_size: *mut sps_command_element, // offset=144
    pub auth_seg_start: *mut sps_command_element, // offset=152
    pub auth_key: *mut sps_command_element, // offset=160
    pub auth_iv: *mut sps_command_element, // offset=168
    pub auth_nonce_info: *mut sps_command_element, // offset=176
    pub auth_bytecount: *mut sps_command_element, // offset=184
    pub seg_size: *mut sps_command_element, // offset=192
    pub go_proc: *mut sps_command_element, // offset=200
    pub size: i64, // offset=208
}
unsafe impl Sync for qce_cmdlist_info {}
const _: [(); 216] = [(); core::mem::size_of::<qce_cmdlist_info>()];
const _: [(); 8] = [(); core::mem::align_of::<qce_cmdlist_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(qce_cmdlist_info, cmdlist)];
const _: [(); 8] = [(); core::mem::offset_of!(qce_cmdlist_info, crypto_cfg)];
const _: [(); 16] = [(); core::mem::offset_of!(qce_cmdlist_info, crypto_cfg_le)];
const _: [(); 24] = [(); core::mem::offset_of!(qce_cmdlist_info, encr_seg_cfg)];
const _: [(); 32] = [(); core::mem::offset_of!(qce_cmdlist_info, encr_seg_size)];
const _: [(); 40] = [(); core::mem::offset_of!(qce_cmdlist_info, encr_seg_start)];
const _: [(); 48] = [(); core::mem::offset_of!(qce_cmdlist_info, encr_key)];
const _: [(); 56] = [(); core::mem::offset_of!(qce_cmdlist_info, encr_xts_key)];
const _: [(); 64] = [(); core::mem::offset_of!(qce_cmdlist_info, encr_cntr_iv)];
const _: [(); 72] = [(); core::mem::offset_of!(qce_cmdlist_info, encr_ccm_cntr_iv)];
const _: [(); 80] = [(); core::mem::offset_of!(qce_cmdlist_info, encr_mask_0)];
const _: [(); 88] = [(); core::mem::offset_of!(qce_cmdlist_info, encr_mask_1)];
const _: [(); 96] = [(); core::mem::offset_of!(qce_cmdlist_info, encr_mask_2)];
const _: [(); 104] = [(); core::mem::offset_of!(qce_cmdlist_info, encr_mask_3)];
const _: [(); 112] = [(); core::mem::offset_of!(qce_cmdlist_info, encr_xts_du_size)];
const _: [(); 120] = [(); core::mem::offset_of!(qce_cmdlist_info, pattern_info)];
const _: [(); 128] = [(); core::mem::offset_of!(qce_cmdlist_info, block_offset)];
const _: [(); 136] = [(); core::mem::offset_of!(qce_cmdlist_info, auth_seg_cfg)];
const _: [(); 144] = [(); core::mem::offset_of!(qce_cmdlist_info, auth_seg_size)];
const _: [(); 152] = [(); core::mem::offset_of!(qce_cmdlist_info, auth_seg_start)];
const _: [(); 160] = [(); core::mem::offset_of!(qce_cmdlist_info, auth_key)];
const _: [(); 168] = [(); core::mem::offset_of!(qce_cmdlist_info, auth_iv)];
const _: [(); 176] = [(); core::mem::offset_of!(qce_cmdlist_info, auth_nonce_info)];
const _: [(); 184] = [(); core::mem::offset_of!(qce_cmdlist_info, auth_bytecount)];
const _: [(); 192] = [(); core::mem::offset_of!(qce_cmdlist_info, seg_size)];
const _: [(); 200] = [(); core::mem::offset_of!(qce_cmdlist_info, go_proc)];
const _: [(); 208] = [(); core::mem::offset_of!(qce_cmdlist_info, size)];

// module-local | clang sizeof=6912 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qce_cmdlistptr_ops {
    pub cipher_aes_128_cbc_ctr: qce_cmdlist_info, // offset=0
    pub cipher_aes_256_cbc_ctr: qce_cmdlist_info, // offset=216
    pub cipher_aes_128_ecb: qce_cmdlist_info, // offset=432
    pub cipher_aes_256_ecb: qce_cmdlist_info, // offset=648
    pub cipher_aes_128_xts: qce_cmdlist_info, // offset=864
    pub cipher_aes_256_xts: qce_cmdlist_info, // offset=1080
    pub cipher_des_cbc: qce_cmdlist_info, // offset=1296
    pub cipher_des_ecb: qce_cmdlist_info, // offset=1512
    pub cipher_3des_cbc: qce_cmdlist_info, // offset=1728
    pub cipher_3des_ecb: qce_cmdlist_info, // offset=1944
    pub auth_sha1: qce_cmdlist_info, // offset=2160
    pub auth_sha256: qce_cmdlist_info, // offset=2376
    pub auth_sha1_hmac: qce_cmdlist_info, // offset=2592
    pub auth_sha256_hmac: qce_cmdlist_info, // offset=2808
    pub auth_aes_128_cmac: qce_cmdlist_info, // offset=3024
    pub auth_aes_256_cmac: qce_cmdlist_info, // offset=3240
    pub aead_hmac_sha1_cbc_aes_128: qce_cmdlist_info, // offset=3456
    pub aead_hmac_sha1_cbc_aes_256: qce_cmdlist_info, // offset=3672
    pub aead_hmac_sha1_cbc_des: qce_cmdlist_info, // offset=3888
    pub aead_hmac_sha1_cbc_3des: qce_cmdlist_info, // offset=4104
    pub aead_hmac_sha256_cbc_aes_128: qce_cmdlist_info, // offset=4320
    pub aead_hmac_sha256_cbc_aes_256: qce_cmdlist_info, // offset=4536
    pub aead_hmac_sha256_cbc_des: qce_cmdlist_info, // offset=4752
    pub aead_hmac_sha256_cbc_3des: qce_cmdlist_info, // offset=4968
    pub aead_aes_128_ccm: qce_cmdlist_info, // offset=5184
    pub aead_aes_256_ccm: qce_cmdlist_info, // offset=5400
    pub cipher_null: qce_cmdlist_info, // offset=5616
    pub f8_kasumi: qce_cmdlist_info, // offset=5832
    pub f8_snow3g: qce_cmdlist_info, // offset=6048
    pub f9_kasumi: qce_cmdlist_info, // offset=6264
    pub f9_snow3g: qce_cmdlist_info, // offset=6480
    pub unlock_all_pipes: qce_cmdlist_info, // offset=6696
}
unsafe impl Sync for qce_cmdlistptr_ops {}
const _: [(); 6912] = [(); core::mem::size_of::<qce_cmdlistptr_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<qce_cmdlistptr_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, cipher_aes_128_cbc_ctr)];
const _: [(); 216] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, cipher_aes_256_cbc_ctr)];
const _: [(); 432] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, cipher_aes_128_ecb)];
const _: [(); 648] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, cipher_aes_256_ecb)];
const _: [(); 864] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, cipher_aes_128_xts)];
const _: [(); 1080] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, cipher_aes_256_xts)];
const _: [(); 1296] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, cipher_des_cbc)];
const _: [(); 1512] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, cipher_des_ecb)];
const _: [(); 1728] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, cipher_3des_cbc)];
const _: [(); 1944] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, cipher_3des_ecb)];
const _: [(); 2160] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, auth_sha1)];
const _: [(); 2376] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, auth_sha256)];
const _: [(); 2592] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, auth_sha1_hmac)];
const _: [(); 2808] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, auth_sha256_hmac)];
const _: [(); 3024] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, auth_aes_128_cmac)];
const _: [(); 3240] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, auth_aes_256_cmac)];
const _: [(); 3456] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, aead_hmac_sha1_cbc_aes_128)];
const _: [(); 3672] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, aead_hmac_sha1_cbc_aes_256)];
const _: [(); 3888] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, aead_hmac_sha1_cbc_des)];
const _: [(); 4104] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, aead_hmac_sha1_cbc_3des)];
const _: [(); 4320] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, aead_hmac_sha256_cbc_aes_128)];
const _: [(); 4536] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, aead_hmac_sha256_cbc_aes_256)];
const _: [(); 4752] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, aead_hmac_sha256_cbc_des)];
const _: [(); 4968] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, aead_hmac_sha256_cbc_3des)];
const _: [(); 5184] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, aead_aes_128_ccm)];
const _: [(); 5400] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, aead_aes_256_ccm)];
const _: [(); 5616] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, cipher_null)];
const _: [(); 5832] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, f8_kasumi)];
const _: [(); 6048] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, f8_snow3g)];
const _: [(); 6264] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, f9_kasumi)];
const _: [(); 6480] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, f9_snow3g)];
const _: [(); 6696] = [(); core::mem::offset_of!(qce_cmdlistptr_ops, unlock_all_pipes)];

// module-local | clang sizeof=67448 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qce_device {
    pub pdev: *mut device, // offset=0
    pub pbam: *mut bam_registration_info, // offset=8
    pub coh_vmem: *mut u8, // offset=16
    pub coh_pmem: u64, // offset=24
    pub memsize: i32, // offset=32
    _pad_0: [u8; 4],
    pub iovec_vmem: *mut u8, // offset=40
    pub iovec_memsize: i32, // offset=48
    pub bam_mem: u32, // offset=52
    pub bam_mem_size: u32, // offset=56
    pub is_shared: i32, // offset=60
    pub support_cmd_dscr: bool, // offset=64
    pub support_hw_key: bool, // offset=65
    pub support_clk_mgmt_sus_res: bool, // offset=66
    pub support_only_core_src_clk: bool, // offset=67
    pub request_bw_before_clk: bool, // offset=68
    _pad_1: [u8; 3],
    pub iobase: *mut core::ffi::c_void, // offset=72
    pub phy_iobase: u32, // offset=80
    _pad_2: [u8; 4],
    pub ce_core_src_clk: *mut clk, // offset=88
    pub ce_core_clk: *mut clk, // offset=96
    pub ce_clk: *mut clk, // offset=104
    pub ce_bus_clk: *mut clk, // offset=112
    pub no_get_around: bool, // offset=120
    pub no_ccm_mac_status_get_around: bool, // offset=121
    _pad_3: [u8; 2],
    pub ce_opp_freq_hz: u32, // offset=124
    pub use_sw_aes_cbc_ecb_ctr_algo: bool, // offset=128
    pub use_sw_aead_algo: bool, // offset=129
    pub use_sw_aes_xts_algo: bool, // offset=130
    pub use_sw_ahash_algo: bool, // offset=131
    pub use_sw_hmac_algo: bool, // offset=132
    pub use_sw_aes_ccm_algo: bool, // offset=133
    _pad_4: [u8; 2],
    pub engines_avail: u32, // offset=136
    pub reg: qce_ce_cfg_reg_setting, // offset=140
    _pad_5: [u8; 4],
    pub ce_bam_info: ce_bam_info, // offset=280
    pub ce_request_info: [ce_request_info; 9], // offset=2616
    pub ce_request_index: u32, // offset=67056
    pub owner: u32, // offset=67060
    pub no_of_queued_req: atomic_t, // offset=67064
    _pad_6: [u8; 4],
    pub timer: timer_list, // offset=67072
    pub dummyreq: dummy_request, // offset=67112
    pub mode: u32, // offset=67384
    pub intr_cadence: u32, // offset=67388
    pub dev_no: u32, // offset=67392
    pub qce_stats: qce_driver_stats, // offset=67396
    pub bunch_cmd_seq: atomic_t, // offset=67412
    pub last_intr_seq: atomic_t, // offset=67416
    pub cadence_flag: bool, // offset=67420
    _pad_7: [u8; 3],
    pub dummyreq_in_buf: *mut u8, // offset=67424
    pub smmu_mapping: *mut dma_iommu_mapping, // offset=67432
    pub enable_s1_smmu: bool, // offset=67440
    pub no_clock_support: bool, // offset=67441
    pub kernel_pipes_support: bool, // offset=67442
    pub offload_pipes_support: bool, // offset=67443
    pub no_clock_gating: bool, // offset=67444
    _pad_8: [u8; 3],
}
unsafe impl Sync for qce_device {}
const _: [(); 67448] = [(); core::mem::size_of::<qce_device>()];
const _: [(); 8] = [(); core::mem::align_of::<qce_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(qce_device, pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(qce_device, pbam)];
const _: [(); 16] = [(); core::mem::offset_of!(qce_device, coh_vmem)];
const _: [(); 24] = [(); core::mem::offset_of!(qce_device, coh_pmem)];
const _: [(); 32] = [(); core::mem::offset_of!(qce_device, memsize)];
const _: [(); 40] = [(); core::mem::offset_of!(qce_device, iovec_vmem)];
const _: [(); 48] = [(); core::mem::offset_of!(qce_device, iovec_memsize)];
const _: [(); 52] = [(); core::mem::offset_of!(qce_device, bam_mem)];
const _: [(); 56] = [(); core::mem::offset_of!(qce_device, bam_mem_size)];
const _: [(); 60] = [(); core::mem::offset_of!(qce_device, is_shared)];
const _: [(); 64] = [(); core::mem::offset_of!(qce_device, support_cmd_dscr)];
const _: [(); 65] = [(); core::mem::offset_of!(qce_device, support_hw_key)];
const _: [(); 66] = [(); core::mem::offset_of!(qce_device, support_clk_mgmt_sus_res)];
const _: [(); 67] = [(); core::mem::offset_of!(qce_device, support_only_core_src_clk)];
const _: [(); 68] = [(); core::mem::offset_of!(qce_device, request_bw_before_clk)];
const _: [(); 72] = [(); core::mem::offset_of!(qce_device, iobase)];
const _: [(); 80] = [(); core::mem::offset_of!(qce_device, phy_iobase)];
const _: [(); 88] = [(); core::mem::offset_of!(qce_device, ce_core_src_clk)];
const _: [(); 96] = [(); core::mem::offset_of!(qce_device, ce_core_clk)];
const _: [(); 104] = [(); core::mem::offset_of!(qce_device, ce_clk)];
const _: [(); 112] = [(); core::mem::offset_of!(qce_device, ce_bus_clk)];
const _: [(); 120] = [(); core::mem::offset_of!(qce_device, no_get_around)];
const _: [(); 121] = [(); core::mem::offset_of!(qce_device, no_ccm_mac_status_get_around)];
const _: [(); 124] = [(); core::mem::offset_of!(qce_device, ce_opp_freq_hz)];
const _: [(); 128] = [(); core::mem::offset_of!(qce_device, use_sw_aes_cbc_ecb_ctr_algo)];
const _: [(); 129] = [(); core::mem::offset_of!(qce_device, use_sw_aead_algo)];
const _: [(); 130] = [(); core::mem::offset_of!(qce_device, use_sw_aes_xts_algo)];
const _: [(); 131] = [(); core::mem::offset_of!(qce_device, use_sw_ahash_algo)];
const _: [(); 132] = [(); core::mem::offset_of!(qce_device, use_sw_hmac_algo)];
const _: [(); 133] = [(); core::mem::offset_of!(qce_device, use_sw_aes_ccm_algo)];
const _: [(); 136] = [(); core::mem::offset_of!(qce_device, engines_avail)];
const _: [(); 140] = [(); core::mem::offset_of!(qce_device, reg)];
const _: [(); 280] = [(); core::mem::offset_of!(qce_device, ce_bam_info)];
const _: [(); 2616] = [(); core::mem::offset_of!(qce_device, ce_request_info)];
const _: [(); 67056] = [(); core::mem::offset_of!(qce_device, ce_request_index)];
const _: [(); 67060] = [(); core::mem::offset_of!(qce_device, owner)];
const _: [(); 67064] = [(); core::mem::offset_of!(qce_device, no_of_queued_req)];
const _: [(); 67072] = [(); core::mem::offset_of!(qce_device, timer)];
const _: [(); 67112] = [(); core::mem::offset_of!(qce_device, dummyreq)];
const _: [(); 67384] = [(); core::mem::offset_of!(qce_device, mode)];
const _: [(); 67388] = [(); core::mem::offset_of!(qce_device, intr_cadence)];
const _: [(); 67392] = [(); core::mem::offset_of!(qce_device, dev_no)];
const _: [(); 67396] = [(); core::mem::offset_of!(qce_device, qce_stats)];
const _: [(); 67412] = [(); core::mem::offset_of!(qce_device, bunch_cmd_seq)];
const _: [(); 67416] = [(); core::mem::offset_of!(qce_device, last_intr_seq)];
const _: [(); 67420] = [(); core::mem::offset_of!(qce_device, cadence_flag)];
const _: [(); 67424] = [(); core::mem::offset_of!(qce_device, dummyreq_in_buf)];
const _: [(); 67432] = [(); core::mem::offset_of!(qce_device, smmu_mapping)];
const _: [(); 67440] = [(); core::mem::offset_of!(qce_device, enable_s1_smmu)];
const _: [(); 67441] = [(); core::mem::offset_of!(qce_device, no_clock_support)];
const _: [(); 67442] = [(); core::mem::offset_of!(qce_device, kernel_pipes_support)];
const _: [(); 67443] = [(); core::mem::offset_of!(qce_device, offload_pipes_support)];
const _: [(); 67444] = [(); core::mem::offset_of!(qce_device, no_clock_gating)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qce_driver_stats {
    pub no_of_timeouts: i32, // offset=0
    pub no_of_dummy_reqs: i32, // offset=4
    pub current_mode: i32, // offset=8
    pub outstanding_reqs: i32, // offset=12
}
unsafe impl Sync for qce_driver_stats {}
const _: [(); 16] = [(); core::mem::size_of::<qce_driver_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<qce_driver_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(qce_driver_stats, no_of_timeouts)];
const _: [(); 4] = [(); core::mem::offset_of!(qce_driver_stats, no_of_dummy_reqs)];
const _: [(); 8] = [(); core::mem::offset_of!(qce_driver_stats, current_mode)];
const _: [(); 12] = [(); core::mem::offset_of!(qce_driver_stats, outstanding_reqs)];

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

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qce_f8_multi_pkt_req {
    pub num_pkt: u16, // offset=0
    pub cipher_start: u16, // offset=2
    pub cipher_size: u16, // offset=4
    _pad_0: [u8; 2],
    pub qce_f8_req: qce_f8_req, // offset=8
}
unsafe impl Sync for qce_f8_multi_pkt_req {}
const _: [(); 64] = [(); core::mem::size_of::<qce_f8_multi_pkt_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qce_f8_multi_pkt_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qce_f8_multi_pkt_req, num_pkt)];
const _: [(); 2] = [(); core::mem::offset_of!(qce_f8_multi_pkt_req, cipher_start)];
const _: [(); 4] = [(); core::mem::offset_of!(qce_f8_multi_pkt_req, cipher_size)];
const _: [(); 8] = [(); core::mem::offset_of!(qce_f8_multi_pkt_req, qce_f8_req)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qce_f8_req {
    pub data_in: *mut u8, // offset=0
    pub data_out: *mut u8, // offset=8
    pub data_len: u16, // offset=16
    _pad_0: [u8; 2],
    pub count_c: u32, // offset=20
    pub bearer: u8, // offset=24
    pub ckey: [u8; 16], // offset=25
    _pad_1: [u8; 3],
    pub direction: u32, // offset=44
    pub algorithm: u32, // offset=48
    pub current_req_info: i32, // offset=52
}
unsafe impl Sync for qce_f8_req {}
const _: [(); 56] = [(); core::mem::size_of::<qce_f8_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qce_f8_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qce_f8_req, data_in)];
const _: [(); 8] = [(); core::mem::offset_of!(qce_f8_req, data_out)];
const _: [(); 16] = [(); core::mem::offset_of!(qce_f8_req, data_len)];
const _: [(); 20] = [(); core::mem::offset_of!(qce_f8_req, count_c)];
const _: [(); 24] = [(); core::mem::offset_of!(qce_f8_req, bearer)];
const _: [(); 25] = [(); core::mem::offset_of!(qce_f8_req, ckey)];
const _: [(); 44] = [(); core::mem::offset_of!(qce_f8_req, direction)];
const _: [(); 48] = [(); core::mem::offset_of!(qce_f8_req, algorithm)];
const _: [(); 52] = [(); core::mem::offset_of!(qce_f8_req, current_req_info)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qce_f9_req {
    pub message: *mut u8, // offset=0
    pub msize: u16, // offset=8
    pub last_bits: u8, // offset=10
    _pad_0: [u8; 5],
    pub fresh: u32, // offset=16
    pub count_i: u32, // offset=20
    pub direction: u32, // offset=24
    pub ikey: [u8; 16], // offset=28
    pub algorithm: u32, // offset=44
    pub current_req_info: i32, // offset=48
    _pad_1: [u8; 4],
}
unsafe impl Sync for qce_f9_req {}
const _: [(); 56] = [(); core::mem::size_of::<qce_f9_req>()];
const _: [(); 8] = [(); core::mem::align_of::<qce_f9_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(qce_f9_req, message)];
const _: [(); 8] = [(); core::mem::offset_of!(qce_f9_req, msize)];
const _: [(); 10] = [(); core::mem::offset_of!(qce_f9_req, last_bits)];
const _: [(); 16] = [(); core::mem::offset_of!(qce_f9_req, fresh)];
const _: [(); 20] = [(); core::mem::offset_of!(qce_f9_req, count_i)];
const _: [(); 24] = [(); core::mem::offset_of!(qce_f9_req, direction)];
const _: [(); 28] = [(); core::mem::offset_of!(qce_f9_req, ikey)];
const _: [(); 44] = [(); core::mem::offset_of!(qce_f9_req, algorithm)];
const _: [(); 48] = [(); core::mem::offset_of!(qce_f9_req, current_req_info)];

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

// module-local | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qce_sps_ep_conn_data {
    pub pipe: *mut sps_pipe, // offset=0
    pub connect: sps_connect, // offset=8
    pub event: sps_register_event, // offset=152
}
unsafe impl Sync for qce_sps_ep_conn_data {}
const _: [(); 184] = [(); core::mem::size_of::<qce_sps_ep_conn_data>()];
const _: [(); 8] = [(); core::mem::align_of::<qce_sps_ep_conn_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(qce_sps_ep_conn_data, pipe)];
const _: [(); 8] = [(); core::mem::offset_of!(qce_sps_ep_conn_data, connect)];
const _: [(); 152] = [(); core::mem::offset_of!(qce_sps_ep_conn_data, event)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcedev_pmem_info { _opaque: [u8; 0] }
unsafe impl Sync for qcedev_pmem_info {}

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

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sps_bam_props {
    pub options: u32, // offset=0
    _pad_0: [u8; 4],
    pub phys_addr: u64, // offset=8
    pub virt_addr: *mut core::ffi::c_void, // offset=16
    _pad_1: [u8; 4],
    pub irq: u32, // offset=28
    _pad_2: [u8; 4],
    pub summing_threshold: u32, // offset=36
    _pad_3: [u8; 28],
    pub event_threshold: u32, // offset=68
    _pad_4: [u8; 32],
    pub manage: u32, // offset=104
    _pad_5: [u8; 4],
    pub ee: u32, // offset=112
    pub ipc_loglevel: u32, // offset=116
    _pad_6: [u8; 24],
}
unsafe impl Sync for sps_bam_props {}
const _: [(); 144] = [(); core::mem::size_of::<sps_bam_props>()];
const _: [(); 8] = [(); core::mem::align_of::<sps_bam_props>()];
const _: [(); 0] = [(); core::mem::offset_of!(sps_bam_props, options)];
const _: [(); 8] = [(); core::mem::offset_of!(sps_bam_props, phys_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(sps_bam_props, virt_addr)];
const _: [(); 28] = [(); core::mem::offset_of!(sps_bam_props, irq)];
const _: [(); 36] = [(); core::mem::offset_of!(sps_bam_props, summing_threshold)];
const _: [(); 68] = [(); core::mem::offset_of!(sps_bam_props, event_threshold)];
const _: [(); 104] = [(); core::mem::offset_of!(sps_bam_props, manage)];
const _: [(); 112] = [(); core::mem::offset_of!(sps_bam_props, ee)];
const _: [(); 116] = [(); core::mem::offset_of!(sps_bam_props, ipc_loglevel)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sps_command_element {
    _pad_0: [u8; 4],
    pub data: u32, // offset=4
    pub mask: u32, // offset=8
    pub reserved: u32, // offset=12
}
unsafe impl Sync for sps_command_element {}
impl sps_command_element {
    #[inline(always)]
    pub const unsafe fn __bf_get_addr(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 24) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_addr(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 24) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 24) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 3 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_command(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_command(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 16] = [(); core::mem::size_of::<sps_command_element>()];
const _: [(); 4] = [(); core::mem::align_of::<sps_command_element>()];
const _: [(); 4] = [(); core::mem::offset_of!(sps_command_element, data)];
const _: [(); 8] = [(); core::mem::offset_of!(sps_command_element, mask)];
const _: [(); 12] = [(); core::mem::offset_of!(sps_command_element, reserved)];

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sps_connect {
    pub source: u64, // offset=0
    _pad_0: [u8; 8],
    pub src_pipe_index: u32, // offset=16
    _pad_1: [u8; 4],
    pub destination: u64, // offset=24
    _pad_2: [u8; 8],
    pub dest_pipe_index: u32, // offset=40
    pub mode: u32, // offset=44
    _pad_3: [u8; 4],
    pub options: u32, // offset=52
    pub desc: sps_mem_buffer, // offset=56
    _pad_4: [u8; 32],
    pub event_thresh: u32, // offset=120
    pub lock_group: u32, // offset=124
    _pad_5: [u8; 16],
}
unsafe impl Sync for sps_connect {}
const _: [(); 144] = [(); core::mem::size_of::<sps_connect>()];
const _: [(); 8] = [(); core::mem::align_of::<sps_connect>()];
const _: [(); 0] = [(); core::mem::offset_of!(sps_connect, source)];
const _: [(); 16] = [(); core::mem::offset_of!(sps_connect, src_pipe_index)];
const _: [(); 24] = [(); core::mem::offset_of!(sps_connect, destination)];
const _: [(); 40] = [(); core::mem::offset_of!(sps_connect, dest_pipe_index)];
const _: [(); 44] = [(); core::mem::offset_of!(sps_connect, mode)];
const _: [(); 52] = [(); core::mem::offset_of!(sps_connect, options)];
const _: [(); 56] = [(); core::mem::offset_of!(sps_connect, desc)];
const _: [(); 120] = [(); core::mem::offset_of!(sps_connect, event_thresh)];
const _: [(); 124] = [(); core::mem::offset_of!(sps_connect, lock_group)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sps_event_notify {
    pub user: *mut core::ffi::c_void, // offset=0
    _pad_0: [u8; 8],
    pub data: __anon_rec_c6e5e7639efa, // offset=16
}
unsafe impl Sync for sps_event_notify {}
const _: [(); 32] = [(); core::mem::size_of::<sps_event_notify>()];
const _: [(); 8] = [(); core::mem::align_of::<sps_event_notify>()];
const _: [(); 0] = [(); core::mem::offset_of!(sps_event_notify, user)];
const _: [(); 16] = [(); core::mem::offset_of!(sps_event_notify, data)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sps_iovec {
    pub addr: u32, // offset=0
    _pad_0: [u8; 4],
}
unsafe impl Sync for sps_iovec {}
impl sps_iovec {
    #[inline(always)]
    pub const unsafe fn __bf_get_flags(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(6);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_flags(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(6);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_size(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_size(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 8] = [(); core::mem::size_of::<sps_iovec>()];
const _: [(); 4] = [(); core::mem::align_of::<sps_iovec>()];
const _: [(); 0] = [(); core::mem::offset_of!(sps_iovec, addr)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sps_mem_buffer {
    pub base: *mut core::ffi::c_void, // offset=0
    pub phys_base: u64, // offset=8
    _pad_0: [u8; 8],
    pub size: u32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for sps_mem_buffer {}
const _: [(); 32] = [(); core::mem::size_of::<sps_mem_buffer>()];
const _: [(); 8] = [(); core::mem::align_of::<sps_mem_buffer>()];
const _: [(); 0] = [(); core::mem::offset_of!(sps_mem_buffer, base)];
const _: [(); 8] = [(); core::mem::offset_of!(sps_mem_buffer, phys_base)];
const _: [(); 24] = [(); core::mem::offset_of!(sps_mem_buffer, size)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sps_pipe { _opaque: [u8; 0] }
unsafe impl Sync for sps_pipe {}

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sps_register_event {
    pub options: u32, // offset=0
    pub mode: u32, // offset=4
    pub xfer_done: *mut completion, // offset=8
    pub callback: Option<unsafe extern "C" fn(*mut sps_event_notify)>, // offset=16
    pub user: *mut core::ffi::c_void, // offset=24
}
unsafe impl Sync for sps_register_event {}
const _: [(); 32] = [(); core::mem::size_of::<sps_register_event>()];
const _: [(); 8] = [(); core::mem::align_of::<sps_register_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(sps_register_event, options)];
const _: [(); 4] = [(); core::mem::offset_of!(sps_register_event, mode)];
const _: [(); 8] = [(); core::mem::offset_of!(sps_register_event, xfer_done)];
const _: [(); 16] = [(); core::mem::offset_of!(sps_register_event, callback)];
const _: [(); 24] = [(); core::mem::offset_of!(sps_register_event, user)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sps_transfer {
    pub iovec_phys: u64, // offset=0
    pub iovec: *mut sps_iovec, // offset=8
    pub iovec_count: u32, // offset=16
    _pad_0: [u8; 4],
    pub user: *mut core::ffi::c_void, // offset=24
}
unsafe impl Sync for sps_transfer {}
const _: [(); 32] = [(); core::mem::size_of::<sps_transfer>()];
const _: [(); 8] = [(); core::mem::align_of::<sps_transfer>()];
const _: [(); 0] = [(); core::mem::offset_of!(sps_transfer, iovec_phys)];
const _: [(); 8] = [(); core::mem::offset_of!(sps_transfer, iovec)];
const _: [(); 16] = [(); core::mem::offset_of!(sps_transfer, iovec_count)];
const _: [(); 24] = [(); core::mem::offset_of!(sps_transfer, user)];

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

